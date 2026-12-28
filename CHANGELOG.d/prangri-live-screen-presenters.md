section: Added
* Add `render_progress_meter_div` and `render_crumb_trail_div` builders under `crates/srx-ui/src/gpui/widgets/catalog.rs` and re-export them from `widgets/mod.rs`.
* Render `CrumbTrailModel` in live Editor breadcrumbs (`crates/srx-ui/src/gpui/code.rs`), `StatusToastBarModel` and `DataTableModel` in `SettingsSection::Diagnostics`, and `ProgressMeterModel` in `render_quota_popover` (`crates/srx-ui/src/gpui/palette.rs`).
* Add headless GPUI E2E geometry verification for all four live presenters in `crates/srx-ui/tests/gpui_headless_e2e.rs`.
