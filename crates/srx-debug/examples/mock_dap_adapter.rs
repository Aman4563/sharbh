#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Pure-Rust deterministic mock DAP adapter speaking `Content-Length` JSON over stdio.
//!
//! Used by `srxd/tests/dap_live_rpc.rs` to verify real end-to-end DAP framing,
//! breakpoint acknowledgement, stepping, stack trace, variables, evaluation, and
//! secret redaction without external debugger dependencies.

use serde_json::json;
use srx_debug::{DapMessage, encode_dap_frame, read_dap_frame_from_bufread};
use std::io::{self, BufReader, Write};
use std::process::ExitCode;

fn send(writer: &mut impl Write, msg: &DapMessage) -> Result<(), String> {
    let wire = encode_dap_frame(msg).map_err(|e| e.to_string())?;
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
    let mut next_seq: u64 = 1;
    let mut next_bp_id: u64 = 1;

    let mut alloc_seq = || {
        let s = next_seq;
        next_seq = next_seq.saturating_add(1);
        s
    };

    loop {
        let msg = match read_dap_frame_from_bufread(&mut reader) {
            Ok(Some(m)) => m,
            Ok(None) => return ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("mock_dap_adapter read error: {err}");
                return ExitCode::from(1);
            }
        };
        let DapMessage::Request {
            seq: req_seq,
            command,
            arguments,
        } = msg
        else {
            continue;
        };

        let send_res = match command.as_str() {
            "initialize" => send(
                &mut writer,
                &DapMessage::Response {
                    seq: alloc_seq(),
                    request_seq: req_seq,
                    success: true,
                    command,
                    message: None,
                    body: Some(json!({ "supportsConfigurationDoneRequest": true })),
                },
            ),
            "launch" | "attach" => {
                let stop_on_entry = arguments
                    .as_ref()
                    .and_then(|a| a.get("stopOnEntry"))
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false);
                // Emit synthetic token to prove ANSI/secret scrubber redacts it before reaching srxd/UI.
                let out_ev = send(
                    &mut writer,
                    &DapMessage::Event {
                        seq: alloc_seq(),
                        event: "output".to_owned(),
                        body: Some(json!({
                            "category": "stdout",
                            "output": "boot ok token=ghp_1234567890abcdefghijklmnopqrstuvwx\n"
                        })),
                    },
                );
                if out_ev.is_err() {
                    out_ev
                } else {
                    let ev_res = if stop_on_entry {
                        send(
                            &mut writer,
                            &DapMessage::Event {
                                seq: alloc_seq(),
                                event: "stopped".to_owned(),
                                body: Some(json!({ "reason": "entry", "threadId": 1 })),
                            },
                        )
                    } else {
                        Ok(())
                    };
                    if ev_res.is_err() {
                        ev_res
                    } else {
                        send(
                            &mut writer,
                            &DapMessage::Response {
                                seq: alloc_seq(),
                                request_seq: req_seq,
                                success: true,
                                command,
                                message: None,
                                body: None,
                            },
                        )
                    }
                }
            }
            "configurationDone" => send(
                &mut writer,
                &DapMessage::Response {
                    seq: alloc_seq(),
                    request_seq: req_seq,
                    success: true,
                    command,
                    message: None,
                    body: None,
                },
            ),
            "setBreakpoints" => {
                let mut acked = Vec::new();
                if let Some(arr) = arguments
                    .as_ref()
                    .and_then(|a| a.get("breakpoints"))
                    .and_then(serde_json::Value::as_array)
                {
                    for bp in arr {
                        let line = bp
                            .get("line")
                            .and_then(serde_json::Value::as_u64)
                            .unwrap_or(1);
                        let id = next_bp_id;
                        next_bp_id = next_bp_id.saturating_add(1);
                        acked.push(json!({
                            "id": id,
                            "verified": true,
                            "line": line
                        }));
                    }
                }
                send(
                    &mut writer,
                    &DapMessage::Response {
                        seq: alloc_seq(),
                        request_seq: req_seq,
                        success: true,
                        command,
                        message: None,
                        body: Some(json!({ "breakpoints": acked })),
                    },
                )
            }
            "next" | "stepIn" | "stepOut" | "pause" => {
                let ev = send(
                    &mut writer,
                    &DapMessage::Event {
                        seq: alloc_seq(),
                        event: "stopped".to_owned(),
                        body: Some(json!({ "reason": "step", "threadId": 1 })),
                    },
                );
                if ev.is_err() {
                    ev
                } else {
                    send(
                        &mut writer,
                        &DapMessage::Response {
                            seq: alloc_seq(),
                            request_seq: req_seq,
                            success: true,
                            command,
                            message: None,
                            body: None,
                        },
                    )
                }
            }
            "continue" => {
                let ev = send(
                    &mut writer,
                    &DapMessage::Event {
                        seq: alloc_seq(),
                        event: "continued".to_owned(),
                        body: Some(json!({ "threadId": 1 })),
                    },
                );
                if ev.is_err() {
                    ev
                } else {
                    send(
                        &mut writer,
                        &DapMessage::Response {
                            seq: alloc_seq(),
                            request_seq: req_seq,
                            success: true,
                            command,
                            message: None,
                            body: Some(json!({ "allThreadsContinued": true })),
                        },
                    )
                }
            }
            "stackTrace" => send(
                &mut writer,
                &DapMessage::Response {
                    seq: alloc_seq(),
                    request_seq: req_seq,
                    success: true,
                    command,
                    message: None,
                    body: Some(json!({
                        "stackFrames": [{
                            "id": 1,
                            "name": "main",
                            "source": { "path": "src/main.rs" },
                            "line": 12,
                            "column": 1
                        }],
                        "totalFrames": 1
                    })),
                },
            ),
            "scopes" => send(
                &mut writer,
                &DapMessage::Response {
                    seq: alloc_seq(),
                    request_seq: req_seq,
                    success: true,
                    command,
                    message: None,
                    body: Some(json!({
                        "scopes": [{
                            "name": "Locals",
                            "variablesReference": 101,
                            "expensive": false
                        }]
                    })),
                },
            ),
            "variables" => send(
                &mut writer,
                &DapMessage::Response {
                    seq: alloc_seq(),
                    request_seq: req_seq,
                    success: true,
                    command,
                    message: None,
                    body: Some(json!({
                        "variables": [
                            {
                                "name": "count",
                                "value": "42",
                                "type": "i32",
                                "variablesReference": 0
                            },
                            {
                                "name": "secret_env",
                                "value": "sk-proj-secret1234567890abcdef",
                                "type": "String",
                                "variablesReference": 0
                            }
                        ]
                    })),
                },
            ),
            "evaluate" => {
                let expr = arguments
                    .as_ref()
                    .and_then(|a| a.get("expression"))
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("");
                let result = if expr.trim() == "count + 1" {
                    "43".to_owned()
                } else {
                    format!("eval:{expr}")
                };
                send(
                    &mut writer,
                    &DapMessage::Response {
                        seq: alloc_seq(),
                        request_seq: req_seq,
                        success: true,
                        command,
                        message: None,
                        body: Some(json!({
                            "result": result,
                            "type": "i32",
                            "variablesReference": 0
                        })),
                    },
                )
            }
            "disconnect" => {
                let _ = send(
                    &mut writer,
                    &DapMessage::Response {
                        seq: alloc_seq(),
                        request_seq: req_seq,
                        success: true,
                        command,
                        message: None,
                        body: None,
                    },
                );
                return ExitCode::SUCCESS;
            }
            _ => send(
                &mut writer,
                &DapMessage::Response {
                    seq: alloc_seq(),
                    request_seq: req_seq,
                    success: false,
                    command,
                    message: Some("unsupported command".to_owned()),
                    body: None,
                },
            ),
        };
        if let Err(err) = send_res {
            eprintln!("mock_dap_adapter write error: {err}");
            return ExitCode::from(1);
        }
    }
}
