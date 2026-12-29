use srx_remote::{
    MAX_SYNC_ENV_TOTAL_BYTES, MAX_SYNC_ENV_VALUE_BYTES, MAX_SYNC_ENV_VARS, MAX_SYNC_TARGETS,
    RemoteError, SshEnvSnapshot, SshEnvSyncPlan, SshEnvSyncPolicy, TransactionalSshEnvSyncer,
    diff_env_snapshots, is_forbidden_ssh_env_key,
};
use std::collections::BTreeMap;

#[test]
fn env_sync_fails_closed_and_blocks_linker_shell_and_secret_keys() {
    let closed = SshEnvSyncPolicy::new_fail_closed();
    let mut entries = BTreeMap::new();
    entries.insert("RUST_LOG".to_owned(), "info".to_owned());
    assert!(matches!(
        SshEnvSnapshot::from_entries(entries, &closed),
        Err(RemoteError::InvalidInput(_))
    ));

    for forbidden in [
        "LD_PRELOAD",
        "DYLD_INSERT_LIBRARIES",
        "BASH_ENV",
        "OPENAI_API_KEY",
        "GITHUB_TOKEN",
        "CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER",
    ] {
        assert!(
            is_forbidden_ssh_env_key(forbidden),
            "expected forbidden: {forbidden}"
        );
        assert!(matches!(
            SshEnvSyncPolicy::with_allowed_keys([forbidden], false),
            Err(RemoteError::InvalidInput(_))
        ));
    }

    let policy = SshEnvSyncPolicy::with_allowed_keys(["RUST_LOG", "APP_MODE"], false)
        .unwrap_or_else(|e| panic!("policy: {e}"));
    let mut bidi = BTreeMap::new();
    bidi.insert("RUST_LOG".to_owned(), "info\u{202E}debug".to_owned());
    assert!(matches!(
        SshEnvSnapshot::from_entries(bidi, &policy),
        Err(RemoteError::InvalidInput(_))
    ));

    let too_many_keys: Vec<String> = (0..=MAX_SYNC_ENV_VARS)
        .map(|i| format!("VAR_{i}"))
        .collect();
    assert!(matches!(
        SshEnvSyncPolicy::with_allowed_keys(too_many_keys, false),
        Err(RemoteError::InvalidInput(_))
    ));

    let big_keys: Vec<String> = (0..20).map(|i| format!("BIG_{i}")).collect();
    let big_policy = SshEnvSyncPolicy::with_allowed_keys(big_keys.clone(), false)
        .unwrap_or_else(|e| panic!("{e}"));
    let mut total_bytes = 0usize;
    let mut big_map = BTreeMap::new();
    for k in big_keys {
        big_map.insert(k.clone(), "x".repeat(MAX_SYNC_ENV_VALUE_BYTES));
        total_bytes += k.len() + MAX_SYNC_ENV_VALUE_BYTES;
        if total_bytes > MAX_SYNC_ENV_TOTAL_BYTES {
            break;
        }
    }
    assert!(matches!(
        SshEnvSnapshot::from_entries(big_map, &big_policy),
        Err(RemoteError::InvalidInput(_))
    ));
}

#[test]
fn env_sync_diff_renders_safe_posix_and_rolls_back_transactional_apply() {
    let policy =
        SshEnvSyncPolicy::with_allowed_keys(["RUST_LOG", "APP_NOTE", "OLD_FLAG", "STAY"], true)
            .unwrap_or_else(|e| panic!("policy: {e}"));
    let mut cur_map = BTreeMap::new();
    cur_map.insert("RUST_LOG".to_owned(), "warn".to_owned());
    cur_map.insert("OLD_FLAG".to_owned(), "1".to_owned());
    cur_map.insert("STAY".to_owned(), "yes".to_owned());
    let current = SshEnvSnapshot::from_entries(cur_map, &policy).unwrap_or_else(|e| panic!("{e}"));

    let mut des_map = BTreeMap::new();
    des_map.insert("RUST_LOG".to_owned(), "info".to_owned());
    des_map.insert("APP_NOTE".to_owned(), "it's $(id) `uname`".to_owned());
    des_map.insert("STAY".to_owned(), "yes".to_owned());
    let desired = SshEnvSnapshot::from_entries(des_map, &policy).unwrap_or_else(|e| panic!("{e}"));

    let diff = diff_env_snapshots(&current, &desired, policy.allow_remove);
    assert_eq!(diff.added.len(), 1);
    assert_eq!(diff.updated.len(), 1);
    assert_eq!(diff.removed, vec!["OLD_FLAG"]);
    assert_eq!(diff.unchanged, 1);

    let empty = SshEnvSnapshot::empty();
    let bootstrap_plan = SshEnvSyncPlan::build("node-1", &empty, &current, &policy, 10)
        .unwrap_or_else(|e| panic!("bootstrap plan: {e}"));
    let syncer = TransactionalSshEnvSyncer::new();
    let applied = syncer
        .apply_with_rollback(&bootstrap_plan, &policy)
        .unwrap_or_else(|e| panic!("bootstrap apply: {e}"));
    assert_eq!(applied, current);

    // Monotonic epoch downgrade rejected.
    let stale_plan = SshEnvSyncPlan::build("node-1", &current, &desired, &policy, 10)
        .unwrap_or_else(|e| panic!("stale plan: {e}"));
    assert!(matches!(
        syncer.apply_with_rollback(&stale_plan, &policy),
        Err(RemoteError::DowngradeRejected { .. })
    ));

    // Optimistic base-digest mismatch rejected.
    let bad_base = SshEnvSyncPlan::build("node-1", &empty, &desired, &policy, 20)
        .unwrap_or_else(|e| panic!("bad base plan: {e}"));
    assert!(matches!(
        syncer.apply_with_rollback(&bad_base, &policy),
        Err(RemoteError::DigestMismatch(_))
    ));

    // Safe POSIX single-quote escaping preserves literal $(id) and backticks.
    let plan = SshEnvSyncPlan::build("node-1", &current, &desired, &policy, 20)
        .unwrap_or_else(|e| panic!("plan: {e}"));
    let rendered = plan
        .render_posix_exports()
        .unwrap_or_else(|e| panic!("render: {e}"));
    assert!(rendered.contains("unset OLD_FLAG"));
    assert!(rendered.contains("export APP_NOTE='it'\\''s $(id) `uname`'"));
    assert!(rendered.contains("export RUST_LOG='info'"));

    // Simulated health-probe failure rolls back cleanly.
    syncer
        .set_probe_should_fail(true)
        .unwrap_or_else(|e| panic!("probe flag: {e}"));
    assert!(matches!(
        syncer.apply_with_rollback(&plan, &policy),
        Err(RemoteError::HealthProbeFailed(_))
    ));
    let (after_fail, epoch_after_fail) = syncer
        .active_snapshot("node-1")
        .unwrap_or_else(|e| panic!("active: {e}"));
    assert_eq!(after_fail, current);
    assert_eq!(epoch_after_fail, 10);

    // Succeeds once probe recovers.
    syncer
        .set_probe_should_fail(false)
        .unwrap_or_else(|e| panic!("probe flag: {e}"));
    let final_snap = syncer
        .apply_with_rollback(&plan, &policy)
        .unwrap_or_else(|e| panic!("final apply: {e}"));
    assert_eq!(final_snap, desired);
}

#[test]
fn env_sync_hardens_forbidden_keys_digests_policy_overlap_and_target_cap() {
    for forbidden in [
        "PATH",
        "SSL_CERT_FILE",
        "GIT_CONFIG_GLOBAL",
        "CARGO_HOME",
        "GITHUB_ACTOR",
    ] {
        assert!(
            is_forbidden_ssh_env_key(forbidden),
            "expected forbidden: {forbidden}"
        );
        assert!(matches!(
            SshEnvSyncPolicy::with_allowed_keys([forbidden], false),
            Err(RemoteError::InvalidInput(_))
        ));
    }

    // Deserialized policy containing a forbidden key fails closed.
    let poisoned_policy = SshEnvSyncPolicy {
        allowed_keys: ["PATH".to_owned()].into_iter().collect(),
        allow_remove: false,
    };
    let empty = SshEnvSnapshot::empty();
    assert!(matches!(
        SshEnvSnapshot::from_entries(BTreeMap::new(), &poisoned_policy),
        Err(RemoteError::InvalidInput(_))
    ));

    // Forged snapshot digest rejected by SshEnvSyncPlan::build.
    let policy = SshEnvSyncPolicy::with_allowed_keys(["RUST_LOG"], true)
        .unwrap_or_else(|e| panic!("policy: {e}"));
    let mut forged = empty.clone();
    forged.digest_sha256[0] ^= 0xff;
    assert!(matches!(
        SshEnvSyncPlan::build("node-2", &forged, &empty, &policy, 1),
        Err(RemoteError::DigestMismatch(_))
    ));

    // Overlapping diff keys rejected on render and apply.
    let mut desired_map = BTreeMap::new();
    desired_map.insert("RUST_LOG".to_owned(), "info".to_owned());
    let desired =
        SshEnvSnapshot::from_entries(desired_map, &policy).unwrap_or_else(|e| panic!("{e}"));
    let mut overlap_plan = SshEnvSyncPlan::build("node-2", &empty, &desired, &policy, 1)
        .unwrap_or_else(|e| panic!("{e}"));
    overlap_plan.diff.removed.push("RUST_LOG".to_owned());
    assert!(matches!(
        overlap_plan.render_posix_exports(),
        Err(RemoteError::InvalidInput(_))
    ));
    let syncer = TransactionalSshEnvSyncer::new();
    assert!(matches!(
        syncer.apply_with_rollback(&overlap_plan, &policy),
        Err(RemoteError::InvalidInput(_))
    ));

    // Failed bootstrap probe does not leak a phantom entry into target state.
    let boot_plan = SshEnvSyncPlan::build("ghost-node", &empty, &desired, &policy, 1)
        .unwrap_or_else(|e| panic!("{e}"));
    syncer
        .set_probe_should_fail(true)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(matches!(
        syncer.apply_with_rollback(&boot_plan, &policy),
        Err(RemoteError::HealthProbeFailed(_))
    ));
    syncer
        .set_probe_should_fail(false)
        .unwrap_or_else(|e| panic!("{e}"));

    // Enforces MAX_SYNC_TARGETS cap (ghost-node did not consume a slot).
    for i in 0..MAX_SYNC_TARGETS {
        let p = SshEnvSyncPlan::build(format!("host-{i}"), &empty, &desired, &policy, 1)
            .unwrap_or_else(|e| panic!("{e}"));
        syncer
            .apply_with_rollback(&p, &policy)
            .unwrap_or_else(|e| panic!("host-{i}: {e}"));
    }
    let overflow = SshEnvSyncPlan::build("host-overflow", &empty, &desired, &policy, 1)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(matches!(
        syncer.apply_with_rollback(&overflow, &policy),
        Err(RemoteError::InvalidInput(_))
    ));
}

#[test]
fn cli_env_sync_renders_posix_and_blocks_forbidden_keys() {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_srx-remote");
    let ok = Command::new(bin)
        .args([
            "env-sync",
            "--target",
            "node-1",
            "--allow",
            "RUST_LOG",
            "--allow",
            "APP_NOTE",
            "--set",
            "RUST_LOG=info",
            "--set",
            "APP_NOTE=it's $(id)",
            "--apply",
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn srx-remote env-sync: {e}"));
    assert!(
        ok.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let parsed: serde_json::Value =
        serde_json::from_slice(&ok.stdout).unwrap_or_else(|e| panic!("parse env-sync json: {e}"));
    assert_eq!(parsed["applied"].as_bool(), Some(true));
    assert_eq!(parsed["added"].as_u64(), Some(2));
    let exports = parsed["posix_exports"].as_str().unwrap_or("");
    assert!(exports.contains("export APP_NOTE='it'\\''s $(id)'"));
    assert!(exports.contains("export RUST_LOG='info'"));

    let forbidden = Command::new(bin)
        .args([
            "env-sync",
            "--target",
            "node-1",
            "--allow",
            "LD_PRELOAD",
            "--set",
            "LD_PRELOAD=/evil.so",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn forbidden: {e}"));
    assert!(!forbidden.status.success());

    let empty_allow = Command::new(bin)
        .args(["env-sync", "--target", "node-1", "--set", "RUST_LOG=info"])
        .output()
        .unwrap_or_else(|e| panic!("spawn empty_allow: {e}"));
    assert!(!empty_allow.status.success());
}
