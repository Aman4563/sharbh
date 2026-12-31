//! Connect-and-send for remote `StreamableHTTP` MCP servers through a private, scoped `srx-proxy`.
//!
//! `srx-mcp` links no TLS stack (`ADR-0006`). `srx-proxy` verifies the server certificate, pins
//! SSRF-checked addresses, follows no redirect, and injects the keychain secret of the allow rule.
//! Each request carries a one-time receipt that only this process can sign.

use crate::manager::{RemoteMcpEndpoint, StreamableHttpMcpClient, validate_remote_endpoint};
use crate::policy::{McpError, McpTransport};
use async_trait::async_trait;
use ed25519_dalek::{Signer, SigningKey};
use srx_policy::{ActionRisk, ContentDigest, DeclassificationReceipt};
use srx_proto::{EgressTier, SessionId};
use srx_sandbox::{PinnedAllowRule, ProxyConfig, ProxyMode, parse_broker_secret_ref};
use std::any::Any;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const PROXY_MAX_BODY_BYTES: u64 = 1024 * 1024;
const PROXY_START_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_PROXY_BANNER_BYTES: u64 = 1024;
const RECEIPT_TTL_NS: i64 = 60_000_000_000;
const MAX_TOOL_PAGES: usize = 16;
/// Environment the proxy child keeps so the OS keychain stays reachable.
const PROXY_ENV: [&str; 4] = [
    "HOME",
    "USER",
    "XDG_RUNTIME_DIR",
    "DBUS_SESSION_BUS_ADDRESS",
];

fn failed(detail: impl Into<String>) -> McpError {
    McpError::TransportFailed {
        detail: detail.into(),
    }
}

fn base64url(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let mut word = [0u8; 4];
        word[1..=chunk.len()].copy_from_slice(chunk);
        let bits = u32::from_be_bytes(word);
        for i in 0..=chunk.len() {
            let index = (bits >> (18 - 6 * i)) & 0x3f;
            out.push(char::from(TABLE[index as usize]));
        }
    }
    out
}

/// Signs the one-time `X-Srx-Declassification-Receipt` that `srx-proxy` demands per request.
pub(crate) struct ReceiptSigner(SigningKey);

impl ReceiptSigner {
    pub(crate) fn new(seed: &[u8; 32]) -> Self {
        Self(SigningKey::from_bytes(seed))
    }

    /// Returns the header value that binds `body` to `endpoint` and its credential slot.
    pub(crate) fn sign(
        &self,
        endpoint: &RemoteMcpEndpoint,
        body: &[u8],
    ) -> Result<String, McpError> {
        let mut receipt_id = [0u8; 16];
        getrandom::fill(&mut receipt_id).map_err(|_| failed("receipt nonce failed"))?;
        let now_ns = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()
            .and_then(|d| i64::try_from(d.as_nanos()).ok())
            .ok_or_else(|| failed("system clock is out of range"))?;
        let mut scope = format!(
            "https://{}{}",
            endpoint.host.to_ascii_lowercase(),
            endpoint.path_prefix
        );
        if !endpoint.allow_rule.credential_slot.is_empty() {
            scope.push_str("#slot=");
            scope.push_str(&endpoint.allow_rule.credential_slot);
        }
        let mut receipt = DeclassificationReceipt {
            receipt_id,
            source_digest: ContentDigest(*blake3::hash(body).as_bytes()),
            destination_scope: scope,
            action_risk: ActionRisk::ExternalMutation,
            approved_by: "srx-mcp".to_owned(),
            expires_ns: now_ns.saturating_add(RECEIPT_TTL_NS),
            signature: [0u8; 64],
        };
        let message = srx_policy::canonical_declassification_bytes(&receipt);
        receipt.signature = self.0.sign(&message).to_bytes();
        let json = serde_json::to_vec(&receipt).map_err(|_| failed("receipt encoding failed"))?;
        Ok(base64url(&json))
    }
}

/// Builds the `srx-proxy --config-json` payload. It pins one host and path, and holds no secret.
fn proxy_config_json(
    endpoint: &RemoteMcpEndpoint,
    egress_tier: EgressTier,
    session: SessionId,
) -> Result<String, McpError> {
    let slot = &endpoint.allow_rule.credential_slot;
    // The spawned proxy has a keychain resolver only.
    if !slot.is_empty()
        && !(slot.starts_with("keychain://") && parse_broker_secret_ref(slot).is_ok())
    {
        return Err(failed(
            "credential_slot must be empty or a keychain://service/account reference",
        ));
    }
    let proxy = ProxyConfig {
        session_id: session,
        mode: ProxyMode::ScopedReverseProxy,
        egress_tier,
        allowlist: vec![PinnedAllowRule {
            scheme: "https".to_owned(),
            host: endpoint.host.clone(),
            path_prefix: endpoint.path_prefix.clone(),
            credential_slot: slot.clone(),
            account_handle_header: None,
            require_cedar_permit: true,
            max_redirects: 0,
        }],
        deny_private_ranges: true,
        max_body_bytes: PROXY_MAX_BODY_BYTES,
    };
    let upstream = format!("https://{}:{}", endpoint.host, endpoint.port);
    Ok(serde_json::json!({ "proxy": proxy, "upstream_base_url": upstream }).to_string())
}

/// Owner-only temporary proxy config, removed on drop.
struct PrivateConfig(PathBuf);

impl PrivateConfig {
    fn write(json: &str) -> Result<Self, McpError> {
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).map_err(|_| failed("config name generation failed"))?;
        let name = format!("srx-mcp-proxy-{:032x}.json", u128::from_be_bytes(nonce));
        let path = std::env::temp_dir().join(name);
        let mut file = srx_sys::open_new_private_file(&path, "proxy config")
            .map_err(|e| failed(format!("cannot create proxy config: {e}")))?;
        let config = Self(path);
        file.write_all(json.as_bytes())
            .map_err(|e| failed(format!("cannot write proxy config: {e}")))?;
        Ok(config)
    }
}

impl Drop for PrivateConfig {
    fn drop(&mut self) {
        let _ = srx_sys::remove_regular_file_nofollow(&self.0, "proxy config");
    }
}

/// A private `srx-proxy` child. Dropping it kills and reaps the process.
struct ProxyChild(Child);

impl Drop for ProxyChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn parse_listen_addr(banner: &str) -> Result<SocketAddr, McpError> {
    serde_json::from_str::<serde_json::Value>(banner.trim())
        .ok()
        .and_then(|v| v.get("listen_addr")?.as_str()?.parse::<SocketAddr>().ok())
        .filter(|addr| addr.ip().is_loopback() && addr.port() != 0)
        .ok_or_else(|| failed("srx-proxy failed to start; see its error output"))
}

/// Starts `proxy_bin` with the receipt key and config, and waits for its listen banner.
fn spawn_proxy(
    proxy_bin: &Path,
    config_json: &str,
    receipt_pubkey: [u8; 32],
) -> Result<(SocketAddr, ProxyChild), McpError> {
    let config = PrivateConfig::write(config_json)?;
    let pubkey_hex: String = receipt_pubkey.iter().map(|b| format!("{b:02x}")).collect();
    let mut command = Command::new(proxy_bin);
    command
        .arg("--receipt-pubkey-hex")
        .arg(pubkey_hex)
        .arg("--config-json")
        .arg(&config.0)
        .env_clear()
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    for name in PROXY_ENV {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    let mut child = ProxyChild(
        command
            .spawn()
            .map_err(|e| failed(format!("cannot start srx-proxy: {e}")))?,
    );
    let stdout = child
        .0
        .stdout
        .take()
        .ok_or_else(|| failed("srx-proxy stdout is unavailable"))?;
    let (sender, receiver) = std::sync::mpsc::channel();
    // Killing the child closes the pipe, so this thread ends after a timeout too.
    std::thread::spawn(move || {
        let mut banner = String::new();
        let read = BufReader::new(stdout.take(MAX_PROXY_BANNER_BYTES)).read_line(&mut banner);
        let _ = sender.send(read.map(|_| banner));
    });
    let banner = receiver
        .recv_timeout(PROXY_START_TIMEOUT)
        .map_err(|_| failed("srx-proxy did not report a listen address in time"))?
        .map_err(|e| failed(format!("cannot read srx-proxy output: {e}")))?;
    Ok((parse_listen_addr(&banner)?, child))
}

/// An initialized [`McpTransport`] for one remote server. It owns the proxy that it egresses through.
pub struct RemoteMcpTransport {
    server_id: String,
    client: Arc<Mutex<StreamableHttpMcpClient>>,
    _proxy: Box<dyn Any + Send + Sync>,
}

fn lock(
    client: &Mutex<StreamableHttpMcpClient>,
) -> Result<std::sync::MutexGuard<'_, StreamableHttpMcpClient>, McpError> {
    client
        .lock()
        .map_err(|_| failed("remote MCP client lock poisoned"))
}

impl RemoteMcpTransport {
    /// Starts the proxy with `start`, then runs the MCP `initialize` handshake through it.
    ///
    /// `start` receives the proxy config and the receipt public key. It returns the loopback
    /// address of the proxy and a guard that stops the proxy on drop.
    pub(crate) fn connect<G: Send + Sync + 'static>(
        server_id: &str,
        endpoint: &RemoteMcpEndpoint,
        egress_tier: EgressTier,
        session: SessionId,
        start: impl FnOnce(&str, [u8; 32]) -> Result<(SocketAddr, G), McpError>,
    ) -> Result<Self, McpError> {
        validate_remote_endpoint(server_id, endpoint, egress_tier)?;
        let config = proxy_config_json(endpoint, egress_tier, session)?;
        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed).map_err(|_| failed("receipt key generation failed"))?;
        let pubkey = SigningKey::from_bytes(&seed).verifying_key().to_bytes();
        let (proxy_addr, guard) = start(&config, pubkey)?;
        let mut endpoint = endpoint.clone();
        endpoint.proxy_listen_addr = proxy_addr.to_string();
        let mut client =
            StreamableHttpMcpClient::new(endpoint, egress_tier)?.with_receipt_seed(seed);
        seed.fill(0);
        std::hint::black_box(&seed);
        client.initialize("srx-mcp", env!("CARGO_PKG_VERSION"))?;
        Ok(Self {
            server_id: server_id.to_owned(),
            client: Arc::new(Mutex::new(client)),
            _proxy: Box::new(guard),
        })
    }

    /// [`Self::connect`] through a private `srx-proxy` child of `proxy_bin`.
    pub(crate) fn connect_spawned(
        server_id: &str,
        endpoint: &RemoteMcpEndpoint,
        egress_tier: EgressTier,
        session: SessionId,
        proxy_bin: &Path,
    ) -> Result<Self, McpError> {
        Self::connect(server_id, endpoint, egress_tier, session, |config, key| {
            spawn_proxy(proxy_bin, config, key)
        })
    }

    /// Returns the `tools/list` entry of `name`. It reads at most 16 pages.
    ///
    /// This call blocks. The entry comes from the remote server, so treat it as untrusted.
    pub fn find_tool(&self, name: &str) -> Result<Option<serde_json::Value>, McpError> {
        let mut client = lock(&self.client)?;
        let mut cursor: Option<String> = None;
        for _ in 0..MAX_TOOL_PAGES {
            let page = client.list_tools_page(cursor.as_deref())?;
            let found = page["tools"]
                .as_array()
                .and_then(|tools| tools.iter().find(|tool| tool["name"] == name));
            if let Some(tool) = found {
                return Ok(Some(tool.clone()));
            }
            cursor = page["nextCursor"].as_str().map(str::to_owned);
            if cursor.is_none() {
                return Ok(None);
            }
        }
        Err(failed("tools/list exceeded the page cap"))
    }
}

impl Drop for RemoteMcpTransport {
    fn drop(&mut self) {
        // End the server session while the proxy is still alive. A call that is still in flight
        // holds the lock: then skip the close, and do not wait for it.
        if let Ok(mut client) = self.client.try_lock() {
            let _ = client.close();
        }
    }
}

#[async_trait]
impl McpTransport for RemoteMcpTransport {
    /// Sends `tools/call` from a separate thread, so the executor thread stays free.
    ///
    /// The request timeout bounds that thread, also when the caller drops this future.
    /// Call this only through `McpManager::invoke_tool`, which applies policy and scrubs output.
    async fn call(
        &self,
        server_id: &str,
        tool_name: &str,
        args_json: &str,
    ) -> Result<String, McpError> {
        if server_id != self.server_id {
            return Err(McpError::ServerNotFound {
                server_id: server_id.to_owned(),
            });
        }
        let arguments = serde_json::from_str::<serde_json::Value>(args_json)
            .ok()
            .filter(serde_json::Value::is_object)
            .ok_or_else(|| McpError::FrameInvalid {
                reason: "MCP tool arguments must be a JSON object".to_owned(),
            })?;
        let client = Arc::clone(&self.client);
        let tool_name = tool_name.to_owned();
        let (sender, receiver) = tokio::sync::oneshot::channel();
        std::thread::Builder::new()
            .name("srx-mcp-remote".to_owned())
            .spawn(move || {
                let response =
                    lock(&client).and_then(|mut client| client.call_tool(&tool_name, arguments));
                let _ = sender.send(response);
            })
            .map_err(|e| failed(format!("cannot start the remote call: {e}")))?;
        let response = receiver
            .await
            .map_err(|_| failed("remote call ended without a response"))??;
        if let Some(err) = response.error {
            return Err(failed(format!(
                "MCP HTTP tools/call failed ({}): {}",
                err.code, err.message
            )));
        }
        response
            .result
            .map(|result| result.to_string())
            .ok_or_else(|| failed("MCP HTTP tools/call returned no result"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64url_matches_the_rfc4648_vectors() {
        for (input, expected) in [
            ("", ""),
            ("f", "Zg"),
            ("fo", "Zm8"),
            ("foo", "Zm9v"),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64url(input.as_bytes()), expected);
        }
        assert_eq!(base64url(&[0xfb, 0xff]), "-_8");
    }

    #[test]
    fn listen_banner_is_parsed_and_junk_is_refused() -> Result<(), McpError> {
        let good = parse_listen_addr("{\"listen_addr\":\"127.0.0.1:4100\"}\n")?;
        assert_eq!(good.port(), 4100);
        for bad in [
            "",
            "ERROR: nope",
            "{\"listen_addr\":\"169.254.169.254:80\"}\n",
            "{\"listen_addr\":\"0.0.0.0:4100\"}\n",
            "{\"listen_addr\":\"127.0.0.1:0\"}\n",
        ] {
            assert!(parse_listen_addr(bad).is_err(), "{bad}");
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn spawn_passes_a_private_config_and_removes_it() -> Result<(), Box<dyn std::error::Error>> {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("srx-mcp-spawn-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let script = dir.join("fake-proxy");
        let record = dir.join("record");
        // Records its arguments, the config mode, and the config text; then prints the banner.
        std::fs::write(
            &script,
            format!(
                "#!/bin/sh\n{{ echo \"$@\"; /bin/ls -l \"$4\"; /bin/cat \"$4\"; }} > '{}'\n\
                 echo '{{\"listen_addr\":\"127.0.0.1:4100\"}}'\nexec /bin/sleep 30\n",
                record.display()
            ),
        )?;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o700))?;

        let (addr, child) = spawn_proxy(&script, "{\"marker\":1}", [0xab; 32])?;
        drop(child);
        let seen = std::fs::read_to_string(&record)?;
        std::fs::remove_dir_all(&dir)?;

        assert_eq!(addr.port(), 4100);
        let key = "ab".repeat(32);
        assert!(seen.starts_with(&format!("--receipt-pubkey-hex {key} --config-json ")));
        assert!(seen.contains("-rw-------"), "{seen}");
        assert!(seen.ends_with("{\"marker\":1}"), "{seen}");
        let config = seen
            .lines()
            .next()
            .and_then(|l| l.split_whitespace().last())
            .ok_or("no config path")?;
        assert!(!Path::new(config).exists(), "config must be removed");
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn spawn_fails_closed_without_a_banner() {
        assert!(spawn_proxy(Path::new("/usr/bin/true"), "{}", [1; 32]).is_err());
        assert!(spawn_proxy(Path::new("/nonexistent/srx-proxy"), "{}", [1; 32]).is_err());
    }
}
