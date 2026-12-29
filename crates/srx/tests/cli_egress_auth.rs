//! Integration tests for `srx config set egress` and `srx auth login` secret handling.

use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn config_set_egress_persists_and_config_show_reflects_it() {
    let dir = std::env::temp_dir().join(format!("srx-cli-egress-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(std::fs::create_dir_all(&dir).is_ok());
    let cfg = dir.join("config.toml");
    assert!(std::fs::write(&cfg, "# operator note\n[llm]\nkv_quant = \"q8_0\"\n").is_ok());

    let bin = env!("CARGO_BIN_EXE_srx");
    let set_cloud = Command::new(bin)
        .args(["config", "set", "egress", "cloud-proxy", "--config"])
        .arg(&cfg)
        .output()
        .unwrap_or_else(|e| panic!("run config set cloud-proxy: {e}"));
    assert!(
        set_cloud.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&set_cloud.stderr)
    );
    let body = std::fs::read_to_string(&cfg).unwrap_or_else(|e| panic!("read cfg: {e}"));
    assert!(body.contains("# operator note"));
    assert!(body.contains("kv_quant = \"q8_0\""));

    let show_cloud = Command::new(bin)
        .args(["config", "show", "--config"])
        .arg(&cfg)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("run config show: {e}"));
    assert!(show_cloud.status.success());
    let val_cloud: serde_json::Value =
        serde_json::from_slice(&show_cloud.stdout).unwrap_or_else(|e| panic!("parse json: {e}"));
    assert_eq!(val_cloud["egress"], serde_json::json!(2));

    let set_local = Command::new(bin)
        .args(["config", "set", "egress", "airgap-local", "--config"])
        .arg(&cfg)
        .output()
        .unwrap_or_else(|e| panic!("run config set airgap-local: {e}"));
    assert!(set_local.status.success());
    let show_local = Command::new(bin)
        .args(["config", "show", "--config"])
        .arg(&cfg)
        .arg("--json")
        .output()
        .unwrap_or_else(|e| panic!("run config show local: {e}"));
    assert!(show_local.status.success());
    let val_local: serde_json::Value =
        serde_json::from_slice(&show_local.stdout).unwrap_or_else(|e| panic!("parse json: {e}"));
    assert_eq!(val_local["egress"], serde_json::json!(0));

    let bad = Command::new(bin)
        .args(["config", "set", "egress", "open-internet", "--config"])
        .arg(&cfg)
        .output()
        .unwrap_or_else(|e| panic!("run bad egress: {e}"));
    assert!(!bad.status.success());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn auth_login_rejects_raw_secret_and_noninteractive_without_secret_stdin() {
    let bin = env!("CARGO_BIN_EXE_srx");
    let raw_key = Command::new(bin)
        .args(["auth", "login", "openai", "--keyring-ref", "sk-raw-secret"])
        .output()
        .unwrap_or_else(|e| panic!("run raw ref: {e}"));
    assert!(!raw_key.status.success());

    let non_tty = Command::new(bin)
        .args(["auth", "login", "openai"])
        .stdin(Stdio::null())
        .output()
        .unwrap_or_else(|e| panic!("run non-tty auth login: {e}"));
    assert!(!non_tty.status.success());
    assert!(
        String::from_utf8_lossy(&non_tty.stderr).contains("--secret-stdin"),
        "expected guidance to use --secret-stdin, got: {}",
        String::from_utf8_lossy(&non_tty.stderr)
    );

    let mut empty_stdin = Command::new(bin)
        .args(["auth", "login", "openai", "--secret-stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn empty stdin: {e}"));
    if let Some(mut stdin) = empty_stdin.stdin.take() {
        let _ = stdin.write_all(b"\n");
    }
    let out = empty_stdin
        .wait_with_output()
        .unwrap_or_else(|e| panic!("wait empty stdin: {e}"));
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("must not be empty"));
}

#[cfg(unix)]
#[test]
fn headless_prompt_autostarts_srxd_without_accepted_stub() {
    struct DaemonCleanup {
        bin: std::path::PathBuf,
        dir: std::path::PathBuf,
    }

    impl Drop for DaemonCleanup {
        fn drop(&mut self) {
            let _ = Command::new(&self.bin)
                .args(["daemon", "stop", "--state-dir"])
                .arg(&self.dir)
                .output();
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    let bin = std::path::Path::new(env!("CARGO_BIN_EXE_srx"));
    let Some(srxd_bin) = bin.parent().map(|d| d.join("srxd")).filter(|p| p.is_file()) else {
        return;
    };
    let dir = std::env::temp_dir().join(format!("srx-cli-autostart-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(std::fs::create_dir_all(&dir).is_ok());
    let _cleanup = DaemonCleanup {
        bin: bin.to_path_buf(),
        dir: dir.clone(),
    };

    let out = Command::new(bin)
        .args(["-p", "/btw status", "--state-dir"])
        .arg(&dir)
        .args(["--output-format", "json"])
        .env("SRX_AIRGAP", "1")
        .env("SRXD_BIN", &srxd_bin)
        .output()
        .unwrap_or_else(|e| panic!("run srx -p autostart: {e}"));

    assert!(
        out.status.success(),
        "srx -p failed: stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let val: serde_json::Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("parse json: {e}"));
    assert_eq!(val["daemon_connected"], true, "{val}");
    assert_eq!(val["status"], "completed", "{val}");
    let text = val["assistant_text"].as_str().unwrap_or_default();
    assert!(!text.is_empty(), "empty assistant_text: {val}");
    assert!(
        !text.contains("Accepted prompt"),
        "unexpected stub output: {text}"
    );
}
