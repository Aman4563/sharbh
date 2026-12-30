//! The `deploy/` relay profile serves blind-TLS SNI fallback on port `443` (`#1517`).

use srx_relay::{BlindTlsRelayServer, RelayConfig, build_test_client_hello};
use std::collections::BTreeSet;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const ROUTE: &str = "relay.example.test";
const WAIT: Duration = Duration::from_secs(10);

fn deploy_file(relative: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../deploy")
        .join(relative);
    std::fs::canonicalize(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn read_deploy(relative: &str) -> String {
    std::fs::read_to_string(deploy_file(relative)).unwrap_or_else(|e| panic!("{relative}: {e}"))
}

struct KillOnDrop(Child);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn profile_listens_on_public_port_443() {
    let config = RelayConfig::load_file(&deploy_file("relay/srx-relay.toml"))
        .unwrap_or_else(|e| panic!("load: {e}"));
    assert_eq!(config.listen_addr, "0.0.0.0:443");

    let output = Command::new(env!("CARGO_BIN_EXE_srx-relay"))
        .args(["serve", "--dry-run", "--config"])
        .arg(deploy_file("relay/srx-relay.toml"))
        .output()
        .unwrap_or_else(|e| panic!("spawn: {e}"));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{output:?}");
    assert!(stdout.contains("listen=0.0.0.0:443"), "{stdout}");
}

#[test]
fn systemd_unit_binds_443_without_root() {
    let unit = read_deploy("systemd/srx-relay.service");
    let lines: BTreeSet<&str> = unit.lines().map(str::trim).collect();
    for required in [
        "ExecStart=/usr/local/bin/srx-relay serve --config /etc/sharbh/srx-relay.toml",
        "DynamicUser=yes",
        "AmbientCapabilities=CAP_NET_BIND_SERVICE",
        "CapabilityBoundingSet=CAP_NET_BIND_SERVICE",
        "NoNewPrivileges=yes",
        "ProtectSystem=strict",
    ] {
        assert!(lines.contains(required), "missing `{required}`");
    }
    assert!(!lines.iter().any(|l| l.starts_with("User=root")));
}

#[test]
fn compose_profile_publishes_443_without_root_or_capabilities() {
    let compose = read_deploy("relay/compose.yaml");
    for required in [
        "\"443:443\"",
        "user: \"65532:65532\"",
        "cap_drop:",
        "- ALL",
        "no-new-privileges:true",
        "read_only: true",
        "net.ipv4.ip_unprivileged_port_start",
    ] {
        assert!(compose.contains(required), "missing `{required}`");
    }
    assert!(!compose.contains("privileged: true"));
    assert!(!compose.contains("cap_add"));
}

/// Runs the shipped config through the real binary. Only the port and the route change,
/// because a test must not claim the host's port `443`.
#[tokio::test]
async fn shipped_config_forwards_sni_to_its_static_route() {
    let backend = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("backend: {e}"));
    let backend_addr = backend
        .local_addr()
        .unwrap_or_else(|e| panic!("backend addr: {e}"));
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = backend.accept().await {
            tokio::spawn(async move {
                let (mut read, mut write) = stream.split();
                let _ = tokio::io::copy(&mut read, &mut write).await;
            });
        }
    });

    let port = {
        let probe =
            std::net::TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("probe: {e}"));
        probe
            .local_addr()
            .unwrap_or_else(|e| panic!("probe addr: {e}"))
            .port()
    };
    let shipped = read_deploy("relay/srx-relay.toml");
    assert!(shipped.contains("\"0.0.0.0:443\""));
    let local = format!(
        "{}\n\"{ROUTE}\" = \"{backend_addr}\"\n",
        shipped.replace("\"0.0.0.0:443\"", &format!("\"127.0.0.1:{port}\""))
    );
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-relay-deploy-{nanos}"));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let dir = std::fs::canonicalize(dir).unwrap_or_else(|e| panic!("canonical: {e}"));
    let config_path = dir.join("srx-relay.toml");
    std::fs::write(&config_path, local).unwrap_or_else(|e| panic!("write: {e}"));

    let child = Command::new(env!("CARGO_BIN_EXE_srx-relay"))
        .args(["serve", "--config"])
        .arg(&config_path)
        .stdout(Stdio::null())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn: {e}"));
    let _child = KillOnDrop(child);

    let hello = build_test_client_hello(ROUTE);
    let exchange = async {
        let mut client = loop {
            match TcpStream::connect(("127.0.0.1", port)).await {
                Ok(stream) => break stream,
                Err(_) => tokio::time::sleep(Duration::from_millis(25)).await,
            }
        };
        client
            .write_all(&hello)
            .await
            .unwrap_or_else(|e| panic!("hello: {e}"));
        let mut echoed = vec![0u8; hello.len()];
        client
            .read_exact(&mut echoed)
            .await
            .unwrap_or_else(|e| panic!("echo: {e}"));
        echoed
    };
    let echoed = tokio::time::timeout(WAIT, exchange)
        .await
        .unwrap_or_else(|_| panic!("relay did not forward in time"));
    assert_eq!(echoed, hello, "relay must forward ciphertext unchanged");

    let unknown = async {
        let mut client = TcpStream::connect(("127.0.0.1", port))
            .await
            .unwrap_or_else(|e| panic!("connect: {e}"));
        client
            .write_all(&build_test_client_hello("unknown.example.test"))
            .await
            .unwrap_or_else(|e| panic!("hello: {e}"));
        let mut rest = Vec::new();
        let _ = client.read_to_end(&mut rest).await;
        rest
    };
    let rest = tokio::time::timeout(WAIT, unknown)
        .await
        .unwrap_or_else(|_| panic!("unknown SNI stayed open"));
    assert!(rest.is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn static_config_routes_survive_preview_reconciliation() {
    let config = RelayConfig::parse_toml(&format!(
        "{}\n\"{ROUTE}\" = \"127.0.0.1:9443\"\n",
        read_deploy("relay/srx-relay.toml")
    ))
    .unwrap_or_else(|e| panic!("parse: {e}"));
    let server = BlindTlsRelayServer::new(config).unwrap_or_else(|e| panic!("server: {e}"));
    assert_eq!(server.route_count().await, 1);

    server
        .reconcile_wildcard_preview_routes_from_state_dir(
            &std::env::temp_dir().join("srx-relay-no-preview-state"),
            "preview.example.test",
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            1,
            &BTreeSet::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("reconcile: {e}"));
    assert_eq!(server.route_count().await, 1);
}

#[test]
fn config_routes_reject_unsafe_targets_and_names() {
    let base = read_deploy("relay/srx-relay.toml");
    let loopback: SocketAddr = "127.0.0.1:9443".parse().unwrap_or_else(|e| panic!("{e}"));
    for route in [
        format!("\"{ROUTE}\" = \"169.254.169.254:80\""),
        format!("\"{ROUTE}\" = \"0.0.0.0:9443\""),
        format!("\"{ROUTE}\" = \"127.0.0.1:0\""),
        format!("\"{ROUTE}\" = \"backend.example.test:443\""),
        format!("\"Relay.Example.test\" = \"{loopback}\""),
        format!("\"10.0.0.1\" = \"{loopback}\""),
    ] {
        assert!(
            RelayConfig::parse_toml(&format!("{base}\n{route}\n")).is_err(),
            "accepted {route}"
        );
    }
}
