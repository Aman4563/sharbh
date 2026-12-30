//! Dependency-claim gate: docs must not present a crate as shipped when `Cargo.lock` lacks it.

use srx_xtask::claims::{check, check_doc, parse_lock};
use std::path::Path;

const LOCK: &str = "\
[[package]]\nname = \"iroh-relay\"\nversion = \"1.7.0\"\n
[[package]]\nname = \"wasmtime\"\nversion = \"48.0.12\"\n
[[package]]\nname = \"gix\"\nversion = \"0.90.0\"\n
[[package]]\nname = \"windows-sys\"\nversion = \"0.59.0\"\n
[[package]]\nname = \"windows-sys\"\nversion = \"0.61.2\"\n
[[package]]\nname = \"webrtc\"\nversion = \"0.1.0\"\n";

fn findings(text: &str) -> Vec<String> {
    check_doc("doc.md", text, &parse_lock(LOCK))
}

#[test]
fn absent_watched_crate_is_reported_with_file_and_line() {
    let out = findings("# Title\nThe store wraps `loro`.\n");
    assert_eq!(out.len(), 1, "{out:?}");
    assert!(out[0].starts_with("doc.md:2: `loro`"), "{out:?}");
}

#[test]
fn absent_crate_outside_backticks_is_reported() {
    assert_eq!(findings("    Collab[\"loro 1.20 CRDT\"]\n").len(), 1);
    assert_eq!(findings("`ort::RunOptions::terminate()`\n").len(), 1);
}

#[test]
fn one_crate_is_reported_once_per_document() {
    assert_eq!(findings("`loro`\n`loro`\nloro\n").len(), 1);
}

#[test]
fn planned_line_covers_every_mention_in_the_document() {
    let text = "* **Planned, not in `Cargo.lock`:** `loro`, `ort`.\n`loro` and `ort`.\n";
    assert_eq!(findings(text), Vec::<String>::new());
}

#[test]
fn excluded_line_covers_a_retired_crate() {
    let text = "* **Excluded, not in `Cargo.lock`:** `rmcp`.\nRetire `rmcp 3.15.x`.\n";
    assert_eq!(findings(text), Vec::<String>::new());
}

#[test]
fn absent_versioned_claim_is_reported_without_a_watch_entry() {
    let out = findings("Pin `newcrate 2.1` here.\nAlso `other = \"=1.0.0\"`.\n");
    assert_eq!(out.len(), 2, "{out:?}");
}

#[test]
fn declaration_that_names_a_locked_crate_is_stale() {
    let out = findings("**Planned, not in `Cargo.lock`:** `wasmtime`.\n");
    assert_eq!(out.len(), 1, "{out:?}");
    assert!(out[0].contains("is in Cargo.lock"), "{out:?}");
}

#[test]
fn stale_version_of_a_locked_crate_is_reported() {
    for text in ["`iroh-relay 1.4.2`\n", "Relay[\"(iroh-relay 1.4.2)\"]\n"] {
        let out = findings(text);
        assert_eq!(out.len(), 1, "{text}: {out:?}");
        assert!(out[0].contains("1.7.0"), "{out:?}");
    }
}

#[test]
fn matching_version_forms_pass() {
    let text = "`wasmtime 48.0.x` `wasmtime 48.0.12` `gix 0.90/0.91` `windows-sys 0.61.2`\n\
                `wasmtime = \"=48.0.12\"` `gix 0.90+` shows 73.7 percent\n";
    assert_eq!(findings(text), Vec::<String>::new());
}

#[test]
fn names_match_whole_words_and_skip_paths() {
    let text = "support sort WebRTC loro-like [x](../dossiers/loro/README.md) `srx-ort`\n";
    assert_eq!(findings(text), Vec::<String>::new());
}

#[test]
fn alias_resolves_to_the_locked_crate_name() {
    assert_eq!(
        findings("`webrtc-rs` data channels\n"),
        Vec::<String>::new()
    );
    assert_eq!(findings("`mistral.rs` runtime\n").len(), 1);
}

#[test]
fn ranges_opcodes_and_tool_minimums_are_not_version_claims() {
    let text = "`postcard 0x0330..=0x0339` `bytes 0..24` `fish 4.0+` `ratio 2.5x`\n";
    assert_eq!(findings(text), Vec::<String>::new());
}

#[test]
fn repository_documents_match_cargo_lock() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    check(&root).unwrap_or_else(|e| panic!("{e}"));
}
