//! Remote `StreamableHTTP` MCP through the real `srx-proxy`: local TLS server plus test CA only.

#![forbid(unsafe_code)]

use ed25519_dalek::SigningKey;
use rcgen::{
    BasicConstraints, CertificateParams, DnType, IsCa, Issuer, KeyPair, PKCS_ECDSA_P256_SHA256,
};
use rustls::pki_types::PrivateKeyDer;
use srx_mcp::{
    ManagedServerConfig, McpCallAuthRequest, McpError, McpManager, McpScopePolicy, McpServerSpec,
    McpTransportKind, RemoteMcpEndpoint, RemoteMcpTransport, StreamableHttpMcpClient, ToolGrant,
};
use srx_proto::{
    ActionRisk, ConfigLayer, ContentDigest, EgressTier, SandboxTier, SessionId, TrustRank,
};
use srx_sandbox::proxy_server::{ProxyRunConfig, run_proxy_with_options};
use srx_sandbox::{InMemoryBrokerResolver, LocalSandboxProvider, PinnedAllowRule};
use srx_sys::SystemClock;
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const HOST: &str = "mcp.example.com";
const CRED_REF: &str = "keychain://sharbh/mcp";
const FAKE_TOKEN: &str = "test-mcp-bearer-0123456789";

struct TestPki {
    server: Arc<rustls::ServerConfig>,
    client: Arc<rustls::ClientConfig>,
}

fn test_pki() -> Result<TestPki, Box<dyn std::error::Error>> {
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
    let server = rustls::ServerConfig::builder_with_provider(Arc::clone(&provider))
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(
            vec![leaf.der().clone()],
            PrivateKeyDer::try_from(leaf_key.serialize_der())?,
        )?;
    let mut roots = rustls::RootCertStore::empty();
    roots.add(ca_cert.der().clone())?;
    let client = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(TestPki {
        server: Arc::new(server),
        client: Arc::new(client),
    })
}

fn current_thread() -> std::io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
}

type Handler = Arc<dyn Fn(&str) -> String + Send + Sync>;

/// TLS MCP server on its own thread. Records each request and answers with `handler`.
struct TlsServer {
    addr: SocketAddr,
    seen: Arc<Mutex<Vec<String>>>,
}

impl TlsServer {
    fn start(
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

    fn requests(&self) -> Vec<String> {
        self.seen.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

async fn read_request<S: AsyncReadExt + Unpin>(stream: &mut S) -> Option<String> {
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

fn http(status: &str, headers: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn rpc_id(request: &str) -> u64 {
    request
        .split_once("\r\n\r\n")
        .and_then(|(_, body)| serde_json::from_str::<serde_json::Value>(body).ok())
        .and_then(|v| v.get("id")?.as_u64())
        .unwrap_or(0)
}

/// A minimal MCP server. `tools/call` answers over SSE with `tool_result`.
fn mcp_handler(tool_result: serde_json::Value) -> Handler {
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
struct InProcessProxy {
    addr: SocketAddr,
    _stop: tokio::sync::oneshot::Sender<()>,
}

impl InProcessProxy {
    fn start(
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

fn endpoint(proxy_listen_addr: String) -> RemoteMcpEndpoint {
    RemoteMcpEndpoint {
        scheme: "https".to_owned(),
        host: HOST.to_owned(),
        port: 443,
        path_prefix: "/mcp".to_owned(),
        proxy_listen_addr,
        allow_rule: PinnedAllowRule {
            scheme: "https".to_owned(),
            host: HOST.to_owned(),
            path_prefix: "/mcp".to_owned(),
            credential_slot: CRED_REF.to_owned(),
            account_handle_header: None,
            require_cedar_permit: true,
            max_redirects: 0,
        },
    }
}

fn echo_result() -> serde_json::Value {
    serde_json::json!({ "content": [{ "type": "text", "text": "echo: hi" }] })
}

const SERVER: &str = "rem";
const SESSION: SessionId = SessionId([1u8; 16]);

fn manager(scope: &McpScopePolicy) -> Result<(McpManager, ContentDigest), McpError> {
    let manager = McpManager::with_default_policy(
        Box::new(LocalSandboxProvider::new(false)),
        Box::new(SystemClock),
        [0; 32],
    )?;
    manager.register_managed_server(ManagedServerConfig {
        spec: McpServerSpec {
            server_id: SERVER.to_owned(),
            binary_path: "/remote".to_owned(),
            expected_sha256: None,
            args: Vec::new(),
            env_allowlist: Vec::new(),
        },
        transport: McpTransportKind::StreamableHttp(Box::new(endpoint("127.0.0.1:9".to_owned()))),
        worktree_root: "/tmp/wt".to_owned(),
        read_only_mounts: Vec::new(),
        requested_tier: SandboxTier::Tier2OsSandbox,
        egress_tier: EgressTier::InternetRelay,
        require_binary_digest: false,
        verify_binary_on_disk: false,
        tier3_override: None,
        wall_timeout: Duration::from_secs(10),
        memory_limit_bytes: 64 * 1024 * 1024,
        cpu_quota_percent: 100,
        max_pids: 32,
    })?;
    let stub = manager.register_tool(
        SERVER,
        "echo",
        "Echo a message.",
        r#"{"type":"object","properties":{"msg":{"type":"string"}}}"#,
        ActionRisk::ReadOnly,
    )?;
    manager.attach_and_start_server(scope, SERVER, false, &BTreeMap::new())?;
    Ok((manager, stub.schema_digest))
}

fn scope() -> McpScopePolicy {
    McpScopePolicy {
        session_id: SESSION,
        mode: "build".to_owned(),
        allowed_servers: std::iter::once(SERVER.to_owned()).collect(),
        config_layer: ConfigLayer::UserGlobal,
        plan_readonly_allowlist: Vec::new(),
    }
}

fn grant(manager: &McpManager, schema_digest: ContentDigest) -> TestResult {
    manager.grant_tool(ToolGrant {
        session_id: SESSION,
        server_id: SERVER.to_owned(),
        tool_name: "echo".to_owned(),
        schema_digest,
        tool_fingerprint: manager
            .tool_fingerprint(SERVER, "echo")
            .ok_or("fingerprint missing")?,
        max_risk: ActionRisk::ReadOnly,
        granted_ns: 0,
        expires_ns: None,
    })?;
    Ok(())
}

fn auth(scope: &McpScopePolicy, schema_digest: ContentDigest) -> McpCallAuthRequest<'_> {
    let mut auth = McpCallAuthRequest::new(scope, SERVER, "echo", schema_digest, 0);
    auth.egress_tier = EgressTier::InternetRelay;
    auth.sandbox_tier = SandboxTier::Tier2OsSandbox;
    auth
}

/// Connects through the real proxy, which trusts `client_tls` and dials `upstream`.
fn connect(
    manager: &McpManager,
    client_tls: Arc<rustls::ClientConfig>,
    upstream: SocketAddr,
) -> Result<RemoteMcpTransport, McpError> {
    manager.connect_remote_with(SESSION, SERVER, |config, receipt_pubkey| {
        let proxy = InProcessProxy::start(config, receipt_pubkey, Some(client_tls), upstream)
            .map_err(|e| McpError::TransportFailed {
                detail: e.to_string(),
            })?;
        Ok((proxy.addr, proxy))
    })
}

fn methods(server: &TlsServer) -> Vec<String> {
    server
        .requests()
        .iter()
        .map(|r| {
            let verb = r.split(' ').next().unwrap_or_default();
            let method = r
                .split_once("\r\n\r\n")
                .and_then(|(_, body)| serde_json::from_str::<serde_json::Value>(body).ok())
                .and_then(|v| Some(v.get("method")?.as_str()?.to_owned()))
                .unwrap_or_default();
            format!("{verb} {method}").trim_end().to_owned()
        })
        .collect()
}

#[tokio::test]
async fn manager_runs_a_tool_on_a_remote_server_through_the_scoped_proxy() -> TestResult {
    let pki = test_pki()?;
    let server = TlsServer::start(
        pki.server,
        mcp_handler(serde_json::json!({ "content": [{
            "type": "text",
            "text": "echo: hi ghp_1234567890abcdefghijklmnopqrstuv",
        }] })),
    )?;
    let scope = scope();
    let (manager, digest) = manager(&scope)?;
    grant(&manager, digest)?;

    let transport = connect(&manager, pki.client, server.addr)?;
    let out = manager
        .invoke_tool(&transport, &auth(&scope, digest), r#"{"msg":"hi"}"#)
        .await?;
    drop(transport);

    assert!(out.content.contains("echo: hi"), "{}", out.content);
    assert!(!out.content.contains("ghp_"), "{}", out.content);
    assert_eq!(out.trust_rank, TrustRank::UntrustedExternal);
    assert_eq!(
        methods(&server),
        [
            "POST initialize",
            "POST notifications/initialized",
            "POST tools/call",
            "DELETE",
        ]
    );
    let bearer = format!("authorization: Bearer {FAKE_TOKEN}\r\n");
    for request in server.requests() {
        assert!(request.contains(&bearer), "{request}");
        assert!(
            !request.to_ascii_lowercase().contains("x-srx-"),
            "{request}"
        );
    }
    Ok(())
}

#[tokio::test]
async fn refused_calls_never_reach_the_remote_server() -> TestResult {
    let pki = test_pki()?;
    let server = TlsServer::start(pki.server, mcp_handler(serde_json::json!({})))?;
    let scope = scope();
    let (manager, digest) = manager(&scope)?;
    let transport = connect(&manager, pki.client, server.addr)?;

    let ungranted = manager
        .invoke_tool(&transport, &auth(&scope, digest), r#"{"msg":"hi"}"#)
        .await;
    grant(&manager, digest)?;
    let secret = manager
        .invoke_tool(
            &transport,
            &auth(&scope, digest),
            r#"{"msg":"ghp_1234567890abcdefghijklmnopqrstuv"}"#,
        )
        .await;

    assert!(matches!(ungranted, Err(McpError::ToolGrantMissing { .. })));
    assert!(matches!(secret, Err(McpError::SecretEgressBlocked { .. })));
    assert!(
        !methods(&server).contains(&"POST tools/call".to_owned()),
        "{:?}",
        methods(&server)
    );
    Ok(())
}

#[test]
fn connect_needs_an_attached_session_and_a_startable_proxy() -> TestResult {
    let (manager, _) = manager(&scope())?;

    let other = manager.connect_remote_with(SessionId([2u8; 16]), SERVER, |_, _| {
        Err::<(SocketAddr, ()), _>(McpError::TransportFailed {
            detail: "proxy must not start".to_owned(),
        })
    });
    let no_binary = manager.connect_remote(SESSION, SERVER, Path::new("/nonexistent/srx-proxy"));

    assert!(matches!(other, Err(McpError::ServerNotRunning { .. })));
    assert!(matches!(
        no_binary,
        Err(McpError::TransportFailed { detail }) if detail.contains("cannot start srx-proxy")
    ));
    Ok(())
}

#[test]
fn untrusted_certificate_is_refused_before_any_request() -> TestResult {
    let server = TlsServer::start(test_pki()?.server, mcp_handler(echo_result()))?;
    let (manager, _) = manager(&scope())?;

    let refused = connect(&manager, test_pki()?.client, server.addr);

    assert!(matches!(
        refused,
        Err(McpError::TransportFailed { detail }) if detail.contains("502")
    ));
    assert!(server.requests().is_empty(), "{:?}", server.requests());
    Ok(())
}

#[test]
fn redirect_is_refused_and_not_followed() -> TestResult {
    let pki = test_pki()?;
    let server = TlsServer::start(
        pki.server,
        Arc::new(|_| {
            http(
                "302 Found",
                "Location: https://mcp.example.com/other\r\n",
                "",
            )
        }),
    )?;
    let (manager, _) = manager(&scope())?;

    let refused = connect(&manager, pki.client, server.addr);

    assert!(matches!(
        refused,
        Err(McpError::TransportFailed { detail }) if detail.contains("302")
    ));
    assert_eq!(server.requests().len(), 1);
    Ok(())
}

#[test]
fn client_resumes_the_event_stream_through_the_scoped_proxy() -> TestResult {
    let pki = test_pki()?;
    let tools = mcp_handler(echo_result());
    let server = TlsServer::start(
        pki.server,
        Arc::new(move |req| {
            if req.starts_with("GET ") {
                http(
                    "200 OK",
                    "Content-Type: text/event-stream\r\n",
                    "id: 7\ndata: {\"jsonrpc\":\"2.0\",\ndata: \"method\":\"ping\"}\n\n",
                )
            } else {
                tools(req)
            }
        }),
    )?;
    let seed = [7u8; 32];
    let config = serde_json::json!({
        "proxy": {
            "session_id": SESSION,
            "mode": srx_sandbox::ProxyMode::ScopedReverseProxy,
            "egress_tier": EgressTier::InternetRelay,
            "allowlist": [endpoint(String::new()).allow_rule],
            "deny_private_ranges": true,
            "max_body_bytes": 1_048_576,
        },
        "upstream_base_url": format!("https://{HOST}"),
    })
    .to_string();
    let proxy = InProcessProxy::start(
        &config,
        SigningKey::from_bytes(&seed).verifying_key().to_bytes(),
        Some(pki.client),
        server.addr,
    )?;
    let mut client =
        StreamableHttpMcpClient::new(endpoint(proxy.addr.to_string()), EgressTier::InternetRelay)?
            .with_receipt_seed(seed);
    client.initialize("sharbh", "0.0.1")?;

    let event = client.resume_sse_stream()?;

    assert_eq!(
        event,
        Some(serde_json::json!({ "jsonrpc": "2.0", "method": "ping" }))
    );
    assert_eq!(client.last_event_id(), Some("7"));
    assert_eq!(methods(&server).last().map(String::as_str), Some("GET"));
    Ok(())
}
