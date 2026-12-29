use srx_dream::{
    DEFAULT_MIN_RULE_TRUST_RANK, DreamError, IdleResourceGate, load_local_ast_rules,
    persist_local_ast_rule, persist_local_ast_rule_isolated, promote_and_persist_local_ast_rule,
};
use srx_proto::{LocalAstRuleRecord, LocalRuleState, TrustRank};
use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("srx-dream-{tag}-{}-{nanos}", std::process::id()))
}

fn sample_rule(rule_id: &str, state: LocalRuleState, trust_rank: TrustRank) -> LocalAstRuleRecord {
    LocalAstRuleRecord {
        rule_id: rule_id.to_owned(),
        state,
        trust_rank,
        source_envelope_ids: vec![[0x42; 16]],
        ast_pattern: "fn $NAME($$$) { unwrap() }".to_owned(),
        created_ns: 1_766_318_400_000_000_000,
        updated_ns: 1_766_318_400_000_000_010,
    }
}

#[test]
fn persist_and_load_local_rules_roundtrips_with_0600_mode() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = temp_dir("persist");
    let _ = fs::remove_dir_all(&dir);
    let rule = sample_rule(
        "no-unwrap-check",
        LocalRuleState::Active,
        TrustRank::VerifiedArtifact,
    );
    let dest = persist_local_ast_rule(&dir, &rule, DEFAULT_MIN_RULE_TRUST_RANK)?;
    assert!(dest.is_file());

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = fs::metadata(&dest)?.permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    let loaded = load_local_ast_rules(&dir)?;
    assert_eq!(loaded, vec![rule]);

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn rejects_untrusted_secret_traversal_and_symlinks() -> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("reject");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;

    let untrusted = sample_rule("t0", LocalRuleState::Draft, TrustRank::UntrustedExternal);
    assert!(matches!(
        persist_local_ast_rule(&dir, &untrusted, TrustRank::UntrustedExternal),
        Err(DreamError::PromptOrSecretLeakDetected(_))
    ));

    let low_active = sample_rule("t1", LocalRuleState::Active, TrustRank::RepoUnverified);
    assert!(matches!(
        persist_local_ast_rule(&dir, &low_active, TrustRank::RepoUnverified),
        Err(DreamError::PromptOrSecretLeakDetected(_))
    ));

    let mut secret_rule = sample_rule(
        "sec-rule",
        LocalRuleState::Draft,
        TrustRank::VerifiedArtifact,
    );
    secret_rule.ast_pattern = "OPENAI_API_KEY=sk-proj-abcdefghijklmnopqrstuvwxyz123456".to_owned();
    assert!(matches!(
        persist_local_ast_rule(&dir, &secret_rule, DEFAULT_MIN_RULE_TRUST_RANK),
        Err(DreamError::PromptOrSecretLeakDetected(_))
    ));

    let bad_id = sample_rule(
        "../escape",
        LocalRuleState::Draft,
        TrustRank::VerifiedArtifact,
    );
    assert!(matches!(
        persist_local_ast_rule(&dir, &bad_id, DEFAULT_MIN_RULE_TRUST_RANK),
        Err(DreamError::InvalidBudget(_))
    ));

    #[cfg(unix)]
    {
        let link_dir = temp_dir("linkdir");
        let _ = fs::remove_file(&link_dir);
        std::os::unix::fs::symlink(&dir, &link_dir)?;
        let valid = sample_rule(
            "sym-test",
            LocalRuleState::Active,
            TrustRank::VerifiedArtifact,
        );
        assert!(persist_local_ast_rule(&link_dir, &valid, DEFAULT_MIN_RULE_TRUST_RANK).is_err());

        let target = dir.join("decoy.json");
        fs::write(&target, b"{}")?;
        let link_file = dir.join("sym-test.json");
        std::os::unix::fs::symlink(&target, &link_file)?;
        assert!(persist_local_ast_rule(&dir, &valid, DEFAULT_MIN_RULE_TRUST_RANK).is_err());
        let _ = fs::remove_file(&link_dir);
    }

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn idle_resource_gate_and_cli_dispatch() -> Result<(), Box<dyn std::error::Error>> {
    let busy = IdleResourceGate {
        active_foreground_sessions: 1,
        ..IdleResourceGate::default()
    };
    assert!(busy.check_admitted().is_err());

    let short_idle = IdleResourceGate {
        idle_secs: 10,
        min_idle_secs: 60,
        ..IdleResourceGate::default()
    };
    assert!(short_idle.check_admitted().is_err());

    let low_ram = IdleResourceGate {
        available_ram_mib: 128,
        required_headroom_mib: 512,
        ..IdleResourceGate::default()
    };
    assert!(low_ram.check_admitted().is_err());

    let rules_dir = temp_dir("cli");
    let _ = fs::remove_dir_all(&rules_dir);
    let bin = env!("CARGO_BIN_EXE_srx-dream");

    let denied = Command::new(bin)
        .args([
            "--run-idle",
            "--rules-dir",
            &rules_dir.to_string_lossy(),
            "--active-sessions",
            "1",
        ])
        .output()?;
    assert!(!denied.status.success());

    let ok = Command::new(bin)
        .args([
            "--run-idle",
            "--rules-dir",
            &rules_dir.to_string_lossy(),
            "--json",
        ])
        .output()?;
    assert!(
        ok.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let parsed: serde_json::Value = serde_json::from_slice(&ok.stdout)?;
    assert_eq!(parsed["status"], "persisted");
    let rules = load_local_ast_rules(&rules_dir)?;
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].trust_rank, TrustRank::VerifiedArtifact);

    let _ = fs::remove_dir_all(&rules_dir);
    Ok(())
}

#[test]
fn isolated_persistence_and_two_halves_promotion_delegate_to_srx_policy()
-> Result<(), Box<dyn std::error::Error>> {
    let base = temp_dir("isolated");
    let _ = fs::remove_dir_all(&base);
    let ws = base.join("workspace");
    let inside_rules = ws.join("rules");
    let outside_rules = base.join("state-rules");
    fs::create_dir_all(&inside_rules)?;

    let draft = sample_rule(
        "promoted-no-unwrap",
        LocalRuleState::Draft,
        TrustRank::VerifiedArtifact,
    );
    let bad_receipt = srx_policy::TwoHalvesLivenessReceipt {
        detector_id: "ast/no-unwrap".to_owned(),
        clean_control_digest: [0x11; 32],
        planted_positive_digest: [0x11; 32],
        clean_control_ok: true,
        planted_positive_ok: true,
        bucket_deterministic: true,
    };
    let good_receipt = srx_policy::TwoHalvesLivenessReceipt {
        detector_id: "ast/no-unwrap".to_owned(),
        clean_control_digest: [0x11; 32],
        planted_positive_digest: [0x22; 32],
        clean_control_ok: true,
        planted_positive_ok: true,
        bucket_deterministic: true,
    };

    assert!(matches!(
        persist_local_ast_rule_isolated(&inside_rules, &ws, &draft, DEFAULT_MIN_RULE_TRUST_RANK),
        Err(DreamError::PromptOrSecretLeakDetected(_))
    ));
    assert!(matches!(
        promote_and_persist_local_ast_rule(
            &outside_rules,
            &ws,
            true,
            &[TrustRank::VerifiedArtifact],
            &draft,
            &bad_receipt,
            1_766_318_400_000_000_020,
        ),
        Err(DreamError::PromptOrSecretLeakDetected(_))
    ));

    let (active, dest) = promote_and_persist_local_ast_rule(
        &outside_rules,
        &ws,
        true,
        &[TrustRank::VerifiedArtifact],
        &draft,
        &good_receipt,
        1_766_318_400_000_000_020,
    )?;
    assert_eq!(active.state, LocalRuleState::Active);
    assert!(dest.is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        assert_eq!(fs::metadata(&dest)?.permissions().mode() & 0o777, 0o600);
    }

    let bin = env!("CARGO_BIN_EXE_srx-dream");
    let denied = Command::new(bin)
        .args([
            "--run-idle",
            "--workspace-root",
            &ws.to_string_lossy(),
            "--rules-dir",
            &inside_rules.to_string_lossy(),
        ])
        .output()?;
    assert!(!denied.status.success());

    let mut untrimmed = draft;
    untrimmed.ast_pattern = " fn $NAME() {} ".to_owned();
    assert!(matches!(
        persist_local_ast_rule(&outside_rules, &untrimmed, DEFAULT_MIN_RULE_TRUST_RANK),
        Err(DreamError::PromptOrSecretLeakDetected(_))
    ));

    let _ = fs::remove_dir_all(&base);
    Ok(())
}
