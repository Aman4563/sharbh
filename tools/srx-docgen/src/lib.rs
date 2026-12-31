pub mod check;
pub mod community;
pub mod deferred;
pub mod features;
pub mod glossary;
pub mod narrative;
pub mod refcheck;
pub mod render;
pub mod scan;
pub mod sha256;
pub mod tokens;

use check::{Violation, collect_markdown_files, is_header_required, rel_path};
use render::{sync_design_frontmatter, sync_text_with_options};
use scan::{RepoFacts, scan_repo};
use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

pub const MAX_DOC_FILE_BYTES: u64 = 16 * 1024 * 1024;

pub(crate) const UI_DIAGRAM_SVGS: &[&str] = &[
    "brand/assets/budgets-dark.svg",
    "brand/assets/budgets-light.svg",
    "brand/assets/terminal-dark.svg",
    "brand/assets/terminal-light.svg",
    "brand/assets/topology-dark.svg",
    "brand/assets/topology-light.svg",
    "brand/assets/typography-dark.svg",
    "brand/assets/typography-light.svg",
];

fn extract_manifest_path(raw: &str) -> Option<String> {
    let item = raw.trim().strip_prefix("- ")?;
    if let Some(inner) = item
        .trim()
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
    {
        for part in inner.split(',') {
            let Some((k, v)) = part.split_once(':') else {
                continue;
            };
            if k.trim() == "path" {
                let val = v.trim().trim_matches('"').trim_matches('\'');
                if !val.is_empty() {
                    return Some(val.to_owned());
                }
            }
        }
        None
    } else if let Some(rest) = item.trim().strip_prefix("path:") {
        let val = rest.trim().trim_matches('"').trim_matches('\'');
        if val.is_empty() {
            None
        } else {
            Some(val.to_owned())
        }
    } else {
        None
    }
}

/// Reads `brand/assets/*.svg` paths listed under `generated:` in schema v2 `brand/manifest.yaml`.
/// Returns an empty set when the manifest is absent or `schema_version != 2`.
pub(crate) fn load_brand_generated_svgs(root: &Path) -> io::Result<HashSet<String>> {
    let path = root.join("brand/manifest.yaml");
    match fs::symlink_metadata(&path) {
        Ok(m) if m.file_type().is_symlink() || !m.file_type().is_file() => {
            return Ok(HashSet::new());
        }
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(HashSet::new()),
        Err(e) => return Err(e),
    }
    let text = read_regular_utf8_capped(&path, MAX_DOC_FILE_BYTES)?;
    let mut is_v2 = false;
    for raw in text.lines() {
        let t = raw.trim();
        if let Some(rest) = t.strip_prefix("schema_version:") {
            is_v2 = rest.trim() == "2";
            break;
        }
    }
    if !is_v2 {
        return Ok(HashSet::new());
    }
    let mut out = HashSet::new();
    let mut in_generated = false;
    for raw in text.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !raw.starts_with(' ') {
            in_generated = trimmed == "generated:";
            continue;
        }
        if in_generated
            && let Some(p) = extract_manifest_path(trimmed)
            && p.starts_with("brand/assets/")
            && p.ends_with(".svg")
        {
            out.insert(p);
        }
    }
    Ok(out)
}

#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NOFOLLOW: i32 = 0x0100;
#[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
const UNIX_O_NOFOLLOW: i32 = 0o100000;
#[cfg(all(
    target_os = "linux",
    not(any(target_arch = "aarch64", target_arch = "arm"))
))]
const UNIX_O_NOFOLLOW: i32 = 0x20000;
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
const UNIX_O_NOFOLLOW: i32 = 0;

#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const UNIX_O_NONBLOCK: i32 = 0x0004;
#[cfg(target_os = "linux")]
const UNIX_O_NONBLOCK: i32 = 0x0800;
#[cfg(all(
    unix,
    not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "dragonfly",
        target_os = "linux"
    ))
))]
const UNIX_O_NONBLOCK: i32 = 0;

pub(crate) fn read_regular_utf8_capped(path: &Path, max_bytes: u64) -> io::Result<String> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "path '{}' must be a regular non-symlink file",
                path.display()
            ),
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK);
    }
    let file = opts.open(path)?;
    let fmeta = file.metadata()?;
    if !fmeta.file_type().is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("opened path '{}' is not a regular file", path.display()),
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (fmeta.dev(), fmeta.ino()) != (meta.dev(), meta.ino()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("path '{}' changed between stat and open", path.display()),
            ));
        }
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)?;
    if (buf.len() as u64) > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("file '{}' exceeds {max_bytes} byte cap", path.display()),
        ));
    }
    String::from_utf8(buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

pub(crate) fn write_regular_atomic(path: &Path, content: &str) -> io::Result<()> {
    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
    match fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() || !m.file_type().is_file() => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "refusing to overwrite symlink or non-regular file '{}'",
                    path.display()
                ),
            ));
        }
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent_meta = fs::symlink_metadata(parent)?;
    if parent_meta.file_type().is_symlink() || !parent_meta.file_type().is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "refusing symlink or non-directory parent '{}'",
                parent.display()
            ),
        ));
    }
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("doc");
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{name}.{}.{seq}.tmp", std::process::id()));
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK);
    }
    let mut file = opts.open(&tmp)?;
    if !file.metadata()?.file_type().is_file() {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("temp path '{}' is not a regular file", tmp.display()),
        ));
    }
    if let Err(e) = file
        .write_all(content.as_bytes())
        .and_then(|()| file.sync_all())
    {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    drop(file);
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

pub fn sync_repo(root: &Path) -> io::Result<(RepoFacts, Vec<String>)> {
    let facts = scan_repo(root)?;
    let files = collect_markdown_files(root)?;
    let mut modified = Vec::new();

    for path in files {
        let rel = rel_path(root, &path);
        let text = read_regular_utf8_capped(&path, MAX_DOC_FILE_BYTES)?;
        let (stage_text, fm_changed) = if rel == "brand/DESIGN.md" {
            sync_design_frontmatter(&text, &facts)
        } else {
            (text, false)
        };
        let (updated, changed) =
            sync_text_with_options(&stage_text, &facts, is_header_required(&rel))
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        if fm_changed || changed {
            write_regular_atomic(&path, &updated)?;
            modified.push(rel);
        }
    }

    if let Some(Ok(tokens)) = facts.tokens.as_ref() {
        let gen_dir = root.join("brand/generated");
        fs::create_dir_all(&gen_dir)?;
        let tokens_rs_path = gen_dir.join("tokens.rs");
        let expected_rs = tokens.render_tokens_rs();
        let needs_write = match fs::symlink_metadata(&tokens_rs_path) {
            Ok(m) if m.file_type().is_symlink() || !m.file_type().is_file() => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!(
                        "brand/generated/tokens.rs '{}' must be a regular non-symlink file",
                        tokens_rs_path.display()
                    ),
                ));
            }
            Ok(_) => read_regular_utf8_capped(&tokens_rs_path, MAX_DOC_FILE_BYTES)? != expected_rs,
            Err(e) if e.kind() == io::ErrorKind::NotFound => true,
            Err(e) => return Err(e),
        };
        if needs_write {
            write_regular_atomic(&tokens_rs_path, &expected_rs)?;
            modified.push("brand/generated/tokens.rs".to_owned());
        }

        if let Some(community_res) = community::load_community_catalog(root, Some(tokens))? {
            let catalog = community_res.map_err(|errs| {
                let first = errs
                    .first()
                    .map(|e| format!("{}:{} [{}] {}", e.file, e.line, e.code, e.message))
                    .unwrap_or_else(|| "community theme validation failed".to_owned());
                io::Error::new(io::ErrorKind::InvalidData, first)
            })?;
            let comm_rs_path = gen_dir.join("community.rs");
            let expected_comm = catalog.render_community_rs();
            let needs_comm_write = match fs::symlink_metadata(&comm_rs_path) {
                Ok(m) if m.file_type().is_symlink() || !m.file_type().is_file() => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        format!(
                            "brand/generated/community.rs '{}' must be a regular non-symlink file",
                            comm_rs_path.display()
                        ),
                    ));
                }
                Ok(_) => {
                    read_regular_utf8_capped(&comm_rs_path, MAX_DOC_FILE_BYTES)? != expected_comm
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => true,
                Err(e) => return Err(e),
            };
            if needs_comm_write {
                write_regular_atomic(&comm_rs_path, &expected_comm)?;
                modified.push("brand/generated/community.rs".to_owned());
            }
        }

        let brand_generated_svgs = load_brand_generated_svgs(root)?;
        for &ui_svg in UI_DIAGRAM_SVGS {
            if brand_generated_svgs.contains(ui_svg) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "OWNERSHIP_CONFLICT: UI diagram '{ui_svg}' cannot appear under brand/manifest.yaml generated:"
                    ),
                ));
            }
        }
        let assets_dir = root.join("brand/assets");
        if fs::symlink_metadata(&assets_dir)
            .is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_dir())
        {
            let mut svgs = Vec::new();
            for entry in fs::read_dir(&assets_dir)? {
                let entry = entry?;
                if entry.file_type()?.is_symlink() {
                    continue;
                }
                let path = entry.path();
                if fs::symlink_metadata(&path)
                    .is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_file())
                    && path.extension().and_then(|e| e.to_str()) == Some("svg")
                {
                    svgs.push(path);
                }
            }
            svgs.sort();
            for svg_path in svgs {
                let rel = rel_path(root, &svg_path);
                if brand_generated_svgs.contains(&rel) {
                    continue;
                }
                let svg_text = read_regular_utf8_capped(&svg_path, MAX_DOC_FILE_BYTES)?;
                let (updated_svg, svg_changed) = tokens.sync_svg_palette_blocks(&svg_text);
                if svg_changed {
                    write_regular_atomic(&svg_path, &updated_svg)?;
                    modified.push(rel);
                }
            }
        }
    }

    Ok((facts, modified))
}

pub fn check_all(root: &Path) -> io::Result<(RepoFacts, Vec<Violation>)> {
    let facts = scan_repo(root)?;
    let mut violations = check::check_repo(root, &facts)?;
    let brand_tokens = facts.tokens.as_ref().and_then(|r| r.as_ref().ok());
    community::check_community_themes(root, brand_tokens, &mut violations)?;
    let _ = refcheck::check_repo(root, &mut violations)?;
    Ok((facts, violations))
}

/// Returns `true` for Unicode bidirectional override and isolate controls (ADR-0034).
pub const fn is_bidi_override(ch: char) -> bool {
    matches!(
        ch,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

/// Returns `true` for the canonical superset of bidi-override and invisible format scalars (ADR-0034).
pub const fn is_invisible_format(ch: char) -> bool {
    is_bidi_override(ch)
        || matches!(
            ch,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{115F}'..='\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200D}'
                | '\u{2028}'..='\u{2029}'
                | '\u{2060}'..='\u{2065}'
                | '\u{206A}'..='\u{206F}'
                | '\u{3164}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{E0000}'..='\u{E007F}'
        )
}

/// Returns `true` for Unicode control characters or any scalar matched by [`is_invisible_format`].
pub fn is_invisible_or_control(ch: char) -> bool {
    ch.is_control() || is_invisible_format(ch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adr0034_canonical_unicode_predicates() {
        for ch in [
            '\u{061C}', '\u{200E}', '\u{200F}', '\u{202A}', '\u{202E}', '\u{2066}', '\u{2069}',
        ] {
            assert!(is_bidi_override(ch));
            assert!(is_invisible_format(ch));
            assert!(is_invisible_or_control(ch));
        }
        for ch in [
            '\u{00AD}',
            '\u{034F}',
            '\u{115F}',
            '\u{1160}',
            '\u{17B4}',
            '\u{17B5}',
            '\u{180E}',
            '\u{200B}',
            '\u{200C}',
            '\u{200D}',
            '\u{2028}',
            '\u{2029}',
            '\u{2060}',
            '\u{2065}',
            '\u{206A}',
            '\u{206F}',
            '\u{3164}',
            '\u{FEFF}',
            '\u{FFA0}',
            '\u{FFF9}',
            '\u{FFFA}',
            '\u{FFFB}',
            '\u{E0000}',
            '\u{E007F}',
        ] {
            assert!(is_invisible_format(ch), "missing U+{:04X}", ch as u32);
            assert!(is_invisible_or_control(ch), "missing U+{:04X}", ch as u32);
        }
        for ch in ['\0', '\n', '\r', '\t', '\x1b', '\u{0085}'] {
            assert!(is_invisible_or_control(ch));
        }
        for ch in ['a', ' ', 'é', '0', '/'] {
            assert!(!is_bidi_override(ch));
            assert!(!is_invisible_format(ch));
            assert!(!is_invisible_or_control(ch));
        }
    }

    #[test]
    fn regular_io_helpers_enforce_cap_and_reject_symlinks() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("srx-docgen-lib-io-{}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));

        let file = dir.join("doc.md");
        write_regular_atomic(&file, "# Hello\n").unwrap_or_else(|e| panic!("write: {e}"));
        let got = read_regular_utf8_capped(&file, 64).unwrap_or_else(|e| panic!("read: {e}"));
        assert_eq!(got, "# Hello\n");
        assert!(read_regular_utf8_capped(&file, 4).is_err());

        #[cfg(unix)]
        {
            let link = dir.join("link.md");
            std::os::unix::fs::symlink(&file, &link).unwrap_or_else(|e| panic!("symlink: {e}"));
            assert!(read_regular_utf8_capped(&link, 64).is_err());
            assert!(write_regular_atomic(&link, "nope").is_err());

            let link_dir = std::env::temp_dir().join(format!(
                "srx-docgen-lib-linkdir-{}-{nanos}",
                std::process::id()
            ));
            let _ = fs::remove_file(&link_dir);
            std::os::unix::fs::symlink(&dir, &link_dir)
                .unwrap_or_else(|e| panic!("symlink dir: {e}"));
            assert!(write_regular_atomic(&link_dir.join("out.md"), "nope").is_err());
            let _ = fs::remove_file(&link_dir);
        }

        let _ = fs::remove_dir_all(&dir);
    }
}
