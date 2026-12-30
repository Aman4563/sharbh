//! Incident replay `/repro` view state and keybinding dispatcher (`RFC-C1`).

use crossterm::event::{KeyCode, KeyEvent};
use srx_proto::ReproInspectResp;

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
}
