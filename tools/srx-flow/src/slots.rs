use crate::config::{
    HostFlowConfig, default_host_config_in_memory, effective_repo_id, load_host_config,
};
use crate::disk::{DiskReport, collect_disk_report_fast, format_bytes, format_disk_report_human};
use crate::lock::{reject_if_symlink_or_nonfile, unix_o_nofollow, unix_o_nonblock};
use crate::worktree::{
    BUILD_VERIFY_TIMEOUT, MAX_CMD_STDERR_BYTES, MAX_CMD_STDOUT_BYTES, dir_size_bytes, git_output,
    git_run, repo_prefix_for, resolve_worktree_root, run_command_bounded,
};
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

const PRESERVED_EXTENSIONS: &[&str] = &[
    "rlib", "rmeta", "d", "so", "dylib", "dll", "a", "o", "pdb", "lib", "exp", "def", "wasm",
];
const BENCH_TIMEOUT: Duration = BUILD_VERIFY_TIMEOUT;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotAcquireOptions {
    pub wait_secs: u64,
    pub no_wait: bool,
}

impl SlotAcquireOptions {
    pub fn from_config(host_cfg: &HostFlowConfig) -> Self {
        Self {
            wait_secs: host_cfg.slots.default_wait_secs,
            no_wait: false,
        }
    }
}

pub struct SlotLease {
    _global_file: File,
    _repo_file: File,
    pub global_idx: usize,
    pub repo_slot_idx: usize,
    pub repo_id: String,
    pub target_dir: PathBuf,
    pub jobs: usize,
    prune_on_drop: bool,
}

impl Drop for SlotLease {
    fn drop(&mut self) {
        if self.prune_on_drop {
            let _ = prune_slot_executables(&self.target_dir);
        }
    }
}

/// Compute `min(jobs_per_slot, max(1, physical_cores / max_active_global))`.
pub fn effective_jobs_per_slot(host_cfg: &HostFlowConfig) -> usize {
    let cores = thread::available_parallelism()
        .map(std::num::NonZeroUsize::get)
        .unwrap_or(4);
    effective_jobs_per_slot_with_cores(
        cores,
        host_cfg.slots.max_active_global,
        host_cfg.slots.jobs_per_slot,
    )
}

fn effective_jobs_per_slot_with_cores(
    cores: usize,
    max_active_global: usize,
    configured_jobs: usize,
) -> usize {
    let share = (cores / max_active_global.max(1)).max(1);
    configured_jobs.max(1).min(share)
}

fn ensure_real_dir(dir: &Path) -> Result<(), String> {
    if let Ok(meta) = fs::symlink_metadata(dir)
        && (meta.file_type().is_symlink() || !meta.file_type().is_dir())
    {
        return Err(format!(
            "slot directory {} must be a regular non-symlink directory",
            dir.display()
        ));
    }
    fs::create_dir_all(dir).map_err(|e| format!("failed to create {}: {e}", dir.display()))
}

fn open_lock_file_nofollow(path: &Path) -> Result<File, String> {
    reject_if_symlink_or_nonfile(path)?;
    let mut opts = OpenOptions::new();
    opts.create(true).read(true).write(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600)
            .custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let file = opts
        .open(path)
        .map_err(|e| format!("failed to open lock {}: {e}", path.display()))?;
    let meta = file
        .metadata()
        .map_err(|e| format!("failed to stat lock {}: {e}", path.display()))?;
    if !meta.file_type().is_file() {
        return Err(format!("lock {} must be a regular file", path.display()));
    }
    Ok(file)
}

fn try_lock_index(dir: &Path, prefix: &str, count: usize) -> Result<Option<(usize, File)>, String> {
    for idx in 0..count {
        let lock_path = dir.join(format!("{prefix}-{idx}.lock"));
        let file = open_lock_file_nofollow(&lock_path)?;
        match file.try_lock() {
            Ok(()) => return Ok(Some((idx, file))),
            Err(std::fs::TryLockError::WouldBlock) => continue,
            Err(e) => {
                return Err(format!("failed to try_lock {}: {e}", lock_path.display()));
            }
        }
    }
    Ok(None)
}

fn jitter_sleep_ms(attempt: u64) -> u64 {
    let pid = u64::from(std::process::id());
    let mix = pid.wrapping_mul(31).wrapping_add(attempt.wrapping_mul(17));
    50 + (mix % 101)
}

/// Acquire one global concurrency slot and one repo-scoped external `CARGO_TARGET_DIR` slot.
///
/// Drops the global lock immediately if all repo slots are busy to prevent cross-repo starvation.
pub fn acquire_slot(
    host_cfg: &HostFlowConfig,
    repo_id: &str,
    opts: SlotAcquireOptions,
) -> Result<SlotLease, String> {
    acquire_slot_inner(host_cfg, repo_id, opts, true)
}

fn acquire_slot_inner(
    host_cfg: &HostFlowConfig,
    repo_id: &str,
    opts: SlotAcquireOptions,
    prune_on_drop: bool,
) -> Result<SlotLease, String> {
    let slots_root = host_cfg.state_root.join("slots");
    let repo_slots_dir = slots_root.join(repo_id);
    ensure_real_dir(&slots_root)?;
    ensure_real_dir(&repo_slots_dir)?;

    let deadline = Instant::now() + Duration::from_secs(opts.wait_secs);
    let mut attempt = 0u64;
    let mut last_notice: Option<Instant> = None;

    loop {
        if let Some((global_idx, global_file)) =
            try_lock_index(&slots_root, "global", host_cfg.slots.max_active_global)?
        {
            if let Some((repo_slot_idx, repo_file)) =
                try_lock_index(&repo_slots_dir, "slot", host_cfg.slots.max_slots_per_repo)?
            {
                let target_dir = repo_slots_dir
                    .join(format!("slot-{repo_slot_idx}"))
                    .join("target");
                ensure_real_dir(&target_dir)?;
                return Ok(SlotLease {
                    _global_file: global_file,
                    _repo_file: repo_file,
                    global_idx,
                    repo_slot_idx,
                    repo_id: repo_id.to_owned(),
                    target_dir,
                    jobs: effective_jobs_per_slot(host_cfg),
                    prune_on_drop,
                });
            }
            // Drop global lock before backing off so other repos can proceed.
            drop(global_file);
        }

        if opts.no_wait {
            return Err(format!(
                "all build slots busy for repo '{repo_id}' (--no-wait set). Retry later."
            ));
        }
        let now = Instant::now();
        if now >= deadline {
            return Err(format!(
                "timed out after {}s waiting for a build slot for repo '{repo_id}'.",
                opts.wait_secs
            ));
        }
        if last_notice.is_none_or(|prev| now.duration_since(prev) >= Duration::from_secs(5)) {
            let remaining = deadline.saturating_duration_since(now).as_secs();
            eprintln!(
                "WAIT: build slots busy for repo '{repo_id}'; waiting ({remaining}s remaining)..."
            );
            last_notice = Some(now);
        }
        let sleep_dur = Duration::from_millis(jitter_sleep_ms(attempt));
        let capped = sleep_dur.min(deadline.saturating_duration_since(now));
        thread::sleep(capped);
        attempt = attempt.saturating_add(1);
    }
}

fn has_cargo_hash_suffix(stem: &str) -> bool {
    let Some((_, tail)) = stem.rsplit_once('-') else {
        return false;
    };
    tail.len() == 16 && tail.bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_prunable_executable(path: &Path, meta: &fs::Metadata) -> bool {
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return false;
    }
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    if name.starts_with("lib") || name.starts_with("build_script_") {
        return false;
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase());
    if let Some(ref e) = ext {
        if PRESERVED_EXTENSIONS.contains(&e.as_str()) {
            return false;
        }
        #[cfg(windows)]
        {
            if e != "exe" {
                return false;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                return false;
            };
            return has_cargo_hash_suffix(stem);
        }
        #[cfg(not(windows))]
        {
            return false;
        }
    }
    #[cfg(not(windows))]
    {
        if !has_cargo_hash_suffix(name) {
            return false;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            (meta.permissions().mode() & 0o111) != 0
        }
        #[cfg(not(unix))]
        {
            true
        }
    }
    #[cfg(windows)]
    {
        false
    }
}

fn prune_deps_dir(deps_dir: &Path) -> u64 {
    let Ok(dmeta) = fs::symlink_metadata(deps_dir) else {
        return 0;
    };
    if dmeta.file_type().is_symlink() || !dmeta.file_type().is_dir() {
        return 0;
    }
    let Ok(rd) = fs::read_dir(deps_dir) else {
        return 0;
    };
    let mut reclaimed = 0u64;
    for entry in rd.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.file_type().is_file() && is_prunable_executable(&path, &meta) {
            let sz = meta.len();
            if fs::remove_file(&path).is_ok() {
                reclaimed = reclaimed.saturating_add(sz);
            }
            #[cfg(target_os = "macos")]
            {
                let dsym = path.with_file_name(format!(
                    "{}.dSYM",
                    path.file_name().and_then(|n| n.to_str()).unwrap_or("")
                ));
                if let Ok(dm) = fs::symlink_metadata(&dsym)
                    && !dm.file_type().is_symlink()
                    && dm.file_type().is_dir()
                {
                    let dsz = dir_size_bytes(&dsym);
                    if fs::remove_dir_all(&dsym).is_ok() {
                        reclaimed = reclaimed.saturating_add(dsz);
                    }
                }
            }
        } else if cfg!(target_os = "macos")
            && meta.file_type().is_dir()
            && let Some(name) = path.file_name().and_then(|n| n.to_str())
            && let Some(bin_stem) = name.strip_suffix(".dSYM")
            && !bin_stem.starts_with("lib")
            && !bin_stem.starts_with("build_script_")
            && has_cargo_hash_suffix(bin_stem)
        {
            let dsz = dir_size_bytes(&path);
            if fs::remove_dir_all(&path).is_ok() {
                reclaimed = reclaimed.saturating_add(dsz);
            }
        }
    }
    reclaimed
}

/// Remove linked test/example executables and incremental caches from `debug` and `dev-full`
/// while preserving `.rlib`, `.rmeta`, and build-script artifacts.
pub fn prune_slot_executables(target_dir: &Path) -> u64 {
    let mut reclaimed = 0u64;
    for profile in ["debug", "dev-full"] {
        let profile_dir = target_dir.join(profile);
        reclaimed = reclaimed.saturating_add(prune_deps_dir(&profile_dir.join("deps")));
        let incremental = profile_dir.join("incremental");
        if let Ok(meta) = fs::symlink_metadata(&incremental)
            && !meta.file_type().is_symlink()
            && meta.file_type().is_dir()
        {
            let sz = dir_size_bytes(&incremental);
            if fs::remove_dir_all(&incremental).is_ok() {
                reclaimed = reclaimed.saturating_add(sz);
            }
        }
    }
    reclaimed
}

fn dir_mtime(path: &Path) -> SystemTime {
    fs::symlink_metadata(path)
        .and_then(|m| m.modified())
        .unwrap_or(SystemTime::UNIX_EPOCH)
}

pub(crate) fn prune_unlocked_slot_executables(host_cfg: &HostFlowConfig) -> u64 {
    let mut reclaimed = 0u64;
    let slots_root = host_cfg.state_root.join("slots");
    if let Ok(repos) = fs::read_dir(&slots_root) {
        for repo_entry in repos.flatten() {
            let repo_dir = repo_entry.path();
            if !fs::symlink_metadata(&repo_dir)
                .is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_dir())
            {
                continue;
            }
            let Ok(items) = fs::read_dir(&repo_dir) else {
                continue;
            };
            for item in items.flatten() {
                let p = item.path();
                if !fs::symlink_metadata(&p)
                    .is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_dir())
                {
                    continue;
                }
                let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if let Some(idx_str) = name.strip_prefix("slot-")
                    && idx_str.parse::<usize>().is_ok()
                {
                    let lock_path = repo_dir.join(format!("slot-{idx_str}.lock"));
                    if let Ok(lock_file) = open_lock_file_nofollow(&lock_path)
                        && lock_file.try_lock().is_ok()
                    {
                        reclaimed =
                            reclaimed.saturating_add(prune_slot_executables(&p.join("target")));
                    }
                }
            }
        }
    }

    let tools_root = host_cfg.state_root.join("tools-target");
    if let Ok(entries) = fs::read_dir(&tools_root) {
        for entry in entries.flatten() {
            let dir = entry.path();
            if !fs::symlink_metadata(&dir)
                .is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_dir())
            {
                continue;
            }
            if !crate::worktree::is_cargo_target_locked(&dir) {
                reclaimed = reclaimed.saturating_add(prune_slot_executables(&dir));
            }
        }
    }
    reclaimed
}

pub(crate) fn evict_idle_secondary_slots_and_ra(host_cfg: &HostFlowConfig) -> u64 {
    let mut candidates: Vec<(SystemTime, PathBuf, Option<File>)> = Vec::new();
    let slots_root = host_cfg.state_root.join("slots");
    if let Ok(repos) = fs::read_dir(&slots_root) {
        for repo_entry in repos.flatten() {
            let repo_dir = repo_entry.path();
            if fs::symlink_metadata(&repo_dir)
                .is_ok_and(|m| m.file_type().is_symlink() || !m.file_type().is_dir())
            {
                continue;
            }
            if let Ok(items) = fs::read_dir(&repo_dir) {
                for item in items.flatten() {
                    let p = item.path();
                    let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
                        continue;
                    };
                    if let Some(idx_str) = name.strip_prefix("slot-")
                        && let Ok(idx) = idx_str.parse::<usize>()
                        && idx >= 1
                        && p.is_dir()
                    {
                        let lock_path = repo_dir.join(format!("slot-{idx}.lock"));
                        if let Ok(lock_file) = open_lock_file_nofollow(&lock_path)
                            && lock_file.try_lock().is_ok()
                        {
                            candidates.push((dir_mtime(&p), p.join("target"), Some(lock_file)));
                        }
                    }
                }
            }
        }
    }
    let ra_root = host_cfg.state_root.join("ra");
    if let Ok(entries) = fs::read_dir(&ra_root) {
        for entry in entries.flatten() {
            let p = entry.path();
            if fs::symlink_metadata(&p)
                .is_ok_and(|m| !m.file_type().is_symlink() && m.file_type().is_dir())
            {
                candidates.push((dir_mtime(&p), p, None));
            }
        }
    }
    candidates.sort_by_key(|(t, _, _)| *t);
    let mut reclaimed = 0u64;
    for (_, path, _lock_guard) in candidates {
        if path.is_dir() {
            let sz = dir_size_bytes(&path);
            if fs::remove_dir_all(&path).is_ok() {
                reclaimed = reclaimed.saturating_add(sz);
            }
        }
    }
    reclaimed
}

/// Enforce the two-cap disk gate (`<= budget_gib` managed total, `>= free_floor_gib` host free).
///
/// Runs lossless cleanup first and fails closed with a full human-readable report if still over.
pub fn enforce_disk_gate(host_cfg: &HostFlowConfig) -> Result<DiskReport, String> {
    let report = collect_disk_report_fast(host_cfg)?;
    if report.managed_total_bytes <= report.budget_bytes
        && report.free_bytes >= report.free_floor_bytes
    {
        return Ok(report);
    }

    let _ = prune_unlocked_slot_executables(host_cfg);
    let after_prune = collect_disk_report_fast(host_cfg)?;
    if after_prune.managed_total_bytes <= after_prune.budget_bytes
        && after_prune.free_bytes >= after_prune.free_floor_bytes
    {
        return Ok(after_prune);
    }

    let _ = evict_idle_secondary_slots_and_ra(host_cfg);
    let final_report = collect_disk_report_fast(host_cfg)?;
    if final_report.free_bytes < final_report.free_floor_bytes
        || final_report.managed_total_bytes > final_report.budget_bytes
    {
        let mut msg = format!(
            "disk gate failed closed (managed {} / budget {}, free {} / floor {}).\n{}",
            format_bytes(final_report.managed_total_bytes),
            format_bytes(final_report.budget_bytes),
            format_bytes(final_report.free_bytes),
            format_bytes(final_report.free_floor_bytes),
            format_disk_report_human(&final_report)
        );
        let unmanaged = crate::reaper::count_unmanaged_worktrees(host_cfg);
        if unmanaged > 0 {
            msg.push_str(&format!(
                "\nWARN: {unmanaged} unmanaged external worktree dir(s) under {} (read-only; run `srx-flow disk report` for sizes).",
                host_cfg.worktree_root.display()
            ));
        }
        #[cfg(target_os = "macos")]
        msg.push_str(
            "\nHINT: check APFS local snapshots with `tmutil listlocalsnapshots /` if free space did not rise.",
        );
        return Err(msg);
    }
    Ok(final_report)
}

/// Insert `--profile dev-full` right after the Cargo subcommand when `full_debug` is requested.
pub fn build_cargo_args(raw_args: &[String], full_debug: bool) -> Vec<String> {
    if !full_debug || raw_args.is_empty() || raw_args[0].starts_with('-') {
        return raw_args.to_vec();
    }
    let before_sep = raw_args
        .iter()
        .take_while(|a| a.as_str() != "--")
        .collect::<Vec<_>>();
    let already_has_profile = before_sep
        .iter()
        .any(|a| *a == "--release" || *a == "--profile" || a.starts_with("--profile="));
    if already_has_profile {
        return raw_args.to_vec();
    }
    let mut out = Vec::with_capacity(raw_args.len() + 2);
    out.push(raw_args[0].clone());
    out.push("--profile".to_owned());
    out.push("dev-full".to_owned());
    out.extend_from_slice(&raw_args[1..]);
    out
}

/// Execute `cargo` inside the caller's editing worktree `cwd` against a leased external target slot.
pub fn run_slot_cargo(
    host_cfg: &HostFlowConfig,
    repo: &Path,
    cargo_args: &[String],
    full_debug: bool,
    opts: SlotAcquireOptions,
) -> Result<i32, String> {
    if cargo_args.is_empty() {
        return Err(
            "missing cargo arguments. Usage: srx-flow cargo [--full-debug] [--wait <sec> | --no-wait] [--] <cargo args...>"
                .to_owned(),
        );
    }
    let _gate = enforce_disk_gate(host_cfg)?;
    let repo_id = effective_repo_id(repo);
    let lease = acquire_slot(host_cfg, &repo_id, opts)?;
    let final_args = build_cargo_args(cargo_args, full_debug);
    let cwd =
        std::env::current_dir().map_err(|e| format!("failed to read current directory: {e}"))?;

    let mut cmd = Command::new("cargo");
    cmd.args(&final_args)
        .current_dir(&cwd)
        .env("CARGO_TARGET_DIR", &lease.target_dir)
        .env("CARGO_INCREMENTAL", "0")
        .env("CARGO_BUILD_JOBS", lease.jobs.to_string())
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    let status = cmd
        .status()
        .map_err(|e| format!("failed to run cargo: {e}"))?;
    Ok(status.code().unwrap_or(1))
}

struct BenchWorktreesGuard {
    repo: PathBuf,
    paths: Vec<PathBuf>,
}

impl Drop for BenchWorktreesGuard {
    fn drop(&mut self) {
        for p in &self.paths {
            if p.exists() {
                let ps = p.to_string_lossy().into_owned();
                let _ = git_run(&self.repo, &["worktree", "remove", "--force", &ps]);
                if p.exists() {
                    let _ = fs::remove_dir_all(p);
                }
            }
        }
        let _ = git_run(&self.repo, &["worktree", "prune"]);
    }
}

fn default_bench_crate(repo_id: &str) -> &'static str {
    match repo_id {
        "shulni" => "sn-base",
        "prangri" => "pn-core",
        "mandrh" => "mn-abi",
        _ => "srx-proto",
    }
}

fn count_compiling_lines(stderr: &str) -> usize {
    stderr
        .lines()
        .filter(|l| l.trim_start().starts_with("Compiling "))
        .count()
}

/// Measure warm external target slot reuse across two distinct temporary detached worktrees.
pub fn run_slots_benchmark(repo: &Path) -> Result<String, String> {
    let host_cfg = load_host_config()?.unwrap_or_else(default_host_config_in_memory);
    let _gate = enforce_disk_gate(&host_cfg)?;
    let repo_id = effective_repo_id(repo);
    let prefix = repo_prefix_for(repo);
    let krate = default_bench_crate(&repo_id);
    let wt_root = resolve_worktree_root(repo)?;
    fs::create_dir_all(&wt_root)
        .map_err(|e| format!("failed to create {}: {e}", wt_root.display()))?;
    let head = git_output(repo, &["rev-parse", "HEAD"])?.trim().to_owned();
    let worktree_ext = git_output(
        repo,
        &["config", "--get", "--bool", "extensions.worktreeConfig"],
    )
    .ok()
    .is_some_and(|v| v.trim() == "true");

    let bench_a = wt_root.join(format!("{prefix}-slot-bench-a"));
    let bench_b = wt_root.join(format!("{prefix}-slot-bench-b"));
    let mut guard = BenchWorktreesGuard {
        repo: repo.to_path_buf(),
        paths: Vec::new(),
    };
    for p in [&bench_a, &bench_b] {
        if p.exists() {
            let ps = p.to_string_lossy().into_owned();
            let _ = git_run(repo, &["worktree", "remove", "--force", &ps]);
            if p.exists() {
                let _ = fs::remove_dir_all(p);
            }
        }
        let ps = p.to_string_lossy().into_owned();
        git_run(repo, &["worktree", "add", "--detach", &ps, &head])?;
        if worktree_ext {
            git_run(p, &["config", "--worktree", "core.worktree", &ps])?;
        }
        guard.paths.push(p.clone());
    }

    let lease = acquire_slot_inner(
        &host_cfg,
        &repo_id,
        SlotAcquireOptions::from_config(&host_cfg),
        false,
    )?;

    let run_check = |wt: &Path| -> Result<(u128, usize, String), String> {
        let mut cmd = Command::new("cargo");
        cmd.args(["check", "-p", krate])
            .current_dir(wt)
            .env("CARGO_TARGET_DIR", &lease.target_dir)
            .env("CARGO_INCREMENTAL", "0")
            .env("CARGO_BUILD_JOBS", lease.jobs.to_string());
        let start = Instant::now();
        let out = run_command_bounded(
            &mut cmd,
            None,
            BENCH_TIMEOUT,
            MAX_CMD_STDOUT_BYTES,
            MAX_CMD_STDERR_BYTES,
        )
        .map_err(|e| format!("benchmark cargo check failed in {}: {e}", wt.display()))?;
        let elapsed_ms = start.elapsed().as_millis();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        if !out.status.success() {
            return Err(format!(
                "benchmark cargo check failed in {}: {}",
                wt.display(),
                stderr.trim()
            ));
        }
        Ok((elapsed_ms, count_compiling_lines(&stderr), stderr))
    };

    let (ms_a, compiled_a, _) = run_check(&bench_a)?;
    let (ms_b, compiled_b, stderr_b) = run_check(&bench_b)?;

    let local_target_a = bench_a.join("target").exists();
    let local_target_b = bench_b.join("target").exists();
    let third_party_recompiled = stderr_b
        .lines()
        .filter(|l| l.trim_start().starts_with("Compiling "))
        .filter(|l| !l.contains(&bench_b.to_string_lossy().into_owned()))
        .collect::<Vec<_>>();
    let mut summary = format!(
        "slots benchmark repo={repo_id} crate={krate} slot=slot-{}\n  target_dir={}\n  bench_a: {ms_a} ms (compiling={compiled_a}, local_target={local_target_a})\n  bench_b: {ms_b} ms (compiling={compiled_b}, third_party_recompiled={}, local_target={local_target_b})",
        lease.repo_slot_idx,
        lease.target_dir.display(),
        third_party_recompiled.len()
    );
    if !third_party_recompiled.is_empty() {
        summary.push_str("\n  recompiled:");
        for line in &third_party_recompiled {
            summary.push_str(&format!("\n    {line}"));
        }
    }
    if local_target_a || local_target_b {
        return Err(format!(
            "{summary}\nERROR: local target/ directory was created."
        ));
    }
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{GuardrailsConfig, HostRepoPolicy, ReaperConfig, SlotsConfig};
    use std::collections::BTreeMap;
    use std::time::UNIX_EPOCH;

    fn unique_tmp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("srx-slots-{label}-{}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::create_dir_all(&dir);
        dir
    }

    fn test_host_cfg(state_root: PathBuf) -> HostFlowConfig {
        let mut repos = BTreeMap::new();
        repos.insert(
            "sharbh".to_owned(),
            HostRepoPolicy {
                path: state_root.join("repo"),
                git_name: "Sarvex".to_owned(),
                git_email: "sarvex.jatasra@gmail.com".to_owned(),
                signer_principal: "sarvex@sharbh".to_owned(),
                require_dco_signoff: true,
            },
        );
        HostFlowConfig {
            schema_version: 1,
            worktree_root: state_root.join("wt"),
            state_root,
            bin_root: PathBuf::from("/usr/local/bin"),
            budget_gib: 36,
            free_floor_gib: 25,
            slots: SlotsConfig {
                max_active_global: 1,
                max_slots_per_repo: 2,
                jobs_per_slot: 4,
                default_wait_secs: 1,
            },
            guardrails: GuardrailsConfig::default(),
            reaper: ReaperConfig::default(),
            repos,
        }
    }

    #[test]
    fn effective_jobs_per_slot_clamps_to_core_share() {
        assert_eq!(effective_jobs_per_slot_with_cores(12, 2, 4), 4);
        assert_eq!(effective_jobs_per_slot_with_cores(6, 2, 4), 3);
        assert_eq!(effective_jobs_per_slot_with_cores(2, 4, 4), 1);
    }

    #[test]
    fn build_cargo_args_inserts_dev_full_when_requested() {
        let s = |v: &[&str]| v.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            build_cargo_args(&s(&["check", "-p", "srx-proto"]), true),
            s(&["check", "--profile", "dev-full", "-p", "srx-proto"])
        );
        assert_eq!(
            build_cargo_args(&s(&["test", "--release", "-p", "srx-proto"]), true),
            s(&["test", "--release", "-p", "srx-proto"])
        );
        assert_eq!(
            build_cargo_args(&s(&["build", "--profile=dist"]), true),
            s(&["build", "--profile=dist"])
        );
        assert_eq!(
            build_cargo_args(&s(&["check", "-p", "srx-proto"]), false),
            s(&["check", "-p", "srx-proto"])
        );
    }

    #[test]
    fn acquire_slot_enforces_global_cap_no_wait_and_timeout() -> Result<(), String> {
        let dir = unique_tmp_dir("cap");
        let cfg = test_host_cfg(dir.clone());
        let lease = acquire_slot(
            &cfg,
            "sharbh",
            SlotAcquireOptions {
                wait_secs: 1,
                no_wait: true,
            },
        )?;
        assert_eq!(lease.global_idx, 0);
        assert_eq!(lease.repo_slot_idx, 0);

        let err_nowait = acquire_slot(
            &cfg,
            "sharbh",
            SlotAcquireOptions {
                wait_secs: 5,
                no_wait: true,
            },
        );
        assert!(err_nowait.is_err());

        let started = Instant::now();
        let err_timeout = acquire_slot(
            &cfg,
            "sharbh",
            SlotAcquireOptions {
                wait_secs: 1,
                no_wait: false,
            },
        );
        assert!(err_timeout.is_err());
        assert!(started.elapsed() >= Duration::from_millis(900));

        drop(lease);
        let lease2 = acquire_slot(
            &cfg,
            "sharbh",
            SlotAcquireOptions {
                wait_secs: 1,
                no_wait: true,
            },
        )?;
        assert_eq!(lease2.repo_slot_idx, 0);
        drop(lease2);
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn prune_slot_executables_keeps_rlib_rmeta_and_build_scripts() -> Result<(), String> {
        let dir = unique_tmp_dir("prune");
        let deps = dir.join("debug").join("deps");
        fs::create_dir_all(&deps).map_err(|e| e.to_string())?;

        let test_bin = deps.join("my_crate-0123456789abcdef");
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            let mut f = OpenOptions::new()
                .create_new(true)
                .write(true)
                .mode(0o755)
                .open(&test_bin)
                .map_err(|e| e.to_string())?;
            std::io::Write::write_all(&mut f, &[0u8; 128]).map_err(|e| e.to_string())?;
        }
        #[cfg(windows)]
        let test_bin = {
            let p = deps.join("my_crate-0123456789abcdef.exe");
            fs::write(&p, vec![0u8; 128]).map_err(|e| e.to_string())?;
            p
        };

        let keep_rlib = deps.join("libfoo-0123456789abcdef.rlib");
        let keep_rmeta = deps.join("libfoo-0123456789abcdef.rmeta");
        let keep_dylib = deps.join("libproc-0123456789abcdef.dylib");
        let keep_bs = deps.join("build_script_build-0123456789abcdef");
        for p in [&keep_rlib, &keep_rmeta, &keep_dylib, &keep_bs] {
            fs::write(p, vec![0u8; 32]).map_err(|e| e.to_string())?;
        }

        let reclaimed = prune_slot_executables(&dir);
        assert!(reclaimed >= 128);
        assert!(!test_bin.exists());
        assert!(keep_rlib.exists());
        assert!(keep_rmeta.exists());
        assert!(keep_dylib.exists());
        assert!(keep_bs.exists());

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn prune_unlocked_skips_lockfiles_and_prunes_unlocked_tools_target() -> Result<(), String> {
        let dir = unique_tmp_dir("prune-tools");
        let cfg = test_host_cfg(dir.clone());
        let repo_slots = dir.join("slots/sharbh");
        fs::create_dir_all(&repo_slots).map_err(|e| e.to_string())?;
        fs::write(repo_slots.join("slot-0.lock"), b"").map_err(|e| e.to_string())?;

        // Unlocked tools-target with incremental cache and test executable.
        let unlocked_tool = dir.join("tools-target/prangri");
        let unlocked_inc = unlocked_tool.join("debug/incremental/crate-abc");
        let unlocked_deps = unlocked_tool.join("debug/deps");
        fs::create_dir_all(&unlocked_inc).map_err(|e| e.to_string())?;
        fs::create_dir_all(&unlocked_deps).map_err(|e| e.to_string())?;
        fs::write(unlocked_inc.join("dep-graph.bin"), vec![0u8; 256]).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            let mut f = OpenOptions::new()
                .create_new(true)
                .write(true)
                .mode(0o755)
                .open(unlocked_deps.join("pn_core-0123456789abcdef"))
                .map_err(|e| e.to_string())?;
            std::io::Write::write_all(&mut f, &[0u8; 128]).map_err(|e| e.to_string())?;
        }
        #[cfg(windows)]
        fs::write(
            unlocked_deps.join("pn_core-0123456789abcdef.exe"),
            vec![0u8; 128],
        )
        .map_err(|e| e.to_string())?;

        // Locked tools-target must not be touched while .cargo-lock is held.
        let locked_tool = dir.join("tools-target/shulni");
        let locked_inc = locked_tool.join("debug/incremental/crate-xyz");
        fs::create_dir_all(&locked_inc).map_err(|e| e.to_string())?;
        fs::write(locked_inc.join("dep-graph.bin"), vec![0u8; 256]).map_err(|e| e.to_string())?;
        let lock_file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(locked_tool.join(".cargo-lock"))
            .map_err(|e| e.to_string())?;
        lock_file.try_lock().map_err(|e| e.to_string())?;

        let reclaimed = prune_unlocked_slot_executables(&cfg);
        assert!(reclaimed >= 384);
        assert!(!repo_slots.join("slot-0.lock.lock").exists());
        assert!(!unlocked_tool.join("debug/incremental").exists());
        assert!(locked_inc.join("dep-graph.bin").exists());

        drop(lock_file);
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
