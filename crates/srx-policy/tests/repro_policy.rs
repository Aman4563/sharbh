#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Cedar policy invariant tests for `RFC-C1` (`@id("inv-repro-*")`).

use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, CedarPolicyEngine, EgressTier, PolicyContext,
    PolicyRequest, PolicyVerdict, ReproPolicyContext, SandboxTier, SessionId, SurfaceKind,
    TrustRank,
};

fn base_ctx() -> PolicyContext {
    PolicyContext {
        session_id: SessionId([0x01; 16]),
        autonomy_mode: AutonomyMode::SupervisedWave,
        sandbox_tier: SandboxTier::Tier2OsSandbox,
        egress_tier: EgressTier::AirgapLocal,
        agent_mode: AgentMode::Build,
        tainted_by_untrusted_read: false,
        action_consumes_tainted_input: false,
        source_trust_rank: TrustRank::VerifiedArtifact,
        target_is_pinned_llm_provider: false,
        action_risk: ActionRisk::LocalStateWrite,
        human_approved: false,
        hardware_biometric_verified: false,
        voice_confirmed: false,
        has_verified_tier3_override: false,
        pinned_allowlist_match: false,
        room_shared: false,
        scrubbed_clean: true,
        surface_kind: SurfaceKind::Cli,
        peer_role: String::new(),
        peer_verified: false,
        peer_revoked: false,
        target_url_scheme: None,
        target_url_host: None,
        target_url_path: None,
        expected_source_digest: None,
        declassification: None,
    }
}

fn req(principal_type: &str, action: &str, ctx: PolicyContext) -> PolicyRequest {
    PolicyRequest {
        principal_type: principal_type.to_owned(),
        principal_id: "actor-1".to_owned(),
        action: action.to_owned(),
        resource_type: "Repo".to_owned(),
        resource_id: "sharbh".to_owned(),
        context: ctx,
    }
}

#[test]
fn repro_cedar_invariants_fail_closed() -> Result<(), Box<dyn std::error::Error>> {
    let engine = CedarPolicyEngine::new([9u8; 32])?;

    // 1. Raw heap/DB dump forbidden.
    let dump_decision = engine.evaluate_with_repro_attrs(
        &req("User", "IngestReproBundle", base_ctx()),
        &ReproPolicyContext {
            trust_rank: 0,
            has_heap_dump: true,
            airgap_only: true,
            has_declass_receipt: false,
        },
        1_000,
    )?;
    assert!(matches!(
        dump_decision.verdict,
        PolicyVerdict::Forbid { .. }
    ));
    assert!(
        dump_decision
            .determining_policy_ids
            .iter()
            .any(|id| id == "inv-repro-forbid-raw-dump")
    );

    // 2. Non-airgap offline replay forbidden.
    let net_decision = engine.evaluate_with_repro_attrs(
        &req("User", "RunReproOffline", base_ctx()),
        &ReproPolicyContext {
            trust_rank: 0,
            has_heap_dump: false,
            airgap_only: false,
            has_declass_receipt: false,
        },
        1_000,
    )?;
    assert!(matches!(net_decision.verdict, PolicyVerdict::Forbid { .. }));

    // 3. Declassification blocked for Agent and when receipt missing.
    let agent_declass = engine.evaluate_with_repro_attrs(
        &req("Agent", "DeclassifyRepro", base_ctx()),
        &ReproPolicyContext {
            trust_rank: 0,
            has_heap_dump: false,
            airgap_only: true,
            has_declass_receipt: true,
        },
        1_000,
    )?;
    assert!(matches!(
        agent_declass.verdict,
        PolicyVerdict::Forbid { .. }
    ));

    let user_no_receipt = engine.evaluate_with_repro_attrs(
        &req("User", "DeclassifyRepro", base_ctx()),
        &ReproPolicyContext {
            trust_rank: 0,
            has_heap_dump: false,
            airgap_only: true,
            has_declass_receipt: false,
        },
        1_000,
    )?;
    assert!(matches!(
        user_no_receipt.verdict,
        PolicyVerdict::Forbid { .. }
    ));

    let user_with_receipt = engine.evaluate_with_repro_attrs(
        &req("User", "DeclassifyRepro", base_ctx()),
        &ReproPolicyContext {
            trust_rank: 0,
            has_heap_dump: false,
            airgap_only: true,
            has_declass_receipt: true,
        },
        1_000,
    )?;
    assert!(matches!(user_with_receipt.verdict, PolicyVerdict::Permit));

    // 4. Safe airgap offline run permitted for User.
    let ok_run = engine.evaluate_with_repro_attrs(
        &req("User", "RunReproOffline", base_ctx()),
        &ReproPolicyContext::default(),
        1_000,
    )?;
    assert!(matches!(ok_run.verdict, PolicyVerdict::Permit));

    // 5. Tainted exec quarantine triggers on trust_rank == 0, not sentinel -1.
    let tainted_exec = engine.evaluate_with_repro_attrs(
        &req("Agent", "ExecCommand", base_ctx()),
        &ReproPolicyContext {
            trust_rank: 0,
            has_heap_dump: false,
            airgap_only: true,
            has_declass_receipt: false,
        },
        1_000,
    )?;
    assert!(matches!(tainted_exec.verdict, PolicyVerdict::Forbid { .. }));
    assert!(
        tainted_exec
            .determining_policy_ids
            .iter()
            .any(|id| id == "inv-repro-tainted-exec")
    );

    let clean_exec = engine.evaluate_with_repro_attrs(
        &req("Agent", "ExecCommand", base_ctx()),
        &ReproPolicyContext::default(),
        1_000,
    )?;
    assert!(matches!(clean_exec.verdict, PolicyVerdict::Permit));

    // 6. Kiosk peer denied.
    let mut kiosk_ctx = base_ctx();
    kiosk_ctx.surface_kind = SurfaceKind::TvKiosk;
    kiosk_ctx.peer_role = "KioskViewer".to_owned();
    let kiosk_dec = engine.evaluate_with_repro_attrs(
        &req("Peer", "RunShadowReplay", kiosk_ctx),
        &ReproPolicyContext::default(),
        1_000,
    )?;
    assert!(matches!(kiosk_dec.verdict, PolicyVerdict::Forbid { .. }));
    Ok(())
}
