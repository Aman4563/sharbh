//! Source-verified fact exporter for `.srx/reference-facts.yaml`.
//!
//! Introspects the live `clap::Command` tree and `srx_lint::STE_RULE_CATALOG`.
//! Omits unshipped `srx-proto` `CMD_*` and `EDITOR_EXIT_*` opcodes at `0.0.1` (`P-04`).

use clap::Command;
use srx_lint::STE_RULE_CATALOG;
use std::collections::BTreeSet;

struct CmdRow {
    binary: &'static str,
    subcommand: String,
    anchor: String,
    flags: Vec<String>,
    summary: String,
}

struct CrateRow {
    name: &'static str,
    zero_dep: bool,
    summary: &'static str,
}

struct EnvRow {
    name: &'static str,
    summary: &'static str,
}

const XTASK_ROWS: &[(&str, &str, &str)] = &[
    (
        "xtask docs check",
        "cargo-xtask-docs-check",
        "Run doc headers, links, ASD-STE100, and refcheck checks offline.",
    ),
    (
        "xtask install-hooks",
        "cargo-xtask-install-hooks",
        "Configure Git core.hooksPath to use .githooks.",
    ),
    (
        "xtask learn",
        "cargo-xtask-learn",
        "Run local onboarding katas in gitignored .srx/learn-scratch/.",
    ),
    (
        "xtask site check",
        "cargo-xtask-site-check",
        "Build and verify website and gh-pages static outputs.",
    ),
    (
        "xtask validate",
        "cargo-xtask-validate",
        "Run workspace lint, doc, research, and integrity checks.",
    ),
];

const CRATE_ROWS: &[CrateRow] = &[
    CrateRow {
        name: "srx",
        zero_dep: false,
        summary: "Unified Sharbh terminal UI and scriptable CLI binary.",
    },
    CrateRow {
        name: "srx-docgen",
        zero_dep: true,
        summary: "Zero-dependency doc sync, STE-100, and refcheck validator.",
    },
    CrateRow {
        name: "srx-kernel",
        zero_dep: false,
        summary: "Config layers, plan engine, and runtime kernel core.",
    },
    CrateRow {
        name: "srx-lint",
        zero_dep: false,
        summary: "ASD-STE100 Issue 9 prose linter (STE-001 through STE-008).",
    },
    CrateRow {
        name: "srx-policy",
        zero_dep: false,
        summary: "Fail-closed Cedar policy evaluation engine.",
    },
    CrateRow {
        name: "srx-sandbox",
        zero_dep: false,
        summary: "OS sandbox provider and doctor posture probes.",
    },
    CrateRow {
        name: "srx-site",
        zero_dep: false,
        summary: "Static site generator for sharbh.dev and gh-pages.",
    },
    CrateRow {
        name: "srx-store",
        zero_dep: false,
        summary: "Tamper-evident audit store and CAS persistence.",
    },
    CrateRow {
        name: "srx-verify",
        zero_dep: false,
        summary: "Formal invariant checks and Cedar SMT verifiers.",
    },
    CrateRow {
        name: "srx-xtask",
        zero_dep: true,
        summary: "Zero-dependency hook, release, and workspace automation crate.",
    },
    CrateRow {
        name: "srxd",
        zero_dep: false,
        summary: "Resident Sharbh daemon serving authenticated IPC.",
    },
];

const ENV_ROWS: &[EnvRow] = &[
    EnvRow {
        name: "SRX_NO_PREBUILT",
        summary: "Build xtask helper binaries from source instead of prebuilt cache.",
    },
    EnvRow {
        name: "SRX_UPDATE_FACTS",
        summary: "Rewrite .srx/reference-facts.yaml during reference_facts golden test.",
    },
    EnvRow {
        name: "SRX_WORKER",
        summary: "Skip global docs sync in Refinery parallel worker mode.",
    },
    EnvRow {
        name: "SRX_WORKTREE_ROOT",
        summary: "Override root directory for portable contributor worktrees.",
    },
];

fn sanitize_field(input: &str) -> String {
    let mut cleaned = input.to_owned();
    while let Some(start) = cleaned.find("(`CMD_") {
        if let Some(rel_end) = cleaned[start..].find(')') {
            let end = start + rel_end + 1;
            cleaned.replace_range(start..end, "");
        } else {
            break;
        }
    }
    while let Some(start) = cleaned.find("(`EDITOR_EXIT_") {
        if let Some(rel_end) = cleaned[start..].find(')') {
            let end = start + rel_end + 1;
            cleaned.replace_range(start..end, "");
        } else {
            break;
        }
    }
    let mut out = String::with_capacity(cleaned.len());
    let mut prev_space = false;
    for ch in cleaned.chars() {
        let mapped = match ch {
            '|' => '/',
            '\n' | '\r' | '\t' => ' ',
            c if c.is_control() => ' ',
            c => c,
        };
        if mapped == ' ' {
            if !prev_space && !out.is_empty() {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(mapped);
            prev_space = false;
        }
    }
    out.trim().to_owned()
}

fn collect_subcommands(cmd: &Command, prefix: &[String], out: &mut Vec<CmdRow>) {
    for sub in cmd.get_subcommands() {
        if sub.is_hide_set() || sub.get_name() == "help" {
            continue;
        }
        let mut path = prefix.to_vec();
        path.push(sub.get_name().to_owned());

        let mut flags_set = BTreeSet::new();
        for arg in sub.get_arguments() {
            if arg.is_hide_set() {
                continue;
            }
            if let Some(long) = arg.get_long() {
                flags_set.insert(format!("--{long}"));
            }
        }
        let subcommand = path.join(" ");
        let anchor = format!("srx-{}", path.join("-"));
        let summary = sub
            .get_about()
            .map(|s| sanitize_field(&s.to_string()))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("Run srx {subcommand}."));
        out.push(CmdRow {
            binary: "srx",
            subcommand,
            anchor,
            flags: flags_set.into_iter().collect(),
            summary,
        });
        collect_subcommands(sub, &path, out);
    }
}

/// Render flat, lexicographically sorted `schema: 1` records for `.srx/reference-facts.yaml`.
pub fn render_reference_facts_yaml(root_cmd: &Command) -> String {
    let mut cmds = Vec::new();
    collect_subcommands(root_cmd, &[], &mut cmds);
    for &(name, anchor, summary) in XTASK_ROWS {
        cmds.push(CmdRow {
            binary: "cargo",
            subcommand: name.to_owned(),
            anchor: anchor.to_owned(),
            flags: Vec::new(),
            summary: summary.to_owned(),
        });
    }
    cmds.sort_by(|a, b| {
        a.binary
            .cmp(b.binary)
            .then_with(|| a.subcommand.cmp(&b.subcommand))
    });
    cmds.dedup_by(|a, b| a.binary == b.binary && a.subcommand == b.subcommand);

    let mut crates: Vec<&CrateRow> = CRATE_ROWS.iter().collect();
    crates.sort_by(|a, b| a.name.cmp(b.name));

    let mut diags: Vec<_> = STE_RULE_CATALOG.iter().collect();
    diags.sort_by(|a, b| a.rule_id.cmp(b.rule_id));

    let mut envs: Vec<&EnvRow> = ENV_ROWS.iter().collect();
    envs.sort_by(|a, b| a.name.cmp(b.name));

    let mut out = String::new();
    out.push_str("schema: 1\n");
    out.push_str("repo: sharbh\n");
    out.push_str(&format!("version: \"{}\"\n", env!("CARGO_PKG_VERSION")));

    for c in cmds {
        out.push_str(&format!(
            "cmd: {}|{}|{}|shipped|{}|{}\n",
            c.binary,
            c.subcommand,
            c.anchor,
            c.flags.join(","),
            sanitize_field(&c.summary)
        ));
    }
    for cr in crates {
        out.push_str(&format!(
            "crate: {}|{}|shipped|{}\n",
            cr.name,
            cr.zero_dep,
            sanitize_field(cr.summary)
        ));
    }
    for d in diags {
        let fix_kind = match d.rule_id {
            "STE-001" | "STE-002" => "mechanical",
            _ => "manual",
        };
        out.push_str(&format!(
            "diag: {}|ste100|{}|false|shipped|{}\n",
            d.rule_id,
            fix_kind,
            sanitize_field(d.short_description)
        ));
    }
    for e in envs {
        out.push_str(&format!(
            "env: {}|shipped|{}\n",
            e.name,
            sanitize_field(e.summary)
        ));
    }
    out
}
