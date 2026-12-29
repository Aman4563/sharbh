pub fn step_ring_lane(lane: usize, delta: i32, lanes: usize) -> Option<usize> {
    let _ = (lane, delta, lanes);
    None
}

#[test]
fn wraps_ring_lane_indices_fail_closed() {
    assert_eq!(step_ring_lane(0, -1, 12), Some(11));
    assert_eq!(step_ring_lane(11, 1, 12), Some(0));
    assert_eq!(step_ring_lane(3, 14, 12), Some(5));
    assert_eq!(step_ring_lane(12, 1, 12), None);
    assert_eq!(step_ring_lane(0, 1, 0), None);
}
