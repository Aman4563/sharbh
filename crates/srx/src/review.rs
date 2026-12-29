//! Plain-English `srx review` CLI commands (`0x0DD0..=0x0DD4`, `ADR-0040`).

#[cfg(unix)]
use crate::client::rpc_call_structured;
#[cfg(unix)]
use crate::default_state_dir;
use crate::print_or_json;
use clap::Subcommand;
#[cfg(unix)]
use srx_proto::{
    AUTOCLEAR_GLOBAL_SCOPE_ID, CasDigestReq, ConflictCheckReq, DismissAck, DismissedFeedbackRecord,
    ReceiptBlobV1, ReviewDecideReq, ReviewDisposition, ReviewFreezeReq, ReviewProofGetReq,
    ReviewProofGetResp, ReviewQueueStatusResp, ReviewTier, ReviewUnitIdReq, ReviewUnitListReq,
    ReviewUnitSummary, SemanticConflict, SocketPlane, WalkthroughPayload, rpc_kind,
};
#[cfg(not(unix))]
use srx_proto::{
    AUTOCLEAR_GLOBAL_SCOPE_ID, ReviewDisposition, ReviewProofGetResp, ReviewTier,
    WalkthroughPayload,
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
    /// Show the proof receipt and optional failure walkthrough for one review item.
    Show {
        review_id: String,
        /// Expand cleared obligation details on Auto-Verified items.
        #[arg(long)]
        cleared: bool,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Record a disposition for one review item with optimistic CAS verification.
    Decide {
        review_id: String,
        #[arg(long)]
        disposition: String,
        #[arg(long)]
        reason: Option<String>,
        #[arg(long)]
        expires_ns: Option<i64>,
        /// Use Admin socket plane (required for break-glass).
        #[arg(long)]
        admin: bool,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Batch-approve all open Auto-Verified review items pending shadow soak.
    BatchApprove {
        #[arg(long)]
        repo: Option<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Freeze auto-clear immediately on the daemon control lane.
    FreezeAutoclear {
        #[arg(long)]
        reason: String,
        #[arg(long, default_value = "global")]
        scope: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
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

/// Parses a CLI disposition string into [`ReviewDisposition`].
pub fn parse_disposition_cli(
    kind: &str,
    reason: Option<String>,
    expires_ns: Option<i64>,
) -> Result<ReviewDisposition, String> {
    let norm = kind.trim().to_ascii_lowercase();
    match norm.as_str() {
        "fix-code" | "fix_code" => Ok(ReviewDisposition::FixCode),
        "batch-approve" | "batch_approve" => Ok(ReviewDisposition::BatchApprove),
        "accept-risk" | "accept_risk" => {
            let reason_text = reason
                .ok_or_else(|| "accept-risk requires --reason".to_owned())?;
            let exp = expires_ns
                .ok_or_else(|| "accept-risk requires --expires-ns".to_owned())?;
            let disp = ReviewDisposition::AcceptRisk {
                reason: validate_clean_text(&reason_text, "reason", 1024)?,
                expires_ns: exp,
            };
            disp.validate(None).map_err(str::to_owned)?;
            Ok(disp)
        }
        "break-glass" | "break_glass" => {
            let reason_text = reason
                .ok_or_else(|| "break-glass requires --reason".to_owned())?;
            let disp = ReviewDisposition::BreakGlass {
                reason: validate_clean_text(&reason_text, "reason", 1024)?,
            };
            disp.validate(None).map_err(str::to_owned)?;
            Ok(disp)
        }
        other => Err(format!(
            "unknown disposition '{other}'; expected fix-code, accept-risk, batch-approve, or break-glass"
        )),
    }
}

/// Normalizes a CLI freeze scope (`global` or `<repo_id>`) into canonical `autoclear:*`.
pub fn normalize_freeze_scope(scope: &str) -> Result<String, String> {
    let trimmed = validate_clean_text(scope, "scope", 128)?;
    if trimmed == "global" || trimmed == AUTOCLEAR_GLOBAL_SCOPE_ID {
        return Ok(AUTOCLEAR_GLOBAL_SCOPE_ID.to_owned());
    }
    if let Some(rest) = trimmed.strip_prefix("autoclear:") {
        if rest.is_empty() {
            return Err("scope after 'autoclear:' must be non-empty".to_owned());
        }
        return Ok(trimmed);
    }
    let full = format!("autoclear:{trimmed}");
    if full.len() > 128 {
        return Err("normalized freeze scope exceeds 128 bytes".to_owned());
    }
    Ok(full)
}

/// Formats a [`ReviewTier`] label in developer vocabulary or verbose engine vocabulary.
pub fn format_tier_label(tier: ReviewTier, verbose: bool) -> &'static str {
    if verbose {
        tier.as_str()
    } else {
        match tier {
            ReviewTier::AutoVerified => "Auto-Verified",
            ReviewTier::StandardReview => "Standard Review",
            ReviewTier::WalkthroughRequired => "Walkthrough Required",
        }
    }
}

/// Formats a [`ReviewProofGetResp`] using two-vocabulary labels and cleared collapse rules.
pub fn format_proof_summary(resp: &ReviewProofGetResp, cleared: bool, verbose: bool) -> String {
    let id_hex = srx_policy::sha256_hex_lower(&resp.receipt.review_id);
    let item_word = if verbose { "ReviewUnit" } else { "review item" };
    let receipt_word = if verbose {
        "ReviewReceiptCard"
    } else {
        "proof receipt"
    };
    let walk_word = if verbose {
        "WalkthroughPayload"
    } else {
        "failure walkthrough"
    };
    let mut lines = vec![
        format!(
            "{item_word} {}: [{}]",
            &id_hex[..16],
            format_tier_label(resp.receipt.tier, verbose)
        ),
        format!("{receipt_word}: {}", resp.receipt.trigger_sentence),
    ];
    if !resp.receipt.claim_proven.is_empty() {
        lines.push(format!("proven: {}", resp.receipt.claim_proven));
    }
    if resp.receipt.tier != ReviewTier::AutoVerified || cleared {
        lines.push(format!("obligations: {}", resp.obligations.len()));
        for ob in &resp.obligations {
            lines.push(format!(
                "  - {} ({}, satisfied={})",
                ob.scope_symbol,
                ob.kind.as_str(),
                ob.satisfied
            ));
        }
    } else {
        lines.push("obligations: collapsed (pass --cleared to inspect)".to_owned());
    }
    if let Some(ref w) = resp.walkthrough {
        match w {
            WalkthroughPayload::Counterexample(card) => {
                lines.push(format!(
                    "{walk_word}: input={} expected={} actual={} steps={}",
                    card.concrete_input,
                    card.expected,
                    card.actual,
                    card.state_steps.len()
                ));
            }
            WalkthroughPayload::EscalationPath {
                entry_symbol,
                protected_root,
                call_chain_summary,
                missing_edge_reason,
            } => {
                lines.push(format!(
                    "{walk_word}: entry={entry_symbol} root={} chain={call_chain_summary} reason={missing_edge_reason}",
                    protected_root.as_deref().unwrap_or("none")
                ));
            }
        }
    }
    lines.join("\n")
}

/// Executes the default `srx review` 3-tier queue list view.
pub fn cmd_review_default_list(
    repo: Option<String>,
    cursor: Option<String>,
    limit: u32,
    state_dir: Option<PathBuf>,
    global_json: bool,
    verbose: bool,
) -> Result<(), String> {
    #[cfg(not(unix))]
    {
        let _ = (repo, cursor, limit, state_dir, global_json, verbose);
        Err("srx review daemon RPC requires Unix domain sockets".to_owned())
    }
    #[cfg(unix)]
    {
        let _ = cursor;
        let repo_id = match repo {
            Some(r) => validate_clean_text(&r, "repo", 128)?,
            None => "default".to_owned(),
        };
        let dir = state_dir.unwrap_or_else(default_state_dir);
        let status: ReviewQueueStatusResp = rpc_call_structured(
            &dir,
            SocketPlane::Client,
            rpc_kind::CMD_REVIEW_QUEUE_STATUS,
            &serde_json::json!({ "repo_id": repo_id }),
        )
        .map_err(|e| e.to_string())?;
        let units: Vec<ReviewUnitSummary> = rpc_call_structured(
            &dir,
            SocketPlane::Client,
            rpc_kind::CMD_REVIEW_UNIT_LIST,
            &ReviewUnitListReq {
                task_id: None,
                limit,
            },
        )
        .map_err(|e| e.to_string())?;
        let mut proofs = Vec::new();
        for u in &units {
            if let Ok(p) = rpc_call_structured::<_, ReviewProofGetResp>(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_REVIEW_PROOF_GET,
                &ReviewProofGetReq {
                    review_id: u.review_id,
                },
            ) {
                proofs.push(p);
            }
        }
        let load_word = if verbose {
            "pending_human_count"
        } else {
            "review load"
        };
        let mut lines = vec![format!(
            "{load_word}: {}/{} paused={} frozen={} epochs=({}, {})",
            status.pending_human_count,
            status.max_pending_human,
            status.dispatch_paused,
            status.effective_frozen,
            status.global_epoch,
            status.repo_epoch
        )];
        for tier in [
            ReviewTier::WalkthroughRequired,
            ReviewTier::StandardReview,
            ReviewTier::AutoVerified,
        ] {
            let group: Vec<&ReviewProofGetResp> =
                proofs.iter().filter(|p| p.receipt.tier == tier).collect();
            lines.push(format!(
                "{} ({})",
                format_tier_label(tier, verbose),
                group.len()
            ));
            for item in group {
                lines.push(format!(
                    "  {} — {}",
                    Uuid::from_bytes(item.receipt.review_id),
                    item.receipt.trigger_sentence
                ));
            }
        }
        let val = serde_json::json!({ "status": status, "items": proofs });
        print_or_json(&val, global_json, &lines.join("\n"))
    }
}

/// Executes a `srx review` subcommand.
pub fn cmd_review(action: ReviewAction, global_json: bool, verbose: bool) -> Result<(), String> {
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
        #[cfg(unix)]
        ReviewAction::Show {
            review_id,
            cleared,
            state_dir,
            json,
        } => {
            let use_json = json || global_json;
            let req = ReviewProofGetReq {
                review_id: parse_hex_or_uuid_16(&review_id, "review_id")?,
            };
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: ReviewProofGetResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_REVIEW_PROOF_GET,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let human = format_proof_summary(&resp, cleared, verbose);
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            print_or_json(&val, use_json, &human)
        }
        #[cfg(unix)]
        ReviewAction::Decide {
            review_id,
            disposition,
            reason,
            expires_ns,
            admin,
            state_dir,
            json,
        } => {
            let use_json = json || global_json;
            let id = parse_hex_or_uuid_16(&review_id, "review_id")?;
            let parsed_disp = parse_disposition_cli(&disposition, reason, expires_ns)?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let proof: ReviewProofGetResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_REVIEW_PROOF_GET,
                &ReviewProofGetReq { review_id: id },
            )
            .map_err(|e| e.to_string())?;
            let plane = if admin || matches!(parsed_disp, ReviewDisposition::BreakGlass { .. }) {
                SocketPlane::Admin
            } else {
                SocketPlane::Client
            };
            let req = ReviewDecideReq {
                review_id: id,
                disposition: parsed_disp,
                expected_global_epoch: proof.global_epoch,
                expected_repo_epoch: proof.repo_epoch,
                expected_tier: proof.receipt.tier,
                expected_proof_bundle_blake3: proof.proof_bundle_blake3,
                expected_wave_digest: proof.wave_digest,
            };
            let resp: serde_json::Value =
                rpc_call_structured(&dir, plane, rpc_kind::CMD_REVIEW_DECIDE, &req)
                    .map_err(|e| e.to_string())?;
            let human = format!(
                "decided {}: disposition={}",
                Uuid::from_bytes(id),
                req.disposition.as_str()
            );
            print_or_json(&resp, use_json, &human)
        }
        #[cfg(unix)]
        ReviewAction::BatchApprove {
            repo,
            state_dir,
            json,
        } => {
            let use_json = json || global_json;
            let _ = repo;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let units: Vec<ReviewUnitSummary> = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_REVIEW_UNIT_LIST,
                &ReviewUnitListReq {
                    task_id: None,
                    limit: 200,
                },
            )
            .map_err(|e| e.to_string())?;
            let mut approved = Vec::new();
            for unit in units {
                let Ok(proof) = rpc_call_structured::<_, ReviewProofGetResp>(
                    &dir,
                    SocketPlane::Client,
                    rpc_kind::CMD_REVIEW_PROOF_GET,
                    &ReviewProofGetReq {
                        review_id: unit.review_id,
                    },
                ) else {
                    continue;
                };
                if proof.receipt.tier == ReviewTier::AutoVerified
                    && proof.receipt.batch_approval_required
                {
                    let req = ReviewDecideReq {
                        review_id: unit.review_id,
                        disposition: ReviewDisposition::BatchApprove,
                        expected_global_epoch: proof.global_epoch,
                        expected_repo_epoch: proof.repo_epoch,
                        expected_tier: proof.receipt.tier,
                        expected_proof_bundle_blake3: proof.proof_bundle_blake3,
                        expected_wave_digest: proof.wave_digest,
                    };
                    if rpc_call_structured::<_, serde_json::Value>(
                        &dir,
                        SocketPlane::Client,
                        rpc_kind::CMD_REVIEW_DECIDE,
                        &req,
                    )
                    .is_ok()
                    {
                        approved.push(Uuid::from_bytes(unit.review_id).to_string());
                    }
                }
            }
            let val = serde_json::json!({ "approved_count": approved.len(), "approved": approved });
            let human = format!("batch-approved {} review item(s)", approved.len());
            print_or_json(&val, use_json, &human)
        }
        #[cfg(unix)]
        ReviewAction::FreezeAutoclear {
            reason,
            scope,
            state_dir,
            json,
        } => {
            let use_json = json || global_json;
            let scope_id = normalize_freeze_scope(&scope)?;
            let req = ReviewFreezeReq {
                scope_id: scope_id.clone(),
                reason: validate_clean_text(&reason, "reason", 256)?,
            };
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: serde_json::Value = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_REVIEW_FREEZE_AUTOCLEAR,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let human = format!("froze {scope_id}: reason={}", req.reason);
            print_or_json(&resp, use_json, &human)
        }
        #[cfg(not(unix))]
        _ => Err("srx review daemon RPC requires Unix domain sockets".to_owned()),
    }
}

#[cfg(test)]
mod review_cli_tests {
    use super::*;
    use srx_proto::{
        EvidenceRef, EvidenceRefKind, EvidenceRefStatus, ObligationKind, ProofObligation,
        ReviewReceiptCard,
    };

    #[test]
    fn disposition_and_scope_parsing_validate_inputs() {
        assert_eq!(
            parse_disposition_cli("fix-code", None, None),
            Ok(ReviewDisposition::FixCode)
        );
        assert_eq!(
            parse_disposition_cli("batch-approve", None, None),
            Ok(ReviewDisposition::BatchApprove)
        );
        assert!(parse_disposition_cli("accept-risk", None, Some(10)).is_err());
        assert!(parse_disposition_cli("accept-risk", Some("ok".to_owned()), None).is_err());
        assert!(parse_disposition_cli("break-glass", None, None).is_err());
        assert!(parse_disposition_cli("bogus", None, None).is_err());
        assert_eq!(
            normalize_freeze_scope("global"),
            Ok("autoclear:global".to_owned())
        );
        assert_eq!(
            normalize_freeze_scope("sharbh"),
            Ok("autoclear:sharbh".to_owned())
        );
        assert!(normalize_freeze_scope("autoclear:").is_err());
    }

    #[test]
    fn two_vocabulary_formatting_and_cleared_collapse() {
        let resp = ReviewProofGetResp {
            receipt: ReviewReceiptCard {
                review_id: [0x11; 16],
                tier: ReviewTier::AutoVerified,
                trigger_sentence: "All mechanical checks passed.".to_owned(),
                claim_proven: "Formatting only.".to_owned(),
                unverified_assumptions: Vec::new(),
                batch_approval_required: true,
                policy_epoch: 1,
                effective_frozen: false,
            },
            obligations: vec![ProofObligation {
                obligation_id: [0x22; 16],
                kind: ObligationKind::FormatOnly,
                scope_symbol: "scip:a.rs#f".to_owned(),
                satisfied: true,
                evidence_refs: vec![EvidenceRef {
                    kind: EvidenceRefKind::Lane0Mechanical,
                    blake3_digest: [0x33; 32],
                    producer_tier: 0,
                    status: EvidenceRefStatus::Passed,
                    counterfactual_diff_digest: None,
                }],
                assumption_summary: String::new(),
            }],
            walkthrough: None,
            walkthrough_cas_blake3: None,
            global_epoch: 1,
            repo_epoch: 1,
            proof_bundle_blake3: [0x44; 32],
            wave_digest: [0x55; 32],
        };

        let dev_collapsed = format_proof_summary(&resp, false, false);
        assert!(dev_collapsed.contains("review item"));
        assert!(dev_collapsed.contains("Auto-Verified"));
        assert!(dev_collapsed.contains("proof receipt"));
        assert!(dev_collapsed.contains("collapsed"));
        assert!(!dev_collapsed.contains("scip:a.rs#f"));

        let dev_cleared = format_proof_summary(&resp, true, false);
        assert!(dev_cleared.contains("scip:a.rs#f"));

        let verb = format_proof_summary(&resp, true, true);
        assert!(verb.contains("ReviewUnit"));
        assert!(verb.contains("AutoVerified"));
        assert!(verb.contains("ReviewReceiptCard"));
    }
}
