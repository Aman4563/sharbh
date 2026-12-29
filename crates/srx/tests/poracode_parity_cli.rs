#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Live cross-binary end-to-end tests for Poracode parity CLI entry points.
//!
//! Each test invokes the real `srx` binary, which delegates out-of-process to
//! sibling helper binaries (`srxd`, `srx-mcp`, `srx-oracle`, `srx-relay`,
//! `srx-remote`, `srx-computer`). Tests skip gracefully only when a sibling
//! binary has not yet been built in the same target directory.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

fn srx_bin() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_srx"))
}

fn find_sibling_bin(name: &str) -> Option<PathBuf> {
    let dir = srx_bin().parent()?;
    let candidate = dir.join(name);
    if candidate.is_file() {
        return Some(candidate);
    }
    let parent_candidate = dir.parent()?.join(name);
    if parent_candidate.is_file() {
        return Some(parent_candidate);
    }
    None
}

fn run_srx(args: &[&str]) -> Result<Output, std::io::Error> {
    Command::new(srx_bin()).args(args).output()
}

fn temp_dir(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = std::env::temp_dir().join(format!("sx-pc-{tag}-{}-{n}-{nanos}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn srx_computer_self_test_and_overlay_demo_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    if find_sibling_bin("srx-computer").is_none() {
        eprintln!("skipping srx_computer test: sibling srx-computer binary not yet built");
        return Ok(());
    }

    let st = run_srx(&["computer", "self-test"])?;
    assert!(
        st.status.success(),
        "srx computer self-test failed: {}",
        String::from_utf8_lossy(&st.stderr)
    );
    let st_out = String::from_utf8_lossy(&st.stdout);
    assert!(
        st_out.contains("overlay=pass"),
        "expected overlay=pass in self-test output, got: {st_out}"
    );

    let demo = run_srx(&["computer", "overlay-demo", "--json"])?;
    assert!(
        demo.status.success(),
        "srx computer overlay-demo --json failed: {}",
        String::from_utf8_lossy(&demo.stderr)
    );
    let parsed: Value = serde_json::from_slice(&demo.stdout)?;
    let anns = parsed["annotations"]
        .as_array()
        .ok_or("overlay-demo JSON missing annotations array")?;
    assert!(!anns.is_empty(), "expected non-empty overlay annotations");
    assert!(
        anns.iter()
            .any(|a| a["kind"].as_str() == Some("RedactedRegion")),
        "expected INV-GUI-10 RedactedRegion mask in overlay-demo output: {parsed}"
    );
    Ok(())
}

#[test]
fn srx_relay_preview_check_enforces_ff003_rules() -> Result<(), Box<dyn std::error::Error>> {
    if find_sibling_bin("srx-relay").is_none() {
        eprintln!("skipping srx_relay preview-check test: sibling srx-relay binary not yet built");
        return Ok(());
    }

    let ok = run_srx(&[
        "relay",
        "preview-check",
        "--zone",
        "preview.example.com",
        "--route",
        "f-0123456789abcdef01234567.preview.example.com=127.0.0.1:8080",
    ])?;
    assert!(
        ok.status.success(),
        "expected valid FF-003 loopback route to pass: {}",
        String::from_utf8_lossy(&ok.stderr)
    );

    let forbidden_ip = run_srx(&[
        "relay",
        "preview-check",
        "--zone",
        "preview.example.com",
        "--route",
        "f-0123456789abcdef01234567.preview.example.com=169.254.169.254:8080",
    ])?;
    assert!(
        !forbidden_ip.status.success(),
        "expected link-local metadata FF-003 route to fail closed"
    );

    let bad_label = run_srx(&[
        "relay",
        "preview-check",
        "--zone",
        "preview.example.com",
        "--route",
        "bad-label.preview.example.com=127.0.0.1:8080",
    ])?;
    assert!(
        !bad_label.status.success(),
        "expected non-opaque FF-003 label to fail closed"
    );
    Ok(())
}

#[test]
fn srx_machine_forward_check_and_env_sync_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    if find_sibling_bin("srx-remote").is_none() {
        eprintln!("skipping srx_machine test: sibling srx-remote binary not yet built");
        return Ok(());
    }

    let future_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_nanos()
        .saturating_add(86_400_000_000_000);
    let cert_not_after = i64::try_from(future_ns).unwrap_or(i64::MAX).to_string();
    let sha_hex = "a".repeat(64);

    let airgap_deny = run_srx(&[
        "machine",
        "forward-check",
        "--host-id",
        "devbox-1",
        "--zone",
        "preview.example.com",
        "--cert-san",
        "*.preview.example.com",
        "--cert-sha256",
        &sha_hex,
        "--cert-not-after-ns",
        &cert_not_after,
        "--port",
        "8080",
        "--json",
    ])?;
    assert!(
        !airgap_deny.status.success(),
        "expected default airgap forward-check to fail closed"
    );

    let lan_ok = run_srx(&[
        "machine",
        "forward-check",
        "--host-id",
        "devbox-1",
        "--zone",
        "preview.example.com",
        "--cert-san",
        "*.preview.example.com",
        "--cert-sha256",
        &sha_hex,
        "--cert-not-after-ns",
        &cert_not_after,
        "--port",
        "8080",
        "--egress",
        "lan",
        "--json",
    ])?;
    assert!(
        lan_ok.status.success(),
        "expected lan forward-check to succeed: {}",
        String::from_utf8_lossy(&lan_ok.stderr)
    );
    let lan_stdout = String::from_utf8_lossy(&lan_ok.stdout);
    assert!(
        !lan_stdout.contains("cookie_token_hex"),
        "forward-check stdout leaked cookie_token_hex: {lan_stdout}"
    );
    let fwd_json: Value = serde_json::from_slice(&lan_ok.stdout)?;
    assert!(
        fwd_json["opaque_label"]
            .as_str()
            .unwrap_or("")
            .starts_with("f-"),
        "expected f- opaque_label prefix, got: {fwd_json}"
    );
    assert!(
        fwd_json["https_origin"]
            .as_str()
            .unwrap_or("")
            .starts_with("https://f-"),
        "expected https://f- origin prefix, got: {fwd_json}"
    );

    // Live cross-binary FF-003 lease lifecycle:
    // forward-check --state-dir -> relay preview-check -> forward-list -> forward-revoke -> forward-list
    let fwd_state = temp_dir("fwd-state")?;
    let fwd_state_str = fwd_state.to_string_lossy().into_owned();
    let issued = run_srx(&[
        "machine",
        "forward-check",
        "--host-id",
        "devbox-1",
        "--zone",
        "preview.example.com",
        "--cert-san",
        "*.preview.example.com",
        "--cert-sha256",
        &sha_hex,
        "--cert-not-after-ns",
        &cert_not_after,
        "--port",
        "8080",
        "--egress",
        "lan",
        "--state-dir",
        &fwd_state_str,
        "--json",
    ])?;
    assert!(
        issued.status.success(),
        "forward-check --state-dir failed: {}",
        String::from_utf8_lossy(&issued.stderr)
    );
    let ij: Value = serde_json::from_slice(&issued.stdout)?;
    assert_eq!(ij["persisted"].as_bool(), Some(true));
    assert_eq!(ij["active_count"].as_u64(), Some(1));
    let uuid_hex = ij["forward_uuid_hex"]
        .as_str()
        .ok_or("missing forward_uuid_hex")?;
    let fqdn = ij["fqdn"].as_str().ok_or("missing fqdn")?;
    let disk_state = std::fs::read_to_string(fwd_state.join("ff003-forwards.json"))?;
    assert!(
        !disk_state.contains("cookie_token_hex"),
        "persisted ff003-forwards.json leaked raw cookie_token_hex!"
    );

    if find_sibling_bin("srx-relay").is_some() {
        let route_arg = format!("{fqdn}=127.0.0.1:8080");
        let relay_ok = run_srx(&[
            "relay",
            "preview-check",
            "--zone",
            "preview.example.com",
            "--route",
            &route_arg,
        ])?;
        assert!(
            relay_ok.status.success(),
            "srx relay preview-check rejected FQDN issued by srx-remote: {}",
            String::from_utf8_lossy(&relay_ok.stderr)
        );
        let relay_state_ok = run_srx(&[
            "relay",
            "preview-check",
            "--zone",
            "preview.example.com",
            "--state-dir",
            &fwd_state_str,
        ])?;
        assert!(
            relay_state_ok.status.success(),
            "srx relay preview-check --state-dir failed: {}",
            String::from_utf8_lossy(&relay_state_ok.stderr)
        );
        let relay_state_out = String::from_utf8_lossy(&relay_state_ok.stdout);
        assert!(
            relay_state_out.contains("preview_routes=1"),
            "expected preview_routes=1 from --state-dir, got: {relay_state_out}"
        );
    }

    let list1 = run_srx(&[
        "machine",
        "forward-list",
        "--state-dir",
        &fwd_state_str,
        "--json",
    ])?;
    assert!(
        list1.status.success(),
        "forward-list 1 failed: {}",
        String::from_utf8_lossy(&list1.stderr)
    );
    let lj1: Value = serde_json::from_slice(&list1.stdout)?;
    assert_eq!(lj1["active_count"].as_u64(), Some(1));

    let rev = run_srx(&[
        "machine",
        "forward-revoke",
        "--state-dir",
        &fwd_state_str,
        "--id",
        uuid_hex,
        "--json",
    ])?;
    assert!(
        rev.status.success(),
        "forward-revoke failed: {}",
        String::from_utf8_lossy(&rev.stderr)
    );
    let rj: Value = serde_json::from_slice(&rev.stdout)?;
    assert_eq!(rj["revoked"].as_bool(), Some(true));
    assert_eq!(rj["remaining_count"].as_u64(), Some(0));

    let list2 = run_srx(&[
        "machine",
        "forward-list",
        "--state-dir",
        &fwd_state_str,
        "--json",
    ])?;
    assert!(
        list2.status.success(),
        "forward-list 2 failed: {}",
        String::from_utf8_lossy(&list2.stderr)
    );
    let lj2: Value = serde_json::from_slice(&list2.stdout)?;
    assert_eq!(lj2["active_count"].as_u64(), Some(0));

    if find_sibling_bin("srx-relay").is_some() {
        let relay_empty = run_srx(&[
            "relay",
            "preview-check",
            "--zone",
            "preview.example.com",
            "--state-dir",
            &fwd_state_str,
        ])?;
        assert!(
            relay_empty.status.success(),
            "srx relay preview-check after revoke failed: {}",
            String::from_utf8_lossy(&relay_empty.stderr)
        );
        let relay_empty_out = String::from_utf8_lossy(&relay_empty.stdout);
        assert!(
            relay_empty_out.contains("preview_routes=0"),
            "expected preview_routes=0 after revoke, got: {relay_empty_out}"
        );
    }
    let _ = std::fs::remove_dir_all(&fwd_state);

    let env_ok = run_srx(&[
        "machine",
        "env-sync",
        "user@example.test",
        "--allow",
        "APP_ENV",
        "--set",
        "APP_ENV=staging",
        "--json",
    ])?;
    assert!(
        env_ok.status.success(),
        "expected safe env-sync dry-run to succeed: {}",
        String::from_utf8_lossy(&env_ok.stderr)
    );
    let _env_json: Value = serde_json::from_slice(&env_ok.stdout)?;

    // Multi-run persistent --state-dir cycle: apply add -> dry-run update -> apply --allow-remove unset.
    let env_state = temp_dir("env-state")?;
    let env_state_str = env_state.to_string_lossy().into_owned();
    let e1 = run_srx(&[
        "machine",
        "env-sync",
        "user@example.test",
        "--state-dir",
        &env_state_str,
        "--allow",
        "APP_ENV",
        "--set",
        "APP_ENV=staging",
        "--apply",
        "--json",
    ])?;
    assert!(
        e1.status.success(),
        "env-sync apply 1 failed: {}",
        String::from_utf8_lossy(&e1.stderr)
    );
    let j1: Value = serde_json::from_slice(&e1.stdout)?;
    assert_eq!(j1["added"].as_u64(), Some(1));
    assert_eq!(j1["persisted"].as_bool(), Some(true));

    let el1 = run_srx(&[
        "machine",
        "env-list",
        "--state-dir",
        &env_state_str,
        "--json",
    ])?;
    assert!(
        el1.status.success(),
        "env-list 1 failed: {}",
        String::from_utf8_lossy(&el1.stderr)
    );
    let elj1: Value = serde_json::from_slice(&el1.stdout)?;
    assert_eq!(elj1["target_count"].as_u64(), Some(1));
    assert_eq!(elj1["targets"][0]["keys"], serde_json::json!(["APP_ENV"]));
    assert!(
        !String::from_utf8_lossy(&el1.stdout).contains("staging"),
        "env-list leaked raw env value"
    );

    let e2 = run_srx(&[
        "machine",
        "env-sync",
        "user@example.test",
        "--state-dir",
        &env_state_str,
        "--allow",
        "APP_ENV",
        "--set",
        "APP_ENV=prod",
        "--json",
    ])?;
    assert!(
        e2.status.success(),
        "env-sync dry-run 2 failed: {}",
        String::from_utf8_lossy(&e2.stderr)
    );
    let j2: Value = serde_json::from_slice(&e2.stdout)?;
    assert_eq!(j2["updated"].as_u64(), Some(1));
    assert_eq!(j2["persisted"].as_bool(), Some(false));
    assert_eq!(j2["base_digest_hex"], j1["target_digest_hex"]);

    let e3 = run_srx(&[
        "machine",
        "env-sync",
        "user@example.test",
        "--state-dir",
        &env_state_str,
        "--allow",
        "APP_ENV",
        "--allow-remove",
        "--apply",
        "--json",
    ])?;
    assert!(
        e3.status.success(),
        "env-sync apply --allow-remove 3 failed: {}",
        String::from_utf8_lossy(&e3.stderr)
    );
    let j3: Value = serde_json::from_slice(&e3.stdout)?;
    assert_eq!(j3["removed"].as_u64(), Some(1));
    assert_eq!(j3["persisted"].as_bool(), Some(true));
    assert!(
        j3["posix_exports"]
            .as_str()
            .unwrap_or("")
            .contains("unset APP_ENV")
    );

    let ec = run_srx(&[
        "machine",
        "env-clear",
        "user@example.test",
        "--state-dir",
        &env_state_str,
        "--json",
    ])?;
    assert!(
        ec.status.success(),
        "env-clear failed: {}",
        String::from_utf8_lossy(&ec.stderr)
    );
    let ecj: Value = serde_json::from_slice(&ec.stdout)?;
    assert_eq!(ecj["cleared"].as_bool(), Some(true));
    assert_eq!(ecj["remaining_targets"].as_u64(), Some(0));

    let el2 = run_srx(&[
        "machine",
        "env-list",
        "--state-dir",
        &env_state_str,
        "--json",
    ])?;
    let _ = std::fs::remove_dir_all(&env_state);
    assert!(
        el2.status.success(),
        "env-list 2 failed: {}",
        String::from_utf8_lossy(&el2.stderr)
    );
    let elj2: Value = serde_json::from_slice(&el2.stdout)?;
    assert_eq!(elj2["target_count"].as_u64(), Some(0));

    let env_deny = run_srx(&[
        "machine",
        "env-sync",
        "user@example.test",
        "--allow",
        "AWS_SECRET_ACCESS_KEY",
        "--set",
        "AWS_SECRET_ACCESS_KEY=secret",
        "--json",
    ])?;
    assert!(
        !env_deny.status.success(),
        "expected secret env key in env-sync to fail closed"
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn srx_verify_experiment_runs_parallel_blind_oracle_arms() -> Result<(), Box<dyn std::error::Error>>
{
    let Some(oracle_bin) = find_sibling_bin("srx-oracle") else {
        eprintln!("skipping srx_verify_experiment test: sibling srx-oracle binary not yet built");
        return Ok(());
    };

    let exp_dir = temp_dir("exp")?;
    let arm_a = exp_dir.join("arm-pass");
    let arm_b = exp_dir.join("arm-fail");
    std::fs::create_dir_all(&arm_a)?;
    std::fs::create_dir_all(&arm_b)?;
    std::fs::write(arm_a.join("pass.flag"), b"ok\n")?;
    let db_path = exp_dir.join("oracle.sqlite");
    let db_str = db_path.to_string_lossy().into_owned();
    let arm_a_arg = format!("arm-pass={}", arm_a.display());
    let arm_b_arg = format!("arm-fail={}", arm_b.display());

    let init = Command::new(&oracle_bin)
        .args([
            "init-budget",
            "--db",
            &db_str,
            "--suite",
            "exp-parity",
            "--max-probes",
            "8",
        ])
        .output()?;
    assert!(
        init.status.success(),
        "srx-oracle init-budget failed: {}",
        String::from_utf8_lossy(&init.stderr)
    );

    let out = run_srx(&[
        "verify",
        "experiment",
        "--db",
        &db_str,
        "--suite",
        "exp-parity",
        "--arm",
        &arm_a_arg,
        "--arm",
        &arm_b_arg,
        "--cmd",
        "/bin/sh",
        "--arg",
        "-c",
        "--arg",
        "test -f pass.flag",
        "--json",
    ])?;
    let _ = std::fs::remove_dir_all(&exp_dir);
    assert!(
        out.status.success(),
        "srx verify experiment failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let parsed: Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(parsed["winner_arm_id"].as_str(), Some("arm-pass"));
    let evals = parsed["evaluations"]
        .as_array()
        .ok_or("experiment JSON missing evaluations array")?;
    assert_eq!(evals.len(), 2, "expected 2 arm evaluations: {parsed}");
    let pass_eval = evals
        .iter()
        .find(|e| e["arm_id"].as_str() == Some("arm-pass"))
        .ok_or("missing arm-pass evaluation")?;
    let fail_eval = evals
        .iter()
        .find(|e| e["arm_id"].as_str() == Some("arm-fail"))
        .ok_or("missing arm-fail evaluation")?;
    assert_eq!(pass_eval["verdict"].as_str(), Some("Pass"));
    assert_ne!(fail_eval["verdict"].as_str(), Some("Pass"));
    Ok(())
}

#[cfg(unix)]
mod unix_mcp_live_tests {
    use super::{find_sibling_bin, run_srx, srx_bin, temp_dir};
    use serde_json::Value;
    use std::io::Write;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    fn run_app_control_ndjson(
        args: &[&str],
        requests: &[&str],
    ) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
        let mut child = Command::new(srx_bin())
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        {
            let stdin = child
                .stdin
                .as_mut()
                .ok_or("failed to open child stdin pipe")?;
            for line in requests {
                stdin.write_all(line.as_bytes())?;
                stdin.write_all(b"\n")?;
            }
            stdin.flush()?;
        }
        let out = child.wait_with_output()?;
        assert!(
            out.status.success(),
            "srx {:?} exited with {}: {}",
            args,
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8(out.stdout)?;
        let mut responses = Vec::new();
        for line in stdout.lines().filter(|l| !l.trim().is_empty()) {
            responses.push(serde_json::from_str::<Value>(line)?);
        }
        Ok(responses)
    }

    fn is_denied_response(resp: &Value) -> bool {
        resp.get("error").is_some()
            || resp
                .get("result")
                .and_then(|r| r.get("isError"))
                .and_then(Value::as_bool)
                == Some(true)
    }

    #[test]
    fn srx_mcp_app_control_live_srxd_and_fail_closed_roundtrip()
    -> Result<(), Box<dyn std::error::Error>> {
        let Some(srxd_bin) = find_sibling_bin("srxd") else {
            eprintln!("skipping srx_mcp_app_control test: sibling srxd binary not yet built");
            return Ok(());
        };
        if find_sibling_bin("srx-mcp").is_none() {
            eprintln!("skipping srx_mcp_app_control test: sibling srx-mcp binary not yet built");
            return Ok(());
        }

        let state_dir = temp_dir("ms")?;
        let work_dir = temp_dir("mw")?;
        let state_str = state_dir.to_string_lossy().into_owned();
        let work_str = work_dir.to_string_lossy().into_owned();

        let mut srxd = Command::new(&srxd_bin)
            .args(["--state-dir", &state_str, "--workspace", &work_str])
            .spawn()?;

        let sock = state_dir.join("client.sock");
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline && !sock.exists() {
            std::thread::sleep(Duration::from_millis(25));
        }
        if !sock.exists() {
            let _ = srxd.kill();
            let _ = srxd.wait();
            let _ = std::fs::remove_dir_all(&state_dir);
            let _ = std::fs::remove_dir_all(&work_dir);
            return Err("srxd did not bind client.sock within 5s".into());
        }

        // 1. Default airgap mode must fail closed on tools/call via Cedar inv-5a.
        let airgap_resps = run_app_control_ndjson(
            &["mcp", "app-control", "--state-dir", &state_str],
            &[
                r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
                r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"srx.session.list","arguments":{}}}"#,
            ],
        )?;
        let airgap_call = airgap_resps
            .iter()
            .find(|r| r["id"].as_u64() == Some(2))
            .ok_or("missing airgap tools/call response")?;
        assert!(
            is_denied_response(airgap_call),
            "expected airgap default to deny tools/call, got: {airgap_call}"
        );
        let airgap_text = airgap_call.to_string().to_ascii_lowercase();
        assert!(
            airgap_text.contains("inv-5a") || airgap_text.contains("denied"),
            "expected Cedar inv-5a or denied message in airgap response, got: {airgap_call}"
        );

        // 2. Plan mode with explicit --egress lan hits live srxd RPC for read-only calls
        //    and denies mutating srx.session.create without approval.
        let lan_resps = run_app_control_ndjson(
            &[
                "mcp",
                "app-control",
                "--mode",
                "plan",
                "--egress",
                "lan",
                "--state-dir",
                &state_str,
            ],
            &[
                r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
                r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#,
                r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"srx.session.list","arguments":{}}}"#,
                r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"srx.worktree.list","arguments":{}}}"#,
                r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"srx.session.create","arguments":{"name":"blocked-in-plan"}}}"#,
            ],
        )?;
        assert_eq!(
            lan_resps.len(),
            5,
            "expected 5 NDJSON responses: {lan_resps:?}"
        );

        let init = &lan_resps[0];
        assert!(init.get("error").is_none(), "initialize failed: {init}");
        assert!(
            init["result"]["serverInfo"].is_object(),
            "expected serverInfo in initialize result: {init}"
        );

        let list = &lan_resps[1];
        let tools = list["result"]["tools"]
            .as_array()
            .ok_or("tools/list missing tools array")?;
        assert!(
            tools
                .iter()
                .any(|t| t["name"].as_str() == Some("srx.session.list")),
            "tools/list missing srx.session.list"
        );
        assert!(
            tools
                .iter()
                .any(|t| t["name"].as_str() == Some("srx.worktree.list")),
            "tools/list missing srx.worktree.list"
        );

        let sess_list = &lan_resps[2];
        assert!(
            !is_denied_response(sess_list),
            "expected live srx.session.list to succeed in plan+lan: {sess_list}"
        );
        let wt_list = &lan_resps[3];
        assert!(
            !is_denied_response(wt_list),
            "expected live srx.worktree.list to succeed in plan+lan: {wt_list}"
        );
        let sess_create = &lan_resps[4];
        assert!(
            is_denied_response(sess_create),
            "expected mutating srx.session.create to be denied in plan mode: {sess_create}"
        );

        let _ = run_srx(&["daemon", "stop", "--state-dir", &state_str]);
        let _ = srxd.wait();
        let _ = std::fs::remove_dir_all(&state_dir);
        let _ = std::fs::remove_dir_all(&work_dir);
        Ok(())
    }
}
