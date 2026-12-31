#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Golden parity and fail-closed tests for `is_bootstrap_protected_path` (Checkpoint `0C`).

use srx_policy::{is_bootstrap_protected_path, is_protected_path, is_review_protected_path};
use std::fs;
use std::path::PathBuf;

#[test]
fn bootstrap_protected_path_matches_shared_golden_fixture() {
    let fixture_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join(".srx")
        .join("bootstrap-protected-paths.golden");
    let raw = fs::read_to_string(&fixture_path)
        .unwrap_or_else(|e| panic!("read golden fixture '{}': {e}", fixture_path.display()));
    let mut count = 0usize;
    for (line_no, line) in raw.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let (expected_label, rel_path) = trimmed
            .split_once(' ')
            .unwrap_or_else(|| panic!("invalid golden line {}: {trimmed:?}", line_no + 1));
        let expected = match expected_label {
            "protected" => true,
            "safe" => false,
            other => panic!("unknown label '{other}' at line {}", line_no + 1),
        };
        assert_eq!(
            is_bootstrap_protected_path(rel_path),
            expected,
            "mismatch at golden line {}: path={rel_path:?}",
            line_no + 1
        );
        count += 1;
    }
    assert!(count >= 40, "expected >= 40 golden vectors, got {count}");
}

#[test]
fn bootstrap_protected_path_is_strict_superset_and_fails_closed() {
    let sample_paths = [
        ".cargo/config.toml",
        "Cargo.lock",
        "crates/srx-policy/src/lib.rs",
        "crates/srx-store/src/ddl.rs",
        "crates/srx-web/src/auth/mod.rs",
        "crates/srx-kit/src/lib.rs",
        "tools/srx-flow/src/queue.rs",
        "crates/srx-agent/src/lib.rs",
        "design/bootstrap.md",
    ];
    for p in sample_paths {
        if is_protected_path(p) || is_review_protected_path(p) {
            assert!(
                is_bootstrap_protected_path(p),
                "bootstrap predicate must cover {p:?}"
            );
        }
    }

    // Fail closed on control, BiDi, invisible tag, whitespace, NUL, traversal, backslash, ADS, trailing dot/space.
    for bad in [
        "",
        "crates/srx-kit/src/lib.rs\u{202E}",
        "crates/srx-kit/src/lib.rs\u{E0001}",
        "crates/srx-kit/src/lib.rs\x1b",
        "crates/srx-kit/src/lib.rs\0",
        " crates/srx-kit/src/lib.rs",
        "crates/srx-kit/src/lib.rs ",
        "crates/srx-kit/../srx-editor/src/lib.rs",
        "crates\\srx-kit\\src\\lib.rs",
        "crates/srx-kit/src/lib.rs:ads",
        "crates/srx-kit/src/lib.rs.",
        "crates/srx-kit/src/lib.rs ",
    ] {
        assert!(
            is_bootstrap_protected_path(bad),
            "expected fail-closed true for {bad:?}"
        );
    }

    // Case-insensitive and leading ./ normalization.
    assert!(is_bootstrap_protected_path("./TOOLS/SRX-FLOW/SRC/GUARD.RS"));
    assert!(is_bootstrap_protected_path("/Crates/Srx-Agent/Src/Lib.rs"));
    assert!(!is_bootstrap_protected_path("./crates/srx-kit/src/lib.rs"));
}
