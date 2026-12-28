//! `Tier 1` tests for `ADR-0038` four-zone `KvFourZoneLayout`, zero-LLM `InvariantHeader`, and `ContextIR`.

use srx_agent::{
    CONTEXT_IR_DEFAULT_MAX_TOKENS, CONTEXT_IR_HARD_MAX_TOKENS, CONTEXT_IR_SCHEMA_VER,
    CompactionGuard, KvFourZoneLayout, KvZoneLayout, ZONE0_FROZEN_MAX_TOKENS,
    ZONE2_IMMUTABLE_WATERMARK_PCT, compile_context_ir_packet, strip_provider_reasoning_blocks,
};
use srx_proto::SessionId;

#[test]
fn four_zone_kv_layout_enforces_bp1_watermark_zone3_and_taint() {
    assert_eq!(ZONE0_FROZEN_MAX_TOKENS, 1_400);
    assert_eq!(ZONE2_IMMUTABLE_WATERMARK_PCT, 75);

    let layout = KvFourZoneLayout {
        zone0_tools_tokens: 1_200,
        zone1_repo_spec_tokens: 2_000,
        zone2_history_and_header_tokens: 60_000,
        zone3_live_tail_tokens: 500,
        context_window_tokens: 100_000,
        tainted_or_isolated: false,
    };
    let plan = layout.plan_four_zone_cache(1_024, false);
    assert!(plan.cache_enabled);
    assert!(plan.zone0_within_cap);
    assert!(plan.breakpoint_1_after_zone1);
    assert_eq!(plan.prefix_bp1_tokens, 3_200);
    // 63_200 / 100_000 < 75% => Zone 2 remains immutable.
    assert!(plan.zone2_immutable);
    assert!(!plan.zone3_cached);

    // At 75% watermark, Zone 2 flips out of immutable mode.
    let at_watermark = KvFourZoneLayout {
        zone2_history_and_header_tokens: 71_800,
        ..layout
    };
    assert!(
        !at_watermark
            .plan_four_zone_cache(1_024, false)
            .zone2_immutable
    );

    // Oversized Zone 0 disables breakpoint 1.
    let fat_zone0 = KvFourZoneLayout {
        zone0_tools_tokens: 1_401,
        ..layout
    };
    let fat_plan = fat_zone0.plan_four_zone_cache(1_024, false);
    assert!(!fat_plan.zone0_within_cap);
    assert!(!fat_plan.breakpoint_1_after_zone1);

    // Tainted turn disables caching unless provider supports isolated cache keys.
    let tainted = KvFourZoneLayout {
        tainted_or_isolated: true,
        ..layout
    };
    assert!(!tainted.plan_four_zone_cache(1_024, false).cache_enabled);
    assert!(tainted.plan_four_zone_cache(1_024, true).cache_enabled);

    // Legacy projection preserves totals cleanly.
    let legacy = KvZoneLayout::from_four_zones(&layout);
    assert_eq!(legacy.zone_a_tokens, 3_200);
    assert_eq!(legacy.zone_b_tokens, 60_000);
    assert_eq!(legacy.zone_c_tokens, 500);
}

#[test]
fn invariant_header_and_context_ir_strip_reasoning_and_keep_all_invariants() {
    let guard = CompactionGuard::for_window(100_000, 10_000);
    let header = guard.build_invariant_header(
        SessionId([0xAB; 16]),
        9,
        vec![
            String::from("K-INV-01"),
            String::from("K-INV-22"),
            String::from("K-INV-01"),
        ],
        vec![String::from("chk-4")],
        vec![String::from("cedar-deny-7")],
        [0xCD; 32],
    );
    assert_eq!(header.active_invariant_ids, vec!["K-INV-01", "K-INV-22"]);
    assert_eq!(header.epoch, 9);

    assert_eq!(
        strip_provider_reasoning_blocks(
            "<think>secret chain</think>Ship fix<reasoning>internal</reasoning>!"
        ),
        "Ship fix!"
    );

    let big_goal = format!("<think>drop me</think>{}", "g".repeat(40_000));
    let packet = compile_context_ir_packet(
        header.clone(),
        &big_goal,
        vec![
            String::from("crates/srx-agent/src/decision.rs"),
            String::from("crates/srx-agent/src/runtime.rs"),
        ],
        vec![String::from("zero raw secrets")],
        CONTEXT_IR_DEFAULT_MAX_TOKENS,
    );
    assert_eq!(packet.schema_ver, CONTEXT_IR_SCHEMA_VER);
    assert!(packet.estimated_tokens <= CONTEXT_IR_DEFAULT_MAX_TOKENS);
    assert!(!packet.active_goal.contains("<think>"));
    assert_eq!(
        packet.invariant_header.active_invariant_ids,
        header.active_invariant_ids
    );

    // Upper clamp respected.
    let clamped = compile_context_ir_packet(header, "keep goal", Vec::new(), Vec::new(), 99_999);
    assert!(clamped.estimated_tokens <= CONTEXT_IR_HARD_MAX_TOKENS);
}
