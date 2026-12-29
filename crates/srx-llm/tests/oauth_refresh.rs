//! Production OAuth `TokenRefresher` (`C-02`): single-flight and quarantine through the real pool.

#![forbid(unsafe_code)]

use async_trait::async_trait;
use srx_llm::{
    AccountHandle, CredentialPool, LlmError, ProxyTokenRefresher, QuarantineState, RefreshOutcome,
    RefreshRunner, SrxProxyRunner, StickyCredentialPool,
};
use srx_proto::EgressTier;
use std::sync::{Arc, Mutex};
use std::time::Duration;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const ACCOUNTS: &str =
    r#"[{"provider":"openai","account":"work","refresh_ref":"keychain://sharbh/openai-refresh"}]"#;

struct ScriptedRunner {
    outcome: RefreshOutcome,
    specs: Mutex<Vec<String>>,
}

impl ScriptedRunner {
    fn new(outcome: RefreshOutcome) -> Arc<Self> {
        Arc::new(Self {
            outcome,
            specs: Mutex::new(Vec::new()),
        })
    }

    fn specs(&self) -> Vec<String> {
        self.specs.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

#[async_trait]
impl RefreshRunner for ScriptedRunner {
    async fn run(&self, spec_json: &str) -> RefreshOutcome {
        tokio::time::sleep(Duration::from_millis(20)).await;
        self.specs
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(spec_json.to_owned());
        self.outcome
    }
}

async fn pool_with(
    runner: Arc<ScriptedRunner>,
) -> Result<(Arc<StickyCredentialPool>, AccountHandle), LlmError> {
    let refresher = Arc::new(ProxyTokenRefresher::new(
        runner,
        EgressTier::InternetRelay,
        ProxyTokenRefresher::parse_accounts(ACCOUNTS)?,
    )?);
    let pool = Arc::new(StickyCredentialPool::new(refresher.clone()));
    refresher.register(&pool).await;
    Ok((pool, AccountHandle("work".to_owned())))
}

#[tokio::test]
async fn expired_token_refreshes_once_under_concurrent_load() -> TestResult {
    let runner = ScriptedRunner::new(RefreshOutcome::Refreshed);
    let (pool, acct) = pool_with(runner.clone()).await?;
    let expired = pool.report_status(&acct, 401, None).await;
    assert!(
        matches!(expired, QuarantineState::AuthExpired { .. }),
        "registered as OAuth: {expired:?}"
    );

    let mut tasks = tokio::task::JoinSet::new();
    for _ in 0..16 {
        let (pool, acct) = (pool.clone(), acct.clone());
        tasks.spawn(async move { pool.refresh_once(&acct).await });
    }
    while let Some(res) = tasks.join_next().await {
        res??;
    }

    assert_eq!(runner.specs().len(), 1);
    assert_eq!(pool.refresh_count(), 1);
    assert_eq!(pool.state_of(&acct).await, Some(QuarantineState::Active));
    Ok(())
}

#[tokio::test]
async fn failed_or_rejected_refresh_quarantines_the_account() -> TestResult {
    for outcome in [RefreshOutcome::Rejected, RefreshOutcome::Failed] {
        let runner = ScriptedRunner::new(outcome);
        let (pool, acct) = pool_with(runner.clone()).await?;
        pool.report_status(&acct, 401, None).await;

        assert!(pool.refresh_once(&acct).await.is_err(), "{outcome:?}");
        assert!(pool.refresh_once(&acct).await.is_err(), "{outcome:?}");

        assert_eq!(
            pool.state_of(&acct).await,
            Some(QuarantineState::Quarantined { reason_code: 401 })
        );
        assert_eq!(runner.specs().len(), 1, "no retry storm after {outcome:?}");
    }
    Ok(())
}

#[tokio::test]
async fn account_without_oauth_configuration_is_quarantined() -> TestResult {
    let runner = ScriptedRunner::new(RefreshOutcome::Refreshed);
    let (pool, _) = pool_with(runner.clone()).await?;
    let other = AccountHandle("unconfigured".to_owned());
    pool.add_account("openai", other.clone(), 1).await;
    pool.report_status(&other, 401, None).await;

    let res = pool.refresh_once(&other).await;

    assert!(
        matches!(res, Err(LlmError::PermissionDenied { status: 401 })),
        "{res:?}"
    );
    assert!(runner.specs().is_empty());
    Ok(())
}

#[tokio::test]
async fn refresh_spec_names_the_record_and_egress_tier_only() -> TestResult {
    let runner = ScriptedRunner::new(RefreshOutcome::Refreshed);
    let (pool, acct) = pool_with(runner.clone()).await?;
    pool.report_status(&acct, 401, None).await;
    pool.refresh_once(&acct).await?;

    let specs = runner.specs();
    let spec: serde_json::Value = serde_json::from_str(&specs[0])?;
    assert_eq!(
        spec,
        serde_json::json!({
            "refresh_ref": "keychain://sharbh/openai-refresh",
            "egress_tier": 2,
            "allow_lan_rfc1918": false,
        })
    );
    Ok(())
}

#[test]
fn account_file_rejects_raw_secrets_and_unknown_fields() {
    for bad in [
        r#"[{"provider":"openai","account":"a","refresh_ref":"rt-raw-secret"}]"#,
        r#"[{"provider":"openai","account":"a","refresh_ref":"keychain://s/a","refresh_token":"x"}]"#,
        r#"[{"provider":"","account":"a","refresh_ref":"keychain://s/a"}]"#,
    ] {
        let Err(err) = ProxyTokenRefresher::parse_accounts(bad) else {
            panic!("accepted {bad}");
        };
        assert!(!err.to_string().contains("rt-raw-secret"), "{err}");
    }
}

#[cfg(unix)]
#[tokio::test]
async fn srx_proxy_runner_maps_exit_status() {
    let run = |bin: &'static str| async move { SrxProxyRunner::new(bin).run("{}").await };
    assert_eq!(run("/usr/bin/true").await, RefreshOutcome::Refreshed);
    assert_eq!(run("/usr/bin/false").await, RefreshOutcome::Failed);
    assert_eq!(run("/nonexistent/srx-proxy").await, RefreshOutcome::Failed);
    assert_eq!(
        RefreshOutcome::from_exit_code(Some(2)),
        RefreshOutcome::Rejected
    );
}

#[cfg(unix)]
#[test]
fn serve_refuses_an_unreadable_oauth_account_file_before_connecting() -> TestResult {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_srx-llm"))
        .args(["serve", "--worker-sock", "/nonexistent/srxd.sock"])
        .args(["--oauth-accounts", "/nonexistent/oauth.json"])
        .output()?;

    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("OAuth account file"), "{stderr}");
    Ok(())
}
