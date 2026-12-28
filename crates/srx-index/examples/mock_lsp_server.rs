#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Pure-Rust deterministic mock LSP 3.18 server speaking `Content-Length` JSON-RPC 2.0.
//!
//! Used by `srxd/tests/lsp_live_rpc.rs` to verify end-to-end sandboxed LSP lifecycle,
//! hover, definition, completion, pull diagnostics secret scrubbing, code actions,
//! document symbols, formatting, and shutdown without external language servers.

use serde_json::{Value, json};
use srx_index::lsp_client::{decode_lsp_frame, encode_lsp_frame};
use std::io::{self, BufReader, Write};
use std::process::ExitCode;

fn send(writer: &mut impl Write, val: &Value) -> Result<(), String> {
    let wire = encode_lsp_frame(val).map_err(|e| e.to_string())?;
    writer
        .write_all(&wire)
        .and_then(|()| writer.flush())
        .map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = BufReader::new(stdin.lock());
    let mut writer = stdout.lock();

    loop {
        let msg = match decode_lsp_frame(&mut reader) {
            Ok(Some(v)) => v,
            Ok(None) => return ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("mock_lsp_server read error: {err}");
                return ExitCode::from(1);
            }
        };
        let Some(method) = msg.get("method").and_then(Value::as_str) else {
            continue;
        };
        let Some(id) = msg.get("id").cloned() else {
            // Notification (`initialized`, `didOpen`, `didChange`, `exit`).
            if method == "exit" {
                return ExitCode::SUCCESS;
            }
            continue;
        };
        let params = msg.get("params");

        let result = match method {
            "initialize" => json!({
                "capabilities": {
                    "positionEncoding": "utf-16",
                    "hoverProvider": true,
                    "definitionProvider": true,
                    "completionProvider": { "triggerCharacters": [".", ":"] },
                    "documentSymbolProvider": true,
                    "workspaceSymbolProvider": true,
                    "codeActionProvider": true,
                    "documentFormattingProvider": true,
                    "referencesProvider": true,
                    "renameProvider": true,
                    "signatureHelpProvider": { "triggerCharacters": ["(", ","] },
                    "inlayHintProvider": true,
                    "diagnosticProvider": {
                        "interFileDependencies": false,
                        "workspaceDiagnostics": false
                    }
                }
            }),
            "textDocument/hover" => json!({
                "contents": {
                    "kind": "markdown",
                    "value": "`fn compute_delta_hash() -> u64`"
                },
                "range": {
                    "start": { "line": 0, "character": 3 },
                    "end": { "line": 0, "character": 21 }
                }
            }),
            "textDocument/definition" => {
                let uri = params
                    .and_then(|p| p.get("textDocument"))
                    .and_then(|t| t.get("uri"))
                    .and_then(Value::as_str)
                    .unwrap_or("file:///src/lib.rs");
                json!([{
                    "uri": uri,
                    "range": {
                        "start": { "line": 0, "character": 0 },
                        "end": { "line": 0, "character": 21 }
                    }
                }])
            }
            "textDocument/completion" => json!({
                "isIncomplete": false,
                "items": [{
                    "label": "compute_delta_hash",
                    "kind": 3,
                    "detail": "fn() -> u64",
                    "insertText": "compute_delta_hash()"
                }]
            }),
            "textDocument/diagnostic" => json!({
                "kind": "full",
                "resultId": "rev-1",
                "items": [{
                    "range": {
                        "start": { "line": 0, "character": 0 },
                        "end": { "line": 0, "character": 5 }
                    },
                    "severity": 2,
                    "code": "W001",
                    "message": "leaked token=ghp_1234567890abcdefghijklmnopqrstuvwx"
                }]
            }),
            "textDocument/codeAction" => {
                let uri = params
                    .and_then(|p| p.get("textDocument"))
                    .and_then(|t| t.get("uri"))
                    .and_then(Value::as_str)
                    .unwrap_or("file:///src/lib.rs");
                json!([{
                    "title": "Import compute_delta_hash",
                    "kind": "quickfix",
                    "isPreferred": true,
                    "edit": {
                        "changes": {
                            uri: [{
                                "range": {
                                    "start": { "line": 0, "character": 0 },
                                    "end": { "line": 0, "character": 0 }
                                },
                                "newText": "use crate::compute_delta_hash;\n"
                            }]
                        }
                    }
                }])
            }
            "textDocument/documentSymbol" => json!([{
                "name": "compute_delta_hash",
                "kind": 12,
                "range": {
                    "start": { "line": 0, "character": 0 },
                    "end": { "line": 0, "character": 25 }
                },
                "selectionRange": {
                    "start": { "line": 0, "character": 3 },
                    "end": { "line": 0, "character": 21 }
                },
                "children": []
            }]),
            "textDocument/formatting" => json!([{
                "range": {
                    "start": { "line": 0, "character": 0 },
                    "end": { "line": 0, "character": 4 }
                },
                "newText": "fn"
            }]),
            "textDocument/references" => {
                let uri = params
                    .and_then(|p| p.get("textDocument"))
                    .and_then(|t| t.get("uri"))
                    .and_then(Value::as_str)
                    .unwrap_or("file:///src/lib.rs");
                json!([
                    {
                        "uri": uri,
                        "range": {
                            "start": { "line": 0, "character": 3 },
                            "end": { "line": 0, "character": 21 }
                        }
                    },
                    {
                        "uri": uri,
                        "range": {
                            "start": { "line": 4, "character": 8 },
                            "end": { "line": 4, "character": 26 }
                        }
                    }
                ])
            }
            "textDocument/rename" => {
                let uri = params
                    .and_then(|p| p.get("textDocument"))
                    .and_then(|t| t.get("uri"))
                    .and_then(Value::as_str)
                    .unwrap_or("file:///src/lib.rs");
                let new_name = params
                    .and_then(|p| p.get("newName"))
                    .and_then(Value::as_str)
                    .unwrap_or("renamed_sym");
                json!({
                    "changes": {
                        uri: [{
                            "range": {
                                "start": { "line": 0, "character": 3 },
                                "end": { "line": 0, "character": 21 }
                            },
                            "newText": new_name
                        }]
                    }
                })
            }
            "textDocument/signatureHelp" => json!({
                "signatures": [{
                    "label": "fn compute_delta_hash(seed: u64) -> u64",
                    "documentation": "doc token=ghp_1234567890abcdefghijklmnopqrstuvwx",
                    "parameters": [{ "label": "seed: u64" }]
                }],
                "activeSignature": 0,
                "activeParameter": 0
            }),
            "textDocument/inlayHint" => json!([{
                "position": { "line": 0, "character": 21 },
                "label": ": u64",
                "kind": 1
            }]),
            "workspace/symbol" => json!([{
                "name": "compute_delta_hash",
                "kind": 12,
                "location": {
                    "uri": "file:///src/lib.rs",
                    "range": {
                        "start": { "line": 0, "character": 0 },
                        "end": { "line": 0, "character": 25 }
                    }
                },
                "containerName": "mod secret=ghp_1234567890abcdefghijklmnopqrstuvwx"
            }]),
            "shutdown" => {
                let _ = send(
                    &mut writer,
                    &json!({ "jsonrpc": "2.0", "id": id, "result": null }),
                );
                return ExitCode::SUCCESS;
            }
            _ => Value::Null,
        };

        if let Err(err) = send(
            &mut writer,
            &json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        ) {
            eprintln!("mock_lsp_server write error: {err}");
            return ExitCode::from(1);
        }
    }
}
