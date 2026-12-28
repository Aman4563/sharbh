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
