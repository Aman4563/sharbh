//! Stateless-buffer terminal cursor tracker for `CMD_SESSION_READ_V2` (`PTY-25`).

use core::sync::atomic::{AtomicU64, Ordering};
use srx_proto::SessionReadV2Resp;

static PTY_CURSOR_RESYNC_TOTAL: AtomicU64 = AtomicU64::new(0);

/// Returns total terminal cursor reset events recorded across this process (`K-INV-12`).
pub fn pty_cursor_resync_total() -> u64 {
    PTY_CURSOR_RESYNC_TOTAL.load(Ordering::Relaxed)
}

/// Reason why a client must reset its terminal view from a `SessionReadV2Resp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorResetReason {
    /// The daemon restarted or replaced the session with a new `generation` epoch.
    GenerationChanged,
    /// The client fell behind `oldest_available_seq` or the daemon flagged `truncated`.
    Truncated,
    /// The client cursor `after_seq` exceeded the daemon `next_seq`.
    CursorAheadOfTail,
}

/// Action emitted after applying one [`SessionReadV2Resp`] to [`TerminalCursorTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorUpdate {
    /// Append `resp.data_utf8` to the active view.
    Append,
    /// Clear and rebuild the active view from `resp.data_utf8` for the stated reason.
    Reset(CursorResetReason),
    /// Output bytes are empty, but `alive` or `exit_code` changed.
    StateChange,
    /// No new output bytes and no session lifecycle change occurred.
    Idle,
}

/// Copyable cursor state for one `CMD_SESSION_READ_V2` stream (stores zero text bytes).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TerminalCursorTracker {
    expected_generation: Option<u64>,
    after_seq: u64,
    resync_count: u64,
    last_alive: Option<bool>,
    last_exit_code: Option<Option<i32>>,
}

impl TerminalCursorTracker {
    /// Creates a fresh tracker with no adopted generation and cursor `0`.
    pub const fn new() -> Self {
        Self {
            expected_generation: None,
            after_seq: 0,
            resync_count: 0,
            last_alive: None,
            last_exit_code: None,
        }
    }

    /// Returns the next sequence cursor to send in `SessionReadV2Req::after_seq`.
    pub const fn after_seq(&self) -> u64 {
        self.after_seq
    }

    /// Returns the adopted session generation, if at least one response arrived.
    pub const fn expected_generation(&self) -> Option<u64> {
        self.expected_generation
    }

    /// Returns total resets recorded on this tracker instance.
    pub const fn resync_count(&self) -> u64 {
        self.resync_count
    }

    /// Applies one `SessionReadV2Resp` and returns the required view update.
    ///
    /// Reset precedence: `GenerationChanged` > `Truncated` > `CursorAheadOfTail`.
    /// First read (`expected_generation == None`) adopts `resp.generation` without reset.
    pub fn apply(&mut self, resp: &SessionReadV2Resp) -> CursorUpdate {
        let reset_reason = if let Some(prev_gen) = self.expected_generation {
            if prev_gen != resp.generation {
                Some(CursorResetReason::GenerationChanged)
            } else if resp.truncated || self.after_seq < resp.oldest_available_seq {
                Some(CursorResetReason::Truncated)
            } else if self.after_seq > resp.next_seq {
                Some(CursorResetReason::CursorAheadOfTail)
            } else {
                None
            }
        } else {
            None
        };

        let is_first = self.expected_generation.is_none();
        let state_changed =
            self.last_alive != Some(resp.alive) || self.last_exit_code != Some(resp.exit_code);

        self.expected_generation = Some(resp.generation);
        self.after_seq = resp.next_seq;
        self.last_alive = Some(resp.alive);
        self.last_exit_code = Some(resp.exit_code);

        if let Some(reason) = reset_reason {
            self.resync_count = self.resync_count.saturating_add(1);
            PTY_CURSOR_RESYNC_TOTAL.fetch_add(1, Ordering::Relaxed);
            CursorUpdate::Reset(reason)
        } else if !resp.data_utf8.is_empty() {
            CursorUpdate::Append
        } else if (!is_first && state_changed) || (is_first && !resp.alive) {
            CursorUpdate::StateChange
        } else {
            CursorUpdate::Idle
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static COUNTER_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn resp(
        generation: u64,
        oldest_available_seq: u64,
        next_seq: u64,
        truncated: bool,
        data_utf8: &str,
        alive: bool,
        exit_code: Option<i32>,
    ) -> SessionReadV2Resp {
        SessionReadV2Resp {
            session_id: "sess-1".into(),
            generation,
            next_seq,
            oldest_available_seq,
            truncated,
            data_utf8: data_utf8.into(),
            alive,
            exit_code,
        }
    }

    #[test]
    fn first_read_adopts_generation_without_reset() {
        let _guard = COUNTER_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let before = pty_cursor_resync_total();
        let mut t = TerminalCursorTracker::new();
        let u = t.apply(&resp(42, 10, 12, true, "hello", true, None));
        assert_eq!(u, CursorUpdate::Append);
        assert_eq!(t.expected_generation(), Some(42));
        assert_eq!(t.after_seq(), 12);
        assert_eq!(t.resync_count(), 0);
        assert_eq!(pty_cursor_resync_total(), before);

        let mut t2 = TerminalCursorTracker::new();
        let u2 = t2.apply(&resp(7, 0, 0, false, "", false, Some(0)));
        assert_eq!(u2, CursorUpdate::StateChange);

        let mut t3 = TerminalCursorTracker::new();
        let u3 = t3.apply(&resp(7, 0, 0, false, "", true, None));
        assert_eq!(u3, CursorUpdate::Idle);
    }

    #[test]
    fn append_idle_and_state_change_transitions() {
        let mut t = TerminalCursorTracker::new();
        assert_eq!(
            t.apply(&resp(1, 0, 1, false, "a", true, None)),
            CursorUpdate::Append
        );
        assert_eq!(
            t.apply(&resp(1, 0, 1, false, "", true, None)),
            CursorUpdate::Idle
        );
        assert_eq!(
            t.apply(&resp(1, 0, 1, false, "", false, Some(2))),
            CursorUpdate::StateChange
        );
        assert_eq!(
            t.apply(&resp(1, 0, 1, false, "", false, Some(2))),
            CursorUpdate::Idle
        );
    }

    #[test]
    fn reset_precedence_and_counter_delta() {
        let _guard = COUNTER_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let before = pty_cursor_resync_total();
        let mut t = TerminalCursorTracker::new();
        assert_eq!(
            t.apply(&resp(1, 0, 10, false, "init", true, None)),
            CursorUpdate::Append
        );

        // GenerationChanged beats Truncated and CursorAheadOfTail.
        assert_eq!(
            t.apply(&resp(2, 50, 5, true, "new", true, None)),
            CursorUpdate::Reset(CursorResetReason::GenerationChanged)
        );
        assert_eq!(t.expected_generation(), Some(2));
        assert_eq!(t.after_seq(), 5);

        // Truncated beats CursorAheadOfTail.
        assert_eq!(
            t.apply(&resp(2, 10, 2, true, "gap", true, None)),
            CursorUpdate::Reset(CursorResetReason::Truncated)
        );
        assert_eq!(t.after_seq(), 2);

        // Implicit truncation when after_seq < oldest_available_seq.
        assert_eq!(
            t.apply(&resp(2, 8, 9, false, "ok", true, None)),
            CursorUpdate::Reset(CursorResetReason::Truncated)
        );
        assert_eq!(t.after_seq(), 9);

        // CursorAheadOfTail when generation matches and not truncated.
        assert_eq!(
            t.apply(&resp(2, 0, 4, false, "rewound", true, None)),
            CursorUpdate::Reset(CursorResetReason::CursorAheadOfTail)
        );
        assert_eq!(t.after_seq(), 4);
        assert_eq!(t.resync_count(), 4);
        assert_eq!(pty_cursor_resync_total(), before + 4);

        // Verify Copy + Clone + PartialEq + Eq bounds.
        let copy = t;
        assert_eq!(copy, t);
    }
}
