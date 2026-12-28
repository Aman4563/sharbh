use serde_json::json;
use srx_mcp::{
    APP_CONTROL_SERVER_ID, AppControlBackend, AppControlCallContext, AppControlServer,
    InMemoryAppControlBackend, JsonRpcRequest, MAX_APP_CONTROL_ARGS_BYTES, McpError, McpMethod,
    SAFETY_CAPSULE_LOCKED_KEYS, extract_tool_call_structured_content, is_locked_app_setting_key,
    tool_call_is_error,
};
use srx_policy::{PolicyDecision, PolicyEngine, PolicyError, PolicyRequest, PolicyVerdict};
use srx_proto::{
    ActionRisk, AgentMode, AutonomyMode, EgressTier, SandboxTier, SessionId, SurfaceKind, TrustRank,
};
use std::collections::BTreeSet;

struct PermitAllPolicy;

impl PolicyEngine for PermitAllPolicy {
    fn evaluate(
        &self,
        _request: &PolicyRequest,
        _now_ns: i64,
    ) -> Result<PolicyDecision, PolicyError> {
        Ok(PolicyDecision {
            verdict: PolicyVerdict::Permit,
            cedar_allow: true,
            cedar_forbid: false,
            advice_tags: BTreeSet::new(),
            determining_policy_ids: vec!["test-permit".to_owned()],
            deny_reason: None,
        })
    }

    fn reload_bundle(&self, _bundle_digest: [u8; 32]) -> Result<(), PolicyError> {
        Ok(())
    }
}

fn call_ctx(
    agent_mode: AgentMode,
    source_trust_rank: TrustRank,
    tainted_by_untrusted_read: bool,
    human_approved: bool,
) -> AppControlCallContext {
    AppControlCallContext {
        session_id: SessionId([7u8; 16]),
        autonomy_mode: AutonomyMode::SupervisedWave,
        sandbox_tier: SandboxTier::Tier2OsSandbox,
        egress_tier: EgressTier::AirgapLocal,
        agent_mode,
        source_trust_rank,
        tainted_by_untrusted_read,
        human_approved,
        surface_kind: SurfaceKind::DesktopGui,
        now_ns: 1_700_000_000_000_000_000,
    }
}

#[test]
fn locked_settings_reject_safety_capsule_and_security_prefixes() {
    assert!(is_locked_app_setting_key("safety.fail_closed"));
    assert!(is_locked_app_setting_key("sandbox.tier"));
    assert!(is_locked_app_setting_key("cedar.policy_bundle"));
    assert!(is_locked_app_setting_key("Security.AllowOverride"));
    assert!(is_locked_app_setting_key("auth.token"));
    assert!(is_locked_app_setting_key("signing.key"));
    assert!(is_locked_app_setting_key("ui.\u{202E}bad"));
    assert!(is_locked_app_setting_key("  ui.density"));
    for key in SAFETY_CAPSULE_LOCKED_KEYS {
        assert!(is_locked_app_setting_key(key), "expected locked: {key}");
    }
    assert!(!is_locked_app_setting_key("ui.density"));
    assert!(!is_locked_app_setting_key("editor.font_size"));

    let server = AppControlServer::new(PermitAllPolicy, InMemoryAppControlBackend::new());
    let approved = call_ctx(AgentMode::Build, TrustRank::OperatorSigned, false, true);

    assert!(
        server
            .call_tool(
                "srx.settings.set",
                &json!({"key": "ui.density", "value": "compact"}),
                &approved,
            )
            .is_ok()
    );
    for locked in [
        "safety.fail_closed",
        "sandbox.tier",
        SAFETY_CAPSULE_LOCKED_KEYS[0],
    ] {
        let err = server.call_tool(
            "srx.settings.set",
            &json!({"key": locked, "value": "off"}),
            &approved,
        );
        assert!(matches!(err, Err(McpError::PolicyDenied { .. })));
    }
}

#[test]
fn app_control_enforces_mode_trust_rank_skill_approval_scrubbing_and_receipts() {
    let server = AppControlServer::new(PermitAllPolicy, InMemoryAppControlBackend::new());
    let plan = call_ctx(AgentMode::Plan, TrustRank::VerifiedArtifact, false, false);
    let untrusted = call_ctx(AgentMode::Build, TrustRank::RepoUnverified, false, false);
    let tainted = call_ctx(AgentMode::Build, TrustRank::VerifiedArtifact, true, false);
    let build = call_ctx(AgentMode::Build, TrustRank::VerifiedArtifact, false, false);
    let approved = call_ctx(AgentMode::Build, TrustRank::OperatorSigned, false, true);

    // Read-only works in Plan mode.
    let list_req = JsonRpcRequest::new(1, McpMethod::ToolsList, json!({}));
    let list_resp = server.handle_jsonrpc(&list_req, &plan);
    assert!(list_resp.validate());
    assert_eq!(
        list_resp
            .result
            .as_ref()
            .and_then(|v| v.get("tools"))
            .and_then(|t| t.as_array())
            .map(Vec::len),
        Some(9)
    );
    let sess_list = server.handle_jsonrpc(
        &JsonRpcRequest::new(
            2,
            McpMethod::ToolsCall,
            json!({"name": "srx.session.list", "arguments": {}}),
        ),
        &plan,
    );
    assert!(!tool_call_is_error(&sess_list));
    assert_eq!(
        extract_tool_call_structured_content(&sess_list),
        Some(&json!([]))
    );

    // Mutations rejected in Plan, untrusted, and tainted contexts.
    let create_args = json!({"name": "main-session"});
    assert!(matches!(
        server.call_tool("srx.session.create", &create_args, &plan),
        Err(McpError::PolicyDenied { .. })
    ));
    assert!(matches!(
        server.call_tool("srx.session.create", &create_args, &untrusted),
        Err(McpError::PolicyDenied { .. })
    ));
    assert!(matches!(
        server.call_tool("srx.session.create", &create_args, &tainted),
        Err(McpError::PolicyDenied { .. })
    ));

    // Trusted build workflow creates session, worktree, commit, and schedule.
    let created = server
        .call_tool(
            "srx.session.create",
            &json!({"name": "ok token=ghp_1234567890abcdef1234"}),
            &build,
        )
        .unwrap_or_else(|e| panic!("session.create: {e}"));
    let scrubbed_name = created.get("name").and_then(|v| v.as_str()).unwrap_or("");
    assert!(!scrubbed_name.contains("ghp_1234567890abcdef1234"));

    let wt = server
        .call_tool(
            "srx.worktree.create",
            &json!({"slug": "feat-ux", "base_ref": "origin/main"}),
            &build,
        )
        .unwrap_or_else(|e| panic!("worktree.create: {e}"));
    let wt_id = wt
        .get("worktree_id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_owned();
    assert!(!wt_id.is_empty());

    let commit = server
        .call_tool(
            "srx.git.commit",
            &json!({"worktree_id": wt_id, "message": "feat: add parity"}),
            &build,
        )
        .unwrap_or_else(|e| panic!("git.commit: {e}"));
    assert!(commit.get("commit_id").is_some());

    let sched = server
        .call_tool(
            "srx.schedule.create",
            &json!({"name": "nightly", "cron_expr": "0 2 * * *", "prompt": "check health"}),
            &build,
        )
        .unwrap_or_else(|e| panic!("schedule.create: {e}"));
    assert!(sched.get("schedule_id").is_some());

    // Privileged skill install requires human approval and valid skill id / digest.
    let skill_args = json!({
        "skill_id": "review-helper",
        "source_digest_hex": "a".repeat(64)
    });
    assert!(matches!(
        server.call_tool("srx.skill.install", &skill_args, &build),
        Err(McpError::PolicyDenied { .. })
    ));
    let installed = server
        .call_tool("srx.skill.install", &skill_args, &approved)
        .unwrap_or_else(|e| panic!("skill.install: {e}"));
    assert_eq!(
        installed.get("installed").and_then(|v| v.as_bool()),
        Some(true)
    );

    // Path traversal slug rejected.
    assert!(matches!(
        server.call_tool(
            "srx.worktree.create",
            &json!({"slug": "../escape", "base_ref": "main"}),
            &build,
        ),
        Err(McpError::FrameInvalid { .. })
    ));

    // Unknown tool fails closed and records receipt.
    let unknown_resp = server.handle_jsonrpc(
        &JsonRpcRequest::new(3, McpMethod::ToolsCall, json!({"name": "srx.unknown"})),
        &build,
    );
    assert!(unknown_resp.error.is_some());
    assert_eq!(APP_CONTROL_SERVER_ID, "srx-app-control");

    let receipts = server
        .receipts()
        .unwrap_or_else(|e| panic!("receipts: {e}"));
    assert!(
        receipts
            .iter()
            .any(|r| r.allowed && r.tool_name == "srx.git.commit")
    );
    assert!(
        receipts
            .iter()
            .any(|r| !r.allowed && r.action_risk == ActionRisk::DestructiveOrPrivilege)
    );
}

#[test]
fn cli_app_control_serves_ndjson_initialize_list_and_policy_gated_calls() {
    use std::io::Write;
    use std::process::{Command, Stdio};

    let run = |extra_args: &[&str], lines: &[serde_json::Value]| -> Vec<serde_json::Value> {
        let mut child = Command::new(env!("CARGO_BIN_EXE_srx-mcp"))
            .arg("app-control")
            .args(extra_args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("spawn srx-mcp: {e}"));
        {
            let mut stdin = child
                .stdin
                .take()
                .unwrap_or_else(|| panic!("missing stdin pipe"));
            for line in lines {
                let encoded =
                    serde_json::to_string(line).unwrap_or_else(|e| panic!("encode line: {e}"));
                writeln!(stdin, "{encoded}").unwrap_or_else(|e| panic!("write stdin: {e}"));
            }
        }
        let out = child
            .wait_with_output()
            .unwrap_or_else(|e| panic!("wait srx-mcp: {e}"));
        assert!(
            out.status.success(),
            "stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let stdout = String::from_utf8_lossy(&out.stdout);
        stdout
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("bad JSON '{l}': {e}")))
            .collect()
    };

    // Approved build mode under lan egress serves full lifecycle and rejects locked safety settings.
    let resps = run(
        &["--mode", "build", "--egress", "lan", "--human-approved"],
        &[
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}),
            json!({"jsonrpc":"2.0","method":"notifications/initialized","params":{}}),
            json!({"jsonrpc":"2.0","id":2,"method":"ping","params":{}}),
            json!({"jsonrpc":"2.0","id":3,"method":"tools/list","params":{}}),
            json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"srx.settings.set","arguments":{"key":"ui.density","value":"compact"}}}),
            json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"srx.settings.set","arguments":{"key":"safety.fail_closed","value":"off"}}}),
            json!({"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"srx.worktree.create","arguments":{"slug":"cli-wt","base_ref":"main"}}}),
            json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"srx.git.commit","arguments":{"worktree_id":"wt-1","message":"feat: cli wire"}}}),
        ],
    );
    assert_eq!(resps.len(), 7);
    assert_eq!(
        resps[0]["result"]["serverInfo"]["name"].as_str(),
        Some(APP_CONTROL_SERVER_ID)
    );
    assert!(resps[1]["result"].is_object());
    assert_eq!(
        resps[2]["result"]["tools"].as_array().map(Vec::len),
        Some(9)
    );
    assert_eq!(resps[3]["result"]["isError"].as_bool(), Some(false));
    assert!(resps[4]["error"].is_object());
    assert_eq!(
        resps[5]["result"]["structuredContent"]["worktree_id"].as_str(),
        Some("wt-1")
    );
    assert!(resps[6]["result"]["structuredContent"]["commit_id"].is_string());

    // Default Plan mode under lan egress allows read-only and blocks mutations fail-closed.
    let plan_resps = run(
        &["--egress", "lan"],
        &[
            json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"srx.session.list","arguments":{}}}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"srx.session.create","arguments":{"name":"blocked"}}}),
        ],
    );
    assert_eq!(plan_resps.len(), 2);
    assert_eq!(plan_resps[0]["result"]["isError"].as_bool(), Some(false));
    assert!(plan_resps[1]["error"].is_object());

    // Default flags (Plan + AirgapLocal) allow tools/list and deny CallMcp under inv-5a-airgap-forbid-egress.
    let airgap_resps = run(
        &[],
        &[
            json!({"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"srx.session.list","arguments":{}}}),
        ],
    );
    assert_eq!(airgap_resps.len(), 2);
    assert_eq!(
        airgap_resps[0]["result"]["tools"].as_array().map(Vec::len),
        Some(9)
    );
    assert!(
        airgap_resps[1]["error"]["message"]
            .as_str()
            .unwrap_or("")
            .contains("inv-5a-airgap-forbid-egress"),
        "expected airgap forbid, got: {}",
        airgap_resps[1]
    );
}

#[test]
fn app_control_hardens_locked_reads_arg_caps_git_cron_digest_and_scrubbing() {
    let server = AppControlServer::new(PermitAllPolicy, InMemoryAppControlBackend::new());
    let approved = call_ctx(AgentMode::Build, TrustRank::OperatorSigned, false, true);

    // Locked settings cannot be read through srx.settings.get.
    for locked in ["auth.token", "safety.fail_closed", "ui.api_key", "safety"] {
        assert!(
            is_locked_app_setting_key(locked),
            "expected locked: {locked}"
        );
        assert!(matches!(
            server.call_tool("srx.settings.get", &json!({"key": locked}), &approved),
            Err(McpError::PolicyDenied { .. })
        ));
    }

    // Negative now_ns and oversized arguments fail closed.
    let mut neg_ctx = approved.clone();
    neg_ctx.now_ns = -1;
    assert!(matches!(
        server.call_tool("srx.session.list", &json!({}), &neg_ctx),
        Err(McpError::FrameInvalid { .. })
    ));
    let huge_msg = "x".repeat(MAX_APP_CONTROL_ARGS_BYTES + 64);
    assert!(matches!(
        server.call_tool(
            "srx.git.commit",
            &json!({"worktree_id": "wt-1", "message": huge_msg}),
            &approved
        ),
        Err(McpError::FrameInvalid { .. })
    ));

    // Malicious base_ref, invalid cron_expr, and all-zero skill digest fail closed.
    for bad_ref in ["main;id", "origin//main", "main.lock", "refs/@{0}", "/main"] {
        assert!(matches!(
            server.call_tool(
                "srx.worktree.create",
                &json!({"slug": "ok-slug", "base_ref": bad_ref}),
                &approved
            ),
            Err(McpError::FrameInvalid { .. })
        ));
    }
    assert!(matches!(
        server.call_tool(
            "srx.schedule.create",
            &json!({"name": "bad", "cron_expr": "not a cron", "prompt": "hi"}),
            &approved
        ),
        Err(McpError::FrameInvalid { .. })
    ));
    assert!(matches!(
        server.call_tool(
            "srx.skill.install",
            &json!({"skill_id": "review-helper", "source_digest_hex": "0".repeat(64)}),
            &approved
        ),
        Err(McpError::FrameInvalid { .. })
    ));

    // Persisted backend entries and receipts never retain raw secrets.
    let secret = "ghp_1234567890abcdef1234";
    server
        .call_tool(
            "srx.session.create",
            &json!({"name": format!("ok token={secret}")}),
            &approved,
        )
        .unwrap_or_else(|e| panic!("session.create: {e}"));
    let stored = server
        .backend()
        .list_sessions()
        .unwrap_or_else(|e| panic!("list_sessions: {e}"));
    assert!(stored.iter().all(|s| !s.name.contains(secret)));

    let _ = server.call_tool(&format!("srx.unknown.{secret}"), &json!({}), &approved);
    let receipts = server
        .receipts()
        .unwrap_or_else(|e| panic!("receipts: {e}"));
    assert!(
        receipts
            .iter()
            .all(|r| !r.tool_name.contains(secret) && !r.reason.contains(secret))
    );
}
