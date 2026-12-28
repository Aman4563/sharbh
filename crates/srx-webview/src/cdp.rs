//! Split-tier browser takeover state machine, `L4` `--remote-debugging-pipe` CDP allowlist
//! mediator, ephemeral `0700` profile confinement, and `Mandrh` Tier B viewport validation
//! (`ADR-0037`, `design/browser.md`).

use crate::preview::extract_url_origin;
use crate::types::WebviewError;
use crate::vault::is_vault_domain_blocked;
use serde::{Deserialize, Serialize};
use srx_proto::{CapFlags, EXT_TAG_MANDRH_ATTEST};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// TTL for an unanswered `HumanTakeoverRequested` transition (`300 s`).
pub const TAKEOVER_REQUEST_TTL_NS: i64 = 300 * 1_000_000_000;
/// Maximum concurrent Tier A Chromium sessions per host.
pub const MAX_TIER_A_SESSIONS: usize = 2;
/// Maximum concurrent Tier B `Mandrh` microVM sessions per host.
pub const MAX_TIER_B_SESSIONS: usize = 2;
/// Idle reap timeout for Tier A Chromium sessions (`120 s`).
pub const TIER_A_IDLE_REAP_NS: i64 = 120 * 1_000_000_000;
/// Ephemeral `0700` Tier A profile disk cap (`256 MiB`).
pub const TIER_A_PROFILE_MAX_BYTES: u64 = 256 * 1024 * 1024;
/// Maximum viewport width or height accepted on Tier B `virtio-vsock` streams.
pub const MAX_VIEWPORT_DIM: u32 = 4096;
/// Maximum dirty rects permitted in one Tier B frame.
pub const MAX_DIRTY_RECTS_PER_FRAME: usize = 64;
/// Maximum Tier B viewport frame rate (`FPS`).
pub const MAX_VIEWPORT_FPS: u32 = 30;
/// Maximum Tier B `virtio-vsock` throughput (`32 MiB/s`).
pub const MAX_VSOCK_BPS: u64 = 32 * 1024 * 1024;

/// Strictly allowlisted CDP methods permitted over `--remote-debugging-pipe` (`ADR-0037`).
pub const ALLOWED_CDP_METHODS: &[&str] = &[
    "Page.navigate",
    "Page.reload",
    "Page.captureScreenshot",
    "Accessibility.getFullAXTree",
    "Input.dispatchMouseEvent",
    "Input.dispatchKeyEvent",
    "Emulation.setDeviceMetricsOverride",
];

/// Execution tier selected for a target origin (`ADR-0037`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BrowserExecutionTier {
    /// Default pure-Rust zero-JS static rasterizers.
    Static,
    /// Opt-in out-of-process external Chromium `Interop` for operator-allowlisted origins only.
    TierA,
    /// Hostile-origin isolation inside `Mandrh` `Tier1MicroVm` (`Firecracker`).
    TierB,
}

impl BrowserExecutionTier {
    pub const fn as_cedar_str(self) -> &'static str {
        match self {
            Self::Static => "Static",
            Self::TierA => "TierA",
            Self::TierB => "TierB",
        }
    }
}

/// Interactive human takeover state machine (`ADR-0037`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TakeoverState {
    AgentActive,
    HumanTakeoverRequested { requested_ns: i64, expires_ns: i64 },
    HumanTakeoverActive,
    Closed,
}

/// One bounded interactive browser takeover session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TakeoverSession {
    pub session_id: String,
    pub tier: BrowserExecutionTier,
    pub origin: String,
    pub state: TakeoverState,
    pub last_activity_ns: i64,
}

impl TakeoverSession {
    /// Creates a new `AgentActive` takeover session.
    pub fn new(
        session_id: String,
        tier: BrowserExecutionTier,
        origin: String,
        now_ns: i64,
    ) -> Result<Self, WebviewError> {
        if session_id.is_empty()
            || session_id.len() > 64
            || !session_id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
        {
            return Err(WebviewError::Ipc("invalid takeover session id".to_owned()));
        }
        let norm_origin = extract_url_origin(&origin)?;
        Ok(Self {
            session_id,
            tier,
            origin: norm_origin,
            state: TakeoverState::AgentActive,
            last_activity_ns: now_ns,
        })
    }

    /// Transitions `AgentActive` -> `HumanTakeoverRequested` with a `300 s` TTL.
    pub fn request_takeover(&mut self, now_ns: i64) -> Result<(), WebviewError> {
        if self.state != TakeoverState::AgentActive {
            return Err(WebviewError::Ipc(
                "takeover can only be requested from AgentActive".to_owned(),
            ));
        }
        self.state = TakeoverState::HumanTakeoverRequested {
            requested_ns: now_ns,
            expires_ns: now_ns.saturating_add(TAKEOVER_REQUEST_TTL_NS),
        };
        self.last_activity_ns = now_ns;
        Ok(())
    }

    /// Transitions `HumanTakeoverRequested` -> `HumanTakeoverActive` if unexpired.
    pub fn accept_takeover(&mut self, now_ns: i64) -> Result<(), WebviewError> {
        match self.state {
            TakeoverState::HumanTakeoverRequested { expires_ns, .. } => {
                if now_ns > expires_ns {
                    self.state = TakeoverState::AgentActive;
                    return Err(WebviewError::ApprovalRequired(
                        "takeover request expired after 300 s TTL".to_owned(),
                    ));
                }
                self.state = TakeoverState::HumanTakeoverActive;
                self.last_activity_ns = now_ns;
                Ok(())
            }
            _ => Err(WebviewError::Ipc(
                "no pending HumanTakeoverRequested transition".to_owned(),
            )),
        }
    }

    /// Transitions `HumanTakeoverActive` (or expired request) back to `AgentActive`.
    pub fn resume_agent(&mut self, now_ns: i64) -> Result<(), WebviewError> {
        match self.state {
            TakeoverState::HumanTakeoverActive | TakeoverState::HumanTakeoverRequested { .. } => {
                self.state = TakeoverState::AgentActive;
                self.last_activity_ns = now_ns;
                Ok(())
            }
            _ => Err(WebviewError::Ipc(
                "cannot resume agent from current takeover state".to_owned(),
            )),
        }
    }

    /// Closes the session and returns `true` when reaped due to `120 s` idle TTL.
    pub fn reap_if_idle(&mut self, now_ns: i64) -> bool {
        if self.state == TakeoverState::Closed {
            return false;
        }
        if now_ns.saturating_sub(self.last_activity_ns) >= TIER_A_IDLE_REAP_NS {
            self.state = TakeoverState::Closed;
            return true;
        }
        false
    }

    /// Transitions the session unconditionally to `Closed`.
    pub fn close(&mut self) {
        self.state = TakeoverState::Closed;
    }
}

/// Default-hostile origin router: unlisted origins ALWAYS escalate to `TierB` (`Mandrh`).
#[derive(Clone, Debug, Default)]
pub struct OriginTierRouter {
    tier_a_allowlist: BTreeSet<String>,
    extra_vault_blocked: Vec<String>,
}

impl OriginTierRouter {
    /// Builds a router from normalized operator-signed `TierA` origins.
    pub fn new(
        allowlist_origins: &[&str],
        extra_vault_blocked: Vec<String>,
    ) -> Result<Self, WebviewError> {
        let mut tier_a_allowlist = BTreeSet::new();
        for raw in allowlist_origins {
            if raw
                .chars()
                .any(|c| c.is_control() || crate::is_invisible_format(c))
            {
                return Err(WebviewError::Ipc(
                    "allowlisted origin contains control or invisible chars".to_owned(),
                ));
            }
            let norm = extract_url_origin(raw)?;
            tier_a_allowlist.insert(norm.to_ascii_lowercase());
        }
        Ok(Self {
            tier_a_allowlist,
            extra_vault_blocked,
        })
    }

    /// Classifies `url` as `TierA` (only if allowlisted) or default-hostile `TierB`.
    pub fn route(&self, url: &str) -> Result<BrowserExecutionTier, WebviewError> {
        if url
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
        {
            return Err(WebviewError::Ipc(
                "browser URL contains control or invisible chars".to_owned(),
            ));
        }
        if is_vault_domain_blocked(url, &self.extra_vault_blocked)? {
            return Err(WebviewError::VaultDomainBlocked(url.to_owned()));
        }
        let norm = extract_url_origin(url)?.to_ascii_lowercase();
        if self.tier_a_allowlist.contains(&norm) {
            Ok(BrowserExecutionTier::TierA)
        } else {
            Ok(BrowserExecutionTier::TierB)
        }
    }
}

/// Default-deny per-method CDP allowlist mediator for `L4` Tier A Chromium (`ADR-0037`).
#[derive(Clone, Debug, Default)]
pub struct CdpAllowlistMediator;

impl CdpAllowlistMediator {
    /// Validates a single CDP method name against [`ALLOWED_CDP_METHODS`].
    pub fn validate_method(method: &str) -> Result<(), WebviewError> {
        if method
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
        {
            return Err(WebviewError::Ipc(
                "CDP method contains control or invisible chars".to_owned(),
            ));
        }
        if ALLOWED_CDP_METHODS.contains(&method) {
            Ok(())
        } else {
            Err(WebviewError::PluginFrameDenied(format!(
                "CDP method '{method}' denied by default-deny allowlist"
            )))
        }
    }
}

/// Validates Chromium launch arguments for `TierA` (`--remote-debugging-pipe` required).
pub fn validate_tier_a_launch_args(
    args: &[&str],
    confined_profile_dir: &Path,
) -> Result<(), WebviewError> {
    let mut has_pipe = false;
    let mut has_confined_profile = false;
    let expected_prefix = format!("--user-data-dir={}", confined_profile_dir.display());
    for &arg in args {
        if arg
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
        {
            return Err(WebviewError::Ipc(
                "Chromium launch arg contains control or invisible chars".to_owned(),
            ));
        }
        if arg == "--remote-debugging-pipe" {
            has_pipe = true;
        }
        if arg.starts_with("--remote-debugging-port")
            || arg == "--no-sandbox"
            || arg == "--disable-web-security"
            || arg.starts_with("--load-extension")
        {
            return Err(WebviewError::PluginFrameDenied(format!(
                "forbidden Tier A Chromium flag '{arg}'"
            )));
        }
        if arg == expected_prefix {
            has_confined_profile = true;
        } else if arg.starts_with("--user-data-dir=") {
            return Err(WebviewError::PluginFrameDenied(
                "Tier A --user-data-dir must match the confined ephemeral 0700 directory"
                    .to_owned(),
            ));
        }
    }
    if !has_pipe {
        return Err(WebviewError::PluginFrameDenied(
            "Tier A Chromium requires --remote-debugging-pipe".to_owned(),
        ));
    }
    if !has_confined_profile {
        return Err(WebviewError::PluginFrameDenied(
            "Tier A Chromium requires confined --user-data-dir".to_owned(),
        ));
    }
    Ok(())
}

/// Confined `0700` ephemeral profile directory for a single `TierA` Chromium session.
pub struct EphemeralTierAProfileDir {
    path: PathBuf,
    max_bytes: u64,
}

impl EphemeralTierAProfileDir {
    /// Creates `<root>/<session_id>` with mode `0700`, rejecting symlinks.
    pub fn create(root: &Path, session_id: &str) -> Result<Self, WebviewError> {
        if session_id.is_empty()
            || session_id.len() > 64
            || !session_id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
        {
            return Err(WebviewError::InvalidProfileId(
                "invalid ephemeral Tier A session_id".to_owned(),
            ));
        }
        ensure_dir_0700_nosymlink(root, "tier-a profile root")?;
        let path = root.join(session_id);
        ensure_dir_0700_nosymlink(&path, "tier-a profile dir")?;
        Ok(Self {
            path,
            max_bytes: TIER_A_PROFILE_MAX_BYTES,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Checks whether current bytes in the profile directory stay within `256 MiB`.
    pub fn check_quota(&self, current_bytes: u64) -> Result<(), WebviewError> {
        if current_bytes > self.max_bytes {
            return Err(WebviewError::Storage(format!(
                "Tier A profile exceeded {} byte quota",
                self.max_bytes
            )));
        }
        Ok(())
    }
}

impl Drop for EphemeralTierAProfileDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn ensure_dir_0700_nosymlink(path: &Path, label: &str) -> Result<(), WebviewError> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() || !meta.is_dir() {
                return Err(WebviewError::Storage(format!(
                    "{label} must be a real non-symlink directory"
                )));
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir_all(path)
                .map_err(|err| WebviewError::Storage(format!("create {label}: {err}")))?;
        }
        Err(e) => return Err(WebviewError::Storage(format!("stat {label}: {e}"))),
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))
            .map_err(|e| WebviewError::Storage(format!("chmod 0700 {label}: {e}")))?;
    }
    Ok(())
}

/// Removes orphaned ephemeral `TierA` profile dirs left after `SIGKILL` or crash.
pub fn sweep_orphaned_tier_a_profiles(
    root: &Path,
    active_session_ids: &BTreeSet<String>,
) -> Result<usize, WebviewError> {
    if !root.exists() {
        return Ok(0);
    }
    let meta = fs::symlink_metadata(root)
        .map_err(|e| WebviewError::Storage(format!("stat tier-a root: {e}")))?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(WebviewError::Storage(
            "tier-a root must be a real non-symlink directory".to_owned(),
        ));
    }
    let mut removed = 0usize;
    for entry in
        fs::read_dir(root).map_err(|e| WebviewError::Storage(format!("read tier-a root: {e}")))?
    {
        let entry = entry.map_err(|e| WebviewError::Storage(format!("read entry: {e}")))?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if active_session_ids.contains(&name) {
            continue;
        }
        let path = entry.path();
        if let Ok(emeta) = fs::symlink_metadata(&path)
            && !emeta.file_type().is_symlink()
            && emeta.is_dir()
        {
            fs::remove_dir_all(&path)
                .map_err(|e| WebviewError::Storage(format!("remove orphan dir: {e}")))?;
            removed += 1;
        }
    }
    Ok(removed)
}

/// Attestation and capability descriptor for an optional `Mandrh` `TierB` viewport endpoint.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MandrhViewportEndpoint {
    pub endpoint_id: String,
    pub negotiated_caps: u64,
    pub attest_tlv_tag: Option<u16>,
    pub attest_verified: bool,
    pub mandrh_available: bool,
}

/// Fail-closed check for `TierB` `Mandrh` viewport sessions (never downgrades to `TierA`).
pub fn validate_tier_b_endpoint(ep: &MandrhViewportEndpoint) -> Result<(), WebviewError> {
    if !ep.mandrh_available {
        return Err(WebviewError::PluginFrameDenied(
            "Tier B refused: Mandrh/KVM unavailable (no silent Tier A downgrade)".to_owned(),
        ));
    }
    let required = CapFlags::MANDRH_HOST_V1.bits() | CapFlags::BROWSER_VIEWPORT_V1.bits();
    if ep.negotiated_caps & required != required {
        return Err(WebviewError::PluginFrameDenied(
            "Tier B refused: missing MANDRH_HOST_V1 or BROWSER_VIEWPORT_V1".to_owned(),
        ));
    }
    if ep.attest_tlv_tag != Some(EXT_TAG_MANDRH_ATTEST) || !ep.attest_verified {
        return Err(WebviewError::PluginFrameDenied(
            "Tier B refused: unattested Mandrh endpoint".to_owned(),
        ));
    }
    Ok(())
}

/// One bounded dirty rectangle transferred over `virtio-vsock` into `SHM_VIEWPORT_V1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirtyRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
    pub byte_len: u64,
}

/// One Tier B dirty-rect frame envelope validated before copy into host-owned SHM.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirtyRectFrame {
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub fps: u32,
    pub rects: Vec<DirtyRect>,
}

impl DirtyRectFrame {
    /// Validates pixel dimensions, rect count, rect bounds, FPS, and `32 MiB/s` budget.
    pub fn validate(&self) -> Result<u64, WebviewError> {
        if self.viewport_width == 0
            || self.viewport_height == 0
            || self.viewport_width > MAX_VIEWPORT_DIM
            || self.viewport_height > MAX_VIEWPORT_DIM
        {
            return Err(WebviewError::ImageRejected(format!(
                "viewport {}x{} outside 1..={MAX_VIEWPORT_DIM}",
                self.viewport_width, self.viewport_height
            )));
        }
        if self.fps == 0 || self.fps > MAX_VIEWPORT_FPS {
            return Err(WebviewError::ImageRejected(format!(
                "viewport fps {} outside 1..={MAX_VIEWPORT_FPS}",
                self.fps
            )));
        }
        if self.rects.len() > MAX_DIRTY_RECTS_PER_FRAME {
            return Err(WebviewError::ImageRejected(format!(
                "dirty rect count {} exceeds {MAX_DIRTY_RECTS_PER_FRAME}",
                self.rects.len()
            )));
        }
        let mut frame_bytes = 0u64;
        for rect in &self.rects {
            if rect.width == 0
                || rect.height == 0
                || rect.x.saturating_add(rect.width) > self.viewport_width
                || rect.y.saturating_add(rect.height) > self.viewport_height
            {
                return Err(WebviewError::ImageRejected(
                    "dirty rect exceeds viewport bounds".to_owned(),
                ));
            }
            frame_bytes = frame_bytes.saturating_add(rect.byte_len);
        }
        let projected_bps = frame_bytes.saturating_mul(u64::from(self.fps));
        if projected_bps > MAX_VSOCK_BPS {
            return Err(WebviewError::ImageRejected(format!(
                "dirty-rect stream {projected_bps} B/s exceeds {MAX_VSOCK_BPS} B/s cap"
            )));
        }
        Ok(frame_bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_router_defaults_unlisted_to_tier_b_and_blocks_vaults() {
        let router = OriginTierRouter::new(&["https://portal.example.com"], vec![])
            .unwrap_or_else(|e| panic!("router init: {e}"));
        assert_eq!(
            router.route("https://portal.example.com/login").ok(),
            Some(BrowserExecutionTier::TierA)
        );
        assert_eq!(
            router.route("https://unknown.example.org/").ok(),
            Some(BrowserExecutionTier::TierB)
        );
        assert!(matches!(
            router.route("https://vault.1password.com/"),
            Err(WebviewError::VaultDomainBlocked(_))
        ));
    }

    #[test]
    fn cdp_allowlist_and_launch_args_enforce_lockdown() {
        for ok in ALLOWED_CDP_METHODS {
            assert!(CdpAllowlistMediator::validate_method(ok).is_ok());
        }
        for bad in [
            "Page.addScriptToEvaluateOnNewDocument",
            "Browser.setDownloadBehavior",
            "Page.setDownloadBehavior",
            "Target.attachToTarget",
            "Runtime.evaluate",
            "Network.getAllCookies",
            "Storage.getCookies",
        ] {
            assert!(CdpAllowlistMediator::validate_method(bad).is_err());
        }

        let dir = Path::new("/tmp/srx-tier-a-prof-1");
        let ud = format!("--user-data-dir={}", dir.display());
        assert!(validate_tier_a_launch_args(&["--remote-debugging-pipe", &ud], dir).is_ok());
        assert!(validate_tier_a_launch_args(&["--remote-debugging-port=9222", &ud], dir).is_err());
        assert!(
            validate_tier_a_launch_args(&["--remote-debugging-pipe", "--no-sandbox", &ud], dir)
                .is_err()
        );
        assert!(validate_tier_a_launch_args(&["--remote-debugging-pipe"], dir).is_err());
    }

    #[test]
    fn takeover_state_machine_enforces_300s_ttl_and_120s_idle_reap() {
        let mut s = TakeoverSession::new(
            "sess-1".to_owned(),
            BrowserExecutionTier::TierA,
            "https://portal.example.com".to_owned(),
            1_000,
        )
        .unwrap_or_else(|e| panic!("new session: {e}"));
        assert!(s.request_takeover(1_000).is_ok());
        assert!(
            s.accept_takeover(1_000 + TAKEOVER_REQUEST_TTL_NS + 1)
                .is_err()
        );
        assert_eq!(s.state, TakeoverState::AgentActive);

        assert!(s.request_takeover(2_000).is_ok());
        assert!(s.accept_takeover(3_000).is_ok());
        assert_eq!(s.state, TakeoverState::HumanTakeoverActive);
        assert!(s.resume_agent(4_000).is_ok());
        assert_eq!(s.state, TakeoverState::AgentActive);
        assert!(!s.reap_if_idle(4_000 + TIER_A_IDLE_REAP_NS - 1));
        assert!(s.reap_if_idle(4_000 + TIER_A_IDLE_REAP_NS));
        assert_eq!(s.state, TakeoverState::Closed);
    }

    #[test]
    fn ephemeral_profile_dir_enforces_0700_and_sweeps_orphans() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("srx-ta-{}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let prof = EphemeralTierAProfileDir::create(&root, "active-1")
            .unwrap_or_else(|e| panic!("create prof: {e}"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::symlink_metadata(prof.path())
                .unwrap_or_else(|e| panic!("stat prof: {e}"))
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o700);
        }
        assert!(prof.check_quota(TIER_A_PROFILE_MAX_BYTES).is_ok());
        assert!(prof.check_quota(TIER_A_PROFILE_MAX_BYTES + 1).is_err());

        // Create simulated orphan dir left after SIGKILL.
        let orphan = root.join("orphan-99");
        fs::create_dir_all(&orphan).unwrap_or_else(|e| panic!("mkdir orphan: {e}"));
        let mut active = BTreeSet::new();
        active.insert("active-1".to_owned());
        assert_eq!(sweep_orphaned_tier_a_profiles(&root, &active).ok(), Some(1));
        assert!(!orphan.exists());
        assert!(prof.path().exists());

        let prof_path = prof.path().to_path_buf();
        drop(prof);
        assert!(!prof_path.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn tier_b_endpoint_fails_closed_and_validates_dirty_rect_frames() {
        let req_caps = CapFlags::MANDRH_HOST_V1.bits() | CapFlags::BROWSER_VIEWPORT_V1.bits();
        let good = MandrhViewportEndpoint {
            endpoint_id: "mn-1".to_owned(),
            negotiated_caps: req_caps,
            attest_tlv_tag: Some(EXT_TAG_MANDRH_ATTEST),
            attest_verified: true,
            mandrh_available: true,
        };
        assert!(validate_tier_b_endpoint(&good).is_ok());
        assert!(
            validate_tier_b_endpoint(&MandrhViewportEndpoint {
                mandrh_available: false,
                ..good.clone()
            })
            .is_err()
        );
        assert!(
            validate_tier_b_endpoint(&MandrhViewportEndpoint {
                attest_verified: false,
                ..good.clone()
            })
            .is_err()
        );
        assert!(
            validate_tier_b_endpoint(&MandrhViewportEndpoint {
                negotiated_caps: CapFlags::MANDRH_HOST_V1.bits(),
                ..good
            })
            .is_err()
        );

        let valid_frame = DirtyRectFrame {
            viewport_width: 1280,
            viewport_height: 720,
            fps: 30,
            rects: vec![DirtyRect {
                x: 0,
                y: 0,
                width: 100,
                height: 100,
                byte_len: 40_000,
            }],
        };
        assert_eq!(valid_frame.validate().ok(), Some(40_000));
        assert!(
            DirtyRectFrame {
                rects: vec![DirtyRect {
                    x: 1200,
                    y: 0,
                    width: 100,
                    height: 100,
                    byte_len: 40_000,
                }],
                ..valid_frame.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            DirtyRectFrame {
                rects: vec![DirtyRect {
                    x: 0,
                    y: 0,
                    width: 100,
                    height: 100,
                    byte_len: MAX_VSOCK_BPS,
                }],
                ..valid_frame
            }
            .validate()
            .is_err()
        );
    }
}
