//! Out-of-process `Tier1MicroVm` dispatch router and binary/writeback pinning (`ADR-0040`).

use crate::{
    EgressEnforcement, FsMode, LatencyClass, LocalSandboxProvider, SandboxBackendKind,
    SandboxCapabilities, SandboxError, SandboxHandle, SandboxProvider, SandboxSpec,
};
use sha2::{Digest, Sha256};
use srx_proto::{EgressTier, SandboxTier, is_invisible_or_control};
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use subtle::ConstantTimeEq;

/// Maximum pinned external container CLI binary size read for SHA-256 verification (`256 MiB`).
pub const MAX_PINNED_TIER1_BINARY_BYTES: u64 = 256 * 1024 * 1024;

/// Configuration for optional Linux `Mandrh` Firecracker host RPC backend (`0x0D90..=0x0D98`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MandrhRpcSandboxConfig {
    pub socket_path: PathBuf,
    pub prng_reseed_verified: bool,
}

impl MandrhRpcSandboxConfig {
    /// Verifies the configured socket path is a non-symlink `0o600` Unix socket owned by the
    /// current effective UID and reachable via peer-credential inspection.
    pub fn probe_socket_ready(&self) -> Result<(), SandboxError> {
        #[cfg(unix)]
        {
            use srx_proto::{LocalIpcTransport, PeerEvidence, UnixUdsTransport};
            use std::os::unix::fs::{FileTypeExt, PermissionsExt};
            use std::os::unix::net::UnixStream;

            validate_abs_clean_path(&self.socket_path, "Mandrh socket path")?;
            let meta = fs::symlink_metadata(&self.socket_path).map_err(|e| {
                SandboxError::HelperSpawnFailed(format!("stat Mandrh socket failed: {e}"))
            })?;
            if meta.file_type().is_symlink() || !meta.file_type().is_socket() {
                return Err(SandboxError::PolicyDenied(
                    "Mandrh RPC endpoint must be a non-symlink Unix socket".to_owned(),
                ));
            }
            let mode = meta.permissions().mode() & 0o777;
            if mode != 0o600 {
                return Err(SandboxError::PolicyDenied(format!(
                    "Mandrh RPC socket must have mode 0600, found {mode:#o}"
                )));
            }
            let stream = UnixStream::connect(&self.socket_path).map_err(|e| {
                SandboxError::HelperSpawnFailed(format!("connect Mandrh socket failed: {e}"))
            })?;
            let expected_uid = crate::current_euid()
                .map_err(|e| SandboxError::PolicyDenied(format!("current_euid failed: {e}")))?;
            let peer_uid = match UnixUdsTransport.query_peer_evidence(&stream) {
                Ok(PeerEvidence::Linux { uid, .. } | PeerEvidence::MacOs { uid, .. }) => uid,
                Ok(other) => {
                    return Err(SandboxError::PolicyDenied(format!(
                        "unexpected Unix peer evidence: {other:?}"
                    )));
                }
                Err(err) => {
                    return Err(SandboxError::PolicyDenied(format!(
                        "peer credential probe failed: {err}"
                    )));
                }
            };
            if peer_uid != expected_uid {
                return Err(SandboxError::PolicyDenied(format!(
                    "Mandrh socket peer uid {peer_uid} mismatches euid {expected_uid}"
                )));
            }
            Ok(())
        }
        #[cfg(not(unix))]
        {
            Err(SandboxError::PlatformMismatch {
                required: "linux-mandrh-rpc".to_owned(),
                actual: std::env::consts::OS.to_owned(),
            })
        }
    }
}

/// Configuration for optional macOS `apple/containerization` CLI driver (`Interop`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppleContainerSandboxConfig {
    pub binary_path: PathBuf,
    pub expected_sha256_hex: String,
}

impl AppleContainerSandboxConfig {
    /// Verifies `binary_path` is a clean absolute non-symlink regular file matching
    /// `expected_sha256_hex` in constant time.
    pub fn verify_pinned_binary(&self) -> Result<(), SandboxError> {
        validate_abs_clean_path(&self.binary_path, "apple/containerization binary path")?;
        let expected_bytes = decode_hex_32_lower(&self.expected_sha256_hex)?;
        let meta = fs::symlink_metadata(&self.binary_path).map_err(|e| {
            SandboxError::HelperSpawnFailed(format!("stat container binary failed: {e}"))
        })?;
        if meta.file_type().is_symlink() || !meta.file_type().is_file() {
            return Err(SandboxError::PolicyDenied(
                "apple/containerization binary must be a non-symlink regular file".to_owned(),
            ));
        }
        if meta.len() > MAX_PINNED_TIER1_BINARY_BYTES {
            return Err(SandboxError::BodyTooLarge {
                actual: meta.len(),
                limit: MAX_PINNED_TIER1_BINARY_BYTES,
            });
        }
        let mut file = fs::File::open(&self.binary_path).map_err(|e| {
            SandboxError::HelperSpawnFailed(format!("open container binary failed: {e}"))
        })?;
        let mut hasher = Sha256::new();
        let mut buf = [0u8; 8 * 1024];
        loop {
            let n = file.read(&mut buf).map_err(|e| {
                SandboxError::HelperSpawnFailed(format!("read container binary failed: {e}"))
            })?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
        let actual = hasher.finalize();
        if actual.as_slice().ct_eq(&expected_bytes).unwrap_u8() != 1 {
            return Err(SandboxError::PolicyDenied(
                "apple/containerization binary SHA-256 mismatch".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Validates CoW writeback relative paths stay strictly inside canonicalized `worktree_root`
/// with zero `..` traversal or symlink escapes.
pub fn validate_cow_writeback_paths(
    worktree_root: &Path,
    rel_paths: &[&str],
) -> Result<Vec<PathBuf>, SandboxError> {
    let canon_root = fs::canonicalize(worktree_root).map_err(|e| {
        SandboxError::PolicyDenied(format!("canonicalize worktree_root failed: {e}"))
    })?;
    let mut resolved = Vec::with_capacity(rel_paths.len());
    for raw in rel_paths {
        if raw.trim().is_empty()
            || raw.chars().any(is_invisible_or_control)
            || raw.starts_with('/')
            || raw.starts_with('\\')
        {
            return Err(SandboxError::PolicyDenied(format!(
                "invalid CoW writeback path: {raw}"
            )));
        }
        let rel = Path::new(raw);
        if rel.is_absolute()
            || rel
                .components()
                .any(|c| matches!(c, Component::ParentDir | Component::Prefix(_)))
        {
            return Err(SandboxError::PolicyDenied(format!(
                "CoW writeback path escapes worktree root: {raw}"
            )));
        }
        let candidate = canon_root.join(rel);
        // Reject any existing symlink component inside the relative path.
        let mut cursor = canon_root.clone();
        for comp in rel.components() {
            cursor.push(comp);
            if let Ok(meta) = fs::symlink_metadata(&cursor)
                && meta.file_type().is_symlink()
            {
                return Err(SandboxError::PolicyDenied(format!(
                    "CoW writeback symlink rejected: {raw}"
                )));
            }
        }
        if candidate.exists() {
            let canon_dst = fs::canonicalize(&candidate).map_err(|e| {
                SandboxError::PolicyDenied(format!("canonicalize writeback target failed: {e}"))
            })?;
            if !canon_dst.starts_with(&canon_root) {
                return Err(SandboxError::PolicyDenied(format!(
                    "CoW writeback target escapes worktree root: {raw}"
                )));
            }
            resolved.push(canon_dst);
        } else {
            resolved.push(candidate);
        }
    }
    Ok(resolved)
}

fn validate_abs_clean_path(path: &Path, label: &str) -> Result<(), SandboxError> {
    let raw = path
        .to_str()
        .ok_or_else(|| SandboxError::PolicyDenied(format!("{label} must be valid UTF-8")))?;
    if raw.is_empty()
        || raw.chars().any(is_invisible_or_control)
        || !path.is_absolute()
        || path.components().any(|c| matches!(c, Component::ParentDir))
    {
        return Err(SandboxError::PolicyDenied(format!(
            "{label} must be absolute and free of '..' or control chars"
        )));
    }
    Ok(())
}

fn decode_hex_32_lower(raw: &str) -> Result<[u8; 32], SandboxError> {
    if raw.len() != 64
        || !raw
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(SandboxError::PolicyDenied(
            "expected_sha256_hex must be 64 lowercase hexadecimal characters".to_owned(),
        ));
    }
    let mut out = [0u8; 32];
    let bytes = raw.as_bytes();
    for i in 0..32 {
        let hi = hex_nibble(bytes[i * 2])?;
        let lo = hex_nibble(bytes[i * 2 + 1])?;
        out[i] = (hi << 4) | lo;
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Result<u8, SandboxError> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(10 + (b - b'a')),
        _ => Err(SandboxError::PolicyDenied(
            "invalid lowercase hexadecimal digit".to_owned(),
        )),
    }
}

/// Routes `SandboxProvider` probes and spawns across optional Tier-1 backends with truthful
/// fail-closed fallback to [`LocalSandboxProvider`].
pub struct Tier1DispatchRouter {
    local: LocalSandboxProvider,
    mandrh: Option<MandrhRpcSandboxConfig>,
    apple_container: Option<AppleContainerSandboxConfig>,
}

impl Tier1DispatchRouter {
    /// Creates a router backed only by `local`.
    pub fn new(local: LocalSandboxProvider) -> Self {
        Self {
            local,
            mandrh: None,
            apple_container: None,
        }
    }

    /// Configures an optional Linux `Mandrh` Firecracker host RPC endpoint.
    pub fn with_mandrh(mut self, cfg: MandrhRpcSandboxConfig) -> Self {
        self.mandrh = Some(cfg);
        self
    }

    /// Configures an optional SHA-256-pinned `apple/containerization` CLI driver.
    pub fn with_apple_container(mut self, cfg: AppleContainerSandboxConfig) -> Self {
        self.apple_container = Some(cfg);
        self
    }

    fn active_tier1_backend(&self) -> Option<SandboxBackendKind> {
        if let Some(ref cfg) = self.mandrh
            && cfg.probe_socket_ready().is_ok()
        {
            return Some(SandboxBackendKind::MandrhFirecracker);
        }
        if let Some(ref cfg) = self.apple_container
            && cfg.verify_pinned_binary().is_ok()
        {
            return Some(SandboxBackendKind::AppleContainerization);
        }
        None
    }
}

impl SandboxProvider for Tier1DispatchRouter {
    fn probe_capabilities(&self) -> SandboxCapabilities {
        match self.active_tier1_backend() {
            Some(SandboxBackendKind::MandrhFirecracker) => {
                let prng_verified = self.mandrh.as_ref().is_some_and(|c| c.prng_reseed_verified);
                SandboxCapabilities {
                    backend_id: "mandrh-firecracker-rpc".to_owned(),
                    tier: SandboxTier::Tier1MicroVm,
                    target_os_arch: format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH),
                    supports_suspend_resume: false,
                    egress_enforcement: EgressEnforcement::Strict,
                    fs_mode: FsMode::IsolatedCopyWithDiffWriteback,
                    max_latency_class: LatencyClass::MicroVmBoot,
                    can_enforce_airgap_alone: true,
                    same_uid_ptrace_isolated: true,
                    memory_fork_verified: prng_verified,
                    backend_kind: SandboxBackendKind::MandrhFirecracker,
                }
            }
            Some(SandboxBackendKind::AppleContainerization) => SandboxCapabilities {
                backend_id: "apple-containerization-cli".to_owned(),
                tier: SandboxTier::Tier1MicroVm,
                target_os_arch: format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH),
                supports_suspend_resume: false,
                egress_enforcement: EgressEnforcement::Strict,
                fs_mode: FsMode::IsolatedCopyWithDiffWriteback,
                max_latency_class: LatencyClass::MicroVmBoot,
                can_enforce_airgap_alone: true,
                same_uid_ptrace_isolated: true,
                memory_fork_verified: false,
                backend_kind: SandboxBackendKind::AppleContainerization,
            },
            _ => self.local.probe_capabilities(),
        }
    }

    fn spawn(&self, spec: &SandboxSpec) -> Result<SandboxHandle, SandboxError> {
        let active = self.active_tier1_backend();
        let caps = self.probe_capabilities();
        if spec.requested_tier == SandboxTier::Tier1MicroVm {
            match active {
                Some(SandboxBackendKind::MandrhFirecracker) => {
                    if cfg!(not(target_os = "linux")) {
                        return Err(SandboxError::PlatformMismatch {
                            required: "linux-mandrh-rpc".to_owned(),
                            actual: std::env::consts::OS.to_owned(),
                        });
                    }
                    return Err(SandboxError::HelperSpawnFailed(
                        "mandrh Firecracker spawn requires srxd RPC dispatch".to_owned(),
                    ));
                }
                Some(SandboxBackendKind::AppleContainerization) => {
                    if cfg!(not(target_os = "macos")) {
                        return Err(SandboxError::PlatformMismatch {
                            required: "macos-apple-containerization".to_owned(),
                            actual: std::env::consts::OS.to_owned(),
                        });
                    }
                    return Err(SandboxError::HelperSpawnFailed(
                        "apple/containerization spawn driver unavailable in this build".to_owned(),
                    ));
                }
                _ => {
                    return Err(SandboxError::PlatformMismatch {
                        required: "Tier1MicroVm".to_owned(),
                        actual: self.local.probe_capabilities().backend_id,
                    });
                }
            }
        }
        if spec.egress_tier == EgressTier::AirgapLocal
            && caps.egress_enforcement != EgressEnforcement::Strict
        {
            return Err(SandboxError::InsufficientAirgap {
                backend: caps.backend_id,
                reason: "no Strict egress backend available".to_owned(),
            });
        }
        self.local.spawn(spec)
    }

    fn suspend(&self, _handle: &SandboxHandle) -> Result<(), SandboxError> {
        Err(SandboxError::PlatformMismatch {
            required: "Tier1MicroVm".to_owned(),
            actual: self.probe_capabilities().backend_id,
        })
    }

    fn resume(&self, _handle: &SandboxHandle) -> Result<(), SandboxError> {
        Err(SandboxError::PlatformMismatch {
            required: "Tier1MicroVm".to_owned(),
            actual: self.probe_capabilities().backend_id,
        })
    }

    fn terminate_tree(&self, handle: &SandboxHandle) -> Result<(), SandboxError> {
        self.local.terminate_tree(handle)
    }
}
