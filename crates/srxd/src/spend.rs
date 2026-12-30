//! Applies `CMD_LLM_SPEND` transitions to `spend_reservations`.
//!
//! Pricing and budget math stay in `srx-llm`; the daemon only stores the rows.

use crate::DaemonError;
use srx_kernel::MicroUsd;
use srx_proto::LlmSpendRequest;
use srx_store::KernelStore;

const MAX_LEG_ID_BYTES: usize = 128;
const MAX_LABEL_BYTES: usize = 256;

pub(crate) fn apply(
    store: &KernelStore,
    req: &LlmSpendRequest,
    now_ns: i64,
) -> Result<(), DaemonError> {
    match req {
        LlmSpendRequest::Reserve {
            leg_id,
            request_id,
            target_id,
            session_id,
            reserved_micro_usd,
            expires_ns,
        } => {
            check_leg_id(leg_id)?;
            check_text("request_id", request_id, MAX_LABEL_BYTES)?;
            check_text("target_id", target_id, MAX_LABEL_BYTES)?;
            if *expires_ns <= 0 {
                return Err(DaemonError::BadRequest("invalid expires_ns".to_owned()));
            }
            store.reserve_spend(
                leg_id,
                "llm",
                None,
                None,
                *session_id,
                request_id,
                target_id,
                micro_usd(*reserved_micro_usd)?,
                *expires_ns,
                now_ns,
            )
        }
        LlmSpendRequest::Settle {
            leg_id,
            settled_micro_usd,
            settled_estimated,
        } => {
            check_leg_id(leg_id)?;
            store.settle_spend(
                leg_id,
                micro_usd(*settled_micro_usd)?,
                *settled_estimated,
                now_ns,
            )
        }
        LlmSpendRequest::Release { leg_id } => {
            check_leg_id(leg_id)?;
            store.release_spend(leg_id, now_ns)
        }
    }
    .map_err(|e| DaemonError::Store(e.to_string()))
}

fn check_leg_id(leg_id: &str) -> Result<(), DaemonError> {
    if leg_id.is_empty() {
        return Err(DaemonError::BadRequest("leg_id is empty".to_owned()));
    }
    check_text("leg_id", leg_id, MAX_LEG_ID_BYTES)
}

fn check_text(field: &str, raw: &str, max: usize) -> Result<(), DaemonError> {
    if raw.len() > max
        || raw
            .chars()
            .any(|c| c.is_control() || srx_proto::is_invisible_format(c))
    {
        return Err(DaemonError::BadRequest(format!("invalid {field}")));
    }
    Ok(())
}

/// The store keeps amounts in a signed column.
fn micro_usd(raw: u64) -> Result<MicroUsd, DaemonError> {
    if i64::try_from(raw).is_err() {
        return Err(DaemonError::BadRequest("amount out of range".to_owned()));
    }
    Ok(MicroUsd(raw))
}
