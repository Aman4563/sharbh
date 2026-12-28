//! Multi-principal Team Spaces wire DTOs and opcode re-exports (`ADR-0036`, `0x0DC0..=0x0DC7`).

use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

pub use crate::version::rpc_kind::{
    CMD_SPACE_APPROVAL_EDIT_CONFIRM, CMD_SPACE_CREATE, CMD_SPACE_DAG_APPEND, CMD_SPACE_DAG_SYNC,
    CMD_SPACE_LIST, CMD_SPACE_MEMBER_REMOVE, CMD_SPACE_ROLE_GRANT, CMD_SPACE_ROTATE_EPOCH,
    TEAM_SPACES_RANGE_END, TEAM_SPACES_RANGE_START,
};

/// Maximum Spaces returned in one `CMD_SPACE_LIST` response.
pub const MAX_SPACE_LIST_LIMIT: usize = 512;

/// Summary view of one merged Team Space returned by `srxd`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceSummaryDto {
    pub space_id: String,
    pub current_epoch: u64,
    pub member_count: usize,
    pub revoked_count: usize,
    pub head_count: usize,
}

/// Request payload for `CMD_SPACE_CREATE` (`0x0DC0`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceCreateReq {
    pub space_id: String,
    pub genesis_node_json: String,
    #[serde(default)]
    pub epoch_header_json: Option<String>,
    #[serde(default)]
    pub actor_role: Option<String>,
    #[serde(default)]
    pub surface_kind: Option<crate::SurfaceKind>,
}

/// Request payload for `CMD_SPACE_LIST` (`0x0DC1`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceListReq {
    #[serde(default)]
    pub limit: Option<usize>,
}

/// Response payload for `CMD_SPACE_LIST` (`0x0DC1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceListResp {
    pub spaces: Vec<SpaceSummaryDto>,
}

/// Request payload for `CMD_SPACE_DAG_APPEND` (`0x0DC2`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceDagAppendReq {
    pub space_id: String,
    pub node_json: String,
    #[serde(default)]
    pub epoch_header_json: Option<String>,
    #[serde(default)]
    pub actor_role: Option<String>,
    #[serde(default)]
    pub surface_kind: Option<crate::SurfaceKind>,
}

/// Response payload for DAG mutation RPCs (`0x0DC2`, `0x0DC4`, `0x0DC5`, `0x0DC6`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceDagAppendResp {
    pub summary: SpaceSummaryDto,
    pub node_hash_hex: String,
}

/// Request payload for `CMD_SPACE_DAG_SYNC` (`0x0DC3`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceDagSyncReq {
    pub space_id: String,
    #[serde(default)]
    pub known_node_hashes_hex: Vec<String>,
    #[serde(default)]
    pub actor_role: Option<String>,
    #[serde(default)]
    pub surface_kind: Option<crate::SurfaceKind>,
}

/// Response payload for `CMD_SPACE_DAG_SYNC` (`0x0DC3`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceDagSyncResp {
    pub space_id: String,
    pub missing_nodes_json: Vec<String>,
    pub current_epoch: u64,
    #[serde(default)]
    pub current_epoch_header_json: Option<String>,
}

/// Request payload for `CMD_SPACE_ROTATE_EPOCH` (`0x0DC4`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceRotateEpochReq {
    pub space_id: String,
    pub node_json: String,
    #[serde(default)]
    pub epoch_header_json: Option<String>,
    #[serde(default)]
    pub actor_role: Option<String>,
    #[serde(default)]
    pub surface_kind: Option<crate::SurfaceKind>,
}

/// Request payload for `CMD_SPACE_ROLE_GRANT` (`0x0DC5`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceRoleGrantReq {
    pub space_id: String,
    pub node_json: String,
    #[serde(default)]
    pub actor_role: Option<String>,
    #[serde(default)]
    pub surface_kind: Option<crate::SurfaceKind>,
}

/// Request payload for `CMD_SPACE_MEMBER_REMOVE` (`0x0DC6`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceMemberRemoveReq {
    pub space_id: String,
    pub node_json: String,
    #[serde(default)]
    pub epoch_header_json: Option<String>,
    #[serde(default)]
    pub actor_role: Option<String>,
    #[serde(default)]
    pub surface_kind: Option<crate::SurfaceKind>,
}

/// Request payload for `CMD_SPACE_APPROVAL_EDIT_CONFIRM` (`0x0DC7`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceApprovalEditConfirmReq {
    pub space_id: String,
    pub request_id_hex: String,
    pub action_digest_hex: String,
    pub edited_patch_sha256_hex: String,
    pub actor: String,
    #[serde(default)]
    pub actor_role: Option<String>,
    #[serde(default)]
    pub surface_kind: Option<crate::SurfaceKind>,
}

/// Response payload for `CMD_SPACE_APPROVAL_EDIT_CONFIRM` (`0x0DC7`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceApprovalEditConfirmResp {
    pub accepted: bool,
    pub space_id: String,
    pub request_id_hex: String,
    #[serde(default)]
    pub audit_seq: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;
    use alloc::vec;

    #[test]
    fn space_dtos_roundtrip_and_deny_unknown_fields() {
        let create = SpaceCreateReq {
            space_id: "team-alpha".to_string(),
            genesis_node_json: "{}".to_string(),
            epoch_header_json: Some("{}".to_string()),
            actor_role: Some("Operator".to_string()),
            surface_kind: Some(crate::SurfaceKind::Cli),
        };
        let raw = match serde_json::to_string(&create) {
            Ok(s) => s,
            Err(e) => panic!("serialize create: {e}"),
        };
        let back: SpaceCreateReq = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(e) => panic!("deserialize create: {e}"),
        };
        assert_eq!(back, create);
        assert!(
            serde_json::from_str::<SpaceCreateReq>(
                r#"{"space_id":"a","genesis_node_json":"{}","extra":true}"#
            )
            .is_err()
        );

        let sync = SpaceDagSyncReq {
            space_id: "team-alpha".to_string(),
            known_node_hashes_hex: vec!["00".to_string()],
            actor_role: None,
            surface_kind: None,
        };
        let raw_sync = match serde_json::to_string(&sync) {
            Ok(s) => s,
            Err(e) => panic!("serialize sync: {e}"),
        };
        let back_sync: SpaceDagSyncReq = match serde_json::from_str(&raw_sync) {
            Ok(v) => v,
            Err(e) => panic!("deserialize sync: {e}"),
        };
        assert_eq!(back_sync, sync);

        let confirm = SpaceApprovalEditConfirmReq {
            space_id: "team-alpha".to_string(),
            request_id_hex: "01".repeat(16),
            action_digest_hex: "02".repeat(32),
            edited_patch_sha256_hex: "03".repeat(32),
            actor: "srx".to_string(),
            actor_role: Some("Operator".to_string()),
            surface_kind: Some(crate::SurfaceKind::Cli),
        };
        let raw_confirm = match serde_json::to_string(&confirm) {
            Ok(s) => s,
            Err(e) => panic!("serialize confirm: {e}"),
        };
        let back_confirm: SpaceApprovalEditConfirmReq = match serde_json::from_str(&raw_confirm) {
            Ok(v) => v,
            Err(e) => panic!("deserialize confirm: {e}"),
        };
        assert_eq!(back_confirm, confirm);
        assert!(serde_json::from_str::<SpaceListReq>(r#"{"limit":10,"bogus":1}"#).is_err());
    }
}
