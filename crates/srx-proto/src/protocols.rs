//! `#![no_std]` + `alloc` surface projections for A2A tasks, AG-UI stream events,
//! and Sharbh LSP diagnostics shared across `srx-tui`, `srx-ui`, and `srx-web` (`ADR-0035`).

use crate::TrustRank;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};

/// Maximum A2A task summaries retained per surface state snapshot.
pub const MAX_SURFACE_A2A_TASKS: usize = 64;
/// Maximum AG-UI events retained per surface state snapshot.
pub const MAX_SURFACE_AG_UI_EVENTS: usize = 128;
/// Maximum LSP diagnostic entries retained per surface state snapshot.
pub const MAX_SURFACE_LSP_DIAGS: usize = 256;
/// Maximum UTF-8 bytes retained for a single protocol text summary/message field.
pub const MAX_PROTOCOL_TEXT_BYTES: usize = 512;

fn sanitize_protocol_text(raw: &str, max_bytes: usize) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        if crate::is_invisible_or_control(ch) {
            continue;
        }
        let needed = ch.len_utf8();
        if out.len().saturating_add(needed) > max_bytes {
            break;
        }
        out.push(ch);
    }
    out
}

/// Lifecycle state projected for an external A2A `v1.0` task.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
pub enum A2aTaskStatus {
    Submitted = 0,
    Working = 1,
    InputRequired = 2,
    Completed = 3,
    Failed = 4,
    Canceled = 5,
}

impl A2aTaskStatus {
    /// Returns a stable lowercase display label for UI surfaces.
    #[must_use]
    pub const fn as_label(self) -> &'static str {
        match self {
            Self::Submitted => "submitted",
            Self::Working => "working",
            Self::InputRequired => "input-required",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Canceled => "canceled",
        }
    }
}

/// Sanitized A2A task summary projected onto TUI, desktop UI, and web surfaces.
///
/// Remote A2A payloads are always clamped to [`TrustRank::UntrustedExternal`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct A2aTaskSummary {
    pub id: String,
    pub context_id: String,
    pub status: A2aTaskStatus,
    pub trust_rank: TrustRank,
    pub summary: String,
}

/// Compact `#![no_std]` projection of an `AG-UI` SSE lifecycle event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgUiSurfaceEvent {
    RunStarted {
        thread_id: String,
        run_id: String,
    },
    RunFinished {
        thread_id: String,
        run_id: String,
    },
    RunError {
        message: String,
        code: Option<String>,
    },
    TextDelta {
        message_id: String,
        delta: String,
    },
    ToolCallStart {
        tool_call_id: String,
        tool_call_name: String,
    },
    ToolCallEnd {
        tool_call_id: String,
    },
}

/// Compact `#![no_std]` diagnostic emitted by `SharbhLspServer` or external LSP workers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LspDiagSummary {
    pub uri: String,
    pub line: u32,
    pub character: u32,
    pub severity: u8,
    pub code: Option<String>,
    pub message: String,
}

/// Bounded multi-surface state holding sanitized A2A, AG-UI, and LSP protocol updates.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolSurfaceState {
    pub a2a_tasks: Vec<A2aTaskSummary>,
    pub ag_ui_events: Vec<AgUiSurfaceEvent>,
    pub lsp_diags: Vec<LspDiagSummary>,
}

impl ProtocolSurfaceState {
    /// Sanitizes, trust-clamps to `UntrustedExternal`, and upserts an A2A task summary.
    pub fn apply_a2a_task(&mut self, mut task: A2aTaskSummary) {
        task.id = sanitize_protocol_text(&task.id, 128);
        task.context_id = sanitize_protocol_text(&task.context_id, 128);
        task.summary = sanitize_protocol_text(&task.summary, MAX_PROTOCOL_TEXT_BYTES);
        task.trust_rank = TrustRank::UntrustedExternal;
        if let Some(existing) = self.a2a_tasks.iter_mut().find(|t| t.id == task.id) {
            *existing = task;
            return;
        }
        if self.a2a_tasks.len() >= MAX_SURFACE_A2A_TASKS {
            self.a2a_tasks.remove(0);
        }
        self.a2a_tasks.push(task);
    }

    /// Sanitizes and appends an AG-UI surface event within [`MAX_SURFACE_AG_UI_EVENTS`].
    pub fn apply_ag_ui_event(&mut self, event: AgUiSurfaceEvent) {
        let clean = match event {
            AgUiSurfaceEvent::RunStarted { thread_id, run_id } => AgUiSurfaceEvent::RunStarted {
                thread_id: sanitize_protocol_text(&thread_id, 128),
                run_id: sanitize_protocol_text(&run_id, 128),
            },
            AgUiSurfaceEvent::RunFinished { thread_id, run_id } => AgUiSurfaceEvent::RunFinished {
                thread_id: sanitize_protocol_text(&thread_id, 128),
                run_id: sanitize_protocol_text(&run_id, 128),
            },
            AgUiSurfaceEvent::RunError { message, code } => AgUiSurfaceEvent::RunError {
                message: sanitize_protocol_text(&message, MAX_PROTOCOL_TEXT_BYTES),
                code: code.map(|c| sanitize_protocol_text(&c, 64)),
            },
            AgUiSurfaceEvent::TextDelta { message_id, delta } => AgUiSurfaceEvent::TextDelta {
                message_id: sanitize_protocol_text(&message_id, 128),
                delta: sanitize_protocol_text(&delta, MAX_PROTOCOL_TEXT_BYTES),
            },
            AgUiSurfaceEvent::ToolCallStart {
                tool_call_id,
                tool_call_name,
            } => AgUiSurfaceEvent::ToolCallStart {
                tool_call_id: sanitize_protocol_text(&tool_call_id, 128),
                tool_call_name: sanitize_protocol_text(&tool_call_name, 128),
            },
            AgUiSurfaceEvent::ToolCallEnd { tool_call_id } => AgUiSurfaceEvent::ToolCallEnd {
                tool_call_id: sanitize_protocol_text(&tool_call_id, 128),
            },
        };
        if self.ag_ui_events.len() >= MAX_SURFACE_AG_UI_EVENTS {
            self.ag_ui_events.remove(0);
        }
        self.ag_ui_events.push(clean);
    }

    /// Sanitizes and appends an LSP diagnostic within [`MAX_SURFACE_LSP_DIAGS`].
    pub fn apply_lsp_diag(&mut self, mut diag: LspDiagSummary) {
        diag.uri = sanitize_protocol_text(&diag.uri, MAX_PROTOCOL_TEXT_BYTES);
        diag.severity = diag.severity.clamp(1, 4);
        diag.code = diag.code.map(|c| sanitize_protocol_text(&c, 64));
        diag.message = sanitize_protocol_text(&diag.message, MAX_PROTOCOL_TEXT_BYTES);
        if self.lsp_diags.len() >= MAX_SURFACE_LSP_DIAGS {
            self.lsp_diags.remove(0);
        }
        self.lsp_diags.push(diag);
    }

    /// Removes all projected LSP diagnostics matching `uri`.
    pub fn clear_lsp_uri(&mut self, uri: &str) {
        let clean = sanitize_protocol_text(uri, MAX_PROTOCOL_TEXT_BYTES);
        self.lsp_diags.retain(|d| d.uri != clean);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;

    #[test]
    fn sanitizes_clamps_trust_caps_rings_and_roundtrips() {
        let mut state = ProtocolSurfaceState::default();
        state.apply_a2a_task(A2aTaskSummary {
            id: "task-\u{202e}1".to_string(),
            context_id: "ctx-1".to_string(),
            status: A2aTaskStatus::Submitted,
            trust_rank: TrustRank::OperatorSigned,
            summary: "ok\x1b\u{200b}msg".to_string(),
        });
        assert_eq!(state.a2a_tasks.len(), 1);
        assert_eq!(state.a2a_tasks[0].id, "task-1");
        assert_eq!(state.a2a_tasks[0].summary, "okmsg");
        assert_eq!(state.a2a_tasks[0].trust_rank, TrustRank::UntrustedExternal);

        state.apply_ag_ui_event(AgUiSurfaceEvent::TextDelta {
            message_id: "m1".to_string(),
            delta: "hi\u{202e}!".to_string(),
        });
        state.apply_lsp_diag(LspDiagSummary {
            uri: "file:///src/lib.rs".to_string(),
            line: 2,
            character: 4,
            severity: 99,
            code: Some("BIDI\n01".to_string()),
            message: "trojan\u{202e} source".to_string(),
        });
        assert_eq!(state.lsp_diags[0].severity, 4);
        assert_eq!(state.lsp_diags[0].code.as_deref(), Some("BIDI01"));
        assert_eq!(state.lsp_diags[0].message, "trojan source");

        let json = serde_json::to_string(&state).unwrap_or_default();
        assert_eq!(
            serde_json::from_str::<ProtocolSurfaceState>(&json).ok(),
            Some(state.clone())
        );

        let bin = postcard::to_allocvec(&state).unwrap_or_default();
        assert_eq!(
            postcard::from_bytes::<ProtocolSurfaceState>(&bin).ok(),
            Some(state.clone())
        );

        state.clear_lsp_uri("file:///src/lib.rs");
        assert!(state.lsp_diags.is_empty());

        for i in 0..(MAX_SURFACE_A2A_TASKS + 4) {
            state.apply_a2a_task(A2aTaskSummary {
                id: alloc::format!("t-{i}"),
                context_id: "c".to_string(),
                status: A2aTaskStatus::Working,
                trust_rank: TrustRank::UntrustedExternal,
                summary: "x".to_string(),
            });
        }
        assert_eq!(state.a2a_tasks.len(), MAX_SURFACE_A2A_TASKS);
    }
}
