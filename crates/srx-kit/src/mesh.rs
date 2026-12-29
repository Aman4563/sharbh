#![forbid(unsafe_code)]

//! Headless `wasm32`-clean compute-mesh UI state types for `srx-ui` and `Prangri` (`design/mesh.md`).
//!
//! Keeps `iroh` and all network transport dependencies out of UI crates.

use serde::{Deserialize, Serialize};
use srx_proto::{HoldReason, MeshTrustTier};

/// Compact paired peer badge rendered across desktop, TUI, web, and `Prangri` surfaces.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeshPeerBadge {
    pub peer_short_id: String,
    pub trust_tier: MeshTrustTier,
    pub online: bool,
    pub active_device: Option<String>,
}

/// Read-only mesh status banner model driven by `srxd` RPC snapshots.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeshBannerState {
    pub enabled: bool,
    pub paused_until_ns: Option<i64>,
    pub hold_reason: Option<HoldReason>,
    pub peers: Vec<MeshPeerBadge>,
}

/// Headless UI intents emitted by mesh controls and preemption prompts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeshUiIntent {
    EnableMesh,
    PauseDonor { duration_secs: u64 },
    RetryOnMesh,
    RunLocalFallback,
    CancelHold,
}

impl MeshBannerState {
    /// Returns the default-off, `0 MiB` RSS banner state.
    pub fn disabled() -> Self {
        Self::default()
    }

    /// Returns the fail-closed banner state forced under `EgressTier::AirgapLocal`.
    pub fn for_airgap_override() -> Self {
        Self {
            enabled: false,
            paused_until_ns: None,
            hold_reason: None,
            peers: Vec::new(),
        }
    }

    /// Returns a compact status badge label (`MESH:1P`, `MESH:PAUSED`, `MESH:HOLD:*`).
    pub fn badge_label(&self) -> Option<String> {
        if !self.enabled {
            return None;
        }
        if let Some(reason) = self.hold_reason {
            return Some(format!("MESH:HOLD:{reason:?}"));
        }
        if self.paused_until_ns.is_some_and(|ns| ns > 0) {
            return Some("MESH:PAUSED".to_owned());
        }
        Some(format!("MESH:{}P", self.peers.len()))
    }

    /// Returns `true` when the mesh is paused or holding a request.
    pub const fn is_alert(&self) -> bool {
        self.enabled
            && (self.hold_reason.is_some() || matches!(self.paused_until_ns, Some(ns) if ns > 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesh_banner_badges_and_airgap_override_match_contract() {
        let off = MeshBannerState::disabled();
        assert_eq!(off.badge_label(), None);
        assert!(!off.is_alert());

        let active = MeshBannerState {
            enabled: true,
            paused_until_ns: None,
            hold_reason: None,
            peers: vec![MeshPeerBadge {
                peer_short_id: "deadbeef".to_owned(),
                trust_tier: MeshTrustTier::PersonalFleet,
                online: true,
                active_device: Some("mesh".to_owned()),
            }],
        };
        assert_eq!(active.badge_label().as_deref(), Some("MESH:1P"));
        assert!(!active.is_alert());

        let paused = MeshBannerState {
            paused_until_ns: Some(42),
            ..active.clone()
        };
        assert_eq!(paused.badge_label().as_deref(), Some("MESH:PAUSED"));
        assert!(paused.is_alert());

        let held = MeshBannerState {
            hold_reason: Some(HoldReason::DonorPreempted),
            ..active
        };
        assert_eq!(
            held.badge_label().as_deref(),
            Some("MESH:HOLD:DonorPreempted")
        );
        assert!(held.is_alert());

        let ag = MeshBannerState::for_airgap_override();
        assert!(!ag.enabled);
        assert!(ag.peers.is_empty());
        assert_eq!(ag.badge_label(), None);

        // Disabled banner suppresses stale hold_reason and paused_until_ns.
        let disabled_stale = MeshBannerState {
            enabled: false,
            paused_until_ns: Some(42),
            hold_reason: Some(HoldReason::DonorPreempted),
            peers: Vec::new(),
        };
        assert_eq!(disabled_stale.badge_label(), None);
        assert!(!disabled_stale.is_alert());

        // Non-positive paused_until_ns is treated as inactive.
        for ts in [0, -5] {
            let inactive_pause = MeshBannerState {
                enabled: true,
                paused_until_ns: Some(ts),
                hold_reason: None,
                peers: vec![MeshPeerBadge {
                    peer_short_id: "deadbeef".to_owned(),
                    trust_tier: MeshTrustTier::PersonalFleet,
                    online: true,
                    active_device: Some("mesh".to_owned()),
                }],
            };
            assert_eq!(inactive_pause.badge_label().as_deref(), Some("MESH:1P"));
            assert!(!inactive_pause.is_alert());
        }
    }
}
