//! Proof-carrying `ReviewUnit` tier evaluation, receipt cards, and redacted walkthroughs (`RFC-A`).

use crate::VerifyError;
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use srx_proto::{
    Bucket, CounterexampleCard, EvidenceRefKind, EvidenceRefStatus, EvidenceTier,
    GraphCompleteness, MAX_ASSUMPTION_ITEM_BYTES, MAX_ASSUMPTION_ITEMS, MAX_CLAIM_PROVEN_BYTES,
    MAX_TRIGGER_SENTENCE_BYTES, MAX_WALKTHROUGH_FIELD_BYTES, MAX_WALKTHROUGH_STEPS,
    MAX_WALKTHROUGH_TOTAL_BYTES, ObligationKind, ProofObligation, ReviewReceiptCard, ReviewTier,
    WalkthroughPayload, is_bidi_override, is_invisible_format,
};

const DEFAULT_HOLDOUT_FAILURE_CLASS: &str = "blind_holdout_assertion_failure";

/// Oracle visibility mode controlling whether raw witness fields may cross into a walkthrough.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WalkthroughOracleView {
    /// Author-visible deterministic witness (`proptest`, `cvc5`, `Miri`, `tpbt1_`/`tpbt2_`).
    AuthorView,
    /// Blind holdout oracle failure where raw witness payloads must be stripped.
    HoldoutBlind,
}

/// Deterministic verifier source allowed to ground a [`CounterexampleCard`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WitnessSource {
    Proptest,
    Cvc5,
    Miri,
    TpbtToken,
}

/// Input witness used to construct a [`WalkthroughPayload::Counterexample`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterexampleWitnessInput {
    pub card_id: [u8; 16],
    pub bucket: Bucket,
    pub source: WitnessSource,
    pub oracle_view: WalkthroughOracleView,
    pub opaque_failure_class: Option<String>,
    pub concrete_input: String,
    pub state_steps: Vec<String>,
    pub expected: String,
    pub actual: String,
    pub replay_argv: Vec<String>,
    pub anchor_digest: [u8; 32],
}

/// Input used to construct a [`WalkthroughPayload::EscalationPath`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EscalationPathInput {
    pub entry_symbol: String,
    pub protected_root: Option<String>,
    pub call_chain: Vec<String>,
    pub missing_edge_reason: String,
}

/// Tagged walkthrough builder input (`Counterexample` or `Escalation`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WalkthroughInput {
    Counterexample(CounterexampleWitnessInput),
    Escalation(EscalationPathInput),
}

/// Returns `true` only when `bucket`/`tier` evidence is deterministic enough to satisfy an obligation.
pub fn can_bucket_satisfy_obligation(bucket: Bucket, tier: EvidenceTier) -> bool {
    bucket == Bucket::Deterministic
        && !matches!(tier, EvidenceTier::Unverified | EvidenceTier::Heuristic)
}

/// Returns `true` only when `bucket`/`tier` evidence may auto-clear `obligation_kind`.
///
/// `Bucket::NonDeterministic`, `Unverified`, `Heuristic`, `DynamicTest`, and
/// `ObligationKind::DeterministicCheck` never auto-clear.
pub fn can_evidence_auto_clear(
    bucket: Bucket,
    tier: EvidenceTier,
    obligation_kind: ObligationKind,
) -> bool {
    if bucket != Bucket::Deterministic {
        return false;
    }
    match obligation_kind {
        ObligationKind::DeterministicCheck => false,
        ObligationKind::FormalProof => tier == EvidenceTier::FormalProof,
        ObligationKind::FormatOnly | ObligationKind::DocsOnly | ObligationKind::ScipExactRename => {
            matches!(tier, EvidenceTier::BoundedProof | EvidenceTier::FormalProof)
        }
    }
}

fn contains_forbidden_text_char(raw: &str) -> bool {
    raw.chars().any(|c| {
        is_bidi_override(c) || is_invisible_format(c) || (c.is_control() && c != '\n' && c != '\t')
    })
}

fn ensure_clean_text(field: &str, raw: &str) -> Result<(), VerifyError> {
    if contains_forbidden_text_char(raw) {
        return Err(VerifyError::InvalidInput(format!(
            "{field} contains forbidden BiDi, invisible, or control characters"
        )));
    }
    Ok(())
}

fn sanitize_inline_fragment(raw: &str, matcher: &LinearSecretMatcher) -> String {
    let stripped: String = raw
        .chars()
        .filter(|c| !is_bidi_override(*c) && !is_invisible_format(*c) && !c.is_control())
        .collect();
    matcher.redact(&stripped).0
}

fn truncate_utf8(raw: &str, max_bytes: usize) -> String {
    if raw.len() <= max_bytes {
        return raw.to_owned();
    }
    let mut end = max_bytes;
    while end > 0 && !raw.is_char_boundary(end) {
        end -= 1;
    }
    raw[..end].to_owned()
}

fn redact_and_cap(raw: &str, max_bytes: usize, matcher: &LinearSecretMatcher) -> String {
    let redacted = matcher.redact(raw).0;
    truncate_utf8(&redacted, max_bytes)
}

fn format_protected_root_trigger(first_hit: &str, matcher: &LinearSecretMatcher) -> String {
    const PREFIX: &str = "Reverse call graph reaches protected root `";
    const SUFFIX: &str = "`.";
    let budget = MAX_TRIGGER_SENTENCE_BYTES.saturating_sub(PREFIX.len() + SUFFIX.len());
    let sanitized = sanitize_inline_fragment(first_hit, matcher);
    let clean = if sanitized.trim().is_empty() {
        "protected"
    } else {
        sanitized.trim()
    };
    let clipped = truncate_utf8(clean, budget);
    format!("{PREFIX}{clipped}{SUFFIX}")
}

fn project_state_steps(steps: &[String]) -> Vec<String> {
    let non_empty: Vec<&String> = steps.iter().filter(|s| !s.trim().is_empty()).collect();
    let len = non_empty.len();
    if len <= MAX_WALKTHROUGH_STEPS {
        return non_empty.into_iter().cloned().collect();
    }
    let indices = [0, 1, len / 2, len - 2, len - 1];
    indices.into_iter().map(|i| non_empty[i].clone()).collect()
}

fn enforce_counterexample_total_cap(card: &mut CounterexampleCard) {
    while card.total_text_bytes() > MAX_WALKTHROUGH_TOTAL_BYTES {
        let excess = card.total_text_bytes() - MAX_WALKTHROUGH_TOTAL_BYTES;
        if let Some(target) = find_largest_reducible_field(card) {
            let min_len = target.min_len;
            let new_len = target.value.len().saturating_sub(excess).max(min_len);
            if new_len < target.value.len() {
                *target.value = truncate_utf8(target.value, new_len);
                continue;
            }
        }
        break;
    }
}

struct ReducibleField<'a> {
    value: &'a mut String,
    min_len: usize,
}

fn find_largest_reducible_field<'a>(
    card: &'a mut CounterexampleCard,
) -> Option<ReducibleField<'a>> {
    let mut best_len = 0usize;
    let mut best_idx: Option<usize> = None;

    let check = |cur_len: usize,
                 min_len: usize,
                 idx: usize,
                 best_len: &mut usize,
                 best_idx: &mut Option<usize>| {
        if cur_len > min_len && cur_len > *best_len {
            *best_len = cur_len;
            *best_idx = Some(idx);
        }
    };

    check(card.actual.len(), 0, 0, &mut best_len, &mut best_idx);
    check(card.expected.len(), 0, 1, &mut best_len, &mut best_idx);
    check(
        card.concrete_input.len(),
        1,
        2,
        &mut best_len,
        &mut best_idx,
    );
    for (i, step) in card.state_steps.iter().enumerate() {
        check(step.len(), 1, 10 + i, &mut best_len, &mut best_idx);
    }
    for (i, arg) in card.replay_argv.iter().enumerate() {
        check(arg.len(), 1, 100 + i, &mut best_len, &mut best_idx);
    }

    match best_idx? {
        0 => Some(ReducibleField {
            value: &mut card.actual,
            min_len: 0,
        }),
        1 => Some(ReducibleField {
            value: &mut card.expected,
            min_len: 0,
        }),
        2 => Some(ReducibleField {
            value: &mut card.concrete_input,
            min_len: 1,
        }),
        idx if (10..100).contains(&idx) => {
            let value = card.state_steps.get_mut(idx - 10)?;
            Some(ReducibleField { value, min_len: 1 })
        }
        idx if idx >= 100 => {
            let value = card.replay_argv.get_mut(idx - 100)?;
            Some(ReducibleField { value, min_len: 1 })
        }
        _ => None,
    }
}

fn obligation_qualifies_auto_verified(ob: &ProofObligation) -> bool {
    if ob.validate().is_err() || !ob.satisfied || ob.evidence_refs.is_empty() {
        return false;
    }
    if !matches!(
        ob.kind,
        ObligationKind::FormatOnly
            | ObligationKind::DocsOnly
            | ObligationKind::ScipExactRename
            | ObligationKind::FormalProof
    ) {
        return false;
    }
    let all_refs_valid = ob.evidence_refs.iter().all(|ev| {
        ev.status == EvidenceRefStatus::Passed
            && ev.producer_tier <= 2
            && matches!(
                ev.kind,
                EvidenceRefKind::Lane0Mechanical
                    | EvidenceRefKind::ScipGraph
                    | EvidenceRefKind::FormalProof
            )
    });
    if !all_refs_valid {
        return false;
    }
    if ob.kind == ObligationKind::FormalProof {
        ob.evidence_refs
            .iter()
            .any(|ev| ev.kind == EvidenceRefKind::FormalProof)
    } else {
        true
    }
}

/// Evaluates the discrete [`ReviewTier`] and deterministic one-sentence trigger.
///
/// Escalation rules are checked in strict severity order so the first matching rule sets
/// `trigger_sentence` (`<= MAX_TRIGGER_SENTENCE_BYTES`).
pub fn evaluate_review_tier(
    obligations: &[ProofObligation],
    protected_hits: &[String],
    unsafe_leaf: bool,
    completeness: GraphCompleteness,
    assertions_dropped: bool,
    cone_overlap: bool,
) -> (ReviewTier, String) {
    let matcher = LinearSecretMatcher::default();

    if obligations.is_empty() {
        return (
            ReviewTier::WalkthroughRequired,
            "No proof obligations exist for this review item.".to_owned(),
        );
    }
    if obligations.iter().any(|ob| {
        ob.evidence_refs
            .iter()
            .any(|ev| ev.status == EvidenceRefStatus::CounterexampleFound)
    }) {
        return (
            ReviewTier::WalkthroughRequired,
            "Deterministic verifier found a failing counterexample.".to_owned(),
        );
    }
    if assertions_dropped {
        return (
            ReviewTier::WalkthroughRequired,
            "Patch drops test assertions without approval.".to_owned(),
        );
    }
    if unsafe_leaf {
        return (
            ReviewTier::WalkthroughRequired,
            "Change touches an unsafe leaf boundary.".to_owned(),
        );
    }
    if let Some(first_hit) = protected_hits.first() {
        return (
            ReviewTier::WalkthroughRequired,
            format_protected_root_trigger(first_hit, &matcher),
        );
    }
    if completeness != GraphCompleteness::Exact {
        let msg = match completeness {
            GraphCompleteness::Exact => unreachable!(),
            GraphCompleteness::Partial => "Call graph is partial; impact analysis is incomplete.",
            GraphCompleteness::Truncated => "Reverse call graph exceeded traversal limits.",
            GraphCompleteness::UnsupportedLang => "Changed language lacks SCIP call graph support.",
        };
        return (ReviewTier::WalkthroughRequired, msg.to_owned());
    }
    if cone_overlap {
        return (
            ReviewTier::WalkthroughRequired,
            "Parallel review items overlap on the same symbol cone.".to_owned(),
        );
    }
    if obligations.iter().any(|ob| {
        ob.evidence_refs
            .iter()
            .any(|ev| ev.status == EvidenceRefStatus::Failed)
    }) {
        return (
            ReviewTier::WalkthroughRequired,
            "Verification check failed for a proof obligation.".to_owned(),
        );
    }

    if obligations.iter().all(obligation_qualifies_auto_verified) {
        return (
            ReviewTier::AutoVerified,
            "All mechanical or formal obligations passed on an exact call graph.".to_owned(),
        );
    }

    let needs_human_proof = obligations.iter().any(|ob| {
        !ob.satisfied
            || ob.evidence_refs.is_empty()
            || ob.evidence_refs.iter().any(|ev| {
                matches!(
                    ev.status,
                    EvidenceRefStatus::Pending | EvidenceRefStatus::Incomplete
                )
            })
    });
    let sentence = if needs_human_proof {
        "Proof obligations require human verification before approval."
    } else {
        "Behavioral change passed deterministic checks and requires standard review."
    };
    (ReviewTier::StandardReview, sentence.to_owned())
}

/// Builds a redacted, bounded [`WalkthroughPayload`] from a deterministic witness or escalation path.
pub fn build_walkthrough_payload(
    input: &WalkthroughInput,
) -> Result<WalkthroughPayload, VerifyError> {
    let matcher = LinearSecretMatcher::default();
    let payload = match input {
        WalkthroughInput::Counterexample(w) => {
            if w.bucket != Bucket::Deterministic {
                return Err(VerifyError::PolicyDenied(
                    "only Bucket::Deterministic witnesses may build a CounterexampleCard"
                        .to_owned(),
                ));
            }
            let card = match w.oracle_view {
                WalkthroughOracleView::HoldoutBlind => {
                    let raw_class = w
                        .opaque_failure_class
                        .as_deref()
                        .unwrap_or(DEFAULT_HOLDOUT_FAILURE_CLASS);
                    ensure_clean_text("opaque_failure_class", raw_class)?;
                    let class_clean = redact_and_cap(
                        if raw_class.trim().is_empty() {
                            DEFAULT_HOLDOUT_FAILURE_CLASS
                        } else {
                            raw_class.trim()
                        },
                        128,
                        &matcher,
                    );
                    CounterexampleCard {
                        card_id: w.card_id,
                        concrete_input: format!("[redacted holdout input; class={class_clean}]"),
                        state_steps: vec![format!(
                            "Holdout check failed with opaque class: {class_clean}"
                        )],
                        expected: "[redacted holdout expectation]".to_owned(),
                        actual: format!("[redacted holdout outcome; class={class_clean}]"),
                        replay_argv: Vec::new(),
                        anchor_digest: w.anchor_digest,
                    }
                }
                WalkthroughOracleView::AuthorView => {
                    ensure_clean_text("concrete_input", &w.concrete_input)?;
                    ensure_clean_text("expected", &w.expected)?;
                    ensure_clean_text("actual", &w.actual)?;
                    for step in &w.state_steps {
                        ensure_clean_text("state_steps", step)?;
                    }
                    for arg in &w.replay_argv {
                        ensure_clean_text("replay_argv", arg)?;
                    }
                    let projected = project_state_steps(&w.state_steps);
                    let state_steps: Vec<String> = projected
                        .into_iter()
                        .map(|s| redact_and_cap(&s, MAX_WALKTHROUGH_FIELD_BYTES, &matcher))
                        .collect();
                    let replay_argv: Vec<String> = w
                        .replay_argv
                        .iter()
                        .filter(|a| !a.trim().is_empty())
                        .map(|a| redact_and_cap(a, MAX_WALKTHROUGH_FIELD_BYTES, &matcher))
                        .collect();
                    let mut card = CounterexampleCard {
                        card_id: w.card_id,
                        concrete_input: redact_and_cap(
                            &w.concrete_input,
                            MAX_WALKTHROUGH_FIELD_BYTES,
                            &matcher,
                        ),
                        state_steps,
                        expected: redact_and_cap(
                            &w.expected,
                            MAX_WALKTHROUGH_FIELD_BYTES,
                            &matcher,
                        ),
                        actual: redact_and_cap(&w.actual, MAX_WALKTHROUGH_FIELD_BYTES, &matcher),
                        replay_argv,
                        anchor_digest: w.anchor_digest,
                    };
                    enforce_counterexample_total_cap(&mut card);
                    card
                }
            };
            WalkthroughPayload::Counterexample(card)
        }
        WalkthroughInput::Escalation(e) => {
            ensure_clean_text("entry_symbol", &e.entry_symbol)?;
            if let Some(root) = &e.protected_root {
                ensure_clean_text("protected_root", root)?;
            }
            for node in &e.call_chain {
                ensure_clean_text("call_chain", node)?;
            }
            ensure_clean_text("missing_edge_reason", &e.missing_edge_reason)?;
            let joined = e
                .call_chain
                .iter()
                .filter(|n| !n.trim().is_empty())
                .map(|n| matcher.redact(n).0)
                .collect::<Vec<_>>()
                .join(" -> ");
            WalkthroughPayload::EscalationPath {
                entry_symbol: redact_and_cap(
                    &e.entry_symbol,
                    MAX_WALKTHROUGH_FIELD_BYTES,
                    &matcher,
                ),
                protected_root: e
                    .protected_root
                    .as_deref()
                    .map(|r| redact_and_cap(r, MAX_WALKTHROUGH_FIELD_BYTES, &matcher)),
                call_chain_summary: truncate_utf8(&joined, MAX_WALKTHROUGH_FIELD_BYTES),
                missing_edge_reason: redact_and_cap(
                    &e.missing_edge_reason,
                    MAX_WALKTHROUGH_FIELD_BYTES,
                    &matcher,
                ),
            }
        }
    };
    payload
        .validate()
        .map_err(|err| VerifyError::InvalidInput(err.to_owned()))?;
    Ok(payload)
}

/// Builds a validated [`ReviewReceiptCard`] applying freeze escalation and shadow-soak batch flags.
#[allow(clippy::too_many_arguments)]
pub fn build_review_receipt_card(
    review_id: [u8; 16],
    obligations: &[ProofObligation],
    protected_hits: &[String],
    unsafe_leaf: bool,
    completeness: GraphCompleteness,
    assertions_dropped: bool,
    cone_overlap: bool,
    policy_epoch: u64,
    effective_frozen: bool,
    shadow_soak_active: bool,
) -> Result<ReviewReceiptCard, VerifyError> {
    let matcher = LinearSecretMatcher::default();
    let (mut tier, mut trigger_sentence) = evaluate_review_tier(
        obligations,
        protected_hits,
        unsafe_leaf,
        completeness,
        assertions_dropped,
        cone_overlap,
    );
    if effective_frozen && tier == ReviewTier::AutoVerified {
        tier = ReviewTier::WalkthroughRequired;
        trigger_sentence = "Auto-clear is frozen by policy; walkthrough required.".to_owned();
    }
    let batch_approval_required = shadow_soak_active && tier == ReviewTier::AutoVerified;

    let claim_proven_raw = match tier {
        ReviewTier::AutoVerified => format!(
            "{} proof obligation(s) verified without protected-root reachability.",
            obligations.len()
        ),
        ReviewTier::StandardReview => format!(
            "{} obligation(s) recorded; standard human review required.",
            obligations.len()
        ),
        ReviewTier::WalkthroughRequired => "Walkthrough required before disposition.".to_owned(),
    };
    let claim_proven = redact_and_cap(&claim_proven_raw, MAX_CLAIM_PROVEN_BYTES, &matcher);

    let mut unverified_assumptions = Vec::new();
    for ob in obligations {
        if unverified_assumptions.len() >= MAX_ASSUMPTION_ITEMS {
            break;
        }
        let summary = ob.assumption_summary.trim();
        if !summary.is_empty() {
            let cleaned = sanitize_inline_fragment(summary, &matcher);
            let capped = truncate_utf8(cleaned.trim(), MAX_ASSUMPTION_ITEM_BYTES);
            if !capped.is_empty() {
                unverified_assumptions.push(capped);
            }
        }
    }

    let card = ReviewReceiptCard {
        review_id,
        tier,
        trigger_sentence: truncate_utf8(&trigger_sentence, MAX_TRIGGER_SENTENCE_BYTES),
        claim_proven,
        unverified_assumptions,
        batch_approval_required,
        policy_epoch,
        effective_frozen,
    };
    card.validate()
        .map_err(|err| VerifyError::InvalidInput(err.to_owned()))?;
    Ok(card)
}
