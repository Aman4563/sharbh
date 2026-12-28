pub fn wrap_coord(pos: f32, limit: f32) -> f32 {
    let _ = limit;
    pos
}

#[test]
fn wraps_coordinates_into_symmetric_toroid() {
    assert!((wrap_coord(9.0, 8.0) - (-7.0)).abs() < 1e-4);
    assert!((wrap_coord(-9.5, 8.0) - 6.5).abs() < 1e-4);
    assert!((wrap_coord(3.2, 8.0) - 3.2).abs() < 1e-4);
    assert!((wrap_coord(f32::NAN, 8.0) - 0.0).abs() < 1e-4);
}
