#![cfg(all(unix, feature = "proxy"))]
#![forbid(unsafe_code)]

//! A serving `srx-proxy` must not survive the parent that `--parent-pid` names.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Stands in for `srxd`. It removes the worker and the config on a failed assert.
struct Fixture {
    parent: Child,
    worker: u32,
    cfg_path: std::path::PathBuf,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = self.parent.kill();
        let _ = self.parent.wait();
        if is_alive(self.worker) {
            let _ = Command::new("kill")
                .args(["-KILL", &self.worker.to_string()])
                .status();
        }
        let _ = std::fs::remove_file(&self.cfg_path);
    }
}

fn is_alive(pid: u32) -> bool {
    let out = Command::new("ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .unwrap_or_else(|e| panic!("run ps: {e}"));
    let stat = String::from_utf8_lossy(&out.stdout);
    let stat = stat.trim();
    !stat.is_empty() && !stat.starts_with('Z')
}

#[test]
fn serving_proxy_exits_when_its_parent_is_killed() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let cfg_path = std::env::temp_dir().join(format!(
        "srx-proxy-orphan-{}-{nanos}.json",
        std::process::id()
    ));
    let cfg = serde_json::json!({
        "proxy": {
            "session_id": srx_proto::SessionId([1u8; 16]),
            "mode": srx_sandbox::ProxyMode::ScopedReverseProxy,
            "egress_tier": srx_proto::EgressTier::InternetRelay,
            "allowlist": [],
            "deny_private_ranges": true,
            "max_body_bytes": 1024,
        },
        "upstream_base_url": "http://127.0.0.1:9",
    });
    std::fs::write(&cfg_path, cfg.to_string()).unwrap_or_else(|e| panic!("write cfg: {e}"));
    let pubkey: String = ed25519_dalek::SigningKey::from_bytes(&[0x33u8; 32])
        .verifying_key()
        .to_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();

    // The shell starts the worker, then becomes `sleep` with the same PID.
    let mut parent = Command::new("sh")
        .args([
            "-c",
            r#"bin=$1; shift; "$bin" "$@" --parent-pid $$ & echo $!; exec sleep 60"#,
            "sh",
            env!("CARGO_BIN_EXE_srx-proxy"),
            "--receipt-pubkey-hex",
            &pubkey,
            "--config-json",
        ])
        .arg(&cfg_path)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn parent: {e}"));
    let stdout = parent.stdout.take().unwrap_or_else(|| panic!("no stdout"));
    let mut fixture = Fixture {
        parent,
        worker: 0,
        cfg_path,
    };

    let mut lines = BufReader::new(stdout).lines();
    let mut listening = false;
    while fixture.worker == 0 || !listening {
        let line = lines
            .next()
            .unwrap_or_else(|| panic!("proxy ended before it listened"))
            .unwrap_or_else(|e| panic!("read: {e}"));
        match line.parse() {
            Ok(pid) => fixture.worker = pid,
            Err(_) => listening |= line.contains("listen_addr"),
        }
    }
    assert!(is_alive(fixture.worker), "proxy must run under its parent");

    fixture
        .parent
        .kill()
        .unwrap_or_else(|e| panic!("kill parent: {e}"));
    let _ = fixture.parent.wait();
    let deadline = Instant::now() + Duration::from_secs(10);
    while is_alive(fixture.worker) {
        assert!(
            Instant::now() < deadline,
            "srx-proxy {} survived its parent",
            fixture.worker
        );
        std::thread::sleep(Duration::from_millis(25));
    }
}
