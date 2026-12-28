section: Added
* Adopt Prangri M3B controls (`ToggleModel`, `SelectModel`, `StatusToastBarModel`, `ThemePickerModel`, `TreeViewModel`) and saturating `SplitTabStripModel::nudge_ratio_bp` at code level in `srx-kit` with zero Cargo edges into `./prangri/`.
* Add GPUI presenters (`render_toggle`, `render_select`, `render_status_toast_bar`, `render_theme_picker`, `render_tree_view`) under `crates/srx-ui/src/gpui/widgets/composites.rs`.
* Wire `DesktopShell::resolve_escape` into the live `approval_capsule_open` Escape handler in `crates/srx-ui/src/gpui/keybindings.rs`.
