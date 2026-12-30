use srx_brand::spec::PillarKind;
use srx_brand::{CheckOptions, SyncOptions, TOOL_COMMIT, check_brand, sync_brand};
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn print_usage() {
    println!("Usage:");
    println!("  srx-brand --print-commit");
    println!(
        "  srx-brand sync [--repo <path>] [--master <path>] [--tool-commit <sha40>] [--social-kit <dir>]"
    );
    println!("  srx-brand check [--strict | --allow-untracked] [--repo <path>]");
}

fn take_flag_value(args: &[String], idx: &mut usize, flag: &str) -> Result<String, String> {
    *idx += 1;
    args.get(*idx)
        .cloned()
        .ok_or_else(|| format!("[BRAND_SPEC_INVALID] Missing value for {flag}."))
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        print_usage();
        return Err("[BRAND_SPEC_INVALID] Missing subcommand (expected sync, check, or --print-commit).".to_owned());
    };
    if cmd == "--print-commit" {
        if args.len() > 1 {
            return Err("[BRAND_SPEC_INVALID] --print-commit accepts no extra arguments.".to_owned());
        }
        println!("{TOOL_COMMIT}");
        return Ok(());
    }
    if matches!(cmd, "help" | "-h" | "--help") {
        print_usage();
        return Ok(());
    }

    let mut repo = PathBuf::from(".");
    let mut master: Option<PathBuf> = None;
    let mut tool_commit: Option<String> = None;
    let mut social_kit: Option<PathBuf> = None;
    let mut pillar_deprecated: Option<PillarKind> = None;
    let mut strict_flag = false;
    let mut allow_untracked = false;

    let mut i = 1;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--repo" => repo = PathBuf::from(take_flag_value(&args, &mut i, "--repo")?),
            "--master" => master = Some(PathBuf::from(take_flag_value(&args, &mut i, "--master")?)),
            "--tool-commit" => tool_commit = Some(take_flag_value(&args, &mut i, "--tool-commit")?),
            "--social-kit" => social_kit = Some(PathBuf::from(take_flag_value(&args, &mut i, "--social-kit")?)),
            "--strict" => strict_flag = true,
            "--allow-untracked" => allow_untracked = true,
            "--pillar" => {
                let raw = take_flag_value(&args, &mut i, "--pillar")?;
                eprintln!(
                    "WARNING: --pillar is deprecated; srx-brand reads pillar from brand/spec.yaml."
                );
                pillar_deprecated = Some(PillarKind::parse(&raw)?);
            }
            other => {
                return Err(format!("[BRAND_SPEC_INVALID] Unknown argument '{other}'."));
            }
        }
        i += 1;
    }
    if strict_flag && allow_untracked {
        return Err("[BRAND_SPEC_INVALID] --strict and --allow-untracked are mutually exclusive.".to_owned());
    }

    match cmd {
        "sync" => {
            if strict_flag || allow_untracked {
                return Err("[BRAND_SPEC_INVALID] --strict and --allow-untracked apply only to check.".to_owned());
            }
            let manifest = sync_brand(SyncOptions {
                repo_root: &repo,
                master_override: master.as_deref(),
                tool_commit_override: tool_commit.as_deref(),
                social_kit_dir: social_kit.as_deref(),
                pillar_deprecated,
            })?;
            println!(
                "OK: synced brand assets for {} ({} generated, spec_sha256={}).",
                manifest.pillar.spec().slug,
                manifest.generated.len(),
                manifest.spec_sha256
            );
            Ok(())
        }
        "check" => {
            if master.is_some() || tool_commit.is_some() || social_kit.is_some() {
                return Err(
                    "[BRAND_SPEC_INVALID] --master, --tool-commit, and --social-kit apply only to sync."
                        .to_owned(),
                );
            }
            let strict = !allow_untracked;
            let summary = check_brand(CheckOptions {
                repo_root: &repo,
                strict,
                pillar_deprecated,
            })?;
            println!(
                "OK: brand manifest v{} verified for {} ({} entries).",
                summary.schema_version,
                summary.pillar.spec().slug,
                summary.verified_count
            );
            Ok(())
        }
        other => {
            print_usage();
            Err(format!("[BRAND_SPEC_INVALID] Unknown subcommand '{other}'."))
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("ERROR: {msg}");
            ExitCode::FAILURE
        }
    }
}
