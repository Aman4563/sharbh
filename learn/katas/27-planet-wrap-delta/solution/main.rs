pub fn shortest_wrap_dx(from_x: f32, to_x: f32, world_w: f32) -> Option<f32> {
    if !from_x.is_finite() || !to_x.is_finite() || !world_w.is_finite() || world_w <= 0.0 {
        return None;
    }
    let raw = (to_x - from_x).rem_euclid(world_w);
    Some(if raw >= world_w * 0.5 {
        raw - world_w
    } else {
        raw
    })
}

#[test]
fn computes_shortest_wrapped_planet_offset() {
    assert_eq!(shortest_wrap_dx(0.0, 5.0, 0.0), None);
    assert_eq!(shortest_wrap_dx(f32::NAN, 5.0, 64.0), None);
    assert_eq!(shortest_wrap_dx(10.0, 10.0, 64.0), Some(0.0));
    assert_eq!(shortest_wrap_dx(62.0, 2.0, 64.0), Some(4.0));
    assert_eq!(shortest_wrap_dx(2.0, 62.0, 64.0), Some(-4.0));
    assert_eq!(shortest_wrap_dx(0.0, 32.0, 64.0), Some(-32.0));
    assert_eq!(shortest_wrap_dx(10.0, 25.0, 64.0), Some(15.0));
}
