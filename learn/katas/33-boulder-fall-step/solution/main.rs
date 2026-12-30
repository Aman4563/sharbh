pub fn next_boulder_pos(
    cols: usize,
    rows: usize,
    grid: &[u8],
    bx: usize,
    by: usize,
) -> Option<(usize, usize)> {
    if cols == 0 || rows == 0 || cols.checked_mul(rows) != Some(grid.len()) {
        return None;
    }
    if bx >= cols || by + 1 >= rows || grid[by * cols + bx] != 3 {
        return None;
    }
    let below = grid[(by + 1) * cols + bx];
    if below == 0 {
        return Some((bx, by + 1));
    }
    if below == 3 || below == 4 {
        if bx > 0 && grid[by * cols + bx - 1] == 0 && grid[(by + 1) * cols + bx - 1] == 0 {
            return Some((bx - 1, by + 1));
        }
        if bx + 1 < cols && grid[by * cols + bx + 1] == 0 && grid[(by + 1) * cols + bx + 1] == 0 {
            return Some((bx + 1, by + 1));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::next_boulder_pos;

    #[test]
    fn steps_gravity_and_diagonal_roll() {
        // 0=Empty, 1=Dirt, 2=Wall, 3=Boulder, 4=Gem
        let fall = [
            2, 2, 2, 2, 2,
            2, 0, 3, 0, 2,
            2, 0, 0, 0, 2,
            2, 2, 2, 2, 2,
        ];
        assert_eq!(next_boulder_pos(5, 4, &fall, 2, 1), Some((2, 2)));

        let roll_left = [
            2, 2, 2, 2, 2,
            2, 0, 3, 0, 2,
            2, 0, 3, 0, 2,
            2, 2, 2, 2, 2,
        ];
        assert_eq!(next_boulder_pos(5, 4, &roll_left, 2, 1), Some((1, 2)));

        let roll_right = [
            2, 2, 2, 2, 2,
            2, 1, 3, 0, 2,
            2, 0, 4, 0, 2,
            2, 2, 2, 2, 2,
        ];
        assert_eq!(next_boulder_pos(5, 4, &roll_right, 2, 1), Some((3, 2)));
        assert_eq!(next_boulder_pos(5, 4, &roll_right, 1, 1), None);
        assert_eq!(next_boulder_pos(0, 4, &roll_right, 2, 1), None);
    }
}
