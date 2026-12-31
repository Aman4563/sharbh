//! Incident replay `/repro` view state and keybinding dispatcher (`RFC-C1`).

use crossterm::event::{KeyCode, KeyEvent};
use srx_proto::{ReproInspectResp, TwinLifecycleState, TwinStatusEntry};

/// Outcome produced by dispatching one keyboard event on the live incident twin badge (`RFC-C2`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TwinKeyAction {
    Ignored,
    Stop([u8; 16]),
}

/// Read-only TUI status badge for active/recent `RFC-C2` live incident twins.
#[derive(Debug, Clone, Default)]
pub struct TwinStatusBadgeState {
    pub active: Option<TwinStatusEntry>,
    pub read_only: bool,
}

impl TwinStatusBadgeState {
    /// Formats the compact status badge in Developer Vocabulary.
    pub fn format_badge(&self) -> Option<String> {
        let entry = self.active.as_ref()?;
        Some(format!(
            "live incident twin | {} | {} MiB | {} ms",
            entry.state.dev_label(),
            entry.memory_mib,
            entry.elapsed_ms
        ))
    }

    /// Handles `x` to request immediate teardown when the session is writable and twin is active.
    pub fn handle_key(&self, key: KeyEvent) -> TwinKeyAction {
        if self.read_only {
            return TwinKeyAction::Ignored;
        }
        let Some(entry) = self.active.as_ref() else {
            return TwinKeyAction::Ignored;
        };
        if entry.state == TwinLifecycleState::Active && key.code == KeyCode::Char('x') {
            return TwinKeyAction::Stop(entry.twin_id);
        }
        TwinKeyAction::Ignored
    }
}

/// Outcome produced by dispatching one keyboard event inside `/repro`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReproKeyAction {
    Ignored,
    MovedSelection(usize),
    RunOffline([u8; 16]),
    InspectDivergence([u8; 16]),
    Close,
}

/// View state for the TUI `/repro` panel.
#[derive(Debug, Clone, Default)]
pub struct ReproPaneState {
    pub open: bool,
    pub selected: usize,
    pub items: Vec<ReproInspectResp>,
    pub showing_divergence: bool,
}

impl ReproPaneState {
    /// Opens `/repro` and clamps selection to valid bounds.
    pub fn open_with_items(&mut self, items: Vec<ReproInspectResp>) {
        self.open = true;
        self.items = items;
        self.selected = self.selected.min(self.items.len().saturating_sub(1));
        self.showing_divergence = false;
    }

    /// Formats one summary row using Two-Vocabulary Developer terms.
    pub fn format_row(item: &ReproInspectResp) -> String {
        let decayed = if item.proof_decayed {
            " [assumption changed]"
        } else {
            ""
        };
        format!(
            "{} | {} | {}{}",
            item.trace_id,
            item.outcome.dev_label(),
            item.scrub_mode.dev_label(),
            decayed
        )
    }

    /// Handles `j`/`k` navigate, `r` run offline, `d` inspect divergence, and `Esc` close.
    pub fn handle_key(&mut self, key: KeyEvent) -> ReproKeyAction {
        if !self.open {
            return ReproKeyAction::Ignored;
        }
        match key.code {
            KeyCode::Char('j') | KeyCode::Down => {
                if self.items.is_empty() {
                    return ReproKeyAction::Ignored;
                }
                self.selected = (self.selected + 1).min(self.items.len() - 1);
                ReproKeyAction::MovedSelection(self.selected)
            }
            KeyCode::Char('k') | KeyCode::Up => {
                self.selected = self.selected.saturating_sub(1);
                ReproKeyAction::MovedSelection(self.selected)
            }
            KeyCode::Char('r') => self
                .items
                .get(self.selected)
                .map_or(ReproKeyAction::Ignored, |i| {
                    ReproKeyAction::RunOffline(i.repro_id)
                }),
            KeyCode::Char('d') => {
                if let Some(item) = self.items.get(self.selected) {
                    self.showing_divergence = !self.showing_divergence;
                    ReproKeyAction::InspectDivergence(item.repro_id)
                } else {
                    ReproKeyAction::Ignored
                }
            }
            KeyCode::Esc => {
                self.open = false;
                ReproKeyAction::Close
            }
            _ => ReproKeyAction::Ignored,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyModifiers;
    use srx_proto::{DivergencePoint, FidelityBadge, ReproOutcome, ScrubMode};

    fn sample(id: u8) -> ReproInspectResp {
        ReproInspectResp {
            repro_id: [id; 16],
            trace_id: format!("trace-{id}"),
            repo_id: "sharbh".to_owned(),
            linked_turn_id: [id; 16],
            tape_cas_blake3: [id; 32],
            outcome: ReproOutcome::TapeDiverged,
            scrub_mode: ScrubMode::PseudonymizedEphemeral,
            fidelity: FidelityBadge::default(),
            divergence: Some(DivergencePoint {
                turn_seq: 0,
                span_key: "http".to_owned(),
                reason: "mismatch".to_owned(),
            }),
            proof_decayed: true,
            created_ns: 1,
        }
    }

    #[test]
    fn repro_pane_navigation_actions_and_labels() {
        let mut state = ReproPaneState::default();
        state.open_with_items(vec![sample(1), sample(2)]);
        assert!(ReproPaneState::format_row(&state.items[0]).contains("replay mismatch"));
        assert!(ReproPaneState::format_row(&state.items[0]).contains("assumption changed"));
        assert_eq!(
            state.handle_key(KeyEvent::new(KeyCode::Char('j'), KeyModifiers::NONE)),
            ReproKeyAction::MovedSelection(1)
        );
        assert_eq!(
            state.handle_key(KeyEvent::new(KeyCode::Char('r'), KeyModifiers::NONE)),
            ReproKeyAction::RunOffline([2u8; 16])
        );
        assert_eq!(
            state.handle_key(KeyEvent::new(KeyCode::Char('d'), KeyModifiers::NONE)),
            ReproKeyAction::InspectDivergence([2u8; 16])
        );
        assert!(state.showing_divergence);
        assert_eq!(
            state.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            ReproKeyAction::Close
        );
        assert!(!state.open);
    }

    #[test]
    fn twin_badge_formats_developer_vocab_and_guards_readonly_stop() {
        let mut badge = TwinStatusBadgeState {
            active: Some(TwinStatusEntry {
                twin_id: [0x42; 16],
                repro_id: [0x11; 16],
                backend: srx_proto::TwinBackendKind::Mandrh,
                state: TwinLifecycleState::Active,
                memory_mib: 768,
                elapsed_ms: 1_250,
                skeleton_blake3: [0x22; 32],
            }),
            read_only: false,
        };
        let rendered = badge.format_badge().unwrap_or_default();
        assert!(rendered.contains("live incident twin"));
        assert!(rendered.contains("768 MiB"));
        assert!(rendered.contains("1250 ms"));
        assert_eq!(
            badge.handle_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
            TwinKeyAction::Stop([0x42; 16])
        );
        badge.read_only = true;
        assert_eq!(
            badge.handle_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE)),
            TwinKeyAction::Ignored
        );
    }
}
