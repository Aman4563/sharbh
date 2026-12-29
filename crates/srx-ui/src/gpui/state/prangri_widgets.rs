//! Persistent interactive Prangri catalog widget state for live Settings (`Wave 1`).

/// Persistent `srx-kit` catalog widget models hosted inside [`super::DesktopSettingsDeskState`].
#[derive(Clone, Debug)]
pub struct PrangriSettingsWidgets {
    pub editor_command_bar: srx_kit::CommandBarModel,
    pub token_notes: srx_kit::CollapsibleSectionModel,
    pub contrast_band: srx_kit::DualRangeSliderModel,
    pub pairing_token: srx_kit::CopyableCodeChipModel,
    pub capability_shuttle: srx_kit::TransferListModel,
    pub vscode_json_tree: srx_kit::JsonTreeInspectorModel,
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
            pairing_token: srx_kit::CopyableCodeChipModel::new(
                53,
                "Pairing Token",
                "srx-pair-9f4a21",
            )
            .with_masked(true),
            capability_shuttle: srx_kit::TransferListModel::new(
                57,
                "Capability Shuttle",
                vec![
                    srx_kit::TransferItem::new(1, "fs.write"),
                    srx_kit::TransferItem::new(2, "net.local"),
                ],
                vec![srx_kit::TransferItem::new(3, "fs.read")],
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
}
