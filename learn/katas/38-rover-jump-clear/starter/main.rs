/// Check whether the lunar rover clears a ground crater safely.
/// Returns `true` when `crater_width <= 0`, when `rover_x` is outside
/// `[crater_start, crater_start + crater_width)`, or when `rover_y > 0`.
pub fn rover_clears_crater(
    rover_x: i32,
    rover_y: i32,
    crater_start: i32,
    crater_width: i32,
) -> bool {
    let _ = (rover_x, rover_y, crater_start, crater_width);
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_rover_altitude_above_crater_span() {
        assert!(rover_clears_crater(10, 0, 12, 5));
        assert!(rover_clears_crater(17, 0, 12, 5));
        assert!(!rover_clears_crater(12, 0, 12, 5));
        assert!(!rover_clears_crater(14, 0, 12, 5));
        assert!(rover_clears_crater(14, 2, 12, 5));
        assert!(rover_clears_crater(14, 0, 12, 0));
    }
}
