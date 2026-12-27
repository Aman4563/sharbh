//! Verifies that `srx-ui` uses morph concentric radius helpers instead of hardcoded GPUI rounded shortcuts.

use std::fs;
use std::path::Path;

fn scan_dir(dir: &Path, hits: &mut Vec<String>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display()));
    for entry in entries {
        let entry = entry.unwrap_or_else(|e| panic!("dir entry: {e}"));
        let path = entry.path();
        if path.is_dir() {
            scan_dir(&path, hits);
        } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            let content = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
            for (idx, line) in content.lines().enumerate() {
                for needle in [
                    ".rounded_sm(",
                    ".rounded_md(",
                    ".rounded_lg(",
                    ".rounded_xl(",
                ] {
                    if line.contains(needle) {
                        hits.push(format!("{}:{}: {}", path.display(), idx + 1, line.trim()));
                    }
                }
            }
        }
    }
}

#[test]
fn srx_ui_avoids_hardcoded_gpui_rounded_shortcuts() {
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut hits = Vec::new();
    scan_dir(&src_dir, &mut hits);
    assert!(
        hits.is_empty(),
        "found hardcoded GPUI rounded shortcuts:\n{}",
        hits.join("\n")
    );
}
