pub fn clamp_tilt(tx: f32, ty: f32) -> (f32, f32) {
    if !tx.is_finite() || !ty.is_finite() {
        return (0.0, 0.0);
    }
    let mag = tx.hypot(ty);
    if !mag.is_finite() {
        return (0.0, 0.0);
    }
    if mag > 1.0 {
        (tx / mag, ty / mag)
    } else {
        (tx, ty)
    }
}

#[test]
fn clamps_non_finite_and_oversized_tilt_inputs() {
    assert_eq!(clamp_tilt(f32::NAN, 0.5), (0.0, 0.0));
    assert_eq!(clamp_tilt(0.5, f32::INFINITY), (0.0, 0.0));
    let (x, y) = clamp_tilt(3.0, 4.0);
    assert!((x - 0.6).abs() < 1e-5);
    assert!((y - 0.8).abs() < 1e-5);
    assert_eq!(clamp_tilt(0.25, -0.5), (0.25, -0.5));
}
