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

#[test]
fn parse_ui_event_frame_decodes_summon_and_deep_link_fail_closed() {
    use srx_proto::{DaemonEventFrame, DeepLinkDispatchResp, DeepLinkTarget};
    use srx_ui::{MAX_UI_PUSH_PAYLOAD_BYTES, UiPushAction, parse_ui_event_frame};

    let summon_q = DaemonEventFrame {
        seq: 1,
        topic: "ui".to_owned(),
        payload_json: r#"{"kind":"palette_summon","query":"review diff"}"#.to_owned(),
    };
    assert_eq!(
        parse_ui_event_frame(&summon_q),
        Some(UiPushAction::PaletteSummon {
            query: Some("review diff".to_owned())
        })
    );

    let summon_none = DaemonEventFrame {
        seq: 2,
        topic: "ui".to_owned(),
        payload_json: r#"{"kind":"palette_summon","query":null}"#.to_owned(),
    };
    assert_eq!(
        parse_ui_event_frame(&summon_none),
        Some(UiPushAction::PaletteSummon { query: None })
    );

    let bad_query = DaemonEventFrame {
        seq: 3,
        topic: "ui".to_owned(),
        payload_json: r#"{"kind":"palette_summon","query":42}"#.to_owned(),
    };
    assert_eq!(parse_ui_event_frame(&bad_query), None);

    for resp in [
        DeepLinkDispatchResp {
            mode: LinkActionMode::Open,
            action: Some(DeepLinkTarget::OpenWorkspace {
                path: "src".to_owned(),
            }),
            approval_id: None,
            challenge_blake3: None,
            deny_reason: None,
        },
        DeepLinkDispatchResp {
            mode: LinkActionMode::Stage,
            action: Some(DeepLinkTarget::StagePalette {
                query: "diff".to_owned(),
            }),
            approval_id: None,
            challenge_blake3: None,
            deny_reason: None,
        },
        DeepLinkDispatchResp {
            mode: LinkActionMode::Confirm,
            action: Some(DeepLinkTarget::JoinThread {
                thread_id: "t1".to_owned(),
                relay_url: "https://relay.example.com".to_owned(),
            }),
            approval_id: Some("apr-1".to_owned()),
            challenge_blake3: Some([7u8; 32]),
            deny_reason: None,
        },
        DeepLinkDispatchResp {
            mode: LinkActionMode::Deny,
            action: None,
            approval_id: None,
            challenge_blake3: None,
            deny_reason: Some("blocked".to_owned()),
        },
    ] {
        let payload = serde_json::json!({
            "kind": "deep_link",
            "dispatch": &resp,
        })
        .to_string();
        let frame = DaemonEventFrame {
            seq: 4,
            topic: "ui".to_owned(),
            payload_json: payload,
        };
        assert_eq!(
            parse_ui_event_frame(&frame),
            Some(UiPushAction::DeepLink(resp))
        );
    }

    assert_eq!(
        parse_ui_event_frame(&DaemonEventFrame {
            seq: 5,
            topic: "quota.updated".to_owned(),
            payload_json: r#"{"kind":"palette_summon","query":null}"#.to_owned(),
        }),
        None
    );
    assert_eq!(
        parse_ui_event_frame(&DaemonEventFrame {
            seq: 6,
            topic: "ui".to_owned(),
            payload_json: r#"{"kind":"unknown_event"}"#.to_owned(),
        }),
        None
    );
    assert_eq!(
        parse_ui_event_frame(&DaemonEventFrame {
            seq: 7,
            topic: "ui".to_owned(),
            payload_json: "x".repeat(MAX_UI_PUSH_PAYLOAD_BYTES + 1),
        }),
        None
    );
}
