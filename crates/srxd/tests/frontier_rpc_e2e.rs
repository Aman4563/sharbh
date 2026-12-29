//! End-to-end tests for all 12 `ADR-0038` `FRONTIER_RANGE` RPC handlers (`0x0DB0..=0x0DBB`).

use srx_policy::TwoHalvesLivenessReceipt;
use srx_proto::{
    ApprovalDecision, ApprovalReceipt, ContentDigest, DEFAULT_KV_PREFIX_LEASE_TTL_SECS,
    HardwareSig, InvariantHeader, KvPrefixLeaseSpec, LocalAstRuleRecord, LocalRuleState,
    ReplayExecMode, ReplayTurnRecordV2, RpcEnvelope, SessionId, Sha256Digest, ShadowOutboxEntry,
    ShadowOutboxState, SocketPlane, TrustRank, rpc_kind,
};
use srx_store::{AuditExportQuery, AuditTable};
use srxd::frontier::{
    CacheExplainReq, CacheExplainResp, CacheLeasePinReq, CacheLeasePinResp, ContextIrExportReq,
    ContextIrExportResp, LOCAL_RULES_DIR_NAME, LOCAL_RULES_FILE_NAME, MAX_LOCAL_RULES_FILE_BYTES,
    OutboxDiscardReq, OutboxDiscardResp, OutboxListReq, OutboxListResp, OutboxPromoteReq,
    OutboxPromoteResp, ReplayBranchForkReq, ReplayBranchForkResp, ReplayTapeInspectReq,
    ReplayTapeInspectResp, RuleInspectReq, RuleInspectResp, RuleListReq, RuleListResp,
    RulePromoteReq, RulePromoteResp, RuleQuarantineReq, RuleQuarantineResp,
};
use srxd::{DAEMON_PROTO_VERSION, DaemonConfig, DaemonRuntime};

fn open_temp_daemon() -> (DaemonRuntime, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!(
        "srxd-frontier-e2e-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ));
    let ws = dir.join("ws");
    std::fs::create_dir_all(&ws).unwrap_or_else(|e| panic!("mkdir ws: {e}"));
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(dir.clone(), ws))
        .unwrap_or_else(|e| panic!("open daemon: {e}"));
    (rt, dir)
}

fn call_rpc<Req: serde::Serialize, Resp: serde::de::DeserializeOwned>(
    rt: &DaemonRuntime,
    plane: SocketPlane,
    kind: u16,
    req: &Req,
) -> Result<Resp, srxd::DaemonError> {
    let env = RpcEnvelope {
        proto_version: DAEMON_PROTO_VERSION,
        kind,
        body_bytes: serde_json::to_vec(req).unwrap_or_else(|e| panic!("encode req: {e}")),
        ext_bytes: Vec::new(),
    };
    let (bytes, _) = rt.handle_rpc(plane, &env)?;
    Ok(serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("decode resp: {e}")))
}

#[test]
fn frontier_range_all_12_rpcs_end_to_end_and_fail_closed() {
    let (rt, dir) = open_temp_daemon();
    let session_id = [0x10; 16];
    let keep_branch = [0xA1; 16];
    let sibling_branch = [0xB2; 16];

    // 1. Seed two trapped outbox entries (keep_branch + sibling_branch).
    let blake3 = [0x55; 32];
    let keep_entry = ShadowOutboxEntry {
        outbox_id: [0x01; 16],
        session_id,
        branch_id: keep_branch,
        idempotency_key: [0x21; 32],
        tool_name: String::from("github.create_pr"),
        mcp_read_only_hint_ignored: true,
        payload_cas_digest: [0x31; 32],
        payload_blake3: blake3,
        state: ShadowOutboxState::Trapped,
        approval_receipt_id: None,
        created_ns: 1_000,
        updated_ns: 1_000,
    };
    let mut sibling_entry = keep_entry.clone();
    sibling_entry.outbox_id = [0x02; 16];
    sibling_entry.branch_id = sibling_branch;
    sibling_entry.idempotency_key = [0x22; 32];
    rt.enqueue_shadow_outbox_entry(&keep_entry)
        .unwrap_or_else(|e| panic!("enqueue keep: {e}"));
    rt.enqueue_shadow_outbox_entry(&sibling_entry)
        .unwrap_or_else(|e| panic!("enqueue sibling: {e}"));

    // 2. Worker plane denied on every FRONTIER_RANGE opcode.
    for opcode in rpc_kind::CMD_REPLAY_BRANCH_FORK..=rpc_kind::CMD_RULE_QUARANTINE {
        let env = RpcEnvelope {
            proto_version: DAEMON_PROTO_VERSION,
            kind: opcode,
            body_bytes: Vec::new(),
            ext_bytes: Vec::new(),
        };
        assert!(
            rt.handle_rpc(SocketPlane::Worker, &env).is_err(),
            "Worker plane must be denied for {opcode:#06x}"
        );
    }

    // 3. CMD_REPLAY_BRANCH_FORK (0x0DB0) records turn & discards sibling outboxes.
    let fork_resp: ReplayBranchForkResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REPLAY_BRANCH_FORK,
        &ReplayBranchForkReq {
            turn: ReplayTurnRecordV2 {
                turn_id: [0x71; 16],
                session_id,
                parent_turn_id: None,
                turn_seq: 1,
                exec_mode: ReplayExecMode::StubReplayed,
                worktree_oid: [0x81; 32],
                tape_cas_digest: [0x82; 32],
                env_canon_sha256: [0x83; 32],
                created_ns: 2_000,
            },
            keep_branch_id: Some(keep_branch),
        },
    )
    .unwrap_or_else(|e| panic!("fork: {e}"));
    assert_eq!(fork_resp.turn_id, [0x71; 16]);
    assert_eq!(fork_resp.discarded_outboxes, 1);

    // 4. CMD_REPLAY_TAPE_INSPECT (0x0DB1) lists recorded turn.
    let tape: ReplayTapeInspectResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REPLAY_TAPE_INSPECT,
        &ReplayTapeInspectReq {
            session_id,
            limit: 10,
        },
    )
    .unwrap_or_else(|e| panic!("inspect tape: {e}"));
    assert_eq!(tape.turns.len(), 1);
    assert_eq!(tape.turns[0].exec_mode, ReplayExecMode::StubReplayed);

    // 5. CMD_OUTBOX_LIST (0x0DB2) confirms sibling discarded and keep trapped.
    let list_sib: OutboxListResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_OUTBOX_LIST,
        &OutboxListReq {
            branch_id: sibling_branch,
            state: Some(ShadowOutboxState::Discarded),
            limit: 10,
        },
    )
    .unwrap_or_else(|e| panic!("list sibling: {e}"));
    assert_eq!(list_sib.entries.len(), 1);

    // 6. CMD_OUTBOX_PROMOTE (0x0DB3) rejects short dwell, succeeds >= 500 ms.
    let approved_at_ns = 10_000_000_000i64;
    let receipt = ApprovalReceipt {
        receipt_id: [0x99; 16],
        host_node_id: [0x03; 32],
        device_id: [0x04; 16],
        session_id: SessionId(session_id),
        request_id: [0x05; 16],
        challenge_nonce: [0x06; 32],
        card_display_digest: Sha256Digest([0x07; 32]),
        action_digest: ContentDigest(blake3),
        decision: ApprovalDecision::ApproveOnce,
        expires_ns: approved_at_ns + 5_000_000_000,
        signature: HardwareSig::Ed25519([0x08; 64]),
    };
    let short_dwell: Result<OutboxPromoteResp, _> = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_OUTBOX_PROMOTE,
        &OutboxPromoteReq {
            branch_id: keep_branch,
            outbox_id: keep_entry.outbox_id,
            receipt: receipt.clone(),
            approved_at_ns,
            now_ns: approved_at_ns + 499_000_000,
            finalize_state: Some(ShadowOutboxState::Promoted),
        },
    );
    assert!(short_dwell.is_err());

    let promoted: OutboxPromoteResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_OUTBOX_PROMOTE,
        &OutboxPromoteReq {
            branch_id: keep_branch,
            outbox_id: keep_entry.outbox_id,
            receipt,
            approved_at_ns,
            now_ns: approved_at_ns + 500_000_000,
            finalize_state: Some(ShadowOutboxState::Promoted),
        },
    )
    .unwrap_or_else(|e| panic!("promote: {e}"));
    assert_eq!(promoted.entry.state, ShadowOutboxState::Promoted);

    // 7. CMD_OUTBOX_DISCARD (0x0DB4) returns 0 for already discarded siblings.
    let discarded: OutboxDiscardResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_OUTBOX_DISCARD,
        &OutboxDiscardReq {
            session_id,
            keep_branch_id: keep_branch,
            now_ns: 20_000_000_000,
        },
    )
    .unwrap_or_else(|e| panic!("discard: {e}"));
    assert_eq!(discarded.discarded_count, 0);

    // 8. CMD_CONTEXT_IR_EXPORT (0x0DB5) strips reasoning blocks and preserves invariants.
    let ir: ContextIrExportResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_CONTEXT_IR_EXPORT,
        &ContextIrExportReq {
            invariant_header: InvariantHeader {
                session_id,
                epoch: 3,
                active_invariant_ids: vec![String::from("K-INV-22"), String::from("K-INV-22")],
                failed_check_ids: Vec::new(),
                policy_denial_ids: Vec::new(),
                worktree_oid: [0x44; 32],
            },
            raw_goal: String::from("<think>hidden</think>Ship wave 1C"),
            touched_files: vec![String::from("crates/srxd/src/frontier.rs")],
            open_constraints: vec![String::from("zero raw secrets")],
            max_tokens: 4_096,
        },
    )
    .unwrap_or_else(|e| panic!("context ir: {e}"));
    assert_eq!(ir.packet.active_goal, "Ship wave 1C");
    assert_eq!(
        ir.packet.invariant_header.active_invariant_ids,
        vec!["K-INV-22"]
    );

    // 9. CMD_CACHE_LEASE_PIN (0x0DB7) & CMD_CACHE_EXPLAIN (0x0DB6).
    let lease_spec = KvPrefixLeaseSpec {
        lease_id: [0x66; 16],
        provider_id: String::from("anthropic"),
        model_id: String::from("claude-sonnet"),
        prefix_sha256: [0x77; 32],
        prefix_tokens: 4_096,
        ttl_secs: DEFAULT_KV_PREFIX_LEASE_TTL_SECS,
        write_premium_bp: 2_500,
        read_discount_bp: 9_000,
        min_cache_tokens: 1_024,
        trust_rank: TrustRank::VerifiedArtifact,
        isolated_cache_key: false,
    };
    let rejected_pin: Result<CacheLeasePinResp, _> = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_CACHE_LEASE_PIN,
        &CacheLeasePinReq {
            spec: lease_spec.clone(),
            expected_hit_rate_bp: 2_174,
            now_ns: Some(1_000_000_000),
        },
    );
    assert!(rejected_pin.is_err());

    let pinned: CacheLeasePinResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_CACHE_LEASE_PIN,
        &CacheLeasePinReq {
            spec: lease_spec.clone(),
            expected_hit_rate_bp: 2_500,
            now_ns: Some(1_000_000_000),
        },
    )
    .unwrap_or_else(|e| panic!("pin lease: {e}"));
    assert_eq!(pinned.lease.hit_count, 0);

    let explained: CacheExplainResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_CACHE_EXPLAIN,
        &CacheExplainReq {
            spec: lease_spec,
            expected_hit_rate_bp: 2_500,
            now_ns: Some(100_000_000_000),
        },
    )
    .unwrap_or_else(|e| panic!("explain cache: {e}"));
    assert_eq!(explained.breakeven_hit_rate_bp, 2_174);
    assert!(explained.admitted);
    assert_eq!(explained.pinned_lease.map(|l| l.hit_count), Some(1));

    // 10. CMD_RULE_LIST (0x0DB8), INSPECT (0x0DB9), PROMOTE (0x0DBA), QUARANTINE (0x0DBB).
    let draft = LocalAstRuleRecord {
        rule_id: String::from("no-unwrap-in-prod"),
        state: LocalRuleState::Draft,
        trust_rank: TrustRank::VerifiedArtifact,
        source_envelope_ids: vec![[0x33; 16]],
        ast_pattern: String::from("call_expr(.unwrap)"),
        created_ns: 1_000,
        updated_ns: 1_000,
    };
    rt.seed_local_rule_draft(true, &[TrustRank::VerifiedArtifact], draft)
        .unwrap_or_else(|e| panic!("seed rule: {e}"));

    let rules: RuleListResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_RULE_LIST,
        &RuleListReq {
            state: Some(LocalRuleState::Draft),
        },
    )
    .unwrap_or_else(|e| panic!("list rules: {e}"));
    assert_eq!(rules.rules.len(), 1);

    let inspected: RuleInspectResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_RULE_INSPECT,
        &RuleInspectReq {
            rule_id: String::from("no-unwrap-in-prod"),
        },
    )
    .unwrap_or_else(|e| panic!("inspect rule: {e}"));
    assert_eq!(inspected.rule.state, LocalRuleState::Draft);

    let failed_promote: Result<RulePromoteResp, _> = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_RULE_PROMOTE,
        &RulePromoteReq {
            rule_id: String::from("no-unwrap-in-prod"),
            clean_control_ok: true,
            planted_positive_ok: false,
            liveness_receipt: None,
            now_ns: Some(2_000),
        },
    );
    assert!(failed_promote.is_err());

    let spoofed_promote: Result<RulePromoteResp, _> = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_RULE_PROMOTE,
        &RulePromoteReq {
            rule_id: String::from("no-unwrap-in-prod"),
            clean_control_ok: true,
            planted_positive_ok: true,
            liveness_receipt: None,
            now_ns: Some(2_500),
        },
    );
    assert!(matches!(spoofed_promote, Err(srxd::DaemonError::Policy(_))));

    let mismatch_promote: Result<RulePromoteResp, _> = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_RULE_PROMOTE,
        &RulePromoteReq {
            rule_id: String::from("no-unwrap-in-prod"),
            clean_control_ok: true,
            planted_positive_ok: false,
            liveness_receipt: Some(TwoHalvesLivenessReceipt {
                detector_id: String::from("ast-no-unwrap"),
                clean_control_digest: [0x11; 32],
                planted_positive_digest: [0x22; 32],
                clean_control_ok: true,
                planted_positive_ok: true,
                bucket_deterministic: true,
            }),
            now_ns: Some(2_750),
        },
    );
    assert!(matches!(
        mismatch_promote,
        Err(srxd::DaemonError::Policy(_))
    ));

    let active: RulePromoteResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_RULE_PROMOTE,
        &RulePromoteReq {
            rule_id: String::from("no-unwrap-in-prod"),
            clean_control_ok: true,
            planted_positive_ok: true,
            liveness_receipt: Some(TwoHalvesLivenessReceipt {
                detector_id: String::from("ast-no-unwrap"),
                clean_control_digest: [0x11; 32],
                planted_positive_digest: [0x22; 32],
                clean_control_ok: true,
                planted_positive_ok: true,
                bucket_deterministic: true,
            }),
            now_ns: Some(3_000),
        },
    )
    .unwrap_or_else(|e| panic!("promote rule: {e}"));
    assert_eq!(active.rule.state, LocalRuleState::Active);

    let quarantined: RuleQuarantineResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_RULE_QUARANTINE,
        &RuleQuarantineReq {
            rule_id: String::from("no-unwrap-in-prod"),
            now_ns: Some(4_000),
        },
    )
    .unwrap_or_else(|e| panic!("quarantine rule: {e}"));
    assert_eq!(quarantined.rule.state, LocalRuleState::Quarantined);

    let report = {
        let audit_arc = rt.audit_store_arc();
        let audit = audit_arc
            .lock()
            .unwrap_or_else(|_| panic!("audit lock poisoned"));
        audit
            .export_verified(&AuditExportQuery {
                tables: vec![AuditTable::AuditEvents],
                since_seq: 1,
                until_seq: None,
                change_id_hex: None,
                max_rows: 100,
            })
            .unwrap_or_else(|e| panic!("export audit: {e}"))
    };
    let rule_exts: Vec<serde_json::Value> = report
        .rows
        .iter()
        .filter(|row| row.record["actor"] == "srxd.frontier")
        .filter_map(|row| row.record["ext_jcs"].as_str())
        .filter_map(|raw| serde_json::from_str::<serde_json::Value>(raw).ok())
        .filter(|v| {
            matches!(
                v["action"].as_str(),
                Some("rule_promote" | "rule_quarantine")
            )
        })
        .collect();
    assert_eq!(rule_exts.len(), 2);
    assert_eq!(rule_exts[0]["action"], "rule_promote");
    assert_eq!(rule_exts[0]["rule_id"], "no-unwrap-in-prod");
    assert_eq!(rule_exts[0]["detector_id"], "ast-no-unwrap");
    assert_eq!(rule_exts[1]["action"], "rule_quarantine");
    assert_eq!(rule_exts[1]["rule_id"], "no-unwrap-in-prod");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn local_rules_persist_across_restart_and_reject_repo_interior_or_symlink() {
    let base = std::env::temp_dir().join(format!(
        "srxd-rules-persist-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ));
    let state_dir = base.join("state");
    let ws = base.join("ws");
    std::fs::create_dir_all(&ws).unwrap_or_else(|e| panic!("mkdir ws: {e}"));

    let draft = LocalAstRuleRecord {
        rule_id: String::from("deny-todo-macro"),
        state: LocalRuleState::Draft,
        trust_rank: TrustRank::VerifiedArtifact,
        source_envelope_ids: vec![[0x42; 16]],
        ast_pattern: String::from("macro_invocation(todo)"),
        created_ns: 10_000,
        updated_ns: 10_000,
    };

    // 1. Seed draft and promote to Active, then drop daemon.
    {
        let rt = DaemonRuntime::open(DaemonConfig::zero_config(state_dir.clone(), ws.clone()))
            .unwrap_or_else(|e| panic!("open daemon 1: {e}"));
        rt.seed_local_rule_draft(true, &[TrustRank::VerifiedArtifact], draft.clone())
            .unwrap_or_else(|e| panic!("seed draft: {e}"));
        let promoted: RulePromoteResp = call_rpc(
            &rt,
            SocketPlane::Client,
            rpc_kind::CMD_RULE_PROMOTE,
            &RulePromoteReq {
                rule_id: draft.rule_id.clone(),
                clean_control_ok: true,
                planted_positive_ok: true,
                liveness_receipt: Some(TwoHalvesLivenessReceipt {
                    detector_id: String::from("ast-deny-todo"),
                    clean_control_digest: [0x33; 32],
                    planted_positive_digest: [0x44; 32],
                    clean_control_ok: true,
                    planted_positive_ok: true,
                    bucket_deterministic: true,
                }),
                now_ns: Some(20_000),
            },
        )
        .unwrap_or_else(|e| panic!("promote rule: {e}"));
        assert_eq!(promoted.rule.state, LocalRuleState::Active);
    }

    let rules_file = state_dir
        .join(LOCAL_RULES_DIR_NAME)
        .join(LOCAL_RULES_FILE_NAME);
    let meta = std::fs::symlink_metadata(&rules_file)
        .unwrap_or_else(|e| panic!("stat local-rules.json: {e}"));
    assert!(meta.file_type().is_file() && !meta.file_type().is_symlink());
    assert!(meta.len() <= MAX_LOCAL_RULES_FILE_BYTES);

    // 2. Restart daemon and verify Active rule reloaded, then quarantine it.
    {
        let rt = DaemonRuntime::open(DaemonConfig::zero_config(state_dir.clone(), ws.clone()))
            .unwrap_or_else(|e| panic!("open daemon 2: {e}"));
        let inspected: RuleInspectResp = call_rpc(
            &rt,
            SocketPlane::Client,
            rpc_kind::CMD_RULE_INSPECT,
            &RuleInspectReq {
                rule_id: draft.rule_id.clone(),
            },
        )
        .unwrap_or_else(|e| panic!("inspect reloaded rule: {e}"));
        assert_eq!(inspected.rule.state, LocalRuleState::Active);
        assert_eq!(inspected.rule.updated_ns, 20_000);

        let quarantined: RuleQuarantineResp = call_rpc(
            &rt,
            SocketPlane::Client,
            rpc_kind::CMD_RULE_QUARANTINE,
            &RuleQuarantineReq {
                rule_id: draft.rule_id.clone(),
                now_ns: Some(30_000),
            },
        )
        .unwrap_or_else(|e| panic!("quarantine reloaded rule: {e}"));
        assert_eq!(quarantined.rule.state, LocalRuleState::Quarantined);
    }

    // 3. Restart again and verify Quarantined rule persisted.
    {
        let rt = DaemonRuntime::open(DaemonConfig::zero_config(state_dir.clone(), ws.clone()))
            .unwrap_or_else(|e| panic!("open daemon 3: {e}"));
        let list: RuleListResp = call_rpc(
            &rt,
            SocketPlane::Client,
            rpc_kind::CMD_RULE_LIST,
            &RuleListReq {
                state: Some(LocalRuleState::Quarantined),
            },
        )
        .unwrap_or_else(|e| panic!("list quarantined: {e}"));
        assert_eq!(list.rules.len(), 1);
        assert_eq!(list.rules[0].rule_id, draft.rule_id);
        assert_eq!(list.rules[0].updated_ns, 30_000);
    }

    // 4. Reject symlinked local-rules.json on startup.
    #[cfg(unix)]
    {
        let backup = base.join("rules-backup.json");
        std::fs::rename(&rules_file, &backup).unwrap_or_else(|e| panic!("backup rules: {e}"));
        std::os::unix::fs::symlink(&backup, &rules_file)
            .unwrap_or_else(|e| panic!("symlink rules: {e}"));
        let res = DaemonRuntime::open(DaemonConfig::zero_config(state_dir.clone(), ws.clone()));
        assert!(res.is_err(), "symlinked local-rules.json must be rejected");
        let _ = std::fs::remove_file(&rules_file);
        std::fs::rename(&backup, &rules_file).unwrap_or_else(|e| panic!("restore rules: {e}"));
    }

    // 5. Reject repo-interior rule storage on both persist and reload.
    let inner_state = ws.join(".srx-state");
    {
        let rt = DaemonRuntime::open(DaemonConfig::zero_config(inner_state.clone(), ws.clone()))
            .unwrap_or_else(|e| panic!("open inner daemon: {e}"));
        let err = rt.seed_local_rule_draft(true, &[TrustRank::VerifiedArtifact], draft.clone());
        assert!(
            matches!(err, Err(srxd::DaemonError::Policy(_))),
            "repo-interior rule dir must be rejected on persist"
        );
        let list: RuleListResp = call_rpc(
            &rt,
            SocketPlane::Client,
            rpc_kind::CMD_RULE_LIST,
            &RuleListReq { state: None },
        )
        .unwrap_or_else(|e| panic!("list inner rules: {e}"));
        assert!(list.rules.is_empty());
    }
    let inner_rules_dir = inner_state.join(LOCAL_RULES_DIR_NAME);
    assert!(!inner_rules_dir.exists());
    std::fs::create_dir_all(&inner_rules_dir).unwrap_or_else(|e| panic!("mkdir inner rules: {e}"));
    std::fs::copy(&rules_file, inner_rules_dir.join(LOCAL_RULES_FILE_NAME))
        .unwrap_or_else(|e| panic!("copy inner rules: {e}"));
    let inner_reload = DaemonRuntime::open(DaemonConfig::zero_config(inner_state, ws));
    assert!(
        matches!(inner_reload, Err(srxd::DaemonError::Policy(_))),
        "repo-interior local-rules.json must be rejected on reload"
    );

    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn ordered_commit_appends_ext_jcs_audit_receipts_and_aborts_on_cas_failure() {
    let (rt, dir) = open_temp_daemon();
    let session_id = [0x20; 16];
    let branch_id = [0xC3; 16];
    let blake3 = [0x66; 32];

    let entry = ShadowOutboxEntry {
        outbox_id: [0x11; 16],
        session_id,
        branch_id,
        idempotency_key: [0x33; 32],
        tool_name: String::from("github.comment"),
        mcp_read_only_hint_ignored: true,
        payload_cas_digest: [0x44; 32],
        payload_blake3: blake3,
        state: ShadowOutboxState::Trapped,
        approval_receipt_id: None,
        created_ns: 1_000,
        updated_ns: 1_000,
    };
    rt.enqueue_shadow_outbox_entry(&entry)
        .unwrap_or_else(|e| panic!("enqueue outbox: {e}"));

    // 1. Short-dwell rejection writes zero CAS blobs and zero audit rows.
    let approved_at_ns = 50_000_000_000i64;
    let receipt = ApprovalReceipt {
        receipt_id: [0xAA; 16],
        host_node_id: [0x03; 32],
        device_id: [0x04; 16],
        session_id: SessionId(session_id),
        request_id: [0x05; 16],
        challenge_nonce: [0x06; 32],
        card_display_digest: Sha256Digest([0x07; 32]),
        action_digest: ContentDigest(blake3),
        decision: ApprovalDecision::ApproveOnce,
        expires_ns: approved_at_ns + 5_000_000_000,
        signature: HardwareSig::Ed25519([0x08; 64]),
    };
    let rejected: Result<OutboxPromoteResp, _> = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_OUTBOX_PROMOTE,
        &OutboxPromoteReq {
            branch_id,
            outbox_id: entry.outbox_id,
            receipt: receipt.clone(),
            approved_at_ns,
            now_ns: approved_at_ns + 100_000_000,
            finalize_state: Some(ShadowOutboxState::Promoted),
        },
    );
    assert!(rejected.is_err());
    assert!(!dir.join("cas").exists());

    // 2. Successful fork and promote execute CAS -> kernel.db -> audit.db ext_jcs.
    let _: ReplayBranchForkResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_REPLAY_BRANCH_FORK,
        &ReplayBranchForkReq {
            turn: ReplayTurnRecordV2 {
                turn_id: [0x91; 16],
                session_id,
                parent_turn_id: None,
                turn_seq: 1,
                exec_mode: ReplayExecMode::StubReplayed,
                worktree_oid: [0x92; 32],
                tape_cas_digest: [0x93; 32],
                env_canon_sha256: [0x94; 32],
                created_ns: 60_000_000_000,
            },
            keep_branch_id: Some(branch_id),
        },
    )
    .unwrap_or_else(|e| panic!("fork: {e}"));

    let _: OutboxPromoteResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_OUTBOX_PROMOTE,
        &OutboxPromoteReq {
            branch_id,
            outbox_id: entry.outbox_id,
            receipt,
            approved_at_ns,
            now_ns: approved_at_ns + 600_000_000,
            finalize_state: Some(ShadowOutboxState::Promoted),
        },
    )
    .unwrap_or_else(|e| panic!("promote: {e}"));

    let audit_arc = rt.audit_store_arc();
    let report = {
        let audit = audit_arc
            .lock()
            .unwrap_or_else(|_| panic!("audit lock poisoned"));
        audit
            .export_verified(&AuditExportQuery {
                tables: vec![AuditTable::AuditEvents],
                since_seq: 1,
                until_seq: None,
                change_id_hex: None,
                max_rows: 100,
            })
            .unwrap_or_else(|e| panic!("export audit: {e}"))
    };
    let frontier_rows: Vec<_> = report
        .rows
        .iter()
        .filter(|row| row.record["actor"] == "srxd.frontier")
        .collect();
    assert_eq!(frontier_rows.len(), 2);
    assert!(frontier_rows[0].seq < frontier_rows[1].seq);

    let expected_order =
        serde_json::json!(["scrubbed_cas_blob", "kernel_sqlite", "audit_sqlite_ext_jcs"]);
    for (row, expected_op) in frontier_rows
        .iter()
        .zip(["replay_branch_fork", "outbox_promote"])
    {
        let ext_raw = row.record["ext_jcs"]
            .as_str()
            .unwrap_or_else(|| panic!("missing ext_jcs string"));
        let ext: serde_json::Value =
            serde_json::from_str(ext_raw).unwrap_or_else(|e| panic!("parse ext_jcs: {e}"));
        assert_eq!(ext["adr"], "ADR-0038");
        assert_eq!(ext["op"], expected_op);
        assert_eq!(ext["commit_order"], expected_order);
        let cas_hex = ext["cas_sha256"]
            .as_str()
            .unwrap_or_else(|| panic!("missing cas_sha256"));
        let blob_path = dir.join("cas").join(format!("frontier-{cas_hex}.blob"));
        let blob_meta =
            std::fs::symlink_metadata(&blob_path).unwrap_or_else(|e| panic!("stat cas blob: {e}"));
        assert!(blob_meta.file_type().is_file() && !blob_meta.file_type().is_symlink());
    }

    // Verify frozen srx-audit.db schema stays at user_version = 1.
    let conn = rusqlite::Connection::open_with_flags(
        dir.join("srx-audit.db"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap_or_else(|e| panic!("open audit db ro: {e}"));
    let user_ver: u32 = conn
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap_or_else(|e| panic!("read user_version: {e}"));
    assert_eq!(user_ver, 1);
    drop(conn);
    drop(audit_arc);
    drop(rt);

    // 3. Phase 1 CAS failure aborts before kernel.db or audit.db writes.
    let (rt2, dir2) = open_temp_daemon();
    std::fs::write(dir2.join("cas"), b"not-a-dir").unwrap_or_else(|e| panic!("poison cas: {e}"));
    let fail_fork: Result<ReplayBranchForkResp, _> = call_rpc(
        &rt2,
        SocketPlane::Client,
        rpc_kind::CMD_REPLAY_BRANCH_FORK,
        &ReplayBranchForkReq {
            turn: ReplayTurnRecordV2 {
                turn_id: [0x95; 16],
                session_id,
                parent_turn_id: None,
                turn_seq: 1,
                exec_mode: ReplayExecMode::StubReplayed,
                worktree_oid: [0x96; 32],
                tape_cas_digest: [0x97; 32],
                env_canon_sha256: [0x98; 32],
                created_ns: 70_000_000_000,
            },
            keep_branch_id: None,
        },
    );
    assert!(matches!(fail_fork, Err(srxd::DaemonError::Io(_))));
    let tape: ReplayTapeInspectResp = call_rpc(
        &rt2,
        SocketPlane::Client,
        rpc_kind::CMD_REPLAY_TAPE_INSPECT,
        &ReplayTapeInspectReq {
            session_id,
            limit: 10,
        },
    )
    .unwrap_or_else(|e| panic!("inspect empty tape: {e}"));
    assert!(tape.turns.is_empty());

    let report2 = {
        let arc = rt2.audit_store_arc();
        let audit = arc.lock().unwrap_or_else(|_| panic!("audit lock poisoned"));
        audit
            .export_verified(&AuditExportQuery {
                tables: vec![AuditTable::AuditEvents],
                since_seq: 1,
                until_seq: None,
                change_id_hex: None,
                max_rows: 100,
            })
            .unwrap_or_else(|e| panic!("export audit 2: {e}"))
    };
    assert!(
        report2
            .rows
            .iter()
            .all(|row| row.record["actor"] != "srxd.frontier")
    );

    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&dir2);
}
