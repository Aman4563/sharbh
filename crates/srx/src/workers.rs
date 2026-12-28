//! Out-of-process `srx-index`, `srx-verify`, and `srx-relay` CLI subcommands over `srxd` RPC.

use crate::client::rpc_call_empty;
use crate::{default_state_dir, print_or_json};
use clap::Subcommand;
use srx_proto::{
    CMD_INDEX_STATUS, CMD_RELAY_PROBE, CMD_RELAY_STATUS, CMD_VERIFY_SELF_TEST, CMD_VERIFY_STATUS,
    IndexStatusResp, RelayProbeResp, RelayStatusResp, SocketPlane, VerifySelfTestResp,
    VerifyStatusResp,
};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode};

#[derive(Debug, Subcommand)]
pub enum IndexAction {
    /// Query status of the out-of-process srx-index worker via srxd.
    Status {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Serve the pure-Rust LSP 3.18 server over stdin/stdout via srx-index.
    LspServe,
    /// Inspect a binary .scip index file via srx-index.
    ScipInspect {
        #[arg(long)]
        file: PathBuf,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum VerifyAction {
    /// Query status of the out-of-process srx-verify worker via srxd.
    Status {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Run the out-of-process srx-verify self-test via srxd.
    SelfTest {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Run the offline 4-layer security containment proof (`sharbh.attack-proof/v1`).
    Drill(Box<crate::drill::VerifyDrillArgs>),
    /// Verify an offline V-INV-21 in-toto v1 + DSSE PR receipt.
    PrReceipt(Box<crate::audit::VerifyPrReceiptArgs>),
}

#[derive(Debug, Subcommand)]
pub enum RelayAction {
    /// Query status of the out-of-process srx-relay worker via srxd.
    Status {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Probe the out-of-process srx-relay bridge via srxd.
    Probe {
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Verify HTTP/3 and WebTransport framing via srx-relay.
    H3Check {
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum ProtocolsAction {
    /// Probe installed out-of-process protocol helper binaries.
    Status {
        #[arg(long)]
        json: bool,
    },
    /// Run live self-checks across all protocol helper binaries.
    Check {
        #[arg(long)]
        json: bool,
        #[arg(long)]
        require_all: bool,
    },
    /// Serve A2A v1.0 JSON-RPC tasks over stdin/stdout via srx-agent.
    A2aServe,
    /// Verify AG-UI SSE framing and secret scrubbing via srx-agent.
    AgUiCheck {
        #[arg(long)]
        json: bool,
    },
    /// Verify DAP framing and eval guards via srx-debug-worker.
    DapCheck {
        #[arg(long)]
        json: bool,
    },
    /// Verify HTTP/3 and WebTransport framing via srx-relay.
    H3Check {
        #[arg(long)]
        json: bool,
    },
    /// Verify MCP Apps ui:// HTML frame and bridge checks via srx-webview.
    McpUiCheck,
}

const PROTOCOL_HELPER_BINS: &[&str] = &[
    "srx-index",
    "srx-agent",
    "srx-debug-worker",
    "srx-relay",
    "srx-webview",
    "srx-mcp",
    "srx-wasm",
];

fn validate_cli_path_arg(path: &Path, label: &str) -> Result<String, String> {
    let raw = path.to_string_lossy();
    if raw.trim().is_empty() || raw.trim() != raw {
        return Err(format!("{label} must be a non-empty trimmed path"));
    }
    if raw.chars().any(srx_proto::is_invisible_or_control) {
        return Err(format!("{label} contains control or invisible characters"));
    }
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(format!("{label} must not contain parent traversal"));
    }
    Ok(raw.into_owned())
}

fn exec_sibling_helper(bin_name: &str, args: &[String]) -> Result<ExitCode, String> {
    let bin = srx_sys::resolve_helper_bin(bin_name)
        .ok_or_else(|| format!("helper binary '{bin_name}' not found next to srx"))?;
    let status = Command::new(&bin)
        .args(args)
        .status()
        .map_err(|e| format!("failed to launch '{bin_name}': {e}"))?;
    if status.success() {
        return Ok(ExitCode::SUCCESS);
    }
    let code = status
        .code()
        .and_then(|c| u8::try_from(c).ok())
        .unwrap_or(1);
    Ok(ExitCode::from(code))
}

fn collect_protocol_helper_status() -> serde_json::Value {
    let mut helpers = serde_json::Map::new();
    let mut available = 0usize;
    for &name in PROTOCOL_HELPER_BINS {
        let found = srx_sys::resolve_helper_bin(name).is_some();
        if found {
            available = available.saturating_add(1);
        }
        helpers.insert(name.to_owned(), serde_json::Value::Bool(found));
    }
    serde_json::json!({
        "helpers": helpers,
        "available": available,
        "total": PROTOCOL_HELPER_BINS.len(),
    })
}

fn emit_worker_output<T: serde::Serialize>(
    resp: &T,
    json: bool,
    human: &str,
) -> Result<(), String> {
    let val = serde_json::to_value(resp).map_err(|e| e.to_string())?;
    print_or_json(&val, json, human)
}

pub fn cmd_index(action: IndexAction) -> Result<ExitCode, String> {
    match action {
        IndexAction::Status { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: IndexStatusResp =
                rpc_call_empty(&dir, SocketPlane::Client, CMD_INDEX_STATUS)?;
            let human = format!(
                "srx index status: worker_found={} db_present={} chunks={} vecs={} ({})",
                resp.worker_found, resp.db_present, resp.chunks, resp.vecs, resp.status_line
            );
            emit_worker_output(&resp, json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        IndexAction::LspServe => exec_sibling_helper("srx-index", &["lsp-serve".to_owned()]),
        IndexAction::ScipInspect { file, json } => {
            let safe_path = validate_cli_path_arg(&file, "--file")?;
            let mut args = vec!["scip-inspect".to_owned(), "--file".to_owned(), safe_path];
            if json {
                args.push("--json".to_owned());
            }
            exec_sibling_helper("srx-index", &args)
        }
    }
}

pub fn cmd_verify(action: VerifyAction) -> Result<ExitCode, String> {
    match action {
        VerifyAction::Status { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: VerifyStatusResp =
                rpc_call_empty(&dir, SocketPlane::Client, CMD_VERIFY_STATUS)?;
            let human = format!(
                "srx verify status: worker_found={} version={} cache_db={} advisory_db={}",
                resp.worker_found,
                resp.worker_version.as_deref().unwrap_or("none"),
                resp.cache_db_present,
                resp.advisory_db_present
            );
            emit_worker_output(&resp, json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        VerifyAction::SelfTest { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: VerifySelfTestResp =
                rpc_call_empty(&dir, SocketPlane::Client, CMD_VERIFY_SELF_TEST)?;
            let human = format!(
                "srx verify self-test: ok={} worker_found={} elapsed_ms={} ({})",
                resp.ok, resp.worker_found, resp.elapsed_ms, resp.summary
            );
            emit_worker_output(&resp, json, &human)?;
            Ok(if resp.ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        VerifyAction::Drill(args) => crate::drill::run_verify_drill(*args),
        VerifyAction::PrReceipt(args) => crate::audit::cmd_verify_pr_receipt(*args),
    }
}

pub fn cmd_relay(action: RelayAction) -> Result<ExitCode, String> {
    match action {
        RelayAction::Status { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: RelayStatusResp =
                rpc_call_empty(&dir, SocketPlane::Client, CMD_RELAY_STATUS)?;
            let human = format!(
                "srx relay status: worker_found={} version={} egress={:?} relay_allowed={} paired_devices={}",
                resp.worker_found,
                resp.worker_version.as_deref().unwrap_or("none"),
                resp.egress_tier,
                resp.relay_allowed,
                resp.paired_devices
            );
            emit_worker_output(&resp, json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        RelayAction::Probe { state_dir, json } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: RelayProbeResp = rpc_call_empty(&dir, SocketPlane::Client, CMD_RELAY_PROBE)?;
            let human = format!(
                "srx relay probe: ok={} worker_found={} egress={:?} ({})",
                resp.ok, resp.worker_found, resp.egress_tier, resp.summary
            );
            emit_worker_output(&resp, json, &human)?;
            Ok(if resp.ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        RelayAction::H3Check { json } => {
            let mut args = vec!["h3-check".to_owned()];
            if json {
                args.push("--json".to_owned());
            }
            exec_sibling_helper("srx-relay", &args)
        }
    }
}

fn sanitize_probe_line(raw: &[u8]) -> String {
    let text = String::from_utf8_lossy(raw);
    text.lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("")
        .chars()
        .filter(|c| !srx_proto::is_invisible_or_control(*c))
        .take(200)
        .collect()
}

fn run_protocols_check(json: bool, require_all: bool) -> Result<ExitCode, String> {
    const CHECKS: &[(&str, &str, &[&str])] = &[
        ("ag_ui", "srx-agent", &["ag-ui-check", "--json"]),
        ("dap", "srx-debug-worker", &["--self-test", "--json"]),
        ("h3_wt", "srx-relay", &["h3-check", "--json"]),
        ("mcp_ui", "srx-webview", &["--self-test"]),
    ];
    let mut checks = serde_json::Map::new();
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut missing = 0usize;
    let mut ok = true;

    for &(key, bin_name, probe_args) in CHECKS {
        let Some(bin) = srx_sys::resolve_helper_bin(bin_name) else {
            missing = missing.saturating_add(1);
            if require_all {
                ok = false;
            }
            checks.insert(
                key.to_owned(),
                serde_json::json!({ "status": "missing", "helper": bin_name }),
            );
            continue;
        };
        match Command::new(&bin).args(probe_args).output() {
            Ok(output) if output.status.success() => {
                passed = passed.saturating_add(1);
                checks.insert(
                    key.to_owned(),
                    serde_json::json!({ "status": "pass", "helper": bin_name }),
                );
            }
            Ok(output) => {
                failed = failed.saturating_add(1);
                ok = false;
                let detail = if !output.stderr.is_empty() {
                    sanitize_probe_line(&output.stderr)
                } else {
                    sanitize_probe_line(&output.stdout)
                };
                checks.insert(
                    key.to_owned(),
                    serde_json::json!({ "status": "fail", "helper": bin_name, "detail": detail }),
                );
            }
            Err(err) => {
                failed = failed.saturating_add(1);
                ok = false;
                checks.insert(
                    key.to_owned(),
                    serde_json::json!({
                        "status": "fail",
                        "helper": bin_name,
                        "detail": sanitize_probe_line(err.to_string().as_bytes()),
                    }),
                );
            }
        }
    }

    let val = serde_json::json!({
        "ok": ok,
        "passed": passed,
        "failed": failed,
        "missing": missing,
        "checks": checks,
    });
    let human =
        format!("srx protocols check: ok={ok} passed={passed} failed={failed} missing={missing}");
    print_or_json(&val, json, &human)?;
    Ok(if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

pub fn cmd_protocols(action: ProtocolsAction) -> Result<ExitCode, String> {
    match action {
        ProtocolsAction::Status { json } => {
            let val = collect_protocol_helper_status();
            let human = format!(
                "srx protocols status: available={}/{}",
                val["available"], val["total"]
            );
            print_or_json(&val, json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        ProtocolsAction::Check { json, require_all } => run_protocols_check(json, require_all),
        ProtocolsAction::A2aServe => exec_sibling_helper("srx-agent", &["a2a-serve".to_owned()]),
        ProtocolsAction::AgUiCheck { json } => {
            let mut args = vec!["ag-ui-check".to_owned()];
            if json {
                args.push("--json".to_owned());
            }
            exec_sibling_helper("srx-agent", &args)
        }
        ProtocolsAction::DapCheck { json } => {
            let mut args = vec!["--self-test".to_owned()];
            if json {
                args.push("--json".to_owned());
            }
            exec_sibling_helper("srx-debug-worker", &args)
        }
        ProtocolsAction::H3Check { json } => {
            let mut args = vec!["h3-check".to_owned()];
            if json {
                args.push("--json".to_owned());
            }
            exec_sibling_helper("srx-relay", &args)
        }
        ProtocolsAction::McpUiCheck => {
            exec_sibling_helper("srx-webview", &["--self-test".to_owned()])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protocol_status_and_path_validation() -> Result<(), String> {
        let status = collect_protocol_helper_status();
        assert_eq!(status["total"], PROTOCOL_HELPER_BINS.len());
        assert!(status["helpers"].is_object());
        assert_eq!(
            validate_cli_path_arg(Path::new("target/index.scip"), "--file")?,
            "target/index.scip"
        );
        assert!(validate_cli_path_arg(Path::new("../escape.scip"), "--file").is_err());
        assert!(validate_cli_path_arg(Path::new("bad\u{202e}.scip"), "--file").is_err());
        assert!(validate_cli_path_arg(Path::new(""), "--file").is_err());
        assert_eq!(sanitize_probe_line("ok\u{202e}\nsecond".as_bytes()), "ok");
        Ok(())
    }
}
