//! Kata 31: Compute Claimed Coverage Percentage (solution).

/// Return `None` when `total == 0`, else `(claimed.min(total) * 100) / total` using `u64`.
pub fn claim_coverage_pct(claimed: u32, total: u32) -> Option<u32> {
    if total == 0 {
        return None;
    }
    let clamped = u64::from(claimed.min(total));
    Some(((clamped * 100) / u64::from(total)) as u32)
}

#[test]
fn computes_claimed_coverage_percent() {
    assert_eq!(claim_coverage_pct(0, 100), Some(0));
    assert_eq!(claim_coverage_pct(75, 100), Some(75));
    assert_eq!(claim_coverage_pct(150, 100), Some(100));
    assert_eq!(claim_coverage_pct(u32::MAX, u32::MAX), Some(100));
    assert_eq!(claim_coverage_pct(10, 0), None);
}
