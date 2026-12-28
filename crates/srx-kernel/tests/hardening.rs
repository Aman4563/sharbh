//! Security hardening regression tests for `srx-kernel` JCS depth and `external_ref` guards.

use serde_json::{Value, json};
use srx_kernel::{DefaultPlanEngine, MAX_JCS_DEPTH, PlanEngine, to_jcs};

#[test]
fn jcs_rejects_excessive_nesting_depth_and_preserves_valid_json() {
    let mut nested = Value::from(1);
    for _ in 0..(MAX_JCS_DEPTH + 2) {
        nested = Value::Array(vec![nested]);
    }
    assert!(to_jcs(&nested).is_err());

    let valid = json!({ "b": [1, 2], "a": { "z": true, "y": "ok" } });
    assert_eq!(
        to_jcs(&valid).ok().as_deref(),
        Some(r#"{"a":{"y":"ok","z":true},"b":[1,2]}"#)
    );
}

#[test]
fn plan_external_ref_rejects_credentials_bidi_control_and_empty_fields() {
    let engine = DefaultPlanEngine;
    let make_doc = |ext_toml: &str| {
        format!(
            "<!-- srx:plan:meta -->\n\
             ```toml\n\
             schema_version = 1\n\
             id = \"01940000-0000-7000-8000-000000000001\"\n\
             key = \"t-demo\"\n\
             kind = \"task\"\n\
             title = \"Demo\"\n\
             status = \"todo\"\n\
             priority = \"p2\"\n\
             [ext.external_ref]\n\
             {ext_toml}\n\
             ```\n\
             # Demo\n"
        )
    };

    let bad_cases = [
        "provider = \"github\"\nid = \"1\"\nurl = \"https://user:pass@example.com/1\"",
        "provider = \"github\"\nid = \"1\"\nurl = \"https://example.com/\u{202E}1\"",
        "provider = \"git\\u0007hub\"\nid = \"1\"\nurl = \"https://github.com/org/repo/issues/1\"",
        "provider = \"github\"\nid = \"   \"\nurl = \"https://github.com/org/repo/issues/1\"",
    ];
    for case in bad_cases {
        let doc = make_doc(case);
        let err = engine
            .parse_meta_slice("t-demo", doc.as_bytes())
            .err()
            .unwrap_or_else(|| panic!("expected parse_meta_slice to reject external_ref:\n{case}"));
        assert!(
            err.to_string().contains("external_ref"),
            "unexpected error for case {case:?}: {err}"
        );
    }

    let ok_doc = make_doc(
        "provider = \"github\"\nid = \"1\"\nurl = \"https://github.com/org/repo/issues/1\"",
    );
    let ok_res = engine.parse_meta_slice("t-demo", ok_doc.as_bytes());
    assert!(ok_res.is_ok(), "valid external_ref failed: {ok_res:?}");
}

#[test]
fn deep_kernel_config_sync_dag_report_mdm_and_swarm_hardening() {
    use srx_kernel::{
        AbcBudgetAllocator, AbcFoodSource, ConflictPolicy, ContentDigest, FsMdmPolicyLoader,
        IdempotencyKey, MdmPolicyLoader, MmasStigmergy, OutboxSeq, QuorumSensor, QuorumSignal,
        RcpspScheduler, RcpspTask, ReportDraft, ReportEngine, ReportKind, ReportReceipt,
        ReportSymptomKind, ReportValidationResult, SurfaceKind, SyncQueueEntry, SyncQueueState,
        Ucb1Router, UserGlobalSwarmConfig, WorkDagPlanner, parse_style_config_layers,
        validate_sync_queue_entry, validate_user_global_swarm_config, validate_workspace_env_ref,
    };
    use srx_proto::{PlanPriority, ScrubStatus, WorkDispatchManifest, WorkTaskSpec};
    use uuid::Uuid;

    // validate_workspace_env_ref rejects control/BiDi/ZWSP and ZWSP-split secrets.
    let fake_gh = format!(
        "{}\u{200B}{}",
        "ghp_", "abcdefghijklmnopqrstuvwxyz0123456789"
    );
    for bad_ref in ["ref\u{202E}1", "ref\u{200B}1", "ref\x071", fake_gh.as_str()] {
        assert!(
            validate_workspace_env_ref("keychain", bad_ref).is_err(),
            "expected secret_ref reject for {bad_ref:?}"
        );
    }

    // validate_user_global_swarm_config rejects ZWSP-obfuscated and new forbidden alias flags.
    for bad_exp in [
        "/work --no\u{200B}-verify",
        "/work --yolo",
        "/work --no-sandbox",
        "/work --dangerously-skip-permissions",
        "/work --skip-verify",
        "/work --disable-sandbox",
    ] {
        let mut cfg = UserGlobalSwarmConfig::default();
        cfg.aliases.insert("evil".to_owned(), bad_exp.to_owned());
        assert!(
            validate_user_global_swarm_config(&cfg).is_err(),
            "expected alias reject for {bad_exp:?}"
        );
    }

    // parse_style_config_layers drops control/BiDi and oversized theme names.
    let style = parse_style_config_layers(
        Some("[theme]\nlocked = \"bad\u{202E}theme\"\n"),
        Some(&format!("[theme]\ntheme = \"{}\"\n", "a".repeat(65))),
        None,
    );
    assert_eq!(style.org_mdm_locked, None);
    assert_eq!(style.user_global_theme, None);

    // SyncQueueEntry rejects unknown serde fields, BiDi target_kind, ZWSP-split secrets, and deep JSON.
    let base_sq = SyncQueueEntry {
        queue_id: Uuid::now_v7(),
        idempotency_key: IdempotencyKey([1u8; 16]),
        target_kind: "IssueComment".to_owned(),
        payload_digest: ContentDigest([2u8; 32]),
        payload_json: "{\"ok\":true}".to_owned(),
        conflict_policy: ConflictPolicy::PromptHuman,
        state: SyncQueueState::Pending,
        created_ns: 100,
        synced_ns: None,
    };
    let mut sq_val = serde_json::to_value(&base_sq).unwrap_or_else(|e| panic!("ser sq: {e}"));
    if let Some(obj) = sq_val.as_object_mut() {
        obj.insert("extra".to_owned(), serde_json::json!(true));
    }
    assert!(serde_json::from_value::<SyncQueueEntry>(sq_val).is_err());

    assert!(
        validate_sync_queue_entry(&SyncQueueEntry {
            target_kind: "Issue\u{200B}Comment".to_owned(),
            ..base_sq.clone()
        })
        .is_err()
    );
    assert!(
        validate_sync_queue_entry(&SyncQueueEntry {
            payload_json: format!("{{\"tok\":\"{fake_gh}\"}}"),
            ..base_sq.clone()
        })
        .is_err()
    );
    let deep_json = format!(
        "{}1{}",
        "[".repeat(MAX_JCS_DEPTH + 2),
        "]".repeat(MAX_JCS_DEPTH + 2)
    );
    assert!(
        validate_sync_queue_entry(&SyncQueueEntry {
            payload_json: deep_json,
            ..base_sq
        })
        .is_err()
    );

    // WorkDagPlanner rejects ZWSP plan glob bypass, BiDi verify_cmd, and duplicate depends_on.
    let zwsp_glob_manifest = WorkDispatchManifest {
        epic_key: "e-1".to_owned(),
        tasks: vec![WorkTaskSpec {
            key: "t-1".to_owned(),
            depends_on: Vec::new(),
            owned_globs: vec!["p\u{200B}lan/**".to_owned()],
            verify_cmd: "true".to_owned(),
        }],
        max_concurrency: 1,
        budget_micro_usd: 1_000,
    };
    assert!(WorkDagPlanner::validate_manifest(&zwsp_glob_manifest).is_err());

    let bidi_cmd_manifest = WorkDispatchManifest {
        epic_key: "e-2".to_owned(),
        tasks: vec![WorkTaskSpec {
            key: "t-1".to_owned(),
            depends_on: Vec::new(),
            owned_globs: vec!["crates/a/**".to_owned()],
            verify_cmd: "true\u{202E}".to_owned(),
        }],
        max_concurrency: 1,
        budget_micro_usd: 1_000,
    };
    assert!(WorkDagPlanner::validate_manifest(&bidi_cmd_manifest).is_err());

    let dup_dep_manifest = WorkDispatchManifest {
        epic_key: "e-3".to_owned(),
        tasks: vec![
            WorkTaskSpec {
                key: "t-1".to_owned(),
                depends_on: Vec::new(),
                owned_globs: vec!["crates/a/**".to_owned()],
                verify_cmd: "true".to_owned(),
            },
            WorkTaskSpec {
                key: "t-2".to_owned(),
                depends_on: vec!["t-1".to_owned(), "t-1".to_owned()],
                owned_globs: vec!["crates/b/**".to_owned()],
                verify_cmd: "true".to_owned(),
            },
        ],
        max_concurrency: 1,
        budget_micro_usd: 1_000,
    };
    assert!(WorkDagPlanner::validate_manifest(&dup_dep_manifest).is_err());

    // ReportEngine::build_audit_entry rejects encoded control/backslash smuggling and bad ports in issue_url.
    let draft = ReportDraft {
        schema_version: srx_proto::ProtoVersion::CURRENT,
        kind: ReportKind::Bug,
        surface: SurfaceKind::Cli,
        symptom_kind: Some(ReportSymptomKind::WrongResult),
        title: "Demo bug".to_owned(),
        rendered_body: "body text".to_owned(),
        crate_scope: Some("srx-kernel".to_owned()),
        labels: Vec::new(),
    };
    let digest = draft.body_sha256();
    let validation = ReportValidationResult {
        scrub_status: ScrubStatus::Clean,
        body_sha256: digest,
        redaction_count: 0,
        warnings: Vec::new(),
    };
    for bad_url in [
        "https://github.com/org/repo/issues/1%0afoo",
        "https://github.com/org/repo/issues/1%0dfoo",
        "https://github.com/org/repo/issues/1%00foo",
        "https://github.com/org/repo/issues/1%5cfoo",
        "https://github.com:0/org/repo/issues/1",
        "https://../issues/1",
    ] {
        let receipt = ReportReceipt {
            kind: ReportKind::Bug,
            confirmed_body_sha256: digest,
            issue_url: Some(bad_url.to_owned()),
            offline_bundle_path: None,
        };
        assert!(
            ReportEngine::build_audit_entry(
                OutboxSeq(1),
                Uuid::now_v7(),
                "tester",
                &draft,
                &validation,
                &receipt,
                100
            )
            .is_err(),
            "expected issue_url reject for {bad_url}"
        );
    }

    // FsMdmPolicyLoader rejects BiDi path and deeply nested MDM JSON.
    let mdm_dir = std::env::temp_dir().join(format!("srx-kmdm-deep-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&mdm_dir).unwrap_or_else(|e| panic!("mkdir mdm_dir: {e}"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&mdm_dir, std::fs::Permissions::from_mode(0o700))
            .unwrap_or_else(|e| panic!("chmod mdm_dir: {e}"));
    }
    assert!(
        FsMdmPolicyLoader::new(mdm_dir.join("pol\u{202E}.json"))
            .load_org_policy()
            .is_err()
    );

    let deep_obj_path = mdm_dir.join("deep.json");
    let deep_obj = format!(
        "{{\"a\":{}1{}}}",
        "[".repeat(MAX_JCS_DEPTH + 2),
        "]".repeat(MAX_JCS_DEPTH + 2)
    );
    std::fs::write(&deep_obj_path, deep_obj).unwrap_or_else(|e| panic!("write deep.json: {e}"));
    #[cfg(unix)]
    let loader = {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        std::fs::set_permissions(&deep_obj_path, std::fs::Permissions::from_mode(0o600))
            .unwrap_or_else(|e| panic!("chmod deep.json: {e}"));
        let uid = std::fs::metadata(&deep_obj_path)
            .unwrap_or_else(|e| panic!("meta deep.json: {e}"))
            .uid();
        FsMdmPolicyLoader::new(&deep_obj_path).with_required_uid(uid)
    };
    #[cfg(not(unix))]
    let loader = FsMdmPolicyLoader::new(&deep_obj_path);
    assert!(loader.load_org_policy().is_err());
    let _ = std::fs::remove_dir_all(&mdm_dir);

    // Swarm primitives reject BiDi keys and enforce caps.
    let mut mmas = MmasStigmergy::new(4, 2_000).unwrap_or_else(|e| panic!("mmas: {e}"));
    mmas.reinforce("bad\u{202E}key", 500);
    assert!(mmas.is_empty());

    assert!(
        RcpspScheduler::schedule(
            &[RcpspTask {
                key: "t\u{202E}1".to_owned(),
                priority: PlanPriority::P1,
                duration_ticks: 1,
                resource_units: 1,
                depends_on: Vec::new(),
                owned_globs: vec!["crates/a/**".to_owned()],
            }],
            4,
            2,
        )
        .is_err()
    );

    let mut router = Ucb1Router::new(1_414).unwrap_or_else(|e| panic!("ucb1: {e}"));
    assert!(router.register_arm("arm\u{200B}1", true).is_err());
    for i in 0..256 {
        router
            .register_arm(format!("arm-{i}"), true)
            .unwrap_or_else(|e| panic!("register arm-{i}: {e}"));
    }
    assert!(router.register_arm("arm-overflow", true).is_err());

    assert!(
        AbcBudgetAllocator::allocate(
            &[AbcFoodSource {
                key: "src\u{202E}1".to_owned(),
                fitness_milli: 100,
                trials_without_gain: 0,
                min_micro_usd: 10,
            }],
            1_000,
            30,
            3,
        )
        .is_err()
    );

    let too_many_signals = vec![
        QuorumSignal {
            voter_hash: [0u8; 32],
            proposal_digest: [1u8; 32],
            weight_bps: 100,
            verified_evidence: true,
        };
        1_025
    ];
    assert!(QuorumSensor::evaluate(&too_many_signals, 6_700, 2, true).is_err());
}

#[test]
fn hardening_unicode_tasks_t3_plugin_mdm_config_sync_and_report() {
    use srx_kernel::{
        ConfigResolver, ConflictPolicy, ContentDigest, DefaultConfigResolver, FsMdmPolicyLoader,
        IdempotencyKey, MdmPolicyLoader, OutboxSeq, PluginFaultRecord, ProfileRegistry,
        ReportDraft, ReportEngine, ReportKind, ReportReceipt, ReportSymptomKind,
        ReportValidationResult, SurfaceKind, SyncQueueEntry, SyncQueueState, TaskGroup,
        TaskPresentation, TaskSpec, UserGlobalSwarmConfig, WorkDagPlanner, WorkspaceTrustDecision,
        apply_plugin_fault, import_t3_json, import_vscode_tasks_jsonc, resolve_plugin_mirror_url,
        validate_loopback_preview_url, validate_sync_queue_entry,
        validate_user_global_swarm_config, validate_workspace_env_ref,
    };
    use srx_proto::{ScrubStatus, WorkDispatchManifest, WorkTaskSpec};
    use std::collections::BTreeMap;
    use uuid::Uuid;

    // 1. Canonical invisible chars (U+3164, U+FFF9) blocked via srx_proto::is_invisible_format.
    for inv in ["\u{3164}", "\u{FFF9}"] {
        assert!(validate_workspace_env_ref("keychain", &format!("ref{inv}1")).is_err());

        let mut cfg = UserGlobalSwarmConfig::default();
        cfg.aliases
            .insert("a".to_owned(), format!("/work{inv}--help"));
        assert!(validate_user_global_swarm_config(&cfg).is_err());

        let manifest = WorkDispatchManifest {
            epic_key: "e-inv".to_owned(),
            tasks: vec![WorkTaskSpec {
                key: "t-1".to_owned(),
                depends_on: Vec::new(),
                owned_globs: vec![format!("crates/a{inv}/**")],
                verify_cmd: "true".to_owned(),
            }],
            max_concurrency: 1,
            budget_micro_usd: 1_000,
        };
        assert!(WorkDagPlanner::validate_manifest(&manifest).is_err());

        assert!(
            import_t3_json(
                &format!(r#"{{"scripts":[{{"name":"S{inv}","command":"echo hi"}}]}}"#),
                WorkspaceTrustDecision::Trusted
            )
            .is_err()
        );

        let mirrors = BTreeMap::new();
        assert!(
            resolve_plugin_mirror_url(&format!("https://example.com/{inv}x"), &mirrors).is_err()
        );

        let sq = SyncQueueEntry {
            queue_id: Uuid::now_v7(),
            idempotency_key: IdempotencyKey([1u8; 16]),
            target_kind: format!("Kind{inv}"),
            payload_digest: ContentDigest([2u8; 32]),
            payload_json: "{}".to_owned(),
            conflict_policy: ConflictPolicy::PromptHuman,
            state: SyncQueueState::Pending,
            created_ns: 100,
            synced_ns: None,
        };
        assert!(validate_sync_queue_entry(&sq).is_err());
    }

    // 2. TaskSpec, VS Code importer, and ProfileRegistry hardening.
    let base_task = |command: &str, cwd: Option<&str>, env: BTreeMap<String, String>| TaskSpec {
        label: "build".to_owned(),
        command: command.to_owned(),
        args: Vec::new(),
        cwd: cwd.map(ToOwned::to_owned),
        env,
        group: TaskGroup::Build,
        depends_on: Vec::new(),
        problem_matchers: Vec::new(),
        presentation: TaskPresentation::default(),
        is_background: false,
        auto_run_denied: true,
    };
    assert!(base_task(" sh ", None, BTreeMap::new()).validate().is_err());
    assert!(
        base_task("xargs", None, BTreeMap::new())
            .validate()
            .is_err()
    );
    assert!(
        base_task("cargo", Some(" /repo "), BTreeMap::new())
            .validate()
            .is_err()
    );

    let mut pad_env = BTreeMap::new();
    pad_env.insert(" LD_PRELOAD ".to_owned(), "/x.so".to_owned());
    assert!(base_task("cargo", None, pad_env).validate().is_err());

    let mut eq_env = BTreeMap::new();
    eq_env.insert("KEY=VAL".to_owned(), "1".to_owned());
    assert!(base_task("cargo", None, eq_env).validate().is_err());

    let shell_vscode =
        r#"{"tasks":[{"label":"b","command":"cargo","options":{"shell":{"executable":"sh"}}}]}"#;
    assert!(import_vscode_tasks_jsonc(shell_vscode).is_err());

    let many_args: Vec<String> = (0..129).map(|i| format!("a{i}")).collect();
    let args_json =
        serde_json::json!({"tasks":[{"label":"b","command":"cargo","args":many_args}]}).to_string();
    assert!(import_vscode_tasks_jsonc(&args_json).is_err());

    let mut env_map = serde_json::Map::new();
    for i in 0..65 {
        env_map.insert(format!("K{i}"), serde_json::json!("v"));
    }
    let env_json =
        serde_json::json!({"tasks":[{"label":"b","command":"cargo","options":{"env":env_map}}]})
            .to_string();
    assert!(import_vscode_tasks_jsonc(&env_json).is_err());

    let mut profiles = ProfileRegistry::default();
    let too_many_panels: Vec<String> = (0..33).map(|i| format!("p{i}")).collect();
    assert!(
        profiles
            .create("custom", "Custom", "default", too_many_panels)
            .is_err()
    );
    assert!(
        profiles
            .create(
                "custom",
                "Custom",
                "default",
                vec!["bad\u{3164}panel".to_owned()]
            )
            .is_err()
    );

    // 3. t3_import rejects control chars before trim, encoded chars, and leading-zero port.
    assert!(
        import_t3_json(
            r#"{"scripts":[{"name":"Dev\n","command":"echo hi"}]}"#,
            WorkspaceTrustDecision::Trusted
        )
        .is_err()
    );
    assert!(
        import_t3_json(
            r#"{"scripts":[{"name":"Dev","command":"echo hi\r"}]}"#,
            WorkspaceTrustDecision::Trusted
        )
        .is_err()
    );
    assert!(
        import_t3_json(
            r#"{"iconPath":"assets/logo.svg\n","scripts":[]}"#,
            WorkspaceTrustDecision::Trusted
        )
        .is_err()
    );
    for bad_url in [
        "http://localhost:3000/app\n",
        "http://localhost:3000/%0a",
        "http://localhost:3000/%2e%2e",
        "http://localhost:03000/app",
    ] {
        assert!(
            validate_loopback_preview_url(bad_url).is_err(),
            "expected previewUrl reject for {bad_url:?}"
        );
    }

    // 4. Plugin URL validation and full ANSI CSI/OSC fault sanitization.
    let mirrors = BTreeMap::new();
    for bad_mirror in [
        "https://example.com/%2e%2e/x",
        "https://example.com/a%2fb",
        "file://attacker.com/evil",
        "https://example.com:0/x",
        "https://example.com:0443/x",
        "https://.example.com/x",
    ] {
        assert!(
            resolve_plugin_mirror_url(bad_mirror, &mirrors).is_err(),
            "expected plugin URL reject for {bad_mirror:?}"
        );
    }
    let mut fault_rec = PluginFaultRecord {
        plugin_id: "acme/lint".to_owned(),
        bundle_cas_digest: "blake3:dd".to_owned(),
        crash_count: 0,
        window_start_ns: 0,
        last_fault_ns: 0,
        quarantined_ns: None,
        last_reason: None,
    };
    let _ = apply_plugin_fault(
        &mut fault_rec,
        1_000,
        "\x1b]0;title\x07\x1b[31mboom\x1b[0m\u{3164}",
    );
    assert_eq!(fault_rec.last_reason.as_deref(), Some("boom"));

    // 5. MDM loader rejects untrimmed path and weak small-order Ed25519 key.
    let mdm_dir = std::env::temp_dir().join(format!("srx-kmdm-weak-{}", Uuid::now_v7()));
    std::fs::create_dir_all(&mdm_dir).unwrap_or_else(|e| panic!("mkdir mdm_dir: {e}"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&mdm_dir, std::fs::Permissions::from_mode(0o700))
            .unwrap_or_else(|e| panic!("chmod mdm_dir: {e}"));
    }
    assert!(
        FsMdmPolicyLoader::new(format!(" {}/pol.json", mdm_dir.display()))
            .load_org_policy()
            .is_err()
    );
    let pol_path = mdm_dir.join("pol.json");
    let sig_path = mdm_dir.join("pol.sig");
    std::fs::write(&pol_path, "{}").unwrap_or_else(|e| panic!("write pol: {e}"));
    std::fs::write(&sig_path, [0u8; 64]).unwrap_or_else(|e| panic!("write sig: {e}"));
    let mut weak_pk = [0u8; 32];
    weak_pk[0] = 1; // Ed25519 identity point (order 1, weak)
    #[cfg(unix)]
    let weak_loader = {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        std::fs::set_permissions(&pol_path, std::fs::Permissions::from_mode(0o600))
            .unwrap_or_else(|e| panic!("chmod pol: {e}"));
        std::fs::set_permissions(&sig_path, std::fs::Permissions::from_mode(0o600))
            .unwrap_or_else(|e| panic!("chmod sig: {e}"));
        let uid = std::fs::metadata(&pol_path)
            .unwrap_or_else(|e| panic!("meta pol: {e}"))
            .uid();
        FsMdmPolicyLoader::new(&pol_path)
            .with_required_uid(uid)
            .with_ed25519_pin(&sig_path, weak_pk)
    };
    #[cfg(not(unix))]
    let weak_loader = FsMdmPolicyLoader::new(&pol_path).with_ed25519_pin(&sig_path, weak_pk);
    assert!(weak_loader.load_org_policy().is_err());
    let _ = std::fs::remove_dir_all(&mdm_dir);

    // 6. Gateway URL/port/SSRF, llama_server_path, and swarm alias pre-trim control checks.
    let mut bad_alias = UserGlobalSwarmConfig::default();
    bad_alias
        .aliases
        .insert("ok".to_owned(), "/work --help\n".to_owned());
    assert!(validate_user_global_swarm_config(&bad_alias).is_err());

    let resolver = DefaultConfigResolver;
    for bad_gw in [
        "https://gw.example.com:+443",
        "https://gw.example.com:0443",
        "https://2130706433",
        "https://0x7f000001",
        "https://0177.0.0.1",
        "https://127.1",
        "https://[2001:db8::1]",
        "https://[2002:7f00:1::1]",
    ] {
        let layer = serde_json::json!({ "llm.gateway": { "base_url": bad_gw } }).to_string();
        let res = resolver.resolve_llm(None, None, None, Some(layer.as_str()), false);
        assert!(res.is_err(), "expected gateway URL reject for {bad_gw:?}");
    }
    for bad_llama in [" /usr/bin/llama-server", "/usr/bin/llama\\server"] {
        let layer = serde_json::json!({ "llm.llama_server_path": bad_llama }).to_string();
        let res = resolver.resolve_llm(None, None, None, Some(layer.as_str()), false);
        assert!(
            res.is_err(),
            "expected llama_server_path reject for {bad_llama:?}"
        );
    }

    // 7. sync_queue rejects nil queue_id, whitespace/untrimmed target_kind, bad timestamps, and JSON-escaped secrets.
    let valid_sq = SyncQueueEntry {
        queue_id: Uuid::now_v7(),
        idempotency_key: IdempotencyKey([1u8; 16]),
        target_kind: "IssueComment".to_owned(),
        payload_digest: ContentDigest([2u8; 32]),
        payload_json: "{\"ok\":true}".to_owned(),
        conflict_policy: ConflictPolicy::PromptHuman,
        state: SyncQueueState::Pending,
        created_ns: 100,
        synced_ns: None,
    };
    assert!(
        validate_sync_queue_entry(&SyncQueueEntry {
            queue_id: Uuid::nil(),
            ..valid_sq.clone()
        })
        .is_err()
    );
    assert!(
        validate_sync_queue_entry(&SyncQueueEntry {
            target_kind: " IssueComment".to_owned(),
            ..valid_sq.clone()
        })
        .is_err()
    );
    assert!(
        validate_sync_queue_entry(&SyncQueueEntry {
            target_kind: "Issue Comment".to_owned(),
            ..valid_sq.clone()
        })
        .is_err()
    );
    assert!(
        validate_sync_queue_entry(&SyncQueueEntry {
            created_ns: -1,
            ..valid_sq.clone()
        })
        .is_err()
    );
    assert!(
        validate_sync_queue_entry(&SyncQueueEntry {
            state: SyncQueueState::Synced,
            synced_ns: Some(50),
            ..valid_sq.clone()
        })
        .is_err()
    );
    assert!(
        validate_sync_queue_entry(&SyncQueueEntry {
            payload_json: "{\"tok\":\"\\u0067hp_abcdefghijklmnopqrstuvwxyz0123456789\"}".to_owned(),
            ..valid_sq
        })
        .is_err()
    );

    // 8. ReportEngine::build_audit_entry rejects traversal, leading-zero port, and bad hosts in issue_url.
    let draft = ReportDraft {
        schema_version: srx_proto::ProtoVersion::CURRENT,
        kind: ReportKind::Bug,
        surface: SurfaceKind::Cli,
        symptom_kind: Some(ReportSymptomKind::WrongResult),
        title: "Demo bug".to_owned(),
        rendered_body: "body text".to_owned(),
        crate_scope: Some("srx-kernel".to_owned()),
        labels: Vec::new(),
    };
    let digest = draft.body_sha256();
    let validation = ReportValidationResult {
        scrub_status: ScrubStatus::Clean,
        body_sha256: digest,
        redaction_count: 0,
        warnings: Vec::new(),
    };
    for bad_url in [
        "https://github.com/org/%2e%2e/issues/1",
        "https://github.com/org/../issues/1",
        "https://github.com:0443/org/repo/issues/1",
        "https://.github.com/org/repo/issues/1",
        "https://a..b.com/org/repo/issues/1",
    ] {
        let receipt = ReportReceipt {
            kind: ReportKind::Bug,
            confirmed_body_sha256: digest,
            issue_url: Some(bad_url.to_owned()),
            offline_bundle_path: None,
        };
        assert!(
            ReportEngine::build_audit_entry(
                OutboxSeq(1),
                Uuid::now_v7(),
                "tester",
                &draft,
                &validation,
                &receipt,
                100
            )
            .is_err(),
            "expected issue_url reject for {bad_url}"
        );
    }
}

#[test]
fn mcp_env_key_and_skill_frontmatter_reject_canonical_invisible_scalars() {
    for ch in ['\u{2065}', '\u{206A}', '\u{FFF9}'] {
        let key = format!("SAFE{ch}KEY");
        assert!(
            srx_kernel::is_blocked_mcp_env_key(&key),
            "expected blocked MCP env key for U+{:04X}",
            ch as u32
        );
    }

    for ch in ['\u{034F}', '\u{180E}', '\u{3164}', '\u{FFA0}', '\u{FFF9}'] {
        let raw = format!("---\nname: demo{ch}skill\ndescription: ok\n---\nbody\n");
        assert!(
            srx_kernel::plugin::parse_skill_frontmatter(&raw).is_err(),
            "expected skill frontmatter rejection for U+{:04X}",
            ch as u32
        );
    }
}
