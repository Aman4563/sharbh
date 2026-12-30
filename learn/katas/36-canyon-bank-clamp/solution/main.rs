/// Clamp jet position `x` inside `[left + margin, right - margin]` and report
/// whether the jet clipped either bank (`x <= left + margin || x >= right - margin`).
/// Return `None` if `left + margin >= right - margin` or `margin < 0`.
pub fn clamp_jet_to_channel(x: i32, left: i32, right: i32, margin: i32) -> Option<(i32, bool)> {
    if margin < 0 {
        return None;
    }
    let min_x = left.checked_add(margin)?;
    let max_x = right.checked_sub(margin)?;
    if min_x >= max_x {
        return None;
    }
    let hit = x <= min_x || x >= max_x;
    Some((x.clamp(min_x, max_x), hit))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_jet_x_and_flags_bank_collision() {
        assert_eq!(clamp_jet_to_channel(0, -50, 50, 5), Some((0, false)));
        assert_eq!(clamp_jet_to_channel(-45, -50, 50, 5), Some((-45, true)));
        assert_eq!(clamp_jet_to_channel(60, -50, 50, 5), Some((45, true)));
        assert_eq!(clamp_jet_to_channel(0, -5, 5, 5), None);
        assert_eq!(clamp_jet_to_channel(0, -50, 50, -1), None);
    }
}
