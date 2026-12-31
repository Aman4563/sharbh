//! ReviewUnit, ReceiptBlobV1 BLAKE3 CAS, and peer client telemetry handlers (`ADR-0040`).

use crate::{DaemonError, DaemonRuntime};
use serde::{Deserialize, Serialize};
use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, EgressTier, LinearSecretMatcher, PolicyContext,
    PolicyRequest, PolicyVerdict, ReviewPolicyContext, SandboxTier, SecretMatcher, SessionId,
    TrustRank,
};
use srx_proto::{
    AUTOCLEAR_GLOBAL_SCOPE_ID, CasDigestReq, ClientTelemetryPush, ConflictCheckReq, DismissAck,
    DismissedFeedbackRecord, FutureCostBadgesV1, GraphCompleteness, HavoSampleReportReq,
    HavoSurface, MAX_PENDING_HUMAN_REVIEWS, MAX_TRIGGER_SENTENCE_BYTES, ObligationKind,
    OverrideKind, ProofObligation, ReceiptBlobV1, ReviewDecideReq, ReviewDisposition,
    ReviewFreezeReq, ReviewProofGetReq, ReviewProofGetResp, ReviewProofGetV2Resp,
    ReviewQueueStatusResp, ReviewReceiptCard, ReviewTier, ReviewUnitIdReq, ReviewUnitListReq,
    ReviewUnitSummary, SemanticConflict, SocketPlane, SurfaceKind, WalkthroughPayload,
    is_invisible_or_control, rpc_kind,
};
use srx_store::ReviewUnitProofRow;
use srx_sys::{OsClock, SystemClock};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// Maximum serialized byte length allowed for one `ReceiptBlobV1` (`4 MiB`).
pub const MAX_RECEIPT_BLOB_BYTES: usize = 4 * 1024 * 1024;
/// Maximum serialized byte length allowed for one `ReviewProofBundleV1` (`2 MiB`).
pub const MAX_REVIEW_PROOF_BUNDLE_BYTES: usize = 2 * 1024 * 1024;
/// Maximum serialized byte length allowed for one persisted `WalkthroughPayload` (`64 KiB`).
pub const MAX_WALKTHROUGH_BLOB_BYTES: usize = 64 * 1024;
/// Maximum tail entries accepted in one [`ClientTelemetryPush`].
pub const MAX_TELEMETRY_TAIL_ENTRIES: usize = 64;
/// Maximum aggregate byte length of scrubbed `fault_ring_tail` entries (`4 KiB`).
pub const MAX_TELEMETRY_TAIL_BYTES: usize = 4 * 1024;
/// Maximum total bytes retained inside `review-cas` before quota GC evicts unpinned files (`2 GiB`).
pub const REVIEW_CAS_MAX_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// Rolling cone-overlap window (`7` days in nanoseconds).
pub const REVIEW_CONE_WINDOW_NS: i64 = 7 * 86_400 * 1_000_000_000;
/// Minimum active UTC days required before cohort shadow soak passes.
pub const SHADOW_SOAK_MIN_DAYS: u64 = 30;
/// Minimum merged review items per `ObligationKind` cohort before shadow soak passes.
pub const SHADOW_SOAK_MIN_MERGED_PER_COHORT: u64 = 500;

/// Stored proof bundle payload pinned by `review_unit_proofs.proof_bundle_cas_blake3` (`RFC-A`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewProofBundleV1 {
    pub obligations: Vec<ProofObligation>,
    pub claim_proven: String,
    pub unverified_assumptions: Vec<String>,
    pub symbol_cone: Vec<String>,
    pub walkthrough: Option<WalkthroughPayload>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub future_cost: Option<FutureCostBadgesV1>,
}

/// Request DTO for `CMD_REVIEW_QUEUE_STATUS` (`0x0DDD`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewQueueStatusReq {
    #[serde(default)]
    pub repo_id: String,
}

/// Response DTO for `CMD_REVIEW_DECIDE` (`0x0DDA`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewDecideResp {
    pub review_id: [u8; 16],
    pub audit_event_id: [u8; 16],
    pub disposition: String,
    pub updated_ns: i64,
}

/// Response DTO for `CMD_REVIEW_FREEZE_AUTOCLEAR` (`0x0DDB`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewFreezeResp {
    pub scope_id: String,
    pub audit_event_id: [u8; 16],
    pub global_epoch: u64,
    pub repo_epoch: u64,
    pub freeze_epoch: u64,
    pub effective_frozen: bool,
}

/// Stored risk flags joined monotonically across overlapping symbol cones (`RFC-A`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConeRiskFlags {
    pub touches_protected_root: bool,
    pub graph_completeness: GraphCompleteness,
    pub assertions_dropped: bool,
    pub obligation_kind: ObligationKind,
    pub tier: ReviewTier,
}

/// Summary emitted by [`DaemonRuntime::gc_review_cas`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewCasGcReport {
    pub pins_released: usize,
    pub files_evicted: usize,
    pub bytes_evicted: u64,
    pub bytes_remaining: u64,
}

fn hex_lower_32(bytes: &[u8; 32]) -> String {
    let mut out = String::with_capacity(64);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn ensure_safe_cas_dir(dir: &Path) -> Result<(), DaemonError> {
    if let Ok(meta) = fs::symlink_metadata(dir) {
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err(DaemonError::Policy(format!(
                "CAS directory is symlink or non-directory: {}",
                dir.display()
            )));
        }
        return Ok(());
    }
    let _ = srx_sys::ensure_private_dir(dir, "review CAS dir")
        .map_err(|e| DaemonError::Io(format!("create CAS dir failed: {e}")))?;
    Ok(())
}

fn receipt_cas_dir(state_dir: &Path) -> PathBuf {
    state_dir.join("review-cas")
}

/// Scrubs command argv tokens inside a [`ReceiptBlobV1`] with [`LinearSecretMatcher`].
pub fn scrub_receipt_blob(receipt: &ReceiptBlobV1) -> ReceiptBlobV1 {
    let matcher = LinearSecretMatcher::new();
    let mut clean = receipt.clone();
    for cmd in &mut clean.commands {
        for arg in &mut cmd.argv {
            let (redacted, _) = matcher.redact(arg);
            *arg = redacted;
        }
    }
    clean
}

/// Scrubs, hashes with `BLAKE3`, and atomically writes a [`ReceiptBlobV1`] into `review-cas`.
pub fn write_receipt_blob(
    state_dir: &Path,
    receipt: &ReceiptBlobV1,
) -> Result<[u8; 32], DaemonError> {
    let scrubbed = scrub_receipt_blob(receipt);
    let bytes = serde_json::to_vec(&scrubbed)
        .map_err(|e| DaemonError::BadRequest(format!("serialize ReceiptBlobV1 failed: {e}")))?;
    if bytes.len() > MAX_RECEIPT_BLOB_BYTES {
        return Err(DaemonError::BadRequest(format!(
            "ReceiptBlobV1 exceeds {MAX_RECEIPT_BLOB_BYTES} bytes"
        )));
    }
    let digest = *blake3::hash(&bytes).as_bytes();
    let dir = receipt_cas_dir(state_dir);
    ensure_safe_cas_dir(&dir)?;
    let file_name = format!("{}.json", hex_lower_32(&digest));
    let dst = dir.join(&file_name);
    if fs::symlink_metadata(&dst).is_ok() {
        return Ok(digest);
    }
    use srx_sys::OsFs;
    let confined = srx_sys::ConfinedDir::open(&dir)
        .map_err(|e| DaemonError::Io(format!("open CAS dir failed: {e}")))?;
    srx_sys::NativeFs
        .write_atomic_under(&confined, &file_name, &bytes)
        .map_err(|e| DaemonError::Io(format!("write receipt blob failed: {e}")))?;
    Ok(digest)
}

/// Reads and `BLAKE3`-verifies a [`ReceiptBlobV1`] from `review-cas`.
pub fn read_receipt_blob(
    state_dir: &Path,
    digest: &[u8; 32],
) -> Result<ReceiptBlobV1, DaemonError> {
    let dir = receipt_cas_dir(state_dir);
    ensure_safe_cas_dir(&dir)?;
    let path = dir.join(format!("{}.json", hex_lower_32(digest)));
    let meta = fs::symlink_metadata(&path)
        .map_err(|e| DaemonError::Io(format!("stat receipt blob failed: {e}")))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(DaemonError::Policy(
            "receipt blob path must be a regular non-symlink file".to_owned(),
        ));
    }
    if meta.len() > MAX_RECEIPT_BLOB_BYTES as u64 {
        return Err(DaemonError::BadRequest(format!(
            "receipt blob exceeds {MAX_RECEIPT_BLOB_BYTES} bytes"
        )));
    }
    let bytes =
        srx_sys::read_regular_file_capped(&path, MAX_RECEIPT_BLOB_BYTES as u64, "receipt blob")
            .map_err(|e| match e {
                srx_sys::SysError::PathTraversal(msg) => {
                    DaemonError::Policy(format!("receipt blob path rejected: {msg}"))
                }
                srx_sys::SysError::Io(msg) if msg.contains("exceeds") => {
                    DaemonError::BadRequest(msg)
                }
                other => DaemonError::Io(format!("read receipt blob failed: {other}")),
            })?;
    let actual = *blake3::hash(&bytes).as_bytes();
    if actual != *digest {
        return Err(DaemonError::Policy(
            "receipt blob BLAKE3 integrity mismatch".to_owned(),
        ));
    }
    serde_json::from_slice(&bytes)
        .map_err(|e| DaemonError::Io(format!("decode ReceiptBlobV1 failed: {e}")))
}

fn write_cas_json_bytes(
    state_dir: &Path,
    bytes: &[u8],
    max_bytes: usize,
    label: &str,
) -> Result<[u8; 32], DaemonError> {
    if bytes.len() > max_bytes {
        return Err(DaemonError::BadRequest(format!(
            "{label} exceeds {max_bytes} bytes"
        )));
    }
    let digest = *blake3::hash(bytes).as_bytes();
    let dir = receipt_cas_dir(state_dir);
    ensure_safe_cas_dir(&dir)?;
    let file_name = format!("{}.json", hex_lower_32(&digest));
    let dst = dir.join(&file_name);
    if fs::symlink_metadata(&dst).is_ok() {
        return Ok(digest);
    }
    use srx_sys::OsFs;
    let confined = srx_sys::ConfinedDir::open(&dir)
        .map_err(|e| DaemonError::Io(format!("open CAS dir failed: {e}")))?;
    srx_sys::NativeFs
        .write_atomic_under(&confined, &file_name, bytes)
        .map_err(|e| DaemonError::Io(format!("write {label} failed: {e}")))?;
    Ok(digest)
}

fn read_cas_json_bytes(
    state_dir: &Path,
    digest: &[u8; 32],
    max_bytes: usize,
    label: &str,
) -> Result<Vec<u8>, DaemonError> {
    let dir = receipt_cas_dir(state_dir);
    ensure_safe_cas_dir(&dir)?;
    let path = dir.join(format!("{}.json", hex_lower_32(digest)));
    let meta = fs::symlink_metadata(&path)
        .map_err(|e| DaemonError::Io(format!("stat {label} failed: {e}")))?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(DaemonError::Policy(format!(
            "{label} path must be a regular non-symlink file"
        )));
    }
    if meta.len() > max_bytes as u64 {
        return Err(DaemonError::BadRequest(format!(
            "{label} exceeds {max_bytes} bytes"
        )));
    }
    let bytes =
        srx_sys::read_regular_file_capped(&path, max_bytes as u64, label).map_err(|e| match e {
            srx_sys::SysError::PathTraversal(msg) => {
                DaemonError::Policy(format!("{label} path rejected: {msg}"))
            }
            srx_sys::SysError::Io(msg) if msg.contains("exceeds") => DaemonError::BadRequest(msg),
            other => DaemonError::Io(format!("read {label} failed: {other}")),
        })?;
    let actual = *blake3::hash(&bytes).as_bytes();
    if actual != *digest {
        return Err(DaemonError::Policy(format!(
            "{label} BLAKE3 integrity mismatch"
        )));
    }
    Ok(bytes)
}

/// Validates and atomically writes a [`ReviewProofBundleV1`] into `review-cas`.
pub fn write_review_proof_bundle(
    state_dir: &Path,
    bundle: &ReviewProofBundleV1,
) -> Result<[u8; 32], DaemonError> {
    for ob in &bundle.obligations {
        ob.validate()
            .map_err(|msg| DaemonError::BadRequest(msg.to_owned()))?;
    }
    if let Some(ref w) = bundle.walkthrough {
        w.validate()
            .map_err(|msg| DaemonError::BadRequest(msg.to_owned()))?;
    }
    let bytes = serde_json::to_vec(bundle).map_err(|e| {
        DaemonError::BadRequest(format!("serialize ReviewProofBundleV1 failed: {e}"))
    })?;
    write_cas_json_bytes(
        state_dir,
        &bytes,
        MAX_REVIEW_PROOF_BUNDLE_BYTES,
        "ReviewProofBundleV1",
    )
}

/// Reads and verifies a [`ReviewProofBundleV1`] from `review-cas`.
pub fn read_review_proof_bundle(
    state_dir: &Path,
    digest: &[u8; 32],
) -> Result<ReviewProofBundleV1, DaemonError> {
    let bytes = read_cas_json_bytes(
        state_dir,
        digest,
        MAX_REVIEW_PROOF_BUNDLE_BYTES,
        "ReviewProofBundleV1",
    )?;
    let bundle: ReviewProofBundleV1 = serde_json::from_slice(&bytes)
        .map_err(|e| DaemonError::Io(format!("decode ReviewProofBundleV1 failed: {e}")))?;
    for ob in &bundle.obligations {
        ob.validate()
            .map_err(|msg| DaemonError::Policy(msg.to_owned()))?;
    }
    if let Some(ref w) = bundle.walkthrough {
        w.validate()
            .map_err(|msg| DaemonError::Policy(msg.to_owned()))?;
    }
    Ok(bundle)
}

/// Validates and atomically writes a [`WalkthroughPayload`] into `review-cas`.
pub fn write_walkthrough_blob(
    state_dir: &Path,
    payload: &WalkthroughPayload,
) -> Result<[u8; 32], DaemonError> {
    payload
        .validate()
        .map_err(|msg| DaemonError::BadRequest(msg.to_owned()))?;
    let bytes = serde_json::to_vec(payload).map_err(|e| {
        DaemonError::BadRequest(format!("serialize WalkthroughPayload failed: {e}"))
    })?;
    write_cas_json_bytes(
        state_dir,
        &bytes,
        MAX_WALKTHROUGH_BLOB_BYTES,
        "WalkthroughPayload",
    )
}

/// Reads and verifies a [`WalkthroughPayload`] from `review-cas`.
pub fn read_walkthrough_blob(
    state_dir: &Path,
    digest: &[u8; 32],
) -> Result<WalkthroughPayload, DaemonError> {
    let bytes = read_cas_json_bytes(
        state_dir,
        digest,
        MAX_WALKTHROUGH_BLOB_BYTES,
        "WalkthroughPayload",
    )?;
    let payload: WalkthroughPayload = serde_json::from_slice(&bytes)
        .map_err(|e| DaemonError::Io(format!("decode WalkthroughPayload failed: {e}")))?;
    payload
        .validate()
        .map_err(|msg| DaemonError::Policy(msg.to_owned()))?;
    Ok(payload)
}

/// Monotone `max_risk` lattice join across a review item and overlapping peer symbol cones.
///
/// Never lowers `base.tier`. Any non-empty overlap or escalated risk flag yields
/// [`ReviewTier::WalkthroughRequired`].
pub fn monotone_join_review_tier(
    base: &ConeRiskFlags,
    overlapping_peers: &[ConeRiskFlags],
) -> ReviewTier {
    if !overlapping_peers.is_empty() {
        return ReviewTier::WalkthroughRequired;
    }
    let escalated = std::iter::once(base).any(|f| {
        f.touches_protected_root
            || f.assertions_dropped
            || f.graph_completeness != GraphCompleteness::Exact
    });
    if escalated {
        return ReviewTier::WalkthroughRequired;
    }
    std::iter::once(base)
        .chain(overlapping_peers.iter())
        .map(|f| f.tier)
        .max()
        .unwrap_or(base.tier)
}

/// Computes a deterministic read-time `wave_digest` over recent proofs and unresolved conflicts.
pub fn compute_wave_digest(
    recent: &[ReviewUnitProofRow],
    unresolved_conflicts: &[SemanticConflict],
) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"srx.review.wave/v1\0");

    let mut proof_rows: Vec<&ReviewUnitProofRow> = recent.iter().collect();
    proof_rows.sort_by_key(|r| r.review_id);
    for r in proof_rows {
        hasher.update(&r.review_id);
        hasher.update(r.repo_id.as_bytes());
        hasher.update(r.obligation_kind.as_str().as_bytes());
        hasher.update(r.tier.as_str().as_bytes());
        hasher.update(&[u8::from(r.touches_protected_root)]);
        hasher.update(r.graph_completeness.as_str().as_bytes());
        hasher.update(&[u8::from(r.assertions_dropped)]);
        hasher.update(&r.proof_bundle_cas_blake3);
        hasher.update(&r.updated_ns.to_le_bytes());
        if let Some(ref disp) = r.disposition {
            hasher.update(disp.as_bytes());
        }
        hasher.update(&[0xFF]);
    }

    let mut conflicts: Vec<&SemanticConflict> = unresolved_conflicts.iter().collect();
    conflicts.sort_by_key(|c| c.conflict_id);
    for c in conflicts {
        hasher.update(&c.conflict_id);
        hasher.update(c.worktree_a.as_bytes());
        hasher.update(c.worktree_b.as_bytes());
        hasher.update(c.symbol_key.as_bytes());
        hasher.update(c.severity.as_str().as_bytes());
        hasher.update(c.completeness.as_str().as_bytes());
        hasher.update(&[0xFE]);
    }

    *hasher.finalize().as_bytes()
}

fn parse_hex_digest_filename(name: &str) -> Option<[u8; 32]> {
    let stem = name.strip_suffix(".json")?;
    if stem.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (idx, chunk) in stem.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let s = std::str::from_utf8(chunk.as_slice()).ok()?;
        out[idx] = u8::from_str_radix(s, 16).ok()?;
    }
    Some(out)
}

fn truncate_trigger(raw: &str) -> String {
    if raw.len() <= MAX_TRIGGER_SENTENCE_BYTES {
        return raw.to_owned();
    }
    let mut end = MAX_TRIGGER_SENTENCE_BYTES;
    while end > 0 && !raw.is_char_boundary(end) {
        end -= 1;
    }
    raw[..end].to_owned()
}

impl DaemonRuntime {
    /// Upserts one `review_units` row and optionally pins its CAS digests in `cas_pins`.
    pub fn record_review_unit(
        &self,
        unit: &ReviewUnitSummary,
        pin_cas_ns: Option<i64>,
    ) -> Result<(), DaemonError> {
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        db.upsert_review_unit(unit, pin_cas_ns)
            .map_err(|e| DaemonError::Store(e.to_string()))
    }

    /// Records one `semantic_conflict_snapshots` row.
    pub fn record_semantic_conflict(&self, conflict: &SemanticConflict) -> Result<(), DaemonError> {
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        db.upsert_semantic_conflict(conflict)
            .map_err(|e| DaemonError::Store(e.to_string()))
    }

    /// Handles `CMD_REVIEW_UNIT_GET` (`0x0DD0`).
    pub fn handle_review_unit_get(
        &self,
        req: &ReviewUnitIdReq,
    ) -> Result<Option<ReviewUnitSummary>, DaemonError> {
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        db.get_review_unit(&req.review_id)
            .map_err(|e| DaemonError::Store(e.to_string()))
    }

    /// Handles `CMD_REVIEW_UNIT_LIST` (`0x0DD1`).
    pub fn handle_review_unit_list(
        &self,
        req: &ReviewUnitListReq,
    ) -> Result<Vec<ReviewUnitSummary>, DaemonError> {
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        db.list_review_units(req.task_id.as_ref(), req.limit as usize)
            .map_err(|e| DaemonError::Store(e.to_string()))
    }

    /// Handles `CMD_REVIEW_DISMISS_FEEDBACK` (`0x0DD2`).
    pub fn handle_review_dismiss_feedback(
        &self,
        req: &DismissedFeedbackRecord,
    ) -> Result<DismissAck, DaemonError> {
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        db.record_dismissed_feedback(req)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        Ok(DismissAck {
            dismissal_id: req.dismissal_id,
            stored: true,
        })
    }

    /// Handles `CMD_REVIEW_CONFLICTS_CHECK` (`0x0DD3`).
    pub fn handle_review_conflicts_check(
        &self,
        req: &ConflictCheckReq,
    ) -> Result<Vec<SemanticConflict>, DaemonError> {
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        let unresolved = db
            .list_unresolved_conflicts(1_024)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        if req.worktree_a.is_empty() && req.worktree_b.is_empty() {
            return Ok(unresolved);
        }
        Ok(unresolved
            .into_iter()
            .filter(|c| {
                (c.worktree_a == req.worktree_a && c.worktree_b == req.worktree_b)
                    || (c.worktree_a == req.worktree_b && c.worktree_b == req.worktree_a)
            })
            .collect())
    }

    /// Handles `CMD_RECEIPT_FETCH` (`0x0DD4`).
    pub fn handle_receipt_fetch(&self, req: &CasDigestReq) -> Result<ReceiptBlobV1, DaemonError> {
        read_receipt_blob(&self.config.state_dir, &req.blake3_digest)
    }

    /// Handles `CMD_CLIENT_TELEMETRY_PUSH` (`0x0DD8`), scrubbing fault ring entries before storage.
    pub fn handle_client_telemetry_push(
        &self,
        req: &ClientTelemetryPush,
    ) -> Result<(), DaemonError> {
        if req.peer_id.trim().is_empty()
            || req.peer_id.len() > 128
            || req.peer_id.chars().any(is_invisible_or_control)
        {
            return Err(DaemonError::BadRequest(
                "telemetry peer_id must be 1..=128 clean UTF-8 bytes".to_owned(),
            ));
        }
        if req.fault_ring_tail.len() > MAX_TELEMETRY_TAIL_ENTRIES {
            return Err(DaemonError::BadRequest(format!(
                "fault_ring_tail exceeds {MAX_TELEMETRY_TAIL_ENTRIES} entries"
            )));
        }
        let matcher = LinearSecretMatcher::new();
        let mut scrubbed_tail = Vec::with_capacity(req.fault_ring_tail.len());
        let mut total_bytes = 0usize;
        for line in &req.fault_ring_tail {
            let (clean, _) = matcher.redact(line);
            total_bytes = total_bytes.saturating_add(clean.len());
            if total_bytes > MAX_TELEMETRY_TAIL_BYTES {
                return Err(DaemonError::BadRequest(format!(
                    "fault_ring_tail exceeds {MAX_TELEMETRY_TAIL_BYTES} bytes"
                )));
            }
            scrubbed_tail.push(clean);
        }
        let sanitized = ClientTelemetryPush {
            peer_id: req.peer_id.clone(),
            ffi_panic_total: req.ffi_panic_total,
            gpu_reset_total: req.gpu_reset_total,
            fault_ring_tail: scrubbed_tail,
            recorded_ns: req.recorded_ns,
        };
        let mut map = self
            .client_telemetry
            .lock()
            .map_err(|_| DaemonError::Store("client_telemetry mutex poisoned".to_owned()))?;
        map.insert(sanitized.peer_id.clone(), sanitized);
        Ok(())
    }

    /// Persists one `review_unit_proofs` row and pins its CAS digests in `cas_pins` (`RFC-A`).
    pub fn record_review_unit_proof(
        &self,
        row: &ReviewUnitProofRow,
        pin_cas_ns: Option<i64>,
    ) -> Result<(), DaemonError> {
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        db.upsert_review_unit_proof(row, pin_cas_ns)
            .map_err(|e| DaemonError::Store(e.to_string()))
    }

    #[allow(clippy::too_many_arguments)]
    fn evaluate_review_cedar(
        &self,
        principal_type: &str,
        principal_id: &str,
        surface: SurfaceKind,
        peer_role: &str,
        action: &str,
        repo_id: &str,
        review_ctx: &ReviewPolicyContext,
        now_ns: i64,
    ) -> Result<bool, DaemonError> {
        let policy = self
            .policy
            .read()
            .map_err(|_| DaemonError::Policy("policy engine lock poisoned".to_owned()))?;
        let req = PolicyRequest {
            principal_type: principal_type.to_owned(),
            principal_id: principal_id.to_owned(),
            action: action.to_owned(),
            resource_type: "Repo".to_owned(),
            resource_id: repo_id.to_owned(),
            context: PolicyContext {
                session_id: SessionId([0x01; 16]),
                autonomy_mode: AutonomyMode::SupervisedWave,
                sandbox_tier: SandboxTier::Tier2OsSandbox,
                egress_tier: EgressTier::AirgapLocal,
                agent_mode: AgentMode::Build,
                tainted_by_untrusted_read: false,
                action_consumes_tainted_input: false,
                target_is_pinned_llm_provider: false,
                source_trust_rank: TrustRank::OperatorSigned,
                action_risk: ActionRisk::LocalStateWrite,
                human_approved: true,
                hardware_biometric_verified: false,
                voice_confirmed: false,
                has_verified_tier3_override: false,
                pinned_allowlist_match: true,
                room_shared: false,
                scrubbed_clean: true,
                surface_kind: surface,
                peer_role: peer_role.to_owned(),
                peer_verified: true,
                peer_revoked: false,
                target_url_scheme: None,
                target_url_host: None,
                target_url_path: None,
                expected_source_digest: None,
                declassification: None,
            },
        };
        let decision = policy
            .evaluate_with_review_attrs(&req, review_ctx, now_ns)
            .map_err(|e| DaemonError::Policy(e.to_string()))?;
        Ok(decision.verdict == PolicyVerdict::Permit)
    }

    /// Enforces WIP backpressure (`MAX_PENDING_HUMAN_REVIEWS = 5`), exempting active `FixCode` items.
    pub fn check_review_dispatch_gate(
        &self,
        repo_id: &str,
        remediation_review_id: Option<[u8; 16]>,
        now_ns: i64,
    ) -> Result<(), DaemonError> {
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        if let Some(ref rid) = remediation_review_id
            && let Some(row) = db
                .get_review_unit_proof(rid)
                .map_err(|e| DaemonError::Store(e.to_string()))?
            && row.repo_id == repo_id
            && row.disposition.as_deref() == Some("FixCode")
        {
            return Ok(());
        }
        let pending = db
            .count_pending_human_reviews(repo_id, true, now_ns)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        if pending >= MAX_PENDING_HUMAN_REVIEWS {
            return Err(DaemonError::ReviewQueuePaused {
                repo_id: repo_id.to_owned(),
                pending,
                max: MAX_PENDING_HUMAN_REVIEWS,
            });
        }
        Ok(())
    }

    /// Handles `CMD_REVIEW_PROOF_GET` (`0x0DD9`) with the V1 response shape.
    pub fn handle_review_proof_get(
        &self,
        plane: SocketPlane,
        req: &ReviewProofGetReq,
    ) -> Result<ReviewProofGetResp, DaemonError> {
        self.build_review_proof_get_parts(plane, req)
            .map(|(v1, _)| v1)
    }

    /// Handles `CMD_REVIEW_PROOF_GET` (`0x0DD9`) when `EXT_CAP_HAVO_V1` is negotiated.
    pub fn handle_review_proof_get_v2(
        &self,
        plane: SocketPlane,
        req: &ReviewProofGetReq,
    ) -> Result<ReviewProofGetV2Resp, DaemonError> {
        self.build_review_proof_get_parts(plane, req)
            .map(|(v1, future_cost)| ReviewProofGetV2Resp { v1, future_cost })
    }

    fn build_review_proof_get_parts(
        &self,
        plane: SocketPlane,
        req: &ReviewProofGetReq,
    ) -> Result<(ReviewProofGetResp, Option<FutureCostBadgesV1>), DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_REVIEW_PROOF_GET,
            ));
        }
        let now_ns = SystemClock.now_ns();
        let since_ns = now_ns.saturating_sub(REVIEW_CONE_WINDOW_NS);

        // Read kernel_db snapshot first, then audit_db, then release both locks before CAS I/O.
        let (row, snap, recent, unresolved, cohorts) = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            let row = db
                .get_review_unit_proof(&req.review_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .ok_or_else(|| DaemonError::BadRequest("review_unit_proof not found".to_owned()))?;
            let snap = db
                .get_effective_autoclear_state(&row.repo_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            let recent = db
                .list_recent_review_proofs(&row.repo_id, since_ns, 256)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            let unresolved = db
                .list_unresolved_conflicts(256)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            let cohorts = db
                .query_cohort_shadow_soak(&row.repo_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            (row, snap, recent, unresolved, cohorts)
        };

        let escape_faults = {
            let audit = self
                .audit_db
                .lock()
                .map_err(|_| DaemonError::Store("audit_db mutex poisoned".to_owned()))?;
            let repo_faults = audit
                .count_review_escape_faults(&format!("autoclear:{}", row.repo_id))
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            let global_faults = audit
                .count_review_escape_faults(AUTOCLEAR_GLOBAL_SCOPE_ID)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            repo_faults.saturating_add(global_faults)
        };

        let wave_digest = compute_wave_digest(&recent, &unresolved);

        let bundle =
            read_review_proof_bundle(&self.config.state_dir, &row.proof_bundle_cas_blake3)?;
        let walkthrough = match row.walkthrough_cas_blake3 {
            Some(ref digest) => Some(read_walkthrough_blob(&self.config.state_dir, digest)?),
            None => bundle.walkthrough.clone(),
        };

        let base_flags = ConeRiskFlags {
            touches_protected_root: row.touches_protected_root,
            graph_completeness: row.graph_completeness,
            assertions_dropped: row.assertions_dropped,
            obligation_kind: row.obligation_kind,
            tier: row.tier,
        };
        let mut peer_flags = Vec::new();
        if !unresolved.is_empty() {
            peer_flags.push(ConeRiskFlags {
                touches_protected_root: false,
                graph_completeness: GraphCompleteness::Partial,
                assertions_dropped: false,
                obligation_kind: row.obligation_kind,
                tier: ReviewTier::WalkthroughRequired,
            });
        }
        let mut effective_tier = monotone_join_review_tier(&base_flags, &peer_flags);
        let mut trigger_sentence = row.trigger_sentence.clone();

        let expired_accept_risk = row.disposition.as_deref() == Some("AcceptRisk")
            && row.expires_ns.is_some_and(|exp| exp <= now_ns);
        if expired_accept_risk {
            effective_tier = ReviewTier::WalkthroughRequired;
            trigger_sentence =
                "Accepted risk expired; item returned to walkthrough review.".to_owned();
        } else if snap.effective_frozen && effective_tier == ReviewTier::AutoVerified {
            effective_tier = ReviewTier::WalkthroughRequired;
            trigger_sentence = "Auto-clear is frozen by policy; walkthrough required.".to_owned();
        } else if !unresolved.is_empty() && row.tier != ReviewTier::WalkthroughRequired {
            trigger_sentence =
                "Unresolved semantic conflict overlaps the review symbol cone.".to_owned();
        }

        let soak_passed = escape_faults == 0
            && !cohorts.is_empty()
            && cohorts.iter().all(|c| {
                c.distinct_utc_days >= SHADOW_SOAK_MIN_DAYS
                    && c.merged_count >= SHADOW_SOAK_MIN_MERGED_PER_COHORT
            });
        let batch_approval_required = !soak_passed && effective_tier == ReviewTier::AutoVerified;

        let receipt = ReviewReceiptCard {
            review_id: row.review_id,
            tier: effective_tier,
            trigger_sentence: truncate_trigger(&trigger_sentence),
            claim_proven: bundle.claim_proven,
            unverified_assumptions: bundle.unverified_assumptions,
            batch_approval_required,
            policy_epoch: snap.repo_epoch,
            effective_frozen: snap.effective_frozen,
        };
        receipt
            .validate()
            .map_err(|msg| DaemonError::Policy(msg.to_owned()))?;

        Ok((
            ReviewProofGetResp {
                receipt,
                obligations: bundle.obligations,
                walkthrough,
                walkthrough_cas_blake3: row.walkthrough_cas_blake3,
                global_epoch: snap.global_epoch,
                repo_epoch: snap.repo_epoch,
                proof_bundle_blake3: row.proof_bundle_cas_blake3,
                wave_digest,
            },
            bundle.future_cost,
        ))
    }

    /// Handles `CMD_REVIEW_DECIDE` (`0x0DDA`).
    pub fn handle_review_decide(
        &self,
        plane: SocketPlane,
        actor_id: &str,
        req: &ReviewDecideReq,
    ) -> Result<ReviewDecideResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(rpc_kind::CMD_REVIEW_DECIDE));
        }
        let is_break_glass = matches!(req.disposition, ReviewDisposition::BreakGlass { .. });
        let is_narrow = matches!(
            req.disposition,
            ReviewDisposition::NarrowPrecondition { .. }
        );
        if is_break_glass && plane != SocketPlane::Admin {
            return Err(DaemonError::UnauthorizedPlane(rpc_kind::CMD_REVIEW_DECIDE));
        }
        let now_ns = SystemClock.now_ns();
        req.validate(Some(now_ns))
            .map_err(|msg| DaemonError::BadRequest(msg.to_owned()))?;

        let (repo_id, graph_completeness, obligation_kind, tier) = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            let row = db
                .get_review_unit_proof(&req.review_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .ok_or_else(|| DaemonError::BadRequest("review_unit_proof not found".to_owned()))?;
            (
                row.repo_id,
                row.graph_completeness,
                row.obligation_kind,
                row.tier,
            )
        };
        let action = if is_break_glass {
            "BreakGlassReview"
        } else {
            "DecideReview"
        };
        let review_ctx = ReviewPolicyContext {
            frozen: false,
            soak_passed: false,
            evidence_bucket: "Deterministic".to_owned(),
            graph_completeness: graph_completeness.as_str().to_owned(),
            automerge_opt_in: false,
        };
        let permitted = self.evaluate_review_cedar(
            "User",
            actor_id,
            SurfaceKind::Cli,
            "",
            action,
            &repo_id,
            &review_ctx,
            now_ns,
        )?;
        if !permitted {
            return Err(DaemonError::Policy(format!(
                "Cedar policy denied {action} for {actor_id}"
            )));
        }
        if is_narrow {
            let narrow_ok = self.evaluate_contract_cedar(
                "User",
                actor_id,
                SurfaceKind::Cli,
                "",
                EgressTier::AirgapLocal,
                "NarrowContractPrecondition",
                &repo_id,
                &srx_policy::ContractPolicyContext::default(),
                now_ns,
            )?;
            if !narrow_ok {
                return Err(DaemonError::Policy(format!(
                    "Cedar policy denied NarrowContractPrecondition for {actor_id}"
                )));
            }
        }

        let since_ns = now_ns.saturating_sub(REVIEW_CONE_WINDOW_NS);
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        let recent = db
            .list_recent_review_proofs(&repo_id, since_ns, 256)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        let unresolved = db
            .list_unresolved_conflicts(256)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        let wave_digest = compute_wave_digest(&recent, &unresolved);
        if wave_digest != req.expected_wave_digest {
            return Err(DaemonError::BadRequest(
                "CAS mismatch: wave_digest changed".to_owned(),
            ));
        }
        let event_id = db
            .decide_review_unit_cas_and_enqueue_audit(
                &req.review_id,
                &req.disposition,
                actor_id,
                req.expected_global_epoch,
                req.expected_repo_epoch,
                req.expected_tier,
                &req.expected_proof_bundle_blake3,
                now_ns,
            )
            .map_err(|e| {
                let msg = e.to_string();
                if msg.contains("CAS mismatch") {
                    DaemonError::BadRequest(msg)
                } else {
                    DaemonError::Store(msg)
                }
            })?;
        let ru = db
            .get_review_unit(&req.review_id)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        let (task_id, change_id) = match ru {
            Some(ref unit) => {
                let hash = blake3::hash(unit.change_id.as_bytes());
                let mut cid = [0u8; 16];
                cid.copy_from_slice(&hash.as_bytes()[..16]);
                (unit.task_id, cid)
            }
            None => (req.review_id, req.review_id),
        };
        let override_kind = match req.disposition {
            ReviewDisposition::AcceptRisk { .. } => OverrideKind::AcceptRisk,
            ReviewDisposition::BreakGlass { .. } => OverrideKind::BreakGlass,
            ReviewDisposition::FixCode
            | ReviewDisposition::BatchApprove
            | ReviewDisposition::NarrowPrecondition { .. } => OverrideKind::None,
        };
        db.record_havo_event(
            &HavoSampleReportReq {
                source_event_id: *event_id.as_bytes(),
                task_id,
                change_id,
                session_id: [0u8; 16],
                review_id: Some(req.review_id),
                repo_id: repo_id.clone(),
                surface: HavoSurface::WebZeroJs,
                obligation_kind,
                tier,
                active_review_ms: 0,
                human_wait_ms: 0,
                prompt_interrupts: 0,
                policy_approvals_shown: 0,
                assumptions_overridden: 0,
                override_kind,
                cost_micro_usd: 0,
                verified_outcome_digest: Some(req.expected_proof_bundle_blake3),
            },
            tier,
            false,
            now_ns,
        )
        .map_err(|e| DaemonError::Store(e.to_string()))?;
        Ok(ReviewDecideResp {
            review_id: req.review_id,
            audit_event_id: *event_id.as_bytes(),
            disposition: req.disposition.as_str().to_owned(),
            updated_ns: now_ns,
        })
    }

    /// Handles `CMD_REVIEW_FREEZE_AUTOCLEAR` (`0x0DDB`) on `Lane::Control`.
    pub fn handle_review_freeze_autoclear(
        &self,
        plane: SocketPlane,
        actor_id: &str,
        req: &ReviewFreezeReq,
    ) -> Result<ReviewFreezeResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_REVIEW_FREEZE_AUTOCLEAR,
            ));
        }
        req.validate()
            .map_err(|msg| DaemonError::BadRequest(msg.to_owned()))?;
        let now_ns = SystemClock.now_ns();
        let review_ctx = ReviewPolicyContext {
            frozen: true,
            soak_passed: false,
            evidence_bucket: "Deterministic".to_owned(),
            graph_completeness: "Exact".to_owned(),
            automerge_opt_in: false,
        };
        let repo_id = req
            .scope_id
            .strip_prefix("autoclear:")
            .unwrap_or(&req.scope_id);
        let permitted = self.evaluate_review_cedar(
            "User",
            actor_id,
            SurfaceKind::Cli,
            "",
            "FreezeAutoclear",
            repo_id,
            &review_ctx,
            now_ns,
        )?;
        if !permitted {
            return Err(DaemonError::Policy(format!(
                "Cedar policy denied FreezeAutoclear for {actor_id}"
            )));
        }
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        let (snap, event_id) = db
            .freeze_autoclear_and_enqueue_audit(&req.scope_id, actor_id, &req.reason, now_ns)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        Ok(ReviewFreezeResp {
            scope_id: req.scope_id.clone(),
            audit_event_id: *event_id.as_bytes(),
            global_epoch: snap.global_epoch,
            repo_epoch: snap.repo_epoch,
            freeze_epoch: snap.freeze_epoch,
            effective_frozen: snap.effective_frozen,
        })
    }

    /// Handles `CMD_REVIEW_QUEUE_STATUS` (`0x0DDD`).
    pub fn handle_review_queue_status(
        &self,
        plane: SocketPlane,
        req: &ReviewQueueStatusReq,
    ) -> Result<ReviewQueueStatusResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_REVIEW_QUEUE_STATUS,
            ));
        }
        let repo_id = if req.repo_id.trim().is_empty() {
            "default"
        } else {
            req.repo_id.trim()
        };
        let now_ns = SystemClock.now_ns();
        let (pending_human_count, snap) = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            let count = db
                .count_pending_human_reviews(repo_id, true, now_ns)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            let snap = db
                .get_effective_autoclear_state(repo_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            (count, snap)
        };
        let review_ctx = ReviewPolicyContext {
            frozen: snap.effective_frozen,
            soak_passed: false,
            evidence_bucket: "Deterministic".to_owned(),
            graph_completeness: "Exact".to_owned(),
            automerge_opt_in: false,
        };
        let auto_merge_allowed = self.evaluate_review_cedar(
            "User",
            "operator",
            SurfaceKind::Cli,
            "",
            "AutoMergeReview",
            repo_id,
            &review_ctx,
            now_ns,
        )?;
        Ok(ReviewQueueStatusResp {
            repo_id: repo_id.to_owned(),
            pending_human_count,
            max_pending_human: MAX_PENDING_HUMAN_REVIEWS,
            dispatch_paused: pending_human_count >= MAX_PENDING_HUMAN_REVIEWS,
            global_epoch: snap.global_epoch,
            repo_epoch: snap.repo_epoch,
            effective_frozen: snap.effective_frozen,
            auto_merge_allowed,
        })
    }

    /// Records a P0/P1 escape linked to an `AutoVerified` review, tripping `SystemicFaultStreak` and freezing autoclear.
    pub fn record_review_escape_incident(
        &self,
        repo_id: &str,
        review_id: [u8; 16],
        severity: &str,
        reason: &str,
        actor_id: &str,
    ) -> Result<ReviewFreezeResp, DaemonError> {
        let now_ns = SystemClock.now_ns();
        let scope_id = format!("autoclear:{repo_id}");
        let exists_auto_verified = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            db.get_review_unit_proof(&review_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .is_some_and(|r| r.repo_id == repo_id && r.tier == ReviewTier::AutoVerified)
        };
        if !exists_auto_verified {
            return Err(DaemonError::BadRequest(
                "review_id must exist as an AutoVerified row in repo_id".to_owned(),
            ));
        }
        {
            let audit = self
                .audit_db
                .lock()
                .map_err(|_| DaemonError::Store("audit_db mutex poisoned".to_owned()))?;
            audit
                .record_review_escape_fault(&scope_id, &review_id, severity, reason, now_ns)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
        }
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        let (snap, event_id) = db
            .freeze_autoclear_and_enqueue_audit(&scope_id, actor_id, reason, now_ns)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        Ok(ReviewFreezeResp {
            scope_id,
            audit_event_id: *event_id.as_bytes(),
            global_epoch: snap.global_epoch,
            repo_epoch: snap.repo_epoch,
            freeze_epoch: snap.freeze_epoch,
            effective_frozen: snap.effective_frozen,
        })
    }

    /// Releases expired `review_unit_proof` pins and evicts oldest unpinned `review-cas` blobs above `max_bytes`.
    pub fn gc_review_cas(
        &self,
        now_ns: i64,
        max_bytes: u64,
    ) -> Result<ReviewCasGcReport, DaemonError> {
        let (pins_released, active_pins): (usize, BTreeSet<[u8; 32]>) = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            let released = db
                .release_expired_review_proof_cas_pins(now_ns)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            let active = db
                .list_active_cas_pin_digests()
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            (released, active)
        };
        let dir = receipt_cas_dir(&self.config.state_dir);
        ensure_safe_cas_dir(&dir)?;
        let mut total_bytes = 0u64;
        let mut candidates: Vec<(std::time::SystemTime, u64, PathBuf)> = Vec::new();
        for entry in fs::read_dir(&dir)
            .map_err(|e| DaemonError::Io(format!("read review-cas dir failed: {e}")))?
        {
            let entry =
                entry.map_err(|e| DaemonError::Io(format!("read review-cas entry failed: {e}")))?;
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if name_str.starts_with(".tmp-") {
                continue;
            }
            let path = entry.path();
            let meta = fs::symlink_metadata(&path)
                .map_err(|e| DaemonError::Io(format!("stat review-cas entry failed: {e}")))?;
            if meta.file_type().is_symlink() || !meta.file_type().is_file() {
                continue;
            }
            let size = meta.len();
            total_bytes = total_bytes.saturating_add(size);
            if let Some(digest) = parse_hex_digest_filename(&name_str)
                && !active_pins.contains(&digest)
            {
                let modified = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
                candidates.push((modified, size, path));
            }
        }
        candidates.sort_by_key(|(mtime, _, path)| (*mtime, path.clone()));
        let mut files_evicted = 0usize;
        let mut bytes_evicted = 0u64;
        for (_, size, path) in candidates {
            if total_bytes <= max_bytes {
                break;
            }
            if srx_sys::remove_regular_file_nofollow(&path, "review CAS blob").is_ok() {
                total_bytes = total_bytes.saturating_sub(size);
                bytes_evicted = bytes_evicted.saturating_add(size);
                files_evicted += 1;
            }
        }
        Ok(ReviewCasGcReport {
            pins_released,
            files_evicted,
            bytes_evicted,
            bytes_remaining: total_bytes,
        })
    }

    /// Builds a redacted offline forensic JSON bundle for `srx diag incident <review_id>`.
    pub fn build_incident_forensic_bundle(
        &self,
        review_id: [u8; 16],
    ) -> Result<serde_json::Value, DaemonError> {
        let matcher = LinearSecretMatcher::default();
        let (row, snap) = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            let row = db
                .get_review_unit_proof(&review_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .ok_or_else(|| DaemonError::BadRequest("review_unit_proof not found".to_owned()))?;
            let snap = db
                .get_effective_autoclear_state(&row.repo_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            (row, snap)
        };
        let escape_faults = {
            let audit = self
                .audit_db
                .lock()
                .map_err(|_| DaemonError::Store("audit_db mutex poisoned".to_owned()))?;
            audit
                .count_review_escape_faults(&format!("autoclear:{}", row.repo_id))
                .map_err(|e| DaemonError::Store(e.to_string()))?
        };
        let proof_bundle = match read_review_proof_bundle(
            &self.config.state_dir,
            &row.proof_bundle_cas_blake3,
        ) {
            Ok(b) => serde_json::to_value(b).unwrap_or(serde_json::Value::Null),
            Err(_) => {
                serde_json::json!({ "status": "CasEvicted", "digest": hex_lower_32(&row.proof_bundle_cas_blake3) })
            }
        };
        let walkthrough = match row.walkthrough_cas_blake3 {
            Some(ref d) => match read_walkthrough_blob(&self.config.state_dir, d) {
                Ok(w) => serde_json::to_value(w).unwrap_or(serde_json::Value::Null),
                Err(_) => serde_json::json!({ "status": "CasEvicted", "digest": hex_lower_32(d) }),
            },
            None => serde_json::Value::Null,
        };
        let raw = serde_json::json!({
            "schema": "srx.diag.incident/v1",
            "review_id": Uuid::from_bytes(row.review_id).to_string(),
            "repo_id": row.repo_id,
            "obligation_kind": row.obligation_kind.as_str(),
            "tier": row.tier.as_str(),
            "trigger_sentence": matcher.redact(&row.trigger_sentence).0,
            "graph_completeness": row.graph_completeness.as_str(),
            "disposition": row.disposition,
            "disposition_reason": row.disposition_reason.as_deref().map(|r| matcher.redact(r).0),
            "proof_bundle_blake3": hex_lower_32(&row.proof_bundle_cas_blake3),
            "proof_bundle": proof_bundle,
            "walkthrough": walkthrough,
            "autoclear": {
                "global_epoch": snap.global_epoch,
                "repo_epoch": snap.repo_epoch,
                "freeze_epoch": snap.freeze_epoch,
                "effective_frozen": snap.effective_frozen,
            },
            "systemic_fault_streak_open": escape_faults,
        });
        let redacted_str = matcher
            .redact(&serde_json::to_string(&raw).unwrap_or_else(|_| "{}".to_owned()))
            .0;
        serde_json::from_str(&redacted_str)
            .map_err(|e| DaemonError::Io(format!("re-parse redacted incident bundle: {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_proto::TestSummary;

    #[test]
    fn hardening_read_receipt_blob_rejects_symlink_and_oversized() {
        let base = std::env::temp_dir().join(format!("srxd-review-hardening-{}", Uuid::now_v7()));
        let _ = fs::remove_dir_all(&base);
        let receipt = ReceiptBlobV1 {
            receipt_id: [1u8; 16],
            task_id: [2u8; 16],
            session_id: [3u8; 16],
            snapshot_id: [4u8; 32],
            base_commit: [5u8; 32],
            diff_blake3: [6u8; 32],
            trace_ctx: None,
            commands: Vec::new(),
            test_summary: TestSummary {
                passed: 1,
                failed: 0,
                skipped: 0,
                duration_ms: 5,
            },
            semantic_conflicts: Vec::new(),
            policy_audit_id: [7u8; 16],
            cost_usd_micros: 0,
        };
        let digest = match write_receipt_blob(&base, &receipt) {
            Ok(d) => d,
            Err(e) => panic!("store receipt failed: {e}"),
        };
        let roundtrip = read_receipt_blob(&base, &digest);
        assert!(roundtrip.is_ok());

        let cas_dir = receipt_cas_dir(&base);
        let big_digest = [0xAAu8; 32];
        let big_path = cas_dir.join(format!("{}.json", hex_lower_32(&big_digest)));
        assert!(fs::write(&big_path, vec![b'x'; MAX_RECEIPT_BLOB_BYTES + 1]).is_ok());
        assert!(matches!(
            read_receipt_blob(&base, &big_digest),
            Err(DaemonError::BadRequest(_))
        ));

        #[cfg(unix)]
        {
            let target = base.join("outside.json");
            assert!(fs::write(&target, b"{}").is_ok());
            let sym_digest = [0xBBu8; 32];
            let sym_path = cas_dir.join(format!("{}.json", hex_lower_32(&sym_digest)));
            assert!(std::os::unix::fs::symlink(&target, &sym_path).is_ok());
            assert!(matches!(
                read_receipt_blob(&base, &sym_digest),
                Err(DaemonError::Policy(_))
            ));
        }

        let _ = fs::remove_dir_all(&base);
    }
}
