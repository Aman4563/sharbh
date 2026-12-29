//! Modular `sharbh:core@2.0.0` WIT contracts, opaque CAS handles, 4-state policy gate verdicts,
//! and `WasiCapabilityProof` validation (`FF-172`, `ADR-0015`).

use crate::bindings::v2::{policy_gate::PolicyVerdict, worlds};
use crate::capability::{WitCapability, WitCapabilitySet, WitInterfaceId};
use crate::error::WitError;
use serde::{Deserialize, Deserializer, Serialize};
use srx_proto::{
    HUB_WASI_HARD_MAX_FUEL_BUDGET, HUB_WASI_HARD_MAX_LINEAR_MEMORY_BYTES,
    HUB_WASI_HARD_MAX_TABLE_ELEMENTS, HUB_WASI_HARD_MAX_WALL_TIMEOUT_MS, HUB_WASI_MAX_CAPABILITIES,
    WasiCapabilityProof,
};
use std::collections::BTreeSet;

/// Hard maximum byte length backing a single opaque [`OpaqueCasHandle`] (`16 MiB`).
pub const MAX_CAS_HANDLE_BYTES: u64 = 16 * 1024 * 1024;

/// Opaque content-addressed store handle exposed to `sharbh:core@2.0.0` plugins.
///
/// Plugins never receive raw host filesystem paths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OpaqueCasHandle {
    pub handle_id: u64,
    pub digest: [u8; 32],
    pub byte_len: u64,
    pub read_only: bool,
}

impl<'de> Deserialize<'de> for OpaqueCasHandle {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct RawOpaqueCasHandle {
            handle_id: u64,
            digest: [u8; 32],
            byte_len: u64,
            read_only: bool,
        }
        let raw = RawOpaqueCasHandle::deserialize(deserializer)?;
        Self::new(raw.handle_id, raw.digest, raw.byte_len, raw.read_only)
            .map_err(serde::de::Error::custom)
    }
}

impl OpaqueCasHandle {
    /// Constructs a validated opaque CAS handle bounded by [`MAX_CAS_HANDLE_BYTES`].
    pub fn new(
        handle_id: u64,
        digest: [u8; 32],
        byte_len: u64,
        read_only: bool,
    ) -> Result<Self, WitError> {
        if handle_id == 0 {
            return Err(WitError::InvalidManifest(
                "opaque cas-handle id must be non-zero".to_owned(),
            ));
        }
        if digest == [0u8; 32] {
            return Err(WitError::InvalidManifest(
                "opaque cas-handle digest must be non-zero".to_owned(),
            ));
        }
        if byte_len > MAX_CAS_HANDLE_BYTES {
            return Err(WitError::BlobTooLarge {
                bytes: byte_len as usize,
                limit: MAX_CAS_HANDLE_BYTES as usize,
            });
        }
        Ok(Self {
            handle_id,
            digest,
            byte_len,
            read_only,
        })
    }
}

/// Four-state policy verdict returned by `sharbh:core/policy-gate@2.0.0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WitPolicyGateVerdict {
    Permit,
    RequireApproval,
    RequireDeclassification,
    Forbid,
}

impl WitPolicyGateVerdict {
    /// Returns `true` only when the host authorizes immediate execution without escalation.
    pub const fn is_permitted(self) -> bool {
        matches!(self, Self::Permit)
    }
}

// Exhaustive in both directions: a changed `policy-verdict` enum fails the build.
impl From<PolicyVerdict> for WitPolicyGateVerdict {
    fn from(verdict: PolicyVerdict) -> Self {
        match verdict {
            PolicyVerdict::Permit => Self::Permit,
            PolicyVerdict::RequireApproval => Self::RequireApproval,
            PolicyVerdict::RequireDeclassification => Self::RequireDeclassification,
            PolicyVerdict::Forbid => Self::Forbid,
        }
    }
}

impl From<WitPolicyGateVerdict> for PolicyVerdict {
    fn from(verdict: WitPolicyGateVerdict) -> Self {
        match verdict {
            WitPolicyGateVerdict::Permit => Self::Permit,
            WitPolicyGateVerdict::RequireApproval => Self::RequireApproval,
            WitPolicyGateVerdict::RequireDeclassification => Self::RequireDeclassification,
            WitPolicyGateVerdict::Forbid => Self::Forbid,
        }
    }
}

/// Supported WASI Component Model interface version tracks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WasiWorldVersion {
    /// WASI Preview 2 (`0.2.x`).
    Preview2,
    /// WASI Preview 3 (`0.3.x`, preferred default).
    Preview3,
}

const DENIED_AMBIENT_WASI_PREFIXES: &[&str] = &[
    "wasi:filesystem/",
    "wasi:sockets/",
    "wasi:http/",
    "wasi:cli/environment@",
    "wasi:cli/exit@",
    "wasi:cli/run@",
];

/// Classifies a `wasi:<pkg>/<iface>@<semver>` identifier into `Preview2` or `Preview3`,
/// permanently rejecting ambient host capabilities across both version tracks.
pub fn classify_wasi_interface_version(interface_id: &str) -> Result<WasiWorldVersion, WitError> {
    let iface = WitInterfaceId::parse(interface_id)?;
    let raw = iface.as_str();
    if !raw.starts_with("wasi:") {
        return Err(WitError::InvalidInterfaceId(format!(
            "interface '{raw}' is not in the 'wasi:' namespace"
        )));
    }
    for prefix in DENIED_AMBIENT_WASI_PREFIXES {
        if raw.starts_with(prefix) {
            return Err(WitError::UndeclaredCapability(format!(
                "ambient host interface '{raw}' is permanently denied"
            )));
        }
    }
    let Some((_, version)) = raw.rsplit_once('@') else {
        return Err(WitError::InvalidInterfaceId(format!(
            "WASI interface '{raw}' is missing @version suffix"
        )));
    };
    let mut parts = version.split('.');
    let major = parts.next();
    let minor = parts.next();
    let patch = parts.next();
    let extra = parts.next();
    if extra.is_some()
        || !patch.is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(WitError::InvalidInterfaceId(format!(
            "WASI interface '{raw}' has invalid version '{version}'"
        )));
    }
    match (major, minor) {
        (Some("0"), Some("3")) => Ok(WasiWorldVersion::Preview3),
        (Some("0"), Some("2")) => Ok(WasiWorldVersion::Preview2),
        _ => Err(WitError::InvalidInterfaceId(format!(
            "unsupported WASI version '{version}' in '{raw}'"
        ))),
    }
}

/// Selects the preferred WASI world version, favoring `Preview3` over `Preview2`.
pub fn negotiate_wasi_world_version(
    requested: &[WasiWorldVersion],
) -> Result<WasiWorldVersion, WitError> {
    if requested.is_empty() {
        return Err(WitError::InvalidManifest(
            "at least one WASI world version must be offered".to_owned(),
        ));
    }
    if requested.contains(&WasiWorldVersion::Preview3) {
        Ok(WasiWorldVersion::Preview3)
    } else {
        Ok(WasiWorldVersion::Preview2)
    }
}

/// Modular least-privilege `sharbh:core@2.0.0` WASI plugin worlds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WasiPluginWorldKind {
    UiSlotProvider,
    ToolProvider,
    HookObserver,
    CodemodeRunner,
    OutlinerExtension,
}

const WASI_MONOTONIC_CLOCK: &str = "wasi:clocks/monotonic-clock@0.3.0";

/// Appends the one ambient WASI import to the generated world imports.
const fn with_clock<const N: usize>(imports: &[&'static str]) -> [&'static str; N] {
    let mut out = [WASI_MONOTONIC_CLOCK; N];
    let mut index = 0;
    while index < imports.len() {
        out[index] = imports[index];
        index += 1;
    }
    out
}

macro_rules! world_allowlist {
    ($name:ident, $world:ident) => {
        const $name: &[&str] =
            &with_clock::<{ worlds::$world::IMPORTS.len() + 1 }>(worlds::$world::IMPORTS);
    };
}

world_allowlist!(UI_SLOT_PROVIDER_IFACES, ui_slot_provider);
world_allowlist!(TOOL_PROVIDER_IFACES, tool_provider);
world_allowlist!(HOOK_OBSERVER_IFACES, hook_observer);
world_allowlist!(CODEMODE_RUNNER_IFACES, codemode_runner);
world_allowlist!(OUTLINER_EXTENSION_IFACES, outliner_extension);

impl WasiPluginWorldKind {
    /// Parses a canonical `sharbh:core/<world>@2.0.0` world identifier.
    pub fn parse(raw: &str) -> Result<Self, WitError> {
        match raw {
            worlds::ui_slot_provider::WORLD_ID => Ok(Self::UiSlotProvider),
            worlds::tool_provider::WORLD_ID => Ok(Self::ToolProvider),
            worlds::hook_observer::WORLD_ID => Ok(Self::HookObserver),
            worlds::codemode_runner::WORLD_ID => Ok(Self::CodemodeRunner),
            worlds::outliner_extension::WORLD_ID => Ok(Self::OutlinerExtension),
            other => Err(WitError::InvalidInterfaceId(format!(
                "unknown sharbh:core@2.0.0 plugin world '{other}'"
            ))),
        }
    }

    /// Returns the canonical `sharbh:core/<world>@2.0.0` string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UiSlotProvider => worlds::ui_slot_provider::WORLD_ID,
            Self::ToolProvider => worlds::tool_provider::WORLD_ID,
            Self::HookObserver => worlds::hook_observer::WORLD_ID,
            Self::CodemodeRunner => worlds::codemode_runner::WORLD_ID,
            Self::OutlinerExtension => worlds::outliner_extension::WORLD_ID,
        }
    }

    /// Returns the exact allowlist of host interfaces importable by this world.
    pub const fn allowed_interfaces(self) -> &'static [&'static str] {
        match self {
            Self::UiSlotProvider => UI_SLOT_PROVIDER_IFACES,
            Self::ToolProvider => TOOL_PROVIDER_IFACES,
            Self::HookObserver => HOOK_OBSERVER_IFACES,
            Self::CodemodeRunner => CODEMODE_RUNNER_IFACES,
            Self::OutlinerExtension => OUTLINER_EXTENSION_IFACES,
        }
    }
}

fn is_lower_sha256_hex(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Validates a Hub [`WasiCapabilityProof`] against its modular `sharbh:core@2.0.0` world
/// and hard runtime ceilings.
pub fn validate_wasi_capability_proof(
    proof: &WasiCapabilityProof,
) -> Result<(WasiPluginWorldKind, WitCapabilitySet), WitError> {
    let world = WasiPluginWorldKind::parse(&proof.wit_world)?;

    if !is_lower_sha256_hex(&proof.cedar_policy_sha256) {
        return Err(WitError::InvalidManifest(
            "cedar_policy_sha256 must be 64 lowercase hexadecimal characters".to_owned(),
        ));
    }
    if proof.cedar_policy_sha256.bytes().all(|b| b == b'0') {
        return Err(WitError::InvalidManifest(
            "cedar_policy_sha256 must not be all-zero".to_owned(),
        ));
    }

    if proof.max_fuel_budget == 0 || proof.max_fuel_budget > HUB_WASI_HARD_MAX_FUEL_BUDGET {
        return Err(WitError::InvalidManifest(format!(
            "max_fuel_budget {} must be in 1..={HUB_WASI_HARD_MAX_FUEL_BUDGET}",
            proof.max_fuel_budget
        )));
    }
    if proof.max_linear_memory_bytes == 0
        || proof.max_linear_memory_bytes > HUB_WASI_HARD_MAX_LINEAR_MEMORY_BYTES
    {
        return Err(WitError::InvalidManifest(format!(
            "max_linear_memory_bytes {} must be in 1..={HUB_WASI_HARD_MAX_LINEAR_MEMORY_BYTES}",
            proof.max_linear_memory_bytes
        )));
    }
    if proof.max_wall_timeout_ms == 0
        || proof.max_wall_timeout_ms > HUB_WASI_HARD_MAX_WALL_TIMEOUT_MS
    {
        return Err(WitError::InvalidManifest(format!(
            "max_wall_timeout_ms {} must be in 1..={HUB_WASI_HARD_MAX_WALL_TIMEOUT_MS}",
            proof.max_wall_timeout_ms
        )));
    }
    if proof.max_table_elements == 0 || proof.max_table_elements > HUB_WASI_HARD_MAX_TABLE_ELEMENTS
    {
        return Err(WitError::InvalidManifest(format!(
            "max_table_elements {} must be in 1..={HUB_WASI_HARD_MAX_TABLE_ELEMENTS}",
            proof.max_table_elements
        )));
    }

    if proof.declared_capabilities.len() > HUB_WASI_MAX_CAPABILITIES {
        return Err(WitError::InvalidManifest(format!(
            "declared_capabilities count {} exceeds {HUB_WASI_MAX_CAPABILITIES}",
            proof.declared_capabilities.len()
        )));
    }

    let allowed = world.allowed_interfaces();
    let mut seen = BTreeSet::new();
    let mut caps = Vec::with_capacity(proof.declared_capabilities.len());

    for raw in &proof.declared_capabilities {
        let iface = WitInterfaceId::parse(raw)?;
        if !seen.insert(iface.as_str().to_owned()) {
            return Err(WitError::InvalidManifest(format!(
                "duplicate capability '{}' in WasiCapabilityProof",
                iface.as_str()
            )));
        }
        if !allowed.contains(&iface.as_str()) {
            return Err(WitError::UndeclaredCapability(format!(
                "interface '{}' is not permitted in world '{}'",
                iface.as_str(),
                world.as_str()
            )));
        }
        caps.push(WitCapability::Custom(iface));
    }

    let cap_set = WitCapabilitySet::from_declared(caps)?;
    Ok((world, cap_set))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SHARBH_CORE_V2_WIT;

    fn sample_proof(world: &str, caps: Vec<&str>) -> WasiCapabilityProof {
        WasiCapabilityProof {
            wit_world: world.to_owned(),
            declared_capabilities: caps.into_iter().map(str::to_owned).collect(),
            cedar_policy_sha256: "a".repeat(64),
            max_fuel_budget: 1_000_000,
            max_linear_memory_bytes: 16 * 1024 * 1024,
            max_wall_timeout_ms: 5_000,
            max_table_elements: 1_024,
        }
    }

    #[test]
    fn embedded_v2_wit_contains_expected_contracts() {
        for needle in [
            "package sharbh:core@2.0.0;",
            "resource cas-handle",
            "enum policy-verdict",
            "require-declassification",
            "world ui-slot-provider",
            "world tool-provider",
            "world hook-observer",
            "world codemode-runner",
            "interface outliner-host",
            "world outliner-extension",
        ] {
            assert!(
                SHARBH_CORE_V2_WIT.contains(needle),
                "missing '{needle}' in SHARBH_CORE_V2_WIT"
            );
        }
    }

    #[test]
    fn validates_all_four_modular_worlds() -> Result<(), WitError> {
        let cases = [
            (
                "sharbh:core/ui-slot-provider@2.0.0",
                WasiPluginWorldKind::UiSlotProvider,
                vec![
                    "sharbh:core/cas-store@2.0.0",
                    "sharbh:core/policy-gate@2.0.0",
                    "sharbh:core/ui-slot-host@2.0.0",
                ],
            ),
            (
                "sharbh:core/tool-provider@2.0.0",
                WasiPluginWorldKind::ToolProvider,
                vec![
                    "sharbh:core/cas-store@2.0.0",
                    "sharbh:core/policy-gate@2.0.0",
                    "sharbh:core/tool-host@2.0.0",
                    "sharbh:core/event-stream@2.0.0",
                ],
            ),
            (
                "sharbh:core/hook-observer@2.0.0",
                WasiPluginWorldKind::HookObserver,
                vec![
                    "sharbh:core/policy-gate@2.0.0",
                    "sharbh:core/event-stream@2.0.0",
                ],
            ),
            (
                "sharbh:core/codemode-runner@2.0.0",
                WasiPluginWorldKind::CodemodeRunner,
                vec![
                    "sharbh:core/policy-gate@2.0.0",
                    "sharbh:core/tool-host@2.0.0",
                    "wasi:clocks/monotonic-clock@0.3.0",
                ],
            ),
            (
                "sharbh:core/outliner-extension@2.0.0",
                WasiPluginWorldKind::OutlinerExtension,
                vec![
                    "sharbh:core/cas-store@2.0.0",
                    "sharbh:core/policy-gate@2.0.0",
                    "sharbh:core/outliner-host@2.0.0",
                    "sharbh:core/event-stream@2.0.0",
                ],
            ),
        ];

        for (world_str, expected_kind, caps) in cases {
            let proof = sample_proof(world_str, caps.clone());
            let (kind, set) = validate_wasi_capability_proof(&proof)?;
            assert_eq!(kind, expected_kind);
            assert_eq!(kind.as_str(), world_str);
            assert_eq!(set.len(), caps.len());
        }
        Ok(())
    }

    #[test]
    fn rejects_cross_world_escalation_duplicates_and_bad_bounds() {
        // Cross-world escalation: ui-slot-provider cannot request tool-host.
        let esc = sample_proof(
            "sharbh:core/ui-slot-provider@2.0.0",
            vec!["sharbh:core/tool-host@2.0.0"],
        );
        assert!(matches!(
            validate_wasi_capability_proof(&esc),
            Err(WitError::UndeclaredCapability(_))
        ));

        // Direct filesystem import is permanently denied inside outliner-extension.
        let fs_esc = sample_proof(
            "sharbh:core/outliner-extension@2.0.0",
            vec!["wasi:filesystem/types@0.3.0"],
        );
        assert!(matches!(
            validate_wasi_capability_proof(&fs_esc),
            Err(WitError::UndeclaredCapability(_))
        ));

        // Unknown world.
        let unknown = sample_proof("sharbh:core/root-shell@2.0.0", vec![]);
        assert!(matches!(
            validate_wasi_capability_proof(&unknown),
            Err(WitError::InvalidInterfaceId(_))
        ));

        // Duplicate capability.
        let dup = sample_proof(
            "sharbh:core/hook-observer@2.0.0",
            vec![
                "sharbh:core/event-stream@2.0.0",
                "sharbh:core/event-stream@2.0.0",
            ],
        );
        assert!(matches!(
            validate_wasi_capability_proof(&dup),
            Err(WitError::InvalidManifest(_))
        ));

        // Invalid policy SHA-256.
        let mut bad_hex = sample_proof("sharbh:core/hook-observer@2.0.0", vec![]);
        bad_hex.cedar_policy_sha256 = "A".repeat(64);
        assert!(validate_wasi_capability_proof(&bad_hex).is_err());

        // Zero and over-limit bounds.
        let mut p = sample_proof("sharbh:core/hook-observer@2.0.0", vec![]);
        p.max_fuel_budget = 0;
        assert!(validate_wasi_capability_proof(&p).is_err());
        p.max_fuel_budget = HUB_WASI_HARD_MAX_FUEL_BUDGET + 1;
        assert!(validate_wasi_capability_proof(&p).is_err());
        p.max_fuel_budget = 100;
        p.max_linear_memory_bytes = HUB_WASI_HARD_MAX_LINEAR_MEMORY_BYTES + 1;
        assert!(validate_wasi_capability_proof(&p).is_err());
        p.max_linear_memory_bytes = 65_536;
        p.max_wall_timeout_ms = 0;
        assert!(validate_wasi_capability_proof(&p).is_err());
        p.max_wall_timeout_ms = HUB_WASI_HARD_MAX_WALL_TIMEOUT_MS + 1;
        assert!(validate_wasi_capability_proof(&p).is_err());
        p.max_wall_timeout_ms = 1000;
        p.max_table_elements = 0;
        assert!(validate_wasi_capability_proof(&p).is_err());
        p.max_table_elements = HUB_WASI_HARD_MAX_TABLE_ELEMENTS + 1;
        assert!(validate_wasi_capability_proof(&p).is_err());
    }

    #[test]
    fn enforces_opaque_cas_handle_and_verdict_semantics() -> Result<(), WitError> {
        let digest = [0x42; 32];
        let handle = OpaqueCasHandle::new(1, digest, MAX_CAS_HANDLE_BYTES, true)?;
        assert!(handle.read_only);
        assert_eq!(handle.byte_len, MAX_CAS_HANDLE_BYTES);
        assert!(OpaqueCasHandle::new(0, digest, 10, true).is_err());
        assert!(matches!(
            OpaqueCasHandle::new(2, digest, MAX_CAS_HANDLE_BYTES + 1, false),
            Err(WitError::BlobTooLarge { .. })
        ));

        assert!(WitPolicyGateVerdict::Permit.is_permitted());
        assert!(!WitPolicyGateVerdict::RequireApproval.is_permitted());
        assert!(!WitPolicyGateVerdict::RequireDeclassification.is_permitted());
        assert!(!WitPolicyGateVerdict::Forbid.is_permitted());
        Ok(())
    }

    #[test]
    fn rejects_zero_digests_and_validates_opaque_cas_handle_serde()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut zero_policy = sample_proof("sharbh:core/hook-observer@2.0.0", vec![]);
        zero_policy.cedar_policy_sha256 = "0".repeat(64);
        assert!(matches!(
            validate_wasi_capability_proof(&zero_policy),
            Err(WitError::InvalidManifest(_))
        ));

        assert!(matches!(
            OpaqueCasHandle::new(1, [0u8; 32], 16, true),
            Err(WitError::InvalidManifest(_))
        ));

        let valid = OpaqueCasHandle::new(7, [0xAB; 32], 128, true)?;
        let json = serde_json::to_string(&valid)?;
        let decoded: OpaqueCasHandle = serde_json::from_str(&json)?;
        assert_eq!(decoded, valid);

        let bad_zero_id = format!(
            r#"{{"handle_id":0,"digest":{},"byte_len":16,"read_only":true}}"#,
            serde_json::to_string(&[0xABu8; 32])?
        );
        assert!(serde_json::from_str::<OpaqueCasHandle>(&bad_zero_id).is_err());

        let bad_zero_digest = format!(
            r#"{{"handle_id":1,"digest":{},"byte_len":16,"read_only":true}}"#,
            serde_json::to_string(&[0u8; 32])?
        );
        assert!(serde_json::from_str::<OpaqueCasHandle>(&bad_zero_digest).is_err());

        let bad_oversize = format!(
            r#"{{"handle_id":1,"digest":{},"byte_len":{},"read_only":true}}"#,
            serde_json::to_string(&[0xABu8; 32])?,
            MAX_CAS_HANDLE_BYTES + 1
        );
        assert!(serde_json::from_str::<OpaqueCasHandle>(&bad_oversize).is_err());
        Ok(())
    }

    #[test]
    fn classifies_and_negotiates_wasi_preview2_and_preview3() -> Result<(), WitError> {
        assert_eq!(
            classify_wasi_interface_version("wasi:clocks/monotonic-clock@0.3.0")?,
            WasiWorldVersion::Preview3
        );
        assert_eq!(
            classify_wasi_interface_version("wasi:clocks/monotonic-clock@0.2.3")?,
            WasiWorldVersion::Preview2
        );
        assert!(classify_wasi_interface_version("wasi:clocks/monotonic-clock@0.1.0").is_err());
        assert!(classify_wasi_interface_version("sharbh:core/policy-gate@2.0.0").is_err());

        for denied in [
            "wasi:filesystem/types@0.2.0",
            "wasi:filesystem/types@0.3.0",
            "wasi:sockets/tcp@0.3.0",
            "wasi:http/outgoing-handler@0.2.2",
            "wasi:http/outgoing-handler@0.3.0",
            "wasi:cli/environment@0.3.0",
        ] {
            assert!(matches!(
                classify_wasi_interface_version(denied),
                Err(WitError::UndeclaredCapability(_))
            ));
        }

        assert_eq!(
            negotiate_wasi_world_version(&[
                WasiWorldVersion::Preview2,
                WasiWorldVersion::Preview3,
            ])?,
            WasiWorldVersion::Preview3
        );
        assert_eq!(
            negotiate_wasi_world_version(&[WasiWorldVersion::Preview2])?,
            WasiWorldVersion::Preview2
        );
        assert!(negotiate_wasi_world_version(&[]).is_err());
        Ok(())
    }
}
