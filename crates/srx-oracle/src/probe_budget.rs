//! Monotonic non-rewindable `srx-oracle` probe budget guard (`ADR-0038` §3).

use crate::OracleError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Hard maximum holdout probes per `(campaign_id, task_id, suite_id)` (`ADR-0038` §3).
pub const MAX_ORACLE_PROBES_PER_TASK_SUITE: u32 = 3;

/// Composite identity key preventing `/branch` fork resets across campaigns, tasks, and suites.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct OracleProbeKey {
    pub campaign_id: [u8; 16],
    pub task_id: String,
    pub suite_id: String,
}

/// Receipt metadata serialized into `srx-audit.db::oracle_receipts.ext_jcs`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OracleProbeExtJcs {
    pub task_id: String,
    pub probe_seq: u32,
    pub non_rewindable: bool,
}

impl OracleProbeExtJcs {
    /// Serializes canonical JSON for `srx-audit.db::oracle_receipts.ext_jcs`.
    pub fn to_ext_jcs_json(&self) -> Result<String, OracleError> {
        serde_json::to_string(self).map_err(|e| OracleError::IsolationCheckFailed {
            reason: format!("serialize oracle ext_jcs failed: {e}"),
        })
    }
}

/// Monotonic non-rewindable counter keyed by `(campaign_id, task_id, suite_id)`.
///
/// Counts never decrease, reset, or refund on `/branch` forks or process crashes.
#[derive(Debug, Default)]
pub struct MonotonicProbeBudget {
    counts: BTreeMap<OracleProbeKey, u32>,
}

impl MonotonicProbeBudget {
    /// Creates an empty budget tracker.
    pub fn new() -> Self {
        Self::default()
    }

    /// Rehydrates monotonic counts from persisted `srx-audit.db` rows, taking the max per key
    /// so replayed or forked snapshots can never lower a consumed count.
    pub fn rehydrate_max(&mut self, key: OracleProbeKey, persisted_probe_seq: u32) {
        let entry = self.counts.entry(key).or_insert(0);
        if persisted_probe_seq > *entry {
            *entry = persisted_probe_seq;
        }
    }

    /// Returns the current consumed probe count for `key`.
    pub fn consumed(&self, key: &OracleProbeKey) -> u32 {
        self.counts.get(key).copied().unwrap_or(0)
    }

    /// Reserves the next probe sequence number (`1..=3`) and returns `(probe_seq, ext_jcs)`.
    ///
    /// Returns [`OracleError::ProbeBudgetExhausted`] once `MAX_ORACLE_PROBES_PER_TASK_SUITE`
    /// probes have been consumed for `key`.
    pub fn reserve_next(
        &mut self,
        key: OracleProbeKey,
    ) -> Result<(u32, OracleProbeExtJcs), OracleError> {
        if key.task_id.is_empty() || key.suite_id.is_empty() || key.campaign_id == [0u8; 16] {
            return Err(OracleError::BarrierSchemaViolation);
        }
        let entry = self.counts.entry(key.clone()).or_insert(0);
        if *entry >= MAX_ORACLE_PROBES_PER_TASK_SUITE {
            return Err(OracleError::ProbeBudgetExhausted {
                suite_id: key.suite_id,
            });
        }
        *entry = entry.saturating_add(1);
        let seq = *entry;
        let ext = OracleProbeExtJcs {
            task_id: key.task_id,
            probe_seq: seq,
            non_rewindable: true,
        };
        Ok((seq, ext))
    }

    /// Explicitly forbids refunds on `/branch` fork or crash recovery.
    pub fn refund_probe(&mut self, key: &OracleProbeKey) -> Result<(), OracleError> {
        Err(OracleError::IsolationCheckFailed {
            reason: format!(
                "oracle probe budget for suite `{}` is non-rewindable and cannot be refunded",
                key.suite_id
            ),
        })
    }
}
