//! External Tier 1 tests for `DeepLinkGuard`, `Osc8LinkGuard`, and `srx-ui` deep-link modes.

use srx_proto::{EgressTier, LinkActionMode};
use srx_ui::{
    DEEP_LINK_INTER_ARRIVAL_MS, DEEP_LINK_MAX_BACKOFF_MS, DeepLinkAction, DeepLinkGuard,
    MAX_DEEP_LINK_BYTES, Osc8LinkGuard, Osc8LinkKind,
};

#[test]
fn deep_link_guard_classifies_open_stage_confirm_and_deny() {
    let mut guard = DeepLinkGuard::new();

    let open = guard
        .validate("sharbh://v1/open-workspace?path=src", 1_000)
        .unwrap_or_else(|e| panic!("open-workspace failed: {e}"));
    assert_eq!(open.mode(), LinkActionMode::Open);
    assert!(matches!(open, DeepLinkAction::OpenWorkspace { .. }));

    let stage_pal = guard
        .validate("srx://stage/palette?q=review%20diff", 1_600)
        .unwrap_or_else(|e| panic!("stage palette failed: {e}"));
    assert_eq!(stage_pal.mode(), LinkActionMode::Stage);
    assert_eq!(
        stage_pal,
        DeepLinkAction::StagePalette {
            query: "review diff".to_owned()
        }
    );

    let stage_prompt = guard
        .validate("srx://stage/prompt?q=summarize%20PR", 2_200)
        .unwrap_or_else(|e| panic!("stage prompt failed: {e}"));
    assert_eq!(stage_prompt.mode(), LinkActionMode::Stage);
    assert_eq!(
        stage_prompt,
        DeepLinkAction::StagePrompt {
            query: "summarize PR".to_owned()
        }
    );

    // Confirm blocked under AirgapLocal.
    assert!(
        guard
            .validate_with_egress(
                "srx://thread/room-1?relay=https%3A%2F%2Frelay.example.com",
                3_000,
                EgressTier::AirgapLocal,
            )
            .is_err()
    );

    // After backoff expires, Confirm succeeds under InternetRelay.
    let confirm = guard
        .validate_with_egress(
            "srx://thread/room-1?relay=https%3A%2F%2Frelay.example.com",
            4_000,
            EgressTier::InternetRelay,
        )
        .unwrap_or_else(|e| panic!("thread confirm failed: {e}"));
    assert_eq!(confirm.mode(), LinkActionMode::Confirm);
    assert!(matches!(confirm, DeepLinkAction::JoinThread { .. }));

    // Auto-execute `run` verb is denied.
    assert!(guard.validate("srx://run?cmd=id", 5_000).is_err());
    assert!(guard.validate("sharbh://v1/run-cmd", 7_000).is_err());
}

#[test]
fn deep_link_guard_enforces_size_bidi_rate_limit_and_backoff() {
    let mut guard = DeepLinkGuard::new();

    // 2048-byte cap enforced.
    let huge = format!(
        "sharbh://v1/open-workspace?{}",
        "a".repeat(MAX_DEEP_LINK_BYTES)
    );
    assert!(guard.validate(&huge, 1_000).is_err());

    // BiDi / control characters rejected (wait past 500 ms backoff).
    assert!(
        guard
            .validate("srx://stage/palette?q=abc\u{202E}xyz", 2_000)
            .is_err()
    );
    assert!(
        guard
            .validate("srx://stage/palette?q=abc%00xyz", 4_000)
            .is_err()
    );

    // Inter-arrival spacing (< 500 ms) rejected, and repeated hits advance backoff up to 16 s.
    assert!(guard.validate("sharbh://v1/show-plan", 10_000).is_ok());
    assert!(
        guard
            .validate(
                "sharbh://v1/show-plan",
                10_000 + DEEP_LINK_INTER_ARRIVAL_MS - 1
            )
            .is_err()
    );
    // Backoff after strike 0 is 500 ms -> next_allowed = 10_999.
    assert!(guard.validate("sharbh://v1/show-plan", 10_900).is_err());
    // After waiting past max backoff (16 s), request is accepted and resets strikes.
    assert!(
        guard
            .validate(
                "sharbh://v1/show-plan",
                10_900 + DEEP_LINK_MAX_BACKOFF_MS + 1
            )
            .is_ok()
    );
}

#[test]
fn osc8_link_guard_restricts_deep_links_to_open_only() {
    let osc8 = Osc8LinkGuard::new("/tmp/repo");

    for ok in [
        "sharbh://v1/open-workspace?path=src",
        "sharbh://v1/open-session?id=s1",
        "sharbh://v1/review-diff?id=d1",
        "sharbh://v1/show-plan?id=p1",
    ] {
        let res = osc8
            .validate(ok)
            .unwrap_or_else(|e| panic!("expected open OSC8 ok for {ok}: {e}"));
        assert_eq!(res.kind, Osc8LinkKind::DeepLink);
    }

    for blocked in [
        "srx://thread/room-1?relay=https%3A%2F%2Frelay.example.com",
        "srx://stage/palette?q=hello",
        "srx://stage/prompt?q=hello",
        "sharbh://v1/run-cmd",
        "sharbh://v1/unknown",
        "srx://run?cmd=ls",
    ] {
        assert!(
            osc8.validate(blocked).is_err(),
            "Osc8LinkGuard must reject non-Open deep link `{blocked}`"
        );
    }
}
