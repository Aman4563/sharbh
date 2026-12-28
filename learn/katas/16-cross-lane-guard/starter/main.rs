pub fn can_cross_lane(lane: usize, lanes: usize, vehicle_hit: bool, stasis_active: bool) -> bool {
    let _ = (lane, lanes, vehicle_hit, stasis_active);
    true
}

#[test]
fn guards_lane_bounds_and_stasis_override() {
    assert!(can_cross_lane(0, 14, false, false));
    assert!(can_cross_lane(5, 14, true, true));
    assert!(!can_cross_lane(5, 14, true, false));
    assert!(!can_cross_lane(14, 14, false, true));
}
