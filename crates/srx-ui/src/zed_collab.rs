//! Clean-room `K-INV-15`-compliant headless collaboration workbench model for Wave 4 Zed parity:
//! peer presence, remote cursors, cycle-free follow mode, channel tree, and audio-first calls
//! (`FF-105`, `FF-163`). Zero external Zed Cloud endpoints.

use serde::{Deserialize, Serialize};
use srx_kit::SurfaceError;
use srx_policy::{is_invisible_format, validate_relay_authority};
use std::collections::{BTreeMap, BTreeSet};

/// Maximum peer follow relationships retained in [`CollabWorkbenchModel`].
pub const MAX_UI_FOLLOW_PEERS: usize = 256;
/// Maximum remote peer presence entries retained in [`CollabWorkbenchModel`].
pub const MAX_UI_COLLAB_PEERS: usize = 256;
/// Maximum collaboration channels retained in [`CollabWorkbenchModel`].
pub const MAX_UI_COLLAB_CHANNELS: usize = 128;
const MAX_COLLAB_FIELD_BYTES: usize = 128;
const MAX_COLLAB_DOC_PATH_BYTES: usize = 1_024;

fn is_valid_collab_token(raw: &str, max_bytes: usize) -> bool {
    !raw.trim().is_empty()
        && raw.len() <= max_bytes
        && !raw
            .chars()
            .any(|c| c.is_control() || is_invisible_format(c))
}

fn is_valid_collab_doc_path(path: &str) -> bool {
    use std::path::{Component, Path};
    if path.len() > MAX_COLLAB_DOC_PATH_BYTES
        || path.contains('\\')
        || path
            .chars()
            .any(|c| c.is_control() || is_invisible_format(c))
    {
        return false;
    }
    if path.is_empty() {
        return true;
    }
    if path.starts_with('/') {
        return false;
    }
    let p = Path::new(path);
    !p.is_absolute()
        && !p.components().any(|c| {
            matches!(
                c,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
}

/// Decodes an exact 64-character ASCII hex peer node ID, rejecting all-zero IDs.
#[cfg(any(feature = "gpui-native", feature = "gpui-headless"))]
pub(crate) fn parse_peer_node_id(hex: &str) -> Option<[u8; 32]> {
    let bytes = hex.as_bytes();
    if bytes.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, chunk) in bytes.as_chunks::<2>().0.iter().enumerate() {
        let hi = (chunk[0] as char).to_digit(16)?;
        let lo = (chunk[1] as char).to_digit(16)?;
        out[i] = ((hi << 4) | lo) as u8;
    }
    if out == [0u8; 32] {
        return None;
    }
    Some(out)
}

/// One remote peer's presence and cursor position inside [`CollabWorkbenchModel`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiPeerPresence {
    pub peer_id: String,
    pub display_name: String,
    pub doc_path: String,
    pub line: usize,
    pub col: usize,
    pub muted: bool,
    pub deafened: bool,
}

/// One collaboration channel shown in the Collab panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiCollabChannel {
    pub id: String,
    pub name: String,
    pub notes_doc_id: String,
    pub members: BTreeSet<String>,
}

/// Headless collaboration workbench state (strictly read-only on TV kiosks).
#[derive(Debug, Default)]
pub struct CollabWorkbenchModel {
    pub local_peer_id: String,
    pub active_room_id: Option<String>,
    pub active_channel_id: Option<String>,
    pub relay_url: Option<String>,
    pub following_peer: Option<String>,
    peer_follows: BTreeMap<String, String>,
    peers: BTreeMap<String, UiPeerPresence>,
    channels: BTreeMap<String, UiCollabChannel>,
    pub in_call: bool,
    pub local_muted: bool,
    pub local_deafened: bool,
    pub screen_share_active: bool,
    pub p2p_invite_json: Option<String>,
    pub pending_peer_addr_json: Option<String>,
}

impl CollabWorkbenchModel {
    pub fn new(local_peer_id: impl Into<String>) -> Self {
        Self {
            local_peer_id: local_peer_id.into(),
            ..Self::default()
        }
    }

    pub fn peers(&self) -> &BTreeMap<String, UiPeerPresence> {
        &self.peers
    }

    pub fn channels(&self) -> &BTreeMap<String, UiCollabChannel> {
        &self.channels
    }

    /// Configures a self-hosted P2P relay URL, rejecting external Zed Cloud endpoints.
    pub fn set_relay_url(
        &mut self,
        url: impl Into<String>,
        kiosk_tv: bool,
    ) -> Result<(), SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let url = url.into();
        if url
            .chars()
            .any(|c| c.is_control() || is_invisible_format(c))
        {
            return Err(SurfaceError::Platform(
                "relay URL contains control or invisible characters".to_owned(),
            ));
        }
        let validated = validate_relay_authority(url.trim())
            .map_err(|e| SurfaceError::Platform(e.to_string()))?;
        let canonical = validated.canonical_url;
        let lower = canonical.to_ascii_lowercase();
        let after_scheme = lower
            .strip_prefix("https://")
            .or_else(|| lower.strip_prefix("wss://"))
            .ok_or_else(|| SurfaceError::Platform("unsupported relay scheme".to_owned()))?;
        let host = after_scheme
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("")
            .split(':')
            .next()
            .unwrap_or("")
            .trim_end_matches('.');
        if host == "zed.dev" || host.ends_with(".zed.dev") {
            return Err(SurfaceError::Platform(
                "external Zed Cloud relay blocked".to_owned(),
            ));
        }
        self.relay_url = Some(canonical);
        Ok(())
    }

    /// Updates incoming remote peer presence (allowed on TV kiosks for read-only viewing).
    pub fn upsert_peer_presence(&mut self, presence: UiPeerPresence) -> Result<(), SurfaceError> {
        if !is_valid_collab_token(&presence.peer_id, MAX_COLLAB_FIELD_BYTES)
            || !is_valid_collab_token(&presence.display_name, MAX_COLLAB_FIELD_BYTES)
            || !is_valid_collab_doc_path(&presence.doc_path)
        {
            return Err(SurfaceError::Platform("invalid peer presence".to_owned()));
        }
        if !self.peers.contains_key(&presence.peer_id) && self.peers.len() >= MAX_UI_COLLAB_PEERS {
            return Err(SurfaceError::PlanCapExceeded {
                detail: format!("collab peer cap reached ({MAX_UI_COLLAB_PEERS})"),
            });
        }
        self.peers.insert(presence.peer_id.clone(), presence);
        Ok(())
    }

    /// Updates the peer follow graph, ignoring cycles and enforcing [`MAX_UI_FOLLOW_PEERS`].
    pub fn set_peer_follow(&mut self, follower: impl Into<String>, target: Option<String>) {
        let f = follower.into();
        if !is_valid_collab_token(&f, MAX_COLLAB_FIELD_BYTES) {
            return;
        }
        let Some(t) = target else {
            self.peer_follows.remove(&f);
            return;
        };
        if !is_valid_collab_token(&t, MAX_COLLAB_FIELD_BYTES) {
            return;
        }
        if t == f {
            self.peer_follows.remove(&f);
            return;
        }
        if !self.peer_follows.contains_key(&f) && self.peer_follows.len() >= MAX_UI_FOLLOW_PEERS {
            return;
        }
        let mut cursor = Some(t.as_str());
        let mut visited = BTreeSet::new();
        while let Some(id) = cursor {
            if id == f || !visited.insert(id) {
                return;
            }
            cursor = self.peer_follows.get(id).map(String::as_str);
        }
        self.peer_follows.insert(f, t);
    }

    /// Starts following a remote peer unless doing so creates a follow cycle.
    pub fn follow_peer(&mut self, target_id: &str) -> Result<(), SurfaceError> {
        if !is_valid_collab_token(target_id, MAX_COLLAB_FIELD_BYTES) {
            return Err(SurfaceError::Platform("invalid target peer id".to_owned()));
        }
        if target_id == self.local_peer_id {
            return Err(SurfaceError::Platform("cannot follow self".to_owned()));
        }
        let mut cursor = Some(target_id);
        let mut visited = BTreeSet::new();
        while let Some(id) = cursor {
            if id == self.local_peer_id {
                return Err(SurfaceError::Platform("follow cycle rejected".to_owned()));
            }
            if !visited.insert(id) {
                return Err(SurfaceError::Platform(
                    "remote follow cycle rejected".to_owned(),
                ));
            }
            cursor = self.peer_follows.get(id).map(String::as_str);
        }
        self.following_peer = Some(target_id.to_owned());
        Ok(())
    }

    pub fn unfollow(&mut self) {
        self.following_peer = None;
    }

    /// Auto-unfollows on local edit and returns `true` if follow mode disengaged.
    pub fn on_local_edit(&mut self) -> bool {
        self.following_peer.take().is_some()
    }

    pub fn synced_cursor(&self) -> Option<(&str, usize, usize)> {
        let id = self.following_peer.as_deref()?;
        let p = self.peers.get(id)?;
        Some((p.doc_path.as_str(), p.line, p.col))
    }

    pub fn remote_cursors_for_doc(&self, doc_path: &str) -> Vec<&UiPeerPresence> {
        self.peers
            .values()
            .filter(|p| p.doc_path == doc_path)
            .collect()
    }

    pub fn create_channel(
        &mut self,
        id: impl Into<String>,
        name: impl Into<String>,
        kiosk_tv: bool,
    ) -> Result<(), SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let id = id.into();
        let name = name.into();
        if !is_valid_collab_token(&id, MAX_COLLAB_FIELD_BYTES)
            || !is_valid_collab_token(&name, MAX_COLLAB_FIELD_BYTES)
        {
            return Err(SurfaceError::Platform("invalid channel".to_owned()));
        }
        if !self.channels.contains_key(&id) && self.channels.len() >= MAX_UI_COLLAB_CHANNELS {
            return Err(SurfaceError::PlanCapExceeded {
                detail: format!("collab channel cap reached ({MAX_UI_COLLAB_CHANNELS})"),
            });
        }
        let notes_doc_id = format!("srx:channel:{id}:notes");
        let mut members = BTreeSet::new();
        members.insert(self.local_peer_id.clone());
        self.channels.insert(
            id.clone(),
            UiCollabChannel {
                id: id.clone(),
                name,
                notes_doc_id,
                members,
            },
        );
        self.active_channel_id = Some(id);
        Ok(())
    }

    pub fn select_channel(&mut self, id: &str) -> Result<(), SurfaceError> {
        if !self.channels.contains_key(id) {
            return Err(SurfaceError::Platform(format!("channel '{id}' not found")));
        }
        self.active_channel_id = Some(id.to_owned());
        Ok(())
    }

    pub fn join_call(&mut self, kiosk_tv: bool) -> Result<(), SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        self.in_call = true;
        self.screen_share_active = false;
        Ok(())
    }

    pub fn leave_call(&mut self, kiosk_tv: bool) -> Result<(), SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        self.in_call = false;
        self.screen_share_active = false;
        Ok(())
    }

    pub fn toggle_mute(&mut self, kiosk_tv: bool) -> Result<bool, SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        self.local_muted = !self.local_muted;
        Ok(self.local_muted)
    }

    pub fn toggle_deafen(&mut self, kiosk_tv: bool) -> Result<bool, SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        self.local_deafened = !self.local_deafened;
        if self.local_deafened {
            self.local_muted = true;
        }
        Ok(self.local_deafened)
    }

    pub fn delete_channel(&mut self, id: &str, kiosk_tv: bool) -> Result<(), SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        if self.channels.remove(id).is_none() {
            return Err(SurfaceError::Platform(format!("channel '{id}' not found")));
        }
        if self.active_channel_id.as_deref() == Some(id) {
            self.active_channel_id = self.channels.keys().next().cloned();
        }
        Ok(())
    }

    pub fn remove_peer(&mut self, peer_id: &str, kiosk_tv: bool) -> Result<(), SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        if self.peers.remove(peer_id).is_none() {
            return Err(SurfaceError::Platform(format!(
                "peer '{peer_id}' not found"
            )));
        }
        self.peer_follows.remove(peer_id);
        self.peer_follows.retain(|_, target| target != peer_id);
        if self.following_peer.as_deref() == Some(peer_id) {
            self.following_peer = None;
        }
        Ok(())
    }

    pub fn toggle_screen_share(&mut self, kiosk_tv: bool) -> Result<bool, SurfaceError> {
        if kiosk_tv {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        if !self.in_call {
            return Err(SurfaceError::Platform(
                "join a call before toggling screen share".to_owned(),
            ));
        }
        self.screen_share_active = !self.screen_share_active;
        Ok(self.screen_share_active)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_peer(id: &str, name: &str, doc_path: &str) -> UiPeerPresence {
        UiPeerPresence {
            peer_id: id.to_owned(),
            display_name: name.to_owned(),
            doc_path: doc_path.to_owned(),
            line: 1,
            col: 1,
            muted: false,
            deafened: false,
        }
    }

    #[test]
    fn hardens_relay_url_peer_presence_and_channel_bounds() {
        let mut model = CollabWorkbenchModel::new("local");
        for bad in [
            "http://relay.example.com",
            "javascript:alert(1)",
            "file:///tmp",
            "wss://collab.zed.dev",
            "https://relay.sharbh.local\n",
            "https://relay\u{200B}.sharbh.local",
            "https://relay\u{E0041}.sharbh.local",
        ] {
            assert!(
                model.set_relay_url(bad, false).is_err(),
                "expected relay URL rejection for {bad:?}"
            );
        }
        assert!(
            model
                .set_relay_url("https://relay.sharbh.local", false)
                .is_ok()
        );
        assert!(
            model
                .set_relay_url("wss://relay.sharbh.local", false)
                .is_ok()
        );

        let huge_field = "p".repeat(MAX_COLLAB_FIELD_BYTES + 1);
        assert!(
            model
                .upsert_peer_presence(sample_peer("p\u{E0041}", "Ok", "src/a.rs"))
                .is_err()
        );
        assert!(
            model
                .upsert_peer_presence(sample_peer("p1", "Bad\u{200B}", "src/a.rs"))
                .is_err()
        );
        assert!(
            model
                .upsert_peer_presence(sample_peer(&huge_field, "Ok", "src/a.rs"))
                .is_err()
        );
        assert!(
            model
                .upsert_peer_presence(sample_peer("p1", "Ok", "../secret"))
                .is_err()
        );

        for i in 0..MAX_UI_COLLAB_PEERS {
            assert!(
                model
                    .upsert_peer_presence(sample_peer(&format!("p{i}"), "Peer", "src/lib.rs"))
                    .is_ok()
            );
        }
        assert!(
            model
                .upsert_peer_presence(sample_peer("p0", "Peer Updated", "src/lib.rs"))
                .is_ok()
        );
        assert!(matches!(
            model.upsert_peer_presence(sample_peer("overflow", "Peer", "src/lib.rs")),
            Err(SurfaceError::PlanCapExceeded { .. })
        ));

        assert!(model.create_channel("c\u{E0041}", "Ok", false).is_err());
        assert!(model.create_channel("c1", "Bad\u{202E}", false).is_err());
        assert!(model.create_channel(&huge_field, "Ok", false).is_err());
        for i in 0..MAX_UI_COLLAB_CHANNELS {
            assert!(
                model
                    .create_channel(format!("c{i}"), "Channel", false)
                    .is_ok()
            );
        }
        assert!(model.create_channel("c0", "Updated", false).is_ok());
        assert!(matches!(
            model.create_channel("overflow", "Channel", false),
            Err(SurfaceError::PlanCapExceeded { .. })
        ));
    }
}
