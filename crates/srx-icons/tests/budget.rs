//! `0B` gate: static theme token tables stay `< 20 KiB` (`specs/surfaces.md` `VER-SURF-66`).

use core::mem::size_of_val;
use srx_icons::theme::{
    ANSI, CHROME, COMMUNITY_SEEDS, CVD_SEMANTIC_OVERLAY, DIFF, SAFETY_CAPSULES, SPECS,
    STATIC_TOKEN_BUDGET_BYTES, SYNTAX, THEMES, static_token_bytes,
};

const BUILTIN_SOURCE: &str = include_str!("../../../brand/generated/tokens.rs");
const COMMUNITY_SOURCE: &str = include_str!("../../../brand/generated/community.rs");

fn static_count(source: &str) -> usize {
    source
        .lines()
        .filter(|line| line.starts_with("pub static "))
        .count()
}

#[test]
fn measured_static_tokens_stay_under_budget() {
    let measured = size_of_val(&CHROME)
        + size_of_val(&SAFETY_CAPSULES)
        + size_of_val(&DIFF)
        + size_of_val(&ANSI)
        + size_of_val(&SYNTAX)
        + size_of_val(&SPECS)
        + size_of_val(&THEMES)
        + size_of_val(&COMMUNITY_SEEDS)
        + size_of_val(&CVD_SEMANTIC_OVERLAY);
    assert_eq!(STATIC_TOKEN_BUDGET_BYTES, 20 * 1024);
    assert_eq!(static_token_bytes(), measured);
    assert!(
        measured < STATIC_TOKEN_BUDGET_BYTES,
        "static tokens use {measured} bytes"
    );
}

#[test]
fn every_generated_static_table_is_measured() {
    // A new table must join `static_token_bytes` and the sum above.
    assert_eq!(static_count(BUILTIN_SOURCE), 7);
    assert_eq!(static_count(COMMUNITY_SOURCE), 2);
}
