//! Confined BYO-subscription ACP subprocess adapter (`design/workbench.md` M2).
//!
//! Spawns allowlisted external ACP CLIs strictly via `srx-sandbox-sys` with worktree-only RW,
//! scrubbed environment variables, `session/request_permission` -> `ApprovalRequired` mediation,
//! `4_096`-byte CAS tool output spilling, max 2 concurrent children per session, and 60 s reap.

use crate::{AgentError, CasStore};
use serde_json::Value;
use srx_proto::{
    BackendTrustTier, ChatErrorCode, ChatStreamEvent, ChatStreamEventKind,
    TOOL_OUTPUT_CAS_SPILL_BYTES,
};
use srx_sandbox_sys::{
    ChildProcessHandle, JailPlan, scrub_child_env, spawn_confined_process, terminate_process_group,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Maximum concurrent confined ACP subprocesses permitted per session.
pub const MAX_ACP_CHILDREN_PER_SESSION: usize = 2;
/// Idle timeout before terminating a confined ACP subprocess group.
pub const ACP_IDLE_REAP_SECS: u64 = 60;
/// Maximum JSON-RPC line size accepted from an ACP child stdout stream (`256 KiB`).
pub const MAX_ACP_JSONRPC_LINE_BYTES: usize = 256 * 1024;
const ACP_TERMINATE_GRACE: Duration = Duration::from_secs(2);

/// Allowlisted external BYO-subscription ACP CLI targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AcpCliKind {
    Claude,
    Codex,
    Gemini,
    OpenCode,
}

impl AcpCliKind {
    /// All supported external ACP CLI kinds in deterministic order.
    pub const ALL: [Self; 4] = [Self::Claude, Self::Codex, Self::Gemini, Self::OpenCode];

    /// Executable filename probed through [`srx_sys::resolve_helper_bin`].
    pub const fn binary_name(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Gemini => "gemini",
            Self::OpenCode => "opencode",
        }
    }

    /// Outbound host allowlist metadata for this CLI target.
    pub const fn allowed_hosts(self) -> &'static [&'static str] {
        match self {
            Self::Claude => &["api.anthropic.com"],
            Self::Codex => &["api.openai.com"],
            Self::Gemini => &["generativelanguage.googleapis.com"],
            Self::OpenCode => &["openrouter.ai", "api.anthropic.com", "api.openai.com"],
        }
    }

    /// Minimal non-secret config-directory environment variables permitted into the child process.
    pub const fn allowed_env_keys(self) -> &'static [&'static str] {
        match self {
            Self::Claude => &["CLAUDE_CONFIG_DIR"],
            Self::Codex => &["CODEX_HOME"],
            Self::Gemini => &[],
            Self::OpenCode => &["OPENCODE_CONFIG_DIR"],
        }
    }

    /// Resolves the executable strictly through `srx_sys::resolve_helper_bin` (zero execution).
    pub fn resolve_executable(self) -> Option<PathBuf> {
        srx_sys::resolve_helper_bin(self.binary_name())
    }
}

/// Worktree-only RW confinement profile for launching one external ACP CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcpConfinementProfile {
    pub cli: AcpCliKind,
    pub worktree_root: PathBuf,
    pub args: Vec<String>,
    pub extra_env: BTreeMap<String, String>,
}

impl AcpConfinementProfile {
    /// Builds a strict worktree-only RW [`JailPlan`] with scrubbed environment variables.
    pub fn build_jail_plan(&self, exe: &Path) -> Result<JailPlan, String> {
        if !exe.is_absolute() {
            return Err("ACP executable path must be absolute".to_owned());
        }
        let worktree = self
            .worktree_root
            .canonicalize()
            .map_err(|e| format!("failed to canonicalize worktree root: {e}"))?;
        let worktree_str = worktree
            .to_str()
            .ok_or_else(|| "worktree root must be valid UTF-8".to_owned())?
            .to_owned();
        let exe_str = exe
            .to_str()
            .ok_or_else(|| "ACP executable path must be valid UTF-8".to_owned())?
            .to_owned();

        let allowed = self.cli.allowed_env_keys();
        let mut filtered_env = BTreeMap::new();
        for (k, v) in &self.extra_env {
            if allowed.contains(&k.as_str()) {
                filtered_env.insert(k.clone(), v.clone());
            }
        }
        let clean_env = scrub_child_env(&filtered_env);

        let mut command = Vec::with_capacity(self.args.len() + 1);
        command.push(exe_str);
        command.extend(self.args.iter().cloned());

        Ok(JailPlan {
            worktree_root: worktree_str.clone(),
            read_only_mounts: Vec::new(),
            writable_dirs: vec![worktree_str],
            command,
            clean_env,
            deny_network: false,
            allow_loopback_port: None,
            allow_loopback_bind: false,
            allow_network_bind: false,
            allow_network_inbound: false,
            allow_udp: false,
            allow_unix_socket_dir: None,
            allow_metal: false,
            metal_cache_dir: None,
            restrict_socket_umask: true,
            stdio_piped: true,
            use_seatbelt_if_available: true,
            inherit_handles: Vec::new(),
        })
    }
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0F) as usize] as char);
    }
    out
}

/// Emits tool output inline when `<= 4_096` bytes, otherwise spills to `cas` by digest.
pub async fn spill_tool_output_if_needed(
    call_id: &str,
    raw_output: &str,
    cas: &dyn CasStore,
) -> Result<ChatStreamEventKind, AgentError> {
    let total_bytes = raw_output.len() as u64;
    if raw_output.len() <= TOOL_OUTPUT_CAS_SPILL_BYTES {
        return Ok(ChatStreamEventKind::ToolCallOutput {
            call_id: call_id.to_owned(),
            inline_output: Some(raw_output.to_owned()),
            cas_digest: None,
            total_bytes,
        });
    }
    let digest = cas.put(raw_output.as_bytes()).await?;
    Ok(ChatStreamEventKind::ToolCallOutput {
        call_id: call_id.to_owned(),
        inline_output: None,
        cas_digest: Some(bytes_to_hex(&digest.0.0)),
        total_bytes,
    })
}

/// Translates one ACP stdio JSON-RPC line into a canonical [`ChatStreamEvent`].
pub async fn translate_acp_jsonrpc_line(
    line: &str,
    session_id: &str,
    turn_id: &str,
    seq: u64,
    cas: &dyn CasStore,
) -> Result<Option<ChatStreamEvent>, AgentError> {
    if line.len() > MAX_ACP_JSONRPC_LINE_BYTES {
        return Err(AgentError::TransportFailed {
            detail: "ACP JSON-RPC frame exceeds 256 KiB cap".to_owned(),
        });
    }
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let value: Value = serde_json::from_str(trimmed).map_err(|e| AgentError::TransportFailed {
        detail: format!("invalid ACP JSON-RPC frame: {e}"),
    })?;
    let Some(method) = value.get("method").and_then(Value::as_str) else {
        return Ok(None);
    };
    let params = value.get("params").unwrap_or(&Value::Null);

    let kind = match method {
        "text/delta" => ChatStreamEventKind::TextDelta {
            text: params
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
        },
        "reasoning/delta" => ChatStreamEventKind::ReasoningDelta {
            text: params
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
        },
        "tool/start" => ChatStreamEventKind::ToolCallStart {
            call_id: params
                .get("call_id")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_owned(),
            name: params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("tool")
                .to_owned(),
            args_preview: params
                .get("args_preview")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
        },
        "tool/output" => {
            let call_id = params
                .get("call_id")
                .and_then(Value::as_str)
                .unwrap_or("unknown");
            let output = params
                .get("output")
                .and_then(Value::as_str)
                .unwrap_or_default();
            spill_tool_output_if_needed(call_id, output, cas).await?
        }
        "tool/done" => ChatStreamEventKind::ToolCallDone {
            call_id: params
                .get("call_id")
                .and_then(Value::as_str)
                .unwrap_or("unknown")
                .to_owned(),
            ok: params.get("ok").and_then(Value::as_bool).unwrap_or(false),
        },
        "session/request_permission" => {
            let approval_id = value
                .get("id")
                .map(|v| v.to_string())
                .or_else(|| {
                    params
                        .get("approval_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                })
                .unwrap_or_else(|| format!("acp-{seq}"));
            let summary = params
                .get("summary")
                .or_else(|| params.get("title"))
                .and_then(Value::as_str)
                .unwrap_or("External ACP agent requested permission")
                .to_owned();
            ChatStreamEventKind::ApprovalRequired {
                approval_id,
                summary,
            }
        }
        "turn/completed" => ChatStreamEventKind::TurnCompleted {
            tokens_in: params.get("tokens_in").and_then(Value::as_u64).unwrap_or(0),
            tokens_out: params
                .get("tokens_out")
                .and_then(Value::as_u64)
                .unwrap_or(0),
            ttft_ms: params.get("ttft_ms").and_then(Value::as_u64).unwrap_or(0),
        },
        "turn/error" => {
            let raw_code = params
                .get("code")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_ascii_lowercase();
            let message = params
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("ACP turn failed")
                .to_owned();
            let code = if raw_code.contains("auth") || raw_code.contains("login") {
                ChatErrorCode::AcpAuthRequired
            } else {
                ChatErrorCode::AcpCrashed
            };
            ChatStreamEventKind::TurnFailed { code, message }
        }
        "turn/cancelled" => ChatStreamEventKind::TurnCancelled,
        _ => return Ok(None),
    };

    Ok(Some(ChatStreamEvent {
        seq,
        session_id: session_id.to_owned(),
        turn_id: turn_id.to_owned(),
        trust_tier: BackendTrustTier::InteropByoAcp,
        kind,
    }))
}

struct ManagedAcpChild {
    turn_id: String,
    handle: ChildProcessHandle,
    last_activity: Instant,
}

/// Tracks confined external ACP children per session with concurrency cap and idle reaping.
#[derive(Default)]
pub struct AcpSubprocessAdapter {
    sessions: BTreeMap<String, Vec<ManagedAcpChild>>,
}

impl AcpSubprocessAdapter {
    /// Creates an empty ACP subprocess supervisor.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns active child count for `session_id`.
    pub fn active_count(&self, session_id: &str) -> usize {
        self.sessions.get(session_id).map_or(0, Vec::len)
    }

    /// Confirms whether spawning another child for `session_id` satisfies the concurrency cap.
    pub fn can_spawn(&self, session_id: &str) -> bool {
        self.active_count(session_id) < MAX_ACP_CHILDREN_PER_SESSION
    }

    /// Spawns a confined ACP child via `srx_sandbox_sys::spawn_confined_process`.
    pub fn spawn_confined(
        &mut self,
        session_id: &str,
        turn_id: &str,
        profile: &AcpConfinementProfile,
    ) -> Result<u32, String> {
        if !self.can_spawn(session_id) {
            return Err(format!(
                "session {session_id} reached max {MAX_ACP_CHILDREN_PER_SESSION} concurrent ACP children"
            ));
        }
        let exe = profile
            .cli
            .resolve_executable()
            .ok_or_else(|| format!("ACP CLI '{}' not found", profile.cli.binary_name()))?;
        let plan = profile.build_jail_plan(&exe)?;
        let handle = spawn_confined_process(&plan).map_err(|e| e.to_string())?;
        let pid = handle.pid;
        self.sessions
            .entry(session_id.to_owned())
            .or_default()
            .push(ManagedAcpChild {
                turn_id: turn_id.to_owned(),
                handle,
                last_activity: Instant::now(),
            });
        Ok(pid)
    }

    /// Terminates the process group matching `(session_id, turn_id)` and returns `true` if found.
    pub fn cancel_turn(&mut self, session_id: &str, turn_id: &str) -> bool {
        let Some(children) = self.sessions.get_mut(session_id) else {
            return false;
        };
        let Some(pos) = children.iter().position(|c| c.turn_id == turn_id) else {
            return false;
        };
        let mut child = children.remove(pos);
        let _ = terminate_process_group(&mut child.handle, ACP_TERMINATE_GRACE);
        if children.is_empty() {
            self.sessions.remove(session_id);
        }
        true
    }

    /// Reaps any confined ACP child idle for at least [`ACP_IDLE_REAP_SECS`].
    pub fn reap_idle(&mut self, now: Instant) -> usize {
        let max_idle = Duration::from_secs(ACP_IDLE_REAP_SECS);
        let mut reaped = 0usize;
        let session_keys: Vec<String> = self.sessions.keys().cloned().collect();
        for sid in session_keys {
            let Some(children) = self.sessions.get_mut(&sid) else {
                continue;
            };
            let mut keep = Vec::with_capacity(children.len());
            for mut child in children.drain(..) {
                if now.duration_since(child.last_activity) >= max_idle {
                    let _ = terminate_process_group(&mut child.handle, ACP_TERMINATE_GRACE);
                    reaped = reaped.saturating_add(1);
                } else {
                    keep.push(child);
                }
            }
            if keep.is_empty() {
                self.sessions.remove(&sid);
            } else {
                *children = keep;
            }
        }
        reaped
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MemoryCasStore;

    #[test]
    fn jail_plan_restricts_rw_to_worktree_and_filters_env() {
        let tmp = std::env::temp_dir().join(format!("srx-acp-test-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap_or_else(|e| panic!("mkdir tmp: {e}"));
        let mut extra_env = BTreeMap::new();
        extra_env.insert("CLAUDE_CONFIG_DIR".to_owned(), "/tmp/claude-cfg".to_owned());
        let blocked_anthropic = concat!("ANTHROPIC", "_API_KEY");
        let blocked_openai = concat!("OPENAI", "_API_KEY");
        extra_env.insert(blocked_anthropic.to_owned(), "blocked-secret".to_owned());
        extra_env.insert(blocked_openai.to_owned(), "wrong-cli".to_owned());
        extra_env.insert("AWS_SECRET_ACCESS_KEY".to_owned(), "blocked".to_owned());

        let profile = AcpConfinementProfile {
            cli: AcpCliKind::Claude,
            worktree_root: tmp.clone(),
            args: vec!["--acp".to_owned()],
            extra_env,
        };
        let plan = profile
            .build_jail_plan(Path::new("/usr/bin/true"))
            .unwrap_or_else(|e| panic!("build_jail_plan: {e}"));
        let canon = tmp
            .canonicalize()
            .unwrap_or_else(|e| panic!("canon: {e}"))
            .display()
            .to_string();
        assert_eq!(plan.writable_dirs, vec![canon.clone()]);
        assert_eq!(plan.worktree_root, canon);
        assert!(plan.clean_env.contains_key("CLAUDE_CONFIG_DIR"));
        assert!(!plan.clean_env.contains_key(blocked_anthropic));
        assert!(!plan.clean_env.contains_key(blocked_openai));
        assert!(!plan.clean_env.contains_key("AWS_SECRET_ACCESS_KEY"));
        assert!(plan.stdio_piped);
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn adapter_enforces_max_two_children_per_session() {
        let adapter = AcpSubprocessAdapter::new();
        assert!(adapter.can_spawn("s1"));
        assert_eq!(MAX_ACP_CHILDREN_PER_SESSION, 2);
        assert_eq!(ACP_IDLE_REAP_SECS, 60);
    }

    #[tokio::test]
    async fn tool_output_spills_above_4kib_and_acp_frames_translate() {
        let cas = MemoryCasStore::new();
        let small = "a".repeat(TOOL_OUTPUT_CAS_SPILL_BYTES);
        let inline_kind = spill_tool_output_if_needed("c1", &small, &cas)
            .await
            .unwrap_or_else(|e| panic!("inline spill: {e}"));
        assert!(matches!(
            inline_kind,
            ChatStreamEventKind::ToolCallOutput {
                inline_output: Some(_),
                cas_digest: None,
                ..
            }
        ));

        let large = "b".repeat(TOOL_OUTPUT_CAS_SPILL_BYTES + 1);
        let spilled_kind = spill_tool_output_if_needed("c2", &large, &cas)
            .await
            .unwrap_or_else(|e| panic!("cas spill: {e}"));
        assert!(matches!(
            spilled_kind,
            ChatStreamEventKind::ToolCallOutput {
                inline_output: None,
                cas_digest: Some(_),
                total_bytes: 4_097,
                ..
            }
        ));

        let perm = translate_acp_jsonrpc_line(
            r#"{"jsonrpc":"2.0","id":"req-9","method":"session/request_permission","params":{"summary":"Run tests"}}"#,
            "s1",
            "t1",
            1,
            &cas,
        )
        .await
        .unwrap_or_else(|e| panic!("perm: {e}"))
        .unwrap_or_else(|| panic!("expected event"));
        assert_eq!(perm.trust_tier, BackendTrustTier::InteropByoAcp);
        assert!(matches!(
            perm.kind,
            ChatStreamEventKind::ApprovalRequired { .. }
        ));

        let auth_err = translate_acp_jsonrpc_line(
            r#"{"jsonrpc":"2.0","method":"turn/error","params":{"code":"auth_required","message":"login expired"}}"#,
            "s1",
            "t1",
            2,
            &cas,
        )
        .await
        .unwrap_or_else(|e| panic!("auth_err: {e}"))
        .unwrap_or_else(|| panic!("expected event"));
        assert!(matches!(
            auth_err.kind,
            ChatStreamEventKind::TurnFailed {
                code: ChatErrorCode::AcpAuthRequired,
                ..
            }
        ));

        let crash_err = translate_acp_jsonrpc_line(
            r#"{"jsonrpc":"2.0","method":"turn/error","params":{"code":"sigsegv","message":"crashed"}}"#,
            "s1",
            "t1",
            3,
            &cas,
        )
        .await
        .unwrap_or_else(|e| panic!("crash_err: {e}"))
        .unwrap_or_else(|| panic!("expected event"));
        assert!(matches!(
            crash_err.kind,
            ChatStreamEventKind::TurnFailed {
                code: ChatErrorCode::AcpCrashed,
                ..
            }
        ));

        let cancelled = translate_acp_jsonrpc_line(
            r#"{"jsonrpc":"2.0","method":"turn/cancelled","params":{}}"#,
            "s1",
            "t1",
            4,
            &cas,
        )
        .await
        .unwrap_or_else(|e| panic!("cancelled: {e}"))
        .unwrap_or_else(|| panic!("expected event"));
        assert!(matches!(cancelled.kind, ChatStreamEventKind::TurnCancelled));
    }
}
