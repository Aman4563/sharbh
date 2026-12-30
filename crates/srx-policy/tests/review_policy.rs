#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Policy and protected-path tests for `RFC-A` (`B3-Review`, Phase A1).

use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, CedarPolicyEngine, EgressTier, PolicyContext,
    PolicyRequest, PolicyVerdict, ReviewPolicyContext, SandboxTier, SessionId, TrustRank,
    is_review_protected_path,
};
use srx_proto::SurfaceKind;

fn base_ctx() -> PolicyContext {
    PolicyContext {
        session_id: SessionId([0x01; 16]),
        autonomy_mode: AutonomyMode::SupervisedWave,
        sandbox_tier: SandboxTier::Tier2OsSandbox,
        egress_tier: EgressTier::AirgapLocal,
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
fn phase_a1_review_cedar_invariants_fail_closed() -> Result<(), Box<dyn std::error::Error>> {
    let engine = CedarPolicyEngine::new([0u8; 32])?;
    let review_ctx = ReviewPolicyContext {
        frozen: false,
        soak_passed: true,
        evidence_bucket: "Deterministic".to_owned(),
        graph_completeness: "Exact".to_owned(),
        automerge_opt_in: false,
    };

    // AutoMergeReview stays fail-closed when automerge_opt_in is false (default).
    let auto_merge = engine.evaluate_with_review_attrs(
        &req("User", "sarvex", "AutoMergeReview", base_ctx()),
        &review_ctx,
        1_000,
    )?;
    assert!(matches!(auto_merge.verdict, PolicyVerdict::Forbid { .. }));

    // Non-human principals cannot decide, break-glass, or freeze.
    for principal in ["Agent", "Worker", "Plugin"] {
        for action in ["DecideReview", "BreakGlassReview", "FreezeAutoclear"] {
            let decision = engine.evaluate_with_review_attrs(
                &req(principal, "id-1", action, base_ctx()),
                &review_ctx,
                1_000,
            )?;
            assert!(
                matches!(decision.verdict, PolicyVerdict::Forbid { .. }),
                "{principal} should be forbidden on {action}"
            );
        }
    }

    // Read-only and kiosk peers cannot mutate review state or freeze.
    for (surface, role) in [
        (SurfaceKind::TvKiosk, "Operator"),
        (SurfaceKind::Web, "KioskViewer"),
        (SurfaceKind::Web, "Observer"),
    ] {
        let mut ctx = base_ctx();
        ctx.surface_kind = surface;
        ctx.peer_role = role.to_owned();
        for action in ["DecideReview", "BreakGlassReview", "FreezeAutoclear"] {
            let decision = engine.evaluate_with_review_attrs(
                &req("Peer", "peer-1", action, ctx.clone()),
                &review_ctx,
                1_000,
            )?;
            assert!(
                matches!(decision.verdict, PolicyVerdict::Forbid { .. }),
                "peer ({surface:?}, {role:?}) should be forbidden on {action}"
            );
        }
    }

    // Human User is permitted on DecideReview and FreezeAutoclear.
    for action in ["DecideReview", "FreezeAutoclear"] {
        let decision = engine.evaluate_with_review_attrs(
            &req("User", "sarvex", action, base_ctx()),
            &review_ctx,
            1_000,
        )?;
        assert_eq!(decision.verdict, PolicyVerdict::Permit);
    }
    Ok(())
}

#[test]
fn review_protected_path_covers_security_crates_and_ddl() {
    assert!(is_review_protected_path("Cargo.toml"));
    assert!(is_review_protected_path("Cargo.lock"));
    assert!(is_review_protected_path("crates/srx-store/src/ddl.rs"));
    assert!(is_review_protected_path("crates/srx-policy/src/engine.rs"));
    assert!(is_review_protected_path("crates/srxd/src/review.rs"));
    assert!(is_review_protected_path("crates/srx-verify/src/lanes.rs"));
    assert!(is_review_protected_path("crates/srx-web/src/server.rs"));
    assert!(is_review_protected_path("services/auth/token.rs"));
    assert!(is_review_protected_path("db/migrations/001.sql"));
    assert!(!is_review_protected_path("docs/readme.md"));
    assert!(!is_review_protected_path("crates/srx-tui/src/theme.rs"));
}

#[test]
fn phase_a2_automerge_operatorsigned_opt_in_allowlist() -> Result<(), Box<dyn std::error::Error>> {
    let engine = CedarPolicyEngine::new([0u8; 32])?;
    let all_ok = ReviewPolicyContext {
        frozen: false,
        soak_passed: true,
        evidence_bucket: "Deterministic".to_owned(),
        graph_completeness: "Exact".to_owned(),
        automerge_opt_in: true,
    };

    // Permitted when all 6 conditions hold.
    let permitted = engine.evaluate_with_review_attrs(
        &req("User", "sarvex", "AutoMergeReview", base_ctx()),
        &all_ok,
        1_000,
    )?;
    assert_eq!(permitted.verdict, PolicyVerdict::Permit);

    // Forbidden when opt-in is false (default).
    let mut no_opt_in = all_ok.clone();
    no_opt_in.automerge_opt_in = false;
    assert!(matches!(
        engine
            .evaluate_with_review_attrs(
                &req("User", "sarvex", "AutoMergeReview", base_ctx()),
                &no_opt_in,
                1_000,
            )?
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));

    // Forbidden when frozen.
    let mut frozen = all_ok.clone();
    frozen.frozen = true;
    assert!(matches!(
        engine
            .evaluate_with_review_attrs(
                &req("User", "sarvex", "AutoMergeReview", base_ctx()),
                &frozen,
                1_000,
            )?
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));

    // Forbidden when soak has not passed.
    let mut unsoaked = all_ok.clone();
    unsoaked.soak_passed = false;
    assert!(matches!(
        engine
            .evaluate_with_review_attrs(
                &req("User", "sarvex", "AutoMergeReview", base_ctx()),
                &unsoaked,
                1_000,
            )?
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));

    // Forbidden when evidence bucket is not Deterministic.
    let mut nondet = all_ok.clone();
    nondet.evidence_bucket = "NonDeterministic".to_owned();
    assert!(matches!(
        engine
            .evaluate_with_review_attrs(
                &req("User", "sarvex", "AutoMergeReview", base_ctx()),
                &nondet,
                1_000,
            )?
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));

    // Forbidden when graph completeness is not Exact.
    let mut partial = all_ok.clone();
    partial.graph_completeness = "Partial".to_owned();
    assert!(matches!(
        engine
            .evaluate_with_review_attrs(
                &req("User", "sarvex", "AutoMergeReview", base_ctx()),
                &partial,
                1_000,
            )?
            .verdict,
        PolicyVerdict::Forbid { .. }
    ));

    // Forbidden when sourceTrustRank is below OperatorSigned.
    for rank in [
        TrustRank::UntrustedExternal,
        TrustRank::RepoUnverified,
        TrustRank::ToolOutput,
        TrustRank::VerifiedArtifact,
    ] {
        let mut ctx = base_ctx();
        ctx.source_trust_rank = rank;
        assert!(
            matches!(
                engine
                    .evaluate_with_review_attrs(
                        &req("User", "sarvex", "AutoMergeReview", ctx),
                        &all_ok,
                        1_000,
                    )?
                    .verdict,
                PolicyVerdict::Forbid { .. }
            ),
            "AutoMergeReview must forbid trust rank {rank:?}"
        );
    }
    Ok(())
}

#[test]
fn phase_a2_unfreeze_autoclear_biometric_and_role_guards() -> Result<(), Box<dyn std::error::Error>>
{
    let engine = CedarPolicyEngine::new([0u8; 32])?;
    let review_ctx = ReviewPolicyContext::default();

    // Local human User can unfreeze.
    let user_ok = engine.evaluate_with_review_attrs(
        &req("User", "sarvex", "UnfreezeAutoclear", base_ctx()),
        &review_ctx,
        1_000,
    )?;
    assert_eq!(user_ok.verdict, PolicyVerdict::Permit);

    // Remote Peer without biometric verification is forbidden (inv-8).
    let mut remote_no_bio = base_ctx();
    remote_no_bio.surface_kind = SurfaceKind::Mobile;
    remote_no_bio.peer_role = "Operator".to_owned();
    remote_no_bio.hardware_biometric_verified = false;
    let denied = engine.evaluate_with_review_attrs(
        &req("Peer", "mobile-1", "UnfreezeAutoclear", remote_no_bio),
        &review_ctx,
        1_000,
    )?;
    assert!(matches!(
        denied.verdict,
        PolicyVerdict::Forbid { ref rule_id } if rule_id == "inv-8-peer-biometric-required"
    ));

    // Remote Peer with biometric verification is permitted.
    let mut remote_bio = base_ctx();
    remote_bio.surface_kind = SurfaceKind::Mobile;
    remote_bio.peer_role = "Operator".to_owned();
    remote_bio.hardware_biometric_verified = true;
    let allowed = engine.evaluate_with_review_attrs(
        &req("Peer", "mobile-1", "UnfreezeAutoclear", remote_bio),
        &review_ctx,
        1_000,
    )?;
    assert_eq!(allowed.verdict, PolicyVerdict::Permit);

    // Non-human principals are forbidden (inv-review-2).
    for principal in ["Agent", "Worker", "Plugin"] {
        let decision = engine.evaluate_with_review_attrs(
            &req(principal, "id-1", "UnfreezeAutoclear", base_ctx()),
            &review_ctx,
            1_000,
        )?;
        assert!(
            matches!(decision.verdict, PolicyVerdict::Forbid { .. }),
            "{principal} must be forbidden on UnfreezeAutoclear"
        );
    }

    // Kiosk and Observer peers are forbidden even with biometric verification (inv-review-3).
    for (surface, role) in [
        (SurfaceKind::TvKiosk, "Operator"),
        (SurfaceKind::Web, "KioskViewer"),
        (SurfaceKind::Web, "Observer"),
    ] {
        let mut ctx = base_ctx();
        ctx.surface_kind = surface;
        ctx.peer_role = role.to_owned();
        ctx.hardware_biometric_verified = true;
        let decision = engine.evaluate_with_review_attrs(
            &req("Peer", "peer-ro", "UnfreezeAutoclear", ctx),
            &review_ctx,
            1_000,
        )?;
        assert!(
            matches!(decision.verdict, PolicyVerdict::Forbid { .. }),
            "peer ({surface:?}, {role:?}) must be forbidden on UnfreezeAutoclear"
        );
    }
    Ok(())
}
