//! Verified execution, hybrid context, and local rule daemon RPC handlers (`0x0DB0..=0x0DBB`, `ADR-0038`).
//!
//! Keeps zero `L0 -> L4` dependency (`srxd` uses only `srx-proto`, `srx-policy`, `srx-kernel`,
//! and `srx-store`).

use crate::{DaemonError, DaemonRuntime, hex_lower_bytes};
use serde::{Deserialize, Serialize};
use srx_kernel::replay_outbox::{
    CommitPhase, ReplayOutboxError, begin_outbox_promotion, execute_ordered_commit,
    finalize_outbox_promotion,
};
use srx_kernel::{AuditCategory, AuditOutboxEntry, OutboxSeq, to_jcs};
use srx_policy::{
    CONTEXT_IR_DEFAULT_MAX_TOKENS, CONTEXT_IR_HARD_MAX_TOKENS, TwoHalvesLivenessReceipt,
    compile_context_ir_packet, is_local_rule_storage_isolated, promote_local_rule_with_receipt,
    quarantine_local_rule, sha256_hex_lower, validate_local_rule_draft,
};
use srx_proto::{
    ApprovalReceipt, ContextIrPacket, InvariantHeader, KvPrefixLeaseSpec, LocalAstRuleRecord,
    LocalRuleState, ReplayTurnRecordV2, ShadowOutboxEntry, ShadowOutboxState, TrustRank,
};
use srx_sys::{ConfinedDir, NativeFs};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::Ordering;

/// Maximum in-memory prefix leases held by `srxd` (`ADR-0038` §4).
pub const MAX_FRONTIER_PREFIX_LEASES: usize = 512;
/// Maximum in-memory local AST rules tracked by `srxd` (`ADR-0038` §5).
pub const MAX_FRONTIER_LOCAL_RULES: usize = 512;
/// Subdirectory under `state_dir` for persisted local AST rules.
pub const LOCAL_RULES_DIR_NAME: &str = "rules";
/// File name under `<state_dir>/rules/` for persisted local AST rules.
pub const LOCAL_RULES_FILE_NAME: &str = "local-rules.json";
/// Maximum accepted byte length for `local-rules.json` (`1 MiB`).
pub const MAX_LOCAL_RULES_FILE_BYTES: u64 = 1024 * 1024;
/// Default token ceiling for exported [`ContextIrPacket`].
pub const FRONTIER_CONTEXT_IR_DEFAULT_MAX_TOKENS: u32 = CONTEXT_IR_DEFAULT_MAX_TOKENS;
/// Hard token ceiling for exported [`ContextIrPacket`].
pub const FRONTIER_CONTEXT_IR_HARD_MAX_TOKENS: u32 = CONTEXT_IR_HARD_MAX_TOKENS;
const LOCAL_RULES_SCHEMA_VER: u32 = 1;
const FRONTIER_AUDIT_ACTOR: &str = "srxd.frontier";
const FRONTIER_COMMIT_ORDER: [&str; 3] = [
    "scrubbed_cas_blob",
    "kernel_sqlite",
    "audit_sqlite_ext_jcs",
];

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LocalRulesFile {
    schema_ver: u32,
    rules: BTreeMap<String, LocalAstRuleRecord>,
}

fn ensure_safe_subdir(parent: &Path, name: &str) -> Result<std::path::PathBuf, DaemonError> {
    let dir = parent.join(name);
    match std::fs::symlink_metadata(&dir) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_dir() => {
            return Err(DaemonError::Io(format!(
                "{name} directory must be a regular non-symlink directory"
            )));
        }
        Ok(_) => return Ok(dir),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(DaemonError::Io(err.to_string())),
    }
    std::fs::create_dir_all(&dir).map_err(|e| DaemonError::Io(e.to_string()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
            .map_err(|e| DaemonError::Io(e.to_string()))?;
    }
    Ok(dir)
}

fn atomic_write_private(dest: &Path, payload: &[u8]) -> Result<(), DaemonError> {
    let parent = dest
        .parent()
        .ok_or_else(|| DaemonError::Io("destination path has no parent directory".to_owned()))?;
    match std::fs::symlink_metadata(dest) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_file() => {
            return Err(DaemonError::Io(
                "destination must be a regular non-symlink file".to_owned(),
            ));
        }
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(DaemonError::Io(err.to_string())),
    }
    let tmp_path = parent.join(format!(".frontier.{}.tmp", uuid::Uuid::now_v7()));
    let res = (|| -> Result<(), DaemonError> {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)
            .map_err(|e| DaemonError::Io(e.to_string()))?;
        file.write_all(payload)
            .map_err(|e| DaemonError::Io(e.to_string()))?;
        file.sync_all()
            .map_err(|e| DaemonError::Io(e.to_string()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(std::fs::Permissions::from_mode(0o600))
                .map_err(|e| DaemonError::Io(e.to_string()))?;
        }
        drop(file);
        std::fs::rename(&tmp_path, dest).map_err(|e| DaemonError::Io(e.to_string()))?;
        Ok(())
    })();
    if res.is_err() {
        let _ = std::fs::remove_file(&tmp_path);
    }
    res
}

fn load_local_rules(
    state_dir: &Path,
    workspace_root: &Path,
) -> Result<BTreeMap<String, LocalAstRuleRecord>, DaemonError> {
    let rules_dir = state_dir.join(LOCAL_RULES_DIR_NAME);
    match std::fs::symlink_metadata(&rules_dir) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_dir() => {
            return Err(DaemonError::Io(
                "rules directory must be a regular non-symlink directory".to_owned(),
            ));
        }
        Ok(_) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(err) => return Err(DaemonError::Io(err.to_string())),
    }
    let path = rules_dir.join(LOCAL_RULES_FILE_NAME);
    let meta = match std::fs::symlink_metadata(&path) {
        Ok(m) => m,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(err) => return Err(DaemonError::Io(err.to_string())),
    };
    if !is_local_rule_storage_isolated(&rules_dir, workspace_root) {
        return Err(DaemonError::Policy(
            "local rules storage directory must be outside workspace_root".to_owned(),
        ));
    }
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(DaemonError::Io(
            "local-rules.json must be a regular non-symlink file".to_owned(),
        ));
    }
    if meta.len() > MAX_LOCAL_RULES_FILE_BYTES {
        return Err(DaemonError::Config(format!(
            "local-rules.json exceeds {MAX_LOCAL_RULES_FILE_BYTES} byte limit"
        )));
    }
    let confined = ConfinedDir::open(&rules_dir).map_err(|e| DaemonError::Io(e.to_string()))?;
    let file = NativeFs
        .open_read_nofollow_under(&confined, LOCAL_RULES_FILE_NAME)
        .map_err(|e| DaemonError::Io(e.to_string()))?;
    let mut raw = Vec::new();
    file.take(MAX_LOCAL_RULES_FILE_BYTES + 1)
        .read_to_end(&mut raw)
        .map_err(|e| DaemonError::Io(e.to_string()))?;
    if raw.len() as u64 > MAX_LOCAL_RULES_FILE_BYTES {
        return Err(DaemonError::Config(format!(
            "local-rules.json exceeds {MAX_LOCAL_RULES_FILE_BYTES} byte limit"
        )));
    }
    let disk: LocalRulesFile =
        serde_json::from_slice(&raw).map_err(|e| DaemonError::Config(e.to_string()))?;
    if disk.schema_ver != LOCAL_RULES_SCHEMA_VER {
        return Err(DaemonError::Config(format!(
            "unsupported local-rules schema_ver {}",
            disk.schema_ver
        )));
    }
    if disk.rules.len() > MAX_FRONTIER_LOCAL_RULES {
        return Err(DaemonError::Config(format!(
            "local-rules.json exceeds {MAX_FRONTIER_LOCAL_RULES} entries"
        )));
    }
    for (key, rule) in &disk.rules {
        if key != &rule.rule_id {
            return Err(DaemonError::Config(format!(
                "local-rules.json key '{key}' does not match rule_id '{}'",
                rule.rule_id
            )));
        }
    }
    Ok(disk.rules)
}

fn persist_local_rules(
    state_dir: &Path,
    workspace_root: &Path,
    rules: &BTreeMap<String, LocalAstRuleRecord>,
) -> Result<(), DaemonError> {
    let rules_dir = state_dir.join(LOCAL_RULES_DIR_NAME);
    if !is_local_rule_storage_isolated(&rules_dir, workspace_root) {
        return Err(DaemonError::Policy(
            "local rules storage directory must be outside workspace_root".to_owned(),
        ));
    }
    if rules.len() > MAX_FRONTIER_LOCAL_RULES {
        return Err(DaemonError::BadRequest(
            "local rule registry capacity reached".to_owned(),
        ));
    }
    let payload = serde_json::to_vec(&LocalRulesFile {
        schema_ver: LOCAL_RULES_SCHEMA_VER,
        rules: rules.clone(),
    })
    .map_err(|e| DaemonError::Config(e.to_string()))?;
    if payload.len() as u64 > MAX_LOCAL_RULES_FILE_BYTES {
        return Err(DaemonError::Config(format!(
            "local-rules.json exceeds {MAX_LOCAL_RULES_FILE_BYTES} byte limit"
        )));
    }
    let safe_dir = ensure_safe_subdir(state_dir, LOCAL_RULES_DIR_NAME)?;
    atomic_write_private(&safe_dir.join(LOCAL_RULES_FILE_NAME), &payload)
}

fn write_scrubbed_cas_blob(state_dir: &Path, payload_jcs: &str) -> Result<String, String> {
    let cas_dir = ensure_safe_subdir(state_dir, "cas").map_err(|e| e.to_string())?;
    let digest_hex = sha256_hex_lower(payload_jcs.as_bytes());
    let dest = cas_dir.join(format!("frontier-{digest_hex}.blob"));
    match std::fs::symlink_metadata(&dest) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_file() => {
            return Err("CAS blob path must be a regular non-symlink file".to_owned());
        }
        Ok(_) => return Ok(digest_hex),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(err.to_string()),
    }
    atomic_write_private(&dest, payload_jcs.as_bytes()).map_err(|e| e.to_string())?;
    Ok(digest_hex)
}

fn map_ordered_commit_err(err: ReplayOutboxError) -> DaemonError {
    match err {
        ReplayOutboxError::CommitStepFailed {
            phase: CommitPhase::ScrubbedCasBlob,
            detail,
        } => DaemonError::Io(detail),
        ReplayOutboxError::CommitStepFailed {
            phase: CommitPhase::KernelSqlite,
            detail,
        } => DaemonError::BadRequest(detail),
        ReplayOutboxError::CommitStepFailed {
            phase: CommitPhase::AuditSqliteExtJcs,
            detail,
        } => DaemonError::Store(detail),
        other => DaemonError::Policy(other.to_string()),
    }
}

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

    /// Loads persisted local AST rules from `<state_dir>/rules/local-rules.json`.
    pub fn load(state_dir: &Path, workspace_root: &Path) -> Result<Self, DaemonError> {
        let local_rules = load_local_rules(state_dir, workspace_root)?;
        Ok(Self {
            prefix_leases: BTreeMap::new(),
            local_rules,
        })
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
        let next = self.candidate_insert_draft(workspace_trusted, source_trust_ranks, &rule)?;
        self.local_rules = next;
        Ok(rule)
    }

    fn candidate_insert_draft(
        &self,
        workspace_trusted: bool,
        source_trust_ranks: &[TrustRank],
        rule: &LocalAstRuleRecord,
    ) -> Result<BTreeMap<String, LocalAstRuleRecord>, DaemonError> {
        validate_local_rule_draft(workspace_trusted, source_trust_ranks, rule)
            .map_err(|e| DaemonError::Policy(e.to_string()))?;
        if self.local_rules.len() >= MAX_FRONTIER_LOCAL_RULES
            && !self.local_rules.contains_key(&rule.rule_id)
        {
            return Err(DaemonError::BadRequest(
                "local rule registry capacity reached".to_owned(),
            ));
        }
        let mut next = self.local_rules.clone();
        next.insert(rule.rule_id.clone(), rule.clone());
        Ok(next)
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
    #[serde(default)]
    pub liveness_receipt: Option<TwoHalvesLivenessReceipt>,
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

impl DaemonRuntime {
    fn append_frontier_audit(
        &self,
        category: AuditCategory,
        payload_jcs: String,
        ext_jcs: &str,
        created_ns: i64,
    ) -> Result<(), String> {
        let seq = self.next_audit_seq.fetch_add(1, Ordering::AcqRel);
        let entry = AuditOutboxEntry {
            outbox_seq: OutboxSeq(seq),
            event_id: uuid::Uuid::now_v7(),
            category,
            actor: FRONTIER_AUDIT_ACTOR.to_owned(),
            payload_jcs,
            created_ns,
        };
        let audit = self
            .audit_db
            .lock()
            .map_err(|_| "audit_db mutex poisoned".to_owned())?;
        audit
            .append_event_with_ext(&entry, ext_jcs)
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub(crate) fn handle_replay_branch_fork(
        &self,
        req: &ReplayBranchForkReq,
    ) -> Result<ReplayBranchForkResp, DaemonError> {
        let turn_id_hex = hex_lower_bytes(&req.turn.turn_id);
        let session_id_hex = hex_lower_bytes(&req.turn.session_id);
        let worktree_oid_hex = hex_lower_bytes(&req.turn.worktree_oid);
        let tape_cas_hex = hex_lower_bytes(&req.turn.tape_cas_digest);
        let env_canon_hex = hex_lower_bytes(&req.turn.env_canon_sha256);
        let keep_branch_hex = req.keep_branch_id.as_ref().map(|b| hex_lower_bytes(b));
        let cas_payload_jcs = to_jcs(&serde_json::json!({
            "op": "replay_branch_fork",
            "turn_id": turn_id_hex,
            "session_id": session_id_hex,
            "parent_turn_id": req.turn.parent_turn_id.as_ref().map(|b| hex_lower_bytes(b)),
            "turn_seq": req.turn.turn_seq,
            "exec_mode": req.turn.exec_mode.as_str(),
            "worktree_oid": worktree_oid_hex,
            "tape_cas_digest": tape_cas_hex,
            "env_canon_sha256": env_canon_hex,
            "keep_branch_id": keep_branch_hex,
            "created_ns": req.turn.created_ns,
        }))
        .map_err(|e| DaemonError::Io(e.to_string()))?;

        let cas_sha256 = sha256_hex_lower(cas_payload_jcs.as_bytes());
        let discarded_outboxes = std::cell::Cell::new(0u64);
        execute_ordered_commit(
            || {
                let written = write_scrubbed_cas_blob(&self.config.state_dir, &cas_payload_jcs)?;
                if written != cas_sha256 {
                    return Err("CAS digest mismatch".to_owned());
                }
                Ok(())
            },
            || {
                let store = self
                    .kernel_db
                    .lock()
                    .map_err(|_| "kernel_db mutex poisoned".to_owned())?;
                store
                    .append_replay_turn_v2(&req.turn)
                    .map_err(|e| e.to_string())?;
                let discarded = if let Some(keep_branch) = req.keep_branch_id {
                    store
                        .discard_sibling_outboxes(
                            &req.turn.session_id,
                            &keep_branch,
                            req.turn.created_ns,
                        )
                        .map_err(|e| e.to_string())?
                } else {
                    0
                };
                discarded_outboxes.set(discarded);
                Ok(())
            },
            || {
                let discarded = discarded_outboxes.get();
                let payload_jcs = to_jcs(&serde_json::json!({
                    "event": "replay_branch_fork",
                    "turn_id": turn_id_hex,
                    "session_id": session_id_hex,
                    "turn_seq": req.turn.turn_seq,
                    "exec_mode": req.turn.exec_mode.as_str(),
                    "discarded_outboxes": discarded,
                }))
                .map_err(|e| e.to_string())?;
                let ext_jcs = to_jcs(&serde_json::json!({
                    "adr": "ADR-0038",
                    "op": "replay_branch_fork",
                    "commit_order": FRONTIER_COMMIT_ORDER,
                    "cas_sha256": cas_sha256,
                    "turn_id": turn_id_hex,
                    "session_id": session_id_hex,
                    "worktree_oid": worktree_oid_hex,
                    "tape_cas_digest": tape_cas_hex,
                    "env_canon_sha256": env_canon_hex,
                    "keep_branch_id": keep_branch_hex,
                    "discarded_outboxes": discarded,
                }))
                .map_err(|e| e.to_string())?;
                self.append_frontier_audit(
                    AuditCategory::CheckpointEvent,
                    payload_jcs,
                    &ext_jcs,
                    req.turn.created_ns,
                )
            },
        )
        .map_err(map_ordered_commit_err)?;
        Ok(ReplayBranchForkResp {
            turn_id: req.turn.turn_id,
            discarded_outboxes: discarded_outboxes.get(),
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
        let entry = {
            let store = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Io("kernel_db mutex poisoned".to_owned()))?;
            let rows = store
                .list_shadow_outbox(&req.branch_id, None, 1_024)
                .map_err(|e| DaemonError::Io(e.to_string()))?;
            rows.into_iter()
                .find(|row| row.outbox_id == req.outbox_id)
                .ok_or_else(|| DaemonError::BadRequest("shadow_outbox entry not found".to_owned()))?
        };
        let promoting =
            begin_outbox_promotion(&entry, &req.receipt, req.approved_at_ns, req.now_ns)
                .map_err(|e| DaemonError::Policy(e.to_string()))?;
        let final_entry = if let Some(target) = req.finalize_state {
            finalize_outbox_promotion(&promoting, target, req.now_ns)
                .map_err(|e| DaemonError::BadRequest(e.to_string()))?
        } else {
            promoting.clone()
        };

        let outbox_id_hex = hex_lower_bytes(&req.outbox_id);
        let branch_id_hex = hex_lower_bytes(&req.branch_id);
        let session_id_hex = hex_lower_bytes(&entry.session_id);
        let receipt_id_hex = hex_lower_bytes(&req.receipt.receipt_id);
        let payload_cas_hex = hex_lower_bytes(&entry.payload_cas_digest);
        let payload_blake3_hex = hex_lower_bytes(&entry.payload_blake3);
        let cas_payload_jcs = to_jcs(&serde_json::json!({
            "op": "outbox_promote",
            "outbox_id": outbox_id_hex,
            "branch_id": branch_id_hex,
            "session_id": session_id_hex,
            "approval_receipt_id": receipt_id_hex,
            "payload_cas_digest": payload_cas_hex,
            "payload_blake3": payload_blake3_hex,
            "target_state": final_entry.state.as_str(),
            "approved_at_ns": req.approved_at_ns,
            "now_ns": req.now_ns,
        }))
        .map_err(|e| DaemonError::Io(e.to_string()))?;

        let cas_sha256 = sha256_hex_lower(cas_payload_jcs.as_bytes());
        execute_ordered_commit(
            || {
                let written = write_scrubbed_cas_blob(&self.config.state_dir, &cas_payload_jcs)?;
                if written != cas_sha256 {
                    return Err("CAS digest mismatch".to_owned());
                }
                Ok(())
            },
            || {
                let store = self
                    .kernel_db
                    .lock()
                    .map_err(|_| "kernel_db mutex poisoned".to_owned())?;
                let moved = store
                    .transition_shadow_outbox_state(
                        &req.outbox_id,
                        ShadowOutboxState::Trapped,
                        ShadowOutboxState::Promoting,
                        promoting.approval_receipt_id,
                        req.now_ns,
                    )
                    .map_err(|e| e.to_string())?;
                if !moved {
                    return Err("shadow_outbox entry state changed concurrently".to_owned());
                }
                if let Some(target) = req.finalize_state {
                    let finalized = store
                        .transition_shadow_outbox_state(
                            &req.outbox_id,
                            ShadowOutboxState::Promoting,
                            target,
                            final_entry.approval_receipt_id,
                            req.now_ns,
                        )
                        .map_err(|e| e.to_string())?;
                    if !finalized {
                        return Err("shadow_outbox finalize transition failed".to_owned());
                    }
                }
                Ok(())
            },
            || {
                let payload_jcs = to_jcs(&serde_json::json!({
                    "event": "outbox_promote",
                    "outbox_id": outbox_id_hex,
                    "branch_id": branch_id_hex,
                    "session_id": session_id_hex,
                    "state": final_entry.state.as_str(),
                }))
                .map_err(|e| e.to_string())?;
                let ext_jcs = to_jcs(&serde_json::json!({
                    "adr": "ADR-0038",
                    "op": "outbox_promote",
                    "commit_order": FRONTIER_COMMIT_ORDER,
                    "cas_sha256": cas_sha256,
                    "outbox_id": outbox_id_hex,
                    "branch_id": branch_id_hex,
                    "session_id": session_id_hex,
                    "approval_receipt_id": receipt_id_hex,
                    "payload_cas_digest": payload_cas_hex,
                    "payload_blake3": payload_blake3_hex,
                    "state": final_entry.state.as_str(),
                }))
                .map_err(|e| e.to_string())?;
                self.append_frontier_audit(
                    AuditCategory::PolicyDecision,
                    payload_jcs,
                    &ext_jcs,
                    req.now_ns,
                )
            },
        )
        .map_err(map_ordered_commit_err)?;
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
        let packet = compile_context_ir_packet(
            req.invariant_header.clone(),
            &req.raw_goal,
            req.touched_files.clone(),
            req.open_constraints.clone(),
            req.max_tokens,
        );
        Ok(ContextIrExportResp { packet })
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
        let receipt = req.liveness_receipt.as_ref().ok_or_else(|| {
            DaemonError::Policy(
                "local rule promotion requires verified TwoHalvesLivenessReceipt".to_owned(),
            )
        })?;
        if req.clean_control_ok != receipt.clean_control_ok
            || req.planted_positive_ok != receipt.planted_positive_ok
        {
            return Err(DaemonError::Policy(
                "rule promote flags do not match TwoHalvesLivenessReceipt".to_owned(),
            ));
        }
        let ts = req.now_ns.unwrap_or_else(now_ns);
        let mut state = self
            .frontier_state
            .lock()
            .map_err(|_| DaemonError::Io("frontier_state mutex poisoned".to_owned()))?;
        let current = state
            .get_local_rule(&req.rule_id)
            .ok_or_else(|| DaemonError::BadRequest("local rule not found".to_owned()))?;
        let promoted = promote_local_rule_with_receipt(&current, receipt, ts)
            .map_err(|e| DaemonError::Policy(e.to_string()))?;
        let mut next_rules = state.local_rules.clone();
        next_rules.insert(promoted.rule_id.clone(), promoted.clone());
        persist_local_rules(&self.config.state_dir, &self.config.workspace_root, &next_rules)?;
        state.local_rules = next_rules;
        drop(state);
        let payload_jcs = to_jcs(&serde_json::json!({
            "event": "rule_promote",
            "rule_id": promoted.rule_id,
            "detector_id": receipt.detector_id,
            "state": promoted.state.as_str(),
        }))
        .map_err(|e| DaemonError::Io(e.to_string()))?;
        let ext_jcs = to_jcs(&serde_json::json!({
            "adr": "ADR-0038",
            "action": "rule_promote",
            "rule_id": promoted.rule_id,
            "detector_id": receipt.detector_id,
            "clean_control_digest": hex_lower_bytes(&receipt.clean_control_digest),
            "planted_positive_digest": hex_lower_bytes(&receipt.planted_positive_digest),
            "bucket_deterministic": receipt.bucket_deterministic,
        }))
        .map_err(|e| DaemonError::Io(e.to_string()))?;
        self.append_frontier_audit(AuditCategory::PolicyDecision, payload_jcs, &ext_jcs, ts)
            .map_err(DaemonError::Io)?;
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
        let mut next_rules = state.local_rules.clone();
        next_rules.insert(quarantined.rule_id.clone(), quarantined.clone());
        persist_local_rules(&self.config.state_dir, &self.config.workspace_root, &next_rules)?;
        state.local_rules = next_rules;
        drop(state);
        let payload_jcs = to_jcs(&serde_json::json!({
            "event": "rule_quarantine",
            "rule_id": quarantined.rule_id,
            "state": quarantined.state.as_str(),
        }))
        .map_err(|e| DaemonError::Io(e.to_string()))?;
        let ext_jcs = to_jcs(&serde_json::json!({
            "adr": "ADR-0038",
            "action": "rule_quarantine",
            "rule_id": quarantined.rule_id,
        }))
        .map_err(|e| DaemonError::Io(e.to_string()))?;
        self.append_frontier_audit(AuditCategory::PolicyDecision, payload_jcs, &ext_jcs, ts)
            .map_err(DaemonError::Io)?;
        Ok(RuleQuarantineResp { rule: quarantined })
    }

    /// Helper for tests and daemon setup to seed and persist a validated `Draft` local AST guard.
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
        let next_rules = state.candidate_insert_draft(workspace_trusted, source_trust_ranks, &rule)?;
        persist_local_rules(&self.config.state_dir, &self.config.workspace_root, &next_rules)?;
        state.local_rules = next_rules;
        Ok(rule)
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
