use crate::config::{
    HostFlowConfig, RepoFlowConfig, default_host_config_in_memory, effective_repo_id,
    load_host_config, load_repo_config,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

const MAX_SCAN_DEPTH: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FreshnessStatus {
    Fresh,
    Missing(PathBuf),
    Unsafe(String),
    Stale { reason: String },
}

fn exe_file_name(binary: &str) -> String {
    if cfg!(windows) && !binary.ends_with(".exe") {
        format!("{binary}.exe")
    } else {
        binary.to_owned()
    }
}

fn is_safe_binary_name(binary: &str) -> bool {
    !binary.is_empty()
        && !binary.contains('/')
        && !binary.contains('\\')
        && !binary.contains("..")
        && binary
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn is_safe_prebuilt_executable(path: &Path) -> Result<(), FreshnessStatus> {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(FreshnessStatus::Missing(path.to_path_buf()));
        }
        Err(e) => {
            return Err(FreshnessStatus::Unsafe(format!(
                "cannot stat {}: {e}",
                path.display()
            )));
        }
    };
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(FreshnessStatus::Unsafe(format!(
            "binary {} must be a regular non-symlink file",
            path.display()
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = meta.permissions().mode();
        if (mode & 0o111) == 0 {
            return Err(FreshnessStatus::Unsafe(format!(
                "binary {} is not executable",
                path.display()
            )));
        }
        if (mode & 0o022) != 0 {
            return Err(FreshnessStatus::Unsafe(format!(
                "binary {} is group- or world-writable",
                path.display()
            )));
        }
    }
    Ok(())
}

fn should_check_file(path: &Path) -> bool {
    match path.file_name().and_then(|s| s.to_str()) {
        Some("Cargo.toml" | "Cargo.lock" | "build.rs" | "rust-toolchain.toml") => true,
        _ => path.extension().and_then(|e| e.to_str()) == Some("rs"),
    }
}

fn find_newer_source(
    dir: &Path,
    bin_mtime: SystemTime,
    depth: usize,
) -> Result<Option<PathBuf>, String> {
    if depth > MAX_SCAN_DEPTH {
        return Err(format!(
            "source scan depth exceeded {MAX_SCAN_DEPTH} under {}",
            dir.display()
        ));
    }
    let entries =
        fs::read_dir(dir).map_err(|e| format!("failed to read {}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("failed to read dir entry: {e}"))?;
        let path = entry.path();
        let name = entry.file_name();
        if name == "target" {
            continue;
        }
        let ft = entry
            .file_type()
            .map_err(|e| format!("failed to stat {}: {e}", path.display()))?;
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            if let Some(hit) = find_newer_source(&path, bin_mtime, depth + 1)? {
                return Ok(Some(hit));
            }
        } else if ft.is_file() && should_check_file(&path) {
            let mtime = fs::metadata(&path)
                .and_then(|m| m.modified())
                .map_err(|e| format!("failed to read mtime for {}: {e}", path.display()))?;
            if mtime > bin_mtime {
                return Ok(Some(path));
            }
        }
    }
    Ok(None)
}

pub fn check_xtask_freshness(
    repo: &Path,
    repo_cfg: &RepoFlowConfig,
    bin: &Path,
) -> FreshnessStatus {
    if let Err(status) = is_safe_prebuilt_executable(bin) {
        return status;
    }
    let Ok(bin_mtime) = fs::metadata(bin).and_then(|m| m.modified()) else {
        return FreshnessStatus::Unsafe(format!("cannot read mtime for {}", bin.display()));
    };

    let manifest = repo.join(&repo_cfg.xtask.manifest_path);
    match fs::metadata(&manifest).and_then(|m| m.modified()) {
        Ok(mtime) if mtime > bin_mtime => {
            return FreshnessStatus::Stale {
                reason: format!(
                    "{} is newer than {}",
                    repo_cfg.xtask.manifest_path,
                    bin.display()
                ),
            };
        }
        Ok(_) => {}
        Err(e) => {
            return FreshnessStatus::Stale {
                reason: format!("cannot stat {}: {e}", repo_cfg.xtask.manifest_path),
            };
        }
    }

    for root_file in ["Cargo.toml", "rust-toolchain.toml"] {
        let p = repo.join(root_file);
        if let Ok(meta) = fs::symlink_metadata(&p)
            && meta.file_type().is_file()
            && let Ok(mtime) = meta.modified()
            && mtime > bin_mtime
        {
            return FreshnessStatus::Stale {
                reason: format!("{root_file} is newer than {}", bin.display()),
            };
        }
    }

    for rel in &repo_cfg.xtask.source_paths {
        let path = repo.join(rel);
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.file_type().is_symlink() {
            return FreshnessStatus::Unsafe(format!("source path {} is a symlink", rel));
        }
        if meta.file_type().is_dir() {
            match find_newer_source(&path, bin_mtime, 0) {
                Ok(Some(hit)) => {
                    let display = hit.strip_prefix(repo).unwrap_or(&hit).display();
                    return FreshnessStatus::Stale {
                        reason: format!("{display} is newer than {}", bin.display()),
                    };
                }
                Ok(None) => {}
                Err(reason) => return FreshnessStatus::Stale { reason },
            }
        } else if meta.file_type().is_file()
            && let Ok(mtime) = meta.modified()
            && mtime > bin_mtime
        {
            return FreshnessStatus::Stale {
                reason: format!("{rel} is newer than {}", bin.display()),
            };
        }
    }

    FreshnessStatus::Fresh
}

pub fn tools_target_dir(host_cfg: &HostFlowConfig, repo_id: &str) -> PathBuf {
    host_cfg.state_root.join("tools-target").join(repo_id)
}

pub fn run_xtask(repo: &Path, args: &[String], rebuild: bool) -> Result<u8, String> {
    let repo_cfg = load_repo_config(repo)?
        .ok_or_else(|| format!("missing .srx/flow.yaml in {}", repo.display()))?;
    if !is_safe_binary_name(&repo_cfg.xtask.binary) {
        return Err(format!(
            "invalid xtask binary name '{}'",
            repo_cfg.xtask.binary
        ));
    }
    let host_cfg = load_host_config()?.unwrap_or_else(default_host_config_in_memory);
    let repo_id = effective_repo_id(repo);
    let exe_name = exe_file_name(&repo_cfg.xtask.binary);
    let installed_bin = host_cfg.bin_root.join(&exe_name);

    let bin_to_run = if rebuild {
        let target_dir = tools_target_dir(&host_cfg, &repo_id);
        fs::create_dir_all(&target_dir)
            .map_err(|e| format!("failed to create {}: {e}", target_dir.display()))?;
        let manifest = repo.join(&repo_cfg.xtask.manifest_path);
        let status = Command::new("cargo")
            .args(["build", "--release", "--manifest-path"])
            .arg(&manifest)
            .env("CARGO_TARGET_DIR", &target_dir)
            .current_dir(repo)
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .map_err(|e| {
                format!(
                    "failed to run cargo build for {}: {e}",
                    repo_cfg.xtask.binary
                )
            })?;
        if !status.success() {
            return Err(format!(
                "failed to build {} (exit code {:?})",
                repo_cfg.xtask.binary,
                status.code()
            ));
        }
        target_dir.join("release").join(&exe_name)
    } else {
        match check_xtask_freshness(repo, &repo_cfg, &installed_bin) {
            FreshnessStatus::Fresh => installed_bin,
            FreshnessStatus::Missing(p) => {
                return Err(format!(
                    "prebuilt {} not found at {}. Pass --rebuild to build into tools-target/{repo_id} or install it.",
                    repo_cfg.xtask.binary,
                    p.display()
                ));
            }
            FreshnessStatus::Unsafe(reason) => {
                return Err(format!(
                    "refusing to run unsafe prebuilt {}: {reason}",
                    repo_cfg.xtask.binary
                ));
            }
            FreshnessStatus::Stale { reason } => {
                return Err(format!(
                    "prebuilt {} is stale ({reason}). Pass --rebuild to build into tools-target/{repo_id} without overwriting {}.",
                    repo_cfg.xtask.binary,
                    host_cfg.bin_root.display()
                ));
            }
        }
    };

    let status = Command::new(&bin_to_run)
        .args(args)
        .current_dir(repo)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|e| format!("failed to start {}: {e}", bin_to_run.display()))?;
    Ok(status.code().unwrap_or(1).clamp(0, 255) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{LandingMode, XtaskConfig};
    use std::fs::OpenOptions;
    use std::time::{Duration, UNIX_EPOCH};

    fn unique_tmp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "srx-flow-xtask-{label}-{}-{nanos}",
            std::process::id()
        ));
        let _ = fs::create_dir_all(&dir);
        dir
    }

    fn write_exec_stub(path: &Path) -> Result<(), String> {
        let mut opts = OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o755);
        }
        opts.open(path).map_err(|e| format!("open stub: {e}"))?;
        Ok(())
    }

    fn sample_repo_cfg() -> RepoFlowConfig {
        RepoFlowConfig {
            schema_version: 1,
            repo_id: "sharbh".to_owned(),
            worktree_prefix: "sharbh".to_owned(),
            landing_mode: LandingMode::Refinery,
            hooks_path: ".githooks".to_owned(),
            xtask: XtaskConfig {
                binary: "srx-xtask".to_owned(),
                manifest_path: "tools/srx-xtask/Cargo.toml".to_owned(),
                source_paths: vec!["tools/srx-xtask".to_owned()],
            },
        }
    }

    #[test]
    fn freshness_detects_missing_fresh_and_stale_sources() -> Result<(), String> {
        let dir = unique_tmp_dir("freshness");
        let cfg = sample_repo_cfg();
        let src_dir = dir.join("tools/srx-xtask/src");
        fs::create_dir_all(&src_dir).map_err(|e| e.to_string())?;
        fs::write(dir.join("tools/srx-xtask/Cargo.toml"), "[package]\n")
            .map_err(|e| e.to_string())?;
        fs::write(src_dir.join("main.rs"), "fn main() {}\n").map_err(|e| e.to_string())?;
        fs::write(dir.join("Cargo.toml"), "[workspace]\n").map_err(|e| e.to_string())?;

        let bin = dir.join("srx-xtask");
        assert!(matches!(
            check_xtask_freshness(&dir, &cfg, &bin),
            FreshnessStatus::Missing(_)
        ));

        std::thread::sleep(Duration::from_millis(20));
        write_exec_stub(&bin)?;
        assert_eq!(
            check_xtask_freshness(&dir, &cfg, &bin),
            FreshnessStatus::Fresh
        );

        std::thread::sleep(Duration::from_millis(20));
        fs::write(dir.join("rust-toolchain.toml"), "[toolchain]\n").map_err(|e| e.to_string())?;
        assert!(matches!(
            check_xtask_freshness(&dir, &cfg, &bin),
            FreshnessStatus::Stale { .. }
        ));

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn freshness_ignores_target_dir_and_rejects_bad_binary_names() -> Result<(), String> {
        let dir = unique_tmp_dir("target-skip");
        let cfg = sample_repo_cfg();
        let target_dir = dir.join("tools/srx-xtask/target/debug");
        fs::create_dir_all(&target_dir).map_err(|e| e.to_string())?;
        fs::write(dir.join("tools/srx-xtask/Cargo.toml"), "[package]\n")
            .map_err(|e| e.to_string())?;

        let bin = dir.join("srx-xtask");
        std::thread::sleep(Duration::from_millis(20));
        write_exec_stub(&bin)?;
        std::thread::sleep(Duration::from_millis(20));
        fs::write(target_dir.join("build.rs"), "// ignored\n").map_err(|e| e.to_string())?;

        assert_eq!(
            check_xtask_freshness(&dir, &cfg, &bin),
            FreshnessStatus::Fresh
        );
        assert!(!is_safe_binary_name("../evil"));
        assert!(!is_safe_binary_name("a/b"));
        assert!(is_safe_binary_name("srx-xtask"));

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
