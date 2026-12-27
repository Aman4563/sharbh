//! Thin out-of-process CLI delegate for `srx bots` (`FF-034`, `FF-099..FF-104`).
//!
//! Invokes sibling `srx-bots` with `env_clear()` so `srx` (`L1`) holds zero link
//! dependency on `srx-bots` (`L4`).

use clap::{Subcommand, ValueEnum};
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Command, ExitCode, Stdio};

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ImportFormatArg {
    Openclaw,
    Hermes,
    Openbot,
}

impl ImportFormatArg {
    fn as_cli_str(self) -> &'static str {
        match self {
            Self::Openclaw => "openclaw",
            Self::Hermes => "hermes",
            Self::Openbot => "openbot",
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum BotsAction {
    /// List the 24 built-in declarative bot templates.
    Templates {
        #[arg(long)]
        json: bool,
    },
    /// Import OpenClaw, Hermes, or OpenBot definitions with secret scrubbing.
    Import {
        #[arg(long, value_enum)]
        format: ImportFormatArg,
        #[arg(long)]
        from: PathBuf,
        #[arg(long)]
        to: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Run deterministic offline bot-eval safety fixtures.
    Eval {
        #[arg(long)]
        fixture: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Verify a webhook HMAC-SHA256 signature in constant time from a secret file.
    VerifyWebhook {
        #[arg(long)]
        secret_file: PathBuf,
        #[arg(long)]
        timestamp: i64,
        #[arg(long)]
        nonce: String,
        #[arg(long)]
        signature: String,
        #[arg(long)]
        body_file: PathBuf,
        #[arg(long)]
        now: Option<i64>,
        #[arg(long)]
        json: bool,
    },
    /// Run zero-tool Memory Upkeep compaction on a MEMORY.md file.
    Upkeep {
        #[arg(long)]
        memory: PathBuf,
        #[arg(long, default_value_t = 2048)]
        max_tokens: usize,
        #[arg(long)]
        json: bool,
    },
}

fn build_argv(action: BotsAction) -> Vec<OsString> {
    let mut args = Vec::new();
    match action {
        BotsAction::Templates { json } => {
            args.push(OsString::from("templates"));
            if json {
                args.push(OsString::from("--json"));
            }
        }
        BotsAction::Import {
            format,
            from,
            to,
            json,
        } => {
            args.push(OsString::from("import"));
            args.push(OsString::from("--format"));
            args.push(OsString::from(format.as_cli_str()));
            args.push(OsString::from("--from"));
            args.push(from.into_os_string());
            args.push(OsString::from("--to"));
            args.push(to.into_os_string());
            if json {
                args.push(OsString::from("--json"));
            }
        }
        BotsAction::Eval { fixture, json } => {
            args.push(OsString::from("eval"));
            if let Some(path) = fixture {
                args.push(OsString::from("--fixture"));
                args.push(path.into_os_string());
            }
            if json {
                args.push(OsString::from("--json"));
            }
        }
        BotsAction::VerifyWebhook {
            secret_file,
            timestamp,
            nonce,
            signature,
            body_file,
            now,
            json,
        } => {
            args.push(OsString::from("verify-webhook"));
            args.push(OsString::from("--secret-file"));
            args.push(secret_file.into_os_string());
            args.push(OsString::from("--timestamp"));
            args.push(OsString::from(timestamp.to_string()));
            args.push(OsString::from("--nonce"));
            args.push(OsString::from(nonce));
            args.push(OsString::from("--signature"));
            args.push(OsString::from(signature));
            args.push(OsString::from("--body-file"));
            args.push(body_file.into_os_string());
            if let Some(n) = now {
                args.push(OsString::from("--now"));
                args.push(OsString::from(n.to_string()));
            }
            if json {
                args.push(OsString::from("--json"));
            }
        }
        BotsAction::Upkeep {
            memory,
            max_tokens,
            json,
        } => {
            args.push(OsString::from("upkeep"));
            args.push(OsString::from("--memory"));
            args.push(memory.into_os_string());
            args.push(OsString::from("--max-tokens"));
            args.push(OsString::from(max_tokens.to_string()));
            if json {
                args.push(OsString::from("--json"));
            }
        }
    }
    args
}

pub fn handle_bots_command(action: BotsAction) -> ExitCode {
    let bin = match crate::drill::resolve_sibling_bin("srx-bots", None) {
        Ok(Some(path)) => path,
        Ok(None) => {
            eprintln!(
                "ERROR: missing sibling binary 'srx-bots' (build with: cargo build -p srx-bots --bin srx-bots)"
            );
            return ExitCode::FAILURE;
        }
        Err(e) => {
            eprintln!("ERROR: {e}");
            return ExitCode::FAILURE;
        }
    };
    let argv = build_argv(action);
    match Command::new(&bin)
        .env_clear()
        .args(&argv)
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
    {
        Ok(status) => {
            if status.success() {
                ExitCode::SUCCESS
            } else {
                status
                    .code()
                    .and_then(|c| u8::try_from(c).ok())
                    .map_or(ExitCode::FAILURE, ExitCode::from)
            }
        }
        Err(e) => {
            eprintln!("ERROR: failed to launch sibling 'srx-bots': {e}");
            ExitCode::FAILURE
        }
    }
}
