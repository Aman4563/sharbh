//! Kata 29: Compute Girder Slope Height (starter).

/// Return girder height in millimeters using integer arithmetic without overflow.
/// Return `None` when `half_span_mm <= 0` or `slope_dir` is not `-1` or `1`.
pub fn girder_y_mm(base_y_mm: i32, slope_dir: i32, x_mm: i32, half_span_mm: i32) -> Option<i32> {
    let _ = (base_y_mm, slope_dir, x_mm, half_span_mm);
    todo!("validate inputs, clamp x_mm, and add slope offset using i64")
}

#[test]
fn computes_girder_y_for_slope_tier() {
    assert_eq!(girder_y_mm(1000, 1, 200, 500), Some(1010));
    assert_eq!(girder_y_mm(1000, -1, 900, 500), Some(975));
    assert_eq!(girder_y_mm(1000, 0, 200, 500), None);
    assert_eq!(girder_y_mm(1000, 1, 200, 0), None);
}
