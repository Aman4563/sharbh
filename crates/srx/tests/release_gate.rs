#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Checkpoint `0F` release gate: the CLI refuses `DarkFactory` with a clear message (#1478).

use std::error::Error;
use std::process::Command;

fn assert_refused(args: &[&str]) -> Result<(), Box<dyn Error>> {
    let home = std::env::temp_dir().join(format!("srx-release-gate-{}", std::process::id()));
    std::fs::create_dir_all(&home)?;
    let output = Command::new(env!("CARGO_BIN_EXE_srx"))
        .args(args)
        .env("HOME", &home)
        .current_dir(&home)
        .stdin(std::process::Stdio::null())
        .output()?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{args:?} must fail");
    assert!(
        stderr.contains("DarkFactory autonomy is locked until checkpoint 0F"),
        "{args:?}: {stderr}"
    );
    Ok(())
}

#[test]
fn mode_dark_factory_is_refused() -> Result<(), Box<dyn Error>> {
    for spelling in ["dark-factory", "DarkFactory", "dark_factory"] {
        assert_refused(&["--mode", spelling])?;
        assert_refused(&["--mode", spelling, "-p", "hello"])?;
    }
    Ok(())
}

#[test]
fn policy_probe_autonomy_dark_factory_is_refused() -> Result<(), Box<dyn Error>> {
    assert_refused(&["policy", "test", "ReadFile", "--autonomy", "DarkFactory"])
}
