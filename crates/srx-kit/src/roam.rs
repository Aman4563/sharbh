//! Headless Pi Roam workspace view models and `srx-mobile` frame DTOs.
//!
//! Kept unconditional (outside `#[cfg(feature = "editor")]`) so `srx-mobile`
//! compiles without `srx-editor`. Zero `unsafe`, `wasm32`-clean.

use serde::{Deserialize, Serialize};
use srx_proto::{
    ROAM_ONBOARDING_STEP_COUNT, RoamCanvasOpDto, RoamChatMode, RoamInboxItemDto, RoamInviteDto,
    RoamOnboardingDto, RoamPlaceDto, RoamPresenceDto, RoamRequestKind, RoamStepsInfoResp,
    RoamThingDto,
};

/// Ordered titles of the 12 interactive **Craft Your Sharbh** onboarding steps.
pub const ROAM_ONBOARDING_STEPS: [&str; ROAM_ONBOARDING_STEP_COUNT as usize] = [
    "Connect a model provider",
    "Review Global configuration things",
    "Create your first Place",
    "Start a coding session",
    "Inspect agent Steps timeline",
    "Review a Git diff hunk",
    "Sketch on collaborative Canvas",
    "Search with Command Palette",
    "Configure multiplayer Chat Mode",
    "Create a scoped Invite link",
    "Pair a mobile device",
    "Run offline sandbox verify drill",
];

/// Six-tab `Session Info` inspector tab selector.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RoamSessionInfoTab {
    #[default]
    Overview,
    Trace,
    Prompt,
    Context,
    Data,
    Tasks,
}

impl RoamSessionInfoTab {
    pub const ALL: [Self; 6] = [
        Self::Overview,
        Self::Trace,
        Self::Prompt,
        Self::Context,
        Self::Data,
        Self::Tasks,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Trace => "Trace",
            Self::Prompt => "Prompt",
            Self::Context => "Context",
            Self::Data => "Data",
            Self::Tasks => "Tasks",
        }
    }
}

/// Declarative zero-JS widget slot card (`0 B JS`, explicit download confirm).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamWidgetSlot {
    pub widget_id: String,
    pub title: String,
    pub summary: String,
    #[serde(default)]
    pub state_json: String,
    #[serde(default = "default_true")]
    pub download_confirm_required: bool,
    #[serde(default)]
    pub last_error: Option<String>,
}

/// Reclaimed unconsumed prompts produced when `Stop` aborts an active run (`ReturnsDoc`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoamReturnsDoc {
    pub session_id: String,
    #[serde(default)]
    pub reclaimed_prompts: Vec<String>,
}

/// Aggregate client-side Roam workspace state shared across Desktop, TUI, Web, and Mobile.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoamWorkspaceState {
    pub active_app: String,
    pub active_place_id: String,
    pub show_all_things: bool,
    pub chat_mode: RoamChatMode,
    pub follow_peer_id: Option<String>,
    pub places: Vec<RoamPlaceDto>,
    pub things: Vec<RoamThingDto>,
    pub invites: Vec<RoamInviteDto>,
    pub presence: Vec<RoamPresenceDto>,
    pub inbox: Vec<RoamInboxItemDto>,
    pub canvas_ops: Vec<RoamCanvasOpDto>,
    pub widgets: Vec<RoamWidgetSlot>,
    pub returns_doc: RoamReturnsDoc,
    pub steps_info: Option<RoamStepsInfoResp>,
    pub onboarding: RoamOnboardingDto,
    pub active_info_tab: RoamSessionInfoTab,
}

impl RoamWorkspaceState {
    /// Returns the number of pending items waiting in the unified Request Inbox.
    pub fn pending_inbox_count(&self) -> usize {
        self.inbox.iter().filter(|i| i.status == "pending").count()
    }

    /// Returns the percentage of onboarding steps completed (`0..=100`).
    pub fn onboarding_percent(&self) -> u8 {
        let done = (self.onboarding.completed_mask & 0x0FFF).count_ones() as u8;
        ((u16::from(done) * 100) / u16::from(ROAM_ONBOARDING_STEP_COUNT)) as u8
    }

    /// Marks one onboarding step complete and advances `current_step`.
    pub fn complete_onboarding_step(&mut self, step: u8) {
        if step < ROAM_ONBOARDING_STEP_COUNT {
            self.onboarding.completed_mask |= 1u32 << step;
            self.onboarding.current_step = (step + 1).min(ROAM_ONBOARDING_STEP_COUNT - 1);
        }
    }
}

/// Tail-appended `srx-mobile` request frame carried over the frozen 8-symbol C-ABI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum RoamFrameRequest {
    SyncSummary {
        places_count: u16,
        presence_count: u16,
        pending_inbox_count: u16,
    },
    SetChatMode {
        mode: RoamChatMode,
    },
    SelectInfoTab {
        tab: RoamSessionInfoTab,
    },
    CompleteOnboardingStep {
        step: u8,
    },
    PushInboxBadge {
        request_id: [u8; 16],
        kind: RoamRequestKind,
        title: String,
    },
    PushReturnsDoc {
        session_id: String,
        reclaimed_prompts: Vec<String>,
    },
}

/// Tail-appended `srx-mobile` response/event payload carried over the frozen 8-symbol C-ABI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum RoamFrameResponse {
    Summary {
        places_count: u16,
        presence_count: u16,
        pending_inbox_count: u16,
        chat_mode: RoamChatMode,
        info_tab: RoamSessionInfoTab,
        onboarding_mask: u32,
        reclaimed_count: u16,
    },
    Rejected {
        reason: String,
    },
}

const fn default_true() -> bool {
    true
}

#[cfg(test)]
mod roam_kit_tests {
    use super::*;

    #[test]
    fn onboarding_and_info_tabs_match_spec() {
        assert_eq!(ROAM_ONBOARDING_STEPS.len(), 12);
        assert_eq!(RoamSessionInfoTab::ALL.len(), 6);
        let mut st = RoamWorkspaceState::default();
        assert_eq!(st.onboarding_percent(), 0);
        st.complete_onboarding_step(0);
        st.complete_onboarding_step(1);
        st.complete_onboarding_step(2);
        assert_eq!(st.onboarding_percent(), 25);
        assert_eq!(st.onboarding.current_step, 3);
    }
}
