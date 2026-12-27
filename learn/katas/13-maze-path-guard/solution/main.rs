pub fn can_step(width: usize, height: usize, walls: &[bool], x: i32, y: i32) -> bool {
    if x < 0 || y < 0 {
        return false;
    }
    let (ux, uy) = (x as usize, y as usize);
    if ux >= width || uy >= height {
        return false;
    }
    let Some(idx) = uy.checked_mul(width).and_then(|o| o.checked_add(ux)) else {
        return false;
    };
    matches!(walls.get(idx), Some(false))
}

#[test]
fn rejects_out_of_bounds_and_wall_maze_step() {
    let walls = [
        false, true, false,
        false, false, false,
        false, true, false,
    ];
    assert!(can_step(3, 3, &walls, 0, 0));
    assert!(can_step(3, 3, &walls, 2, 1));
    assert!(!can_step(3, 3, &walls, -1, 0));
    assert!(!can_step(3, 3, &walls, 3, 1));
    assert!(!can_step(3, 3, &walls, 1, 0));
    assert!(!can_step(3, 3, &walls, 1, 2));
}
