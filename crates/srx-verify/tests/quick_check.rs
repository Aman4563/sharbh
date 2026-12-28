//! Confined Quick Check skip and Makefile execution proofs.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-verify-qc-{tag}-{nanos}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    dir
}

fn verify_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_srx-verify"))
}

#[test]
fn quick_check_skip_file_returns_success() {
    let dir = temp_dir("skip");
    fs::write(dir.join("Makefile"), "check:\n\ttrue\n").ok();
    let skip = dir.join("skip-verify");
    fs::write(&skip, "1\n").ok();
    let out = Command::new(verify_bin())
        .args([
            "quick-check",
            "--workspace",
            dir.to_str().unwrap_or("."),
            "--skip-file",
            skip.to_str().unwrap_or("skip-verify"),
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx-verify: {e}"));
    assert!(
        out.status.success(),
        "skip-file should exit 0: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"skipped\":true") || stdout.contains("\"skipped\": true"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn quick_check_makefile_runs_under_confinement() {
    let dir = temp_dir("make");
    fs::write(dir.join("Makefile"), "check:\n\ttrue\n").ok();
    let out = Command::new(verify_bin())
        .args([
            "quick-check",
            "--workspace",
            dir.to_str().unwrap_or("."),
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx-verify: {e}"));
    assert!(
        out.status.success(),
        "confined makefile check failed: stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = fs::remove_dir_all(&dir);
}
