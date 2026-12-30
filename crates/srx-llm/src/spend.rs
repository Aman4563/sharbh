//! Writes `spend_reservations` rows through `srxd` (`CMD_LLM_SPEND`).
//!
//! The `serve` worker and the `chat` command have no database handle, so each
//! provider call reserves a row here before dispatch and closes it afterwards.

use crate::client::SrxdWorkerClient;
use crate::lease::spend_leg_id;
use crate::quota::system_now_ns;
use crate::types::LlmError;
use srx_proto::rpc_kind::CMD_LLM_SPEND;
use srx_proto::{LlmSpendRequest, LocalRpcClient, SocketPlane};
use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

const SPEND_RPC_TIMEOUT: Duration = Duration::from_secs(5);
/// Lifetime of a row that no close call reaches.
const DAEMON_LEG_TTL_NS: i64 = 3_600_000_000_000;
const MAX_SPEND_LABEL_BYTES: usize = 256;

fn check_spend_label(field: &str, raw: &str) -> Result<(), LlmError> {
    if raw.is_empty()
        || raw.len() > MAX_SPEND_LABEL_BYTES
        || raw
            .chars()
            .any(|c| c.is_control() || srx_proto::is_invisible_format(c))
    {
        return Err(store_failed(format!("invalid {field}")));
    }
    Ok(())
}

/// Daemon connection that carries spend transitions.
#[derive(Clone)]
pub enum SpendChannel {
    /// The registered worker connection of `srx-llm serve`.
    Worker(SrxdWorkerClient),
    /// The path of the daemon admin socket.
    Admin(PathBuf),
}

impl SpendChannel {
    async fn send(&self, req: LlmSpendRequest) -> Result<(), String> {
        let call = async {
            match self {
                Self::Worker(client) => client
                    .call_json::<_, serde_json::Value>(CMD_LLM_SPEND, &req)
                    .await
                    .map(|_| ())
                    .map_err(|e| e.to_string()),
                Self::Admin(sock) => {
                    let sock = sock.clone();
                    let body = serde_json::to_vec(&req).map_err(|e| e.to_string())?;
                    tokio::task::spawn_blocking(move || {
                        LocalRpcClient::connect(&sock, SocketPlane::Admin)
                            .and_then(|mut client| client.call_raw(CMD_LLM_SPEND, body))
                            .map(|_| ())
                            .map_err(|e| e.to_string())
                    })
                    .await
                    .map_err(|e| e.to_string())?
                }
            }
        };
        tokio::time::timeout(SPEND_RPC_TIMEOUT, call)
            .await
            .map_err(|_| "spend rpc timed out".to_owned())?
    }
}

/// One reserved provider call. A dropped leg closes itself.
#[must_use]
pub struct DaemonSpendLeg {
    channel: SpendChannel,
    leg_id: String,
    reserved_micro_usd: u64,
    produced_output: bool,
    open: bool,
}

impl DaemonSpendLeg {
    /// Writes the reservation row.
    ///
    /// # Errors
    /// Returns [`LlmError::SpendLeaseStoreFailed`] if the row cannot be written.
    /// The caller must not dispatch the provider call in that case.
    pub async fn reserve(
        channel: SpendChannel,
        request_id: String,
        target_id: String,
        session_id: Option<[u8; 16]>,
        reserved_micro_usd: u64,
    ) -> Result<Self, LlmError> {
        check_spend_label("request_id", &request_id)?;
        check_spend_label("target_id", &target_id)?;
        if i64::try_from(reserved_micro_usd).is_err() {
            return Err(store_failed("reserved amount out of range".to_owned()));
        }
        let now_ns = system_now_ns();
        let leg_id = spend_leg_id(&request_id, 0, now_ns);
        let req = LlmSpendRequest::Reserve {
            leg_id: leg_id.clone(),
            request_id,
            target_id,
            session_id,
            reserved_micro_usd,
            expires_ns: now_ns.saturating_add(DAEMON_LEG_TTL_NS),
        };
        let mut leg = Self {
            channel,
            leg_id,
            reserved_micro_usd,
            produced_output: false,
            open: true,
        };
        // A separate task owns the leg, so a dropped caller still releases the row.
        let (tx, rx) = oneshot::channel();
        tokio::spawn(async move {
            match leg.channel.send(req).await {
                Ok(()) => {
                    let _ = tx.send(Ok(leg));
                }
                Err(detail) => {
                    let _ = tx.send(Err(store_failed(detail)));
                    // The reply can be lost after the write, so release the row.
                    leg.open = false;
                    let release = LlmSpendRequest::Release {
                        leg_id: leg.leg_id.clone(),
                    };
                    let _ = leg.channel.send(release).await;
                }
            }
        });
        rx.await
            .map_err(|_| store_failed("reservation task ended".to_owned()))?
    }

    /// Records that the provider returned output, so the call is billable.
    pub fn mark_output(&mut self) {
        self.produced_output = true;
    }

    /// Settles the leg after output, or releases it if the call returned none.
    pub async fn finish(mut self, settled_micro_usd: u64, settled_estimated: bool) {
        if let Some(task) = self.close(settled_micro_usd, settled_estimated) {
            // The task reports its own failure. It continues if this future drops.
            let _ = task.await;
        }
    }

    fn close(&mut self, settled_micro_usd: u64, settled_estimated: bool) -> Option<JoinHandle<()>> {
        if !std::mem::take(&mut self.open) {
            return None;
        }
        let leg_id = self.leg_id.clone();
        let req = if self.produced_output {
            LlmSpendRequest::Settle {
                leg_id,
                settled_micro_usd: settled_micro_usd.min(i64::MAX as u64),
                settled_estimated,
            }
        } else {
            LlmSpendRequest::Release { leg_id }
        };
        let channel = self.channel.clone();
        // Without a runtime the row stays reserved and counts against the budget.
        let runtime = tokio::runtime::Handle::try_current().ok()?;
        Some(runtime.spawn(async move {
            if let Err(e) = channel.send(req).await {
                eprintln!("srx-llm: spend row stays reserved: {e}");
            }
        }))
    }
}

impl Drop for DaemonSpendLeg {
    fn drop(&mut self) {
        let _ = self.close(self.reserved_micro_usd, true);
    }
}

fn store_failed(detail: String) -> LlmError {
    LlmError::SpendLeaseStoreFailed { detail }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn reserve_rejects_invalid_labels_and_amount_without_connecting() {
        let sock = PathBuf::from("/nonexistent/srxd-admin.sock");
        let huge = "a".repeat(MAX_SPEND_LABEL_BYTES + 1);
        for (req_id, target_id, amount) in [
            ("", "llm:local", 0),
            ("req-1", "", 0),
            ("req-1", "llm:\u{202e}bad", 0),
            (huge.as_str(), "llm:local", 0),
            ("req-1", "llm:local", u64::MAX),
        ] {
            let res = DaemonSpendLeg::reserve(
                SpendChannel::Admin(sock.clone()),
                req_id.to_owned(),
                target_id.to_owned(),
                None,
                amount,
            )
            .await;
            assert!(matches!(res, Err(LlmError::SpendLeaseStoreFailed { .. })));
        }
    }
}
