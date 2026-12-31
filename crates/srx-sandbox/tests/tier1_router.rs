#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Tests for `Tier1DispatchRouter`, pinned CLI validation, CoW writeback, and `DoctorReport` (`ADR-0040`).

use sha2::{Digest, Sha256};
use srx_proto::{EgressTier, SandboxTier, SessionId, SyncModeKind};
use srx_sandbox::{
    AppleContainerSandboxConfig, CertificationBadge, DoctorReport, HostSandboxProbe,
    LocalSandboxProvider, MandrhRpcSandboxConfig, SandboxBackendKind, SandboxError,
    SandboxProvider, SandboxSpec, Tier1DispatchRouter, validate_cow_writeback_paths,
};
use std::collections::BTreeMap;
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

type TestResult = Result<(), Box<dyn std::error::Error>>;

static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

fn unique_tag() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
    format!("{}-{nanos:x}-{seq}", std::process::id())
}

fn bare_probe() -> HostSandboxProbe {
    HostSandboxProbe {
        os: "macos".to_owned(),
        arch: "aarch64".to_owned(),
        kernel_version: Some("25.0.0".to_owned()),
        has_kvm: false,
        landlock_abi: None,
        has_bwrap: false,
        ptrace_scope: None,
        has_cgroup_v2: false,
        has_seatbelt: false,
        macos_major: Some(26),
        has_apple_container: false,
        windows_job_objects: false,
        windows_restricted_tokens: false,
        has_whp: false,
        has_nvx: false,
        can_enforce_airgap_alone: false,
        same_uid_ptrace_isolated: false,
        notes: Vec::new(),
    }
}

fn sha256_hex_lower(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
    }
    out
}

#[test]
fn router_falls_back_honestly_and_fails_closed_on_tier1_or_airgap() {
    let router = Tier1DispatchRouter::new(LocalSandboxProvider::from_probe(bare_probe(), false));
    let caps = router.probe_capabilities();
    assert_eq!(caps.tier, SandboxTier::Tier3WorktreeOnly);
    assert_eq!(caps.backend_kind, SandboxBackendKind::WorktreeOnly);
    assert!(!caps.memory_fork_verified);

    let tier1_spec = SandboxSpec {
        session_id: SessionId([1u8; 16]),
        requested_tier: SandboxTier::Tier1MicroVm,
        egress_tier: EgressTier::InternetRelay,
        worktree_root: ".".to_owned(),
        read_only_mounts: Vec::new(),
        command: vec!["true".to_owned()],
        clean_env: BTreeMap::new(),
        wall_timeout: Duration::from_secs(5),
        memory_limit_bytes: 64 * 1024 * 1024,
        cpu_quota_percent: 100,
        max_pids: 16,
        local_ca_bundle_path: None,
        proxy_listen_addr: None,
        writable_dirs: Vec::new(),
        allow_unix_socket_dir: None,
        inherit_handles: Vec::new(),
        allow_debugger: false,
    };
    assert!(matches!(
        router.spawn(&tier1_spec),
        Err(SandboxError::PlatformMismatch { .. })
    ));

    let airgap_spec = SandboxSpec {
        requested_tier: SandboxTier::Tier2OsSandbox,
        egress_tier: EgressTier::AirgapLocal,
        ..tier1_spec
    };
    assert!(matches!(
        router.spawn(&airgap_spec),
        Err(SandboxError::InsufficientAirgap { .. })
    ));
}

#[test]
fn apple_container_pin_and_cow_writeback_reject_tamper_and_escapes() -> TestResult {
    let dir = std::env::temp_dir().join(format!("srx-t1-pin-{}", unique_tag()));
    fs::create_dir_all(&dir)?;
    let bin = dir.join("container");
    let body = b"mock-container-cli-v1";
    fs::write(&bin, body)?;
    let good_hex = sha256_hex_lower(body);

    let ok_cfg = AppleContainerSandboxConfig {
        binary_path: bin.clone(),
        expected_sha256_hex: good_hex.clone(),
    };
    ok_cfg.verify_pinned_binary()?;

    let bad_cfg = AppleContainerSandboxConfig {
        binary_path: bin.clone(),
        expected_sha256_hex: "00".repeat(32),
    };
    assert!(bad_cfg.verify_pinned_binary().is_err());

    let rel_cfg = AppleContainerSandboxConfig {
        binary_path: "container".into(),
        expected_sha256_hex: good_hex.clone(),
    };
    assert!(rel_cfg.verify_pinned_binary().is_err());

    #[cfg(unix)]
    {
        let link = dir.join("container-link");
        std::os::unix::fs::symlink(&bin, &link)?;
        let link_cfg = AppleContainerSandboxConfig {
            binary_path: link.clone(),
            expected_sha256_hex: good_hex,
        };
        assert!(link_cfg.verify_pinned_binary().is_err());

        let ok_paths = validate_cow_writeback_paths(&dir, &["src/lib.rs"])?;
        assert_eq!(ok_paths.len(), 1);
        assert!(validate_cow_writeback_paths(&dir, &["../escape.rs"]).is_err());
        assert!(validate_cow_writeback_paths(&dir, &["container-link"]).is_err());
    }

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn tier1_rejects_empty_zero_digest_world_writable_and_protected_writeback() -> TestResult {
    let dir = std::env::temp_dir().join(format!("srx-t1-hard-{}", unique_tag()));
    fs::create_dir_all(&dir)?;

    let empty_bin = dir.join("empty-container");
    fs::write(&empty_bin, b"")?;
    let empty_hex = sha256_hex_lower(b"");
    assert!(
        AppleContainerSandboxConfig {
            binary_path: empty_bin,
            expected_sha256_hex: empty_hex,
        }
        .verify_pinned_binary()
        .is_err()
    );

    let bin = dir.join("container");
    let body = b"mock-container-cli-v2";
    fs::write(&bin, body)?;
    assert!(
        AppleContainerSandboxConfig {
            binary_path: bin.clone(),
            expected_sha256_hex: "00".repeat(32),
        }
        .verify_pinned_binary()
        .is_err()
    );

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o666))?;
        assert!(
            AppleContainerSandboxConfig {
                binary_path: bin,
                expected_sha256_hex: sha256_hex_lower(body),
            }
            .verify_pinned_binary()
            .is_err()
        );
    }

    for bad in [
        ".",
        ".git/config",
        ".git/hooks/pre-commit",
        ".githooks/pre-commit",
        ".srx/config.toml",
        "src\\lib.rs",
        " src/lib.rs",
    ] {
        assert!(
            validate_cow_writeback_paths(&dir, &[bad]).is_err(),
            "expected writeback rejection for {bad:?}"
        );
    }
    assert!(validate_cow_writeback_paths(&dir, &["src/a.rs", "src/a.rs"]).is_err());

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[cfg(unix)]
#[test]
fn mandrh_rpc_router_checks_0600_socket_and_memory_fork_flag() -> TestResult {
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixListener;

    let seq = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::path::PathBuf::from(format!("/tmp/srx-t1-{}-{seq}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let sock = dir.join("h.sock");
    let _listener = UnixListener::bind(&sock)?;

    // Mode 0644 fails closed and router stays on local tier.
    fs::set_permissions(&sock, fs::Permissions::from_mode(0o644))?;
    let router_bad =
        Tier1DispatchRouter::new(LocalSandboxProvider::from_probe(bare_probe(), false))
            .with_mandrh(MandrhRpcSandboxConfig {
                socket_path: sock.clone(),
                prng_reseed_verified: true,
            });
    assert_eq!(
        router_bad.probe_capabilities().backend_kind,
        SandboxBackendKind::WorktreeOnly
    );

    // Mode 0600 passes peer-UID verification and propagates prng_reseed_verified.
    fs::set_permissions(&sock, fs::Permissions::from_mode(0o600))?;
    let router_ok = Tier1DispatchRouter::new(LocalSandboxProvider::from_probe(bare_probe(), false))
        .with_mandrh(MandrhRpcSandboxConfig {
            socket_path: sock,
            prng_reseed_verified: true,
        });
    let caps = router_ok.probe_capabilities();
    assert_eq!(caps.tier, SandboxTier::Tier1MicroVm);
    assert_eq!(caps.backend_kind, SandboxBackendKind::MandrhFirecracker);
    assert!(caps.memory_fork_verified);

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn doctor_report_round_trips_new_fields_and_accepts_legacy_json() -> TestResult {
    let report = LocalSandboxProvider::from_probe(bare_probe(), false).doctor_report();
    assert_eq!(report.sync_mode, SyncModeKind::LocalSolo);
    assert_eq!(report.certification, CertificationBadge::SoftwareOracle);
    assert!(!report.sandbox.is_empty());
    let json = serde_json::to_string(&report)?;
    let decoded: DoctorReport = serde_json::from_str(&json)?;
    assert_eq!(decoded, report);

    let legacy = serde_json::json!({
        "os": "macos",
        "arch": "aarch64",
        "kernel_version": null,
        "backend_id": "worktree-only",
        "recommended_tier": SandboxTier::Tier3WorktreeOnly as u8,
        "egress_enforcement": "None",
        "can_enforce_airgap_alone": false,
        "same_uid_ptrace_isolated": false,
        "has_kvm": false,
        "landlock_abi": null,
        "has_bwrap": false,
        "has_seatbelt": false,
        "has_apple_container": false,
        "windows_job_objects": false,
        "cedar_schema_valid": true,
        "kdf_min_memory_kib": 65536,
        "notes": []
    });
    let parsed: DoctorReport = serde_json::from_value(legacy)?;
    assert_eq!(parsed.sync_mode, SyncModeKind::LocalSolo);
    assert_eq!(parsed.certification, CertificationBadge::SoftwareOracle);
    Ok(())
}
