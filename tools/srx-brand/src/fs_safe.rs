//! Portable, symlink-safe, bounded file I/O without `unsafe` or `libc`.

use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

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

#[cfg(windows)]
fn is_reparse_point(meta: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
    meta.file_type().is_symlink() || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
}

#[cfg(not(windows))]
fn is_reparse_point(meta: &fs::Metadata) -> bool {
    meta.file_type().is_symlink()
}

/// Validates a repository-relative forward-slash path.
pub fn validate_rel_path(rel: &str) -> Result<(), String> {
    if rel.is_empty() {
        return Err("[BRAND_SPEC_INVALID] Relative path cannot be empty.".to_owned());
    }
    if rel.chars().any(char::is_control) {
        return Err(format!(
            "[BRAND_SPEC_INVALID] Relative path '{rel}' contains a control character."
        ));
    }
    if rel.contains('\\') || rel.contains(':') {
        return Err(format!(
            "[BRAND_SYMLINK] Relative path '{rel}' uses forbidden separator or drive prefix."
        ));
    }
    if rel.starts_with('/') || rel.ends_with('/') {
        return Err(format!(
            "[BRAND_SYMLINK] Relative path '{rel}' cannot start or end with '/'."
        ));
    }
    for part in rel.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return Err(format!(
                "[BRAND_SYMLINK] Relative path '{rel}' contains traversal or empty segment."
            ));
        }
    }
    Ok(())
}

/// Joins a validated relative path onto `root`.
pub fn join_rel(root: &Path, rel: &str) -> Result<PathBuf, String> {
    validate_rel_path(rel)?;
    let mut out = root.to_path_buf();
    for part in rel.split('/') {
        out.push(part);
    }
    Ok(out)
}

/// Rejects symlinks or reparse points on `root` and every existing component along `rel`.
pub fn check_no_symlink_ancestors(root: &Path, rel: &str) -> Result<(), String> {
    validate_rel_path(rel)?;
    let root_meta = fs::symlink_metadata(root).map_err(|e| {
        format!(
            "[BRAND_SPEC_INVALID] Cannot inspect repository root '{}': {e}.",
            root.display()
        )
    })?;
    if is_reparse_point(&root_meta) {
        return Err(format!(
            "[BRAND_SYMLINK] Repository root '{}' cannot be a symlink or reparse point.",
            root.display()
        ));
    }
    let mut cur = root.to_path_buf();
    for part in rel.split('/') {
        cur.push(part);
        match fs::symlink_metadata(&cur) {
            Ok(meta) => {
                if is_reparse_point(&meta) {
                    return Err(format!(
                        "[BRAND_SYMLINK] Path '{rel}' traverses symlink or reparse point '{}'.",
                        cur.display()
                    ));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => break,
            Err(e) => {
                return Err(format!(
                    "[BRAND_SPEC_INVALID] Cannot inspect '{}': {e}.",
                    cur.display()
                ));
            }
        }
    }
    Ok(())
}

/// Returns `true` if `path` exists as a non-symlink regular file.
pub fn is_regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| !is_reparse_point(&m) && m.file_type().is_file())
}

/// Returns `true` if `path` exists as a symlink or reparse point.
pub fn is_symlink_or_reparse(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| is_reparse_point(&m))
}

/// Reads a regular non-symlink file with a hard byte cap.
pub fn read_regular_bytes_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    let meta = fs::symlink_metadata(path)
        .map_err(|e| format!("Cannot inspect '{}': {e}.", path.display()))?;
    if is_reparse_point(&meta) || !meta.file_type().is_file() {
        return Err(format!(
            "[BRAND_SYMLINK] Path '{}' must be a regular non-symlink file.",
            path.display()
        ));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK);
    }
    let file = opts
        .open(path)
        .map_err(|e| format!("[BRAND_SYMLINK] Cannot open '{}': {e}.", path.display()))?;
    let fmeta = file
        .metadata()
        .map_err(|e| format!("Cannot stat opened '{}': {e}.", path.display()))?;
    if !fmeta.file_type().is_file() {
        return Err(format!(
            "[BRAND_SYMLINK] Opened path '{}' is not a regular file.",
            path.display()
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if (fmeta.dev(), fmeta.ino()) != (meta.dev(), meta.ino()) {
            return Err(format!(
                "[BRAND_SYMLINK] Path '{}' changed between stat and open.",
                path.display()
            ));
        }
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|e| format!("Cannot read '{}': {e}.", path.display()))?;
    if (buf.len() as u64) > max_bytes {
        return Err(format!(
            "[BRAND_CAP_EXCEEDED] File '{}' exceeds {max_bytes} B cap.",
            path.display()
        ));
    }
    Ok(buf)
}

/// Reads a regular non-symlink UTF-8 file with a hard byte cap.
pub fn read_regular_utf8_capped(path: &Path, max_bytes: u64) -> Result<String, String> {
    let bytes = read_regular_bytes_capped(path, max_bytes)?;
    String::from_utf8(bytes)
        .map_err(|e| format!("[BRAND_SPEC_INVALID] File '{}' is not valid UTF-8: {e}.", path.display()))
}

/// Validates and reads an external input file (for example `--master`), rejecting symlinks and non-regular files.
pub fn validate_external_regular_file(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    let meta = fs::symlink_metadata(path).map_err(|e| {
        format!(
            "[BRAND_MASTER_QA] Cannot inspect external input '{}': {e}.",
            path.display()
        )
    })?;
    if is_reparse_point(&meta) || !meta.file_type().is_file() {
        return Err(format!(
            "[BRAND_SYMLINK] External input '{}' must be a regular non-symlink file.",
            path.display()
        ));
    }
    read_regular_bytes_capped(path, max_bytes)
}

fn ensure_safe_parent_dirs(root: &Path, rel: &str) -> Result<PathBuf, String> {
    let mut cur = root.to_path_buf();
    let mut parts: Vec<&str> = rel.split('/').collect();
    let _file_name = parts.pop();
    for part in parts {
        cur.push(part);
        match fs::symlink_metadata(&cur) {
            Ok(meta) => {
                if is_reparse_point(&meta) {
                    return Err(format!(
                        "[BRAND_SYMLINK] Parent directory '{}' cannot be a symlink.",
                        cur.display()
                    ));
                }
                if !meta.file_type().is_dir() {
                    return Err(format!(
                        "[BRAND_SPEC_INVALID] Parent path '{}' is not a directory.",
                        cur.display()
                    ));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir(&cur).map_err(|ce| {
                    format!("Cannot create directory '{}': {ce}.", cur.display())
                })?;
            }
            Err(e) => {
                return Err(format!(
                    "Cannot inspect directory '{}': {e}.",
                    cur.display()
                ));
            }
        }
    }
    Ok(cur)
}

fn write_atomic_into_dir(dst: &Path, parent: &Path, bytes: &[u8]) -> Result<(), String> {
    static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
    match fs::symlink_metadata(dst) {
        Ok(m) if is_reparse_point(&m) || !m.file_type().is_file() => {
            return Err(format!(
                "[BRAND_SYMLINK] Refusing to overwrite symlink or non-regular file '{}'.",
                dst.display()
            ));
        }
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("Cannot inspect '{}': {e}.", dst.display())),
    }
    let name = dst
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("brand");
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{name}.{}.{seq}.tmp", std::process::id()));
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK);
    }
    let mut file = opts
        .open(&tmp)
        .map_err(|e| format!("Cannot create temporary file '{}': {e}.", tmp.display()))?;
    if !file
        .metadata()
        .map_err(|e| format!("Cannot stat temporary file '{}': {e}.", tmp.display()))?
        .file_type()
        .is_file()
    {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(format!(
            "[BRAND_SYMLINK] Temporary file '{}' is not a regular file.",
            tmp.display()
        ));
    }
    if let Err(e) = file.write_all(bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(&tmp);
        return Err(format!("Cannot write temporary file '{}': {e}.", tmp.display()));
    }
    drop(file);
    if let Err(e) = fs::rename(&tmp, dst) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("Cannot replace '{}': {e}.", dst.display()));
    }
    Ok(())
}

/// Atomically writes `bytes` to `root/rel` after rejecting symlinks and traversal.
pub fn write_regular_atomic(root: &Path, rel: &str, bytes: &[u8]) -> Result<(), String> {
    check_no_symlink_ancestors(root, rel)?;
    let parent = ensure_safe_parent_dirs(root, rel)?;
    let dst = join_rel(root, rel)?;
    write_atomic_into_dir(&dst, &parent, bytes)
}

/// Atomically writes `bytes` to an external destination (used for `--social-kit`).
pub fn write_external_atomic(dst: &Path, bytes: &[u8]) -> Result<(), String> {
    for comp in dst.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(format!(
                "[BRAND_SYMLINK] External output path '{}' contains '..'.",
                dst.display()
            ));
        }
    }
    let parent = dst
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)
        .map_err(|e| format!("Cannot create directory '{}': {e}.", parent.display()))?;
    let pmeta = fs::symlink_metadata(parent)
        .map_err(|e| format!("Cannot inspect directory '{}': {e}.", parent.display()))?;
    if is_reparse_point(&pmeta) || !pmeta.file_type().is_dir() {
        return Err(format!(
            "[BRAND_SYMLINK] External parent '{}' cannot be a symlink or non-directory.",
            parent.display()
        ));
    }
    write_atomic_into_dir(dst, parent, bytes)
}
