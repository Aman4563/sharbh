//! Two-way SDLC connector RPC handlers (`ADR-0040`, `0x0DE0..=0x0DE4`).

use crate::{DaemonError, DaemonRuntime};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::{
    SdlcCursorResetReq, SdlcEmptyReq, SdlcIssueSyncReq, SdlcPostAck, SdlcReceiptPostReq,
    SdlcSyncCursor, SdlcWebhookEnvelope, WebhookIngestAck, is_invisible_or_control,
};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{SystemTime, UNIX_EPOCH};

/// Maximum tracked external SDLC cursors inside `srxd`.
pub const MAX_SDLC_CURSORS: usize = 4_096;
/// Maximum tracked `(provider, delivery_id)` dedup keys inside `srxd`.
pub const MAX_SDLC_SEEN_DELIVERIES: usize = 65_536;
/// Maximum tracked `(provider, external_id, receipt_cas_blake3)` posted receipts inside `srxd`.
pub const MAX_SDLC_POSTED_RECEIPTS: usize = 4_096;
/// Maximum UTF-8 byte length permitted for one SDLC identifier field.
pub const MAX_SDLC_FIELD_BYTES: usize = 128;
/// Maximum webhook/receipt relay hop count before cycle rejection (`ADR-0040`).
pub const MAX_SDLC_HOP_COUNT: u8 = 2;

/// Bounded in-memory SDLC cursor, dedup, and posted-receipt ledger inside `DaemonRuntime`.
#[derive(Default)]
pub(crate) struct SdlcRuntimeState {
    cursors: BTreeMap<(String, String), SdlcSyncCursor>,
    seen_deliveries: BTreeSet<(String, String)>,
    posted_receipts: BTreeSet<(String, String, [u8; 32])>,
}

fn current_unix_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_nanos()).ok())
        .unwrap_or(0)
}

fn validate_sdlc_field(value: &str, label: &str) -> Result<(), DaemonError> {
    if value.trim().is_empty()
        || value.trim() != value
        || value.len() > MAX_SDLC_FIELD_BYTES
        || value.chars().any(is_invisible_or_control)
    {
        return Err(DaemonError::BadRequest(format!(
            "{label} must be 1..={MAX_SDLC_FIELD_BYTES} trimmed visible bytes"
        )));
    }
    let matcher = LinearSecretMatcher::new();
    if matches!(
        matcher.scan(value.as_bytes()),
        ScrubStatus::SecretFound { .. }
    ) {
        return Err(DaemonError::Policy(format!(
            "{label} rejected: contains secret material"
        )));
    }
    Ok(())
}

impl DaemonRuntime {
    /// Handles `CMD_SDLC_CONNECTOR_STATUS` (`0x0DE0`).
    pub fn handle_sdlc_connector_status(
        &self,
        _req: &SdlcEmptyReq,
    ) -> Result<Vec<SdlcSyncCursor>, DaemonError> {
        let state = self
            .sdlc_state
            .lock()
            .map_err(|_| DaemonError::Store("sdlc_state mutex poisoned".to_owned()))?;
        Ok(state.cursors.values().cloned().collect())
    }

    /// Handles `CMD_SDLC_WEBHOOK_INGEST` (`0x0DE1`), enforcing `TrustRank 0`,
    /// `hop_count <= 2`, replay dedup, and bounded `seen_deliveries` capacity.
    pub fn handle_sdlc_webhook_ingest(
        &self,
        req: &SdlcWebhookEnvelope,
    ) -> Result<WebhookIngestAck, DaemonError> {
        validate_sdlc_field(&req.delivery_id, "delivery_id")?;
        if req.origin_trace_id == [0u8; 16] {
            return Err(DaemonError::BadRequest(
                "origin_trace_id must be non-zero".to_owned(),
            ));
        }
        if req.payload_sha256 == [0u8; 32] {
            return Err(DaemonError::BadRequest(
                "payload_sha256 must be non-zero".to_owned(),
            ));
        }
        if req.body_cas_blake3 == [0u8; 32] {
            return Err(DaemonError::BadRequest(
                "body_cas_blake3 must be non-zero".to_owned(),
            ));
        }
        if req.received_ns <= 0 {
            return Err(DaemonError::BadRequest(
                "received_ns must be positive".to_owned(),
            ));
        }

        let reject = |reason: &str| {
            Ok(WebhookIngestAck {
                provider: req.provider,
                delivery_id: req.delivery_id.clone(),
                accepted: false,
                dlq_reason: Some(reason.to_owned()),
            })
        };

        if req.trust_rank != 0 {
            return reject("UntrustedRankMismatch");
        }
        if req.hop_count > MAX_SDLC_HOP_COUNT {
            return reject("LoopDetected");
        }

        let key = (req.provider.as_str().to_owned(), req.delivery_id.clone());
        let mut state = self
            .sdlc_state
            .lock()
            .map_err(|_| DaemonError::Store("sdlc_state mutex poisoned".to_owned()))?;
        if state.seen_deliveries.contains(&key) {
            return reject("DuplicateDelivery");
        }
        if state.seen_deliveries.len() >= MAX_SDLC_SEEN_DELIVERIES {
            return reject("CacheFull");
        }
        state.seen_deliveries.insert(key);
        Ok(WebhookIngestAck {
            provider: req.provider,
            delivery_id: req.delivery_id.clone(),
            accepted: true,
            dlq_reason: None,
        })
    }

    /// Handles `CMD_SDLC_ISSUE_SYNC` (`0x0DE2`), upserting a correlation cursor.
    pub fn handle_sdlc_issue_sync(
        &self,
        req: &SdlcIssueSyncReq,
    ) -> Result<SdlcSyncCursor, DaemonError> {
        validate_sdlc_field(&req.external_id, "external_id")?;
        validate_sdlc_field(&req.correlation_id, "correlation_id")?;
        let key = (req.provider.as_str().to_owned(), req.external_id.clone());
        let now_ns = current_unix_ns();
        let mut state = self
            .sdlc_state
            .lock()
            .map_err(|_| DaemonError::Store("sdlc_state mutex poisoned".to_owned()))?;
        if !state.cursors.contains_key(&key) && state.cursors.len() >= MAX_SDLC_CURSORS {
            return Err(DaemonError::BadRequest(format!(
                "SDLC cursor capacity {MAX_SDLC_CURSORS} exceeded"
            )));
        }
        let last_event_sha256 = state
            .cursors
            .get(&key)
            .map_or([0u8; 32], |existing| existing.last_event_sha256);
        let cursor = SdlcSyncCursor {
            provider: req.provider,
            external_id: req.external_id.clone(),
            correlation_id: req.correlation_id.clone(),
            last_event_sha256,
            updated_ns: now_ns,
        };
        state.cursors.insert(key, cursor.clone());
        Ok(cursor)
    }

    /// Handles `CMD_SDLC_RECEIPT_POST` (`0x0DE3`), enforcing cycle bounds and idempotency.
    pub fn handle_sdlc_receipt_post(
        &self,
        req: &SdlcReceiptPostReq,
    ) -> Result<SdlcPostAck, DaemonError> {
        validate_sdlc_field(&req.external_id, "external_id")?;
        if req.receipt_cas_blake3 == [0u8; 32] {
            return Err(DaemonError::BadRequest(
                "receipt_cas_blake3 must be non-zero".to_owned(),
            ));
        }
        if req.origin_trace_id == [0u8; 16] {
            return Err(DaemonError::BadRequest(
                "origin_trace_id must be non-zero".to_owned(),
            ));
        }
        if req.hop_count > MAX_SDLC_HOP_COUNT {
            return Err(DaemonError::Policy(
                "SDLC receipt post blocked: hop_count exceeds 2".to_owned(),
            ));
        }

        let provider_key = req.provider.as_str().to_owned();
        let receipt_key = (
            provider_key.clone(),
            req.external_id.clone(),
            req.receipt_cas_blake3,
        );
        let cursor_key = (provider_key, req.external_id.clone());
        let now_ns = current_unix_ns();
        let mut state = self
            .sdlc_state
            .lock()
            .map_err(|_| DaemonError::Store("sdlc_state mutex poisoned".to_owned()))?;
        if !state.posted_receipts.contains(&receipt_key)
            && state.posted_receipts.len() >= MAX_SDLC_POSTED_RECEIPTS
        {
            return Err(DaemonError::BadRequest(format!(
                "SDLC posted receipt capacity {MAX_SDLC_POSTED_RECEIPTS} exceeded"
            )));
        }
        state.posted_receipts.insert(receipt_key);
        if let Some(cursor) = state.cursors.get_mut(&cursor_key) {
            cursor.last_event_sha256 = req.receipt_cas_blake3;
            cursor.updated_ns = now_ns;
        }
        Ok(SdlcPostAck {
            provider: req.provider,
            external_id: req.external_id.clone(),
            posted: true,
        })
    }

    /// Handles `CMD_SDLC_CURSOR_RESET` (`0x0DE4`), clearing `last_event_sha256`.
    pub fn handle_sdlc_cursor_reset(
        &self,
        req: &SdlcCursorResetReq,
    ) -> Result<SdlcSyncCursor, DaemonError> {
        validate_sdlc_field(&req.external_id, "external_id")?;
        let key = (req.provider.as_str().to_owned(), req.external_id.clone());
        let now_ns = current_unix_ns();
        let mut state = self
            .sdlc_state
            .lock()
            .map_err(|_| DaemonError::Store("sdlc_state mutex poisoned".to_owned()))?;
        if !state.cursors.contains_key(&key) && state.cursors.len() >= MAX_SDLC_CURSORS {
            return Err(DaemonError::BadRequest(format!(
                "SDLC cursor capacity {MAX_SDLC_CURSORS} exceeded"
            )));
        }
        let correlation_id = state
            .cursors
            .get(&key)
            .map_or_else(String::new, |existing| existing.correlation_id.clone());
        let cursor = SdlcSyncCursor {
            provider: req.provider,
            external_id: req.external_id.clone(),
            correlation_id,
            last_event_sha256: [0u8; 32],
            updated_ns: now_ns,
        };
        state.cursors.insert(key, cursor.clone());
        Ok(cursor)
    }
}
