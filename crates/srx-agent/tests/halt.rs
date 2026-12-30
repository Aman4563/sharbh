//! `srx-agent run` must report a run that halts before the final answer.

#![forbid(unsafe_code)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Serves the same HTTP reply to each request and returns the port.
fn serve(status: &'static str, body: String) -> std::io::Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port().to_string();
    std::thread::spawn(move || {
        while let Ok((mut stream, _)) = listener.accept() {
            let mut request = Vec::new();
            let mut chunk = [0u8; 4096];
            while let Ok(n @ 1..) = stream.read(&mut chunk) {
                request.extend_from_slice(&chunk[..n]);
                let text = String::from_utf8_lossy(&request);
                let Some((head, sent)) = text.split_once("\r\n\r\n") else {
                    continue;
                };
                let length = head
                    .lines()
                    .filter_map(|l| l.split_once(':'))
                    .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                    .and_then(|(_, v)| v.trim().parse::<usize>().ok())
                    .unwrap_or(0);
                if sent.len() >= length {
                    break;
                }
            }
            let _ = write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    Ok(port)
}

/// One `OpenAI` SSE reply with `content` as the assistant text.
fn reply(content: &str) -> String {
    let payload = serde_json::json!({
        "choices": [{ "delta": { "content": content }, "finish_reason": "stop" }],
        "usage": { "prompt_tokens": 10, "completion_tokens": 5 }
    });
    format!("data: {payload}\n\ndata: [DONE]\n\n")
}

/// Returns a port with no listener.
fn closed_port() -> std::io::Result<String> {
    Ok(TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port()
        .to_string())
}

fn run(tag: &str, port: &str, extra: &[&str]) -> std::io::Result<Output> {
    let workspace = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("halt-{tag}"));
    std::fs::create_dir_all(&workspace)?;
    Command::new(env!("CARGO_BIN_EXE_srx-agent"))
        .args(["run", "--model", "m", "--prompt", "p", "--port", port])
        .arg("--ephemeral-checkpoints")
        .arg("--workspace")
        .arg(&workspace)
        .args(extra)
        .output()
}

fn expect_halt(out: &Output, reason: &str) {
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "a halted run must fail: {stderr}");
    assert!(stderr.contains("halted"), "{stderr}");
    assert!(stderr.contains(reason), "{stderr}");
}

#[test]
fn a_run_without_a_model_server_fails_and_gives_the_reason() -> TestResult {
    let out = run("closed", &closed_port()?, &[])?;
    expect_halt(&out, "refused");
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "");
    Ok(())
}

#[test]
fn a_run_with_a_provider_error_fails_and_gives_the_status() -> TestResult {
    let port = serve("400 Bad Request", "\u{1b}[31mbad tool list".to_owned())?;
    let out = run("status", &port, &[])?;
    expect_halt(&out, "400");
    assert!(
        !out.stderr.contains(&0x1b),
        "the terminal must not get control characters"
    );
    Ok(())
}

#[test]
fn a_run_that_reaches_the_turn_limit_fails_and_gives_the_limit() -> TestResult {
    let call = serde_json::json!({
        "tool_calls": [{ "id": "w1", "name": "write_file",
            "arguments": { "path": "a.txt", "content": "changed\n" } }]
    });
    let port = serve("200 OK", reply(&call.to_string()))?;
    let out = run("limit", &port, &["--max-turns", "1"])?;
    expect_halt(&out, "max_turns (1)");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("write_file"), "{stdout}");
    Ok(())
}

/// `srxd` reads the JSON outcome and needs the success status.
#[test]
fn a_halted_json_run_keeps_the_success_status() -> TestResult {
    let out = run("json", &closed_port()?, &["--json"])?;
    assert!(out.status.success());
    let outcome: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    assert_eq!(outcome["halted"], true);
    Ok(())
}

#[test]
fn a_completed_run_prints_the_answer_and_succeeds() -> TestResult {
    let port = serve("200 OK", reply("all done"))?;
    let out = run("done", &port, &[])?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "all done");
    assert_eq!(stderr, "");
    Ok(())
}
