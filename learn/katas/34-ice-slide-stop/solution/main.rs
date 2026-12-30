pub fn slide_destination(
    cols: usize,
    rows: usize,
    blocked: &[bool],
    bx: usize,
    by: usize,
    dx: isize,
    dy: isize,
) -> (usize, usize) {
    if cols == 0
        || rows == 0
        || cols.checked_mul(rows) != Some(blocked.len())
        || bx >= cols
        || by >= rows
        || (dx.abs() + dy.abs()) != 1
    {
        return (bx, by);
    }
    let (mut cx, mut cy) = (bx, by);
    loop {
        let (Some(nx), Some(ny)) = ((cx as isize).checked_add(dx), (cy as isize).checked_add(dy))
        else {
            break;
        };
        if nx < 0 || ny < 0 || nx >= cols as isize || ny >= rows as isize {
            break;
        }
        let (ux, uy) = (nx as usize, ny as usize);
        if blocked[uy * cols + ux] {
            break;
        }
        cx = ux;
        cy = uy;
    }
    (cx, cy)
}

#[cfg(test)]
mod tests {
    use super::slide_destination;

    #[test]
    fn slides_block_until_wall_or_obstacle() {
        let blocked = [
            false, false, false, false, true,
            false, false, false, false, false,
            false, false, false, false, false,
        ];
        assert_eq!(slide_destination(5, 3, &blocked, 0, 0, 1, 0), (3, 0));
        assert_eq!(slide_destination(5, 3, &blocked, 1, 0, 0, 1), (1, 2));
        assert_eq!(slide_destination(5, 3, &blocked, 3, 2, -1, 0), (0, 2));
        assert_eq!(slide_destination(5, 3, &blocked, 2, 1, 0, 0), (2, 1));
        assert_eq!(slide_destination(0, 3, &blocked, 0, 0, 1, 0), (0, 0));
    }
}
