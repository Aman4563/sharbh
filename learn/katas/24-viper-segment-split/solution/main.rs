pub fn split_viper_segments(len: usize, hit_idx: usize) -> Option<(usize, usize)> {
    if hit_idx >= len {
        return None;
    }
    Some((hit_idx, len - hit_idx - 1))
}

#[test]
fn splits_viper_chain_conserving_length() {
    assert_eq!(split_viper_segments(10, 3), Some((3, 6)));
    assert_eq!(split_viper_segments(10, 0), Some((0, 9)));
    assert_eq!(split_viper_segments(10, 9), Some((9, 0)));
    assert_eq!(split_viper_segments(1, 0), Some((0, 0)));
    assert_eq!(split_viper_segments(5, 5), None);
    assert_eq!(split_viper_segments(0, 0), None);
}
