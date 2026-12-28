//! Tier 1 tests for `L0` `scrub_text_value` and Lean `B2` local AST rules (`ADR-0038` §5, §7).

use srx_policy::{
    LocalRuleError, REDACTED_MARKER, TwoHalvesLivenessReceipt, is_local_rule_storage_isolated,
    promote_local_rule_two_halves, promote_local_rule_with_receipt, quarantine_local_rule,
    scrub_text_value, validate_local_rule_draft, validate_two_halves_receipt,
};
use srx_proto::{LocalAstRuleRecord, LocalRuleState, TrustRank};
use std::path::Path;

fn sample_draft(rank: TrustRank) -> LocalAstRuleRecord {
    LocalAstRuleRecord {
        rule_id: "rule-no-raw-unwrap".to_owned(),
        state: LocalRuleState::Draft,
        trust_rank: rank,
        source_envelope_ids: vec![[7u8; 16]],
        ast_pattern: "call(unwrap)".to_owned(),
        created_ns: 100,
        updated_ns: 100,
    }
}

#[test]
fn scrub_text_value_redacts_secrets_and_strips_ansi_bidi() {
    let raw = "\x1b[31mBearer tok_abc123\x1b[0m \u{202E}eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.sig12345 https://user:pass@example.com/a alice@example.com sk-ant-api03-1234567890abcdef1234567890abcdef";
    let (cleaned, count) = scrub_text_value(raw);
    assert!(count >= 4, "expected multiple redactions, got {count}");
    assert!(!cleaned.contains("tok_abc123"));
    assert!(!cleaned.contains("eyJhbGciOiJIUzI1NiJ9"));
    assert!(!cleaned.contains("user:pass"));
    assert!(!cleaned.contains("alice@example.com"));
    assert!(!cleaned.contains("sk-ant-api03-"));
    assert!(!cleaned.contains('\u{202E}'));
    assert!(!cleaned.contains('\x1b'));
    assert!(cleaned.contains(REDACTED_MARKER));
}

#[test]
fn validate_local_rule_draft_enforces_workspace_and_trust_ceiling() {
    let draft = sample_draft(TrustRank::ToolOutput);
    assert_eq!(
        validate_local_rule_draft(false, &[TrustRank::VerifiedArtifact], &draft),
        Err(LocalRuleError::UntrustedWorkspace)
    );
    assert_eq!(
        validate_local_rule_draft(true, &[], &draft),
        Err(LocalRuleError::EmptySources)
    );
    assert_eq!(
        validate_local_rule_draft(true, &[TrustRank::UntrustedExternal], &draft),
        Err(LocalRuleError::UntrustedSourceRank(
            TrustRank::UntrustedExternal
        ))
    );
    assert_eq!(
        validate_local_rule_draft(true, &[TrustRank::RepoUnverified], &draft),
        Err(LocalRuleError::UntrustedSourceRank(
            TrustRank::RepoUnverified
        ))
    );

    let inflated = sample_draft(TrustRank::OperatorSigned);
    assert_eq!(
        validate_local_rule_draft(
            true,
            &[TrustRank::OperatorSigned, TrustRank::VerifiedArtifact],
            &inflated
        ),
        Err(LocalRuleError::TrustRankExceedsCeiling {
            rule_rank: TrustRank::OperatorSigned,
            ceiling: TrustRank::VerifiedArtifact,
        })
    );

    let ceiling = validate_local_rule_draft(
        true,
        &[TrustRank::VerifiedArtifact, TrustRank::ToolOutput],
        &draft,
    );
    assert_eq!(ceiling, Ok(TrustRank::ToolOutput));
}

#[test]
fn two_halves_promotion_and_immediate_quarantine_transitions() {
    let draft = sample_draft(TrustRank::VerifiedArtifact);
    assert!(matches!(
        promote_local_rule_two_halves(&draft, true, false, 200),
        Err(LocalRuleError::LivenessCheckFailed {
            clean_control_ok: true,
            planted_positive_ok: false,
        })
    ));
    assert!(matches!(
        promote_local_rule_two_halves(&draft, false, true, 200),
        Err(LocalRuleError::LivenessCheckFailed {
            clean_control_ok: false,
            planted_positive_ok: true,
        })
    ));

    let active = promote_local_rule_two_halves(&draft, true, true, 250)
        .unwrap_or_else(|e| panic!("promote: {e}"));
    assert_eq!(active.state, LocalRuleState::Active);
    assert_eq!(active.updated_ns, 250);

    let quarantined = quarantine_local_rule(&active, 300);
    assert_eq!(quarantined.state, LocalRuleState::Quarantined);
    assert_eq!(quarantined.updated_ns, 300);
    assert!(matches!(
        promote_local_rule_two_halves(&quarantined, true, true, 350),
        Err(LocalRuleError::InvalidStateTransition {
            from: LocalRuleState::Quarantined,
            to: LocalRuleState::Active,
        })
    ));
}

#[test]
fn local_rule_storage_must_stay_outside_repo_root() {
    let repo = Path::new("/tmp/srx-test-repo");
    assert!(!is_local_rule_storage_isolated(
        Path::new("/tmp/srx-test-repo/.srx/rules"),
        repo
    ));
    assert!(!is_local_rule_storage_isolated(
        Path::new("/tmp/srx-state/../srx-test-repo/rules"),
        repo
    ));
    assert!(!is_local_rule_storage_isolated(
        Path::new("/tmp/srx-state/bad\u{202E}rules"),
        repo
    ));
    assert!(is_local_rule_storage_isolated(
        Path::new("/tmp/xdg-state/srx/rules"),
        repo
    ));
}

fn valid_receipt() -> TwoHalvesLivenessReceipt {
    TwoHalvesLivenessReceipt {
        detector_id: String::from("srx-verify/ast:no-raw-unwrap"),
        clean_control_digest: [0x11u8; 32],
        planted_positive_digest: [0x22u8; 32],
        clean_control_ok: true,
        planted_positive_ok: true,
        bucket_deterministic: true,
    }
}

#[test]
fn promote_with_receipt_rejects_spoofed_or_incomplete_liveness_receipts() {
    let draft = sample_draft(TrustRank::VerifiedArtifact);
    let base = valid_receipt();
    assert!(validate_two_halves_receipt(&base).is_ok());

    // Spoofed clean_control_ok=true with zero clean digest.
    let zero_clean = TwoHalvesLivenessReceipt {
        clean_control_digest: [0u8; 32],
        ..base.clone()
    };
    assert!(matches!(
        promote_local_rule_with_receipt(&draft, &zero_clean, 400),
        Err(LocalRuleError::InvalidLivenessReceipt(_))
    ));

    // Spoofed planted_positive_ok=true with zero planted digest.
    let zero_planted = TwoHalvesLivenessReceipt {
        planted_positive_digest: [0u8; 32],
        ..base.clone()
    };
    assert!(matches!(
        promote_local_rule_with_receipt(&draft, &zero_planted, 400),
        Err(LocalRuleError::InvalidLivenessReceipt(_))
    ));

    // Identical non-zero digests (same fixture reused for both halves).
    let duplicate_digest = TwoHalvesLivenessReceipt {
        planted_positive_digest: base.clean_control_digest,
        ..base.clone()
    };
    assert!(matches!(
        promote_local_rule_with_receipt(&draft, &duplicate_digest, 400),
        Err(LocalRuleError::InvalidLivenessReceipt(_))
    ));

    // Non-deterministic bucket rejected even with distinct digests and both booleans true.
    let nondet = TwoHalvesLivenessReceipt {
        bucket_deterministic: false,
        ..base.clone()
    };
    assert!(matches!(
        promote_local_rule_with_receipt(&draft, &nondet, 400),
        Err(LocalRuleError::InvalidLivenessReceipt(_))
    ));

    // Unsafe or empty detector identifiers rejected.
    for bad_id in ["", "  ", "../escape", "bad detector", "det\u{202E}id"] {
        let bad = TwoHalvesLivenessReceipt {
            detector_id: String::from(bad_id),
            ..base.clone()
        };
        assert!(
            matches!(
                promote_local_rule_with_receipt(&draft, &bad, 400),
                Err(LocalRuleError::InvalidField(_) | LocalRuleError::InvalidLivenessReceipt(_))
            ),
            "expected invalid detector_id {bad_id:?} to fail"
        );
    }

    // Valid distinct digests but failing positive half rejected with LivenessCheckFailed.
    let failed_positive = TwoHalvesLivenessReceipt {
        planted_positive_ok: false,
        ..base.clone()
    };
    assert_eq!(
        promote_local_rule_with_receipt(&draft, &failed_positive, 400),
        Err(LocalRuleError::LivenessCheckFailed {
            clean_control_ok: true,
            planted_positive_ok: false,
        })
    );

    // Valid distinct deterministic receipt promotes Draft -> Active.
    let active = promote_local_rule_with_receipt(&draft, &base, 450)
        .unwrap_or_else(|e| panic!("promote with valid receipt: {e}"));
    assert_eq!(active.state, LocalRuleState::Active);
    assert_eq!(active.updated_ns, 450);

    // Re-promoting Active rule fails InvalidStateTransition.
    assert_eq!(
        promote_local_rule_with_receipt(&active, &base, 500),
        Err(LocalRuleError::InvalidStateTransition {
            from: LocalRuleState::Active,
            to: LocalRuleState::Active,
        })
    );
}
