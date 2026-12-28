//! `TrustRank`-gated local AST rule storage and idle resource gating for `srx-dream` (`ADR-0040`).

use crate::budget::DreamError;
use serde::{Deserialize, Serialize};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::{LocalAstRuleRecord, LocalRuleState, TrustRank};
use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Maximum serialized byte size for one local AST rule file (`16 KiB`).
pub const MAX_LOCAL_RULE_BYTES: usize = 16 * 1024;
/// Maximum byte length for a rule's `ast_pattern`.
pub const MAX_AST_PATTERN_BYTES: usize = 2_048;
/// Maximum byte length for a rule identifier.
pub const MAX_RULE_ID_BYTES: usize = 96;
/// Minimum default `TrustRank` required to persist candidate local rules.
pub const DEFAULT_MIN_RULE_TRUST_RANK: TrustRank = TrustRank::VerifiedArtifact;
const MAX_SOURCE_ENVELOPE_IDS: usize = 64;
const MAX_RULE_DIR_ENTRIES: usize = 4_096;

static RULE_TMP_SEQ: AtomicU64 = AtomicU64::new(0);

struct TempFileGuard(Option<PathBuf>);

impl TempFileGuard {
    fn new(path: PathBuf) -> Self {
        Self(Some(path))
    }

    fn disarm(&mut self) {
        self.0 = None;
    }
}

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        if let Some(path) = self.0.take() {
            let _ = fs::remove_file(path);
        }
    }
}

#[cfg(unix)]
const fn unix_o_nofollow_flag() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0100
    }
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(target_arch = "aarch64", target_arch = "arm"))
    ))]
    {
        0o400000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_o_nonblock_flag() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly"
    ))]
    {
        0x0004
    }
    #[cfg(target_os = "linux")]
    {
        0x0800
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    )))]
    {
        0
    }
}

/// Resource lease snapshot checked before running idle background rule extraction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdleResourceGate {
    pub available_ram_mib: u64,
    pub required_headroom_mib: u64,
    pub active_foreground_sessions: u32,
    pub idle_secs: u64,
    pub min_idle_secs: u64,
}

impl Default for IdleResourceGate {
    fn default() -> Self {
        Self {
            available_ram_mib: 2_048,
            required_headroom_mib: 512,
            active_foreground_sessions: 0,
            idle_secs: 300,
            min_idle_secs: 60,
        }
    }
}

impl IdleResourceGate {
    /// Fails closed when foreground sessions are active, idle time is too low, or RAM headroom is insufficient.
    pub fn check_admitted(&self) -> Result<(), DreamError> {
        if self.active_foreground_sessions > 0 {
            return Err(DreamError::InvalidBudget(format!(
                "idle dispatch blocked: {} active foreground session(s)",
                self.active_foreground_sessions
            )));
        }
        if self.idle_secs < self.min_idle_secs {
            return Err(DreamError::InvalidBudget(format!(
                "idle dispatch blocked: idle_secs {} below min_idle_secs {}",
                self.idle_secs, self.min_idle_secs
            )));
        }
        if self.available_ram_mib < self.required_headroom_mib {
            return Err(DreamError::InvalidBudget(format!(
                "idle dispatch blocked: available_ram_mib {} below required_headroom_mib {}",
                self.available_ram_mib, self.required_headroom_mib
            )));
        }
        Ok(())
    }
}

fn validate_dir_path(path: &Path) -> Result<(), DreamError> {
    let raw = path.to_string_lossy();
    if path.as_os_str().is_empty()
        || raw.trim().is_empty()
        || raw != raw.trim()
        || path.components().any(|c| matches!(c, Component::ParentDir))
        || raw
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        return Err(DreamError::Ledger(
            "rules directory path is empty, traverses '..', or contains unsafe chars".to_owned(),
        ));
    }
    Ok(())
}

/// Resolves `$XDG_STATE_HOME/srx/rules` or `$HOME/.local/state/srx/rules`.
pub fn default_rules_dir() -> Result<PathBuf, DreamError> {
    if let Some(xdg) = std::env::var_os("XDG_STATE_HOME")
        && !xdg.is_empty()
    {
        let base = PathBuf::from(xdg);
        validate_dir_path(&base)?;
        if !base.is_absolute() {
            return Err(DreamError::Ledger(
                "XDG_STATE_HOME must be an absolute path".to_owned(),
            ));
        }
        return Ok(base.join("srx").join("rules"));
    }
    if let Some(home) = std::env::var_os("HOME")
        && !home.is_empty()
    {
        let base = PathBuf::from(home);
        validate_dir_path(&base)?;
        if !base.is_absolute() {
            return Err(DreamError::Ledger(
                "HOME must be an absolute path".to_owned(),
            ));
        }
        return Ok(base.join(".local").join("state").join("srx").join("rules"));
    }
    Err(DreamError::Ledger(
        "neither XDG_STATE_HOME nor HOME is set to a valid absolute path".to_owned(),
    ))
}

fn is_valid_rule_id(rule_id: &str) -> bool {
    let bytes = rule_id.as_bytes();
    if bytes.is_empty() || bytes.len() > MAX_RULE_ID_BYTES {
        return false;
    }
    bytes[0].is_ascii_alphanumeric()
        && bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

/// Validates a [`LocalAstRuleRecord`] against `TrustRank`, bounds, identifier, and secret rules.
pub fn validate_local_ast_rule(
    rule: &LocalAstRuleRecord,
    min_trust_rank: TrustRank,
) -> Result<(), DreamError> {
    if rule.trust_rank == TrustRank::UntrustedExternal {
        return Err(DreamError::PromptOrSecretLeakDetected(
            "untrusted external proposal cannot persist a local rule".to_owned(),
        ));
    }
    if rule.trust_rank < min_trust_rank {
        return Err(DreamError::PromptOrSecretLeakDetected(format!(
            "rule trust_rank {:?} below required {:?}",
            rule.trust_rank, min_trust_rank
        )));
    }
    if rule.state == LocalRuleState::Active && rule.trust_rank < TrustRank::VerifiedArtifact {
        return Err(DreamError::PromptOrSecretLeakDetected(format!(
            "active local rule requires at least VerifiedArtifact trust_rank; got {:?}",
            rule.trust_rank
        )));
    }
    if !is_valid_rule_id(&rule.rule_id) {
        return Err(DreamError::InvalidBudget(
            "rule_id must be 1..=96 ASCII alphanumeric/'-'/'_' chars starting with alphanumeric"
                .to_owned(),
        ));
    }
    if rule.ast_pattern.trim().is_empty()
        || rule.ast_pattern.len() > MAX_AST_PATTERN_BYTES
        || rule
            .ast_pattern
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        return Err(DreamError::PromptOrSecretLeakDetected(
            "ast_pattern failed bounds or control-char check".to_owned(),
        ));
    }
    let matcher = LinearSecretMatcher::new();
    let stripped: String = rule
        .ast_pattern
        .chars()
        .filter(|c| !crate::is_invisible_format(*c))
        .collect();
    if matches!(
        matcher.scan(rule.ast_pattern.as_bytes()),
        ScrubStatus::SecretFound { .. }
    ) || matches!(
        matcher.scan(stripped.as_bytes()),
        ScrubStatus::SecretFound { .. }
    ) {
        return Err(DreamError::PromptOrSecretLeakDetected(
            "secret detected in ast_pattern".to_owned(),
        ));
    }
    if rule.source_envelope_ids.is_empty()
        || rule.source_envelope_ids.len() > MAX_SOURCE_ENVELOPE_IDS
        || rule.source_envelope_ids.contains(&[0u8; 16])
    {
        return Err(DreamError::InvalidBudget(
            "source_envelope_ids must contain 1..=64 non-zero envelope IDs".to_owned(),
        ));
    }
    if rule.created_ns <= 0 || rule.updated_ns < rule.created_ns {
        return Err(DreamError::InvalidBudget(
            "rule timestamps must satisfy 0 < created_ns <= updated_ns".to_owned(),
        ));
    }
    Ok(())
}

fn ensure_real_rules_dir(rules_dir: &Path, create_missing: bool) -> Result<(), DreamError> {
    validate_dir_path(rules_dir)?;
    match fs::symlink_metadata(rules_dir) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                return Err(DreamError::Ledger(format!(
                    "rules dir must be a real non-symlink directory: {}",
                    rules_dir.display()
                )));
            }
            Ok(())
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound && create_missing => {
            fs::create_dir_all(rules_dir)
                .map_err(|e| DreamError::Ledger(format!("create rules dir failed: {e}")))?;
            let meta = fs::symlink_metadata(rules_dir)
                .map_err(|e| DreamError::Ledger(format!("stat created rules dir failed: {e}")))?;
            if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                return Err(DreamError::Ledger(
                    "created rules dir is not a real directory".to_owned(),
                ));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt as _;
                fs::set_permissions(rules_dir, fs::Permissions::from_mode(0o700))
                    .map_err(|e| DreamError::Ledger(format!("chmod rules dir failed: {e}")))?;
            }
            Ok(())
        }
        Err(err) => Err(DreamError::Ledger(format!(
            "stat rules dir failed for {}: {err}",
            rules_dir.display()
        ))),
    }
}

/// Validates and atomically persists a [`LocalAstRuleRecord`] to `<rules_dir>/<rule_id>.json` (`0o600`).
pub fn persist_local_ast_rule(
    rules_dir: &Path,
    rule: &LocalAstRuleRecord,
    min_trust_rank: TrustRank,
) -> Result<PathBuf, DreamError> {
    validate_local_ast_rule(rule, min_trust_rank)?;
    ensure_real_rules_dir(rules_dir, true)?;

    let encoded = serde_json::to_vec_pretty(rule)
        .map_err(|e| DreamError::Ledger(format!("serialize local rule failed: {e}")))?;
    if encoded.len() > MAX_LOCAL_RULE_BYTES {
        return Err(DreamError::Ledger(format!(
            "serialized local rule size {} exceeds {MAX_LOCAL_RULE_BYTES} bytes",
            encoded.len()
        )));
    }

    let filename = format!("{}.json", rule.rule_id);
    let dest = rules_dir.join(&filename);
    if let Ok(existing_meta) = fs::symlink_metadata(&dest)
        && (existing_meta.file_type().is_symlink() || !existing_meta.file_type().is_file())
    {
        return Err(DreamError::Ledger(format!(
            "rule target must not be a symlink or special file: {}",
            dest.display()
        )));
    }

    let seq = RULE_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_path = rules_dir.join(format!(
        ".{}.{}.{seq}.tmp",
        rule.rule_id,
        std::process::id()
    ));
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        opts.mode(0o600)
            .custom_flags(unix_o_nofollow_flag() | unix_o_nonblock_flag());
    }
    let mut file = opts
        .open(&tmp_path)
        .map_err(|e| DreamError::Ledger(format!("create temp rule file failed: {e}")))?;
    let mut guard = TempFileGuard::new(tmp_path.clone());
    let file_meta = file
        .metadata()
        .map_err(|e| DreamError::Ledger(format!("fstat temp rule file failed: {e}")))?;
    if !file_meta.file_type().is_file() {
        return Err(DreamError::Ledger(
            "temp rule target must be a regular file".to_owned(),
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        file.set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|e| DreamError::Ledger(format!("chmod temp rule file failed: {e}")))?;
    }
    file.write_all(&encoded)
        .map_err(|e| DreamError::Ledger(format!("write temp rule file failed: {e}")))?;
    file.sync_all()
        .map_err(|e| DreamError::Ledger(format!("sync temp rule file failed: {e}")))?;
    drop(file);
    fs::rename(&tmp_path, &dest)
        .map_err(|e| DreamError::Ledger(format!("rename rule file failed: {e}")))?;
    guard.disarm();
    Ok(dest)
}

/// Loads all valid `.json` [`LocalAstRuleRecord`] files from `rules_dir` sorted by `rule_id`.
pub fn load_local_ast_rules(rules_dir: &Path) -> Result<Vec<LocalAstRuleRecord>, DreamError> {
    ensure_real_rules_dir(rules_dir, false)?;
    let mut out = Vec::new();
    for (idx, entry_res) in fs::read_dir(rules_dir)
        .map_err(|e| DreamError::Ledger(format!("read rules dir failed: {e}")))?
        .enumerate()
    {
        if idx >= MAX_RULE_DIR_ENTRIES {
            return Err(DreamError::Ledger(format!(
                "rules dir entry count exceeds {MAX_RULE_DIR_ENTRIES}"
            )));
        }
        let entry =
            entry_res.map_err(|e| DreamError::Ledger(format!("iterate rules dir failed: {e}")))?;
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if !name_str.ends_with(".json") {
            continue;
        }
        let path = entry.path();
        let link_meta = fs::symlink_metadata(&path)
            .map_err(|e| DreamError::Ledger(format!("stat rule file failed: {e}")))?;
        if link_meta.file_type().is_symlink() || !link_meta.file_type().is_file() {
            return Err(DreamError::Ledger(format!(
                "rule entry must be a regular non-symlink file: {}",
                path.display()
            )));
        }
        let mut opts = OpenOptions::new();
        opts.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            opts.custom_flags(unix_o_nofollow_flag() | unix_o_nonblock_flag());
        }
        let file = opts
            .open(&path)
            .map_err(|e| DreamError::Ledger(format!("open rule file failed: {e}")))?;
        let mut buf = Vec::new();
        file.take((MAX_LOCAL_RULE_BYTES as u64).saturating_add(1))
            .read_to_end(&mut buf)
            .map_err(|e| DreamError::Ledger(format!("read rule file failed: {e}")))?;
        if buf.len() > MAX_LOCAL_RULE_BYTES {
            return Err(DreamError::Ledger(format!(
                "rule file exceeds {MAX_LOCAL_RULE_BYTES} bytes: {}",
                path.display()
            )));
        }
        let record: LocalAstRuleRecord = serde_json::from_slice(&buf)
            .map_err(|e| DreamError::Ledger(format!("parse rule file failed: {e}")))?;
        out.push(record);
    }
    out.sort_by(|a, b| a.rule_id.cmp(&b.rule_id));
    Ok(out)
}
