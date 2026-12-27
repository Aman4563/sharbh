pub fn next_draining_state(currently_draining: bool, used_pct: u8) -> bool {
    if currently_draining {
        used_pct > 75
    } else {
        used_pct >= 90
    }
}

#[test]
fn drains_account_above_high_water_and_restores_below_low_water() {
    assert!(!next_draining_state(false, 89));
    assert!(next_draining_state(false, 90));
    assert!(next_draining_state(true, 80));
    assert!(next_draining_state(true, 76));
    assert!(!next_draining_state(true, 75));
}
