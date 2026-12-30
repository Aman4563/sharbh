//! Native `GPUI` proof-carrying review drawer state and actions (`RFC-A` Phase A2).

use crate::gpui_app::SharbhDesktopView;
use srx_kit::SurfaceError;
use srx_proto::{
    ReviewDecideReq, ReviewDisposition, ReviewFreezeReq, ReviewProofGetResp, ReviewQueueStatusResp,
    ReviewTier, WalkthroughPayload,
};

/// One row displayed inside the collapsible `Auto-Verified` drawer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AutoVerifiedReceiptRow {
    pub review_id: [u8; 16],
    pub trigger_sentence: String,
    pub claim_proven: String,
    pub unverified_assumptions: Vec<String>,
    pub batch_approval_required: bool,
    pub policy_epoch: u64,
    pub effective_frozen: bool,
}

/// Side-by-side walkthrough view projected for the active review item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkthroughStepView {
    pub review_id: [u8; 16],
    pub step_index: usize,
    pub step_count: usize,
    pub left_title: String,
    pub left_body: String,
    pub right_title: String,
    pub right_body: String,
    pub step_detail: String,
    pub replay_argv: Vec<String>,
}

/// State held on [`SharbhDesktopView`] for the Phase A2 proof-carrying review drawer.
#[derive(Debug, Clone, Default)]
pub struct DesktopReviewProofState {
    pub items: Vec<ReviewProofGetResp>,
    pub queue_status: Option<ReviewQueueStatusResp>,
    pub selected_review_id: Option<[u8; 16]>,
    /// Defaults to `false` so `Auto-Verified` items stay collapsed with a proof receipt.
    pub auto_verified_expanded: bool,
    pub walkthrough_step: usize,
    pub pending_decide_reqs: Vec<ReviewDecideReq>,
    pub pending_freeze_req: Option<ReviewFreezeReq>,
    pub last_action_status: Option<String>,
}

impl DesktopReviewProofState {
    /// Returns the number of navigable walkthrough steps for a proof response.
    pub fn step_count(item: &ReviewProofGetResp) -> usize {
        match &item.walkthrough {
            Some(WalkthroughPayload::Counterexample(card)) => card.state_steps.len(),
            Some(WalkthroughPayload::EscalationPath { .. }) => 1,
            None => 0,
        }
    }

    /// Returns the currently selected proof item, falling back to the first item.
    pub fn selected_item(&self) -> Option<&ReviewProofGetResp> {
        if let Some(id) = self.selected_review_id
            && let Some(found) = self.items.iter().find(|it| it.receipt.review_id == id)
        {
            return Some(found);
        }
        self.items.first()
    }

    /// Clamps `walkthrough_step` to valid bounds for the selected item.
    pub fn clamp_walkthrough_step(&mut self) {
        let count = self.selected_item().map_or(0, Self::step_count);
        if count == 0 {
            self.walkthrough_step = 0;
        } else if self.walkthrough_step >= count {
            self.walkthrough_step = count - 1;
        }
    }
}

impl SharbhDesktopView {
    /// Replaces loaded proof items in the native review drawer and clamps selection state.
    pub fn set_review_proof_items(
        &mut self,
        items: Vec<ReviewProofGetResp>,
        queue_status: Option<ReviewQueueStatusResp>,
    ) {
        self.review_proof.items = items;
        self.review_proof.queue_status = queue_status;
        if let Some(selected) = self.review_proof.selected_review_id
            && !self
                .review_proof
                .items
                .iter()
                .any(|it| it.receipt.review_id == selected)
        {
            self.review_proof.selected_review_id = None;
        }
        if self.review_proof.selected_review_id.is_none() {
            self.review_proof.selected_review_id = self
                .review_proof
                .items
                .first()
                .map(|it| it.receipt.review_id);
        }
        self.review_proof.clamp_walkthrough_step();
    }

    /// Toggles expansion of the collapsible `Auto-Verified` drawer.
    pub fn toggle_auto_verified_drawer(&mut self) -> bool {
        self.review_proof.auto_verified_expanded = !self.review_proof.auto_verified_expanded;
        let expanded = self.review_proof.auto_verified_expanded;
        self.review_proof.last_action_status = Some(if expanded {
            "Auto-Verified drawer expanded.".to_owned()
        } else {
            "Auto-Verified drawer collapsed.".to_owned()
        });
        expanded
    }

    /// Returns receipt summaries for all `Auto-Verified` items in the drawer.
    pub fn auto_verified_drawer_entries(&self) -> Vec<AutoVerifiedReceiptRow> {
        self.review_proof
            .items
            .iter()
            .filter(|it| it.receipt.tier == ReviewTier::AutoVerified)
            .map(|it| AutoVerifiedReceiptRow {
                review_id: it.receipt.review_id,
                trigger_sentence: it.receipt.trigger_sentence.clone(),
                claim_proven: it.receipt.claim_proven.clone(),
                unverified_assumptions: it.receipt.unverified_assumptions.clone(),
                batch_approval_required: it.receipt.batch_approval_required,
                policy_epoch: it.receipt.policy_epoch,
                effective_frozen: it.receipt.effective_frozen,
            })
            .collect()
    }

    /// Selects a review item by ID and resets its walkthrough step to `0`.
    pub fn select_review_proof_item(&mut self, review_id: [u8; 16]) -> bool {
        if !self
            .review_proof
            .items
            .iter()
            .any(|it| it.receipt.review_id == review_id)
        {
            return false;
        }
        self.review_proof.selected_review_id = Some(review_id);
        self.review_proof.walkthrough_step = 0;
        true
    }

    /// Steps the active side-by-side failure walkthrough forward or backward, clamped to bounds.
    pub fn step_review_walkthrough(&mut self, delta: isize) -> usize {
        let count = self
            .review_proof
            .selected_item()
            .map_or(0, DesktopReviewProofState::step_count);
        if count == 0 {
            self.review_proof.walkthrough_step = 0;
            return 0;
        }
        let max_idx = count - 1;
        let next = if delta >= 0 {
            self.review_proof
                .walkthrough_step
                .saturating_add(delta as usize)
                .min(max_idx)
        } else {
            self.review_proof
                .walkthrough_step
                .saturating_sub(delta.unsigned_abs())
        };
        self.review_proof.walkthrough_step = next;
        next
    }

    /// Builds a side-by-side view for the selected `Counterexample` or `EscalationPath`.
    pub fn side_by_side_walkthrough_view(&self) -> Option<WalkthroughStepView> {
        let item = self.review_proof.selected_item()?;
        let walkthrough = item.walkthrough.as_ref()?;
        let step_count = DesktopReviewProofState::step_count(item);
        let step_index = if step_count == 0 {
            0
        } else {
            self.review_proof.walkthrough_step.min(step_count - 1)
        };
        match walkthrough {
            WalkthroughPayload::Counterexample(card) => {
                let step_detail = card
                    .state_steps
                    .get(step_index)
                    .cloned()
                    .unwrap_or_else(|| card.concrete_input.clone());
                Some(WalkthroughStepView {
                    review_id: item.receipt.review_id,
                    step_index,
                    step_count,
                    left_title: "Expected".to_owned(),
                    left_body: card.expected.clone(),
                    right_title: "Actual".to_owned(),
                    right_body: card.actual.clone(),
                    step_detail,
                    replay_argv: card.replay_argv.clone(),
                })
            }
            WalkthroughPayload::EscalationPath {
                entry_symbol,
                protected_root,
                call_chain_summary,
                missing_edge_reason,
            } => Some(WalkthroughStepView {
                review_id: item.receipt.review_id,
                step_index: 0,
                step_count: 1,
                left_title: "Entry & Call Chain".to_owned(),
                left_body: format!("{entry_symbol}: {call_chain_summary}"),
                right_title: "Escalation Root".to_owned(),
                right_body: format!(
                    "{} ({missing_edge_reason})",
                    protected_root.as_deref().unwrap_or("none")
                ),
                step_detail: missing_edge_reason.clone(),
                replay_argv: Vec::new(),
            }),
        }
    }

    /// Queues `BatchApprove` CAS requests for every pending `Auto-Verified` item.
    ///
    /// Fails closed with [`SurfaceError::TvKioskReadOnly`] on read-only TV kiosk surfaces.
    pub fn batch_approve_auto_verified(&mut self) -> Result<Vec<ReviewDecideReq>, SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let mut reqs = Vec::new();
        for item in &self.review_proof.items {
            if item.receipt.tier == ReviewTier::AutoVerified && item.receipt.batch_approval_required
            {
                reqs.push(ReviewDecideReq {
                    review_id: item.receipt.review_id,
                    disposition: ReviewDisposition::BatchApprove,
                    expected_global_epoch: item.global_epoch,
                    expected_repo_epoch: item.repo_epoch,
                    expected_tier: item.receipt.tier,
                    expected_proof_bundle_blake3: item.proof_bundle_blake3,
                    expected_wave_digest: item.wave_digest,
                });
            }
        }
        self.review_proof.pending_decide_reqs.extend(reqs.clone());
        let msg = format!(
            "Queued batch approval for {} Auto-Verified item(s).",
            reqs.len()
        );
        self.review_proof.last_action_status = Some(msg.clone());
        self.status_message = msg;
        Ok(reqs)
    }

    /// Queues one CAS-preconditioned disposition mutation for `review_id`.
    ///
    /// Fails closed with [`SurfaceError::TvKioskReadOnly`] on read-only TV kiosk surfaces.
    pub fn decide_review_proof(
        &mut self,
        review_id: [u8; 16],
        disposition: ReviewDisposition,
    ) -> Result<ReviewDecideReq, SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        disposition
            .validate(None)
            .map_err(|msg| SurfaceError::Platform(msg.to_owned()))?;
        let item = self
            .review_proof
            .items
            .iter()
            .find(|it| it.receipt.review_id == review_id)
            .ok_or_else(|| SurfaceError::Platform("review item not found".to_owned()))?;
        let req = ReviewDecideReq {
            review_id,
            disposition,
            expected_global_epoch: item.global_epoch,
            expected_repo_epoch: item.repo_epoch,
            expected_tier: item.receipt.tier,
            expected_proof_bundle_blake3: item.proof_bundle_blake3,
            expected_wave_digest: item.wave_digest,
        };
        self.review_proof.pending_decide_reqs.push(req.clone());
        let msg = format!("Queued disposition {}.", req.disposition.as_str());
        self.review_proof.last_action_status = Some(msg.clone());
        self.status_message = msg;
        Ok(req)
    }

    /// Queues an emergency auto-clear freeze request (`0x0DDB`).
    ///
    /// Fails closed with [`SurfaceError::TvKioskReadOnly`] on read-only TV kiosk surfaces.
    pub fn freeze_review_autoclear(
        &mut self,
        scope_id: &str,
        reason: &str,
    ) -> Result<ReviewFreezeReq, SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let req = ReviewFreezeReq {
            scope_id: scope_id.to_owned(),
            reason: reason.to_owned(),
        };
        req.validate()
            .map_err(|msg| SurfaceError::Platform(msg.to_owned()))?;
        self.review_proof.pending_freeze_req = Some(req.clone());
        let msg = format!("Queued autoclear freeze for {scope_id}.");
        self.review_proof.last_action_status = Some(msg.clone());
        self.status_message = msg;
        Ok(req)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_proto::{CounterexampleCard, ReviewReceiptCard};

    fn make_view(kiosk_tv: bool) -> SharbhDesktopView {
        SharbhDesktopView::new(None, kiosk_tv, srx_icons::theme::ThemeId::SharbhDark, false)
    }

    fn auto_item(id: u8, batch_required: bool) -> ReviewProofGetResp {
        ReviewProofGetResp {
            receipt: ReviewReceiptCard {
                review_id: [id; 16],
                tier: ReviewTier::AutoVerified,
                trigger_sentence: "Mechanical rename only.".to_owned(),
                claim_proven: "Exact SCIP graph.".to_owned(),
                unverified_assumptions: vec!["No dynamic eval".to_owned()],
                batch_approval_required: batch_required,
                policy_epoch: 3,
                effective_frozen: false,
            },
            obligations: Vec::new(),
            walkthrough: None,
            walkthrough_cas_blake3: None,
            global_epoch: 2,
            repo_epoch: 3,
            proof_bundle_blake3: [id; 32],
            wave_digest: [id.wrapping_add(1); 32],
        }
    }

    fn counterexample_item(id: u8) -> ReviewProofGetResp {
        ReviewProofGetResp {
            receipt: ReviewReceiptCard {
                review_id: [id; 16],
                tier: ReviewTier::WalkthroughRequired,
                trigger_sentence: "Deterministic witness failed.".to_owned(),
                claim_proven: String::new(),
                unverified_assumptions: Vec::new(),
                batch_approval_required: false,
                policy_epoch: 4,
                effective_frozen: false,
            },
            obligations: Vec::new(),
            walkthrough: Some(WalkthroughPayload::Counterexample(CounterexampleCard {
                card_id: [id; 16],
                concrete_input: "x=-1".to_owned(),
                state_steps: vec![
                    "step 1: enter".to_owned(),
                    "step 2: branch".to_owned(),
                    "step 3: panic".to_owned(),
                ],
                expected: "Ok(0)".to_owned(),
                actual: "Err(underflow)".to_owned(),
                replay_argv: vec!["cargo".to_owned(), "test".to_owned(), "repro".to_owned()],
                anchor_digest: [0xAB; 32],
            })),
            walkthrough_cas_blake3: None,
            global_epoch: 2,
            repo_epoch: 4,
            proof_bundle_blake3: [id; 32],
            wave_digest: [id; 32],
        }
    }

    fn escalation_item(id: u8) -> ReviewProofGetResp {
        ReviewProofGetResp {
            receipt: ReviewReceiptCard {
                review_id: [id; 16],
                tier: ReviewTier::WalkthroughRequired,
                trigger_sentence: "Graph incomplete.".to_owned(),
                claim_proven: String::new(),
                unverified_assumptions: Vec::new(),
                batch_approval_required: false,
                policy_epoch: 4,
                effective_frozen: false,
            },
            obligations: Vec::new(),
            walkthrough: Some(WalkthroughPayload::EscalationPath {
                entry_symbol: "srx_policy::eval".to_owned(),
                protected_root: Some("crates/srx-policy".to_owned()),
                call_chain_summary: "handler -> eval".to_owned(),
                missing_edge_reason: "Partial".to_owned(),
            }),
            walkthrough_cas_blake3: None,
            global_epoch: 2,
            repo_epoch: 4,
            proof_bundle_blake3: [id; 32],
            wave_digest: [id; 32],
        }
    }

    #[test]
    fn collapsible_auto_verified_drawer_and_batch_approve() -> Result<(), SurfaceError> {
        let mut view = make_view(false);
        assert!(!view.review_proof.auto_verified_expanded);

        view.set_review_proof_items(
            vec![
                auto_item(1, true),
                auto_item(2, false),
                counterexample_item(3),
            ],
            None,
        );
        let receipts = view.auto_verified_drawer_entries();
        assert_eq!(receipts.len(), 2);
        assert_eq!(receipts[0].claim_proven, "Exact SCIP graph.");
        assert_eq!(receipts[0].unverified_assumptions, vec!["No dynamic eval"]);

        assert!(view.toggle_auto_verified_drawer());
        assert!(!view.toggle_auto_verified_drawer());

        let approved = view.batch_approve_auto_verified()?;
        assert_eq!(approved.len(), 1);
        assert_eq!(approved[0].review_id, [1; 16]);
        assert_eq!(approved[0].disposition, ReviewDisposition::BatchApprove);
        assert_eq!(approved[0].expected_global_epoch, 2);
        assert_eq!(approved[0].expected_repo_epoch, 3);
        assert_eq!(view.review_proof.pending_decide_reqs.len(), 1);
        Ok(())
    }

    #[test]
    fn walkthrough_navigation_supports_counterexample_and_escalation() {
        let mut view = make_view(false);
        view.set_review_proof_items(vec![counterexample_item(10), escalation_item(20)], None);

        assert!(view.select_review_proof_item([10; 16]));
        assert_eq!(view.step_review_walkthrough(-1), 0);
        assert_eq!(view.step_review_walkthrough(1), 1);
        assert_eq!(view.step_review_walkthrough(10), 2);

        let ce_view = view.side_by_side_walkthrough_view();
        assert!(ce_view.is_some());
        if let Some(v) = ce_view {
            assert_eq!(v.step_index, 2);
            assert_eq!(v.step_count, 3);
            assert_eq!(v.left_body, "Ok(0)");
            assert_eq!(v.right_body, "Err(underflow)");
            assert_eq!(v.step_detail, "step 3: panic");
        }

        assert!(view.select_review_proof_item([20; 16]));
        assert_eq!(view.step_review_walkthrough(5), 0);
        let esc_view = view.side_by_side_walkthrough_view();
        assert!(esc_view.is_some());
        if let Some(v) = esc_view {
            assert_eq!(v.step_index, 0);
            assert_eq!(v.step_count, 1);
            assert!(v.left_body.contains("srx_policy::eval"));
            assert!(v.right_body.contains("crates/srx-policy"));
        }
    }

    #[test]
    fn tv_kiosk_guard_denies_every_mutation_action() {
        let mut view = make_view(true);
        view.set_review_proof_items(vec![auto_item(1, true), counterexample_item(2)], None);

        assert_eq!(
            view.batch_approve_auto_verified(),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            view.decide_review_proof([2; 16], ReviewDisposition::FixCode),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert_eq!(
            view.freeze_review_autoclear("autoclear:global", "INC-42"),
            Err(SurfaceError::TvKioskReadOnly)
        );
        assert!(view.review_proof.pending_decide_reqs.is_empty());
        assert!(view.review_proof.pending_freeze_req.is_none());
    }
}
