//! `0G` gate: host bindings for `sharbh:core` follow the WIT contracts in `wit/`.

#[path = "../codegen.rs"]
mod codegen;

use srx_wit::bindings::{v1, v2};
use srx_wit::{
    SHARBH_CORE_V2_WIT, SHARBH_CORE_WIT, WasiPluginWorldKind, WitCapability, WitPolicyGateVerdict,
};

const CHECKED_IN: &str = include_str!("../src/bindings.rs");

fn generate(v1_wit: &str, v2_wit: &str) -> Result<String, String> {
    codegen::generate(&[("sharbh-core.wit", v1_wit), ("sharbh-core-v2.wit", v2_wit)])
}

/// Applies one WIT edit and returns the regenerated bindings.
fn regenerate_with(from: &str, to: &str) -> Result<String, String> {
    assert!(SHARBH_CORE_V2_WIT.contains(from), "no '{from}' in the WIT");
    generate(SHARBH_CORE_WIT, &SHARBH_CORE_V2_WIT.replacen(from, to, 1))
}

#[test]
fn checked_in_bindings_match_the_wit() -> Result<(), String> {
    let expected = generate(SHARBH_CORE_WIT, SHARBH_CORE_V2_WIT)?;
    assert_eq!(CHECKED_IN.replace("\r\n", "\n"), expected);
    Ok(())
}

#[test]
fn every_contract_change_changes_the_bindings() -> Result<(), String> {
    for (from, to) in [
        ("forbid,", "forbid,\n        defer,"),
        ("max-bytes: u32", "max-bytes: u64"),
        ("check-action: func", "check-effect: func"),
        (
            "output-json: string,",
            "output-json: string,\n        ok: bool,",
        ),
        ("import ui-slot-host;", "import tool-host;"),
        (
            "export render-slot: func(slot-id: string",
            "export render-slot: func(slot: string",
        ),
        ("@2.0.0;", "@2.1.0;"),
    ] {
        assert_ne!(
            regenerate_with(from, to)?,
            CHECKED_IN,
            "'{from}' to '{to}' left the bindings unchanged"
        );
    }
    Ok(())
}

#[test]
fn unsupported_wit_constructs_fail_closed() {
    let result = regenerate_with(
        "enum policy-verdict {",
        "flags access { read, write }\n    enum policy-verdict {",
    );
    assert!(
        matches!(&result, Err(message) if message.contains("flags")),
        "{result:?}"
    );
}

#[test]
fn world_allowlists_come_from_the_generated_worlds() {
    use v2::worlds;
    for (kind, id, imports) in [
        (
            WasiPluginWorldKind::UiSlotProvider,
            worlds::ui_slot_provider::WORLD_ID,
            worlds::ui_slot_provider::IMPORTS,
        ),
        (
            WasiPluginWorldKind::ToolProvider,
            worlds::tool_provider::WORLD_ID,
            worlds::tool_provider::IMPORTS,
        ),
        (
            WasiPluginWorldKind::HookObserver,
            worlds::hook_observer::WORLD_ID,
            worlds::hook_observer::IMPORTS,
        ),
        (
            WasiPluginWorldKind::CodemodeRunner,
            worlds::codemode_runner::WORLD_ID,
            worlds::codemode_runner::IMPORTS,
        ),
        (
            WasiPluginWorldKind::OutlinerExtension,
            worlds::outliner_extension::WORLD_ID,
            worlds::outliner_extension::IMPORTS,
        ),
    ] {
        assert_eq!(kind.as_str(), id);
        let mut expected = imports.to_vec();
        expected.push("wasi:clocks/monotonic-clock@0.3.0");
        assert_eq!(kind.allowed_interfaces(), expected);
    }
}

#[test]
fn v1_capabilities_name_generated_interfaces() {
    assert_eq!(
        WitCapability::BlobRead.interface_id(),
        v1::blob_store::INTERFACE_ID
    );
    assert_eq!(
        WitCapability::EventEmit.interface_id(),
        v1::event_stream::INTERFACE_ID
    );
    assert_eq!(v1::blob_store::PUT_BLOB, "put-blob");
}

struct DenyAll;

impl v2::policy_gate::Host for DenyAll {
    fn check_action(
        &mut self,
        _action: String,
        _resource: String,
    ) -> Result<v2::policy_gate::PolicyVerdict, String> {
        Ok(v2::policy_gate::PolicyVerdict::Forbid)
    }
}

#[test]
fn generated_host_traits_and_verdicts_are_usable() -> Result<(), String> {
    use v2::policy_gate::Host;
    let verdict = DenyAll.check_action("run_tool".to_owned(), "x".to_owned())?;
    assert_eq!(
        WitPolicyGateVerdict::from(verdict),
        WitPolicyGateVerdict::Forbid
    );
    assert_eq!(
        v2::policy_gate::PolicyVerdict::from(WitPolicyGateVerdict::Permit),
        v2::policy_gate::PolicyVerdict::Permit
    );
    Ok(())
}
