pub fn hex_neighbors(col: usize, row: usize, cols: usize, rows: usize) -> Vec<(usize, usize)> {
    let _ = (col, row, cols, rows);
    todo!("return bounded odd-r staggered hex neighbors")
}

#[cfg(test)]
mod tests {
    use super::hex_neighbors;

    #[test]
    fn returns_bounded_odd_r_hex_neighbors() {
        let even = hex_neighbors(0, 0, 8, 10);
        assert_eq!(even.len(), 2);
        assert!(even.contains(&(1, 0)));
        assert!(even.contains(&(0, 1)));

        let odd = hex_neighbors(2, 1, 8, 10);
        assert_eq!(odd.len(), 6);
        assert!(odd.contains(&(1, 1)));
        assert!(odd.contains(&(3, 1)));
        assert!(odd.contains(&(2, 0)));
        assert!(odd.contains(&(3, 0)));
        assert!(odd.contains(&(2, 2)));
        assert!(odd.contains(&(3, 2)));

        assert!(hex_neighbors(7, 1, 8, 10).is_empty());
        assert!(hex_neighbors(0, 0, 1, 1).is_empty());
    }
}
