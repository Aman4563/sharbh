//! Shared zero-LLM `ContextIR` packet compiler for cross-family model switches (`ADR-0038` §4).

use srx_proto::{ContextIrPacket, InvariantHeader};
use std::collections::BTreeSet;

/// Wire schema version for zero-LLM cross-family [`ContextIrPacket`].
pub const CONTEXT_IR_SCHEMA_VER: u32 = 1;
/// Default token ceiling for compiled [`ContextIrPacket`].
pub const CONTEXT_IR_DEFAULT_MAX_TOKENS: u32 = 4_096;
/// Hard upper token ceiling for compiled [`ContextIrPacket`].
pub const CONTEXT_IR_HARD_MAX_TOKENS: u32 = 8_192;

/// Removes empty strings and duplicates while keeping the first occurrence order.
pub fn dedup_preserve_order(items: Vec<String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if !item.is_empty() && seen.insert(item.clone()) {
            out.push(item);
        }
    }
    out
}

fn strip_xml_block(mut input: String, open_tag: &str, close_tag: &str) -> String {
    while let Some(start) = input.find(open_tag) {
        if let Some(rel_end) = input[start..].find(close_tag) {
            let end = start + rel_end + close_tag.len();
            input.replace_range(start..end, "");
        } else {
            input.truncate(start);
            break;
        }
    }
    input
}

/// Removes `<think>...</think>` and `<reasoning>...</reasoning>` blocks from provider text.
pub fn strip_provider_reasoning_blocks(raw: &str) -> String {
    let no_think = strip_xml_block(raw.to_owned(), "<think>", "</think>");
    strip_xml_block(no_think, "<reasoning>", "</reasoning>")
        .trim()
        .to_owned()
}

/// Estimates token count for a [`ContextIrPacket`] using a 4-byte ceiling heuristic.
pub fn approx_ir_tokens(
    header: &InvariantHeader,
    goal: &str,
    touched_files: &[String],
    open_constraints: &[String],
) -> u32 {
    let mut bytes = goal.len();
    for item in header
        .active_invariant_ids
        .iter()
        .chain(header.failed_check_ids.iter())
        .chain(header.policy_denial_ids.iter())
        .chain(touched_files.iter())
        .chain(open_constraints.iter())
    {
        bytes = bytes.saturating_add(item.len()).saturating_add(4);
    }
    u32::try_from((bytes as u64).div_ceil(4)).unwrap_or(u32::MAX)
}

/// Compiles a zero-LLM [`ContextIrPacket`] clamped to `4_096..=8_192` tokens.
///
/// Deduplicates all header lists and never drops `invariant_header` entries.
pub fn compile_context_ir_packet(
    invariant_header: InvariantHeader,
    raw_goal: &str,
    touched_files: Vec<String>,
    open_constraints: Vec<String>,
    max_tokens: u32,
) -> ContextIrPacket {
    let cap = max_tokens.clamp(CONTEXT_IR_DEFAULT_MAX_TOKENS, CONTEXT_IR_HARD_MAX_TOKENS);
    let header = InvariantHeader {
        session_id: invariant_header.session_id,
        epoch: invariant_header.epoch,
        active_invariant_ids: dedup_preserve_order(invariant_header.active_invariant_ids),
        failed_check_ids: dedup_preserve_order(invariant_header.failed_check_ids),
        policy_denial_ids: dedup_preserve_order(invariant_header.policy_denial_ids),
        worktree_oid: invariant_header.worktree_oid,
    };
    let mut active_goal = strip_provider_reasoning_blocks(raw_goal);
    let mut touched_files = dedup_preserve_order(
        touched_files
            .into_iter()
            .map(|s| strip_provider_reasoning_blocks(&s))
            .collect(),
    );
    let mut open_constraints = dedup_preserve_order(
        open_constraints
            .into_iter()
            .map(|s| strip_provider_reasoning_blocks(&s))
            .collect(),
    );
    while approx_ir_tokens(&header, &active_goal, &touched_files, &open_constraints) > cap
        && !open_constraints.is_empty()
    {
        open_constraints.pop();
    }
    while approx_ir_tokens(&header, &active_goal, &touched_files, &open_constraints) > cap
        && !touched_files.is_empty()
    {
        touched_files.pop();
    }
    if approx_ir_tokens(&header, &active_goal, &touched_files, &open_constraints) > cap {
        let header_tokens = approx_ir_tokens(&header, "", &[], &[]);
        let avail_bytes = usize::try_from(cap.saturating_sub(header_tokens)).unwrap_or(0) * 4;
        let mut end = avail_bytes.min(active_goal.len());
        while end > 0 && !active_goal.is_char_boundary(end) {
            end -= 1;
        }
        active_goal.truncate(end);
    }
    let estimated_tokens =
        approx_ir_tokens(&header, &active_goal, &touched_files, &open_constraints);
    ContextIrPacket {
        schema_ver: CONTEXT_IR_SCHEMA_VER,
        invariant_header: header,
        active_goal,
        touched_files,
        open_constraints,
        estimated_tokens,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_header() -> InvariantHeader {
        InvariantHeader {
            session_id: [0x11; 16],
            epoch: 2,
            active_invariant_ids: vec![
                String::from("K-INV-22"),
                String::new(),
                String::from("K-INV-01"),
                String::from("K-INV-22"),
            ],
            failed_check_ids: vec![String::from("chk-a"), String::from("chk-a")],
            policy_denial_ids: vec![String::from("den-1"), String::new()],
            worktree_oid: [0x22; 32],
        }
    }

    #[test]
    fn strip_reasoning_removes_closed_multiple_and_unclosed_blocks() {
        assert_eq!(
            strip_provider_reasoning_blocks("  <think>secret</think>Ship fix  "),
            "Ship fix"
        );
        assert_eq!(
            strip_provider_reasoning_blocks(
                "<think>one</think>A <reasoning>two</reasoning>B <think>unclosed tail"
            ),
            "A B"
        );
        assert_eq!(
            strip_provider_reasoning_blocks("<reasoning>only hidden"),
            ""
        );
    }

    #[test]
    fn dedup_preserve_order_drops_empty_and_keeps_first_position() {
        let out = dedup_preserve_order(vec![
            String::new(),
            String::from("b"),
            String::from("a"),
            String::from("b"),
            String::from("c"),
            String::new(),
            String::from("a"),
        ]);
        assert_eq!(out, vec!["b", "a", "c"]);
    }

    #[test]
    fn compile_context_ir_packet_dedups_header_and_strips_fields() {
        let packet = compile_context_ir_packet(
            sample_header(),
            "<think>draft</think>Implement wave 2A",
            vec![
                String::from("a.rs"),
                String::from("<reasoning>x</reasoning>a.rs"),
                String::from("b.rs"),
            ],
            vec![
                String::from("no secrets"),
                String::from("<think>h</think>"),
                String::from("no secrets"),
            ],
            0,
        );
        assert_eq!(packet.schema_ver, CONTEXT_IR_SCHEMA_VER);
        assert_eq!(
            packet.invariant_header.active_invariant_ids,
            vec!["K-INV-22", "K-INV-01"]
        );
        assert_eq!(packet.invariant_header.failed_check_ids, vec!["chk-a"]);
        assert_eq!(packet.invariant_header.policy_denial_ids, vec!["den-1"]);
        assert_eq!(packet.active_goal, "Implement wave 2A");
        assert_eq!(packet.touched_files, vec!["a.rs", "b.rs"]);
        assert_eq!(packet.open_constraints, vec!["no secrets"]);
        assert_eq!(
            packet.estimated_tokens,
            approx_ir_tokens(
                &packet.invariant_header,
                &packet.active_goal,
                &packet.touched_files,
                &packet.open_constraints,
            )
        );
    }

    #[test]
    fn compile_context_ir_packet_clamps_budget_and_trims_utf8_safely() {
        let huge_goal = "é".repeat(30_000);
        let packet = compile_context_ir_packet(
            sample_header(),
            &huge_goal,
            vec![String::from("file.rs")],
            vec![String::from("constraint")],
            99_999,
        );
        assert!(packet.estimated_tokens <= CONTEXT_IR_HARD_MAX_TOKENS);
        assert!(packet.open_constraints.is_empty());
        assert!(packet.touched_files.is_empty());
        assert_eq!(
            packet.invariant_header.active_invariant_ids,
            vec!["K-INV-22", "K-INV-01"]
        );
        assert!(std::str::from_utf8(packet.active_goal.as_bytes()).is_ok());

        let under = compile_context_ir_packet(
            sample_header(),
            &"x".repeat(20_000),
            vec![String::from("file.rs")],
            vec![String::from("constraint")],
            64,
        );
        assert!(under.estimated_tokens <= CONTEXT_IR_DEFAULT_MAX_TOKENS);
        assert!(under.open_constraints.is_empty());
        assert!(under.touched_files.is_empty());
    }
}
