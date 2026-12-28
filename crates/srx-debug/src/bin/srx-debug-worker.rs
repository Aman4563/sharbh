#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Isolated `srx-debug-worker` binary (`ADR-0035` Wave 2A).
//!
//! Runs Sharbh's sandboxed `Content-Length` DAP client outside `srxd` and `srx-ui`.

use srx_debug::run_stdio_worker_loop;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

fn parse_args() -> Result<Option<PathBuf>, String> {
    let mut args = std::env::args().skip(1);
    let mut stdio_ipc = false;
    let mut workspace: Option<PathBuf> = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--stdio-ipc" => stdio_ipc = true,
            "--workspace" => {
                let raw = args
                    .next()
                    .ok_or_else(|| "missing value for --workspace".to_owned())?;
                workspace = Some(PathBuf::from(raw));
            }
            "--help" | "-h" => {
                eprintln!("Usage: srx-debug-worker --stdio-ipc [--workspace <path>]");
                return Ok(None);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    if !stdio_ipc {
        return Err("missing required flag --stdio-ipc".to_owned());
    }
    let ws = match workspace {
        Some(p) => p,
        None => std::env::current_dir().map_err(|e| format!("current_dir failed: {e}"))?,
    };
    Ok(Some(ws))
}

fn main() -> ExitCode {
    let workspace = match parse_args() {
        Ok(Some(ws)) => ws,
        Ok(None) => return ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("srx-debug-worker: {msg}");
            return ExitCode::from(2);
        }
    };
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
