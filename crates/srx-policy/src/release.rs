//! Release-tier safety gate for checkpoint `0F` (`design/roadmap.md` Section 3.4).
//!
//! The gate is a compile-time constant. No config layer, flag, environment variable,
//! override receipt, or request field changes it. Set [`CHECKPOINT_0F_REACHED`] only
//! when `srx-verify` and `srx-oracle` gate the `Ship` verdict path.

use srx_proto::{AutonomyMode, Disposition};

/// True only on builds that pass checkpoint `0F`.
pub const CHECKPOINT_0F_REACHED: bool = false;

/// Rule identifier that the engine reports when the gate refuses autonomy.
pub const AUTONOMY_GATE_RULE_ID: &str = "release-gate-0f-autonomy";

/// Operator-facing reason for an autonomy refusal.
pub const AUTONOMY_LOCKED_MESSAGE: &str =
    "DarkFactory autonomy is locked until checkpoint 0F; use Manual, PairXp, or SupervisedWave";

/// Highest autonomy that this build permits.
#[must_use]
pub const fn autonomy_ceiling() -> AutonomyMode {
    if CHECKPOINT_0F_REACHED {
        AutonomyMode::DarkFactory
    } else {
        AutonomyMode::SupervisedWave
    }
}

/// Reports whether this build permits `mode`.
#[must_use]
pub fn permits_autonomy(mode: AutonomyMode) -> bool {
    mode <= autonomy_ceiling()
}

/// Strongest disposition that this build can emit.
#[must_use]
pub const fn disposition_ceiling() -> Disposition {
    if CHECKPOINT_0F_REACHED {
        Disposition::Ship
    } else {
        Disposition::ShipEligible
    }
}

/// Lowers `disposition` to [`disposition_ceiling`]. Never raises it.
#[must_use]
pub fn cap_disposition(disposition: Disposition) -> Disposition {
    disposition.min(disposition_ceiling())
}
