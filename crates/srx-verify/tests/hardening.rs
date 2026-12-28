#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

use srx_proto::{
    AssuranceRank, Bucket, ChangeId, ContentDigest, Disposition, EvidenceTier, Oid, ProtoVersion,
    RepoHashAlgo, Sha384Digest, Verdict, VerificationEnvelope, VerificationStatus, VerifyLane,
};
use srx_verify::{
    CacheKey, FailureAttribution, MAX_VERIFY_CACHE_ENTRIES, SqliteVerifyCache, VerifyError,
    VerifyReport,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use uuid::Uuid;

fn make_temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("srx-vh-{label}-{}", Uuid::now_v7()));
    if let Err(e) = std::fs::create_dir_all(&dir) {
        panic!("create temp dir failed: {e}");
    }
    dir
}

fn path_str(path: &Path) -> &str {
    match path.to_str() {
        Some(s) => s,
        None => panic!("temp path must be valid UTF-8"),
    }
}

fn sample_cacheable_report(seed: u8, recorded_ns: i64) -> VerifyReport {
    let tree = Sha384Digest([seed; 48]);
    VerifyReport {
        envelope: VerificationEnvelope {
            schema_version: ProtoVersion::CURRENT,
            envelope_id: [seed; 16],
            change_id: ChangeId([seed; 16]),
            tree_oid: Oid {
                algo: RepoHashAlgo::Sha256,
                bytes: [seed; 32],
            },
            pre_tree_sha384: tree,
            post_tree_sha384: tree,
            bucket: Bucket::Deterministic,
            tier: EvidenceTier::BoundedProof,
            status: VerificationStatus::Verified,
            verdict: Verdict::Pass,
            verifier_id: "srx-verify".to_owned(),
            tool_version: "0.0.1".to_owned(),
            eval_utc: "2026-12-21T00:00:00Z".to_owned(),
            duration_ms: 1,
            evidence_digest: ContentDigest([seed; 32]),
            read_only_verified: true,
            summary: "ok".to_owned(),
        },
        lane: VerifyLane::Lane0,
        assurance_rank: AssuranceRank::ScopedExecutedClean,
        disposition: Disposition::ShipEligible,
        attribution: FailureAttribution::NotApplicable,
        cache_key: CacheKey {
            tree_sha384: tree,
            tool_id: "srx-verify-test".to_owned(),
            tool_version: "0.0.1".to_owned(),
            rule_pack_sha256: [0u8; 32],
            lane_config_sha256: [0u8; 32],
        },
        recorded_ns,
        replay_tokens: Vec::new(),
        findings: Vec::new(),
        metadata: BTreeMap::new(),
    }
}

#[test]
fn sqlite_verify_cache_open_read_only_sidecar_permissions_stats_and_clear() {
    let dir = make_temp_dir("cache");

    // open_read_only on missing file fails and does not create it.
    let missing = dir.join("missing.db");
    assert!(matches!(
        SqliteVerifyCache::open_read_only(&missing),
        Err(VerifyError::Io(_))
    ));
    assert!(!missing.exists());

    // open_read_only rejects an uninitialized SQLite DB missing verify_cache table.
    let uninit = dir.join("uninit.db");
    match rusqlite::Connection::open(&uninit) {
        Ok(conn) => {
            if let Err(e) = conn.execute_batch("CREATE TABLE other (id INTEGER);") {
                panic!("init junk table: {e}");
            }
        }
        Err(e) => panic!("open uninit db: {e}"),
    }
    assert!(matches!(
        SqliteVerifyCache::open_read_only(&uninit),
        Err(VerifyError::InvalidInput(_))
    ));

    // open enforces 0600 permissions, persists rows, reports stats, and clears.
    let db = dir.join("verify.db");
    let cache = match SqliteVerifyCache::open(&db) {
        Ok(c) => c,
        Err(e) => panic!("open verify cache: {e}"),
    };
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta = match std::fs::symlink_metadata(&db) {
            Ok(m) => m,
            Err(e) => panic!("stat verify db: {e}"),
        };
        assert_eq!(meta.permissions().mode() & 0o077, 0);
    }

    let r1 = sample_cacheable_report(1, 100);
    let r2 = sample_cacheable_report(2, 200);
    assert_eq!(cache.insert(&r1, 100), Ok(true));
    assert_eq!(cache.insert(&r2, 200), Ok(true));
    let _ = cache.get(&r1.cache_key, 350);

    let stats = match cache.stats() {
        Ok(s) => s,
        Err(e) => panic!("stats: {e}"),
    };
    assert_eq!(stats.entries, 2);
    assert_eq!(stats.capacity, MAX_VERIFY_CACHE_ENTRIES as u64);
    assert_eq!(stats.oldest_created_ns, Some(100));
    assert_eq!(stats.newest_hit_ns, Some(350));
    drop(cache);

    let ro = match SqliteVerifyCache::open_read_only(&db) {
        Ok(c) => c,
        Err(e) => panic!("open_read_only valid: {e}"),
    };
    let ro_stats = match ro.stats() {
        Ok(s) => s,
        Err(e) => panic!("ro stats: {e}"),
    };
    assert_eq!(ro_stats.entries, 2);
    drop(ro);

    // Reject symlink DB and symlink -wal sidecar.
    #[cfg(unix)]
    {
        let link_db = dir.join("link.db");
        if let Err(e) = std::os::unix::fs::symlink(&db, &link_db) {
            panic!("symlink db: {e}");
        }
        assert!(matches!(
            SqliteVerifyCache::open(&link_db),
            Err(VerifyError::SandboxViolation(_))
        ));
        assert!(matches!(
            SqliteVerifyCache::open_read_only(&link_db),
            Err(VerifyError::SandboxViolation(_))
        ));

        let wal_target = dir.join("wal-target");
        if let Err(e) = std::fs::write(&wal_target, b"x") {
            panic!("write wal target: {e}");
        }
        let wal_db = dir.join("wal-test.db");
        let wal_cache = match SqliteVerifyCache::open(&wal_db) {
            Ok(c) => c,
            Err(e) => panic!("open wal db: {e}"),
        };
        drop(wal_cache);
        let wal_link = dir.join("wal-test.db-wal");
        let _ = std::fs::remove_file(&wal_link);
        if let Err(e) = std::os::unix::fs::symlink(&wal_target, &wal_link) {
            panic!("symlink wal: {e}");
        }
        assert!(matches!(
            SqliteVerifyCache::open(&wal_db),
            Err(VerifyError::SandboxViolation(_))
        ));
        assert!(matches!(
            SqliteVerifyCache::open_read_only(&wal_db),
            Err(VerifyError::SandboxViolation(_))
        ));
    }

    let rw = match SqliteVerifyCache::open(&db) {
        Ok(c) => c,
        Err(e) => panic!("reopen db for clear: {e}"),
    };
    assert_eq!(rw.clear(), Ok(2));
    assert_eq!(rw.count(), Ok(0));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_rejects_duplicate_flags_invalid_utc_symlink_deferred_symlink_emit_and_path_cap() {
    let bin = env!("CARGO_BIN_EXE_srx-verify");
    let dir = make_temp_dir("flags");
    if let Err(e) = std::fs::write(dir.join("main.rs"), b"fn main() {}\n") {
        panic!("write main.rs: {e}");
    }

    // Duplicate single-value flags fail non-zero.
    for argv in [
        vec!["run", "--workspace", "a", "--workspace", "b"],
        vec!["sarif", "--file", "a", "--file", "b", "--root", "."],
        vec!["sbom", "--symbols", "a", "--symbols", "b"],
        vec!["cedar-proof", "--cvc5", "a", "--cvc5", "b"],
    ] {
        let out = match Command::new(bin).args(&argv).output() {
            Ok(o) => o,
            Err(e) => panic!("spawn {:?}: {e}", argv),
        };
        assert!(!out.status.success(), "expected failure for {:?}", argv);
    }

    // Invalid --eval-utc fails closed even with no Markdown files.
    let bad_utc = match Command::new(bin)
        .args([
            "run",
            "--workspace",
            path_str(&dir),
            "--path",
            "main.rs",
            "--eval-utc",
            "not-a-date",
        ])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("bad utc spawn: {e}"),
    };
    assert!(!bad_utc.status.success());
    assert!(String::from_utf8_lossy(&bad_utc.stderr).contains("RFC 3339"));

    // 257 explicit --path arguments exceed MAX_CLI_FILES.
    let mut many_args = vec![
        "run".to_owned(),
        "--workspace".to_owned(),
        path_str(&dir).to_owned(),
    ];
    for idx in 0..257 {
        many_args.push("--path".to_owned());
        many_args.push(format!("f{idx}.txt"));
    }
    let cap_out = match Command::new(bin).args(&many_args).output() {
        Ok(o) => o,
        Err(e) => panic!("path cap spawn: {e}"),
    };
    assert!(!cap_out.status.success());
    assert!(String::from_utf8_lossy(&cap_out.stderr).contains("maximum"));

    #[cfg(unix)]
    {
        // Symlinked DEFERRED.md inside workspace fails closed.
        let ext_def = dir.join("outside.md");
        if let Err(e) = std::fs::write(&ext_def, b"| DEF-001 | x | | open |\n") {
            panic!("write outside.md: {e}");
        }
        let ws_def = make_temp_dir("wsdef");
        if let Err(e) = std::fs::write(ws_def.join("main.rs"), b"fn main() {}\n") {
            panic!("write wsdef main.rs: {e}");
        }
        if let Err(e) = std::os::unix::fs::symlink(&ext_def, ws_def.join("DEFERRED.md")) {
            panic!("symlink DEFERRED.md: {e}");
        }
        let sym_def_out = match Command::new(bin)
            .args(["run", "--workspace", path_str(&ws_def), "--path", "main.rs"])
            .output()
        {
            Ok(o) => o,
            Err(e) => panic!("sym deferred spawn: {e}"),
        };
        assert!(!sym_def_out.status.success());
        let _ = std::fs::remove_dir_all(&ws_def);

        // Symlinked --emit-smt2 target fails closed without modifying target.
        let target = dir.join("keep.smt2");
        if let Err(e) = std::fs::write(&target, b"ORIGINAL") {
            panic!("write target: {e}");
        }
        let link = dir.join("out.smt2");
        if let Err(e) = std::os::unix::fs::symlink(&target, &link) {
            panic!("symlink emit: {e}");
        }
        let sym_emit_out = match Command::new(bin)
            .args(["cedar-proof", "--emit-smt2", path_str(&link)])
            .output()
        {
            Ok(o) => o,
            Err(e) => panic!("sym emit spawn: {e}"),
        };
        assert!(!sym_emit_out.status.success());
        let kept = match std::fs::read(&target) {
            Ok(b) => b,
            Err(e) => panic!("read target: {e}"),
        };
        assert_eq!(kept, b"ORIGINAL");
    }

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_cache_read_only_status_and_clear_lifecycle() {
    let bin = env!("CARGO_BIN_EXE_srx-verify");
    let dir = make_temp_dir("cache-cli");
    let missing = dir.join("missing.db");
    let db = dir.join("verify.db");
    if let Err(e) = std::fs::write(dir.join("notes.md"), b"# Title\n\nKeep sentences short.\n") {
        panic!("write notes.md: {e}");
    }

    // cache and cache --clear on missing DB fail and never create the file.
    let miss = match Command::new(bin)
        .args(["cache", "--db", path_str(&missing)])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("cache missing spawn: {e}"),
    };
    assert!(!miss.status.success());
    assert!(!missing.exists());

    let miss_clr = match Command::new(bin)
        .args(["cache", "--db", path_str(&missing), "--clear"])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("cache missing clear spawn: {e}"),
    };
    assert!(!miss_clr.status.success());
    assert!(!missing.exists());

    // Populate cache via run.
    let run1 = match Command::new(bin)
        .args([
            "run",
            "--workspace",
            path_str(&dir),
            "--path",
            "notes.md",
            "--cache-db",
            path_str(&db),
            "--eval-utc",
            "2026-12-21T00:00:00Z",
            "--json",
        ])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("run1 spawn: {e}"),
    };
    assert!(run1.status.success());

    let st1 = match Command::new(bin)
        .args(["cache", "--db", path_str(&db), "--json"])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("cache stats1 spawn: {e}"),
    };
    assert!(st1.status.success());
    let j1: serde_json::Value = match serde_json::from_slice(&st1.stdout) {
        Ok(v) => v,
        Err(e) => panic!("parse cache stats1 json: {e}"),
    };
    assert_eq!(j1["entries"], 1);
    assert_eq!(j1["capacity"], MAX_VERIFY_CACHE_ENTRIES);

    let clr = match Command::new(bin)
        .args(["cache", "--db", path_str(&db), "--clear", "--json"])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("cache clear spawn: {e}"),
    };
    assert!(clr.status.success());
    let jc: serde_json::Value = match serde_json::from_slice(&clr.stdout) {
        Ok(v) => v,
        Err(e) => panic!("parse cache clear json: {e}"),
    };
    assert_eq!(jc["cleared"], 1);
    assert_eq!(jc["entries"], 0);

    let st2 = match Command::new(bin)
        .args(["cache", "--db", path_str(&db), "--json"])
        .output()
    {
        Ok(o) => o,
        Err(e) => panic!("cache stats2 spawn: {e}"),
    };
    assert!(st2.status.success());
    let j2: serde_json::Value = match serde_json::from_slice(&st2.stdout) {
        Ok(v) => v,
        Err(e) => panic!("parse cache stats2 json: {e}"),
    };
    assert_eq!(j2["entries"], 0);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cedar_smt_pin_and_extra_args_hardening() {
    use srx_policy::CEDAR_BASELINE_POLICIES_SRC;
    use srx_verify::{
        Cvc5BinaryPin, Cvc5RunnerConfig, run_cvc5_formal_proof, verify_cvc5_binary_pin,
    };

    let zero_hex = "0".repeat(64);
    for bad in ["-evil", "/tmp/a\u{202E}b", "/tmp/a/../b"] {
        assert!(
            verify_cvc5_binary_pin(&Cvc5BinaryPin {
                binary_path: PathBuf::from(bad),
                expected_sha256_hex: zero_hex.clone(),
            })
            .is_err(),
            "expected pin reject for {bad:?}"
        );
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let dir = make_temp_dir("cvc5-mode");
        let bin = dir.join("cvc5");
        if let Err(e) = std::fs::write(&bin, b"#!/bin/sh\n") {
            panic!("write fake cvc5: {e}");
        }
        if let Err(e) = std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o775)) {
            panic!("chmod 0775: {e}");
        }
        assert!(
            verify_cvc5_binary_pin(&Cvc5BinaryPin {
                binary_path: bin,
                expected_sha256_hex: zero_hex,
            })
            .is_err()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    for bad_arg in ["--dump-proofs-file", "--out", "--output=/tmp/pwn", "-o", ""] {
        let cfg = Cvc5RunnerConfig {
            pin: None,
            timeout_ms: 1_000,
            extra_args: vec![bad_arg.to_owned()],
        };
        let res = run_cvc5_formal_proof(
            &cfg,
            CEDAR_BASELINE_POLICIES_SRC,
            ChangeId([1u8; 16]),
            Oid {
                algo: RepoHashAlgo::Sha256,
                bytes: [1u8; 32],
            },
            Sha384Digest([1u8; 48]),
            "2026-12-23T00:00:00Z",
            1,
        );
        assert!(res.is_err(), "expected extra_args reject for {bad_arg:?}");
    }
}

#[test]
fn dsse_rejects_separator_evasion_and_bidi_metadata() {
    use ed25519_dalek::SigningKey;
    use srx_verify::{TrustRoot, TrustRootSigner, export_offline_proof_bundle};

    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let trust = TrustRoot {
        version: 1,
        quorum_m: 1,
        signers: vec![TrustRootSigner {
            key_id: "k1".to_owned(),
            principal_nfc: "maintainer".to_owned(),
            public_key_bytes: sk.verifying_key().to_bytes().to_vec(),
        }],
        revoked_key_ids: std::collections::BTreeSet::new(),
        not_before_ns: 0,
        expires_ns: i64::MAX,
    };

    for bad_key in [
        "api-key",
        "private.key",
        "auth-token",
        "API KEY",
        "x\u{202E}y",
    ] {
        let mut report = sample_cacheable_report(9, 100);
        report
            .metadata
            .insert(bad_key.to_owned(), "harmless".to_owned());
        let res = export_offline_proof_bundle(
            &report,
            "srx",
            [9u8; 32],
            "nonce-1",
            trust.clone(),
            &[("k1", &sk)],
        );
        assert!(
            res.is_err(),
            "expected DSSE metadata reject for {bad_key:?}"
        );
    }

    let report = sample_cacheable_report(10, 100);
    assert!(
        export_offline_proof_bundle(
            &report,
            "srx\u{202E}exe",
            [10u8; 32],
            "nonce-2",
            trust,
            &[("k1", &sk)],
        )
        .is_err()
    );
}

#[test]
fn sbom_rejects_oversized_metadata_and_purl_injection() {
    use srx_verify::parse_cargo_metadata_components;
    use srx_verify::sbom::MAX_CARGO_METADATA_BYTES;

    let huge = vec![b' '; MAX_CARGO_METADATA_BYTES + 1];
    assert!(parse_cargo_metadata_components(&huge).is_err());

    for bad_name in ["foo@bar", "foo/bar", "foo#frag", "foo\u{202E}bar"] {
        let json = format!(
            "{{\"packages\":[{{\"name\":\"{bad_name}\",\"version\":\"0.1.0\",\"license\":\"MIT\"}}]}}"
        );
        assert!(
            parse_cargo_metadata_components(json.as_bytes()).is_err(),
            "expected PURL reject for {bad_name:?}"
        );
    }
}

fn weak_ed25519_identity_bytes() -> [u8; 32] {
    let mut bytes = [0u8; 32];
    bytes[0] = 1;
    let vk = match ed25519_dalek::VerifyingKey::from_bytes(&bytes) {
        Ok(k) => k,
        Err(e) => panic!("identity point must decode as curve point: {e}"),
    };
    assert!(vk.is_weak(), "expected small-order weak Ed25519 key");
    bytes
}

#[test]
fn weak_ed25519_keys_are_rejected_across_verifiers() {
    use srx_policy::CedarPolicyEngine;
    use srx_verify::{
        COMPSIG_MLDSA65_ED25519_LABEL, DsseEnvelope, DsseSignature, HybridManifestArtifact,
        HybridReleaseManifest, HybridSignerKey, IN_TOTO_DSSE_PAYLOAD_TYPE, MLDSA65_SIG_BYTES,
        MLDSA65_VK_BYTES, MlDsa65Verifier, NonceReplayStore, OFFLINE_BUNDLE_SCHEMA_VERSION,
        OID_MLDSA65_ED25519_SHA512, OfflineProofBundle, PQC_RELEASE_MANIFEST_SCHEMA_V1,
        ReleaseArtifactDigest, SupplyChainError, SuppressionActor, SuppressionEvent, TrustRoot,
        TrustRootSigner, encode_base64, evaluate_suppression_event, verify_hybrid_release_manifest,
        verify_offline_proof_bundle, verify_release_attestation_bundle_json,
    };
    use std::collections::BTreeSet;

    struct AlwaysOkMlDsa;
    impl MlDsa65Verifier for AlwaysOkMlDsa {
        fn verify_mldsa65(
            &self,
            _vk: &[u8; MLDSA65_VK_BYTES],
            _msg: &[u8],
            _ctx: &[u8],
            _sig: &[u8; MLDSA65_SIG_BYTES],
        ) -> bool {
            true
        }
    }

    let weak_pk = weak_ed25519_identity_bytes();
    let weak_trust = TrustRoot {
        version: 1,
        not_before_ns: 0,
        expires_ns: i64::MAX,
        quorum_m: 1,
        signers: vec![TrustRootSigner {
            key_id: "weak-k1".to_owned(),
            principal_nfc: "maintainer".to_owned(),
            public_key_bytes: weak_pk.to_vec(),
        }],
        revoked_key_ids: BTreeSet::new(),
    };

    // DSSE offline proof bundle verifier rejects weak small-order Ed25519 key.
    let bundle = OfflineProofBundle {
        schema_version: OFFLINE_BUNDLE_SCHEMA_VERSION,
        trust_root: weak_trust.clone(),
        envelope: DsseEnvelope {
            payload_type: IN_TOTO_DSSE_PAYLOAD_TYPE.to_owned(),
            payload: encode_base64(b"{}"),
            signatures: vec![DsseSignature {
                keyid: "weak-k1".to_owned(),
                sig: encode_base64(&[1u8; 64]),
            }],
        },
        offline_only: true,
    };
    let mut replay = NonceReplayStore::new(16);
    assert!(matches!(
        verify_offline_proof_bundle(&bundle, [0u8; 32], 1, 100, true, false, &mut replay),
        Err(SupplyChainError::SignatureInvalid(ref msg)) if msg.contains("weak ed25519")
    ));

    // Release attestation DSSE bundle verifier rejects weak small-order Ed25519 key.
    let bundle_json = match serde_json::to_vec(&bundle) {
        Ok(j) => j,
        Err(e) => panic!("serialize bundle: {e}"),
    };
    let expected_art = ReleaseArtifactDigest {
        name: "srx".to_owned(),
        sha256_hex: "00".repeat(32),
    };
    assert!(matches!(
        verify_release_attestation_bundle_json(
            &bundle_json,
            &"00".repeat(32),
            &[expected_art],
            &mut replay,
            100,
        ),
        Err(SupplyChainError::SignatureInvalid(ref msg)) if msg.contains("weak ed25519")
    ));

    // Hybrid PQC release manifest verifier rejects weak small-order Ed25519 key.
    let manifest = HybridReleaseManifest {
        schema_version: PQC_RELEASE_MANIFEST_SCHEMA_V1.to_owned(),
        release_version: "0.0.1".to_owned(),
        composite_oid: OID_MLDSA65_ED25519_SHA512.to_owned(),
        composite_label: COMPSIG_MLDSA65_ED25519_LABEL.to_owned(),
        min_envelope_version: 2,
        eval_utc: "2026-12-21T08:00:00Z".to_owned(),
        nonce: "weak-pqc-nonce-1".to_owned(),
        context: "srx-release-v1".to_owned(),
        key_id: "weak-k1".to_owned(),
        artifacts: vec![HybridManifestArtifact {
            rel_path: "bin/srx".to_owned(),
            sha256: [1u8; 32],
            sha384: Sha384Digest([2u8; 48]),
            size_bytes: 128,
        }],
        ed25519_sig_b64: encode_base64(&[1u8; 64]),
        mldsa65_sig_b64: encode_base64(&[1u8; MLDSA65_SIG_BYTES]),
        slh_dsa: None,
    };
    let hybrid_key = HybridSignerKey {
        key_id: "weak-k1".to_owned(),
        ed25519_vk: weak_pk,
        mldsa65_vk: vec![1u8; MLDSA65_VK_BYTES],
        slh_dsa_vk: None,
    };
    assert!(matches!(
        verify_hybrid_release_manifest(
            &manifest,
            &hybrid_key,
            "0.0.1",
            100,
            &weak_trust,
            1,
            false,
            &AlwaysOkMlDsa,
            None,
            &mut replay,
        ),
        Err(SupplyChainError::SignatureInvalid(ref msg)) if msg.contains("weak Ed25519")
    ));

    // Suppression event verifier rejects weak small-order Ed25519 key.
    let cedar = match CedarPolicyEngine::new(weak_pk) {
        Ok(c) => c,
        Err(e) => panic!("init cedar: {e}"),
    };
    let event = SuppressionEvent {
        waiver_id: "w-weak".to_owned(),
        rule_id: "SEC-001".to_owned(),
        path_glob: "src/*.rs".to_owned(),
        target_digest: [3u8; 32],
        repo_hash_algo: RepoHashAlgo::Sha256,
        commit_oid_hex: None,
        actor: SuppressionActor::Human,
        signer_key_id: "weak-k1".to_owned(),
        expires_ns: 5_000,
        reason: "weak key check".to_owned(),
        signature: [1u8; 64],
    };
    let verdict = evaluate_suppression_event(&event, 100, &weak_trust, 1, &cedar);
    assert!(!verdict.suppressed);
    assert_eq!(verdict.disposition, Disposition::Block);
    assert_eq!(
        verdict.denied_reason.as_deref(),
        Some("WeakSignerPublicKey")
    );
}

#[test]
fn adr0034_invisible_and_untrimmed_inputs_are_rejected_in_verify() {
    use ed25519_dalek::SigningKey;
    use srx_sys::ConfinedDir;
    use srx_verify::{
        AdvisoryStore, Cvc5BinaryPin, DiffScopeCeiling, SqliteNonceReplayStore, TrustRoot,
        TrustRootSigner, evaluate_diff_scope, export_offline_proof_bundle, ingest_sarif_bytes,
        verify_cvc5_binary_pin, verify_trust_root,
    };
    use std::collections::BTreeSet;

    let bad_chars = ['\u{3164}', '\u{FFF9}', '\u{E0001}'];
    let sk = SigningKey::from_bytes(&[7u8; 32]);
    let pk = sk.verifying_key().to_bytes().to_vec();
    let dir = make_temp_dir("adr0034");
    let confined = match ConfinedDir::open(&dir) {
        Ok(d) => d,
        Err(e) => panic!("open confined dir: {e}"),
    };

    let ceiling = DiffScopeCeiling {
        max_files: 10,
        max_changed_lines: 500,
        forbidden_globs: vec!["**/*.key".to_owned()],
        protected_paths: vec![".git/config".to_owned()],
    };
    let report = sample_cacheable_report(11, 100);

    for ch in bad_chars {
        let s = format!("src/{ch}lib.rs");
        let scope = evaluate_diff_scope(&ceiling, std::slice::from_ref(&s), 1, 100);
        assert_eq!(scope.disposition, Disposition::Block);

        let root = TrustRoot {
            version: 1,
            not_before_ns: 0,
            expires_ns: 1_000,
            quorum_m: 1,
            signers: vec![TrustRootSigner {
                key_id: format!("k{ch}1"),
                principal_nfc: "maintainer".to_owned(),
                public_key_bytes: pk.clone(),
            }],
            revoked_key_ids: BTreeSet::new(),
        };
        assert!(verify_trust_root(&root, 1, 100, &[format!("k{ch}1")]).is_err());

        let clean_root = TrustRoot {
            version: 1,
            not_before_ns: 0,
            expires_ns: 1_000,
            quorum_m: 1,
            signers: vec![TrustRootSigner {
                key_id: "k1".to_owned(),
                principal_nfc: "maintainer".to_owned(),
                public_key_bytes: pk.clone(),
            }],
            revoked_key_ids: BTreeSet::new(),
        };
        assert!(
            export_offline_proof_bundle(
                &report,
                &format!("srx{ch}bin"),
                [1u8; 32],
                "nonce-inv",
                clean_root,
                &[("k1", &sk)],
            )
            .is_err()
        );

        let replay_path = dir.join(format!("replay{ch}.db"));
        assert!(SqliteNonceReplayStore::open(&replay_path).is_err());

        let adv_path = dir.join(format!("adv{ch}.db"));
        assert!(AdvisoryStore::create_for_test(&adv_path, [0u8; 32], 100, &[]).is_err());

        let pin = Cvc5BinaryPin {
            binary_path: dir.join(format!("cvc5{ch}")),
            expected_sha256_hex: "00".repeat(32),
        };
        assert!(verify_cvc5_binary_pin(&pin).is_err());

        let sarif = serde_json::json!({
            "version": "2.1.0",
            "runs": [{
                "tool": { "driver": { "name": "scanner" } },
                "results": [{
                    "ruleId": "R1",
                    "message": { "text": "msg" },
                    "locations": [{
                        "physicalLocation": {
                            "artifactLocation": { "uri": format!("src/{ch}lib.rs") }
                        }
                    }]
                }]
            }]
        });
        let sarif_bytes = match serde_json::to_vec(&sarif) {
            Ok(b) => b,
            Err(e) => panic!("serialize sarif: {e}"),
        };
        let zero_oid = Oid {
            algo: RepoHashAlgo::Sha256,
            bytes: [0u8; 32],
        };
        assert!(ingest_sarif_bytes(&sarif_bytes, &confined, &zero_oid, 0, None).is_err());
    }

    // Untrimmed whitespace checks.
    assert_eq!(
        evaluate_diff_scope(&ceiling, &[" src/lib.rs".to_owned()], 1, 100).disposition,
        Disposition::Block
    );
    let untrimmed_root = TrustRoot {
        version: 1,
        not_before_ns: 0,
        expires_ns: 1_000,
        quorum_m: 1,
        signers: vec![TrustRootSigner {
            key_id: " k1 ".to_owned(),
            principal_nfc: "maintainer".to_owned(),
            public_key_bytes: pk.clone(),
        }],
        revoked_key_ids: BTreeSet::new(),
    };
    assert!(verify_trust_root(&untrimmed_root, 1, 100, &[" k1 ".to_owned()]).is_err());

    let clean_root = TrustRoot {
        version: 1,
        not_before_ns: 0,
        expires_ns: 1_000,
        quorum_m: 1,
        signers: vec![TrustRootSigner {
            key_id: "k1".to_owned(),
            principal_nfc: "maintainer".to_owned(),
            public_key_bytes: pk,
        }],
        revoked_key_ids: BTreeSet::new(),
    };
    assert!(
        export_offline_proof_bundle(
            &report,
            " srx ",
            [1u8; 32],
            "nonce-trim",
            clean_root,
            &[("k1", &sk)],
        )
        .is_err()
    );
    assert!(SqliteNonceReplayStore::open(&dir.join(" replay.db")).is_err());
    assert!(AdvisoryStore::create_for_test(&dir.join("adv.db "), [0u8; 32], 100, &[]).is_err());
    assert!(
        verify_cvc5_binary_pin(&Cvc5BinaryPin {
            binary_path: dir.join("cvc5 "),
            expected_sha256_hex: "00".repeat(32),
        })
        .is_err()
    );
    let _ = std::fs::remove_dir_all(&dir);
}
