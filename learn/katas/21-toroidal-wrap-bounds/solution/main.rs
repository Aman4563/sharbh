pub fn wrap_coord(pos: f32, limit: f32) -> f32 {
    if !pos.is_finite() || !limit.is_finite() || limit <= 0.0 {
        return 0.0;
    }
    let span = 2.0 * limit;
    let shifted = (pos + limit).rem_euclid(span);
    shifted - limit
}

#[test]
fn wraps_coordinates_into_symmetric_toroid() {
    assert!((wrap_coord(9.0, 8.0) - (-7.0)).abs() < 1e-4);
    assert!((wrap_coord(-9.5, 8.0) - 6.5).abs() < 1e-4);
    assert!((wrap_coord(3.2, 8.0) - 3.2).abs() < 1e-4);
    assert!((wrap_coord(f32::NAN, 8.0) - 0.0).abs() < 1e-4);
}
