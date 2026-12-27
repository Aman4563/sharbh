//! Native GPUI desktop shell rendered behind the `gpui-native` feature (`ADR-0001`).
//!
//! Connects `DesktopShell` and `DesktopDaemonClient` to native macOS Metal,
//! Linux Wayland/X11, and Windows Direct3D windows through vendored zero-`cbindgen`
//! `gpui_platform_apple` and zero-`option-ext` `zed-font-kit`.

use crate::backend::GpuiSurfaceBackend;
use crate::daemon::{
    DesktopDaemonClient, DesktopLiveAction, DesktopLiveResult, DesktopLiveState, WorkerRequestMeta,
};
use crate::fonts::DesktopFontProfile;
use crate::gpui::daemon_bridge::{BgIpcDispatcher, WakeupFlag};
use crate::shell::DesktopShell;
#[cfg(test)]
use crate::state::{
    DEFAULT_INSPECTOR_WIDTH_PX, DEFAULT_RAIL_WIDTH_PX, DEFAULT_SPLIT_RATIO, MAX_INSPECTOR_WIDTH_PX,
    MAX_RAIL_WIDTH_PX, WorkbenchLayoutV1,
};
use crate::state::{
    MAX_SPLIT_RATIO, MIN_SPLIT_RATIO, QUOTA_PANEL_FILENAME, QuotaPanelStateV1,
    SESSION_HEADERS_FILENAME, WORKBENCH_LAYOUT_FILENAME, WORKBENCH_LAYOUT_V2_FILENAME,
    WorkbenchLayoutV2, load_or_default_quota_panel_file, load_or_migrate_workbench_layout_v2,
};
use crate::terminal::{
    DEFAULT_TERM_COLS, DEFAULT_TERM_ROWS, MAX_TERM_COLS, MAX_TERM_ROWS, MIN_TERM_COLS,
    MIN_TERM_ROWS, TerminalScreen, format_pty_paste,
};
use crate::workspace::WorkspaceWorkbenchState;
use crate::zed_ai::{EditPredictionController, InlineAssistantController};
use crate::zed_collab::CollabWorkbenchModel;
use crate::zed_delta::ZedDeltaWorkbench;
#[cfg(test)]
use crate::zed_runtime::DapStepAction;
use crate::zed_runtime::{
    DapWorkbenchModel, ExtensionWorkbenchModel, RemoteWorkbenchModel, ReplWorkbenchModel,
};
use gpui::{
    AsyncApp, Bounds, ClipboardItem, Context, FocusHandle, KeyDownEvent, MouseButton,
    MouseMoveEvent, MouseUpEvent, Pixels, ScrollHandle, SharedString, Subscription, Task,
    UniformListScrollHandle, WeakEntity, Window, canvas, div, prelude::*, relative,
};
#[cfg(test)]
use gpui::{WindowBackgroundAppearance, point};
#[cfg(test)]
use srx_editor::TextBuffer;
use srx_icons::theme::ThemeId;
use srx_kit::{
    DiffReviewController, DiffScopeMode, DpadDir, OverlayKind, PacingTier, PartFlushReport,
    PartRegion, PlanDagLayout, RenderBudget, ReviewHunkEntry, SurfaceError, UiIntent,
    WorkspaceMode,
};
use srx_proto::{
    ChangeId, IndexStatusResp, LoopStartResponse, MapRpcResponse, McpCallResp, McpGrantDto,
    McpProbeResp, McpStatusResp, PlanGetResponse, PlanListItem, RelayProbeResp, RelayStatusResp,
    ReportDraft, ReportValidationResult, RunCreateReq, RunRecord, RunUpdateReq, SessionKillReq,
    SessionReadReq, SessionResizeReq, SessionSpawnReq, SessionWriteReq, SwarmEventSubscribeRequest,
    VerifySelfTestResp, VerifyStatusResp, WorkDispatchResponse, WorktreeApplyPatchReq,
    WorktreeCardState, WorktreeCardUpdateReq, WorktreeCreateReq, WorktreeDiffReq,
    WorktreeRemoveReq,
};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

pub use crate::gpui::state::{
    DesktopBrowserToolState, DesktopIdeAssistState, DesktopSettingsDeskState,
    DesktopTasksToolState, InputTarget, InspectorTab, MAX_INPUT_BUF_BYTES, MAX_PARSED_HUNKS,
    MAX_TERMINAL_SCROLLBACK_BYTES, MAX_WORKTREE_DIFF_BYTES, MainStageOverlay, PendingThreadJoin,
    QuotaOverrideScope, RotationNotice, SettingsSection, VsCodeImportUiSummary,
    append_bounded_utf8, compute_repo_root_hash, parse_unified_diff_hunks, rgba8_to_gpui,
};
use crate::gpui::state::{HunkHeaderMap, parse_unified_diff_with_headers, truncate_utf8_bytes};
pub use crate::gpui::window::{native_backend_label, resolve_native_window_background};
#[cfg(feature = "gpui-native")]
pub use crate::gpui::window::{
    run_native_window, run_native_window_with_fonts, run_native_window_with_morph,
    run_native_window_with_morph_level,
};

pub struct SharbhDesktopView {
    pub shell: DesktopShell,
    pub active_stage_overlay: Option<MainStageOverlay>,
    pub selected_worktree: Option<String>,
    pub selected_run: Option<String>,
    pub selected_session: Option<String>,
    pub session_cursors: BTreeMap<String, u64>,
    pub terminal_emulators: BTreeMap<String, TerminalScreen>,
    pub terminal_drawer_open: bool,
    pub terminal_drawer_expanded: bool,
    pub sidebar_collapsed: bool,
    pub rail_width_px: f32,
    pub inspector_width_px: f32,
    pub open_tabs: Vec<String>,
    pub terminal_split_axis: srx_kit::PaneSplitAxis,
    pub terminal_maximized: bool,
    pub split_ratio: f32,
    pub(crate) active_resize: Option<crate::gpui::splits::ResizeHandle>,
    pub(crate) resize_origin_px: f32,
    pub(crate) resize_start_val: f32,
    pub(crate) center_stage_size_px: (f32, f32),
    pub inspector_open: bool,
    pub inspector_tab: InspectorTab,
    pub bottom_drawer_tab: srx_kit::BottomPanelTab,
    pub quota_panel: QuotaPanelStateV1,
    pub quota_override_scope: QuotaOverrideScope,
    pub rotation_notice: Option<RotationNotice>,
    pub(crate) last_active_account: Option<(String, String, String)>,
    pub minimap_visible: bool,
    pub breadcrumbs_visible: bool,
    pub sticky_scroll_visible: bool,
    pub outline_visible: bool,
    pub multi_diff_visible: bool,
    pub preview_mode: crate::subsystems::PreviewSurfaceMode,
    pub show_boilerplate_hunks: bool,
    pub palette_open: bool,
    pub palette_query: String,
    pub palette_selected: usize,
    pub settings_open: bool,
    pub settings_section: SettingsSection,
    pub morph_popover_open: bool,
    pub identity_popover_open: bool,
    pub settings_scope: srx_kit::SettingScope,
    pub settings_modified_only: bool,
    pub settings_raw_view: bool,
    pub keybindings_query: String,
    pub vscode_import_summary: Option<VsCodeImportUiSummary>,
    pub problems_filter_severity: u8,
    pub centered_layout_enabled: bool,
    pub distraction_free: bool,
    pub keymap_preset: srx_kit::KeymapPreset,
    pub imported_sublime_rules: Vec<srx_kit::KeybindingRule>,
    pub imported_sublime_snippets: Vec<srx_kit::SublimeSnippet>,
    pub imported_sublime_color_scheme: Option<srx_kit::SublimeColorScheme>,
    pub last_sublime_import_report: Option<srx_kit::ImportReport>,
    pub ui_density: srx_kit::density::UiDensity,
    pub(crate) pending_deferred_sync: bool,
    pub approval_capsule_open: bool,
    pub approval_esc_hint_visible: bool,
    pub approval_selected: usize,
    pub(crate) approval_dwell_started_at: Option<std::time::Instant>,
    pub ime_state: crate::gpui::input::TextInputImeState,
    pub term_selection: Option<((usize, usize), (usize, usize))>,
    pub term_dragging: bool,
    term_scroll_accum_px: f32,
    last_term_dims: BTreeMap<String, (u16, u16)>,
    pub last_term_bounds: Option<Bounds<Pixels>>,
    last_term_bounds_cell: Rc<Cell<Option<Bounds<Pixels>>>>,
    last_term_metrics_cell: Rc<Cell<(f32, f32)>>,
    term_render_cache: Rc<RefCell<crate::gpui::pty::TerminalRenderCache>>,
    code_decoration_cache: Rc<RefCell<crate::gpui::code::LineDecorationCache>>,
    pending_term_resize_seq: u64,
    pending_term_resize_dims: Option<(String, u16, u16)>,
    term_resize_task: Option<Task<()>>,
    pub terminal_height_px: f32,
    pub(crate) repo_root_hash: [u8; 32],
    daemon_worker: Option<crate::daemon::DaemonWorker>,
    daemon_wakeup: std::sync::Arc<WakeupFlag>,
    pub(crate) bg_ipc: BgIpcDispatcher,
    daemon_req_seq: u64,
    daemon_worker_drain_task: Option<Task<()>>,
    pub raster_cache: crate::media::RasterLruCache,
    raster_decode_task: Option<Task<()>>,
    pub rail_scroll: ScrollHandle,
    pub code_scroll: UniformListScrollHandle,
    pub diff_scroll: UniformListScrollHandle,
    pub diff_truncated: bool,
    pub inspector_scroll: ScrollHandle,
    pub thread_scroll: ScrollHandle,
    pub collapsed_dirs: BTreeSet<String>,
    pub last_part_flush: PartFlushReport,
    pub window_dormant: bool,
    pub live_stream_loop_running: bool,
    pub(crate) morph_clock_start: std::time::Instant,
    surface_config_path: Option<PathBuf>,
    pub tv_disconnected_secs: u64,
    pub tv_minute_tick: u64,
    pub(crate) prior_input: InputTarget,
    pub streaming_enabled: bool,
    pub stream_poll_count: u64,
    pub selected_hunk_index: usize,
    hunk_headers: HunkHeaderMap,
    last_rejected_patches: Vec<String>,
    pub last_map: Option<MapRpcResponse>,
    pub last_work_dispatch: Option<WorkDispatchResponse>,
    pub last_loop_start: Option<LoopStartResponse>,
    pub plan_mermaid: Option<String>,
    pub plan_layout: Option<PlanDagLayout>,
    pub plan_direction_lr: bool,
    pub plan_items: Vec<PlanListItem>,
    pub selected_plan_key: Option<String>,
    pub selected_plan_detail: Option<PlanGetResponse>,
    pub last_index_status: Option<IndexStatusResp>,
    pub outliner: crate::gpui::outliner::DesktopOutlinerState,
    pub last_verify_status: Option<VerifyStatusResp>,
    pub last_verify_self_test: Option<VerifySelfTestResp>,
    pub last_relay_status: Option<RelayStatusResp>,
    pub last_relay_probe: Option<RelayProbeResp>,
    pub last_mcp_status: Option<McpStatusResp>,
    pub last_mcp_probe: Option<McpProbeResp>,
    pub last_mcp_grants: Vec<McpGrantDto>,
    pub last_mcp_call: Option<McpCallResp>,
    pub active_report_draft: Option<ReportDraft>,
    pub active_report_validation: Option<ReportValidationResult>,
    pub workspace: WorkspaceWorkbenchState,
    pub oc: crate::opencode_desk::OpenCodeDeskState,
    pub ide_assist: DesktopIdeAssistState,
    pub browser_tool: DesktopBrowserToolState,
    pub tasks_tool: DesktopTasksToolState,
    pub settings_desk: DesktopSettingsDeskState,
    pub eval_gate: srx_kit::EvalGateView,
    pub zed_prediction: EditPredictionController,
    pub zed_inline: InlineAssistantController,
    pub zed_dap: DapWorkbenchModel,
    pub zed_repl: ReplWorkbenchModel,
    pub zed_remote: RemoteWorkbenchModel,
    pub zed_extensions: ExtensionWorkbenchModel,
    pub zed_collab: CollabWorkbenchModel,
    pub pending_thread_join: Option<PendingThreadJoin>,
    pub(crate) deep_link_guard: crate::security::DeepLinkGuard,
    pub zed_delta: ZedDeltaWorkbench,
    pub active_input: InputTarget,
    pub editor_line_buf: String,
    pub editor_find_buf: String,
    pub session_input_buf: String,
    focus_handle: Option<FocusHandle>,
    pub status_message: String,
    worktree_counter: u32,
    run_counter: u32,
    pub(crate) plan_task_counter: u32,
    pub(crate) zen_saved_sidebar_collapsed: Option<bool>,
    pub(crate) df_saved_chrome: Option<(bool, bool, bool)>,
    pub focus_restore_stack: srx_kit::FocusRestoreStack,
    pub active_drawer_tool: srx_kit::ToolId,
    pub last_bg_tasks: Option<srx_proto::BgTasksSummaryResp>,
    pub last_media_stat: Option<srx_proto::MediaStatRangeResp>,
    pub last_webview_health: Option<srx_proto::WebviewHealthResp>,
    #[allow(dead_code)]
    pub(crate) platform_subscriptions: Vec<Subscription>,
}

impl SharbhDesktopView {
    /// Creates a native desktop view and runs one non-fatal daemon sync when `state_dir` is set.
    pub fn new(
        state_dir: Option<PathBuf>,
        kiosk_tv: bool,
        theme_id: ThemeId,
        cvd_safe: bool,
    ) -> Self {
        Self::with_workspace(state_dir, None, kiosk_tv, theme_id, cvd_safe)
    }

    /// Creates a native desktop view with optional daemon `state_dir` and `workspace_root`.
    pub fn with_workspace(
        state_dir: Option<PathBuf>,
        workspace_root: Option<PathBuf>,
        kiosk_tv: bool,
        theme_id: ThemeId,
        cvd_safe: bool,
    ) -> Self {
        Self::with_workspace_inner(
            state_dir,
            workspace_root,
            kiosk_tv,
            theme_id,
            cvd_safe,
            false,
        )
    }

    /// Creates a desktop view that defers `sync_daemon()` and `workspace.rescan()` off frame 0 (`FF-175`).
    pub fn with_workspace_deferred(
        state_dir: Option<PathBuf>,
        workspace_root: Option<PathBuf>,
        kiosk_tv: bool,
        theme_id: ThemeId,
        cvd_safe: bool,
    ) -> Self {
        Self::with_workspace_inner(
            state_dir,
            workspace_root,
            kiosk_tv,
            theme_id,
            cvd_safe,
            true,
        )
    }

    fn with_workspace_inner(
        state_dir: Option<PathBuf>,
        workspace_root: Option<PathBuf>,
        kiosk_tv: bool,
        theme_id: ThemeId,
        cvd_safe: bool,
        defer_initial_sync: bool,
    ) -> Self {
        let boot_start = std::time::Instant::now();
        let backend = Box::new(GpuiSurfaceBackend::for_os(std::env::consts::OS, kiosk_tv));
        let mut shell = DesktopShell::new(backend, kiosk_tv, theme_id);
        shell.set_theme(theme_id, cvd_safe);
        let has_state_dir = state_dir.is_some();
        let mut status_message = if let Some(dir) = state_dir {
            shell.attach_daemon(dir);
            if defer_initial_sync {
                "Connecting to srxd...".to_owned()
            } else {
                match shell.sync_daemon() {
                    Ok(state) => format!(
                        "Synced srxd: {} worktrees, {} sessions.",
                        state.worktrees.len(),
                        state.sessions.len()
                    ),
                    Err(_) => "Daemon offline. Click Refresh to retry.".to_owned(),
                }
            }
        } else {
            "No daemon path set. Pass --state-dir to connect.".to_owned()
        };

        let mut workspace = WorkspaceWorkbenchState::new(workspace_root);
        let mut zed_delta = ZedDeltaWorkbench::default();
        if let Some(root) = workspace.root.clone() {
            let _ = zed_delta.load_workspace_zed_configs(&root);
            if !defer_initial_sync {
                match workspace.rescan() {
                    Ok(count) => {
                        if status_message.starts_with("No daemon path set.") {
                            status_message = format!("Indexed {count} workspace files.");
                        }
                    }
                    Err(err) => {
                        status_message = format!("Workspace scan failed: {err}");
                    }
                }
            }
        }

        let selected_worktree = shell.live_state().worktrees.first().map(|w| w.id.clone());
        let selected_run = shell.live_state().runs.first().map(|r| r.id.clone());
        let selected_session = shell
            .live_state()
            .sessions
            .first()
            .map(|s| s.session_id.clone());

        let state_dir_owned = shell.daemon_state_dir();
        let repo_root_hash =
            compute_repo_root_hash(workspace.root.as_deref(), state_dir_owned.as_deref());
        let mut layout_v2 = WorkbenchLayoutV2::default_for_repo(repo_root_hash);
        let mut layout_migration_outcome = "default";
        let mut quota_panel = QuotaPanelStateV1::default();
        if let Some(dir) = shell.daemon_state_dir() {
            let v2_path = dir.join(WORKBENCH_LAYOUT_V2_FILENAME);
            let v2_existed = v2_path.exists();
            if let Ok(outcome) = load_or_migrate_workbench_layout_v2(
                &v2_path,
                Some(&dir.join(WORKBENCH_LAYOUT_FILENAME)),
                repo_root_hash,
            ) {
                layout_migration_outcome = if outcome.rotated_corrupt {
                    "rotated_corrupt"
                } else if outcome.migrated_from_v1 {
                    "migrated_v1"
                } else if v2_existed {
                    "loaded_v2"
                } else {
                    "default"
                };
                layout_v2 = outcome.layout;
            }
            if let Ok(qp) = load_or_default_quota_panel_file(&dir.join(QUOTA_PANEL_FILENAME)) {
                quota_panel = qp;
            }
        }
        let target_mode = if layout_v2.workspace_mode == "ide_full" {
            WorkspaceMode::IdeFull
        } else {
            WorkspaceMode::ThreadFirst
        };
        shell.sync_layout_mode(target_mode);
        let inspector_tab = match layout_v2.active_drawer_tool.as_str() {
            "plugins" => InspectorTab::Plugins,
            "background_tasks" => InspectorTab::Agents,
            "block_stack" => InspectorTab::BlockStack,
            "browser" => InspectorTab::Browser,
            "media" => InspectorTab::Media,
            _ => InspectorTab::Diff,
        };
        let bottom_drawer_tab = srx_kit::BottomPanelTab::Terminal;
        shell.ide_mut().settings_search = srx_kit::SettingsSearchModel::new(vec![
            srx_kit::SettingSchemaItem {
                key: "editor.minimap.enabled".to_owned(),
                title: "Minimap Enabled".to_owned(),
                description: "Show compact minimap overview strip in the code pane.".to_owned(),
                default_value: srx_kit::SettingValue::Bool(true),
                security_sensitive: false,
            },
            srx_kit::SettingSchemaItem {
                key: "breadcrumbs.enabled".to_owned(),
                title: "Breadcrumbs Enabled".to_owned(),
                description: "Show file path breadcrumb navigation bar.".to_owned(),
                default_value: srx_kit::SettingValue::Bool(true),
                security_sensitive: false,
            },
            srx_kit::SettingSchemaItem {
                key: "editor.stickyScroll.enabled".to_owned(),
                title: "Sticky Scroll Enabled".to_owned(),
                description: "Pin enclosing scope headers at top of viewport.".to_owned(),
                default_value: srx_kit::SettingValue::Bool(true),
                security_sensitive: false,
            },
            srx_kit::SettingSchemaItem {
                key: "editor.wordWrap".to_owned(),
                title: "Word Wrap".to_owned(),
                description: "Wrap long editor lines to fit viewport width.".to_owned(),
                default_value: srx_kit::SettingValue::Bool(false),
                security_sensitive: false,
            },
            srx_kit::SettingSchemaItem {
                key: "security.workspace.trust.enabled".to_owned(),
                title: "Workspace Trust".to_owned(),
                description: "Fail-closed trust gate (cannot be weakened by workspace settings)."
                    .to_owned(),
                default_value: srx_kit::SettingValue::Bool(true),
                security_sensitive: true,
            },
        ]);
        shell.ide_mut().keybindings_editor = srx_kit::KeybindingEditorModel::new(vec![
            srx_kit::KeybindingEditorRow {
                command_id: "workbench.action.showCommands".to_owned(),
                key_chord: "Cmd+K".to_owned(),
                when_clause: None,
                source: "default".to_owned(),
                is_removal: false,
            },
            srx_kit::KeybindingEditorRow {
                command_id: "workbench.action.toggleSidebarVisibility".to_owned(),
                key_chord: "Cmd+B".to_owned(),
                when_clause: None,
                source: "default".to_owned(),
                is_removal: false,
            },
            srx_kit::KeybindingEditorRow {
                command_id: "workbench.action.togglePanel".to_owned(),
                key_chord: "Cmd+J".to_owned(),
                when_clause: None,
                source: "default".to_owned(),
                is_removal: false,
            },
            srx_kit::KeybindingEditorRow {
                command_id: "workbench.action.openSettings".to_owned(),
                key_chord: "Cmd+,".to_owned(),
                when_clause: None,
                source: "default".to_owned(),
                is_removal: false,
            },
            srx_kit::KeybindingEditorRow {
                command_id: "workbench.action.splitEditor".to_owned(),
                key_chord: "Cmd+\\".to_owned(),
                when_clause: None,
                source: "default".to_owned(),
                is_removal: false,
            },
            srx_kit::KeybindingEditorRow {
                command_id: "sharbh.approval.toggleCapsule".to_owned(),
                key_chord: "Alt+A".to_owned(),
                when_clause: None,
                source: "default".to_owned(),
                is_removal: false,
            },
        ]);

        let daemon_wakeup = std::sync::Arc::new(WakeupFlag::default());
        let bg_ipc = BgIpcDispatcher::new(std::sync::Arc::clone(&daemon_wakeup));
        let boot_ms = u64::try_from(boot_start.elapsed().as_millis()).unwrap_or(0);
        shell.record_shell_boot_telemetry(boot_ms, boot_ms, layout_migration_outcome);

        let mut view = Self {
            shell,
            active_stage_overlay: None,
            selected_worktree,
            selected_run,
            selected_session,
            session_cursors: BTreeMap::new(),
            terminal_emulators: BTreeMap::new(),
            terminal_drawer_open: layout_v2.terminal_drawer_open,
            terminal_drawer_expanded: false,
            sidebar_collapsed: layout_v2.rail_collapsed,
            rail_width_px: layout_v2.rail_width_px,
            inspector_width_px: layout_v2.drawer_width_px,
            open_tabs: Vec::new(),
            terminal_split_axis: srx_kit::PaneSplitAxis::Horizontal,
            terminal_maximized: false,
            split_ratio: layout_v2.split_ratio,
            active_resize: None,
            resize_origin_px: 0.0,
            resize_start_val: 0.0,
            center_stage_size_px: (900.0, 600.0),
            inspector_open: layout_v2.drawer_open,
            inspector_tab,
            quota_panel,
            quota_override_scope: QuotaOverrideScope::default(),
            rotation_notice: None,
            last_active_account: None,
            bottom_drawer_tab,
            minimap_visible: true,
            breadcrumbs_visible: true,
            sticky_scroll_visible: true,
            outline_visible: false,
            multi_diff_visible: false,
            preview_mode: crate::subsystems::PreviewSurfaceMode::Markdown,
            show_boilerplate_hunks: false,
            palette_open: false,
            palette_query: String::new(),
            palette_selected: 0,
            settings_open: false,
            settings_section: SettingsSection::Appearance,
            morph_popover_open: false,
            identity_popover_open: false,
            settings_scope: srx_kit::SettingScope::UserGlobal,
            settings_modified_only: false,
            settings_raw_view: false,
            keybindings_query: String::new(),
            vscode_import_summary: None,
            problems_filter_severity: 0,
            centered_layout_enabled: false,
            distraction_free: false,
            keymap_preset: srx_kit::KeymapPreset::Cua,
            imported_sublime_rules: Vec::new(),
            imported_sublime_snippets: Vec::new(),
            imported_sublime_color_scheme: None,
            last_sublime_import_report: None,
            ui_density: if kiosk_tv {
                srx_kit::density::UiDensity::Comfortable
            } else {
                srx_kit::density::UiDensity::Normal
            },
            pending_deferred_sync: defer_initial_sync,
            approval_capsule_open: false,
            approval_esc_hint_visible: false,
            approval_selected: 0,
            approval_dwell_started_at: None,
            ime_state: crate::gpui::input::TextInputImeState::default(),
            term_selection: None,
            term_dragging: false,
            term_scroll_accum_px: 0.0,
            last_term_dims: BTreeMap::new(),
            last_term_bounds: None,
            last_term_bounds_cell: Rc::new(Cell::new(None)),
            last_term_metrics_cell: Rc::new(Cell::new((
                crate::gpui::tokens::TERM_CELL_W_APPROX,
                crate::gpui::tokens::TERM_LINE_H,
            ))),
            term_render_cache: Rc::new(RefCell::new(crate::gpui::pty::TerminalRenderCache::new())),
            code_decoration_cache: Rc::new(RefCell::new(
                crate::gpui::code::LineDecorationCache::new(),
            )),
            pending_term_resize_seq: 0,
            pending_term_resize_dims: None,
            term_resize_task: None,
            terminal_height_px: layout_v2.terminal_height_px,
            repo_root_hash,
            daemon_worker: None,
            daemon_wakeup,
            bg_ipc,
            daemon_req_seq: 0,
            daemon_worker_drain_task: None,
            raster_cache: crate::media::RasterLruCache::new(),
            raster_decode_task: None,
            rail_scroll: ScrollHandle::new(),
            code_scroll: UniformListScrollHandle::new(),
            diff_scroll: UniformListScrollHandle::new(),
            diff_truncated: false,
            inspector_scroll: ScrollHandle::new(),
            thread_scroll: ScrollHandle::new(),
            collapsed_dirs: BTreeSet::new(),
            last_part_flush: PartFlushReport::default(),
            window_dormant: false,
            live_stream_loop_running: false,
            morph_clock_start: std::time::Instant::now(),
            surface_config_path: None,
            tv_disconnected_secs: 0,
            tv_minute_tick: 0,
            prior_input: InputTarget::None,
            streaming_enabled: has_state_dir,
            stream_poll_count: 0,
            selected_hunk_index: 0,
            hunk_headers: BTreeMap::new(),
            last_rejected_patches: Vec::new(),
            last_map: None,
            last_work_dispatch: None,
            last_loop_start: None,
            plan_mermaid: None,
            plan_layout: None,
            plan_direction_lr: false,
            plan_items: Vec::new(),
            selected_plan_key: None,
            selected_plan_detail: None,
            last_index_status: None,
            outliner: crate::gpui::outliner::DesktopOutlinerState::default(),
            last_verify_status: None,
            last_verify_self_test: None,
            last_relay_status: None,
            last_relay_probe: None,
            last_mcp_status: None,
            last_mcp_probe: None,
            last_mcp_grants: Vec::new(),
            last_mcp_call: None,
            active_report_draft: None,
            active_report_validation: None,
            workspace,
            oc: crate::opencode_desk::OpenCodeDeskState::default(),
            ide_assist: DesktopIdeAssistState::default(),
            browser_tool: DesktopBrowserToolState::default(),
            tasks_tool: DesktopTasksToolState::default(),
            settings_desk: DesktopSettingsDeskState::default(),
            eval_gate: srx_kit::EvalGateView::default(),
            zed_prediction: EditPredictionController::default(),
            zed_inline: InlineAssistantController::default(),
            zed_dap: DapWorkbenchModel::default(),
            zed_repl: ReplWorkbenchModel::default(),
            zed_remote: RemoteWorkbenchModel::default(),
            zed_extensions: ExtensionWorkbenchModel::default(),
            zed_collab: CollabWorkbenchModel::new("local-peer"),
            pending_thread_join: None,
            deep_link_guard: crate::security::DeepLinkGuard::new(),
            zed_delta,
            active_input: InputTarget::None,
            editor_line_buf: String::new(),
            editor_find_buf: String::new(),
            session_input_buf: String::new(),
            focus_handle: None,
            status_message,
            worktree_counter: 1,
            run_counter: 1,
            plan_task_counter: 1,
            zen_saved_sidebar_collapsed: None,
            df_saved_chrome: None,
            focus_restore_stack: srx_kit::FocusRestoreStack::new(),
            active_drawer_tool: srx_kit::ToolId::Review,
            last_bg_tasks: None,
            last_media_stat: None,
            last_webview_health: None,
            platform_subscriptions: Vec::new(),
        };
        if let Some(dir) = view.shell.daemon_state_dir()
            && view.oc.sessions.is_empty()
        {
            let _ = view.hydrate_session_headers_from_path(&dir.join(SESSION_HEADERS_FILENAME));
        }
        view
    }

    /// Attaches a GPUI [`FocusHandle`] created inside a live window context.
    pub fn set_focus_handle(&mut self, handle: FocusHandle) {
        self.focus_handle = Some(handle);
    }

    /// Toggles collapsed state for an explorer directory path and returns `true` if now collapsed.
    pub fn toggle_dir_collapsed(&mut self, dir: &str) -> bool {
        if self.collapsed_dirs.contains(dir) {
            self.collapsed_dirs.remove(dir);
            false
        } else {
            self.collapsed_dirs.insert(dir.to_owned());
            true
        }
    }

    /// Creates a desktop view with an optional workspace root and verified sidecar font profile.
    pub fn with_workspace_and_fonts(
        state_dir: Option<PathBuf>,
        workspace_root: Option<PathBuf>,
        kiosk_tv: bool,
        theme_id: ThemeId,
        cvd_safe: bool,
        font_profile: Option<&str>,
        font_dirs: &[PathBuf],
    ) -> Self {
        Self::with_workspace_and_fonts_inner(
            state_dir,
            workspace_root,
            kiosk_tv,
            theme_id,
            cvd_safe,
            font_profile,
            font_dirs,
            false,
        )
    }

    /// Creates a desktop view with sidecar fonts while deferring daemon and workspace scans off frame 0 (`FF-175`).
    #[allow(clippy::too_many_arguments)]
    pub fn with_workspace_and_fonts_deferred(
        state_dir: Option<PathBuf>,
        workspace_root: Option<PathBuf>,
        kiosk_tv: bool,
        theme_id: ThemeId,
        cvd_safe: bool,
        font_profile: Option<&str>,
        font_dirs: &[PathBuf],
    ) -> Self {
        Self::with_workspace_and_fonts_inner(
            state_dir,
            workspace_root,
            kiosk_tv,
            theme_id,
            cvd_safe,
            font_profile,
            font_dirs,
            true,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn with_workspace_and_fonts_inner(
        state_dir: Option<PathBuf>,
        workspace_root: Option<PathBuf>,
        kiosk_tv: bool,
        theme_id: ThemeId,
        cvd_safe: bool,
        font_profile: Option<&str>,
        font_dirs: &[PathBuf],
        defer_initial_sync: bool,
    ) -> Self {
        let mut view = Self::with_workspace_inner(
            state_dir,
            workspace_root,
            kiosk_tv,
            theme_id,
            cvd_safe,
            defer_initial_sync,
        );
        if let Some(slug) = font_profile {
            let fp = view.shell.apply_font_profile(slug, font_dirs);
            view.status_message = match fp.fallback_reason {
                Some(reason) => format!(
                    "Font: {} (fallback: {})",
                    fp.effective.as_str(),
                    reason.as_str()
                ),
                None => format!(
                    "Font: {} ({} sidecars)",
                    fp.effective.as_str(),
                    fp.sidecar_fonts.len()
                ),
            };
        }
        view.observe_quota_rotation();
        view
    }

    /// Runs deferred initial `sync_daemon()` and `workspace.rescan()` after frame 0 (`FF-175`).
    pub fn run_deferred_initial_sync(&mut self) {
        if !self.pending_deferred_sync {
            return;
        }
        self.pending_deferred_sync = false;
        if self.shell.daemon_state_dir().is_some() {
            match self.shell.sync_daemon() {
                Ok(state) => {
                    self.selected_worktree = state.worktrees.first().map(|w| w.id.clone());
                    self.selected_run = state.runs.first().map(|r| r.id.clone());
                    self.selected_session = state.sessions.first().map(|s| s.session_id.clone());
                    self.status_message = format!(
                        "Synced srxd: {} worktrees, {} sessions.",
                        state.worktrees.len(),
                        state.sessions.len()
                    );
                    self.observe_quota_rotation();
                }
                Err(_) => {
                    self.status_message = "Daemon offline. Click Refresh to retry.".to_owned();
                }
            }
        }
        if self.workspace.root.is_some() {
            match self.workspace.rescan() {
                Ok(count) => {
                    if self.status_message.starts_with("No daemon path set.")
                        || self.status_message.starts_with("Connecting")
                    {
                        self.status_message = format!("Indexed {count} workspace files.");
                    }
                }
                Err(err) => {
                    self.status_message = format!("Workspace scan failed: {err}");
                }
            }
        }
        self.mark_region_dirty(PartRegion::TopBar);
        self.mark_region_dirty(PartRegion::MainStage);
        self.mark_region_dirty(PartRegion::StatusBar);
    }

    /// Returns the effective [`srx_kit::density::DensityResolution`] (TV kiosk locked to `Comfortable`).
    #[must_use]
    pub fn effective_density(&self) -> srx_kit::density::DensityResolution {
        srx_kit::density::resolve_effective_density(
            self.ui_density,
            srx_kit::density::DensitySource::UserGlobal,
            self.shell.is_kiosk_tv(),
            None,
        )
    }

    /// Returns the effective [`srx_kit::density::DensityMetrics`] for layout spacing.
    #[must_use]
    pub fn effective_density_metrics(&self) -> srx_kit::density::DensityMetrics {
        self.effective_density().metrics
    }

    /// Updates [`srx_kit::density::UiDensity`], persists `[surface].density`, and marks layout dirty.
    pub fn set_ui_density(
        &mut self,
        density: srx_kit::density::UiDensity,
    ) -> Result<srx_kit::density::DensityResolution, SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        self.ui_density = density;
        let resolved = srx_kit::density::resolve_effective_density(
            density,
            srx_kit::density::DensitySource::Interactive,
            false,
            None,
        );
        self.persist_surface_preferences();
        self.status_message = format!("Density: {}", resolved.effective.as_str());
        self.mark_region_dirty(PartRegion::TopBar);
        self.mark_region_dirty(PartRegion::MainStage);
        self.mark_region_dirty(PartRegion::StatusBar);
        Ok(resolved)
    }

    /// Restores user-global `[surface]` density, backdrop mode, and morph profile on boot, locking TV kiosk to `Comfortable`.
    pub fn restore_surface_preferences(&mut self, cfg: srx_kit::UserSurfaceConfig) {
        let requested = cfg.density.unwrap_or(srx_kit::density::UiDensity::Normal);
        let resolved = srx_kit::density::resolve_effective_density(
            requested,
            if cfg.density.is_some() {
                srx_kit::density::DensitySource::UserGlobal
            } else {
                srx_kit::density::DensitySource::Default
            },
            self.shell.is_kiosk_tv(),
            None,
        );
        self.ui_density = resolved.effective;
        if !self.shell.is_kiosk_tv() {
            if let Some(backdrop) = cfg.backdrop_mode {
                let _ = self.shell.set_backdrop_mode(backdrop, 0);
            }
            match cfg.profile {
                Some(srx_kit::SurfaceProfilePref::Fixed(p)) => {
                    let pct = cfg.level_pct.unwrap_or_else(|| p.default_level_pct());
                    let _ = self.shell.set_morph_slider(false, pct, Some(p), 0);
                }
                Some(srx_kit::SurfaceProfilePref::Auto) => {
                    let _ = self.shell.set_morph_slider(true, 100, None, 0);
                }
                None => {}
            }
        }
    }

    /// Returns `(added_lines, removed_lines)` across all loaded review diff hunks.
    #[must_use]
    pub fn diff_line_counts(&self) -> (usize, usize) {
        let mut added = 0usize;
        let mut removed = 0usize;
        for hunk in &self.shell.diff_review.hunks {
            for line in hunk.text.lines() {
                if line.starts_with("+++") || line.starts_with("---") {
                    continue;
                }
                if line.starts_with('+') {
                    added = added.saturating_add(1);
                } else if line.starts_with('-') {
                    removed = removed.saturating_add(1);
                }
            }
        }
        (added, removed)
    }

    /// Returns `true` when the turn-0 self-disappearing starter chips should display.
    #[must_use]
    pub fn turn_zero_starter_chips_visible(&self) -> bool {
        self.oc.thread_cards.len() <= 1 && self.oc.chat_messages.len() <= 1
    }

    /// Handles clicks on the turn-0 starter chips near the centered composer.
    pub fn run_starter_chip_action(&mut self, action: &str) {
        match action {
            "files" => {
                self.sidebar_collapsed = false;
                self.persist_workbench_layout();
                self.status_message = "Opened file explorer.".to_owned();
            }
            "terminal" => {
                self.toggle_terminal_drawer_pill();
            }
            "diff" => {
                self.inspector_open = true;
                self.inspector_tab = InspectorTab::Diff;
                self.persist_workbench_layout();
                self.status_message = "Opened diff review.".to_owned();
            }
            "ide" => {
                self.set_workspace_mode(WorkspaceMode::IdeFull);
                self.active_stage_overlay = None;
                self.status_message = "Switched to IDE mode.".to_owned();
            }
            _ => {}
        }
    }

    /// Toggles the terminal drawer from the self-labeled `Term (N)` pill.
    pub fn toggle_terminal_drawer_pill(&mut self) {
        if self.shell.is_kiosk_tv() {
            self.status_message = "Read-only TV kiosk blocks terminal spawn.".to_owned();
            return;
        }
        if self.terminal_drawer_open && self.active_stage_overlay.is_none() {
            self.terminal_drawer_open = false;
            self.terminal_maximized = false;
            self.workspace.splits.bottom_dock.open = false;
            self.persist_workbench_layout();
            self.status_message = "Closed terminal drawer.".to_owned();
            return;
        }
        if self.shell.live_state().connected && self.shell.live_state().sessions.is_empty() {
            let _ = self.spawn_shell_session();
        }
        self.terminal_drawer_open = true;
        self.terminal_maximized = false;
        self.terminal_split_axis = srx_kit::PaneSplitAxis::Horizontal;
        self.workspace.splits.bottom_dock.open = true;
        if self.shell.layout.mode == WorkspaceMode::ThreadFirst {
            self.set_workspace_mode(WorkspaceMode::IdeFull);
        }
        self.active_stage_overlay = None;
        if self.selected_session.is_some() {
            self.active_input = InputTarget::TerminalLive;
        }
        self.persist_workbench_layout();
    }

    /// Cycles through built-in desktop font profiles using only privacy-safe enum slugs.
    pub fn cycle_font_profile(&mut self, search_dirs: &[PathBuf]) -> DesktopFontProfile {
        let fp = self.shell.cycle_font_profile(search_dirs);
        self.status_message = match fp.fallback_reason {
            Some(reason) => format!(
                "Font: {} (fallback: {})",
                fp.effective.as_str(),
                reason.as_str()
            ),
            None => format!(
                "Font: {} ({} sidecars)",
                fp.effective.as_str(),
                fp.sidecar_fonts.len()
            ),
        };
        fp.effective
    }

    /// Opens a `MainStage` overlay (`> Board`, `> Roadmap`, `> Proposals`, `> Report`, `> Eval`).
    pub fn open_stage_overlay(&mut self, overlay: MainStageOverlay) {
        self.active_stage_overlay = Some(overlay);
        self.mark_region_dirty(PartRegion::MainStage);
        self.mark_region_dirty(PartRegion::TopBar);
    }

    /// Closes any active `MainStage` overlay and returns to the primary workbench.
    pub fn close_stage_overlay(&mut self) {
        self.active_stage_overlay = None;
        self.mark_region_dirty(PartRegion::MainStage);
        self.mark_region_dirty(PartRegion::TopBar);
    }

    /// Parses and locally dispatches an internal `srx-ref://` jump URI.
    pub fn open_ref_uri(&mut self, raw: &str) -> Result<srx_kit::SrxRefUri, SurfaceError> {
        let uri =
            srx_kit::SrxRefUri::parse(raw).map_err(|e| SurfaceError::Platform(e.to_string()))?;
        match &uri {
            srx_kit::SrxRefUri::Note { .. } => {
                self.close_stage_overlay();
                self.outliner
                    .open_note_ref(&uri)
                    .map_err(SurfaceError::Platform)?;
                self.status_message = format!("Opened note {}.", self.outliner.active_rel_path);
                self.mark_region_dirty(PartRegion::MainStage);
            }
            srx_kit::SrxRefUri::Tool { tool } => {
                self.open_tool(*tool)?;
            }
            srx_kit::SrxRefUri::File { rel_path, line, .. } => {
                self.close_stage_overlay();
                self.outliner.active = false;
                self.open_workspace_file(rel_path)?;
                if let Some(ln) = line
                    && let Some(doc) = self.workspace.active_doc.as_mut()
                {
                    let target = ln.saturating_sub(1) as usize;
                    doc.cursor_line = target.min(doc.line_count().saturating_sub(1));
                }
            }
            srx_kit::SrxRefUri::DiffHunk { .. } | srx_kit::SrxRefUri::DeltaOp { .. } => {
                self.open_tool(srx_kit::ToolId::Review)?;
            }
            srx_kit::SrxRefUri::Pty { session_id } => {
                self.select_session_and_focus(session_id.clone());
                self.open_tool(srx_kit::ToolId::Terminal)?;
            }
            srx_kit::SrxRefUri::ThreadTurn { turn, .. } => {
                self.close_stage_overlay();
                self.outliner.active = false;
                self.set_workspace_mode(WorkspaceMode::ThreadFirst);
                if let Some(t) = turn {
                    self.oc.selected_turn_id = Some(u64::from(*t));
                }
            }
        }
        Ok(uri)
    }

    /// Marks one workbench [`PartRegion`] dirty for the next `RenderGuard`-checked flush.
    pub fn mark_region_dirty(&mut self, region: PartRegion) {
        self.shell.mark_part_dirty(region);
    }

    /// Flushes visible dirty workbench regions through [`srx_kit::PartViewHost`] and `RenderGuard`.
    pub fn flush_render_parts(&mut self) -> Result<PartFlushReport, SurfaceError> {
        self.shell.begin_render_cycle();
        let report = self.shell.flush_dirty_parts(&RenderBudget::default())?;
        self.last_part_flush = report;
        Ok(report)
    }

    /// Marks the desktop window dormant (`0 Hz` pacing halt) or active.
    pub fn set_window_dormant(&mut self, dormant: bool) {
        self.window_dormant = dormant;
        self.mark_region_dirty(PartRegion::StatusBar);
    }

    /// Focuses a tile on the read-only TV kiosk wallboard grid (`INV-SURF-10`).
    pub fn focus_tv_tile(&mut self, tile_id: u64) -> bool {
        if self.shell.tv_grid.tiles.iter().any(|t| t.id == tile_id) {
            self.shell.tv_focus = Some(tile_id);
            self.mark_region_dirty(PartRegion::StatusBar);
            true
        } else {
            false
        }
    }

    /// Navigates the read-only TV kiosk wallboard focus one cardinal D-pad step.
    pub fn navigate_tv_dpad(&mut self, dir: DpadDir) -> Option<u64> {
        let _ = self.shell.dispatch_intent(UiIntent::TvNavigate(dir));
        self.mark_region_dirty(PartRegion::StatusBar);
        self.shell.tv_focus
    }

    /// Resolves the active 4-tier [`PacingTier`] (`Dormant0Hz`, `TvWallboard2Hz`, `BackgroundStream15Hz`, `InteractiveNative`).
    pub fn active_pacing_tier(&self) -> PacingTier {
        let dormant =
            self.window_dormant || !self.streaming_enabled || !self.shell.live_state().connected;
        let terminal_visible = self.terminal_drawer_open;
        let interactive =
            !self.shell.is_kiosk_tv() && terminal_visible && self.selected_session.is_some();
        let background_stream = self.streaming_enabled
            && self.shell.live_state().connected
            && (self.shell.is_kiosk_tv()
                || (terminal_visible && !self.shell.live_state().sessions.is_empty()));
        self.shell.pacing_tier_native(
            dormant,
            interactive,
            background_stream,
            self.shell.host_snapshot.display_refresh_mhz,
        )
    }

    pub(crate) fn morph_now_ms(&self) -> u64 {
        self.morph_clock_start
            .elapsed()
            .as_millis()
            .min(u128::from(u64::MAX)) as u64
    }

    /// Applies live `UiPressurePush` events and computes any cooperative Phase-B yield ack.
    pub fn apply_live_pressure_events(
        &mut self,
        events: &[srx_proto::UiPressurePush],
    ) -> (usize, Option<srx_proto::UiEffectsYieldAck>) {
        let now_ms = self.morph_now_ms();
        let mut applied = 0usize;
        let mut yield_ack = None;
        for ev in events {
            if self
                .shell
                .apply_ui_pressure_push(ev.clone(), now_ms)
                .is_some()
            {
                applied = applied.saturating_add(1);
                let critical = ev.pressure == srx_proto::PressureLevel::Critical;
                let elevated_llm =
                    ev.llm_active && ev.pressure == srx_proto::PressureLevel::Elevated;
                if critical || elevated_llm {
                    let req = srx_proto::UiEffectsYieldRequest {
                        seq: ev.seq,
                        reclaim_offscreen_targets: critical,
                        reason: if ev.llm_active {
                            "llm_pressure".to_owned()
                        } else {
                            "memory_pressure".to_owned()
                        },
                    };
                    yield_ack = Some(self.shell.handle_ui_effects_yield(&req, now_ms));
                }
            }
        }
        if applied > 0 {
            self.mark_region_dirty(PartRegion::StatusBar);
        }
        (applied, yield_ack)
    }

    /// Sets the user-global `config.toml` path used to persist manual morph preferences.
    pub fn set_surface_config_path(&mut self, path: Option<PathBuf>) {
        self.surface_config_path = path;
    }

    fn persist_surface_preferences(&self) {
        if self.shell.is_kiosk_tv() {
            return;
        }
        let Some(path) = self.surface_config_path.as_deref() else {
            return;
        };
        let profile = if self.shell.morph_slider.auto {
            srx_kit::SurfaceProfilePref::Auto
        } else {
            self.shell.morph_slider.preferred_profile.map_or(
                srx_kit::SurfaceProfilePref::Auto,
                srx_kit::SurfaceProfilePref::Fixed,
            )
        };
        let cfg = srx_kit::UserSurfaceConfig {
            profile: Some(profile),
            level_pct: Some(self.shell.morph_slider.level_pct),
            backdrop_mode: Some(self.shell.host_snapshot.backdrop_mode),
            density: Some(self.ui_density),
        };
        let _ = srx_kit::write_user_surface_config(path, cfg);
    }

    /// Applies a Morph Level Slider update, updates status text, and persists `[surface]`.
    pub fn apply_morph_slider_change(
        &mut self,
        auto: bool,
        level_pct: u8,
        preferred_profile: Option<srx_proto::FidelityProfile>,
    ) {
        let now_ms = self.morph_now_ms();
        let res = self
            .shell
            .set_morph_slider(auto, level_pct, preferred_profile, now_ms)
            .map(|_| ());
        let ok = res.is_ok();
        self.apply_action_status(res);
        self.status_message = self.shell.morph_status_chip(false);
        if ok {
            self.persist_surface_preferences();
        }
    }

    /// Applies a `BackdropMode` update, updates status text, and persists `[surface]`.
    pub fn apply_backdrop_mode_change(&mut self, mode: srx_kit::BackdropMode) {
        let now_ms = self.morph_now_ms();
        let res = self.shell.set_backdrop_mode(mode, now_ms).map(|_| ());
        let ok = res.is_ok();
        self.apply_action_status(res);
        self.status_message = self.shell.morph_status_chip(false);
        if ok {
            self.persist_surface_preferences();
        }
    }

    /// Toggles Phase-B `F5 Optical` quarter-res modal blur and updates the status chip.
    pub fn toggle_phase_b_optical(&mut self) {
        let now_ms = self.morph_now_ms();
        let next = !self.shell.phase_b_optical_enabled;
        let _ = self.shell.set_phase_b_optical_enabled(next, now_ms);
        self.status_message = self.shell.morph_status_chip(false);
    }

    /// Purges transient optical blur scratch targets when the window enters `Dormant0Hz`.
    pub fn enter_dormant_0hz(&mut self) -> u64 {
        let now_ms = self.morph_now_ms();
        self.shell.enter_dormant_0hz(now_ms)
    }

    /// Returns a pure-data snapshot of morph fidelity, clamping, probes, and dropped frames.
    pub fn morph_diagnostics_snapshot(&self) -> srx_kit::MorphDiagnosticsSnapshot {
        self.shell.morph_diagnostics_snapshot()
    }

    /// Cycles to the next compiled `srx-icons` schema v2 theme while preserving CVD-safe mode.
    pub fn cycle_theme(&mut self) -> ThemeId {
        let next_idx = (self.shell.theme_id().index() + 1) % ThemeId::ALL.len();
        let next = ThemeId::ALL[next_idx];
        let cvd = self.shell.is_cvd_safe();
        self.shell.set_theme(next, cvd);
        self.status_message = if cvd {
            format!("Theme: {} (CVD)", next.slug())
        } else {
            format!("Theme: {}", next.slug())
        };
        next
    }

    /// Toggles the CVD-safe semantic palette variant for the active theme.
    pub fn toggle_cvd_safe(&mut self) -> bool {
        let next_cvd = !self.shell.is_cvd_safe();
        self.shell.set_theme(self.shell.theme_id(), next_cvd);
        self.status_message = if next_cvd {
            "Palette: CVD-safe enabled.".to_owned()
        } else {
            "Palette: Standard.".to_owned()
        };
        next_cvd
    }

    /// Toggles the workspace layout between `ThreadFirst` and `IdeFull`.
    pub fn toggle_workspace_mode(&mut self) -> WorkspaceMode {
        if self.shell.is_kiosk_tv() {
            self.status_message = "Read-only TV kiosk blocks layout changes.".to_owned();
            return self.shell.layout.mode;
        }
        let next = self.shell.morph_workspace();
        self.status_message = match next {
            WorkspaceMode::ThreadFirst => "Layout: Thread".to_owned(),
            WorkspaceMode::IdeFull => "Layout: IDE".to_owned(),
        };
        next
    }

    /// Sets the target [`WorkspaceMode`] without destroying open tabs, PTYs, or selections.
    pub fn set_workspace_mode(&mut self, mode: WorkspaceMode) -> WorkspaceMode {
        if self.shell.is_kiosk_tv() {
            self.status_message = "Read-only TV kiosk blocks layout changes.".to_owned();
            return self.shell.layout.mode;
        }
        self.active_stage_overlay = None;
        if self.shell.layout.mode != mode {
            let _ = self.shell.morph_workspace();
        }
        self.status_message = match self.shell.layout.mode {
            WorkspaceMode::ThreadFirst => "Layout: Thread".to_owned(),
            WorkspaceMode::IdeFull => "Layout: IDE".to_owned(),
        };
        self.mark_region_dirty(PartRegion::MainStage);
        self.mark_region_dirty(PartRegion::TopBar);
        self.shell.layout.mode
    }

    /// Forks the active thread at `turn_id`, optionally creating a new linked worktree.
    pub fn fork_thread_at_card(
        &mut self,
        turn_id: u64,
        create_worktree: bool,
    ) -> Result<crate::antigravity::ThreadForkRecord, SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let (target_wt_id, target_label) = if create_worktree && self.shell.live_state().connected {
            let created = self.create_quick_worktree().is_ok();
            let id = self.selected_worktree.clone();
            let label = if created {
                id.as_deref()
                    .and_then(|wid| {
                        self.shell
                            .live_state()
                            .worktrees
                            .iter()
                            .find(|w| w.id == wid)
                            .map(|w| w.slug.clone())
                    })
                    .unwrap_or_else(|| "new worktree".to_owned())
            } else {
                id.as_deref().unwrap_or("active worktree").to_owned()
            };
            (id, label)
        } else {
            let id = self.selected_worktree.clone();
            let label = id.as_deref().unwrap_or("local branch").to_owned();
            (id, label)
        };
        let record = self
            .oc
            .fork_thread_at(turn_id, target_wt_id, target_label.clone())
            .ok_or_else(|| SurfaceError::Platform(format!("turn {turn_id} not found")))?;
        self.status_message = format!("Forked thread at Turn {turn_id} -> {target_label}.");
        Ok(record)
    }

    /// Navigates from a diff hunk's [`ChangeId`] back to its originating `ThreadCard` turn.
    pub fn jump_to_change_provenance(&mut self, change_id: ChangeId) -> Option<u64> {
        let (turn_id, prompt_title) = {
            let prov = self.oc.provenance_for(&change_id)?;
            (prov.turn_id, prov.prompt_title.clone())
        };
        self.oc.selected_turn_id = Some(turn_id);
        self.active_stage_overlay = None;
        if !self.shell.is_kiosk_tv() {
            self.set_workspace_mode(WorkspaceMode::ThreadFirst);
        }
        self.status_message = format!("Provenance: Turn {turn_id} · {prompt_title}");
        Some(turn_id)
    }

    /// Pulls fresh state from `srxd` and updates the status footer.
    pub fn refresh_daemon(&mut self) {
        match self.shell.sync_daemon() {
            Ok(state) => {
                if let Some(id) = &self.selected_worktree
                    && !state.worktrees.iter().any(|w| &w.id == id)
                {
                    self.selected_worktree = None;
                }
                if self.selected_worktree.is_none() {
                    self.selected_worktree = state.worktrees.first().map(|w| w.id.clone());
                }
                if let Some(id) = &self.selected_run
                    && !state.runs.iter().any(|r| &r.id == id)
                {
                    self.selected_run = None;
                }
                if self.selected_run.is_none() {
                    self.selected_run = state.runs.first().map(|r| r.id.clone());
                }
                if state.connected {
                    let live_ids: BTreeSet<String> = state
                        .sessions
                        .iter()
                        .map(|s| s.session_id.clone())
                        .collect();
                    if self
                        .selected_session
                        .as_ref()
                        .is_some_and(|id| !live_ids.contains(id))
                    {
                        self.selected_session = None;
                        self.term_selection = None;
                    }
                    self.terminal_emulators
                        .retain(|id, _| live_ids.contains(id));
                    self.session_cursors.retain(|id, _| live_ids.contains(id));
                    self.last_term_dims.retain(|id, _| live_ids.contains(id));
                }
                if self.selected_session.is_none() {
                    self.selected_session = state.sessions.first().map(|s| s.session_id.clone());
                }
                self.oc.threads = state.threads.clone();
                self.oc.thread_checkpoints = state.thread_checkpoints.clone();
                self.oc.thread_queue = state.thread_queue.clone();
                if let Some(id) = &self.oc.active_thread_id
                    && !self.oc.threads.iter().any(|t| &t.id == id)
                {
                    self.oc.active_thread_id = None;
                }
                if self.oc.active_thread_id.is_none() {
                    self.oc.active_thread_id = self.oc.threads.first().map(|t| t.id.clone());
                }
                self.status_message = format!(
                    "Synced: {} worktrees, {} threads, {} sessions, {} approvals, {} open gates.",
                    state.worktrees.len(),
                    state.threads.len(),
                    state.sessions.len(),
                    state.pending_approval_count,
                    state.open_gate_count
                );
                self.observe_quota_rotation();
                #[cfg(unix)]
                if let Some(sd) = self.shell.daemon_state_dir() {
                    let _ = self.dispatch_bg_ipc(move || {
                        let client = DesktopDaemonClient::new(sd);
                        let sessions = client.list_chat_sessions().ok();
                        let pins = client
                            .sync_pins(&srx_proto::PinSyncReq::default())
                            .ok()
                            .map(|p| p.pinned_ids);
                        let comments = client.list_diff_comments(None).ok();
                        let machines = client.list_machines().ok();
                        Box::new(move |view| {
                            if let Some(s) = sessions {
                                view.oc.sessions = s;
                                view.persist_session_headers_best_effort();
                            }
                            if let Some(p) = pins {
                                view.oc.pinned_ids = p;
                            }
                            if let Some(c) = comments {
                                view.oc.diff_comments = c;
                                view.sync_resolved_comments_from_records();
                            }
                            if let Some(m) = machines {
                                view.oc.machines = m;
                            }
                        })
                    });
                }
                if self.inspector_tab == InspectorTab::Plugins {
                    self.sync_marketplace_async();
                }
            }
            Err(err) => {
                self.status_message = format!("Sync failed: {err}");
            }
        }
    }

    pub(crate) fn sync_resolved_comments_from_records(&mut self) {
        self.oc.resolved_comment_ids = self
            .oc
            .diff_comments
            .iter()
            .filter(|c| c.resolved)
            .map(|c| c.annotation_id.clone())
            .collect();
    }

    /// Switches the active worktree selection and clears stale diff state.
    pub fn select_worktree(&mut self, worktree_id: String) {
        self.selected_worktree = Some(worktree_id.clone());
        self.shell.diff_review.hunks.clear();
        self.hunk_headers.clear();
        self.last_rejected_patches.clear();
        self.selected_hunk_index = 0;
        self.status_message = format!("Selected worktree {worktree_id}.");
        if self.inspector_open
            && self.inspector_tab == InspectorTab::Diff
            && self.shell.daemon_state_dir().is_some()
        {
            let _ = self.load_selected_worktree_diff();
        }
    }

    /// Updates a worktree Kanban card state via `srxd` (blocked in TV kiosk mode).
    pub fn update_worktree_card_state(
        &mut self,
        worktree_id: String,
        card_state: WorktreeCardState,
    ) -> Result<(), SurfaceError> {
        let _ = self
            .shell
            .dispatch_live_action(DesktopLiveAction::UpdateWorktreeCard(
                WorktreeCardUpdateReq {
                    id: worktree_id.clone(),
                    card_state,
                },
            ))?;
        self.status_message = format!("Worktree {worktree_id} moved to {}.", card_state.as_str());
        self.refresh_daemon();
        Ok(())
    }

    /// Removes the selected worktree via `srxd` (blocked in TV kiosk mode).
    pub fn remove_selected_worktree(&mut self, force: bool) -> Result<(), SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let Some(id) = self.selected_worktree.clone() else {
            self.status_message = "Select a worktree first.".to_owned();
            return Ok(());
        };
        let _ = self
            .shell
            .dispatch_live_action(DesktopLiveAction::RemoveWorktree(WorktreeRemoveReq {
                id: id.clone(),
                force,
            }))?;
        self.selected_worktree = None;
        self.shell.diff_review.hunks.clear();
        self.hunk_headers.clear();
        self.last_rejected_patches.clear();
        self.selected_hunk_index = 0;
        self.status_message = format!("Removed worktree {id}.");
        self.refresh_daemon();
        Ok(())
    }

    /// Selects an active or stopped orchestration run in the sidebar.
    pub fn select_run(&mut self, run_id: String) {
        self.selected_run = Some(run_id.clone());
        self.status_message = format!("Selected run {run_id}.");
    }

    /// Starts a new orchestration run via `srxd` (blocked in TV kiosk mode).
    pub fn start_run(&mut self, name: Option<String>) -> Result<RunRecord, SurfaceError> {
        let run_name = name.unwrap_or_else(|| format!("run-{}", self.run_counter));
        let result = self
            .shell
            .dispatch_live_action(DesktopLiveAction::CreateRun(RunCreateReq {
                name: run_name,
                worktree_id: self.selected_worktree.clone(),
                max_depth: Some(4),
            }))?;
        self.run_counter = self.run_counter.saturating_add(1);
        let DesktopLiveResult::Run(record) = result else {
            return Err(SurfaceError::Platform(
                "unexpected srxd response for CreateRun".to_owned(),
            ));
        };
        self.selected_run = Some(record.id.clone());
        self.status_message = format!("Started run {}.", record.name);
        self.refresh_daemon();
        Ok(record)
    }

    /// Stops one orchestration run via `srxd` (blocked in TV kiosk mode).
    pub fn stop_run(&mut self, run_id: String) -> Result<RunRecord, SurfaceError> {
        let result = self
            .shell
            .dispatch_live_action(DesktopLiveAction::UpdateRun(RunUpdateReq {
                run_id,
                status: "stopped".to_owned(),
            }))?;
        let DesktopLiveResult::Run(record) = result else {
            return Err(SurfaceError::Platform(
                "unexpected srxd response for UpdateRun".to_owned(),
            ));
        };
        self.status_message = format!("Stopped run {}.", record.name);
        self.refresh_daemon();
        Ok(record)
    }

    /// Stops the currently selected orchestration run (blocked in TV kiosk mode).
    pub fn stop_selected_run(&mut self) -> Result<Option<RunRecord>, SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let Some(run_id) = self.selected_run.clone() else {
            self.status_message = "Select a run first.".to_owned();
            return Ok(None);
        };
        Ok(Some(self.stop_run(run_id)?))
    }

    /// Creates a quick worktree via `srxd` (blocked in TV kiosk mode).
    pub fn create_quick_worktree(&mut self) -> Result<(), SurfaceError> {
        let slug = format!("wt-{}", self.worktree_counter);
        let result = self
            .shell
            .dispatch_live_action(DesktopLiveAction::CreateWorktree(WorktreeCreateReq {
                slug: slug.clone(),
                branch: Some(format!("task/{slug}")),
                base_ref: None,
                cow_seed: false,
            }))?;
        self.worktree_counter = self.worktree_counter.saturating_add(1);
        if let DesktopLiveResult::Worktree(record) = result {
            self.selected_worktree = Some(record.id);
            self.status_message = format!("Created worktree {}.", record.slug);
        }
        self.refresh_daemon();
        Ok(())
    }

    /// Spawns a shell PTY session via `srxd` (blocked in TV kiosk mode).
    pub fn spawn_shell_session(&mut self) -> Result<(), SurfaceError> {
        let result = self
            .shell
            .dispatch_live_action(DesktopLiveAction::SpawnSession(SessionSpawnReq {
                worktree_id: self.selected_worktree.clone(),
                cwd: None,
                program: None,
                args: Vec::new(),
                cols: Some(DEFAULT_TERM_COLS as u16),
                rows: Some(DEFAULT_TERM_ROWS as u16),
            }))?;
        if let DesktopLiveResult::Session(info) = result {
            self.selected_session = Some(info.session_id.clone());
            self.status_message = format!("Spawned session {}.", info.session_id);
        }
        self.refresh_daemon();
        Ok(())
    }

    /// Reads incremental output from the selected PTY session starting at its saved cursor.
    pub fn poll_selected_session_incremental(&mut self) -> Result<bool, SurfaceError> {
        let Some(session_id) = self.selected_session.clone() else {
            return Ok(false);
        };
        let after_seq = *self.session_cursors.get(&session_id).unwrap_or(&0);
        let result = self
            .shell
            .dispatch_live_action(DesktopLiveAction::ReadSession(SessionReadReq {
                session_id: session_id.clone(),
                after_seq,
                max_bytes: Some(16_384),
            }))?;
        let DesktopLiveResult::SessionOutput(resp) = result else {
            return Ok(false);
        };
        self.session_cursors
            .insert(session_id.clone(), resp.next_seq);
        let mut changed = false;
        if !resp.data_utf8.is_empty() {
            self.terminal_emulators
                .entry(session_id.clone())
                .or_insert_with(|| TerminalScreen::new(DEFAULT_TERM_COLS, DEFAULT_TERM_ROWS))
                .feed(&resp.data_utf8);
            self.stream_poll_count = self.stream_poll_count.saturating_add(1);
            changed = true;
        }
        if resp.next_seq != after_seq || !resp.alive {
            let state = if resp.alive { "alive" } else { "exited" };
            self.status_message = format!("Session {session_id}: seq={} ({state}).", resp.next_seq);
            changed = true;
        }
        Ok(changed)
    }

    /// Reads incremental output from the selected PTY session.
    pub fn read_selected_session(&mut self) -> Result<(), SurfaceError> {
        if self.selected_session.is_none() {
            self.status_message = "Select a session first.".to_owned();
            return Ok(());
        }
        let changed = self.poll_selected_session_incremental()?;
        if !changed && let Some(sid) = &self.selected_session {
            let seq = *self.session_cursors.get(sid).unwrap_or(&0);
            self.status_message = format!("No new output past seq {seq}.");
        }
        Ok(())
    }

    /// Sends UTF-8 input to the selected PTY session (blocked in TV kiosk mode).
    pub fn send_session_input(&mut self, data_utf8: String) -> Result<(), SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let Some(session_id) = self.selected_session.clone() else {
            self.status_message = "Select a session first.".to_owned();
            return Ok(());
        };
        let _ = self
            .shell
            .dispatch_live_action(DesktopLiveAction::WriteSession(SessionWriteReq {
                session_id,
                data_utf8,
            }))?;
        let _ = self.poll_selected_session_incremental();
        self.mark_region_dirty(PartRegion::TerminalDock);
        Ok(())
    }

    /// Terminates the selected PTY session (blocked in TV kiosk mode).
    pub fn kill_selected_session(&mut self) -> Result<(), SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let Some(session_id) = self.selected_session.clone() else {
            self.status_message = "Select a session first.".to_owned();
            return Ok(());
        };
        let _ = self
            .shell
            .dispatch_live_action(DesktopLiveAction::KillSession(SessionKillReq {
                session_id: session_id.clone(),
            }))?;
        self.terminal_emulators.remove(&session_id);
        self.session_cursors.remove(&session_id);
        self.last_term_dims.remove(&session_id);
        if self.selected_session.as_deref() == Some(session_id.as_str()) {
            self.selected_session = None;
            self.term_selection = None;
        }
        self.status_message = format!("Killed session {session_id}.");
        self.refresh_daemon();
        Ok(())
    }

    /// Returns a plain-text snapshot of the active PTY session directly from [`TerminalScreen`].
    #[must_use]
    pub fn active_session_text(&self) -> String {
        self.selected_session
            .as_deref()
            .and_then(|sid| self.terminal_emulators.get(sid))
            .map(TerminalScreen::plain_text_snapshot)
            .unwrap_or_default()
    }

    /// Evicts emulator, cursor, and dimension state for sessions absent from `live_ids`.
    pub fn evict_removed_sessions(&mut self, live_ids: &BTreeSet<String>) {
        if self
            .selected_session
            .as_ref()
            .is_some_and(|id| !live_ids.contains(id))
        {
            self.selected_session = None;
            self.term_selection = None;
        }
        self.terminal_emulators
            .retain(|id, _| live_ids.contains(id));
        self.session_cursors.retain(|id, _| live_ids.contains(id));
        self.last_term_dims.retain(|id, _| live_ids.contains(id));
    }

    /// Clears the visible scrollback buffer without rewinding the incremental sequence cursor.
    pub fn clear_selected_session_output(&mut self) {
        if let Some(sid) = &self.selected_session
            && let Some(term) = self.terminal_emulators.get_mut(sid)
        {
            term.clear();
        }
        self.status_message = "Cleared terminal output.".to_owned();
    }

    /// Toggles automatic background PTY streaming on or off.
    pub fn toggle_streaming(&mut self) -> bool {
        self.streaming_enabled = !self.streaming_enabled;
        self.status_message = if self.streaming_enabled {
            "Streaming enabled.".to_owned()
        } else {
            "Streaming paused.".to_owned()
        };
        self.streaming_enabled
    }

    /// Returns the active polling interval in milliseconds derived from [`AdaptiveFramePacer`].
    pub fn stream_interval_ms(&self) -> Option<u64> {
        match self.active_pacing_tier() {
            PacingTier::Dormant0Hz => None,
            PacingTier::TvWallboard2Hz => Some(crate::gpui::kiosk::TV_KIOSK_POLL_MS),
            PacingTier::InteractiveNative { .. } => Some(50),
            PacingTier::BackgroundStream15Hz => Some(500),
        }
    }

    /// Keeps the initial desktop window minimal-by-default (`Chat`, collapsed drawers, `F2 Flat`).
    pub fn bootstrap_interactive_window(&mut self) {
        if self.shell.is_kiosk_tv() {
            return;
        }
        self.terminal_drawer_open = false;
        self.terminal_maximized = false;
        self.terminal_split_axis = srx_kit::PaneSplitAxis::Horizontal;
        self.workspace.splits.bottom_dock.open = false;
        self.sidebar_collapsed = true;
        self.inspector_open = false;
        self.active_stage_overlay = None;
        self.active_input = InputTarget::ChatComposer;
        self.status_message = "Ready. Use / for commands or @ for context.".to_owned();
    }

    /// Selects a session and focuses the live terminal pane (read-only on TV kiosks).
    pub fn select_session_and_focus(&mut self, sid: String) {
        self.selected_session = Some(sid);
        self.term_selection = None;
        if !self.shell.is_kiosk_tv() {
            self.active_input = InputTarget::TerminalLive;
        }
    }

    /// Spawns a new interactive shell session, reveals the terminal split, and focuses it.
    pub fn new_terminal_and_focus(&mut self) {
        if self.shell.is_kiosk_tv() {
            self.status_message = "Read-only TV kiosk blocks terminal spawn.".to_owned();
            return;
        }
        if !self.terminal_drawer_open {
            self.terminal_split_axis = srx_kit::PaneSplitAxis::Horizontal;
            self.terminal_maximized = false;
        }
        self.terminal_drawer_open = true;
        self.workspace.splits.bottom_dock.open = true;
        let res = self.spawn_shell_session();
        self.apply_action_status(res);
        if self.selected_session.is_some() {
            self.active_input = InputTarget::TerminalLive;
        }
    }

    /// Closes one open editor tab and selects the adjacent tab when present.
    pub fn close_editor_tab(&mut self, rel_path: &str) {
        if let Some(pos) = self.open_tabs.iter().position(|p| p == rel_path) {
            self.open_tabs.remove(pos);
            let was_active = self
                .workspace
                .active_doc
                .as_ref()
                .is_some_and(|d| d.rel_path == rel_path);
            if was_active {
                if let Some(next) = self
                    .open_tabs
                    .get(pos.min(self.open_tabs.len().saturating_sub(1)))
                    .cloned()
                {
                    let _ = self.open_workspace_file(&next);
                } else {
                    self.workspace.active_doc = None;
                }
            }
        }
    }

    /// Applies a [`DesktopLiveState`] snapshot to selections, emulators, and thread lists.
    pub fn apply_daemon_snapshot(&mut self, state: DesktopLiveState) {
        let is_kiosk = self.shell.is_kiosk_tv();
        let connected = state.connected;
        let wt_count = state.worktrees.len();
        let th_count = state.threads.len();
        let sess_count = state.sessions.len();
        let approval_count = state.pending_approval_count;
        let gate_count = state.open_gate_count;

        let live_worktrees: BTreeSet<String> =
            state.worktrees.iter().map(|w| w.id.clone()).collect();
        let live_runs: BTreeSet<String> = state.runs.iter().map(|r| r.id.clone()).collect();
        let live_sessions: BTreeSet<String> = state
            .sessions
            .iter()
            .map(|s| s.session_id.clone())
            .collect();
        let first_wt = state.worktrees.first().map(|w| w.id.clone());
        let first_run = state.runs.first().map(|r| r.id.clone());
        let first_sess = state.sessions.first().map(|s| s.session_id.clone());

        self.oc.threads = state.threads.clone();
        self.oc.thread_checkpoints = state.thread_checkpoints.clone();
        self.oc.thread_queue = state.thread_queue.clone();
        if let Some(id) = &self.oc.active_thread_id
            && !self.oc.threads.iter().any(|t| &t.id == id)
        {
            self.oc.active_thread_id = None;
        }
        if self.oc.active_thread_id.is_none() {
            self.oc.active_thread_id = self.oc.threads.first().map(|t| t.id.clone());
        }

        let _ = self.shell.apply_live_state_snapshot(state);
        self.observe_quota_rotation();
        if is_kiosk {
            self.tv_disconnected_secs = 0;
        }
        if let Some(id) = &self.selected_worktree
            && !live_worktrees.contains(id)
        {
            self.selected_worktree = None;
        }
        if self.selected_worktree.is_none() {
            self.selected_worktree = first_wt;
        }
        if let Some(id) = &self.selected_run
            && !live_runs.contains(id)
        {
            self.selected_run = None;
        }
        if self.selected_run.is_none() {
            self.selected_run = first_run;
        }
        if connected {
            self.evict_removed_sessions(&live_sessions);
        }
        if self.selected_session.is_none() {
            self.selected_session = first_sess;
        }
        self.status_message = format!(
            "Synced: {wt_count} worktrees, {th_count} threads, {sess_count} sessions, {approval_count} approvals, {gate_count} open gates."
        );
        self.mark_region_dirty(PartRegion::TopBar);
        self.mark_region_dirty(PartRegion::MainStage);
        self.mark_region_dirty(PartRegion::StatusBar);
    }

    /// Decodes a local PNG/JPEG/WebP raster off the UI thread into the shared `<= 32 MiB` LRU cache.
    pub fn decode_preview_raster_async(
        &mut self,
        cache_key: String,
        raw_bytes: Vec<u8>,
        cx: &mut Context<'_, Self>,
    ) {
        if self.raster_cache.get(&cache_key).is_some() {
            return;
        }
        self.raster_decode_task = Some(cx.spawn(
            async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                let decoded = cx
                    .background_executor()
                    .spawn(async move { crate::media::decode_local_raster_bounded(&raw_bytes) })
                    .await;
                let _ = this.update(cx, |view, cx| {
                    match decoded {
                        Ok(img) => {
                            let _ = view.raster_cache.insert(cache_key, img);
                            view.mark_region_dirty(PartRegion::MainStage);
                        }
                        Err(err) => {
                            view.status_message = format!("Raster decode blocked: {err}");
                        }
                    }
                    cx.notify();
                });
            },
        ));
    }

    /// Evicts a single decoded local raster preview on close.
    pub fn evict_preview_raster(&mut self, cache_key: &str) -> bool {
        self.raster_cache.evict(cache_key)
    }

    /// Drops all cached decoded local rasters.
    pub fn clear_preview_rasters(&mut self) {
        self.raster_cache.clear();
    }

    /// Starts the persistent 3-lane [`crate::daemon::DaemonWorker`] and async wakeup drain task.
    pub fn start_daemon_worker(&mut self, cx: &mut Context<'_, Self>) {
        if self.daemon_worker.is_some() {
            return;
        }
        let Some(dir) = self.shell.daemon_state_dir() else {
            return;
        };
        let wakeup = std::sync::Arc::clone(&self.daemon_wakeup);
        let notify_cb: crate::daemon::WorkerWakeupFn = std::sync::Arc::new(move || {
            wakeup.notify();
        });
        let worker = DesktopDaemonClient::new(dir).spawn_worker_with_wakeup(Some(notify_cb));
        self.daemon_worker = Some(worker);
        let drain_wakeup = std::sync::Arc::clone(&self.daemon_wakeup);
        self.daemon_worker_drain_task = Some(cx.spawn(
            async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                loop {
                    drain_wakeup.wait().await;
                    let Ok(keep_going) = this.update(cx, |view, cx| {
                        if view.daemon_worker.is_none() && !view.bg_ipc.is_running() {
                            return false;
                        }
                        if view.drain_daemon_worker_responses() > 0 {
                            cx.notify();
                        }
                        true
                    }) else {
                        break;
                    };
                    if !keep_going {
                        break;
                    }
                }
            },
        ));
    }

    /// Queues one action onto the persistent 3-lane [`crate::daemon::DaemonWorker`].
    pub fn submit_daemon_action(
        &mut self,
        action: DesktopLiveAction,
        session_id: Option<String>,
        is_global_control: bool,
    ) -> Result<u64, SurfaceError> {
        let Some(worker) = self.daemon_worker.as_ref() else {
            return Err(SurfaceError::Platform(
                "daemon worker not running".to_owned(),
            ));
        };
        self.daemon_req_seq = self.daemon_req_seq.wrapping_add(1);
        let req_id = self.daemon_req_seq;
        let meta = WorkerRequestMeta {
            req_id,
            worktree_id: self.selected_worktree.clone(),
            session_id,
            view_epoch: None,
            stream_seq: 0,
            is_global_control,
        };
        worker.submit_with_meta(meta, action)?;
        Ok(req_id)
    }

    /// Drains completed envelopes from [`crate::daemon::DaemonWorker`] and background IPC callbacks without blocking.
    pub fn drain_daemon_worker_responses(&mut self) -> usize {
        let mut count = self.drain_bg_ipc_callbacks();
        let Some(worker) = self.daemon_worker.as_ref() else {
            return count;
        };
        let mut drained = Vec::new();
        while let Some(env) = worker.try_recv_envelope() {
            drained.push(env);
        }
        let metrics = worker.metrics();
        self.shell.record_ipc_metrics(&metrics);
        count += drained.len();
        for env in drained {
            match env.result {
                Ok(DesktopLiveResult::Snapshot(snapshot)) => {
                    self.apply_daemon_snapshot(*snapshot);
                }
                Ok(DesktopLiveResult::SessionOutput(resp)) => {
                    if let Some(sid) = env.meta.session_id {
                        let after_seq = *self.session_cursors.get(&sid).unwrap_or(&0);
                        self.session_cursors.insert(sid.clone(), resp.next_seq);
                        if !resp.data_utf8.is_empty() {
                            self.terminal_emulators
                                .entry(sid)
                                .or_insert_with(|| {
                                    TerminalScreen::new(DEFAULT_TERM_COLS, DEFAULT_TERM_ROWS)
                                })
                                .feed(&resp.data_utf8);
                            self.stream_poll_count = self.stream_poll_count.saturating_add(1);
                            self.mark_region_dirty(PartRegion::TerminalDock);
                        } else if resp.next_seq != after_seq || !resp.alive {
                            self.mark_region_dirty(PartRegion::TerminalDock);
                        }
                    }
                }
                Ok(DesktopLiveResult::SwarmEvents(events)) => {
                    if !events.is_empty() && self.apply_polled_swarm_events(events) > 0 {
                        self.mark_region_dirty(PartRegion::StatusBar);
                    }
                }
                Err(_) if self.shell.is_kiosk_tv() => {
                    self.tv_disconnected_secs = self.tv_disconnected_secs.saturating_add(1);
                    self.mark_region_dirty(PartRegion::StatusBar);
                }
                Ok(res) => {
                    if self.apply_outliner_live_result(res) {
                        self.mark_region_dirty(PartRegion::MainStage);
                    }
                }
                Err(_) => {}
            }
        }
        count
    }

    /// Returns `true` when the active terminal needs a `SIGWINCH` resize RPC.
    pub fn last_term_bounds_resize_needed(&self, cols: u16, rows: u16) -> bool {
        let Some(sid) = &self.selected_session else {
            return false;
        };
        self.last_term_dims.get(sid).copied() != Some((cols, rows))
    }

    /// Resizes the selected PTY session in both `TerminalScreen` and `srxd` (blocked in TV kiosk).
    pub fn resize_selected_session(&mut self, cols: u16, rows: u16) -> Result<(), SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let c = cols.clamp(MIN_TERM_COLS as u16, MAX_TERM_COLS as u16);
        let r = rows.clamp(MIN_TERM_ROWS as u16, MAX_TERM_ROWS as u16);
        let Some(sid) = self.selected_session.clone() else {
            return Ok(());
        };
        if self.last_term_dims.get(&sid).copied() == Some((c, r)) {
            return Ok(());
        }
        self.last_term_dims.insert(sid.clone(), (c, r));
        self.terminal_emulators
            .entry(sid.clone())
            .or_insert_with(|| TerminalScreen::new(usize::from(c), usize::from(r)))
            .resize(usize::from(c), usize::from(r));
        if self.shell.live_state().connected {
            let _ = self
                .shell
                .dispatch_live_action(DesktopLiveAction::ResizeSession(SessionResizeReq {
                    session_id: sid,
                    cols: c,
                    rows: r,
                }))?;
        }
        Ok(())
    }

    pub(crate) fn term_render_cache_handle(
        &self,
    ) -> Rc<RefCell<crate::gpui::pty::TerminalRenderCache>> {
        Rc::clone(&self.term_render_cache)
    }

    pub(crate) fn code_decoration_cache_handle(
        &self,
    ) -> Rc<RefCell<crate::gpui::code::LineDecorationCache>> {
        Rc::clone(&self.code_decoration_cache)
    }

    pub(crate) fn term_bounds_cell(&self) -> Rc<Cell<Option<Bounds<Pixels>>>> {
        Rc::clone(&self.last_term_bounds_cell)
    }

    pub(crate) fn term_metrics_cell(&self) -> Rc<Cell<(f32, f32)>> {
        Rc::clone(&self.last_term_metrics_cell)
    }

    pub(crate) fn recorded_term_dims(&self, sid: &str) -> Option<(u16, u16)> {
        self.last_term_dims.get(sid).copied()
    }

    /// Schedules a debounced async PTY resize outside GPUI prepaint (`design/workbench.md` Wave 3).
    pub fn schedule_debounced_term_resize(
        &mut self,
        cols: u16,
        rows: u16,
        cx: &mut Context<'_, Self>,
    ) {
        if self.shell.is_kiosk_tv() {
            return;
        }
        let c = cols.clamp(MIN_TERM_COLS as u16, MAX_TERM_COLS as u16);
        let r = rows.clamp(MIN_TERM_ROWS as u16, MAX_TERM_ROWS as u16);
        let Some(sid) = self.selected_session.clone() else {
            return;
        };
        if self.last_term_dims.get(&sid).copied() == Some((c, r))
            || self.pending_term_resize_dims.as_ref() == Some(&(sid.clone(), c, r))
        {
            return;
        }
        self.pending_term_resize_seq = self.pending_term_resize_seq.wrapping_add(1);
        let seq = self.pending_term_resize_seq;
        self.pending_term_resize_dims = Some((sid.clone(), c, r));
        let debounce_ms = crate::gpui::pty::TERM_RESIZE_DEBOUNCE_MS;
        self.term_resize_task = Some(cx.spawn(
            async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
                cx.background_executor()
                    .timer(Duration::from_millis(debounce_ms))
                    .await;
                let Ok(dispatch_target) = this.update(cx, |view, cx| {
                    if view.pending_term_resize_seq != seq || view.shell.is_kiosk_tv() {
                        return None;
                    }
                    view.pending_term_resize_dims = None;
                    if view.last_term_dims.get(&sid).copied() == Some((c, r)) {
                        return None;
                    }
                    view.last_term_dims.insert(sid.clone(), (c, r));
                    view.terminal_emulators
                        .entry(sid.clone())
                        .or_insert_with(|| TerminalScreen::new(usize::from(c), usize::from(r)))
                        .resize(usize::from(c), usize::from(r));
                    view.mark_region_dirty(PartRegion::TerminalDock);
                    cx.notify();
                    if view.shell.live_state().connected {
                        if view.daemon_worker.is_some() {
                            let _ = view.submit_daemon_action(
                                DesktopLiveAction::ResizeSession(SessionResizeReq {
                                    session_id: sid.clone(),
                                    cols: c,
                                    rows: r,
                                }),
                                Some(sid),
                                false,
                            );
                            None
                        } else {
                            view.shell
                                .daemon_state_dir()
                                .map(|state_dir| (state_dir, sid.clone(), c, r))
                        }
                    } else {
                        None
                    }
                }) else {
                    return;
                };
                if let Some((state_dir, sid, c, r)) = dispatch_target {
                    let _ = cx
                        .background_executor()
                        .spawn(async move {
                            let _ = DesktopDaemonClient::new(state_dir).execute(
                                DesktopLiveAction::ResizeSession(SessionResizeReq {
                                    session_id: sid,
                                    cols: c,
                                    rows: r,
                                }),
                            );
                        })
                        .await;
                }
            },
        ));
    }

    /// Converts window pixel coordinates into `(row, col)` inside the terminal viewport.
    pub fn pixel_to_term_cell(&self, pos: gpui::Point<Pixels>) -> Option<(usize, usize)> {
        let bounds = self.last_term_bounds_cell.get().or(self.last_term_bounds)?;
        let (cell_w, line_h) = self.last_term_metrics_cell.get();
        let x: f32 = (pos.x - bounds.origin.x).into();
        let y: f32 = (pos.y - bounds.origin.y).into();
        let (pad_x, pad_y, _, _) =
            crate::gpui::tokens::pty_padding_insets_px(self.effective_density_metrics());
        let col = ((x - pad_x).max(0.0) / cell_w.max(4.0)).floor() as usize;
        let row = ((y - pad_y).max(0.0) / line_h.max(8.0)).floor() as usize;
        let sid = self.selected_session.as_deref()?;
        let term = self.terminal_emulators.get(sid)?;
        Some((
            row.min(term.rows().saturating_sub(1)),
            col.min(term.cols().saturating_sub(1)),
        ))
    }

    /// Scrolls the active terminal viewport by pixel delta (preserving fractional trackpad steps).
    pub fn scroll_active_terminal_px(&mut self, dy_px: f32) {
        self.term_scroll_accum_px += dy_px;
        let (_, line_h) = self.last_term_metrics_cell.get();
        let step = if line_h > 4.0 {
            line_h
        } else {
            crate::gpui::tokens::TERM_LINE_H
        };
        let lines = (self.term_scroll_accum_px / step).trunc() as isize;
        if lines == 0 {
            return;
        }
        self.term_scroll_accum_px -= (lines as f32) * step;
        if let Some(sid) = &self.selected_session
            && let Some(term) = self.terminal_emulators.get_mut(sid)
        {
            if lines > 0 {
                term.scroll_up(lines as usize);
            } else {
                term.scroll_down((-lines) as usize);
            }
        }
    }

    /// Returns the active terminal viewport to the live bottom row.
    pub fn snap_active_terminal_bottom(&mut self) {
        if let Some(sid) = &self.selected_session
            && let Some(term) = self.terminal_emulators.get_mut(sid)
        {
            term.snap_to_bottom();
        }
    }

    /// Copies the active terminal text selection, if any.
    pub fn copy_terminal_selection(&mut self) -> Option<String> {
        let (a, b) = self.term_selection?;
        let sid = self.selected_session.as_deref()?;
        let term = self.terminal_emulators.get(sid)?;
        let text = term.extract_selection(a, b);
        if text.is_empty() {
            None
        } else {
            self.status_message = format!("Copied {} chars.", text.len());
            Some(text)
        }
    }

    /// Sanitizes and pastes text into the focused terminal obeying DEC `?2004`.
    pub fn paste_into_terminal(&mut self, raw: &str) -> Result<(), SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let bracketed = self
            .selected_session
            .as_deref()
            .and_then(|sid| self.terminal_emulators.get(sid))
            .is_some_and(TerminalScreen::bracketed_paste_enabled);
        let payload = format_pty_paste(raw, bracketed).map_err(SurfaceError::Platform)?;
        self.snap_active_terminal_bottom();
        self.send_session_input(payload)
    }

    /// Toggles or focuses the docked interactive terminal drawer.
    pub fn toggle_terminal_drawer(&mut self) {
        if self.shell.is_kiosk_tv() {
            self.status_message = "Read-only TV kiosk blocks interactive terminal.".to_owned();
            return;
        }
        let t0 = std::time::Instant::now();
        let was_open = self.terminal_drawer_open;
        if !self.terminal_drawer_open {
            self.push_focus_frame(PartRegion::MainStage, self.current_drawer_tool());
            self.terminal_drawer_open = true;
            if self.shell.live_state().connected && self.selected_session.is_none() {
                let _ = self.spawn_shell_session();
            }
            self.active_input = InputTarget::TerminalLive;
            self.status_message = "Terminal focused.".to_owned();
        } else if self.active_input != InputTarget::TerminalLive {
            self.active_input = InputTarget::TerminalLive;
            self.status_message = "Terminal focused.".to_owned();
        } else {
            self.terminal_drawer_open = false;
            let _ = self.restore_focus_frame();
            self.active_input = InputTarget::None;
            self.status_message = "Terminal hidden.".to_owned();
        }
        self.mark_region_dirty(PartRegion::TerminalDock);
        let elapsed_us = u64::try_from(t0.elapsed().as_micros()).unwrap_or(u64::MAX);
        let ts_ms = u64::try_from(self.morph_clock_start.elapsed().as_millis()).unwrap_or(u64::MAX);
        if !was_open && self.terminal_drawer_open {
            self.shell
                .record_shell_perf(srx_kit::ShellPerfMetric::DrawerOpenUs, elapsed_us, ts_ms);
        } else if was_open && !self.terminal_drawer_open {
            let _ = self.shell.sample_and_enforce_pss_budget(
                self.inspector_open || self.terminal_drawer_open,
                ts_ms,
            );
        }
    }

    /// Restarts the background stream loop if it halted under `Dormant0Hz` and is now active.
    pub fn wake_live_stream_loop(&mut self, cx: &mut Context<'_, Self>) {
        if !self.live_stream_loop_running && self.stream_interval_ms().is_some() {
            self.start_live_stream_loop(cx);
        }
    }

    /// Spawns a paced background loop that halts completely under `Dormant0Hz`.
    pub fn start_live_stream_loop(&mut self, cx: &mut Context<'_, Self>) {
        if self.live_stream_loop_running || self.stream_interval_ms().is_none() {
            return;
        }
        self.start_daemon_worker(cx);
        self.live_stream_loop_running = true;
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let started = std::time::Instant::now();
            let mut swarm_elapsed_ms: u64 = 0;
            let mut pressure_elapsed_ms: u64 = 0;
            let mut cached_client: Option<(PathBuf, std::sync::Arc<DesktopDaemonClient>)> = None;
            loop {
                let Ok((interval, tier, kiosk_tv, state_dir_opt, has_worker, targets)) = this
                    .read_with(cx, |view, _| {
                        let mut reqs = Vec::new();
                        for sess in view.shell.live_state().sessions.iter().take(4) {
                            let cursor = *view.session_cursors.get(&sess.session_id).unwrap_or(&0);
                            reqs.push((sess.session_id.clone(), cursor));
                        }
                        (
                            view.stream_interval_ms(),
                            view.active_pacing_tier(),
                            view.shell.is_kiosk_tv(),
                            view.shell.daemon_state_dir(),
                            view.daemon_worker.is_some(),
                            reqs,
                        )
                    })
                else {
                    break;
                };
                let Some(wait_ms) = interval else {
                    let _ = this.update(cx, |view, _| {
                        view.live_stream_loop_running = false;
                    });
                    break;
                };
                if tier == PacingTier::Dormant0Hz {
                    let _ = this.update(cx, |view, _| {
                        view.live_stream_loop_running = false;
                    });
                    break;
                }
                cx.background_executor()
                    .timer(Duration::from_millis(wait_ms))
                    .await;
                let elapsed_us = started.elapsed().as_micros().min(u128::from(u64::MAX)) as u64;
                let Ok(should_wake) =
                    this.update(cx, |view, _| view.shell.pacer.should_wake(elapsed_us, tier))
                else {
                    break;
                };
                if !should_wake {
                    continue;
                }
                swarm_elapsed_ms = swarm_elapsed_ms.saturating_add(wait_ms);
                pressure_elapsed_ms = pressure_elapsed_ms.saturating_add(wait_ms);

                if kiosk_tv {
                    if has_worker {
                        let updated = this.update(cx, |view, _| {
                            view.tv_minute_tick = started.elapsed().as_secs() / 60;
                            let _ =
                                view.submit_daemon_action(DesktopLiveAction::Refresh, None, true);
                        });
                        if updated.is_err() {
                            break;
                        }
                    } else if let Some(state_dir) = state_dir_opt {
                        let client = match &cached_client {
                            Some((dir, c)) if *dir == state_dir => std::sync::Arc::clone(c),
                            _ => {
                                let c = std::sync::Arc::new(DesktopDaemonClient::new(
                                    state_dir.clone(),
                                ));
                                cached_client = Some((state_dir, std::sync::Arc::clone(&c)));
                                c
                            }
                        };
                        let refresh_res = cx
                            .background_executor()
                            .spawn(async move { client.execute(DesktopLiveAction::Refresh) })
                            .await;
                        let updated = this.update(cx, |view, cx| {
                            view.tv_minute_tick = started.elapsed().as_secs() / 60;
                            match refresh_res {
                                Ok(DesktopLiveResult::Snapshot(snapshot)) => {
                                    view.tv_disconnected_secs = 0;
                                    view.shell.daemon_snapshot = snapshot.to_snapshot();
                                    view.mark_region_dirty(PartRegion::StatusBar);
                                }
                                _ => {
                                    view.tv_disconnected_secs =
                                        view.tv_disconnected_secs.saturating_add(1);
                                    view.mark_region_dirty(PartRegion::StatusBar);
                                }
                            }
                            cx.notify();
                        });
                        if updated.is_err() {
                            break;
                        }
                    }
                    continue;
                }

                if !targets.is_empty() && has_worker {
                    let queued = this.update(cx, |view, _| {
                        for (sid, after_seq) in targets {
                            let _ = view.submit_daemon_action(
                                DesktopLiveAction::ReadSession(SessionReadReq {
                                    session_id: sid.clone(),
                                    after_seq,
                                    max_bytes: Some(16_384),
                                }),
                                Some(sid),
                                false,
                            );
                        }
                    });
                    if queued.is_err() {
                        break;
                    }
                }
                if swarm_elapsed_ms >= 1000 && has_worker {
                    swarm_elapsed_ms = 0;
                    let queued = this.update(cx, |view, _| {
                        let _ = view.submit_daemon_action(
                            DesktopLiveAction::SubscribeSwarmEvents(SwarmEventSubscribeRequest {
                                run_id: None,
                                max_events: 16,
                            }),
                            None,
                            true,
                        );
                    });
                    if queued.is_err() {
                        break;
                    }
                }
                if pressure_elapsed_ms >= 2_000
                    && let Some(state_dir) = state_dir_opt
                {
                    pressure_elapsed_ms = 0;
                    let ack_state_dir = state_dir.clone();
                    let fetched = cx
                        .background_executor()
                        .spawn(async move {
                            DesktopDaemonClient::new(state_dir)
                                .subscribe_ui_pressure(Duration::from_millis(25))
                        })
                        .await;
                    if let Ok(events) = fetched
                        && !events.is_empty()
                    {
                        let push_res = this.update(cx, |view, cx| {
                            let (applied, yield_ack) = view.apply_live_pressure_events(&events);
                            if applied > 0 {
                                cx.notify();
                            }
                            yield_ack
                        });
                        match push_res {
                            Ok(Some(ack)) => {
                                cx.background_executor()
                                    .spawn(async move {
                                        let _ = DesktopDaemonClient::new(ack_state_dir)
                                            .report_ui_effects_yield_ack(&ack);
                                    })
                                    .detach();
                            }
                            Ok(None) => {}
                            Err(_) => break,
                        }
                    }
                }
            }
        })
        .detach();
    }

    fn active_worktree_id(&self) -> Option<String> {
        self.selected_worktree.clone().or_else(|| {
            self.shell
                .live_state()
                .worktrees
                .first()
                .map(|w| w.id.clone())
        })
    }

    fn apply_worktree_patch_via_daemon(
        &mut self,
        patch_utf8: String,
        cached: bool,
        reverse: bool,
    ) -> Result<(), SurfaceError> {
        if self.shell.daemon_state_dir().is_none() {
            return Ok(());
        }
        let Some(id) = self.active_worktree_id() else {
            return Ok(());
        };
        let res = self
            .shell
            .dispatch_live_action(DesktopLiveAction::WorktreeApplyPatch(
                WorktreeApplyPatchReq {
                    id,
                    patch_utf8,
                    cached,
                    reverse,
                },
            ))?;
        match res {
            DesktopLiveResult::WorktreePatchApplied(_) => Ok(()),
            _ => Err(SurfaceError::Platform(
                "unexpected daemon response for patch apply".to_owned(),
            )),
        }
    }

    fn format_hunk_patch(&self, hunk: &ReviewHunkEntry) -> String {
        let default_old = format!("--- a/{}", hunk.path);
        let default_new = format!("+++ b/{}", hunk.path);
        let (old_hdr, new_hdr) = self
            .hunk_headers
            .get(&hunk.change_id.0)
            .map(|(o, n)| (o.as_str(), n.as_str()))
            .unwrap_or((default_old.as_str(), default_new.as_str()));
        let mut patch = format!("{old_hdr}\n{new_hdr}\n{}", hunk.text);
        if !patch.ends_with('\n') {
            patch.push('\n');
        }
        patch
    }

    /// Sorts unified diff sections by security risk tier before applying `max_bytes`.
    pub fn sort_diff_by_risk_manifest(diff_text: &str, max_bytes: usize) -> (String, usize) {
        if !diff_text.starts_with("diff --git ") && !diff_text.contains("\ndiff --git ") {
            let truncated = truncate_utf8_bytes(diff_text, max_bytes);
            let dropped = usize::from(truncated.len() < diff_text.len());
            return (truncated.to_owned(), dropped);
        }
        let mut sections: Vec<(u8, usize, &str)> = Vec::new();
        let mut start = 0usize;
        let mut idx = 0usize;
        for (byte_pos, _) in diff_text.match_indices("\ndiff --git ") {
            let sec = &diff_text[start..=byte_pos];
            if !sec.trim().is_empty() {
                sections.push((Self::diff_section_risk_tier(sec), idx, sec));
                idx += 1;
            }
            start = byte_pos + 1;
        }
        let tail = &diff_text[start..];
        if !tail.trim().is_empty() {
            sections.push((Self::diff_section_risk_tier(tail), idx, tail));
        }
        sections.sort_by_key(|(tier, orig, _)| (*tier, *orig));

        let mut out = String::with_capacity(diff_text.len().min(max_bytes));
        let mut dropped = 0usize;
        for (_, _, sec) in sections {
            if out.len().saturating_add(sec.len()) <= max_bytes {
                out.push_str(sec);
            } else if out.is_empty() {
                out.push_str(truncate_utf8_bytes(sec, max_bytes));
                dropped += 1;
            } else {
                dropped += 1;
            }
        }
        (out, dropped)
    }

    fn diff_section_risk_tier(section: &str) -> u8 {
        let header = section.lines().next().unwrap_or("");
        let path = header
            .split_whitespace()
            .last()
            .unwrap_or("")
            .trim_start_matches("b/")
            .to_ascii_lowercase();
        if path.ends_with("cargo.lock")
            || path.ends_with("package-lock.json")
            || path.ends_with("pnpm-lock.yaml")
            || path.ends_with("yarn.lock")
            || path.ends_with(".min.js")
            || path.ends_with(".svg")
            || path.contains("generated/")
        {
            return 3;
        }
        if path.contains("auth")
            || path.contains("policy")
            || path.contains("cedar")
            || path.contains("crypto")
            || path.contains("identity")
            || path.contains("sandbox")
            || path.contains("security")
            || path.contains("secret")
            || path.contains("proto")
            || path.contains("kernel")
            || path.contains("ddl")
            || path.contains("migration")
            || path.ends_with("cargo.toml")
        {
            return 0;
        }
        if path.ends_with(".rs")
            || path.ends_with(".swift")
            || path.ends_with(".kt")
            || path.ends_with(".ts")
            || path.ends_with(".tsx")
            || path.ends_with(".go")
            || path.ends_with(".c")
            || path.ends_with(".h")
            || path.ends_with(".sql")
        {
            return 1;
        }
        2
    }

    /// Loads unified diff text into `shell.diff_review` and returns the hunk count.
    pub fn load_unified_diff(&mut self, diff_text: &str) -> usize {
        let (bounded, dropped_files) =
            Self::sort_diff_by_risk_manifest(diff_text, MAX_WORKTREE_DIFF_BYTES);
        let (hunks, headers, parser_truncated) = parse_unified_diff_with_headers(&bounded);
        let count = hunks.len();
        if let Some((turn_id, title)) = self.oc.latest_prompt_turn() {
            let wt_id = self.selected_worktree.clone();
            for hunk in &hunks {
                if self.oc.provenance_for(&hunk.change_id).is_none() {
                    self.oc.record_provenance(
                        hunk.change_id,
                        turn_id,
                        title.clone(),
                        wt_id.clone(),
                    );
                }
            }
        }
        self.shell.diff_review.hunks = hunks;
        self.hunk_headers = headers;
        self.diff_truncated = dropped_files > 0 || parser_truncated;
        self.last_rejected_patches.clear();
        self.selected_hunk_index = 0;
        self.mark_region_dirty(PartRegion::DiffDrawer);
        self.status_message = if self.diff_truncated {
            format!(
                "Loaded {count} diff hunks (truncated; {dropped_files} low-risk file(s) deferred)."
            )
        } else {
            format!("Loaded {count} diff hunks.")
        };
        count
    }

    /// Loads `git diff` from the selected worktree path (read-only, hardened config).
    pub fn load_selected_worktree_diff(&mut self) -> Result<usize, SurfaceError> {
        self.load_selected_worktree_diff_via_daemon(false)
    }

    /// Loads a read-only unified diff (`working tree` or `staged`) over live `srxd` `CMD_WORKTREE_DIFF`.
    pub fn load_selected_worktree_diff_via_daemon(
        &mut self,
        cached: bool,
    ) -> Result<usize, SurfaceError> {
        let wt_id = self
            .selected_worktree
            .clone()
            .or_else(|| {
                self.shell
                    .live_state()
                    .worktrees
                    .first()
                    .map(|w| w.id.clone())
            })
            .ok_or_else(|| SurfaceError::Platform("no worktree available for diff".to_owned()))?;
        let result = self
            .shell
            .dispatch_live_action(DesktopLiveAction::WorktreeDiff(WorktreeDiffReq {
                id: wt_id,
                cached,
            }))?;
        match result {
            DesktopLiveResult::WorktreeDiff(resp) => {
                let count = self.load_unified_diff(&resp.diff_utf8);
                self.diff_truncated |= resp.truncated;
                let kind = if cached { "staged" } else { "working tree" };
                let suffix = if self.diff_truncated {
                    ", truncated"
                } else {
                    ""
                };
                self.status_message = format!("Loaded {count} {kind} diff hunk(s){suffix}.");
                Ok(count)
            }
            _ => Err(SurfaceError::Platform(
                "unexpected daemon response".to_owned(),
            )),
        }
    }

    /// Toggles diff scope between `LastTurnOnly` and `CumulativeUnreviewed`.
    pub fn toggle_diff_scope(&mut self) -> DiffScopeMode {
        let current = self.shell.diff_review.scope;
        let next = match current {
            DiffScopeMode::LastTurnOnly => DiffScopeMode::CumulativeUnreviewed,
            DiffScopeMode::CumulativeUnreviewed => DiffScopeMode::LastTurnOnly,
        };
        match self.shell.dispatch_intent(UiIntent::SetDiffScope(next)) {
            Ok(_) => {
                self.status_message = match next {
                    DiffScopeMode::LastTurnOnly => "Diff scope: Last Turn.".to_owned(),
                    DiffScopeMode::CumulativeUnreviewed => "Diff scope: All Unreviewed.".to_owned(),
                };
                next
            }
            Err(_) => {
                self.status_message = "Read-only TV kiosk blocks diff scope changes.".to_owned();
                current
            }
        }
    }

    /// Moves diff hunk selection to the previous entry.
    pub fn select_prev_hunk(&mut self) {
        self.selected_hunk_index = self.selected_hunk_index.saturating_sub(1);
    }

    /// Moves diff hunk selection to the next entry.
    pub fn select_next_hunk(&mut self) {
        if self.selected_hunk_index + 1 < self.shell.diff_review.hunks.len() {
            self.selected_hunk_index += 1;
        }
    }

    /// Accepts, stages on Git when live, and removes the selected diff hunk (blocked in TV kiosk).
    pub fn accept_selected_hunk(&mut self) -> Result<(), SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let Some(hunk) = self
            .shell
            .diff_review
            .hunks
            .get(self.selected_hunk_index)
            .cloned()
        else {
            return Ok(());
        };
        let patch = self.format_hunk_patch(&hunk);
        self.apply_worktree_patch_via_daemon(patch, true, false)?;
        let removed = self
            .shell
            .diff_review
            .hunks
            .remove(self.selected_hunk_index);
        self.hunk_headers.remove(&removed.change_id.0);
        if self.selected_hunk_index >= self.shell.diff_review.hunks.len()
            && self.selected_hunk_index > 0
        {
            self.selected_hunk_index -= 1;
        }
        self.status_message = format!("Accepted hunk in {}.", removed.path);
        Ok(())
    }

    /// Rejects the selected agent hunk and reverse-applies it when live (`INV-SURF-17`).
    pub fn reject_selected_hunk(&mut self) -> Result<(), SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let Some(hunk) = self
            .shell
            .diff_review
            .hunks
            .get(self.selected_hunk_index)
            .cloned()
        else {
            return Ok(());
        };
        if hunk.is_human_edit {
            return Err(SurfaceError::Platform(
                "cannot reject human edit hunk".to_owned(),
            ));
        }
        let patch = self.format_hunk_patch(&hunk);
        self.apply_worktree_patch_via_daemon(patch, false, true)?;
        let removed = self
            .shell
            .diff_review
            .hunks
            .remove(self.selected_hunk_index);
        self.hunk_headers.remove(&removed.change_id.0);
        if self.selected_hunk_index >= self.shell.diff_review.hunks.len()
            && self.selected_hunk_index > 0
        {
            self.selected_hunk_index -= 1;
        }
        self.status_message = format!("Rejected hunk in {}.", removed.path);
        Ok(())
    }

    /// Accepts one pending diff hunk identified by `change_id` (blocked in TV kiosk mode).
    pub fn accept_diff_hunk(&mut self, change_id: ChangeId) -> Result<(), SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let Some(pos) = self
            .shell
            .diff_review
            .hunks
            .iter()
            .position(|h| h.change_id == change_id)
        else {
            return Ok(());
        };
        let hunk = self.shell.diff_review.hunks[pos].clone();
        if self.shell.daemon_state_dir().is_some() && self.active_worktree_id().is_some() {
            let patch = self.format_hunk_patch(&hunk);
            self.apply_worktree_patch_via_daemon(patch, true, false)?;
        }
        let removed = self.shell.diff_review.hunks.remove(pos);
        self.hunk_headers.remove(&removed.change_id.0);
        if self.selected_hunk_index >= self.shell.diff_review.hunks.len()
            && self.selected_hunk_index > 0
        {
            self.selected_hunk_index -= 1;
        }
        self.mark_region_dirty(PartRegion::DiffDrawer);
        self.status_message = format!("Accepted hunk in {}.", removed.path);
        Ok(())
    }

    /// Rejects one pending agent hunk identified by `change_id` (`INV-SURF-17`, blocked in TV kiosk).
    pub fn reject_diff_hunk(&mut self, change_id: ChangeId) -> Result<(), SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let Some(pos) = self
            .shell
            .diff_review
            .hunks
            .iter()
            .position(|h| h.change_id == change_id)
        else {
            return Ok(());
        };
        let hunk = self.shell.diff_review.hunks[pos].clone();
        if hunk.is_human_edit {
            return Err(SurfaceError::Platform(
                "cannot reject human edit hunk".to_owned(),
            ));
        }
        if self.shell.daemon_state_dir().is_some() && self.active_worktree_id().is_some() {
            let patch = self.format_hunk_patch(&hunk);
            self.apply_worktree_patch_via_daemon(patch, false, true)?;
        }
        let removed = self.shell.diff_review.hunks.remove(pos);
        self.hunk_headers.remove(&removed.change_id.0);
        if self.selected_hunk_index >= self.shell.diff_review.hunks.len()
            && self.selected_hunk_index > 0
        {
            self.selected_hunk_index -= 1;
        }
        self.mark_region_dirty(PartRegion::DiffDrawer);
        self.status_message = format!("Rejected hunk in {}.", removed.path);
        Ok(())
    }

    /// Rejects all agent hunks while preserving human edits (`INV-SURF-17`, blocked in TV kiosk).
    pub fn reject_all_agent_hunks(&mut self) -> Result<(), SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let agent_patches: Vec<String> = self
            .shell
            .diff_review
            .hunks
            .iter()
            .filter(|h| !h.is_human_edit)
            .map(|h| self.format_hunk_patch(h))
            .collect();
        let mut applied_patches: Vec<String> = Vec::new();
        if self.shell.daemon_state_dir().is_some() && self.active_worktree_id().is_some() {
            for patch in agent_patches.iter().rev() {
                if let Err(err) = self.apply_worktree_patch_via_daemon(patch.clone(), false, true) {
                    for prev in applied_patches.iter().rev() {
                        let _ = self.apply_worktree_patch_via_daemon(prev.clone(), false, false);
                    }
                    return Err(err);
                }
                applied_patches.push(patch.clone());
            }
        }
        let _toast = self.shell.diff_review.reject_all()?;
        self.last_rejected_patches = applied_patches;
        self.selected_hunk_index = 0;
        self.status_message = "Rejected agent hunks. Human edits preserved.".to_owned();
        Ok(())
    }

    /// Restores the last rejected batch of agent hunks from the active undo toast.
    pub fn undo_reject_all(&mut self) -> Result<(), SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let Some(toast) = self.shell.diff_review.active_toast.clone() else {
            return Ok(());
        };
        if !self.last_rejected_patches.is_empty() {
            let patches = self.last_rejected_patches.clone();
            for patch in patches.iter().rev() {
                self.apply_worktree_patch_via_daemon(patch.clone(), false, false)?;
            }
            self.last_rejected_patches.clear();
        }
        self.shell.diff_review.restore_toast(toast.toast_id)?;
        self.status_message = "Restored rejected agent hunks.".to_owned();
        Ok(())
    }

    fn parse_desktop_ptc_session_id(raw: &str) -> Option<srx_proto::SessionId> {
        let trimmed = raw.trim();
        if trimmed.len() != 32 || !trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let mut out = [0u8; 16];
        let raw_bytes = trimmed.as_bytes();
        for (idx, slot) in out.iter_mut().enumerate() {
            let pair = core::str::from_utf8(&raw_bytes[idx * 2..idx * 2 + 2]).ok()?;
            *slot = u8::from_str_radix(pair, 16).ok()?;
        }
        (out != [0u8; 16]).then_some(srx_proto::SessionId(out))
    }

    fn resolve_ptc_session_id(&self) -> Option<srx_proto::SessionId> {
        self.shell
            .ptc_trace
            .as_ref()
            .and_then(|vm| vm.rollback_action.as_ref())
            .map(|act| act.session_id)
            .filter(|s| s.0 != [0u8; 16])
            .or_else(|| {
                self.oc
                    .active_session_id
                    .as_deref()
                    .and_then(Self::parse_desktop_ptc_session_id)
            })
            .or_else(|| {
                self.selected_session
                    .as_deref()
                    .and_then(Self::parse_desktop_ptc_session_id)
            })
    }

    /// Approves or denies a suspended `Code Mode` checkpoint (`CMD_PTC_RESUME`, `0x0331`).
    ///
    /// Keeps the pending approval banner intact when offline or on `TvKiosk`.
    pub fn ptc_resume_decision(&mut self, approved: bool) -> Result<(), SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        if !self
            .shell
            .ptc_trace
            .as_ref()
            .is_some_and(srx_kit::PtcTraceViewModel::can_approve)
        {
            return Err(SurfaceError::Platform(
                "No pending Code Mode approval.".to_owned(),
            ));
        }
        let sid = self
            .resolve_ptc_session_id()
            .ok_or_else(|| SurfaceError::Platform("Missing Code Mode session_id.".to_owned()))?;
        let Some(dir) = self.shell.daemon_state_dir() else {
            return Err(SurfaceError::Platform(
                "Daemon not connected; approval stays pending.".to_owned(),
            ));
        };
        let req = self
            .shell
            .take_ptc_resume_request(sid, approved)
            .ok_or_else(|| SurfaceError::Platform("No pending Code Mode approval.".to_owned()))?;
        let rep = crate::daemon::UiDaemonBridge::new(dir.to_path_buf()).ptc_resume(&req)?;
        self.shell.apply_ptc_run_rep(&rep);
        let badge = self
            .shell
            .ptc_trace
            .as_ref()
            .map_or("OK", |vm| vm.status_pill.badge_text.as_str());
        self.status_message = format!("Code Mode resume finished: {badge}.");
        self.mark_region_dirty(PartRegion::DiffDrawer);
        self.mark_region_dirty(PartRegion::TopBar);
        Ok(())
    }

    /// Rolls back the active `Code Mode` mutating turn (`CMD_PTC_ROLLBACK`, `0x033D`).
    ///
    /// Keeps the rollback handle and `UndoToast` intact when offline or on `TvKiosk`.
    pub fn ptc_rollback_last(&mut self) -> Result<(), SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        if !self
            .shell
            .ptc_trace
            .as_ref()
            .is_some_and(srx_kit::PtcTraceViewModel::can_rollback)
        {
            return Err(SurfaceError::Platform(
                "No reversible Code Mode rollback handle.".to_owned(),
            ));
        }
        let Some(dir) = self.shell.daemon_state_dir() else {
            return Err(SurfaceError::Platform(
                "Daemon not connected; rollback handle kept.".to_owned(),
            ));
        };
        let req = self.shell.take_ptc_rollback_request().ok_or_else(|| {
            SurfaceError::Platform("No reversible Code Mode rollback handle.".to_owned())
        })?;
        let rep = crate::daemon::UiDaemonBridge::new(dir.to_path_buf()).ptc_rollback(&req)?;
        self.status_message = format!(
            "Rolled back {} Code Mode path(s).",
            rep.rolled_back_paths.len()
        );
        self.mark_region_dirty(PartRegion::DiffDrawer);
        self.mark_region_dirty(PartRegion::TopBar);
        Ok(())
    }

    /// Loads one spilled `CAS` step output preview (`CMD_PTC_READ_SPAN`, `0x033E`).
    pub fn ptc_load_step_span(&mut self, step_index: u32) -> Result<(), SurfaceError> {
        if self.shell.is_kiosk_tv() {
            return Err(SurfaceError::TvKioskReadOnly);
        }
        let sid = self
            .resolve_ptc_session_id()
            .ok_or_else(|| SurfaceError::Platform("Missing Code Mode session_id.".to_owned()))?;
        let req = self
            .shell
            .build_ptc_read_span_request(sid, step_index)
            .ok_or_else(|| {
                SurfaceError::Platform("Step has no spilled CAS output slot.".to_owned())
            })?;
        let Some(dir) = self.shell.daemon_state_dir() else {
            return Err(SurfaceError::Platform("Daemon not connected.".to_owned()));
        };
        let rep = crate::daemon::UiDaemonBridge::new(dir.to_path_buf()).ptc_read_span(&req)?;
        self.shell
            .apply_ptc_cas_span(req.slot_id, &rep.data_utf8, !rep.eof);
        self.status_message = format!(
            "Loaded span for step #{step_index} ({} B).",
            rep.data_utf8.len()
        );
        self.mark_region_dirty(PartRegion::DiffDrawer);
        Ok(())
    }

    pub(crate) fn apply_action_status(&mut self, res: Result<(), SurfaceError>) {
        if let Err(err) = res {
            self.status_message = format!("Action failed: {err}");
            self.mark_region_dirty(PartRegion::StatusBar);
        }
    }
}

impl Render for SharbhDesktopView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let _ = self.flush_render_parts();
        if self.shell.is_kiosk_tv() {
            let win_size = window.bounds().size;
            let mut root = div()
                .id("sharbh-tv-kiosk-root")
                .debug_selector(|| "sharbh-tv-kiosk-root".to_owned())
                .size_full()
                .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                    let ks = &event.keystroke;
                    if this.handle_key_input_full(
                        &ks.key,
                        ks.key_char.as_deref(),
                        ks.modifiers.control,
                        ks.modifiers.platform,
                        ks.modifiers.shift,
                        ks.modifiers.alt,
                    ) {
                        cx.notify();
                    }
                }))
                .child(crate::gpui::kiosk::render_tv_wallboard(
                    self,
                    (f32::from(win_size.width), f32::from(win_size.height)),
                    cx,
                ));
            if let Some(handle) = &self.focus_handle {
                root = root.track_focus(handle);
            }
            return root.into_any_element();
        }
        let frame_start = std::time::Instant::now();
        let prev_profile = self.shell.morph_engine.active_profile();
        let theme_id = self.shell.theme_ref();
        let chrome = self.shell.active_palette();
        let chrome = chrome.chrome();
        let sash_line = crate::gpui::tokens::chrome_border_ref(theme_id, chrome);
        let center = match self.active_stage_overlay {
            None if self.outliner.active => div()
                .flex()
                .flex_col()
                .min_w_0()
                .min_h_0()
                .flex_1()
                .child(crate::gpui::outliner::render_outliner_stage(self, cx))
                .into_any_element(),
            None if self.shell.layout.mode == WorkspaceMode::ThreadFirst => div()
                .flex()
                .flex_col()
                .min_w_0()
                .min_h_0()
                .flex_1()
                .p_3()
                .child(crate::gpui::thread::render_thread_stage(self, cx))
                .into_any_element(),
            None => {
                use crate::gpui::splits::{
                    ResizeHandle, render_horizontal_sash, render_vertical_sash,
                };
                let stacked = self.terminal_split_axis == srx_kit::PaneSplitAxis::Vertical;
                let ratio = self.split_ratio.clamp(MIN_SPLIT_RATIO, MAX_SPLIT_RATIO);
                let entity = cx.entity().downgrade();
                let size_observer = canvas(
                    move |bounds, _, cx| {
                        let w = f32::from(bounds.size.width);
                        let h = f32::from(bounds.size.height);
                        if w > 1.0 && h > 1.0 {
                            let _ = entity.update(cx, |view, _| {
                                view.center_stage_size_px = (w, h);
                            });
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0();
                let mut stage = div().relative().flex().min_w_0().min_h_0().flex_1().p_2();
                stage = if stacked {
                    stage.flex_col()
                } else {
                    stage.flex_row()
                };
                stage = stage.child(size_observer);
                let active_split = self.active_resize == Some(ResizeHandle::CenterSplit);
                if !self.terminal_drawer_open {
                    stage.child(crate::gpui::code::render_code_pane(self, cx))
                } else if self.terminal_maximized {
                    stage.child(crate::gpui::pty::render_terminal_pane(self, cx))
                } else if stacked {
                    stage
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_basis(relative(ratio))
                                .flex_shrink_0()
                                .min_w_0()
                                .min_h_0()
                                .pb_1()
                                .child(crate::gpui::code::render_code_pane(self, cx)),
                        )
                        .child(render_horizontal_sash(
                            "sash-center-split",
                            ResizeHandle::CenterSplit,
                            active_split,
                            chrome.accent_primary,
                            sash_line,
                            cx,
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .min_h_0()
                                .pt_1()
                                .child(crate::gpui::pty::render_terminal_pane(self, cx)),
                        )
                } else {
                    stage
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_basis(relative(ratio))
                                .flex_shrink_0()
                                .min_w_0()
                                .min_h_0()
                                .pr_1()
                                .child(crate::gpui::code::render_code_pane(self, cx)),
                        )
                        .child(render_vertical_sash(
                            "sash-center-split",
                            ResizeHandle::CenterSplit,
                            active_split,
                            chrome.accent_primary,
                            sash_line,
                            cx,
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .min_h_0()
                                .pl_1()
                                .child(crate::gpui::pty::render_terminal_pane(self, cx)),
                        )
                }
                .into_any_element()
            }
            Some(other) => {
                let secondary = match other {
                    MainStageOverlay::Board => self.render_board_overlay(cx).into_any_element(),
                    MainStageOverlay::Roadmap => self.render_roadmap_overlay(cx).into_any_element(),
                    MainStageOverlay::Proposals => {
                        self.render_proposals_overlay(cx).into_any_element()
                    }
                    MainStageOverlay::Report => self.render_report_overlay(cx).into_any_element(),
                    MainStageOverlay::Eval => self.render_eval_overlay(cx).into_any_element(),
                };
                let dock_label = match other {
                    MainStageOverlay::Proposals | MainStageOverlay::Roadmap => {
                        Some("Dock in Inspector")
                    }
                    MainStageOverlay::Report => Some("Open in Settings Overlay"),
                    _ => None,
                };
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .min_h_0()
                    .flex_1()
                    .p_3()
                    .gap_2()
                    .child(
                        div()
                            .id("workbench-subview-header")
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .pb_2()
                            .border_b_1()
                            .border_color(rgba8_to_gpui(sash_line))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .id("btn-back-to-workbench")
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap_1()
                                            .px_2()
                                            .py_1()
                                            .rounded_sm()
                                            .bg(rgba8_to_gpui(chrome.bg_elevated))
                                            .hover(|s| s.bg(rgba8_to_gpui(chrome.bg_hover)))
                                            .text_xs()
                                            .text_color(rgba8_to_gpui(chrome.accent_primary))
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.close_stage_overlay();
                                                cx.notify();
                                            }))
                                            .child(crate::gpui::assets::icon(
                                                "chevron-left",
                                                12.0,
                                                chrome.accent_primary,
                                            ))
                                            .child("Workbench"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgba8_to_gpui(chrome.fg_muted))
                                            .child("/"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(rgba8_to_gpui(chrome.fg_primary))
                                            .child(other.label()),
                                    ),
                            )
                            .when_some(dock_label, |el, label| {
                                el.child(
                                    div()
                                        .id("btn-dock-secondary-tab")
                                        .px_2()
                                        .py_1()
                                        .rounded_sm()
                                        .bg(rgba8_to_gpui(chrome.bg_elevated))
                                        .hover(|s| s.bg(rgba8_to_gpui(chrome.bg_hover)))
                                        .text_xs()
                                        .text_color(rgba8_to_gpui(chrome.accent_primary))
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            match other {
                                                MainStageOverlay::Proposals
                                                | MainStageOverlay::Roadmap => {
                                                    this.inspector_open = true;
                                                    this.inspector_tab = InspectorTab::Plan;
                                                }
                                                MainStageOverlay::Report => {
                                                    this.open_settings_section(
                                                        SettingsSection::Report,
                                                    );
                                                }
                                                _ => {}
                                            }
                                            this.close_stage_overlay();
                                            cx.notify();
                                        }))
                                        .child(label),
                                )
                            }),
                    )
                    .child(
                        div()
                            .id("workbench-subview-scroll")
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .min_w_0()
                            .overflow_y_scroll()
                            .child(secondary),
                    )
                    .into_any_element()
            }
        };

        let mut root = div()
            .id("sharbh-desktop-root")
            .debug_selector(|| "sharbh-desktop-root".to_owned())
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgba8_to_gpui(chrome.bg_canvas))
            .text_color(rgba8_to_gpui(chrome.fg_primary))
            .when(
                self.shell.font_profile().effective != DesktopFontProfile::SystemNative,
                |el| el.font_family(SharedString::from(self.shell.font_profile().ui_family)),
            )
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                if this.update_resize(ev.position) {
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev: &MouseUpEvent, _, cx| {
                    let mut dirty = this.finish_resize();
                    if this.term_dragging {
                        this.term_dragging = false;
                        dirty = true;
                    }
                    if dirty {
                        cx.notify();
                    }
                }),
            )
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let ks = &event.keystroke;
                // Smart macOS clipboard handling inside focused terminal pane.
                if this.active_input == InputTarget::TerminalLive
                    && ks.modifiers.platform
                    && !ks.modifiers.control
                {
                    let lk = ks.key.to_ascii_lowercase();
                    if lk == "c" {
                        if let Some(text) = this.copy_terminal_selection() {
                            cx.write_to_clipboard(ClipboardItem::new_string(text));
                            cx.notify();
                            return;
                        }
                    } else if lk == "v"
                        && let Some(raw) = cx.read_from_clipboard().and_then(|c| c.text())
                    {
                        let res = this.paste_into_terminal(&raw);
                        this.apply_action_status(res);
                        cx.notify();
                        return;
                    }
                }
                if this.handle_key_input_full(
                    &ks.key,
                    ks.key_char.as_deref(),
                    ks.modifiers.control,
                    ks.modifiers.platform,
                    ks.modifiers.shift,
                    ks.modifiers.alt,
                ) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }));
        if let Some(handle) = &self.focus_handle {
            root = root.track_focus(handle);
        }

        let viewport_w_f32 = f32::from(window.bounds().size.width);
        let viewport_w_u32 = viewport_w_f32.max(0.0).round() as u32;
        let clamped_docks = srx_kit::clamp_dock_widths(
            viewport_w_u32,
            !self.sidebar_collapsed,
            self.rail_width_px.max(0.0).round() as u32,
            self.inspector_open,
            self.inspector_width_px.max(0.0).round() as u32,
            4,
            srx_kit::MIN_CENTER_STAGE_WIDTH_PX,
        );
        let center = div()
            .id("center-stage")
            .debug_selector(|| "center-stage".to_owned())
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .child(center);
        let mut middle = div().flex().flex_row().flex_1().min_h_0().min_w_0();
        if !self.sidebar_collapsed && !clamped_docks.rail_collapsed {
            middle = middle
                .child(crate::gpui::rail::render_rail(
                    self,
                    clamped_docks.rail_px as f32,
                    cx,
                ))
                .child(crate::gpui::splits::render_vertical_sash(
                    "sash-rail",
                    crate::gpui::splits::ResizeHandle::Rail,
                    self.active_resize == Some(crate::gpui::splits::ResizeHandle::Rail),
                    chrome.accent_primary,
                    sash_line,
                    cx,
                ));
        }
        middle = middle.child(center);
        if self.inspector_open && !clamped_docks.inspector_collapsed {
            middle = middle
                .child(crate::gpui::splits::render_vertical_sash(
                    "sash-inspector",
                    crate::gpui::splits::ResizeHandle::Inspector,
                    self.active_resize == Some(crate::gpui::splits::ResizeHandle::Inspector),
                    chrome.accent_primary,
                    sash_line,
                    cx,
                ))
                .child(crate::gpui::inspector::render_inspector(
                    self,
                    clamped_docks.inspector_px as f32,
                    cx,
                ));
        }

        let narrow_desktop = viewport_w_f32 < 768.0;
        if !self.distraction_free {
            root = root.child(crate::gpui::chrome::render_titlebar(
                self,
                window.is_fullscreen(),
                viewport_w_f32,
                cx,
            ));
        }
        root = root.child(middle);
        if !self.distraction_free {
            root = root.child(crate::gpui::chrome::render_status_bar(
                self,
                narrow_desktop,
                cx,
            ));
        }

        if let Some(handle) = self.focus_handle.clone() {
            let entity = cx.entity();
            let bounds_cell = self.ime_state.bounds_cell();
            let term_bounds = if self.active_input == InputTarget::TerminalLive {
                self.last_term_bounds_cell.get()
            } else {
                None
            };
            root = root.child(div().absolute().top_0().left_0().w_0().h_0().child(canvas(
                |_, _, _| {},
                move |bounds, (), window, cx| {
                    let effective_bounds = term_bounds.unwrap_or_else(|| {
                        bounds_cell
                            .get()
                            .filter(|b| {
                                b.size.width > gpui::px(1.0) && b.size.height > gpui::px(1.0)
                            })
                            .unwrap_or(bounds)
                    });
                    bounds_cell.set(Some(effective_bounds));
                    window.handle_input(
                        &handle,
                        gpui::ElementInputHandler::new(effective_bounds, entity.clone()),
                        cx,
                    );
                },
            )));
        }

        match self.shell.overlays.top() {
            Some(OverlayKind::ApprovalCard) => {
                root = root.child(crate::gpui::capsule::render_approval_capsule(self, cx));
            }
            Some(OverlayKind::Palette) => {
                root = root.child(crate::gpui::palette::render_palette(self, cx));
            }
            Some(OverlayKind::Modal) => {
                root = root.child(crate::gpui::palette::render_settings(self, cx));
            }
            Some(OverlayKind::MorphPopover) => {
                root = root.child(crate::gpui::palette::render_morph_popover(self, cx));
            }
            None if self.quota_panel.popover_open && !self.approval_capsule_open => {
                root = root.child(crate::gpui::palette::render_quota_popover(self, cx));
            }
            None if self.identity_popover_open && !self.approval_capsule_open => {
                root = root.child(crate::gpui::palette::render_identity_popover(self, cx));
            }
            _ => {}
        }
        if self.pending_thread_join.is_some()
            && self.shell.overlays.top() != Some(OverlayKind::ApprovalCard)
        {
            root = root.child(crate::gpui::capsule::render_thread_join_capsule(self, cx));
        }
        if !self.window_dormant {
            let frame_us = frame_start.elapsed().as_micros().min(u128::from(u64::MAX)) as u64;
            let next_intent = self
                .shell
                .record_frame_time_us(frame_us, self.morph_now_ms());
            if next_intent.profile != prev_profile {
                self.mark_region_dirty(PartRegion::StatusBar);
            }
        }
        root.into_any_element()
    }
}

#[cfg(test)]
#[path = "gpui/tests.rs"]
mod tests;
