section: Added
* Wire live `FocusModality` updates, `PointerCapture` drag dead-zone checks, and safety-modal drag abort/cooldown hooks into `SharbhDesktopView` (`crates/srx-ui/src/gpui_app.rs`, `state/mod.rs`, `state/focus.rs`).
* Route `pending_thread_join`, `palette_open`, and `settings_open` Escape handling through `DesktopShell::resolve_escape` so active IME preedit cancels before closing overlays (`crates/srx-ui/src/gpui/keybindings.rs`).
* Add `ControlStyle::with_focus_modality` and pass live `focus_modality` and `ZedThemeMode` polarity into `render_settings` and `ThemePickerModel` (`crates/srx-ui/src/gpui/widgets/controls.rs`, `palette.rs`).
