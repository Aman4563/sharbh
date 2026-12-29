//! `ADR-0038` CLI commands (`srx frontier`) calling `FRONTIER_RANGE` (`0x0DB0..=0x0DBB`).

#[cfg(unix)]
use crate::client::rpc_call_structured;
#[cfg(unix)]
use crate::{default_state_dir, print_or_json};
use clap::Subcommand;
#[cfg(unix)]
use srx_proto::SocketPlane;
#[cfg(unix)]
use srx_proto::rpc_kind;
use srx_proto::{
    ApprovalReceipt, DEFAULT_KV_PREFIX_LEASE_TTL_SECS, InvariantHeader, KvPrefixLeaseSpec,
    LocalRuleState, ReplayExecMode, ReplayTurnRecordV2, ShadowOutboxState, TrustRank,
};
use std::path::PathBuf;

/// Subcommands under `srx frontier`.
#[derive(Debug, Subcommand)]
pub enum FrontierAction {
    /// Record one replay turn and optionally discard trapped sibling outboxes.
    ReplayFork {
        #[arg(long)]
        turn_id: String,
        #[arg(long)]
        session: String,
        #[arg(long)]
        parent_turn_id: Option<String>,
        #[arg(long)]
        turn_seq: u64,
        #[arg(long, default_value = "stub_replayed")]
        exec_mode: String,
        #[arg(long)]
        worktree_oid: String,
        #[arg(long)]
        tape_cas_digest: String,
        #[arg(long)]
        env_canon_sha256: String,
        #[arg(long)]
        keep_branch: Option<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Inspect recorded `replay_turns_v2` entries for a session.
    ReplayInspect {
        #[arg(long)]
        session: String,
        #[arg(long, default_value_t = 50)]
        limit: usize,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// List `shadow_outbox` entries for a branch.
    OutboxList {
        #[arg(long)]
        branch: String,
        #[arg(long)]
        state: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: usize,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Promote one trapped `shadow_outbox` entry with a signed approval receipt.
    OutboxPromote {
        #[arg(long)]
        branch: String,
        #[arg(long)]
        outbox_id: String,
        #[arg(long)]
        receipt_json: String,
        #[arg(long)]
        approved_at_ns: i64,
        #[arg(long)]
        finalize_state: Option<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Discard trapped sibling-branch `shadow_outbox` entries.
    OutboxDiscard {
        #[arg(long)]
        session: String,
        #[arg(long)]
        keep_branch: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Export a bounded zero-LLM `ContextIrPacket` for cross-family handoff.
    ContextIrExport {
        #[arg(long)]
        session: String,
        #[arg(long, default_value_t = 0)]
        epoch: u64,
        #[arg(long)]
        worktree_oid: String,
        #[arg(long)]
        goal: String,
        #[arg(long = "active-invariant")]
        active_invariants: Vec<String>,
        #[arg(long = "failed-check")]
        failed_checks: Vec<String>,
        #[arg(long = "policy-denial")]
        policy_denials: Vec<String>,
        #[arg(long = "touched-file")]
        touched_files: Vec<String>,
        #[arg(long = "constraint")]
        open_constraints: Vec<String>,
        #[arg(long, default_value_t = 4_096)]
        max_tokens: u32,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Explain prompt-cache prefix breakeven economics and admission status.
    CacheExplain {
        #[arg(long)]
        tokens: u32,
        #[arg(long, default_value_t = DEFAULT_KV_PREFIX_LEASE_TTL_SECS)]
        ttl: u32,
        #[arg(long, default_value_t = 2_500)]
        write_premium_bp: u32,
        #[arg(long, default_value_t = 9_000)]
        read_discount_bp: u32,
        #[arg(long, default_value_t = 2_500)]
        expected_bp: u32,
        #[arg(long)]
        isolated: bool,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Pin an admitted prompt-cache prefix lease inside `srxd`.
    CachePin {
        #[arg(long)]
        lease_id: String,
        #[arg(long, default_value = "default")]
        provider_id: String,
        #[arg(long, default_value = "default")]
        model_id: String,
        #[arg(long)]
        prefix_sha256: String,
        #[arg(long)]
        tokens: u32,
        #[arg(long, default_value_t = DEFAULT_KV_PREFIX_LEASE_TTL_SECS)]
        ttl: u32,
        #[arg(long, default_value_t = 2_500)]
        write_premium_bp: u32,
        #[arg(long, default_value_t = 9_000)]
        read_discount_bp: u32,
        #[arg(long, default_value_t = 1_024)]
        min_cache_tokens: u32,
        #[arg(long, default_value = "verified_artifact")]
        trust_rank: String,
        #[arg(long, default_value_t = 2_500)]
        expected_bp: u32,
        #[arg(long)]
        isolated: bool,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// List local zero-gradient AST rules tracked by `srxd`.
    RulesList {
        #[arg(long)]
        state: Option<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Inspect one local zero-gradient AST rule by ID.
    RulesInspect {
        rule_id: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Promote a `Draft` local AST rule after both `two-halves` checks pass.
    RulesPromote {
        rule_id: String,
        #[arg(long)]
        clean_control_ok: bool,
        #[arg(long)]
        planted_positive_ok: bool,
        #[arg(long)]
        detector_id: Option<String>,
        #[arg(long)]
        clean_digest: Option<String>,
        #[arg(long)]
        planted_digest: Option<String>,
        #[arg(long)]
        deterministic: bool,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Quarantine a local AST rule immediately.
    RulesQuarantine {
        rule_id: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

/// Parses a strict 32-character hexadecimal identifier into `[u8; 16]`.
pub fn parse_hex_16(raw: &str) -> Result<[u8; 16], String> {
    let trimmed = raw.trim();
    if trimmed.len() != 32
        || trimmed
            .chars()
            .any(|c| c.is_control() || srx_proto::is_invisible_format(c))
    {
        return Err("expected exactly 32 hexadecimal characters for 16-byte identifier".to_owned());
    }
    let mut out = [0u8; 16];
    for (i, chunk) in trimmed.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let pair = std::str::from_utf8(chunk)
            .map_err(|_| "identifier must be valid ASCII hex".to_owned())?;
        out[i] = u8::from_str_radix(pair, 16)
            .map_err(|_| format!("invalid hex byte '{pair}' in identifier"))?;
    }
    Ok(out)
}

/// Parses a strict 64-character hexadecimal identifier into `[u8; 32]`.
pub fn parse_hex_32(raw: &str) -> Result<[u8; 32], String> {
    let trimmed = raw.trim();
    if trimmed.len() != 64
        || trimmed
            .chars()
            .any(|c| c.is_control() || srx_proto::is_invisible_format(c))
    {
        return Err("expected exactly 64 hexadecimal characters for 32-byte digest".to_owned());
    }
    let mut out = [0u8; 32];
    for (i, chunk) in trimmed.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let pair =
            std::str::from_utf8(chunk).map_err(|_| "digest must be valid ASCII hex".to_owned())?;
        out[i] = u8::from_str_radix(pair, 16).map_err(|_| format!("invalid hex byte '{pair}'"))?;
    }
    Ok(out)
}

fn parse_trust_rank(raw: &str) -> Result<TrustRank, String> {
    match raw.trim() {
        "untrusted_external" => Ok(TrustRank::UntrustedExternal),
        "repo_unverified" => Ok(TrustRank::RepoUnverified),
        "tool_output" => Ok(TrustRank::ToolOutput),
        "verified_artifact" => Ok(TrustRank::VerifiedArtifact),
        "operator_signed" => Ok(TrustRank::OperatorSigned),
        other => Err(format!("invalid trust_rank '{other}'")),
    }
}

struct ReplayForkInput<'a> {
    turn_id_hex: &'a str,
    session_hex: &'a str,
    parent_turn_id_hex: Option<&'a str>,
    turn_seq: u64,
    exec_mode_raw: &'a str,
    worktree_oid_hex: &'a str,
    tape_cas_digest_hex: &'a str,
    env_canon_sha256_hex: &'a str,
    keep_branch_hex: Option<&'a str>,
    created_ns: i64,
}

fn build_replay_fork_req(input: ReplayForkInput<'_>) -> Result<serde_json::Value, String> {
    let exec_mode = ReplayExecMode::parse_str(input.exec_mode_raw.trim())
        .ok_or_else(|| format!("invalid replay exec_mode '{}'", input.exec_mode_raw))?;
    let parent_turn_id = match input.parent_turn_id_hex {
        Some(raw) => Some(parse_hex_16(raw)?),
        None => None,
    };
    let keep_branch_id = match input.keep_branch_hex {
        Some(raw) => Some(parse_hex_16(raw)?),
        None => None,
    };
    let turn = ReplayTurnRecordV2 {
        turn_id: parse_hex_16(input.turn_id_hex)?,
        session_id: parse_hex_16(input.session_hex)?,
        parent_turn_id,
        turn_seq: input.turn_seq,
        exec_mode,
        worktree_oid: parse_hex_32(input.worktree_oid_hex)?,
        tape_cas_digest: parse_hex_32(input.tape_cas_digest_hex)?,
        env_canon_sha256: parse_hex_32(input.env_canon_sha256_hex)?,
        created_ns: input.created_ns,
    };
    Ok(serde_json::json!({
        "turn": turn,
        "keep_branch_id": keep_branch_id,
    }))
}

fn build_replay_inspect_req(session_hex: &str, limit: usize) -> Result<serde_json::Value, String> {
    let session_id = parse_hex_16(session_hex)?;
    Ok(serde_json::json!({
        "session_id": session_id,
        "limit": limit,
    }))
}

fn build_outbox_list_req(
    branch_hex: &str,
    state: Option<&str>,
    limit: usize,
) -> Result<serde_json::Value, String> {
    let branch_id = parse_hex_16(branch_hex)?;
    let parsed_state = match state {
        Some(raw) => Some(
            ShadowOutboxState::parse_str(raw)
                .ok_or_else(|| format!("invalid shadow_outbox state '{raw}'"))?,
        ),
        None => None,
    };
    Ok(serde_json::json!({
        "branch_id": branch_id,
        "state": parsed_state,
        "limit": limit,
    }))
}

fn build_outbox_promote_req(
    branch_hex: &str,
    outbox_id_hex: &str,
    receipt_json: &str,
    approved_at_ns: i64,
    now_ns: i64,
    finalize_state_raw: Option<&str>,
) -> Result<serde_json::Value, String> {
    let branch_id = parse_hex_16(branch_hex)?;
    let outbox_id = parse_hex_16(outbox_id_hex)?;
    let receipt: ApprovalReceipt = serde_json::from_str(receipt_json)
        .map_err(|e| format!("invalid approval receipt JSON: {e}"))?;
    let finalize_state = match finalize_state_raw {
        Some(raw) => Some(
            ShadowOutboxState::parse_str(raw)
                .ok_or_else(|| format!("invalid shadow_outbox finalize_state '{raw}'"))?,
        ),
        None => None,
    };
    Ok(serde_json::json!({
        "branch_id": branch_id,
        "outbox_id": outbox_id,
        "receipt": receipt,
        "approved_at_ns": approved_at_ns,
        "now_ns": now_ns,
        "finalize_state": finalize_state,
    }))
}

fn build_outbox_discard_req(
    session_hex: &str,
    keep_branch_hex: &str,
    now_ns: i64,
) -> Result<serde_json::Value, String> {
    let session_id = parse_hex_16(session_hex)?;
    let keep_branch_id = parse_hex_16(keep_branch_hex)?;
    Ok(serde_json::json!({
        "session_id": session_id,
        "keep_branch_id": keep_branch_id,
        "now_ns": now_ns,
    }))
}

struct ContextIrInput<'a> {
    session_hex: &'a str,
    epoch: u64,
    worktree_oid_hex: &'a str,
    raw_goal: &'a str,
    active_invariant_ids: Vec<String>,
    failed_check_ids: Vec<String>,
    policy_denial_ids: Vec<String>,
    touched_files: Vec<String>,
    open_constraints: Vec<String>,
    max_tokens: u32,
}

fn build_context_ir_export_req(input: ContextIrInput<'_>) -> Result<serde_json::Value, String> {
    let invariant_header = InvariantHeader {
        session_id: parse_hex_16(input.session_hex)?,
        epoch: input.epoch,
        active_invariant_ids: input.active_invariant_ids,
        failed_check_ids: input.failed_check_ids,
        policy_denial_ids: input.policy_denial_ids,
        worktree_oid: parse_hex_32(input.worktree_oid_hex)?,
    };
    Ok(serde_json::json!({
        "invariant_header": invariant_header,
        "raw_goal": input.raw_goal,
        "touched_files": input.touched_files,
        "open_constraints": input.open_constraints,
        "max_tokens": input.max_tokens,
    }))
}

struct CachePinInput<'a> {
    lease_id_hex: &'a str,
    provider_id: &'a str,
    model_id: &'a str,
    prefix_sha256_hex: &'a str,
    tokens: u32,
    ttl_secs: u32,
    write_premium_bp: u32,
    read_discount_bp: u32,
    min_cache_tokens: u32,
    trust_rank_raw: &'a str,
    expected_hit_rate_bp: u32,
    isolated_cache_key: bool,
    now_ns: Option<i64>,
}

fn build_cache_pin_req(input: CachePinInput<'_>) -> Result<serde_json::Value, String> {
    let spec = KvPrefixLeaseSpec {
        lease_id: parse_hex_16(input.lease_id_hex)?,
        provider_id: input.provider_id.to_owned(),
        model_id: input.model_id.to_owned(),
        prefix_sha256: parse_hex_32(input.prefix_sha256_hex)?,
        prefix_tokens: input.tokens,
        ttl_secs: input.ttl_secs,
        write_premium_bp: input.write_premium_bp,
        read_discount_bp: input.read_discount_bp,
        min_cache_tokens: input.min_cache_tokens,
        trust_rank: parse_trust_rank(input.trust_rank_raw)?,
        isolated_cache_key: input.isolated_cache_key,
    };
    Ok(serde_json::json!({
        "spec": spec,
        "expected_hit_rate_bp": input.expected_hit_rate_bp,
        "now_ns": input.now_ns,
    }))
}

fn build_cache_explain_req(
    tokens: u32,
    ttl_secs: u32,
    write_premium_bp: u32,
    read_discount_bp: u32,
    expected_hit_rate_bp: u32,
    isolated_cache_key: bool,
) -> serde_json::Value {
    let spec = KvPrefixLeaseSpec {
        lease_id: [0u8; 16],
        provider_id: String::from("default"),
        model_id: String::from("default"),
        prefix_sha256: [0u8; 32],
        prefix_tokens: tokens,
        ttl_secs,
        write_premium_bp,
        read_discount_bp,
        min_cache_tokens: 1_024,
        trust_rank: TrustRank::VerifiedArtifact,
        isolated_cache_key,
    };
    serde_json::json!({
        "spec": spec,
        "expected_hit_rate_bp": expected_hit_rate_bp,
        "now_ns": serde_json::Value::Null,
    })
}

fn build_rules_promote_req(
    rule_id: &str,
    clean_control_ok: bool,
    planted_positive_ok: bool,
    detector_id: Option<&str>,
    clean_digest_hex: Option<&str>,
    planted_digest_hex: Option<&str>,
    bucket_deterministic: bool,
) -> Result<serde_json::Value, String> {
    let liveness_receipt = match (detector_id, clean_digest_hex, planted_digest_hex) {
        (None, None, None) if !bucket_deterministic => serde_json::Value::Null,
        (Some(det), Some(clean_raw), Some(planted_raw)) => {
            let det = det.trim();
            if det.is_empty()
                || det.len() > 128
                || det
                    .chars()
                    .any(|c| c.is_control() || srx_proto::is_invisible_format(c))
            {
                return Err("detector_id must be non-empty, <= 128 bytes, and safe".to_owned());
            }
            let clean_control_digest = parse_hex_32(clean_raw)?;
            let planted_positive_digest = parse_hex_32(planted_raw)?;
            serde_json::json!({
                "detector_id": det,
                "clean_control_digest": clean_control_digest,
                "planted_positive_digest": planted_positive_digest,
                "clean_control_ok": clean_control_ok,
                "planted_positive_ok": planted_positive_ok,
                "bucket_deterministic": bucket_deterministic,
            })
        }
        _ => {
            return Err(
                "supply all of --detector-id, --clean-digest, and --planted-digest together"
                    .to_owned(),
            );
        }
    };
    Ok(serde_json::json!({
        "rule_id": rule_id,
        "clean_control_ok": clean_control_ok,
        "planted_positive_ok": planted_positive_ok,
        "liveness_receipt": liveness_receipt,
        "now_ns": serde_json::Value::Null,
    }))
}

fn build_rules_list_req(state: Option<&str>) -> Result<serde_json::Value, String> {
    let parsed_state = match state {
        Some(raw) => Some(
            LocalRuleState::parse_str(raw)
                .ok_or_else(|| format!("invalid local rule state '{raw}'"))?,
        ),
        None => None,
    };
    Ok(serde_json::json!({ "state": parsed_state }))
}

#[cfg(unix)]
fn now_ns() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as i64)
        .unwrap_or(0)
}

#[cfg(not(unix))]
pub fn cmd_frontier(_action: FrontierAction, _global_json: bool) -> Result<(), String> {
    Err("srx frontier requires Unix domain socket support".to_owned())
}

/// Dispatches `srx frontier` subcommands over `srxd`'s `Client` socket.
#[cfg(unix)]
pub fn cmd_frontier(action: FrontierAction, global_json: bool) -> Result<(), String> {
    match action {
        FrontierAction::ReplayFork {
            turn_id,
            session,
            parent_turn_id,
            turn_seq,
            exec_mode,
            worktree_oid,
            tape_cas_digest,
            env_canon_sha256,
            keep_branch,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = build_replay_fork_req(ReplayForkInput {
                turn_id_hex: &turn_id,
                session_hex: &session,
                parent_turn_id_hex: parent_turn_id.as_deref(),
                turn_seq,
                exec_mode_raw: &exec_mode,
                worktree_oid_hex: &worktree_oid,
                tape_cas_digest_hex: &tape_cas_digest,
                env_canon_sha256_hex: &env_canon_sha256,
                keep_branch_hex: keep_branch.as_deref(),
                created_ns: now_ns(),
            })?;
            let val: serde_json::Value = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_REPLAY_BRANCH_FORK,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let discarded = val["discarded_outboxes"].as_u64().unwrap_or(0);
            print_or_json(
                &val,
                json || global_json,
                &format!("discarded_outboxes={discarded}"),
            )
        }
        FrontierAction::ReplayInspect {
            session,
            limit,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = build_replay_inspect_req(&session, limit)?;
            let val: serde_json::Value = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_REPLAY_TAPE_INSPECT,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let count = val["turns"].as_array().map_or(0, Vec::len);
            print_or_json(&val, json || global_json, &format!("turns={count}"))
        }
        FrontierAction::OutboxList {
            branch,
            state,
            limit,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = build_outbox_list_req(&branch, state.as_deref(), limit)?;
            let val: serde_json::Value =
                rpc_call_structured(&dir, SocketPlane::Client, rpc_kind::CMD_OUTBOX_LIST, &req)
                    .map_err(|e| e.to_string())?;
            let count = val["entries"].as_array().map_or(0, Vec::len);
            print_or_json(&val, json || global_json, &format!("entries={count}"))
        }
        FrontierAction::OutboxPromote {
            branch,
            outbox_id,
            receipt_json,
            approved_at_ns,
            finalize_state,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = build_outbox_promote_req(
                &branch,
                &outbox_id,
                &receipt_json,
                approved_at_ns,
                now_ns(),
                finalize_state.as_deref(),
            )?;
            let val: serde_json::Value = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_OUTBOX_PROMOTE,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let state = val["entry"]["state"].as_str().unwrap_or("unknown");
            print_or_json(&val, json || global_json, &format!("state={state}"))
        }
        FrontierAction::OutboxDiscard {
            session,
            keep_branch,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = build_outbox_discard_req(&session, &keep_branch, now_ns())?;
            let val: serde_json::Value = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_OUTBOX_DISCARD,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let count = val["discarded_count"].as_u64().unwrap_or(0);
            print_or_json(&val, json || global_json, &format!("discarded={count}"))
        }
        FrontierAction::ContextIrExport {
            session,
            epoch,
            worktree_oid,
            goal,
            active_invariants,
            failed_checks,
            policy_denials,
            touched_files,
            open_constraints,
            max_tokens,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = build_context_ir_export_req(ContextIrInput {
                session_hex: &session,
                epoch,
                worktree_oid_hex: &worktree_oid,
                raw_goal: &goal,
                active_invariant_ids: active_invariants,
                failed_check_ids: failed_checks,
                policy_denial_ids: policy_denials,
                touched_files,
                open_constraints,
                max_tokens,
            })?;
            let val: serde_json::Value = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_CONTEXT_IR_EXPORT,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let toks = val["packet"]["estimated_tokens"].as_u64().unwrap_or(0);
            print_or_json(
                &val,
                json || global_json,
                &format!("estimated_tokens={toks}"),
            )
        }
        FrontierAction::CacheExplain {
            tokens,
            ttl,
            write_premium_bp,
            read_discount_bp,
            expected_bp,
            isolated,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = build_cache_explain_req(
                tokens,
                ttl,
                write_premium_bp,
                read_discount_bp,
                expected_bp,
                isolated,
            );
            let val: serde_json::Value =
                rpc_call_structured(&dir, SocketPlane::Client, rpc_kind::CMD_CACHE_EXPLAIN, &req)
                    .map_err(|e| e.to_string())?;
            let bp = val["breakeven_hit_rate_bp"].as_u64().unwrap_or(0);
            let admitted = val["admitted"].as_bool().unwrap_or(false);
            print_or_json(
                &val,
                json || global_json,
                &format!("breakeven_bp={bp} admitted={admitted}"),
            )
        }
        FrontierAction::CachePin {
            lease_id,
            provider_id,
            model_id,
            prefix_sha256,
            tokens,
            ttl,
            write_premium_bp,
            read_discount_bp,
            min_cache_tokens,
            trust_rank,
            expected_bp,
            isolated,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = build_cache_pin_req(CachePinInput {
                lease_id_hex: &lease_id,
                provider_id: &provider_id,
                model_id: &model_id,
                prefix_sha256_hex: &prefix_sha256,
                tokens,
                ttl_secs: ttl,
                write_premium_bp,
                read_discount_bp,
                min_cache_tokens,
                trust_rank_raw: &trust_rank,
                expected_hit_rate_bp: expected_bp,
                isolated_cache_key: isolated,
                now_ns: Some(now_ns()),
            })?;
            let val: serde_json::Value = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_CACHE_LEASE_PIN,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let expires = val["lease"]["expires_ns"].as_i64().unwrap_or(0);
            print_or_json(&val, json || global_json, &format!("expires_ns={expires}"))
        }
        FrontierAction::RulesList {
            state,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = build_rules_list_req(state.as_deref())?;
            let val: serde_json::Value =
                rpc_call_structured(&dir, SocketPlane::Client, rpc_kind::CMD_RULE_LIST, &req)
                    .map_err(|e| e.to_string())?;
            let count = val["rules"].as_array().map_or(0, Vec::len);
            print_or_json(&val, json || global_json, &format!("rules={count}"))
        }
        FrontierAction::RulesInspect {
            rule_id,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = serde_json::json!({ "rule_id": rule_id });
            let val: serde_json::Value =
                rpc_call_structured(&dir, SocketPlane::Client, rpc_kind::CMD_RULE_INSPECT, &req)
                    .map_err(|e| e.to_string())?;
            let state = val["rule"]["state"].as_str().unwrap_or("unknown");
            print_or_json(&val, json || global_json, &format!("{rule_id}: {state}"))
        }
        FrontierAction::RulesPromote {
            rule_id,
            clean_control_ok,
            planted_positive_ok,
            detector_id,
            clean_digest,
            planted_digest,
            deterministic,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = build_rules_promote_req(
                &rule_id,
                clean_control_ok,
                planted_positive_ok,
                detector_id.as_deref(),
                clean_digest.as_deref(),
                planted_digest.as_deref(),
                deterministic,
            )?;
            let val: serde_json::Value =
                rpc_call_structured(&dir, SocketPlane::Client, rpc_kind::CMD_RULE_PROMOTE, &req)
                    .map_err(|e| e.to_string())?;
            let state = val["rule"]["state"].as_str().unwrap_or("unknown");
            print_or_json(&val, json || global_json, &format!("{rule_id}: {state}"))
        }
        FrontierAction::RulesQuarantine {
            rule_id,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = serde_json::json!({
                "rule_id": rule_id,
                "now_ns": serde_json::Value::Null,
            });
            let val: serde_json::Value = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_RULE_QUARANTINE,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let state = val["rule"]["state"].as_str().unwrap_or("unknown");
            print_or_json(&val, json || global_json, &format!("{rule_id}: {state}"))
        }
    }
}

#[cfg(test)]
mod frontier_cli_tests {
    use super::*;

    #[test]
    fn parse_hex_16_accepts_valid_and_rejects_malformed() {
        let ok = parse_hex_16("00112233445566778899aabbccddeeff")
            .unwrap_or_else(|e| panic!("expected valid hex16: {e}"));
        assert_eq!(ok[0], 0x00);
        assert_eq!(ok[15], 0xff);
        assert!(parse_hex_16("0011").is_err());
        assert!(parse_hex_16("zzzz2233445566778899aabbccddeeff").is_err());
        assert!(parse_hex_16("00112233445566778899aabbccddee\u{202E}f").is_err());
    }

    #[test]
    fn request_builders_match_srxd_frontier_schema() {
        let hex32 = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let fork = build_replay_fork_req(ReplayForkInput {
            turn_id_hex: "44444444444444444444444444444444",
            session_hex: "11111111111111111111111111111111",
            parent_turn_id_hex: Some("00000000000000000000000000000001"),
            turn_seq: 7,
            exec_mode_raw: "stub_replayed",
            worktree_oid_hex: hex32,
            tape_cas_digest_hex: hex32,
            env_canon_sha256_hex: hex32,
            keep_branch_hex: Some("22222222222222222222222222222222"),
            created_ns: 123,
        })
        .unwrap_or_else(|e| panic!("fork req: {e}"));
        assert_eq!(fork["turn"]["turn_seq"], 7);
        assert_eq!(fork["turn"]["exec_mode"], "stub_replayed");
        assert_eq!(fork["keep_branch_id"].as_array().map(Vec::len), Some(16));
        assert!(
            build_replay_fork_req(ReplayForkInput {
                turn_id_hex: "44444444444444444444444444444444",
                session_hex: "11111111111111111111111111111111",
                parent_turn_id_hex: None,
                turn_seq: 1,
                exec_mode_raw: "invalid_mode",
                worktree_oid_hex: hex32,
                tape_cas_digest_hex: hex32,
                env_canon_sha256_hex: hex32,
                keep_branch_hex: None,
                created_ns: 1,
            })
            .is_err()
        );

        let replay = build_replay_inspect_req("11111111111111111111111111111111", 25)
            .unwrap_or_else(|e| panic!("replay req: {e}"));
        assert_eq!(replay["limit"], 25);
        assert_eq!(replay["session_id"].as_array().map(Vec::len), Some(16));

        let outbox = build_outbox_list_req("22222222222222222222222222222222", Some("trapped"), 10)
            .unwrap_or_else(|e| panic!("outbox req: {e}"));
        assert_eq!(outbox["state"], "trapped");
        assert!(
            build_outbox_list_req("22222222222222222222222222222222", Some("bogus"), 10).is_err()
        );

        let receipt = ApprovalReceipt {
            receipt_id: [1u8; 16],
            host_node_id: [2u8; 32],
            device_id: [3u8; 16],
            session_id: srx_proto::SessionId([4u8; 16]),
            request_id: [5u8; 16],
            challenge_nonce: [6u8; 32],
            card_display_digest: srx_proto::Sha256Digest([7u8; 32]),
            action_digest: srx_proto::ContentDigest([8u8; 32]),
            decision: srx_proto::ApprovalDecision::ApproveOnce,
            expires_ns: 500,
            signature: srx_proto::HardwareSig::Ed25519([9u8; 64]),
        };
        let receipt_json =
            serde_json::to_string(&receipt).unwrap_or_else(|e| panic!("receipt json: {e}"));
        let promote = build_outbox_promote_req(
            "22222222222222222222222222222222",
            "55555555555555555555555555555555",
            &receipt_json,
            400,
            450,
            Some("promoted"),
        )
        .unwrap_or_else(|e| panic!("promote req: {e}"));
        assert_eq!(promote["approved_at_ns"], 400);
        assert_eq!(promote["finalize_state"], "promoted");
        assert!(
            build_outbox_promote_req(
                "22222222222222222222222222222222",
                "55555555555555555555555555555555",
                "{bad}",
                400,
                450,
                None,
            )
            .is_err()
        );

        let discard = build_outbox_discard_req(
            "11111111111111111111111111111111",
            "33333333333333333333333333333333",
            99,
        )
        .unwrap_or_else(|e| panic!("discard req: {e}"));
        assert_eq!(discard["now_ns"], 99);

        let ir = build_context_ir_export_req(ContextIrInput {
            session_hex: "11111111111111111111111111111111",
            epoch: 3,
            worktree_oid_hex: hex32,
            raw_goal: "Verify ADR-0038",
            active_invariant_ids: vec!["INV-1".to_owned()],
            failed_check_ids: Vec::new(),
            policy_denial_ids: Vec::new(),
            touched_files: vec!["crates/srx/src/frontier_cli.rs".to_owned()],
            open_constraints: vec!["pure Rust".to_owned()],
            max_tokens: 4_096,
        })
        .unwrap_or_else(|e| panic!("context ir req: {e}"));
        assert_eq!(ir["invariant_header"]["epoch"], 3);
        assert_eq!(ir["max_tokens"], 4_096);

        let cache = build_cache_explain_req(4_096, 300, 2_500, 9_000, 2_500, false);
        assert_eq!(cache["spec"]["prefix_tokens"], 4_096);
        assert_eq!(cache["spec"]["ttl_secs"], 300);

        let pin = build_cache_pin_req(CachePinInput {
            lease_id_hex: "66666666666666666666666666666666",
            provider_id: "anthropic",
            model_id: "claude-sonnet",
            prefix_sha256_hex: hex32,
            tokens: 4_096,
            ttl_secs: 300,
            write_premium_bp: 2_500,
            read_discount_bp: 9_000,
            min_cache_tokens: 1_024,
            trust_rank_raw: "verified_artifact",
            expected_hit_rate_bp: 3_000,
            isolated_cache_key: true,
            now_ns: Some(77),
        })
        .unwrap_or_else(|e| panic!("cache pin req: {e}"));
        assert_eq!(pin["spec"]["provider_id"], "anthropic");
        assert_eq!(pin["expected_hit_rate_bp"], 3_000);
        assert!(parse_hex_32("aa").is_err());
        assert!(parse_trust_rank("invalid").is_err());

        assert_eq!(
            build_rules_list_req(Some("active")).unwrap_or_else(|e| panic!("rules req: {e}"))["state"],
            "active"
        );
        assert!(build_rules_list_req(Some("unknown")).is_err());

        let promote_none = build_rules_promote_req("r1", false, false, None, None, None, false)
            .unwrap_or_else(|e| panic!("promote none: {e}"));
        assert!(promote_none["liveness_receipt"].is_null());

        let hex32_b = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let promote_full = build_rules_promote_req(
            "r1",
            true,
            true,
            Some("ast-det"),
            Some(hex32),
            Some(hex32_b),
            true,
        )
        .unwrap_or_else(|e| panic!("promote full: {e}"));
        assert_eq!(promote_full["liveness_receipt"]["detector_id"], "ast-det");
        assert_eq!(
            promote_full["liveness_receipt"]["bucket_deterministic"],
            true
        );
        assert!(
            build_rules_promote_req("r1", true, true, Some("ast-det"), Some(hex32), None, true)
                .is_err()
        );
        assert!(
            build_rules_promote_req(
                "r1",
                true,
                true,
                Some("ast-det"),
                Some("bad"),
                Some(hex32_b),
                true
            )
            .is_err()
        );
    }
}
