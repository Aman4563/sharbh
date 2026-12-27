//! Desktop GPUI Pi Roam presenter state across all 6 `PartRegion` entities (`FF-241..=FF-248`).
//!
//! Pure Rust, zero `unsafe`, zero `WebKit`/`WebView2` linkage (`ADR-0001`).

use srx_kit::{ROAM_ONBOARDING_STEPS, RoamSessionInfoTab, RoamWidgetSlot, RoamWorkspaceState};
use srx_proto::{
    RoamChatMode, RoamInboxItemDto, RoamInviteDto, RoamPlaceDto, RoamPlaceKind, RoamRole,
};

/// Active top-level Roam application surface rendered inside `MainStage`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RoamMainApp {
    #[default]
    Home,
    Coding,
    Canvas,
    Widgets,
}

/// Overlay hosted inside `OverlayHost` for Roam workflows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RoamOverlay {
    #[default]
    None,
    Inbox,
    InvitesAndRoles,
    Onboarding,
}

/// Headless pure-Rust Desktop controller state for Pi Roam parity across 6 `PartRegion` entities:
/// - `TopBar`: presence badge count & pending Inbox badge count
/// - `WorkspaceRail`: Places/Things tree (`Content first` vs `All things`), Pinned & Archive
/// - `MainStage`: Home, Coding, Canvas, Widgets, Chat Mode, and `ReturnsDoc` reclaim banner
/// - `ToolDrawer`: Steps timeline and 6-tab `Session Info` inspector
/// - `OverlayHost`: `Cmd+K` Roam actions, `Cmd+,` 12 settings, Inbox, Invites/Roles, Onboarding
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoamDesktopState {
    pub workspace: RoamWorkspaceState,
    pub main_app: RoamMainApp,
    pub overlay: RoamOverlay,
    pub info_tab: RoamSessionInfoTab,
    pub widgets: Vec<RoamWidgetSlot>,
    pub reclaimed_prompts: Vec<String>,
    pub kiosk_tv: bool,
    pub last_notice: Option<String>,
}

impl Default for RoamDesktopState {
    fn default() -> Self {
        let mut ws = RoamWorkspaceState {
            active_app: "home".to_owned(),
            active_place_id: "global".to_owned(),
            ..RoamWorkspaceState::default()
        };
        ws.places.push(RoamPlaceDto {
            place_id: "global".to_owned(),
            parent_id: None,
            kind: RoamPlaceKind::Global,
            title: "Global".to_owned(),
            private_flag: false,
            inherit_things: true,
            pinned: true,
            archived: false,
            updated_ns: 0,
        });
        Self {
            workspace: ws,
            main_app: RoamMainApp::Home,
            overlay: RoamOverlay::None,
            info_tab: RoamSessionInfoTab::Overview,
            widgets: Vec::new(),
            reclaimed_prompts: Vec::new(),
            kiosk_tv: false,
            last_notice: None,
        }
    }
}

impl RoamDesktopState {
    /// Returns pending Unified Inbox request count for `TopBar`.
    #[must_use]
    pub fn pending_inbox_count(&self) -> usize {
        self.workspace
            .inbox
            .iter()
            .filter(|i| i.status == "pending")
            .count()
    }

    /// Returns active presence member count for `TopBar`.
    #[must_use]
    pub fn presence_count(&self) -> usize {
        self.workspace.presence.len()
    }

    /// Toggles `Content first` vs `All things` in `WorkspaceRail`.
    pub fn toggle_show_all_things(&mut self) {
        self.workspace.show_all_things = !self.workspace.show_all_things;
    }

    /// Switches `Chat Mode` (`Normal` vs `ChatMode`) in `MainStage`.
    pub fn set_chat_mode(&mut self, mode: RoamChatMode) {
        self.workspace.chat_mode = mode;
    }

    /// Records reclaimed prompts returned when `Stop` aborts an active run (`ReturnsDoc`).
    pub fn record_stop_returns(&mut self, prompts: Vec<String>) {
        self.reclaimed_prompts = prompts;
        if !self.reclaimed_prompts.is_empty() {
            self.last_notice = Some(format!(
                "Reclaimed {} queued prompt(s) into composer.",
                self.reclaimed_prompts.len()
            ));
        }
    }

    /// Creates a scoped invite unless running in read-only `kiosk_tv` mode or requesting `Admin`.
    pub fn create_invite(&mut self, invite: RoamInviteDto) -> Result<(), String> {
        if self.kiosk_tv {
            return Err("TV kiosk mode is strictly read-only.".to_owned());
        }
        if invite.role == RoamRole::Admin {
            return Err("Invite links cannot grant Admin directly.".to_owned());
        }
        self.workspace.invites.push(invite);
        Ok(())
    }

    /// Resolves an Inbox item unless running in read-only `kiosk_tv` mode.
    pub fn resolve_inbox_item(&mut self, request_id: &str, status: &str) -> Result<(), String> {
        if self.kiosk_tv {
            return Err("TV kiosk mode is strictly read-only.".to_owned());
        }
        if let Some(item) = self
            .workspace
            .inbox
            .iter_mut()
            .find(|i: &&mut RoamInboxItemDto| i.request_id == request_id)
        {
            item.status = status.to_owned();
            Ok(())
        } else {
            Err(format!("Unknown inbox request: {request_id}"))
        }
    }

    /// Returns the label for the active onboarding step (0..12).
    #[must_use]
    pub fn onboarding_step_label(&self) -> &'static str {
        let idx = usize::from(self.workspace.onboarding.current_step.min(11));
        ROAM_ONBOARDING_STEPS[idx]
    }
}

#[cfg(test)]
mod roam_ui_tests {
    use super::*;
    use srx_proto::RoamRequestKind;

    #[test]
    fn desktop_state_covers_six_regions_and_enforces_tv_kiosk_refusal() {
        let mut st = RoamDesktopState::default();
        assert_eq!(st.workspace.places.len(), 1);
        assert_eq!(st.onboarding_step_label(), ROAM_ONBOARDING_STEPS[0]);
        st.toggle_show_all_things();
        assert!(st.workspace.show_all_things);
        st.record_stop_returns(vec!["retry build".to_owned()]);
        assert_eq!(st.reclaimed_prompts.len(), 1);

        st.workspace.inbox.push(RoamInboxItemDto {
            request_id: "req-1".to_owned(),
            place_id: "global".to_owned(),
            session_id: "s-1".to_owned(),
            kind: RoamRequestKind::Question,
            title: "Approve?".to_owned(),
            detail_json: "{}".to_owned(),
            status: "pending".to_owned(),
            created_ns: 1,
            resolved_ns: None,
        });
        assert_eq!(st.pending_inbox_count(), 1);

        st.kiosk_tv = true;
        assert!(st.resolve_inbox_item("req-1", "submitted").is_err());
        assert!(
            st.create_invite(RoamInviteDto {
                invite_id: "inv-1".to_owned(),
                slug: "abc".to_owned(),
                scope_place_id: "global".to_owned(),
                scope_thing_id: None,
                role: RoamRole::Viewer,
                max_uses: 1,
                used_count: 0,
                expires_ns: 10,
                revoked_ns: None,
            })
            .is_err()
        );
        st.kiosk_tv = false;
        assert!(
            st.create_invite(RoamInviteDto {
                invite_id: "inv-admin".to_owned(),
                slug: "bad".to_owned(),
                scope_place_id: "global".to_owned(),
                scope_thing_id: None,
                role: RoamRole::Admin,
                max_uses: 1,
                used_count: 0,
                expires_ns: 10,
                revoked_ns: None,
            })
            .is_err()
        );
        assert!(st.resolve_inbox_item("req-1", "submitted").is_ok());
        assert_eq!(st.pending_inbox_count(), 0);
    }
}
