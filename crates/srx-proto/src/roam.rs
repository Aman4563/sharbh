//! Pi Roam parity wire contracts (`0x00D9..=0x00E8`, `CapFlags::ROAM_PARITY_V1 = 1 << 38`).

use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};

pub const ROAM_RANGE_START: u16 = 0x00D9;
pub const CMD_ROAM_PLACE_LIST: u16 = 0x00D9;
pub const CMD_ROAM_PLACE_UPSERT: u16 = 0x00DA;
pub const CMD_ROAM_THING_UPSERT: u16 = 0x00DB;
pub const CMD_ROAM_ROLE_SET: u16 = 0x00DC;
pub const CMD_ROAM_INVITE_CREATE: u16 = 0x00DD;
pub const CMD_ROAM_INVITE_REVOKE: u16 = 0x00DE;
pub const CMD_ROAM_INVITE_LIST: u16 = 0x00DF;
pub const CMD_ROAM_PRESENCE_SYNC: u16 = 0x00E0;
pub const CMD_ROAM_READ_MARK: u16 = 0x00E1;
pub const CMD_ROAM_INBOX_LIST: u16 = 0x00E2;
pub const CMD_ROAM_INBOX_RESPOND: u16 = 0x00E3;
pub const CMD_ROAM_STEPS_INFO: u16 = 0x00E4;
pub const CMD_ROAM_CANVAS_OP: u16 = 0x00E5;
pub const CMD_ROAM_HANDOFF_RESET: u16 = 0x00E6;
pub const CMD_ROAM_SEARCH_MESSAGES: u16 = 0x00E7;
pub const CMD_ROAM_ONBOARDING_SYNC: u16 = 0x00E8;
pub const ROAM_RANGE_END: u16 = 0x00E8;

/// Maximum inline byte budget for Roam RPC pages (`48 KiB`).
pub const MAX_ROAM_INLINE_BYTES: usize = 48 * 1024;
/// Maximum byte length for a transcript-preserving `Handoff` summary (`100,000 B`).
pub const MAX_ROAM_HANDOFF_BYTES: usize = 100_000;
/// Maximum entries returned in a single Roam list response.
pub const MAX_ROAM_LIST_LIMIT: usize = 200;
/// Number of interactive onboarding steps in **Craft Your Sharbh**.
pub const ROAM_ONBOARDING_STEP_COUNT: u8 = 12;

/// Hierarchical Place node kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum RoamPlaceKind {
    Global = 0,
    #[default]
    Project = 1,
    Session = 2,
    Custom = 3,
}

/// Typed Thing item stored inside a Place.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum RoamThingKind {
    #[default]
    Document = 0,
    Canvas = 1,
    Widget = 2,
    Instructions = 3,
    SessionDefaults = 4,
    CodingTools = 5,
    Provider = 6,
    SshHost = 7,
    McpServer = 8,
    A2aPolicy = 9,
}

impl RoamThingKind {
    /// Returns `true` when this Thing kind represents inherited configuration.
    pub const fn is_config(self) -> bool {
        !matches!(self, Self::Document | Self::Canvas | Self::Widget)
    }
}

/// Configuration inheritance resolution mode for a Place-scoped Thing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum RoamInheritMode {
    #[default]
    Inherit = 0,
    OverrideHere = 1,
    DisableHere = 2,
}

/// Four active Roam collaboration role rungs plus `None`.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize_repr,
    Deserialize_repr,
)]
#[repr(u8)]
pub enum RoamRole {
    #[default]
    None = 0,
    Viewer = 1,
    Participant = 2,
    Editor = 3,
    Admin = 4,
}

/// Granular capability ticks mapped onto [`RoamRole`] rungs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum RoamThingTick {
    Read = 0,
    Write = 1,
    Use = 2,
    Work = 3,
    Send = 4,
    Spawn = 5,
    Configure = 6,
    Admin = 7,
}

/// Unified Inbox request category.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum RoamRequestKind {
    #[default]
    Question = 0,
    Elevation = 1,
    MakeThing = 2,
    SignIn = 3,
}

/// Per-user, per-session message delivery target in multiplayer sessions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum RoamChatMode {
    #[default]
    Auto = 0,
    People = 1,
    Agent = 2,
}

/// Collaborative Canvas drawing tool kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum RoamCanvasTool {
    #[default]
    Pen = 0,
    Box = 1,
    Ellipse = 2,
    Line = 3,
    Arrow = 4,
    Text = 5,
    Eraser = 6,
}

/// Place record carried on wire (`CMD_ROAM_PLACE_LIST`, `CMD_ROAM_PLACE_UPSERT`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPlaceDto {
    pub place_id: String,
    #[serde(default)]
    pub parent_id: Option<String>,
    pub kind: RoamPlaceKind,
    pub title: String,
    #[serde(default)]
    pub private_flag: bool,
    #[serde(default = "roam_default_true")]
    pub inherit_things: bool,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub updated_ns: i64,
}

/// Thing record carried on wire (`CMD_ROAM_THING_UPSERT`, `CMD_ROAM_PLACE_LIST`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamThingDto {
    pub thing_id: String,
    pub place_id: String,
    pub kind: RoamThingKind,
    pub inherit_mode: RoamInheritMode,
    pub title: String,
    #[serde(default)]
    pub payload_json: String,
    #[serde(default)]
    pub updated_ns: i64,
}

/// Request payload for `CMD_ROAM_PLACE_LIST` (`0x00D9`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPlaceListReq {
    #[serde(default)]
    pub include_archived: bool,
    #[serde(default)]
    pub include_config_things: bool,
    #[serde(default)]
    pub limit: u16,
}

/// Response payload for `CMD_ROAM_PLACE_LIST` (`0x00D9`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPlaceListResp {
    pub places: Vec<RoamPlaceDto>,
    pub things: Vec<RoamThingDto>,
    #[serde(default)]
    pub truncated: bool,
}

/// Request payload for `CMD_ROAM_ROLE_SET` (`0x00DC`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamRoleSetReq {
    pub place_id: String,
    pub principal_id: String,
    #[serde(default = "roam_default_person")]
    pub principal_kind: String,
    pub role: RoamRole,
    #[serde(default)]
    pub approval_receipt_id: Option<String>,
    #[serde(default)]
    pub is_tv_kiosk: bool,
}

/// Response payload for `CMD_ROAM_ROLE_SET` (`0x00DC`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamRoleSetResp {
    pub place_id: String,
    pub principal_id: String,
    pub role: RoamRole,
    pub accepted: bool,
}

/// Scoped invite record (`CMD_ROAM_INVITE_LIST`, `CMD_ROAM_INVITE_CREATE`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamInviteDto {
    pub invite_id: String,
    pub slug: String,
    pub scope_place_id: String,
    #[serde(default)]
    pub scope_thing_id: Option<String>,
    pub role: RoamRole,
    #[serde(default)]
    pub max_uses: u32,
    #[serde(default)]
    pub used_count: u32,
    pub expires_ns: i64,
    #[serde(default)]
    pub revoked_ns: Option<i64>,
}

/// Request payload for `CMD_ROAM_INVITE_CREATE` (`0x00DD`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamInviteCreateReq {
    pub scope_place_id: String,
    #[serde(default)]
    pub scope_thing_id: Option<String>,
    pub role: RoamRole,
    #[serde(default)]
    pub max_uses: u32,
    #[serde(default = "roam_default_invite_ttl")]
    pub ttl_secs: u64,
    #[serde(default)]
    pub is_tv_kiosk: bool,
}

/// Request payload for `CMD_ROAM_INVITE_REVOKE` (`0x00DE`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamInviteRevokeReq {
    pub invite_id: String,
    #[serde(default)]
    pub is_tv_kiosk: bool,
}

/// Response payload for `CMD_ROAM_INVITE_LIST` (`0x00DF`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamInviteListResp {
    pub invites: Vec<RoamInviteDto>,
}

/// One live participant entry (`CMD_ROAM_PRESENCE_SYNC`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPresenceDto {
    pub principal_id: String,
    pub display_name: String,
    #[serde(default)]
    pub is_agent: bool,
    pub role: RoamRole,
    #[serde(default)]
    pub cursor_x: Option<i32>,
    #[serde(default)]
    pub cursor_y: Option<i32>,
    #[serde(default)]
    pub last_seen_ns: i64,
}

/// Request payload for `CMD_ROAM_PRESENCE_SYNC` (`0x00E0`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPresenceSyncReq {
    pub session_id: String,
    #[serde(default)]
    pub member: Option<RoamPresenceDto>,
}

/// Response payload for `CMD_ROAM_PRESENCE_SYNC` (`0x00E0`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPresenceSyncResp {
    pub session_id: String,
    pub members: Vec<RoamPresenceDto>,
}

/// Request payload for `CMD_ROAM_READ_MARK` (`0x00E1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamReadMarkReq {
    pub session_id: String,
    pub principal_id: String,
    pub last_answered_ns: i64,
}

/// Unified Inbox request DTO (`CMD_ROAM_INBOX_LIST`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamInboxItemDto {
    pub request_id: String,
    pub session_id: String,
    pub place_id: String,
    pub kind: RoamRequestKind,
    pub title: String,
    #[serde(default)]
    pub detail_json: String,
    pub status: String,
    #[serde(default)]
    pub created_ns: i64,
    #[serde(default)]
    pub resolved_ns: Option<i64>,
}

/// Request payload for `CMD_ROAM_INBOX_RESPOND` (`0x00E3`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamInboxRespondReq {
    pub request_id: String,
    pub decision: String,
    #[serde(default)]
    pub response_text: String,
    #[serde(default)]
    pub granted_role: Option<RoamRole>,
    #[serde(default)]
    pub approval_receipt_id: Option<String>,
    #[serde(default)]
    pub is_tv_kiosk: bool,
}

/// Step entry for `Steps` pane (`CMD_ROAM_STEPS_INFO`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamStepDto {
    pub step_index: u32,
    pub kind: String,
    pub label: String,
    pub status: String,
    #[serde(default)]
    pub duration_ms: u64,
}

/// Request payload for `CMD_ROAM_STEPS_INFO` (`0x00E4`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamStepsInfoReq {
    pub session_id: String,
}

/// Response payload for `CMD_ROAM_STEPS_INFO` (`0x00E4`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamStepsInfoResp {
    pub session_id: String,
    pub steps: Vec<RoamStepDto>,
    pub overview: String,
    pub trace_summary: String,
    pub prompt_summary: String,
    pub context_summary: String,
    pub data_summary: String,
    pub tasks_summary: String,
}

/// Request payload for `CMD_ROAM_CANVAS_OP` (`0x00E5`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamCanvasOpReq {
    pub place_id: String,
    pub author_id: String,
    pub action: String,
    #[serde(default)]
    pub tool: RoamCanvasTool,
    #[serde(default)]
    pub payload_json: String,
    #[serde(default)]
    pub is_tv_kiosk: bool,
}

/// One Canvas operation record returned by `CMD_ROAM_CANVAS_OP`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamCanvasOpDto {
    pub op_id: String,
    pub place_id: String,
    pub author_id: String,
    pub tool: RoamCanvasTool,
    pub payload_json: String,
    pub undone: bool,
    pub created_ns: i64,
}

/// Request payload for `CMD_ROAM_HANDOFF_RESET` (`0x00E6`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamHandoffResetReq {
    pub session_id: String,
    pub summary: String,
    #[serde(default)]
    pub is_tv_kiosk: bool,
}

/// Response payload for `CMD_ROAM_HANDOFF_RESET` (`0x00E6`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamHandoffResetResp {
    pub session_id: String,
    pub scrubbed_bytes: usize,
    pub secrets_redacted: bool,
    pub prior_messages_preserved: bool,
}

/// Request payload for `CMD_ROAM_SEARCH_MESSAGES` (`0x00E7`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamSearchMessagesReq {
    pub query: String,
    #[serde(default)]
    pub place_id: Option<String>,
    #[serde(default)]
    pub limit: u16,
}

/// One search hit from `roam_message_search`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamMessageHitDto {
    pub msg_id: String,
    pub session_id: String,
    pub place_id: String,
    pub sender_label: String,
    pub snippet: String,
    pub committed_ns: i64,
}

/// Response payload for `CMD_ROAM_SEARCH_MESSAGES` (`0x00E7`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamSearchMessagesResp {
    pub hits: Vec<RoamMessageHitDto>,
    #[serde(default)]
    pub truncated: bool,
}

/// Request/response state for `CMD_ROAM_ONBOARDING_SYNC` (`0x00E8`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamOnboardingDto {
    pub profile_id: String,
    #[serde(default)]
    pub completed_mask: u32,
    #[serde(default)]
    pub current_step: u8,
    #[serde(default)]
    pub dismissed: bool,
    #[serde(default)]
    pub updated_ns: i64,
}

const fn roam_default_true() -> bool {
    true
}

const fn roam_default_invite_ttl() -> u64 {
    3600
}

fn roam_default_person() -> String {
    String::from("person")
}

#[cfg(test)]
mod roam_wire_tests {
    use super::*;
    use crate::version::{CapFlags, rpc_kind};

    #[test]
    fn roam_cap_flag_and_opcodes_are_disjoint() {
        assert_eq!(CapFlags::ROAM_PARITY_V1.bits(), 1u64 << 38);
        const {
            assert!(ROAM_RANGE_START > crate::daemon_rpc::CMD_MEDIA_RENDER_PREVIEW);
        };
        assert_eq!(ROAM_RANGE_START, 0x00D9);
        assert_eq!(ROAM_RANGE_END, 0x00E8);
        let ops = [
            rpc_kind::CMD_ROAM_PLACE_LIST,
            rpc_kind::CMD_ROAM_PLACE_UPSERT,
            rpc_kind::CMD_ROAM_THING_UPSERT,
            rpc_kind::CMD_ROAM_ROLE_SET,
            rpc_kind::CMD_ROAM_INVITE_CREATE,
            rpc_kind::CMD_ROAM_INVITE_REVOKE,
            rpc_kind::CMD_ROAM_INVITE_LIST,
            rpc_kind::CMD_ROAM_PRESENCE_SYNC,
            rpc_kind::CMD_ROAM_READ_MARK,
            rpc_kind::CMD_ROAM_INBOX_LIST,
            rpc_kind::CMD_ROAM_INBOX_RESPOND,
            rpc_kind::CMD_ROAM_STEPS_INFO,
            rpc_kind::CMD_ROAM_CANVAS_OP,
            rpc_kind::CMD_ROAM_HANDOFF_RESET,
            rpc_kind::CMD_ROAM_SEARCH_MESSAGES,
            rpc_kind::CMD_ROAM_ONBOARDING_SYNC,
        ];
        for (i, &op) in ops.iter().enumerate() {
            assert_eq!(op, ROAM_RANGE_START + i as u16);
        }
        assert!(RoamRole::Viewer < RoamRole::Participant);
        assert!(RoamRole::Participant < RoamRole::Editor);
        assert!(RoamRole::Editor < RoamRole::Admin);
        assert!(!RoamThingKind::Canvas.is_config());
        assert!(RoamThingKind::McpServer.is_config());
    }
}
