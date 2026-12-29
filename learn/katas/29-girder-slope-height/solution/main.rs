//! Kata 29: Compute Girder Slope Height (solution).

/// Return girder height in millimeters using integer arithmetic without overflow.
/// Return `None` when `half_span_mm <= 0` or `slope_dir` is not `-1` or `1`.
pub fn girder_y_mm(base_y_mm: i32, slope_dir: i32, x_mm: i32, half_span_mm: i32) -> Option<i32> {
    if half_span_mm <= 0 || (slope_dir != -1 && slope_dir != 1) {
        return None;
    }
    let clamped = i64::from(x_mm.clamp(-half_span_mm, half_span_mm));
    let y = i64::from(base_y_mm) + i64::from(slope_dir) * (clamped / 20);
    i32::try_from(y).ok()
}

#[test]
fn computes_girder_y_for_slope_tier() {
    assert_eq!(girder_y_mm(1000, 1, 200, 500), Some(1010));
    assert_eq!(girder_y_mm(1000, -1, 900, 500), Some(975));
    assert_eq!(girder_y_mm(1000, 0, 200, 500), None);
    assert_eq!(girder_y_mm(1000, 1, 200, 0), None);
}
