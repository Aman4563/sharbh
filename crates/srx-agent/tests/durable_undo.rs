//! `/undo [turn_id]` from durable turn checkpoints after a process restart (`C-04`).

use async_trait::async_trait;
use srx_agent::{
    AccountHandle, AgentError, AgentLoopConfig, AgentLoopRunner, BuiltinWorkspaceTools,
    CancelToken, KeychainCheckpointKeys, LlmError, LlmRequest, LlmTransport, LlmUsage, StreamChunk,
    open_turn_checkpoints, parse_undo_command,
};
use srx_proto::SessionId;
use srx_sandbox_sys::keychain::{InMemoryKeychainStore, KeychainError, KeychainRef, KeychainStore};
use srx_store::{CheckpointKeyStore, TurnCheckpointStore};
use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

const ORIGINAL: &[u8] = b"key = ghp_1234567890abcdefghij1234567890abcdef\r\nline two\r\n";

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct Script(Mutex<VecDeque<String>>);

impl Script {
    fn new(replies: &[String]) -> Self {
        Self(Mutex::new(replies.iter().cloned().collect()))
    }

    fn next(&self) -> String {
        self.0
            .lock()
            .ok()
            .and_then(|mut q| q.pop_front())
            .unwrap_or_else(|| "done".to_owned())
    }
}

fn usage() -> LlmUsage {
    LlmUsage {
        input_tokens: 10,
        cached_input_tokens: 0,
        cache_creation_input_tokens: 0,
        output_tokens: 5,
        cache_miss_reason: None,
        estimated_usd_micros: 0,
    }
}

#[async_trait]
impl LlmTransport for Script {
    async fn complete(
        &self,
        _account: &AccountHandle,
        _req: LlmRequest,
    ) -> Result<(String, LlmUsage), LlmError> {
        Ok((self.next(), usage()))
    }

    async fn stream(
        &self,
        _account: &AccountHandle,
        _req: LlmRequest,
        _cancel: CancelToken,
    ) -> Result<(Vec<StreamChunk>, LlmUsage), LlmError> {
        let chunk = StreamChunk {
            seq: 1,
            text_delta: self.next(),
            done: true,
            usage: None,
        };
        Ok((vec![chunk], usage()))
    }

    async fn soft_unload(&self, _timeout_ms: u64) -> Result<(), LlmError> {
        Ok(())
    }
}

fn temp_dir(tag: &str) -> Result<PathBuf, std::io::Error> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("srx-agent-undo-{tag}-{nanos}-{seq}"));
    std::fs::create_dir_all(&dir)?;
    std::fs::canonicalize(&dir)
}

fn write_call(path: &str, content: &str) -> String {
    serde_json::json!({
        "tool_calls": [{ "id": format!("w-{path}-{}", content.len()), "name": "write_file",
            "arguments": { "path": path, "content": content } }]
    })
    .to_string()
}

/// A keyring that outlives each store, as the OS keyring outlives a process.
fn keys() -> Arc<dyn CheckpointKeyStore> {
    Arc::new(KeychainCheckpointKeys::new(InMemoryKeychainStore::new()))
}

struct Locked;

impl KeychainStore for Locked {
    fn write_secret(&self, _r: &KeychainRef, _s: &str) -> Result<(), KeychainError> {
        Err(KeychainError::LockedOrCanceled)
    }

    fn read_secret(&self, _r: &KeychainRef) -> Result<Zeroizing<String>, KeychainError> {
        Err(KeychainError::LockedOrCanceled)
    }

    fn delete_secret(&self, _r: &KeychainRef) -> Result<(), KeychainError> {
        Err(KeychainError::LockedOrCanceled)
    }
}

/// Runs one prompt in a fresh runner and drops it, as a process exit does.
async fn run_once(
    ws: &Path,
    state: &Path,
    keys: &Arc<dyn CheckpointKeyStore>,
    replies: &[String],
) -> Result<(), AgentError> {
    let cfg = AgentLoopConfig::for_workspace(ws.to_path_buf(), "mock");
    let mut runner = AgentLoopRunner::new(Script::new(replies), cfg)?
        .with_checkpoint_store(open_turn_checkpoints(state, ws, keys.clone())?);
    runner
        .run_prompt("edit files", CancelToken::new(), |_| {})
        .await?;
    Ok(())
}

fn restarted(
    ws: &Path,
    state: &Path,
    keys: &Arc<dyn CheckpointKeyStore>,
) -> Result<BuiltinWorkspaceTools, AgentError> {
    Ok(BuiltinWorkspaceTools::new(ws)?.with_checkpoint_store(
        open_turn_checkpoints(state, ws, keys.clone())?,
        SessionId([0u8; 16]),
    ))
}

#[tokio::test]
async fn undo_restores_exact_bytes_after_restart() -> TestResult {
    let ws = temp_dir("restart")?;
    let state = temp_dir("restart-state")?;
    let keys = keys();
    std::fs::write(ws.join("a.txt"), ORIGINAL)?;
    run_once(
        &ws,
        &state,
        &keys,
        &[
            write_call("a.txt", "first\n"),
            write_call("a.txt", "second\n"),
            write_call("dir/new.txt", "created\n"),
        ],
    )
    .await?;
    assert_eq!(std::fs::read(ws.join("a.txt"))?, b"second\n");

    let mut tools = restarted(&ws, &state, &keys)?;
    let report = tools.undo_turn_durable(None, false)?;
    assert_eq!(report.restored, vec!["a.txt".to_owned()]);
    assert_eq!(report.removed, vec!["dir/new.txt".to_owned()]);
    assert_eq!(std::fs::read(ws.join("a.txt"))?, ORIGINAL);
    assert!(!ws.join("dir/new.txt").exists());
    assert!(matches!(
        tools.undo_turn_durable(None, false),
        Err(AgentError::CheckpointNotFound { .. })
    ));
    Ok(())
}

#[tokio::test]
async fn each_prompt_is_one_turn_and_undo_walks_back() -> TestResult {
    let ws = temp_dir("walk")?;
    let state = temp_dir("walk-state")?;
    let keys = keys();
    std::fs::write(ws.join("a.txt"), "v0\n")?;
    run_once(&ws, &state, &keys, &[write_call("a.txt", "v1\n")]).await?;
    run_once(&ws, &state, &keys, &[write_call("a.txt", "v2 longer\n")]).await?;

    let mut tools = restarted(&ws, &state, &keys)?;
    // An older turn cannot silently discard a newer turn.
    assert!(tools.undo_turn_durable(Some(1), false).is_err());
    assert_eq!(std::fs::read(ws.join("a.txt"))?, b"v2 longer\n");
    assert_eq!(tools.undo_turn_durable(None, false)?.turn_id, 2);
    assert_eq!(std::fs::read(ws.join("a.txt"))?, b"v1\n");
    assert_eq!(tools.undo_turn_durable(Some(1), false)?.turn_id, 1);
    assert_eq!(std::fs::read(ws.join("a.txt"))?, b"v0\n");
    Ok(())
}

#[tokio::test]
async fn undo_refuses_to_overwrite_a_later_user_edit() -> TestResult {
    let ws = temp_dir("user-edit")?;
    let state = temp_dir("user-edit-state")?;
    let keys = keys();
    std::fs::write(ws.join("a.txt"), "v0\n")?;
    std::fs::write(ws.join("b.txt"), "b0\n")?;
    run_once(
        &ws,
        &state,
        &keys,
        &[write_call("b.txt", "b1\n"), write_call("a.txt", "v1\n")],
    )
    .await?;
    std::fs::write(ws.join("a.txt"), "user work\n")?;

    let mut tools = restarted(&ws, &state, &keys)?;
    assert!(matches!(
        tools.undo_turn_durable(None, false),
        Err(AgentError::PolicyDenied { .. })
    ));
    // No file changes when one file conflicts.
    assert_eq!(std::fs::read(ws.join("a.txt"))?, b"user work\n");
    assert_eq!(std::fs::read(ws.join("b.txt"))?, b"b1\n");
    tools.undo_turn_durable(None, true)?;
    assert_eq!(std::fs::read(ws.join("a.txt"))?, b"v0\n");
    assert_eq!(std::fs::read(ws.join("b.txt"))?, b"b0\n");
    Ok(())
}

#[tokio::test]
async fn full_checkpoint_store_blocks_the_edit() -> TestResult {
    let ws = temp_dir("full")?;
    let state = temp_dir("full-state")?;
    std::fs::write(ws.join("a.txt"), "v0\n")?;
    let cfg = AgentLoopConfig::for_workspace(ws.clone(), "mock");
    let script = Script::new(&[write_call("a.txt", "v1\n"), write_call("new.txt", "n\n")]);
    let store = TurnCheckpointStore::open_with_limits(&state.join("cp"), keys(), 0, 1024)?;
    let mut runner = AgentLoopRunner::new(script, cfg)?.with_checkpoint_store(store);
    runner
        .run_prompt("edit files", CancelToken::new(), |_| {})
        .await?;
    assert_eq!(std::fs::read(ws.join("a.txt"))?, b"v0\n");
    assert!(!ws.join("new.txt").exists());
    Ok(())
}

#[test]
fn parses_undo_slash_command() {
    assert_eq!(parse_undo_command("/undo"), Some(Ok(None)));
    assert_eq!(parse_undo_command("  /undo 7 "), Some(Ok(Some(7))));
    assert!(matches!(parse_undo_command("/undo x"), Some(Err(_))));
    assert!(matches!(parse_undo_command("/undo 1 2"), Some(Err(_))));
    assert_eq!(parse_undo_command("/undone"), None);
    assert_eq!(parse_undo_command("please /undo"), None);
}

/// Every byte under `dir`.
fn tree_bytes(dir: &Path) -> Result<Vec<u8>, std::io::Error> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            out.extend(tree_bytes(&path)?);
        } else {
            out.extend(std::fs::read(path)?);
        }
    }
    Ok(out)
}

fn holds_token(bytes: &[u8]) -> bool {
    bytes.windows(4).any(|w| w == b"ghp_")
}

#[tokio::test]
async fn unavailable_keyring_blocks_the_edit_and_stores_nothing() -> TestResult {
    let ws = temp_dir("locked")?;
    let state = temp_dir("locked-state")?;
    std::fs::write(ws.join("a.txt"), ORIGINAL)?;
    let locked: Arc<dyn CheckpointKeyStore> = Arc::new(KeychainCheckpointKeys::new(Locked));
    run_once(&ws, &state, &locked, &[write_call("a.txt", "changed\n")]).await?;
    assert_eq!(std::fs::read(ws.join("a.txt"))?, ORIGINAL);
    assert!(!holds_token(&tree_bytes(&state)?));
    Ok(())
}

fn cli(ws: &Path, state: &Path, args: &[&str]) -> std::io::Result<std::process::Output> {
    Command::new(env!("CARGO_BIN_EXE_srx-agent"))
        .args(args)
        .arg("--workspace")
        .arg(ws)
        .arg("--state-dir")
        .arg(state)
        .output()
}

/// The key of this store is not in the OS keyring, so the binary must refuse.
/// It reads the keyring and never writes it.
#[tokio::test]
async fn cli_lists_turns_and_refuses_undo_without_the_key() -> TestResult {
    let ws = temp_dir("cli")?;
    let state = temp_dir("cli-state")?;
    std::fs::write(ws.join("a.txt"), ORIGINAL)?;
    run_once(&ws, &state, &keys(), &[write_call("a.txt", "changed\n")]).await?;

    let listed = cli(&ws, &state, &["checkpoints", "--json"])?;
    assert!(listed.status.success());
    let turns: serde_json::Value = serde_json::from_slice(&listed.stdout)?;
    assert_eq!(turns["turns"][0]["turn_id"], 1);
    assert_eq!(turns["turns"][0]["files"][0], "a.txt");

    // `/undo` as a prompt takes the same path and needs no model endpoint.
    for args in [&["undo", "1"][..], &["run", "--prompt", "/undo"][..]] {
        let out = cli(&ws, &state, args)?;
        assert!(!out.status.success());
        let message = String::from_utf8_lossy(&out.stderr);
        assert!(message.contains("keyring"), "{message}");
        assert!(!holds_token(out.stderr.as_slice()));
        assert_eq!(std::fs::read(ws.join("a.txt"))?, b"changed\n");
    }
    Ok(())
}

/// Serves one scripted `OpenAI` SSE reply per request.
fn serve(replies: Vec<String>) -> std::io::Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port().to_string();
    std::thread::spawn(move || {
        for content in replies {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut request = Vec::new();
            let mut chunk = [0u8; 4096];
            while let Ok(n @ 1..) = stream.read(&mut chunk) {
                request.extend_from_slice(&chunk[..n]);
                let text = String::from_utf8_lossy(&request);
                let Some((head, body)) = text.split_once("\r\n\r\n") else {
                    continue;
                };
                let length = head
                    .lines()
                    .filter_map(|l| l.split_once(':'))
                    .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
                    .and_then(|(_, v)| v.trim().parse::<usize>().ok())
                    .unwrap_or(0);
                if body.len() >= length {
                    break;
                }
            }
            let payload = serde_json::json!({
                "choices": [{ "delta": { "content": content }, "finish_reason": "stop" }],
                "usage": { "prompt_tokens": 10, "completion_tokens": 5 }
            });
            let body = format!("data: {payload}\n\ndata: [DONE]\n\n");
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    Ok(port)
}

/// Full path through the real OS keyring. One binary writes and reads the key,
/// and `checkpoints --clear` removes it. Run with `--ignored`.
#[test]
#[ignore = "writes one item to the real OS keyring"]
fn cli_undo_restores_after_restart_with_the_os_keyring() -> TestResult {
    let ws = temp_dir("keyring")?;
    let state = temp_dir("keyring-state")?;
    std::fs::write(ws.join("a.txt"), ORIGINAL)?;
    let port = serve(vec![write_call("a.txt", "changed\n"), "done".to_owned()])?;
    let ran = cli(
        &ws,
        &state,
        &[
            "run", "--port", &port, "--model", "mock", "--prompt", "edit",
        ],
    )?;
    let message = String::from_utf8_lossy(&ran.stderr).into_owned();
    assert!(ran.status.success(), "{message}");
    assert_eq!(std::fs::read(ws.join("a.txt"))?, b"changed\n", "{message}");
    assert!(!holds_token(&tree_bytes(&state)?));

    let undone = cli(&ws, &state, &["undo", "--json"]);
    let cleared = cli(&ws, &state, &["checkpoints", "--clear"]);
    let undone = undone?;
    assert!(
        undone.status.success(),
        "{}",
        String::from_utf8_lossy(&undone.stderr)
    );
    assert_eq!(std::fs::read(ws.join("a.txt"))?, ORIGINAL);
    assert!(cleared?.status.success());
    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn restored_secrets_are_never_readable_by_others() -> TestResult {
    use std::os::unix::fs::PermissionsExt;
    let ws = temp_dir("mode")?;
    let state = temp_dir("mode-state")?;
    let keys = keys();
    let file = ws.join("a.txt");
    std::fs::write(&file, ORIGINAL)?;
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600))?;
    run_once(&ws, &state, &keys, &[write_call("a.txt", "changed\n")]).await?;
    std::fs::remove_file(&file)?;

    restarted(&ws, &state, &keys)?.undo_turn_durable(None, true)?;
    assert_eq!(std::fs::read(&file)?, ORIGINAL);
    assert_eq!(std::fs::metadata(&file)?.permissions().mode() & 0o077, 0);
    Ok(())
}

/// A state directory copied over another workspace must not act on it.
#[tokio::test]
async fn checkpoints_of_one_workspace_do_not_open_in_another() -> TestResult {
    let ws_a = temp_dir("scope-a")?;
    let ws_b = temp_dir("scope-b")?;
    let state = temp_dir("scope-state")?;
    let keys = keys();
    std::fs::write(ws_a.join("a.txt"), "secret of a\n")?;
    run_once(&ws_a, &state, &keys, &[write_call("a.txt", "v1\n")]).await?;
    drop(open_turn_checkpoints(&state, &ws_b, keys.clone())?);
    let stores: Vec<PathBuf> = std::fs::read_dir(state.join("undo"))?
        .map(|e| e.map(|e| e.path()))
        .collect::<Result<_, _>>()?;
    assert_eq!(stores.len(), 2);
    let (from, to) = if stores[0].join("blobs").read_dir()?.next().is_some() {
        (&stores[0], &stores[1])
    } else {
        (&stores[1], &stores[0])
    };
    std::fs::copy(from.join("checkpoints.db"), to.join("checkpoints.db"))?;
    for blob in std::fs::read_dir(from.join("blobs"))? {
        let blob = blob?;
        std::fs::copy(blob.path(), to.join("blobs").join(blob.file_name()))?;
    }
    std::fs::write(ws_b.join("a.txt"), "v1\n")?;

    let mut tools = restarted(&ws_b, &state, &keys)?;
    assert!(tools.undo_turn_durable(None, true).is_err());
    assert_eq!(std::fs::read(ws_b.join("a.txt"))?, b"v1\n");
    Ok(())
}
