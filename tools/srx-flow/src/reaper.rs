use crate::config::HostFlowConfig;
use crate::disk::{DiskReport, collect_disk_report_fast, format_bytes};
use crate::guard::{escape_json_str, redact_secrets};
use crate::lock::{QueueLock, now_epoch_secs, reject_if_symlink_or_nonfile};
use crate::worktree::{
    GhostOptions, common_git_dir, dir_size_bytes, git_output, git_run, list_worktrees,
    primary_worktree_path, sweep_worktrees, write_ghost_snapshot_hardened,
};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReaperMode {
    Audit,
    Tier1,
    Tier2,
    Enforce,
}

impl ReaperMode {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "audit" => Some(Self::Audit),
            "tier1" => Some(Self::Tier1),
            "tier2" => Some(Self::Tier2),
            "enforce" => Some(Self::Enforce),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Audit => "audit",
            Self::Tier1 => "tier1",
            Self::Tier2 => "tier2",
            Self::Enforce => "enforce",
        }
    }
}

pub fn resolve_reaper_mode(
    host_cfg: &HostFlowConfig,
    cli_override: Option<&str>,
) -> Result<ReaperMode, String> {
    if let Some(raw) = cli_override {
        return ReaperMode::parse(raw).ok_or_else(|| {
            format!("invalid reaper mode '{raw}'; expected audit, tier1, tier2, or enforce")
        });
    }
    if let Ok(raw) = env::var("SRX_REAPER_MODE")
        && !raw.trim().is_empty()
    {
        return ReaperMode::parse(&raw).ok_or_else(|| {
            format!("invalid SRX_REAPER_MODE '{raw}'; expected audit, tier1, tier2, or enforce")
        });
    }
    ReaperMode::parse(&host_cfg.reaper.mode).ok_or_else(|| {
        format!(
            "invalid host config reaper.mode '{}'; expected audit, tier1, tier2, or enforce",
            host_cfg.reaper.mode
        )
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReapSummary {
    pub mode: ReaperMode,
    pub before: DiskReport,
    pub after: DiskReport,
    pub slot_exec_reclaimed_bytes: u64,
    pub secondary_evicted_bytes: u64,
    pub swept_worktrees: Vec<String>,
    pub parked_ghosts: Vec<String>,
    pub skipped_worktrees: Vec<(String, String)>,
    pub deleted_ghost_refs: Vec<String>,
    pub gc_ran_repos: Vec<String>,
    pub floor_breached: bool,
}

pub fn emit_ade_span_event(state_root: &Path, span_name: &str, status: &str, detail: &str) {
    if fs::create_dir_all(state_root).is_err() {
        return;
    }
    let events_path = state_root.join("events.jsonl");
    if reject_if_symlink_or_nonfile(&events_path).is_err() {
        return;
    }
    let ts = now_epoch_secs();
    let pid = std::process::id();
    let trace_id = format!("srx-flow-{pid}-{ts}");
    let span_id = format!("{span_name}-{ts}");
    let safe_detail = escape_json_str(&redact_secrets(detail));
    let safe_name = escape_json_str(span_name);
    let safe_status = escape_json_str(status);
    let line = format!(
        "{{\"trace_id\":\"{trace_id}\",\"span_id\":\"{span_id}\",\"span_name\":\"{safe_name}\",\"status\":\"{safe_status}\",\"epoch_secs\":{ts},\"detail\":\"{safe_detail}\"}}\n"
    );
    let mut opts = OpenOptions::new();
    opts.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600)
            .custom_flags(crate::lock::unix_o_nofollow());
    }
    if let Ok(mut file) = opts.open(&events_path) {
        let _ = file.write_all(line.as_bytes());
    }
}

/// Fast shallow count of unmanaged entries under `worktree_root` without recursive walking.
pub fn count_unmanaged_worktrees(host_cfg: &HostFlowConfig) -> usize {
    let Ok(rd) = fs::read_dir(&host_cfg.worktree_root) else {
        return 0;
    };
    let managed_prefixes: Vec<String> = host_cfg.repos.keys().map(|k| format!("{k}-")).collect();
    let mut count = 0usize;
    for entry in rd.flatten() {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if name_str.starts_with('.') {
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(entry.path()) else {
            continue;
        };
        if !meta.file_type().is_dir() {
            continue;
        }
        if !managed_prefixes
            .iter()
            .any(|p| name_str.starts_with(p.as_str()))
        {
            count += 1;
        }
    }
    count
}

fn prune_expired_ghost_refs(repo: &Path, ttl_days: u64) -> Vec<String> {
    if ttl_days == 0 {
        return Vec::new();
    }
    let cutoff = now_epoch_secs().saturating_sub(ttl_days.saturating_mul(86_400));
    let Ok(listing) = git_output(
        repo,
        &[
            "for-each-ref",
            "--format=%(refname) %(committerdate:unix)",
            "refs/sharbh/ghost/",
        ],
    ) else {
        return Vec::new();
    };
    let mut deleted = Vec::new();
    for line in listing.lines() {
        let mut parts = line.split_whitespace();
        let Some(ref_name) = parts.next() else {
            continue;
        };
        let Some(epoch_raw) = parts.next() else {
            continue;
        };
        let Ok(epoch) = epoch_raw.parse::<u64>() else {
            continue;
        };
        if epoch < cutoff && git_run(repo, &["update-ref", "-d", ref_name]).is_ok() {
            deleted.push(ref_name.to_owned());
        }
    }
    deleted
}

pub fn run_reap(host_cfg: &HostFlowConfig, mode: ReaperMode) -> Result<ReapSummary, String> {
    let before = collect_disk_report_fast(host_cfg)?;
    let mut summary = ReapSummary {
        mode,
        before: before.clone(),
        after: before.clone(),
        slot_exec_reclaimed_bytes: 0,
        secondary_evicted_bytes: 0,
        swept_worktrees: Vec::new(),
        parked_ghosts: Vec::new(),
        skipped_worktrees: Vec::new(),
        deleted_ghost_refs: Vec::new(),
        gc_ran_repos: Vec::new(),
        floor_breached: before.free_bytes < before.free_floor_bytes,
    };

    if mode == ReaperMode::Audit {
        let detail = format!(
            "mode=audit managed={} free={} floor_breached={}",
            summary.before.managed_total_bytes, summary.before.free_bytes, summary.floor_breached
        );
        emit_ade_span_event(&host_cfg.state_root, "reap", "audit", &detail);
        return Ok(summary);
    }

    // Tier 1 lossless cleanup.
    summary.slot_exec_reclaimed_bytes = crate::slots::prune_unlocked_slot_executables(host_cfg);
    summary.secondary_evicted_bytes = crate::slots::evict_idle_secondary_slots_and_ra(host_cfg);

    let under_pressure = before.managed_total_bytes > before.budget_bytes
        || before.free_bytes < before.free_floor_bytes;
    let sweep_age_hours = if under_pressure {
        0
    } else {
        host_cfg.reaper.idle_park_hours
    };

    for (repo_id, policy) in &host_cfg.repos {
        if !policy.path.is_dir() {
            continue;
        }
        if let Ok(common) = common_git_dir(&policy.path)
            && let Ok(_qlock) = QueueLock::acquire(&common)
            && let Ok(removed) = sweep_worktrees(&policy.path, sweep_age_hours, "origin/main")
        {
            for slug in removed {
                summary.swept_worktrees.push(format!("{repo_id}:{slug}"));
            }
        }
    }

    if matches!(mode, ReaperMode::Tier2 | ReaperMode::Enforce) {
        let max_file_bytes = host_cfg
            .reaper
            .max_ghost_file_mib
            .saturating_mul(1024 * 1024);
        let max_total_bytes = host_cfg
            .reaper
            .max_ghost_total_mib
            .saturating_mul(1024 * 1024);
        for (repo_id, policy) in &host_cfg.repos {
            if !policy.path.is_dir() {
                continue;
            }
            let primary = primary_worktree_path(&policy.path).ok();
            let primary_canon = primary
                .as_ref()
                .map(|p| fs::canonicalize(p).unwrap_or_else(|_| p.clone()));
            if let Ok(wts) = list_worktrees(&policy.path) {
                for wt in wts {
                    if !wt.dirty {
                        continue;
                    }
                    let Some(slug) = wt.slug else {
                        continue;
                    };
                    let wt_canon = fs::canonicalize(&wt.path).unwrap_or_else(|_| wt.path.clone());
                    if primary_canon.as_ref() == Some(&wt_canon) {
                        continue;
                    }
                    let lease_path = host_cfg
                        .state_root
                        .join("leases")
                        .join(format!("{repo_id}-{slug}.lock"));
                    let opts = GhostOptions {
                        max_file_bytes,
                        max_total_bytes,
                        ref_prefix: repo_id.clone(),
                        check_lease_and_quiescence: Some((
                            lease_path,
                            host_cfg.reaper.idle_park_hours,
                        )),
                    };
                    match write_ghost_snapshot_hardened(&wt.path, &slug, &opts) {
                        Ok(snap) => {
                            let removed = if let Ok(common) = common_git_dir(&policy.path)
                                && let Ok(_qlock) = QueueLock::acquire(&common)
                            {
                                let dst_str = wt.path.to_string_lossy().into_owned();
                                let ok = git_run(
                                    &policy.path,
                                    &["worktree", "remove", "--force", &dst_str],
                                )
                                .is_ok();
                                let _ = git_run(&policy.path, &["worktree", "prune"]);
                                ok
                            } else {
                                false
                            };
                            if removed {
                                summary.parked_ghosts.push(snap.ref_name);
                            } else {
                                summary.skipped_worktrees.push((
                                    format!("{repo_id}:{slug}"),
                                    format!(
                                        "ghost ref {} created but worktree removal failed",
                                        snap.ref_name
                                    ),
                                ));
                            }
                        }
                        Err(reason) => {
                            summary
                                .skipped_worktrees
                                .push((format!("{repo_id}:{slug}"), reason));
                        }
                    }
                }
            }

            let deleted = prune_expired_ghost_refs(&policy.path, host_cfg.reaper.ghost_ttl_days);
            if !deleted.is_empty() {
                summary.deleted_ghost_refs.extend(deleted);
                if let Ok(common) = common_git_dir(&policy.path) {
                    let obj_bytes = dir_size_bytes(&common.join("objects"));
                    let free_now = collect_disk_report_fast(host_cfg)
                        .map(|r| r.free_bytes)
                        .unwrap_or(0);
                    if free_now > obj_bytes.saturating_mul(2)
                        && git_run(&policy.path, &["gc", "--prune=now"]).is_ok()
                    {
                        summary.gc_ran_repos.push(repo_id.clone());
                    }
                }
            }
        }
    }

    let after = collect_disk_report_fast(host_cfg)?;
    summary.floor_breached = after.free_bytes < after.free_floor_bytes;
    summary.after = after;

    let status = if summary.floor_breached {
        "floor_breached"
    } else {
        "ok"
    };
    let detail = format!(
        "mode={} swept={} parked={} skipped={} deleted_refs={} gc={} managed_after={} free_after={}",
        summary.mode.as_str(),
        summary.swept_worktrees.len(),
        summary.parked_ghosts.len(),
        summary.skipped_worktrees.len(),
        summary.deleted_ghost_refs.len(),
        summary.gc_ran_repos.len(),
        summary.after.managed_total_bytes,
        summary.after.free_bytes
    );
    emit_ade_span_event(&host_cfg.state_root, "reap", status, &detail);
    Ok(summary)
}

pub fn format_reap_summary_human(s: &ReapSummary) -> String {
    let mut lines = Vec::new();
    lines.push(format!("srx-flow reap (mode={})", s.mode.as_str()));
    lines.push(format!(
        "  managed: {} -> {} (budget {})",
        format_bytes(s.before.managed_total_bytes),
        format_bytes(s.after.managed_total_bytes),
        format_bytes(s.after.budget_bytes)
    ));
    lines.push(format!(
        "  free:    {} -> {} (floor {})",
        format_bytes(s.before.free_bytes),
        format_bytes(s.after.free_bytes),
        format_bytes(s.after.free_floor_bytes)
    ));
    lines.push(format!(
        "  reclaimed: slot_exec={} secondary_and_ra={}",
        format_bytes(s.slot_exec_reclaimed_bytes),
        format_bytes(s.secondary_evicted_bytes)
    ));
    lines.push(format!(
        "  worktrees: swept={} parked={} skipped={} deleted_ghost_refs={} gc_repos={}",
        s.swept_worktrees.len(),
        s.parked_ghosts.len(),
        s.skipped_worktrees.len(),
        s.deleted_ghost_refs.len(),
        s.gc_ran_repos.len()
    ));
    if s.floor_breached {
        lines.push("  STATUS: FAIL (physical host free space is below free_floor_gib)".to_owned());
    }
    lines.join("\n")
}

pub fn format_reap_summary_json(s: &ReapSummary) -> String {
    let str_arr = |items: &[String]| -> String {
        let inner: Vec<String> = items
            .iter()
            .map(|i| format!("\"{}\"", escape_json_str(i)))
            .collect();
        format!("[{}]", inner.join(","))
    };
    let skipped_arr: Vec<String> = s
        .skipped_worktrees
        .iter()
        .map(|(k, v)| {
            format!(
                "{{\"worktree\":\"{}\",\"reason\":\"{}\"}}",
                escape_json_str(k),
                escape_json_str(v)
            )
        })
        .collect();
    format!(
        "{{\"schema_version\":1,\"mode\":\"{}\",\"before_managed_bytes\":{},\"after_managed_bytes\":{},\"budget_bytes\":{},\"before_free_bytes\":{},\"after_free_bytes\":{},\"free_floor_bytes\":{},\"slot_exec_reclaimed_bytes\":{},\"secondary_evicted_bytes\":{},\"swept_worktrees\":{},\"parked_ghosts\":{},\"skipped_worktrees\":[{}],\"deleted_ghost_refs\":{},\"gc_ran_repos\":{},\"floor_breached\":{}}}\n",
        s.mode.as_str(),
        s.before.managed_total_bytes,
        s.after.managed_total_bytes,
        s.after.budget_bytes,
        s.before.free_bytes,
        s.after.free_bytes,
        s.after.free_floor_bytes,
        s.slot_exec_reclaimed_bytes,
        s.secondary_evicted_bytes,
        str_arr(&s.swept_worktrees),
        str_arr(&s.parked_ghosts),
        skipped_arr.join(","),
        str_arr(&s.deleted_ghost_refs),
        str_arr(&s.gc_ran_repos),
        s.floor_breached
    )
}
