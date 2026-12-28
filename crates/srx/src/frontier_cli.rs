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
    DEFAULT_KV_PREFIX_LEASE_TTL_SECS, KvPrefixLeaseSpec, LocalRuleState, ShadowOutboxState,
    TrustRank,
};
use std::path::PathBuf;

/// Subcommands under `srx frontier`.
#[derive(Debug, Subcommand)]
pub enum FrontierAction {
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
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = serde_json::json!({
                "rule_id": rule_id,
                "clean_control_ok": clean_control_ok,
                "planted_positive_ok": planted_positive_ok,
                "now_ns": serde_json::Value::Null,
            });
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

        let discard = build_outbox_discard_req(
            "11111111111111111111111111111111",
            "33333333333333333333333333333333",
            99,
        )
        .unwrap_or_else(|e| panic!("discard req: {e}"));
        assert_eq!(discard["now_ns"], 99);

        let cache = build_cache_explain_req(4_096, 300, 2_500, 9_000, 2_500, false);
        assert_eq!(cache["spec"]["prefix_tokens"], 4_096);
        assert_eq!(cache["spec"]["ttl_secs"], 300);

        assert_eq!(
            build_rules_list_req(Some("active")).unwrap_or_else(|e| panic!("rules req: {e}"))["state"],
            "active"
        );
        assert!(build_rules_list_req(Some("unknown")).is_err());
    }
}
