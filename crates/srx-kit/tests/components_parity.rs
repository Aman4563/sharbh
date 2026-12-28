//! Parity tests for code-level Prangri M1-M3A primitives and M2 core controls in `srx-kit`.

use srx_icons::theme::ThemeId;
use srx_kit::{
    APPROVAL_ESC_HINT, ActionItemModel, ActionListModel, ActionListOrientation, ButtonBarModel,
    EscOutcome, EscPrecedence, FocusModality, MAX_LOCAL_EDIT_BYTES, MAX_PRANGRI_TREE_DEPTH,
    MAX_SELECT_OPTIONS, MAX_SELECTED_ITEMS, MAX_SPLIT_RATIO_BP, MAX_STATUS_SEGMENTS, MAX_TOASTS,
    MAX_VISUAL_INDENT, MIN_SPLIT_RATIO_BP, ModalConfirmInput, OverlayDispatcher, OverlayKind,
    PointerCapture, PreeditClause, SelectModel, SelectionModel, SplitTabItem, SplitTabOrientation,
    SplitTabStripModel, StatusSegment, StatusToastBarModel, TextFieldModel, TextFieldValidation,
    ThemePickerModel, ToastItem, ToastSeverity, ToggleKind, ToggleModel, TreeNodeModel,
    TreeViewModel, fold_text_ascii, should_show_focus_ring, strip_unsafe_ui_chars,
};

#[test]
fn sanitizer_and_folder_strip_unsafe_chars_and_fold_latin() {
    let dirty = "Ca\u{202E}fé\u{200B}\u{E0041}\x1b\u{3164}ﬁ";
    assert_eq!(strip_unsafe_ui_chars(dirty), "Caféﬁ");
    assert_eq!(fold_text_ascii(&strip_unsafe_ui_chars(dirty)), "cafefi");
}

#[test]
fn pointer_capture_deadzone_modal_cooldown_and_clock_regression() {
    let mut cap = PointerCapture::new();
    cap.begin_capture(10, 100, 100);
    assert!(!cap.update_pointer(102, 101));
    assert!(cap.update_pointer(102, 102));
    assert!(cap.is_dragging());

    // Mounting safety modal aborts active drag and starts 300 ms lazy cooldown.
    cap.on_safety_modal_mount(1_000);
    assert_eq!(cap.owner(), None);
    assert!(!cap.is_dragging());
    assert_eq!(cap.modal_cooldown_until_ms(), Some(1_300));
    assert!(!cap.allow_modal_confirm(ModalConfirmInput::PointerDown, 1_200));
    assert!(!cap.allow_modal_confirm(ModalConfirmInput::KeyConfirm, 1_299));

    // Clock regression re-anchors cooldown fail-closed.
    assert!(!cap.allow_modal_confirm(ModalConfirmInput::PointerDown, 900));
    assert_eq!(cap.modal_cooldown_until_ms(), Some(1_200));
    assert!(!cap.allow_modal_confirm(ModalConfirmInput::PointerDown, 1_199));

    // After expiry, PointerUp requires a fresh PointerDown.
    assert!(!cap.allow_modal_confirm(ModalConfirmInput::PointerUp, 1_250));
    assert!(cap.allow_modal_confirm(ModalConfirmInput::PointerDown, 1_250));
    assert!(cap.allow_modal_confirm(ModalConfirmInput::PointerUp, 1_260));
    assert!(cap.allow_modal_confirm(ModalConfirmInput::KeyConfirm, 1_260));
    assert!(cap.cooldown_rejections() >= 5);

    cap.on_safety_modal_dismiss();
    assert_eq!(cap.modal_cooldown_until_ms(), None);
    assert!(cap.allow_modal_confirm(ModalConfirmInput::PointerUp, 0));
}

#[test]
fn esc_precedence_blocks_approval_card_and_unblocks_after_minimize() {
    let mut overlays = OverlayDispatcher::new();
    overlays.push(OverlayKind::Palette);
    overlays.push(OverlayKind::ApprovalCard);

    // Step 1: active unminimized approval card blocks Esc.
    let (out, dismissed) =
        EscPrecedence::resolve_with_overlays(&mut overlays, false, false, false, true, true);
    assert_eq!(out, EscOutcome::BlockedBySafetyModal(APPROVAL_ESC_HINT));
    assert_eq!(dismissed, None);

    // Exception: IME preedit cancel inside focused approval modal.
    let (out_ime, _) =
        EscPrecedence::resolve_with_overlays(&mut overlays, false, true, true, false, false);
    assert_eq!(out_ime, EscOutcome::CancelledPreedit);

    // Minimized approval modal unblocks lower precedence steps.
    assert_eq!(
        EscPrecedence::resolve_core(true, true, false, false, true, true, true),
        EscOutcome::ClosedPopover
    );
    assert_eq!(
        EscPrecedence::resolve_core(true, true, false, false, false, true, true),
        EscOutcome::ClearedFilterOrSelection
    );

    overlays.dismiss(OverlayKind::ApprovalCard);
    let (out_pop, kind) =
        EscPrecedence::resolve_with_overlays(&mut overlays, false, false, false, false, false);
    assert_eq!(out_pop, EscOutcome::DismissedOverlay);
    assert_eq!(kind, Some(OverlayKind::Palette));
}

#[test]
fn text_field_freezes_rev_during_ime_and_enforces_local_edit_guard() {
    let mut field = TextFieldModel::new(7, "Search\u{202E}", "Type here", 64);
    field.set_focused(true);
    assert_eq!(field.label(), "Search");
    assert!(field.insert_str("hi\n\x1b"));
    assert_eq!(field.text(), "hi");
    assert_eq!(field.buffer_rev(), 1);

    // Invalid UTF-8 clause boundary fails closed.
    assert!(!field.set_preedit(
        "あ",
        &[PreeditClause {
            start_byte: 0,
            end_byte: 1,
            active: true,
        }],
    ));
    assert!(field.set_preedit(
        "あ",
        &[PreeditClause {
            start_byte: 0,
            end_byte: 3,
            active: true,
        }],
    ));
    assert_eq!(field.buffer_rev(), 1);
    assert!(!field.insert_str("blocked"));
    assert!(!field.local_edit_guard(false, 1, 2, 2).is_allowed());

    assert!(field.cancel_preedit());
    assert_eq!(field.buffer_rev(), 1);
    assert!(field.commit_preedit("ok"));
    assert_eq!(field.text(), "hiok");
    assert_eq!(field.buffer_rev(), 2);

    assert!(field.local_edit_guard(false, 2, 3, 3).is_allowed());
    assert!(!field.local_edit_guard(true, 2, 3, 3).is_allowed());
    assert!(!field.local_edit_guard(false, 1, 3, 3).is_allowed());
    assert!(!field.local_edit_guard(false, 2, 3, 4).is_allowed());

    let mut big = TextFieldModel::new(8, "Big", "", MAX_LOCAL_EDIT_BYTES + 10);
    big.set_focused(true);
    assert!(big.insert_str(&"x".repeat(MAX_LOCAL_EDIT_BYTES + 1)));
    assert!(
        !big.local_edit_guard(false, big.buffer_rev(), 1, 1)
            .is_allowed()
    );

    assert!(!field.validate_with(|_| TextFieldValidation::Invalid {
        message: "Bad\u{202E}value".to_owned(),
    }));
    assert_eq!(
        field.validation(),
        &TextFieldValidation::Invalid {
            message: "Badvalue".to_owned(),
        }
    );
}

#[test]
fn action_list_button_bar_and_selection_cap_behave_deterministically() {
    let mut list = ActionListModel::new(
        11,
        "Actions",
        vec![
            ActionItemModel::new(1, "Disabled", "").with_disabled(true),
            ActionItemModel::new(2, "Café Sync", "sync files"),
            ActionItemModel::new(3, "Quit", "exit"),
        ],
        ActionListOrientation::Vertical,
    );
    assert_eq!(list.focused_index(), Some(1));
    assert_eq!(list.move_next(), Some(2));
    assert_eq!(list.move_next(), Some(1));
    assert_eq!(list.activate_focused(), Some(2));

    list.set_filter("cafe");
    assert_eq!(list.filtered_indices(), vec![1]);
    assert_eq!(list.focused_index(), Some(1));

    let bar: ButtonBarModel = ActionListModel::new(
        12,
        "Buttons",
        vec![ActionItemModel::new(1, "Allow", "")],
        ActionListOrientation::Horizontal,
    );
    assert_eq!(bar.orientation(), ActionListOrientation::Horizontal);
    assert_eq!(ActionListModel::min_target_px(false, false), 34);
    assert_eq!(ActionListModel::min_target_px(true, false), 44);
    assert_eq!(ActionListModel::min_target_px(true, true), 64);

    let mut sel = SelectionModel::new();
    sel.select_single(0);
    sel.select_range_to(MAX_SELECTED_ITEMS + 50);
    assert_eq!(sel.len(), MAX_SELECTED_ITEMS);
}

#[test]
fn split_tab_strip_and_focus_modality_match_prangri_contract() {
    let mut strip = SplitTabStripModel::new(
        20,
        "Panels",
        vec![
            SplitTabItem::new(1, "Disabled").with_disabled(true),
            SplitTabItem::new(2, "Code"),
            SplitTabItem::new(3, "Diff"),
        ],
        SplitTabOrientation::Row,
        100,
    );
    assert_eq!(strip.active_tab(), 1);
    assert_eq!(strip.committed_ratio_bp(), MIN_SPLIT_RATIO_BP);
    assert_eq!(strip.select_next_tab(), Some(2));
    assert_eq!(strip.select_next_tab(), Some(1));
    assert!(strip.is_collapsed_for_width(639));
    assert!(!strip.is_collapsed_for_width(640));

    strip.begin_drag();
    assert_eq!(strip.preview_ratio_bp(9_999), MAX_SPLIT_RATIO_BP);
    assert_eq!(strip.committed_ratio_bp(), MIN_SPLIT_RATIO_BP);
    assert_eq!(strip.cancel_drag(), MIN_SPLIT_RATIO_BP);
    assert_eq!(strip.effective_ratio_bp(), MIN_SPLIT_RATIO_BP);
    assert!(!strip.is_dragging());

    strip.begin_drag();
    strip.preview_ratio_bp(6_000);
    assert_eq!(strip.commit_drag(), 6_000);

    assert!(!should_show_focus_ring(
        FocusModality::Pointer,
        false,
        false,
        false
    ));
    assert!(should_show_focus_ring(
        FocusModality::Keyboard,
        false,
        false,
        false
    ));
    assert!(should_show_focus_ring(
        FocusModality::Programmatic,
        false,
        false,
        false
    ));
    assert!(should_show_focus_ring(
        FocusModality::Pointer,
        true,
        false,
        true
    ));
    assert!(should_show_focus_ring(
        FocusModality::Pointer,
        false,
        true,
        true
    ));
}

#[test]
fn split_tab_strip_nudge_saturates_before_ratio_clamp() {
    let mut strip = SplitTabStripModel::new(
        21,
        "Workbench",
        vec![SplitTabItem::new(1, "Editor")],
        SplitTabOrientation::Row,
        5_000,
    );
    assert_eq!(strip.nudge_ratio_bp(250), 5_250);
    assert_eq!(strip.committed_ratio_bp(), 5_250);
    assert_eq!(strip.nudge_ratio_bp(i32::MAX), MAX_SPLIT_RATIO_BP);
    assert_eq!(strip.nudge_ratio_bp(i32::MIN), MIN_SPLIT_RATIO_BP);
    assert_eq!(strip.effective_ratio_bp(), MIN_SPLIT_RATIO_BP);
}

#[test]
fn toggle_and_select_enforce_markers_caps_redaction_and_modal_suppression() {
    let mut cb = ToggleModel::checkbox(1, "Key \u{202E}sk-proj-secret123456", false)
        .with_detail("detail\x1b[31m")
        .with_invalid(true);
    assert_eq!(cb.kind(), ToggleKind::Checkbox);
    assert_eq!(cb.marker(), "[ ]");
    assert!(!cb.label().contains("sk-proj-secret"));
    assert!(cb.label().contains("[REDACTED"));
    assert!(cb.is_invalid());
    assert_eq!(cb.toggle(), Some(true));
    assert_eq!(cb.marker(), "[x]");
    assert!(!cb.set_checked(true));

    let mut sw = ToggleModel::switch(2, "Telemetry", true).with_disabled(true);
    assert_eq!(sw.marker(), "[-]");
    assert_eq!(sw.toggle(), None);
    let sw_on = ToggleModel::switch(3, "Telemetry", true);
    assert_eq!(sw_on.marker(), "[ON ]");
    let sw_off = ToggleModel::switch(4, "Telemetry", false);
    assert_eq!(sw_off.marker(), "[OFF]");

    let many: Vec<ActionItemModel> = (0..MAX_SELECT_OPTIONS + 10)
        .map(|i| ActionItemModel::new(i as u64, format!("Opt {i}"), "").with_disabled(i == 0))
        .collect();
    let mut sel = SelectModel::new(5, "Model", "Choose", many);
    assert_eq!(sel.options().len(), MAX_SELECT_OPTIONS);
    assert_eq!(sel.display_label(), "Choose");
    assert_eq!(sel.focused_index(), Some(1));
    assert!(!sel.open_popup(true));
    assert!(!sel.is_open());
    assert!(sel.open_popup(false));
    assert_eq!(sel.move_next(), Some(2));
    assert_eq!(sel.confirm_focused(), Some(2));
    assert_eq!(sel.selected_index(), Some(2));
    assert_eq!(sel.display_label(), "Opt 2");
    assert!(!sel.is_open());
}

#[test]
fn status_toast_theme_picker_and_tree_view_match_m3b_contracts() {
    assert_eq!(ToastSeverity::Info.marker(), "[INFO]");
    assert_eq!(ToastSeverity::Pass.marker(), "[OK]");
    assert_eq!(ToastSeverity::Warn.marker(), "[WARN]");
    assert_eq!(ToastSeverity::Fail.marker(), "[FAIL]");
    assert!(ToastSeverity::Fail.is_assertive());
    assert!(!ToastSeverity::Warn.is_assertive());

    let segs: Vec<StatusSegment> = (0..MAX_STATUS_SEGMENTS + 3)
        .map(|i| StatusSegment::new(i as u64, format!("S{i}"), ToastSeverity::Info))
        .collect();
    let mut bar = StatusToastBarModel::new(10, "Status", segs);
    assert_eq!(bar.segments().len(), MAX_STATUS_SEGMENTS);

    // Sticky toast (ttl_ms == 0) survives eviction when non-sticky toasts exist.
    bar.push_toast(ToastItem::new(1, "Sticky", ToastSeverity::Fail, 100, 0));
    for i in 2..=(MAX_TOASTS + 2) {
        bar.push_toast(ToastItem::new(
            i as u64,
            format!("T{i}"),
            ToastSeverity::Info,
            200,
            100,
        ));
    }
    assert_eq!(bar.toasts().len(), MAX_TOASTS);
    assert!(bar.toasts().iter().any(|t| t.id == 1));
    // Clock regression (now_ms < created_ms) fails closed without expiring.
    assert_eq!(bar.sweep_expired(50), 0);
    // At t=300, all non-sticky toasts expire while sticky remains.
    assert_eq!(bar.sweep_expired(300), MAX_TOASTS - 1);
    assert_eq!(bar.toasts().len(), 1);
    assert_eq!(bar.toasts()[0].id, 1);

    let mut picker = ThemePickerModel::new(11, "Theme", ThemeId::SharbhDark, false);
    assert_eq!(ThemePickerModel::preset_count(), ThemeId::ALL.len());
    assert_eq!(picker.prev_theme(), ThemeId::HcLight);
    assert_eq!(picker.next_theme(), ThemeId::SharbhDark);
    assert!(picker.toggle_cvd_safe());
    assert!(picker.cvd_safe());

    let nodes = vec![
        TreeNodeModel::branch(1, None, 0, "Root", true),
        TreeNodeModel::leaf(2, Some(0), 1, "Café").with_disabled(false),
        TreeNodeModel::leaf(3, Some(0), 1, "Disabled").with_disabled(true),
        TreeNodeModel::leaf(4, Some(0), MAX_PRANGRI_TREE_DEPTH + 4, "Deep"),
        // Cycle: node 4 points to node 5 and node 5 points to node 4.
        TreeNodeModel::branch(5, Some(5), 1, "CycleA", true),
        TreeNodeModel::branch(6, Some(4), 2, "CycleB", true),
    ];
    let mut tree = TreeViewModel::new(12, "Files", nodes);
    assert_eq!(tree.nodes()[3].depth, MAX_PRANGRI_TREE_DEPTH);
    assert_eq!(tree.nodes()[3].visual_indent(), MAX_VISUAL_INDENT);
    // Cycle nodes 4 and 5 fail closed and are hidden.
    assert_eq!(tree.visible_indices(), vec![0, 1, 2, 3]);
    assert_eq!(tree.move_next(), Some(1));
    assert_eq!(tree.move_next(), Some(3)); // skips disabled index 2
    tree.set_filter("cafe");
    assert_eq!(tree.filtered_visible_indices(), vec![1]);
    tree.set_filter("");
    assert_eq!(tree.active_node(), Some(0));
    assert_eq!(tree.move_prev(), Some(3));
    assert_eq!(tree.move_next(), Some(0));
    assert_eq!(tree.toggle_expand_active(), Some(false));
    assert_eq!(tree.visible_indices(), vec![0]);
}
