pub fn in_pyramid(row: i32, col: i32, rows: i32) -> bool {
    rows > 0 && row >= 0 && row < rows && col >= 0 && col <= row
}

#[test]
fn guards_pyramid_row_and_col_bounds() {
    assert!(in_pyramid(0, 0, 7));
    assert!(in_pyramid(6, 6, 7));
    assert!(!in_pyramid(3, 4, 7));
    assert!(!in_pyramid(-1, 0, 7));
    assert!(!in_pyramid(7, 0, 7));
}
