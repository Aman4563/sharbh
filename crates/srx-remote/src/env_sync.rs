//! Fail-closed SSH environment allowlist, snapshot hashing, diffing, safe POSIX rendering,
//! and transactional apply/rollback for managed remote `srxd` targets.

use crate::{RemoteError, is_bidi_or_invisible, sha256_bytes, validate_cli_identifier};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

/// Filename used to persist fail-closed SSH environment sync snapshots inside `--state-dir`.
pub const ENV_SYNC_STATE_FILE: &str = "ssh-env-sync.json";
/// Maximum byte length permitted for a persisted [`ENV_SYNC_STATE_FILE`] state file (`512 KiB`).
pub const MAX_ENV_SYNC_STATE_BYTES: usize = 512 * 1024;
const ENV_SYNC_STATE_SCHEMA_VERSION: u32 = 1;
static NEXT_TEMP_SEQ: AtomicU64 = AtomicU64::new(1);

/// Maximum environment variables permitted in one synchronized SSH snapshot.
pub const MAX_SYNC_ENV_VARS: usize = 64;
/// Maximum byte length permitted for one synchronized SSH environment variable key.
pub const MAX_SYNC_ENV_KEY_BYTES: usize = 128;
/// Maximum byte length permitted for one synchronized SSH environment variable value.
pub const MAX_SYNC_ENV_VALUE_BYTES: usize = 4_096;
/// Maximum combined byte length permitted across all keys and values in one snapshot.
pub const MAX_SYNC_ENV_TOTAL_BYTES: usize = 64 * 1024;
/// Maximum number of target hosts retained by one [`TransactionalSshEnvSyncer`].
pub const MAX_SYNC_TARGETS: usize = 256;

const ENV_SNAPSHOT_DOMAIN: &[u8] = b"SRX-SSH-ENV-SNAPSHOT-V1\0";

fn ct_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn validate_diff_disjoint(diff: &SshEnvDiff) -> Result<(), RemoteError> {
    let mut seen = BTreeSet::new();
    for k in &diff.removed {
        if !seen.insert(k.as_str()) {
            return Err(RemoteError::InvalidInput(format!(
                "duplicate key '{k}' in SSH env diff removed list"
            )));
        }
    }
    for k in diff.added.keys() {
        if !seen.insert(k.as_str()) {
            return Err(RemoteError::InvalidInput(format!(
                "overlapping key '{k}' in SSH env diff"
            )));
        }
    }
    for k in diff.updated.keys() {
        if !seen.insert(k.as_str()) {
            return Err(RemoteError::InvalidInput(format!(
                "overlapping key '{k}' in SSH env diff"
            )));
        }
    }
    Ok(())
}

const FORBIDDEN_EXACT_KEYS: &[&str] = &[
    "BASH_ENV",
    "ENV",
    "IFS",
    "PROMPT_COMMAND",
    "PS4",
    "CDPATH",
    "GLOBIGNORE",
    "SHELLOPTS",
    "BASHOPTS",
    "SSH_ASKPASS",
    "SSH_AUTH_SOCK",
    "GIT_SSH",
    "GIT_SSH_COMMAND",
    "GIT_ASKPASS",
    "GIT_EXEC_PATH",
    "NODE_OPTIONS",
    "PYTHONSTARTUP",
    "PYTHONPATH",
    "PERL5OPT",
    "RUBYOPT",
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "CARGO_BUILD_RUSTC_WRAPPER",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
    "PATH",
    "HOME",
    "SHELL",
    "USER",
    "LOGNAME",
    "TMPDIR",
    "ZDOTDIR",
    "FPATH",
    "JAVA_TOOL_OPTIONS",
    "_JAVA_OPTIONS",
    "GCONV_PATH",
    "HOSTALIASES",
    "LOCPATH",
    "NLSPATH",
    "RES_OPTIONS",
    "LOCALDOMAIN",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "CURL_CA_BUNDLE",
    "REQUESTS_CA_BUNDLE",
    "NODE_EXTRA_CA_CERTS",
    "CARGO_HOME",
    "RUSTUP_HOME",
    "GIT_CONFIG_GLOBAL",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
    "GIT_TEMPLATE_DIR",
    "GIT_PAGER",
    "EDITOR",
    "VISUAL",
    "PAGER",
];

const FORBIDDEN_PREFIXES: &[&str] = &[
    "LD_",
    "DYLD_",
    "AWS_",
    "ANTHROPIC_",
    "OPENAI_",
    "GEMINI_",
    "CARGO_REGISTRIES_",
    "GITHUB_",
    "GH_",
    "AZURE_",
    "GCP_",
    "HF_",
];

const FORBIDDEN_SUBSTRINGS: &[&str] = &[
    "TOKEN",
    "SECRET",
    "PASSWORD",
    "PASSWD",
    "PRIVATE_KEY",
    "API_KEY",
    "APIKEY",
    "CREDENTIAL",
    "COOKIE",
    "SESSION_ID",
];

/// Returns `true` when `key` may hijack linkers/shells/toolchains or carry credentials.
#[must_use]
pub fn is_forbidden_ssh_env_key(key: &str) -> bool {
    let upper = key.to_ascii_uppercase();
    if FORBIDDEN_EXACT_KEYS.contains(&upper.as_str()) {
        return true;
    }
    if FORBIDDEN_PREFIXES.iter().any(|p| upper.starts_with(p)) {
        return true;
    }
    if FORBIDDEN_SUBSTRINGS.iter().any(|s| upper.contains(s)) {
        return true;
    }
    upper.starts_with("CARGO_TARGET_") && (upper.ends_with("_RUNNER") || upper.ends_with("_LINKER"))
}

/// Validates that `key` is a safe POSIX environment identifier and not forbidden.
pub fn validate_ssh_env_key(key: &str) -> Result<(), RemoteError> {
    if key.is_empty() || key.len() > MAX_SYNC_ENV_KEY_BYTES {
        return Err(RemoteError::InvalidInput(format!(
            "env key length must be 1..={MAX_SYNC_ENV_KEY_BYTES} bytes"
        )));
    }
    let mut bytes = key.bytes();
    let Some(first) = bytes.next() else {
        return Err(RemoteError::InvalidInput("env key is empty".to_owned()));
    };
    if !(first.is_ascii_alphabetic() || first == b'_') {
        return Err(RemoteError::InvalidInput(format!(
            "env key '{key}' must start with [A-Za-z_]"
        )));
    }
    if !bytes.all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return Err(RemoteError::InvalidInput(format!(
            "env key '{key}' must contain only [A-Za-z0-9_]"
        )));
    }
    if is_forbidden_ssh_env_key(key) {
        return Err(RemoteError::InvalidInput(format!(
            "env key '{key}' is forbidden for SSH environment sync"
        )));
    }
    Ok(())
}

/// Validates that `value` is bounded and contains no NUL, control, or invisible BiDi characters.
pub fn validate_ssh_env_value(key: &str, value: &str) -> Result<(), RemoteError> {
    if value.len() > MAX_SYNC_ENV_VALUE_BYTES {
        return Err(RemoteError::InvalidInput(format!(
            "env value for '{key}' exceeds {MAX_SYNC_ENV_VALUE_BYTES} bytes"
        )));
    }
    if value
        .chars()
        .any(|c| c == '\0' || c.is_control() || is_bidi_or_invisible(c))
    {
        return Err(RemoteError::InvalidInput(format!(
            "env value for '{key}' contains forbidden control or invisible characters"
        )));
    }
    Ok(())
}

fn compute_snapshot_digest(entries: &BTreeMap<String, String>) -> [u8; 32] {
    let mut buf = Vec::with_capacity(ENV_SNAPSHOT_DOMAIN.len() + entries.len() * 32);
    buf.extend_from_slice(ENV_SNAPSHOT_DOMAIN);
    buf.extend_from_slice(&(entries.len() as u64).to_le_bytes());
    for (k, v) in entries {
        buf.extend_from_slice(&(k.len() as u64).to_le_bytes());
        buf.extend_from_slice(k.as_bytes());
        buf.extend_from_slice(&(v.len() as u64).to_le_bytes());
        buf.extend_from_slice(v.as_bytes());
    }
    sha256_bytes(&buf)
}

fn escape_posix_single_quoted(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('\'');
    for ch in value.chars() {
        if ch == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(ch);
        }
    }
    out.push('\'');
    out
}

/// Fail-closed allowlist policy governing SSH environment synchronization.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SshEnvSyncPolicy {
    pub allowed_keys: BTreeSet<String>,
    pub allow_remove: bool,
}

impl Default for SshEnvSyncPolicy {
    fn default() -> Self {
        Self::new_fail_closed()
    }
}

impl SshEnvSyncPolicy {
    /// Constructs a fail-closed policy with an empty allowlist and removals disabled.
    #[must_use]
    pub fn new_fail_closed() -> Self {
        Self {
            allowed_keys: BTreeSet::new(),
            allow_remove: false,
        }
    }

    /// Constructs a policy after validating every allowlisted key against forbidden rules.
    pub fn with_allowed_keys<I, S>(keys: I, allow_remove: bool) -> Result<Self, RemoteError>
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut allowed_keys = BTreeSet::new();
        for raw in keys {
            let key = raw.into();
            validate_ssh_env_key(&key)?;
            allowed_keys.insert(key);
        }
        if allowed_keys.len() > MAX_SYNC_ENV_VARS {
            return Err(RemoteError::InvalidInput(format!(
                "allowlist exceeds {MAX_SYNC_ENV_VARS} keys"
            )));
        }
        Ok(Self {
            allowed_keys,
            allow_remove,
        })
    }

    /// Validates that a policy (including deserialized ones) respects size and key allowlists.
    pub fn validate(&self) -> Result<(), RemoteError> {
        if self.allowed_keys.len() > MAX_SYNC_ENV_VARS {
            return Err(RemoteError::InvalidInput(format!(
                "allowlist exceeds {MAX_SYNC_ENV_VARS} keys"
            )));
        }
        for key in &self.allowed_keys {
            validate_ssh_env_key(key)?;
        }
        Ok(())
    }

    fn require_allowed(&self, key: &str) -> Result<(), RemoteError> {
        validate_ssh_env_key(key)?;
        if !self.allowed_keys.contains(key) {
            return Err(RemoteError::InvalidInput(format!(
                "env key '{key}' is not on the SSH env sync allowlist"
            )));
        }
        Ok(())
    }
}

/// Verified, canonical SSH environment snapshot bound to a domain-separated SHA-256 digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SshEnvSnapshot {
    pub entries: BTreeMap<String, String>,
    pub digest_sha256: [u8; 32],
}

impl SshEnvSnapshot {
    /// Returns the empty canonical baseline snapshot.
    #[must_use]
    pub fn empty() -> Self {
        let entries = BTreeMap::new();
        let digest_sha256 = compute_snapshot_digest(&entries);
        Self {
            entries,
            digest_sha256,
        }
    }

    /// Verifies that `digest_sha256` matches the canonical digest of `entries` in constant time.
    pub fn verify_digest(&self) -> Result<(), RemoteError> {
        let expected = compute_snapshot_digest(&self.entries);
        if !ct_eq_32(&self.digest_sha256, &expected) {
            return Err(RemoteError::DigestMismatch(
                "SSH env snapshot digest mismatch".to_owned(),
            ));
        }
        Ok(())
    }

    /// Validates `entries` against `policy` and bounds, returning a hashed snapshot.
    pub fn from_entries(
        entries: BTreeMap<String, String>,
        policy: &SshEnvSyncPolicy,
    ) -> Result<Self, RemoteError> {
        policy.validate()?;
        if entries.len() > MAX_SYNC_ENV_VARS {
            return Err(RemoteError::InvalidInput(format!(
                "env snapshot exceeds {MAX_SYNC_ENV_VARS} variables"
            )));
        }
        let mut total_bytes = 0usize;
        for (k, v) in &entries {
            policy.require_allowed(k)?;
            validate_ssh_env_value(k, v)?;
            total_bytes = total_bytes.saturating_add(k.len()).saturating_add(v.len());
            if total_bytes > MAX_SYNC_ENV_TOTAL_BYTES {
                return Err(RemoteError::InvalidInput(format!(
                    "env snapshot exceeds {MAX_SYNC_ENV_TOTAL_BYTES} total bytes"
                )));
            }
        }
        let digest_sha256 = compute_snapshot_digest(&entries);
        Ok(Self {
            entries,
            digest_sha256,
        })
    }
}

/// Deterministic difference between two [`SshEnvSnapshot`] states.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SshEnvDiff {
    pub added: BTreeMap<String, String>,
    pub updated: BTreeMap<String, String>,
    pub removed: Vec<String>,
    pub unchanged: usize,
}

/// Computes the deterministic diff from `current` to `desired`.
#[must_use]
pub fn diff_env_snapshots(
    current: &SshEnvSnapshot,
    desired: &SshEnvSnapshot,
    allow_remove: bool,
) -> SshEnvDiff {
    let mut added = BTreeMap::new();
    let mut updated = BTreeMap::new();
    let mut removed = Vec::new();
    let mut unchanged = 0usize;

    for (k, v) in &desired.entries {
        match current.entries.get(k) {
            None => {
                added.insert(k.clone(), v.clone());
            }
            Some(old) if old != v => {
                updated.insert(k.clone(), v.clone());
            }
            Some(_) => {
                unchanged = unchanged.saturating_add(1);
            }
        }
    }
    if allow_remove {
        for k in current.entries.keys() {
            if !desired.entries.contains_key(k) {
                removed.push(k.clone());
            }
        }
    }
    SshEnvDiff {
        added,
        updated,
        removed,
        unchanged,
    }
}

/// Optimistically locked SSH environment synchronization plan for one target host.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SshEnvSyncPlan {
    pub target_id: String,
    pub base_digest: [u8; 32],
    pub target_digest: [u8; 32],
    pub diff: SshEnvDiff,
    pub epoch_ns: i64,
}

impl SshEnvSyncPlan {
    /// Builds a validated sync plan from `current` to `desired` under `policy`.
    pub fn build(
        target_id: impl Into<String>,
        current: &SshEnvSnapshot,
        desired: &SshEnvSnapshot,
        policy: &SshEnvSyncPolicy,
        epoch_ns: i64,
    ) -> Result<Self, RemoteError> {
        let target_id = target_id.into();
        validate_cli_identifier("target_id", &target_id, 128)?;
        if epoch_ns <= 0 {
            return Err(RemoteError::InvalidInput(
                "epoch_ns must be positive".to_owned(),
            ));
        }
        policy.validate()?;
        current.verify_digest()?;
        desired.verify_digest()?;
        let diff = diff_env_snapshots(current, desired, policy.allow_remove);
        validate_diff_disjoint(&diff)?;
        for (k, v) in diff.added.iter().chain(diff.updated.iter()) {
            policy.require_allowed(k)?;
            validate_ssh_env_value(k, v)?;
        }
        let mut next = current.entries.clone();
        for k in &diff.removed {
            next.remove(k);
        }
        for (k, v) in diff.added.iter().chain(diff.updated.iter()) {
            next.insert(k.clone(), v.clone());
        }
        let next_snap = SshEnvSnapshot::from_entries(next, policy)?;
        Ok(Self {
            target_id,
            base_digest: current.digest_sha256,
            target_digest: next_snap.digest_sha256,
            diff,
            epoch_ns,
        })
    }

    /// Renders deterministic POSIX `export`/`unset` commands using strict single-quote escaping.
    pub fn render_posix_exports(&self) -> Result<String, RemoteError> {
        validate_cli_identifier("target_id", &self.target_id, 128)?;
        validate_diff_disjoint(&self.diff)?;
        let mut lines = Vec::new();
        for k in &self.diff.removed {
            validate_ssh_env_key(k)?;
            lines.push(format!("unset {k}"));
        }
        let mut merged = BTreeMap::new();
        for (k, v) in self.diff.added.iter().chain(self.diff.updated.iter()) {
            validate_ssh_env_key(k)?;
            validate_ssh_env_value(k, v)?;
            merged.insert(k.as_str(), v.as_str());
        }
        for (k, v) in merged {
            lines.push(format!("export {k}={}", escape_posix_single_quoted(v)));
        }
        Ok(lines.join("\n"))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PersistedTargetEnv {
    snapshot: SshEnvSnapshot,
    epoch_ns: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PersistedEnvSyncState {
    schema_version: u32,
    targets: BTreeMap<String, PersistedTargetEnv>,
}

fn validate_state_dir(state_dir: &Path) -> Result<(), RemoteError> {
    if state_dir.as_os_str().is_empty() {
        return Err(RemoteError::InvalidInput(
            "state_dir must not be empty".to_owned(),
        ));
    }
    if state_dir
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(RemoteError::InvalidInput(
            "state_dir must not contain '..' parent traversal".to_owned(),
        ));
    }
    if let Some(s) = state_dir.to_str()
        && s.chars().any(|c| c.is_control() || is_bidi_or_invisible(c))
    {
        return Err(RemoteError::InvalidInput(
            "state_dir contains forbidden control or invisible characters".to_owned(),
        ));
    }
    match fs::symlink_metadata(state_dir) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_dir() => {
            Err(RemoteError::InvalidInput(
                "state_dir must be a regular non-symlink directory".to_owned(),
            ))
        }
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(RemoteError::Storage(format!(
            "cannot stat state_dir '{}': {e}",
            state_dir.display()
        ))),
    }
}

fn validate_persisted_state(
    persisted: PersistedEnvSyncState,
) -> Result<BTreeMap<String, (SshEnvSnapshot, i64)>, RemoteError> {
    if persisted.schema_version != ENV_SYNC_STATE_SCHEMA_VERSION {
        return Err(RemoteError::InvalidInput(format!(
            "unsupported env sync state schema_version: {}",
            persisted.schema_version
        )));
    }
    if persisted.targets.len() > MAX_SYNC_TARGETS {
        return Err(RemoteError::InvalidInput(format!(
            "env sync state exceeds {MAX_SYNC_TARGETS} targets"
        )));
    }
    let mut targets = BTreeMap::new();
    for (target_id, rec) in persisted.targets {
        validate_cli_identifier("target_id", &target_id, 128)?;
        if rec.epoch_ns <= 0 {
            return Err(RemoteError::InvalidInput(format!(
                "invalid non-positive epoch_ns for target '{target_id}'"
            )));
        }
        rec.snapshot.verify_digest()?;
        if rec.snapshot.entries.len() > MAX_SYNC_ENV_VARS {
            return Err(RemoteError::InvalidInput(format!(
                "target '{target_id}' exceeds {MAX_SYNC_ENV_VARS} variables"
            )));
        }
        let mut total_bytes = 0usize;
        for (k, v) in &rec.snapshot.entries {
            validate_ssh_env_key(k)?;
            validate_ssh_env_value(k, v)?;
            total_bytes = total_bytes.saturating_add(k.len()).saturating_add(v.len());
            if total_bytes > MAX_SYNC_ENV_TOTAL_BYTES {
                return Err(RemoteError::InvalidInput(format!(
                    "target '{target_id}' exceeds {MAX_SYNC_ENV_TOTAL_BYTES} total bytes"
                )));
            }
        }
        targets.insert(target_id, (rec.snapshot, rec.epoch_ns));
    }
    Ok(targets)
}

#[derive(Default)]
struct SyncerState {
    targets: BTreeMap<String, (SshEnvSnapshot, i64)>,
    probe_should_fail: bool,
}

/// In-memory or file-backed transactional SSH environment syncer with epoch monotonicity,
/// optimistic base-digest checks, and atomic rollback on health-probe failure.
pub struct TransactionalSshEnvSyncer {
    state: Mutex<SyncerState>,
}

impl Default for TransactionalSshEnvSyncer {
    fn default() -> Self {
        Self::new()
    }
}

impl TransactionalSshEnvSyncer {
    /// Creates an empty transactional syncer.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: Mutex::new(SyncerState::default()),
        }
    }

    /// Loads and strictly validates persisted SSH env snapshots from `state_dir`.
    pub fn load_state_dir(state_dir: &Path) -> Result<Self, RemoteError> {
        validate_state_dir(state_dir)?;
        let state_path = state_dir.join(ENV_SYNC_STATE_FILE);
        match fs::symlink_metadata(&state_path) {
            Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_file() => {
                return Err(RemoteError::InvalidInput(
                    "env sync state file must be a regular non-symlink file".to_owned(),
                ));
            }
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::new()),
            Err(e) => {
                return Err(RemoteError::Storage(format!(
                    "cannot stat env sync state '{}': {e}",
                    state_path.display()
                )));
            }
        }
        let file = fs::File::open(&state_path).map_err(|e| {
            RemoteError::Storage(format!(
                "cannot open env sync state '{}': {e}",
                state_path.display()
            ))
        })?;
        let meta = file.metadata().map_err(|e| {
            RemoteError::Storage(format!(
                "cannot inspect env sync state '{}': {e}",
                state_path.display()
            ))
        })?;
        if !meta.is_file() {
            return Err(RemoteError::InvalidInput(
                "env sync state file must be a regular file".to_owned(),
            ));
        }
        let limit = (MAX_ENV_SYNC_STATE_BYTES as u64).saturating_add(1);
        let mut buf = Vec::new();
        file.take(limit).read_to_end(&mut buf).map_err(|e| {
            RemoteError::Storage(format!(
                "cannot read env sync state '{}': {e}",
                state_path.display()
            ))
        })?;
        if buf.len() > MAX_ENV_SYNC_STATE_BYTES {
            return Err(RemoteError::InvalidInput(format!(
                "env sync state exceeds {MAX_ENV_SYNC_STATE_BYTES} bytes"
            )));
        }
        let persisted: PersistedEnvSyncState = serde_json::from_slice(&buf).map_err(|e| {
            RemoteError::InvalidInput(format!("invalid env sync state JSON: {e}"))
        })?;
        let targets = validate_persisted_state(persisted)?;
        Ok(Self {
            state: Mutex::new(SyncerState {
                targets,
                probe_should_fail: false,
            }),
        })
    }

    /// Atomically persists validated SSH env snapshots under `state_dir` with mode `0600`.
    pub fn save_state_dir(&self, state_dir: &Path) -> Result<(), RemoteError> {
        validate_state_dir(state_dir)?;
        if !state_dir.exists() {
            let mut builder = DirBuilder::new();
            builder.recursive(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            builder.create(state_dir).map_err(|e| {
                RemoteError::Storage(format!(
                    "cannot create state_dir '{}': {e}",
                    state_dir.display()
                ))
            })?;
        }
        let dir_meta = fs::symlink_metadata(state_dir).map_err(|e| {
            RemoteError::Storage(format!(
                "cannot stat state_dir '{}': {e}",
                state_dir.display()
            ))
        })?;
        if dir_meta.file_type().is_symlink() || !dir_meta.file_type().is_dir() {
            return Err(RemoteError::InvalidInput(
                "state_dir must be a regular non-symlink directory".to_owned(),
            ));
        }

        let state_path = state_dir.join(ENV_SYNC_STATE_FILE);
        if let Ok(meta) = fs::symlink_metadata(&state_path)
            && (meta.file_type().is_symlink() || !meta.file_type().is_file())
        {
            return Err(RemoteError::InvalidInput(
                "env sync state file must be a regular non-symlink file".to_owned(),
            ));
        }

        let persisted = {
            let st = self
                .state
                .lock()
                .map_err(|_| RemoteError::Storage("env syncer lock poisoned".to_owned()))?;
            let targets = st
                .targets
                .iter()
                .map(|(k, (snap, epoch_ns))| {
                    (
                        k.clone(),
                        PersistedTargetEnv {
                            snapshot: snap.clone(),
                            epoch_ns: *epoch_ns,
                        },
                    )
                })
                .collect();
            PersistedEnvSyncState {
                schema_version: ENV_SYNC_STATE_SCHEMA_VERSION,
                targets,
            }
        };

        let bytes = serde_json::to_vec(&persisted).map_err(|e| {
            RemoteError::InvalidInput(format!("failed encoding env sync state JSON: {e}"))
        })?;
        if bytes.len() > MAX_ENV_SYNC_STATE_BYTES {
            return Err(RemoteError::InvalidInput(format!(
                "env sync state exceeds {MAX_ENV_SYNC_STATE_BYTES} bytes"
            )));
        }

        let seq = NEXT_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp_name = format!("{ENV_SYNC_STATE_FILE}.tmp.{}.{seq}", std::process::id());
        let tmp_path = state_dir.join(tmp_name);
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut file = opts.open(&tmp_path).map_err(|e| {
            RemoteError::Storage(format!(
                "cannot create temp env sync state '{}': {e}",
                tmp_path.display()
            ))
        })?;
        let write_res = file
            .write_all(&bytes)
            .and_then(|()| file.sync_all())
            .and_then(|()| {
                drop(file);
                fs::rename(&tmp_path, &state_path)
            });
        if let Err(e) = write_res {
            let _ = fs::remove_file(&tmp_path);
            return Err(RemoteError::Storage(format!(
                "failed persisting env sync state '{}': {e}",
                state_path.display()
            )));
        }
        Ok(())
    }

    /// Configures whether the simulated post-apply health probe fails.
    pub fn set_probe_should_fail(&self, should_fail: bool) -> Result<(), RemoteError> {
        let mut st = self
            .state
            .lock()
            .map_err(|_| RemoteError::Storage("env syncer lock poisoned".to_owned()))?;
        st.probe_should_fail = should_fail;
        Ok(())
    }

    /// Returns the active snapshot and epoch for `target_id`.
    pub fn active_snapshot(&self, target_id: &str) -> Result<(SshEnvSnapshot, i64), RemoteError> {
        validate_cli_identifier("target_id", target_id, 128)?;
        let st = self
            .state
            .lock()
            .map_err(|_| RemoteError::Storage("env syncer lock poisoned".to_owned()))?;
        Ok(st
            .targets
            .get(target_id)
            .cloned()
            .unwrap_or_else(|| (SshEnvSnapshot::empty(), 0)))
    }

    /// Applies `plan` atomically under `policy`, rolling back if the post-apply probe fails.
    pub fn apply_with_rollback(
        &self,
        plan: &SshEnvSyncPlan,
        policy: &SshEnvSyncPolicy,
    ) -> Result<SshEnvSnapshot, RemoteError> {
        validate_cli_identifier("target_id", &plan.target_id, 128)?;
        policy.validate()?;
        if plan.epoch_ns <= 0 {
            return Err(RemoteError::InvalidInput(
                "epoch_ns must be positive".to_owned(),
            ));
        }
        validate_diff_disjoint(&plan.diff)?;
        let mut st = self
            .state
            .lock()
            .map_err(|_| RemoteError::Storage("env syncer lock poisoned".to_owned()))?;
        if !st.targets.contains_key(&plan.target_id) && st.targets.len() >= MAX_SYNC_TARGETS {
            return Err(RemoteError::InvalidInput(
                "SSH env sync target capacity exceeded".to_owned(),
            ));
        }
        let (active_snap, active_epoch) = st
            .targets
            .get(&plan.target_id)
            .cloned()
            .unwrap_or_else(|| (SshEnvSnapshot::empty(), 0));
        if plan.epoch_ns <= active_epoch {
            return Err(RemoteError::DowngradeRejected {
                active_epoch_ns: active_epoch,
                candidate_epoch_ns: plan.epoch_ns,
            });
        }
        if !ct_eq_32(&plan.base_digest, &active_snap.digest_sha256) {
            return Err(RemoteError::DigestMismatch(
                "SSH env sync base digest mismatch".to_owned(),
            ));
        }
        if !plan.diff.removed.is_empty() && !policy.allow_remove {
            return Err(RemoteError::InvalidInput(
                "env key removal is disabled by policy".to_owned(),
            ));
        }
        let mut next_entries = active_snap.entries.clone();
        for k in &plan.diff.removed {
            validate_ssh_env_key(k)?;
            next_entries.remove(k);
        }
        for (k, v) in plan.diff.added.iter().chain(plan.diff.updated.iter()) {
            policy.require_allowed(k)?;
            validate_ssh_env_value(k, v)?;
            next_entries.insert(k.clone(), v.clone());
        }
        let next_snap = SshEnvSnapshot::from_entries(next_entries, policy)?;
        if !ct_eq_32(&next_snap.digest_sha256, &plan.target_digest) {
            return Err(RemoteError::DigestMismatch(
                "SSH env sync target digest mismatch".to_owned(),
            ));
        }
        if st.probe_should_fail {
            // Keep existing target state intact and avoid leaking phantom entries on bootstrap failure.
            return Err(RemoteError::HealthProbeFailed(format!(
                "post-apply env probe failed for '{}'",
                plan.target_id
            )));
        }
        st.targets
            .insert(plan.target_id.clone(), (next_snap.clone(), plan.epoch_ns));
        Ok(next_snap)
    }
}
