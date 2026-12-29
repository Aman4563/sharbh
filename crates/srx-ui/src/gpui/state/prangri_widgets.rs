//! Persistent interactive Prangri catalog widget state for live Settings (`Wave 1–2`).

/// Persistent `srx-kit` catalog widget models hosted inside [`super::DesktopSettingsDeskState`].
#[derive(Clone, Debug)]
pub struct PrangriSettingsWidgets {
    pub editor_command_bar: srx_kit::CommandBarModel,
    pub editor_font_stepper: srx_kit::NumericStepperModel,
    pub editor_eol_mode: srx_kit::SegmentedControlModel,
    pub accent_swatches: srx_kit::ColorSwatchPickerModel,
    pub token_notes: srx_kit::CollapsibleSectionModel,
    pub contrast_band: srx_kit::DualRangeSliderModel,
    pub pairing_cutoff_time: srx_kit::TimeInputModel,
    pub pairing_token: srx_kit::CopyableCodeChipModel,
    pub publisher_trust_rating: srx_kit::RatingControlModel,
    pub capability_shuttle: srx_kit::TransferListModel,
    pub trust_posture_radio: srx_kit::RadioGroupModel,
    pub trust_policy_tabs: srx_kit::TabPanelContainerModel,
    pub vscode_json_tree: srx_kit::JsonTreeInspectorModel,
    pub diagnostics_pages: srx_kit::PaginationBarModel,
    pub runtime_matrix: srx_kit::ComparisonMatrixModel,
}

impl Default for PrangriSettingsWidgets {
    fn default() -> Self {
        Self {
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
}
