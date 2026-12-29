use srx_remote::{
    ENV_SYNC_STATE_FILE, MAX_SYNC_ENV_TOTAL_BYTES, MAX_SYNC_ENV_VALUE_BYTES, MAX_SYNC_ENV_VARS,
    MAX_SYNC_TARGETS, RemoteError, SshEnvSnapshot, SshEnvSyncPlan, SshEnvSyncPolicy,
    TransactionalSshEnvSyncer, diff_env_snapshots, is_forbidden_ssh_env_key,
};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_state_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srx-env-sync-{tag}-{}-{n}-{nanos}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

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

#[test]
fn env_sync_state_dir_persists_0600_and_rejects_tampering_or_symlinks() {
    let dir = temp_state_dir("persist-lib");
    let policy = SshEnvSyncPolicy::with_allowed_keys(["APP_ENV", "LOG_FMT"], true)
        .unwrap_or_else(|e| panic!("policy: {e}"));
    let mut entries = BTreeMap::new();
    entries.insert("APP_ENV".to_owned(), "staging".to_owned());
    entries.insert("LOG_FMT".to_owned(), "json".to_owned());
    let desired =
        SshEnvSnapshot::from_entries(entries, &policy).unwrap_or_else(|e| panic!("desired: {e}"));
    let plan = SshEnvSyncPlan::build("node-p", &SshEnvSnapshot::empty(), &desired, &policy, 100)
        .unwrap_or_else(|e| panic!("plan: {e}"));

    let syncer = TransactionalSshEnvSyncer::new();
    let _ = syncer
        .apply_with_rollback(&plan, &policy)
        .unwrap_or_else(|e| panic!("apply: {e}"));
    syncer
        .save_state_dir(&dir)
        .unwrap_or_else(|e| panic!("save: {e}"));

    let state_path = dir.join(ENV_SYNC_STATE_FILE);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::symlink_metadata(&state_path)
            .unwrap_or_else(|e| panic!("stat: {e}"))
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "expected 0600 state file permissions");
    }

    let reloaded =
        TransactionalSshEnvSyncer::load_state_dir(&dir).unwrap_or_else(|e| panic!("reload: {e}"));
    let (snap, epoch) = reloaded
        .active_snapshot("node-p")
        .unwrap_or_else(|e| panic!("active: {e}"));
    assert_eq!(snap, desired);
    assert_eq!(epoch, 100);

    // Parent traversal rejected.
    let traversal = dir.join("..").join("escape");
    assert!(matches!(
        TransactionalSshEnvSyncer::load_state_dir(&traversal),
        Err(RemoteError::InvalidInput(_))
    ));
    assert!(matches!(
        reloaded.save_state_dir(&traversal),
        Err(RemoteError::InvalidInput(_))
    ));

    // Tampered digest rejected.
    let raw = std::fs::read_to_string(&state_path).unwrap_or_else(|e| panic!("read: {e}"));
    let mut json_val: serde_json::Value =
        serde_json::from_str(&raw).unwrap_or_else(|e| panic!("parse: {e}"));
    json_val["targets"]["node-p"]["snapshot"]["digest_sha256"][0] = serde_json::json!(255u8);
    let tampered_digest = serde_json::to_vec(&json_val).unwrap_or_else(|e| panic!("encode: {e}"));
    std::fs::write(&state_path, tampered_digest).unwrap_or_else(|e| panic!("write: {e}"));
    assert!(matches!(
        TransactionalSshEnvSyncer::load_state_dir(&dir),
        Err(RemoteError::DigestMismatch(_))
    ));

    // Tampered forbidden key (even with valid recomputed digest) rejected.
    let mut bad_entries = BTreeMap::new();
    bad_entries.insert("LD_PRELOAD".to_owned(), "/evil.so".to_owned());
    let mut hasher_input = Vec::new();
    hasher_input.extend_from_slice(b"SRX-SSH-ENV-SNAPSHOT-V1\0");
    hasher_input.extend_from_slice(&(1u64).to_le_bytes());
    let k = b"LD_PRELOAD";
    let v = b"/evil.so";
    hasher_input.extend_from_slice(&(k.len() as u64).to_le_bytes());
    hasher_input.extend_from_slice(k);
    hasher_input.extend_from_slice(&(v.len() as u64).to_le_bytes());
    hasher_input.extend_from_slice(v);
    let mut bad_digest = [0u8; 32];
    use sha2::{Digest, Sha256};
    bad_digest.copy_from_slice(&Sha256::digest(&hasher_input));
    let bad_state = serde_json::json!({
        "schema_version": 1,
        "targets": {
            "node-p": {
                "snapshot": {
                    "entries": bad_entries,
                    "digest_sha256": bad_digest,
                },
                "epoch_ns": 101
            }
        }
    });
    std::fs::write(
        &state_path,
        serde_json::to_vec(&bad_state).unwrap_or_else(|e| panic!("encode bad: {e}")),
    )
    .unwrap_or_else(|e| panic!("write bad: {e}"));
    assert!(matches!(
        TransactionalSshEnvSyncer::load_state_dir(&dir),
        Err(RemoteError::InvalidInput(_))
    ));

    // Symlinked state file rejected on Unix.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        let target_file = dir.join("real.json");
        std::fs::write(&target_file, b"{}").unwrap_or_else(|e| panic!("write real: {e}"));
        let _ = std::fs::remove_file(&state_path);
        std::os::unix::fs::symlink(&target_file, &state_path)
            .unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(matches!(
            TransactionalSshEnvSyncer::load_state_dir(&dir),
            Err(RemoteError::InvalidInput(_))
        ));
        assert!(matches!(
            reloaded.save_state_dir(&dir),
            Err(RemoteError::InvalidInput(_))
        ));

        // Hardlinked state file rejected.
        let _ = std::fs::remove_file(&state_path);
        std::fs::hard_link(&target_file, &state_path).unwrap_or_else(|e| panic!("hard_link: {e}"));
        assert!(matches!(
            TransactionalSshEnvSyncer::load_state_dir(&dir),
            Err(RemoteError::InvalidInput(_))
        ));

        // Group/world-writable state file rejected.
        let _ = std::fs::remove_file(&state_path);
        std::fs::write(&state_path, b"{\"schema_version\":1,\"targets\":{}}")
            .unwrap_or_else(|e| panic!("write writable: {e}"));
        std::fs::set_permissions(&state_path, std::fs::Permissions::from_mode(0o660))
            .unwrap_or_else(|e| panic!("chmod 0660: {e}"));
        assert!(matches!(
            TransactionalSshEnvSyncer::load_state_dir(&dir),
            Err(RemoteError::InvalidInput(_))
        ));

        // Subdirectory in place of state file rejected.
        let _ = std::fs::remove_file(&state_path);
        std::fs::create_dir(&state_path).unwrap_or_else(|e| panic!("mkdir state_path: {e}"));
        assert!(matches!(
            TransactionalSshEnvSyncer::load_state_dir(&dir),
            Err(RemoteError::InvalidInput(_))
        ));
        assert!(matches!(
            reloaded.save_state_dir(&dir),
            Err(RemoteError::InvalidInput(_))
        ));
        let _ = std::fs::remove_dir(&state_path);

        // Group/world-writable state_dir rejected.
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o777))
            .unwrap_or_else(|e| panic!("chmod 0777: {e}"));
        assert!(matches!(
            TransactionalSshEnvSyncer::load_state_dir(&dir),
            Err(RemoteError::InvalidInput(_))
        ));
        assert!(matches!(
            reloaded.save_state_dir(&dir),
            Err(RemoteError::InvalidInput(_))
        ));
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
            .unwrap_or_else(|e| panic!("restore 0700: {e}"));

        // Symlinked state_dir rejected.
        let link_dir = temp_state_dir("persist-link-dir");
        let _ = std::fs::remove_dir_all(&link_dir);
        std::os::unix::fs::symlink(&dir, &link_dir).unwrap_or_else(|e| panic!("symlink dir: {e}"));
        assert!(matches!(
            TransactionalSshEnvSyncer::load_state_dir(&link_dir),
            Err(RemoteError::InvalidInput(_))
        ));
        assert!(matches!(
            reloaded.save_state_dir(&link_dir),
            Err(RemoteError::InvalidInput(_))
        ));
        let _ = std::fs::remove_file(&link_dir);
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_env_sync_state_dir_multi_run_add_diff_update_and_remove() {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_srx-remote");
    let dir = temp_state_dir("persist-cli");
    let dir_str = dir.to_string_lossy().into_owned();

    let run = |args: &[&str]| -> serde_json::Value {
        let out = Command::new(bin)
            .args(args)
            .output()
            .unwrap_or_else(|e| panic!("spawn srx-remote: {e}"));
        assert!(
            out.status.success(),
            "args={args:?} stderr={}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("parse json: {e}"))
    };

    // Run 1: apply APP_ENV=staging
    let r1 = run(&[
        "env-sync",
        "--target",
        "node-1",
        "--state-dir",
        &dir_str,
        "--allow",
        "APP_ENV",
        "--set",
        "APP_ENV=staging",
        "--apply",
        "--json",
    ]);
    assert_eq!(r1["added"].as_u64(), Some(1));
    assert_eq!(r1["updated"].as_u64(), Some(0));
    assert_eq!(r1["removed"].as_u64(), Some(0));
    assert_eq!(r1["persisted"].as_bool(), Some(true));
    let epoch1 = r1["epoch_ns"].as_i64().unwrap_or(0);

    // Run 2: dry-run update APP_ENV=prod (must not alter persisted state)
    let r2 = run(&[
        "env-sync",
        "--target",
        "node-1",
        "--state-dir",
        &dir_str,
        "--allow",
        "APP_ENV",
        "--set",
        "APP_ENV=prod",
        "--json",
    ]);
    assert_eq!(r2["added"].as_u64(), Some(0));
    assert_eq!(r2["updated"].as_u64(), Some(1));
    assert_eq!(r2["removed"].as_u64(), Some(0));
    assert_eq!(r2["persisted"].as_bool(), Some(false));
    assert_eq!(r2["base_digest_hex"], r1["target_digest_hex"]);

    // Run 3: apply APP_ENV=prod + LOG_FMT=json
    let r3 = run(&[
        "env-sync",
        "--target",
        "node-1",
        "--state-dir",
        &dir_str,
        "--allow",
        "APP_ENV",
        "--allow",
        "LOG_FMT",
        "--set",
        "APP_ENV=prod",
        "--set",
        "LOG_FMT=json",
        "--apply",
        "--json",
    ]);
    assert_eq!(r3["added"].as_u64(), Some(1));
    assert_eq!(r3["updated"].as_u64(), Some(1));
    assert_eq!(r3["removed"].as_u64(), Some(0));
    assert_eq!(r3["unchanged"].as_u64(), Some(0));
    assert_eq!(r3["persisted"].as_bool(), Some(true));
    let epoch3 = r3["epoch_ns"].as_i64().unwrap_or(0);
    assert!(epoch3 > epoch1, "expected strictly monotonic epoch");

    // Run 4: apply --allow-remove keeping APP_ENV=prod and dropping LOG_FMT
    let r4 = run(&[
        "env-sync",
        "--target",
        "node-1",
        "--state-dir",
        &dir_str,
        "--allow",
        "APP_ENV",
        "--allow",
        "LOG_FMT",
        "--set",
        "APP_ENV=prod",
        "--allow-remove",
        "--apply",
        "--json",
    ]);
    assert_eq!(r4["added"].as_u64(), Some(0));
    assert_eq!(r4["updated"].as_u64(), Some(0));
    assert_eq!(r4["removed"].as_u64(), Some(1));
    assert_eq!(r4["unchanged"].as_u64(), Some(1));
    assert_eq!(r4["persisted"].as_bool(), Some(true));
    assert!(
        r4["posix_exports"]
            .as_str()
            .unwrap_or("")
            .contains("unset LOG_FMT")
    );

    // env-list prints metadata & keys only, never raw values.
    let list1 = run(&["env-list", "--state-dir", &dir_str, "--json"]);
    assert_eq!(list1["target_count"].as_u64(), Some(1));
    assert_eq!(list1["targets"][0]["target_id"].as_str(), Some("node-1"));
    assert_eq!(
        list1["targets"][0]["keys"],
        serde_json::json!(["APP_ENV"])
    );
    assert!(
        !list1.to_string().contains("prod"),
        "env-list leaked raw env value: {list1}"
    );

    // env-clear removes target and persists empty store.
    let cleared = run(&[
        "env-clear",
        "--state-dir",
        &dir_str,
        "--target",
        "node-1",
        "--json",
    ]);
    assert_eq!(cleared["cleared"].as_bool(), Some(true));
    assert_eq!(cleared["remaining_targets"].as_u64(), Some(0));

    let list2 = run(&["env-list", "--state-dir", &dir_str, "--json"]);
    assert_eq!(list2["target_count"].as_u64(), Some(0));

    let second_clear = Command::new(bin)
        .args([
            "env-clear",
            "--state-dir",
            &dir_str,
            "--target",
            "node-1",
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn second clear: {e}"));
    assert!(
        !second_clear.status.success(),
        "second env-clear must fail closed"
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn env_sync_list_and_clear_target_roundtrip() {
    let dir = temp_state_dir("list-clear-lib");
    let policy = SshEnvSyncPolicy::with_allowed_keys(["APP_ENV"], false)
        .unwrap_or_else(|e| panic!("policy: {e}"));
    let mut entries = BTreeMap::new();
    entries.insert("APP_ENV".to_owned(), "dev".to_owned());
    let desired = SshEnvSnapshot::from_entries(entries, &policy)
        .unwrap_or_else(|e| panic!("desired: {e}"));
    let syncer = TransactionalSshEnvSyncer::new();
    for (id, epoch) in [("alpha", 10), ("beta", 20)] {
        let plan = SshEnvSyncPlan::build(id, &SshEnvSnapshot::empty(), &desired, &policy, epoch)
            .unwrap_or_else(|e| panic!("plan {id}: {e}"));
        let _ = syncer
            .apply_with_rollback(&plan, &policy)
            .unwrap_or_else(|e| panic!("apply {id}: {e}"));
    }
    syncer
        .save_state_dir(&dir)
        .unwrap_or_else(|e| panic!("save: {e}"));

    let listed = syncer
        .list_targets()
        .unwrap_or_else(|e| panic!("list: {e}"));
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].0, "alpha");
    assert_eq!(listed[1].0, "beta");

    assert!(
        syncer
            .clear_target("alpha")
            .unwrap_or_else(|e| panic!("clear alpha: {e}"))
    );
    assert!(
        !syncer
            .clear_target("alpha")
            .unwrap_or_else(|e| panic!("clear alpha again: {e}"))
    );
    syncer
        .save_state_dir(&dir)
        .unwrap_or_else(|e| panic!("resave: {e}"));

    let reloaded = TransactionalSshEnvSyncer::load_state_dir(&dir)
        .unwrap_or_else(|e| panic!("reload: {e}"));
    let remaining = reloaded
        .list_targets()
        .unwrap_or_else(|e| panic!("list remaining: {e}"));
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].0, "beta");
    let _ = std::fs::remove_dir_all(&dir);
}
