#![forbid(unsafe_code)]

//! Tier 1 tests for `RFC-H1` server-stamped `srx.havo.*` OTLP `intValue` attributes.

use srx_proto::{AdeSpanEvent, SpanBucket};
use srx_telemetry::{
    HAVO_SPAN_ATTR_COUNT, HavoSpanMetrics, MAX_SPAN_ATTRS, map_span_to_otlp_json,
    map_span_to_otlp_json_with_havo, scrub_span_event, scrub_span_event_with_havo,
};

fn base_event(attrs: Vec<(String, String)>) -> AdeSpanEvent {
    AdeSpanEvent {
        trace_id: [1u8; 16],
        span_id: [2u8; 8],
        parent_span_id: None,
        change_id: Some(srx_proto::ChangeId([3u8; 16])),
        session_id: srx_proto::SessionId([4u8; 16]),
        bucket: SpanBucket::HumanWait,
        operation: "review.decide".to_owned(),
        start_unix_ns: 1_000,
        end_unix_ns: 2_000,
        status_ok: true,
        dropped_spans_total: 0,
        attrs,
    }
}

#[test]
fn havo_attrs_strip_spoofed_keys_reserve_slots_and_emit_int_value_strings() {
    assert_eq!(HAVO_SPAN_ATTR_COUNT, 5);
    let mut caller_attrs = vec![
        ("srx.havo.active_review_ms".to_owned(), "999999".to_owned()),
        ("srx.havo.prompt_interrupts".to_owned(), "99".to_owned()),
    ];
    for i in 0..(MAX_SPAN_ATTRS + 10) {
        caller_attrs.push((format!("custom.attr.{i}"), format!("v{i}")));
    }
    let event = base_event(caller_attrs);
    let metrics = HavoSpanMetrics {
        active_review_ms: 12_345,
        prompt_interrupts: 2,
        policy_approvals_shown: 3,
        assumptions_overridden: 1,
        verified_outcomes_merged: 4,
    };

    // Existing 3-arg helpers forward None and emit zero srx.havo.* keys.
    let (clean_none, _) = scrub_span_event(&event, false, false);
    assert!(
        clean_none
            .attrs
            .iter()
            .all(|(k, _)| !k.starts_with("srx.havo."))
    );
    let otlp_none = map_span_to_otlp_json(&event, false, false);
    let attrs_none = otlp_none["attributes"]
        .as_array()
        .unwrap_or_else(|| panic!("attributes array"));
    assert!(attrs_none.iter().all(|a| {
        a["key"]
            .as_str()
            .is_none_or(|k| !k.starts_with("srx.havo."))
    }));

    // With metrics: spoofed values dropped, +5 slots reserved past MAX_SPAN_ATTRS.
    let (clean, redactions) = scrub_span_event_with_havo(&event, false, true, Some(&metrics));
    assert!(redactions >= 2);
    assert_eq!(clean.attrs.len(), MAX_SPAN_ATTRS + 1 + HAVO_SPAN_ATTR_COUNT);

    let otlp = map_span_to_otlp_json_with_havo(&event, false, true, Some(&metrics));
    let attrs = otlp["attributes"]
        .as_array()
        .unwrap_or_else(|| panic!("attributes array"));
    for (key, expected) in [
        ("srx.havo.active_review_ms", "12345"),
        ("srx.havo.prompt_interrupts", "2"),
        ("srx.havo.policy_approvals_shown", "3"),
        ("srx.havo.assumptions_overridden", "1"),
        ("srx.havo.verified_outcomes_merged", "4"),
    ] {
        let entry = attrs
            .iter()
            .find(|a| a["key"].as_str() == Some(key))
            .unwrap_or_else(|| panic!("missing {key}"));
        assert_eq!(entry["value"]["intValue"].as_str(), Some(expected));
    }
}
