//! Integration tests for code-level Prangri M1-M3A components wired into `srx-ui`.

use srx_icons::theme::ThemeId;
use srx_kit::{APPROVAL_ESC_HINT, EscOutcome, FocusModality, ModalConfirmInput, OverlayKind};
use srx_ui::{DesktopShell, GpuBackend, HeadlessDesktopBackend};

#[test]
fn desktop_shell_enforces_approval_cooldown_esc_precedence_and_focus_ring() {
    let backend = Box::new(HeadlessDesktopBackend::new(
        640,
        360,
        GpuBackend::VulkanLavapipe,
    ));
    let mut shell = DesktopShell::new(backend, false, ThemeId::SharbhDark);

    // Focus ring follows modality on desktop; always on for TV kiosk or HC.
    assert!(shell.show_focus_ring(false, false));
    shell.focus_modality = FocusModality::Pointer;
    assert!(!shell.show_focus_ring(false, true));
    assert!(shell.show_focus_ring(true, true));

    let tv_backend = Box::new(HeadlessDesktopBackend::new(
        1280,
        720,
        GpuBackend::VulkanLavapipe,
    ));
    let mut tv_shell = DesktopShell::new(tv_backend, true, ThemeId::SharbhDark);
    tv_shell.focus_modality = FocusModality::Pointer;
    assert!(tv_shell.show_focus_ring(false, true));

    // Mid-drag safety modal mount aborts drag and arms lazy 300 ms cooldown.
    shell.pointer_capture.begin_capture(42, 10, 10);
    assert!(shell.pointer_capture.update_pointer(14, 10));
    shell.notify_approval_modal_mounted(500);
    assert!(!shell.pointer_capture.is_dragging());
    assert!(!shell.allow_approval_confirm(ModalConfirmInput::PointerDown, 799));
    assert!(!shell.allow_approval_confirm(ModalConfirmInput::PointerUp, 800));
    assert!(shell.allow_approval_confirm(ModalConfirmInput::PointerDown, 800));
    assert!(shell.allow_approval_confirm(ModalConfirmInput::PointerUp, 801));

    // ApprovalCard blocks Esc with canonical micro-hint until minimized or dismissed.
    shell.overlays.push(OverlayKind::Palette);
    shell.overlays.push(OverlayKind::ApprovalCard);
    let (blocked, _) = shell.resolve_escape(false, false, false, false, false);
    assert_eq!(blocked, EscOutcome::BlockedBySafetyModal(APPROVAL_ESC_HINT));

    shell.dismiss_ptc_approval();
    assert_eq!(shell.pointer_capture.modal_cooldown_until_ms(), None);
    let (dismissed, kind) = shell.resolve_escape(false, false, false, false, false);
    assert_eq!(dismissed, EscOutcome::DismissedOverlay);
    assert_eq!(kind, Some(OverlayKind::Palette));
}

#[cfg(feature = "gpui-headless")]
#[test]
fn gpui_prangri_control_presenters_compile_and_build_elements() {
    use gpui::{IntoElement, Rgba, div};
    use srx_kit::{
        ActionItemModel, ActionListModel, ActionListOrientation, SplitTabItem, SplitTabOrientation,
        SplitTabStripModel, TextFieldModel,
    };
    use srx_ui::gpui::widgets::{
        ControlStyle, SrxTextField, render_action_list, render_button_bar, render_split_tab_strip,
    };

    let c = Rgba {
        r: 0.2,
        g: 0.2,
        b: 0.2,
        a: 1.0,
    };
    let style = ControlStyle {
        bg: c,
        fg: c,
        muted: c,
        accent: c,
        border: c,
        danger: c,
        radius_px: 8.0,
        high_contrast: false,
        tv_10ft: false,
        touch: false,
        focus_modality: FocusModality::Keyboard,
    };
    let mut tf = TextFieldModel::new(1, "Filter", "Type", 64);
    tf.set_focused(true);
    let _ = SrxTextField {
        model: &tf,
        fg: c,
        muted: c,
        accent: c,
        border: c,
        danger: c,
        radius_px: 6.0,
        high_contrast: false,
        tv_10ft: false,
        focus_modality: FocusModality::Keyboard,
    }
    .render();

    let actions = ActionListModel::new(
        2,
        "Actions",
        vec![ActionItemModel::new(1, "Run", "exec")],
        ActionListOrientation::Vertical,
    );
    let _ = render_action_list("test-list", &actions, &style);
    let _ = render_button_bar("test-bar", &actions, &style);

    let strip = SplitTabStripModel::new(
        3,
        "Tabs",
        vec![SplitTabItem::new(1, "Code"), SplitTabItem::new(2, "Diff")],
        SplitTabOrientation::Row,
        5_000,
    );
    let _ = render_split_tab_strip(
        "test-strip",
        &strip,
        480,
        &style,
        div().into_any_element(),
        div().into_any_element(),
    );

    use srx_kit::{
        SelectModel, StatusSegment, StatusToastBarModel, ThemePickerModel, ToastItem,
        ToastSeverity, ToggleModel, TreeNodeModel, TreeViewModel,
    };
    use srx_ui::gpui::widgets::{
        render_select, render_status_toast_bar, render_theme_picker, render_toggle,
        render_tree_view,
    };

    let toggle = ToggleModel::switch(4, "CVD", true).with_detail("High contrast");
    let _ = render_toggle("test-toggle", &toggle, &style);

    let mut select = SelectModel::new(
        5,
        "Profile",
        "Pick",
        vec![ActionItemModel::new(1, "Fast", "")],
    );
    let _ = select.open_popup(false);
    let _ = render_select("test-select", &select, &style);

    let mut bar = StatusToastBarModel::new(
        6,
        "Status",
        vec![StatusSegment::new(1, "Ready", ToastSeverity::Pass)],
    );
    bar.push_toast(ToastItem::new(2, "Saved", ToastSeverity::Info, 0, 500));
    let _ = render_status_toast_bar("test-bar", &bar, 100, false, &style);

    let picker = ThemePickerModel::new(7, "Theme", ThemeId::SharbhDark, true);
    let _ = render_theme_picker("test-theme", &picker, &style);

    let tree = TreeViewModel::new(
        8,
        "Tree",
        vec![
            TreeNodeModel::branch(1, None, 0, "Root", true),
            TreeNodeModel::leaf(2, Some(0), 1, "Leaf"),
        ],
    );
    let _ = render_tree_view("test-tree", &tree, &style);

    use srx_kit::{
        AccordionGroupModel, AccordionSection, CrumbSegment, CrumbTrailModel, DataTableModel,
        DialogSheetModel, ProgressMeterModel, SortOrder, TableColumn, TableRow,
    };
    use srx_ui::gpui::widgets::{
        render_accordion_group, render_crumb_trail, render_data_table, render_dialog_sheet,
        render_progress_meter,
    };

    let meter = ProgressMeterModel::new(9, "Sync", 6_500);
    let _ = render_progress_meter("test-meter", &meter, &style);

    let trail = CrumbTrailModel::new(
        10,
        "Path",
        vec![
            CrumbSegment::new(1, "src"),
            CrumbSegment::new(2, "kit"),
            CrumbSegment::new(3, "catalog"),
        ],
    );
    let _ = render_crumb_trail("test-crumb", &trail, 16, &style);

    let accordion = AccordionGroupModel::new(
        11,
        "Sections",
        vec![AccordionSection::new(1, "General", "Details", true)],
        false,
    );
    let _ = render_accordion_group("test-accordion", &accordion, &style);

    let mut table = DataTableModel::new(
        12,
        "Table",
        vec![TableColumn::new(1, "Name", 10)],
        vec![TableRow::new(1, vec!["Alpha".to_owned()])],
    );
    table.sort_by_column(0, SortOrder::Ascending);
    let _ = render_data_table("test-table", &table, 8, &style);

    let sheet = DialogSheetModel::new(
        13,
        "Notice",
        "Saved.",
        vec![ActionItemModel::new(1, "Close", "")],
        true,
    );
    let _ = render_dialog_sheet("test-sheet-open", &sheet, 480, false, &style);
    let _ = render_dialog_sheet("test-sheet-sealed", &sheet, 1280, true, &style);

    use srx_kit::{
        ChipGroupModel, ChipItem, ContextMenuModel, LogEntry, LogLevel, LogStreamViewerModel,
        MenuItem, NumericStepperModel, ShortcutEntry, ShortcutHelpSheetModel,
    };
    use srx_ui::gpui::widgets::{
        render_chip_group, render_context_menu, render_log_stream_viewer, render_numeric_stepper,
        render_shortcut_help_sheet,
    };

    let stepper = NumericStepperModel::new(14, "Font Size", 10, 28, 1, 14).with_unit("px");
    let _ = render_numeric_stepper("test-stepper", &stepper, &style);

    let chips = ChipGroupModel::new(
        15,
        "Caps",
        vec![ChipItem::new(1, "MCP").with_selected(true)],
        true,
    );
    let _ = render_chip_group("test-chips", &chips, &style);

    let menu = ContextMenuModel::new(
        16,
        "Menu",
        vec![
            MenuItem::action(1, "Run").with_shortcut("Enter"),
            MenuItem::separator(2),
            MenuItem::action(3, "Stop"),
        ],
        0,
        0,
        true,
    );
    let _ = render_context_menu("test-menu-open", &menu, false, &style);
    let _ = render_context_menu("test-menu-sealed", &menu, true, &style);

    let mut logs = LogStreamViewerModel::new(17, "Logs");
    logs.push_entry(LogEntry::new(1, 0, LogLevel::Info, "core", "ready"));
    let _ = render_log_stream_viewer("test-logs", &logs, 4, &style);

    let shortcuts = ShortcutHelpSheetModel::new(
        18,
        "Shortcuts",
        vec![ShortcutEntry::new(1, "Global", "Cmd+K", "Palette")],
        true,
    );
    let _ = render_shortcut_help_sheet("test-shortcuts-open", &shortcuts, 4, false, &style);
    let _ = render_shortcut_help_sheet("test-shortcuts-sealed", &shortcuts, 4, true, &style);

    use srx_kit::{
        AlertBannerModel, PaginationBarModel, PropertyEntry, PropertyInspectorModel,
        RadioGroupModel, RadioOption, RadioOrientation, RangeSliderModel,
    };
    use srx_ui::gpui::widgets::{
        render_alert_banner, render_pagination_bar, render_property_inspector, render_radio_group,
        render_range_slider,
    };

    let slider = RangeSliderModel::range(19, "Scrim", 0, 100, 5, 25, 75).with_unit("%");
    let _ = render_range_slider("test-slider", &slider, &style);

    let radio_h = RadioGroupModel::new(
        20,
        "Mode",
        vec![RadioOption::new(1, "A"), RadioOption::new(2, "B")],
        RadioOrientation::Horizontal,
    )
    .with_selected(0);
    let radio_v = RadioGroupModel::new(
        21,
        "ModeV",
        vec![RadioOption::new(1, "A"), RadioOption::new(2, "B")],
        RadioOrientation::Vertical,
    );
    let _ = render_radio_group("test-radio-h", &radio_h, &style);
    let _ = render_radio_group("test-radio-v", &radio_v, &style);

    let pager = PaginationBarModel::new(22, "Pages", 2, 10);
    let _ = render_pagination_bar("test-pager-narrow", &pager, 20, &style);
    let _ = render_pagination_bar("test-pager-wide", &pager, 40, &style);

    let props = PropertyInspectorModel::new(
        23,
        "Props",
        vec![PropertyEntry::new(1, "UI", "theme", "dark").with_read_only(true)],
    );
    let _ = render_property_inspector("test-props", &props, 4, &style);

    let mut banner = AlertBannerModel::new(24, ToastSeverity::Warn, "Notice", "Check")
        .with_action_label("Audit")
        .with_dismissible(true);
    let _ = render_alert_banner("test-banner-open", &banner, &style);
    let _ = banner.dismiss();
    let _ = render_alert_banner("test-banner-dismissed", &banner, &style);

    use srx_kit::{
        ComboboxModel, KpiStatCardModel, SegmentItem, SegmentedControlModel, TextAreaModel,
        TooltipPopoverModel,
    };
    use srx_ui::gpui::widgets::{
        render_combobox, render_kpi_stat_card, render_segmented_control, render_text_area,
        render_tooltip_popover,
    };

    let area = TextAreaModel::new(25, "Notes", "Type...").with_text("line1\nline2");
    let _ = render_text_area("test-area", &area, 4, &style);

    let mut combo = ComboboxModel::new(
        26,
        "Font",
        "Pick...",
        vec![ActionItemModel::new(1, "Sharbh Go", "")],
    );
    combo.open();
    let _ = render_combobox("test-combo-open", &combo, 4, false, &style);
    let _ = render_combobox("test-combo-sealed", &combo, 4, true, &style);

    let seg = SegmentedControlModel::new(
        27,
        "EOL",
        vec![SegmentItem::new(1, "LF"), SegmentItem::new(2, "CRLF")],
    )
    .with_selected(0);
    let _ = render_segmented_control("test-seg", &seg, &style);

    let tip = TooltipPopoverModel::new(28, "Tip", "Body", 0, 0, true);
    let _ = render_tooltip_popover("test-tip-open", &tip, false, &style);
    let _ = render_tooltip_popover("test-tip-sealed", &tip, true, &style);

    let mut kpi = KpiStatCardModel::new(29, "p95", "1.8", ToastSeverity::Pass)
        .with_unit("ms")
        .with_delta_bps(-120);
    kpi.push_sample(2_000);
    let _ = render_kpi_stat_card("test-kpi", &kpi, &style);

    use srx_kit::{
        EmptyStateCardModel, SearchFilterBarModel, SplitDividerModel, StepperWizardModel,
        TabPanelContainerModel, TabPanelPage, WizardOrientation, WizardStep, WizardStepStatus,
    };
    use srx_ui::gpui::widgets::{
        render_empty_state_card, render_search_filter_bar, render_split_divider,
        render_stepper_wizard, render_tab_panel_container,
    };

    let divider = SplitDividerModel::new(30, "Split", SplitTabOrientation::Row, 5_000, 4);
    let _ = render_split_divider("test-divider", &divider, &style);

    let search = SearchFilterBarModel::new(31, "Search", "Query...")
        .with_query("foo")
        .with_matches(1, 3);
    let _ = render_search_filter_bar("test-search", &search, &style);

    let empty = EmptyStateCardModel::new(32, ToastSeverity::Info, "Empty", "Nothing here")
        .with_action("Add");
    let _ = render_empty_state_card("test-empty", &empty, &style);

    let tab_panel = TabPanelContainerModel::new(
        33,
        "Tabs",
        vec![
            TabPanelPage::new(1, "One", vec!["Row 1".to_owned()]),
            TabPanelPage::new(2, "Two", vec!["Row 2".to_owned()]).with_disabled(true),
        ],
    );
    let _ = render_tab_panel_container("test-tab-panel", &tab_panel, 4, &style);

    let wizard = StepperWizardModel::new(
        34,
        "Steps",
        vec![
            WizardStep::new(1, "Scan", "Read").with_status(WizardStepStatus::Completed),
            WizardStep::new(2, "Apply", "Write").with_status(WizardStepStatus::Active),
        ],
    )
    .with_orientation(WizardOrientation::Horizontal);
    let _ = render_stepper_wizard("test-wizard", &wizard, &style);

    use srx_kit::{
        CalendarDate, CalendarGridModel, ColorSwatch, ColorSwatchPickerModel, DrawerEdge,
        DrawerSheetModel, KanbanBoardModel, KanbanCard, KanbanColumn, KanbanPriority, TerminalLine,
        TerminalLineKind, TerminalPaneModel,
    };
    use srx_ui::gpui::widgets::{
        render_calendar_grid, render_color_swatch_picker, render_drawer_sheet, render_kanban_board,
        render_terminal_pane,
    };

    let swatches = ColorSwatchPickerModel::new(
        35,
        "Accent",
        vec![ColorSwatch::new(1, "Amber", 0xFFD4_A017)],
        4,
    )
    .with_selected(0);
    let _ = render_color_swatch_picker("test-swatch", &swatches, &style);

    let calendar = CalendarGridModel::new(36, "Expiry", CalendarDate::new(2026, 12, 29));
    let _ = render_calendar_grid("test-calendar", &calendar, &style);

    let drawer = DrawerSheetModel::new(
        37,
        DrawerEdge::Right,
        "Preview",
        vec!["line".to_owned()],
        240,
        true,
    )
    .with_action("Export");
    let _ = render_drawer_sheet("test-drawer-open", &drawer, 4, false, &style);
    let _ = render_drawer_sheet("test-drawer-sealed", &drawer, 4, true, &style);

    let board = KanbanBoardModel::new(
        38,
        "Queue",
        vec![KanbanColumn::new(
            1,
            "Todo",
            vec![KanbanCard::new(1, "Task", KanbanPriority::P0)],
        )],
    );
    let _ = render_kanban_board("test-kanban", &board, 3, &style);

    let mut term = TerminalPaneModel::new(39, "Output");
    term.push_line(TerminalLine::new(
        1,
        TerminalLineKind::Command,
        "srx doctor",
    ));
    let _ = render_terminal_pane("test-terminal", &term, 4, &style);

    use srx_kit::{
        ChartBar, HotkeyRecorderModel, KeyBinding, MetricBarChartModel, NotificationCenterModel,
        NotificationEntry, RatingControlModel, TimeInputModel, TimeValue,
    };
    use srx_ui::gpui::widgets::{
        render_hotkey_recorder, render_metric_bar_chart, render_notification_center,
        render_rating_control, render_time_input,
    };

    let recorder = HotkeyRecorderModel::new(
        40,
        "Palette",
        Some(KeyBinding::new(true, false, true, false, "P")),
    );
    let _ = render_hotkey_recorder("test-hotkey", &recorder, &style);

    let rating = RatingControlModel::new(41, "Trust", 5, 4);
    let _ = render_rating_control("test-rating", &rating, &style);

    let time = TimeInputModel::new(42, "Cutoff", TimeValue::new(14, 30, 0));
    let _ = render_time_input("test-time", &time, &style);

    let chart = MetricBarChartModel::new(
        43,
        "Latency",
        vec![ChartBar::new(1, "Layout", 420, ToastSeverity::Pass)],
    )
    .with_unit("us");
    let _ = render_metric_bar_chart("test-chart", &chart, 4, &style);

    let mut inbox = NotificationCenterModel::new(44, "Alerts");
    inbox.push(NotificationEntry::new(
        1,
        ToastSeverity::Info,
        "Ready",
        "All checks passed.",
        0,
    ));
    let _ = render_notification_center("test-inbox", &inbox, 4, &style);

    use srx_kit::{
        AvatarBadgeModel, FileDropZoneModel, MarkdownViewerModel, PinCodeInputModel,
        PresenceStatus, SkeletonPlaceholderModel, SkeletonVariant,
    };
    use srx_ui::gpui::widgets::{
        render_avatar_badge, render_file_drop_zone, render_markdown_viewer, render_pin_code_input,
        render_skeleton_placeholder,
    };

    let avatar = AvatarBadgeModel::new(45, "Local Operator", PresenceStatus::Online)
        .with_subtitle("Verified");
    let _ = render_avatar_badge("test-avatar", &avatar, &style);

    let pin = PinCodeInputModel::new(46, "OTP", 6).with_masked(true);
    let _ = render_pin_code_input("test-pin", &pin, &style);

    let skel_on = SkeletonPlaceholderModel::new(47, "Loading", SkeletonVariant::Lines, 3);
    let _ = render_skeleton_placeholder("test-skeleton-on", &skel_on, &style);
    let skel_off =
        SkeletonPlaceholderModel::new(48, "Done", SkeletonVariant::Card, 2).with_active(false);
    let _ = render_skeleton_placeholder("test-skeleton-off", &skel_off, &style);

    let mut drop = FileDropZoneModel::new(49, "Drop").with_allowed_extensions(["json"]);
    assert!(drop.try_add_file(1, "settings.json", 4_096).is_ok());
    let _ = render_file_drop_zone("test-drop", &drop, 4, &style);

    let md = MarkdownViewerModel::new(50, "Brief", "# Heading\n- bullet");
    let _ = render_markdown_viewer("test-md", &md, 4, &style);

    use srx_kit::{
        CollapsibleSectionModel, CommandBarItem, CommandBarModel, MeterGaugeModel, TagInputModel,
        TimelineEvent, TimelineFeedModel,
    };
    use srx_ui::gpui::widgets::{
        render_collapsible_section, render_command_bar, render_meter_gauge, render_tag_input,
        render_timeline_feed,
    };

    let col_open = CollapsibleSectionModel::new(51, "Notes", vec!["line".to_owned()], true);
    let _ = render_collapsible_section("test-col-open", &col_open, &style);
    let col_shut = CollapsibleSectionModel::new(52, "Notes", vec!["line".to_owned()], false);
    let _ = render_collapsible_section("test-col-shut", &col_shut, &style);

    let gauge = MeterGaugeModel::new(53, "VRAM", 0, 100, 62)
        .with_unit("%")
        .with_thresholds(50, 85, 25);
    let _ = render_meter_gauge("test-gauge", &gauge, &style);

    let tags = TagInputModel::new(54, "Tags", vec!["mcp".to_owned()]);
    let _ = render_tag_input("test-tags", &tags, &style);

    let bar = CommandBarModel::new(
        55,
        "Bar",
        vec![
            CommandBarItem::button(1, "A"),
            CommandBarItem::toggle(2, "B", true),
            CommandBarItem::button(3, "C"),
        ],
    );
    let _ = render_command_bar("test-bar", &bar, 2, &style);

    let feed = TimelineFeedModel::new(
        56,
        "Feed",
        vec![TimelineEvent::new(
            1,
            ToastSeverity::Info,
            "12:00",
            "sys",
            "ok",
        )],
    );
    let _ = render_timeline_feed("test-feed", &feed, 4, &style);

    use srx_kit::{
        CopyableCodeChipModel, DualRangeSliderModel, JsonTreeInspectorModel, JsonTreeNode,
        JsonValueKind, LinkButtonModel, LinkTargetKind, TransferItem, TransferListModel,
    };
    use srx_ui::gpui::widgets::{
        render_copyable_code_chip, render_dual_range_slider, render_json_tree_inspector,
        render_link_button, render_transfer_list,
    };

    let chip = CopyableCodeChipModel::new(57, "Token", "tok-1").with_masked(true);
    let _ = render_copyable_code_chip("test-chip", &chip, &style);

    let slider = DualRangeSliderModel::new(58, "Band", 0, 100, 20, 80, 5).with_unit("Lc");
    let _ = render_dual_range_slider("test-slider", &slider, &style);

    let link = LinkButtonModel::new(59, "Docs", "https://sharbh.dev/docs", LinkTargetKind::Docs);
    let _ = render_link_button("test-link", &link, &style);
    let bad_link = LinkButtonModel::new(60, "Bad", "javascript:alert(1)", LinkTargetKind::External);
    let _ = render_link_button("test-link-bad", &bad_link, &style);

    let tree = JsonTreeInspectorModel::new(
        61,
        "Cfg",
        vec![
            JsonTreeNode::container(1, None, 0, "root", JsonValueKind::Object, true),
            JsonTreeNode::leaf(2, Some(0), 1, "k", JsonValueKind::String, "v"),
        ],
    );
    let _ = render_json_tree_inspector("test-json-tree", &tree, 4, &style);

    let shuttle = TransferListModel::new(
        62,
        "Caps",
        vec![TransferItem::new(1, "a")],
        vec![TransferItem::new(2, "b")],
    );
    let _ = render_transfer_list("test-transfer", &shuttle, 4, &style);

    use srx_kit::{
        BentoCard, BentoGridModel, ComparisonMatrixModel, ComparisonRow, CtaBadge, GaugeMetric,
        GaugeTone, IslandCtaCardModel, PipelineFlowDiagramModel, PipelineStage,
        RadialGaugeStripModel,
    };
    use srx_ui::gpui::widgets::{
        render_bento_grid, render_comparison_matrix, render_island_cta_card,
        render_pipeline_flow_diagram, render_radial_gauge_strip,
    };

    let strip = RadialGaugeStripModel::new(
        63,
        "Health",
        vec![GaugeMetric::new(
            1,
            "0 Hz",
            "Idle",
            "OK",
            100,
            GaugeTone::Ok,
        )],
    );
    let _ = render_radial_gauge_strip("test-radial", &strip, &style);

    let bento = BentoGridModel::new(
        64,
        "Bento",
        vec![BentoCard::new(1, 6, "E", "T", "B", GaugeTone::Info).with_foot("F")],
    );
    let _ = render_bento_grid("test-bento", &bento, &style);

    let matrix = ComparisonMatrixModel::new(
        65,
        "Cmp",
        "A",
        "B",
        vec![ComparisonRow::new(
            1,
            "M",
            "1",
            20,
            "0",
            100,
            "-1",
            GaugeTone::Ok,
        )],
    )
    .with_evidence("E", "Body");
    let _ = render_comparison_matrix("test-matrix", &matrix, &style);

    let cta = IslandCtaCardModel::new(66, "Ey", "Ti", "Bo", "Go", "https://sharbh.dev")
        .with_secondary("Sec", "#top")
        .with_badges(vec![CtaBadge::new("Apache-2.0", GaugeTone::Ok)]);
    let _ = render_island_cta_card("test-cta", &cta, &style);

    let flow = PipelineFlowDiagramModel::new(
        67,
        "Pipe",
        vec![PipelineStage::new(1, "01", "In", "Key", GaugeTone::Accent)],
    );
    let _ = render_pipeline_flow_diagram("test-pipe", &flow, &style);

    // Hardening smoke checks (75accd6c, cccd729b): disabled-focused, blocked secondary, live scrub.
    let mut chip_dis = CopyableCodeChipModel::new(68, "Dis", "tok").with_disabled(true);
    chip_dis.set_focused(true);
    let _ = render_copyable_code_chip("test-chip-dis", &chip_dis, &style);

    let mut slider_dis =
        DualRangeSliderModel::new(69, "Dis", 0, 100, 10, 50, 5).with_disabled(true);
    slider_dis.set_focused(true);
    let _ = render_dual_range_slider("test-slider-dis", &slider_dis, &style);

    let mut link_dis =
        LinkButtonModel::new(70, "Dis", "/ok", LinkTargetKind::Internal).with_disabled(true);
    link_dis.set_focused(true);
    let _ = render_link_button("test-link-dis", &link_dis, &style);

    let mut shuttle_dis =
        TransferListModel::new(71, "Dis", vec![TransferItem::new(1, "a")], Vec::new())
            .with_disabled(true);
    shuttle_dis.set_focused(true);
    let _ = render_transfer_list("test-transfer-dis", &shuttle_dis, 4, &style);

    let cta_blocked_sec = IslandCtaCardModel::new(72, "Ey", "Ti", "Bo", "Go", "/ok")
        .with_secondary("Bad", "/\\evil.example");
    let _ = render_island_cta_card("test-cta-blocked-sec", &cta_blocked_sec, &style);

    let mut area = TextAreaModel::new(73, "Live", "Type");
    for ch in "hello".chars() {
        assert!(area.insert_char(ch));
    }
    let _ = render_text_area("test-textarea-live", &area, 4, &style);
}
