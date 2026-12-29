//! Persistent interactive Prangri catalog widget state for live Settings (`Wave 4–5`).

/// Additional persistent `srx-kit` catalog widget models hosted inside [`super::PrangriSettingsWidgets`].
#[derive(Clone, Debug)]
pub struct PrangriSettingsWidgetsExtra {
    pub editor_feature_bento: srx_kit::BentoGridModel,
    pub agent_policy_brief: srx_kit::MarkdownViewerModel,
    pub agent_island_cta: srx_kit::IslandCtaCardModel,
    pub pairing_verify_code: srx_kit::PinCodeInputModel,
    pub plugin_quick_menu: srx_kit::ContextMenuModel,
    pub plugin_capability_tags: srx_kit::TagInputModel,
    pub keybindings_search_bar: srx_kit::SearchFilterBarModel,
    pub keybindings_hotkey_recorder: srx_kit::HotkeyRecorderModel,
    pub keybindings_dispatch_flow: srx_kit::PipelineFlowDiagramModel,
    pub trust_posture_banner: srx_kit::AlertBannerModel,
    pub vscode_drop_zone: srx_kit::FileDropZoneModel,
    pub diagnostics_log_stream: srx_kit::LogStreamViewerModel,
    pub diagnostics_properties: srx_kit::PropertyInspectorModel,
    pub diagnostics_probe_terminal: srx_kit::TerminalPaneModel,
    pub report_incident_notes: srx_kit::TextAreaModel,
    pub report_audit_timeline: srx_kit::TimelineFeedModel,
}

impl Default for PrangriSettingsWidgetsExtra {
    fn default() -> Self {
        let mut vscode_drop_zone = srx_kit::FileDropZoneModel::new(46, "VS Code Config Drop")
            .with_allowed_extensions(["json"]);
        let _ = vscode_drop_zone.try_add_file(1, "settings.json", 4_096);

        let mut diagnostics_probe_terminal = srx_kit::TerminalPaneModel::new(37, "Probe Output");
        diagnostics_probe_terminal.push_line(srx_kit::TerminalLine::new(
            1,
            srx_kit::TerminalLineKind::Command,
            "srx doctor",
        ));
        diagnostics_probe_terminal.push_line(srx_kit::TerminalLine::new(
            2,
            srx_kit::TerminalLineKind::Output,
            "sandbox ok · zero network egress",
        ));
        diagnostics_probe_terminal.push_line(srx_kit::TerminalLine::new(
            3,
            srx_kit::TerminalLineKind::Output,
            "all probes healthy",
        ));

        Self {
            editor_feature_bento: srx_kit::BentoGridModel::new(
                59,
                "Editor Architecture",
                vec![
                    srx_kit::BentoCard::new(
                        1,
                        6,
                        "Zero-JS",
                        "Pure Rust Core",
                        "0 unsafe blocks in srx-kit.",
                        srx_kit::GaugeTone::Ok,
                    )
                    .with_foot("78/78 parity"),
                    srx_kit::BentoCard::new(
                        2,
                        6,
                        "Isolated",
                        "Clean-Room Models",
                        "Zero Cargo edges into ./prangri/.",
                        srx_kit::GaugeTone::Info,
                    )
                    .with_foot("K-INV-15"),
                ],
            ),
            agent_policy_brief: srx_kit::MarkdownViewerModel::new(
                47,
                "Agent Policy Brief",
                "# Local Execution\n- Tools stay sandboxed.\n> Approvals stay explicit.",
            ),
            agent_island_cta: srx_kit::IslandCtaCardModel::new(
                61,
                "Sharbh Trinity",
                "Review Agent Autonomy Policy",
                "All destructive actions stay behind explicit approval gates.",
                "Open Trust Docs",
                "https://sharbh.dev/docs/trust",
            )
            .with_secondary("View Report", "#report")
            .with_badges(vec![
                srx_kit::CtaBadge::new("Apache-2.0", srx_kit::GaugeTone::Ok),
                srx_kit::CtaBadge::new("DCO 1.1", srx_kit::GaugeTone::Accent),
            ]),
            pairing_verify_code: srx_kit::PinCodeInputModel::new(44, "Pairing Verify Code", 6)
                .with_masked(true),
            plugin_quick_menu: srx_kit::ContextMenuModel::new(
                16,
                "Plugin Quick Actions",
                vec![
                    srx_kit::MenuItem::action(1, "Reload Manifest").with_shortcut("Ctrl+R"),
                    srx_kit::MenuItem::action(2, "Inspect Tools"),
                    srx_kit::MenuItem::separator(3),
                    srx_kit::MenuItem::action(4, "Disable Plugin"),
                ],
                0,
                0,
                true,
            ),
            plugin_capability_tags: srx_kit::TagInputModel::new(
                50,
                "Capability Tags",
                vec!["mcp".to_owned(), "sandbox".to_owned()],
            ),
            keybindings_search_bar: srx_kit::SearchFilterBarModel::new(
                30,
                "Keymap Search",
                "Search bindings...",
            ),
            keybindings_hotkey_recorder: srx_kit::HotkeyRecorderModel::new(
                38,
                "Quick Palette Chord",
                Some(srx_kit::KeyBinding::new(true, false, true, false, "P")),
            ),
            keybindings_dispatch_flow: srx_kit::PipelineFlowDiagramModel::new(
                62,
                "Dispatch Pipeline",
                vec![
                    srx_kit::PipelineStage::new(
                        1,
                        "01",
                        "Key Event",
                        "Raw chord",
                        srx_kit::GaugeTone::Info,
                    ),
                    srx_kit::PipelineStage::new(
                        2,
                        "02",
                        "Resolver",
                        "Context match",
                        srx_kit::GaugeTone::Accent,
                    ),
                    srx_kit::PipelineStage::new(
                        3,
                        "03",
                        "Action",
                        "Safe dispatch",
                        srx_kit::GaugeTone::Ok,
                    ),
                ],
            ),
            trust_posture_banner: srx_kit::AlertBannerModel::new(
                21,
                srx_kit::ToastSeverity::Info,
                "Workspace Trust",
                "Untrusted repos restrict tool execution.",
            )
            .with_action_label("Audit")
            .with_dismissible(true),
            vscode_drop_zone,
            diagnostics_log_stream: srx_kit::LogStreamViewerModel::new(
                17,
                "Runtime Diagnostics Log",
            ),
            diagnostics_properties: srx_kit::PropertyInspectorModel::new(
                22,
                "Runtime Properties",
                vec![
                    srx_kit::PropertyEntry::new(1, "UI", "theme", "SharbhDark")
                        .with_read_only(true),
                    srx_kit::PropertyEntry::new(2, "UI", "font", "SharbhGo").with_read_only(true),
                    srx_kit::PropertyEntry::new(3, "Mesh", "peers", "0").with_read_only(true),
                ],
            ),
            diagnostics_probe_terminal,
            report_incident_notes: srx_kit::TextAreaModel::new(
                28,
                "Incident Notes",
                "Describe diagnostic findings...",
            ),
            report_audit_timeline: srx_kit::TimelineFeedModel::new(
                52,
                "Audit Timeline",
                vec![
                    srx_kit::TimelineEvent::new(
                        1,
                        srx_kit::ToastSeverity::Pass,
                        "12:00",
                        "gate",
                        "K-INV-15 wall check passed.",
                    ),
                    srx_kit::TimelineEvent::new(
                        2,
                        srx_kit::ToastSeverity::Info,
                        "12:01",
                        "ui",
                        "68/68 catalog parity active.",
                    ),
                ],
            ),
        }
    }
}

impl PrangriSettingsWidgetsExtra {
    /// Toggles the active CTA slot on the Agent policy card (`0 <-> 1`).
    pub fn toggle_agent_cta_action(&mut self) -> usize {
        let next = usize::from(self.agent_island_cta.active_action() == 0);
        self.agent_island_cta.set_active_action(next);
        self.agent_island_cta.active_action()
    }

    /// Moves focus to the next interactive item in the Plugin quick-actions menu.
    pub fn step_plugin_quick_menu(&mut self) -> Option<usize> {
        self.plugin_quick_menu.move_next()
    }

    /// Toggles the `"audit"` capability tag unless kiosk mode is active.
    pub fn cycle_plugin_capability_tag(&mut self, kiosk: bool) -> bool {
        if kiosk {
            return false;
        }
        if self
            .plugin_capability_tags
            .tags()
            .iter()
            .any(|t| t == "audit")
        {
            self.plugin_capability_tags.remove_last()
        } else {
            self.plugin_capability_tags.try_push_tag("audit")
        }
    }

    /// Toggles case sensitivity on the Keybindings search filter bar.
    pub fn toggle_keybindings_search_case(&mut self) -> bool {
        self.keybindings_search_bar.toggle_case_sensitive()
    }

    /// Toggles hotkey recording state unless kiosk mode is active.
    pub fn toggle_hotkey_recording(&mut self, kiosk: bool) -> bool {
        if kiosk {
            return false;
        }
        if self.keybindings_hotkey_recorder.is_recording() {
            self.keybindings_hotkey_recorder.cancel_recording()
        } else {
            self.keybindings_hotkey_recorder.begin_recording()
        }
    }

    /// Advances the active stage in the Keybindings dispatch pipeline diagram.
    pub fn advance_dispatch_flow(&mut self) -> usize {
        if !self.keybindings_dispatch_flow.move_active(1) {
            let _ = self.keybindings_dispatch_flow.move_active(-2);
        }
        self.keybindings_dispatch_flow.active_index()
    }

    /// Dismisses or reopens the Workspace Trust alert banner.
    pub fn toggle_trust_posture_banner(&mut self) -> bool {
        if !self.trust_posture_banner.is_dismissed() {
            let _ = self.trust_posture_banner.dismiss();
        } else {
            self.trust_posture_banner.reopen();
        }
        self.trust_posture_banner.is_dismissed()
    }

    /// Toggles tail-following on the Diagnostics log stream viewer.
    pub fn toggle_diagnostics_log_follow(&mut self) -> bool {
        let next = !self.diagnostics_log_stream.follow_tail();
        self.diagnostics_log_stream.set_follow_tail(next);
        next
    }

    /// Steps the active card in the Editor architecture bento grid.
    pub fn step_editor_bento(&mut self) -> usize {
        if !self.editor_feature_bento.move_active(1) {
            let _ = self.editor_feature_bento.move_active(-1);
        }
        self.editor_feature_bento.active_index()
    }

    /// Scrolls the Agent policy brief markdown viewer between top and next line.
    pub fn scroll_agent_policy_brief(&mut self) -> usize {
        if self.agent_policy_brief.scroll_row() == 0 {
            self.agent_policy_brief.scroll_by(1, 2)
        } else {
            self.agent_policy_brief.scroll_by(-1, 2)
        }
    }

    /// Appends one digit or clears the Pairing verify code unless kiosk mode is active.
    pub fn step_pairing_pin_digit(&mut self, kiosk: bool) -> bool {
        if kiosk {
            return false;
        }
        if self.pairing_verify_code.is_complete() {
            self.pairing_verify_code.clear();
            true
        } else {
            let ch = char::from(b'1' + (self.pairing_verify_code.filled_count() as u8 % 9));
            self.pairing_verify_code.push_char(ch)
        }
    }

    /// Adds or removes the sample `keybindings.json` drop entry unless kiosk mode is active.
    pub fn toggle_vscode_drop_sample(&mut self, kiosk: bool) -> bool {
        if kiosk {
            return false;
        }
        if self.vscode_drop_zone.files().len() < 2 {
            self.vscode_drop_zone
                .try_add_file(2, "keybindings.json", 2_048)
                .is_ok()
        } else {
            let _ = self.vscode_drop_zone.move_active(1);
            self.vscode_drop_zone.remove_active()
        }
    }

    /// Moves focus to the next row in the Diagnostics property inspector.
    pub fn step_diagnostics_property(&mut self) -> Option<usize> {
        self.diagnostics_properties.move_next()
    }

    /// Toggles tail-following on the Diagnostics probe terminal pane.
    pub fn toggle_probe_terminal_follow(&mut self) -> bool {
        let next = !self.diagnostics_probe_terminal.follow_tail();
        self.diagnostics_probe_terminal.set_follow_tail(next);
        next
    }

    /// Toggles the verified bundle stamp inside the Report incident notes unless kiosk mode is active.
    pub fn toggle_report_note_stamp(&mut self, kiosk: bool) -> bool {
        if kiosk {
            return false;
        }
        if self.report_incident_notes.text().is_empty() {
            self.report_incident_notes
                .set_text("Verified offline diagnostics bundle.");
        } else {
            self.report_incident_notes.set_text("");
        }
        true
    }

    /// Steps the active event in the Report audit timeline feed.
    pub fn step_audit_timeline(&mut self) -> usize {
        if !self.report_audit_timeline.move_active(1) {
            let _ = self.report_audit_timeline.move_active(-1);
        }
        self.report_audit_timeline.active_index()
    }
}
