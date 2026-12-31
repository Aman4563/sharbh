/// Board waiting hostages into the helicopter cabin without exceeding capacity.
/// Returns `(boarded, remaining_waiting)`. If `onboard >= capacity`, returns `(0, waiting)`.
pub fn board_hostages(onboard: u32, waiting: u32, capacity: u32) -> (u32, u32) {
    let _ = (onboard, waiting, capacity);
    (0, waiting)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_hostage_boarding_to_cabin_capacity() {
        assert_eq!(board_hostages(2, 5, 8), (5, 0));
        assert_eq!(board_hostages(6, 5, 8), (2, 3));
        assert_eq!(board_hostages(8, 3, 8), (0, 3));
        assert_eq!(board_hostages(9, 3, 8), (0, 3));
        assert_eq!(board_hostages(0, 0, 8), (0, 0));
    }
}
