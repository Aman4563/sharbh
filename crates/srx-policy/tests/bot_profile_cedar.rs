#![forbid(unsafe_code)]

use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, BotProfilePolicyContext, CEDAR_BASELINE_POLICIES_SRC,
    CedarPolicyEngine, EgressTier, PolicyContext, PolicyRequest, PolicyVerdict, SandboxTier,
    SessionId, SurfaceKind, TrustRank, inspect_cedar_policies,
};

fn base_req(scrubbed_clean: bool) -> PolicyRequest {
    PolicyRequest {
        principal_type: "Agent".to_owned(),
        principal_id: "bot-a".to_owned(),
        action: "ReadFile".to_owned(),
        resource_type: "File".to_owned(),
        resource_id: "notes.md".to_owned(),
        context: PolicyContext {
            session_id: SessionId([7u8; 16]),
            autonomy_mode: AutonomyMode::SupervisedWave,
            sandbox_tier: SandboxTier::Tier2OsSandbox,
            egress_tier: EgressTier::AirgapLocal,
            agent_mode: AgentMode::Build,
            tainted_by_untrusted_read: false,
            action_consumes_tainted_input: false,
            source_trust_rank: TrustRank::ToolOutput,
            action_risk: ActionRisk::ReadOnly,
            target_is_pinned_llm_provider: false,
            has_verified_tier3_override: false,
            human_approved: true,
            hardware_biometric_verified: false,
            voice_confirmed: false,
            pinned_allowlist_match: false,
            room_shared: false,
            scrubbed_clean,
            surface_kind: SurfaceKind::Cli,
            peer_role: "owner".to_owned(),
            peer_verified: true,
            peer_revoked: false,
            target_url_scheme: None,
            target_url_host: None,
            target_url_path: None,
            declassification: None,
            expected_source_digest: None,
        },
    }
}

#[test]
fn strict_schema_includes_bot_profile_isolation_rules() {
    let metas = inspect_cedar_policies(CEDAR_BASELINE_POLICIES_SRC)
        .unwrap_or_else(|e| panic!("strict cedar validation failed: {e}"));
    for id in [
        "inv-17a-profile-isolation",
        "inv-17b-profile-transfer-scrub",
    ] {
        assert!(
            metas.iter().any(|m| m.id == id && m.is_forbid),
            "missing forbid rule {id}"
        );
    }
}

#[test]
fn inv_17a_and_17b_isolate_profiles_without_changing_policy_context() {
    let engine = CedarPolicyEngine::new([19u8; 32]).unwrap_or_else(|e| panic!("cedar init: {e}"));

    // Same profile permits.
    let same = BotProfilePolicyContext {
        active_profile_slug: Some("client-a".to_owned()),
        target_profile_slug: Some("client-a".to_owned()),
        has_transfer_receipt: false,
    };
    let dec = engine
        .evaluate_with_bot_profile_attrs(&base_req(true), &same, 100)
        .unwrap_or_else(|e| panic!("same profile eval: {e}"));
    assert_eq!(dec.verdict, PolicyVerdict::Permit);

    // Cross-profile without receipt denies.
    let cross_no_rcpt = BotProfilePolicyContext {
        active_profile_slug: Some("client-a".to_owned()),
        target_profile_slug: Some("personal".to_owned()),
        has_transfer_receipt: false,
    };
    let dec = engine
        .evaluate_with_bot_profile_attrs(&base_req(true), &cross_no_rcpt, 100)
        .unwrap_or_else(|e| panic!("cross no receipt eval: {e}"));
    assert_eq!(
        dec.verdict,
        PolicyVerdict::Forbid {
            rule_id: "inv-17a-profile-isolation".to_owned(),
        }
    );

    // Cross-profile with receipt + clean scrub permits.
    let cross_rcpt = BotProfilePolicyContext {
        active_profile_slug: Some("client-a".to_owned()),
        target_profile_slug: Some("personal".to_owned()),
        has_transfer_receipt: true,
    };
    let dec = engine
        .evaluate_with_bot_profile_attrs(&base_req(true), &cross_rcpt, 100)
        .unwrap_or_else(|e| panic!("cross receipt clean eval: {e}"));
    assert_eq!(dec.verdict, PolicyVerdict::Permit);

    // Cross-profile with receipt + dirty scrub denies.
    let dec = engine
        .evaluate_with_bot_profile_attrs(&base_req(false), &cross_rcpt, 100)
        .unwrap_or_else(|e| panic!("cross receipt dirty eval: {e}"));
    assert_eq!(
        dec.verdict,
        PolicyVerdict::Forbid {
            rule_id: "inv-17b-profile-transfer-scrub".to_owned(),
        }
    );

    // Invalid profile slug fails closed.
    let bad = BotProfilePolicyContext {
        active_profile_slug: Some("../escape".to_owned()),
        target_profile_slug: Some("personal".to_owned()),
        has_transfer_receipt: false,
    };
    assert!(
        engine
            .evaluate_with_bot_profile_attrs(&base_req(true), &bad, 100)
            .is_err()
    );
}
