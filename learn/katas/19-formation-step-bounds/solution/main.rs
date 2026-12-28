pub fn step_formation_x(
    min_x: f32,
    max_x: f32,
    dir: f32,
    step: f32,
    limit: f32,
) -> (f32, f32, bool) {
    let dx = step * dir;
    if min_x + dx < -limit || max_x + dx > limit {
        (0.0, -dir, true)
    } else {
        (dx, dir, false)
    }
}

#[test]
fn reverses_and_drops_at_deck_bounds() {
    assert_eq!(step_formation_x(-2.0, 2.0, 1.0, 0.5, 6.0), (0.5, 1.0, false));
    assert_eq!(step_formation_x(-2.0, 5.8, 1.0, 0.5, 6.0), (0.0, -1.0, true));
    assert_eq!(step_formation_x(-5.8, 2.0, -1.0, 0.5, 6.0), (0.0, 1.0, true));
    assert_eq!(step_formation_x(-2.0, 2.0, -1.0, 0.5, 6.0), (-0.5, -1.0, false));
}
