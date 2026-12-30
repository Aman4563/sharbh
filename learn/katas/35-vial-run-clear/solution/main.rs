/// Return sorted indices of cells belonging to horizontal or vertical runs of length >= 4.
/// Return an empty `Vec` if `cols == 0` or `cols * rows != cells.len()`.
pub fn find_four_runs(cells: &[u8], cols: usize, rows: usize) -> Vec<usize> {
    if cols == 0 || cols.checked_mul(rows) != Some(cells.len()) {
        return Vec::new();
    }
    let mut mark = vec![false; cells.len()];
    for y in 0..rows {
        let mut x = 0usize;
        while x < cols {
            let val = cells[y * cols + x];
            if val == 0 {
                x += 1;
                continue;
            }
            let mut end = x + 1;
            while end < cols && cells[y * cols + end] == val {
                end += 1;
            }
            if end - x >= 4 {
                for slot in &mut mark[y * cols + x..y * cols + end] {
                    *slot = true;
                }
            }
            x = end;
        }
    }
    for x in 0..cols {
        let mut y = 0usize;
        while y < rows {
            let val = cells[y * cols + x];
            if val == 0 {
                y += 1;
                continue;
            }
            let mut end = y + 1;
            while end < rows && cells[end * cols + x] == val {
                end += 1;
            }
            if end - y >= 4 {
                for ry in y..end {
                    mark[ry * cols + x] = true;
                }
            }
            y = end;
        }
    }
    mark.into_iter()
        .enumerate()
        .filter_map(|(i, m)| m.then_some(i))
        .collect()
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
