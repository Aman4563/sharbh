//! Anti-spoof attribute stripping, secret/PII scrubbing, and active-span budget checks.

use crate::error::TelemetryError;
pub use srx_policy::{REDACTED_MARKER, scrub_text_value, strip_control_and_bidi};
use srx_proto::{ActiveSpanBuckets, AdeSpanEvent};

/// Maximum attributes retained per scrubbed telemetry span.
pub const MAX_SPAN_ATTRS: usize = 64;
/// Number of server-stamped `srx.havo.*` telemetry attributes (`RFC-H1`).
pub const HAVO_SPAN_ATTR_COUNT: usize = 5;

/// Server-stamped numeric `HAVO` metrics appended after the `"srx."` spoof-drop loop (`RFC-H1`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HavoSpanMetrics {
    pub active_review_ms: u64,
    pub prompt_interrupts: u64,
    pub policy_approvals_shown: u64,
    pub assumptions_overridden: u64,
    pub verified_outcomes_merged: u64,
}
/// Maximum UTF-8 byte length of a scrubbed span operation name.
pub const MAX_SPAN_OP_BYTES: usize = 256;
/// Maximum UTF-8 byte length of a scrubbed span attribute key.
pub const MAX_SPAN_KEY_BYTES: usize = 128;
/// Maximum UTF-8 byte length of a scrubbed span attribute value.
pub const MAX_SPAN_VAL_BYTES: usize = 2_048;

const PROMPT_ALNUM_KEYS: &[&str] = &[
    "genaiprompt",
    "genaicompletion",
    "prompt",
    "completion",
    "toolargs",
    "rawprompt",
    "systemprompt",
    "userprompt",
    "llmprompt",
];

fn canonical_key_alnum(raw: &str) -> String {
    raw.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn truncate_utf8(input: &str, max_bytes: usize) -> String {
    if input.len() <= max_bytes {
        return input.to_owned();
    }
    let mut end = max_bytes;
    while end > 0 && !input.is_char_boundary(end) {
        end -= 1;
    }
    input[..end].to_owned()
}

/// Strips spoofed boundary headers (`CMP-18`), drops prompt text unless opted in,
/// and redacts secrets/PII (`CMP-17`) before local JSONL storage or OTLP export.
pub fn scrub_span_event(
    event: &AdeSpanEvent,
    include_prompt_text: bool,
    stamp_policy_applied: bool,
) -> (AdeSpanEvent, usize) {
    scrub_span_event_with_havo(event, include_prompt_text, stamp_policy_applied, None)
}

/// Additive [`scrub_span_event`] variant appending server-stamped `srx.havo.*` attributes (`RFC-H1`).
pub fn scrub_span_event_with_havo(
    event: &AdeSpanEvent,
    include_prompt_text: bool,
    stamp_policy_applied: bool,
    havo: Option<&HavoSpanMetrics>,
) -> (AdeSpanEvent, usize) {
    let mut redactions = 0usize;
    let (op_raw, op_hits) = scrub_text_value(&event.operation);
    let operation = truncate_utf8(&op_raw, MAX_SPAN_OP_BYTES);
    redactions += op_hits;

    let extra_havo = if havo.is_some() {
        HAVO_SPAN_ATTR_COUNT
    } else {
        0
    };
    let mut attrs = Vec::with_capacity(
        event.attrs.len().min(MAX_SPAN_ATTRS) + usize::from(stamp_policy_applied) + extra_havo,
    );
    for (k, v) in &event.attrs {
        let stripped_k = strip_control_and_bidi(k);
        let trimmed_k = stripped_k.trim();
        if trimmed_k.is_empty() {
            redactions += 1;
            continue;
        }
        let lower = trimmed_k.to_ascii_lowercase();
        let norm_lower = lower.trim_start_matches(['.', '_', '-']);
        let alnum = canonical_key_alnum(trimmed_k);
        if matches!(alnum.as_str(), "srxpolicyapplied" | "srxtelemetryrole")
            || lower.starts_with("srx.")
            || lower.starts_with("srx_")
            || lower.starts_with("srx-")
            || norm_lower.starts_with("srx.")
            || norm_lower.starts_with("srx_")
            || norm_lower.starts_with("srx-")
        {
            redactions += 1;
            continue;
        }
        if !include_prompt_text && PROMPT_ALNUM_KEYS.contains(&alnum.as_str()) {
            redactions += 1;
            continue;
        }
        if attrs.len() >= MAX_SPAN_ATTRS {
            redactions += 1;
            continue;
        }
        let (clean_k_raw, key_hits) = scrub_text_value(trimmed_k);
        let (clean_v_raw, hits) = scrub_text_value(v);
        redactions += key_hits + hits;
        attrs.push((
            truncate_utf8(&clean_k_raw, MAX_SPAN_KEY_BYTES),
            truncate_utf8(&clean_v_raw, MAX_SPAN_VAL_BYTES),
        ));
    }

    if stamp_policy_applied {
        attrs.push(("srx.policy_applied".to_owned(), "true".to_owned()));
    }
    if let Some(m) = havo {
        attrs.push((
            "srx.havo.active_review_ms".to_owned(),
            m.active_review_ms.to_string(),
        ));
        attrs.push((
            "srx.havo.prompt_interrupts".to_owned(),
            m.prompt_interrupts.to_string(),
        ));
        attrs.push((
            "srx.havo.policy_approvals_shown".to_owned(),
            m.policy_approvals_shown.to_string(),
        ));
        attrs.push((
            "srx.havo.assumptions_overridden".to_owned(),
            m.assumptions_overridden.to_string(),
        ));
        attrs.push((
            "srx.havo.verified_outcomes_merged".to_owned(),
            m.verified_outcomes_merged.to_string(),
        ));
    }

    (
        AdeSpanEvent {
            trace_id: event.trace_id,
            span_id: event.span_id,
            parent_span_id: event.parent_span_id,
            change_id: event.change_id,
            session_id: event.session_id,
            bucket: event.bucket,
            operation,
            start_unix_ns: event.start_unix_ns,
            end_unix_ns: event.end_unix_ns,
            status_ok: event.status_ok,
            dropped_spans_total: event.dropped_spans_total,
            attrs,
        },
        redactions,
    )
}

/// Enforces `llm_ms + remote_compute_ms + queue_ms + human_wait_ms + local_tool_ms <= duration_ms + 1`.
pub fn validate_active_span_buckets(
    buckets: &ActiveSpanBuckets,
    duration_ms: u64,
) -> Result<(), TelemetryError> {
    let sum_ms = buckets
        .llm_ms
        .saturating_add(buckets.remote_compute_ms)
        .saturating_add(buckets.queue_ms)
        .saturating_add(buckets.human_wait_ms)
        .saturating_add(buckets.local_tool_ms);
    if sum_ms > duration_ms.saturating_add(1) {
        return Err(TelemetryError::ActiveSpanBudgetExceeded {
            sum_ms,
            duration_ms,
        });
    }
    Ok(())
}
