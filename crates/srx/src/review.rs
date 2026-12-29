//! Plain-English `srx review` CLI commands (`0x0DD0..=0x0DD4`, `ADR-0040`).

#[cfg(unix)]
use crate::client::rpc_call_structured;
#[cfg(unix)]
use crate::default_state_dir;
use crate::print_or_json;
use clap::Subcommand;
#[cfg(unix)]
use srx_proto::{
    CasDigestReq, ConflictCheckReq, DismissAck, DismissedFeedbackRecord, ReceiptBlobV1,
    ReviewUnitIdReq, ReviewUnitListReq, ReviewUnitSummary, SemanticConflict, SocketPlane, rpc_kind,
};
use srx_vcs::{ChangedFileHunks, group_hunks_deterministically};
use std::path::PathBuf;
#[cfg(unix)]
use std::time::{SystemTime, UNIX_EPOCH};
#[cfg(unix)]
use uuid::Uuid;

/// Subcommands under `srx review`.
#[derive(Debug, Subcommand)]
pub enum ReviewAction {
    /// Get one review unit by ID.
    Get {
        #[arg(long)]
        review_id: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// List review units stored by srxd.
    List {
        #[arg(long)]
        task_id: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: u32,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Dismiss a review finding using a formatting-invariant symbol fingerprint.
    Dismiss {
        #[arg(long)]
        repo_id: String,
        #[arg(long)]
        finding_id: String,
        #[arg(long)]
        ast_kind: String,
        #[arg(long)]
        symbol_name: String,
        #[arg(long)]
        rel_path: String,
        #[arg(long)]
        reason: String,
        #[arg(long)]
        actor_id: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Check unresolved semantic conflicts between two worktrees.
    Conflicts {
        #[arg(long)]
        worktree_a: String,
        #[arg(long)]
        worktree_b: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Fetch a secret-scrubbed verification receipt by BLAKE3 digest.
    Receipt {
        #[arg(long)]
        digest: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Group changed file paths into deterministic intent units offline.
    Group {
        #[arg(long = "file", required = true)]
        files: Vec<String>,
        #[arg(long)]
        json: bool,
    },
}

/// Parses a 32-character hex string or hyphenated UUID into a 16-byte array.
pub(crate) fn parse_hex_or_uuid_16(raw: &str, label: &str) -> Result<[u8; 16], String> {
    let trimmed = raw.trim();
    if let Ok(uuid) = uuid::Uuid::parse_str(trimmed) {
        return Ok(uuid.into_bytes());
    }
    let bytes = decode_hex_exact(trimmed, 16, label)?;
    let mut out = [0u8; 16];
    out.copy_from_slice(&bytes);
    Ok(out)
}

/// Parses a 64-character hex string into a 32-byte array.
pub(crate) fn parse_hex_32(raw: &str, label: &str) -> Result<[u8; 32], String> {
    let bytes = decode_hex_exact(raw.trim(), 32, label)?;
    let mut out = [0u8; 32];
    out.copy_from_slice(&bytes);
    Ok(out)
}

fn decode_hex_exact(raw: &str, expected_len: usize, label: &str) -> Result<Vec<u8>, String> {
    if raw.len() != expected_len * 2 {
        return Err(format!(
            "{label} must be {} hex characters",
            expected_len * 2
        ));
    }
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(expected_len);
    let mut idx = 0usize;
    while idx < bytes.len() {
        let hi = hex_nibble(bytes[idx], label)?;
        let lo = hex_nibble(bytes[idx + 1], label)?;
        out.push((hi << 4) | lo);
        idx += 2;
    }
    Ok(out)
}

fn hex_nibble(b: u8, label: &str) -> Result<u8, String> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(format!("{label} contains non-hex character")),
    }
}

/// Validates a non-empty bounded CLI identifier with zero control or invisible characters.
pub(crate) fn validate_clean_text(
    raw: &str,
    label: &str,
    max_bytes: usize,
) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > max_bytes
        || trimmed
            .chars()
            .any(|c| c.is_control() || srx_proto::is_invisible_format(c))
    {
        return Err(format!(
            "{label} must be 1..={max_bytes} bytes without control or invisible characters"
        ));
    }
    Ok(trimmed.to_owned())
}

#[cfg(unix)]
fn now_unix_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

/// Executes a `srx review` subcommand.
pub fn cmd_review(action: ReviewAction, global_json: bool) -> Result<(), String> {
    match action {
        ReviewAction::Group { files, json } => {
            let use_json = json || global_json;
            let changes: Vec<ChangedFileHunks> = files
                .into_iter()
                .enumerate()
                .map(|(idx, rel_path)| ChangedFileHunks {
                    rel_path,
                    hunk_ids: vec![format!("hunk:{idx}")],
                    symbol_keys: Vec::new(),
                })
                .collect();
            let groups = group_hunks_deterministically(&changes).map_err(|e| e.to_string())?;
            let human = format!("grouped {} intent unit(s)", groups.len());
            let val = serde_json::to_value(&groups).map_err(|e| e.to_string())?;
            print_or_json(&val, use_json, &human)
        }
        #[cfg(unix)]
        ReviewAction::Get {
            review_id,
            state_dir,
            json,
        } => {
            let use_json = json || global_json;
            let req = ReviewUnitIdReq {
                review_id: parse_hex_or_uuid_16(&review_id, "review_id")?,
            };
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: Option<ReviewUnitSummary> = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_REVIEW_UNIT_GET,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let human = match &resp {
                Some(unit) => format!(
                    "review {}: conflict_state={} completeness={}",
                    unit.change_id,
                    unit.conflict_state.as_str(),
                    unit.graph_completeness.as_str()
                ),
                None => "review unit not found".to_owned(),
            };
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            print_or_json(&val, use_json, &human)
        }
        #[cfg(unix)]
        ReviewAction::List {
            task_id,
            limit,
            state_dir,
            json,
        } => {
            let use_json = json || global_json;
            let parsed_task = match task_id {
                Some(raw) => Some(parse_hex_or_uuid_16(&raw, "task_id")?),
                None => None,
            };
            let req = ReviewUnitListReq {
                task_id: parsed_task,
                limit,
            };
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: Vec<ReviewUnitSummary> = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_REVIEW_UNIT_LIST,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let human = format!("{} review unit(s)", resp.len());
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            print_or_json(&val, use_json, &human)
        }
        #[cfg(unix)]
        ReviewAction::Dismiss {
            repo_id,
            finding_id,
            ast_kind,
            symbol_name,
            rel_path,
            reason,
            actor_id,
            state_dir,
            json,
        } => {
            let use_json = json || global_json;
            let symbol_fingerprint =
                srx_vcs::compute_symbol_fingerprint(&ast_kind, &symbol_name, &rel_path)
                    .map_err(|e| e.to_string())?;
            let req = DismissedFeedbackRecord {
                dismissal_id: Uuid::now_v7().into_bytes(),
                repo_id: validate_clean_text(&repo_id, "repo_id", 256)?,
                rule_or_finding_id: validate_clean_text(&finding_id, "finding_id", 256)?,
                symbol_fingerprint,
                reason: validate_clean_text(&reason, "reason", 512)?,
                actor_id: validate_clean_text(&actor_id, "actor_id", 128)?,
                created_ns: now_unix_ns(),
            };
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let ack: DismissAck = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_REVIEW_DISMISS_FEEDBACK,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let human = format!("dismissed finding stored={}", ack.stored);
            let val = serde_json::to_value(&ack).map_err(|e| e.to_string())?;
            print_or_json(&val, use_json, &human)
        }
        #[cfg(unix)]
        ReviewAction::Conflicts {
            worktree_a,
            worktree_b,
            state_dir,
            json,
        } => {
            let use_json = json || global_json;
            let req = ConflictCheckReq {
                worktree_a: validate_clean_text(&worktree_a, "worktree_a", 512)?,
                worktree_b: validate_clean_text(&worktree_b, "worktree_b", 512)?,
            };
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: Vec<SemanticConflict> = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_REVIEW_CONFLICTS_CHECK,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let human = format!("{} unresolved conflict(s)", resp.len());
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            print_or_json(&val, use_json, &human)
        }
        #[cfg(unix)]
        ReviewAction::Receipt {
            digest,
            state_dir,
            json,
        } => {
            let use_json = json || global_json;
            let req = CasDigestReq {
                blake3_digest: parse_hex_32(&digest, "digest")?,
            };
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: ReceiptBlobV1 =
                rpc_call_structured(&dir, SocketPlane::Client, rpc_kind::CMD_RECEIPT_FETCH, &req)
                    .map_err(|e| e.to_string())?;
            let human = format!(
                "receipt: passed={} failed={} skipped={} cost_usd_micros={}",
                resp.test_summary.passed,
                resp.test_summary.failed,
                resp.test_summary.skipped,
                resp.cost_usd_micros
            );
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            print_or_json(&val, use_json, &human)
        }
        #[cfg(not(unix))]
        _ => Err("srx review daemon RPC requires Unix domain sockets".to_owned()),
    }
}
