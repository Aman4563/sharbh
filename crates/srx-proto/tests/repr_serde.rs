//! Freeze guard (`specs/proto.md`, gap `0A-1`): every unit `#[repr(u8)]` enum in
//! `srx-proto` derives `serde_repr::Serialize_repr` and `Deserialize_repr`.
//!
//! Plain `serde` derives ignore `#[repr(u8)]` and encode the variant index or
//! name. This test scans the crate source and fails on each offending enum.

use std::fs;
use std::path::{Path, PathBuf};

fn rust_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_sources(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// Returns the attribute block that sits directly above line `idx`.
fn attribute_block(lines: &[&str], idx: usize) -> String {
    let mut start = idx;
    while start > 0 {
        let prev = lines[start - 1].trim();
        let boundary = prev.is_empty()
            || prev == "}"
            || prev.ends_with("};")
            || (prev.ends_with(';') && !prev.starts_with("#["));
        if boundary {
            break;
        }
        start -= 1;
    }
    lines[start..=idx].join("\n")
}

/// Finds the `enum` declaration after line `idx` and returns its name and body.
fn enum_after(lines: &[&str], idx: usize) -> Option<(String, String, String)> {
    let mut decl = idx + 1;
    let mut attrs_after = String::new();
    while decl < lines.len() {
        let line = lines[decl].trim();
        if line.contains("enum ") && !line.starts_with("//") {
            break;
        }
        if line.starts_with("struct ")
            || line.starts_with("pub struct ")
            || line.contains(" struct ")
        {
            return None;
        }
        attrs_after.push_str(line);
        attrs_after.push('\n');
        decl += 1;
    }
    let header = lines.get(decl)?;
    let after_enum = header.split("enum ").nth(1)?;
    let name: String = after_enum
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    let mut depth = 0_i32;
    let mut body = String::new();
    let mut started = false;
    for line in &lines[decl..] {
        for ch in line.chars() {
            match ch {
                '{' => {
                    depth += 1;
                    if depth == 1 {
                        started = true;
                        continue;
                    }
                }
                '}' => {
                    depth -= 1;
                    if started && depth == 0 {
                        return Some((name, body, attrs_after));
                    }
                }
                _ => {}
            }
            if started && depth >= 1 {
                body.push(ch);
            }
        }
        if started {
            body.push('\n');
        }
    }
    None
}

/// Returns `true` when no variant carries tuple or struct fields.
fn is_unit_enum(body: &str) -> bool {
    body.lines()
        .map(str::trim)
        .filter(|l| !l.starts_with("#[") && !l.starts_with("//") && !l.starts_with(")]"))
        .map(|l| l.split('=').next().unwrap_or(""))
        .all(|l| !l.contains('(') && !l.contains('{'))
}

#[test]
fn every_unit_repr_u8_enum_derives_serde_repr() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_sources(&src, &mut files);
    files.sort();
    assert!(!files.is_empty(), "no sources under {}", src.display());

    let mut scanned = 0_usize;
    let mut offenders = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file).unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        for (idx, line) in lines.iter().enumerate() {
            if line.trim() != "#[repr(u8)]" {
                continue;
            }
            let Some((name, body, attrs_after)) = enum_after(&lines, idx) else {
                continue;
            };
            if !is_unit_enum(&body) {
                continue;
            }
            scanned += 1;
            let attrs = format!("{}\n{attrs_after}", attribute_block(&lines, idx));
            if !(attrs.contains("Serialize_repr") && attrs.contains("Deserialize_repr")) {
                offenders.push(format!(
                    "{}:{} enum {name}",
                    file.strip_prefix(&src).unwrap_or(file).display(),
                    idx + 1
                ));
            }
        }
    }
    assert!(scanned > 0, "scan found no unit #[repr(u8)] enums");
    assert!(
        offenders.is_empty(),
        "unit #[repr(u8)] enums without Serialize_repr/Deserialize_repr ({} of {scanned}):\n{}",
        offenders.len(),
        offenders.join("\n")
    );
}
