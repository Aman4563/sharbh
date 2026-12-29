pub fn step_ring_lane(lane: usize, delta: i32, lanes: usize) -> Option<usize> {
    if lanes == 0 || lane >= lanes {
        return None;
    }
    Some(((lane as i64 + i64::from(delta)).rem_euclid(lanes as i64)) as usize)
}

#[test]
fn wraps_ring_lane_indices_fail_closed() {
    assert_eq!(step_ring_lane(0, -1, 12), Some(11));
    assert_eq!(step_ring_lane(11, 1, 12), Some(0));
    assert_eq!(step_ring_lane(3, 14, 12), Some(5));
    assert_eq!(step_ring_lane(12, 1, 12), None);
    assert_eq!(step_ring_lane(0, 1, 0), None);
}
