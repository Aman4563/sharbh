//! Proof-carrying `/review` view route, daemon bridge, and keybinding dispatcher (`RFC-A` Phase A2).

use crate::daemon::DaemonBridge;
#[cfg(unix)]
use crossterm::event::KeyModifiers;
use crossterm::event::{KeyCode, KeyEvent};
#[cfg(unix)]
use srx_proto::{
    LocalRpcClient, ReviewDecideReq, ReviewFreezeReq, ReviewProofGetReq, ReviewUnitListReq,
    ReviewUnitSummary, SocketPlane, rpc_kind,
};
use srx_proto::{
    ReviewDisposition, ReviewProofGetResp, ReviewQueueStatusResp, ReviewTier, WalkthroughPayload,
};

/// Available disposition options cycled in the TUI `/review` disposition prompt.
pub const REVIEW_DISPOSITION_OPTIONS: [&str; 4] =
    ["FixCode", "AcceptRisk", "BatchApprove", "BreakGlass"];

/// Outcome produced by dispatching one keyboard event inside the `/review` view route.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewKeyAction {
    /// Event was not consumed by `/review`.
    Ignored,
    /// Selection moved down (`j`).
    SelectedNext { index: usize },
    /// Selection moved up (`k`).
    SelectedPrev { index: usize },
    /// Walkthrough step moved forward (`n`).
    StepNext { step: usize },
    /// Walkthrough step moved backward (`p`).
    StepPrev { step: usize },
    /// Cleared `Auto-Verified` diff visibility toggled (`e`).
    ToggledClearedDiff { expanded: bool },
    /// Disposition prompt opened (`d`).
    OpenedDispositionPrompt,
    /// Disposition prompt denied because this surface is read-only (`TvKiosk`).
    DeniedReadOnly,
    /// Disposition prompt or `/review` route closed (`Esc`).
    Closed,
}

/// Complete client-side state for the proof-carrying `/review` TUI view route.
#[derive(Debug, Clone, Default)]
pub struct TuiReviewRouteState {
    pub active: bool,
    pub kiosk_readonly: bool,
    pub items: Vec<ReviewProofGetResp>,
    pub queue_status: Option<ReviewQueueStatusResp>,
    pub selected_index: usize,
    pub walkthrough_step: usize,
    pub show_cleared_diff: bool,
    pub disposition_prompt_open: bool,
    pub disposition_choice: usize,
    pub last_status: Option<String>,
}

impl TuiReviewRouteState {
    /// Creates a new inactive `/review` view route state.
    pub fn new(kiosk_readonly: bool) -> Self {
        Self {
            kiosk_readonly,
            ..Self::default()
        }
    }

    /// Returns items grouped strictly by review tier:
    /// `WalkthroughRequired`, `StandardReview`, then `AutoVerified`.
    pub fn ordered_items(&self) -> Vec<(ReviewTier, &ReviewProofGetResp)> {
        let mut out = Vec::with_capacity(self.items.len());
        for tier in [
            ReviewTier::WalkthroughRequired,
            ReviewTier::StandardReview,
            ReviewTier::AutoVerified,
        ] {
            for item in &self.items {
                if item.receipt.tier == tier {
                    out.push((tier, item));
                }
            }
        }
        out
    }

    /// Returns `(walkthrough_required, standard_review, auto_verified)` counts.
    pub fn tier_counts(&self) -> (usize, usize, usize) {
        let mut wt = 0usize;
        let mut std_rev = 0usize;
        let mut auto = 0usize;
        for item in &self.items {
            match item.receipt.tier {
                ReviewTier::WalkthroughRequired => wt += 1,
                ReviewTier::StandardReview => std_rev += 1,
                ReviewTier::AutoVerified => auto += 1,
            }
        }
        (wt, std_rev, auto)
    }

    /// Returns the currently selected proof item, if any.
    pub fn selected_item(&self) -> Option<&ReviewProofGetResp> {
        let ordered = self.ordered_items();
        ordered.get(self.selected_index).map(|(_, item)| *item)
    }

    /// Clamps `selected_index` and `walkthrough_step` to valid bounds.
    pub fn clamp_indices(&mut self) {
        let len = self.items.len();
        if len == 0 {
            self.selected_index = 0;
            self.walkthrough_step = 0;
            return;
        }
        if self.selected_index >= len {
            self.selected_index = len - 1;
        }
        let steps = self.selected_item().map_or(0, walkthrough_step_count);
        if steps == 0 {
            self.walkthrough_step = 0;
        } else if self.walkthrough_step >= steps {
            self.walkthrough_step = steps - 1;
        }
    }

    /// Attempts to open the disposition prompt, failing closed on `TvKiosk`.
    pub fn open_disposition_prompt(&mut self) -> Result<(), &'static str> {
        if self.kiosk_readonly {
            self.last_status = Some("Denied: TvKiosk surface is read-only.".to_owned());
            return Err("TvKioskReadOnly");
        }
        if self.items.is_empty() {
            self.last_status = Some("No review item selected.".to_owned());
            return Err("NoReviewItemSelected");
        }
        self.disposition_prompt_open = true;
        self.disposition_choice = 0;
        self.last_status =
            Some("Select disposition (FixCode/AcceptRisk/BatchApprove/BreakGlass).".to_owned());
        Ok(())
    }

    /// Validates and builds a [`ReviewDisposition`] selection, failing closed on `TvKiosk`.
    pub fn confirm_disposition(
        &mut self,
        disposition: ReviewDisposition,
    ) -> Result<ReviewDisposition, &'static str> {
        if self.kiosk_readonly {
            self.last_status = Some("Denied: TvKiosk surface is read-only.".to_owned());
            return Err("TvKioskReadOnly");
        }
        disposition.validate(None)?;
        self.disposition_prompt_open = false;
        self.last_status = Some(format!("Prepared disposition: {}", disposition.as_str()));
        Ok(disposition)
    }

    /// Renders compact plain-text lines suitable for TUI chat or panel display.
    pub fn summary_lines(&self) -> Vec<String> {
        let (wt, std_rev, auto) = self.tier_counts();
        let mut lines = Vec::new();
        if let Some(status) = &self.queue_status {
            lines.push(format!(
                "[review] load={}/{} paused={} frozen={} epochs=({},{})",
                status.pending_human_count,
                status.max_pending_human,
                status.dispatch_paused,
                status.effective_frozen,
                status.global_epoch,
                status.repo_epoch
            ));
        }
        lines.push(format!(
            "[review] Walkthrough Required ({wt}) | Standard Review ({std_rev}) | Auto-Verified ({auto})"
        ));
        if let Some(item) = self.selected_item() {
            let steps = walkthrough_step_count(item);
            let cleared_label = if self.show_cleared_diff {
                "expanded"
            } else {
                "collapsed"
            };
            lines.push(format!(
                "[review] sel={} tier={} step={}/{} cleared={cleared_label}: {}",
                self.selected_index,
                item.receipt.tier.as_str(),
                if steps == 0 {
                    0
                } else {
                    self.walkthrough_step + 1
                },
                steps,
                item.receipt.trigger_sentence
            ));
        }
        lines.push(
            "[review] keys: j/k items | n/p walkthrough steps | e toggle cleared diff | d disposition | Esc close"
                .to_owned(),
        );
        lines
    }
}

/// Returns the number of navigable walkthrough steps for a proof item.
pub fn walkthrough_step_count(item: &ReviewProofGetResp) -> usize {
    match &item.walkthrough {
        Some(WalkthroughPayload::Counterexample(card)) => card.state_steps.len(),
        Some(WalkthroughPayload::EscalationPath { .. }) => 1,
        None => 0,
    }
}

/// Dispatches `/review` view route keys (`j`/`k`/`n`/`p`/`e`/`d`/`Esc`).
pub fn dispatch_review_key(state: &mut TuiReviewRouteState, key: KeyEvent) -> ReviewKeyAction {
    if !state.active {
        return ReviewKeyAction::Ignored;
    }
    #[cfg(unix)]
    if key.modifiers.contains(KeyModifiers::CONTROL) || key.modifiers.contains(KeyModifiers::ALT) {
        return ReviewKeyAction::Ignored;
    }
    match key.code {
        KeyCode::Char('j') => {
            if !state.items.is_empty() && state.selected_index + 1 < state.items.len() {
                state.selected_index += 1;
                state.walkthrough_step = 0;
            }
            state.clamp_indices();
            ReviewKeyAction::SelectedNext {
                index: state.selected_index,
            }
        }
        KeyCode::Char('k') => {
            if state.selected_index > 0 {
                state.selected_index -= 1;
                state.walkthrough_step = 0;
            }
            state.clamp_indices();
            ReviewKeyAction::SelectedPrev {
                index: state.selected_index,
            }
        }
        KeyCode::Char('n') => {
            let steps = state.selected_item().map_or(0, walkthrough_step_count);
            if steps > 0 && state.walkthrough_step + 1 < steps {
                state.walkthrough_step += 1;
            }
            state.clamp_indices();
            ReviewKeyAction::StepNext {
                step: state.walkthrough_step,
            }
        }
        KeyCode::Char('p') => {
            if state.walkthrough_step > 0 {
                state.walkthrough_step -= 1;
            }
            state.clamp_indices();
            ReviewKeyAction::StepPrev {
                step: state.walkthrough_step,
            }
        }
        KeyCode::Char('e') => {
            state.show_cleared_diff = !state.show_cleared_diff;
            ReviewKeyAction::ToggledClearedDiff {
                expanded: state.show_cleared_diff,
            }
        }
        KeyCode::Char('d') => match state.open_disposition_prompt() {
            Ok(()) => ReviewKeyAction::OpenedDispositionPrompt,
            Err(_) => ReviewKeyAction::DeniedReadOnly,
        },
        KeyCode::Esc => {
            if state.disposition_prompt_open {
                state.disposition_prompt_open = false;
            } else {
                state.active = false;
            }
            ReviewKeyAction::Closed
        }
        _ => ReviewKeyAction::Ignored,
    }
}

/// Fetches the review queue summary from `srxd` (`CMD_REVIEW_QUEUE_STATUS = 0x0DDD`).
#[cfg(unix)]
pub fn fetch_review_queue_status(
    bridge: &DaemonBridge,
    repo_id: &str,
) -> Result<ReviewQueueStatusResp, String> {
    let sock = bridge.state_dir().join("client.sock");
    let mut client =
        LocalRpcClient::connect(&sock, SocketPlane::Client).map_err(|e| e.to_string())?;
    let payload = serde_json::to_vec(&serde_json::json!({ "repo_id": repo_id }))
        .map_err(|e| e.to_string())?;
    let raw = client
        .call_raw(rpc_kind::CMD_REVIEW_QUEUE_STATUS, payload)
        .map_err(|e| e.to_string())?;
    serde_json::from_slice(&raw).map_err(|e| e.to_string())
}

#[cfg(not(unix))]
pub fn fetch_review_queue_status(
    _bridge: &DaemonBridge,
    _repo_id: &str,
) -> Result<ReviewQueueStatusResp, String> {
    Err("UDS daemon bridge is only available on Unix".to_owned())
}

/// Lists review units from `srxd` (`CMD_REVIEW_UNIT_LIST = 0x0DD1`).
#[cfg(unix)]
pub fn fetch_review_units(
    bridge: &DaemonBridge,
    limit: u32,
) -> Result<Vec<ReviewUnitSummary>, String> {
    let sock = bridge.state_dir().join("client.sock");
    let mut client =
        LocalRpcClient::connect(&sock, SocketPlane::Client).map_err(|e| e.to_string())?;
    let payload = serde_json::to_vec(&ReviewUnitListReq {
        task_id: None,
        limit,
    })
    .map_err(|e| e.to_string())?;
    let raw = client
        .call_raw(rpc_kind::CMD_REVIEW_UNIT_LIST, payload)
        .map_err(|e| e.to_string())?;
    serde_json::from_slice(&raw).map_err(|e| e.to_string())
}

#[cfg(not(unix))]
pub fn fetch_review_units(
    _bridge: &DaemonBridge,
    _limit: u32,
) -> Result<Vec<srx_proto::ReviewUnitSummary>, String> {
    Err("UDS daemon bridge is only available on Unix".to_owned())
}

/// Fetches proof metadata and walkthrough payload (`CMD_REVIEW_PROOF_GET = 0x0DD9`).
#[cfg(unix)]
pub fn fetch_review_proof(
    bridge: &DaemonBridge,
    review_id: [u8; 16],
) -> Result<ReviewProofGetResp, String> {
    let sock = bridge.state_dir().join("client.sock");
    let mut client =
        LocalRpcClient::connect(&sock, SocketPlane::Client).map_err(|e| e.to_string())?;
    let payload =
        serde_json::to_vec(&ReviewProofGetReq { review_id }).map_err(|e| e.to_string())?;
    let raw = client
        .call_raw(rpc_kind::CMD_REVIEW_PROOF_GET, payload)
        .map_err(|e| e.to_string())?;
    serde_json::from_slice(&raw).map_err(|e| e.to_string())
}

#[cfg(not(unix))]
pub fn fetch_review_proof(
    _bridge: &DaemonBridge,
    _review_id: [u8; 16],
) -> Result<ReviewProofGetResp, String> {
    Err("UDS daemon bridge is only available on Unix".to_owned())
}

/// Submits a review disposition with CAS preconditions (`CMD_REVIEW_DECIDE = 0x0DDA`).
#[cfg(unix)]
pub fn decide_review(
    bridge: &DaemonBridge,
    req: &ReviewDecideReq,
    admin: bool,
) -> Result<serde_json::Value, String> {
    let plane = if admin || matches!(req.disposition, ReviewDisposition::BreakGlass { .. }) {
        SocketPlane::Admin
    } else {
        SocketPlane::Client
    };
    let sock_name = if plane == SocketPlane::Admin {
        "admin.sock"
    } else {
        "client.sock"
    };
    let sock = bridge.state_dir().join(sock_name);
    let mut client = LocalRpcClient::connect(&sock, plane).map_err(|e| e.to_string())?;
    let payload = serde_json::to_vec(req).map_err(|e| e.to_string())?;
    let raw = client
        .call_raw(rpc_kind::CMD_REVIEW_DECIDE, payload)
        .map_err(|e| e.to_string())?;
    serde_json::from_slice(&raw).map_err(|e| e.to_string())
}

#[cfg(not(unix))]
pub fn decide_review(
    _bridge: &DaemonBridge,
    _req: &srx_proto::ReviewDecideReq,
    _admin: bool,
) -> Result<serde_json::Value, String> {
    Err("UDS daemon bridge is only available on Unix".to_owned())
}

/// Triggers an emergency auto-clear freeze (`CMD_REVIEW_FREEZE_AUTOCLEAR = 0x0DDB`).
#[cfg(unix)]
pub fn freeze_autoclear(
    bridge: &DaemonBridge,
    req: &ReviewFreezeReq,
) -> Result<serde_json::Value, String> {
    let sock = bridge.state_dir().join("client.sock");
    let mut client =
        LocalRpcClient::connect(&sock, SocketPlane::Client).map_err(|e| e.to_string())?;
    let payload = serde_json::to_vec(req).map_err(|e| e.to_string())?;
    let raw = client
        .call_raw(rpc_kind::CMD_REVIEW_FREEZE_AUTOCLEAR, payload)
        .map_err(|e| e.to_string())?;
    serde_json::from_slice(&raw).map_err(|e| e.to_string())
}

#[cfg(not(unix))]
pub fn freeze_autoclear(
    _bridge: &DaemonBridge,
    _req: &srx_proto::ReviewFreezeReq,
) -> Result<serde_json::Value, String> {
    Err("UDS daemon bridge is only available on Unix".to_owned())
}

/// Refreshes `TuiReviewRouteState` from `srxd` via `0x0DDD`, `0x0DD1`, and `0x0DD9`.
pub fn refresh_review_state(
    state: &mut TuiReviewRouteState,
    bridge: &DaemonBridge,
    repo_id: &str,
    limit: u32,
) -> Result<(), String> {
    let status = fetch_review_queue_status(bridge, repo_id)?;
    let units = fetch_review_units(bridge, limit)?;
    let mut proofs = Vec::with_capacity(units.len());
    for unit in units {
        if let Ok(proof) = fetch_review_proof(bridge, unit.review_id) {
            proofs.push(proof);
        }
    }
    state.queue_status = Some(status);
    state.items = proofs;
    state.clamp_indices();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::KeyModifiers;
    use srx_proto::{CounterexampleCard, ReviewReceiptCard};
    use std::collections::BTreeSet;

    fn sample_item(id: u8, tier: ReviewTier, steps: Vec<&str>) -> ReviewProofGetResp {
        let walkthrough = if steps.is_empty() {
            None
        } else {
            Some(WalkthroughPayload::Counterexample(CounterexampleCard {
                card_id: [id; 16],
                concrete_input: "input-1".to_owned(),
                state_steps: steps.into_iter().map(str::to_owned).collect(),
                expected: "ok".to_owned(),
                actual: "err".to_owned(),
                replay_argv: vec!["cargo".to_owned(), "test".to_owned()],
                anchor_digest: [id; 32],
            }))
        };
        ReviewProofGetResp {
            receipt: ReviewReceiptCard {
                review_id: [id; 16],
                tier,
                trigger_sentence: format!("trigger-{id}"),
                claim_proven: "claim".to_owned(),
                unverified_assumptions: Vec::new(),
                batch_approval_required: tier == ReviewTier::AutoVerified,
                policy_epoch: 1,
                effective_frozen: false,
            },
            obligations: Vec::new(),
            walkthrough,
            walkthrough_cas_blake3: None,
            global_epoch: 1,
            repo_epoch: 1,
            proof_bundle_blake3: [id; 32],
            wave_digest: [id; 32],
        }
    }

    fn key(c: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
    }

    #[test]
    fn keybindings_are_conflict_free_and_dispatch_distinct_actions() {
        let mut state = TuiReviewRouteState::new(false);
        state.active = true;
        state.items = vec![
            sample_item(1, ReviewTier::AutoVerified, vec![]),
            sample_item(2, ReviewTier::WalkthroughRequired, vec!["s1", "s2", "s3"]),
        ];

        let mut seen = BTreeSet::new();
        for c in ['j', 'k', 'n', 'p', 'e', 'd'] {
            assert!(seen.insert(c), "duplicate keybinding {c}");
        }

        // First ordered item is WalkthroughRequired (id=2).
        assert_eq!(
            dispatch_review_key(&mut state, key('n')),
            ReviewKeyAction::StepNext { step: 1 }
        );
        assert_eq!(
            dispatch_review_key(&mut state, key('p')),
            ReviewKeyAction::StepPrev { step: 0 }
        );
        assert_eq!(
            dispatch_review_key(&mut state, key('e')),
            ReviewKeyAction::ToggledClearedDiff { expanded: true }
        );
        assert_eq!(
            dispatch_review_key(&mut state, key('j')),
            ReviewKeyAction::SelectedNext { index: 1 }
        );
        assert_eq!(
            dispatch_review_key(&mut state, key('k')),
            ReviewKeyAction::SelectedPrev { index: 0 }
        );
        assert_eq!(
            dispatch_review_key(&mut state, key('d')),
            ReviewKeyAction::OpenedDispositionPrompt
        );
        assert!(state.disposition_prompt_open);
        assert_eq!(
            dispatch_review_key(&mut state, KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE)),
            ReviewKeyAction::Closed
        );
        assert!(!state.disposition_prompt_open);
        assert!(state.active);
    }

    #[test]
    fn tier_grouping_orders_walkthrough_then_standard_then_auto() {
        let mut state = TuiReviewRouteState::new(false);
        state.items = vec![
            sample_item(1, ReviewTier::AutoVerified, vec![]),
            sample_item(2, ReviewTier::StandardReview, vec![]),
            sample_item(3, ReviewTier::WalkthroughRequired, vec!["a"]),
        ];
        assert_eq!(state.tier_counts(), (1, 1, 1));
        let ordered: Vec<ReviewTier> = state.ordered_items().into_iter().map(|(t, _)| t).collect();
        assert_eq!(
            ordered,
            vec![
                ReviewTier::WalkthroughRequired,
                ReviewTier::StandardReview,
                ReviewTier::AutoVerified,
            ]
        );
    }

    #[test]
    fn walkthrough_step_clamping_holds_bounds() {
        let mut state = TuiReviewRouteState::new(false);
        state.active = true;
        state.items = vec![sample_item(
            9,
            ReviewTier::WalkthroughRequired,
            vec!["step-1", "step-2"],
        )];

        assert_eq!(
            dispatch_review_key(&mut state, key('p')),
            ReviewKeyAction::StepPrev { step: 0 }
        );
        assert_eq!(
            dispatch_review_key(&mut state, key('n')),
            ReviewKeyAction::StepNext { step: 1 }
        );
        assert_eq!(
            dispatch_review_key(&mut state, key('n')),
            ReviewKeyAction::StepNext { step: 1 }
        );

        // EscalationPath has 1 step and clamps at 0.
        state.items = vec![ReviewProofGetResp {
            walkthrough: Some(WalkthroughPayload::EscalationPath {
                entry_symbol: "auth::check".to_owned(),
                protected_root: Some("crates/srx-policy".to_owned()),
                call_chain_summary: "a -> b".to_owned(),
                missing_edge_reason: "Partial".to_owned(),
            }),
            ..sample_item(10, ReviewTier::WalkthroughRequired, vec![])
        }];
        state.walkthrough_step = 4;
        state.clamp_indices();
        assert_eq!(state.walkthrough_step, 0);
    }

    #[test]
    fn tv_kiosk_denies_disposition_mutations() {
        let mut state = TuiReviewRouteState::new(true);
        state.active = true;
        state.items = vec![sample_item(1, ReviewTier::WalkthroughRequired, vec!["s1"])];

        assert_eq!(
            dispatch_review_key(&mut state, key('d')),
            ReviewKeyAction::DeniedReadOnly
        );
        assert!(!state.disposition_prompt_open);
        assert_eq!(
            state.confirm_disposition(ReviewDisposition::FixCode),
            Err("TvKioskReadOnly")
        );
    }
}
