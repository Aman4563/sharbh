//! CLI commands for multi-principal Team Spaces (`srx space`, `ADR-0036`).
//!
//! Uses only `srx-proto`, `srx-kernel`, and local Ed25519 signing (zero `L1 -> L2`/`L4` edge).

use crate::{default_state_dir, print_or_json};
use clap::Subcommand;
use ed25519_dalek::SigningKey;
use sha2::{Digest, Sha256};
use srx_kernel::collab::spaces::{
    DetachedEpochHeader, MemberDekStanza, SpaceDagOp, sign_space_dag_node,
};
use srx_proto::{
    CMD_SPACE_APPROVAL_EDIT_CONFIRM, CMD_SPACE_CREATE, CMD_SPACE_DAG_SYNC, CMD_SPACE_LIST,
    SpaceApprovalEditConfirmReq, SpaceApprovalEditConfirmResp, SpaceCreateReq, SpaceDagSyncReq,
    SpaceDagSyncResp, SpaceListReq, SpaceListResp, SpaceSummaryDto, SurfaceKind,
};
use std::path::{Path, PathBuf};

#[derive(Debug, Subcommand)]
pub enum SpaceAction {
    /// Create a new Team Space and sign its genesis DAG node.
    Create {
        #[arg(long)]
        id: String,
        #[arg(long)]
        seed_hex: Option<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// List active Team Spaces managed by `srxd`.
    List {
        #[arg(long, default_value_t = 128)]
        limit: usize,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Sync missing DAG nodes and detached epoch header from `srxd`.
    Sync {
        #[arg(long)]
        id: String,
        #[arg(long = "known")]
        known_hashes: Vec<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Confirm an edited approval request via atomic single-use CAS in `srxd`.
    ConfirmEdit {
        #[arg(long)]
        id: String,
        #[arg(long)]
        request_id: String,
        #[arg(long)]
        action_digest: String,
        #[arg(long)]
        edited_patch_sha256: String,
        #[arg(long, default_value = "srx-cli")]
        actor: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

fn decode_seed_32(seed_hex: Option<&str>) -> Result<[u8; 32], String> {
    if let Some(raw) = seed_hex {
        let clean = raw.trim();
        if clean.len() != 64 {
            return Err("seed_hex must be exactly 64 hex chars".to_owned());
        }
        let mut out = [0u8; 32];
        let b = clean.as_bytes();
        for i in 0..32 {
            let hi = (b[i * 2] as char)
                .to_digit(16)
                .ok_or_else(|| "invalid hex in seed_hex".to_owned())? as u8;
            let lo = (b[i * 2 + 1] as char)
                .to_digit(16)
                .ok_or_else(|| "invalid hex in seed_hex".to_owned())? as u8;
            out[i] = (hi << 4) | lo;
        }
        return Ok(out);
    }
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).map_err(|e| format!("generate signing seed: {e}"))?;
    Ok(seed)
}

fn build_create_req(space_id: &str, seed: [u8; 32], now_ns: i64) -> Result<SpaceCreateReq, String> {
    let sk = SigningKey::from_bytes(&seed);
    let pk = sk.verifying_key().to_bytes();
    let mut h = Sha256::new();
    h.update(b"SRX-SPACE-DEK-COMMIT-V1\0");
    h.update(space_id.as_bytes());
    h.update(now_ns.to_le_bytes());
    let mut dek_commit = [0u8; 32];
    dek_commit.copy_from_slice(&h.finalize());
    let hdr = DetachedEpochHeader {
        space_id: space_id.to_owned(),
        epoch: 1,
        dek_commitment_sha256: dek_commit,
        stanzas: vec![MemberDekStanza {
            member_pk: pk,
            envelope_ver: 1,
            stanza_bytes: pk.to_vec(),
        }],
    };
    let hdr_sha = hdr.header_sha256().map_err(|e| e.to_string())?;
    let genesis = sign_space_dag_node(
        space_id,
        vec![],
        &sk,
        SpaceDagOp::Genesis {
            space_id: space_id.to_owned(),
            epoch: 1,
            epoch_header_sha256: hdr_sha,
            dek_commitment_sha256: dek_commit,
        },
        now_ns,
    )
    .map_err(|e| e.to_string())?;
    Ok(SpaceCreateReq {
        space_id: space_id.to_owned(),
        genesis_node_json: serde_json::to_string(&genesis).map_err(|e| e.to_string())?,
        epoch_header_json: Some(serde_json::to_string(&hdr).map_err(|e| e.to_string())?),
        actor_role: Some("Operator".to_owned()),
        surface_kind: Some(SurfaceKind::Cli),
    })
}

#[cfg(unix)]
fn space_rpc<Req: serde::Serialize, Resp: serde::de::DeserializeOwned>(
    state_dir: &Path,
    kind: u16,
    req: &Req,
) -> Result<Resp, String> {
    let sock = state_dir.join("client.sock");
    let mut client = srx_proto::LocalRpcClient::connect_with_caps(
        &sock,
        srx_proto::SocketPlane::Client,
        srx_proto::CapFlags::TEAM_SPACES_V1.bits(),
    )
    .map_err(|e| format!("connect srxd ({}): {e}", sock.display()))?;
    if client.negotiated_caps() & srx_proto::CapFlags::TEAM_SPACES_V1.bits() == 0 {
        return Err("srxd does not advertise TEAM_SPACES_V1".to_owned());
    }
    let body = serde_json::to_vec(req).map_err(|e| e.to_string())?;
    let raw = client.call_raw(kind, body).map_err(|e| e.to_string())?;
    serde_json::from_slice(&raw).map_err(|e| e.to_string())
}

#[cfg(not(unix))]
fn space_rpc<Req: serde::Serialize, Resp: serde::de::DeserializeOwned>(
    _state_dir: &Path,
    _kind: u16,
    _req: &Req,
) -> Result<Resp, String> {
    Err("srx space RPC requires Unix domain sockets".to_owned())
}

pub fn handle_space_command(action: SpaceAction, global_json: bool) -> Result<(), String> {
    let now_ns = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as i64)
        .unwrap_or(0);
    match action {
        SpaceAction::Create {
            id,
            seed_hex,
            state_dir,
            json,
        } => {
            let sd = state_dir.unwrap_or_else(default_state_dir);
            let seed = decode_seed_32(seed_hex.as_deref())?;
            let req = build_create_req(&id, seed, now_ns)?;
            let resp: SpaceSummaryDto = space_rpc(&sd, CMD_SPACE_CREATE, &req)?;
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            print_or_json(
                &val,
                json || global_json,
                &format!(
                    "Created Space '{}' epoch={} members={}",
                    resp.space_id, resp.current_epoch, resp.member_count
                ),
            )
        }
        SpaceAction::List {
            limit,
            state_dir,
            json,
        } => {
            let sd = state_dir.unwrap_or_else(default_state_dir);
            let resp: SpaceListResp =
                space_rpc(&sd, CMD_SPACE_LIST, &SpaceListReq { limit: Some(limit) })?;
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            let summary = format!("{} team space(s)", resp.spaces.len());
            print_or_json(&val, json || global_json, &summary)
        }
        SpaceAction::Sync {
            id,
            known_hashes,
            state_dir,
            json,
        } => {
            let sd = state_dir.unwrap_or_else(default_state_dir);
            let resp: SpaceDagSyncResp = space_rpc(
                &sd,
                CMD_SPACE_DAG_SYNC,
                &SpaceDagSyncReq {
                    space_id: id,
                    known_node_hashes_hex: known_hashes,
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::Cli),
                },
            )?;
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            let summary = format!(
                "Space '{}' epoch={} missing_nodes={}",
                resp.space_id,
                resp.current_epoch,
                resp.missing_nodes_json.len()
            );
            print_or_json(&val, json || global_json, &summary)
        }
        SpaceAction::ConfirmEdit {
            id,
            request_id,
            action_digest,
            edited_patch_sha256,
            actor,
            state_dir,
            json,
        } => {
            let sd = state_dir.unwrap_or_else(default_state_dir);
            let resp: SpaceApprovalEditConfirmResp = space_rpc(
                &sd,
                CMD_SPACE_APPROVAL_EDIT_CONFIRM,
                &SpaceApprovalEditConfirmReq {
                    space_id: id,
                    request_id_hex: request_id,
                    action_digest_hex: action_digest,
                    edited_patch_sha256_hex: edited_patch_sha256,
                    actor,
                    actor_role: Some("Operator".to_owned()),
                    surface_kind: Some(SurfaceKind::Cli),
                },
            )?;
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            let summary = format!(
                "Space '{}' request={} accepted={}",
                resp.space_id, resp.request_id_hex, resp.accepted
            );
            print_or_json(&val, json || global_json, &summary)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_kernel::collab::spaces::{SpaceDagNode, verify_space_dag_node};

    #[test]
    fn build_create_req_signs_verifiable_genesis_and_validates_seed_hex() {
        assert!(decode_seed_32(Some("abcd")).is_err());
        let seed = match decode_seed_32(Some(&"11".repeat(32))) {
            Ok(s) => s,
            Err(e) => panic!("decode seed: {e}"),
        };
        let req = match build_create_req("team-cli", seed, 1_000) {
            Ok(r) => r,
            Err(e) => panic!("build create req: {e}"),
        };
        let node: SpaceDagNode = match serde_json::from_str(&req.genesis_node_json) {
            Ok(n) => n,
            Err(e) => panic!("decode node: {e}"),
        };
        assert_eq!(node.space_id, "team-cli");
        assert!(verify_space_dag_node(&node).is_ok());
        assert!(req.epoch_header_json.is_some());
    }
}
