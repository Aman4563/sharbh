//! Kata 30: Score Arena Rescue Chain (solution).

/// Return rescue bonus points: 0, 500, 1000, 1500, or 2000 for 4+ consecutive rescues.
pub fn rescue_chain_bonus(rescued_count: u32) -> u32 {
    match rescued_count {
        0 => 0,
        1 => 500,
        2 => 1_000,
        3 => 1_500,
        _ => 2_000,
    }
}

#[test]
fn scores_arena_rescue_chain_with_cap() {
    assert_eq!(rescue_chain_bonus(0), 0);
    assert_eq!(rescue_chain_bonus(1), 500);
    assert_eq!(rescue_chain_bonus(2), 1_000);
    assert_eq!(rescue_chain_bonus(3), 1_500);
    assert_eq!(rescue_chain_bonus(4), 2_000);
    assert_eq!(rescue_chain_bonus(12), 2_000);
}
