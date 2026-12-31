//! Deterministic `DecisionModel`, hard-abort state machine, and 3-zone KV cache planner (`ADR-0034`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::time::Instant;

/// Maximum decision budget (milliseconds) before returning `HaltAbstain`.
pub const DECISION_TIMEOUT_MS: u64 = 50;

/// Maximum buffered receipts held by [`DecisionReceiptBatcher`].
pub const MAX_PENDING_DECISION_RECEIPTS: usize = 256;

/// Canonical status written on synthetic tool results created by a hard abort.
pub const CANCELLED_BY_USER_STEER_STATUS: &str = "cancelled_by_user_steer";

/// Basis points (`0..=10_000`) for conformal probability metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Bps(pub u16);

impl Bps {
    /// Constructs a validated basis-point value (`0..=10_000`).
    pub const fn new(value: u16) -> Option<Self> {
        if value <= 10_000 {
            Some(Self(value))
        } else {
            None
        }
    }
}

/// Closed action enum returned by [`DecisionModel::decide`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecisionAction {
    Continue,
    InvokeTool {
        tool_name: String,
    },
    HaltSuccess {
        verifier_receipt_id: String,
        worktree_tree_oid: [u8; 32],
    },
    HaltAbstain {
        reason: String,
    },
    HaltFail {
        reason: String,
    },
}

/// Snapshot evaluated by [`DecisionModel::decide`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisionContext {
    pub round: u32,
    pub max_rounds: u32,
    pub stalls: u32,
    pub max_stalls: u32,
    pub next_tool: Option<String>,
    pub current_tree_oid: [u8; 32],
    pub verified_tree_oid: Option<[u8; 32]>,
    pub verifier_receipt_id: Option<String>,
    pub completion_claimed: bool,
    pub policy_denied: bool,
    pub elapsed_ms: u64,
}

/// Audit receipt emitted for each decision step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisionReceipt {
    pub action: DecisionAction,
    pub conformal_p_value_bps: Option<Bps>,
    pub latency_us: u64,
    pub worktree_tree_oid: [u8; 32],
}

/// In-process decision engine governing loop continuation and verified halting.
pub trait DecisionModel: Send + Sync {
    fn decide(&self, ctx: &DecisionContext) -> DecisionReceipt;
}

/// Zero-network deterministic [`DecisionModel`] enforcing TOCTOU tree-OID checks.
#[derive(Debug, Clone, Copy, Default)]
pub struct DeterministicDecisionModel;

impl DecisionModel for DeterministicDecisionModel {
    fn decide(&self, ctx: &DecisionContext) -> DecisionReceipt {
        let start = Instant::now();
        let action = if ctx.policy_denied {
            DecisionAction::HaltFail {
                reason: "policy_denied".to_owned(),
            }
        } else if ctx.elapsed_ms > DECISION_TIMEOUT_MS {
            DecisionAction::HaltAbstain {
                reason: "decision_timeout_ms_exceeded".to_owned(),
            }
        } else if ctx.round >= ctx.max_rounds {
            DecisionAction::HaltFail {
                reason: "max_rounds_exceeded".to_owned(),
            }
        } else if ctx.stalls >= ctx.max_stalls {
            DecisionAction::HaltAbstain {
                reason: "max_stalls_exceeded".to_owned(),
            }
        } else if let Some(tool) = ctx.next_tool.as_deref().filter(|s| !s.trim().is_empty()) {
            DecisionAction::InvokeTool {
                tool_name: tool.to_owned(),
            }
        } else if ctx.completion_claimed {
            match (
                ctx.verifier_receipt_id
                    .as_deref()
                    .filter(|s| !s.trim().is_empty()),
                ctx.verified_tree_oid,
            ) {
                (None, _) => DecisionAction::HaltAbstain {
                    reason: "missing_verifier_receipt".to_owned(),
                },
                (Some(receipt_id), Some(verified)) => {
                    if verified == ctx.current_tree_oid {
                        DecisionAction::HaltSuccess {
                            verifier_receipt_id: receipt_id.to_owned(),
                            worktree_tree_oid: ctx.current_tree_oid,
                        }
                    } else {
                        DecisionAction::HaltAbstain {
                            reason: "worktree_tree_oid_toctou_mismatch".to_owned(),
                        }
                    }
                }
                (Some(_), None) => DecisionAction::HaltAbstain {
                    reason: "worktree_tree_oid_toctou_mismatch".to_owned(),
                },
            }
        } else {
            DecisionAction::Continue
        };

        let elapsed_us = start.elapsed().as_micros();
        let latency_us = u64::try_from(elapsed_us).unwrap_or(u64::MAX);
        DecisionReceipt {
            action,
            conformal_p_value_bps: None,
            latency_us,
            worktree_tree_oid: ctx.current_tree_oid,
        }
    }
}

/// Bounded batcher for [`DecisionReceipt`] records flushed synchronously before side effects.
#[derive(Debug, Default)]
pub struct DecisionReceiptBatcher {
    pending: Vec<DecisionReceipt>,
    flushed_total: usize,
    dropped_total: usize,
}

impl DecisionReceiptBatcher {
    /// Creates an empty batcher.
    pub fn new() -> Self {
        Self::default()
    }

    /// Buffers a receipt while keeping memory bounded by [`MAX_PENDING_DECISION_RECEIPTS`].
    pub fn push(&mut self, receipt: DecisionReceipt) {
        if self.pending.len() >= MAX_PENDING_DECISION_RECEIPTS {
            self.pending.remove(0);
            self.dropped_total = self.dropped_total.saturating_add(1);
        }
        self.pending.push(receipt);
    }

    /// Number of receipts awaiting flush.
    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    /// Total receipts drained by [`Self::flush_sync`].
    pub fn flushed_total(&self) -> usize {
        self.flushed_total
    }

    /// Total oldest receipts evicted due to backpressure.
    pub fn dropped_total(&self) -> usize {
        self.dropped_total
    }

    /// Synchronously drains all pending receipts for persistence before side effects or `HaltSuccess`.
    pub fn flush_sync(&mut self) -> Vec<DecisionReceipt> {
        let drained = std::mem::take(&mut self.pending);
        self.flushed_total = self.flushed_total.saturating_add(drained.len());
        drained
    }
}

/// Committed tool call tracked by [`HardAbortController`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommittedToolCall {
    pub tool_use_id: String,
    pub tool_name: String,
    pub has_result: bool,
}

/// Synthetic `tool_result` closing an unfinished committed call after a hard abort.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntheticToolResult {
    pub tool_use_id: String,
    pub status: &'static str,
    pub rollback_note: String,
}

/// Active phase of the agent turn for hard-abort semantics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbortPhase {
    Idle,
    StreamingText,
    PartialToolArgs,
    ExecutingTools,
}

/// Result of calling [`HardAbortController::abort_hard`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbortOutcome {
    pub new_worktree_epoch: u64,
    pub dropped_zone_c_bytes: usize,
    pub synthetic_results: Vec<SyntheticToolResult>,
    pub rollback_note: Option<String>,
}

/// State machine guaranteeing zero orphan `tool_result` frames on hard abort (`ADR-0034`).
#[derive(Debug, Clone)]
pub struct HardAbortController {
    worktree_epoch: u64,
    phase: AbortPhase,
    zone_c_buffer: String,
    committed_tools: Vec<CommittedToolCall>,
    completed_tool_ids: BTreeSet<String>,
}

impl Default for HardAbortController {
    fn default() -> Self {
        Self::new()
    }
}

impl HardAbortController {
    /// Creates a new controller at epoch `0` in [`AbortPhase::Idle`].
    pub fn new() -> Self {
        Self {
            worktree_epoch: 0,
            phase: AbortPhase::Idle,
            zone_c_buffer: String::new(),
            committed_tools: Vec::new(),
            completed_tool_ids: BTreeSet::new(),
        }
    }

    /// Current fencing epoch for CoW worktree operations.
    pub const fn worktree_epoch(&self) -> u64 {
        self.worktree_epoch
    }

    /// Active phase of the current turn.
    pub const fn phase(&self) -> AbortPhase {
        self.phase
    }

    /// Returns `true` when `epoch` matches the active worktree epoch.
    pub const fn is_epoch_current(&self, epoch: u64) -> bool {
        self.worktree_epoch == epoch
    }

    /// Enters [`AbortPhase::StreamingText`] with a clean Zone C buffer.
    pub fn begin_text_stream(&mut self) {
        self.phase = AbortPhase::StreamingText;
        self.zone_c_buffer.clear();
        self.committed_tools.clear();
        self.completed_tool_ids.clear();
    }

    /// Appends uncommitted streaming bytes to Zone C.
    pub fn push_zone_c_delta(&mut self, delta: &str) {
        self.zone_c_buffer.push_str(delta);
    }

    /// Enters [`AbortPhase::PartialToolArgs`] before any tool call commits.
    pub fn begin_partial_tool_args(&mut self) {
        self.phase = AbortPhase::PartialToolArgs;
    }

    /// Commits tool calls for execution and transitions to [`AbortPhase::ExecutingTools`].
    pub fn commit_tool_calls(&mut self, calls: Vec<CommittedToolCall>) {
        self.phase = AbortPhase::ExecutingTools;
        self.committed_tools = calls;
        self.completed_tool_ids.clear();
        for call in &self.committed_tools {
            if call.has_result {
                self.completed_tool_ids.insert(call.tool_use_id.clone());
            }
        }
    }

    /// Marks one committed tool call as completed with a real result.
    pub fn record_tool_result(&mut self, tool_use_id: &str) {
        self.completed_tool_ids.insert(tool_use_id.to_owned());
        for call in &mut self.committed_tools {
            if call.tool_use_id == tool_use_id {
                call.has_result = true;
            }
        }
    }

    /// Executes a deterministic hard abort: drops Zone C, bumps `worktree_epoch`,
    /// and emits synthetic closures only for unfinished committed calls in [`AbortPhase::ExecutingTools`].
    pub fn abort_hard(&mut self, reason: &str) -> AbortOutcome {
        let dropped_zone_c_bytes = self.zone_c_buffer.len();
        self.zone_c_buffer.clear();
        self.worktree_epoch = self.worktree_epoch.saturating_add(1);
        let new_worktree_epoch = self.worktree_epoch;

        let mut synthetic_results = Vec::new();
        let rollback_note = match self.phase {
            AbortPhase::ExecutingTools => {
                let note = format!("hard abort at worktree_epoch={new_worktree_epoch}: {reason}");
                let mut emitted = BTreeSet::new();
                for call in &mut self.committed_tools {
                    let already_done =
                        call.has_result || self.completed_tool_ids.contains(&call.tool_use_id);
                    if already_done || !emitted.insert(call.tool_use_id.clone()) {
                        continue;
                    }
                    call.has_result = true;
                    self.completed_tool_ids.insert(call.tool_use_id.clone());
                    synthetic_results.push(SyntheticToolResult {
                        tool_use_id: call.tool_use_id.clone(),
                        status: CANCELLED_BY_USER_STEER_STATUS,
                        rollback_note: note.clone(),
                    });
                }
                if synthetic_results.is_empty() {
                    None
                } else {
                    Some(note)
                }
            }
            AbortPhase::Idle | AbortPhase::StreamingText | AbortPhase::PartialToolArgs => None,
        };

        self.committed_tools.clear();
        self.completed_tool_ids.clear();
        self.phase = AbortPhase::Idle;

        AbortOutcome {
            new_worktree_epoch,
            dropped_zone_c_bytes,
            synthetic_results,
            rollback_note,
        }
    }
}

/// Three-zone append-only KV prefix descriptor (`ADR-0034`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KvZoneLayout {
    pub zone_a_tokens: u32,
    pub zone_b_tokens: u32,
    pub zone_c_tokens: u32,
    pub tainted_or_isolated: bool,
}

/// Cache placement decision derived from [`KvZoneLayout::plan_cache`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KvCachePlan {
    pub cache_enabled: bool,
    pub breakpoint_after_zone_b: bool,
    pub zone_a_b_immutable_tokens: u32,
}

impl KvZoneLayout {
    /// Projects a four-zone `ADR-0038` layout onto the legacy three-zone view.
    pub const fn from_four_zones(layout: &KvFourZoneLayout) -> Self {
        Self {
            zone_a_tokens: layout
                .zone0_tools_tokens
                .saturating_add(layout.zone1_repo_spec_tokens),
            zone_b_tokens: layout.zone2_history_and_header_tokens,
            zone_c_tokens: layout.zone3_live_tail_tokens,
            tainted_or_isolated: layout.tainted_or_isolated,
        }
    }

    /// Computes cache eligibility and breakpoint placement with taint isolation.
    pub fn plan_cache(
        &self,
        provider_min_cache_tokens: u32,
        provider_has_isolated_cache_keys: bool,
    ) -> KvCachePlan {
        let immutable = self.zone_a_tokens.saturating_add(self.zone_b_tokens);
        let cache_enabled = !self.tainted_or_isolated || provider_has_isolated_cache_keys;
        let threshold = provider_min_cache_tokens.clamp(1_024, 4_096);
        let breakpoint_after_zone_b = cache_enabled && immutable >= threshold;
        KvCachePlan {
            cache_enabled,
            breakpoint_after_zone_b,
            zone_a_b_immutable_tokens: immutable,
        }
    }
}

/// Frozen `Zone 0` tool manifest token ceiling (`ADR-0038` §4).
pub const ZONE0_FROZEN_MAX_TOKENS: u32 = 1_400;
/// `Zone 2` stays immutable until total cached prefix reaches `75%` of context window (`ADR-0038` §4).
pub const ZONE2_IMMUTABLE_WATERMARK_PCT: u32 = 75;

/// Four-zone append-only KV prefix descriptor (`ADR-0038` §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KvFourZoneLayout {
    pub zone0_tools_tokens: u32,
    pub zone1_repo_spec_tokens: u32,
    pub zone2_history_and_header_tokens: u32,
    pub zone3_live_tail_tokens: u32,
    pub context_window_tokens: u32,
    pub tainted_or_isolated: bool,
}

/// Cache placement decision derived from [`KvFourZoneLayout::plan_four_zone_cache`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KvFourZonePlan {
    pub cache_enabled: bool,
    pub breakpoint_1_after_zone1: bool,
    pub zone0_within_cap: bool,
    pub zone2_immutable: bool,
    pub zone3_cached: bool,
    pub prefix_bp1_tokens: u32,
}

impl KvFourZoneLayout {
    /// Plans breakpoint 1 (`Zone 0 + Zone 1`), `Zone 2` watermark immutability, and uncached `Zone 3`.
    pub fn plan_four_zone_cache(
        &self,
        provider_min_cache_tokens: u32,
        provider_has_isolated_cache_keys: bool,
    ) -> KvFourZonePlan {
        let zone0_within_cap = self.zone0_tools_tokens <= ZONE0_FROZEN_MAX_TOKENS;
        let prefix_bp1_tokens = self
            .zone0_tools_tokens
            .saturating_add(self.zone1_repo_spec_tokens);
        let cache_enabled = !self.tainted_or_isolated || provider_has_isolated_cache_keys;
        let threshold = provider_min_cache_tokens.clamp(1_024, 4_096);
        let breakpoint_1_after_zone1 =
            cache_enabled && zone0_within_cap && prefix_bp1_tokens >= threshold;
        let used_bp012 = prefix_bp1_tokens.saturating_add(self.zone2_history_and_header_tokens);
        let zone2_immutable = u64::from(used_bp012).saturating_mul(100)
            < u64::from(self.context_window_tokens)
                .saturating_mul(u64::from(ZONE2_IMMUTABLE_WATERMARK_PCT));
        KvFourZonePlan {
            cache_enabled,
            breakpoint_1_after_zone1,
            zone0_within_cap,
            zone2_immutable,
            zone3_cached: false,
            prefix_bp1_tokens,
        }
    }
}

/// Plans four-zone KV caching for an assembled prompt using [`KvFourZoneLayout::plan_four_zone_cache`].
#[allow(clippy::too_many_arguments)]
pub fn plan_assembled_prompt_cache(
    assembler: &crate::prompt::PromptAssembler,
    assembled: &crate::prompt::AssembledPrompt,
    repo_spec_text: &str,
    history_and_header_tokens: u32,
    live_tail_tokens: u32,
    context_window_tokens: u32,
    tainted_or_isolated: bool,
    provider_min_cache_tokens: u32,
    provider_has_isolated_cache_keys: bool,
) -> KvFourZonePlan {
    let zone0_tools_tokens = crate::prompt::approx_tokens(&assembler.frozen_tools().join(" "));
    let zone1_repo_spec_tokens = crate::prompt::approx_tokens(&assembled.system_prompt)
        .saturating_add(crate::prompt::approx_tokens(repo_spec_text));
    let layout = KvFourZoneLayout {
        zone0_tools_tokens,
        zone1_repo_spec_tokens,
        zone2_history_and_header_tokens: history_and_header_tokens,
        zone3_live_tail_tokens: live_tail_tokens,
        context_window_tokens,
        tainted_or_isolated,
    };
    layout.plan_four_zone_cache(provider_min_cache_tokens, provider_has_isolated_cache_keys)
}

/// Maximum number of `HardToReverse` prompts batched in one [`AskQuestionBatch`] (`RFC-H1`).
pub const MAX_REVERSIBILITY_PROMPT_BATCH: usize = 5;

/// Broad decision category evaluated by [`classify_reversibility`] (`RFC-H1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DecisionCategory {
    FormatOnly,
    DocsOnly,
    PrivateRefactor,
    Other,
}

/// Candidate agent choice evaluated before auto-applying a taste default (`RFC-H1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecisionRequest {
    pub decision_key: String,
    pub prompt: String,
    pub category: DecisionCategory,
    pub changed_paths: Vec<String>,
    pub ast_category_ref: Option<[u8; 32]>,
    pub graph_completeness: srx_proto::GraphCompleteness,
    pub reached_protected_roots: Vec<String>,
    pub task_kind: srx_proto::TaskKind,
}

const MAX_PROMPT_TEXT_BYTES: usize = 512;

fn is_protected_or_unsafe_decision_path(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed != raw || raw.chars().any(srx_proto::is_invisible_or_control) {
        return true;
    }
    let norm = raw.replace('\\', "/");
    if norm.split('/').any(|seg| seg == "..") {
        return true;
    }
    srx_policy::is_review_protected_path(&norm)
}

fn sanitize_prompt_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len().min(MAX_PROMPT_TEXT_BYTES));
    for ch in raw.chars() {
        let mapped = if matches!(ch, '\r' | '\n' | '\t') {
            ' '
        } else if srx_proto::is_invisible_or_control(ch) {
            continue;
        } else {
            ch
        };
        if out.len().saturating_add(mapped.len_utf8()) > MAX_PROMPT_TEXT_BYTES {
            break;
        }
        out.push(mapped);
    }
    out
}

/// Classifies a [`DecisionRequest`] fail-closed (`RFC-H1` Section 5).
///
/// Only AST-verified `FormatOnly` and `DocsOnly` decisions outside protected paths and
/// protected reachability roots return [`srx_proto::Reversibility::Reversible`].
pub fn classify_reversibility(req: &DecisionRequest, safe_mode: bool) -> srx_proto::Reversibility {
    if safe_mode
        || req.graph_completeness != srx_proto::GraphCompleteness::Exact
        || !matches!(
            req.category,
            DecisionCategory::FormatOnly | DecisionCategory::DocsOnly
        )
        || req.ast_category_ref.is_none_or(|r| r == [0u8; 32])
        || req.changed_paths.is_empty()
        || !req.reached_protected_roots.is_empty()
        || req
            .changed_paths
            .iter()
            .any(|p| is_protected_or_unsafe_decision_path(p))
    {
        return srx_proto::Reversibility::HardToReverse;
    }
    srx_proto::Reversibility::Reversible
}

/// Non-blocking undo receipt emitted when a reversible taste default is applied silently.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UndoToast {
    pub restore_point_id: [u8; 16],
    pub decision_key: String,
    pub default_value: String,
}

/// Batches deferred `HardToReverse` decisions into bounded [`crate::orchestrator::AskQuestionBatch`] prompts.
pub struct ReversibilityPromptBatch;

impl ReversibilityPromptBatch {
    /// Splits `items` into chunks of at most [`MAX_REVERSIBILITY_PROMPT_BATCH`] (`5`) prompts.
    pub fn chunk_into_batches(
        items: Vec<DecisionRequest>,
    ) -> Vec<crate::orchestrator::AskQuestionBatch> {
        if items.is_empty() {
            return Vec::new();
        }
        let mut batches = Vec::new();
        let mut current = Vec::with_capacity(MAX_REVERSIBILITY_PROMPT_BATCH);
        for item in items {
            let clean_prompt = sanitize_prompt_text(&item.prompt);
            let question = if clean_prompt.trim().is_empty() {
                let clean_key = sanitize_prompt_text(&item.decision_key);
                let label = if clean_key.trim().is_empty() {
                    "unnamed"
                } else {
                    clean_key.trim()
                };
                format!("Approve decision '{label}'?")
            } else {
                clean_prompt
            };
            current.push(crate::orchestrator::AskQuestionItem {
                question,
                options: vec!["Approve".to_owned(), "Reject".to_owned()],
                is_multi_select: false,
            });
            if current.len() == MAX_REVERSIBILITY_PROMPT_BATCH {
                batches.push(crate::orchestrator::AskQuestionBatch {
                    questions: std::mem::take(&mut current),
                });
            }
        }
        if !current.is_empty() {
            batches.push(crate::orchestrator::AskQuestionBatch { questions: current });
        }
        batches
    }
}

/// Session-scoped runtime `DeliveryMode` tracker with one-way lock to `Verified` on protected edits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionDeliveryState {
    mode: srx_proto::DeliveryMode,
    locked_verified: bool,
}

impl Default for SessionDeliveryState {
    fn default() -> Self {
        Self {
            mode: srx_proto::DeliveryMode::Verified,
            locked_verified: false,
        }
    }
}

impl SessionDeliveryState {
    /// Creates a new state starting in `mode` (unlocked until a protected path is observed).
    pub const fn new(mode: srx_proto::DeliveryMode) -> Self {
        Self {
            mode,
            locked_verified: false,
        }
    }

    /// Returns the effective delivery mode (`Verified` when locked).
    pub const fn effective_mode(&self) -> srx_proto::DeliveryMode {
        if self.locked_verified {
            srx_proto::DeliveryMode::Verified
        } else {
            self.mode
        }
    }

    /// Returns `true` after any edit touched a review-protected path during this session.
    pub const fn is_locked_verified(&self) -> bool {
        self.locked_verified
    }

    /// Observes `changed_paths` and locks the session to `Verified` if any path is protected.
    pub fn observe_changed_paths(&mut self, changed_paths: &[String]) -> srx_proto::DeliveryMode {
        if changed_paths
            .iter()
            .any(|p| is_protected_or_unsafe_decision_path(p))
        {
            self.mode = srx_proto::DeliveryMode::Verified;
            self.locked_verified = true;
        }
        self.effective_mode()
    }

    /// Updates the delivery mode unless locked to `Verified` for the session lifetime.
    pub fn set_mode(
        &mut self,
        next: srx_proto::DeliveryMode,
    ) -> Result<srx_proto::DeliveryMode, crate::AgentError> {
        if self.locked_verified && next == srx_proto::DeliveryMode::Scratch {
            return Err(crate::AgentError::PolicyDenied {
                reason: "delivery mode locked to Verified for session lifetime after touching protected path".to_owned(),
            });
        }
        self.mode = next;
        Ok(self.effective_mode())
    }
}

#[cfg(test)]
mod havo_decision_tests {
    use super::*;
    use srx_proto::{DeliveryMode, GraphCompleteness, Reversibility, TaskKind};

    fn sample_req(category: DecisionCategory, key: &str) -> DecisionRequest {
        DecisionRequest {
            decision_key: key.to_owned(),
            prompt: format!("Approve {key}?"),
            category,
            changed_paths: vec!["src/lib.rs".to_owned()],
            ast_category_ref: Some([0x11; 32]),
            graph_completeness: GraphCompleteness::Exact,
            reached_protected_roots: Vec::new(),
            task_kind: TaskKind::Feature,
        }
    }

    #[test]
    fn classify_reversibility_enforces_rfc_h1_fail_closed_matrix() {
        let fmt_ok = sample_req(DecisionCategory::FormatOnly, "fmt:comma");
        assert_eq!(
            classify_reversibility(&fmt_ok, false),
            Reversibility::Reversible
        );
        assert_eq!(
            classify_reversibility(&fmt_ok, true),
            Reversibility::HardToReverse
        );

        let docs_ok = sample_req(DecisionCategory::DocsOnly, "docs:wrap");
        assert_eq!(
            classify_reversibility(&docs_ok, false),
            Reversibility::Reversible
        );

        let mut no_ref = fmt_ok.clone();
        no_ref.ast_category_ref = None;
        assert_eq!(
            classify_reversibility(&no_ref, false),
            Reversibility::HardToReverse
        );

        let private_ref = sample_req(DecisionCategory::PrivateRefactor, "refactor:local");
        assert_eq!(
            classify_reversibility(&private_ref, false),
            Reversibility::HardToReverse
        );

        let mut protected = fmt_ok.clone();
        protected.changed_paths = vec!["crates/srx-policy/policies/baseline.cedar".to_owned()];
        assert_eq!(
            classify_reversibility(&protected, false),
            Reversibility::HardToReverse
        );

        let mut reached = fmt_ok;
        reached.reached_protected_roots = vec!["crates/srx-policy/src/engine.rs".to_owned()];
        assert_eq!(
            classify_reversibility(&reached, false),
            Reversibility::HardToReverse
        );
    }

    #[test]
    fn reversibility_prompt_batch_chunks_at_most_five_valid_items() {
        assert!(ReversibilityPromptBatch::chunk_into_batches(Vec::new()).is_empty());

        for (count, expected_lens) in [(5usize, vec![5usize]), (6, vec![5, 1]), (11, vec![5, 5, 1])]
        {
            let items: Vec<DecisionRequest> = (0..count)
                .map(|i| {
                    let mut req = sample_req(DecisionCategory::Other, &format!("d:{i}"));
                    if i == 0 {
                        req.prompt.clear();
                    }
                    req
                })
                .collect();
            let batches = ReversibilityPromptBatch::chunk_into_batches(items);
            let lens: Vec<usize> = batches.iter().map(|b| b.questions.len()).collect();
            assert_eq!(lens, expected_lens);
            for b in batches {
                assert!(b.validate().is_ok());
            }
        }
    }

    #[test]
    fn session_delivery_state_locks_verified_on_protected_path() {
        let st = SessionDeliveryState::default();
        assert_eq!(st.effective_mode(), DeliveryMode::Verified);
        assert!(!st.is_locked_verified());

        let mut scratch = SessionDeliveryState::new(DeliveryMode::Scratch);
        assert_eq!(scratch.effective_mode(), DeliveryMode::Scratch);
        assert_eq!(
            scratch.observe_changed_paths(&["src/main.rs".to_owned()]),
            DeliveryMode::Scratch
        );
        assert!(!scratch.is_locked_verified());

        assert_eq!(
            scratch.observe_changed_paths(&["crates/srx-policy/schema/srx.cedarschema".to_owned()]),
            DeliveryMode::Verified
        );
        assert!(scratch.is_locked_verified());
        assert!(scratch.set_mode(DeliveryMode::Scratch).is_err());
        assert_eq!(
            scratch.set_mode(DeliveryMode::Verified).ok(),
            Some(DeliveryMode::Verified)
        );
    }

    #[test]
    fn classify_and_delivery_fail_closed_on_incomplete_graph_zero_ref_and_unsafe_paths() {
        let mut partial = sample_req(DecisionCategory::FormatOnly, "fmt:partial");
        partial.graph_completeness = GraphCompleteness::Partial;
        assert_eq!(
            classify_reversibility(&partial, false),
            Reversibility::HardToReverse
        );

        let mut zero_ref = sample_req(DecisionCategory::FormatOnly, "fmt:zero");
        zero_ref.ast_category_ref = Some([0u8; 32]);
        assert_eq!(
            classify_reversibility(&zero_ref, false),
            Reversibility::HardToReverse
        );

        let mut empty_paths = sample_req(DecisionCategory::FormatOnly, "fmt:empty");
        empty_paths.changed_paths.clear();
        assert_eq!(
            classify_reversibility(&empty_paths, false),
            Reversibility::HardToReverse
        );

        for bad_path in [
            r"crates\srx-policy\policies\baseline.cedar",
            "../src/lib.rs",
            "src/\u{202E}lib.rs",
        ] {
            let mut req = sample_req(DecisionCategory::FormatOnly, "fmt:bad-path");
            req.changed_paths = vec![bad_path.to_owned()];
            assert_eq!(
                classify_reversibility(&req, false),
                Reversibility::HardToReverse,
                "must fail closed for {bad_path:?}"
            );
            let mut st = SessionDeliveryState::new(DeliveryMode::Scratch);
            assert_eq!(
                st.observe_changed_paths(&[bad_path.to_owned()]),
                DeliveryMode::Verified,
                "must lock Verified for {bad_path:?}"
            );
            assert!(st.is_locked_verified());
        }

        let mut hostile = sample_req(DecisionCategory::Other, "k\u{202E}\x1b");
        hostile.prompt = "Approve \u{202E}this\x1b?".to_owned();
        let batches = ReversibilityPromptBatch::chunk_into_batches(vec![hostile]);
        let q = &batches[0].questions[0].question;
        assert!(!q.contains('\u{202E}'));
        assert!(!q.contains('\x1b'));
    }
}
