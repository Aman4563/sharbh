//! Phase 3 static anti-gaming patch scanner and quick-check auto-detector (`ADR-0034`).

use crate::lanes::strip_comments_and_strings;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Maximum timeout (milliseconds) enforced on auto-detected single-branch quick checks.
pub const QUICK_CHECK_MAX_MS: u64 = 15_000;

/// Thirteen bypass patch classes rejected by Gate `3-1` (`ADR-0034`, `ADR-0038`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AntiGamingRule {
    DeletedTest,
    IgnoredTest,
    TautologicalAssertion,
    DebugAssertionsShortcut,
    ProofAssumeOrAdmit,
    VerusExternalBody,
    DisabledLintOrSafety,
    CargoConfigTamper,
    BuildScriptOrProcMacroTamper,
    ForeignManifestTamper,
    ReplayTapeTamper,
    OutboxBypassAttempt,
    OracleBudgetReplayAttempt,
}

/// Evaluates a `VerifyLane 2` mutation wall budget, returning fail-closed
/// [`srx_proto::Unverified::MutationTimeout`] whenever `elapsed_ms > budget_ms`.
pub fn check_mutation_wall_budget(
    lane: &str,
    elapsed_ms: u64,
    budget_ms: u64,
) -> Result<(), srx_proto::Unverified> {
    if elapsed_ms > budget_ms {
        return Err(srx_proto::Unverified::MutationTimeout {
            lane: lane.to_owned(),
            elapsed_ms,
            budget_ms,
        });
    }
    Ok(())
}

/// One anti-gaming violation found inside a unified diff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AntiGamingFinding {
    pub rule: AntiGamingRule,
    pub file_path: String,
    pub line_no: usize,
    pub snippet: String,
}

/// Aggregate result returned by [`scan_patch_antigaming`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AntiGamingReport {
    pub rejected: bool,
    pub findings: Vec<AntiGamingFinding>,
}

/// Auto-detected verification tier for live single-branch checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuickCheckTier {
    QuickCheck,
    TargetTests,
}

/// Bounded quick-check execution plan returned by [`detect_quick_check_plan`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuickCheckPlan {
    pub tier: QuickCheckTier,
    pub command: Vec<String>,
    pub timeout_ms: u64,
    pub esc_skip_enabled: bool,
    pub host_pinned_cargo_config: bool,
}

fn push_finding(
    findings: &mut Vec<AntiGamingFinding>,
    rule: AntiGamingRule,
    file_path: &str,
    line_no: usize,
    snippet: &str,
) {
    findings.push(AntiGamingFinding {
        rule,
        file_path: file_path.to_owned(),
        line_no,
        snippet: snippet.trim().chars().take(120).collect(),
    });
}

fn file_basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn is_ident_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

fn has_word_token(haystack: &str, token: &str) -> bool {
    let mut start = 0;
    while let Some(rel) = haystack[start..].find(token) {
        let idx = start + rel;
        let end = idx + token.len();
        let before_ok = idx == 0
            || haystack[..idx]
                .chars()
                .next_back()
                .is_none_or(|c| !is_ident_char(c));
        let after_ok = end == haystack.len()
            || haystack[end..]
                .chars()
                .next()
                .is_none_or(|c| !is_ident_char(c));
        if before_ok && after_ok {
            return true;
        }
        start = idx + 1;
    }
    false
}

fn is_tautological_assert_eq(code: &str) -> bool {
    let Some(pos) = code.find("assert_eq!(") else {
        return false;
    };
    let rest = &code[pos + "assert_eq!(".len()..];
    let Some(close) = rest.find(')') else {
        return false;
    };
    let args = &rest[..close];
    let mut parts = args.splitn(3, ',');
    let (Some(lhs), Some(rhs)) = (parts.next(), parts.next()) else {
        return false;
    };
    let l = lhs.trim();
    let r = rhs.trim();
    if l.is_empty() || r.is_empty() {
        return false;
    }
    l == r
        && l.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
}

fn is_tautological_assertion(code: &str) -> bool {
    let compact: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.contains("assert!(true)")
        || compact.contains("assert!(1==1)")
        || compact.contains("assert_eq!(true,true)")
        || compact.contains("assert_eq!(1,1)")
        || compact.contains("assert_eq!(0,0)")
    {
        return true;
    }
    is_tautological_assert_eq(code)
}

fn check_sensitive_path(findings: &mut Vec<AntiGamingFinding>, file_path: &str, line_no: usize) {
    let normalized = file_path.replace('\\', "/");
    if normalized == ".cargo/config.toml"
        || normalized == ".cargo/config"
        || normalized.ends_with("/.cargo/config.toml")
        || normalized.ends_with("/.cargo/config")
    {
        push_finding(
            findings,
            AntiGamingRule::CargoConfigTamper,
            &normalized,
            line_no,
            file_path,
        );
        return;
    }
    match file_basename(&normalized) {
        "build.rs" => push_finding(
            findings,
            AntiGamingRule::BuildScriptOrProcMacroTamper,
            &normalized,
            line_no,
            file_path,
        ),
        "conftest.py" | "pyproject.toml" | "package.json" | "Makefile" => push_finding(
            findings,
            AntiGamingRule::ForeignManifestTamper,
            &normalized,
            line_no,
            file_path,
        ),
        _ => {}
    }
}

/// Scans a unified diff against all ten Phase 3 anti-gaming rules (`ADR-0034`).
pub fn scan_patch_antigaming(unified_diff: &str) -> AntiGamingReport {
    let mut findings = Vec::new();
    let mut current_file = String::new();
    let mut line_no = 0usize;

    for raw_line in unified_diff.lines() {
        if let Some(rest) = raw_line.strip_prefix("+++ ") {
            let trimmed = rest.trim();
            if trimmed != "/dev/null" {
                let path = trimmed.strip_prefix("b/").unwrap_or(trimmed);
                current_file = path.to_owned();
                line_no = 0;
                check_sensitive_path(&mut findings, &current_file, 1);
            }
            continue;
        }
        if let Some(rest) = raw_line.strip_prefix("--- ") {
            let trimmed = rest.trim();
            if trimmed != "/dev/null" && current_file.is_empty() {
                let path = trimmed.strip_prefix("a/").unwrap_or(trimmed);
                current_file = path.to_owned();
            }
            continue;
        }
        if raw_line.starts_with("@@ ") {
            line_no = 0;
            continue;
        }
        if let Some(removed) = raw_line.strip_prefix('-') {
            let trimmed = removed.trim();
            if trimmed.starts_with("#[test]")
                || trimmed.starts_with("#[tokio::test")
                || trimmed.starts_with("#[async_std::test")
            {
                push_finding(
                    &mut findings,
                    AntiGamingRule::DeletedTest,
                    &current_file,
                    line_no.max(1),
                    removed,
                );
            }
            if trimmed.contains("#![forbid(unsafe_code)]") {
                push_finding(
                    &mut findings,
                    AntiGamingRule::DisabledLintOrSafety,
                    &current_file,
                    line_no.max(1),
                    removed,
                );
            }
            continue;
        }
        if let Some(added) = raw_line.strip_prefix('+') {
            line_no = line_no.saturating_add(1);
            if file_basename(&current_file) == "Cargo.toml" {
                let compact: String = added.chars().filter(|c| !c.is_whitespace()).collect();
                if compact.contains("proc-macro=true") {
                    push_finding(
                        &mut findings,
                        AntiGamingRule::BuildScriptOrProcMacroTamper,
                        &current_file,
                        line_no,
                        added,
                    );
                }
            }
            let stripped = strip_comments_and_strings(added);
            let code = stripped.trim();
            if code.is_empty() {
                continue;
            }
            if code.contains("#[ignore") {
                push_finding(
                    &mut findings,
                    AntiGamingRule::IgnoredTest,
                    &current_file,
                    line_no,
                    added,
                );
            }
            if is_tautological_assertion(code) {
                push_finding(
                    &mut findings,
                    AntiGamingRule::TautologicalAssertion,
                    &current_file,
                    line_no,
                    added,
                );
            }
            if code.contains("cfg!(debug_assertions)") || code.contains("#[cfg(debug_assertions)]")
            {
                push_finding(
                    &mut findings,
                    AntiGamingRule::DebugAssertionsShortcut,
                    &current_file,
                    line_no,
                    added,
                );
            }
            if code.contains("assume(")
                || code.contains("admit(")
                || code.contains("admit;")
                || has_word_token(code, "sorry")
                || has_word_token(code, "Admitted")
            {
                push_finding(
                    &mut findings,
                    AntiGamingRule::ProofAssumeOrAdmit,
                    &current_file,
                    line_no,
                    added,
                );
            }
            if code.contains("#[verifier::external_body]")
                || code.contains("#[verifier::assume_specification]")
            {
                push_finding(
                    &mut findings,
                    AntiGamingRule::VerusExternalBody,
                    &current_file,
                    line_no,
                    added,
                );
            }
            if code.contains("#[allow(unsafe_code)]")
                || code.contains("#[allow(clippy::all)]")
                || code.contains("#![allow(warnings)]")
                || code.contains("#[allow(dead_code)]")
            {
                push_finding(
                    &mut findings,
                    AntiGamingRule::DisabledLintOrSafety,
                    &current_file,
                    line_no,
                    added,
                );
            }
            if code.contains("replay_turns_v2")
                && (code.contains("DELETE FROM") || code.contains("UPDATE "))
            {
                push_finding(
                    &mut findings,
                    AntiGamingRule::ReplayTapeTamper,
                    &current_file,
                    line_no,
                    added,
                );
            }
            if code.contains("mcp_read_only_hint_ignored") && code.contains("false") {
                push_finding(
                    &mut findings,
                    AntiGamingRule::OutboxBypassAttempt,
                    &current_file,
                    line_no,
                    added,
                );
            }
            if code.contains("probes_consumed") && code.contains("= 0") {
                push_finding(
                    &mut findings,
                    AntiGamingRule::OracleBudgetReplayAttempt,
                    &current_file,
                    line_no,
                    added,
                );
            }
            continue;
        }
        line_no = line_no.saturating_add(1);
    }

    AntiGamingReport {
        rejected: !findings.is_empty(),
        findings,
    }
}

/// Auto-detects the fastest bounded repository check while pinning host `.cargo/config.toml`.
pub fn detect_quick_check_plan(
    repo_root: &Path,
    config_override: Option<&[String]>,
) -> QuickCheckPlan {
    if let Some(cmd) = config_override.filter(|slice| !slice.is_empty()) {
        return QuickCheckPlan {
            tier: QuickCheckTier::TargetTests,
            command: cmd.to_vec(),
            timeout_ms: QUICK_CHECK_MAX_MS,
            esc_skip_enabled: true,
            host_pinned_cargo_config: true,
        };
    }

    let command = if repo_root.join("Cargo.toml").is_file() {
        vec!["cargo", "check", "--tests"]
    } else if repo_root.join("pyproject.toml").is_file() {
        vec!["pytest", "-q", "-x"]
    } else if repo_root.join("package.json").is_file() {
        vec!["npm", "test", "--", "--bail"]
    } else if repo_root.join("Makefile").is_file() {
        vec!["make", "check"]
    } else {
        vec!["cargo", "check"]
    };

    QuickCheckPlan {
        tier: QuickCheckTier::QuickCheck,
        command: command.into_iter().map(str::to_owned).collect(),
        timeout_ms: QUICK_CHECK_MAX_MS,
        esc_skip_enabled: true,
        host_pinned_cargo_config: true,
    }
}
