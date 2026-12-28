//! Integration tests for `srxd` `Lane::Lsp` RPCs (`0x0830..=0x083A`) routed via lazy
//! `srx-index serve` -> sandboxed `mock_lsp_server` (`ADR-0035`).

use srx_proto::{
    CMD_LSP_CODE_ACTIONS, CMD_LSP_COMPLETION, CMD_LSP_DEFINITION, CMD_LSP_DIAGNOSTICS,
    CMD_LSP_DID_CHANGE, CMD_LSP_DID_OPEN, CMD_LSP_DOC_SYMBOLS, CMD_LSP_FORMAT, CMD_LSP_HOVER,
    CMD_LSP_INLAY_HINTS, CMD_LSP_REFERENCES, CMD_LSP_RENAME, CMD_LSP_SIGNATURE_HELP, CMD_LSP_START,
    CMD_LSP_STOP, CMD_LSP_WORKSPACE_SYMBOLS, LspAckResp, LspCodeActionsReq, LspCodeActionsResp,
    LspCompletionReq, LspCompletionResp, LspDefinitionReq, LspDefinitionResp, LspDiagnosticsReq,
    LspDiagnosticsResp, LspDidOpenReq, LspDocSymbolsReq, LspDocSymbolsResp, LspFormatReq,
    LspFormatResp, LspHoverReq, LspHoverResp, LspInlayHintsReq, LspInlayHintsResp, LspPosDto,
    LspRangeDto, LspReferencesReq, LspReferencesResp, LspRenameReq, LspRenameResp,
    LspSignatureHelpReq, LspSignatureHelpResp, LspStartReq, LspStartResp, LspStopReq,
    LspWorkspaceSymbolsReq, LspWorkspaceSymbolsResp, RpcEnvelope, SocketPlane,
};
use srxd::{DaemonConfig, DaemonError, DaemonRuntime};
use std::path::PathBuf;

fn locate_built_bin(rel_from_target_debug: &str) -> Option<PathBuf> {
    let from_env = std::env::var_os("CARGO_TARGET_DIR")
        .map(|d| PathBuf::from(d).join("debug").join(rel_from_target_debug));
    let from_exe = std::env::current_exe().ok().and_then(|p| {
        p.ancestors()
            .find(|a| a.file_name().is_some_and(|n| n == "debug"))
            .map(|d| d.join(rel_from_target_debug))
    });
    let from_manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/debug")
        .join(rel_from_target_debug);
    [from_env, from_exe, Some(from_manifest)]
        .into_iter()
        .flatten()
        .find(|p| p.is_file())
        .and_then(|p| p.canonicalize().ok())
}

fn call_json<Req: serde::Serialize, Resp: serde::de::DeserializeOwned>(
    rt: &DaemonRuntime,
    kind: u16,
    req: &Req,
) -> Resp {
    let env = RpcEnvelope {
        proto_version: srxd::DAEMON_PROTO_VERSION,
        kind,
        body_bytes: serde_json::to_vec(req).unwrap_or_default(),
        ext_bytes: Vec::new(),
    };
    let (raw, _) = rt
        .handle_rpc(SocketPlane::Client, &env)
        .unwrap_or_else(|e| panic!("LSP RPC {kind:#x} failed: {e}"));
    serde_json::from_slice(&raw).unwrap_or_else(|e| panic!("decode LSP resp {kind:#x} failed: {e}"))
}

#[test]
fn lsp_rpcs_reject_worker_plane() {
    let base = std::env::temp_dir().join(format!(
        "srxd-lsp-plane-{}-{}",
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
        CMD_LSP_START,
        CMD_LSP_DID_OPEN,
        CMD_LSP_DID_CHANGE,
        CMD_LSP_HOVER,
        CMD_LSP_DEFINITION,
        CMD_LSP_COMPLETION,
        CMD_LSP_DIAGNOSTICS,
        CMD_LSP_CODE_ACTIONS,
        CMD_LSP_DOC_SYMBOLS,
        CMD_LSP_FORMAT,
        CMD_LSP_STOP,
        CMD_LSP_REFERENCES,
        CMD_LSP_RENAME,
        CMD_LSP_SIGNATURE_HELP,
        CMD_LSP_INLAY_HINTS,
        CMD_LSP_WORKSPACE_SYMBOLS,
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
fn lsp_live_lifecycle_and_secret_scrubbing_via_srx_index_worker() {
    let Some(index_bin) = locate_built_bin("srx-index") else {
        if std::env::var_os("SRX_REQUIRE_LSP_WORKER_TEST").is_some() {
            panic!(
                "srx-index binary missing; run `cargo build -p srx-index --bin srx-index --example mock_lsp_server`"
            );
        }
        eprintln!("skipping live LSP worker test: srx-index not built");
        return;
    };
    let Some(mock_lsp_src) = locate_built_bin("examples/mock_lsp_server") else {
        if std::env::var_os("SRX_REQUIRE_LSP_WORKER_TEST").is_some() {
            panic!(
                "mock_lsp_server missing; run `cargo build -p srx-index --bin srx-index --example mock_lsp_server`"
            );
        }
        eprintln!("skipping live LSP worker test: mock_lsp_server not built");
        return;
    };

    let base = std::env::temp_dir().join(format!(
        "srxd-lsp-live-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ));
    let state_dir = base.join("state");
    let work_dir = base.join("work");
    let bin_dir = base.join("bin");
    std::fs::create_dir_all(&state_dir).unwrap_or_else(|e| panic!("mkdir state: {e}"));
    std::fs::create_dir_all(&work_dir).unwrap_or_else(|e| panic!("mkdir work: {e}"));
    std::fs::create_dir_all(&bin_dir).unwrap_or_else(|e| panic!("mkdir bin: {e}"));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&bin_dir, std::fs::Permissions::from_mode(0o700))
            .unwrap_or_else(|e| panic!("chmod bin_dir: {e}"));
    }
    let server_path = bin_dir.join("mock-lsp");
    std::fs::copy(&mock_lsp_src, &server_path)
        .unwrap_or_else(|e| panic!("copy mock_lsp_server: {e}"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&server_path, std::fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| panic!("chmod mock-lsp: {e}"));
    }

    let rt = DaemonRuntime::open(DaemonConfig::zero_config(state_dir, work_dir.clone()))
        .unwrap_or_else(|e| panic!("open runtime: {e}"));
    rt.set_index_worker_bin(index_bin)
        .unwrap_or_else(|e| panic!("set index_worker bin: {e}"));

    let file_uri = format!("file://{}/src/lib.rs", work_dir.display());
    let started: LspStartResp = call_json(
        &rt,
        CMD_LSP_START,
        &LspStartReq {
            language_id: "rust".to_owned(),
            command: server_path.to_string_lossy().into_owned(),
            args: Vec::new(),
            workspace_root: work_dir.to_string_lossy().into_owned(),
        },
    );
    assert_eq!(started.language_id, "rust");
    assert!(started.hover && started.definition && started.completion && started.pull_diagnostics);

    let opened: LspAckResp = call_json(
        &rt,
        CMD_LSP_DID_OPEN,
        &LspDidOpenReq {
            language_id: "rust".to_owned(),
            uri: file_uri.clone(),
            version: 1,
            text: "fn   compute_delta_hash() {}\n".to_owned(),
        },
    );
    assert!(opened.ok);

    let hover: LspHoverResp = call_json(
        &rt,
        CMD_LSP_HOVER,
        &LspHoverReq {
            language_id: "rust".to_owned(),
            uri: file_uri.clone(),
            pos: LspPosDto {
                line: 0,
                character: 5,
            },
        },
    );
    assert!(
        hover
            .contents_markdown
            .as_deref()
            .is_some_and(|s| s.contains("compute_delta_hash"))
    );

    let def: LspDefinitionResp = call_json(
        &rt,
        CMD_LSP_DEFINITION,
        &LspDefinitionReq {
            language_id: "rust".to_owned(),
            uri: file_uri.clone(),
            pos: LspPosDto {
                line: 0,
                character: 5,
            },
        },
    );
    assert_eq!(def.locations.len(), 1);
    assert_eq!(def.locations[0].range.start.line, 0);

    let comp: LspCompletionResp = call_json(
        &rt,
        CMD_LSP_COMPLETION,
        &LspCompletionReq {
            language_id: "rust".to_owned(),
            uri: file_uri.clone(),
            pos: LspPosDto {
                line: 0,
                character: 5,
            },
        },
    );
    assert_eq!(comp.items.len(), 1);
    assert_eq!(comp.items[0].label, "compute_delta_hash");

    let diags: LspDiagnosticsResp = call_json(
        &rt,
        CMD_LSP_DIAGNOSTICS,
        &LspDiagnosticsReq {
            language_id: "rust".to_owned(),
            uri: file_uri.clone(),
            previous_result_id: None,
        },
    );
    assert_eq!(diags.diagnostics.len(), 1);
    assert!(
        !diags.diagnostics[0]
            .message
            .contains("ghp_1234567890abcdefghijklmnopqrstuvwx"),
        "expected secret token redacted in diagnostic message: {:?}",
        diags.diagnostics[0].message
    );

    let actions: LspCodeActionsResp = call_json(
        &rt,
        CMD_LSP_CODE_ACTIONS,
        &LspCodeActionsReq {
            language_id: "rust".to_owned(),
            uri: file_uri.clone(),
            range: LspRangeDto::default(),
        },
    );
    assert_eq!(actions.actions.len(), 1);
    assert!(actions.actions[0].is_preferred);
    assert_eq!(actions.actions[0].edits.len(), 1);
    assert!(
        actions.actions[0].edits[0].edits[0]
            .new_text
            .contains("use crate::compute_delta_hash;")
    );

    let syms: LspDocSymbolsResp = call_json(
        &rt,
        CMD_LSP_DOC_SYMBOLS,
        &LspDocSymbolsReq {
            language_id: "rust".to_owned(),
            uri: file_uri.clone(),
        },
    );
    assert_eq!(syms.symbols.len(), 1);
    assert_eq!(syms.symbols[0].name, "compute_delta_hash");
    assert_eq!(syms.symbols[0].kind, "function");

    let fmt: LspFormatResp = call_json(
        &rt,
        CMD_LSP_FORMAT,
        &LspFormatReq {
            language_id: "rust".to_owned(),
            uri: file_uri.clone(),
            tab_size: 4,
            insert_spaces: true,
        },
    );
    assert_eq!(fmt.edits.len(), 1);
    assert_eq!(fmt.edits[0].new_text, "fn");

    let refs: LspReferencesResp = call_json(
        &rt,
        CMD_LSP_REFERENCES,
        &LspReferencesReq {
            language_id: "rust".to_owned(),
            uri: file_uri.clone(),
            pos: LspPosDto {
                line: 0,
                character: 5,
            },
            include_declaration: true,
        },
    );
    assert_eq!(refs.locations.len(), 2);

    let rename: LspRenameResp = call_json(
        &rt,
        CMD_LSP_RENAME,
        &LspRenameReq {
            language_id: "rust".to_owned(),
            uri: file_uri.clone(),
            pos: LspPosDto {
                line: 0,
                character: 5,
            },
            new_name: "compute_fast_hash".to_owned(),
        },
    );
    assert_eq!(rename.files.len(), 1);
    assert_eq!(rename.files[0].edits[0].new_text, "compute_fast_hash");

    let sig: LspSignatureHelpResp = call_json(
        &rt,
        CMD_LSP_SIGNATURE_HELP,
        &LspSignatureHelpReq {
            language_id: "rust".to_owned(),
            uri: file_uri.clone(),
            pos: LspPosDto {
                line: 0,
                character: 22,
            },
        },
    );
    assert_eq!(sig.signatures.len(), 1);
    assert!(
        sig.signatures[0]
            .documentation
            .as_deref()
            .is_some_and(|d| !d.contains("ghp_1234567890abcdefghijklmnopqrstuvwx")),
        "expected secret token redacted in signatureHelp doc: {:?}",
        sig.signatures[0].documentation
    );

    let hints: LspInlayHintsResp = call_json(
        &rt,
        CMD_LSP_INLAY_HINTS,
        &LspInlayHintsReq {
            language_id: "rust".to_owned(),
            uri: file_uri,
            range: LspRangeDto {
                start: LspPosDto {
                    line: 0,
                    character: 0,
                },
                end: LspPosDto {
                    line: 10,
                    character: 0,
                },
            },
        },
    );
    assert_eq!(hints.hints.len(), 1);
    assert_eq!(hints.hints[0].label, ": u64");

    let ws_syms: LspWorkspaceSymbolsResp = call_json(
        &rt,
        CMD_LSP_WORKSPACE_SYMBOLS,
        &LspWorkspaceSymbolsReq {
            language_id: "rust".to_owned(),
            query: "compute".to_owned(),
        },
    );
    assert_eq!(ws_syms.symbols.len(), 1);
    assert_eq!(ws_syms.symbols[0].name, "compute_delta_hash");
    assert_eq!(ws_syms.symbols[0].kind, "function");
    assert!(
        ws_syms.symbols[0]
            .container_name
            .as_deref()
            .is_some_and(|c| !c.contains("ghp_1234567890abcdefghijklmnopqrstuvwx")),
        "expected secret token redacted in workspace symbol container_name: {:?}",
        ws_syms.symbols[0].container_name
    );

    let stopped: LspAckResp = call_json(
        &rt,
        CMD_LSP_STOP,
        &LspStopReq {
            language_id: "rust".to_owned(),
        },
    );
    assert!(stopped.ok);

    let _ = std::fs::remove_dir_all(&base);
}
