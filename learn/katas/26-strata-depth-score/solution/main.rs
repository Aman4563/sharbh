pub fn strata_score(row: usize, rows: usize) -> Option<u32> {
    if rows == 0 || row >= rows {
        return None;
    }
    Some(200 + ((row * 4) / rows) as u32 * 100)
}

#[test]
fn scores_mineral_strata_by_depth_band() {
    assert_eq!(strata_score(0, 12), Some(200));
    assert_eq!(strata_score(3, 12), Some(300));
    assert_eq!(strata_score(6, 12), Some(400));
    assert_eq!(strata_score(11, 12), Some(500));
    assert_eq!(strata_score(12, 12), None);
    assert_eq!(strata_score(0, 0), None);
}
