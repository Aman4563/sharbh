pub fn slide_destination(
    cols: usize,
    rows: usize,
    blocked: &[bool],
    bx: usize,
    by: usize,
    dx: isize,
    dy: isize,
) -> (usize, usize) {
    let _ = (cols, rows, blocked, bx, by, dx, dy);
    (bx, by)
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
