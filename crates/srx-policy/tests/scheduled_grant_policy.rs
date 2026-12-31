//! External Tier 1 tests for `ExecuteScheduledAutomation` invariants (`inv-sched-1..5`, `ADR-0046`).

use ed25519_dalek::SigningKey;
use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, CedarPolicyEngine, EgressTier, PolicyContext, PolicyError,
    PolicyRequest, PolicyVerdict, SandboxTier, ScheduledGrantPolicyContext, SessionId, SurfaceKind,
    TrustRank,
};

fn base_req(action: &str, principal_type: &str, egress_tier: EgressTier) -> PolicyRequest {
    PolicyRequest {
        principal_type: principal_type.to_owned(),
        principal_id: "actor-1".to_owned(),
        action: action.to_owned(),
        resource_type: "Repo".to_owned(),
        resource_id: "repo-1".to_owned(),
        context: PolicyContext {
            session_id: SessionId([1u8; 16]),
            autonomy_mode: AutonomyMode::SupervisedWave,
            sandbox_tier: SandboxTier::Tier2OsSandbox,
            egress_tier,
            agent_mode: AgentMode::Build,
            tainted_by_untrusted_read: false,
            action_consumes_tainted_input: false,
            source_trust_rank: TrustRank::OperatorSigned,
            action_risk: ActionRisk::LocalStateWrite,
            target_is_pinned_llm_provider: false,
            has_verified_tier3_override: false,
            human_approved: true,
            hardware_biometric_verified: false,
            voice_confirmed: false,
            pinned_allowlist_match: true,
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
        },
    }
}

fn engine() -> Result<CedarPolicyEngine, PolicyError> {
    let sk = SigningKey::from_bytes(&[9u8; 32]);
    CedarPolicyEngine::new(sk.verifying_key().to_bytes())
}

#[test]
fn inv_sched_1_through_5_forbid_and_valid_grant_permits() -> Result<(), PolicyError> {
    let eng = engine()?;
    let now = 1_700_000_000_000_000_000i64;
    let valid = ScheduledGrantPolicyContext {
        valid: true,
        revoked: false,
        budget_ok: true,
        airgap_safe: true,
    };

    let ok = eng.evaluate_with_scheduled_grant_attrs(
        &base_req(
            "ExecuteScheduledAutomation",
            "Worker",
            EgressTier::AirgapLocal,
        ),
        &valid,
        now,
    )?;
    assert_eq!(ok.verdict, PolicyVerdict::Permit);

    let mut bad1 = valid.clone();
    bad1.valid = false;
    let d1 = eng.evaluate_with_scheduled_grant_attrs(
        &base_req(
            "ExecuteScheduledAutomation",
            "Worker",
            EgressTier::AirgapLocal,
        ),
        &bad1,
        now,
    )?;
    assert_eq!(
        d1.verdict,
        PolicyVerdict::Forbid {
            rule_id: "inv-sched-1-invalid-grant".to_owned()
        }
    );

    let mut bad2 = valid.clone();
    bad2.revoked = true;
    let d2 = eng.evaluate_with_scheduled_grant_attrs(
        &base_req(
            "ExecuteScheduledAutomation",
            "Worker",
            EgressTier::AirgapLocal,
        ),
        &bad2,
        now,
    )?;
    assert_eq!(
        d2.verdict,
        PolicyVerdict::Forbid {
            rule_id: "inv-sched-2-revoked-grant".to_owned()
        }
    );

    let mut bad3 = valid.clone();
    bad3.budget_ok = false;
    let d3 = eng.evaluate_with_scheduled_grant_attrs(
        &base_req(
            "ExecuteScheduledAutomation",
            "Worker",
            EgressTier::AirgapLocal,
        ),
        &bad3,
        now,
    )?;
    assert_eq!(
        d3.verdict,
        PolicyVerdict::Forbid {
            rule_id: "inv-sched-3-budget-exhausted".to_owned()
        }
    );

    let mut bad4 = valid.clone();
    bad4.airgap_safe = false;
    let d4 = eng.evaluate_with_scheduled_grant_attrs(
        &base_req(
            "ExecuteScheduledAutomation",
            "Worker",
            EgressTier::AirgapLocal,
        ),
        &bad4,
        now,
    )?;
    assert_eq!(
        d4.verdict,
        PolicyVerdict::Forbid {
            rule_id: "inv-sched-4-airgap-egress".to_owned()
        }
    );

    let mut voice_req = base_req(
        "ExecuteScheduledAutomation",
        "User",
        EgressTier::AirgapLocal,
    );
    voice_req.context.voice_confirmed = true;
    voice_req.context.hardware_biometric_verified = false;
    let d5 = eng.evaluate_with_scheduled_grant_attrs(&voice_req, &valid, now)?;
    assert_eq!(
        d5.verdict,
        PolicyVerdict::Forbid {
            rule_id: "inv-sched-5-voice-only-block".to_owned()
        }
    );

    voice_req.context.hardware_biometric_verified = true;
    let d5_ok = eng.evaluate_with_scheduled_grant_attrs(&voice_req, &valid, now)?;
    assert_eq!(d5_ok.verdict, PolicyVerdict::Permit);

    let default_deny = eng.evaluate_with_scheduled_grant_attrs(
        &base_req(
            "ExecuteScheduledAutomation",
            "Worker",
            EgressTier::AirgapLocal,
        ),
        &ScheduledGrantPolicyContext::default(),
        now,
    )?;
    assert!(matches!(default_deny.verdict, PolicyVerdict::Forbid { .. }));
    Ok(())
}

#[test]
fn inv_3e_stays_intact_on_dispatch_plan_task() -> Result<(), PolicyError> {
    let eng = engine()?;
    let now = 1_700_000_000_000_000_000i64;
    let valid = ScheduledGrantPolicyContext {
        valid: true,
        revoked: false,
        budget_ok: true,
        airgap_safe: true,
    };
    let d = eng.evaluate_with_scheduled_grant_attrs(
        &base_req("DispatchPlanTask", "Agent", EgressTier::AirgapLocal),
        &valid,
        now,
    )?;
    assert!(matches!(d.verdict, PolicyVerdict::Forbid { .. }));
    assert!(
        d.determining_policy_ids.iter().any(
            |id| id == "inv-3e-plan-dispatch-non-human" || id == "inv-3e-plan-dispatch-receipt"
        )
    );
    Ok(())
}
