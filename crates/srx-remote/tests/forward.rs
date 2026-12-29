use srx_proto::EgressTier;
use srx_remote::{
    FORWARD_STATE_FILE, ForwardLeaseStore, MIN_FORWARD_PORT, RemoteError, RemoteForwardPolicy,
    RemoteForwardRegistry, RemoteForwardRequest, WildcardHttpsZone,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_fwd_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "srx-fwd-store-{tag}-{}-{n}-{nanos}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn valid_zone(cert_not_after_ns: i64) -> WildcardHttpsZone {
    WildcardHttpsZone {
        base_domain: "preview.example.dev".to_owned(),
        wildcard_cert_san: "*.preview.example.dev".to_owned(),
        cert_sha256: [0x42u8; 32],
        cert_not_after_ns,
    }
}

#[test]
fn ff003_fails_closed_without_valid_wildcard_zone_or_in_airgap() {
    let now = 1_000_000_000i64;
    let req = RemoteForwardRequest {
        host_id: "build-box-1".to_owned(),
        local_port: 3000,
        ttl_secs: Some(600),
        forward_uuid: [0x11u8; 16],
    };

    // Missing wildcard zone disables FF-003.
    let mut no_zone = RemoteForwardRegistry::try_new(
        RemoteForwardPolicy {
            egress_tier: EgressTier::LanVpnMesh,
            wildcard_zone: None,
            max_forwards: 8,
            default_ttl_secs: 600,
        },
        [0x55u8; 32],
    )
    .unwrap_or_else(|e| panic!("try_new: {e}"));
    assert!(!no_zone.is_enabled(now));
    assert!(matches!(
        no_zone.issue_lease(&req, now),
        Err(RemoteError::InvalidInput(_))
    ));

    // AirgapLocal always blocks FF-003 even with a valid wildcard zone.
    let mut airgap = RemoteForwardRegistry::try_new(
        RemoteForwardPolicy {
            egress_tier: EgressTier::AirgapLocal,
            wildcard_zone: Some(valid_zone(now + 10_000_000_000_000)),
            max_forwards: 8,
            default_ttl_secs: 600,
        },
        [0x55u8; 32],
    )
    .unwrap_or_else(|e| panic!("try_new: {e}"));
    assert!(!airgap.is_enabled(now));
    assert!(matches!(
        airgap.issue_lease(&req, now),
        Err(RemoteError::AirgapBlocked(_))
    ));

    // Non-wildcard SAN and expired cert fail closed.
    let mut non_wildcard = valid_zone(now + 10_000_000_000_000);
    non_wildcard.wildcard_cert_san = "app.preview.example.dev".to_owned();
    let mut nw_reg = RemoteForwardRegistry::try_new(
        RemoteForwardPolicy {
            egress_tier: EgressTier::LanVpnMesh,
            wildcard_zone: Some(non_wildcard),
            max_forwards: 8,
            default_ttl_secs: 600,
        },
        [0x55u8; 32],
    )
    .unwrap_or_else(|e| panic!("try_new: {e}"));
    assert!(!nw_reg.is_enabled(now));
    assert!(nw_reg.issue_lease(&req, now).is_err());

    let mut expired_reg = RemoteForwardRegistry::try_new(
        RemoteForwardPolicy {
            egress_tier: EgressTier::LanVpnMesh,
            wildcard_zone: Some(valid_zone(now)),
            max_forwards: 8,
            default_ttl_secs: 600,
        },
        [0x55u8; 32],
    )
    .unwrap_or_else(|e| panic!("try_new: {e}"));
    assert!(!expired_reg.is_enabled(now));
    assert!(expired_reg.issue_lease(&req, now).is_err());
}

#[test]
fn ff003_issues_opaque_unlinkable_leases_with_cookie_auth_cap_and_prune() {
    let now = 5_000_000_000i64;
    let cert_exp = now + 100_000_000_000_000;
    let mut reg = RemoteForwardRegistry::try_new(
        RemoteForwardPolicy {
            egress_tier: EgressTier::LanVpnMesh,
            wildcard_zone: Some(valid_zone(cert_exp)),
            max_forwards: 2,
            default_ttl_secs: 30,
        },
        [0x77u8; 32],
    )
    .unwrap_or_else(|e| panic!("try_new: {e}"));
    assert!(reg.is_enabled(now));

    // Privileged port and zero UUID rejected.
    assert!(
        reg.issue_lease(
            &RemoteForwardRequest {
                host_id: "box-a".to_owned(),
                local_port: MIN_FORWARD_PORT - 1,
                ttl_secs: None,
                forward_uuid: [0x01u8; 16],
            },
            now
        )
        .is_err()
    );
    assert!(
        reg.issue_lease(
            &RemoteForwardRequest {
                host_id: "box-a".to_owned(),
                local_port: 5173,
                ttl_secs: None,
                forward_uuid: [0u8; 16],
            },
            now
        )
        .is_err()
    );

    let l1 = reg
        .issue_lease(
            &RemoteForwardRequest {
                host_id: "feature-branch-host".to_owned(),
                local_port: 5173,
                ttl_secs: Some(10),
                forward_uuid: [0x01u8; 16],
            },
            now,
        )
        .unwrap_or_else(|e| panic!("lease1: {e}"));
    let l2 = reg
        .issue_lease(
            &RemoteForwardRequest {
                host_id: "feature-branch-host".to_owned(),
                local_port: 5173,
                ttl_secs: Some(60),
                forward_uuid: [0x02u8; 16],
            },
            now,
        )
        .unwrap_or_else(|e| panic!("lease2: {e}"));

    assert_ne!(l1.fqdn, l2.fqdn);
    assert_ne!(l1.cookie_token_hex, l2.cookie_token_hex);
    assert!(l1.opaque_label.starts_with("f-") && l1.opaque_label.len() == 26);
    assert!(l1.https_origin.starts_with("https://f-"));
    assert!(
        RemoteForwardRegistry::validate_no_metadata_leak(
            &l1.fqdn,
            &["feature", "branch", "sharbh", "main"],
        )
        .is_ok()
    );
    assert!(
        RemoteForwardRegistry::validate_no_metadata_leak(
            "feature-branch.preview.example.dev",
            &["feature"],
        )
        .is_err()
    );

    // Cookie verification enforces constant-time match and expiry.
    assert!(
        reg.verify_lease_cookie(&l1.fqdn, &l1.cookie_token_hex, now)
            .is_ok()
    );
    assert!(matches!(
        reg.verify_lease_cookie(&l1.fqdn, &l2.cookie_token_hex, now),
        Err(RemoteError::SignatureInvalid(_))
    ));
    assert!(matches!(
        reg.verify_lease_cookie(&l1.fqdn, &l1.cookie_token_hex, now + 10_000_000_000),
        Err(RemoteError::StateExpired)
    ));

    // Capacity cap enforced while both leases are active.
    assert!(
        reg.issue_lease(
            &RemoteForwardRequest {
                host_id: "box-b".to_owned(),
                local_port: 8080,
                ttl_secs: None,
                forward_uuid: [0x03u8; 16],
            },
            now
        )
        .is_err()
    );

    // Expiry pruning frees capacity; revocation removes active lease.
    assert_eq!(reg.prune_expired(now + 11_000_000_000), 1);
    assert_eq!(reg.active_count(), 1);
    assert!(reg.revoke_lease(&l2.forward_uuid));
    assert!(!reg.revoke_lease(&l2.forward_uuid));
    assert_eq!(reg.active_count(), 0);
}

#[test]
fn cli_forward_check_blocks_airgap_and_issues_opaque_https_origin() {
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    let bin = env!("CARGO_BIN_EXE_srx-remote");
    let now_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_nanos()).ok())
        .unwrap_or(1_700_000_000_000_000_000);
    let cert_not_after = (now_ns + 86_400_000_000_000i64).to_string();
    let sha_hex = "ab".repeat(32);

    // Default egress (airgap) must fail closed.
    let airgap = Command::new(bin)
        .args([
            "forward-check",
            "--host-id",
            "devbox-1",
            "--zone",
            "preview.example.com",
            "--cert-san",
            "*.preview.example.com",
            "--cert-sha256",
            &sha_hex,
            "--cert-not-after-ns",
            &cert_not_after,
            "--port",
            "8080",
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn airgap: {e}"));
    assert!(!airgap.status.success());

    // Lan egress succeeds with opaque label and omits cookie_token_hex.
    let ok = Command::new(bin)
        .args([
            "forward-check",
            "--host-id",
            "devbox-1",
            "--zone",
            "preview.example.com",
            "--cert-san",
            "*.preview.example.com",
            "--cert-sha256",
            &sha_hex,
            "--cert-not-after-ns",
            &cert_not_after,
            "--port",
            "8080",
            "--egress",
            "lan",
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn lan: {e}"));
    assert!(
        ok.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let stdout = String::from_utf8_lossy(&ok.stdout);
    assert!(
        !stdout.contains("cookie_token_hex"),
        "stdout leaked cookie: {stdout}"
    );
    let parsed: serde_json::Value =
        serde_json::from_slice(&ok.stdout).unwrap_or_else(|e| panic!("parse json: {e}"));
    assert!(
        parsed["opaque_label"]
            .as_str()
            .unwrap_or("")
            .starts_with("f-")
    );
    assert!(
        parsed["https_origin"]
            .as_str()
            .unwrap_or("")
            .starts_with("https://f-")
    );
}

#[test]
fn forward_lease_store_redacts_cookie_enforces_0600_and_rejects_tampering() {
    let dir = temp_fwd_dir("lib");
    let now = 1_700_000_000_000_000_000i64;
    let mut reg = RemoteForwardRegistry::try_new(
        RemoteForwardPolicy {
            egress_tier: EgressTier::LanVpnMesh,
            wildcard_zone: Some(valid_zone(now + 86_400_000_000_000)),
            max_forwards: 8,
            default_ttl_secs: 600,
        },
        [0x55u8; 32],
    )
    .unwrap_or_else(|e| panic!("registry: {e}"));

    let lease = reg
        .issue_lease(
            &RemoteForwardRequest {
                host_id: "build-box-1".to_owned(),
                local_port: 8080,
                ttl_secs: Some(600),
                forward_uuid: [0x22u8; 16],
            },
            now,
        )
        .unwrap_or_else(|e| panic!("issue: {e}"));

    let mut store = ForwardLeaseStore::default();
    let rec = store
        .record_lease(&lease, now)
        .unwrap_or_else(|e| panic!("record: {e}"));
    store
        .save_state_dir(&dir)
        .unwrap_or_else(|e| panic!("save: {e}"));

    let state_path = dir.join(FORWARD_STATE_FILE);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::symlink_metadata(&state_path)
            .unwrap_or_else(|e| panic!("stat: {e}"))
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "expected 0600 forward store file");
    }

    let disk_raw = std::fs::read_to_string(&state_path).unwrap_or_else(|e| panic!("read: {e}"));
    assert!(
        !disk_raw.contains(&lease.cookie_token_hex),
        "persisted forward store leaked raw cookie_token_hex!"
    );
    assert!(
        disk_raw.contains(&rec.cookie_token_sha256_hex),
        "expected cookie_token_sha256_hex digest on disk"
    );

    let reloaded = ForwardLeaseStore::load_state_dir(&dir)
        .unwrap_or_else(|e| panic!("reload: {e}"));
    assert_eq!(reloaded.active_count(now), 1);
    assert_eq!(reloaded.active_count(lease.expires_ns + 1), 0);

    // Parent traversal rejected.
    let traversal = dir.join("..").join("escape");
    assert!(matches!(
        ForwardLeaseStore::load_state_dir(&traversal),
        Err(RemoteError::InvalidInput(_))
    ));

    // Tampered opaque_label rejected.
    let mut bad_json: serde_json::Value =
        serde_json::from_str(&disk_raw).unwrap_or_else(|e| panic!("parse: {e}"));
    bad_json["leases"][&lease.fqdn]["opaque_label"] = serde_json::json!("bad-label");
    std::fs::write(
        &state_path,
        serde_json::to_vec(&bad_json).unwrap_or_else(|e| panic!("encode: {e}")),
    )
    .unwrap_or_else(|e| panic!("write: {e}"));
    assert!(matches!(
        ForwardLeaseStore::load_state_dir(&dir),
        Err(RemoteError::InvalidInput(_))
    ));

    // Non-HTTPS origin rejected.
    let mut bad_origin: serde_json::Value =
        serde_json::from_str(&disk_raw).unwrap_or_else(|e| panic!("parse2: {e}"));
    bad_origin["leases"][&lease.fqdn]["https_origin"] =
        serde_json::json!(format!("http://{}", lease.fqdn));
    std::fs::write(
        &state_path,
        serde_json::to_vec(&bad_origin).unwrap_or_else(|e| panic!("encode2: {e}")),
    )
    .unwrap_or_else(|e| panic!("write2: {e}"));
    assert!(matches!(
        ForwardLeaseStore::load_state_dir(&dir),
        Err(RemoteError::InvalidInput(_))
    ));

    // Symlink rejected on Unix.
    #[cfg(unix)]
    {
        let target_file = dir.join("real.json");
        std::fs::write(&target_file, b"{}").unwrap_or_else(|e| panic!("write real: {e}"));
        let _ = std::fs::remove_file(&state_path);
        std::os::unix::fs::symlink(&target_file, &state_path)
            .unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(matches!(
            ForwardLeaseStore::load_state_dir(&dir),
            Err(RemoteError::InvalidInput(_))
        ));
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_forward_state_dir_lifecycle_check_list_and_revoke() {
    use std::process::Command;

    let bin = env!("CARGO_BIN_EXE_srx-remote");
    let dir = temp_fwd_dir("cli");
    let dir_str = dir.to_string_lossy().into_owned();
    let future_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .saturating_add(86_400_000_000_000);
    let cert_not_after = i64::try_from(future_ns).unwrap_or(i64::MAX).to_string();
    let sha_hex = "b".repeat(64);

    let check = Command::new(bin)
        .args([
            "forward-check",
            "--host-id",
            "devbox-1",
            "--zone",
            "preview.example.com",
            "--cert-san",
            "*.preview.example.com",
            "--cert-sha256",
            &sha_hex,
            "--cert-not-after-ns",
            &cert_not_after,
            "--port",
            "8080",
            "--egress",
            "lan",
            "--state-dir",
            &dir_str,
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn check: {e}"));
    assert!(
        check.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&check.stderr)
    );
    let cj: serde_json::Value =
        serde_json::from_slice(&check.stdout).unwrap_or_else(|e| panic!("parse check: {e}"));
    assert_eq!(cj["persisted"].as_bool(), Some(true));
    assert_eq!(cj["active_count"].as_u64(), Some(1));
    let uuid_hex = cj["forward_uuid_hex"].as_str().unwrap_or("").to_owned();
    assert_eq!(uuid_hex.len(), 32);

    let list1 = Command::new(bin)
        .args(["forward-list", "--state-dir", &dir_str, "--json"])
        .output()
        .unwrap_or_else(|e| panic!("spawn list1: {e}"));
    assert!(list1.status.success());
    let lj1: serde_json::Value =
        serde_json::from_slice(&list1.stdout).unwrap_or_else(|e| panic!("parse list1: {e}"));
    assert_eq!(lj1["active_count"].as_u64(), Some(1));
    assert!(!String::from_utf8_lossy(&list1.stdout).contains("cookie_token_hex"));

    let revoke1 = Command::new(bin)
        .args([
            "forward-revoke",
            "--state-dir",
            &dir_str,
            "--id",
            &uuid_hex,
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn revoke1: {e}"));
    assert!(revoke1.status.success());
    let rj1: serde_json::Value =
        serde_json::from_slice(&revoke1.stdout).unwrap_or_else(|e| panic!("parse revoke1: {e}"));
    assert_eq!(rj1["revoked"].as_bool(), Some(true));
    assert_eq!(rj1["remaining_count"].as_u64(), Some(0));

    let list2 = Command::new(bin)
        .args(["forward-list", "--state-dir", &dir_str, "--json"])
        .output()
        .unwrap_or_else(|e| panic!("spawn list2: {e}"));
    assert!(list2.status.success());
    let lj2: serde_json::Value =
        serde_json::from_slice(&list2.stdout).unwrap_or_else(|e| panic!("parse list2: {e}"));
    assert_eq!(lj2["active_count"].as_u64(), Some(0));

    let revoke2 = Command::new(bin)
        .args([
            "forward-revoke",
            "--state-dir",
            &dir_str,
            "--id",
            &uuid_hex,
            "--json",
        ])
        .output()
        .unwrap_or_else(|e| panic!("spawn revoke2: {e}"));
    assert!(!revoke2.status.success(), "second revoke must fail closed");

    let _ = std::fs::remove_dir_all(&dir);
}
