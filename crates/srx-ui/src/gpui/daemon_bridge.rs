//! Bounded async background IPC dispatcher, wakeup flag, and MCP DTO scrubbing
//! (`design/reliability.md` Phase 3).

use crate::gpui_app::SharbhDesktopView;
use srx_proto::{McpCallResp, McpGrantDto};

/// Zero-dependency async wakeup flag signaled by [`crate::daemon::DaemonWorker`].
#[derive(Default)]
pub(crate) struct WakeupFlag {
    state: std::sync::Mutex<(bool, Option<std::task::Waker>)>,
}

impl WakeupFlag {
    pub(crate) fn notify(&self) {
        let waker = {
            let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            guard.0 = true;
            guard.1.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }

    pub(crate) fn wait(&self) -> WakeupFuture<'_> {
        WakeupFuture { flag: self }
    }
}

pub(crate) struct WakeupFuture<'a> {
    flag: &'a WakeupFlag,
}

impl std::future::Future for WakeupFuture<'_> {
    type Output = ();

    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        let mut guard = self.flag.state.lock().unwrap_or_else(|e| e.into_inner());
        if guard.0 {
            guard.0 = false;
            guard.1 = None;
            std::task::Poll::Ready(())
        } else {
            guard.1 = Some(cx.waker().clone());
            std::task::Poll::Pending
        }
    }
}

pub(crate) type BgIpcApplyFn = Box<dyn FnOnce(&mut SharbhDesktopView) + Send + 'static>;
pub(crate) type BgIpcTask = Box<dyn FnOnce() -> BgIpcApplyFn + Send + 'static>;

pub(crate) const BG_IPC_QUEUE_CAP: usize = 64;

/// Bounded, lazily spawned background IPC dispatcher that runs blocking daemon RPCs
/// off the GPUI UI thread and marshals view mutations back via [`WakeupFlag`].
pub(crate) struct BgIpcDispatcher {
    tx: std::sync::Mutex<Option<std::sync::mpsc::SyncSender<BgIpcTask>>>,
    apply_tx: std::sync::mpsc::Sender<BgIpcApplyFn>,
    apply_rx: std::sync::Mutex<std::sync::mpsc::Receiver<BgIpcApplyFn>>,
    wakeup: std::sync::Arc<WakeupFlag>,
}

impl BgIpcDispatcher {
    pub(crate) fn new(wakeup: std::sync::Arc<WakeupFlag>) -> Self {
        let (apply_tx, apply_rx) = std::sync::mpsc::channel();
        Self {
            tx: std::sync::Mutex::new(None),
            apply_tx,
            apply_rx: std::sync::Mutex::new(apply_rx),
            wakeup,
        }
    }

    pub(crate) fn is_running(&self) -> bool {
        self.tx.lock().unwrap_or_else(|e| e.into_inner()).is_some()
    }

    pub(crate) fn submit(&self, task: BgIpcTask) -> bool {
        let mut guard = self.tx.lock().unwrap_or_else(|e| e.into_inner());
        if guard.is_none() {
            let (tx, rx) = std::sync::mpsc::sync_channel::<BgIpcTask>(BG_IPC_QUEUE_CAP);
            let apply_tx = self.apply_tx.clone();
            let wakeup = std::sync::Arc::clone(&self.wakeup);
            let spawned = std::thread::Builder::new()
                .name("srx-ui-bg-ipc".to_owned())
                .spawn(move || {
                    while let Ok(job) = rx.recv() {
                        let apply = job();
                        if apply_tx.send(apply).is_err() {
                            break;
                        }
                        wakeup.notify();
                    }
                });
            if spawned.is_err() {
                return false;
            }
            *guard = Some(tx);
        }
        match guard.as_ref() {
            Some(tx) => tx.try_send(task).is_ok(),
            None => false,
        }
    }

    pub(crate) fn take_pending(&self) -> Vec<BgIpcApplyFn> {
        let mut out = Vec::new();
        let guard = self.apply_rx.lock().unwrap_or_else(|e| e.into_inner());
        while let Ok(apply) = guard.try_recv() {
            out.push(apply);
        }
        out
    }
}

impl Drop for BgIpcDispatcher {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.tx.lock() {
            let _ = guard.take();
        }
    }
}

impl SharbhDesktopView {
    /// Dispatches a blocking daemon RPC onto the bounded background IPC worker thread.
    pub(crate) fn dispatch_bg_ipc<F>(&self, work: F) -> bool
    where
        F: FnOnce() -> BgIpcApplyFn + Send + 'static,
    {
        self.bg_ipc.submit(Box::new(work))
    }

    /// Drains completed background IPC apply callbacks without blocking.
    pub(crate) fn drain_bg_ipc_callbacks(&mut self) -> usize {
        let pending = self.bg_ipc.take_pending();
        let count = pending.len();
        for apply in pending {
            apply(self);
        }
        count
    }
}

pub(crate) fn scrub_mcp_text_bounded(text: &str, max_bytes: usize) -> String {
    use srx_policy::{LinearSecretMatcher, SecretMatcher};
    let (clean, _) = LinearSecretMatcher::new().redact(text);
    let stripped: String = clean
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if stripped.len() <= max_bytes {
        return stripped;
    }
    let mut end = max_bytes;
    while end > 0 && !stripped.is_char_boundary(end) {
        end -= 1;
    }
    stripped[..end].to_owned()
}

pub(crate) fn scrub_mcp_grant_dto(mut grant: McpGrantDto) -> McpGrantDto {
    grant.session_id = scrub_mcp_text_bounded(&grant.session_id, 96);
    grant.server_id = scrub_mcp_text_bounded(&grant.server_id, 96);
    grant.tool_name = scrub_mcp_text_bounded(&grant.tool_name, 96);
    grant.schema_digest_hex = scrub_mcp_text_bounded(&grant.schema_digest_hex, 64);
    grant.tool_fingerprint_hex = scrub_mcp_text_bounded(&grant.tool_fingerprint_hex, 64);
    grant
}

pub(crate) fn scrub_mcp_call_resp(mut resp: McpCallResp) -> McpCallResp {
    resp.session_id = scrub_mcp_text_bounded(&resp.session_id, 96);
    resp.server_id = scrub_mcp_text_bounded(&resp.server_id, 96);
    resp.tool_name = scrub_mcp_text_bounded(&resp.tool_name, 96);
    resp.policy_verdict = scrub_mcp_text_bounded(&resp.policy_verdict, 64);
    resp.result_json = scrub_mcp_text_bounded(&resp.result_json, 4_096);
    resp.error = resp.error.take().map(|e| scrub_mcp_text_bounded(&e, 240));
    resp.stderr_tail = resp
        .stderr_tail
        .take()
        .map(|s| scrub_mcp_text_bounded(&s, 512));
    resp
}
