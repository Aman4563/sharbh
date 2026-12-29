pub fn duel_outcome(player_y_mm: i32, foe_y_mm: i32, tie_band_mm: i32) -> i8 {
    let _ = (player_y_mm, foe_y_mm, tie_band_mm);
    0
}

#[test]
fn resolves_lance_duel_height_without_overflow() {
    assert_eq!(duel_outcome(100, 0, -1), 0);
    assert_eq!(duel_outcome(100, 100, 160), 0);
    assert_eq!(duel_outcome(260, 100, 160), 0);
    assert_eq!(duel_outcome(261, 100, 160), 1);
    assert_eq!(duel_outcome(-200, 100, 160), -1);
    assert_eq!(duel_outcome(i32::MAX, i32::MIN, 160), 1);
    assert_eq!(duel_outcome(i32::MIN, i32::MAX, 160), -1);
}
