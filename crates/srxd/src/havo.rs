//! Daemon RPC handlers for `RFC-H1` lexicographic `HAVO` and materialized `taste_priors`.
//!
//! Runs strictly in `L0` (`srxd`) with zero upward dependencies on `L1`–`L4`.

use crate::{DaemonError, DaemonRuntime};
use srx_kernel::KernelError;
use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, EgressTier, HavoPolicyContext, LinearSecretMatcher,
    PolicyContext, PolicyRequest, PolicyVerdict, SandboxTier, SecretMatcher, SessionId, TrustRank,
};
use srx_proto::{
    EXT_CAP_HAVO_V1, HavoEscapeRecordReq, HavoEscapeRecordResp, HavoSampleReportReq,
    HavoSampleReportResp, HavoSummaryReq, HavoSummaryResp, HavoSurface, MAX_HAVO_SUMMARY_ROWS,
    MAX_TASTE_LIST, MAX_TASTE_PRIORS_PER_REPO, ObligationKind, Reversibility, ReviewTier,
    SocketPlane, SurfaceKind, TasteEventRecordReq, TasteEventRecordResp, TasteMutateAction,
    TastePriorListReq, TastePriorListResp, TastePriorMutateReq, TastePriorMutateResp,
    is_invisible_or_control, rpc_kind,
};
use srx_store::format_taste_markdown_entry;
use srx_sys::{OsClock, SystemClock};
use std::fs;
use std::io::{ErrorKind, Read as _, Write as _};
use std::path::Path;
use uuid::Uuid;

/// `90`-day replay-dedup retention window for `taste_event_dedup`.
pub const TASTE_DEDUP_RETENTION_NS: i64 = 90 * 86_400 * 1_000_000_000;
/// `24`-hour background prune cadence for `taste_event_dedup`.
pub const TASTE_DEDUP_PRUNE_INTERVAL_NS: i64 = 86_400 * 1_000_000_000;
/// Maximum byte length allowed when reading `.srx/taste.md` (`1 MiB`).
const MAX_TASTE_MD_BYTES: usize = 1024 * 1024;
const MAX_REPO_ID_BYTES: usize = 256;
const MAX_TASTE_KEY_BYTES: usize = 256;
const MAX_ESCAPE_REASON_BYTES: usize = 1024;
const DAY_NS: i64 = 86_400 * 1_000_000_000;

fn ct_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Caller identity projected into `Cedar` `inv-havo-*` evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HavoActor {
    pub principal_type: String,
    pub principal_id: String,
    pub surface: SurfaceKind,
    pub peer_role: String,
    pub peer_verified: bool,
    pub peer_revoked: bool,
    pub is_readonly_peer: bool,
    pub agent_mode: AgentMode,
}

impl HavoActor {
    /// Local human operator on the `CLI` surface in `Build` mode.
    pub fn local_human(actor_id: &str) -> Self {
        Self {
            principal_type: "User".to_owned(),
            principal_id: actor_id.to_owned(),
            surface: SurfaceKind::Cli,
            peer_role: String::new(),
            peer_verified: true,
            peer_revoked: false,
            is_readonly_peer: false,
            agent_mode: AgentMode::Build,
        }
    }
}

/// Verifies that the peer negotiated [`EXT_CAP_HAVO_V1`] inside `EXT_TAG_CAP_EXT_V2`.
pub fn require_havo_cap(negotiated_caps: &[String]) -> Result<(), DaemonError> {
    if negotiated_caps.iter().any(|tok| tok == EXT_CAP_HAVO_V1) {
        return Ok(());
    }
    Err(DaemonError::BadRequest(format!(
        "peer omitted required capability token '{EXT_CAP_HAVO_V1}'"
    )))
}

fn plane_label(plane: SocketPlane) -> &'static str {
    match plane {
        SocketPlane::Client => "Client",
        SocketPlane::Worker => "Worker",
        SocketPlane::Admin => "Admin",
    }
}

fn validate_repo_id(raw: &str) -> Result<(), DaemonError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || raw != trimmed
        || raw.len() > MAX_REPO_ID_BYTES
        || raw.contains("..")
        || raw.contains('\\')
        || raw.chars().any(is_invisible_or_control)
    {
        return Err(DaemonError::BadRequest(format!(
            "repo_id must be 1..={MAX_REPO_ID_BYTES} trimmed bytes without traversal, backslash, control, or invisible characters"
        )));
    }
    Ok(())
}

fn validate_taste_identifier(raw: &str, label: &str) -> Result<(), DaemonError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || raw != trimmed
        || raw.len() > MAX_TASTE_KEY_BYTES
        || raw.contains('`')
        || raw.chars().any(is_invisible_or_control)
    {
        return Err(DaemonError::BadRequest(format!(
            "{label} must be 1..={MAX_TASTE_KEY_BYTES} trimmed bytes without backticks, control, or invisible characters"
        )));
    }
    Ok(())
}

fn median_u64(sorted: &[u64]) -> Option<u64> {
    let n = sorted.len();
    if n == 0 {
        return None;
    }
    let mid = n / 2;
    if n % 2 == 1 {
        Some(sorted[mid])
    } else {
        let lo = sorted[mid - 1];
        let hi = sorted[mid];
        Some(lo + (hi - lo) / 2)
    }
}

fn trust_rank_from_u8(raw: u8) -> Result<TrustRank, DaemonError> {
    match raw {
        0 => Ok(TrustRank::UntrustedExternal),
        1 => Ok(TrustRank::RepoUnverified),
        2 => Ok(TrustRank::ToolOutput),
        3 => Ok(TrustRank::VerifiedArtifact),
        4 => Ok(TrustRank::OperatorSigned),
        _ => Err(DaemonError::Policy(format!(
            "invalid session_nodes.trust_rank {raw}; expected 0..=4"
        ))),
    }
}

fn map_kernel_taste_err(err: KernelError) -> DaemonError {
    match err {
        KernelError::PolicyDenied(msg) => DaemonError::Policy(msg),
        KernelError::InvalidInput(msg) => DaemonError::BadRequest(msg),
        other => DaemonError::Store(other.to_string()),
    }
}

fn hex_lower_32(bytes: &[u8; 32]) -> String {
    let mut out = String::with_capacity(64);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn ensure_not_symlink(path: &Path, label: &str) -> Result<(), DaemonError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.file_type().is_symlink() => Err(DaemonError::Policy(format!(
            "refusing symlink at {label}: {}",
            path.display()
        ))),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(DaemonError::Io(format!("stat {label} failed: {e}"))),
    }
}

fn ensure_ancestors_not_symlink(path: &Path, label: &str) -> Result<(), DaemonError> {
    for ancestor in path.ancestors() {
        if ancestor.as_os_str().is_empty() {
            continue;
        }
        ensure_not_symlink(ancestor, label)?;
    }
    Ok(())
}

fn append_taste_markdown_atomic(
    workspace_root: &Path,
    entry_line: &str,
) -> Result<(), DaemonError> {
    ensure_ancestors_not_symlink(workspace_root, "workspace_root")?;
    let srx_dir = workspace_root.join(".srx");
    ensure_not_symlink(&srx_dir, ".srx dir")?;
    match fs::create_dir(&srx_dir) {
        Ok(()) => {}
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
        Err(e) => return Err(DaemonError::Io(format!("create .srx dir failed: {e}"))),
    }
    let dir_meta = fs::symlink_metadata(&srx_dir)
        .map_err(|e| DaemonError::Io(format!("stat .srx dir failed: {e}")))?;
    if dir_meta.file_type().is_symlink() || !dir_meta.file_type().is_dir() {
        return Err(DaemonError::Policy(
            ".srx must be a non-symlink directory".to_owned(),
        ));
    }

    let taste_path = srx_dir.join("taste.md");
    ensure_not_symlink(&taste_path, ".srx/taste.md")?;

    let mut existing = String::new();
    let open_res = {
        let mut opts = fs::OpenOptions::new();
        opts.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.custom_flags(srx_sys::UNIX_O_NOFOLLOW | srx_sys::UNIX_O_NONBLOCK);
        }
        opts.open(&taste_path)
    };
    match open_res {
        Ok(file) => {
            let meta = file
                .metadata()
                .map_err(|e| DaemonError::Io(format!("metadata .srx/taste.md failed: {e}")))?;
            if !meta.file_type().is_file() {
                return Err(DaemonError::Policy(
                    ".srx/taste.md is not a regular file".to_owned(),
                ));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if meta.nlink() != 1 {
                    return Err(DaemonError::Policy(
                        ".srx/taste.md must not be hardlinked".to_owned(),
                    ));
                }
            }
            if meta.len() > MAX_TASTE_MD_BYTES as u64 {
                return Err(DaemonError::BadRequest(format!(
                    ".srx/taste.md exceeds {MAX_TASTE_MD_BYTES} bytes"
                )));
            }
            let mut buf = Vec::new();
            file.take((MAX_TASTE_MD_BYTES as u64).saturating_add(1))
                .read_to_end(&mut buf)
                .map_err(|e| DaemonError::Io(format!("read .srx/taste.md failed: {e}")))?;
            if buf.len() > MAX_TASTE_MD_BYTES {
                return Err(DaemonError::BadRequest(format!(
                    ".srx/taste.md exceeds {MAX_TASTE_MD_BYTES} bytes"
                )));
            }
            existing = String::from_utf8(buf).map_err(|e| {
                DaemonError::BadRequest(format!(".srx/taste.md invalid UTF-8: {e}"))
            })?;
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(DaemonError::Io(format!("open .srx/taste.md failed: {e}"))),
    }

    let trimmed_entry = entry_line.trim_end_matches('\n');
    if existing.lines().any(|line| line == trimmed_entry) {
        return Ok(());
    }
    let mut updated = existing;
    if !updated.is_empty() && !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(trimmed_entry);
    updated.push('\n');
    if updated.len() > MAX_TASTE_MD_BYTES {
        return Err(DaemonError::BadRequest(format!(
            ".srx/taste.md would exceed {MAX_TASTE_MD_BYTES} bytes"
        )));
    }

    let tmp_path = srx_dir.join(format!(".taste.md.tmp-{}", Uuid::now_v7()));
    let write_res = (|| -> Result<(), DaemonError> {
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600).custom_flags(srx_sys::UNIX_O_NOFOLLOW);
        }
        let mut tmp = opts
            .open(&tmp_path)
            .map_err(|e| DaemonError::Io(format!("create taste temp file failed: {e}")))?;
        tmp.write_all(updated.as_bytes())
            .map_err(|e| DaemonError::Io(format!("write taste temp file failed: {e}")))?;
        tmp.sync_all()
            .map_err(|e| DaemonError::Io(format!("fsync taste temp file failed: {e}")))?;
        drop(tmp);
        ensure_not_symlink(&taste_path, ".srx/taste.md")?;
        fs::rename(&tmp_path, &taste_path)
            .map_err(|e| DaemonError::Io(format!("rename taste temp file failed: {e}")))?;
        let mut dir_opts = fs::OpenOptions::new();
        dir_opts.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            dir_opts.custom_flags(srx_sys::UNIX_O_NOFOLLOW);
        }
        if let Ok(dir_file) = dir_opts.open(&srx_dir) {
            let _ = dir_file.sync_all();
        }
        Ok(())
    })();
    if write_res.is_err() {
        let _ = fs::remove_file(&tmp_path);
    }
    write_res
}

impl DaemonRuntime {
    #[allow(clippy::too_many_arguments)]
    fn evaluate_havo_cedar(
        &self,
        plane: SocketPlane,
        actor: &HavoActor,
        action: &str,
        resource_id: &str,
        session_id: [u8; 16],
        session_tainted: bool,
        reversibility: Reversibility,
        now_ns: i64,
    ) -> Result<bool, DaemonError> {
        let policy = self
            .policy
            .read()
            .map_err(|_| DaemonError::Policy("policy engine lock poisoned".to_owned()))?;
        let req = PolicyRequest {
            principal_type: actor.principal_type.clone(),
            principal_id: actor.principal_id.clone(),
            action: action.to_owned(),
            resource_type: "Repo".to_owned(),
            resource_id: resource_id.to_owned(),
            context: PolicyContext {
                session_id: SessionId(session_id),
                autonomy_mode: AutonomyMode::SupervisedWave,
                sandbox_tier: SandboxTier::Tier2OsSandbox,
                egress_tier: EgressTier::AirgapLocal,
                agent_mode: actor.agent_mode,
                tainted_by_untrusted_read: session_tainted,
                action_consumes_tainted_input: session_tainted,
                target_is_pinned_llm_provider: false,
                source_trust_rank: if session_tainted {
                    TrustRank::UntrustedExternal
                } else {
                    TrustRank::OperatorSigned
                },
                action_risk: ActionRisk::LocalStateWrite,
                human_approved: true,
                hardware_biometric_verified: false,
                voice_confirmed: false,
                has_verified_tier3_override: false,
                pinned_allowlist_match: true,
                room_shared: false,
                scrubbed_clean: true,
                surface_kind: actor.surface,
                peer_role: actor.peer_role.clone(),
                peer_verified: actor.peer_verified,
                peer_revoked: actor.peer_revoked,
                target_url_scheme: None,
                target_url_host: None,
                target_url_path: None,
                expected_source_digest: None,
                declassification: None,
            },
        };
        let havo_ctx = HavoPolicyContext {
            actor_plane: plane_label(plane).to_owned(),
            session_tainted,
            is_readonly_peer: actor.is_readonly_peer,
            decision_reversibility: reversibility.as_str().to_owned(),
        };
        let decision = policy
            .evaluate_with_havo_attrs(&req, &havo_ctx, now_ns)
            .map_err(|e| DaemonError::Policy(e.to_string()))?;
        Ok(decision.verdict == PolicyVerdict::Permit)
    }

    /// Prunes `taste_event_dedup` rows older than [`TASTE_DEDUP_RETENTION_NS`].
    pub fn prune_stale_taste_dedup(&self, now_ns: i64) -> Result<u64, DaemonError> {
        let cutoff = now_ns.saturating_sub(TASTE_DEDUP_RETENTION_NS);
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        db.prune_taste_event_dedup(cutoff)
            .map_err(|e| DaemonError::Store(e.to_string()))
    }

    /// Handles `CMD_HAVO_SUMMARY_GET` (`0x0DF0`) using the local human actor.
    pub fn handle_havo_summary_get(
        &self,
        plane: SocketPlane,
        req: &HavoSummaryReq,
    ) -> Result<HavoSummaryResp, DaemonError> {
        self.handle_havo_summary_get_with_actor(plane, &HavoActor::local_human("operator"), req)
    }

    /// Handles `CMD_HAVO_SUMMARY_GET` (`0x0DF0`) for an explicit [`HavoActor`].
    pub fn handle_havo_summary_get_with_actor(
        &self,
        plane: SocketPlane,
        actor: &HavoActor,
        req: &HavoSummaryReq,
    ) -> Result<HavoSummaryResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_HAVO_SUMMARY_GET,
            ));
        }
        if !(1..=90).contains(&req.window_days) {
            return Err(DaemonError::BadRequest(
                "window_days must be in 1..=90".to_owned(),
            ));
        }
        validate_repo_id(&req.repo_id)?;
        let now_ns = SystemClock.now_ns();
        let permitted = self.evaluate_havo_cedar(
            plane,
            actor,
            "ReadHavoSummary",
            &req.repo_id,
            [0x01; 16],
            false,
            Reversibility::Reversible,
            now_ns,
        )?;
        if !permitted {
            return Err(DaemonError::Policy(
                "Cedar policy denied ReadHavoSummary".to_owned(),
            ));
        }
        let since_ns = now_ns.saturating_sub(i64::from(req.window_days).saturating_mul(DAY_NS));
        let rows = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            db.query_havo_summary(&req.repo_id, since_ns, MAX_HAVO_SUMMARY_ROWS)
                .map_err(|e| DaemonError::Store(e.to_string()))?
        };
        let mut active_ms: Vec<u64> = rows.measured_groups.iter().map(|(ms, _)| *ms).collect();
        let mut interrupts: Vec<u64> = rows.measured_groups.iter().map(|(_, n)| *n).collect();
        active_ms.sort_unstable();
        interrupts.sort_unstable();
        let mean_interrupts = if interrupts.is_empty() {
            None
        } else {
            let sum: u128 = interrupts.iter().map(|n| u128::from(*n)).sum();
            Some(sum as f64 / interrupts.len() as f64)
        };
        let interactive_coverage_ratio = if rows.total_non_web_events == 0 {
            0.0
        } else {
            rows.measured_non_web_events as f64 / rows.total_non_web_events as f64
        };
        Ok(HavoSummaryResp {
            median_active_review_ms: median_u64(&active_ms),
            mean_interrupts,
            median_interrupts: median_u64(&interrupts),
            interactive_coverage_ratio,
            web_zero_js_count: rows.web_zero_js_count,
            policy_approvals_shown: rows.policy_approvals_shown,
            p03_bypasses: 0,
            probabilistic_overrides: 0,
            p0_p1_escapes: rows.p0_p1_escapes,
            truncated: rows.truncated,
        })
    }

    /// Handles `CMD_HAVO_SAMPLE_REPORT` (`0x0DF1`) using the local human actor.
    pub fn handle_havo_sample_report(
        &self,
        plane: SocketPlane,
        req: &HavoSampleReportReq,
    ) -> Result<HavoSampleReportResp, DaemonError> {
        self.handle_havo_sample_report_with_actor(plane, &HavoActor::local_human("operator"), req)
    }

    /// Handles `CMD_HAVO_SAMPLE_REPORT` (`0x0DF1`) for an explicit [`HavoActor`].
    pub fn handle_havo_sample_report_with_actor(
        &self,
        plane: SocketPlane,
        actor: &HavoActor,
        req: &HavoSampleReportReq,
    ) -> Result<HavoSampleReportResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_HAVO_SAMPLE_REPORT,
            ));
        }
        validate_repo_id(&req.repo_id)?;
        let now_ns = SystemClock.now_ns();
        let permitted = self.evaluate_havo_cedar(
            plane,
            actor,
            "ReportHavoSample",
            &req.repo_id,
            req.session_id,
            false,
            Reversibility::Reversible,
            now_ns,
        )?;
        if !permitted {
            return Err(DaemonError::Policy(
                "Cedar policy denied ReportHavoSample".to_owned(),
            ));
        }
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        let derived_tier = match req.review_id {
            Some(rid) => {
                let row = db
                    .get_review_unit_proof(&rid)
                    .map_err(|e| DaemonError::Store(e.to_string()))?
                    .ok_or_else(|| {
                        DaemonError::BadRequest("review_id not found in review_unit_proofs".into())
                    })?;
                if row.repo_id != req.repo_id {
                    return Err(DaemonError::BadRequest(
                        "review_id repo_id mismatch".to_owned(),
                    ));
                }
                row.tier
            }
            None => req.tier,
        };
        let surface_measured = req.surface != HavoSurface::WebZeroJs;
        let deduped = db
            .record_havo_event(req, derived_tier, surface_measured, now_ns)
            .map_err(map_kernel_taste_err)?;
        Ok(HavoSampleReportResp { deduped })
    }

    /// Handles `CMD_TASTE_PRIOR_LIST` (`0x0DF2`) using the local human actor.
    pub fn handle_taste_prior_list(
        &self,
        plane: SocketPlane,
        req: &TastePriorListReq,
    ) -> Result<TastePriorListResp, DaemonError> {
        self.handle_taste_prior_list_with_actor(plane, &HavoActor::local_human("operator"), req)
    }

    /// Handles `CMD_TASTE_PRIOR_LIST` (`0x0DF2`) for an explicit [`HavoActor`].
    pub fn handle_taste_prior_list_with_actor(
        &self,
        plane: SocketPlane,
        actor: &HavoActor,
        req: &TastePriorListReq,
    ) -> Result<TastePriorListResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_TASTE_PRIOR_LIST,
            ));
        }
        if req.repo_root_hash == [0u8; 32] {
            return Err(DaemonError::BadRequest(
                "repo_root_hash must not be all zeros".to_owned(),
            ));
        }
        let now_ns = SystemClock.now_ns();
        let resource_id = hex_lower_32(&req.repo_root_hash);
        let permitted = self.evaluate_havo_cedar(
            plane,
            actor,
            "ListTastePriors",
            &resource_id,
            [0x01; 16],
            false,
            Reversibility::Reversible,
            now_ns,
        )?;
        if !permitted {
            return Err(DaemonError::Policy(
                "Cedar policy denied ListTastePriors".to_owned(),
            ));
        }
        let limit = usize::from(req.limit).min(MAX_TASTE_LIST);
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        let reset_epoch = db
            .get_taste_reset_epoch(&req.repo_root_hash)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        let items = db
            .list_taste_priors(&req.repo_root_hash, req.include_forgotten, limit)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        Ok(TastePriorListResp { reset_epoch, items })
    }

    /// Handles `CMD_TASTE_EVENT_RECORD` (`0x0DF3`) using the local human actor.
    pub fn handle_taste_event_record(
        &self,
        plane: SocketPlane,
        req: &TasteEventRecordReq,
    ) -> Result<TasteEventRecordResp, DaemonError> {
        self.handle_taste_event_record_with_actor(plane, &HavoActor::local_human("operator"), req)
    }

    /// Handles `CMD_TASTE_EVENT_RECORD` (`0x0DF3`) for an explicit [`HavoActor`].
    pub fn handle_taste_event_record_with_actor(
        &self,
        plane: SocketPlane,
        actor: &HavoActor,
        req: &TasteEventRecordReq,
    ) -> Result<TasteEventRecordResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_TASTE_EVENT_RECORD,
            ));
        }
        if req.repo_root_hash == [0u8; 32]
            || req.source_event_id == [0u8; 16]
            || req.session_id == [0u8; 16]
        {
            return Err(DaemonError::BadRequest(
                "taste event IDs and repo_root_hash must not be all zeros".to_owned(),
            ));
        }
        let now_ns = SystemClock.now_ns();
        let session_tainted = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            let session = db
                .get_chat_session(req.session_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .ok_or_else(|| {
                    DaemonError::Policy("taste event requires a persisted session".to_owned())
                })?;
            session.tainted
        };
        if session_tainted {
            return Err(DaemonError::Policy(
                "taste event denied for tainted session".to_owned(),
            ));
        }
        let derived_rev = if matches!(
            req.obligation_kind,
            Some(ObligationKind::FormatOnly | ObligationKind::DocsOnly)
        ) && req.ast_category_ref.is_some_and(|r| r != [0u8; 32])
        {
            Reversibility::Reversible
        } else {
            Reversibility::HardToReverse
        };
        let resource_id = hex_lower_32(&req.repo_root_hash);
        let permitted = self.evaluate_havo_cedar(
            plane,
            actor,
            "RecordTasteEvent",
            &resource_id,
            req.session_id,
            session_tainted,
            derived_rev,
            now_ns,
        )?;
        if !permitted {
            return Err(DaemonError::Policy(
                "Cedar policy denied RecordTasteEvent".to_owned(),
            ));
        }
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        db.record_taste_event_tx(req, derived_rev, now_ns)
            .map_err(map_kernel_taste_err)
    }

    /// Handles `CMD_TASTE_PRIOR_MUTATE` (`0x0DF4`) using the local human actor.
    pub fn handle_taste_prior_mutate(
        &self,
        plane: SocketPlane,
        req: &TastePriorMutateReq,
    ) -> Result<TastePriorMutateResp, DaemonError> {
        self.handle_taste_prior_mutate_with_actor(plane, &HavoActor::local_human("operator"), req)
    }

    /// Handles `CMD_TASTE_PRIOR_MUTATE` (`0x0DF4`) for an explicit [`HavoActor`].
    pub fn handle_taste_prior_mutate_with_actor(
        &self,
        plane: SocketPlane,
        actor: &HavoActor,
        req: &TastePriorMutateReq,
    ) -> Result<TastePriorMutateResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_TASTE_PRIOR_MUTATE,
            ));
        }
        if req.repo_root_hash == [0u8; 32] {
            return Err(DaemonError::BadRequest(
                "repo_root_hash must not be all zeros".to_owned(),
            ));
        }
        let now_ns = SystemClock.now_ns();
        let resource_id = hex_lower_32(&req.repo_root_hash);
        match req.action {
            TasteMutateAction::Forget | TasteMutateAction::ResetAll => {
                // Forget and ResetAll stay exempt from sessions.tainted == 0.
                let permitted = self.evaluate_havo_cedar(
                    plane,
                    actor,
                    "MutateTastePrior",
                    &resource_id,
                    [0x01; 16],
                    false,
                    Reversibility::HardToReverse,
                    now_ns,
                )?;
                if !permitted {
                    return Err(DaemonError::Policy(
                        "Cedar policy denied MutateTastePrior".to_owned(),
                    ));
                }
                let db = self
                    .kernel_db
                    .lock()
                    .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
                db.mutate_taste_prior_tx(req, now_ns)
                    .map_err(map_kernel_taste_err)
            }
            TasteMutateAction::PinRule => {
                let decision_key = req.decision_key.as_deref().ok_or_else(|| {
                    DaemonError::BadRequest("PinRule requires decision_key".to_owned())
                })?;
                validate_taste_identifier(decision_key, "decision_key")?;
                let pinned_rule_id = req.pinned_rule_id.as_deref().ok_or_else(|| {
                    DaemonError::BadRequest("PinRule requires pinned_rule_id".to_owned())
                })?;
                validate_taste_identifier(pinned_rule_id, "pinned_rule_id")?;
                let canonical_root =
                    fs::canonicalize(&self.config.workspace_root).map_err(|e| {
                        DaemonError::Io(format!("canonicalize workspace_root failed: {e}"))
                    })?;
                let expected_hash =
                    *blake3::hash(canonical_root.to_string_lossy().as_bytes()).as_bytes();
                if !ct_eq_32(&req.repo_root_hash, &expected_hash) {
                    return Err(DaemonError::Policy(
                        "PinRule repo_root_hash does not match workspace_root".to_owned(),
                    ));
                }
                let (linked_session_id, proposed_rank, prompt_input_ranks, prior) = {
                    let db = self
                        .kernel_db
                        .lock()
                        .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
                    let sessions = db
                        .list_chat_sessions(128)
                        .map_err(|e| DaemonError::Store(e.to_string()))?;
                    let session = sessions.into_iter().next().ok_or_else(|| {
                        DaemonError::Policy(
                            "PinRule requires a persisted linked session".to_owned(),
                        )
                    })?;
                    if session.tainted {
                        return Err(DaemonError::Policy(
                            "PinRule denied for tainted linked session".to_owned(),
                        ));
                    }
                    let nodes = db
                        .list_session_nodes(session.session_id)
                        .map_err(|e| DaemonError::Store(e.to_string()))?;
                    if nodes.is_empty() {
                        return Err(DaemonError::Policy(
                            "PinRule requires non-empty session_nodes".to_owned(),
                        ));
                    }
                    if nodes.iter().any(|n| n.tainted) {
                        return Err(DaemonError::Policy(
                            "PinRule denied because linked session contains tainted turn node"
                                .to_owned(),
                        ));
                    }
                    let mut prompt_input_ranks = Vec::with_capacity(nodes.len());
                    for n in &nodes {
                        prompt_input_ranks.push(trust_rank_from_u8(n.trust_rank)?);
                    }
                    let min_input = TrustRank::propagate_min(&prompt_input_ranks);
                    if min_input == TrustRank::UntrustedExternal {
                        return Err(DaemonError::Policy(
                            "PinRule denied for UntrustedExternal input rank".to_owned(),
                        ));
                    }
                    let proposed_rank = min_input.min_rank(TrustRank::ToolOutput);
                    let prior = db
                        .list_taste_priors(&req.repo_root_hash, false, MAX_TASTE_PRIORS_PER_REPO)
                        .map_err(|e| DaemonError::Store(e.to_string()))?
                        .into_iter()
                        .find(|p| p.decision_key == decision_key)
                        .ok_or_else(|| {
                            DaemonError::BadRequest(
                                "active taste prior not found for PinRule".to_owned(),
                            )
                        })?;
                    (session.session_id, proposed_rank, prompt_input_ranks, prior)
                };
                let permitted = self.evaluate_havo_cedar(
                    plane,
                    actor,
                    "MutateTastePrior",
                    &resource_id,
                    linked_session_id,
                    false,
                    Reversibility::HardToReverse,
                    now_ns,
                )?;
                if !permitted {
                    return Err(DaemonError::Policy(
                        "Cedar policy denied MutateTastePrior".to_owned(),
                    ));
                }
                validate_taste_identifier(&prior.decision_key, "prior.decision_key")?;
                if prior.default_value.contains('`')
                    || prior.default_value.chars().any(is_invisible_or_control)
                {
                    return Err(DaemonError::Policy(
                        "PinRule rejected unsafe characters in default_value".to_owned(),
                    ));
                }
                let secret_matcher = LinearSecretMatcher::new();
                if secret_matcher.redact(&prior.decision_key).1 > 0
                    || secret_matcher.redact(&prior.default_value).1 > 0
                {
                    return Err(DaemonError::Policy(
                        "PinRule rejected secret material in taste prior".to_owned(),
                    ));
                }
                let body = format!(
                    "- `{}`: `{}` (pinned)",
                    prior.decision_key, prior.default_value
                );
                let formatted =
                    format_taste_markdown_entry(&body, proposed_rank, &prompt_input_ranks)
                        .map_err(map_kernel_taste_err)?;
                append_taste_markdown_atomic(&canonical_root, &formatted)?;
                let db = self
                    .kernel_db
                    .lock()
                    .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
                db.mutate_taste_prior_tx(req, now_ns)
                    .map_err(map_kernel_taste_err)
            }
        }
    }

    /// Handles `CMD_HAVO_ESCAPE_RECORD` (`0x0DF5`, `Admin` plane only) using the local admin actor.
    pub fn handle_havo_escape_record(
        &self,
        plane: SocketPlane,
        req: &HavoEscapeRecordReq,
    ) -> Result<HavoEscapeRecordResp, DaemonError> {
        self.handle_havo_escape_record_with_actor(plane, &HavoActor::local_human("admin"), req)
    }

    /// Handles `CMD_HAVO_ESCAPE_RECORD` (`0x0DF5`, `Admin` plane only) for an explicit [`HavoActor`].
    pub fn handle_havo_escape_record_with_actor(
        &self,
        plane: SocketPlane,
        actor: &HavoActor,
        req: &HavoEscapeRecordReq,
    ) -> Result<HavoEscapeRecordResp, DaemonError> {
        if plane != SocketPlane::Admin {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_HAVO_ESCAPE_RECORD,
            ));
        }
        validate_repo_id(&req.repo_id)?;
        if req.review_id == [0u8; 16] {
            return Err(DaemonError::BadRequest(
                "review_id must not be all zeros".to_owned(),
            ));
        }
        if req.reason.trim().is_empty()
            || req.reason.len() > MAX_ESCAPE_REASON_BYTES
            || req.reason.chars().any(is_invisible_or_control)
        {
            return Err(DaemonError::BadRequest(format!(
                "reason must be 1..={MAX_ESCAPE_REASON_BYTES} bytes without control or invisible characters"
            )));
        }
        let now_ns = SystemClock.now_ns();
        let permitted = self.evaluate_havo_cedar(
            plane,
            actor,
            "BackfillHavoEscape",
            &req.repo_id,
            [0x01; 16],
            false,
            Reversibility::HardToReverse,
            now_ns,
        )?;
        if !permitted {
            return Err(DaemonError::Policy(
                "Cedar policy denied BackfillHavoEscape".to_owned(),
            ));
        }
        let (derived_tier, deduped) = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            let row = db
                .get_review_unit_proof(&req.review_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .ok_or_else(|| {
                    DaemonError::BadRequest("review_id not found in review_unit_proofs".into())
                })?;
            if row.repo_id != req.repo_id {
                return Err(DaemonError::BadRequest(
                    "review_id repo_id mismatch".to_owned(),
                ));
            }
            let deduped = db
                .record_havo_escape_event(req, row.tier, now_ns)
                .map_err(map_kernel_taste_err)?;
            (row.tier, deduped)
        };
        let breaker_tripped = if !deduped && derived_tier == ReviewTier::AutoVerified {
            self.record_review_escape_incident(
                &req.repo_id,
                req.review_id,
                req.severity.as_str(),
                &req.reason,
                &actor.principal_id,
            )?;
            true
        } else {
            false
        };
        Ok(HavoEscapeRecordResp {
            deduped,
            breaker_tripped,
        })
    }
}
