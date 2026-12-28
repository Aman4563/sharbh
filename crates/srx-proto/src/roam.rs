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
pub const CMD_ROAM_PLUGIN_LIST: u16 = 0x00E9;
pub const CMD_ROAM_PLUGIN_TOGGLE: u16 = 0x00EA;
pub const CMD_ROAM_PLUGIN_APPLY: u16 = 0x00EB;
pub const CMD_ROAM_DOCS_READ: u16 = 0x00EC;
pub const CMD_ROAM_PLACE_MOVE: u16 = 0x00ED;
pub const CMD_ROAM_PLACE_ARCHIVE: u16 = 0x00EE;
pub const ROAM_RANGE_END: u16 = 0x00EE;

/// Pi Roam plugin `MANIFEST_BOUNDS` enforced before any plugin file is trusted.
pub const ROAM_MANIFEST_MAX_BYTES: usize = 16 * 1024;
pub const ROAM_PLUGIN_NAME_MAX: usize = 128;
pub const ROAM_PLUGIN_VERSION_MAX: usize = 256;
pub const ROAM_PLUGIN_TITLE_MAX: usize = 200;
pub const ROAM_PLUGIN_DESC_MAX: usize = 600;
pub const ROAM_VIEW_ID_MAX: usize = 256;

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
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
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
    pub invite_slug: Option<String>,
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
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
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
    pub place_id: Option<String>,
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub kind: Option<RoamRequestKind>,
    #[serde(default)]
    pub title: Option<String>,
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
    pub reset: bool,
    #[serde(default)]
    pub updated_ns: i64,
}

/// Discovery verdict assigned to each Roam plugin folder before any host loads it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum RoamPluginVerdict {
    #[default]
    Active = 0,
    Off = 1,
    Shadowed = 2,
    Refused = 3,
    RefusedStillRunning = 4,
}

/// Origin root class for a discovered Roam plugin.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize_repr, Deserialize_repr)]
#[repr(u8)]
pub enum RoamPluginSourceKind {
    #[default]
    Builtin = 0,
    DevicePolicy = 1,
    OwnerSource = 2,
    InstanceFolder = 3,
    SharedFolder = 4,
}

/// Validated `plugin.json` manifest (read without executing plugin code).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoamPluginManifestDto {
    pub name: String,
    #[serde(default)]
    pub version: Option<String>,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default = "roam_default_on")]
    pub default: String,
}

/// Device-policy constraints governing Roam plugin discovery.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPluginDevicePolicyDto {
    #[serde(default = "roam_default_true")]
    pub own_folder: bool,
    #[serde(default)]
    pub allow_sources: Vec<String>,
    #[serde(default)]
    pub required_plugins: Vec<String>,
    #[serde(default)]
    pub denied_plugins: Vec<String>,
}

impl Default for RoamPluginDevicePolicyDto {
    fn default() -> Self {
        Self {
            own_folder: true,
            allow_sources: Vec::new(),
            required_plugins: Vec::new(),
            denied_plugins: Vec::new(),
        }
    }
}

/// One discovered Roam plugin row returned by `CMD_ROAM_PLUGIN_LIST` (`0x00E9`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPluginRowDto {
    pub name: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub version: Option<String>,
    pub source: RoamPluginSourceKind,
    pub path: String,
    pub required: bool,
    pub enabled: bool,
    pub verdict: RoamPluginVerdict,
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub reason: Option<String>,
}

/// Response payload for `CMD_ROAM_PLUGIN_LIST` (`0x00E9`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPluginListResp {
    pub plugins: Vec<RoamPluginRowDto>,
    pub active_count: usize,
    pub off_count: usize,
    pub shadowed_count: usize,
    pub refused_count: usize,
}

/// Request payload for `CMD_ROAM_PLUGIN_TOGGLE` (`0x00EA`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPluginToggleReq {
    pub name: String,
    pub enabled: bool,
    #[serde(default)]
    pub is_tv_kiosk: bool,
}

/// Response payload for `CMD_ROAM_PLUGIN_TOGGLE` (`0x00EA`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPluginToggleResp {
    pub name: String,
    pub enabled: bool,
    #[serde(default)]
    pub affected_dependents: Vec<String>,
}

/// Response payload for `CMD_ROAM_PLUGIN_APPLY` (`0x00EB`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPluginApplyResp {
    pub reloaded: bool,
    pub active_count: usize,
    pub off_count: usize,
    pub shadowed_count: usize,
    pub refused_count: usize,
    #[serde(default)]
    pub errors: Vec<String>,
}

/// Request payload for `CMD_ROAM_DOCS_READ` (`0x00EC`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamDocsReq {
    #[serde(default)]
    pub doc: Option<String>,
    #[serde(default)]
    pub outline: bool,
    #[serde(default)]
    pub section: Option<String>,
}

/// Summary row for a plugin or built-in document in `CMD_ROAM_DOCS_READ`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamDocSummaryDto {
    pub id: String,
    pub title: String,
    pub description: String,
    pub state: String,
}

/// Response payload for `CMD_ROAM_DOCS_READ` (`0x00EC`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamDocsResp {
    #[serde(default)]
    pub docs: Vec<RoamDocSummaryDto>,
    #[serde(default)]
    pub headings: Vec<String>,
    #[serde(default)]
    pub body: String,
}

/// Request payload for `CMD_ROAM_PLACE_MOVE` (`0x00ED`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPlaceMoveReq {
    pub place_id: String,
    pub target_parent_id: String,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub is_tv_kiosk: bool,
}

/// Response payload (`MovePreview` + result) for `CMD_ROAM_PLACE_MOVE` (`0x00ED`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPlaceMoveResp {
    pub place_id: String,
    pub old_parent_id: Option<String>,
    pub target_parent_id: String,
    pub moved: bool,
    #[serde(default)]
    pub subtree_size: usize,
    #[serde(default)]
    pub lost_inherited_things: Vec<String>,
    #[serde(default)]
    pub lost_principals_count: usize,
}

/// Request payload for `CMD_ROAM_PLACE_ARCHIVE` (`0x00EE`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPlaceArchiveReq {
    pub place_id: String,
    #[serde(default)]
    pub restore: bool,
    #[serde(default)]
    pub is_tv_kiosk: bool,
}

/// Response payload for `CMD_ROAM_PLACE_ARCHIVE` (`0x00EE`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamPlaceArchiveResp {
    pub place_id: String,
    pub archived: bool,
    pub affected_places: usize,
}

/// App registration metadata used by `Opens with` resolution (`apps.md`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamAppSpecDto {
    pub app_id: String,
    pub title: String,
    #[serde(default = "roam_default_true")]
    pub listed: bool,
    #[serde(default)]
    pub custom_chrome: bool,
    #[serde(default)]
    pub extend_into_title_bar: bool,
}

/// Twelve declarative UI extension points mapped from `ui-extension-points.md` (zero JS).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize_repr, Deserialize_repr,
)]
#[repr(u8)]
pub enum RoamUiExtensionSlotKind {
    AnswerFoot = 0,
    ComposerFooterView = 1,
    MessageFoot = 2,
    RunHead = 3,
    RunLine = 4,
    SessionHeaderPart = 5,
    SessionSidePart = 6,
    ComposerPart = 7,
    EntryRenderer = 8,
    ToolCard = 9,
    FileViewer = 10,
    CommandGroup = 11,
}

/// Metadata for one of the 44 built-in Roam plugins shipped inside Sharbh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuiltinRoamPluginSpec {
    pub name: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub required: bool,
}

/// Complete catalog of 44 clean-room built-in Roam plugins (6 required, 38 optional).
pub const BUILTIN_ROAM_PLUGINS: [BuiltinRoamPluginSpec; 44] = [
    BuiltinRoamPluginSpec {
        name: "srx.auth",
        title: "Auth",
        description: "Identity, tokens, and session checks.",
        required: true,
    },
    BuiltinRoamPluginSpec {
        name: "srx.things",
        title: "Things",
        description: "Hierarchical Places and Things model.",
        required: true,
    },
    BuiltinRoamPluginSpec {
        name: "srx.sessions",
        title: "Sessions",
        description: "Agent conversations, Chat Mode, and ReturnsDoc.",
        required: true,
    },
    BuiltinRoamPluginSpec {
        name: "srx.harness",
        title: "Harness",
        description: "Switched agent tools and prompt shaping.",
        required: true,
    },
    BuiltinRoamPluginSpec {
        name: "srx.control",
        title: "Control",
        description: "Plugin lifecycle, apply, and health.",
        required: true,
    },
    BuiltinRoamPluginSpec {
        name: "srx.chrome",
        title: "Chrome",
        description: "App switcher, title row, and command frame.",
        required: true,
    },
    BuiltinRoamPluginSpec {
        name: "srx.agent-to-agent",
        title: "Agent to Agent",
        description: "Place-scoped A2A dispatch with trust gates.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.backup",
        title: "Backup",
        description: "Encrypted local-first backups.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.canvas",
        title: "Canvas",
        description: "Collaborative drawing board and undo stack.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.coding",
        title: "Coding",
        description: "Projects, sessions, diffs, and worktrees app.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.commands",
        title: "Commands",
        description: "Command palette groups and shortcuts.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.context",
        title: "Context",
        description: "Session context inspector and budget.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.debug",
        title: "Debug",
        description: "Trace correlation and diagnostics.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.docs",
        title: "Docs",
        description: "Plugin README and outline documentation reader.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.environments",
        title: "Environments",
        description: "Execution environments and sandbox tiers.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.files",
        title: "Files",
        description: "Confined workspace file browser and viewers.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.git",
        title: "Git",
        description: "Repository status, commits, and branches.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.home",
        title: "Home",
        description: "App launcher and onboarding start view.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.host-bridge",
        title: "Host Bridge",
        description: "Local host integration facade.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.html-widgets",
        title: "Declarative Widgets",
        description: "Zero-JS declarative widget slot cards.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.layout",
        title: "Layout",
        description: "Responsive pane grid and region presets.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.markdown-documents",
        title: "Markdown Documents",
        description: "Reference Markdown document Thing kind.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.mcp",
        title: "MCP",
        description: "Model Context Protocol servers and grants.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.mentions",
        title: "Mentions",
        description: "Typed @file, @thing, and @person mentions.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.model-tools",
        title: "Model Tools",
        description: "Tool discovery and code-mode docs.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.onboarding",
        title: "Onboarding",
        description: "12-step Craft Your Sharbh checklist.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.ports",
        title: "Ports",
        description: "Local port forwarding metadata.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.preferences",
        title: "Preferences",
        description: "12 Roam settings with tighten-only overrides.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.prompt",
        title: "Prompt",
        description: "System prompt layers and instructions.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.providers",
        title: "Providers",
        description: "Model provider catalog and sign-ins.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.public-address",
        title: "Public Address",
        description: "RFC 1123 public host allowlist guard.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.relay-sharing",
        title: "Relay Sharing",
        description: "Opt-in self-hosted srx-relay sharing (Radius parity).",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.runner",
        title: "Runner",
        description: "Supervised command and worker execution.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.search",
        title: "Search",
        description: "Scrubbed committed message search index.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.secrets",
        title: "Secrets",
        description: "Vault references and linear secret scrubbing.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.shell-env",
        title: "Shell Env",
        description: "Confined shell environment defaults.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.sign-in",
        title: "Sign In",
        description: "Device pairing and approval inbox prompts.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.ssh",
        title: "SSH",
        description: "Remote SSH host target things.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.subagents",
        title: "Subagents",
        description: "Parallel subagent conversations and bar.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.terminals",
        title: "Terminals",
        description: "Live PTY terminal panes.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.tools",
        title: "Tools",
        description: "Read, write, edit, and sandboxed shell tools.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.transcript",
        title: "Transcript",
        description: "Steps, detail levels, and entry renderers.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.translations",
        title: "Translations",
        description: "Localized message catalogs.",
        required: false,
    },
    BuiltinRoamPluginSpec {
        name: "srx.vcs",
        title: "VCS",
        description: "Unified diff review and checkpoint revert.",
        required: false,
    },
];

fn roam_default_on() -> String {
    String::from("on")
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
        assert_eq!(ROAM_RANGE_END, 0x00EE);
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
            rpc_kind::CMD_ROAM_PLUGIN_LIST,
            rpc_kind::CMD_ROAM_PLUGIN_TOGGLE,
            rpc_kind::CMD_ROAM_PLUGIN_APPLY,
            rpc_kind::CMD_ROAM_DOCS_READ,
            rpc_kind::CMD_ROAM_PLACE_MOVE,
            rpc_kind::CMD_ROAM_PLACE_ARCHIVE,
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
