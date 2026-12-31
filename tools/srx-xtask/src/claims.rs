//! Pure-`std` dependency-claim gate (`cargo xtask docs check`).
//!
//! `README.md`, `design/roadmap.md`, and `specs/*.md` must not present a crate as
//! shipped when the root `Cargo.lock` does not hold it. A document states that
//! absence on one declaration line:
//!
//! - `**Planned, not in `Cargo.lock`:** `name`.` for later work.
//! - `**Excluded, not in `Cargo.lock`:** `name`.` for retired or replaced crates.
//!
//! The gate reports an undeclared absent crate, a declaration that names a locked
//! crate, and a version that no locked copy of the crate matches.

use crate::dispatch::read_regular_utf8_capped;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Crate names that the documents use without a version, as `(name in docs, name in Cargo.lock)`.
/// An entry stops to apply when the crate enters `Cargo.lock`.
const WATCHED: &[(&str, &str)] = &[
    (
        "agent-client-protocol-schema",
        "agent-client-protocol-schema",
    ),
    ("ast-grep-core", "ast-grep-core"),
    ("async-nats", "async-nats"),
    ("cedar-policy-symcc", "cedar-policy-symcc"),
    ("fastembed-rs", "fastembed"),
    ("harper-core", "harper-core"),
    ("jj-lib", "jj-lib"),
    ("k8s-openapi", "k8s-openapi"),
    ("kube", "kube"),
    ("loqui-g2p", "loqui-g2p"),
    ("loro", "loro"),
    ("lsp-types", "lsp-types"),
    ("mistral.rs", "mistralrs"),
    ("mistralrs", "mistralrs"),
    ("mls-rs", "mls-rs"),
    ("opencode-ai", "opencode-ai"),
    ("ort", "ort"),
    ("rmcp", "rmcp"),
    ("russh", "russh"),
    ("sherpa-onnx", "sherpa-onnx"),
    ("sqlite-vec", "sqlite-vec"),
    ("str0m", "str0m"),
    ("tokio-tungstenite", "tokio-tungstenite"),
    ("webrtc-rs", "webrtc"),
];

const DECLARATION: &str = "not in `Cargo.lock`:**";
const MAX_DOC_BYTES: u64 = 2 * 1024 * 1024;
const MAX_LOCK_BYTES: u64 = 8 * 1024 * 1024;

/// Locked package names with every locked version of each name.
pub type Lock = BTreeMap<String, BTreeSet<String>>;

/// Reads the `[[package]]` name and version pairs of a `Cargo.lock` body.
pub fn parse_lock(text: &str) -> Lock {
    let mut lock = Lock::new();
    let mut name: Option<&str> = None;
    for line in text.lines() {
        if line == "[[package]]" {
            name = None;
        } else if let Some(value) = quoted_value(line, "name = ") {
            name = Some(value);
        } else if let (Some(n), Some(version)) = (name, quoted_value(line, "version = ")) {
            lock.entry(n.to_owned())
                .or_default()
                .insert(version.to_owned());
        }
    }
    lock
}

fn quoted_value<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    line.strip_prefix(key)?.strip_prefix('"')?.strip_suffix('"')
}

fn is_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-' || c == '_'
}

/// `true` when `line` holds `name` as a whole word that is not a path segment.
fn mentions(line: &str, name: &str) -> bool {
    line.match_indices(name).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let after = line[at + name.len()..].chars().next();
        !before.is_some_and(|c| is_name_char(c) || c == '/') && !after.is_some_and(is_name_char)
    })
}

fn is_crate_name(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_lowercase())
        && word
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// `1.2`, `48.0.x`, or `2.0.0-rc.15`.
fn is_dotted_version(text: &str) -> bool {
    let core = text.split_once('-').map_or(text, |(core, _)| core);
    let is_number = |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit());
    let mut parts = core.split('.');
    parts.next().is_some_and(is_number)
        && core.contains('.')
        && parts.all(|part| part == "x" || is_number(part))
}

/// Strips requirement punctuation. Returns `None` for text that is not a version claim.
/// A `1.2+` minimum is not a claim. `0.90/0.91` claims either version.
fn version_of(word: &str) -> Option<&str> {
    let version = word.trim_matches(|c: char| matches!(c, '"' | '=' | '`' | '(' | ')' | ','));
    let version = version.trim_end_matches('.');
    version.split('/').all(is_dotted_version).then_some(version)
}

/// `name x.y` and `name = "=x.y"` claims inside inline code spans.
fn code_claims(line: &str) -> impl Iterator<Item = (&str, &str)> {
    line.split('`').skip(1).step_by(2).filter_map(|span| {
        let mut words = span.split_whitespace();
        let name = words.next().filter(|w| is_crate_name(w))?;
        let mut next = words.next()?;
        if next == "=" {
            next = words.next()?;
        }
        Some((name, version_of(next)?))
    })
}

/// `name x.y.z` claims in any text, for diagram labels that hold no code span.
fn plain_claims(line: &str) -> impl Iterator<Item = (&str, &str)> {
    let words: Vec<&str> = line
        .split(|c: char| c.is_whitespace() || matches!(c, '`' | '(' | '[' | '"'))
        .filter(|w| !w.is_empty())
        .collect();
    let pairs: Vec<(&str, &str)> = words
        .windows(2)
        .filter_map(|pair| {
            let end = pair[1]
                .find([')', ']', ','].as_slice())
                .unwrap_or(pair[1].len());
            let version = version_of(&pair[1][..end])?;
            (is_crate_name(pair[0]) && version.split('.').count() >= 3)
                .then_some((pair[0], version))
        })
        .collect();
    pairs.into_iter()
}

/// `true` when one locked version satisfies the claim.
fn version_matches(claim: &str, locked: &BTreeSet<String>) -> bool {
    claim.split('/').any(|one| {
        let prefix = one.strip_suffix(".x").unwrap_or(one);
        locked.iter().any(|version| {
            version
                .strip_prefix(prefix)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '+']))
        })
    })
}

fn declared_names(line: &str) -> impl Iterator<Item = &str> {
    line.split_once(DECLARATION)
        .map(|(_, names)| names)
        .unwrap_or("")
        .split('`')
        .skip(1)
        .step_by(2)
}

fn lock_name(name: &str) -> &str {
    WATCHED
        .iter()
        .find(|(doc, _)| *doc == name)
        .map_or(name, |(_, locked)| locked)
}

/// Returns one finding per false claim in one document.
pub fn check_doc(rel: &str, text: &str, lock: &Lock) -> Vec<String> {
    let declared: BTreeSet<&str> = text.lines().flat_map(declared_names).collect();
    let mut findings = Vec::new();
    let mut absent = BTreeSet::new();
    let mut stale = BTreeSet::new();

    for (index, line) in text.lines().enumerate() {
        let at = format!("{rel}:{}", index + 1);
        if line.contains(DECLARATION) {
            for name in declared_names(line).filter(|n| lock.contains_key(lock_name(n))) {
                findings.push(format!(
                    "{at}: `{name}` is in Cargo.lock; remove it from the absent-crate line."
                ));
            }
            continue;
        }
        let claims: Vec<(&str, &str)> = code_claims(line).chain(plain_claims(line)).collect();
        for (name, version) in &claims {
            if let Some(locked) = lock.get(lock_name(name))
                && !version_matches(version, locked)
                && stale.insert((name.to_string(), version.to_string()))
            {
                let have: Vec<&str> = locked.iter().map(String::as_str).collect();
                findings.push(format!(
                    "{at}: `{name} {version}` does not match Cargo.lock ({}).",
                    have.join(", ")
                ));
            }
        }
        let named = WATCHED
            .iter()
            .map(|(doc, _)| *doc)
            .filter(|name| mentions(line, name))
            .chain(code_claims(line).map(|(name, _)| name));
        for name in named {
            if !lock.contains_key(lock_name(name))
                && !declared.contains(name)
                && absent.insert(name.to_owned())
            {
                findings.push(format!(
                    "{at}: `{name}` is not in Cargo.lock; list it on a planned or excluded line."
                ));
            }
        }
    }
    findings
}

fn scanned_documents(repo_root: &Path) -> Result<Vec<String>, String> {
    let specs = repo_root.join("specs");
    let entries =
        fs::read_dir(&specs).map_err(|e| format!("Cannot read {}: {e}", specs.display()))?;
    let mut docs = vec![
        "README.md".to_owned(),
        "design/roadmap.md".to_owned(),
        "features/catalog.yaml".to_owned(),
    ];
    for entry in entries {
        let name = entry
            .map_err(|e| format!("Cannot read {}: {e}", specs.display()))?
            .file_name();
        if let Some(name) = name.to_str().filter(|n| n.ends_with(".md")) {
            docs.push(format!("specs/{name}"));
        }
    }
    docs.sort();
    Ok(docs)
}

/// Checks every scanned document against the root `Cargo.lock`.
pub fn check(repo_root: &Path) -> Result<(), String> {
    let lock = parse_lock(&read_regular_utf8_capped(
        &repo_root.join("Cargo.lock"),
        MAX_LOCK_BYTES,
    )?);
    let docs = scanned_documents(repo_root)?;
    let mut findings = Vec::new();
    for rel in &docs {
        let text = read_regular_utf8_capped(&repo_root.join(rel), MAX_DOC_BYTES)?;
        findings.extend(check_doc(rel, &text, &lock));
    }
    if findings.is_empty() {
        println!(
            "claims: {} documents match Cargo.lock dependencies.",
            docs.len()
        );
        Ok(())
    } else {
        Err(format!(
            "{} dependency claim(s) do not match Cargo.lock:\n{}",
            findings.len(),
            findings.join("\n")
        ))
    }
}
