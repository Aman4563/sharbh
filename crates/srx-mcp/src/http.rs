//! Loopback-only, authenticated `StreamableHTTP` listener for inbound MCP.
//!
//! The listener answers each `POST` with one `application/json` body and offers no SSE
//! stream. `Host` and `Origin` checks run first and stop DNS rebinding from a browser.

use crate::policy::McpError;
use crate::wire::{
    MAX_JSON_NESTING_DEPTH, MAX_JSONRPC_FRAME_BYTES, negotiate_mcp_protocol_version,
    precheck_json_depth,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, VecDeque};
use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// Request path of the MCP endpoint.
pub const MCP_HTTP_PATH: &str = "/mcp";

const MIN_TOKEN_BYTES: usize = 32;
const MAX_HEAD_BYTES: usize = 8 * 1024;
const MAX_HEADER_LINES: usize = 64;
const MAX_CONNECTIONS: usize = 16;
const MAX_SESSIONS: usize = 64;
const IO_TIMEOUT: Duration = Duration::from_secs(5);
/// Time for the request head, and for the drain after the response.
const HEAD_DEADLINE: Duration = Duration::from_secs(2);
const REQUEST_DEADLINE: Duration = Duration::from_secs(15);
const READ_CHUNK_BYTES: usize = 4 * 1024;
const SINGLETON_HEADERS: &[&str] = &[
    "host",
    "origin",
    "authorization",
    "content-length",
    "content-type",
    "mcp-session-id",
    "mcp-protocol-version",
];

/// Returns a new 256-bit bearer token from the OS random source.
pub fn generate_bearer_token() -> Result<String, McpError> {
    random_hex::<32>()
}

fn ct_eq_bytes(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    std::hint::black_box(diff) == 0
}

fn random_hex<const N: usize>() -> Result<String, McpError> {
    let mut bytes = [0u8; N];
    getrandom::fill(&mut bytes).map_err(|e| McpError::TransportFailed {
        detail: format!("OS random source failed: {e}"),
    })?;
    let hex = bytes.iter().map(|b| format!("{b:02x}")).collect();
    bytes.fill(0);
    std::hint::black_box(&bytes);
    Ok(hex)
}

fn io_failed(context: &str, err: &std::io::Error) -> McpError {
    McpError::TransportFailed {
        detail: format!("{context}: {err}"),
    }
}

struct Reply {
    status: u16,
    headers: Vec<(&'static str, String)>,
    body: Vec<u8>,
}

impl Reply {
    fn status(status: u16) -> Self {
        Self {
            status,
            headers: Vec::new(),
            body: Vec::new(),
        }
    }

    fn with_header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }

    fn json(status: u16, body: Vec<u8>) -> Self {
        Self {
            status,
            headers: vec![("Content-Type", "application/json".to_owned())],
            body,
        }
    }

    fn encode(&self) -> Vec<u8> {
        let reason = match self.status {
            200 => "OK",
            202 => "Accepted",
            400 => "Bad Request",
            401 => "Unauthorized",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            408 => "Request Timeout",
            411 => "Length Required",
            413 => "Content Too Large",
            415 => "Unsupported Media Type",
            431 => "Request Header Fields Too Large",
            503 => "Service Unavailable",
            _ => "Internal Server Error",
        };
        let mut head = format!("HTTP/1.1 {} {reason}\r\n", self.status);
        for (name, value) in &self.headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        head.push_str(&format!(
            "Content-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
            self.body.len()
        ));
        let mut out = head.into_bytes();
        out.extend_from_slice(&self.body);
        out
    }
}

struct RequestHead {
    method: String,
    target: String,
    headers: BTreeMap<String, String>,
}

fn parse_head(raw: &[u8]) -> Option<RequestHead> {
    let text = std::str::from_utf8(raw).ok()?;
    let mut lines = text.split("\r\n");
    let mut request_line = lines.next()?.split(' ');
    let method = request_line.next()?.to_owned();
    let target = request_line.next()?.to_owned();
    if request_line.next() != Some("HTTP/1.1") || request_line.next().is_some() {
        return None;
    }
    let mut headers = BTreeMap::new();
    for (index, line) in lines.enumerate() {
        if index >= MAX_HEADER_LINES {
            return None;
        }
        let (name, value) = line.split_once(':')?;
        if name.is_empty() || !name.bytes().all(|b| b.is_ascii_graphic()) {
            return None;
        }
        if value
            .bytes()
            .any(|b| !(b == b'\t' || (0x20..=0x7e).contains(&b)))
        {
            return None;
        }
        let name = name.to_ascii_lowercase();
        if name == "transfer-encoding" {
            return None;
        }
        let repeated = headers
            .insert(name.clone(), value.trim().to_owned())
            .is_some();
        if repeated && SINGLETON_HEADERS.contains(&name.as_str()) {
            return None;
        }
    }
    Some(RequestHead {
        method,
        target,
        headers,
    })
}

/// Reads one chunk and appends it to `buf`. Returns the status to send on failure.
fn read_more(stream: &mut TcpStream, buf: &mut Vec<u8>, deadline: Instant) -> Result<(), u16> {
    let mut chunk = [0u8; READ_CHUNK_BYTES];
    while let Some(remaining) = deadline.checked_duration_since(Instant::now()) {
        if remaining.is_zero() {
            return Err(408);
        }
        let timeout = remaining.min(IO_TIMEOUT).max(Duration::from_millis(1));
        stream.set_read_timeout(Some(timeout)).map_err(|_| 500u16)?;
        match stream.read(&mut chunk) {
            Ok(0) => return Err(400),
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                return Ok(());
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(408),
        }
    }
    Err(408)
}

/// Bound loopback listener that serves one JSON-RPC message per `POST`.
pub struct LoopbackHttpServer {
    listener: TcpListener,
    addr: SocketAddr,
    token_sha256: [u8; 32],
    sessions: Mutex<VecDeque<String>>,
}

impl LoopbackHttpServer {
    /// Binds `addr`. Rejects a non-loopback address and a token shorter than 32 bytes.
    pub fn bind(addr: SocketAddr, bearer_token: &str) -> Result<Self, McpError> {
        if !addr.ip().is_loopback() {
            return Err(McpError::RemoteEndpointBlocked {
                server_id: crate::app_control::APP_CONTROL_SERVER_ID.to_owned(),
                reason: format!("inbound MCP listens on loopback only, not {addr}"),
            });
        }
        if bearer_token.len() < MIN_TOKEN_BYTES
            || !bearer_token.bytes().all(|b| b.is_ascii_graphic())
        {
            return Err(McpError::PolicyDenied {
                reason: format!("bearer token needs {MIN_TOKEN_BYTES} or more printable bytes"),
            });
        }
        let listener = TcpListener::bind(addr).map_err(|e| io_failed("bind", &e))?;
        let addr = listener
            .local_addr()
            .map_err(|e| io_failed("local address", &e))?;
        Ok(Self {
            listener,
            addr,
            token_sha256: Sha256::digest(bearer_token.as_bytes()).into(),
            sessions: Mutex::new(VecDeque::new()),
        })
    }

    /// Returns the bound address, with the assigned port when the request was port `0`.
    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    /// Accepts connections until the listener fails.
    ///
    /// `handler` receives one compact JSON message and returns the response message,
    /// or `None` for a notification.
    pub fn serve<H>(&self, handler: H) -> Result<(), McpError>
    where
        H: Fn(&[u8]) -> Option<Vec<u8>> + Sync,
    {
        let active = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            loop {
                let mut stream = match self.listener.accept() {
                    Ok((stream, _)) => stream,
                    Err(e)
                        if matches!(
                            e.kind(),
                            std::io::ErrorKind::ConnectionAborted | std::io::ErrorKind::Interrupted
                        ) =>
                    {
                        continue;
                    }
                    Err(e) => return Err(io_failed("accept", &e)),
                };
                if active.fetch_add(1, Ordering::SeqCst) >= MAX_CONNECTIONS {
                    active.fetch_sub(1, Ordering::SeqCst);
                    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
                    let _ = stream.write_all(&Reply::status(503).encode());
                    continue;
                }
                let (handler, active) = (&handler, &active);
                scope.spawn(move || {
                    self.serve_connection(stream, handler);
                    active.fetch_sub(1, Ordering::SeqCst);
                });
            }
        })
    }

    fn serve_connection<H>(&self, mut stream: TcpStream, handler: &H)
    where
        H: Fn(&[u8]) -> Option<Vec<u8>>,
    {
        if stream.set_read_timeout(Some(HEAD_DEADLINE)).is_err()
            || stream.set_write_timeout(Some(IO_TIMEOUT)).is_err()
        {
            return;
        }
        let deadline = Instant::now() + REQUEST_DEADLINE;
        let reply = self.respond(&mut stream, deadline, handler);
        // A write failure means the client left. There is nothing to report to it.
        if stream.write_all(&reply.encode()).is_err() {
            return;
        }
        let _ = stream.shutdown(Shutdown::Write);
        // Drain unread bytes so that the close does not reset the connection.
        let mut sink = [0u8; READ_CHUNK_BYTES];
        let mut drained = 0usize;
        let drain_deadline = deadline.min(Instant::now() + HEAD_DEADLINE);
        while drained < MAX_JSONRPC_FRAME_BYTES && Instant::now() < drain_deadline {
            match stream.read(&mut sink) {
                Ok(0) | Err(_) => break,
                Ok(n) => drained += n,
            }
        }
    }

    fn respond<H>(&self, stream: &mut TcpStream, deadline: Instant, handler: &H) -> Reply
    where
        H: Fn(&[u8]) -> Option<Vec<u8>>,
    {
        let mut buf = Vec::new();
        // An unauthenticated client gets a short time to send the head.
        let head_deadline = deadline.min(Instant::now() + HEAD_DEADLINE);
        let head_end = loop {
            if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                break end;
            }
            if buf.len() > MAX_HEAD_BYTES {
                return Reply::status(431);
            }
            if let Err(status) = read_more(stream, &mut buf, head_deadline) {
                return Reply::status(status);
            }
        };
        if head_end > MAX_HEAD_BYTES {
            return Reply::status(431);
        }
        let Some(head) = parse_head(&buf[..head_end]) else {
            return Reply::status(400);
        };
        if let Err(reply) = self.check_origin_and_auth(&head) {
            return reply;
        }
        if stream.set_read_timeout(Some(IO_TIMEOUT)).is_err() {
            return Reply::status(500);
        }
        if head.target != MCP_HTTP_PATH {
            return Reply::status(404);
        }
        let session = head.headers.get("mcp-session-id").map(String::as_str);
        match head.method.as_str() {
            "POST" => {}
            "DELETE" => return self.end_session(session),
            _ => return Reply::status(405).with_header("Allow", "POST, DELETE"),
        }
        let media_type = head
            .headers
            .get("content-type")
            .and_then(|v| v.split(';').next())
            .map(str::trim);
        if !media_type.is_some_and(|m| m.eq_ignore_ascii_case("application/json")) {
            return Reply::status(415);
        }
        let Some(length) = head.headers.get("content-length") else {
            return Reply::status(411);
        };
        if length.is_empty() || !length.bytes().all(|b| b.is_ascii_digit()) {
            return Reply::status(400);
        }
        let Some(length) = length
            .parse::<usize>()
            .ok()
            .filter(|n| *n <= MAX_JSONRPC_FRAME_BYTES)
        else {
            return Reply::status(413);
        };
        let mut body = buf.split_off(head_end + 4);
        while body.len() < length {
            if let Err(status) = read_more(stream, &mut body, deadline) {
                return Reply::status(status);
            }
        }
        body.truncate(length);
        if let Some(version) = head.headers.get("mcp-protocol-version")
            && negotiate_mcp_protocol_version(version).is_err()
        {
            return Reply::status(400);
        }
        self.dispatch(&body, session, handler)
    }

    fn check_origin_and_auth(&self, head: &RequestHead) -> Result<(), Reply> {
        let port = self.addr.port();
        let authorities = [
            self.addr.to_string(),
            format!("127.0.0.1:{port}"),
            format!("localhost:{port}"),
            format!("[::1]:{port}"),
        ];
        let is_local = |value: &str| authorities.iter().any(|a| a.eq_ignore_ascii_case(value));
        if !head.headers.get("host").is_some_and(|h| is_local(h)) {
            return Err(Reply::status(403));
        }
        if let Some(origin) = head.headers.get("origin")
            && !origin.strip_prefix("http://").is_some_and(is_local)
        {
            return Err(Reply::status(403));
        }
        // Compare digests so that the comparison time does not depend on the token.
        let presented = head
            .headers
            .get("authorization")
            .and_then(|v| v.strip_prefix("Bearer "))
            .map(|t| <[u8; 32]>::from(Sha256::digest(t.as_bytes())));
        if !presented.is_some_and(|digest| ct_eq_bytes(&digest, &self.token_sha256)) {
            return Err(Reply::status(401).with_header("WWW-Authenticate", "Bearer"));
        }
        Ok(())
    }

    fn dispatch<H>(&self, body: &[u8], session: Option<&str>, handler: &H) -> Reply
    where
        H: Fn(&[u8]) -> Option<Vec<u8>>,
    {
        let parse_error = || {
            Reply::json(
                400,
                br#"{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"invalid JSON"}}"#
                    .to_vec(),
            )
        };
        if precheck_json_depth(body, MAX_JSON_NESTING_DEPTH).is_err() {
            return parse_error();
        }
        let Ok(message) = serde_json::from_slice::<Value>(body) else {
            return parse_error();
        };
        let initialize = message.get("method").and_then(Value::as_str) == Some("initialize");
        if !initialize {
            match session {
                None => return Reply::status(400),
                Some(id) if !self.has_session(id) => return Reply::status(404),
                Some(_) => {}
            }
        }
        // Handlers read one message per line, so remove the client's formatting.
        let Ok(compact) = serde_json::to_vec(&message) else {
            return parse_error();
        };
        match handler(&compact) {
            None => Reply::status(202),
            Some(response) if initialize => match self.start_session() {
                Ok(id) => Reply::json(200, response).with_header("Mcp-Session-Id", id),
                Err(_) => Reply::status(500),
            },
            Some(response) => Reply::json(200, response),
        }
    }

    fn start_session(&self) -> Result<String, McpError> {
        let id = random_hex::<16>()?;
        let mut sessions = self
            .sessions
            .lock()
            .map_err(|_| McpError::TransportFailed {
                detail: "session table lock poisoned".to_owned(),
            })?;
        if sessions.len() >= MAX_SESSIONS {
            sessions.pop_front();
        }
        sessions.push_back(id.clone());
        Ok(id)
    }

    fn has_session(&self, id: &str) -> bool {
        self.sessions.lock().is_ok_and(|sessions| {
            let mut found = false;
            for s in sessions.iter() {
                found |= ct_eq_bytes(s.as_bytes(), id.as_bytes());
            }
            found
        })
    }

    fn end_session(&self, session: Option<&str>) -> Reply {
        let Some(id) = session else {
            return Reply::status(400);
        };
        let Ok(mut sessions) = self.sessions.lock() else {
            return Reply::status(500);
        };
        let before = sessions.len();
        sessions.retain(|s| !ct_eq_bytes(s.as_bytes(), id.as_bytes()));
        Reply::status(if sessions.len() < before { 200 } else { 404 })
    }
}
