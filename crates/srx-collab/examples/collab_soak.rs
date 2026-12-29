#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Bounded soak runner example invoked by `cargo xtask bench soak` (`t-v10-soak-rss-harness`).

use srx_collab::{CollabSoakStats, MAX_COLLAB_SOAK_CYCLES, run_collab_soak_cycles};
use std::fs::DirBuilder;
use std::io::{BufRead, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

/// Longest request line that `--serve` accepts (a decimal cycle count and a newline).
const MAX_SOAK_LINE_BYTES: u64 = 32;

fn validate_dir_arg(path: &Path) -> Result<(), String> {
    if path.as_os_str().is_empty() {
        return Err("--dir must not be empty".to_owned());
    }
    if path.to_string_lossy().contains('\0') {
        return Err("--dir must not contain NUL bytes".to_owned());
    }
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("--dir must not contain '..' traversal segments".to_owned());
    }
    if let Ok(meta) = std::fs::symlink_metadata(path)
        && (meta.file_type().is_symlink() || !meta.file_type().is_dir())
    {
        return Err(format!(
            "--dir '{}' must be a real directory",
            path.display()
        ));
    }
    Ok(())
}

#[cfg(unix)]
fn exclusive_dir_builder() -> DirBuilder {
    use std::os::unix::fs::DirBuilderExt;
    let mut builder = DirBuilder::new();
    builder.mode(0o700);
    builder
}

#[cfg(not(unix))]
fn exclusive_dir_builder() -> DirBuilder {
    DirBuilder::new()
}

fn create_exclusive_temp_dir() -> Result<PathBuf, String> {
    let base = std::env::temp_dir();
    let pid = std::process::id();
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    for attempt in 0u32..64 {
        let candidate = base.join(format!("srx-collab-soak-{pid}-{nanos}-{attempt}"));
        let builder = exclusive_dir_builder();
        match builder.create(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(err) => {
                return Err(format!(
                    "failed to create exclusive soak temp dir '{}': {err}",
                    candidate.display()
                ));
            }
        }
    }
    Err("failed to allocate unique soak temp directory after 64 attempts".to_owned())
}

fn reply_line(stats: &CollabSoakStats) -> String {
    let ops = stats
        .crdt_ops_applied
        .saturating_add(stats.cob_ops_verified)
        .saturating_add(stats.compacted_snapshots);
    format!(
        "{{\"surface\":\"srx-collab\",\"cycles\":{},\"ops\":{ops},\"audit_rows\":{},\"passed\":true}}",
        stats.cycles, stats.audit_rows_verified
    )
}

/// Serves soak requests for `cargo xtask bench soak`. Each `stdin` line holds a cycle count; each reply is one JSON
/// line on `stdout`. The process stays alive until `stdin` closes, so a leak across requests shows in its RSS.
fn serve(work_dir: &Path) -> Result<(), String> {
    let stdin = std::io::stdin();
    let mut input = stdin.lock();
    let mut out = std::io::stdout().lock();
    let mut line = Vec::new();
    loop {
        line.clear();
        let n = (&mut input)
            .take(MAX_SOAK_LINE_BYTES)
            .read_until(b'\n', &mut line)
            .map_err(|e| format!("read soak request: {e}"))?;
        if n == 0 {
            return Ok(());
        }
        if line.last() != Some(&b'\n') {
            return Err("soak request line is too long or incomplete".to_owned());
        }
        let cycles: u32 = String::from_utf8_lossy(&line)
            .trim()
            .parse()
            .map_err(|_| "invalid soak request (expected a cycle count)".to_owned())?;
        let stats = run_collab_soak_cycles(cycles, work_dir).map_err(|e| e.to_string())?;
        writeln!(out, "{}", reply_line(&stats))
            .and_then(|()| out.flush())
            .map_err(|e| format!("write soak reply: {e}"))?;
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cycles: u32 = 4;
    let mut dir_opt: Option<PathBuf> = None;
    let mut serve_mode = false;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--cycles" => {
                let Some(raw) = args.get(i + 1) else {
                    eprintln!("ERROR: missing value for --cycles");
                    return ExitCode::FAILURE;
                };
                match raw.parse::<u32>() {
                    Ok(v) if (1..=MAX_COLLAB_SOAK_CYCLES).contains(&v) => cycles = v,
                    Ok(v) => {
                        eprintln!(
                            "ERROR: --cycles value {v} out of range 1..={MAX_COLLAB_SOAK_CYCLES}"
                        );
                        return ExitCode::FAILURE;
                    }
                    Err(_) => {
                        eprintln!("ERROR: invalid --cycles value '{raw}'");
                        return ExitCode::FAILURE;
                    }
                }
                i += 2;
            }
            "--dir" => {
                let Some(raw) = args.get(i + 1) else {
                    eprintln!("ERROR: missing value for --dir");
                    return ExitCode::FAILURE;
                };
                let candidate = PathBuf::from(raw);
                if let Err(err) = validate_dir_arg(&candidate) {
                    eprintln!("ERROR: {err}");
                    return ExitCode::FAILURE;
                }
                dir_opt = Some(candidate);
                i += 2;
            }
            "--serve" => {
                serve_mode = true;
                i += 1;
            }
            other => {
                eprintln!("ERROR: unknown flag '{other}'");
                return ExitCode::FAILURE;
            }
        }
    }

    let (work_dir, owned_temp) = match dir_opt {
        Some(dir) => (dir, false),
        None => match create_exclusive_temp_dir() {
            Ok(dir) => (dir, true),
            Err(err) => {
                eprintln!("ERROR: {err}");
                return ExitCode::FAILURE;
            }
        },
    };

    if serve_mode {
        let res = serve(&work_dir);
        if owned_temp {
            let _ = std::fs::remove_dir_all(&work_dir);
        }
        return match res {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("ERROR: {err}");
                ExitCode::FAILURE
            }
        };
    }

    let res = run_collab_soak_cycles(cycles, &work_dir);
    if owned_temp {
        let _ = std::fs::remove_dir_all(&work_dir);
    }
    match res {
        Ok(stats) => {
            println!("{}", reply_line(&stats));
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}
