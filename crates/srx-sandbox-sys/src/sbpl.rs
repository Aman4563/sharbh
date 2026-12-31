//! macOS Seatbelt (SBPL) profile generator with read-only `plan/**` and config protection.

const PROTECTED_SUBDIRS: &[&str] = &["plan", ".git", ".githooks", ".srx", ".agents"];

/// Input parameters for macOS Seatbelt profile generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SbplConfig {
    pub worktree_root: String,
    pub read_only_mounts: Vec<String>,
    pub writable_dirs: Vec<String>,
    pub deny_network: bool,
    pub allow_loopback_port: Option<u16>,
    pub allow_loopback_bind: bool,
    pub allow_network_bind: bool,
    pub allow_network_inbound: bool,
    pub allow_udp: bool,
    pub allow_unix_socket_dir: Option<String>,
    pub allow_metal: bool,
    pub metal_cache_dir: Option<String>,
    /// When true, start from `allow default` so a debugger can `ptrace` a child.
    /// macOS `deny default` cannot grant `ptrace`. Write and network confinement still apply.
    pub allow_debugger: bool,
}

fn escape_sbpl_string(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            c if c.is_control() || crate::is_bidi_or_invisible(c) => {}
            other => out.push(other),
        }
    }
    out
}

pub(crate) fn is_safe_abs_subpath(raw: &str, allow_root: bool) -> bool {
    if raw.is_empty()
        || raw
            .chars()
            .any(|c| c.is_control() || crate::is_bidi_or_invisible(c))
    {
        return false;
    }
    if !raw.starts_with('/') || raw.contains('\\') {
        return false;
    }
    if raw.split('/').any(|seg| seg == ".." || seg == ".") {
        return false;
    }
    if !allow_root && raw.bytes().all(|b| b == b'/') {
        return false;
    }
    true
}

fn normalize_abs_subpath(raw: &str, allow_root: bool) -> Option<String> {
    if !is_safe_abs_subpath(raw, allow_root) {
        return None;
    }
    if raw.bytes().all(|b| b == b'/') {
        return Some("/".to_owned());
    }
    Some(raw.trim_end_matches('/').to_owned())
}

fn canonicalize_with_ancestor_fallback(norm: &str) -> Option<String> {
    if let Ok(canonical) = std::fs::canonicalize(norm) {
        return Some(canonical.to_string_lossy().into_owned());
    }
    let mut cur = std::path::Path::new(norm);
    let mut tail = Vec::new();
    while let Some(name) = cur.file_name() {
        tail.push(name.to_os_string());
        let parent = cur.parent()?;
        if let Ok(canon_parent) = std::fs::canonicalize(parent) {
            let mut joined = canon_parent;
            for seg in tail.into_iter().rev() {
                joined.push(seg);
            }
            return Some(joined.to_string_lossy().into_owned());
        }
        cur = parent;
    }
    None
}

fn expand_canonical_variants(
    raw: &str,
    allow_root: bool,
    reject_leaf_symlink: bool,
) -> Vec<String> {
    let Some(norm) = normalize_abs_subpath(raw, allow_root) else {
        return Vec::new();
    };
    if reject_leaf_symlink
        && let Ok(meta) = std::fs::symlink_metadata(&norm)
        && meta.file_type().is_symlink()
    {
        return Vec::new();
    }
    let mut variants = vec![norm.clone()];
    if let Some(canon_str) = canonicalize_with_ancestor_fallback(&norm)
        && let Some(canon_norm) = normalize_abs_subpath(&canon_str, allow_root)
        && canon_norm != norm
    {
        variants.push(canon_norm);
    }
    variants
}

/// Generates a minimal default-deny macOS Seatbelt profile.
///
/// Keeps `plan/**`, `.git/**`, `.githooks/**`, `.srx/**`, and `.agents/**` read-only
/// inside the worktree and restricts Mach lookups.
/// Automatically denies reads and writes under `SRX_ROOM_A_DIR` when set to a safe absolute path.
pub fn generate_sbpl_profile(cfg: &SbplConfig) -> String {
    let mut deny_reads = Vec::new();
    if let Ok(raw) = std::env::var("SRX_ROOM_A_DIR") {
        let trimmed = raw.trim();
        if !trimmed.is_empty() && is_safe_abs_subpath(trimmed, false) {
            deny_reads.push(trimmed.to_owned());
        }
    }
    generate_sbpl_profile_with_deny_reads(cfg, &deny_reads)
}

/// Generates a minimal default-deny macOS Seatbelt profile with explicit last-match-wins
/// read/write denials for sensitive directories such as `SRX_ROOM_A_DIR`.
pub fn generate_sbpl_profile_with_deny_reads(
    cfg: &SbplConfig,
    deny_read_paths: &[String],
) -> String {
    if cfg.allow_debugger {
        return generate_debugger_sbpl_profile(cfg);
    }
    let wt_variants = expand_canonical_variants(&cfg.worktree_root, false, false);

    let mut lines = vec![
        "(version 1)".to_owned(),
        "(deny default)".to_owned(),
        "(allow process-exec)".to_owned(),
        "(allow process-fork)".to_owned(),
        "(allow signal (target self))".to_owned(),
        "(allow sysctl-read)".to_owned(),
        "(allow file-read-metadata)".to_owned(),
        "(allow file-read* (literal \"/\") (subpath \"/usr\") (subpath \"/bin\") (subpath \"/System\") (subpath \"/Library\") (subpath \"/private/var/db/dyld\") (literal \"/dev/null\") (literal \"/dev/urandom\") (literal \"/dev/tty\"))".to_owned(),
    ];

    // Emit all allow file-write* rules BEFORE deny file-write* rules so macOS SBPL
    // last-match-wins semantics keep protected subdirs and read-only mounts immutable.
    // When `writable_dirs` is non-empty, keep `worktree_root` read-only and grant writes
    // strictly to validated `writable_dirs`.
    for wt in &wt_variants {
        let escaped = escape_sbpl_string(wt);
        lines.push(format!("(allow file-read* (subpath \"{escaped}\"))"));
        if cfg.writable_dirs.is_empty() {
            lines.push(format!("(allow file-write* (subpath \"{escaped}\"))"));
        }
    }
    for wdir in &cfg.writable_dirs {
        for variant in expand_canonical_variants(wdir, false, true) {
            let escaped = escape_sbpl_string(&variant);
            lines.push(format!(
                "(allow file-read* file-write* (subpath \"{escaped}\"))"
            ));
        }
    }

    lines.push("(allow file-write* (literal \"/dev/null\") (literal \"/dev/tty\"))".to_owned());
    lines.push("(allow mach-lookup (global-name \"com.apple.system.logger\") (global-name \"com.apple.CoreServices.coreservicesd\"))".to_owned());

    if cfg.allow_metal {
        lines.push(
            "(allow iokit-open (iokit-user-client-class \"AGXDeviceUserClient\") (iokit-user-client-class \"AGXSharedUserClient\") (iokit-user-client-class \"IOAccelerator\"))".to_owned(),
        );
        lines.push("(allow mach-lookup (global-name \"com.apple.MTLCompilerService\"))".to_owned());
    }
    if let Some(dir) = &cfg.metal_cache_dir {
        for variant in expand_canonical_variants(dir, false, true) {
            let escaped = escape_sbpl_string(&variant);
            lines.push(format!(
                "(allow file-read* file-write* (subpath \"{escaped}\"))"
            ));
        }
    }

    if cfg.deny_network {
        lines.push("(deny network*)".to_owned());
        if let Some(port) = cfg.allow_loopback_port
            && port > 0
        {
            lines.push(format!(
                "(allow network-outbound (remote tcp \"localhost:{port}\"))"
            ));
        }
        if cfg.allow_loopback_bind {
            lines.push("(allow network-bind (local tcp \"localhost:*\"))".to_owned());
            lines.push("(allow network-inbound (local tcp \"localhost:*\"))".to_owned());
        }
        if let Some(dir) = &cfg.allow_unix_socket_dir {
            for variant in expand_canonical_variants(dir, false, true) {
                let escaped = escape_sbpl_string(&variant);
                lines.push(format!(
                    "(allow network-bind (local unix-socket (subpath \"{escaped}\")))"
                ));
                lines.push(format!(
                    "(allow network-inbound (local unix-socket (subpath \"{escaped}\")))"
                ));
                lines.push(format!(
                    "(allow network-outbound (remote unix-socket (subpath \"{escaped}\")))"
                ));
                lines.push(format!(
                    "(allow file-read* file-write* (subpath \"{escaped}\"))"
                ));
            }
        }
    } else {
        lines.push("(deny network*)".to_owned());
        if cfg.allow_udp {
            lines.push("(allow network-outbound (remote ip))".to_owned());
        } else {
            lines.push("(allow network-outbound (remote tcp))".to_owned());
        }
        // Deny ambient Unix sockets and unpinned loopback targets after the broad outbound allow.
        // Seatbelt SBPL accepts only `*` or `localhost` as the host token in `(remote ip ...)`;
        // `"localhost:*"` covers both `127.0.0.1` and `::1`.
        lines.push("(deny network-outbound (remote unix-socket))".to_owned());
        lines.push("(deny network-outbound (remote ip \"localhost:*\"))".to_owned());
        if let Some(port) = cfg.allow_loopback_port
            && port > 0
        {
            lines.push(format!(
                "(allow network-outbound (remote tcp \"localhost:{port}\"))"
            ));
        }
        if let Some(dir) = &cfg.allow_unix_socket_dir {
            for variant in expand_canonical_variants(dir, false, true) {
                let escaped = escape_sbpl_string(&variant);
                lines.push(format!(
                    "(allow network-bind (local unix-socket (subpath \"{escaped}\")))"
                ));
                lines.push(format!(
                    "(allow network-inbound (local unix-socket (subpath \"{escaped}\")))"
                ));
                lines.push(format!(
                    "(allow network-outbound (remote unix-socket (subpath \"{escaped}\")))"
                ));
                lines.push(format!(
                    "(allow file-read* file-write* (subpath \"{escaped}\"))"
                ));
            }
        }
        if cfg.allow_network_bind {
            if cfg.allow_udp {
                lines.push("(allow network-bind (local ip))".to_owned());
            } else {
                lines.push("(allow network-bind (local tcp))".to_owned());
            }
        } else if cfg.allow_loopback_bind {
            lines.push("(allow network-bind (local tcp \"localhost:*\"))".to_owned());
        }
        if cfg.allow_network_inbound {
            if cfg.allow_udp {
                lines.push("(allow network-inbound (local ip))".to_owned());
            } else {
                lines.push("(allow network-inbound (local tcp))".to_owned());
            }
        } else if cfg.allow_loopback_bind {
            lines.push("(allow network-inbound (local tcp \"localhost:*\"))".to_owned());
        }
    }

    // Read-only mounts and protected worktree subdirs must come AFTER all write allows.
    for ro in &cfg.read_only_mounts {
        for variant in expand_canonical_variants(ro, true, false) {
            let escaped = escape_sbpl_string(&variant);
            lines.push(format!("(allow file-read* (subpath \"{escaped}\"))"));
            lines.push(format!("(deny file-write* (subpath \"{escaped}\"))"));
        }
    }
    for wt in &wt_variants {
        for sub in PROTECTED_SUBDIRS {
            let sub_path = format!("{}/{}", wt.trim_end_matches('/'), sub);
            let sub_escaped = escape_sbpl_string(&sub_path);
            lines.push(format!("(deny file-write* (subpath \"{sub_escaped}\"))"));
        }
    }

    // Emit explicit deny-read/write rules LAST so macOS SBPL last-match-wins blocks
    // Room A access even when a parent directory appears in `read_only_mounts`.
    for deny_path in deny_read_paths {
        for variant in expand_canonical_variants(deny_path, false, false) {
            let escaped = escape_sbpl_string(&variant);
            lines.push(format!("(deny file-read* (subpath \"{escaped}\"))"));
            lines.push(format!("(deny file-write* (subpath \"{escaped}\"))"));
        }
    }

    lines.join("\n")
}

/// Generates a macOS Seatbelt wrapper profile for Room B agent launches that allows
/// normal developer tooling while denying kernel reads and writes under `room_a_dir`.
pub fn generate_room_b_agent_sbpl_profile(room_a_dir: &str) -> Result<String, String> {
    if room_a_dir
        .chars()
        .any(|c| c.is_control() || crate::is_bidi_or_invisible(c))
    {
        return Err("Room A deny path contains control or invisible characters".to_owned());
    }
    let trimmed = room_a_dir.trim();
    if !is_safe_abs_subpath(trimmed, false) {
        return Err("Room A deny path must be a safe non-root absolute path".to_owned());
    }
    let variants = expand_canonical_variants(trimmed, false, false);
    if variants.is_empty() {
        return Err("Room A deny path produced no valid SBPL variants".to_owned());
    }
    let mut lines = vec!["(version 1)".to_owned(), "(allow default)".to_owned()];
    for variant in &variants {
        let escaped = escape_sbpl_string(variant);
        lines.push(format!("(deny file-read* (subpath \"{escaped}\"))"));
        lines.push(format!("(deny file-write* (subpath \"{escaped}\"))"));
    }
    Ok(lines.join("\n"))
}

/// Debugger Seatbelt profile. Starts from `allow default` because macOS cannot
/// grant `ptrace` under `deny default`, then restores write and network confinement.
fn generate_debugger_sbpl_profile(cfg: &SbplConfig) -> String {
    let wt_variants = expand_canonical_variants(&cfg.worktree_root, false, false);
    let mut lines = vec!["(version 1)".to_owned(), "(allow default)".to_owned()];

    if cfg.deny_network {
        lines.push("(deny network*)".to_owned());
        if let Some(port) = cfg.allow_loopback_port
            && port > 0
        {
            lines.push(format!(
                "(allow network-outbound (remote tcp \"localhost:{port}\"))"
            ));
        }
        if cfg.allow_loopback_bind {
            lines.push("(allow network-bind (local tcp \"localhost:*\"))".to_owned());
            lines.push("(allow network-inbound (local tcp \"localhost:*\"))".to_owned());
        }
        if let Some(dir) = &cfg.allow_unix_socket_dir {
            for variant in expand_canonical_variants(dir, false, true) {
                let escaped = escape_sbpl_string(&variant);
                lines.push(format!(
                    "(allow network-bind (local unix-socket (subpath \"{escaped}\")))"
                ));
                lines.push(format!(
                    "(allow network-inbound (local unix-socket (subpath \"{escaped}\")))"
                ));
                lines.push(format!(
                    "(allow network-outbound (remote unix-socket (subpath \"{escaped}\")))"
                ));
            }
        }
    } else {
        lines.push("(deny network*)".to_owned());
        if cfg.allow_udp {
            lines.push("(allow network-outbound (remote ip))".to_owned());
        } else {
            lines.push("(allow network-outbound (remote tcp))".to_owned());
        }
        lines.push("(deny network-outbound (remote unix-socket))".to_owned());
        lines.push("(deny network-outbound (remote ip \"localhost:*\"))".to_owned());
        if let Some(port) = cfg.allow_loopback_port
            && port > 0
        {
            lines.push(format!(
                "(allow network-outbound (remote tcp \"localhost:{port}\"))"
            ));
        }
        if let Some(dir) = &cfg.allow_unix_socket_dir {
            for variant in expand_canonical_variants(dir, false, true) {
                let escaped = escape_sbpl_string(&variant);
                lines.push(format!(
                    "(allow network-bind (local unix-socket (subpath \"{escaped}\")))"
                ));
                lines.push(format!(
                    "(allow network-inbound (local unix-socket (subpath \"{escaped}\")))"
                ));
                lines.push(format!(
                    "(allow network-outbound (remote unix-socket (subpath \"{escaped}\")))"
                ));
            }
        }
        if cfg.allow_network_bind {
            if cfg.allow_udp {
                lines.push("(allow network-bind (local ip))".to_owned());
            } else {
                lines.push("(allow network-bind (local tcp))".to_owned());
            }
        } else if cfg.allow_loopback_bind {
            lines.push("(allow network-bind (local tcp \"localhost:*\"))".to_owned());
        }
        if cfg.allow_network_inbound {
            if cfg.allow_udp {
                lines.push("(allow network-inbound (local ip))".to_owned());
            } else {
                lines.push("(allow network-inbound (local tcp))".to_owned());
            }
        } else if cfg.allow_loopback_bind {
            lines.push("(allow network-inbound (local tcp \"localhost:*\"))".to_owned());
        }
    }

    lines.push("(deny file-write*)".to_owned());
    for wt in &wt_variants {
        let escaped = escape_sbpl_string(wt);
        if cfg.writable_dirs.is_empty() {
            lines.push(format!("(allow file-write* (subpath \"{escaped}\"))"));
        }
    }
    for wdir in &cfg.writable_dirs {
        for variant in expand_canonical_variants(wdir, false, true) {
            let escaped = escape_sbpl_string(&variant);
            lines.push(format!("(allow file-write* (subpath \"{escaped}\"))"));
        }
    }
    lines.push(
        "(allow file-write* (literal \"/dev/null\") (literal \"/dev/tty\") (literal \"/dev/ptmx\") (subpath \"/dev\"))"
            .to_owned(),
    );
    for ro in &cfg.read_only_mounts {
        for variant in expand_canonical_variants(ro, true, false) {
            let escaped = escape_sbpl_string(&variant);
            lines.push(format!("(deny file-write* (subpath \"{escaped}\"))"));
        }
    }
    for wt in &wt_variants {
        for sub in PROTECTED_SUBDIRS {
            let sub_path = format!("{}/{}", wt.trim_end_matches('/'), sub);
            let sub_escaped = escape_sbpl_string(&sub_path);
            lines.push(format!("(deny file-write* (subpath \"{sub_escaped}\"))"));
        }
    }
    lines.join("\n")
}
