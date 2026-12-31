#![forbid(unsafe_code)]

//! `srx-llm chat` reserves spend through the daemon before it sends a request.

#[cfg(unix)]
mod unix_tests {
    use srx_proto::rpc_kind::CMD_LLM_SPEND;
    use srx_proto::{
        FrameFlags, KIND_SERVER_HELLO, ProtoVersion, RpcEnvelope, SocketPlane, StreamSeqTracker,
        read_wire_frame, write_wire_frame,
    };
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};
    use std::sync::{Arc, Mutex};
    use std::thread;

    type Log = Arc<Mutex<Vec<String>>>;

    fn push(log: &Log, event: impl Into<String>) {
        log.lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(event.into());
    }

    fn temp_dir(tag: &str) -> PathBuf {
        // Keep the path short: macOS caps Unix socket paths near 104 bytes.
        let dir = std::env::temp_dir().join(format!("srx-cs-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        dir
    }

    /// Serves one admin connection and logs each spend operation.
    fn serve_admin(mut stream: UnixStream, log: &Log) {
        let mut rx = StreamSeqTracker::new();
        if read_wire_frame(&mut stream, true, &mut rx).is_err() {
            return;
        }
        // `ServerHello`: version 1.0, daemon nonce, no reconnect MAC, no caps.
        let mut body_bytes = vec![srx_proto::PROTO_MAJOR as u8, srx_proto::PROTO_MINOR as u8];
        body_bytes.extend_from_slice(&[9u8; 32]);
        body_bytes.extend_from_slice(&[0u8, 0u8]);
        let hello = RpcEnvelope {
            proto_version: ProtoVersion::CURRENT,
            kind: KIND_SERVER_HELLO,
            body_bytes,
            ext_bytes: Vec::new(),
        };
        let admin = SocketPlane::Admin;
        if write_wire_frame(&mut stream, admin, FrameFlags::empty(), 0, &hello, true).is_err()
            || read_wire_frame(&mut stream, true, &mut rx).is_err()
        {
            return;
        }
        let mut seq = 1u64;
        while let Ok((_, env)) = read_wire_frame(&mut stream, false, &mut rx) {
            assert_eq!(env.kind, CMD_LLM_SPEND);
            let req: serde_json::Value =
                serde_json::from_slice(&env.body_bytes).unwrap_or_default();
            push(log, req["op"].as_str().unwrap_or_default());
            let reply = RpcEnvelope {
                proto_version: ProtoVersion::CURRENT,
                kind: env.kind,
                body_bytes: b"{}".to_vec(),
                ext_bytes: env.ext_bytes,
            };
            let flags = FrameFlags::RESPONSE;
            if write_wire_frame(&mut stream, admin, flags, seq, &reply, false).is_err() {
                return;
            }
            seq += 1;
        }
    }

    fn spawn_admin(sock: &Path, log: Log) {
        let listener = UnixListener::bind(sock).unwrap_or_else(|e| panic!("bind: {e}"));
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                serve_admin(stream, &log);
            }
        });
    }

    /// Answers each connection with one chat completion.
    fn spawn_engine(listener: TcpListener, log: Log) {
        thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                push(&log, "request");
                let mut buf = [0u8; 16 * 1024];
                let _ = stream.read(&mut buf);
                let body = r#"{"choices":[{"message":{"content":"pong"}}]}"#;
                let _ = write!(
                    stream,
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\
                     content-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
    }

    fn chat(port: u16, admin_sock: &Path) -> Output {
        Command::new(env!("CARGO_BIN_EXE_srx-llm"))
            .args(["chat", "--model", "m", "--prompt", "ping", "--port"])
            .arg(port.to_string())
            .arg("--admin-sock")
            .arg(admin_sock)
            .output()
            .unwrap_or_else(|e| panic!("run srx-llm chat: {e}"))
    }

    fn bind_engine() -> (TcpListener, u16) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("bind: {e}"));
        let port = listener
            .local_addr()
            .unwrap_or_else(|e| panic!("addr: {e}"))
            .port();
        (listener, port)
    }

    #[test]
    fn chat_without_spend_store_sends_no_request() {
        let dir = temp_dir("down");
        let (listener, port) = bind_engine();
        let out = chat(port, &dir.join("admin.sock"));
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success(), "chat must fail closed");
        assert!(stderr.contains("spend reservation failed"), "{stderr}");
        assert!(
            stderr.contains("srx daemon start"),
            "no fix given: {stderr}"
        );
        listener
            .set_nonblocking(true)
            .unwrap_or_else(|e| panic!("nonblocking: {e}"));
        assert!(listener.accept().is_err(), "request sent without a row");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn chat_reserves_before_request_and_settles_after() {
        let dir = temp_dir("ok");
        let sock = dir.join("admin.sock");
        let log = Log::default();
        spawn_admin(&sock, Arc::clone(&log));
        let (listener, port) = bind_engine();
        spawn_engine(listener, Arc::clone(&log));

        let out = chat(port, &sock);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{stderr}");
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "pong");
        let events = log.lock().unwrap_or_else(|e| e.into_inner()).clone();
        assert_eq!(events, ["reserve", "request", "settle"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
