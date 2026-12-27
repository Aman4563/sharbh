//! Clean-room live collaboration worker engine (`collab-live`, `FF-105`, `FF-163`).
//!
//! Uses Sharbh's existing `Apache-2.0` `LocalCrdtStore`, `FollowModeState`,
//! `CollabChannelTree`, `AudioCallRoom`, `ed25519-dalek` delta signing, and
//! `srx_policy::validate_relay_authority` with zero `loro`/`MPL-2.0`, `xxhash-rust`/`BSL-1.0`,
//! or `str0m`/`aws-lc-rs` dependencies.

use crate::crdt::{CrdtDeltaFrame, LocalCrdtStore};
use crate::iroh::relay_mode_for_egress;
use crate::live::{
    AudioCallRoom, CollabChannelTree, FollowModeState, PeerCursorState, reject_zed_cloud_endpoint,
};
use crate::{CollabError, CrdtStore, PeerIdentity, hex_encode};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use iroh::address_lookup::memory::MemoryLookup;
use iroh::endpoint::{Connection, RecvStream, SendStream, presets};
use iroh::protocol::{AcceptError, ProtocolHandler, Router};
use iroh::{Endpoint, EndpointAddr, RelayMap, RelayUrl, SecretKey};
use serde::{Deserialize, Serialize};
use srx_policy::ActorPrincipal;
use srx_proto::EgressTier;
use std::collections::BTreeMap;
use std::net::IpAddr;
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Hard snapshot size cap enforced on import and export (`8 MiB`).
pub const MAX_WORKER_SNAPSHOT_BYTES: usize = 8 * 1024 * 1024;
/// Default idle TTL for `srx-collab-worker` before clean exit (`60 s`).
pub const DEFAULT_WORKER_IDLE_TTL_SECS: u64 = 60;
/// Maximum configurable idle TTL (`24 h`).
pub const MAX_WORKER_IDLE_TTL_SECS: u64 = 86_400;
/// Maximum allowed collaboration document identifier length in bytes.
pub const MAX_COLLAB_DOC_ID_BYTES: usize = 256;
/// Authenticated QUIC ALPN used by `CollabIrohNode` for live peer frames.
pub const COLLAB_LIVE_ALPN: &[u8] = b"sharbh/collab-live/1";
/// Maximum serialized length of one peer frame on `sharbh/collab-live/1` (`256 KiB`).
pub const MAX_COLLAB_P2P_FRAME_BYTES: usize = 256 * 1024;
const MAX_COLLAB_P2P_STREAMS_PER_CONN: usize = 32;
const COLLAB_P2P_IO_TIMEOUT: Duration = Duration::from_secs(5);
const COLLAB_P2P_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// Domain separator for signed collaboration delta envelopes.
const COLLAB_DELTA_DOMAIN: &[u8] = b"SRX-COLLAB-DELTA-V1\0";

fn is_unsafe_collab_char(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}'
                | '\u{034F}'
                | '\u{061C}'
                | '\u{115F}'..='\u{1160}'
                | '\u{17B4}'..='\u{17B5}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{3164}'
                | '\u{FEFF}'
                | '\u{FFA0}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{E0000}'..='\u{E007F}'
        )
}

fn validate_doc_id(doc_id: &str) -> Result<(), CollabError> {
    if doc_id.is_empty()
        || doc_id.len() > MAX_COLLAB_DOC_ID_BYTES
        || doc_id.chars().any(is_unsafe_collab_char)
    {
        return Err(CollabError::Transport(
            "invalid collaboration doc_id".to_owned(),
        ));
    }
    Ok(())
}

/// Actor origin evaluated by collaboration worker privilege checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CollabPeerOrigin {
    /// Local human/agent origin carrying a workspace [`ActorPrincipal`].
    Local(ActorPrincipal),
    /// Remote collaboration peer (denied local privileged execution).
    RemotePeer,
}

/// Signed collaboration CRDT delta envelope verified before merge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedDeltaEnvelope {
    pub doc_id: String,
    pub author_pubkey: [u8; 32],
    pub frame_bytes: Vec<u8>,
    pub signature: Vec<u8>,
}

fn delta_signing_bytes(doc_id: &str, author_pubkey: &[u8; 32], frame_bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(
        COLLAB_DELTA_DOMAIN.len() + 4 + doc_id.len() + 32 + 4 + frame_bytes.len(),
    );
    out.extend_from_slice(COLLAB_DELTA_DOMAIN);
    out.extend_from_slice(&(doc_id.len() as u32).to_le_bytes());
    out.extend_from_slice(doc_id.as_bytes());
    out.extend_from_slice(author_pubkey);
    out.extend_from_slice(&(frame_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(frame_bytes);
    out
}

/// Signs a serialized [`CrdtDeltaFrame`] with an Ed25519 signing key.
pub fn sign_delta_frame(
    doc_id: &str,
    frame: &CrdtDeltaFrame,
    signing_key: &SigningKey,
) -> Result<SignedDeltaEnvelope, CollabError> {
    validate_doc_id(doc_id)?;
    let frame_bytes =
        serde_json::to_vec(frame).map_err(|e| CollabError::Transport(e.to_string()))?;
    if frame_bytes.len() > MAX_WORKER_SNAPSHOT_BYTES {
        return Err(CollabError::CrdtRssBudgetExceeded {
            rss_bytes: frame_bytes.len(),
            limit_bytes: MAX_WORKER_SNAPSHOT_BYTES,
        });
    }
    let author_pubkey = signing_key.verifying_key().to_bytes();
    let msg = delta_signing_bytes(doc_id, &author_pubkey, &frame_bytes);
    let sig = signing_key.sign(&msg);
    Ok(SignedDeltaEnvelope {
        doc_id: doc_id.to_owned(),
        author_pubkey,
        frame_bytes,
        signature: sig.to_bytes().to_vec(),
    })
}

/// Rejects local privileged execution requests initiated by a remote collaboration peer.
pub fn authorize_local_exec(origin: CollabPeerOrigin) -> Result<(), CollabError> {
    match origin {
        CollabPeerOrigin::RemotePeer => Err(CollabError::Transport(
            "RemotePeer is denied local privileged execution".to_owned(),
        )),
        CollabPeerOrigin::Local(_) => Ok(()),
    }
}

/// Filters ICE candidates so local/host IPs never leak under `AirgapLocal` or relay-only tiers.
pub fn filter_ice_candidates(egress: EgressTier, candidates: &[String]) -> Vec<String> {
    if egress == EgressTier::AirgapLocal {
        return Vec::new();
    }
    candidates
        .iter()
        .filter(|cand| !is_local_ice_candidate(cand))
        .cloned()
        .collect()
}

fn is_local_ice_candidate(candidate: &str) -> bool {
    let lower = candidate.to_ascii_lowercase();
    if lower.contains(" typ host")
        || lower.contains(".local")
        || lower.contains(".internal")
        || lower.contains(".home.arpa")
        || lower.contains("localhost")
    {
        return true;
    }
    for token in lower.split_whitespace() {
        let stripped = token.trim_matches(|c| matches!(c, '[' | ']' | ','));
        if let Ok(ip) = stripped.parse::<IpAddr>()
            && is_local_or_private_ip(ip)
        {
            return true;
        }
    }
    false
}

fn is_local_or_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let octets = v4.octets();
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_multicast()
                || octets[0] == 0
                || octets[0] >= 240
                || (octets[0] == 100 && (64..=127).contains(&octets[1]))
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_local_or_private_ip(IpAddr::V4(v4));
            }
            if let Some(v4) = v6.to_ipv4() {
                return is_local_or_private_ip(IpAddr::V4(v4));
            }
            let seg0 = v6.segments()[0];
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (seg0 & 0xfe00) == 0xfc00
                || (seg0 & 0xffc0) == 0xfe80
        }
    }
}

/// Authenticated P2P collaboration frame carried over `sharbh/collab-live/1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CollabWireFrame {
    Cursor(PeerCursorState),
    Follow {
        follower_node_id: [u8; 32],
        target_node_id: Option<[u8; 32]>,
    },
    Voice {
        node_id: [u8; 32],
        muted: bool,
        deafened: bool,
    },
    Delta(SignedDeltaEnvelope),
}

/// Pure-Rust live collaboration engine run inside `srx-collab-worker`.
pub struct CollabLiveEngine {
    local_node_id: [u8; 32],
    egress: EgressTier,
    relay_url: Option<String>,
    peers: BTreeMap<[u8; 32], PeerIdentity>,
    pub crdt: LocalCrdtStore,
    pub follow: FollowModeState,
    pub channels: CollabChannelTree,
    pub active_room: Option<AudioCallRoom>,
}

impl CollabLiveEngine {
    /// Creates a new fail-closed collaboration engine bound to `local_node_id` and `egress`.
    pub fn new(local_node_id: [u8; 32], egress: EgressTier) -> Self {
        Self {
            local_node_id,
            egress,
            relay_url: None,
            peers: BTreeMap::new(),
            crdt: LocalCrdtStore::new(),
            follow: FollowModeState::new(local_node_id),
            channels: CollabChannelTree::new(),
            active_room: None,
        }
    }

    /// Returns this engine's local Ed25519 node identifier.
    pub fn local_node_id(&self) -> [u8; 32] {
        self.local_node_id
    }

    /// Returns the active relay URL once validated.
    pub fn relay_url(&self) -> Option<&str> {
        self.relay_url.as_deref()
    }

    /// Registers a known peer identity (or marks revocation updates).
    pub fn register_peer(&mut self, peer: PeerIdentity) {
        self.peers.insert(peer.node_id, peer);
    }

    /// Joins a live room, blocking `AirgapLocal` and refusing Zed/Delta cloud or SSRF relays.
    pub fn join_room(
        &mut self,
        room_id: &str,
        relay_url: Option<&str>,
        egress: EgressTier,
    ) -> Result<(), CollabError> {
        if egress == EgressTier::AirgapLocal {
            return Err(CollabError::RelayDeniedByEgress { tier: egress });
        }
        if let Some(url) = relay_url {
            reject_zed_cloud_endpoint(url)?;
        }
        let room = AudioCallRoom::new(room_id)?;
        self.egress = egress;
        self.relay_url = relay_url.map(str::to_owned);
        self.active_room = Some(room);
        Ok(())
    }

    /// Leaves the active collaboration room and clears the validated relay pointer.
    pub fn leave_room(&mut self) {
        self.active_room = None;
        self.relay_url = None;
        self.follow.unfollow();
    }

    /// Verifies peer registration, revocation status, size cap, and Ed25519 signature before merge.
    pub fn verify_and_merge_delta(
        &self,
        envelope: &SignedDeltaEnvelope,
    ) -> Result<(), CollabError> {
        validate_doc_id(&envelope.doc_id)?;
        if envelope.frame_bytes.len() > MAX_WORKER_SNAPSHOT_BYTES {
            return Err(CollabError::CrdtRssBudgetExceeded {
                rss_bytes: envelope.frame_bytes.len(),
                limit_bytes: MAX_WORKER_SNAPSHOT_BYTES,
            });
        }
        let op_id_hex = hex_encode(&envelope.author_pubkey[..8]);
        if envelope.author_pubkey.iter().all(|&b| b == 0) {
            return Err(CollabError::SignatureInvalid { op_id_hex });
        }
        let peer = self.peers.get(&envelope.author_pubkey).ok_or_else(|| {
            CollabError::SignatureInvalid {
                op_id_hex: op_id_hex.clone(),
            }
        })?;
        if peer.revoked {
            return Err(CollabError::PeerRevoked {
                node_id_hex: hex_encode(&peer.node_id),
            });
        }
        let vk = VerifyingKey::from_bytes(&envelope.author_pubkey).map_err(|_| {
            CollabError::SignatureInvalid {
                op_id_hex: op_id_hex.clone(),
            }
        })?;
        if vk.is_weak() {
            return Err(CollabError::SignatureInvalid { op_id_hex });
        }
        let sig_bytes: [u8; 64] = envelope.signature.as_slice().try_into().map_err(|_| {
            CollabError::SignatureInvalid {
                op_id_hex: op_id_hex.clone(),
            }
        })?;
        let sig = Signature::from_bytes(&sig_bytes);
        let msg = delta_signing_bytes(
            &envelope.doc_id,
            &envelope.author_pubkey,
            &envelope.frame_bytes,
        );
        vk.verify_strict(&msg, &sig)
            .map_err(|_| CollabError::SignatureInvalid { op_id_hex })?;
        self.crdt
            .apply_delta(&envelope.doc_id, &envelope.frame_bytes)
    }

    /// Applies an incoming frame after enforcing sender identity equality with QUIC `remote_peer_id`.
    pub fn apply_authenticated_wire_frame(
        &mut self,
        remote_peer_id: [u8; 32],
        frame: CollabWireFrame,
    ) -> Result<(), CollabError> {
        if remote_peer_id == [0u8; 32] {
            return Err(CollabError::Transport(
                "zero remote_peer_id rejected".to_owned(),
            ));
        }
        match frame {
            CollabWireFrame::Cursor(cursor) => {
                if cursor.node_id != remote_peer_id {
                    return Err(CollabError::Transport(
                        "spoofed cursor node_id does not match remote peer".to_owned(),
                    ));
                }
                let _ = self.follow.update_cursor(cursor)?;
                Ok(())
            }
            CollabWireFrame::Follow {
                follower_node_id,
                target_node_id,
            } => {
                if follower_node_id != remote_peer_id {
                    return Err(CollabError::Transport(
                        "spoofed follower_node_id does not match remote peer".to_owned(),
                    ));
                }
                self.follow
                    .set_peer_follow(follower_node_id, target_node_id);
                Ok(())
            }
            CollabWireFrame::Voice {
                node_id,
                muted,
                deafened,
            } => {
                if node_id != remote_peer_id {
                    return Err(CollabError::Transport(
                        "spoofed voice node_id does not match remote peer".to_owned(),
                    ));
                }
                let room = self.active_room.as_mut().ok_or_else(|| {
                    CollabError::Transport(
                        "no active collaboration room for voice frame".to_owned(),
                    )
                })?;
                room.set_deafened(&remote_peer_id, deafened)?;
                if !deafened {
                    room.set_muted(&remote_peer_id, muted)?;
                }
                Ok(())
            }
            CollabWireFrame::Delta(envelope) => {
                if envelope.author_pubkey != remote_peer_id {
                    return Err(CollabError::Transport(
                        "spoofed delta author_pubkey does not match remote peer".to_owned(),
                    ));
                }
                self.verify_and_merge_delta(&envelope)
            }
        }
    }

    /// Exports a bounded JSON snapshot enforcing [`MAX_WORKER_SNAPSHOT_BYTES`].
    pub fn export_bounded_snapshot(&self, doc_id: &str) -> Result<Vec<u8>, CollabError> {
        let bytes = self.crdt.export_interop_json(doc_id)?;
        if bytes.len() > MAX_WORKER_SNAPSHOT_BYTES {
            return Err(CollabError::CrdtRssBudgetExceeded {
                rss_bytes: bytes.len(),
                limit_bytes: MAX_WORKER_SNAPSHOT_BYTES,
            });
        }
        Ok(bytes)
    }
}

async fn write_collab_wire_frame(
    send: &mut SendStream,
    frame: &CollabWireFrame,
) -> Result<(), CollabError> {
    let payload = serde_json::to_vec(frame).map_err(|e| CollabError::Transport(e.to_string()))?;
    if payload.is_empty() || payload.len() > MAX_COLLAB_P2P_FRAME_BYTES {
        return Err(CollabError::Transport(format!(
            "collab wire frame size {} out of bounds (1..={MAX_COLLAB_P2P_FRAME_BYTES})",
            payload.len()
        )));
    }
    let len_u32 = u32::try_from(payload.len())
        .map_err(|_| CollabError::Transport("collab wire frame length overflow".to_owned()))?;
    let mut wire = Vec::with_capacity(4 + payload.len());
    wire.extend_from_slice(&len_u32.to_be_bytes());
    wire.extend_from_slice(&payload);
    tokio::time::timeout(COLLAB_P2P_IO_TIMEOUT, send.write_all(&wire))
        .await
        .map_err(|_| CollabError::Transport("collab wire write timed out".to_owned()))?
        .map_err(|e| CollabError::Transport(format!("write collab wire frame: {e}")))
}

async fn read_collab_wire_frame(recv: &mut RecvStream) -> Result<CollabWireFrame, CollabError> {
    let mut len_buf = [0u8; 4];
    tokio::time::timeout(COLLAB_P2P_IO_TIMEOUT, recv.read_exact(&mut len_buf))
        .await
        .map_err(|_| CollabError::Transport("collab wire length read timed out".to_owned()))?
        .map_err(|e| CollabError::Transport(format!("read collab wire length: {e}")))?;
    let payload_len = usize::try_from(u32::from_be_bytes(len_buf))
        .map_err(|_| CollabError::Transport("collab wire length conversion failed".to_owned()))?;
    if payload_len == 0 || payload_len > MAX_COLLAB_P2P_FRAME_BYTES {
        return Err(CollabError::Transport(format!(
            "collab wire frame size {payload_len} out of bounds (1..={MAX_COLLAB_P2P_FRAME_BYTES})"
        )));
    }
    let mut buf = vec![0u8; payload_len];
    tokio::time::timeout(COLLAB_P2P_IO_TIMEOUT, recv.read_exact(&mut buf))
        .await
        .map_err(|_| CollabError::Transport("collab wire payload read timed out".to_owned()))?
        .map_err(|e| CollabError::Transport(format!("read collab wire payload: {e}")))?;
    serde_json::from_slice(&buf)
        .map_err(|e| CollabError::Transport(format!("decode collab wire frame: {e}")))
}

#[derive(Clone)]
struct CollabLiveProtocolHandler {
    engine: Arc<Mutex<CollabLiveEngine>>,
}

impl std::fmt::Debug for CollabLiveProtocolHandler {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CollabLiveProtocolHandler").finish()
    }
}

impl ProtocolHandler for CollabLiveProtocolHandler {
    async fn accept(&self, connection: Connection) -> Result<(), AcceptError> {
        let remote_id = *connection.remote_id().as_bytes();
        let mut handled = 0usize;
        while handled < MAX_COLLAB_P2P_STREAMS_PER_CONN {
            let (mut send, mut recv) =
                match tokio::time::timeout(COLLAB_P2P_IO_TIMEOUT, connection.accept_bi()).await {
                    Ok(Ok(streams)) => streams,
                    Ok(Err(_)) | Err(_) => break,
                };
            handled += 1;
            let frame = match read_collab_wire_frame(&mut recv).await {
                Ok(f) => f,
                Err(_) => {
                    let _ = send.write_all(&[0u8]).await;
                    let _ = send.finish();
                    break;
                }
            };
            let ok = self.engine.lock().ok().is_some_and(|mut eng| {
                eng.apply_authenticated_wire_frame(remote_id, frame).is_ok()
            });
            let status_byte = if ok { 1u8 } else { 0u8 };
            let _ = tokio::time::timeout(COLLAB_P2P_IO_TIMEOUT, send.write_all(&[status_byte]))
                .await;
            let _ = send.finish();
        }
        Ok(())
    }
}

/// Authenticated `iroh` P2P node serving and sending `sharbh/collab-live/1` frames.
pub struct CollabIrohNode {
    endpoint: Endpoint,
    mem_lookup: MemoryLookup,
    router: Router,
    engine: Arc<Mutex<CollabLiveEngine>>,
}

impl CollabIrohNode {
    /// Binds an isolated `iroh` endpoint for `COLLAB_LIVE_ALPN`.
    ///
    /// Fails closed on `EgressTier::AirgapLocal` and refuses Zed/Delta cloud or SSRF relays.
    pub async fn bind(
        egress: EgressTier,
        relay_url: Option<&str>,
        secret_key: SecretKey,
        engine: Arc<Mutex<CollabLiveEngine>>,
    ) -> Result<Self, CollabError> {
        if egress == EgressTier::AirgapLocal {
            return Err(CollabError::RelayDeniedByEgress { tier: egress });
        }
        let custom_relay = match relay_url {
            Some(url) => {
                reject_zed_cloud_endpoint(url)?;
                let parsed = RelayUrl::from_str(url)
                    .map_err(|e| CollabError::Transport(format!("invalid relay_url: {e}")))?;
                Some(RelayMap::from_iter([parsed]))
            }
            None => None,
        };
        let relay_mode = relay_mode_for_egress(egress, custom_relay)?;
        let mem_lookup = MemoryLookup::new();
        let endpoint = Endpoint::builder(presets::Minimal)
            .secret_key(secret_key)
            .address_lookup(mem_lookup.clone())
            .relay_mode(relay_mode)
            .bind()
            .await
            .map_err(|e| CollabError::Transport(format!("bind collab iroh endpoint: {e}")))?;
        let handler = CollabLiveProtocolHandler {
            engine: engine.clone(),
        };
        let router = Router::builder(endpoint.clone())
            .accept(COLLAB_LIVE_ALPN, handler)
            .spawn();
        Ok(Self {
            endpoint,
            mem_lookup,
            router,
            engine,
        })
    }

    /// Returns this node's reachable `EndpointAddr` for direct peer exchange.
    pub fn addr(&self) -> EndpointAddr {
        self.endpoint.addr()
    }

    /// Returns the shared [`CollabLiveEngine`].
    pub fn engine(&self) -> &Arc<Mutex<CollabLiveEngine>> {
        &self.engine
    }

    /// Registers a peer address in local memory lookup.
    pub fn add_peer_addr(&self, remote: EndpointAddr) {
        self.mem_lookup.add_endpoint_info(remote);
    }

    /// Sends one authenticated [`CollabWireFrame`] over `sharbh/collab-live/1` and waits for a 1-byte ack.
    pub async fn send_frame(
        &self,
        peer_addr: EndpointAddr,
        frame: &CollabWireFrame,
    ) -> Result<bool, CollabError> {
        let remote_id = peer_addr.id;
        self.mem_lookup.add_endpoint_info(peer_addr);
        let conn = tokio::time::timeout(
            COLLAB_P2P_CONNECT_TIMEOUT,
            self.endpoint.connect(remote_id, COLLAB_LIVE_ALPN),
        )
        .await
        .map_err(|_| CollabError::Transport("connect collab peer timed out".to_owned()))?
        .map_err(|e| CollabError::Transport(format!("connect collab peer: {e}")))?;
        let (mut send, mut recv) = tokio::time::timeout(COLLAB_P2P_IO_TIMEOUT, conn.open_bi())
            .await
            .map_err(|_| CollabError::Transport("open collab stream timed out".to_owned()))?
            .map_err(|e| CollabError::Transport(format!("open collab stream: {e}")))?;
        let res = async {
            write_collab_wire_frame(&mut send, frame).await?;
            let _ = send.finish();
            let mut ack = [0u8; 1];
            tokio::time::timeout(COLLAB_P2P_IO_TIMEOUT, recv.read_exact(&mut ack))
                .await
                .map_err(|_| CollabError::Transport("collab ack read timed out".to_owned()))?
                .map_err(|e| CollabError::Transport(format!("read collab ack: {e}")))?;
            Ok::<bool, CollabError>(ack[0] == 1)
        }
        .await;
        conn.close(0u32.into(), b"done");
        res
    }

    /// Shuts down the router and endpoint cleanly.
    pub async fn shutdown(self) -> Result<(), CollabError> {
        let _ = self.router.shutdown().await;
        self.endpoint.close().await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_id_validation_and_strict_crypto_guards() {
        let sk = SigningKey::from_bytes(&[7u8; 32]);
        let frame = CrdtDeltaFrame {
            version: 1,
            declared_uncompressed_bytes: 0,
            ops: Vec::new(),
        };
        for bad in [
            "",
            &"a".repeat(MAX_COLLAB_DOC_ID_BYTES + 1),
            "bad\ndoc",
            "bad\u{202E}doc",
            "bad\u{E0041}doc",
        ] {
            assert!(sign_delta_frame(bad, &frame, &sk).is_err());
        }

        let mut engine = CollabLiveEngine::new([9u8; 32], EgressTier::LanVpnMesh);
        engine.register_peer(PeerIdentity {
            node_id: [0u8; 32],
            device_label: "zero".to_owned(),
            surface: crate::CollabSurfaceKind::DesktopGui,
            revoked: false,
        });
        let zero_env = SignedDeltaEnvelope {
            doc_id: "doc-1".to_owned(),
            author_pubkey: [0u8; 32],
            frame_bytes: b"{}".to_vec(),
            signature: vec![0u8; 64],
        };
        assert!(matches!(
            engine.verify_and_merge_delta(&zero_env),
            Err(CollabError::SignatureInvalid { .. })
        ));
    }

    #[test]
    fn ice_candidate_filter_blocks_internal_and_reserved_ranges() {
        let cands = vec![
            "candidate:1 1 udp 1 203.0.113.10 5000 typ srflx".to_owned(),
            "candidate:2 1 udp 1 localhost 5000 typ srflx".to_owned(),
            "candidate:3 1 udp 1 host.internal 5000 typ srflx".to_owned(),
            "candidate:4 1 udp 1 box.home.arpa 5000 typ srflx".to_owned(),
            "candidate:5 1 udp 1 0.1.2.3 5000 typ srflx".to_owned(),
            "candidate:6 1 udp 1 224.0.0.1 5000 typ srflx".to_owned(),
            "candidate:7 1 udp 1 240.0.0.1 5000 typ srflx".to_owned(),
            "candidate:8 1 udp 1 ff02::1 5000 typ srflx".to_owned(),
        ];
        let kept = filter_ice_candidates(EgressTier::InternetRelay, &cands);
        assert_eq!(kept, vec![cands[0].clone()]);
    }
}
