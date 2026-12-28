//! Integration tests for `srxd` `Lane::Debug` DAP RPCs (`0x0370..=0x0376`) and live
//! `srx-debug-worker` <-> `mock_dap_adapter` `Content-Length` DAP framing (`ADR-0035` Wave 2A).

use srx_proto::{
    CMD_DAP_EVALUATE, CMD_DAP_SET_BREAKPOINTS, CMD_DAP_STACK_TRACE, CMD_DAP_START, CMD_DAP_STEP,
    CMD_DAP_STOP, CMD_DAP_VARIABLES, DapBreakpointInputDto, DapEvaluateReq, DapSetBreakpointsReq,
    DapStackTraceReq, DapStartReq, DapStepKind, DapStepReq, DapStopReq, DapVariablesReq,
    RpcEnvelope, SocketPlane,
};
use srxd::dap::DapDaemonState;
use srxd::{DaemonConfig, DaemonError, DaemonRuntime};
use std::path::PathBuf;

fn locate_built_bin(rel_from_target_debug: &str) -> Option<PathBuf> {
    let candidates = [
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../target/debug")
            .join(rel_from_target_debug),
        std::env::current_exe()
            .ok()
            .and_then(|p| {
                p.parent()
                    .and_then(|d| d.parent())
                    .map(|d| d.join(rel_from_target_debug))
            })
            .unwrap_or_default(),
    ];
    candidates
        .into_iter()
        .find(|p| p.is_file())
        .and_then(|p| p.canonicalize().ok())
}

#[test]
fn dap_rpcs_reject_worker_plane() {
    let base = std::env::temp_dir().join(format!(
        "srxd-dap-plane-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ));
    let state_dir = base.join("state");
    let work_dir = base.join("work");
    std::fs::create_dir_all(&state_dir).unwrap_or_else(|e| panic!("mkdir state: {e}"));
    std::fs::create_dir_all(&work_dir).unwrap_or_else(|e| panic!("mkdir work: {e}"));

    let rt = DaemonRuntime::open(DaemonConfig::zero_config(state_dir, work_dir))
        .unwrap_or_else(|e| panic!("open runtime: {e}"));
    for op in [
        CMD_DAP_START,
        CMD_DAP_SET_BREAKPOINTS,
        CMD_DAP_STEP,
        CMD_DAP_STACK_TRACE,
        CMD_DAP_VARIABLES,
        CMD_DAP_EVALUATE,
        CMD_DAP_STOP,
    ] {
        let env = RpcEnvelope {
            proto_version: srxd::DAEMON_PROTO_VERSION,
            kind: op,
            body_bytes: b"{}".to_vec(),
            ext_bytes: Vec::new(),
        };
        assert!(
            matches!(
                rt.handle_rpc(SocketPlane::Worker, &env),
                Err(DaemonError::UnauthorizedPlane(got)) if got == op
            ),
            "expected UnauthorizedPlane for opcode {op:#x}"
        );
    }
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn dap_live_worker_exchanges_framed_dap_and_scrubs_secrets() {
    let Some(worker_bin) = locate_built_bin("srx-debug-worker") else {
        if std::env::var_os("SRX_REQUIRE_DAP_WORKER_TEST").is_some() {
            panic!(
                "srx-debug-worker missing; run `cargo build -p srx-debug --bin srx-debug-worker --example mock_dap_adapter`"
            );
        }
        eprintln!("skipping live DAP worker test: srx-debug-worker not built");
        return;
    };
    let Some(mock_adapter_src) = locate_built_bin("examples/mock_dap_adapter") else {
        if std::env::var_os("SRX_REQUIRE_DAP_WORKER_TEST").is_some() {
            panic!(
                "mock_dap_adapter missing; run `cargo build -p srx-debug --bin srx-debug-worker --example mock_dap_adapter`"
            );
        }
        eprintln!("skipping live DAP worker test: mock_dap_adapter not built");
        return;
    };

    let base = std::env::temp_dir().join(format!(
        "srxd-dap-live-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ));
    let bin_dir = base.join("bin");
    let ws_dir = base.join("ws");
    std::fs::create_dir_all(&bin_dir).unwrap_or_else(|e| panic!("mkdir bin: {e}"));
    std::fs::create_dir_all(&ws_dir).unwrap_or_else(|e| panic!("mkdir ws: {e}"));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&bin_dir, std::fs::Permissions::from_mode(0o700))
            .unwrap_or_else(|e| panic!("chmod bin_dir: {e}"));
    }

    let adapter_path = bin_dir.join("lldb-dap");
    std::fs::copy(&mock_adapter_src, &adapter_path)
        .unwrap_or_else(|e| panic!("copy mock adapter: {e}"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&adapter_path, std::fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| panic!("chmod adapter: {e}"));
    }

    let mut state = DapDaemonState::new();
    let start_resp = state
        .start_with_bin(
            &ws_dir,
            &ws_dir,
            &DapStartReq {
                adapter: adapter_path.to_string_lossy().into_owned(),
                adapter_args: Vec::new(),
                program: Some("target/debug/app".to_owned()),
                program_args: Vec::new(),
                cwd: Some(ws_dir.to_string_lossy().into_owned()),
                stop_on_entry: true,
                attach_pid: None,
            },
        )
        .err();
    assert!(start_resp.is_some()); // sanity: ws_dir is not a valid helper binary

    let started = state
        .start_with_bin(
            &worker_bin,
            &ws_dir,
            &DapStartReq {
                adapter: adapter_path.to_string_lossy().into_owned(),
                adapter_args: Vec::new(),
                program: Some("target/debug/app".to_owned()),
                program_args: Vec::new(),
                cwd: Some(ws_dir.to_string_lossy().into_owned()),
                stop_on_entry: true,
                attach_pid: None,
            },
        )
        .unwrap_or_else(|e| panic!("dap start failed: {e}"));
    assert!(started.session_id.starts_with("dap-"));
    assert!(started.paused);
    assert_eq!(started.stopped_thread_id, Some(1));
    assert!(
        started
            .console_lines
            .iter()
            .all(|line| !line.contains("ghp_1234567890abcdefghijklmnopqrstuvwx")),
        "expected synthetic secret token to be redacted in console_lines: {:?}",
        started.console_lines
    );

    let bp_resp = state
        .set_breakpoints(&DapSetBreakpointsReq {
            session_id: started.session_id.clone(),
            file_path: "src/main.rs".to_owned(),
            breakpoints: vec![DapBreakpointInputDto {
                line: 12,
                condition: None,
                log_message: None,
            }],
        })
        .unwrap_or_else(|e| panic!("set_breakpoints failed: {e}"));
    assert_eq!(bp_resp.breakpoints.len(), 1);
    assert!(bp_resp.breakpoints[0].verified);
    assert_eq!(bp_resp.breakpoints[0].line, 12);

    let step_resp = state
        .step(&DapStepReq {
            session_id: started.session_id.clone(),
            action: DapStepKind::StepOver,
            thread_id: Some(1),
        })
        .unwrap_or_else(|e| panic!("step over failed: {e}"));
    assert!(step_resp.paused);
    assert!(!step_resp.terminated);

    let stack_resp = state
        .stack_trace(&DapStackTraceReq {
            session_id: started.session_id.clone(),
            thread_id: Some(1),
            start_frame: None,
            levels: None,
        })
        .unwrap_or_else(|e| panic!("stack_trace failed: {e}"));
    assert_eq!(stack_resp.frames.len(), 1);
    assert_eq!(stack_resp.frames[0].name, "main");
    assert_eq!(stack_resp.frames[0].source_path, "src/main.rs");
    assert_eq!(stack_resp.frames[0].line, 12);

    let vars_resp = state
        .variables(&DapVariablesReq {
            session_id: started.session_id.clone(),
            frame_id: 1,
            variables_reference: None,
        })
        .unwrap_or_else(|e| panic!("variables failed: {e}"));
    assert_eq!(vars_resp.variables.len(), 2);
    assert_eq!(vars_resp.variables[0].name, "count");
    assert_eq!(vars_resp.variables[0].value, "42");
    assert!(
        !vars_resp.variables[1]
            .value
            .contains("sk-proj-secret1234567890abcdef"),
        "expected secret variable value to be redacted, got {:?}",
        vars_resp.variables[1].value
    );

    let eval_ok = state
        .evaluate(&DapEvaluateReq {
            session_id: started.session_id.clone(),
            expression: "count + 1".to_owned(),
            frame_id: Some(1),
            context: Some("watch".to_owned()),
            approval_granted: false,
        })
        .unwrap_or_else(|e| panic!("safe evaluate failed: {e}"));
    assert_eq!(eval_ok.result, "43");

    let eval_blocked = state.evaluate(&DapEvaluateReq {
        session_id: started.session_id.clone(),
        expression: "std::fs::remove_file(\"x\")".to_owned(),
        frame_id: Some(1),
        context: Some("watch".to_owned()),
        approval_granted: false,
    });
    assert!(
        eval_blocked.is_err(),
        "expected mutating eval expression to be rejected fail-closed"
    );

    let stop_resp = state
        .stop(&DapStopReq {
            session_id: started.session_id.clone(),
        })
        .unwrap_or_else(|e| panic!("dap stop failed: {e}"));
    assert!(stop_resp.stopped);
    assert!(state.active_session_id().is_none());

    let _ = std::fs::remove_dir_all(&base);
}
