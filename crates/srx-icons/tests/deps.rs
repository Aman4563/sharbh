//! `0B` gate: `srx-icons` is a zero-dependency leaf crate (`design/brand.md`).

const MANIFEST: &str = include_str!("../Cargo.toml");

/// Returns every entry that any dependency table of `manifest` declares.
fn declared_dependencies(manifest: &str) -> Vec<String> {
    let mut in_table = false;
    let mut found = Vec::new();
    for line in manifest.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(header) = line.strip_prefix('[') {
            let header = header.trim_end_matches(']');
            // `[dependencies.name]` declares a dependency by its header alone.
            if header.contains("dependencies.") {
                found.push(header.to_owned());
            }
            in_table = header.ends_with("dependencies");
        } else if in_table {
            found.push(line.to_owned());
        }
    }
    found
}

#[test]
fn parser_reports_every_dependency_table_form() {
    let manifest = "[package]\nname = \"x\"\n[dependencies]\na = \"1\"\n\
                    [target.'cfg(unix)'.dependencies]\nb = \"1\"\n\
                    [dev-dependencies.c]\nversion = \"1\"\n[features]\nd = []\n";
    assert_eq!(
        declared_dependencies(manifest),
        ["a = \"1\"", "b = \"1\"", "dev-dependencies.c"]
    );
}

#[test]
fn manifest_declares_zero_dependencies() {
    assert_eq!(declared_dependencies(MANIFEST), Vec::<String>::new());
}
