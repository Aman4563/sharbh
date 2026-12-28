//! Two-way SDLC connector wire DTOs (`ADR-0040`, `0x0DE0..=0x0DEF`).

use alloc::string::String;
use serde::{Deserialize, Serialize};

/// Canonical nine-provider SDLC allowlist aligned with `srx-bots.db` v2 `CHECK` constraints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SdlcProviderKind {
    Srx,
    GitHub,
    Slack,
    Stripe,
    Linear,
    Jira,
    Ci,
    Sentry,
    Datadog,
}

impl SdlcProviderKind {
    /// Returns the canonical lowercase SQLite `CHECK` label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Srx => "srx",
            Self::GitHub => "github",
            Self::Slack => "slack",
            Self::Stripe => "stripe",
            Self::Linear => "linear",
            Self::Jira => "jira",
            Self::Ci => "ci",
            Self::Sentry => "sentry",
            Self::Datadog => "datadog",
        }
    }

    /// Parses a stored SQLite label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "srx" => Some(Self::Srx),
            "github" => Some(Self::GitHub),
            "slack" => Some(Self::Slack),
            "stripe" => Some(Self::Stripe),
            "linear" => Some(Self::Linear),
            "jira" => Some(Self::Jira),
            "ci" => Some(Self::Ci),
            "sentry" => Some(Self::Sentry),
            "datadog" => Some(Self::Datadog),
            _ => None,
        }
    }
}

/// Inbound untrusted webhook envelope (`trust_rank = 0`, `hop_count <= 2`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SdlcWebhookEnvelope {
    pub provider: SdlcProviderKind,
    pub delivery_id: String,
    pub origin_trace_id: [u8; 16],
    pub hop_count: u8,
    pub trust_rank: u8,
    pub payload_sha256: [u8; 32],
    pub body_cas_blake3: [u8; 32],
    pub received_ns: i64,
}

/// Persisted cursor binding an external SDLC entity to a Sharbh correlation ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SdlcSyncCursor {
    pub provider: SdlcProviderKind,
    pub external_id: String,
    pub correlation_id: String,
    pub last_event_sha256: [u8; 32],
    pub updated_ns: i64,
}

/// Runtime state custody mode surfaced in `srx doctor --json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncModeKind {
    LocalSolo,
    AlwaysOnTeamCi,
}

impl SyncModeKind {
    /// Returns the canonical lowercase string label.
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::LocalSolo => "local_solo",
            Self::AlwaysOnTeamCi => "always_on_team_ci",
        }
    }

    /// Parses a stored label into [`Self`].
    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw {
            "local_solo" => Some(Self::LocalSolo),
            "always_on_team_ci" => Some(Self::AlwaysOnTeamCi),
            _ => None,
        }
    }
}

/// Empty request DTO for `CMD_SDLC_CONNECTOR_STATUS`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SdlcEmptyReq {}

/// Response DTO for `CMD_SDLC_WEBHOOK_INGEST`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WebhookIngestAck {
    pub provider: SdlcProviderKind,
    pub delivery_id: String,
    pub accepted: bool,
    pub dlq_reason: Option<String>,
}

/// Request DTO for `CMD_SDLC_ISSUE_SYNC`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SdlcIssueSyncReq {
    pub provider: SdlcProviderKind,
    pub external_id: String,
    pub correlation_id: String,
}

/// Request DTO for `CMD_SDLC_RECEIPT_POST`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SdlcReceiptPostReq {
    pub provider: SdlcProviderKind,
    pub external_id: String,
    pub receipt_cas_blake3: [u8; 32],
    pub origin_trace_id: [u8; 16],
    pub hop_count: u8,
}

/// Response DTO for `CMD_SDLC_RECEIPT_POST`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SdlcPostAck {
    pub provider: SdlcProviderKind,
    pub external_id: String,
    pub posted: bool,
}

/// Request DTO for `CMD_SDLC_CURSOR_RESET`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SdlcCursorResetReq {
    pub provider: SdlcProviderKind,
    pub external_id: String,
}
