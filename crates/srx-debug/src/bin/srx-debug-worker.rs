#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Isolated `srx-debug-worker` binary (`ADR-0035` Wave 2A).
//!
//! Runs Sharbh's sandboxed `Content-Length` DAP client outside `srxd` and `srx-ui`.
//! Starts only after an explicit desktop debug request. Stays out of process.

use srx_debug::{
    DapMessage, decode_dap_frame, encode_dap_frame, is_mutating_or_sensitive_eval,
    run_stdio_worker_loop, scrub_debug_secrets,
};
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Debug, PartialEq, Eq)]
enum WorkerMode {
    Help,
    SelfTest { as_json: bool },
    StdioIpc { workspace: PathBuf },
}

fn parse_args_from(raw_args: &[String]) -> Result<WorkerMode, String> {
    let mut stdio_ipc = false;
    let mut self_test = false;
    let mut as_json = false;
    let mut workspace: Option<PathBuf> = None;
    let mut i = 0usize;
    while i < raw_args.len() {
        match raw_args[i].as_str() {
            "--stdio-ipc" => stdio_ipc = true,
            "--self-test" => self_test = true,
            "--json" => as_json = true,
            "--workspace" => {
                let raw = raw_args
                    .get(i + 1)
                    .ok_or_else(|| "missing value for --workspace".to_owned())?;
                workspace = Some(PathBuf::from(raw));
                i += 1;
            }
            "--help" | "-h" => {
                eprintln!(
                    "Usage: srx-debug-worker (--stdio-ipc [--workspace <path>] | --self-test [--json])"
                );
                return Ok(WorkerMode::Help);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
        i += 1;
    }
    if self_test {
        if stdio_ipc || workspace.is_some() {
            return Err(
                "--self-test cannot be combined with --stdio-ipc or --workspace".to_owned(),
            );
        }
        return Ok(WorkerMode::SelfTest { as_json });
    }
    if as_json {
        return Err("--json is only supported with --self-test".to_owned());
    }
    if !stdio_ipc {
        return Err("missing required flag --stdio-ipc or --self-test".to_owned());
    }
    let ws = match workspace {
        Some(p) => p,
        None => std::env::current_dir().map_err(|e| format!("current_dir failed: {e}"))?,
    };
    Ok(WorkerMode::StdioIpc { workspace: ws })
}

fn run_self_test(as_json: bool) -> Result<(), String> {
    let req = DapMessage::Request {
        seq: 1,
        command: "initialize".to_owned(),
        arguments: Some(serde_json::json!({ "adapterID": "srx-self-test" })),
    };
    let wire = encode_dap_frame(&req).map_err(|e| e.to_string())?;
    let (decoded, used) = decode_dap_frame(&wire)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "incomplete DAP frame during self-test".to_owned())?;
    if used != wire.len() || decoded != req {
        return Err("DAP initialize frame round-trip mismatch".to_owned());
    }
    if !is_mutating_or_sensitive_eval("os.system('id')") {
        return Err("DAP eval guard failed to block sensitive expression".to_owned());
    }
    let fake_secret = format!("{}{}", "sk-", "proj-1234567890abcdefghij1234567890");
    let matcher = srx_policy::LinearSecretMatcher::new();
    let (scrubbed, hits) = scrub_debug_secrets(&matcher, &format!("token={fake_secret}"));
    if hits == 0 || scrubbed.contains(&fake_secret) {
        return Err("DAP secret scrubber failed to redact synthetic secret".to_owned());
    }
    if as_json {
        println!(
            "{}",
            serde_json::json!({
                "status": "ok",
                "dap_framing": "pass",
                "eval_guard": "blocked",
                "scrubbed": true,
            })
        );
    } else {
        println!(
            "srx-debug-worker self-test OK: dap_framing=pass eval_guard=blocked scrubbed=true"
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let mode = match parse_args_from(&raw_args) {
        Ok(m) => m,
        Err(msg) => {
            eprintln!("srx-debug-worker: {msg}");
            return ExitCode::from(2);
        }
    };
    match mode {
        WorkerMode::Help => ExitCode::SUCCESS,
        WorkerMode::SelfTest { as_json } => {
            if let Err(err) = run_self_test(as_json) {
                eprintln!("srx-debug-worker: {err}");
                return ExitCode::from(1);
            }
            ExitCode::SUCCESS
        }
        WorkerMode::StdioIpc { workspace } => {
            let stdin = io::stdin();
            let stdout = io::stdout();
            let mut reader = stdin.lock();
            let mut writer = stdout.lock();
            if let Err(err) = run_stdio_worker_loop(&mut reader, &mut writer, &workspace) {
                eprintln!("srx-debug-worker: {err}");
                return ExitCode::from(1);
            }
            ExitCode::SUCCESS
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn parses_modes_rejects_conflicts_and_passes_self_test() -> Result<(), String> {
        assert_eq!(parse_args_from(&args(&["--help"]))?, WorkerMode::Help);
        assert_eq!(
            parse_args_from(&args(&["--self-test", "--json"]))?,
            WorkerMode::SelfTest { as_json: true }
        );
        assert!(parse_args_from(&args(&["--self-test", "--stdio-ipc"])).is_err());
        assert!(parse_args_from(&args(&["--json"])).is_err());
        assert!(parse_args_from(&args(&[])).is_err());
        assert_eq!(
            parse_args_from(&args(&["--stdio-ipc", "--workspace", "/tmp/ws"]))?,
            WorkerMode::StdioIpc {
                workspace: PathBuf::from("/tmp/ws")
            }
        );
        run_self_test(true)?;
        Ok(())
    }
}
