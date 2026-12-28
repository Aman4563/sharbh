//! ReviewUnit, ReceiptBlobV1 BLAKE3 CAS, and peer client telemetry handlers (`ADR-0040`).

use crate::{DaemonError, DaemonRuntime};
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use srx_proto::{
    CasDigestReq, ClientTelemetryPush, ConflictCheckReq, DismissAck, DismissedFeedbackRecord,
    ReceiptBlobV1, ReviewUnitIdReq, ReviewUnitListReq, ReviewUnitSummary, SemanticConflict,
    is_invisible_or_control,
};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// Maximum serialized byte length allowed for one `ReceiptBlobV1` (`4 MiB`).
pub const MAX_RECEIPT_BLOB_BYTES: usize = 4 * 1024 * 1024;
/// Maximum tail entries accepted in one [`ClientTelemetryPush`].
pub const MAX_TELEMETRY_TAIL_ENTRIES: usize = 64;
/// Maximum aggregate byte length of scrubbed `fault_ring_tail` entries (`4 KiB`).
pub const MAX_TELEMETRY_TAIL_BYTES: usize = 4 * 1024;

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
    fs::create_dir_all(dir).map_err(|e| DaemonError::Io(format!("create CAS dir failed: {e}")))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
            .map_err(|e| DaemonError::Io(format!("chmod 0700 CAS dir failed: {e}")))?;
    }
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
    let dst = dir.join(format!("{}.json", hex_lower_32(&digest)));
    if fs::symlink_metadata(&dst).is_ok() {
        return Ok(digest);
    }
    let tmp = dir.join(format!(".tmp-{}.json", Uuid::now_v7()));
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts
        .open(&tmp)
        .map_err(|e| DaemonError::Io(format!("create temp receipt blob failed: {e}")))?;
    file.write_all(&bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| {
            let _ = fs::remove_file(&tmp);
            DaemonError::Io(format!("write temp receipt blob failed: {e}"))
        })?;
    drop(file);
    fs::rename(&tmp, &dst).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        DaemonError::Io(format!("rename receipt blob failed: {e}"))
    })?;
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
        fs::read(&path).map_err(|e| DaemonError::Io(format!("read receipt blob failed: {e}")))?;
    let actual = *blake3::hash(&bytes).as_bytes();
    if actual != *digest {
        return Err(DaemonError::Policy(
            "receipt blob BLAKE3 integrity mismatch".to_owned(),
        ));
    }
    serde_json::from_slice(&bytes)
        .map_err(|e| DaemonError::Io(format!("decode ReceiptBlobV1 failed: {e}")))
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
}
