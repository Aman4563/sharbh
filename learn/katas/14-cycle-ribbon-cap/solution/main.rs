pub fn can_append_ribbon_cell(cells: &[(i32, i32)], next: (i32, i32), max_cells: usize) -> bool {
    if cells.len() >= max_cells {
        return false;
    }
    !cells.contains(&next)
}

#[test]
fn caps_ribbon_cell_count_and_rejects_self_overlap() {
    let trail = [(0, 0), (1, 0), (2, 0)];
    assert!(can_append_ribbon_cell(&trail, (2, 1), 4));
    assert!(!can_append_ribbon_cell(&trail, (1, 0), 8));
    assert!(!can_append_ribbon_cell(&trail, (3, 0), 3));
    assert!(!can_append_ribbon_cell(&[], (0, 0), 0));
}
