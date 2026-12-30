//! Grammar selection and syntax-tree folding (#1535).
#![cfg(all(feature = "grammars", not(target_arch = "wasm32")))]

use srx_editor::syntax::{Grammar, analyze};
use srx_editor::{FoldIndex, FoldRegionKind};

#[test]
fn for_path_selects_by_extension_without_case() {
    assert_eq!(Grammar::for_path("src/a.RS"), Some(Grammar::Rust));
    assert_eq!(Grammar::for_path("a.tsx"), Some(Grammar::Tsx));
    assert_eq!(Grammar::for_path("a.mts"), Some(Grammar::TypeScript));
    assert_eq!(Grammar::for_path("Makefile"), None);
    assert_eq!(Grammar::for_path("notes.txt"), None);
}

#[test]
fn syntax_folds_keep_manual_folds_and_collapsed_headers() {
    let source = "fn main() {\n    // hi\n}\n";
    let analysis = analyze(Grammar::Rust, source).unwrap_or_else(|e| panic!("{e}"));
    let mut folds = FoldIndex::new();
    assert!(folds.add_manual_fold(1, 2, false));
    folds.apply_syntax_folds(&analysis.folds);
    assert_eq!(folds.ranges()[0].kind, FoldRegionKind::Syntax);
    assert_eq!(folds.toggle_fold(0), Some(true));
    assert!(folds.is_line_hidden(1));
    assert!(
        folds
            .ranges()
            .iter()
            .any(|r| r.kind == FoldRegionKind::Manual)
    );

    folds.apply_syntax_folds(&analysis.folds);
    assert!(folds.is_collapsed(0), "a re-parse keeps collapsed headers");
}
