#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Checkpoint `0F` release gate: `DarkFactory` autonomy is refused at the engine boundary (#1478).

use srx_policy::gate::{AgentPolicyGate, AgentToolPolicyInput};
use srx_policy::*;

const GATE_RULE: &str = "release-gate-0f-autonomy";

fn permissive_ctx(autonomy_mode: AutonomyMode, sandbox_tier: SandboxTier) -> PolicyContext {
    PolicyContext {
        session_id: SessionId([7u8; 16]),
        autonomy_mode,
        sandbox_tier,
        egress_tier: EgressTier::AirgapLocal,
        agent_mode: AgentMode::Build,
        tainted_by_untrusted_read: false,
        action_consumes_tainted_input: false,
        target_is_pinned_llm_provider: false,
        source_trust_rank: TrustRank::OperatorSigned,
        action_risk: ActionRisk::ReadOnly,
        human_approved: true,
        hardware_biometric_verified: true,
        voice_confirmed: false,
        // The strongest override a caller can claim must not lift the release gate.
        has_verified_tier3_override: true,
        pinned_allowlist_match: true,
        room_shared: false,
        scrubbed_clean: true,
        surface_kind: SurfaceKind::Cli,
        peer_role: "Operator".into(),
        peer_verified: true,
        peer_revoked: false,
        target_url_scheme: None,
        target_url_host: None,
        target_url_path: None,
        expected_source_digest: None,
        declassification: None,
    }
}

fn read_request(autonomy: AutonomyMode, sandbox: SandboxTier) -> PolicyRequest {
    PolicyRequest {
        principal_type: "Agent".into(),
        principal_id: "a1".into(),
        action: "ReadFile".into(),
        resource_type: "File".into(),
        resource_id: "src/lib.rs".into(),
        context: permissive_ctx(autonomy, sandbox),
    }
}

fn engine() -> CedarPolicyEngine {
    CedarPolicyEngine::new([0u8; 32]).unwrap_or_else(|e| panic!("engine: {e}"))
}

#[test]
fn dark_factory_is_forbidden_on_every_sandbox_tier() {
    let eng = engine();
    for sandbox in [
        SandboxTier::Tier1MicroVm,
        SandboxTier::Tier2OsSandbox,
        SandboxTier::Tier3WorktreeOnly,
    ] {
        let decision = eng
            .evaluate(&read_request(AutonomyMode::DarkFactory, sandbox), 10)
            .unwrap_or_else(|e| panic!("eval: {e}"));
        assert_eq!(
            decision.verdict,
            PolicyVerdict::Forbid {
                rule_id: GATE_RULE.to_owned()
            },
            "{sandbox:?}"
        );
        assert!(!decision.cedar_allow);
        assert!(decision.cedar_forbid);
        assert!(
            decision
                .determining_policy_ids
                .iter()
                .any(|id| id == GATE_RULE)
        );
        let reason = decision.deny_reason.unwrap_or_default();
        assert!(reason.contains("checkpoint 0F"), "reason: {reason}");
    }
}

#[test]
fn autonomy_up_to_supervised_wave_stays_permitted() {
    let eng = engine();
    for autonomy in [
        AutonomyMode::Manual,
        AutonomyMode::PairXp,
        AutonomyMode::SupervisedWave,
    ] {
        let decision = eng
            .evaluate(&read_request(autonomy, SandboxTier::Tier2OsSandbox), 10)
            .unwrap_or_else(|e| panic!("eval: {e}"));
        assert_eq!(decision.verdict, PolicyVerdict::Permit, "{autonomy:?}");
    }
}

#[test]
fn attribute_entry_points_apply_the_same_gate() {
    let eng = engine();
    let request = read_request(AutonomyMode::DarkFactory, SandboxTier::Tier1MicroVm);
    for decision in [
        eng.evaluate_with_blob_attrs(&request, true, 10),
        eng.evaluate_with_mesh(&request, &MeshPolicyContext::default(), 10),
        eng.evaluate_with_airgap_attrs(&request, AirgapEvalAttrs::default(), 10),
    ] {
        let decision = decision.unwrap_or_else(|e| panic!("eval: {e}"));
        assert_eq!(
            decision.verdict,
            PolicyVerdict::Forbid {
                rule_id: GATE_RULE.to_owned()
            }
        );
    }
}

#[test]
fn agent_tool_gate_refuses_dark_factory() {
    let eng = engine();
    let input = AgentToolPolicyInput {
        session_id: SessionId([7u8; 16]),
        principal_id: "a1".into(),
        autonomy_mode: AutonomyMode::DarkFactory,
        sandbox_tier: SandboxTier::Tier1MicroVm,
        egress_tier: EgressTier::AirgapLocal,
        agent_mode: AgentMode::Build,
        surface_kind: SurfaceKind::Cli,
        tool_name: "read_file".into(),
        server_id: None,
        resource_path: "src/lib.rs".into(),
        pinned_allowlist_match: false,
        tainted_by_untrusted_read: false,
        source_trust_rank: TrustRank::OperatorSigned,
        expected_source_digest: None,
        declassification: None,
        ptc_readonly_only: false,
        multi_origin_taint: false,
        human_approved: true,
        action_risk_override: None,
    };
    let decision = AgentPolicyGate::new(&eng)
        .evaluate_tool(&input, 10)
        .unwrap_or_else(|e| panic!("gate: {e}"));
    assert_eq!(
        decision.verdict,
        PolicyVerdict::Forbid {
            rule_id: GATE_RULE.to_owned()
        }
    );
}
