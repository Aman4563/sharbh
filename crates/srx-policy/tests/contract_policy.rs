#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Policy tests for `RFC-B` cross-repo contract Cedar invariants (`inv-contract-1..4`).

use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, CedarPolicyEngine, ContractPolicyContext, EgressTier,
    PolicyContext, PolicyRequest, PolicyVerdict, SandboxTier, SessionId, TrustRank,
};
use srx_proto::SurfaceKind;

fn base_ctx(egress_tier: EgressTier) -> PolicyContext {
    PolicyContext {
        session_id: SessionId([0x01; 16]),
        autonomy_mode: AutonomyMode::SupervisedWave,
        sandbox_tier: SandboxTier::Tier2OsSandbox,
        egress_tier,
        agent_mode: AgentMode::Build,
        tainted_by_untrusted_read: false,
        action_consumes_tainted_input: false,
        target_is_pinned_llm_provider: false,
        source_trust_rank: TrustRank::OperatorSigned,
        action_risk: ActionRisk::LocalStateWrite,
        human_approved: true,
        hardware_biometric_verified: false,
        voice_confirmed: false,
        has_verified_tier3_override: false,
        pinned_allowlist_match: true,
        room_shared: false,
        scrubbed_clean: true,
        surface_kind: SurfaceKind::Cli,
        peer_role: String::new(),
        peer_verified: true,
        peer_revoked: false,
        target_url_scheme: None,
        target_url_host: None,
        target_url_path: None,
        expected_source_digest: None,
        declassification: None,
    }
}

fn req(
    principal_type: &str,
    principal_id: &str,
    action: &str,
    ctx: PolicyContext,
) -> PolicyRequest {
    PolicyRequest {
        principal_type: principal_type.to_owned(),
        principal_id: principal_id.to_owned(),
        action: action.to_owned(),
        resource_type: "Repo".to_owned(),
        resource_id: "sharbh".to_owned(),
        context: ctx,
    }
}

#[test]
fn contract_cedar_invariants_fail_closed() -> Result<(), Box<dyn std::error::Error>> {
    let engine = CedarPolicyEngine::new([0u8; 32])?;
    let ready_expand = ContractPolicyContext {
        skew_ok: true,
        revert_verified: true,
        stage: "Expand".to_owned(),
        human_confirmed: true,
    };

    // inv-contract-1: non-human principals denied Advance/Revert/Narrow.
    for principal in ["Agent", "Worker", "Plugin"] {
        for action in [
            "AdvanceContractBatch",
            "RevertContractBatch",
            "NarrowContractPrecondition",
        ] {
            let decision = engine.evaluate_with_contract_attrs(
                &req(principal, "id-1", action, base_ctx(EgressTier::AirgapLocal)),
                &ready_expand,
                1_000,
            )?;
            assert!(
                matches!(decision.verdict, PolicyVerdict::Forbid { .. }),
                "{principal} must be forbidden on {action}"
            );
        }
    }

    // inv-contract-2: read-only / kiosk peers denied all four actions.
    for (surface, role) in [
        (SurfaceKind::TvKiosk, "Member"),
        (SurfaceKind::Web, "KioskViewer"),
        (SurfaceKind::Mobile, "Observer"),
    ] {
        let mut ctx = base_ctx(EgressTier::InternetRelay);
        ctx.surface_kind = surface;
        ctx.peer_role = role.to_owned();
        for action in [
            "CreateContractBatch",
            "AdvanceContractBatch",
            "RevertContractBatch",
            "NarrowContractPrecondition",
        ] {
            let decision = engine.evaluate_with_contract_attrs(
                &req("Peer", "peer-ro", action, ctx.clone()),
                &ready_expand,
                1_000,
            )?;
            assert!(
                matches!(decision.verdict, PolicyVerdict::Forbid { .. }),
                "peer ({surface:?}, {role}) must be forbidden on {action}"
            );
        }
    }

    // inv-contract-3: AdvanceContractBatch denied without skew_ok, revert_verified, and human_confirmed.
    for bad in [
        ContractPolicyContext {
            skew_ok: false,
            ..ready_expand.clone()
        },
        ContractPolicyContext {
            revert_verified: false,
            ..ready_expand.clone()
        },
        ContractPolicyContext {
            human_confirmed: false,
            ..ready_expand.clone()
        },
    ] {
        let decision = engine.evaluate_with_contract_attrs(
            &req(
                "User",
                "sarvex",
                "AdvanceContractBatch",
                base_ctx(EgressTier::InternetRelay),
            ),
            &bad,
            1_000,
        )?;
        assert!(matches!(decision.verdict, PolicyVerdict::Forbid { .. }));
    }

    // inv-contract-4: AirgapLocal forbids Migrate and Contract advance, allows CreateContractBatch and Expand.
    let create_airgap = engine.evaluate_with_contract_attrs(
        &req(
            "User",
            "sarvex",
            "CreateContractBatch",
            base_ctx(EgressTier::AirgapLocal),
        ),
        &ContractPolicyContext::default(),
        1_000,
    )?;
    assert!(matches!(create_airgap.verdict, PolicyVerdict::Permit));

    let expand_airgap = engine.evaluate_with_contract_attrs(
        &req(
            "User",
            "sarvex",
            "AdvanceContractBatch",
            base_ctx(EgressTier::AirgapLocal),
        ),
        &ready_expand,
        1_000,
    )?;
    assert!(matches!(expand_airgap.verdict, PolicyVerdict::Permit));

    for stage in ["Migrate", "Contract"] {
        let ctx = ContractPolicyContext {
            stage: stage.to_owned(),
            ..ready_expand.clone()
        };
        let denied = engine.evaluate_with_contract_attrs(
            &req(
                "User",
                "sarvex",
                "AdvanceContractBatch",
                base_ctx(EgressTier::AirgapLocal),
            ),
            &ctx,
            1_000,
        )?;
        assert!(
            matches!(denied.verdict, PolicyVerdict::Forbid { .. }),
            "AirgapLocal must forbid {stage}"
        );

        let allowed = engine.evaluate_with_contract_attrs(
            &req(
                "User",
                "sarvex",
                "AdvanceContractBatch",
                base_ctx(EgressTier::InternetRelay),
            ),
            &ctx,
            1_000,
        )?;
        assert!(
            matches!(allowed.verdict, PolicyVerdict::Permit),
            "Standard egress must permit {stage}"
        );
    }
    Ok(())
}
