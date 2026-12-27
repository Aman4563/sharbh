section: Added
* Adopt Prangri M1-M3A primitives and M2 core control models (`PointerCapture`, `FocusModality`, `EscPrecedence`, `LocalEditGuard`, `PreeditState`, `SelectionModel`, `TextFieldModel`, `ActionListModel`, `ButtonBarModel`, `SplitTabStripModel`, `fold_text_ascii`, `strip_unsafe_ui_chars`) at code level in `srx-kit` with zero Cargo edges into `./prangri/`.
* Wire `pointer_capture`, `focus_modality`, `resolve_escape`, `allow_approval_confirm`, and `show_focus_ring` into `srx-ui::DesktopShell`.
* Add GPUI presenters (`SrxTextField`, `render_action_list`, `render_button_bar`, `render_split_tab_strip`) under `crates/srx-ui/src/gpui/widgets/`.
