pub fn in_blast_radius(dx: i32, dy: i32, radius: i32) -> bool {
    if radius < 0 {
        return false;
    }
    let lx = i64::from(dx);
    let ly = i64::from(dy);
    let lr = i64::from(radius);
    lx * lx + ly * ly <= lr * lr
}

#[test]
fn checks_blast_intercept_radius_fail_closed() {
    assert!(in_blast_radius(3, 4, 5));
    assert!(!in_blast_radius(3, 4, 4));
    assert!(!in_blast_radius(0, 0, -1));
    assert!(!in_blast_radius(i32::MAX, 0, 100));
}
