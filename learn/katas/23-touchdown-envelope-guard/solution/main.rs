pub fn is_safe_touchdown(vx_cms: i32, vy_cms: i32, tilt_mdeg: i32, on_pad: bool) -> bool {
    on_pad
        && vx_cms.abs() <= 120
        && (-220..=0).contains(&vy_cms)
        && tilt_mdeg.abs() <= 15_000
}

#[test]
fn validates_lunar_touchdown_envelope_fail_closed() {
    assert!(is_safe_touchdown(80, -180, -10_000, true));
    assert!(!is_safe_touchdown(150, -180, 0, true));
    assert!(!is_safe_touchdown(0, -260, 0, true));
    assert!(!is_safe_touchdown(0, -100, 18_000, true));
    assert!(!is_safe_touchdown(0, -100, 0, false));
}
