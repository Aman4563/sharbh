//! Tighten-only runtime policy bundles: admin RPC, persisted audit rows, and durable state.
//!
//! `srxd` keeps each applied bundle in `state_dir/policy-bundles.json` (mode `0600`) and applies
//! it again at startup. A state file that `srxd` cannot verify stops the startup.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use srx_kernel::{AuditCategory, AuditLedger, AuditOutboxEntry, KernelError, OutboxSeq};
use srx_policy::{
    BundleReloadOutcome, CedarPolicyEngine, PolicyAuditSink, PolicyBundleAudit, PolicyError,
};
use srx_proto::{PolicyBundleReloadReq, PolicyBundleReloadResp};
use srx_store::AuditStore;
use srx_sys::{OsClock, SystemClock};

use crate::{
    DaemonError, DaemonRuntime, decode_hex_32, digest_hex, sanitize_worker_line, sha256_hex_lower,
};

const BUNDLE_FILE: &str = "policy-bundles.json";
const BUNDLE_SCHEMA_VER: u32 = 1;
/// Above the JSON size of the largest bundle set that the engine budget accepts.
const MAX_BUNDLE_FILE_BYTES: u64 = 16 * 1024 * 1024;
/// Matches `srx-policy`'s `MAX_ACTIVE_OVERLAYS` cap (not re-exported at crate root).
const MAX_STORED_BUNDLES: usize = 64;
const MAX_AUDIT_REASON_BYTES: usize = 512;

fn outcome_name(outcome: BundleReloadOutcome) -> &'static str {
    match outcome {
        BundleReloadOutcome::Applied => "applied",
        BundleReloadOutcome::AlreadyLoaded => "already_loaded",
        BundleReloadOutcome::Rejected => "rejected",
    }
}

/// Writes one `srx-audit.db` row for each bundle reload attempt.
struct BundleAuditSink {
    audit_db: Arc<Mutex<AuditStore>>,
    next_audit_seq: Arc<AtomicU64>,
    failed_rows: AtomicU64,
}

impl BundleAuditSink {
    fn append(&self, row: &PolicyBundleAudit) -> Result<(), KernelError> {
        let payload = serde_json::json!({
            "bundle_sha256": digest_hex(&row.bundle_digest),
            "combined_overlay_bytes": row.combined_overlay_bytes,
            "event": "policy_bundle_reload",
            "forbid_statements": row.forbid_statements,
            "outcome": outcome_name(row.outcome),
            "reason": row
                .reason
                .as_deref()
                .map(|r| sanitize_worker_line(r, MAX_AUDIT_REASON_BYTES)),
        });
        let entry = AuditOutboxEntry {
            outbox_seq: OutboxSeq(self.next_audit_seq.fetch_add(1, Ordering::AcqRel)),
            event_id: uuid::Uuid::now_v7(),
            category: AuditCategory::PolicyDecision,
            actor: "policy_bundle_reload".to_owned(),
            payload_jcs: payload.to_string(),
            created_ns: OsClock::now_ns(&SystemClock),
        };
        let audit = self
            .audit_db
            .lock()
            .map_err(|_| KernelError::Storage("audit lock poisoned".to_owned()))?;
        audit.append_idempotent(&entry).map(|_| ())
    }
}

impl PolicyAuditSink for BundleAuditSink {
    fn record_bundle_reload(&self, row: &PolicyBundleAudit) {
        // The sink cannot return an error; the RPC handler reads this count.
        if self.append(row).is_err() {
            self.failed_rows.fetch_add(1, Ordering::AcqRel);
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BundleFile {
    schema_ver: u32,
    bundles: Vec<StoredBundle>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredBundle {
    sha256: String,
    text: String,
}

/// The bundles that earlier `srxd` runs applied, with the file that holds them.
pub(crate) struct Stored {
    path: PathBuf,
    applied: Vec<String>,
}

impl Stored {
    /// Reads and verifies the state file. An absent file means that no bundle is applied.
    pub(crate) fn load(state_dir: &Path) -> Result<Self, DaemonError> {
        let path = state_dir.join(BUNDLE_FILE);
        match read_state(&path) {
            Ok(applied) => Ok(Self { path, applied }),
            Err(reason) => Err(unusable(&path, &reason)),
        }
    }

    /// Builds the startup engine from the org overlays plus each stored bundle.
    pub(crate) fn engine<'a>(
        &self,
        org_overlays: impl Iterator<Item = &'a String>,
    ) -> Result<CedarPolicyEngine, DaemonError> {
        let overlays = combined(org_overlays, &self.applied);
        CedarPolicyEngine::with_forbid_overlays([0u8; 32], &overlays).map_err(|err| {
            if self.applied.is_empty() {
                DaemonError::Policy(err.to_string())
            } else {
                unusable(&self.path, &err.to_string())
            }
        })
    }
}

fn unusable(path: &Path, reason: &str) -> DaemonError {
    DaemonError::Config(format!(
        "policy bundle state {} is not usable: {reason}. srxd does not start with a looser \
         policy. Restore the file, or move it away and apply the bundles again (specs/sandbox.md)",
        path.display()
    ))
}

fn read_state(path: &Path) -> Result<Vec<String>, String> {
    use std::io::Read as _;

    let mut opts = std::fs::OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(srx_sys::UNIX_O_NOFOLLOW | srx_sys::UNIX_O_NONBLOCK);
    }
    let file = match opts.open(path) {
        Ok(file) => file,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err.to_string()),
    };
    let meta = file.metadata().map_err(|e| e.to_string())?;
    if !meta.file_type().is_file() {
        return Err("the state path is not a regular file".to_owned());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.mode() & 0o077 != 0 {
            return Err("other users have access to the file; set mode 0600".to_owned());
        }
        let euid = srx_sandbox_sys::current_euid().map_err(|e| e.to_string())?;
        if meta.uid() != euid {
            return Err("another user owns the policy bundle state".to_owned());
        }
        if meta.nlink() != 1 {
            return Err("hardlinked policy bundle state is refused".to_owned());
        }
    }
    if meta.len() > MAX_BUNDLE_FILE_BYTES {
        return Err(format!("the state exceeds {MAX_BUNDLE_FILE_BYTES} bytes"));
    }
    let mut bytes = Vec::new();
    file.take(MAX_BUNDLE_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BUNDLE_FILE_BYTES {
        return Err(format!("the state exceeds {MAX_BUNDLE_FILE_BYTES} bytes"));
    }
    let raw = String::from_utf8(bytes).map_err(|e| e.to_string())?;
    let file: BundleFile = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    if file.schema_ver != BUNDLE_SCHEMA_VER {
        return Err(format!("unsupported schema_ver {}", file.schema_ver));
    }
    if file.bundles.len() > MAX_STORED_BUNDLES {
        return Err(format!("stored policy bundles exceed {MAX_STORED_BUNDLES}"));
    }
    file.bundles
        .into_iter()
        .map(|bundle| {
            let valid_hex = bundle.sha256.len() == 64
                && bundle
                    .sha256
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
            if valid_hex && sha256_hex_lower(bundle.text.as_bytes()) == bundle.sha256 {
                Ok(bundle.text)
            } else {
                Err(format!("digest mismatch for bundle {}", bundle.sha256))
            }
        })
        .collect()
}

/// Replaces the state file. The rename is atomic, and the directory sync makes it durable.
fn write_state(path: &Path, applied: &[String]) -> Result<(), String> {
    use std::io::Write;

    match std::fs::symlink_metadata(path) {
        Ok(meta) if !meta.file_type().is_file() => {
            return Err("the state path is not a regular file".to_owned());
        }
        Ok(meta) => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                let euid = srx_sandbox_sys::current_euid().map_err(|e| e.to_string())?;
                if meta.uid() != euid {
                    return Err("another user owns the policy bundle state".to_owned());
                }
                if meta.nlink() != 1 {
                    return Err("hardlinked policy bundle state is refused".to_owned());
                }
            }
            #[cfg(not(unix))]
            let _ = meta;
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => return Err(err.to_string()),
    }
    let dir = path
        .parent()
        .ok_or_else(|| "the state path has no parent directory".to_owned())?;
    let bytes = serde_json::to_vec(&BundleFile {
        schema_ver: BUNDLE_SCHEMA_VER,
        bundles: applied
            .iter()
            .map(|text| StoredBundle {
                sha256: sha256_hex_lower(text.as_bytes()),
                text: text.clone(),
            })
            .collect(),
    })
    .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BUNDLE_FILE_BYTES {
        return Err(format!("the state exceeds {MAX_BUNDLE_FILE_BYTES} bytes"));
    }

    let tmp = dir.join(format!(".{BUNDLE_FILE}.{}.tmp", uuid::Uuid::now_v7()));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600).custom_flags(srx_sys::UNIX_O_NOFOLLOW);
    }
    let written = options.open(&tmp).and_then(|mut file| {
        file.write_all(&bytes)?;
        // The umask can remove owner bits from the creation mode.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        }
        file.sync_all()?;
        std::fs::rename(&tmp, path)
    });
    if let Err(err) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(err.to_string());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(srx_sys::UNIX_O_NOFOLLOW)
            .open(dir)
            .and_then(|d| d.sync_all())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The org overlays, then each runtime bundle that is not already one of them.
fn combined<'a>(org_overlays: impl Iterator<Item = &'a String>, applied: &[String]) -> Vec<String> {
    let mut overlays: Vec<String> = org_overlays.cloned().collect();
    let extra: Vec<String> = applied
        .iter()
        .filter(|bundle| !overlays.contains(bundle))
        .cloned()
        .collect();
    overlays.extend(extra);
    overlays
}

/// Bundles applied at runtime, plus the audit sink that each rebuilt engine needs.
pub(crate) struct RuntimeBundles {
    sink: Arc<BundleAuditSink>,
    path: PathBuf,
    applied: Mutex<Vec<String>>,
}

impl RuntimeBundles {
    pub(crate) fn new(
        stored: Stored,
        audit_db: Arc<Mutex<AuditStore>>,
        next_audit_seq: Arc<AtomicU64>,
    ) -> Self {
        Self {
            sink: Arc::new(BundleAuditSink {
                audit_db,
                next_audit_seq,
                failed_rows: AtomicU64::new(0),
            }),
            path: stored.path,
            applied: Mutex::new(stored.applied),
        }
    }

    /// Attaches the audit sink to a new engine.
    pub(crate) fn attach(&self, engine: CedarPolicyEngine) -> CedarPolicyEngine {
        let sink: Arc<dyn PolicyAuditSink> = self.sink.clone();
        engine.with_audit_sink(sink)
    }

    /// Serializes a bundle reload with an engine rebuild. Take it before the `policy` lock.
    pub(crate) fn lock(&self) -> MutexGuard<'_, Vec<String>> {
        self.applied.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Builds an engine from the org overlays plus each bundle applied at runtime.
    ///
    /// Hold `applied` until the new engine replaces the old one.
    pub(crate) fn rebuild<'a>(
        &self,
        applied: &[String],
        org_overlays: impl Iterator<Item = &'a String>,
    ) -> Result<CedarPolicyEngine, PolicyError> {
        let overlays = combined(org_overlays, applied);
        CedarPolicyEngine::with_forbid_overlays([0u8; 32], &overlays)
            .map(|engine| self.attach(engine))
    }

    fn failed_rows(&self) -> u64 {
        self.sink.failed_rows.load(Ordering::Acquire)
    }
}

impl DaemonRuntime {
    /// Applies one `forbid`-only bundle. The caller must hold the Admin plane.
    pub(crate) fn handle_policy_bundle_reload(
        &self,
        req: &PolicyBundleReloadReq,
    ) -> Result<PolicyBundleReloadResp, DaemonError> {
        let digest = decode_hex_32(&req.bundle_sha256).map_err(|_| {
            DaemonError::BadRequest("bundle_sha256 must be 64 hex characters".to_owned())
        })?;
        // An OrgMdm rebuild cannot run between the apply and the push.
        let mut applied = self.bundles.lock();
        let failed_before = self.bundles.failed_rows();
        let result = self
            .policy
            .read()
            .map_err(|_| DaemonError::Io("policy lock poisoned".to_owned()))?
            .reload_bundle_bytes(req.bundle.as_bytes(), digest);
        // `AlreadyLoaded` is kept too: the match can be an org overlay that changes later.
        // The file is written on each success, so that a retry repairs a failed save.
        let mut saved = Ok(());
        if result.is_ok() {
            self.recheck_proximity_policy();
            if !applied.contains(&req.bundle) {
                applied.push(req.bundle.clone());
            }
            saved = write_state(&self.bundles.path, &applied);
        }
        saved.map_err(|reason| {
            DaemonError::Store(format!(
                "policy bundle is active, but it is not persisted: {reason}"
            ))
        })?;
        if self.bundles.failed_rows() != failed_before {
            let state = if result.is_ok() { "active" } else { "rejected" };
            return Err(DaemonError::Store(format!(
                "policy bundle is {state}, but its audit row was not persisted"
            )));
        }
        let row = result.map_err(|e| DaemonError::Policy(e.to_string()))?;
        Ok(PolicyBundleReloadResp {
            bundle_sha256: digest_hex(&row.bundle_digest),
            outcome: outcome_name(row.outcome).to_owned(),
            forbid_statements: row.forbid_statements,
            combined_overlay_bytes: row.combined_overlay_bytes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sink_counts_a_row_that_it_cannot_persist() -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("srxd-bundle-sink-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&dir)?;
        let db = dir.join("srx-audit.db");
        drop(AuditStore::open(&db, srx_kernel::BreakerConfig::default())?);
        let read_only = Arc::new(Mutex::new(AuditStore::open_read_only(&db)?));
        let bundles =
            RuntimeBundles::new(Stored::load(&dir)?, read_only, Arc::new(AtomicU64::new(1)));

        bundles.sink.record_bundle_reload(&PolicyBundleAudit {
            bundle_digest: [0u8; 32],
            outcome: BundleReloadOutcome::Applied,
            forbid_statements: 1,
            combined_overlay_bytes: 1,
            reason: None,
        });

        assert_eq!(bundles.failed_rows(), 1);
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn rebuild_counts_a_bundle_that_is_also_an_org_overlay_once()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("srxd-bundle-dup-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&dir)?;
        let audit = AuditStore::open(
            &dir.join("srx-audit.db"),
            srx_kernel::BreakerConfig::default(),
        )?;
        let bundles = RuntimeBundles::new(
            Stored::load(&dir)?,
            Arc::new(Mutex::new(audit)),
            Arc::new(AtomicU64::new(1)),
        );
        // Each overlay stays below the per-overlay limit. A second copy of `shared` would
        // put the total above MAX_COMBINED_OVERLAY_BYTES.
        let large = |tag: &str| {
            let padding = "x".repeat(srx_policy::MAX_COMBINED_OVERLAY_BYTES * 2 / 5);
            format!("// {tag}{padding}\nforbid (principal, action, resource);\n")
        };
        let shared = large("shared");
        let applied = [shared.clone(), large("other")];

        let rebuilt = bundles.rebuild(&applied, std::iter::once(&shared));

        assert!(rebuilt.is_ok(), "{:?}", rebuilt.err());
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn read_state_refuses_hardlinked_bundle_file() -> Result<(), Box<dyn std::error::Error>> {
        use std::os::unix::fs::PermissionsExt;

        let dir = std::env::temp_dir().join(format!("srxd-bundle-link-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(BUNDLE_FILE);
        let link = dir.join("other-link.json");
        let raw = serde_json::to_vec(&BundleFile {
            schema_ver: BUNDLE_SCHEMA_VER,
            bundles: Vec::new(),
        })?;
        std::fs::write(&path, raw)?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
        std::fs::hard_link(&path, &link)?;

        let err = read_state(&path).err().unwrap_or_default();
        assert!(err.contains("hardlinked"), "{err}");
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn read_state_refuses_too_many_bundles() -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::temp_dir().join(format!("srxd-bundle-cap-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(BUNDLE_FILE);
        let text = "forbid (principal, action, resource);";
        let sha = sha256_hex_lower(text.as_bytes());
        let bundles = (0..=MAX_STORED_BUNDLES)
            .map(|_| StoredBundle {
                sha256: sha.clone(),
                text: text.to_owned(),
            })
            .collect();
        let raw = serde_json::to_vec(&BundleFile {
            schema_ver: BUNDLE_SCHEMA_VER,
            bundles,
        })?;
        std::fs::write(&path, raw)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
        }

        let err = read_state(&path).err().unwrap_or_default();
        assert!(err.contains("exceed"), "{err}");
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }
}
