//! Solo multi-profile isolation, HKDF subkeys, three-lane memory read floor, and quotas (`design/bots.md` Phase 1).

use crate::{
    BotError, BotStateStore, read_regular_file_bounded, validate_ident,
    validate_no_symlink_ancestors,
};
use hmac::{Hmac, Mac};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_kernel::{AuditCategory, AuditOutboxEntry, OutboxSeq};
use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, BotProfilePolicyContext, CedarPolicyEngine, EgressTier,
    LinearSecretMatcher, PolicyContext, PolicyRequest, PolicyVerdict, SandboxTier, ScrubStatus,
    SecretMatcher, SessionId, SurfaceKind, verify_declassification_receipt,
};
use srx_proto::{ContentDigest, DeclassificationReceipt, TrustRank};
use srx_store::{AuditStore, resolve_profile_state_dir, validate_profile_slug};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use uuid::Uuid;
use zeroize::Zeroizing;

type HmacSha256 = Hmac<Sha256>;

/// Maximum active bot profiles permitted per host.
pub const MAX_ACTIVE_PROFILES_PER_HOST: usize = 16;
/// Maximum trigger buckets permitted per profile.
pub const MAX_TRIGGER_BUCKETS_PER_PROFILE: usize = 64;
/// Maximum trigger buckets permitted across one host.
pub const MAX_TRIGGER_BUCKETS_PER_HOST: usize = 512;
/// Maximum proxy sessions permitted per profile.
pub const MAX_PROXY_SESSIONS_PER_PROFILE: usize = 16;
/// Maximum proxy sessions permitted across one host.
pub const MAX_PROXY_SESSIONS_PER_HOST: usize = 128;
/// Default minimum trust rank returned to build bots reading profile memory.
pub const DEFAULT_MEMORY_READ_FLOOR: TrustRank = TrustRank::ToolOutput;
/// Maximum size permitted for one profile memory note (`64 KiB`).
pub const MAX_MEMORY_ENTRY_BYTES: usize = 64 * 1024;
/// Maximum file size permitted for explicit cross-profile transfer (`256 KiB`).
pub const MAX_PROFILE_TRANSFER_BYTES: usize = 256 * 1024;
const PROFILE_SUBKEY_HKDF_SALT: &[u8] = b"srx:profile-subkey:v1";

fn strip_invisible_and_controls(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for c in raw.chars() {
        if crate::is_invisible_format(c) {
            continue;
        }
        if c == '\r' {
            out.push(' ');
            continue;
        }
        if c.is_control() && c != '\n' && c != '\t' {
            continue;
        }
        out.push(c);
    }
    out
}

fn contains_secret_after_sanitization(bytes: &[u8]) -> bool {
    let matcher = LinearSecretMatcher::new();
    if !matches!(matcher.scan(bytes), ScrubStatus::Clean) {
        return true;
    }
    let lossy = String::from_utf8_lossy(bytes);
    let sanitized = strip_invisible_and_controls(&lossy);
    !matches!(matcher.scan(sanitized.as_bytes()), ScrubStatus::Clean)
}

/// Opened handle for one isolated `0700` bot profile directory and its `srx-bots.db`.
#[derive(Debug)]
pub struct ProfileSpaceHandle {
    pub slug: String,
    pub dir: PathBuf,
    pub cas_dir: PathBuf,
    pub db_path: PathBuf,
    pub store: BotStateStore,
}

/// Summary row returned by [`list_profile_spaces`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileSpaceSummary {
    pub slug: String,
    pub db_mode_0600: bool,
    pub dlq_count: usize,
    pub trigger_buckets: usize,
    pub ambiguous_intents: usize,
}

/// One memory note persisted in `bot_memory_entries`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileMemoryRecord {
    pub entry_id: String,
    pub text: String,
    pub trust_rank: TrustRank,
    pub source_id: Option<String>,
    pub updated_ns: i64,
}

/// Filtered read view over profile memory reporting excluded unverified notes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryLaneView {
    pub entries: Vec<ProfileMemoryRecord>,
    pub excluded_unverified_count: usize,
    pub min_trust_rank: TrustRank,
}

fn ensure_private_dir(path: &Path) -> Result<(), BotError> {
    validate_no_symlink_ancestors(path)?;
    fs::create_dir_all(path).map_err(|e| BotError::Io(format!("mkdir {}: {e}", path.display())))?;
    let meta = fs::symlink_metadata(path)
        .map_err(|e| BotError::Io(format!("stat {}: {e}", path.display())))?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(BotError::InvalidInput(format!(
            "profile directory '{}' must be a real non-symlink directory",
            path.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))
            .map_err(|e| BotError::Io(format!("chmod 0700 {}: {e}", path.display())))?;
    }
    Ok(())
}

fn is_file_mode_0600(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::symlink_metadata(path)
            .is_ok_and(|m| m.file_type().is_file() && (m.permissions().mode() & 0o777) == 0o600)
    }
    #[cfg(not(unix))]
    {
        fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_file())
    }
}

fn trust_rank_from_u8(val: i64) -> Result<TrustRank, BotError> {
    match val {
        0 => Ok(TrustRank::UntrustedExternal),
        1 => Ok(TrustRank::RepoUnverified),
        2 => Ok(TrustRank::ToolOutput),
        3 => Ok(TrustRank::VerifiedArtifact),
        4 => Ok(TrustRank::OperatorSigned),
        other => Err(BotError::Storage(format!("invalid trust_rank {other}"))),
    }
}

/// Validates and creates an isolated `0700` `ADR-0031` profile space and `0600` `srx-bots.db`.
pub fn create_profile_space(
    base_state_dir: &Path,
    slug: &str,
) -> Result<ProfileSpaceHandle, BotError> {
    let clean = validate_profile_slug(slug).map_err(|e| BotError::InvalidInput(e.to_string()))?;
    let existing = list_profile_spaces(base_state_dir)?;
    if !existing.iter().any(|p| p.slug == clean) && existing.len() >= MAX_ACTIVE_PROFILES_PER_HOST {
        return Err(BotError::RateLimited(format!(
            "active profile cap ({MAX_ACTIVE_PROFILES_PER_HOST}) reached"
        )));
    }
    let dir = resolve_profile_state_dir(base_state_dir, &clean)
        .map_err(|e| BotError::InvalidInput(e.to_string()))?;
    ensure_private_dir(&dir)?;
    let cas_dir = dir.join("cas");
    ensure_private_dir(&cas_dir)?;
    let db_path = dir.join("srx-bots.db");
    let store = BotStateStore::open(&db_path)?;
    Ok(ProfileSpaceHandle {
        slug: clean,
        dir,
        cas_dir,
        db_path,
        store,
    })
}

/// Opens an existing profile space without creating new directories past quota.
pub fn open_profile_space(
    base_state_dir: &Path,
    slug: &str,
) -> Result<ProfileSpaceHandle, BotError> {
    let clean = validate_profile_slug(slug).map_err(|e| BotError::InvalidInput(e.to_string()))?;
    let dir = resolve_profile_state_dir(base_state_dir, &clean)
        .map_err(|e| BotError::InvalidInput(e.to_string()))?;
    validate_no_symlink_ancestors(&dir)?;
    let dir_meta = fs::symlink_metadata(&dir).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            BotError::InvalidInput(format!("profile space '{clean}' does not exist"))
        } else {
            BotError::Io(format!("stat {}: {e}", dir.display()))
        }
    })?;
    if dir_meta.file_type().is_symlink() || !dir_meta.is_dir() {
        return Err(BotError::InvalidInput(format!(
            "profile directory '{}' must be a real non-symlink directory",
            dir.display()
        )));
    }
    let db_path = dir.join("srx-bots.db");
    let db_meta = fs::symlink_metadata(&db_path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            BotError::InvalidInput(format!("profile space '{clean}' does not exist"))
        } else {
            BotError::Io(format!("stat {}: {e}", db_path.display()))
        }
    })?;
    if db_meta.file_type().is_symlink() || !db_meta.is_file() {
        return Err(BotError::InvalidInput(format!(
            "profile database '{}' must be a regular non-symlink file",
            db_path.display()
        )));
    }
    let cas_dir = dir.join("cas");
    ensure_private_dir(&cas_dir)?;
    let store = BotStateStore::open(&db_path)?;
    Ok(ProfileSpaceHandle {
        slug: clean,
        dir,
        cas_dir,
        db_path,
        store,
    })
}

/// Lists valid `ADR-0031` profile spaces under `<base_state_dir>/profiles`.
pub fn list_profile_spaces(base_state_dir: &Path) -> Result<Vec<ProfileSpaceSummary>, BotError> {
    let profiles_root = base_state_dir.join("profiles");
    if !profiles_root.exists() {
        return Ok(Vec::new());
    }
    validate_no_symlink_ancestors(&profiles_root)?;
    let meta = fs::symlink_metadata(&profiles_root)
        .map_err(|e| BotError::Io(format!("stat {}: {e}", profiles_root.display())))?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(BotError::InvalidInput(
            "profiles root must be a real non-symlink directory".to_owned(),
        ));
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(&profiles_root)
        .map_err(|e| BotError::Io(format!("read_dir {}: {e}", profiles_root.display())))?
    {
        let entry = entry.map_err(|e| BotError::Io(format!("read_dir entry: {e}")))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(clean) = validate_profile_slug(&name) else {
            continue;
        };
        let path = entry.path();
        let Ok(emeta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if emeta.file_type().is_symlink() || !emeta.is_dir() {
            return Err(BotError::InvalidInput(format!(
                "refusing symlink or non-directory profile entry '{}'",
                path.display()
            )));
        }
        let db_path = path.join("srx-bots.db");
        match fs::symlink_metadata(&db_path) {
            Ok(m) if m.file_type().is_symlink() || !m.file_type().is_file() => {
                return Err(BotError::InvalidInput(format!(
                    "refusing symlink or non-regular profile database '{}'",
                    db_path.display()
                )));
            }
            Ok(_) => {
                let store = BotStateStore::open(&db_path)?;
                let ambiguous_intents = crate::routine::count_ambiguous_intents(&store)?;
                out.push(ProfileSpaceSummary {
                    slug: clean,
                    db_mode_0600: is_file_mode_0600(&db_path),
                    dlq_count: store.count_webhook_dlq()?,
                    trigger_buckets: store.count_trigger_buckets()?,
                    ambiguous_intents,
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                out.push(ProfileSpaceSummary {
                    slug: clean,
                    db_mode_0600: false,
                    dlq_count: 0,
                    trigger_buckets: 0,
                    ambiguous_intents: 0,
                });
            }
            Err(e) => {
                return Err(BotError::Io(format!("stat {}: {e}", db_path.display())));
            }
        }
    }
    out.sort_by(|a, b| a.slug.cmp(&b.slug));
    Ok(out)
}

/// Derives a personal per-profile `32 B` subkey using RFC 5869 `HKDF-SHA256` from `SRX-RK1-`.
pub fn derive_profile_subkey_hkdf(
    srx_rk1_seed: &[u8; 32],
    slug: &str,
) -> Result<Zeroizing<[u8; 32]>, BotError> {
    let clean = validate_profile_slug(slug).map_err(|e| BotError::InvalidInput(e.to_string()))?;
    if srx_rk1_seed == &[0u8; 32] {
        return Err(BotError::InvalidInput(
            "SRX-RK1- seed must not be all-zero".to_owned(),
        ));
    }
    // Extract: PRK = HMAC-SHA256(salt, IKM)
    let mut extract = HmacSha256::new_from_slice(PROFILE_SUBKEY_HKDF_SALT)
        .map_err(|_| BotError::InvalidInput("HKDF extract key error".to_owned()))?;
    extract.update(srx_rk1_seed);
    let prk_bytes = extract.finalize().into_bytes();
    let mut prk = Zeroizing::new([0u8; 32]);
    prk.copy_from_slice(&prk_bytes);

    // Expand (L = 32 -> single block T(1) = HMAC-SHA256(PRK, info || 0x01))
    let mut expand = HmacSha256::new_from_slice(&*prk)
        .map_err(|_| BotError::InvalidInput("HKDF expand key error".to_owned()))?;
    expand.update(clean.as_bytes());
    expand.update(&[1u8]);
    let okm = expand.finalize().into_bytes();
    let mut out = Zeroizing::new([0u8; 32]);
    out.copy_from_slice(&okm);
    Ok(out)
}

/// Inserts or updates a memory record inside `bot_memory_entries`.
pub fn insert_profile_memory(
    db: &BotStateStore,
    entry: &ProfileMemoryRecord,
) -> Result<(), BotError> {
    validate_ident("entry_id", &entry.entry_id, 128)?;
    if let Some(ref src) = entry.source_id {
        validate_ident("source_id", src, 128)?;
    }
    if entry.text.len() > MAX_MEMORY_ENTRY_BYTES {
        return Err(BotError::InvalidInput(format!(
            "memory entry text exceeds {MAX_MEMORY_ENTRY_BYTES} B limit"
        )));
    }
    let sanitized = strip_invisible_and_controls(entry.text.trim());
    let matcher = LinearSecretMatcher::new();
    let (clean_text, _) = matcher.redact(&sanitized);
    db.with_conn_mut(|conn| {
        conn.execute(
            "INSERT INTO bot_memory_entries (entry_id, text, trust_rank, source_id, updated_ns) \
             VALUES (?1, ?2, ?3, ?4, ?5) \
             ON CONFLICT(entry_id) DO UPDATE SET \
             text = excluded.text, \
             trust_rank = MIN(bot_memory_entries.trust_rank, excluded.trust_rank), \
             source_id = excluded.source_id, \
             updated_ns = MAX(bot_memory_entries.updated_ns, excluded.updated_ns)",
            params![
                entry.entry_id,
                clean_text,
                i64::from(entry.trust_rank as u8),
                entry.source_id,
                entry.updated_ns,
            ],
        )
        .map_err(|e| BotError::Storage(format!("insert profile memory: {e}")))?;
        Ok(())
    })
}

/// Reads profile memory filtered at `min_trust_rank` (default `ToolOutput = 2`) and counts excluded notes.
pub fn read_profile_memory_filtered(
    db: &BotStateStore,
    min_trust_rank: TrustRank,
) -> Result<MemoryLaneView, BotError> {
    db.with_conn_mut(|conn| {
        let mut stmt = conn
            .prepare(
                "SELECT entry_id, text, trust_rank, source_id, updated_ns \
                 FROM bot_memory_entries ORDER BY trust_rank DESC, updated_ns DESC, entry_id ASC",
            )
            .map_err(|e| BotError::Storage(format!("prepare memory list: {e}")))?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, i64>(4)?,
                ))
            })
            .map_err(|e| BotError::Storage(format!("query memory list: {e}")))?;
        let mut entries = Vec::new();
        let mut excluded_unverified_count = 0usize;
        for row in rows {
            let (entry_id, text, raw_rank, source_id, updated_ns) =
                row.map_err(|e| BotError::Storage(format!("read memory row: {e}")))?;
            let trust_rank = trust_rank_from_u8(raw_rank)?;
            if trust_rank < min_trust_rank {
                excluded_unverified_count += 1;
            } else {
                entries.push(ProfileMemoryRecord {
                    entry_id,
                    text,
                    trust_rank,
                    source_id,
                    updated_ns,
                });
            }
        }
        Ok(MemoryLaneView {
            entries,
            excluded_unverified_count,
            min_trust_rank,
        })
    })
}

/// Promotes one distilled profile memory note to `VerifiedArtifact` (`3`) after verifying
/// a human-signed [`DeclassificationReceipt`] scoped to `memory:promote:<entry_id>`.
pub fn promote_memory_entry(
    db: &BotStateStore,
    entry_id: &str,
    receipt: &DeclassificationReceipt,
    verifying_key: &[u8; 32],
    now_ns: i64,
) -> Result<ProfileMemoryRecord, BotError> {
    validate_ident("entry_id", entry_id, 128)?;
    let scope = format!("memory:promote:{entry_id}");
    db.with_conn_mut(|conn| {
        let existing: Option<(String, i64, Option<String>, i64)> = conn
            .query_row(
                "SELECT text, trust_rank, source_id, updated_ns \
                 FROM bot_memory_entries WHERE entry_id = ?1",
                params![entry_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()
            .map_err(|e| BotError::Storage(format!("fetch memory entry: {e}")))?;
        let Some((text, _old_rank, source_id, _old_ts)) = existing else {
            return Err(BotError::InvalidInput(format!(
                "memory entry '{entry_id}' not found"
            )));
        };
        if contains_secret_after_sanitization(text.as_bytes()) {
            return Err(BotError::PolicyDenied(
                "cannot promote secret-bearing memory entry".to_owned(),
            ));
        }
        let digest_bytes: [u8; 32] = Sha256::digest(text.as_bytes()).into();
        verify_declassification_receipt(
            receipt,
            verifying_key,
            &ContentDigest(digest_bytes),
            &scope,
            now_ns,
        )
        .map_err(|e| BotError::PolicyDenied(format!("promotion receipt invalid: {e}")))?;
        conn.execute(
            "UPDATE bot_memory_entries SET trust_rank = ?1, updated_ns = ?2 WHERE entry_id = ?3",
            params![
                i64::from(TrustRank::VerifiedArtifact as u8),
                now_ns,
                entry_id
            ],
        )
        .map_err(|e| BotError::Storage(format!("promote memory entry: {e}")))?;
        Ok(ProfileMemoryRecord {
            entry_id: entry_id.to_owned(),
            text,
            trust_rank: TrustRank::VerifiedArtifact,
            source_id,
            updated_ns: now_ns,
        })
    })
}

fn validate_transfer_rel_path(rel: &str) -> Result<(), BotError> {
    if rel.is_empty()
        || rel.len() > 256
        || rel.starts_with('/')
        || rel.starts_with('\\')
        || rel.contains('\\')
        || rel.contains(':')
        || rel
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
        || rel
            .split('/')
            .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err(BotError::InvalidInput(format!(
            "unsafe cross-profile transfer relative path '{rel}'"
        )));
    }
    Ok(())
}

/// Transfers one file between isolated profile spaces after Cedar `inv-17a`/`inv-17b`,
/// `LinearSecretMatcher`, and `DeclassificationReceipt` verification.
#[allow(clippy::too_many_arguments)]
pub fn transfer_profile_file(
    base_state_dir: &Path,
    from_slug: &str,
    to_slug: &str,
    rel_path: &str,
    policy: &CedarPolicyEngine,
    receipt: &DeclassificationReceipt,
    verifying_key: &[u8; 32],
    audit: Option<&AuditStore>,
    session_id: SessionId,
    now_ns: i64,
) -> Result<PathBuf, BotError> {
    let from =
        validate_profile_slug(from_slug).map_err(|e| BotError::InvalidInput(e.to_string()))?;
    let to = validate_profile_slug(to_slug).map_err(|e| BotError::InvalidInput(e.to_string()))?;
    if from == to {
        return Err(BotError::InvalidInput(
            "cross-profile transfer requires distinct source and target slugs".to_owned(),
        ));
    }
    validate_transfer_rel_path(rel_path)?;
    let from_dir = resolve_profile_state_dir(base_state_dir, &from)
        .map_err(|e| BotError::InvalidInput(e.to_string()))?;
    let to_dir = resolve_profile_state_dir(base_state_dir, &to)
        .map_err(|e| BotError::InvalidInput(e.to_string()))?;
    validate_no_symlink_ancestors(&from_dir)?;
    validate_no_symlink_ancestors(&to_dir)?;
    for dir in [&from_dir, &to_dir] {
        let meta = fs::symlink_metadata(dir)
            .map_err(|e| BotError::Io(format!("stat {}: {e}", dir.display())))?;
        if meta.file_type().is_symlink() || !meta.is_dir() {
            return Err(BotError::InvalidInput(format!(
                "profile directory '{}' must be a real non-symlink directory",
                dir.display()
            )));
        }
    }
    let src_path = from_dir.join(rel_path);
    let bytes = read_regular_file_bounded(&src_path, MAX_PROFILE_TRANSFER_BYTES)?;

    let scrubbed_clean = !contains_secret_after_sanitization(&bytes);
    let content_hash: [u8; 32] = Sha256::digest(&bytes).into();
    let scope = format!("profile-transfer:{from}->{to}:{rel_path}");

    verify_declassification_receipt(
        receipt,
        verifying_key,
        &ContentDigest(content_hash),
        &scope,
        now_ns,
    )
    .map_err(|e| BotError::PolicyDenied(format!("transfer receipt invalid: {e}")))?;

    let policy_req = PolicyRequest {
        principal_type: "Agent".to_owned(),
        principal_id: "srx-bots".to_owned(),
        action: "WriteFile".to_owned(),
        resource_type: "File".to_owned(),
        resource_id: rel_path.to_owned(),
        context: PolicyContext {
            session_id,
            autonomy_mode: AutonomyMode::SupervisedWave,
            sandbox_tier: SandboxTier::Tier2OsSandbox,
            egress_tier: EgressTier::AirgapLocal,
            agent_mode: AgentMode::Build,
            tainted_by_untrusted_read: false,
            action_consumes_tainted_input: false,
            source_trust_rank: TrustRank::ToolOutput,
            action_risk: ActionRisk::LocalStateWrite,
            target_is_pinned_llm_provider: false,
            has_verified_tier3_override: false,
            human_approved: true,
            hardware_biometric_verified: false,
            voice_confirmed: false,
            pinned_allowlist_match: false,
            room_shared: false,
            scrubbed_clean,
            surface_kind: SurfaceKind::Cli,
            peer_role: "owner".to_owned(),
            peer_verified: true,
            peer_revoked: false,
            target_url_scheme: None,
            target_url_host: None,
            target_url_path: None,
            expected_source_digest: None,
            declassification: None,
        },
    };
    let bot_ctx = BotProfilePolicyContext {
        active_profile_slug: Some(from.clone()),
        target_profile_slug: Some(to.clone()),
        has_transfer_receipt: true,
    };
    let decision = policy
        .evaluate_with_bot_profile_attrs(&policy_req, &bot_ctx, now_ns)
        .map_err(|e| BotError::PolicyDenied(e.to_string()))?;
    if decision.verdict != PolicyVerdict::Permit {
        return Err(BotError::PolicyDenied(decision.deny_reason.unwrap_or_else(
            || format!("Cedar verdict {:?}", decision.verdict),
        )));
    }

    let dest_root = to_dir.join("transfers");
    ensure_private_dir(&dest_root)?;
    let mut cur = dest_root.clone();
    let segments: Vec<&str> = rel_path.split('/').collect();
    for seg in &segments[..segments.len().saturating_sub(1)] {
        cur.push(seg);
        ensure_private_dir(&cur)?;
    }
    let dest_path = dest_root.join(rel_path);
    validate_no_symlink_ancestors(&dest_path)?;
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600).custom_flags(crate::UNIX_O_NOFOLLOW);
    }
    let mut file = opts
        .open(&dest_path)
        .map_err(|e| BotError::Io(format!("create {}: {e}", dest_path.display())))?;
    file.write_all(&bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| BotError::Io(format!("write {}: {e}", dest_path.display())))?;

    if let Some(audit_store) = audit {
        let payload = serde_json::json!({
            "op": "profile_transfer",
            "from": from,
            "to": to,
            "bytes": bytes.len(),
        });
        let ext = serde_json::json!({
            "srx_profile_v1": {
                "from": from,
                "to": to,
                "rel_path": rel_path,
                "sha256": crate::hex_encode(&content_hash),
            }
        });
        let entry = AuditOutboxEntry {
            outbox_seq: OutboxSeq(0),
            event_id: Uuid::now_v7(),
            category: AuditCategory::PolicyDecision,
            actor: "srx-bots".to_owned(),
            payload_jcs: payload.to_string(),
            created_ns: now_ns,
        };
        audit_store
            .append_event_with_ext(&entry, &ext.to_string())
            .map_err(|e| BotError::Storage(format!("audit profile transfer: {e}")))?;
    }
    Ok(dest_path)
}

/// Two-level quota ledger enforcing per-profile and host-wide caps.
#[derive(Debug, Default)]
pub struct ProfileQuotaLedger {
    trigger_buckets_by_profile: BTreeMap<String, usize>,
    proxy_sessions_by_profile: BTreeMap<String, usize>,
}

impl ProfileQuotaLedger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn try_acquire_trigger_bucket(&mut self, slug: &str) -> Result<(), BotError> {
        let clean =
            validate_profile_slug(slug).map_err(|e| BotError::InvalidInput(e.to_string()))?;
        let host_total: usize = self.trigger_buckets_by_profile.values().sum();
        if host_total >= MAX_TRIGGER_BUCKETS_PER_HOST {
            return Err(BotError::RateLimited(format!(
                "host trigger bucket cap ({MAX_TRIGGER_BUCKETS_PER_HOST}) reached"
            )));
        }
        let prof_count = self.trigger_buckets_by_profile.entry(clean).or_insert(0);
        if *prof_count >= MAX_TRIGGER_BUCKETS_PER_PROFILE {
            return Err(BotError::RateLimited(format!(
                "profile trigger bucket cap ({MAX_TRIGGER_BUCKETS_PER_PROFILE}) reached"
            )));
        }
        *prof_count += 1;
        Ok(())
    }

    pub fn try_acquire_proxy_session(&mut self, slug: &str) -> Result<(), BotError> {
        let clean =
            validate_profile_slug(slug).map_err(|e| BotError::InvalidInput(e.to_string()))?;
        let host_total: usize = self.proxy_sessions_by_profile.values().sum();
        if host_total >= MAX_PROXY_SESSIONS_PER_HOST {
            return Err(BotError::RateLimited(format!(
                "host proxy session cap ({MAX_PROXY_SESSIONS_PER_HOST}) reached"
            )));
        }
        let prof_count = self.proxy_sessions_by_profile.entry(clean).or_insert(0);
        if *prof_count >= MAX_PROXY_SESSIONS_PER_PROFILE {
            return Err(BotError::RateLimited(format!(
                "profile proxy session cap ({MAX_PROXY_SESSIONS_PER_PROFILE}) reached"
            )));
        }
        *prof_count += 1;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};
    use srx_kernel::BreakerConfig;
    use srx_policy::ActionRisk;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn sign_declass(
        seed: &[u8; 32],
        digest: [u8; 32],
        scope: &str,
        risk: ActionRisk,
        expires_ns: i64,
    ) -> DeclassificationReceipt {
        let mut receipt = DeclassificationReceipt {
            receipt_id: [0x12; 16],
            source_digest: ContentDigest(digest),
            destination_scope: scope.to_owned(),
            action_risk: risk,
            approved_by: "operator".to_owned(),
            expires_ns,
            signature: [0u8; 64],
        };
        let mut hasher = Sha256::new();
        hasher.update(b"srx.declass.v1");
        hasher.update(receipt.receipt_id);
        hasher.update(receipt.source_digest.0);
        hasher.update((receipt.destination_scope.len() as u64).to_le_bytes());
        hasher.update(receipt.destination_scope.as_bytes());
        hasher.update([receipt.action_risk as u8]);
        hasher.update((receipt.approved_by.len() as u64).to_le_bytes());
        hasher.update(receipt.approved_by.as_bytes());
        hasher.update(receipt.expires_ns.to_le_bytes());
        let msg: [u8; 32] = hasher.finalize().into();
        let sig = SigningKey::from_bytes(seed).sign(&msg);
        receipt.signature = sig.to_bytes();
        receipt
    }

    #[test]
    fn hkdf_subkeys_profile_isolation_memory_floor_and_transfer()
    -> Result<(), Box<dyn std::error::Error>> {
        let seed = [0x44u8; 32];
        let k_a = derive_profile_subkey_hkdf(&seed, "client-a")?;
        let k_b = derive_profile_subkey_hkdf(&seed, "personal")?;
        assert_ne!(&*k_a, &*k_b);
        assert!(derive_profile_subkey_hkdf(&[0u8; 32], "client-a").is_err());

        let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let base = std::env::temp_dir().join(format!("srx-prof-{}-{nanos}", std::process::id()));
        let pa = create_profile_space(&base, "client-a")?;
        let _pb = create_profile_space(&base, "personal")?;
        assert_eq!(list_profile_spaces(&base)?.len(), 2);

        insert_profile_memory(
            &pa.store,
            &ProfileMemoryRecord {
                entry_id: "m-ext".to_owned(),
                text: "untrusted summary".to_owned(),
                trust_rank: TrustRank::UntrustedExternal,
                source_id: Some("webhook".to_owned()),
                updated_ns: 100,
            },
        )?;
        insert_profile_memory(
            &pa.store,
            &ProfileMemoryRecord {
                entry_id: "m-tool".to_owned(),
                text: "local build fact".to_owned(),
                trust_rank: TrustRank::ToolOutput,
                source_id: None,
                updated_ns: 90,
            },
        )?;
        let view = read_profile_memory_filtered(&pa.store, DEFAULT_MEMORY_READ_FLOOR)?;
        assert_eq!(view.entries.len(), 1);
        assert_eq!(view.entries[0].entry_id, "m-tool");
        assert_eq!(view.excluded_unverified_count, 1);

        let sk = SigningKey::from_bytes(&[0x55; 32]);
        let vk = sk.verifying_key().to_bytes();
        let promo_digest: [u8; 32] = Sha256::digest(b"untrusted summary").into();
        let promo_rcpt = sign_declass(
            &[0x55; 32],
            promo_digest,
            "memory:promote:m-ext",
            ActionRisk::LocalStateWrite,
            500,
        );
        let promoted = promote_memory_entry(&pa.store, "m-ext", &promo_rcpt, &vk, 200)?;
        assert_eq!(promoted.trust_rank, TrustRank::VerifiedArtifact);

        // Cross-profile transfer: clean file with valid receipt succeeds and audits ext_jcs.
        let src_note = pa.dir.join("note.md");
        fs::write(&src_note, b"clean handoff note\n")?;
        let note_hash: [u8; 32] = Sha256::digest(b"clean handoff note\n").into();
        let xfer_rcpt = sign_declass(
            &[0x55; 32],
            note_hash,
            "profile-transfer:client-a->personal:note.md",
            ActionRisk::LocalStateWrite,
            500,
        );
        let policy = CedarPolicyEngine::new([0x55; 32])?;
        let audit = AuditStore::open_in_memory(BreakerConfig::default())?;
        let dst_path = transfer_profile_file(
            &base,
            "client-a",
            "personal",
            "note.md",
            &policy,
            &xfer_rcpt,
            &vk,
            Some(&audit),
            SessionId([0x77; 16]),
            200,
        )?;
        assert!(dst_path.is_file());
        let events = audit.recent_events(5, None)?;
        assert_eq!(events.len(), 1);
        assert!(events[0].payload_jcs.contains("profile_transfer"));

        // Secret-bearing file rejected by inv-17b-profile-transfer-scrub.
        let dirty = pa.dir.join("dirty.md");
        let dirty_bytes = b"token=ghp_1234567890abcdefghijklmnop";
        fs::write(&dirty, dirty_bytes)?;
        let dirty_hash: [u8; 32] = Sha256::digest(dirty_bytes).into();
        let dirty_rcpt = sign_declass(
            &[0x55; 32],
            dirty_hash,
            "profile-transfer:client-a->personal:dirty.md",
            ActionRisk::LocalStateWrite,
            500,
        );
        assert!(matches!(
            transfer_profile_file(
                &base,
                "client-a",
                "personal",
                "dirty.md",
                &policy,
                &dirty_rcpt,
                &vk,
                None,
                SessionId([0x77; 16]),
                200,
            ),
            Err(BotError::PolicyDenied(_))
        ));

        let mut ledger = ProfileQuotaLedger::new();
        for _ in 0..MAX_PROXY_SESSIONS_PER_PROFILE {
            ledger.try_acquire_proxy_session("client-a")?;
        }
        assert!(matches!(
            ledger.try_acquire_proxy_session("client-a"),
            Err(BotError::RateLimited(_))
        ));

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }

    #[test]
    fn profile_space_hardening_blocks_symlinks_bidi_secrets_and_oversize_memory()
    -> Result<(), Box<dyn std::error::Error>> {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let base =
            std::env::temp_dir().join(format!("srx-prof-harden-{}-{nanos}", std::process::id()));
        let pa = create_profile_space(&base, "client-a")?;
        let _pb = create_profile_space(&base, "personal")?;

        // Oversized memory entry rejected; BiDi-split secret redacted on insert.
        assert!(
            insert_profile_memory(
                &pa.store,
                &ProfileMemoryRecord {
                    entry_id: "m-big".to_owned(),
                    text: "a".repeat(MAX_MEMORY_ENTRY_BYTES + 1),
                    trust_rank: TrustRank::ToolOutput,
                    source_id: None,
                    updated_ns: 1,
                },
            )
            .is_err()
        );
        let bidi_secret = format!("{}ghp_\u{200B}1234567890abcdefghijklmnop", "tok=");
        insert_profile_memory(
            &pa.store,
            &ProfileMemoryRecord {
                entry_id: "m-bidi".to_owned(),
                text: bidi_secret,
                trust_rank: TrustRank::ToolOutput,
                source_id: None,
                updated_ns: 2,
            },
        )?;
        let mem = read_profile_memory_filtered(&pa.store, DEFAULT_MEMORY_READ_FLOOR)?;
        assert_eq!(mem.entries.len(), 1);
        assert!(!mem.entries[0].text.contains("1234567890abcdefghijklmnop"));

        // BiDi-split secret in cross-profile transfer rejected by inv-17b-profile-transfer-scrub.
        let sk = SigningKey::from_bytes(&[0x55; 32]);
        let vk = sk.verifying_key().to_bytes();
        let policy = CedarPolicyEngine::new([0x55; 32])?;
        let dirty_bidi = format!("{}ghp_\u{200B}1234567890abcdefghijklmnop", "token=");
        fs::write(pa.dir.join("bidi.md"), dirty_bidi.as_bytes())?;
        let bidi_hash: [u8; 32] = Sha256::digest(dirty_bidi.as_bytes()).into();
        let bidi_rcpt = sign_declass(
            &[0x55; 32],
            bidi_hash,
            "profile-transfer:client-a->personal:bidi.md",
            ActionRisk::LocalStateWrite,
            500,
        );
        assert!(matches!(
            transfer_profile_file(
                &base,
                "client-a",
                "personal",
                "bidi.md",
                &policy,
                &bidi_rcpt,
                &vk,
                None,
                SessionId([0x77; 16]),
                200,
            ),
            Err(BotError::PolicyDenied(_))
        ));

        // Nested transfer creates 0700 intermediate directories on Unix.
        fs::create_dir_all(pa.dir.join("sub/dir"))?;
        let nested_bytes = b"nested clean handoff\n";
        fs::write(pa.dir.join("sub/dir/note.md"), nested_bytes)?;
        let nested_hash: [u8; 32] = Sha256::digest(nested_bytes).into();
        let nested_rcpt = sign_declass(
            &[0x55; 32],
            nested_hash,
            "profile-transfer:client-a->personal:sub/dir/note.md",
            ActionRisk::LocalStateWrite,
            500,
        );
        let dst = transfer_profile_file(
            &base,
            "client-a",
            "personal",
            "sub/dir/note.md",
            &policy,
            &nested_rcpt,
            &vk,
            None,
            SessionId([0x77; 16]),
            200,
        )?;
        assert!(dst.is_file());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let parent = dst.parent().ok_or("missing parent")?;
            assert_eq!(
                fs::symlink_metadata(parent)?.permissions().mode() & 0o777,
                0o700
            );

            // Symlinked profile directory and symlinked DB rejected.
            let target_dir = base.join("outside-dir");
            fs::create_dir_all(&target_dir)?;
            let sym_prof = base.join("profiles/sym-prof");
            std::os::unix::fs::symlink(&target_dir, &sym_prof)?;
            assert!(open_profile_space(&base, "sym-prof").is_err());
            assert!(list_profile_spaces(&base).is_err());
            fs::remove_file(&sym_prof)?;

            let sym_db_dir = base.join("profiles/sym-db");
            fs::create_dir_all(&sym_db_dir)?;
            let decoy_db = base.join("decoy.db");
            fs::write(&decoy_db, b"not-a-db")?;
            std::os::unix::fs::symlink(&decoy_db, sym_db_dir.join("srx-bots.db"))?;
            assert!(open_profile_space(&base, "sym-db").is_err());
            assert!(list_profile_spaces(&base).is_err());
        }

        let _ = fs::remove_dir_all(&base);
        Ok(())
    }
}
