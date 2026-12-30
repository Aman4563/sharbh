//! SSRF-pinned outbound `rustls` TLS dialing helpers shared by `hub_download` and `proxy_server`.

use crate::{SandboxError, check_ip_allowed, parse_and_check_host_ip};
use rustls::pki_types::ServerName;
use srx_proto::EgressTier;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

const UPSTREAM_IO_TIMEOUT: Duration = Duration::from_secs(30);

/// Resolves `host:port` and validates every returned IP against SSRF rules before dialing.
pub async fn resolve_and_pin_host_ips(
    host: &str,
    port: u16,
    egress_tier: EgressTier,
    allow_lan_rfc1918: bool,
) -> Result<Vec<SocketAddr>, SandboxError> {
    if egress_tier == EgressTier::AirgapLocal {
        return Err(SandboxError::SsrfBlocked {
            target_ip: host.to_owned(),
            rule: "airgap_local_denied".to_owned(),
        });
    }
    parse_and_check_host_ip(host, egress_tier, allow_lan_rfc1918)?;
    let resolved = tokio::time::timeout(UPSTREAM_IO_TIMEOUT, tokio::net::lookup_host((host, port)))
        .await
        .map_err(|_| SandboxError::HelperSpawnFailed(format!("DNS lookup timed out for {host}")))?
        .map_err(|e| {
            SandboxError::HelperSpawnFailed(format!("DNS lookup failed for {host}: {e}"))
        })?;
    let mut addrs = Vec::new();
    for addr in resolved {
        check_ip_allowed(addr.ip(), egress_tier, allow_lan_rfc1918)?;
        addrs.push(addr);
    }
    if addrs.is_empty() {
        return Err(SandboxError::SsrfBlocked {
            target_ip: host.to_owned(),
            rule: "dns_returned_empty".to_owned(),
        });
    }
    Ok(addrs)
}

/// Connects directly to a pre-validated `SocketAddr` and performs a `rustls` TLS handshake for `sni_host`.
pub async fn connect_pinned_tls_to_addr(
    addr: SocketAddr,
    sni_host: &str,
    tls_config: Arc<rustls::ClientConfig>,
) -> Result<tokio_rustls::client::TlsStream<tokio::net::TcpStream>, SandboxError> {
    let server_name = ServerName::try_from(sni_host.to_owned())
        .map_err(|e| SandboxError::PolicyDenied(format!("invalid TLS server name: {e}")))?;
    let tcp = tokio::time::timeout(UPSTREAM_IO_TIMEOUT, tokio::net::TcpStream::connect(addr))
        .await
        .map_err(|_| SandboxError::HelperSpawnFailed("TLS TCP connect timed out".into()))?
        .map_err(|e| SandboxError::HelperSpawnFailed(format!("TLS TCP connect failed: {e}")))?;
    let connector = tokio_rustls::TlsConnector::from(tls_config);
    tokio::time::timeout(UPSTREAM_IO_TIMEOUT, connector.connect(server_name, tcp))
        .await
        .map_err(|_| SandboxError::HelperSpawnFailed("TLS handshake timed out".into()))?
        .map_err(|e| SandboxError::HelperSpawnFailed(format!("TLS handshake failed: {e}")))
}

/// Resolves `host:port`, pins validated IPs against SSRF rules, and opens an outbound `rustls` stream.
pub async fn dial_pinned_outbound_tls(
    host: &str,
    port: u16,
    egress_tier: EgressTier,
    allow_lan_rfc1918: bool,
    tls_config: Arc<rustls::ClientConfig>,
) -> Result<tokio_rustls::client::TlsStream<tokio::net::TcpStream>, SandboxError> {
    let addrs = resolve_and_pin_host_ips(host, port, egress_tier, allow_lan_rfc1918).await?;
    let mut last_err = None;
    for addr in addrs {
        match connect_pinned_tls_to_addr(addr, host, Arc::clone(&tls_config)).await {
            Ok(stream) => return Ok(stream),
            Err(err) => last_err = Some(err),
        }
    }
    Err(last_err.unwrap_or_else(|| SandboxError::SsrfBlocked {
        target_ip: host.to_owned(),
        rule: "no_reachable_pinned_ip".to_owned(),
    }))
}

/// Builds a `rustls::ClientConfig` pinned to `webpki-roots` using the `ring` provider.
pub fn build_rustls_client_config() -> Result<rustls::ClientConfig, SandboxError> {
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    // `deny.toml` pins `ring` over `aws-lc-rs` in default builds.
    #[allow(deprecated)]
    let provider = std::sync::Arc::new(rustls::crypto::ring::default_provider());
    rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| SandboxError::HelperSpawnFailed(format!("rustls versions failed: {e}")))?
        .with_root_certificates(roots)
        .with_no_client_auth()
        .pipe_ok()
}

/// Builds a TLS 1.3-only `rustls::ClientConfig` for PQC-enforcing outbound connections (`ADR-0010`).
pub fn build_pqc_strict_rustls_client_config() -> Result<rustls::ClientConfig, SandboxError> {
    #[cfg(feature = "pqc-tls")]
    if srx_sandbox_sys::pqc::is_pqc_archive_linked() {
        return crate::pqc_tls::build_pqc_strict_webpki_client_config();
    }
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    // `deny.toml` pins `ring` over `aws-lc-rs` in default builds.
    #[allow(deprecated)]
    let provider = std::sync::Arc::new(rustls::crypto::ring::default_provider());
    rustls::ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| SandboxError::HelperSpawnFailed(format!("rustls TLS 1.3 failed: {e}")))?
        .with_root_certificates(roots)
        .with_no_client_auth()
        .pipe_ok()
}

/// Builds a fail-closed TLS 1.3 `X25519MLKEM768` `rustls::ClientConfig` (`ADR-0010`).
///
/// Fails closed with [`SandboxError::PolicyDenied`] unless built with `--features pqc-tls`
/// and linked against `libsrx_pqc_sys.a`.
pub fn build_pqc_required_rustls_client_config() -> Result<rustls::ClientConfig, SandboxError> {
    #[cfg(feature = "pqc-tls")]
    {
        crate::pqc_tls::build_pqc_strict_webpki_client_config().map_err(|err| {
            if matches!(err, SandboxError::PolicyDenied(_)) {
                err
            } else {
                SandboxError::PolicyDenied(err.to_string())
            }
        })
    }
    #[cfg(not(feature = "pqc-tls"))]
    {
        Err(SandboxError::PolicyDenied(
            "pqc_strict_tls requires srx-sandbox built with --features pqc-tls and linked against libsrx_pqc_sys.a"
                .into(),
        ))
    }
}

trait PipeOk: Sized {
    fn pipe_ok(self) -> Result<Self, SandboxError> {
        Ok(self)
    }
}
impl PipeOk for rustls::ClientConfig {}
