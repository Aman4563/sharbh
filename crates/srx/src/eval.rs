//! Plain-English `srx eval` CLI commands (`0x0DD5..=0x0DD7`, `ADR-0040`).

#[cfg(unix)]
use crate::client::rpc_call_structured;
#[cfg(unix)]
use crate::default_state_dir;
#[cfg(unix)]
use crate::print_or_json;
use crate::review::{parse_hex_32, parse_hex_or_uuid_16, validate_clean_text};
use clap::Subcommand;
#[cfg(unix)]
use srx_proto::{
    EvalCompareReq, EvalRunIdReq, EvalRunReport, EvalRunStatusResp, SocketPlane, rpc_kind,
};
use srx_proto::{EvalRunSpec, ReplayExecMode};
use std::path::PathBuf;
use uuid::Uuid;

/// Default evaluation run spend ceiling (`$10.00`).
pub const DEFAULT_EVAL_CAP_USD_MICROS: u64 = 10_000_000;

/// Subcommands under `srx eval`.
#[derive(Debug, Subcommand)]
pub enum EvalAction {
    /// Start a deterministic replay evaluation run.
    Start {
        #[arg(long)]
        suite: String,
        #[arg(long)]
        model: String,
        #[arg(long)]
        rules_sha256: String,
        #[arg(long, default_value_t = DEFAULT_EVAL_CAP_USD_MICROS)]
        cap_usd_micros: u64,
        #[arg(long, default_value = "stub_replayed")]
        exec_mode: String,
        #[arg(long)]
        eval_run_id: Option<String>,
        #[arg(long)]
        wasm_verifier_blake3: Option<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Query status and spend usage for one evaluation run.
    Status {
        #[arg(long)]
        eval_run_id: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Compare a candidate evaluation run against a baseline run.
    Compare {
        #[arg(long)]
        baseline_run_id: String,
        #[arg(long)]
        candidate_run_id: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

fn build_eval_run_spec(
    suite: &str,
    model: &str,
    rules_sha256: &str,
    cap_usd_micros: u64,
    exec_mode: &str,
    eval_run_id: Option<&str>,
    wasm_verifier_blake3: Option<&str>,
) -> Result<EvalRunSpec, String> {
    if cap_usd_micros == 0 {
        return Err("cap_usd_micros must be greater than zero".to_owned());
    }
    let parsed_mode = ReplayExecMode::parse_str(exec_mode.trim()).ok_or_else(|| {
        format!("invalid exec_mode '{exec_mode}'; expected stub_replayed or re_executed_live")
    })?;
    let run_id = match eval_run_id {
        Some(raw) => parse_hex_or_uuid_16(raw, "eval_run_id")?,
        None => Uuid::now_v7().into_bytes(),
    };
    let wasm_digest = match wasm_verifier_blake3 {
        Some(raw) => Some(parse_hex_32(raw, "wasm_verifier_blake3")?),
        None => None,
    };
    Ok(EvalRunSpec {
        eval_run_id: run_id,
        suite_name: validate_clean_text(suite, "suite", 256)?,
        candidate_model: validate_clean_text(model, "model", 256)?,
        rules_sha256: parse_hex_32(rules_sha256, "rules_sha256")?,
        cap_usd_micros,
        exec_mode: parsed_mode,
        wasm_verifier_blake3: wasm_digest,
    })
}

/// Executes a `srx eval` subcommand.
pub fn cmd_eval(action: EvalAction, global_json: bool) -> Result<(), String> {
    match action {
        EvalAction::Start {
            suite,
            model,
            rules_sha256,
            cap_usd_micros,
            exec_mode,
            eval_run_id,
            wasm_verifier_blake3,
            state_dir,
            json,
        } => {
            let spec = build_eval_run_spec(
                &suite,
                &model,
                &rules_sha256,
                cap_usd_micros,
                &exec_mode,
                eval_run_id.as_deref(),
                wasm_verifier_blake3.as_deref(),
            )?;
            #[cfg(unix)]
            {
                let use_json = json || global_json;
                let dir = state_dir.unwrap_or_else(default_state_dir);
                let resp: EvalRunStatusResp = rpc_call_structured(
                    &dir,
                    SocketPlane::Client,
                    rpc_kind::CMD_EVAL_RUN_START,
                    &spec,
                )
                .map_err(|e| e.to_string())?;
                let human = format!(
                    "eval started: status={} cap_usd_micros={}",
                    resp.status.as_str(),
                    resp.cap_usd_micros
                );
                let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
                print_or_json(&val, use_json, &human)
            }
            #[cfg(not(unix))]
            {
                let _ = (spec, state_dir, json, global_json);
                Err("srx eval daemon RPC requires Unix domain sockets".to_owned())
            }
        }
        EvalAction::Status {
            eval_run_id,
            state_dir,
            json,
        } => {
            let id = parse_hex_or_uuid_16(&eval_run_id, "eval_run_id")?;
            #[cfg(unix)]
            {
                let use_json = json || global_json;
                let req = EvalRunIdReq { eval_run_id: id };
                let dir = state_dir.unwrap_or_else(default_state_dir);
                let resp: EvalRunStatusResp = rpc_call_structured(
                    &dir,
                    SocketPlane::Client,
                    rpc_kind::CMD_EVAL_RUN_STATUS,
                    &req,
                )
                .map_err(|e| e.to_string())?;
                let human = format!(
                    "eval status={}: passed={}/{} spent_usd_micros={}",
                    resp.status.as_str(),
                    resp.tasks_passed,
                    resp.tasks_total,
                    resp.spent_usd_micros
                );
                let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
                print_or_json(&val, use_json, &human)
            }
            #[cfg(not(unix))]
            {
                let _ = (id, state_dir, json, global_json);
                Err("srx eval daemon RPC requires Unix domain sockets".to_owned())
            }
        }
        EvalAction::Compare {
            baseline_run_id,
            candidate_run_id,
            state_dir,
            json,
        } => {
            let baseline = parse_hex_or_uuid_16(&baseline_run_id, "baseline_run_id")?;
            let candidate = parse_hex_or_uuid_16(&candidate_run_id, "candidate_run_id")?;
            #[cfg(unix)]
            {
                let use_json = json || global_json;
                let req = EvalCompareReq {
                    baseline_run_id: baseline,
                    candidate_run_id: candidate,
                };
                let dir = state_dir.unwrap_or_else(default_state_dir);
                let resp: EvalRunReport = rpc_call_structured(
                    &dir,
                    SocketPlane::Client,
                    rpc_kind::CMD_EVAL_RUN_COMPARE,
                    &req,
                )
                .map_err(|e| e.to_string())?;
                let human = format!(
                    "eval compare: status={} passed={}/{} conflicts={} spent_usd_micros={}",
                    resp.status.as_str(),
                    resp.tasks_passed,
                    resp.tasks_total,
                    resp.conflicts_count,
                    resp.spent_usd_micros
                );
                let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
                print_or_json(&val, use_json, &human)
            }
            #[cfg(not(unix))]
            {
                let _ = (baseline, candidate, state_dir, json, global_json);
                Err("srx eval daemon RPC requires Unix domain sockets".to_owned())
            }
        }
    }
}
