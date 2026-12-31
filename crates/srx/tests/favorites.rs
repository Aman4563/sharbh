//! `srx notes favorites` must keep a page name that contains a comma.

#![forbid(unsafe_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Makes an empty vault. `config` is the text of `.srx/logseq.toml`.
fn vault(tag: &str, config: &str) -> std::io::Result<PathBuf> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("favorites-{tag}"));
    fs::create_dir_all(root.join(".srx"))?;
    fs::write(root.join(".srx/logseq.toml"), config)?;
    Ok(root)
}

/// Runs `srx notes favorites <args> --json` and returns the names in the reply.
fn favorites(vault: &Path, args: &[&str]) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let out = Command::new(env!("CARGO_BIN_EXE_srx"))
        .args(["notes", "favorites"])
        .args(args)
        .arg("--vault")
        .arg(vault)
        .arg("--json")
        .output()?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{args:?}: {stderr}");
    let reply: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    Ok(serde_json::from_value(reply["favorites"].clone())?)
}

#[test]
fn a_page_name_with_a_comma_stays_one_favorite() -> TestResult {
    let root = vault("comma", "")?;
    favorites(&root, &["toggle", "Dec 31st, 2026"])?;
    assert_eq!(favorites(&root, &["list"])?, ["Dec 31st, 2026"]);

    favorites(&root, &["toggle", "Roadmap"])?;
    assert_eq!(favorites(&root, &["list"])?, ["Dec 31st, 2026", "Roadmap"]);

    favorites(&root, &["toggle", "Dec 31st, 2026"])?;
    assert_eq!(favorites(&root, &["list"])?, ["Roadmap"]);
    Ok(())
}

/// A list without quotes is not valid TOML, but the command always accepted it.
#[test]
fn a_list_without_quotes_keeps_its_names() -> TestResult {
    let root = vault(
        "bare",
        "[outliner]\nfavorites = [Architecture, Bob's page]\n",
    )?;
    assert_eq!(
        favorites(&root, &["toggle", "Roadmap"])?,
        ["Architecture", "Bob's page", "Roadmap"]
    );
    Ok(())
}
