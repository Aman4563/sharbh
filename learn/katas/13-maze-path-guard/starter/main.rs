pub fn can_step(width: usize, height: usize, walls: &[bool], x: i32, y: i32) -> bool {
    let _ = (width, height, walls, x, y);
    true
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
