//! The desktop editor document highlights and folds with native grammars (#1535).

use srx_editor::{TextBuffer as _, TokenQuality};
use srx_ui::EditorDocument;
use srx_ui::syntax::SyntaxRole;
use std::path::PathBuf;

/// `(file, source, needle, role of the needle, zero-based line that starts a fold)`.
type Sample = (&'static str, &'static str, &'static str, SyntaxRole, usize);

use SyntaxRole::{Comment, Keyword, Number, String as Str};

const SAMPLES: &[Sample] = &[
    ("a.rs", "fn main() {\n    // hi\n}\n", "// hi", Comment, 0),
    (
        "a.ts",
        "interface A {\n  b(): void;\n}\n",
        "interface",
        Keyword,
        0,
    ),
    (
        "a.tsx",
        "function App() {\n  return <p>x</p>;\n}\n",
        "function",
        Keyword,
        0,
    ),
    ("a.js", "function f() {\n  return 'a';\n}\n", "'a'", Str, 0),
    (
        "a.py",
        "def main():\n    # note\n    pass\n",
        "# note",
        Comment,
        0,
    ),
    (
        "a.go",
        "package main\nfunc main() {\n\t// hi\n}\n",
        "// hi",
        Comment,
        1,
    ),
    (
        "a.c",
        "int main(void) {\n  // hi\n  return 0;\n}\n",
        "// hi",
        Comment,
        0,
    ),
    (
        "a.cpp",
        "namespace n {\n// hi\n}\n",
        "namespace",
        Keyword,
        0,
    ),
    ("a.json", "{\n  \"a\": \"b\"\n}\n", "\"b\"", Str, 0),
    ("a.toml", "[pkg]\nname = \"x\"\n", "\"x\"", Str, 0),
    ("a.yaml", "a:\n  b: 1\n", "1", Number, 0),
    ("a.md", "# Title\n\ntext\n", "Title", Keyword, 0),
    (
        "a.html",
        "<div>\n  <!-- c -->\n</div>\n",
        "<!-- c",
        Comment,
        0,
    ),
    ("a.css", ".a {\n  /* c */\n}\n", "/* c", Comment, 0),
    ("a.sh", "f() {\n  # c\n}\n", "# c", Comment, 0),
    ("a.sql", "SELECT a\nFROM t;\n", "SELECT", Keyword, 0),
    (
        "a.zig",
        "pub fn main() void {\n    // c\n}\n",
        "// c",
        Comment,
        0,
    ),
];

fn workspace(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("srx-ui-grammars-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    dir
}

fn open(dir: &std::path::Path, name: &str, source: &str) -> EditorDocument {
    std::fs::write(dir.join(name), source).unwrap_or_else(|e| panic!("write {name}: {e}"));
    EditorDocument::open_confined(dir, name).unwrap_or_else(|e| panic!("open {name}: {e}"))
}

/// Quality and role of the token that covers the first byte of `needle`.
fn token_at(doc: &EditorDocument, needle: &str) -> Option<(TokenQuality, Option<SyntaxRole>)> {
    let end = doc.buffer.len_bytes();
    let text = doc.buffer.slice_utf8(srx_editor::ByteOffset(0)..end).ok()?;
    let at = text.find(needle)?;
    let line = text[..at].matches('\n').count();
    doc.syntax_tokens_for_line(line)
        .into_iter()
        .find(|t| t.range.start.0 <= at as u64 && (at as u64) < t.range.end.0)
        .map(|t| (t.quality, SyntaxRole::from_scope_id(t.scope_id)))
}

#[test]
fn every_language_highlights_and_folds_on_open() {
    let dir = workspace("open");
    let mut failures = Vec::new();
    for &(name, source, needle, role, fold_line) in SAMPLES {
        let mut doc = open(&dir, name, source);
        let token = token_at(&doc, needle);
        if token != Some((TokenQuality::TreeSitter, Some(role))) {
            failures.push(format!("{name}: {needle:?} want {role:?} got {token:?}"));
        }
        if !doc.folds.is_fold_start(fold_line as u64) {
            failures.push(format!("{name}: no fold at line {fold_line}"));
            continue;
        }
        doc.folds.toggle_fold(fold_line as u64);
        if !doc.folds.is_line_hidden(fold_line as u64 + 1) {
            failures.push(format!("{name}: fold hides nothing"));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn a_file_longer_than_the_eager_window_is_highlighted_and_folded_on_open() {
    let dir = workspace("long");
    let source = "def f():\n    # c\n    pass\n".repeat(100);
    let doc = open(&dir, "long.py", &source);
    assert!(doc.folds.is_fold_start(297));
    let line = doc.syntax_tokens_for_line(298);
    assert!(line.iter().any(|t| t.quality == TokenQuality::TreeSitter));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn edits_and_undo_reparse() {
    let dir = workspace("edit");
    let mut doc = open(&dir, "a.rs", "fn main() {\n    // hi\n}\n");
    doc.insert_text_at_cursor("// top\n", false)
        .unwrap_or_else(|e| panic!("insert: {e}"));
    let want = Some((TokenQuality::TreeSitter, Some(Comment)));
    assert_eq!(token_at(&doc, "// top"), want);
    assert!(doc.folds.is_fold_start(1));
    assert!(doc.undo(false).unwrap_or_else(|e| panic!("undo: {e}")));
    assert_eq!(token_at(&doc, "// hi"), want);
    assert!(doc.folds.is_fold_start(0));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_above_the_parse_limit_keeps_the_line_highlighter() {
    let dir = workspace("big");
    let source = format!("// {}\n", "x".repeat(1_000)).repeat(300);
    assert!(source.len() > 256 * 1024);
    let doc = open(&dir, "big.rs", &source);
    assert!(
        doc.syntax_tokens_for_line(0)
            .iter()
            .all(|t| t.quality == TokenQuality::Heuristic)
    );
    let _ = std::fs::remove_dir_all(&dir);
}
