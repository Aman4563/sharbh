use crate::config::HostFlowConfig;
use crate::json::JsonValue;
use crate::worktree::{OrphanTarget, detect_orphaned_targets, dir_size_bytes, run_command_bounded};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

pub const DISK_REPORT_SCHEMA_VERSION: u64 = 1;
const DISK_PROBE_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_DF_OUTPUT_BYTES: usize = 64 * 1024;
const GIB: u64 = 1024 * 1024 * 1024;
const MIB: u64 = 1024 * 1024;

/// Non-Vyuha submodules inside `sharbh` excluded from Phase 0 orphan scanning.
const DEFERRED_SUBMODULES: &[&str] = &["gateway", "hub", "catalog"];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiskBuckets {
    pub slots: u64,
    pub refinery: u64,
    pub tools_target: u64,
    pub ra: u64,
    pub worktrees: u64,
    pub git_objects: u64,
    pub orphaned_targets_bytes: u64,
    pub unmanaged_worktrees_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnmanagedEntry {
    pub path: PathBuf,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiskReport {
    pub schema_version: u64,
    pub state_root: PathBuf,
    pub worktree_root: PathBuf,
    pub free_bytes: u64,
    pub free_floor_bytes: u64,
    pub managed_total_bytes: u64,
    pub budget_bytes: u64,
    pub buckets: DiskBuckets,
    pub orphaned_targets: Vec<OrphanTarget>,
    pub unmanaged_worktrees: Vec<UnmanagedEntry>,
}

fn nearest_existing_dir(path: &Path) -> PathBuf {
    let mut cur = path;
    loop {
        if cur.exists() {
            return cur.to_path_buf();
        }
        match cur.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => cur = parent,
            _ => return PathBuf::from("."),
        }
    }
}

/// Parse POSIX `df -Pk` output (single-line or wrapped 2-line row) into free bytes.
pub fn parse_df_pk_available_bytes(output: &str) -> Result<u64, String> {
    let mut lines = output.lines().map(str::trim).filter(|l| !l.is_empty());
    let Some(_header) = lines.next() else {
        return Err("df -Pk returned empty output".to_owned());
    };
    let mut tokens: Vec<&str> = Vec::new();
    for line in lines {
        tokens.extend(line.split_whitespace());
    }
    if tokens.len() < 5 {
        return Err(format!(
            "unexpected df -Pk output row ({} columns)",
            tokens.len()
        ));
    }
    // Columns: Filesystem, 1024-blocks, Used, Available, Capacity, Mounted on.
    // Some device names contain spaces on rare mounts; scan backward from the percentage token.
    let cap_idx = tokens
        .iter()
        .position(|t| t.ends_with('%'))
        .ok_or_else(|| "df -Pk output missing Capacity% column".to_owned())?;
    if cap_idx == 0 {
        return Err("df -Pk output missing Available column".to_owned());
    }
    let avail_kib = tokens[cap_idx - 1]
        .parse::<u64>()
        .map_err(|_| format!("invalid df -Pk Available blocks: '{}'", tokens[cap_idx - 1]))?;
    Ok(avail_kib.saturating_mul(1024))
}

#[cfg(windows)]
pub fn parse_fsutil_free_bytes(output: &str) -> Result<u64, String> {
    for line in output.lines() {
        let low = line.to_ascii_lowercase();
        if low.contains("free bytes")
            && let Some((_, rhs)) = line.split_once(':')
        {
            let digits: String = rhs.chars().filter(|c| c.is_ascii_digit()).collect();
            if let Ok(val) = digits.parse::<u64>() {
                return Ok(val);
            }
        }
    }
    Err("fsutil volume diskfree output missing free bytes count".to_owned())
}

/// Probe physical free bytes on the filesystem backing `path`.
pub fn probe_free_bytes(path: &Path) -> Result<u64, String> {
    let target = nearest_existing_dir(path);
    #[cfg(windows)]
    {
        let mut cmd = Command::new("fsutil");
        cmd.args(["volume", "diskfree"]).arg(&target);
        let out = run_command_bounded(
            &mut cmd,
            None,
            DISK_PROBE_TIMEOUT,
            MAX_DF_OUTPUT_BYTES,
            MAX_DF_OUTPUT_BYTES,
        )
        .map_err(|e| format!("failed to run fsutil volume diskfree: {e}"))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            return Err(format!("fsutil failed: {}", err.trim()));
        }
        parse_fsutil_free_bytes(&String::from_utf8_lossy(&out.stdout))
    }
    #[cfg(not(windows))]
    {
        let mut cmd = Command::new("df");
        cmd.args(["-Pk"]).arg(&target);
        let out = run_command_bounded(
            &mut cmd,
            None,
            DISK_PROBE_TIMEOUT,
            MAX_DF_OUTPUT_BYTES,
            MAX_DF_OUTPUT_BYTES,
        )
        .map_err(|e| format!("failed to run df -Pk: {e}"))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            return Err(format!("df -Pk failed: {}", err.trim()));
        }
        parse_df_pk_available_bytes(&String::from_utf8_lossy(&out.stdout))
    }
}

pub fn managed_prefixes(host_cfg: &HostFlowConfig) -> Vec<String> {
    let mut prefixes = BTreeSet::new();
    for (id, policy) in &host_cfg.repos {
        prefixes.insert(id.clone());
        if let Ok(Some(rcfg)) = crate::config::load_repo_config(&policy.path) {
            prefixes.insert(rcfg.worktree_prefix);
        }
    }
    prefixes.into_iter().collect()
}

fn is_managed_worktree_name(name: &str, prefixes: &[String]) -> bool {
    prefixes.iter().any(|p| {
        name.strip_prefix(p.as_str())
            .is_some_and(|rest| rest.starts_with('-'))
    })
}

/// Return `(scan_roots, managed_target_dirs, skip_subdirs)` scoped strictly to Vyuha repos.
pub fn managed_orphan_scan_roots(
    host_cfg: &HostFlowConfig,
) -> (Vec<PathBuf>, Vec<PathBuf>, Vec<PathBuf>) {
    let prefixes = managed_prefixes(host_cfg);
    let mut roots = Vec::new();
    let mut skip_subdirs = Vec::new();
    for (id, policy) in &host_cfg.repos {
        if policy.path.is_dir() {
            roots.push(policy.path.clone());
            if id == "sharbh" {
                for sub in DEFERRED_SUBMODULES {
                    let p = policy.path.join(sub);
                    if p.exists() {
                        skip_subdirs.push(p);
                    }
                }
            }
        }
    }
    if host_cfg.worktree_root.is_dir()
        && let Ok(rd) = fs::read_dir(&host_cfg.worktree_root)
    {
        for entry in rd.flatten() {
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
                continue;
            }
            if let Some(name) = path.file_name().and_then(|n| n.to_str())
                && is_managed_worktree_name(name, &prefixes)
            {
                roots.push(path);
            }
        }
    }
    let managed_target_dirs = vec![
        host_cfg.state_root.join("slots"),
        host_cfg.state_root.join("tools-target"),
        host_cfg.state_root.join("ra"),
    ];
    (roots, managed_target_dirs, skip_subdirs)
}

fn measure_slots_and_refinery(state_root: &Path) -> (u64, u64) {
    let slots_root = state_root.join("slots");
    let Ok(rd) = fs::read_dir(&slots_root) else {
        return (0, 0);
    };
    let mut slots_bytes = 0u64;
    let mut refinery_bytes = 0u64;
    for entry in rd.flatten() {
        let repo_dir = entry.path();
        let Ok(meta) = fs::symlink_metadata(&repo_dir) else {
            continue;
        };
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            continue;
        }
        let Ok(inner) = fs::read_dir(&repo_dir) else {
            continue;
        };
        for child_entry in inner.flatten() {
            let child = child_entry.path();
            let sz = dir_size_bytes(&child);
            if child.file_name().is_some_and(|n| n == "refinery") {
                refinery_bytes = refinery_bytes.saturating_add(sz);
            } else {
                slots_bytes = slots_bytes.saturating_add(sz);
            }
        }
    }
    (slots_bytes, refinery_bytes)
}

fn resolve_git_dir(repo: &Path) -> Option<PathBuf> {
    let git_entry = repo.join(".git");
    let meta = fs::symlink_metadata(&git_entry).ok()?;
    if meta.file_type().is_symlink() {
        return None;
    }
    if meta.file_type().is_dir() {
        return fs::canonicalize(&git_entry).ok();
    }
    if meta.file_type().is_file() {
        let text = crate::lock::read_regular_utf8_capped(&git_entry, 4_096).ok()?;
        let raw = text.lines().find_map(|l| {
            l.trim()
                .strip_prefix("gitdir:")
                .map(|r| r.trim().to_owned())
        })?;
        let p = Path::new(&raw);
        let joined = if p.is_absolute() {
            p.to_path_buf()
        } else {
            repo.join(p)
        };
        return fs::canonicalize(&joined).ok().or(Some(joined));
    }
    None
}

fn measure_git_objects(host_cfg: &HostFlowConfig) -> u64 {
    let mut dirs: Vec<PathBuf> = host_cfg
        .repos
        .values()
        .filter_map(|p| resolve_git_dir(&p.path))
        .collect();
    dirs.sort();
    dirs.dedup();
    let mut counted: Vec<PathBuf> = Vec::new();
    let mut total = 0u64;
    for dir in dirs {
        // Submodule gitdirs live inside superproject `.git/modules/*`; avoid double-counting.
        if counted.iter().any(|root| dir.starts_with(root)) {
            continue;
        }
        total = total.saturating_add(dir_size_bytes(&dir));
        counted.push(dir);
    }
    total
}

fn measure_worktrees(
    host_cfg: &HostFlowConfig,
    prefixes: &[String],
    include_unmanaged: bool,
) -> (u64, u64, Vec<UnmanagedEntry>) {
    let Ok(rd) = fs::read_dir(&host_cfg.worktree_root) else {
        return (0, 0, Vec::new());
    };
    let mut managed_bytes = 0u64;
    let mut unmanaged_bytes = 0u64;
    let mut unmanaged = Vec::new();
    for entry in rd.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if is_managed_worktree_name(name, prefixes) {
            managed_bytes = managed_bytes.saturating_add(dir_size_bytes(&path));
        } else if include_unmanaged {
            let sz = dir_size_bytes(&path);
            unmanaged_bytes = unmanaged_bytes.saturating_add(sz);
            unmanaged.push(UnmanagedEntry { path, bytes: sz });
        }
    }
    unmanaged.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.path.cmp(&b.path)));
    (managed_bytes, unmanaged_bytes, unmanaged)
}

fn collect_disk_report_with_options(
    host_cfg: &HostFlowConfig,
    include_unmanaged: bool,
) -> Result<DiskReport, String> {
    let free_bytes = probe_free_bytes(&host_cfg.state_root)?;
    let (slots, refinery) = measure_slots_and_refinery(&host_cfg.state_root);
    let tools_target = dir_size_bytes(&host_cfg.state_root.join("tools-target"));
    let ra = dir_size_bytes(&host_cfg.state_root.join("ra"));
    let prefixes = managed_prefixes(host_cfg);
    let (raw_worktrees, unmanaged_worktrees_bytes, unmanaged_worktrees) =
        measure_worktrees(host_cfg, &prefixes, include_unmanaged);
    let git_objects = measure_git_objects(host_cfg);
    let (roots, managed_target_dirs, skip_subdirs) = managed_orphan_scan_roots(host_cfg);
    let orphaned_targets = detect_orphaned_targets(&roots, &managed_target_dirs, &skip_subdirs);
    let orphaned_targets_bytes = orphaned_targets
        .iter()
        .fold(0u64, |acc, t| acc.saturating_add(t.bytes));
    // Exclude orphan targets embedded inside managed worktrees so `managed_total_bytes`
    // does not count them twice.
    let wt_root_canon = fs::canonicalize(&host_cfg.worktree_root)
        .unwrap_or_else(|_| host_cfg.worktree_root.clone());
    let worktree_orphan_bytes = orphaned_targets.iter().fold(0u64, |acc, t| {
        let tc = fs::canonicalize(&t.path).unwrap_or_else(|_| t.path.clone());
        if tc.starts_with(&wt_root_canon) {
            acc.saturating_add(t.bytes)
        } else {
            acc
        }
    });
    let worktrees = raw_worktrees.saturating_sub(worktree_orphan_bytes);
    let managed_total_bytes = slots
        .saturating_add(refinery)
        .saturating_add(tools_target)
        .saturating_add(ra)
        .saturating_add(worktrees)
        .saturating_add(git_objects)
        .saturating_add(orphaned_targets_bytes);
    Ok(DiskReport {
        schema_version: DISK_REPORT_SCHEMA_VERSION,
        state_root: host_cfg.state_root.clone(),
        worktree_root: host_cfg.worktree_root.clone(),
        free_bytes,
        free_floor_bytes: host_cfg.free_floor_gib.saturating_mul(GIB),
        managed_total_bytes,
        budget_bytes: host_cfg.budget_gib.saturating_mul(GIB),
        buckets: DiskBuckets {
            slots,
            refinery,
            tools_target,
            ra,
            worktrees,
            git_objects,
            orphaned_targets_bytes,
            unmanaged_worktrees_bytes,
        },
        orphaned_targets,
        unmanaged_worktrees,
    })
}

pub fn collect_disk_report(host_cfg: &HostFlowConfig) -> Result<DiskReport, String> {
    collect_disk_report_with_options(host_cfg, true)
}

/// Fast admission-gate variant that skips recursively measuring unmanaged external worktrees.
pub fn collect_disk_report_fast(host_cfg: &HostFlowConfig) -> Result<DiskReport, String> {
    collect_disk_report_with_options(host_cfg, false)
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes >= GIB {
        format!("{:.2} GiB", (bytes as f64) / (GIB as f64))
    } else if bytes >= MIB {
        format!("{:.1} MiB", (bytes as f64) / (MIB as f64))
    } else {
        format!("{bytes} B")
    }
}

pub fn format_disk_report_json(report: &DiskReport) -> String {
    let mut buckets = JsonValue::empty_object();
    buckets.set("slots", JsonValue::Int(report.buckets.slots as i64));
    buckets.set("refinery", JsonValue::Int(report.buckets.refinery as i64));
    buckets.set(
        "tools_target",
        JsonValue::Int(report.buckets.tools_target as i64),
    );
    buckets.set("ra", JsonValue::Int(report.buckets.ra as i64));
    buckets.set("worktrees", JsonValue::Int(report.buckets.worktrees as i64));
    buckets.set(
        "git_objects",
        JsonValue::Int(report.buckets.git_objects as i64),
    );
    buckets.set(
        "orphaned_targets_bytes",
        JsonValue::Int(report.buckets.orphaned_targets_bytes as i64),
    );
    buckets.set(
        "unmanaged_worktrees_bytes",
        JsonValue::Int(report.buckets.unmanaged_worktrees_bytes as i64),
    );

    let mut root = JsonValue::empty_object();
    root.set(
        "schema_version",
        JsonValue::Int(report.schema_version as i64),
    );
    root.set("free_bytes", JsonValue::Int(report.free_bytes as i64));
    root.set(
        "free_floor_bytes",
        JsonValue::Int(report.free_floor_bytes as i64),
    );
    root.set(
        "managed_total_bytes",
        JsonValue::Int(report.managed_total_bytes as i64),
    );
    root.set("budget_bytes", JsonValue::Int(report.budget_bytes as i64));
    root.set("buckets", buckets);
    root.to_pretty_string()
}

pub fn format_disk_report_human(report: &DiskReport) -> String {
    let mut out = Vec::new();
    out.push(format!(
        "srx-flow disk report (schema_version={})",
        report.schema_version
    ));
    out.push(format!(
        "  physical free:   {} (floor: {})",
        format_bytes(report.free_bytes),
        format_bytes(report.free_floor_bytes)
    ));
    out.push(format!(
        "  managed total:   {} (budget: {})",
        format_bytes(report.managed_total_bytes),
        format_bytes(report.budget_bytes)
    ));
    out.push(format!(
        "  slots:           {}",
        format_bytes(report.buckets.slots)
    ));
    out.push(format!(
        "  refinery:        {}",
        format_bytes(report.buckets.refinery)
    ));
    out.push(format!(
        "  tools-target:    {}",
        format_bytes(report.buckets.tools_target)
    ));
    out.push(format!(
        "  rust-analyzer:   {}",
        format_bytes(report.buckets.ra)
    ));
    out.push(format!(
        "  worktrees:       {}",
        format_bytes(report.buckets.worktrees)
    ));
    out.push(format!(
        "  git objects:     {}",
        format_bytes(report.buckets.git_objects)
    ));
    out.push(format!(
        "  orphan targets:  {} ({} dir(s))",
        format_bytes(report.buckets.orphaned_targets_bytes),
        report.orphaned_targets.len()
    ));
    out.push(format!(
        "  unmanaged wts:   {} ({} dir(s), read-only)",
        format_bytes(report.buckets.unmanaged_worktrees_bytes),
        report.unmanaged_worktrees.len()
    ));
    for entry in report.unmanaged_worktrees.iter().take(5) {
        out.push(format!(
            "    - {} ({})",
            entry.path.display(),
            format_bytes(entry.bytes)
        ));
    }
    #[cfg(target_os = "macos")]
    if report.free_bytes < report.free_floor_bytes {
        out.push(
            "  hint: run `tmutil listlocalsnapshots /` to inspect APFS snapshots pinning freed blocks."
                .to_owned(),
        );
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{GuardrailsConfig, HostRepoPolicy, ReaperConfig, SlotsConfig};
    use crate::json::parse_json;
    use std::collections::BTreeMap;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn parses_single_and_wrapped_df_pk_rows() -> Result<(), String> {
        let single = "Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/disk3s1s1 971350180 906319540 65030640 94% /\n";
        assert_eq!(parse_df_pk_available_bytes(single)?, 65_030_640 * 1024);

        let wrapped = "Filesystem 1024-blocks Used Available Capacity Mounted on\n/dev/mapper/vg-root\n  100000 40000 60000 40% /\n";
        assert_eq!(parse_df_pk_available_bytes(wrapped)?, 60_000 * 1024);
        assert!(parse_df_pk_available_bytes("").is_err());
        Ok(())
    }

    #[test]
    fn buckets_managed_vs_unmanaged_and_emits_schema_json() -> Result<(), String> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("srx-disk-test-{}-{nanos}", std::process::id()));
        let repo = dir.join("sharbh");
        let wt_root = dir.join("worktrees");
        let state = dir.join("state");
        let _ = fs::create_dir_all(repo.join(".git"));
        let _ = fs::write(repo.join(".git").join("pack"), vec![0u8; 128]);
        let _ = fs::create_dir_all(wt_root.join("sharbh-a"));
        let _ = fs::write(wt_root.join("sharbh-a").join("f"), vec![0u8; 256]);
        let _ = fs::create_dir_all(wt_root.join("other-repo-b"));
        let _ = fs::write(wt_root.join("other-repo-b").join("f"), vec![0u8; 512]);
        let _ = fs::create_dir_all(state.join("slots").join("sharbh").join("slot-0"));
        let _ = fs::write(
            state.join("slots").join("sharbh").join("slot-0").join("x"),
            vec![0u8; 32],
        );
        let _ = fs::create_dir_all(state.join("slots").join("sharbh").join("refinery"));
        let _ = fs::write(
            state
                .join("slots")
                .join("sharbh")
                .join("refinery")
                .join("y"),
            vec![0u8; 16],
        );

        let mut repos = BTreeMap::new();
        repos.insert(
            "sharbh".to_owned(),
            HostRepoPolicy {
                path: repo,
                git_name: "Sarvex".to_owned(),
                git_email: "sarvex.jatasra@gmail.com".to_owned(),
                signer_principal: "sarvex@sharbh".to_owned(),
                require_dco_signoff: true,
            },
        );
        let cfg = HostFlowConfig {
            schema_version: 1,
            worktree_root: wt_root,
            state_root: state,
            bin_root: dir.join("bin"),
            budget_gib: 36,
            free_floor_gib: 25,
            slots: SlotsConfig::default(),
            guardrails: GuardrailsConfig::default(),
            reaper: ReaperConfig::default(),
            repos,
        };
        let report = collect_disk_report(&cfg)?;
        assert_eq!(report.buckets.worktrees, 256);
        assert_eq!(report.buckets.unmanaged_worktrees_bytes, 512);
        assert_eq!(report.buckets.slots, 32);
        assert_eq!(report.buckets.refinery, 16);
        assert_eq!(report.buckets.git_objects, 128);
        assert_eq!(report.managed_total_bytes, 256 + 32 + 16 + 128);

        let json = format_disk_report_json(&report);
        let parsed = parse_json(&json)?;
        assert_eq!(parsed.get_u64("schema_version"), Some(1));
        assert!(parsed.get("buckets").is_some());

        // Orphan target nested inside a managed worktree must not be double-counted.
        let nested_orphan = cfg.worktree_root.join("sharbh-a").join("target");
        let _ = fs::create_dir_all(&nested_orphan);
        let tag_bytes = format!("{}\n", crate::worktree::CARGO_CACHEDIR_SIGNATURE);
        let _ = fs::write(nested_orphan.join("CACHEDIR.TAG"), &tag_bytes);
        let _ = fs::write(nested_orphan.join("bin"), vec![0u8; 64]);
        let dedup_report = collect_disk_report_fast(&cfg)?;
        let expected_orphan = (tag_bytes.len() as u64) + 64;
        assert_eq!(dedup_report.buckets.worktrees, 256);
        assert_eq!(dedup_report.buckets.orphaned_targets_bytes, expected_orphan);
        assert_eq!(dedup_report.buckets.unmanaged_worktrees_bytes, 0);
        assert_eq!(
            dedup_report.managed_total_bytes,
            256 + 32 + 16 + 128 + expected_orphan
        );

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
