//! Persistent interactive Prangri catalog widget state for live Settings (`Wave 4`).

/// Additional persistent `srx-kit` catalog widget models hosted inside [`super::PrangriSettingsWidgets`].
#[derive(Clone, Debug)]
pub struct PrangriSettingsWidgetsExtra {
    pub agent_island_cta: srx_kit::IslandCtaCardModel,
    pub plugin_quick_menu: srx_kit::ContextMenuModel,
    pub plugin_capability_tags: srx_kit::TagInputModel,
    pub keybindings_search_bar: srx_kit::SearchFilterBarModel,
    pub keybindings_hotkey_recorder: srx_kit::HotkeyRecorderModel,
    pub keybindings_dispatch_flow: srx_kit::PipelineFlowDiagramModel,
    pub trust_posture_banner: srx_kit::AlertBannerModel,
    pub diagnostics_log_stream: srx_kit::LogStreamViewerModel,
}

impl Default for PrangriSettingsWidgetsExtra {
    fn default() -> Self {
        Self {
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
            diagnostics_log_stream: srx_kit::LogStreamViewerModel::new(
                17,
                "Runtime Diagnostics Log",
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
}
