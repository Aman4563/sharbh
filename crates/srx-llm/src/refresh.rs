//! Production OAuth [`TokenRefresher`] that delegates the grant to the `srx-proxy` broker.
//!
//! This worker never reads a token. It sends the name of a keychain record to
//! `srx-proxy --oauth-refresh-stdin` and maps the exit status. The pool supplies
//! single-flight per account and quarantines the account when a refresh fails.

use crate::{AccountHandle, AuthKind, LlmError, StickyCredentialPool, TokenRefresher};
use async_trait::async_trait;
use serde::Deserialize;
use srx_proto::EgressTier;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::AsyncWriteExt;

const MAX_OAUTH_ACCOUNTS: usize = 64;
const MAX_ACCOUNT_FILE_BYTES: u64 = 64 * 1024;
/// Environment the broker child keeps so the OS keychain stays reachable.
const BROKER_ENV: [&str; 4] = [
    "HOME",
    "USER",
    "XDG_RUNTIME_DIR",
    "DBUS_SESSION_BUS_ADDRESS",
];

/// One OAuth account the pool can refresh. It names a keychain record, never a token.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OAuthAccount {
    pub provider: String,
    pub account: String,
    /// `keychain://` reference of the refresh record that `srx-proxy` reads.
    pub refresh_ref: String,
    #[serde(default)]
    pub allow_lan_rfc1918: bool,
}

/// Result of one broker refresh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefreshOutcome {
    Refreshed,
    /// The authorization server refused the grant.
    Rejected,
    /// Policy, network, storage, or launch fault.
    Failed,
}

impl RefreshOutcome {
    /// Maps the `srx-proxy --oauth-refresh-stdin` exit status.
    pub fn from_exit_code(code: Option<i32>) -> Self {
        match code {
            Some(0) => Self::Refreshed,
            Some(2) => Self::Rejected,
            _ => Self::Failed,
        }
    }
}

/// Executes one refresh spec in the broker.
#[async_trait]
pub trait RefreshRunner: Send + Sync + 'static {
    async fn run(&self, spec_json: &str) -> RefreshOutcome;
}

/// Runs the `srx-proxy` binary and passes the spec on stdin.
pub struct SrxProxyRunner {
    proxy_bin: PathBuf,
}

impl SrxProxyRunner {
    pub fn new(proxy_bin: impl Into<PathBuf>) -> Self {
        Self {
            proxy_bin: proxy_bin.into(),
        }
    }
}

#[async_trait]
impl RefreshRunner for SrxProxyRunner {
    async fn run(&self, spec_json: &str) -> RefreshOutcome {
        let mut command = tokio::process::Command::new(&self.proxy_bin);
        // No kill on drop: a broker that already sent the grant must store the rotated token.
        command
            .arg("--oauth-refresh-stdin")
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit());
        for name in BROKER_ENV {
            if let Some(value) = std::env::var_os(name) {
                command.env(name, value);
            }
        }
        let Ok(mut child) = command.spawn() else {
            return RefreshOutcome::Failed;
        };
        if let Some(mut stdin) = child.stdin.take() {
            // A child that exits early breaks the pipe; its exit status is still authoritative.
            let _ = stdin.write_all(spec_json.as_bytes()).await;
            let _ = stdin.shutdown().await;
        }
        match child.wait().await {
            Ok(status) => RefreshOutcome::from_exit_code(status.code()),
            Err(_) => RefreshOutcome::Failed,
        }
    }
}

/// [`TokenRefresher`] for the configured OAuth accounts.
pub struct ProxyTokenRefresher {
    runner: Arc<dyn RefreshRunner>,
    egress: EgressTier,
    accounts: BTreeMap<String, OAuthAccount>,
}

impl ProxyTokenRefresher {
    /// `egress` is the operator ceiling. The broker refuses refresh under `AirgapLocal`.
    pub fn new(
        runner: Arc<dyn RefreshRunner>,
        egress: EgressTier,
        accounts: Vec<OAuthAccount>,
    ) -> Result<Self, LlmError> {
        let count = accounts.len();
        let accounts: BTreeMap<String, OAuthAccount> = accounts
            .into_iter()
            .map(|a| (a.account.clone(), a))
            .collect();
        if accounts.len() != count || count > MAX_OAUTH_ACCOUNTS {
            return Err(config_error("duplicate or too many OAuth accounts"));
        }
        Ok(Self {
            runner,
            egress,
            accounts,
        })
    }

    /// Builds the daemon refresher. Without an account file it refuses every refresh.
    ///
    /// `proxy_bin` defaults to the `srx-proxy` beside this binary. `PATH` is not searched.
    pub fn from_files(
        accounts_path: Option<&Path>,
        proxy_bin: Option<&Path>,
        egress: EgressTier,
    ) -> Result<Self, LlmError> {
        let accounts = match accounts_path {
            Some(path) => {
                let raw = srx_sys::read_regular_file_capped(
                    path,
                    MAX_ACCOUNT_FILE_BYTES,
                    "oauth-accounts",
                )
                .map_err(|e| config_error(&format!("cannot read OAuth account file: {e}")))?;
                let text = std::str::from_utf8(&raw)
                    .map_err(|_| config_error("OAuth account file is not UTF-8"))?;
                Self::parse_accounts(text)?
            }
            None => Vec::new(),
        };
        let proxy_bin = match proxy_bin {
            Some(path) => path.to_path_buf(),
            None => sibling_proxy_bin()?,
        };
        Self::new(Arc::new(SrxProxyRunner::new(proxy_bin)), egress, accounts)
    }

    /// Parses the operator account file: a JSON array of [`OAuthAccount`].
    pub fn parse_accounts(json: &str) -> Result<Vec<OAuthAccount>, LlmError> {
        // The parser error is dropped: a misplaced raw token must not reach logs.
        let accounts: Vec<OAuthAccount> = serde_json::from_str(json)
            .map_err(|_| config_error("OAuth account file is not valid"))?;
        for entry in &accounts {
            if entry.provider.is_empty()
                || entry.account.is_empty()
                || !entry.refresh_ref.starts_with("keychain://")
            {
                return Err(config_error(
                    "OAuth account needs provider, account, and a keychain:// refresh_ref",
                ));
            }
        }
        Ok(accounts)
    }

    /// Registers each configured account in `pool` with [`AuthKind::OAuth`].
    pub async fn register(&self, pool: &StickyCredentialPool) {
        for entry in self.accounts.values() {
            pool.add_account_with_kind(
                &entry.provider,
                AccountHandle(entry.account.clone()),
                1,
                AuthKind::OAuth,
            )
            .await;
        }
    }
}

fn sibling_proxy_bin() -> Result<PathBuf, LlmError> {
    let name = if cfg!(windows) {
        "srx-proxy.exe"
    } else {
        "srx-proxy"
    };
    std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.join(name)))
        .ok_or_else(|| config_error("cannot locate srx-proxy; pass --proxy-bin"))
}

fn config_error(detail: &str) -> LlmError {
    LlmError::TransportFailed {
        detail: detail.to_owned(),
    }
}

#[async_trait]
impl TokenRefresher for ProxyTokenRefresher {
    async fn refresh(&self, account: &AccountHandle) -> Result<(), LlmError> {
        let rejected = LlmError::PermissionDenied { status: 401 };
        let Some(entry) = self.accounts.get(&account.0) else {
            return Err(rejected);
        };
        let spec = serde_json::json!({
            "refresh_ref": entry.refresh_ref,
            "egress_tier": self.egress,
            "allow_lan_rfc1918": entry.allow_lan_rfc1918,
        })
        .to_string();
        match self.runner.run(&spec).await {
            RefreshOutcome::Refreshed => Ok(()),
            RefreshOutcome::Rejected => Err(rejected),
            RefreshOutcome::Failed => Err(config_error("oauth refresh failed in srx-proxy")),
        }
    }
}
