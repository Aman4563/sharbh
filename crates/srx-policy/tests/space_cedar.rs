#![forbid(unsafe_code)]

use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, CEDAR_BASELINE_POLICIES_SRC, CedarPolicyEngine,
    EgressTier, PolicyContext, PolicyRequest, PolicyVerdict, SandboxTier, SessionId,
    SpacePolicyContext, SurfaceKind, TrustRank, inspect_cedar_policies,
};

fn base_req(principal_type: &str, surface_kind: SurfaceKind, action: &str) -> PolicyRequest {
    PolicyRequest {
        principal_type: principal_type.to_owned(),
        principal_id: "peer-1".to_owned(),
        action: action.to_owned(),
        resource_type: "File".to_owned(),
        resource_id: "space-state.json".to_owned(),
        context: PolicyContext {
            session_id: SessionId([0x33u8; 16]),
            autonomy_mode: AutonomyMode::SupervisedWave,
            sandbox_tier: SandboxTier::Tier2OsSandbox,
            egress_tier: EgressTier::AirgapLocal,
            agent_mode: AgentMode::Build,
            tainted_by_untrusted_read: false,
            action_consumes_tainted_input: false,
            source_trust_rank: TrustRank::OperatorSigned,
            action_risk: ActionRisk::ReadOnly,
            target_is_pinned_llm_provider: false,
            has_verified_tier3_override: false,
            human_approved: true,
            hardware_biometric_verified: false,
            voice_confirmed: false,
            pinned_allowlist_match: false,
            room_shared: false,
            scrubbed_clean: true,
            surface_kind,
            peer_role: "Operator".to_owned(),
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
fn strict_schema_includes_space_invariants_18a_and_18b() {
    let metas = inspect_cedar_policies(CEDAR_BASELINE_POLICIES_SRC)
        .unwrap_or_else(|e| panic!("strict cedar validation failed: {e}"));
    for id in ["inv-18a-space-role-guard", "inv-18b-space-kiosk-deny"] {
        assert!(
            metas.iter().any(|m| m.id == id && m.is_forbid),
            "missing forbid rule {id}"
        );
    }
}

#[test]
fn inv_18a_and_18b_enforce_space_roles_and_deny_kiosk() {
    let engine = CedarPolicyEngine::new([0x21u8; 32]).unwrap_or_else(|e| panic!("cedar init: {e}"));

    for role in ["Operator", "Collaborator"] {
        let space = SpacePolicyContext {
            space_id: Some("space-alpha".to_owned()),
            member_role: Some(role.to_owned()),
            is_mutation: true,
        };
        let dec = engine
            .evaluate_with_space_attrs(
                &base_req("Peer", SurfaceKind::DesktopGui, "WriteFile"),
                &space,
                100,
            )
            .unwrap_or_else(|e| panic!("{role} mutation eval: {e}"));
        assert_eq!(dec.verdict, PolicyVerdict::Permit);
    }

    // Observer permits reads and forbids mutations.
    let observer_read = SpacePolicyContext {
        space_id: Some("space-alpha".to_owned()),
        member_role: Some("Observer".to_owned()),
        is_mutation: false,
    };
    let dec = engine
        .evaluate_with_space_attrs(
            &base_req("Peer", SurfaceKind::DesktopGui, "ReadFile"),
            &observer_read,
            100,
        )
        .unwrap_or_else(|e| panic!("observer read eval: {e}"));
    assert_eq!(dec.verdict, PolicyVerdict::Permit);

    let observer_write = SpacePolicyContext {
        is_mutation: true,
        ..observer_read
    };
    let dec = engine
        .evaluate_with_space_attrs(
            &base_req("Peer", SurfaceKind::DesktopGui, "WriteFile"),
            &observer_write,
            100,
        )
        .unwrap_or_else(|e| panic!("observer write eval: {e}"));
    assert_eq!(
        dec.verdict,
        PolicyVerdict::Forbid {
            rule_id: "inv-18a-space-role-guard".to_owned(),
        }
    );

    // KioskViewer role forbids both reads and mutations.
    for is_mutation in [false, true] {
        let kiosk = SpacePolicyContext {
            space_id: Some("space-alpha".to_owned()),
            member_role: Some("KioskViewer".to_owned()),
            is_mutation,
        };
        let dec = engine
            .evaluate_with_space_attrs(
                &base_req("Peer", SurfaceKind::DesktopGui, "ReadFile"),
                &kiosk,
                100,
            )
            .unwrap_or_else(|e| panic!("kiosk role eval: {e}"));
        assert!(
            matches!(dec.verdict, PolicyVerdict::Forbid { .. }),
            "expected forbid for KioskViewer (mutation={is_mutation})"
        );
        assert!(
            dec.determining_policy_ids
                .iter()
                .any(|id| id == "inv-18b-space-kiosk-deny"),
            "missing inv-18b-space-kiosk-deny in {:?}",
            dec.determining_policy_ids
        );
    }

    // TvKiosk surface forbids sensitive Space reads even if role claims Operator.
    let tv_space = SpacePolicyContext {
        space_id: Some("space-alpha".to_owned()),
        member_role: Some("Operator".to_owned()),
        is_mutation: false,
    };
    let dec = engine
        .evaluate_with_space_attrs(
            &base_req("Peer", SurfaceKind::TvKiosk, "ReadWallboard"),
            &tv_space,
            100,
        )
        .unwrap_or_else(|e| panic!("tv kiosk read eval: {e}"));
    assert_eq!(
        dec.verdict,
        PolicyVerdict::Forbid {
            rule_id: "inv-18b-space-kiosk-deny".to_owned(),
        }
    );

    // Invalid role and invalid space_id fail closed.
    let bad_role = SpacePolicyContext {
        space_id: Some("space-alpha".to_owned()),
        member_role: Some("SuperAdmin".to_owned()),
        is_mutation: false,
    };
    assert!(
        engine
            .evaluate_with_space_attrs(
                &base_req("Peer", SurfaceKind::DesktopGui, "ReadFile"),
                &bad_role,
                100,
            )
            .is_err()
    );
    let bad_id = SpacePolicyContext {
        space_id: Some("space\u{202E}bad".to_owned()),
        member_role: Some("Operator".to_owned()),
        is_mutation: false,
    };
    assert!(
        engine
            .evaluate_with_space_attrs(
                &base_req("Peer", SurfaceKind::DesktopGui, "ReadFile"),
                &bad_id,
                100,
            )
            .is_err()
    );
}
