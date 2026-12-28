//! End-to-end tests for all 12 `ADR-0038` `FRONTIER_RANGE` RPC handlers (`0x0DB0..=0x0DBB`).

use srx_proto::{
    ApprovalDecision, ApprovalReceipt, ContentDigest, DEFAULT_KV_PREFIX_LEASE_TTL_SECS,
    HardwareSig, InvariantHeader, KvPrefixLeaseSpec, LocalAstRuleRecord, LocalRuleState,
    ReplayExecMode, ReplayTurnRecordV2, RpcEnvelope, SessionId, Sha256Digest, ShadowOutboxEntry,
    ShadowOutboxState, SocketPlane, TrustRank, rpc_kind,
};
use srxd::frontier::{
    CacheExplainReq, CacheExplainResp, CacheLeasePinReq, CacheLeasePinResp, ContextIrExportReq,
    ContextIrExportResp, OutboxDiscardReq, OutboxDiscardResp, OutboxListReq, OutboxListResp,
    OutboxPromoteReq, OutboxPromoteResp, ReplayBranchForkReq, ReplayBranchForkResp,
    ReplayTapeInspectReq, ReplayTapeInspectResp, RuleInspectReq, RuleInspectResp, RuleListReq,
    RuleListResp, RulePromoteReq, RulePromoteResp, RuleQuarantineReq, RuleQuarantineResp,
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
            now_ns: Some(2_000),
        },
    );
    assert!(failed_promote.is_err());

    let active: RulePromoteResp = call_rpc(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_RULE_PROMOTE,
        &RulePromoteReq {
            rule_id: String::from("no-unwrap-in-prod"),
            clean_control_ok: true,
            planted_positive_ok: true,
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

    let _ = std::fs::remove_dir_all(&dir);
}
