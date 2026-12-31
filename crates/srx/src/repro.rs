//! `srx reproduce` and `srx twin` CLI subcommands (`RFC-C1`, `design/repro.md`).
//!
//! Displays Developer Vocabulary by default (`incident replay`, `privacy scrub`,
//! `replay mismatch`, `scrub error`, `historical regression check`, `assumption changed`).
//! Engine identifiers appear only under `--verbose` or `--json`.

use clap::Subcommand;
use srx_proto::{
    ReproBundleIngestReq, ReproInspectResp, ReproOutcome, ReproRunOfflineReq, ReproShadowReplayReq,
    ReproShadowReplayResp, ScrubMode, SocketPlane, rpc_kind,
};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

#[cfg(unix)]
use crate::client::rpc_call_structured;
#[cfg(unix)]
use crate::{default_state_dir, print_or_json};

/// Subcommands under `srx reproduce`.
#[derive(Debug, Clone, Subcommand)]
pub enum ReproduceAction {
    /// Slice and privacy-scrub a causal JSON/NDJSON trace for one `trace_id`.
    Slice {
        #[arg(long)]
        trace_id: String,
        #[arg(long, default_value = "sharbh")]
        repo: String,
        #[arg(long)]
        input: PathBuf,
        #[arg(long, default_value_t = 0)]
        turn_seq: u64,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Run deterministic offline replay for one incident reproducer.
    Run {
        repro_id: String,
        #[arg(long, default_value_t = 3)]
        repeat: u8,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Inspect one incident reproducer or list recent reproducers.
    Inspect {
        repro_id: Option<String>,
        #[arg(long)]
        repo: Option<String>,
        #[arg(long, default_value_t = 25)]
        limit: u32,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Run historical regression check across a stratified shadow corpus.
    Shadow {
        #[arg(long)]
        review: String,
        #[arg(long, default_value = "sharbh")]
        repo: String,
        #[arg(long)]
        base: String,
        #[arg(long)]
        head: String,
        #[arg(long = "tape")]
        tapes: Vec<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

/// Subcommands under `srx twin`.
#[derive(Debug, Clone, Subcommand)]
pub enum TwinAction {
    /// Show the first replay mismatch point (*"Why Did It Not Fail?"*).
    DiffDivergence {
        repro_id: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

/// Formats one [`ReproInspectResp`] using Developer Vocabulary (default) or engine terms (`verbose`).
pub fn format_repro_inspect(resp: &ReproInspectResp, verbose: bool) -> String {
    let id = Uuid::from_bytes(resp.repro_id);
    let outcome = if verbose {
        resp.outcome.as_str()
    } else {
        resp.outcome.dev_label()
    };
    let scrub = if verbose {
        resp.scrub_mode.as_str()
    } else {
        resp.scrub_mode.dev_label()
    };
    let decayed = if resp.proof_decayed {
        if verbose {
            "proof_decayed=true"
        } else {
            "assumption changed"
        }
    } else {
        "assumptions intact"
    };
    let mut lines = vec![
        format!("incident replay: {id}"),
        format!("trace: {}", resp.trace_id),
        format!("repo: {}", resp.repo_id),
        format!("status: {outcome}"),
        format!("scrub: {scrub}"),
        format!("fidelity: {decayed}"),
    ];
    if let Some(div) = &resp.divergence {
        let label = if verbose {
            "divergence"
        } else {
            "replay mismatch"
        };
        lines.push(format!(
            "{label}: turn={} span={} reason={}",
            div.turn_seq, div.span_key, div.reason
        ));
    }
    lines.join("\n")
}

/// Formats a [`ReproShadowReplayResp`] using Developer Vocabulary or engine terms.
pub fn format_shadow_replay(resp: &ReproShadowReplayResp, verbose: bool) -> String {
    let heading = if verbose {
        "counterfactual_diff_digest"
    } else {
        "historical regression check"
    };
    let mut hex = String::with_capacity(64);
    for b in &resp.counterfactual_diff_digest {
        use std::fmt::Write as _;
        let _ = write!(&mut hex, "{b:02x}");
    }
    format!(
        "{heading}: {hex}\nidentical: {}\ndiverged: {}\nscrub errors: {}",
        resp.identical_count, resp.diverged_count, resp.infra_error_count
    )
}

fn parse_hex_32(raw: &str, label: &str) -> Result<[u8; 32], String> {
    let clean = raw.trim();
    if clean.len() != 64 || !clean.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("{label} must be 64 hex characters"));
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&clean[i * 2..i * 2 + 2], 16)
            .map_err(|e| format!("invalid {label} hex: {e}"))?;
    }
    Ok(out)
}

/// Executes `srx reproduce`.
pub fn cmd_reproduce(
    action: ReproduceAction,
    global_json: bool,
    verbose: bool,
) -> Result<(), String> {
    #[cfg(not(unix))]
    {
        let _ = (action, global_json, verbose);
        return Err("srx reproduce requires Unix domain sockets".to_owned());
    }
    #[cfg(unix)]
    match action {
        ReproduceAction::Slice {
            trace_id,
            repo,
            input,
            turn_seq,
            state_dir,
            json,
        } => {
            let raw_slice_bytes =
                fs::read(&input).map_err(|e| format!("read input '{}': {e}", input.display()))?;
            let req = ReproBundleIngestReq {
                trace_id,
                repo_id: repo,
                session_id: *Uuid::now_v7().as_bytes(),
                turn_seq,
                raw_slice_bytes,
                scrub_mode: ScrubMode::PseudonymizedEphemeral,
                declassification_receipt_b64: None,
                canary_tokens: Vec::new(),
            };
            req.validate()?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: ReproInspectResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_REPRO_BUNDLE_INGEST,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            print_or_json(
                &val,
                global_json || json,
                &format_repro_inspect(&resp, verbose),
            )
        }
        ReproduceAction::Run {
            repro_id,
            repeat,
            state_dir,
            json,
        } => {
            let id = crate::review::parse_hex_or_uuid_16(&repro_id, "repro_id")?;
            let req = ReproRunOfflineReq {
                repro_id: id,
                repeat_count: repeat,
            };
            req.validate()?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: ReproInspectResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_REPRO_RUN_OFFLINE,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            print_or_json(
                &val,
                global_json || json,
                &format_repro_inspect(&resp, verbose),
            )?;
            if matches!(
                resp.outcome,
                ReproOutcome::TwinInfraDiverged | ReproOutcome::NonDeterministicFlaky
            ) {
                return Err(format!(
                    "incident replay ended with {}",
                    resp.outcome.dev_label()
                ));
            }
            Ok(())
        }
        ReproduceAction::Inspect {
            repro_id,
            repo,
            limit,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            if let Some(id_str) = repro_id {
                let id = crate::review::parse_hex_or_uuid_16(&id_str, "repro_id")?;
                let payload = serde_json::json!({ "repro_id": id });
                let resp: ReproInspectResp = rpc_call_structured(
                    &dir,
                    SocketPlane::Client,
                    rpc_kind::CMD_REPRO_INSPECT,
                    &payload,
                )
                .map_err(|e| e.to_string())?;
                let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
                print_or_json(
                    &val,
                    global_json || json,
                    &format_repro_inspect(&resp, verbose),
                )
            } else {
                let payload = serde_json::json!({ "repo_id": repo, "limit": limit });
                let resp: serde_json::Value = rpc_call_structured(
                    &dir,
                    SocketPlane::Client,
                    rpc_kind::CMD_REPRO_INSPECT,
                    &payload,
                )
                .map_err(|e| e.to_string())?;
                let pretty = serde_json::to_string_pretty(&resp).unwrap_or_default();
                print_or_json(&resp, global_json || json, &pretty)
            }
        }
        ReproduceAction::Shadow {
            review,
            repo,
            base,
            head,
            tapes,
            state_dir,
            json,
        } => {
            let review_id = crate::review::parse_hex_or_uuid_16(&review, "review_id")?;
            let base_oid = parse_hex_32(&base, "base_oid")?;
            let head_oid = parse_hex_32(&head, "head_oid")?;
            let mut corpus_tape_digests = Vec::with_capacity(tapes.len());
            for t in &tapes {
                corpus_tape_digests.push(parse_hex_32(t, "tape_digest")?);
            }
            let req = ReproShadowReplayReq {
                review_id,
                repo_id: repo,
                base_oid,
                head_oid,
                corpus_tape_digests,
                intentional_delta_mask: None,
            };
            req.validate()?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: ReproShadowReplayResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_REPRO_SHADOW_REPLAY,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            print_or_json(
                &val,
                global_json || json,
                &format_shadow_replay(&resp, verbose),
            )
        }
    }
}

/// Executes `srx twin`.
pub fn cmd_twin(action: TwinAction, global_json: bool, verbose: bool) -> Result<(), String> {
    match action {
        TwinAction::DiffDivergence {
            repro_id,
            state_dir,
            json,
        } => cmd_reproduce(
            ReproduceAction::Inspect {
                repro_id: Some(repro_id),
                repo: None,
                limit: 1,
                state_dir,
                json,
            },
            global_json,
            verbose,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_proto::{DivergencePoint, FidelityBadge};

    #[test]
    fn two_vocabulary_formatting_switches_cleanly() {
        let resp = ReproInspectResp {
            repro_id: [1u8; 16],
            trace_id: "trace-9".to_owned(),
            repo_id: "sharbh".to_owned(),
            linked_turn_id: [2u8; 16],
            tape_cas_blake3: [3u8; 32],
            outcome: ReproOutcome::TapeDiverged,
            scrub_mode: ScrubMode::PseudonymizedEphemeral,
            fidelity: FidelityBadge {
                captured_boundaries: vec!["http".to_owned()],
                stubbed_boundaries: vec!["tz:UTC".to_owned()],
                dropped_fields: 2,
                airgap_only: true,
            },
            divergence: Some(DivergencePoint {
                turn_seq: 0,
                span_key: "http.post".to_owned(),
                reason: "body mismatch".to_owned(),
            }),
            proof_decayed: true,
            created_ns: 100,
        };
        let dev = format_repro_inspect(&resp, false);
        assert!(dev.contains("incident replay"));
        assert!(dev.contains("replay mismatch"));
        assert!(dev.contains("privacy scrub"));
        assert!(dev.contains("assumption changed"));

        let eng = format_repro_inspect(&resp, true);
        assert!(eng.contains("TapeDiverged"));
        assert!(eng.contains("PseudonymizedEphemeral"));
        assert!(eng.contains("proof_decayed=true"));
    }
}
