//! `srx reproduce` and `srx twin` CLI subcommands (`RFC-C1`, `design/repro.md`).
//!
//! Displays Developer Vocabulary by default (`incident replay`, `privacy scrub`,
//! `replay mismatch`, `scrub error`, `historical regression check`, `assumption changed`).
//! Engine identifiers appear only under `--verbose` or `--json`.

use clap::Subcommand;
use srx_proto::{
    EXT_CAP_TWIN_V1, EgressTier, MAX_TWIN_SKELETON_BYTES, ReproBundleIngestReq, ReproInspectResp,
    ReproOutcome, ReproRunOfflineReq, ReproShadowReplayReq, ReproShadowReplayResp, ScrubMode,
    SocketPlane, TwinBackendKind, TwinReplayStepReq, TwinReplayStepResp, TwinSnapshotDiffReq,
    TwinSnapshotDiffResp, TwinSpawnReq, TwinSpawnResp, TwinTeardownReq, TwinTeardownResp,
    is_invisible_or_control, rpc_kind,
};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

#[cfg(unix)]
use crate::client::{rpc_call_structured, rpc_call_structured_with_ext_caps};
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
    /// Scrub an exported `OTLP` JSON error batch into a `<= 4 KiB` live incident twin skeleton.
    Ingest {
        #[arg(long)]
        input: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Spawn a sealed `AirgapLocal` live incident twin (`CMD_MN_TWIN_SPAWN`).
    Spawn {
        #[arg(long)]
        repro: String,
        #[arg(long)]
        skeleton: PathBuf,
        #[arg(long, default_value = "auto")]
        backend: String,
        #[arg(long, default_value_t = 512)]
        memory_mib: u32,
        #[arg(long, default_value = "sharbh")]
        repo: String,
        #[arg(long)]
        base: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Run one bounded replay step inside a live incident twin (`CMD_MN_TWIN_REPLAY_STEP`).
    Step {
        twin_id: String,
        #[arg(long, default_value_t = 1)]
        step_seq: u64,
        #[arg(long)]
        command: String,
        #[arg(long = "arg")]
        args: Vec<String>,
        #[arg(long, default_value_t = 10_000)]
        timeout_ms: u32,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Diff base and candidate live incident twin snapshots (`CMD_MN_TWIN_SNAPSHOT_DIFF`).
    Diff {
        #[arg(long)]
        base_twin: String,
        #[arg(long)]
        candidate_twin: String,
        #[arg(long)]
        skeleton_blake3: String,
        #[arg(long)]
        repro: Option<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Stop and tear down a live incident twin (`CMD_MN_TWIN_TEARDOWN`).
    Stop {
        twin_id: String,
        #[arg(long, default_value = "operator requested stop")]
        reason: String,
        #[arg(long)]
        force: bool,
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

fn parse_twin_backend(raw: &str) -> Result<TwinBackendKind, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "auto" => Ok(TwinBackendKind::Auto),
        "mandrh" => Ok(TwinBackendKind::Mandrh),
        "tier1" | "tier1microvm" | "microvm" => Ok(TwinBackendKind::Tier1MicroVm),
        other => Err(format!(
            "unsupported twin backend '{other}' (expected auto, mandrh, or tier1)"
        )),
    }
}

/// Scrubs raw `OTLP` JSON text into a `<= 4 KiB` twin skeleton using `L0` policy scrubbers.
pub fn scrub_twin_skeleton_json(raw: &str) -> Result<(String, [u8; 32], usize), String> {
    let val: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| format!("invalid OTLP JSON: {e}"))?;
    let mut redactions = 0u32;
    let scrubbed = srx_policy::redact_json_with(&val, &mut |s| {
        let (clean, hits) = srx_policy::scrub_text_value(s);
        redactions = redactions.saturating_add(hits as u32);
        (clean, hits as u32)
    })
    .0;
    let out = serde_json::to_string(&scrubbed).map_err(|e| format!("encode skeleton: {e}"))?;
    if out.len() > MAX_TWIN_SKELETON_BYTES {
        return Err(format!(
            "scrubbed live incident twin skeleton ({} bytes) exceeds {MAX_TWIN_SKELETON_BYTES} bytes",
            out.len()
        ));
    }
    if out.chars().any(is_invisible_or_control) {
        return Err("scrubbed skeleton contains forbidden control or invisible chars".to_owned());
    }
    let matcher = srx_policy::LinearSecretMatcher::new();
    if !matcher.find_matches(out.as_bytes()).is_empty() {
        return Err("scrubbed skeleton still contains secret material".to_owned());
    }
    let digest = *blake3::hash(out.as_bytes()).as_bytes();
    Ok((out, digest, redactions as usize))
}

fn hex_32_lower(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Formats a twin snapshot diff summary in Developer Vocabulary or engine terms.
pub fn format_twin_diff(resp: &TwinSnapshotDiffResp, verbose: bool) -> String {
    let status = if verbose {
        resp.verdict.as_str()
    } else {
        resp.verdict.dev_label()
    };
    format!(
        "live incident twin diff: {status}\ndigest: {}\nproof decayed: {}\nchanged keys: {}",
        hex_32_lower(&resp.counterfactual_diff_digest),
        if resp.proof_decayed {
            "assumption changed"
        } else {
            "intact"
        },
        resp.changed_keys.join(", ")
    )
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
        TwinAction::Ingest { input, out, json } => {
            let raw =
                fs::read_to_string(&input).map_err(|e| format!("read '{}': {e}", input.display()))?;
            let (skeleton, digest, redactions) = scrub_twin_skeleton_json(&raw)?;
            if let Some(dest) = &out {
                fs::write(dest, &skeleton)
                    .map_err(|e| format!("write '{}': {e}", dest.display()))?;
            }
            let digest_hex = hex_32_lower(&digest);
            let val = serde_json::json!({
                "label": "live incident twin",
                "skeleton_blake3": digest_hex,
                "bytes": skeleton.len(),
                "redactions": redactions,
                "output": out.as_ref().map(|p| p.display().to_string()),
            });
            let human = format!(
                "live incident twin skeleton scrubbed\nblake3: {digest_hex}\nbytes: {}\nredactions: {redactions}",
                skeleton.len()
            );
            print_or_json(&val, global_json || json, &human)
        }
        TwinAction::Spawn {
            repro,
            skeleton,
            backend,
            memory_mib,
            repo,
            base,
            state_dir,
            json,
        } => {
            #[cfg(not(unix))]
            {
                let _ = (repro, skeleton, backend, memory_mib, repo, base, state_dir, json);
                return Err("srx twin spawn requires Unix domain sockets".to_owned());
            }
            #[cfg(unix)]
            {
                let raw = fs::read_to_string(&skeleton)
                    .map_err(|e| format!("read skeleton '{}': {e}", skeleton.display()))?;
                let (clean_skel, digest, _) = scrub_twin_skeleton_json(&raw)?;
                let req = TwinSpawnReq {
                    repro_id: crate::review::parse_hex_or_uuid_16(&repro, "repro_id")?,
                    skeleton_blake3: digest,
                    skeleton_json: Some(clean_skel),
                    backend: parse_twin_backend(&backend)?,
                    memory_mib,
                    egress_tier: EgressTier::AirgapLocal,
                    repo_id: repo,
                    base_oid: base,
                };
                req.validate().map_err(|e| e.to_string())?;
                let dir = state_dir.unwrap_or_else(default_state_dir);
                let (resp, _caps): (TwinSpawnResp, Vec<String>) = rpc_call_structured_with_ext_caps(
                    &dir,
                    SocketPlane::Client,
                    rpc_kind::CMD_MN_TWIN_SPAWN,
                    &req,
                    &[EXT_CAP_TWIN_V1],
                )
                .map_err(|e| e.to_string())?;
                let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
                let human = format!(
                    "live incident twin spawned: {}\nbackend: {}\nmemory: {} MiB\nprng reseeded: {}",
                    Uuid::from_bytes(resp.twin_id),
                    resp.backend_used.as_str(),
                    resp.memory_mib,
                    resp.prng_reseeded
                );
                print_or_json(&val, global_json || json, &human)
            }
        }
        TwinAction::Step {
            twin_id,
            step_seq,
            command,
            args,
            timeout_ms,
            state_dir,
            json,
        } => {
            #[cfg(not(unix))]
            {
                let _ = (twin_id, step_seq, command, args, timeout_ms, state_dir, json);
                return Err("srx twin step requires Unix domain sockets".to_owned());
            }
            #[cfg(unix)]
            {
                let req = TwinReplayStepReq {
                    twin_id: crate::review::parse_hex_or_uuid_16(&twin_id, "twin_id")?,
                    step_seq,
                    command,
                    args,
                    timeout_ms,
                };
                req.validate().map_err(|e| e.to_string())?;
                let dir = state_dir.unwrap_or_else(default_state_dir);
                let (resp, _caps): (TwinReplayStepResp, Vec<String>) =
                    rpc_call_structured_with_ext_caps(
                        &dir,
                        SocketPlane::Client,
                        rpc_kind::CMD_MN_TWIN_REPLAY_STEP,
                        &req,
                        &[EXT_CAP_TWIN_V1],
                    )
                    .map_err(|e| e.to_string())?;
                let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
                let human = format!(
                    "live incident twin step {}: exit={} infra_diverged={} detail={}",
                    resp.step_seq, resp.exit_code, resp.infra_diverged, resp.detail
                );
                print_or_json(&val, global_json || json, &human)
            }
        }
        TwinAction::Diff {
            base_twin,
            candidate_twin,
            skeleton_blake3,
            repro,
            state_dir,
            json,
        } => {
            #[cfg(not(unix))]
            {
                let _ = (base_twin, candidate_twin, skeleton_blake3, repro, state_dir, json);
                return Err("srx twin diff requires Unix domain sockets".to_owned());
            }
            #[cfg(unix)]
            {
                let req = TwinSnapshotDiffReq {
                    base_twin_id: crate::review::parse_hex_or_uuid_16(&base_twin, "base_twin")?,
                    candidate_twin_id: crate::review::parse_hex_or_uuid_16(
                        &candidate_twin,
                        "candidate_twin",
                    )?,
                    repro_id: repro
                        .as_deref()
                        .map(|r| crate::review::parse_hex_or_uuid_16(r, "repro_id"))
                        .transpose()?,
                    skeleton_blake3: parse_hex_32(&skeleton_blake3, "skeleton_blake3")?,
                };
                req.validate().map_err(|e| e.to_string())?;
                let dir = state_dir.unwrap_or_else(default_state_dir);
                let (resp, _caps): (TwinSnapshotDiffResp, Vec<String>) =
                    rpc_call_structured_with_ext_caps(
                        &dir,
                        SocketPlane::Client,
                        rpc_kind::CMD_MN_TWIN_SNAPSHOT_DIFF,
                        &req,
                        &[EXT_CAP_TWIN_V1],
                    )
                    .map_err(|e| e.to_string())?;
                let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
                print_or_json(&val, global_json || json, &format_twin_diff(&resp, verbose))
            }
        }
        TwinAction::Stop {
            twin_id,
            reason,
            force,
            state_dir,
            json,
        } => {
            #[cfg(not(unix))]
            {
                let _ = (twin_id, reason, force, state_dir, json);
                return Err("srx twin stop requires Unix domain sockets".to_owned());
            }
            #[cfg(unix)]
            {
                let req = TwinTeardownReq {
                    twin_id: crate::review::parse_hex_or_uuid_16(&twin_id, "twin_id")?,
                    reason,
                    force_sigkill: force,
                };
                req.validate().map_err(|e| e.to_string())?;
                let dir = state_dir.unwrap_or_else(default_state_dir);
                let (resp, _caps): (TwinTeardownResp, Vec<String>) =
                    rpc_call_structured_with_ext_caps(
                        &dir,
                        SocketPlane::Client,
                        rpc_kind::CMD_MN_TWIN_TEARDOWN,
                        &req,
                        &[EXT_CAP_TWIN_V1],
                    )
                    .map_err(|e| e.to_string())?;
                let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
                let status = if verbose {
                    resp.terminated_state.as_str()
                } else {
                    resp.terminated_state.dev_label()
                };
                let human = format!(
                    "live incident twin stopped: {status} (released_lease={}, unpinned_cas={})",
                    resp.released_lease, resp.unpinned_cas
                );
                print_or_json(&val, global_json || json, &human)
            }
        }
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

    #[test]
    fn twin_skeleton_scrub_and_diff_vocabulary() -> Result<(), Box<dyn std::error::Error>> {
        let (clean, digest, hits) =
            scrub_twin_skeleton_json(r#"{"msg":"sk-1234567890abcdefghijklmnop"}"#)?;
        assert!(hits >= 1);
        assert!(!clean.contains("sk-1234567890abcdefghijklmnop"));
        assert_ne!(digest, [0u8; 32]);

        let huge = format!(r#"{{"pad":"{}"}}"#, "x".repeat(MAX_TWIN_SKELETON_BYTES + 32));
        assert!(scrub_twin_skeleton_json(&huge).is_err());

        let diff = TwinSnapshotDiffResp {
            verdict: srx_proto::TwinDiffVerdict::TwinInfraDiverged,
            counterfactual_diff_digest: [7u8; 32],
            base_digest: [1u8; 32],
            candidate_digest: [2u8; 32],
            proof_decayed: true,
            changed_keys: vec!["vm.gen".to_owned()],
            detail: "infra".to_owned(),
        };
        let dev = format_twin_diff(&diff, false);
        assert!(dev.contains("live incident twin diff: infra diverged"));
        assert!(dev.contains("assumption changed"));
        assert!(format_twin_diff(&diff, true).contains("TwinInfraDiverged"));
        Ok(())
    }
}
