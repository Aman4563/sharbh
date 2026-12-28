#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! CLI integration tests for Rings Phase 2B (`srx doctor --bundle --redact` and onboarding mode flags).

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

const SRX_BIN: &str = env!("CARGO_BIN_EXE_srx");
const MAX_DOCTOR_BUNDLE_BYTES: usize = 4 * 1024 * 1024;
static SEQ: AtomicU64 = AtomicU64::new(0);

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

struct TempDirGuard {
    path: PathBuf,
}

impl TempDirGuard {
    fn new(tag: &str) -> TestResult<Self> {
        let seq = SEQ.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("srx-rings-p2b-{tag}-{}-{seq}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path)?;
        Ok(Self { path })
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn doctor_bundle_redact_stdout_and_file_metadata_only() -> TestResult {
    let dir = TempDirGuard::new("bundle")?;
    let stdout_out = Command::new(SRX_BIN)
        .args(["doctor", "--bundle", "--redact", "--state-dir"])
        .arg(&dir.path)
        .output()?;
    assert!(
        stdout_out.status.success(),
        "doctor --bundle --redact failed: {}",
        String::from_utf8_lossy(&stdout_out.stderr)
    );
    assert!(stdout_out.stdout.len() < MAX_DOCTOR_BUNDLE_BYTES);
    let text = String::from_utf8(stdout_out.stdout)?;
    assert!(!text.contains(&*dir.path.to_string_lossy()));
    if let Ok(home) = std::env::var("HOME")
        && !home.is_empty()
    {
        assert!(!text.contains(&home), "bundle leaked HOME path");
    }
    let parsed: serde_json::Value = serde_json::from_str(&text)?;
    assert_eq!(parsed["schema"], "sharbh.doctor-bundle/v1");
    assert_eq!(parsed["redacted"], true);
    assert!(
        parsed["state_dir_sha256"]
            .as_str()
            .is_some_and(|s| s.len() == 64)
    );
    assert!(
        parsed["workspace_sha256"]
            .as_str()
            .is_some_and(|s| s.len() == 64)
    );

    let out_file = dir.path.join("bundle.json");
    let file_out = Command::new(SRX_BIN)
        .args(["doctor", "--bundle", "--redact", "--state-dir"])
        .arg(&dir.path)
        .arg("--out")
        .arg(&out_file)
        .output()?;
    assert!(
        file_out.status.success(),
        "doctor --bundle --redact --out failed: {}",
        String::from_utf8_lossy(&file_out.stderr)
    );
    let bytes = fs::read(&out_file)?;
    assert!(bytes.len() < MAX_DOCTOR_BUNDLE_BYTES);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = fs::metadata(&out_file)?.permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "bundle file mode must be 0600, got {mode:o}");
    }
    let file_parsed: serde_json::Value = serde_json::from_slice(&bytes)?;
    assert_eq!(file_parsed["schema"], "sharbh.doctor-bundle/v1");
    assert_eq!(file_parsed["redacted"], true);
    Ok(())
}

#[test]
fn doctor_bundle_without_redact_fails_closed() -> TestResult {
    let out = Command::new(SRX_BIN)
        .args(["doctor", "--bundle"])
        .output()?;
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("--redact"), "unexpected stderr: {stderr}");
    Ok(())
}

#[cfg(unix)]
#[test]
fn doctor_bundle_refuses_symlink_out() -> TestResult {
    let dir = TempDirGuard::new("symlink")?;
    let real = dir.path.join("real.json");
    fs::write(&real, b"{}")?;
    let link = dir.path.join("link.json");
    std::os::unix::fs::symlink(&real, &link)?;

    let out = Command::new(SRX_BIN)
        .args(["doctor", "--bundle", "--redact", "--state-dir"])
        .arg(&dir.path)
        .arg("--out")
        .arg(&link)
        .output()?;
    assert!(!out.status.success(), "must refuse symlink --out target");
    Ok(())
}

#[test]
fn onboarding_mode_flags_and_airgap_fail_closed() -> TestResult {
    let dir = TempDirGuard::new("mode")?;

    let conflict = Command::new(SRX_BIN)
        .args(["--cloud", "--offline"])
        .output()?;
    assert!(!conflict.status.success());

    let airgap_cloud = Command::new(SRX_BIN)
        .env("SRX_AIRGAP", "1")
        .args(["--cloud"])
        .output()?;
    assert!(!airgap_cloud.status.success());
    assert!(
        String::from_utf8_lossy(&airgap_cloud.stderr).contains("SRX_AIRGAP"),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&airgap_cloud.stderr)
    );

    let ci_missing = Command::new(SRX_BIN)
        .env("CI", "true")
        .env_remove("SRX_AIRGAP")
        .args(["--save-default"])
        .output()?;
    assert!(!ci_missing.status.success());

    let saved = Command::new(SRX_BIN)
        .env_remove("SRX_AIRGAP")
        .args(["--offline", "--save-default", "--state-dir"])
        .arg(&dir.path)
        .output()?;
    assert!(
        saved.status.success(),
        "offline --save-default failed: {}",
        String::from_utf8_lossy(&saved.stderr)
    );
    let stdout = String::from_utf8_lossy(&saved.stdout);
    assert!(
        stdout.contains("mode=offline saved=true"),
        "stdout: {stdout}"
    );

    let mode_file = dir.path.join("onboarding-mode.toml");
    let body = fs::read_to_string(&mode_file)?;
    assert!(body.contains("mode = \"offline\""));
    assert!(body.contains("egress = \"AirgapLocal\""));

    let noninteractive = Command::new(SRX_BIN)
        .env("SRX_NONINTERACTIVE", "1")
        .env_remove("SRX_AIRGAP")
        .env_remove("CI")
        .args(["--save-default"])
        .output()?;
    assert!(!noninteractive.status.success());
    Ok(())
}
