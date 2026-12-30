pub fn hex_neighbors(col: usize, row: usize, cols: usize, rows: usize) -> Vec<(usize, usize)> {
    if cols < 2 || rows == 0 || row >= rows {
        return Vec::new();
    }
    let width = |r: usize| if r % 2 == 0 { cols } else { cols - 1 };
    if col >= width(row) {
        return Vec::new();
    }
    let deltas: [(isize, isize); 6] = if row % 2 == 0 {
        [(-1, 0), (1, 0), (-1, -1), (0, -1), (-1, 1), (0, 1)]
    } else {
        [(-1, 0), (1, 0), (0, -1), (1, -1), (0, 1), (1, 1)]
    };
    let mut out = Vec::with_capacity(6);
    for (dc, dr) in deltas {
        let nc = col as isize + dc;
        let nr = row as isize + dr;
        if nr >= 0 && (nr as usize) < rows {
            let r = nr as usize;
            if nc >= 0 && (nc as usize) < width(r) {
                out.push((nc as usize, r));
            }
        }
    }
    out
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
