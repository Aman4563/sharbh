/// Return the diagonal pit coordinate `(px + dir, py + 1)` when `dir` is `-1` or `1`,
/// the cell beside the player is empty (`0`), and the cell below it is diggable brick (`1`).
/// Return `None` on invalid bounds, invalid `dir`, or non-diggable cells.
pub fn dig_pit_coord(
    px: usize,
    py: usize,
    dir: isize,
    grid: &[u8],
    cols: usize,
    rows: usize,
) -> Option<(usize, usize)> {
    if (dir != -1 && dir != 1) || cols == 0 || cols.checked_mul(rows) != Some(grid.len()) {
        return None;
    }
    let tx = px.checked_add_signed(dir)?;
    let ty = py.checked_add(1)?;
    if tx >= cols || ty >= rows || px >= cols || py >= rows {
        return None;
    }
    (grid[py * cols + tx] == 0 && grid[ty * cols + tx] == 1).then_some((tx, ty))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_diagonal_brick_dig_target() {
        let g = [
            0, 0, 0, 0,
            1, 1, 2, 1,
        ];
        assert_eq!(dig_pit_coord(0, 0, 1, &g, 4, 2), Some((1, 1)));
        assert_eq!(dig_pit_coord(1, 0, 1, &g, 4, 2), None);
        assert_eq!(dig_pit_coord(0, 0, -1, &g, 4, 2), None);
        assert_eq!(dig_pit_coord(0, 0, 2, &g, 4, 2), None);
        assert_eq!(dig_pit_coord(0, 0, 1, &g, 4, 1), None);
    }
}
