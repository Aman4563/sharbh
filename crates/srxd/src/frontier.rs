//! Verified execution, hybrid context, and local rule daemon RPC handlers (`0x0DB0..=0x0DBB`, `ADR-0038`).
//!
//! Keeps zero `L0 -> L4` dependency (`srxd` uses only `srx-proto`, `srx-policy`, `srx-kernel`,
//! and `srx-store`).

use crate::{DaemonError, DaemonRuntime};
use serde::{Deserialize, Serialize};
use srx_kernel::replay_outbox::{begin_outbox_promotion, finalize_outbox_promotion};
use srx_policy::{promote_local_rule_two_halves, quarantine_local_rule, validate_local_rule_draft};
use srx_proto::{
    ApprovalReceipt, ContextIrPacket, InvariantHeader, KvPrefixLeaseSpec, LocalAstRuleRecord,
    LocalRuleState, ReplayTurnRecordV2, ShadowOutboxEntry, ShadowOutboxState, TrustRank,
};
use std::collections::{BTreeMap, BTreeSet};

/// Maximum in-memory prefix leases held by `srxd` (`ADR-0038` §4).
pub const MAX_FRONTIER_PREFIX_LEASES: usize = 512;
/// Maximum in-memory local AST rules tracked by `srxd` (`ADR-0038` §5).
pub const MAX_FRONTIER_LOCAL_RULES: usize = 512;
/// Default token ceiling for exported [`ContextIrPacket`].
pub const FRONTIER_CONTEXT_IR_DEFAULT_MAX_TOKENS: u32 = 4_096;
/// Hard token ceiling for exported [`ContextIrPacket`].
pub const FRONTIER_CONTEXT_IR_HARD_MAX_TOKENS: u32 = 8_192;

fn now_ns() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as i64)
        .unwrap_or(0)
}

/// Pinned in-memory prompt-cache prefix lease entry inside `srxd`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinnedPrefixLease {
    pub spec: KvPrefixLeaseSpec,
    pub expires_ns: i64,
    pub hit_count: u64,
}

/// Daemon-side state for `ADR-0038` prefix leases and local zero-gradient AST rules.
#[derive(Default)]
pub struct FrontierState {
    prefix_leases: BTreeMap<[u8; 16], PinnedPrefixLease>,
    local_rules: BTreeMap<String, LocalAstRuleRecord>,
}

impl FrontierState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pin_prefix_lease(
        &mut self,
        spec: KvPrefixLeaseSpec,
        expected_hit_rate_bp: u32,
        ts_ns: i64,
    ) -> Result<PinnedPrefixLease, DaemonError> {
        if !spec.should_admit_cache_write(expected_hit_rate_bp) {
            return Err(DaemonError::Policy(format!(
                "kv prefix lease rejected (tokens={}, ttl_secs={}, expected_bp={expected_hit_rate_bp}, breakeven_bp={}, trust_rank={:?}, isolated={})",
                spec.prefix_tokens,
                spec.ttl_secs,
                spec.breakeven_hit_rate_bp(),
                spec.trust_rank,
                spec.isolated_cache_key
            )));
        }
        self.prefix_leases
            .retain(|_, entry| ts_ns <= entry.expires_ns);
        if self.prefix_leases.len() >= MAX_FRONTIER_PREFIX_LEASES
            && !self.prefix_leases.contains_key(&spec.lease_id)
            && let Some((&oldest_id, _)) = self
                .prefix_leases
                .iter()
                .min_by_key(|(_, entry)| entry.expires_ns)
        {
            self.prefix_leases.remove(&oldest_id);
        }
        let expires_ns =
            ts_ns.saturating_add(i64::from(spec.ttl_secs).saturating_mul(1_000_000_000));
        let entry = PinnedPrefixLease {
            spec,
            expires_ns,
            hit_count: 0,
        };
        self.prefix_leases
            .insert(entry.spec.lease_id, entry.clone());
        Ok(entry)
    }

    pub fn lookup_prefix_lease(
        &mut self,
        lease_id: [u8; 16],
        ts_ns: i64,
    ) -> Option<PinnedPrefixLease> {
        let expired = self
            .prefix_leases
            .get(&lease_id)
            .is_some_and(|entry| ts_ns > entry.expires_ns);
        if expired {
            self.prefix_leases.remove(&lease_id);
            return None;
        }
        let entry = self.prefix_leases.get_mut(&lease_id)?;
        entry.hit_count = entry.hit_count.saturating_add(1);
        Some(entry.clone())
    }

    pub fn insert_local_rule_draft(
        &mut self,
        workspace_trusted: bool,
        source_trust_ranks: &[TrustRank],
        rule: LocalAstRuleRecord,
    ) -> Result<LocalAstRuleRecord, DaemonError> {
        validate_local_rule_draft(workspace_trusted, source_trust_ranks, &rule)
            .map_err(|e| DaemonError::Policy(e.to_string()))?;
        if self.local_rules.len() >= MAX_FRONTIER_LOCAL_RULES
            && !self.local_rules.contains_key(&rule.rule_id)
        {
            return Err(DaemonError::BadRequest(
                "local rule registry capacity reached".to_owned(),
            ));
        }
        self.local_rules.insert(rule.rule_id.clone(), rule.clone());
        Ok(rule)
    }

    pub fn list_local_rules(&self, state: Option<LocalRuleState>) -> Vec<LocalAstRuleRecord> {
        self.local_rules
            .values()
            .filter(|rule| state.is_none_or(|s| rule.state == s))
            .cloned()
            .collect()
    }

    pub fn get_local_rule(&self, rule_id: &str) -> Option<LocalAstRuleRecord> {
        self.local_rules.get(rule_id).cloned()
    }
}

/// Request payload for `CMD_REPLAY_BRANCH_FORK` (`0x0DB0`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayBranchForkReq {
    pub turn: ReplayTurnRecordV2,
    pub keep_branch_id: Option<[u8; 16]>,
}

/// Response payload for `CMD_REPLAY_BRANCH_FORK` (`0x0DB0`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayBranchForkResp {
    pub turn_id: [u8; 16],
    pub discarded_outboxes: u64,
}

/// Request payload for `CMD_REPLAY_TAPE_INSPECT` (`0x0DB1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayTapeInspectReq {
    pub session_id: [u8; 16],
    pub limit: usize,
}

/// Response payload for `CMD_REPLAY_TAPE_INSPECT` (`0x0DB1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayTapeInspectResp {
    pub turns: Vec<ReplayTurnRecordV2>,
}

/// Request payload for `CMD_OUTBOX_LIST` (`0x0DB2`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutboxListReq {
    pub branch_id: [u8; 16],
    pub state: Option<ShadowOutboxState>,
    pub limit: usize,
}

/// Response payload for `CMD_OUTBOX_LIST` (`0x0DB2`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutboxListResp {
    pub entries: Vec<ShadowOutboxEntry>,
}

/// Request payload for `CMD_OUTBOX_PROMOTE` (`0x0DB3`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutboxPromoteReq {
    pub branch_id: [u8; 16],
    pub outbox_id: [u8; 16],
    pub receipt: ApprovalReceipt,
    pub approved_at_ns: i64,
    pub now_ns: i64,
    pub finalize_state: Option<ShadowOutboxState>,
}

/// Response payload for `CMD_OUTBOX_PROMOTE` (`0x0DB3`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutboxPromoteResp {
    pub entry: ShadowOutboxEntry,
}

/// Request payload for `CMD_OUTBOX_DISCARD` (`0x0DB4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutboxDiscardReq {
    pub session_id: [u8; 16],
    pub keep_branch_id: [u8; 16],
    pub now_ns: i64,
}

/// Response payload for `CMD_OUTBOX_DISCARD` (`0x0DB4`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutboxDiscardResp {
    pub discarded_count: u64,
}

/// Request payload for `CMD_CONTEXT_IR_EXPORT` (`0x0DB5`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContextIrExportReq {
    pub invariant_header: InvariantHeader,
    pub raw_goal: String,
    pub touched_files: Vec<String>,
    pub open_constraints: Vec<String>,
    pub max_tokens: u32,
}

/// Response payload for `CMD_CONTEXT_IR_EXPORT` (`0x0DB5`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContextIrExportResp {
    pub packet: ContextIrPacket,
}

/// Request payload for `CMD_CACHE_EXPLAIN` (`0x0DB6`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CacheExplainReq {
    pub spec: KvPrefixLeaseSpec,
    pub expected_hit_rate_bp: u32,
    pub now_ns: Option<i64>,
}

/// Response payload for `CMD_CACHE_EXPLAIN` (`0x0DB6`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CacheExplainResp {
    pub breakeven_hit_rate_bp: u32,
    pub admitted: bool,
    pub pinned_lease: Option<PinnedPrefixLease>,
}

/// Request payload for `CMD_CACHE_LEASE_PIN` (`0x0DB7`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CacheLeasePinReq {
    pub spec: KvPrefixLeaseSpec,
    pub expected_hit_rate_bp: u32,
    pub now_ns: Option<i64>,
}

/// Response payload for `CMD_CACHE_LEASE_PIN` (`0x0DB7`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CacheLeasePinResp {
    pub lease: PinnedPrefixLease,
}

/// Request payload for `CMD_RULE_LIST` (`0x0DB8`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleListReq {
    pub state: Option<LocalRuleState>,
}

/// Response payload for `CMD_RULE_LIST` (`0x0DB8`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleListResp {
    pub rules: Vec<LocalAstRuleRecord>,
}

/// Request payload for `CMD_RULE_INSPECT` (`0x0DB9`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleInspectReq {
    pub rule_id: String,
}

/// Response payload for `CMD_RULE_INSPECT` (`0x0DB9`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleInspectResp {
    pub rule: LocalAstRuleRecord,
}

/// Request payload for `CMD_RULE_PROMOTE` (`0x0DBA`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RulePromoteReq {
    pub rule_id: String,
    pub clean_control_ok: bool,
    pub planted_positive_ok: bool,
    pub now_ns: Option<i64>,
}

/// Response payload for `CMD_RULE_PROMOTE` (`0x0DBA`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RulePromoteResp {
    pub rule: LocalAstRuleRecord,
}

/// Request payload for `CMD_RULE_QUARANTINE` (`0x0DBB`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleQuarantineReq {
    pub rule_id: String,
    pub now_ns: Option<i64>,
}

/// Response payload for `CMD_RULE_QUARANTINE` (`0x0DBB`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleQuarantineResp {
    pub rule: LocalAstRuleRecord,
}

fn dedup_preserve_order(items: Vec<String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if !item.is_empty() && seen.insert(item.clone()) {
            out.push(item);
        }
    }
    out
}

fn strip_xml_block(mut input: String, open_tag: &str, close_tag: &str) -> String {
    while let Some(start) = input.find(open_tag) {
        if let Some(rel_end) = input[start..].find(close_tag) {
            let end = start + rel_end + close_tag.len();
            input.replace_range(start..end, "");
        } else {
            input.truncate(start);
            break;
        }
    }
    input
}

fn strip_reasoning(raw: &str) -> String {
    let no_think = strip_xml_block(raw.to_owned(), "<think>", "</think>");
    strip_xml_block(no_think, "<reasoning>", "</reasoning>")
        .trim()
        .to_owned()
}

fn approx_ir_tokens(
    header: &InvariantHeader,
    goal: &str,
    touched_files: &[String],
    open_constraints: &[String],
) -> u32 {
    let mut bytes = goal.len();
    for s in header
        .active_invariant_ids
        .iter()
        .chain(header.failed_check_ids.iter())
        .chain(header.policy_denial_ids.iter())
        .chain(touched_files.iter())
        .chain(open_constraints.iter())
    {
        bytes = bytes.saturating_add(s.len()).saturating_add(4);
    }
    u32::try_from((bytes as u64).div_ceil(4)).unwrap_or(u32::MAX)
}

impl DaemonRuntime {
    pub(crate) fn handle_replay_branch_fork(
        &self,
        req: &ReplayBranchForkReq,
    ) -> Result<ReplayBranchForkResp, DaemonError> {
        let store = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Io("kernel_db mutex poisoned".to_owned()))?;
        store
            .append_replay_turn_v2(&req.turn)
            .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
        let discarded_outboxes = if let Some(keep_branch) = req.keep_branch_id {
            store
                .discard_sibling_outboxes(&req.turn.session_id, &keep_branch, req.turn.created_ns)
                .map_err(|e| DaemonError::Io(e.to_string()))?
        } else {
            0
        };
        Ok(ReplayBranchForkResp {
            turn_id: req.turn.turn_id,
            discarded_outboxes,
        })
    }

    pub(crate) fn handle_replay_tape_inspect(
        &self,
        req: &ReplayTapeInspectReq,
    ) -> Result<ReplayTapeInspectResp, DaemonError> {
        let store = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Io("kernel_db mutex poisoned".to_owned()))?;
        let turns = store
            .list_replay_turns_v2(&req.session_id, req.limit)
            .map_err(|e| DaemonError::Io(e.to_string()))?;
        Ok(ReplayTapeInspectResp { turns })
    }

    pub(crate) fn handle_outbox_list(
        &self,
        req: &OutboxListReq,
    ) -> Result<OutboxListResp, DaemonError> {
        let store = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Io("kernel_db mutex poisoned".to_owned()))?;
        let entries = store
            .list_shadow_outbox(&req.branch_id, req.state, req.limit)
            .map_err(|e| DaemonError::Io(e.to_string()))?;
        Ok(OutboxListResp { entries })
    }

    pub(crate) fn handle_outbox_promote(
        &self,
        req: &OutboxPromoteReq,
    ) -> Result<OutboxPromoteResp, DaemonError> {
        let store = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Io("kernel_db mutex poisoned".to_owned()))?;
        let rows = store
            .list_shadow_outbox(&req.branch_id, None, 1_024)
            .map_err(|e| DaemonError::Io(e.to_string()))?;
        let entry = rows
            .into_iter()
            .find(|row| row.outbox_id == req.outbox_id)
            .ok_or_else(|| DaemonError::BadRequest("shadow_outbox entry not found".to_owned()))?;
        let promoting =
            begin_outbox_promotion(&entry, &req.receipt, req.approved_at_ns, req.now_ns)
                .map_err(|e| DaemonError::Policy(e.to_string()))?;
        let moved = store
            .transition_shadow_outbox_state(
                &req.outbox_id,
                ShadowOutboxState::Trapped,
                ShadowOutboxState::Promoting,
                promoting.approval_receipt_id,
                req.now_ns,
            )
            .map_err(|e| DaemonError::Io(e.to_string()))?;
        if !moved {
            return Err(DaemonError::BadRequest(
                "shadow_outbox entry state changed concurrently".to_owned(),
            ));
        }
        let final_entry = if let Some(target) = req.finalize_state {
            let done = finalize_outbox_promotion(&promoting, target, req.now_ns)
                .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
            let finalized = store
                .transition_shadow_outbox_state(
                    &req.outbox_id,
                    ShadowOutboxState::Promoting,
                    target,
                    done.approval_receipt_id,
                    req.now_ns,
                )
                .map_err(|e| DaemonError::Io(e.to_string()))?;
            if !finalized {
                return Err(DaemonError::BadRequest(
                    "shadow_outbox finalize transition failed".to_owned(),
                ));
            }
            done
        } else {
            promoting
        };
        Ok(OutboxPromoteResp { entry: final_entry })
    }

    pub(crate) fn handle_outbox_discard(
        &self,
        req: &OutboxDiscardReq,
    ) -> Result<OutboxDiscardResp, DaemonError> {
        let store = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Io("kernel_db mutex poisoned".to_owned()))?;
        let discarded_count = store
            .discard_sibling_outboxes(&req.session_id, &req.keep_branch_id, req.now_ns)
            .map_err(|e| DaemonError::Io(e.to_string()))?;
        Ok(OutboxDiscardResp { discarded_count })
    }

    pub(crate) fn handle_context_ir_export(
        &self,
        req: &ContextIrExportReq,
    ) -> Result<ContextIrExportResp, DaemonError> {
        let cap = req.max_tokens.clamp(
            FRONTIER_CONTEXT_IR_DEFAULT_MAX_TOKENS,
            FRONTIER_CONTEXT_IR_HARD_MAX_TOKENS,
        );
        let header = InvariantHeader {
            session_id: req.invariant_header.session_id,
            epoch: req.invariant_header.epoch,
            active_invariant_ids: dedup_preserve_order(
                req.invariant_header.active_invariant_ids.clone(),
            ),
            failed_check_ids: dedup_preserve_order(req.invariant_header.failed_check_ids.clone()),
            policy_denial_ids: dedup_preserve_order(req.invariant_header.policy_denial_ids.clone()),
            worktree_oid: req.invariant_header.worktree_oid,
        };
        let mut active_goal = strip_reasoning(&req.raw_goal);
        let mut touched_files = dedup_preserve_order(
            req.touched_files
                .iter()
                .map(|s| strip_reasoning(s))
                .collect(),
        );
        let mut open_constraints = dedup_preserve_order(
            req.open_constraints
                .iter()
                .map(|s| strip_reasoning(s))
                .collect(),
        );
        while approx_ir_tokens(&header, &active_goal, &touched_files, &open_constraints) > cap
            && !open_constraints.is_empty()
        {
            open_constraints.pop();
        }
        while approx_ir_tokens(&header, &active_goal, &touched_files, &open_constraints) > cap
            && !touched_files.is_empty()
        {
            touched_files.pop();
        }
        if approx_ir_tokens(&header, &active_goal, &touched_files, &open_constraints) > cap {
            let header_tokens = approx_ir_tokens(&header, "", &[], &[]);
            let avail_bytes = usize::try_from(cap.saturating_sub(header_tokens)).unwrap_or(0) * 4;
            let mut end = avail_bytes.min(active_goal.len());
            while end > 0 && !active_goal.is_char_boundary(end) {
                end -= 1;
            }
            active_goal.truncate(end);
        }
        let estimated_tokens =
            approx_ir_tokens(&header, &active_goal, &touched_files, &open_constraints);
        Ok(ContextIrExportResp {
            packet: ContextIrPacket {
                schema_ver: 1,
                invariant_header: header,
                active_goal,
                touched_files,
                open_constraints,
                estimated_tokens,
            },
        })
    }

    pub(crate) fn handle_cache_explain(
        &self,
        req: &CacheExplainReq,
    ) -> Result<CacheExplainResp, DaemonError> {
        let ts = req.now_ns.unwrap_or_else(now_ns);
        let mut state = self
            .frontier_state
            .lock()
            .map_err(|_| DaemonError::Io("frontier_state mutex poisoned".to_owned()))?;
        let pinned_lease = state.lookup_prefix_lease(req.spec.lease_id, ts);
        Ok(CacheExplainResp {
            breakeven_hit_rate_bp: req.spec.breakeven_hit_rate_bp(),
            admitted: req.spec.should_admit_cache_write(req.expected_hit_rate_bp),
            pinned_lease,
        })
    }

    pub(crate) fn handle_cache_lease_pin(
        &self,
        req: &CacheLeasePinReq,
    ) -> Result<CacheLeasePinResp, DaemonError> {
        let ts = req.now_ns.unwrap_or_else(now_ns);
        let mut state = self
            .frontier_state
            .lock()
            .map_err(|_| DaemonError::Io("frontier_state mutex poisoned".to_owned()))?;
        let lease = state.pin_prefix_lease(req.spec.clone(), req.expected_hit_rate_bp, ts)?;
        Ok(CacheLeasePinResp { lease })
    }

    pub(crate) fn handle_rule_list(&self, req: &RuleListReq) -> Result<RuleListResp, DaemonError> {
        let state = self
            .frontier_state
            .lock()
            .map_err(|_| DaemonError::Io("frontier_state mutex poisoned".to_owned()))?;
        Ok(RuleListResp {
            rules: state.list_local_rules(req.state),
        })
    }

    pub(crate) fn handle_rule_inspect(
        &self,
        req: &RuleInspectReq,
    ) -> Result<RuleInspectResp, DaemonError> {
        let state = self
            .frontier_state
            .lock()
            .map_err(|_| DaemonError::Io("frontier_state mutex poisoned".to_owned()))?;
        let rule = state
            .get_local_rule(&req.rule_id)
            .ok_or_else(|| DaemonError::BadRequest("local rule not found".to_owned()))?;
        Ok(RuleInspectResp { rule })
    }

    pub(crate) fn handle_rule_promote(
        &self,
        req: &RulePromoteReq,
    ) -> Result<RulePromoteResp, DaemonError> {
        let ts = req.now_ns.unwrap_or_else(now_ns);
        let mut state = self
            .frontier_state
            .lock()
            .map_err(|_| DaemonError::Io("frontier_state mutex poisoned".to_owned()))?;
        let current = state
            .get_local_rule(&req.rule_id)
            .ok_or_else(|| DaemonError::BadRequest("local rule not found".to_owned()))?;
        let promoted = promote_local_rule_two_halves(
            &current,
            req.clean_control_ok,
            req.planted_positive_ok,
            ts,
        )
        .map_err(|e| DaemonError::Policy(e.to_string()))?;
        state
            .local_rules
            .insert(promoted.rule_id.clone(), promoted.clone());
        Ok(RulePromoteResp { rule: promoted })
    }

    pub(crate) fn handle_rule_quarantine(
        &self,
        req: &RuleQuarantineReq,
    ) -> Result<RuleQuarantineResp, DaemonError> {
        let ts = req.now_ns.unwrap_or_else(now_ns);
        let mut state = self
            .frontier_state
            .lock()
            .map_err(|_| DaemonError::Io("frontier_state mutex poisoned".to_owned()))?;
        let current = state
            .get_local_rule(&req.rule_id)
            .ok_or_else(|| DaemonError::BadRequest("local rule not found".to_owned()))?;
        let quarantined = quarantine_local_rule(&current, ts);
        state
            .local_rules
            .insert(quarantined.rule_id.clone(), quarantined.clone());
        Ok(RuleQuarantineResp { rule: quarantined })
    }

    /// Helper for tests and daemon setup to seed a validated `Draft` local AST guard.
    pub fn seed_local_rule_draft(
        &self,
        workspace_trusted: bool,
        source_trust_ranks: &[TrustRank],
        rule: LocalAstRuleRecord,
    ) -> Result<LocalAstRuleRecord, DaemonError> {
        let mut state = self
            .frontier_state
            .lock()
            .map_err(|_| DaemonError::Io("frontier_state mutex poisoned".to_owned()))?;
        state.insert_local_rule_draft(workspace_trusted, source_trust_ranks, rule)
    }

    /// Helper for tests and proxy integration to enqueue a trapped `shadow_outbox` entry.
    pub fn enqueue_shadow_outbox_entry(
        &self,
        entry: &ShadowOutboxEntry,
    ) -> Result<(), DaemonError> {
        let store = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Io("kernel_db mutex poisoned".to_owned()))?;
        store
            .enqueue_shadow_outbox(entry)
            .map_err(|e| DaemonError::Policy(e.to_string()))
    }
}
