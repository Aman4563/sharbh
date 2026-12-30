#![cfg(feature = "editor")]
#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Headless `proptest` enum state-machine sweeps for `srx-kit` editor/workbench and
//! time-driven overlay transitions (`design/testing.md`).

use proptest::prelude::*;
use srx_kit::overlay::{
    AdaptiveFramePacer, LiveRegionPoliteness, MAX_LIVE_ANNOUNCEMENTS, MAX_OVERLAY_STACK_DEPTH,
    OverlayDispatcher, OverlayKind, PacingTier, PendingChord, ThrottledA11yAdapter,
};
use srx_kit::workbench::{
    EditorGrid, EditorGroupId, EditorTabId, MAX_EDITOR_GROUPS, MAX_TABS_PER_GROUP,
    QuickAccessPrefix, QuickInputState, QuickPickItem, SplitAxis, ZenModeSnapshot, ZenModeState,
};
use std::collections::BTreeSet;

/// Deterministic monotonic virtual clock used to drive `srx-kit` state machines without wall time.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct VirtualClock {
    now_ms: u64,
    now_us: u64,
}

impl VirtualClock {
    fn advance_ms(&mut self, delta_ms: u64) {
        self.now_ms = self.now_ms.saturating_add(delta_ms);
        self.now_us = self.now_us.saturating_add(delta_ms.saturating_mul(1_000));
    }

    fn advance_us(&mut self, delta_us: u64) {
        self.now_us = self.now_us.saturating_add(delta_us);
        self.now_ms = self.now_us / 1_000;
    }
}

#[derive(Debug, Clone)]
enum WorkbenchOp {
    OpenTab {
        group_idx: usize,
        path_id: u8,
        preview: bool,
    },
    MarkDirty {
        tab_idx: usize,
        dirty: bool,
    },
    PinTab {
        tab_idx: usize,
        pinned: bool,
    },
    CloseTab {
        tab_idx: usize,
    },
    SplitGroup {
        group_idx: usize,
        horizontal: bool,
    },
    FocusGroup {
        group_idx: usize,
    },
    MoveTab {
        tab_idx: usize,
        target_group_idx: usize,
    },
    ReorderTab {
        group_idx: usize,
        tab_idx: usize,
        new_index: usize,
    },
    EnterZen {
        flags: [bool; 5],
    },
    ExitZen,
    QuickSetQuery {
        mode: u8,
    },
    QuickSelectNext,
    QuickSelectPrev,
    QuickTogglePin,
}

fn arb_workbench_op() -> impl Strategy<Value = WorkbenchOp> {
    prop_oneof![
        (0usize..24, 0u8..24, any::<bool>()).prop_map(|(group_idx, path_id, preview)| {
            WorkbenchOp::OpenTab {
                group_idx,
                path_id,
                preview,
            }
        }),
        (0usize..32, any::<bool>())
            .prop_map(|(tab_idx, dirty)| WorkbenchOp::MarkDirty { tab_idx, dirty }),
        (0usize..32, any::<bool>())
            .prop_map(|(tab_idx, pinned)| WorkbenchOp::PinTab { tab_idx, pinned }),
        (0usize..32).prop_map(|tab_idx| WorkbenchOp::CloseTab { tab_idx }),
        (0usize..24, any::<bool>()).prop_map(|(group_idx, horizontal)| WorkbenchOp::SplitGroup {
            group_idx,
            horizontal,
        }),
        (0usize..24).prop_map(|group_idx| WorkbenchOp::FocusGroup { group_idx }),
        (0usize..32, 0usize..24).prop_map(|(tab_idx, target_group_idx)| WorkbenchOp::MoveTab {
            tab_idx,
            target_group_idx,
        }),
        (0usize..24, 0usize..32, 0usize..32).prop_map(|(group_idx, tab_idx, new_index)| {
            WorkbenchOp::ReorderTab {
                group_idx,
                tab_idx,
                new_index,
            }
        }),
        any::<[bool; 5]>().prop_map(|flags| WorkbenchOp::EnterZen { flags }),
        Just(WorkbenchOp::ExitZen),
        (0u8..5).prop_map(|mode| WorkbenchOp::QuickSetQuery { mode }),
        Just(WorkbenchOp::QuickSelectNext),
        Just(WorkbenchOp::QuickSelectPrev),
        Just(WorkbenchOp::QuickTogglePin),
    ]
}

fn assert_grid_invariants(grid: &EditorGrid) {
    let groups = grid.groups();
    assert!(
        !groups.is_empty() && groups.len() <= MAX_EDITOR_GROUPS,
        "group count out of bounds: {}",
        groups.len()
    );
    assert!(
        groups.iter().any(|g| g.id == grid.active_group_id()),
        "active group {:?} missing",
        grid.active_group_id()
    );

    let mut seen_group_ids = BTreeSet::new();
    let mut seen_tab_ids = BTreeSet::new();
    for group in groups {
        assert!(seen_group_ids.insert(group.id), "duplicate group id");
        assert!(
            group.tabs.len() <= MAX_TABS_PER_GROUP,
            "tab count out of bounds: {}",
            group.tabs.len()
        );
        if let Some(active) = group.active_tab {
            assert!(
                group.tabs.iter().any(|t| t.id == active),
                "active tab {:?} missing from group {:?}",
                active,
                group.id
            );
        }
        for tab in &group.tabs {
            assert!(seen_tab_ids.insert(tab.id), "duplicate tab id");
        }
    }

    let mru = grid.mru_tabs();
    assert_eq!(mru.len(), seen_tab_ids.len());
    for pair in mru.windows(2) {
        assert!(
            pair[0].mru_tick >= pair[1].mru_tick,
            "mru_tabs not non-increasing: {} < {}",
            pair[0].mru_tick,
            pair[1].mru_tick
        );
    }
}

fn all_tab_ids(grid: &EditorGrid) -> Vec<EditorTabId> {
    grid.groups()
        .iter()
        .flat_map(|g| g.tabs.iter().map(|t| t.id))
        .collect()
}

fn group_id_at(grid: &EditorGrid, idx: usize) -> EditorGroupId {
    let groups = grid.groups();
    groups[idx % groups.len()].id
}

#[derive(Debug, Clone)]
enum OverlayClockOp {
    AdvanceMs(u64),
    AdvanceUs(u64),
    PushOverlay(u8),
    HandleEscape,
    PopProtected,
    DismissOverlay(u8),
    FeedChord { stroke_idx: u8, is_prefix: bool },
    ClearChord,
    PaceWake { tier_idx: u8 },
    Announce { assertive: bool, msg_idx: u8 },
    DrainAnnouncements,
}

fn arb_overlay_kind(tag: u8) -> OverlayKind {
    match tag % 7 {
        0 => OverlayKind::Palette,
        1 => OverlayKind::Search,
        2 => OverlayKind::Modal,
        3 => OverlayKind::MorphPopover,
        4 => OverlayKind::ApprovalCard,
        5 => OverlayKind::UndoToast,
        _ => OverlayKind::WebViewHost,
    }
}

fn arb_overlay_clock_op() -> impl Strategy<Value = OverlayClockOp> {
    prop_oneof![
        (0u64..1_500).prop_map(OverlayClockOp::AdvanceMs),
        (0u64..600_000).prop_map(OverlayClockOp::AdvanceUs),
        (0u8..7).prop_map(OverlayClockOp::PushOverlay),
        Just(OverlayClockOp::HandleEscape),
        Just(OverlayClockOp::PopProtected),
        (0u8..7).prop_map(OverlayClockOp::DismissOverlay),
        (0u8..6, any::<bool>()).prop_map(|(stroke_idx, is_prefix)| OverlayClockOp::FeedChord {
            stroke_idx,
            is_prefix,
        }),
        Just(OverlayClockOp::ClearChord),
        (0u8..4).prop_map(|tier_idx| OverlayClockOp::PaceWake { tier_idx }),
        (any::<bool>(), 0u8..4)
            .prop_map(|(assertive, msg_idx)| OverlayClockOp::Announce { assertive, msg_idx }),
        Just(OverlayClockOp::DrainAnnouncements),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn workbench_state_machine_preserves_grid_zen_and_quick_input_invariants(
        ops in prop::collection::vec(arb_workbench_op(), 1..96)
    ) {
        let mut grid = EditorGrid::new();
        let mut zen = ZenModeState::default();
        let mut saved_zen: Option<ZenModeSnapshot> = None;

        let mut quick = QuickInputState::new();
        let seed_items: Vec<QuickPickItem> = (0..12)
            .map(|i| QuickPickItem {
                id: format!("item-{i}"),
                label: format!("file_{i}.rs"),
                description: Some("src".to_owned()),
                detail: None,
                prefix: if i % 2 == 0 {
                    QuickAccessPrefix::File
                } else {
                    QuickAccessPrefix::Command
                },
                pinned: false,
                selected: false,
            })
            .collect();
        quick.set_items(seed_items);

        for op in ops {
            match op {
                WorkbenchOp::OpenTab {
                    group_idx,
                    path_id,
                    preview,
                } => {
                    let gid = group_id_at(&grid, group_idx);
                    let path = format!("src/mod_{path_id}.rs");
                    let title = format!("mod_{path_id}.rs");
                    let _ = grid.open_tab(gid, path, title, preview);
                }
                WorkbenchOp::MarkDirty { tab_idx, dirty } => {
                    let tabs = all_tab_ids(&grid);
                    if !tabs.is_empty() {
                        let tid = tabs[tab_idx % tabs.len()];
                        assert!(grid.mark_dirty(tid, dirty));
                    }
                }
                WorkbenchOp::PinTab { tab_idx, pinned } => {
                    let tabs = all_tab_ids(&grid);
                    if !tabs.is_empty() {
                        let tid = tabs[tab_idx % tabs.len()];
                        assert!(grid.pin_tab(tid, pinned));
                    }
                }
                WorkbenchOp::CloseTab { tab_idx } => {
                    let tabs = all_tab_ids(&grid);
                    if !tabs.is_empty() {
                        let tid = tabs[tab_idx % tabs.len()];
                        assert!(grid.close_tab(tid).is_some());
                    }
                }
                WorkbenchOp::SplitGroup {
                    group_idx,
                    horizontal,
                } => {
                    let gid = group_id_at(&grid, group_idx);
                    let axis = if horizontal {
                        SplitAxis::Horizontal
                    } else {
                        SplitAxis::Vertical
                    };
                    let res = grid.split_group(gid, axis);
                    if grid.groups().len() == MAX_EDITOR_GROUPS && res.is_err() {
                        // Bounded cap reached cleanly.
                    } else {
                        prop_assert!(res.is_ok());
                    }
                }
                WorkbenchOp::FocusGroup { group_idx } => {
                    let gid = group_id_at(&grid, group_idx);
                    assert!(grid.focus_group(gid));
                }
                WorkbenchOp::MoveTab {
                    tab_idx,
                    target_group_idx,
                } => {
                    let tabs = all_tab_ids(&grid);
                    if !tabs.is_empty() {
                        let tid = tabs[tab_idx % tabs.len()];
                        let target = group_id_at(&grid, target_group_idx);
                        let _ = grid.move_tab(tid, target);
                    }
                }
                WorkbenchOp::ReorderTab {
                    group_idx,
                    tab_idx,
                    new_index,
                } => {
                    let group = &grid.groups()[group_idx % grid.groups().len()];
                    if !group.tabs.is_empty() {
                        let gid = group.id;
                        let tid = group.tabs[tab_idx % group.tabs.len()].id;
                        assert!(grid.reorder_tab(gid, tid, new_index));
                    }
                }
                WorkbenchOp::EnterZen { flags } => {
                    let snap = ZenModeSnapshot {
                        primary_sidebar: flags[0],
                        secondary_sidebar: flags[1],
                        bottom_panel: flags[2],
                        status_bar: flags[3],
                        activity_bar: flags[4],
                    };
                    let was_active = zen.active;
                    let hidden = zen.enter(snap);
                    prop_assert!(zen.active);
                    prop_assert!(!hidden.primary_sidebar);
                    prop_assert!(!hidden.secondary_sidebar);
                    prop_assert!(!hidden.bottom_panel);
                    prop_assert!(!hidden.status_bar);
                    prop_assert!(!hidden.activity_bar);
                    if !was_active {
                        saved_zen = Some(snap);
                    }
                }
                WorkbenchOp::ExitZen => {
                    let restored = zen.exit();
                    prop_assert!(!zen.active);
                    prop_assert_eq!(restored, saved_zen.take());
                }
                WorkbenchOp::QuickSetQuery { mode } => {
                    let query = match mode {
                        0 => "",
                        1 => "file_1",
                        2 => ">",
                        3 => "@sym",
                        _ => ":42",
                    };
                    quick.set_query(query);
                }
                WorkbenchOp::QuickSelectNext => {
                    quick.select_next();
                }
                WorkbenchOp::QuickSelectPrev => {
                    quick.select_prev();
                }
                WorkbenchOp::QuickTogglePin => {
                    let _ = quick.toggle_pin();
                }
            }

            assert_grid_invariants(&grid);
            prop_assert!(quick.filtered_indices().len() <= 12);
            if quick.filtered_indices().is_empty() {
                prop_assert!(quick.active_item().is_none());
            } else {
                prop_assert!(quick.active_item().is_some());
            }
        }
    }

    #[test]
    fn overlay_and_clock_state_machine_enforces_escape_immunity_expiry_and_bounds(
        ops in prop::collection::vec(arb_overlay_clock_op(), 1..96)
    ) {
        const STROKES: &[&str] = &["Ctrl+K", "Ctrl+D", "Alt+A", "Ctrl+P", "Shift+Esc", "F1"];
        const MSGS: &[&str] = &[
            "status ok",
            "approval pending",
            "build \x1b[31mred\x1b[0m",
            "   ",
        ];

        let mut clock = VirtualClock::default();
        let mut overlays = OverlayDispatcher::new();
        let mut chord = PendingChord::new(500);
        let mut pacer = AdaptiveFramePacer::new();
        let mut a11y = ThrottledA11yAdapter::new(66);

        for op in ops {
            match op {
                OverlayClockOp::AdvanceMs(delta) => clock.advance_ms(delta),
                OverlayClockOp::AdvanceUs(delta) => clock.advance_us(delta),
                OverlayClockOp::PushOverlay(tag) => {
                    let prev_len = overlays.len();
                    overlays.push(arb_overlay_kind(tag));
                    prop_assert!(overlays.len() <= MAX_OVERLAY_STACK_DEPTH);
                    if prev_len < MAX_OVERLAY_STACK_DEPTH {
                        prop_assert_eq!(overlays.len(), prev_len + 1);
                    }
                }
                OverlayClockOp::HandleEscape => {
                    let top_before = overlays.top();
                    let popped = overlays.handle_escape();
                    if let Some(top) = top_before {
                        if top.ignores_escape() {
                            prop_assert_eq!(popped, None);
                            prop_assert_eq!(overlays.top(), Some(top));
                        } else {
                            prop_assert_eq!(popped, Some(top));
                        }
                    } else {
                        prop_assert_eq!(popped, None);
                    }
                }
                OverlayClockOp::PopProtected => {
                    let _ = overlays.pop_protected();
                }
                OverlayClockOp::DismissOverlay(tag) => {
                    let _ = overlays.dismiss(arb_overlay_kind(tag));
                }
                OverlayClockOp::FeedChord {
                    stroke_idx,
                    is_prefix,
                } => {
                    let stroke = STROKES[stroke_idx as usize % STROKES.len()];
                    let had_live_prefix =
                        chord.first_stroke.is_some() && !chord.is_expired(clock.now_ms);
                    let out = chord.feed(stroke, clock.now_ms, is_prefix);
                    if had_live_prefix {
                        prop_assert!(out.is_some_and(|s| s.contains(' ')));
                        prop_assert!(chord.first_stroke.is_none());
                    } else if is_prefix {
                        prop_assert_eq!(out, None);
                        prop_assert_eq!(chord.first_stroke.as_deref(), Some(stroke));
                        prop_assert_eq!(chord.started_ms, clock.now_ms);
                    } else {
                        prop_assert_eq!(out.as_deref(), Some(stroke));
                        prop_assert!(chord.first_stroke.is_none());
                    }
                }
                OverlayClockOp::ClearChord => {
                    chord.clear();
                    prop_assert!(chord.first_stroke.is_none());
                }
                OverlayClockOp::PaceWake { tier_idx } => {
                    let tier = match tier_idx {
                        0 => PacingTier::InteractiveNative {
                            refresh_mhz: 120_000,
                        },
                        1 => PacingTier::BackgroundStream15Hz,
                        2 => PacingTier::TvWallboard2Hz,
                        _ => PacingTier::Dormant0Hz,
                    };
                    let prev_wakes = pacer.wake_count;
                    let woke = pacer.should_wake(clock.now_us, tier);
                    if tier == PacingTier::Dormant0Hz {
                        prop_assert!(!woke);
                        prop_assert_eq!(pacer.wake_count, prev_wakes);
                    } else if woke {
                        prop_assert_eq!(pacer.wake_count, prev_wakes + 1);
                    } else {
                        prop_assert_eq!(pacer.wake_count, prev_wakes);
                    }
                }
                OverlayClockOp::Announce { assertive, msg_idx } => {
                    let politeness = if assertive {
                        LiveRegionPoliteness::Assertive
                    } else {
                        LiveRegionPoliteness::Polite
                    };
                    let raw = MSGS[msg_idx as usize % MSGS.len()];
                    let _ = a11y.announce_live_region(politeness, raw);
                    prop_assert!(a11y.live_announcements().len() <= MAX_LIVE_ANNOUNCEMENTS);
                }
                OverlayClockOp::DrainAnnouncements => {
                    let _ = a11y.drain_live_announcements();
                    prop_assert!(a11y.live_announcements().is_empty());
                }
            }

            prop_assert_eq!(overlays.has_focus_trap(), overlays.webview_occluded());
            prop_assert!(overlays.len() <= MAX_OVERLAY_STACK_DEPTH);
            prop_assert!(a11y.live_announcements().len() <= MAX_LIVE_ANNOUNCEMENTS);
        }
    }
}
