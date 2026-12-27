//! Unconditional, `wasm32`-clean session-strip geometry solver and `RovingTabIndex`.
//!
//! Strictly clock-free (`check_kit_clock_hygiene`) and free of `srx-editor` dependencies so
//! `srx-mobile`, `srx-web`, `srx-tui`, and `srx-ui` share identical tab and gesture rules.

use serde::{Deserialize, Serialize};

/// Minimum horizontal session tab width before overflowing or collapsing to a single pill.
pub const MIN_TAB_WIDTH_PX: f32 = 120.0;
/// Guaranteed draggable spacer corridor inside the unified desktop titlebar.
pub const MIN_DRAG_CORRIDOR_PX: f32 = 80.0;
/// Base unified titlebar height at `1.0x` Dynamic Type scale.
pub const BASE_TOP_BAR_HEIGHT_PX: f32 = 40.0;
/// Centered reading-column width for prose inside `MainStage`.
pub const READING_COLUMN_PX: f32 = 760.0;
/// Left macOS traffic-light clearance in windowed mode.
pub const MACOS_TRAFFIC_LIGHT_WINDOWED_PX: f32 = 76.0;
/// Left macOS clearance in fullscreen mode.
pub const MACOS_TRAFFIC_LIGHT_FULLSCREEN_PX: f32 = 12.0;
/// Fixed maximum width reserved for the conditional Approval Beacon slot.
pub const APPROVAL_BEACON_SLOT_PX: f32 = 128.0;
/// Edge hover hot-zone thickness in logical pixels.
pub const EDGE_HOT_ZONE_PX: f32 = 8.0;
/// One-shot delay before revealing an auto-hidden session strip on edge hover.
pub const HOVER_OPEN_DELAY_MS: u64 = 150;
/// One-shot delay before dismissing an auto-hidden session strip after pointer exit.
pub const HOVER_CLOSE_DELAY_MS: u64 = 300;
/// Minimum horizontal swipe distance (logical px) before triggering reveal or dismiss.
pub const MIN_SWIPE_DISTANCE_PX: f32 = 24.0;

/// Focus-index controller for `tabindex`. Supports empty, single-item, shrink, and `0 -> N` transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RovingTabIndex {
    len: usize,
    current: Option<usize>,
}

impl RovingTabIndex {
    /// Creates a [`RovingTabIndex`] over `len` items.
    pub const fn new(len: usize) -> Self {
        Self {
            len,
            current: if len == 0 { None } else { Some(0) },
        }
    }

    /// Returns the item count.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when the index tracks zero items.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the active item index, or `None` when empty.
    pub const fn current(&self) -> Option<usize> {
        self.current
    }

    /// Updates the item count. Keeps the active index or clamps it to `new_len - 1`.
    pub fn set_len(&mut self, new_len: usize) {
        self.len = new_len;
        if new_len == 0 {
            self.current = None;
        } else {
            match self.current {
                None => self.current = Some(0),
                Some(idx) if idx >= new_len => self.current = Some(new_len - 1),
                Some(_) => {}
            }
        }
    }

    /// Selects `idx` when it lies within `0..len`.
    pub fn select(&mut self, idx: usize) -> Option<usize> {
        if idx < self.len {
            self.current = Some(idx);
            Some(idx)
        } else {
            None
        }
    }

    /// Moves focus to the next item with wraparound.
    pub fn move_next(&mut self) -> Option<usize> {
        if self.len == 0 {
            self.current = None;
            return None;
        }
        let next = match self.current {
            Some(idx) if idx + 1 < self.len => idx + 1,
            _ => 0,
        };
        self.current = Some(next);
        Some(next)
    }

    /// Moves focus to the previous item with wraparound.
    pub fn move_prev(&mut self) -> Option<usize> {
        if self.len == 0 {
            self.current = None;
            return None;
        }
        let prev = match self.current {
            Some(0) => self.len - 1,
            Some(idx) if idx < self.len => idx - 1,
            _ => 0,
        };
        self.current = Some(prev);
        Some(prev)
    }

    /// Moves focus to the first item when non-empty.
    pub fn move_home(&mut self) -> Option<usize> {
        if self.len == 0 {
            self.current = None;
            None
        } else {
            self.current = Some(0);
            Some(0)
        }
    }

    /// Moves focus to the last item when non-empty.
    pub fn move_end(&mut self) -> Option<usize> {
        if self.len == 0 {
            self.current = None;
            None
        } else {
            let last = self.len - 1;
            self.current = Some(last);
            Some(last)
        }
    }
}

/// Configurable orientation for the sessions-first tab strip.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TabStripOrientation {
    #[default]
    Vertical,
    Horizontal,
}

impl TabStripOrientation {
    /// Parses `"vertical"` or `"horizontal"` strictly.
    pub fn parse_slug(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "vertical" => Some(Self::Vertical),
            "horizontal" => Some(Self::Horizontal),
            _ => None,
        }
    }

    /// Returns the canonical snake-case slug.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
        }
    }
}

/// Visibility mode for the sessions-first tab strip.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TabStripVisibility {
    #[default]
    Pinned,
    AutoHide,
}

/// Trigger source requesting reveal or toggle of an auto-hidden tab strip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TabStripRevealTrigger {
    Keyboard,
    EdgeHover,
    TwoFingerSwipe,
    AttentionDot,
}

/// Headless state machine for vertical/horizontal auto-hiding session strips.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabStripState {
    pub orientation: TabStripOrientation,
    pub visibility: TabStripVisibility,
    pub revealed: bool,
    pub roving: RovingTabIndex,
    pub unread_or_approval_dot: bool,
    pub kiosk_tv: bool,
    pub safety_capsule_open: bool,
}

impl Default for TabStripState {
    fn default() -> Self {
        Self {
            orientation: TabStripOrientation::Vertical,
            visibility: TabStripVisibility::Pinned,
            revealed: false,
            roving: RovingTabIndex::new(0),
            unread_or_approval_dot: false,
            kiosk_tv: false,
            safety_capsule_open: false,
        }
    }
}

impl TabStripState {
    /// Changes strip orientation while clamping mutations in TV kiosk mode.
    pub fn set_orientation(&mut self, orientation: TabStripOrientation) {
        if self.kiosk_tv {
            return;
        }
        self.orientation = orientation;
    }

    /// Changes strip visibility mode and clears transient reveal when pinned.
    pub fn set_visibility(&mut self, visibility: TabStripVisibility) {
        if self.kiosk_tv {
            return;
        }
        self.visibility = visibility;
        if visibility == TabStripVisibility::Pinned {
            self.revealed = false;
        }
    }

    /// Toggles transient reveal state; blocked under `INV-SURF-10` kiosk or `VER-SURF-27` capsule.
    pub fn toggle_reveal(&mut self, _trigger: TabStripRevealTrigger) -> bool {
        if self.kiosk_tv || self.safety_capsule_open {
            return false;
        }
        self.revealed = !self.revealed;
        true
    }

    /// Dismisses transient reveal overlay; blocked under `INV-SURF-10` kiosk or `VER-SURF-27` capsule.
    pub fn dismiss_reveal(&mut self) -> bool {
        if self.kiosk_tv || self.safety_capsule_open {
            return false;
        }
        if !self.revealed {
            return false;
        }
        self.revealed = false;
        true
    }

    /// Returns `true` when the auto-hide overlay sheet should paint above margins.
    pub const fn is_overlay_visible(&self) -> bool {
        !self.kiosk_tv && matches!(self.visibility, TabStripVisibility::AutoHide) && self.revealed
    }
}

/// Inputs to [`ChromeLayoutSolver::solve`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChromeLayoutInput {
    pub viewport_width_px: f32,
    pub rail_width_px: f32,
    pub fixed_right_chrome_px: f32,
    pub dynamic_type_scale: f32,
    pub is_macos: bool,
    pub is_fullscreen: bool,
    pub main_stage_is_split: bool,
    pub tab_count: usize,
    pub orientation: TabStripOrientation,
    pub visibility: TabStripVisibility,
}

/// Computed geometry output from [`ChromeLayoutSolver::solve`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChromeLayoutOutput {
    pub top_bar_height_px: f32,
    pub left_inset_px: f32,
    pub available_tab_width_px: f32,
    pub visible_tabs: usize,
    pub overflow_tabs: usize,
    pub collapsed_to_pill: bool,
    pub drag_corridor_px: f32,
    pub use_slide_over: bool,
    pub top_hot_zone_enabled: bool,
    pub horizontal_reveal_y_px: f32,
}

/// Pure-geometry layout solver for the unified `40 px` top bar and auto-hide overlays.
#[derive(Debug, Clone, Copy, Default)]
pub struct ChromeLayoutSolver;

impl ChromeLayoutSolver {
    /// Solves resting and horizontal-tab geometry without clocks or platform calls.
    #[must_use]
    pub fn solve(input: ChromeLayoutInput) -> ChromeLayoutOutput {
        let scale = if input.dynamic_type_scale.is_finite() {
            input.dynamic_type_scale.clamp(1.0, 2.0)
        } else {
            1.0
        };
        let top_bar_height_px = BASE_TOP_BAR_HEIGHT_PX * scale;
        let left_inset_px = if input.is_macos {
            if input.is_fullscreen {
                MACOS_TRAFFIC_LIGHT_FULLSCREEN_PX
            } else {
                MACOS_TRAFFIC_LIGHT_WINDOWED_PX
            }
        } else {
            MACOS_TRAFFIC_LIGHT_FULLSCREEN_PX
        };
        let viewport = input.viewport_width_px.max(0.0);
        let right_chrome = input.fixed_right_chrome_px.max(0.0);
        let available_tab_width_px =
            (viewport - left_inset_px - right_chrome - MIN_DRAG_CORRIDOR_PX).max(0.0);

        let (collapsed_to_pill, visible_tabs) = if input.tab_count == 0 {
            (false, 0)
        } else if available_tab_width_px < 2.0 * MIN_TAB_WIDTH_PX {
            (true, input.tab_count.min(1))
        } else {
            let max_fit = (available_tab_width_px / MIN_TAB_WIDTH_PX).floor() as usize;
            (false, max_fit.min(input.tab_count))
        };
        let overflow_tabs = input.tab_count.saturating_sub(visible_tabs);
        let use_slide_over = ((viewport - READING_COLUMN_PX) / 2.0) < input.rail_width_px
            || input.main_stage_is_split;
        let top_hot_zone_enabled = !(input.is_macos && input.is_fullscreen);

        ChromeLayoutOutput {
            top_bar_height_px,
            left_inset_px,
            available_tab_width_px,
            visible_tabs,
            overflow_tabs,
            collapsed_to_pill,
            drag_corridor_px: MIN_DRAG_CORRIDOR_PX,
            use_slide_over,
            top_hot_zone_enabled,
            horizontal_reveal_y_px: top_bar_height_px,
        }
    }
}

/// Decision returned by [`evaluate_two_finger_swipe`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SwipeDecision {
    Ignore,
    Reveal,
    Dismiss,
}

/// Evaluates whether a 2-finger trackpad scroll gesture reveals or dismisses the session strip.
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn evaluate_two_finger_swipe(
    scroll_x_at_start: f32,
    dx: f32,
    dy: f32,
    is_momentum: bool,
    pty_raw_lock: bool,
    safety_capsule_open: bool,
    kiosk_tv: bool,
    revealed: bool,
) -> SwipeDecision {
    if kiosk_tv
        || safety_capsule_open
        || pty_raw_lock
        || is_momentum
        || scroll_x_at_start.abs() > f32::EPSILON
        || !dx.is_finite()
        || !dy.is_finite()
        || dx.abs() <= 2.0 * dy.abs()
        || dx.abs() < MIN_SWIPE_DISTANCE_PX
    {
        return SwipeDecision::Ignore;
    }
    if dx > 0.0 && !revealed {
        SwipeDecision::Reveal
    } else if dx < 0.0 && revealed {
        SwipeDecision::Dismiss
    } else {
        SwipeDecision::Ignore
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roving_tab_index_wraps_and_clamps() {
        let mut r = RovingTabIndex::new(0);
        assert!(r.is_empty());
        assert_eq!(r.current(), None);
        r.set_len(3);
        assert_eq!(r.current(), Some(0));
        assert_eq!(r.move_prev(), Some(2));
        assert_eq!(r.move_next(), Some(0));
        assert_eq!(r.move_end(), Some(2));
        r.set_len(1);
        assert_eq!(r.current(), Some(0));
        assert_eq!(r.move_home(), Some(0));
    }

    #[test]
    fn chrome_layout_solver_handles_768_pill_collapse_dynamic_type_and_fullscreen() {
        let narrow = ChromeLayoutSolver::solve(ChromeLayoutInput {
            viewport_width_px: 768.0,
            rail_width_px: 248.0,
            fixed_right_chrome_px: 380.0,
            dynamic_type_scale: 1.0,
            is_macos: true,
            is_fullscreen: false,
            main_stage_is_split: false,
            tab_count: 5,
            orientation: TabStripOrientation::Horizontal,
            visibility: TabStripVisibility::Pinned,
        });
        assert!(narrow.collapsed_to_pill);
        assert_eq!(narrow.visible_tabs, 1);
        assert_eq!(narrow.overflow_tabs, 4);
        assert_eq!(narrow.left_inset_px, 76.0);
        assert_eq!(narrow.drag_corridor_px, 80.0);
        assert!(narrow.use_slide_over);
        assert!(narrow.top_hot_zone_enabled);

        let wide_fs = ChromeLayoutSolver::solve(ChromeLayoutInput {
            viewport_width_px: 1440.0,
            rail_width_px: 248.0,
            fixed_right_chrome_px: 300.0,
            dynamic_type_scale: 2.0,
            is_macos: true,
            is_fullscreen: true,
            main_stage_is_split: false,
            tab_count: 5,
            orientation: TabStripOrientation::Horizontal,
            visibility: TabStripVisibility::AutoHide,
        });
        assert!(!wide_fs.collapsed_to_pill);
        assert_eq!(wide_fs.visible_tabs, 5);
        assert_eq!(wide_fs.overflow_tabs, 0);
        assert_eq!(wide_fs.top_bar_height_px, 80.0);
        assert_eq!(wide_fs.horizontal_reveal_y_px, 80.0);
        assert_eq!(wide_fs.left_inset_px, 12.0);
        assert!(!wide_fs.top_hot_zone_enabled);
        assert!(!wide_fs.use_slide_over);

        let split = ChromeLayoutSolver::solve(ChromeLayoutInput {
            viewport_width_px: 1440.0,
            rail_width_px: 248.0,
            fixed_right_chrome_px: 300.0,
            dynamic_type_scale: 1.0,
            is_macos: false,
            is_fullscreen: false,
            main_stage_is_split: true,
            tab_count: 2,
            orientation: TabStripOrientation::Vertical,
            visibility: TabStripVisibility::AutoHide,
        });
        assert!(split.use_slide_over);
    }

    #[test]
    fn tab_strip_state_clamps_kiosk_and_safety_capsule() {
        let mut st = TabStripState {
            visibility: TabStripVisibility::AutoHide,
            kiosk_tv: true,
            ..Default::default()
        };
        assert!(!st.toggle_reveal(TabStripRevealTrigger::Keyboard));
        assert!(!st.is_overlay_visible());
        st.kiosk_tv = false;
        st.safety_capsule_open = true;
        assert!(!st.toggle_reveal(TabStripRevealTrigger::TwoFingerSwipe));
        st.safety_capsule_open = false;
        assert!(st.toggle_reveal(TabStripRevealTrigger::TwoFingerSwipe));
        assert!(st.is_overlay_visible());
        st.safety_capsule_open = true;
        assert!(!st.dismiss_reveal());
        assert!(st.is_overlay_visible());
        st.safety_capsule_open = false;
        assert!(st.dismiss_reveal());
        assert!(!st.is_overlay_visible());
    }

    #[test]
    fn two_finger_swipe_guards_reject_momentum_vertical_scroll_pty_and_scrolled_x() {
        assert_eq!(
            evaluate_two_finger_swipe(0.0, 48.0, 4.0, false, false, false, false, false),
            SwipeDecision::Reveal
        );
        assert_eq!(
            evaluate_two_finger_swipe(0.0, -48.0, 4.0, false, false, false, false, true),
            SwipeDecision::Dismiss
        );
        assert_eq!(
            evaluate_two_finger_swipe(0.0, 48.0, 4.0, true, false, false, false, false),
            SwipeDecision::Ignore
        );
        assert_eq!(
            evaluate_two_finger_swipe(12.0, 48.0, 4.0, false, false, false, false, false),
            SwipeDecision::Ignore
        );
        assert_eq!(
            evaluate_two_finger_swipe(0.0, 30.0, 20.0, false, false, false, false, false),
            SwipeDecision::Ignore
        );
        assert_eq!(
            evaluate_two_finger_swipe(0.0, 48.0, 4.0, false, true, false, false, false),
            SwipeDecision::Ignore
        );
        assert_eq!(
            evaluate_two_finger_swipe(0.0, 48.0, 4.0, false, false, true, false, false),
            SwipeDecision::Ignore
        );
        assert_eq!(
            evaluate_two_finger_swipe(0.0, 48.0, 4.0, false, false, false, true, false),
            SwipeDecision::Ignore
        );
    }
}
