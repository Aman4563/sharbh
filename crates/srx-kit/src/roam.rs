//! Headless Pi Roam workspace view models and `srx-mobile` frame DTOs.
//!
//! Kept unconditional (outside `#[cfg(feature = "editor")]`) so `srx-mobile`
//! compiles without `srx-editor`. Zero `unsafe`, `wasm32`-clean.

use serde::{Deserialize, Serialize};
use srx_proto::{
    ROAM_ONBOARDING_STEP_COUNT, RoamAppSpecDto, RoamCanvasOpDto, RoamChatMode, RoamInboxItemDto,
    RoamInheritMode, RoamInviteDto, RoamOnboardingDto, RoamPlaceDto, RoamPresenceDto,
    RoamRequestKind, RoamStepsInfoResp, RoamThingDto, RoamUiExtensionSlotKind,
};
use std::collections::{BTreeMap, BTreeSet};

pub use srx_proto::{
    BUILTIN_ROAM_PLUGINS as ROAM_BUILTIN_PLUGINS, BuiltinRoamPluginSpec as RoamBuiltinPluginSpec,
};

/// Resolves which Roam app draws (`apps.md`): `?view=` > `?app=` > deepest `opens_with` > home.
pub fn pick_app<'a>(
    apps: &'a [RoamAppSpecDto],
    explicit_view: Option<&str>,
    explicit_app: Option<&str>,
    path_opens_with: &[Option<&str>],
    default_home_app: Option<&str>,
) -> Option<&'a RoamAppSpecDto> {
    if explicit_view.is_some_and(|v| !v.trim().is_empty()) {
        return None;
    }
    let valid = |a: &&RoamAppSpecDto| !(a.custom_chrome && a.extend_into_title_bar);
    if let Some(id) = explicit_app.map(str::trim).filter(|s| !s.is_empty()) {
        return apps.iter().filter(valid).find(|a| a.app_id == id);
    }
    for app_id in path_opens_with
        .iter()
        .rev()
        .flatten()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        if let Some(found) = apps.iter().filter(valid).find(|a| a.app_id == app_id) {
            return Some(found);
        }
    }
    pick_home_app(apps, default_home_app)
}

/// Picks the default home app, falling back to the first listed valid app.
pub fn pick_home_app<'a>(
    apps: &'a [RoamAppSpecDto],
    default_home_app: Option<&str>,
) -> Option<&'a RoamAppSpecDto> {
    let valid = |a: &&RoamAppSpecDto| !(a.custom_chrome && a.extend_into_title_bar);
    if let Some(id) = default_home_app.map(str::trim).filter(|s| !s.is_empty())
        && let Some(found) = apps.iter().filter(valid).find(|a| a.app_id == id)
    {
        return Some(found);
    }
    apps.iter().filter(valid).find(|a| a.listed)
}

/// One effective Thing resolved for a target Place along its inheritance chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoamResolvedThing {
    pub thing: RoamThingDto,
    pub inherited_from: Option<String>,
}

/// Resolves effective Things for `target_place_id` walking ancestors top-down.
///
/// Stops when `inherit_things == false`, on a missing parent, on a visited cycle, or at depth 64.
/// Keyed by `(kind as u8, title)` so `OverrideHere` replaces and `DisableHere` suppresses inherited rows.
pub fn resolve_inherited_things(
    places: &[RoamPlaceDto],
    things: &[RoamThingDto],
    target_place_id: &str,
) -> Vec<RoamResolvedThing> {
    let by_id: BTreeMap<&str, &RoamPlaceDto> =
        places.iter().map(|p| (p.place_id.as_str(), p)).collect();
    let mut chain: Vec<&str> = Vec::new();
    let mut visited: BTreeSet<&str> = BTreeSet::new();
    let mut cur = Some(target_place_id);
    while let Some(pid) = cur {
        if chain.len() >= 64 || !visited.insert(pid) {
            break;
        }
        chain.push(pid);
        let Some(place) = by_id.get(pid) else {
            break;
        };
        if !place.inherit_things {
            break;
        }
        cur = place.parent_id.as_deref();
    }
    chain.reverse();

    let mut effective: BTreeMap<(u8, String), RoamResolvedThing> = BTreeMap::new();
    for pid in chain {
        for t in things.iter().filter(|t| t.place_id == pid) {
            let key = (t.kind as u8, t.title.clone());
            match t.inherit_mode {
                RoamInheritMode::DisableHere => {
                    effective.remove(&key);
                }
                RoamInheritMode::Inherit | RoamInheritMode::OverrideHere => {
                    let inherited_from = if pid == target_place_id {
                        None
                    } else {
                        Some(pid.to_owned())
                    };
                    effective.insert(
                        key,
                        RoamResolvedThing {
                            thing: t.clone(),
                            inherited_from,
                        },
                    );
                }
            }
        }
    }
    effective.into_values().collect()
}

/// Bounded declarative zero-JS registry for the 12 Roam UI extension points.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RoamUiExtensionRegistry {
    slots: BTreeMap<RoamUiExtensionSlotKind, Vec<String>>,
}

impl RoamUiExtensionRegistry {
    /// Registers one declarative contribution id into `slot` (capped at 64 per slot).
    pub fn register(&mut self, slot: RoamUiExtensionSlotKind, id: impl Into<String>) -> bool {
        let entry = self.slots.entry(slot).or_default();
        if entry.len() >= 64 {
            return false;
        }
        let val = id.into();
        if entry.contains(&val) {
            return false;
        }
        entry.push(val);
        true
    }

    /// Returns registered declarative ids for `slot`.
    pub fn entries(&self, slot: RoamUiExtensionSlotKind) -> &[String] {
        self.slots.get(&slot).map(Vec::as_slice).unwrap_or(&[])
    }
}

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

    #[test]
    fn builtins_count_apps_precedence_and_ui_extensions() {
        assert_eq!(ROAM_BUILTIN_PLUGINS.len(), 44);
        assert_eq!(
            ROAM_BUILTIN_PLUGINS.iter().filter(|p| p.required).count(),
            6
        );
        let apps = vec![
            RoamAppSpecDto {
                app_id: "srx.coding.app".to_owned(),
                title: "Coding".to_owned(),
                listed: true,
                custom_chrome: false,
                extend_into_title_bar: true,
            },
            RoamAppSpecDto {
                app_id: "acme.hidden".to_owned(),
                title: "Hidden".to_owned(),
                listed: false,
                custom_chrome: false,
                extend_into_title_bar: false,
            },
            RoamAppSpecDto {
                app_id: "acme.invalid".to_owned(),
                title: "Invalid".to_owned(),
                listed: true,
                custom_chrome: true,
                extend_into_title_bar: true,
            },
        ];
        assert!(pick_app(&apps, Some("settings"), Some("srx.coding.app"), &[], None).is_none());
        assert_eq!(
            pick_app(&apps, Some("   "), Some(" srx.coding.app "), &[], None)
                .map(|a| a.app_id.as_str()),
            Some("srx.coding.app")
        );
        assert_eq!(
            pick_home_app(&apps, Some(" acme.hidden ")).map(|a| a.app_id.as_str()),
            Some("acme.hidden")
        );
        assert_eq!(
            pick_app(&apps, None, Some("acme.hidden"), &[], None)
                .unwrap_or_else(|| panic!("expected acme.hidden"))
                .app_id,
            "acme.hidden"
        );
        assert_eq!(
            pick_app(
                &apps,
                None,
                None,
                &[Some("acme.invalid")],
                Some("srx.coding.app")
            )
            .unwrap_or_else(|| panic!("expected srx.coding.app"))
            .app_id,
            "srx.coding.app"
        );
        let mut reg = RoamUiExtensionRegistry::default();
        assert!(reg.register(RoamUiExtensionSlotKind::ToolCard, "acme.polls.card"));
        assert!(!reg.register(RoamUiExtensionSlotKind::ToolCard, "acme.polls.card"));
        assert_eq!(
            reg.entries(RoamUiExtensionSlotKind::ToolCard),
            &["acme.polls.card".to_owned()]
        );
    }

    #[test]
    fn resolve_inherited_things_handles_override_disable_barrier_and_cycles() {
        use srx_proto::{RoamPlaceKind, RoamThingKind};
        let place = |id: &str, parent: Option<&str>, inherit: bool| RoamPlaceDto {
            place_id: id.to_owned(),
            parent_id: parent.map(str::to_owned),
            kind: RoamPlaceKind::Project,
            title: id.to_owned(),
            private_flag: false,
            inherit_things: inherit,
            pinned: false,
            archived: false,
            updated_ns: 0,
        };
        let thing = |id: &str, pid: &str, title: &str, mode: RoamInheritMode| RoamThingDto {
            thing_id: id.to_owned(),
            place_id: pid.to_owned(),
            kind: RoamThingKind::Instructions,
            inherit_mode: mode,
            title: title.to_owned(),
            payload_json: "{}".to_owned(),
            updated_ns: 0,
        };
        let places = vec![
            place("global", None, true),
            place("proj", Some("global"), true),
            place("sess", Some("proj"), true),
            place("isolated", Some("proj"), false),
            place("cyc-a", Some("cyc-b"), true),
            place("cyc-b", Some("cyc-a"), true),
        ];
        let things = vec![
            thing("t1", "global", "Rules", RoamInheritMode::Inherit),
            thing("t2", "global", "Legacy", RoamInheritMode::Inherit),
            thing("t3", "proj", "Rules", RoamInheritMode::OverrideHere),
            thing("t4", "sess", "Legacy", RoamInheritMode::DisableHere),
            thing("t5", "isolated", "Local", RoamInheritMode::OverrideHere),
            thing("t6", "cyc-a", "Loop", RoamInheritMode::Inherit),
        ];
        let resolved = resolve_inherited_things(&places, &things, "sess");
        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].thing.thing_id, "t3");
        assert_eq!(resolved[0].inherited_from.as_deref(), Some("proj"));

        let iso = resolve_inherited_things(&places, &things, "isolated");
        assert_eq!(iso.len(), 1);
        assert_eq!(iso[0].thing.thing_id, "t5");
        assert_eq!(iso[0].inherited_from, None);

        let cyc = resolve_inherited_things(&places, &things, "cyc-a");
        assert_eq!(cyc.len(), 1);
        assert_eq!(cyc[0].thing.thing_id, "t6");
    }
}
