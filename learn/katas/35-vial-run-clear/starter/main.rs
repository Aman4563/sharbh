/// Return sorted indices of cells belonging to horizontal or vertical runs of length >= 4.
/// Return an empty `Vec` if `cols == 0` or `cols * rows != cells.len()`.
pub fn find_four_runs(cells: &[u8], cols: usize, rows: usize) -> Vec<usize> {
    let _ = (cells, cols, rows);
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_horizontal_and_vertical_four_runs() {
        let grid = [
            1, 1, 1, 1, 2,
            0, 2, 0, 0, 2,
            0, 3, 0, 0, 2,
            0, 3, 0, 0, 2,
        ];
        assert_eq!(find_four_runs(&grid, 5, 4), vec![0, 1, 2, 3, 4, 9, 14, 19]);
        assert!(find_four_runs(&grid, 0, 4).is_empty());
        assert!(find_four_runs(&grid, 5, 3).is_empty());
    }
}
