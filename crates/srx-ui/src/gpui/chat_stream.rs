//! Off-thread `"chat"` and `"approval"` push-stream coordinator (`design/workbench.md`).
//!
//! Coalesces streaming deltas within `16..=33 ms` (`<= 60 Hz`) via [`WorkerWakeupFn`], tracks the
//! `256`-event replay ring (`SnapshotReset`), gates `Dormant0Hz` strictly on dirty-frame arrival,
//! and caps elapsed-time ticks at `<= 1 Hz` when unoccluded.

use crate::daemon::{WorkerWakeupFn, set_strict_main_thread_ipc_guard};
use crate::gpui_app::SharbhDesktopView;
use srx_proto::{CHAT_EVENT_REPLAY_RING_CAP, ChatStreamEvent, ChatStreamEventKind};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// Minimum delta coalescing window (`16 ms`, ~60 Hz).
pub const CHAT_COALESCE_MIN_MS: u64 = 16;
/// Default delta coalescing window (`24 ms`, ~41 Hz).
pub const CHAT_COALESCE_DEFAULT_MS: u64 = 24;
/// Maximum delta coalescing window (`33 ms`, ~30 Hz).
pub const CHAT_COALESCE_MAX_MS: u64 = 33;
/// Minimum interval between unoccluded elapsed-time display updates (`1000 ms`, `<= 1 Hz`).
pub const ELAPSED_TIMER_MIN_INTERVAL_MS: u64 = 1_000;

/// Enables strict main-thread IPC assertions in debug and test builds.
pub fn enable_strict_main_thread_ipc_guard() {
    set_strict_main_thread_ipc_guard(cfg!(debug_assertions) || cfg!(test));
}

/// Summary of one drained coalesced batch ready for UI-thread application.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CoalescedChatBatch {
    pub events: Vec<ChatStreamEvent>,
    pub saw_snapshot_reset: bool,
    pub saw_approval_or_error: bool,
}

#[derive(Debug, Default)]
struct StreamInner {
    pending: VecDeque<ChatStreamEvent>,
    last_seq: u64,
    last_wakeup_ms: Option<u64>,
    last_elapsed_tick_ms: Option<u64>,
    dormant: bool,
    occluded: bool,
}

/// Thread-safe coalescing buffer bridging background `"chat"` / `"approval"` push threads to GPUI.
#[derive(Clone)]
pub struct ChatStreamCoordinator {
    inner: Arc<Mutex<StreamInner>>,
    coalesce_ms: u64,
    wakeup: Option<WorkerWakeupFn>,
}

impl ChatStreamCoordinator {
    /// Creates a coordinator with clamped coalescing window (`16..=33 ms`).
    #[must_use]
    pub fn new(coalesce_ms: u64, wakeup: Option<WorkerWakeupFn>) -> Self {
        Self {
            inner: Arc::new(Mutex::new(StreamInner::default())),
            coalesce_ms: coalesce_ms.clamp(CHAT_COALESCE_MIN_MS, CHAT_COALESCE_MAX_MS),
            wakeup,
        }
    }

    /// Updates `Dormant0Hz` and occlusion flags.
    pub fn set_visibility(&self, dormant: bool, occluded: bool) {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.dormant = dormant;
        g.occluded = occluded;
    }

    /// Returns the configured coalescing interval in milliseconds.
    #[must_use]
    pub const fn coalesce_ms(&self) -> u64 {
        self.coalesce_ms
    }

    /// Enqueues a pushed stream event at `now_ms`, waking the UI thread when permitted.
    ///
    /// Returns `true` when a wakeup signal was emitted.
    pub fn push_event(&self, event: ChatStreamEvent, now_ms: u64) -> bool {
        let should_wake = {
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            let urgent = matches!(
                event.kind,
                ChatStreamEventKind::TurnFailed { .. }
                    | ChatStreamEventKind::TurnCompleted { .. }
                    | ChatStreamEventKind::TurnCancelled
                    | ChatStreamEventKind::ApprovalRequired { .. }
                    | ChatStreamEventKind::SnapshotReset { .. }
            );
            if matches!(event.kind, ChatStreamEventKind::SnapshotReset { .. }) {
                g.pending.clear();
            } else if g.pending.len() >= CHAT_EVENT_REPLAY_RING_CAP {
                let _ = g.pending.pop_front();
            }
            g.last_seq = g.last_seq.max(event.seq);
            g.pending.push_back(event);

            if g.dormant && !urgent {
                // Dormant0Hz: never schedule idle wakeups for routine streaming deltas.
                false
            } else {
                let window_elapsed = g
                    .last_wakeup_ms
                    .is_none_or(|prev| now_ms.saturating_sub(prev) >= self.coalesce_ms);
                if urgent || window_elapsed {
                    g.last_wakeup_ms = Some(now_ms);
                    true
                } else {
                    false
                }
            }
        };

        if should_wake && let Some(wake) = &self.wakeup {
            wake();
        }
        should_wake
    }

    /// Drains all queued events into one UI-thread batch.
    #[must_use]
    pub fn drain_batch(&self) -> CoalescedChatBatch {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let mut batch = CoalescedChatBatch::default();
        while let Some(ev) = g.pending.pop_front() {
            if matches!(ev.kind, ChatStreamEventKind::SnapshotReset { .. }) {
                batch.saw_snapshot_reset = true;
            }
            if matches!(
                ev.kind,
                ChatStreamEventKind::TurnFailed { .. }
                    | ChatStreamEventKind::ApprovalRequired { .. }
            ) {
                batch.saw_approval_or_error = true;
            }
            batch.events.push(ev);
        }
        batch
    }

    /// Returns `true` when an elapsed-time UI tick is permitted (`<= 1 Hz`, unoccluded, non-dormant).
    #[must_use]
    pub fn allow_elapsed_timer_tick(&self, now_ms: u64) -> bool {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if g.dormant || g.occluded {
            return false;
        }
        let due = g
            .last_elapsed_tick_ms
            .is_none_or(|prev| now_ms.saturating_sub(prev) >= ELAPSED_TIMER_MIN_INTERVAL_MS);
        if due {
            g.last_elapsed_tick_ms = Some(now_ms);
        }
        due
    }

    /// Returns the highest sequence number observed so far for replay-cursor resync.
    #[must_use]
    pub fn last_seq(&self) -> u64 {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.last_seq
    }

    /// Returns the number of currently queued un-drained events.
    #[must_use]
    pub fn pending_len(&self) -> usize {
        let g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.pending.len()
    }
}

impl SharbhDesktopView {
    /// Drains coalesced push events from `chat_stream` into `chat_timeline`.
    pub fn drain_chat_stream_into_timeline(&mut self) -> CoalescedChatBatch {
        let batch = self.chat_stream.drain_batch();
        for ev in &batch.events {
            match &ev.kind {
                ChatStreamEventKind::TextDelta { text } => {
                    self.chat_composer_model.set_streaming(true);
                    self.chat_timeline.push_delta(text);
                }
                ChatStreamEventKind::ReasoningDelta { text } => {
                    self.chat_composer_model.set_streaming(true);
                    let _ = self.chat_timeline.push_thinking("Thinking", text);
                }
                ChatStreamEventKind::ToolCallStart { .. } => {
                    self.chat_composer_model.set_streaming(true);
                }
                ChatStreamEventKind::ToolCallOutput {
                    call_id,
                    inline_output,
                    cas_digest,
                    total_bytes,
                } => {
                    let body = inline_output
                        .clone()
                        .unwrap_or_else(|| format!("[spilled to CAS: {total_bytes} B]"));
                    let _ = self.chat_timeline.push_tool_output_with_cas(
                        format!("Tool {call_id}"),
                        body,
                        cas_digest.clone(),
                        *total_bytes,
                    );
                }
                ChatStreamEventKind::TurnCompleted { .. } => {
                    self.chat_composer_model.set_streaming(false);
                    self.chat_timeline.seal_turn();
                    self.last_chat_error = None;
                }
                ChatStreamEventKind::TurnCancelled => {
                    self.chat_composer_model.set_streaming(false);
                    self.chat_timeline.seal_turn();
                }
                ChatStreamEventKind::TurnFailed { code, message } => {
                    self.chat_composer_model.set_streaming(false);
                    self.chat_timeline.seal_turn();
                    self.last_chat_error = Some(crate::gpui_app::ChatTurnErrorBanner {
                        code: *code,
                        message: message.clone(),
                        turn_id: (!ev.turn_id.is_empty()).then(|| ev.turn_id.clone()),
                        allow_local_secret_override: false,
                    });
                    self.status_message = format!("{}: {}", code.recovery_label(), message);
                }
                _ => {}
            }
        }
        batch
    }

    /// Enables strict main-thread IPC assertions in debug and test builds.
    pub fn enable_chat_stream_guard(&self) {
        enable_strict_main_thread_ipc_guard();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::daemon::{BackendDriver, MockEchoBackendDriver};
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn text_ev(seq: u64, delta: &str) -> ChatStreamEvent {
        ChatStreamEvent {
            seq,
            session_id: "s-1".to_owned(),
            turn_id: "t-1".to_owned(),
            trust_tier: srx_proto::BackendTrustTier::NativeLocal,
            kind: ChatStreamEventKind::TextDelta {
                text: delta.to_owned(),
            },
        }
    }

    #[test]
    fn coalesces_deltas_caps_ring_and_respects_dormant_and_elapsed_timer() {
        let wakes = Arc::new(AtomicUsize::new(0));
        let wakes_cb = Arc::clone(&wakes);
        let coord = ChatStreamCoordinator::new(
            24,
            Some(Arc::new(move || {
                wakes_cb.fetch_add(1, Ordering::SeqCst);
            })),
        );

        assert!(coord.push_event(text_ev(1, "a"), 100));
        assert!(!coord.push_event(text_ev(2, "b"), 110));
        assert!(!coord.push_event(text_ev(3, "c"), 120));
        assert!(coord.push_event(text_ev(4, "d"), 125));
        assert_eq!(wakes.load(Ordering::SeqCst), 2);
        assert_eq!(coord.last_seq(), 4);

        let batch = coord.drain_batch();
        assert_eq!(batch.events.len(), 4);

        // Dormant0Hz suppresses routine deltas while allowing urgent errors/resets.
        coord.set_visibility(true, false);
        assert!(!coord.push_event(text_ev(5, "idle"), 500));
        assert!(!coord.allow_elapsed_timer_tick(2_000));
        assert!(coord.push_event(
            ChatStreamEvent {
                seq: 6,
                session_id: "s-1".to_owned(),
                turn_id: "t-1".to_owned(),
                trust_tier: srx_proto::BackendTrustTier::NativeLocal,
                kind: ChatStreamEventKind::SnapshotReset { latest_seq: 6 },
            },
            501,
        ));
        let reset_batch = coord.drain_batch();
        assert!(reset_batch.saw_snapshot_reset);
        assert_eq!(reset_batch.events.len(), 1);

        // Unoccluded elapsed timer ticks at most once per second.
        coord.set_visibility(false, false);
        assert!(coord.allow_elapsed_timer_tick(1_000));
        assert!(!coord.allow_elapsed_timer_tick(1_500));
        assert!(coord.allow_elapsed_timer_tick(2_000));
        coord.set_visibility(false, true);
        assert!(!coord.allow_elapsed_timer_tick(5_000));
    }

    #[test]
    fn coordinator_bridges_mock_echo_backend_driver() {
        let coord = ChatStreamCoordinator::new(CHAT_COALESCE_DEFAULT_MS, None);
        let coord_cb = coord.clone();
        let driver = MockEchoBackendDriver::new();
        driver
            .subscribe_events(
                0,
                Box::new(move |ev| {
                    let _ = coord_cb.push_event(ev, 0);
                }),
                None,
            )
            .unwrap_or_else(|e| panic!("subscribe: {e}"));
        let _ = driver
            .start_turn(&srx_proto::ChatPromptReq {
                session_id: "s-1".to_owned(),
                prompt: "hello".to_owned(),
                delivery: srx_proto::InboxDeliveryMode::Steer,
                agent_mode: "build".to_owned(),
                model_id: None,
                attachments: Vec::new(),
                btw: false,
            })
            .unwrap_or_else(|e| panic!("send: {e}"));
        let batch = coord.drain_batch();
        assert!(!batch.events.is_empty());
    }
}
