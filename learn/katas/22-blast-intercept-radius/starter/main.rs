pub fn in_blast_radius(dx: i32, dy: i32, radius: i32) -> bool {
    let _ = (dx, dy, radius);
    false
}

#[test]
fn checks_blast_intercept_radius_fail_closed() {
    assert!(in_blast_radius(3, 4, 5));
    assert!(!in_blast_radius(3, 4, 4));
    assert!(!in_blast_radius(0, 0, -1));
    assert!(!in_blast_radius(i32::MAX, 0, 100));
}
