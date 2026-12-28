section: Added
* Adopt Prangri M3B Batch 2 controls (`ProgressMeterModel`, `CrumbTrailModel`, `AccordionGroupModel`, `DataTableModel`, `DialogSheetModel`) at code level in `crates/srx-kit/src/catalog.rs` to reach `28/28` catalog parity with zero Cargo edges into `./prangri/`.
* Add `ThemePolarityMode` (`System` default, `cycle_polarity`, `resolve_theme_for_os_light`) to `ThemePickerModel` in `crates/srx-kit/src/composites.rs` and display the polarity tag in `render_theme_picker`.
* Add GPUI presenters (`render_progress_meter`, `render_crumb_trail`, `render_accordion_group`, `render_data_table`, `render_dialog_sheet`) under `crates/srx-ui/src/gpui/widgets/catalog.rs`.
