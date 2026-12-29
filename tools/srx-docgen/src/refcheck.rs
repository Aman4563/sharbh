//! Source-verified `.srx/reference-facts.yaml` and flat `learn/` guide checker.
//!
//! Reuses existing `srx-docgen` helpers (`read_regular_utf8_capped`, `strip_frontmatter`,
//! `update_fence`, `is_within_root`, and `parse_deferred_md`). Zero external crates.

use crate::check::{Violation, is_within_root};
use crate::deferred::parse_deferred_md;
use crate::read_regular_utf8_capped;
use crate::render::{strip_frontmatter, update_fence};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io;
use std::path::{Component, Path, PathBuf};
use std::time::Instant;

const MAX_FACTS_BYTES: u64 = 2 * 1024 * 1024;
const MAX_REF_DOC_BYTES: u64 = 4 * 1024 * 1024;
const ALLOWED_REQUIRES: &[&str] = &["SRX_SN_BIN", "c11", "cvc5"];
const WRAPPER_BINARIES: &[&str] = &["env", "sh", "bash", "zsh", "xargs", "timeout", "eval"];
const TRIKA_BINARIES: &[&str] = &["srx", "srxd", "srx-sn", "srx-gui", "srx-sbc", "mn-cli"];
const DIAG_PREFIXES: &[&str] = &["STE-", "DEF-"];

#[derive(Clone, Debug, PartialEq, Eq)]
struct CmdFact {
    binary: String,
    subcommand: String,
    maturity: String,
    flags: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RefFacts {
    cmds: BTreeMap<(String, String), CmdFact>,
    crates: BTreeSet<String>,
    diags: BTreeSet<String>,
    envs: BTreeSet<String>,
}

#[derive(Default)]
struct FrontMatter {
    diataxis: String,
    scope: String,
    paths: Vec<(usize, String)>,
    symbols: Vec<(usize, String)>,
    diagnostics: Vec<(usize, String)>,
}

fn has_bad_control_or_bidi(s: &str) -> bool {
    s.chars()
        .any(|c| (c.is_control() && c != '\n' && c != '\t') || crate::is_invisible_format(c))
}

fn validate_repo_path(repo_canon: &Path, rel: &str) -> Result<PathBuf, String> {
    if rel.is_empty() || rel.contains('\0') {
        return Err("empty or NUL path".to_owned());
    }
    let rel_path = Path::new(rel);
    if rel_path.is_absolute() {
        return Err(format!("path '{rel}' must be relative"));
    }
    let mut comps = Vec::new();
    for c in rel_path.components() {
        match c {
            Component::Normal(s) => comps.push(s),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(format!("path '{rel}' escapes repo root"));
            }
        }
    }
    if comps.is_empty() {
        return Err(format!("path '{rel}' is empty"));
    }
    let mut cursor = repo_canon.to_path_buf();
    for (idx, part) in comps.iter().enumerate() {
        cursor.push(part);
        let meta =
            fs::symlink_metadata(&cursor).map_err(|e| format!("path '{rel}' missing: {e}"))?;
        if meta.file_type().is_symlink() {
            return Err(format!("path '{rel}' traverses or ends at a symlink"));
        }
        let is_last = idx + 1 == comps.len();
        if !is_last && !meta.file_type().is_dir() {
            return Err(format!("path '{rel}' parent is not a directory"));
        }
        if is_last && meta.file_type().is_file() {
            let mut opts = OpenOptions::new();
            opts.read(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                opts.custom_flags(crate::UNIX_O_NOFOLLOW);
            }
            let _ = opts
                .open(&cursor)
                .map_err(|e| format!("path '{rel}' failed O_NOFOLLOW open: {e}"))?;
        } else if is_last && !meta.file_type().is_dir() {
            return Err(format!("path '{rel}' is not a regular file or directory"));
        }
    }
    if !is_within_root(repo_canon, &cursor) {
        return Err(format!("path '{rel}' escapes canonical repo root"));
    }
    Ok(cursor)
}

fn parse_reference_facts(
    repo_canon: &Path,
    violations: &mut Vec<Violation>,
) -> io::Result<Option<RefFacts>> {
    let rel = ".srx/reference-facts.yaml";
    let path = match validate_repo_path(repo_canon, rel) {
        Ok(p) => p,
        Err(msg) => {
            violations.push(Violation::error(rel.to_owned(), 1, "REF_BROKEN_PATH", msg));
            return Ok(None);
        }
    };
    let text = read_regular_utf8_capped(&path, MAX_FACTS_BYTES)?.replace("\r\n", "\n");
    if has_bad_control_or_bidi(&text) {
        violations.push(Violation::error(
            rel.to_owned(),
            1,
            "REF_UNSUPPORTED_SHELL",
            "Manifest contains disallowed control or BiDi characters.".to_owned(),
        ));
        return Ok(None);
    }

    let mut schema_ok = false;
    let mut repo_ok = false;
    let mut version_ok = false;
    let mut cmds = BTreeMap::new();
    let mut crates = BTreeSet::new();
    let mut diags = BTreeSet::new();
    let mut envs = BTreeSet::new();

    for (idx, raw) in text.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.contains(" &")
            || line.starts_with('&')
            || line.contains(" *")
            || line.starts_with('*')
        {
            violations.push(Violation::error(
                rel.to_owned(),
                line_no,
                "REF_UNSUPPORTED_SHELL",
                "YAML anchors or aliases are forbidden in reference-facts.yaml.".to_owned(),
            ));
            continue;
        }
        if line == "schema: 1" {
            schema_ok = true;
        } else if line == "repo: sharbh" {
            repo_ok = true;
        } else if line.starts_with("version: ") {
            version_ok = true;
        } else if let Some(rest) = line.strip_prefix("cmd: ") {
            let parts: Vec<&str> = rest.split('|').collect();
            if parts.len() != 6 {
                violations.push(Violation::error(
                    rel.to_owned(),
                    line_no,
                    "REF_UNSUPPORTED_SHELL",
                    "cmd record requires 6 pipe fields.".to_owned(),
                ));
                continue;
            }
            let key = (parts[0].to_owned(), parts[1].to_owned());
            let flags: BTreeSet<String> = parts[4]
                .split(',')
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect();
            if cmds
                .insert(
                    key.clone(),
                    CmdFact {
                        binary: parts[0].to_owned(),
                        subcommand: parts[1].to_owned(),
                        maturity: parts[3].to_owned(),
                        flags,
                    },
                )
                .is_some()
            {
                violations.push(Violation::error(
                    rel.to_owned(),
                    line_no,
                    "REF_UNSUPPORTED_SHELL",
                    format!("Duplicate cmd record '{} {}'.", key.0, key.1),
                ));
            }
        } else if let Some(rest) = line.strip_prefix("crate: ") {
            let parts: Vec<&str> = rest.split('|').collect();
            if parts.len() != 4 || !matches!(parts[1], "true" | "false") {
                violations.push(Violation::error(
                    rel.to_owned(),
                    line_no,
                    "REF_UNSUPPORTED_SHELL",
                    "Invalid crate record in reference-facts.yaml.".to_owned(),
                ));
                continue;
            }
            crates.insert(parts[0].to_owned());
        } else if let Some(rest) = line.strip_prefix("diag: ") {
            let parts: Vec<&str> = rest.split('|').collect();
            if parts.len() != 6 || !matches!(parts[3], "true" | "false") {
                violations.push(Violation::error(
                    rel.to_owned(),
                    line_no,
                    "REF_UNSUPPORTED_SHELL",
                    "Invalid diag record in reference-facts.yaml.".to_owned(),
                ));
                continue;
            }
            diags.insert(parts[0].to_owned());
        } else if let Some(rest) = line.strip_prefix("env: ") {
            let parts: Vec<&str> = rest.split('|').collect();
            if parts.len() != 3 {
                violations.push(Violation::error(
                    rel.to_owned(),
                    line_no,
                    "REF_UNSUPPORTED_SHELL",
                    "Invalid env record in reference-facts.yaml.".to_owned(),
                ));
                continue;
            }
            envs.insert(parts[0].to_owned());
        } else {
            violations.push(Violation::error(
                rel.to_owned(),
                line_no,
                "REF_UNSUPPORTED_SHELL",
                format!("Unknown manifest line '{line}'."),
            ));
        }
    }

    if !schema_ok
        || !repo_ok
        || !version_ok
        || cmds.is_empty()
        || crates.is_empty()
        || diags.is_empty()
    {
        violations.push(Violation::error(
            rel.to_owned(),
            1,
            "REF_UNSUPPORTED_SHELL",
            "Manifest requires schema: 1, repo: sharbh, version, and non-empty cmd/crate/diag records.".to_owned(),
        ));
        return Ok(None);
    }

    Ok(Some(RefFacts {
        cmds,
        crates,
        diags,
        envs,
    }))
}

fn parse_flat_frontmatter<'a>(
    rel: &str,
    content: &'a str,
    violations: &mut Vec<Violation>,
) -> Option<(FrontMatter, usize, &'a str)> {
    let (end_line, body) = strip_frontmatter(content);
    if end_line == 0 {
        violations.push(Violation::error(
            rel.to_owned(),
            1,
            "REF_UNSUPPORTED_SHELL",
            "Document must start with flat YAML frontmatter '---'.".to_owned(),
        ));
        return None;
    }
    let mut fm = FrontMatter::default();
    let mut current_list: Option<&str> = None;
    for (idx, line) in content.lines().enumerate().skip(1) {
        let line_no = idx + 1;
        let trimmed = line.trim();
        if trimmed == "---" {
            break;
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(item) = trimmed.strip_prefix("- ") {
            let val = item.trim().trim_matches('"').trim_matches('\'').to_owned();
            match current_list {
                Some("paths") => fm.paths.push((line_no, val)),
                Some("symbols") => fm.symbols.push((line_no, val)),
                Some("diagnostics") => fm.diagnostics.push((line_no, val)),
                _ => violations.push(Violation::error(
                    rel.to_owned(),
                    line_no,
                    "REF_UNSUPPORTED_SHELL",
                    "Unexpected list item outside paths/symbols/diagnostics.".to_owned(),
                )),
            }
            continue;
        }
        if line.starts_with(' ') || line.starts_with('\t') {
            violations.push(Violation::error(
                rel.to_owned(),
                line_no,
                "REF_UNSUPPORTED_SHELL",
                "Nested frontmatter keys are forbidden.".to_owned(),
            ));
            continue;
        }
        current_list = None;
        let Some((key, raw_val)) = trimmed.split_once(':') else {
            violations.push(Violation::error(
                rel.to_owned(),
                line_no,
                "REF_UNSUPPORTED_SHELL",
                "Malformed frontmatter line.".to_owned(),
            ));
            continue;
        };
        let key = key.trim();
        let val = raw_val.trim().trim_matches('"').trim_matches('\'');
        match key {
            "diataxis" => fm.diataxis = val.to_owned(),
            "scope" => fm.scope = val.to_owned(),
            "paths" if val.is_empty() => current_list = Some("paths"),
            "symbols" if val.is_empty() => current_list = Some("symbols"),
            "diagnostics" if val.is_empty() => current_list = Some("diagnostics"),
            "paths" | "symbols" | "diagnostics" => violations.push(Violation::error(
                rel.to_owned(),
                line_no,
                "REF_UNSUPPORTED_SHELL",
                format!("{key} must use a YAML block list."),
            )),
            other => violations.push(Violation::error(
                rel.to_owned(),
                line_no,
                "REF_UNSUPPORTED_SHELL",
                format!("Unsupported frontmatter key '{other}'."),
            )),
        }
    }
    if !matches!(
        fm.diataxis.as_str(),
        "tutorial" | "howto" | "troubleshooting"
    ) {
        violations.push(Violation::error(
            rel.to_owned(),
            1,
            "REF_UNSUPPORTED_SHELL",
            "diataxis must be tutorial, howto, or troubleshooting.".to_owned(),
        ));
    }
    if fm.scope != "shipped_001" {
        violations.push(Violation::error(
            rel.to_owned(),
            1,
            "REF_UNSUPPORTED_SHELL",
            "scope must be shipped_001.".to_owned(),
        ));
    }
    Some((fm, end_line, body))
}

fn split_simple_shell(line: &str) -> Result<Vec<String>, String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        let ch = chars[i];
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            } else {
                cur.push(ch);
            }
            i += 1;
            continue;
        }
        match ch {
            '\'' | '"' => {
                quote = Some(ch);
                i += 1;
            }
            ' ' | '\t' => {
                if !cur.is_empty() {
                    tokens.push(std::mem::take(&mut cur));
                }
                i += 1;
            }
            '|' | ';' | '&' | '>' | '<' | '`' => {
                return Err(format!("disallowed shell operator '{ch}' in verify=cmd"));
            }
            '$' if chars.get(i + 1) == Some(&'(') => {
                return Err("disallowed subshell '$(' in verify=cmd".to_owned());
            }
            _ => {
                cur.push(ch);
                i += 1;
            }
        }
    }
    if quote.is_some() {
        return Err("unclosed quote in verify=cmd".to_owned());
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    Ok(tokens)
}

fn unwrap_cargo_run(tokens: &[String]) -> Option<(String, &[String])> {
    if tokens.first().map(String::as_str) != Some("cargo")
        || tokens.get(1).map(String::as_str) != Some("run")
    {
        return None;
    }
    let mut bin: Option<String> = None;
    let mut i = 2usize;
    while i < tokens.len() {
        let t = tokens[i].as_str();
        if t == "--" {
            let binary = bin?;
            return Some((binary, &tokens[i + 1..]));
        }
        if matches!(t, "-p" | "--package" | "--bin") {
            let val = tokens.get(i + 1)?;
            bin = Some(val.clone());
            i += 2;
        } else if let Some(val) = t.strip_prefix("--package=") {
            bin = Some(val.to_owned());
            i += 1;
        } else if let Some(val) = t.strip_prefix("--bin=") {
            bin = Some(val.to_owned());
            i += 1;
        } else if matches!(t, "--manifest-path" | "--features" | "--target") {
            i += 2;
        } else {
            i += 1;
        }
    }
    None
}

fn is_known_symbol(facts: &RefFacts, sym: &str) -> bool {
    facts.crates.contains(sym)
        || facts.diags.contains(sym)
        || facts.envs.contains(sym)
        || facts
            .cmds
            .keys()
            .any(|(b, s)| b == sym || s == sym || format!("{b} {s}") == sym)
}

fn extract_backtick_tokens(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find('`') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('`') else {
            break;
        };
        out.push(&after[..end]);
        rest = &after[end + 1..];
    }
    out
}

fn looks_like_diag_code(tok: &str) -> bool {
    tok.len() >= 5
        && tok
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-')
        && DIAG_PREFIXES.iter().any(|p| tok.starts_with(p))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FenceKind {
    None,
    Other,
    VerifyCmd,
    VerifyExternal,
    VerifyOutput,
}

fn parse_fence_info(
    rel: &str,
    line_no: usize,
    info: &str,
    violations: &mut Vec<Violation>,
) -> FenceKind {
    let mut parts = info.split_whitespace();
    let lang = parts.next().unwrap_or("");
    if !matches!(lang, "sh" | "bash" | "console") {
        return FenceKind::Other;
    }
    let mut kind: Option<FenceKind> = None;
    for part in parts {
        if let Some(val) = part.strip_prefix("verify=") {
            match val {
                "cmd" => kind = Some(FenceKind::VerifyCmd),
                "external" => kind = Some(FenceKind::VerifyExternal),
                "output" => kind = Some(FenceKind::VerifyOutput),
                other => {
                    violations.push(Violation::error(
                        rel.to_owned(),
                        line_no,
                        "REF_UNSUPPORTED_SHELL",
                        format!("Unknown verify tag '{other}'."),
                    ));
                    return FenceKind::Other;
                }
            }
        } else if let Some(req) = part.strip_prefix("requires=") {
            if !ALLOWED_REQUIRES.contains(&req) {
                violations.push(Violation::error(
                    rel.to_owned(),
                    line_no,
                    "REF_UNSUPPORTED_SHELL",
                    format!("Unknown requires key '{req}'."),
                ));
            }
        } else {
            violations.push(Violation::error(
                rel.to_owned(),
                line_no,
                "REF_UNSUPPORTED_SHELL",
                format!("Unexpected fence attribute '{part}'."),
            ));
        }
    }
    match kind {
        Some(k) => k,
        None => {
            violations.push(Violation::error(
                rel.to_owned(),
                line_no,
                "REF_UNSUPPORTED_SHELL",
                format!(
                    "Shell fence '{lang}' requires verify=cmd, verify=external, or verify=output."
                ),
            ));
            FenceKind::Other
        }
    }
}

fn validate_verify_cmd(
    rel: &str,
    line_no: usize,
    raw_line: &str,
    facts: &RefFacts,
    violations: &mut Vec<Violation>,
) {
    let trimmed = raw_line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return;
    }
    let tokens = match split_simple_shell(trimmed) {
        Ok(t) => t,
        Err(msg) => {
            violations.push(Violation::error(
                rel.to_owned(),
                line_no,
                "REF_UNSUPPORTED_SHELL",
                msg,
            ));
            return;
        }
    };
    if tokens.is_empty() {
        return;
    }
    if WRAPPER_BINARIES.contains(&tokens[0].as_str()) {
        violations.push(Violation::error(
            rel.to_owned(),
            line_no,
            "REF_UNSUPPORTED_SHELL",
            format!(
                "Wrapper command '{}' is forbidden in verify=cmd.",
                tokens[0]
            ),
        ));
        return;
    }
    let (binary, rest): (String, &[String]) = if let Some((b, r)) = unwrap_cargo_run(&tokens) {
        (b, r)
    } else {
        (tokens[0].clone(), &tokens[1..])
    };
    let mut best: Option<(&CmdFact, usize)> = None;
    for ((b, sub), fact) in &facts.cmds {
        if b != &binary {
            continue;
        }
        let sub_parts: Vec<&str> = sub.split_whitespace().collect();
        if sub_parts.len() <= rest.len()
            && sub_parts
                .iter()
                .zip(rest.iter())
                .all(|(expected, actual)| *expected == actual.as_str())
        {
            match best {
                Some((_, prev_len)) if sub_parts.len() <= prev_len => {}
                _ => best = Some((fact, sub_parts.len())),
            }
        }
    }
    let Some((fact, consumed)) = best else {
        let preview = rest.iter().take(2).cloned().collect::<Vec<_>>().join(" ");
        violations.push(Violation::error(
            rel.to_owned(),
            line_no,
            "REF_BROKEN_CMD",
            format!("Unknown command '{binary} {preview}'."),
        ));
        return;
    };
    if fact.maturity != "shipped" {
        violations.push(Violation::error(
            rel.to_owned(),
            line_no,
            "REF_BROKEN_CMD",
            format!(
                "Command '{} {}' has maturity '{}' (expected shipped).",
                fact.binary, fact.subcommand, fact.maturity
            ),
        ));
        return;
    }
    for tok in &rest[consumed..] {
        if tok == "--" {
            break;
        }
        if !tok.starts_with('-') || tok == "-" {
            continue;
        }
        let flag = tok.split('=').next().unwrap_or(tok.as_str());
        if !fact.flags.contains(flag) {
            violations.push(Violation::error(
                rel.to_owned(),
                line_no,
                "REF_BROKEN_FLAG",
                format!(
                    "Unknown flag '{flag}' for '{} {}'.",
                    fact.binary, fact.subcommand
                ),
            ));
        }
    }
}

fn validate_verify_external(
    rel: &str,
    line_no: usize,
    raw_line: &str,
    violations: &mut Vec<Violation>,
) {
    let trimmed = raw_line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return;
    }
    let first = trimmed.split_whitespace().next().unwrap_or("");
    if TRIKA_BINARIES.contains(&first) {
        violations.push(Violation::error(
            rel.to_owned(),
            line_no,
            "REF_BROKEN_CMD",
            format!("Trika binary '{first}' is forbidden in verify=external."),
        ));
        return;
    }
    if first == "cargo" {
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.get(1) == Some(&"xtask") {
            violations.push(Violation::error(
                rel.to_owned(),
                line_no,
                "REF_BROKEN_CMD",
                "'cargo xtask' is forbidden in verify=external.".to_owned(),
            ));
        } else {
            let owned_parts: Vec<String> = parts.iter().map(|s| (*s).to_owned()).collect();
            if let Some((pkg, _)) = unwrap_cargo_run(&owned_parts)
                && TRIKA_BINARIES.contains(&pkg.as_str())
            {
                violations.push(Violation::error(
                    rel.to_owned(),
                    line_no,
                    "REF_BROKEN_CMD",
                    format!("Trika package '{pkg}' is forbidden in verify=external."),
                ));
            }
        }
    }
}

fn check_doc_file(
    repo_canon: &Path,
    rel: &str,
    facts: &RefFacts,
    violations: &mut Vec<Violation>,
) -> io::Result<()> {
    let full = match validate_repo_path(repo_canon, rel) {
        Ok(p) => p,
        Err(msg) => {
            violations.push(Violation::error(rel.to_owned(), 1, "REF_BROKEN_PATH", msg));
            return Ok(());
        }
    };
    let content = read_regular_utf8_capped(&full, MAX_REF_DOC_BYTES)?.replace("\r\n", "\n");
    if has_bad_control_or_bidi(&content) {
        violations.push(Violation::error(
            rel.to_owned(),
            1,
            "REF_UNSUPPORTED_SHELL",
            "Document contains disallowed control or BiDi characters.".to_owned(),
        ));
        return Ok(());
    }
    let Some((fm, end_line, body)) = parse_flat_frontmatter(rel, &content, violations) else {
        return Ok(());
    };
    for (line_no, p) in fm.paths {
        if let Err(msg) = validate_repo_path(repo_canon, &p) {
            violations.push(Violation::error(
                rel.to_owned(),
                line_no,
                "REF_BROKEN_PATH",
                msg,
            ));
        }
    }
    for (line_no, sym) in fm.symbols {
        if !is_known_symbol(facts, &sym) {
            violations.push(Violation::error(
                rel.to_owned(),
                line_no,
                "REF_BROKEN_CMD",
                format!("Unknown symbol '{sym}' in reference-facts.yaml."),
            ));
        }
    }
    for (line_no, diag) in fm.diagnostics {
        if !facts.diags.contains(&diag) {
            violations.push(Violation::error(
                rel.to_owned(),
                line_no,
                "REF_BROKEN_DIAG",
                format!("Unknown diagnostic '{diag}' in reference-facts.yaml."),
            ));
        }
    }

    let mut in_fence = false;
    let mut fence_marker = String::new();
    let mut fence = FenceKind::None;
    for (idx, line) in body.lines().enumerate() {
        let line_no = end_line + idx + 1;
        let was_in_fence = in_fence;
        if update_fence(line, &mut in_fence, &mut fence_marker) {
            if !was_in_fence && in_fence {
                let info = line.trim_start().trim_start_matches('`').trim();
                fence = parse_fence_info(rel, line_no, info, violations);
            } else {
                fence = FenceKind::None;
            }
            continue;
        }
        match fence {
            FenceKind::VerifyCmd => validate_verify_cmd(rel, line_no, line, facts, violations),
            FenceKind::VerifyExternal => validate_verify_external(rel, line_no, line, violations),
            FenceKind::VerifyOutput | FenceKind::Other => {}
            FenceKind::None => {
                for tok in extract_backtick_tokens(line) {
                    if looks_like_diag_code(tok)
                        && !facts.envs.contains(tok)
                        && !facts.diags.contains(tok)
                    {
                        violations.push(Violation::error(
                            rel.to_owned(),
                            line_no,
                            "REF_BROKEN_DIAG",
                            format!("Unknown diagnostic '{tok}'."),
                        ));
                    }
                }
            }
        }
    }
    if in_fence {
        violations.push(Violation::error(
            rel.to_owned(),
            end_line,
            "REF_UNSUPPORTED_SHELL",
            "Unclosed code fence.".to_owned(),
        ));
    }
    Ok(())
}

/// Validate `.srx/reference-facts.yaml`, `DEFERRED.md` cross-check, and flat `learn/` guides.
pub fn check_repo(root: &Path, violations: &mut Vec<Violation>) -> io::Result<u128> {
    let start = Instant::now();
    let facts_path = root.join(".srx/reference-facts.yaml");
    if !facts_path.exists() {
        return Ok(0);
    }
    let repo_canon = fs::canonicalize(root)?;
    let Some(facts) = parse_reference_facts(&repo_canon, violations)? else {
        return Ok(start.elapsed().as_millis());
    };

    // Cross-check DEFERRED.md if present: ensure it parses cleanly and shipped entries avoid unenforced DEF-* IDs.
    let deferred_path = root.join("DEFERRED.md");
    if deferred_path.is_file() {
        let deferred_text = read_regular_utf8_capped(&deferred_path, MAX_REF_DOC_BYTES)?;
        let (report, issues) = parse_deferred_md(&deferred_text);
        if !issues.is_empty() {
            violations.push(Violation::error(
                "DEFERRED.md".to_owned(),
                1,
                "REF_BROKEN_PATH",
                format!("DEFERRED.md failed parse with {} issue(s).", issues.len()),
            ));
        }
        let open_deferred: BTreeSet<&str> = report.open_ids.iter().map(String::as_str).collect();
        for diag in &facts.diags {
            if open_deferred.contains(diag.as_str()) {
                violations.push(Violation::error(
                    ".srx/reference-facts.yaml".to_owned(),
                    1,
                    "REF_BROKEN_DIAG",
                    format!("Shipped manifest references open deferred ID '{diag}'."),
                ));
            }
        }
    }

    let learn_dir = root.join("learn");
    if learn_dir.is_dir() {
        let mut rels = Vec::new();
        for entry in fs::read_dir(&learn_dir)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == "troubleshooting.md"
                || (name.starts_with("cookbook-") && name.ends_with(".md"))
            {
                rels.push(format!("learn/{name}"));
            }
        }
        rels.sort();
        for rel in rels {
            check_doc_file(&repo_canon, &rel, &facts, violations)?;
        }
    }
    Ok(start.elapsed().as_millis())
}

#[cfg(test)]
mod tests {
    use super::check_repo;
    use std::fs;
    use std::path::PathBuf;

    fn copy_fixture(label: &str, name: &str) -> Result<PathBuf, String> {
        let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/refcheck");
        let dir = std::env::temp_dir().join(format!(
            "srx-refcheck-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_nanos()
        ));
        fs::create_dir_all(dir.join(".srx")).map_err(|e| e.to_string())?;
        fs::create_dir_all(dir.join("learn")).map_err(|e| e.to_string())?;
        fs::copy(
            fixtures.join("facts.yaml"),
            dir.join(".srx/reference-facts.yaml"),
        )
        .map_err(|e| e.to_string())?;
        fs::write(dir.join("Cargo.toml"), "[workspace]\n").map_err(|e| e.to_string())?;
        let target = if name == "valid.md" {
            "cookbook-valid.md"
        } else {
            "cookbook-bad.md"
        };
        fs::copy(fixtures.join(name), dir.join("learn").join(target)).map_err(|e| e.to_string())?;
        Ok(dir)
    }

    #[test]
    fn valid_and_five_negative_fixtures_match_expected_codes() -> Result<(), String> {
        let ok_dir = copy_fixture("ok", "valid.md")?;
        let mut ok_v = Vec::new();
        let res = check_repo(&ok_dir, &mut ok_v);
        let _ = fs::remove_dir_all(&ok_dir);
        res.map_err(|e| e.to_string())?;
        assert!(ok_v.is_empty(), "valid fixture failed: {ok_v:?}");

        let cases = [
            ("neg_broken_cmd.md", "REF_BROKEN_CMD"),
            ("neg_broken_flag.md", "REF_BROKEN_FLAG"),
            ("neg_broken_diag.md", "REF_BROKEN_DIAG"),
            ("neg_broken_path.md", "REF_BROKEN_PATH"),
            ("neg_unsupported_shell.md", "REF_UNSUPPORTED_SHELL"),
        ];
        for (fixture, code) in cases {
            let dir = copy_fixture(code, fixture)?;
            let mut v = Vec::new();
            let res = check_repo(&dir, &mut v);
            let _ = fs::remove_dir_all(&dir);
            res.map_err(|e| e.to_string())?;
            assert!(
                v.iter().any(|item| item.code == code),
                "{fixture} did not emit {code}: {v:?}"
            );
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinked_frontmatter_path() -> Result<(), String> {
        use std::os::unix::fs::symlink;

        let dir = copy_fixture("symlink", "valid.md")?;
        symlink(dir.join("Cargo.toml"), dir.join("link.toml")).map_err(|e| e.to_string())?;
        let md = fs::read_to_string(dir.join("learn/cookbook-valid.md"))
            .map_err(|e| e.to_string())?
            .replace("Cargo.toml", "link.toml");
        fs::write(dir.join("learn/cookbook-valid.md"), md).map_err(|e| e.to_string())?;
        let mut v = Vec::new();
        let res = check_repo(&dir, &mut v);
        let _ = fs::remove_dir_all(&dir);
        res.map_err(|e| e.to_string())?;
        assert!(
            v.iter().any(|item| item.code == "REF_BROKEN_PATH"),
            "expected REF_BROKEN_PATH, got {v:?}"
        );
        Ok(())
    }

    #[test]
    fn repo_refcheck_runs_under_500ms() -> Result<(), String> {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .map(PathBuf::from)
            .ok_or_else(|| "missing repo root".to_owned())?;
        let mut v = Vec::new();
        let elapsed_ms = check_repo(&root, &mut v).map_err(|e| e.to_string())?;
        assert!(v.is_empty(), "repo refcheck failed: {v:?}");
        assert!(
            elapsed_ms < 500,
            "refcheck elapsed {elapsed_ms} ms unexpectedly slow"
        );
        Ok(())
    }

    #[test]
    fn adr0034_refcheck_rejects_canonical_invisible_scalars_preserving_nl_tab() {
        for ch in ['\u{00AD}', '\u{200B}', '\u{3164}', '\u{FFF9}', '\u{E0001}'] {
            assert!(
                super::has_bad_control_or_bidi(&format!("a{ch}b")),
                "missing U+{:04X}",
                ch as u32
            );
        }
        assert!(!super::has_bad_control_or_bidi("line1\n\tline2"));
    }
}
