//! Golden parity gate for `.srx/reference-facts.yaml`.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn reference_facts_manifest_matches_live_cli_and_lint_catalog() -> Result<(), String> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .ok_or_else(|| "missing repo root".to_owned())?;
    let facts_path = repo_root.join(".srx/reference-facts.yaml");

    let output = Command::new(env!("CARGO_BIN_EXE_srx"))
        .arg("--export-reference-facts")
        .output()
        .map_err(|e| format!("failed running srx --export-reference-facts: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "srx --export-reference-facts exited {:?}: {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let rendered = String::from_utf8(output.stdout)
        .map_err(|e| format!("non-UTF-8 output from srx: {e}"))?
        .replace("\r\n", "\n");

    if std::env::var_os("SRX_UPDATE_FACTS").is_some() {
        fs::write(&facts_path, &rendered)
            .map_err(|e| format!("failed writing {}: {e}", facts_path.display()))?;
    }

    let on_disk = fs::read_to_string(&facts_path)
        .map_err(|e| {
            format!(
                "failed reading {}: {e} (run with SRX_UPDATE_FACTS=1)",
                facts_path.display()
            )
        })?
        .replace("\r\n", "\n");

    if on_disk != rendered {
        return Err(
            ".srx/reference-facts.yaml is out of date; run SRX_UPDATE_FACTS=1 cargo test -p srx --test reference_facts".to_owned(),
        );
    }

    let mut has_schema = false;
    let mut has_repo = false;
    let mut cmds = BTreeSet::new();
    let mut crates = BTreeSet::new();
    let mut diags = BTreeSet::new();
    let mut envs = BTreeSet::new();

    for line in on_disk.lines() {
        if line == "schema: 1" {
            has_schema = true;
        } else if line == "repo: sharbh" {
            has_repo = true;
        } else if line.contains("CMD_") || line.contains("EDITOR_EXIT_") {
            return Err(format!("unshipped opcode leaked into manifest: {line}"));
        } else if let Some(rest) = line.strip_prefix("cmd: ") {
            let mut parts = rest.split('|');
            let b = parts.next().ok_or_else(|| "missing binary".to_owned())?;
            let s = parts
                .next()
                .ok_or_else(|| "missing subcommand".to_owned())?;
            if !cmds.insert((b.to_owned(), s.to_owned())) {
                return Err(format!("duplicate cmd {b} {s}"));
            }
        } else if let Some(rest) = line.strip_prefix("crate: ") {
            let name = rest
                .split('|')
                .next()
                .ok_or_else(|| "missing crate".to_owned())?;
            if !crates.insert(name.to_owned()) {
                return Err(format!("duplicate crate {name}"));
            }
        } else if let Some(rest) = line.strip_prefix("diag: ") {
            let code = rest
                .split('|')
                .next()
                .ok_or_else(|| "missing diag".to_owned())?;
            if !diags.insert(code.to_owned()) {
                return Err(format!("duplicate diag {code}"));
            }
        } else if let Some(rest) = line.strip_prefix("env: ") {
            let name = rest
                .split('|')
                .next()
                .ok_or_else(|| "missing env".to_owned())?;
            if !envs.insert(name.to_owned()) {
                return Err(format!("duplicate env {name}"));
            }
        }
    }

    if !has_schema || !has_repo {
        return Err("manifest must contain schema: 1 and repo: sharbh".to_owned());
    }
    if cmds.is_empty() || crates.is_empty() || diags.is_empty() || envs.is_empty() {
        return Err("manifest must contain non-empty cmd, crate, diag, and env records".to_owned());
    }
    for required in ["doctor", "wrap", "demo"] {
        if !cmds.contains(&("srx".to_owned(), required.to_owned())) {
            return Err(format!("missing required srx command '{required}'"));
        }
    }
    if !diags.contains("STE-001") {
        return Err("missing STE-001 from srx-lint catalog".to_owned());
    }
    Ok(())
}
