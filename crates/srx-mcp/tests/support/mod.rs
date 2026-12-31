//! Shared test fixtures: a test CA, a local TLS MCP server, and the real `srx-proxy` in process.

#![allow(dead_code)]

use rcgen::{
    BasicConstraints, CertificateParams, DnType, IsCa, Issuer, KeyPair, PKCS_ECDSA_P256_SHA256,
};
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use srx_sandbox::InMemoryBrokerResolver;
use srx_sandbox::proxy_server::{ProxyRunConfig, run_proxy_with_options};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, mpsc};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub const HOST: &str = "mcp.example.com";
pub const CRED_REF: &str = "keychain://sharbh/mcp";
pub const FAKE_TOKEN: &str = "test-mcp-bearer-0123456789";

pub struct TestPki {
    pub server: Arc<rustls::ServerConfig>,
    pub client: Arc<rustls::ClientConfig>,
    pub ca: CertificateDer<'static>,
}

pub fn test_pki() -> Result<TestPki, Box<dyn std::error::Error>> {
    let mut ca_params = CertificateParams::new(Vec::<String>::new())?;
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    ca_params
        .distinguished_name
        .push(DnType::CommonName, "srx-test-ca");
    let ca_key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)?;
    let ca_cert = ca_params.self_signed(&ca_key)?;
    let issuer = Issuer::new(ca_params, ca_key);
    let leaf_params = CertificateParams::new(vec![HOST.to_owned()])?;
    let leaf_key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)?;
    let leaf = leaf_params.signed_by(&leaf_key, &issuer)?;

    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let server = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(
            vec![leaf.der().clone()],
            PrivateKeyDer::try_from(leaf_key.serialize_der())?,
        )?;
    let ca = ca_cert.der().clone();
    Ok(TestPki {
        server: Arc::new(server),
        client: client_tls(ca.clone())?,
        ca,
    })
}

pub fn current_thread() -> std::io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
}

pub type Handler = Arc<dyn Fn(&str) -> String + Send + Sync>;

/// TLS MCP server on its own thread. Records each request and answers with `handler`.
pub struct TlsServer {
    pub addr: SocketAddr,
    seen: Arc<Mutex<Vec<String>>>,
}

impl TlsServer {
    pub fn start(
        config: Arc<rustls::ServerConfig>,
        handler: Handler,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
        listener.set_nonblocking(true)?;
        let addr = listener.local_addr()?;
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = Arc::clone(&seen);
        let runtime = current_thread()?;
        std::thread::spawn(move || {
            runtime.block_on(async move {
                let Ok(listener) = tokio::net::TcpListener::from_std(listener) else {
                    return;
                };
                let acceptor = tokio_rustls::TlsAcceptor::from(config);
                while let Ok((tcp, _)) = listener.accept().await {
                    let Ok(mut tls) = acceptor.accept(tcp).await else {
                        continue;
                    };
                    let Some(req) = read_request(&mut tls).await else {
                        continue;
                    };
                    log.lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push(req.clone());
                    let _ = tls.write_all(handler(&req).as_bytes()).await;
                    let _ = tls.shutdown().await;
                }
            });
        });
        Ok(Self { addr, seen })
    }

    pub fn requests(&self) -> Vec<String> {
        self.seen.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

pub async fn read_request<S: AsyncReadExt + Unpin>(stream: &mut S) -> Option<String> {
    let mut req = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = stream.read(&mut buf).await.ok()?;
        if n == 0 {
            return None;
        }
        req.extend_from_slice(&buf[..n]);
        let text = String::from_utf8_lossy(&req);
        let Some((head, body)) = text.split_once("\r\n\r\n") else {
            continue;
        };
        let want = head
            .lines()
            .filter_map(|l| l.split_once(':'))
            .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
            .and_then(|(_, v)| v.trim().parse::<usize>().ok())
            .unwrap_or(0);
        if body.len() >= want {
            return Some(String::from_utf8_lossy(&req).into_owned());
        }
    }
}

pub fn http(status: &str, headers: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

pub fn rpc_id(request: &str) -> u64 {
    request
        .split_once("\r\n\r\n")
        .and_then(|(_, body)| serde_json::from_str::<serde_json::Value>(body).ok())
        .and_then(|v| v.get("id")?.as_u64())
        .unwrap_or(0)
}

/// A minimal MCP server. `tools/call` answers over SSE with `tool_result`.
pub fn mcp_handler(tool_result: serde_json::Value) -> Handler {
    Arc::new(move |req| {
        let id = rpc_id(req);
        if req.starts_with("DELETE ") {
            http("200 OK", "", "")
        } else if req.contains("\"method\":\"initialize\"") {
            let body = serde_json::json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": { "protocolVersion": "2025-11-25", "capabilities": {} }
            })
            .to_string();
            http(
                "200 OK",
                "Content-Type: application/json\r\nMcp-Session-Id: sess-tls-1\r\n",
                &body,
            )
        } else if req.contains("\"method\":\"notifications/initialized\"") {
            http("202 Accepted", "", "")
        } else {
            let reply = serde_json::json!({ "jsonrpc": "2.0", "id": id, "result": tool_result });
            http(
                "200 OK",
                "Content-Type: text/event-stream\r\n",
                &format!("data: {reply}\n\n"),
            )
        }
    })
}

/// The real scoped proxy on its own thread. Dropping it stops the proxy.
pub struct InProcessProxy {
    pub addr: SocketAddr,
    _stop: tokio::sync::oneshot::Sender<()>,
}

impl InProcessProxy {
    pub fn start(
        config_json: &str,
        receipt_pubkey: [u8; 32],
        tls: Option<Arc<rustls::ClientConfig>>,
        upstream: SocketAddr,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let cfg: ProxyRunConfig = serde_json::from_str(config_json)?;
        let mut resolver = InMemoryBrokerResolver::new();
        resolver.insert(CRED_REF, FAKE_TOKEN)?;
        let (bound_tx, bound_rx) = mpsc::channel();
        let (stop_tx, stop_rx) = tokio::sync::oneshot::channel::<()>();
        let runtime = current_thread()?;
        std::thread::spawn(move || {
            runtime.block_on(async move {
                let proxy = run_proxy_with_options(
                    cfg,
                    receipt_pubkey,
                    Some(Arc::new(resolver)),
                    tls,
                    Some(upstream),
                    move |addr| {
                        let _ = bound_tx.send(addr);
                    },
                );
                tokio::select! {
                    _ = proxy => {}
                    _ = stop_rx => {}
                }
            });
        });
        Ok(Self {
            addr: bound_rx.recv()?,
            _stop: stop_tx,
        })
    }
}

/// Client TLS settings that trust only `ca`.
pub fn client_tls(
    ca: CertificateDer<'static>,
) -> Result<Arc<rustls::ClientConfig>, Box<dyn std::error::Error>> {
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mut roots = rustls::RootCertStore::empty();
    roots.add(ca)?;
    let client = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Arc::new(client))
}
