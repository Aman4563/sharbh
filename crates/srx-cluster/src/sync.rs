//! Zero-dependency `StateSyncAdapter` trait seam for state custody backends (`ADR-0040`).
//!
//! `LocalSolo` mode runs local SQLite WAL; `AlwaysOnTeamCi` implementations live outside
//! Track A in external high-availability adapters so `K-INV-15` keeps `srx-cluster`
//! free of PostgreSQL and Kubernetes dependencies.

use serde::{Deserialize, Serialize};
use srx_proto::{SdlcProviderKind, SdlcSyncCursor, SyncModeKind, is_invisible_or_control};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;
use thiserror::Error;

/// Append-only fact record replicated through [`StateSyncAdapter`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyncFact {
    pub fact_id: [u8; 16],
    pub namespace: String,
    pub payload_cas_blake3: [u8; 32],
    pub created_ns: i64,
}

/// Linearizable spend lease request owned by `srx-cluster`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpendLeaseRequest {
    pub lease_id: [u8; 16],
    pub scope_id: String,
    pub amount_usd_micros: u64,
    pub ttl_secs: u32,
    pub now_ns: i64,
}

/// Linearizable fenced spend lease grant issued by [`StateSyncAdapter`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpendLeaseGrant {
    pub lease_id: [u8; 16],
    pub fenced_epoch: u64,
    pub expires_ns: i64,
}

/// Single-use approval nonce consumed fail-closed by [`StateSyncAdapter`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalNonce {
    pub nonce: [u8; 32],
    pub actor_id: String,
    pub approval_id: [u8; 16],
    pub consumed_ns: i64,
}

/// Errors returned by [`StateSyncAdapter`] operations.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StateSyncError {
    #[error("state sync conflict: {0}")]
    Conflict(String),
    #[error("approval nonce replay rejected")]
    NonceReplay,
    #[error("spend cap exceeded")]
    SpendCapExceeded,
    #[error("invalid state sync input: {0}")]
    InvalidInput(String),
    #[error("state sync backend unavailable: {0}")]
    Unavailable(String),
}

/// Zero-dependency seam separating `sharbh` core from external HA persistence backends.
pub trait StateSyncAdapter: Send + Sync {
    /// Returns the runtime sync mode reported to `srx doctor --json`.
    fn mode(&self) -> SyncModeKind;

    /// Inserts an immutable fact. Returns `Ok(true)` if newly stored, `Ok(false)` if idempotent,
    /// or `Err(StateSyncError::Conflict(_))` if the same `fact_id` carries a different digest.
    fn put_fact(&self, fact: &SyncFact) -> Result<bool, StateSyncError>;

    /// Reserves spend under a monotonic `fenced_epoch`. Fails closed with [`StateSyncError::SpendCapExceeded`].
    fn acquire_lease(&self, req: &SpendLeaseRequest) -> Result<SpendLeaseGrant, StateSyncError>;

    /// Consumes a single-use approval nonce. Replays fail closed with [`StateSyncError::NonceReplay`].
    fn consume_nonce(&self, nonce: &ApprovalNonce) -> Result<(), StateSyncError>;

    /// Advances an SDLC cursor monotonically by `updated_ns` for `(provider, external_id)`.
    fn put_cursor(&self, cursor: &SdlcSyncCursor) -> Result<(), StateSyncError>;
}

#[derive(Default)]
struct InMemoryState {
    facts: BTreeMap<[u8; 16], [u8; 32]>,
    nonces: BTreeSet<[u8; 32]>,
    next_epoch: u64,
    spent_by_scope: BTreeMap<String, u64>,
    cursors: BTreeMap<(&'static str, String), SdlcSyncCursor>,
}

/// Thread-safe reference [`StateSyncAdapter`] for local contract tests and solo mode checks.
pub struct InMemoryStateSyncAdapter {
    mode: SyncModeKind,
    spend_cap_usd_micros: u64,
    state: Mutex<InMemoryState>,
}

impl InMemoryStateSyncAdapter {
    /// Creates a new reference adapter with `mode` and per-scope `spend_cap_usd_micros`.
    pub fn new(mode: SyncModeKind, spend_cap_usd_micros: u64) -> Self {
        Self {
            mode,
            spend_cap_usd_micros,
            state: Mutex::new(InMemoryState::default()),
        }
    }

    /// Returns the stored cursor for `(provider, external_id)`, if present.
    pub fn get_cursor(
        &self,
        provider: SdlcProviderKind,
        external_id: &str,
    ) -> Result<Option<SdlcSyncCursor>, StateSyncError> {
        let guard = self
            .state
            .lock()
            .map_err(|_| StateSyncError::Unavailable("state mutex poisoned".to_owned()))?;
        Ok(guard
            .cursors
            .get(&(provider.as_str(), external_id.to_owned()))
            .cloned())
    }
}

fn validate_clean_id(field: &str, raw: &str) -> Result<(), StateSyncError> {
    if raw.trim().is_empty() || raw.len() > 256 || raw.chars().any(is_invisible_or_control) {
        return Err(StateSyncError::InvalidInput(format!(
            "{field} must be 1..=256 clean UTF-8 bytes"
        )));
    }
    Ok(())
}

impl StateSyncAdapter for InMemoryStateSyncAdapter {
    fn mode(&self) -> SyncModeKind {
        self.mode
    }

    fn put_fact(&self, fact: &SyncFact) -> Result<bool, StateSyncError> {
        validate_clean_id("namespace", &fact.namespace)?;
        if fact.fact_id == [0u8; 16] {
            return Err(StateSyncError::InvalidInput(
                "fact_id must be non-zero".to_owned(),
            ));
        }
        let mut guard = self
            .state
            .lock()
            .map_err(|_| StateSyncError::Unavailable("state mutex poisoned".to_owned()))?;
        match guard.facts.get(&fact.fact_id) {
            Some(existing) if existing == &fact.payload_cas_blake3 => Ok(false),
            Some(_) => Err(StateSyncError::Conflict(
                "fact_id already bound to a different payload digest".to_owned(),
            )),
            None => {
                guard.facts.insert(fact.fact_id, fact.payload_cas_blake3);
                Ok(true)
            }
        }
    }

    fn acquire_lease(&self, req: &SpendLeaseRequest) -> Result<SpendLeaseGrant, StateSyncError> {
        validate_clean_id("scope_id", &req.scope_id)?;
        if req.lease_id == [0u8; 16] || req.ttl_secs == 0 {
            return Err(StateSyncError::InvalidInput(
                "lease_id and ttl_secs must be non-zero".to_owned(),
            ));
        }
        let mut guard = self
            .state
            .lock()
            .map_err(|_| StateSyncError::Unavailable("state mutex poisoned".to_owned()))?;
        let current = guard
            .spent_by_scope
            .get(&req.scope_id)
            .copied()
            .unwrap_or(0);
        let next = current
            .checked_add(req.amount_usd_micros)
            .ok_or(StateSyncError::SpendCapExceeded)?;
        if next > self.spend_cap_usd_micros {
            return Err(StateSyncError::SpendCapExceeded);
        }
        guard.spent_by_scope.insert(req.scope_id.clone(), next);
        guard.next_epoch = guard.next_epoch.saturating_add(1);
        let expires_ns = req
            .now_ns
            .saturating_add(i64::from(req.ttl_secs).saturating_mul(1_000_000_000));
        Ok(SpendLeaseGrant {
            lease_id: req.lease_id,
            fenced_epoch: guard.next_epoch,
            expires_ns,
        })
    }

    fn consume_nonce(&self, nonce: &ApprovalNonce) -> Result<(), StateSyncError> {
        validate_clean_id("actor_id", &nonce.actor_id)?;
        if nonce.nonce == [0u8; 32] {
            return Err(StateSyncError::InvalidInput(
                "approval nonce must be non-zero".to_owned(),
            ));
        }
        let mut guard = self
            .state
            .lock()
            .map_err(|_| StateSyncError::Unavailable("state mutex poisoned".to_owned()))?;
        if !guard.nonces.insert(nonce.nonce) {
            return Err(StateSyncError::NonceReplay);
        }
        Ok(())
    }

    fn put_cursor(&self, cursor: &SdlcSyncCursor) -> Result<(), StateSyncError> {
        validate_clean_id("external_id", &cursor.external_id)?;
        validate_clean_id("correlation_id", &cursor.correlation_id)?;
        let mut guard = self
            .state
            .lock()
            .map_err(|_| StateSyncError::Unavailable("state mutex poisoned".to_owned()))?;
        let key = (cursor.provider.as_str(), cursor.external_id.clone());
        if let Some(prev) = guard.cursors.get(&key)
            && cursor.updated_ns < prev.updated_ns
        {
            return Err(StateSyncError::Conflict(format!(
                "cursor timestamp {} regresses below {}",
                cursor.updated_ns, prev.updated_ns
            )));
        }
        guard.cursors.insert(key, cursor.clone());
        Ok(())
    }
}
