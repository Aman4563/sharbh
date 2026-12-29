//! Persistent interactive Prangri catalog widget state for live Settings (`Wave 1–4`).

/// Persistent `srx-kit` catalog widget models hosted inside [`super::DesktopSettingsDeskState`].
#[derive(Clone, Debug)]
pub struct PrangriSettingsWidgets {
    pub agent_task_board: srx_kit::KanbanBoardModel,
    pub editor_command_bar: srx_kit::CommandBarModel,
    pub editor_font_stepper: srx_kit::NumericStepperModel,
    pub editor_eol_mode: srx_kit::SegmentedControlModel,
    pub scrim_range: srx_kit::RangeSliderModel,
    pub font_preset_combo: srx_kit::ComboboxModel,
    pub accent_swatches: srx_kit::ColorSwatchPickerModel,
    pub token_notes: srx_kit::CollapsibleSectionModel,
    pub contrast_band: srx_kit::DualRangeSliderModel,
    pub pairing_expiry_date: srx_kit::CalendarGridModel,
    pub pairing_cutoff_time: srx_kit::TimeInputModel,
    pub pairing_token: srx_kit::CopyableCodeChipModel,
    pub plugin_capabilities: srx_kit::ChipGroupModel,
    pub publisher_trust_rating: srx_kit::RatingControlModel,
    pub capability_shuttle: srx_kit::TransferListModel,
    pub trust_posture_radio: srx_kit::RadioGroupModel,
    pub trust_policy_tabs: srx_kit::TabPanelContainerModel,
    pub import_vscode_wizard: srx_kit::StepperWizardModel,
    pub vscode_json_tree: srx_kit::JsonTreeInspectorModel,
    pub diagnostics_pages: srx_kit::PaginationBarModel,
    pub report_export_drawer: srx_kit::DrawerSheetModel,
    pub report_alerts_inbox: srx_kit::NotificationCenterModel,
    pub runtime_matrix: srx_kit::ComparisonMatrixModel,
    pub extra: super::PrangriSettingsWidgetsExtra,
}

impl Default for PrangriSettingsWidgets {
    fn default() -> Self {
        let mut font_preset_combo = srx_kit::ComboboxModel::new(
            25,
            "Font Preset",
            "Search fonts...",
            vec![
                srx_kit::ActionItemModel::new(1, "Sharbh Go", "BSD-3"),
                srx_kit::ActionItemModel::new(2, "JetBrains Mono", "OFL"),
                srx_kit::ActionItemModel::new(3, "System Mono", "OS"),
            ],
        )
        .with_selected(0);
        font_preset_combo.open();

        let mut report_alerts_inbox = srx_kit::NotificationCenterModel::new(42, "System Alerts");
        report_alerts_inbox.push(srx_kit::NotificationEntry::new(
            1,
            srx_kit::ToastSeverity::Pass,
            "Bundle Ready",
            "Redacted report archive verified.",
            10,
        ));
        report_alerts_inbox.push(
            srx_kit::NotificationEntry::new(
                2,
                srx_kit::ToastSeverity::Info,
                "Local Only",
                "Zero telemetry leaves this device.",
                20,
            )
            .with_read(true),
        );

        Self {
            agent_task_board: srx_kit::KanbanBoardModel::new(
                36,
                "Agent Queue",
                vec![
                    srx_kit::KanbanColumn::new(
                        1,
                        "Queued",
                        vec![srx_kit::KanbanCard::new(
                            1,
                            "Review plan",
                            srx_kit::KanbanPriority::P1,
                        )],
                    ),
                    srx_kit::KanbanColumn::new(
                        2,
                        "Running",
                        vec![srx_kit::KanbanCard::new(
                            2,
                            "Audit diff",
                            srx_kit::KanbanPriority::P0,
                        )],
                    ),
                    srx_kit::KanbanColumn::new(
                        3,
                        "Verified",
                        vec![srx_kit::KanbanCard::new(
                            3,
                            "Policy check",
                            srx_kit::KanbanPriority::P2,
                        )],
                    ),
                ],
            ),
            editor_command_bar: srx_kit::CommandBarModel::new(
                48,
                "Editor Quick Actions",
                vec![
                    srx_kit::CommandBarItem::button(1, "Format").with_shortcut("Cmd+S"),
                    srx_kit::CommandBarItem::toggle(2, "Wrap", true),
                    srx_kit::CommandBarItem::separator(3),
                    srx_kit::CommandBarItem::button(4, "Save"),
                    srx_kit::CommandBarItem::button(5, "Publish").with_disabled(true),
                ],
            ),
            editor_font_stepper: srx_kit::NumericStepperModel::new(
                14,
                "Editor Font Size",
                10,
                28,
                1,
                14,
            )
            .with_unit("px"),
            editor_eol_mode: srx_kit::SegmentedControlModel::new(
                24,
                "Line Endings",
                vec![
                    srx_kit::SegmentItem::new(1, "LF"),
                    srx_kit::SegmentItem::new(2, "CRLF"),
                    srx_kit::SegmentItem::new(3, "Auto"),
                ],
            )
            .with_selected(0),
            scrim_range: srx_kit::RangeSliderModel::range(
                19,
                "Backdrop Scrim Range",
                10,
                100,
                5,
                45,
                85,
            )
            .with_unit("%"),
            font_preset_combo,
            accent_swatches: srx_kit::ColorSwatchPickerModel::new(
                33,
                "Accent Swatches",
                vec![
                    srx_kit::ColorSwatch::new(1, "Amber", 0xFFD4_A017),
                    srx_kit::ColorSwatch::new(2, "Saffron", 0xFFE6_7E22),
                    srx_kit::ColorSwatch::new(3, "Teal", 0xFF1F_A6A0),
                    srx_kit::ColorSwatch::new(4, "Slate", 0xFF64_748B),
                ],
                4,
            )
            .with_selected(0),
            token_notes: srx_kit::CollapsibleSectionModel::new(
                49,
                "Token Notes",
                vec![
                    "Tokens stay synchronized with brand/tokens.toml.".to_owned(),
                    "WCAG contrast floors remain enforced offline.".to_owned(),
                ],
                true,
            ),
            contrast_band: srx_kit::DualRangeSliderModel::new(
                54,
                "Contrast Band",
                0,
                100,
                45,
                90,
                5,
            )
            .with_unit("Lc"),
            pairing_expiry_date: srx_kit::CalendarGridModel::new(
                34,
                "Pairing Key Expiry",
                srx_kit::CalendarDate::new(2026, 12, 29),
            ),
            pairing_cutoff_time: srx_kit::TimeInputModel::new(
                40,
                "Pairing Window Cutoff",
                srx_kit::TimeValue::new(14, 30, 0),
            ),
            pairing_token: srx_kit::CopyableCodeChipModel::new(
                53,
                "Pairing Token",
                "srx-pair-9f4a21",
            )
            .with_masked(true),
            plugin_capabilities: srx_kit::ChipGroupModel::new(
                15,
                "Plugin Capabilities",
                vec![
                    srx_kit::ChipItem::new(1, "MCP").with_selected(true),
                    srx_kit::ChipItem::new(2, "Tools").with_selected(true),
                    srx_kit::ChipItem::new(3, "Hooks"),
                    srx_kit::ChipItem::new(4, "LSP"),
                ],
                true,
            ),
            publisher_trust_rating: srx_kit::RatingControlModel::new(
                39,
                "Publisher Trust Score",
                5,
                4,
            ),
            capability_shuttle: srx_kit::TransferListModel::new(
                57,
                "Capability Shuttle",
                vec![
                    srx_kit::TransferItem::new(1, "fs.write"),
                    srx_kit::TransferItem::new(2, "net.local"),
                ],
                vec![srx_kit::TransferItem::new(3, "fs.read")],
            ),
            trust_posture_radio: srx_kit::RadioGroupModel::new(
                20,
                "Trust Posture",
                vec![
                    srx_kit::RadioOption::new(1, "Strict"),
                    srx_kit::RadioOption::new(2, "Balanced"),
                    srx_kit::RadioOption::new(3, "Permissive"),
                ],
                srx_kit::RadioOrientation::Horizontal,
            )
            .with_selected(1),
            trust_policy_tabs: srx_kit::TabPanelContainerModel::new(
                31,
                "Trust & Policy Views",
                vec![
                    srx_kit::TabPanelPage::new(
                        1,
                        "Trust Posture",
                        vec!["Workspace trust enforced.".to_owned()],
                    ),
                    srx_kit::TabPanelPage::new(
                        2,
                        "Policy Rules",
                        vec!["Untrusted repos deny destructive tool calls.".to_owned()],
                    ),
                    srx_kit::TabPanelPage::new(
                        3,
                        "Audit Trail",
                        vec!["Decision receipts remain local and signed.".to_owned()],
                    ),
                ],
            ),
            import_vscode_wizard: srx_kit::StepperWizardModel::new(
                32,
                "Passive Import Steps",
                vec![
                    srx_kit::WizardStep::new(
                        1,
                        "Scan .vscode",
                        "Reads settings.json and keybindings.json without auto-run.",
                    )
                    .with_status(srx_kit::WizardStepStatus::Completed),
                    srx_kit::WizardStep::new(
                        2,
                        "Review Blocked Keys",
                        "Security-sensitive keys remain blocked until reviewed.",
                    )
                    .with_status(srx_kit::WizardStepStatus::Active),
                    srx_kit::WizardStep::new(
                        3,
                        "Apply Safe Settings",
                        "Commits approved safe preferences to local profile.",
                    ),
                ],
            ),
            vscode_json_tree: srx_kit::JsonTreeInspectorModel::new(
                56,
                "Imported Settings Preview",
                vec![
                    srx_kit::JsonTreeNode::container(
                        1,
                        None,
                        0,
                        "editor",
                        srx_kit::JsonValueKind::Object,
                        true,
                    ),
                    srx_kit::JsonTreeNode::leaf(
                        2,
                        Some(0),
                        1,
                        "tabSize",
                        srx_kit::JsonValueKind::Number,
                        "4",
                    ),
                    srx_kit::JsonTreeNode::leaf(
                        3,
                        Some(0),
                        1,
                        "wordWrap",
                        srx_kit::JsonValueKind::String,
                        "on",
                    ),
                ],
            ),
            diagnostics_pages: srx_kit::PaginationBarModel::new(23, "Diagnostics Pages", 1, 5),
            report_export_drawer: srx_kit::DrawerSheetModel::new(
                35,
                srx_kit::DrawerEdge::Right,
                "Export Preview",
                vec![
                    "Redacted diagnostics bundle ready.".to_owned(),
                    "Secrets and tokens stripped before archive.".to_owned(),
                ],
                260,
                true,
            )
            .with_action("Download Bundle"),
            report_alerts_inbox,
            runtime_matrix: srx_kit::ComparisonMatrixModel::new(
                60,
                "Runtime Comparison",
                "WebView",
                "Prangri",
                vec![srx_kit::ComparisonRow::new(
                    1,
                    "Idle Rate",
                    "60 Hz",
                    25,
                    "0 Hz",
                    100,
                    "-100%",
                    srx_kit::GaugeTone::Ok,
                )],
            )
            .with_evidence("Evidence", "Dormant idle emits zero Band 2 ops."),
            extra: super::PrangriSettingsWidgetsExtra::default(),
        }
    }
}

impl PrangriSettingsWidgets {
    /// Toggles the Appearance token notes disclosure section.
    pub fn toggle_token_notes(&mut self) -> bool {
        self.token_notes.toggle()
    }

    /// Steps the active contrast-band thumb forward, flipping thumb at its bound.
    pub fn step_contrast_band(&mut self) -> bool {
        if self.contrast_band.step_active(true) {
            return true;
        }
        let next_thumb = match self.contrast_band.active_thumb() {
            srx_kit::RangeThumb::Low => srx_kit::RangeThumb::High,
            srx_kit::RangeThumb::High => srx_kit::RangeThumb::Low,
        };
        self.contrast_band.set_active_thumb(next_thumb);
        self.contrast_band.step_active(true)
    }

    /// Reveals and marks the pairing token copied unless TV kiosk mode is active.
    pub fn activate_pairing_token(&mut self, kiosk: bool) -> bool {
        if kiosk {
            return false;
        }
        self.pairing_token.toggle_reveal();
        self.pairing_token.mark_copied()
    }

    /// Shuttles the active capability item to the opposite column unless kiosk mode is active.
    pub fn shuttle_next_capability(&mut self, kiosk: bool) -> Option<u64> {
        if kiosk {
            return None;
        }
        let active_empty = match self.capability_shuttle.active_side() {
            srx_kit::TransferSide::Available => self.capability_shuttle.available().is_empty(),
            srx_kit::TransferSide::Selected => self.capability_shuttle.selected().is_empty(),
        };
        if active_empty {
            let other = match self.capability_shuttle.active_side() {
                srx_kit::TransferSide::Available => srx_kit::TransferSide::Selected,
                srx_kit::TransferSide::Selected => srx_kit::TransferSide::Available,
            };
            self.capability_shuttle.set_active_side(other);
        }
        self.capability_shuttle.transfer_active()
    }

    /// Toggles expansion of the active JSON preview container node.
    pub fn toggle_vscode_json_root(&mut self) -> bool {
        self.vscode_json_tree.toggle_active()
    }

    /// Cycles the runtime comparison mode (`Split -> Baseline -> Native -> Split`) and evidence.
    pub fn cycle_runtime_matrix(&mut self) {
        let next = match self.runtime_matrix.mode() {
            srx_kit::ComparisonMode::Split => srx_kit::ComparisonMode::Baseline,
            srx_kit::ComparisonMode::Baseline => srx_kit::ComparisonMode::Native,
            srx_kit::ComparisonMode::Native => srx_kit::ComparisonMode::Split,
        };
        self.runtime_matrix.set_mode(next);
        let _ = self.runtime_matrix.toggle_evidence();
    }

    /// Activates the currently selected item in the Editor quick-actions command bar.
    pub fn activate_editor_command(&mut self) -> Option<u64> {
        self.editor_command_bar.activate_active()
    }

    /// Steps the Editor font size upward, wrapping to its minimum at the upper bound.
    pub fn step_editor_font_size(&mut self) -> i64 {
        if !self.editor_font_stepper.step_up() {
            let _ = self.editor_font_stepper.set_min();
        }
        self.editor_font_stepper.value()
    }

    /// Cycles the Editor line-ending segmented control forward.
    pub fn cycle_editor_eol_mode(&mut self) -> Option<usize> {
        let next = self.editor_eol_mode.move_next()?;
        self.editor_eol_mode.select_index(next).then_some(next)
    }

    /// Cycles the active Appearance accent swatch forward, wrapping to index `0`.
    pub fn cycle_accent_swatch(&mut self) -> Option<usize> {
        if self.accent_swatches.move_horizontal(true) {
            self.accent_swatches.select_active()
        } else {
            let _ = self.accent_swatches.select_index(0);
            self.accent_swatches.selected_index()
        }
    }

    /// Steps the active Pairing cutoff time segment forward unless kiosk mode is active.
    pub fn step_pairing_cutoff_time(&mut self, kiosk: bool) -> bool {
        if kiosk {
            return false;
        }
        self.pairing_cutoff_time.step_segment(1)
    }

    /// Cycles the Plugins publisher trust rating unless kiosk mode is active.
    pub fn cycle_publisher_trust_rating(&mut self, kiosk: bool) -> bool {
        if kiosk {
            return false;
        }
        if !self.publisher_trust_rating.step(1) {
            self.publisher_trust_rating.jump_min()
        } else {
            true
        }
    }

    /// Cycles the Profiles & Trust posture radio group unless kiosk mode is active.
    pub fn cycle_trust_posture(&mut self, kiosk: bool) -> Option<usize> {
        if kiosk {
            return None;
        }
        let _ = self.trust_posture_radio.move_next()?;
        self.trust_posture_radio.select_active()
    }

    /// Steps cyclically to the next enabled Trust & Policy tab page.
    pub fn cycle_trust_policy_tab(&mut self) -> bool {
        self.trust_policy_tabs.step_next()
    }

    /// Advances the Diagnostics pagination bar, wrapping back to page `1`.
    pub fn advance_diagnostics_page(&mut self) -> u32 {
        if !self.diagnostics_pages.next_page() {
            let _ = self.diagnostics_pages.first_page();
        }
        self.diagnostics_pages.current_page()
    }

    /// Moves the active Agent queue card one column forward, or back at the right edge.
    pub fn advance_agent_board_card(&mut self) -> bool {
        if self.agent_task_board.move_active_card(1) {
            true
        } else {
            self.agent_task_board.move_active_card(-1)
        }
    }

    /// Steps the active backdrop-scrim slider thumb upward, flipping thumb at its bound.
    pub fn step_scrim_range(&mut self) -> bool {
        if self.scrim_range.step_up() {
            return true;
        }
        self.scrim_range.toggle_active_thumb();
        self.scrim_range.step_up()
    }

    /// Advances and commits the next font preset while keeping the combobox open.
    pub fn cycle_font_preset(&mut self) -> Option<usize> {
        let _ = self.font_preset_combo.move_next();
        let picked = self.font_preset_combo.commit_active();
        self.font_preset_combo.open();
        picked
    }

    /// Steps the Pairing key expiry date forward by one day unless kiosk mode is active.
    pub fn step_pairing_expiry_day(&mut self, kiosk: bool) -> bool {
        if kiosk {
            return false;
        }
        let moved = self.pairing_expiry_date.move_days(1);
        moved && self.pairing_expiry_date.commit_focused()
    }

    /// Toggles the active Plugin capability chip and advances focus unless kiosk mode is active.
    pub fn toggle_next_plugin_capability(&mut self, kiosk: bool) -> Option<usize> {
        if kiosk {
            return None;
        }
        let toggled = self.plugin_capabilities.toggle_active();
        let _ = self.plugin_capabilities.move_next();
        toggled
    }

    /// Advances the VS Code passive import wizard, or retreats at the final step.
    pub fn advance_import_wizard(&mut self) -> bool {
        if self.import_vscode_wizard.advance() {
            true
        } else {
            self.import_vscode_wizard.retreat()
        }
    }

    /// Toggles visibility of the Report export preview drawer.
    pub fn toggle_report_export_drawer(&mut self) -> bool {
        let next = !self.report_export_drawer.is_open();
        self.report_export_drawer.set_open(next);
        next
    }

    /// Cycles the Report alerts inbox between unread-only filter and marking all entries read.
    pub fn cycle_report_alerts_filter(&mut self) -> bool {
        if !self.report_alerts_inbox.unread_only() {
            self.report_alerts_inbox.set_unread_only(true);
            true
        } else {
            self.report_alerts_inbox.mark_all_read();
            self.report_alerts_inbox.set_unread_only(false);
            false
        }
    }
}
