#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration test verifying `srx web` delegates out-of-process to sibling `srx-web`.

use std::process::Command;

#[test]
fn web_pair_ticket_delegates_to_sibling_srx_web() -> Result<(), Box<dyn std::error::Error>> {
    let out = Command::new(env!("CARGO_BIN_EXE_srx"))
        .args(["web", "pair-ticket", "--ttl-secs", "120", "--json"])
        .output()?;
    assert!(
        out.status.success(),
        "srx web pair-ticket failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let parsed: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert!(
        parsed.get("expires_ns").is_some(),
        "missing expires_ns: {parsed}"
    );
    assert!(
        parsed.get("intended_surface").is_some(),
        "missing intended_surface: {parsed}"
    );
    Ok(())
}
