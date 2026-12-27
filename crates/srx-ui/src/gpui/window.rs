//! Native GPUI window bootstrap, backdrop policy, and platform probes (`design/reliability.md` Phase 3).

use crate::gpui_app::SharbhDesktopView;
use crate::shell::DesktopShell;
use gpui::{Context, PowerMode, ThermalState, Window, WindowBackgroundAppearance};
use srx_icons::theme::ThemeId;
#[cfg(feature = "gpui-native")]
use {
    crate::daemon::DesktopLiveAction,
    crate::fonts::{
        default_sidecar_font_dirs, load_verified_sidecar_font_bytes, resolve_desktop_font_profile,
    },
    gpui::{
        App, AppContext, AsyncApp, Bounds, SharedString, TitlebarOptions, WeakEntity, WindowBounds,
        WindowOptions, point, px, size,
    },
    srx_kit::PartRegion,
    std::borrow::Cow,
    std::path::PathBuf,
};

/// Returns the active native GPUI backend label for the current target OS.
pub const fn native_backend_label() -> &'static str {
    if cfg!(target_os = "macos") {
        "gpui-metal"
    } else if cfg!(target_os = "windows") {
        "gpui-d3d11"
    } else {
        "gpui-vulkan"
    }
}

/// Resolves the creation-latched [`WindowBackgroundAppearance`] from [`srx_kit::BackdropMode`].
///
/// Never toggled mid-session to preserve Direct-to-Display fast paths (`ADR-0021`).
pub fn resolve_native_window_background(
    backdrop_mode: srx_kit::BackdropMode,
    refresh_mhz: u32,
    requested_profile: Option<srx_proto::FidelityProfile>,
    kiosk_tv: bool,
    theme_id: ThemeId,
    supports_verified_backdrop_blur: bool,
) -> WindowBackgroundAppearance {
    if kiosk_tv || theme_id.is_high_contrast() || theme_id == ThemeId::ShunyaDark {
        return WindowBackgroundAppearance::Opaque;
    }
    let profile = requested_profile.unwrap_or(srx_proto::FidelityProfile::Flat);
    if srx_kit::resolve_backdrop_vibrancy(
        backdrop_mode,
        refresh_mhz,
        None,
        profile,
        supports_verified_backdrop_blur,
    ) {
        WindowBackgroundAppearance::Blurred
    } else {
        WindowBackgroundAppearance::Opaque
    }
}

fn map_gpui_thermal(state: ThermalState) -> srx_kit::ThermalLevel {
    match state {
        ThermalState::Nominal => srx_kit::ThermalLevel::Nominal,
        ThermalState::Fair => srx_kit::ThermalLevel::Fair,
        ThermalState::Serious => srx_kit::ThermalLevel::Serious,
        ThermalState::Critical => srx_kit::ThermalLevel::Critical,
    }
}

impl SharbhDesktopView {
    /// Attaches live GPUI 0.3 display-refresh, thermal, low-power, activation, and visibility observers.
    pub fn attach_native_platform_probes(
        &mut self,
        window: &mut Window,
        cx: &mut Context<'_, Self>,
    ) {
        let now_ms = self.morph_now_ms();
        if let Some(interval) = window.refresh_interval(cx) {
            self.shell.update_display_refresh_mhz(
                DesktopShell::refresh_mhz_from_interval(interval),
                now_ms,
            );
        }
        self.shell
            .update_platform_thermal_state(map_gpui_thermal(cx.thermal_state()), now_ms);
        let probes = srx_sys::detect_host_probes();
        self.shell.update_platform_accessibility(
            probes.os_reduced_motion,
            probes.os_reduced_transparency,
            now_ms,
        );
        if cx.power_mode() == PowerMode::LowPower {
            self.shell.update_platform_low_power(true, now_ms);
        }
        let weak_display = cx.entity().downgrade();
        let display_sub = window.observe_window_display(move |window, cx| {
            let Some(interval) = window.refresh_interval(cx) else {
                return;
            };
            let mhz = DesktopShell::refresh_mhz_from_interval(interval);
            let _ = weak_display.update(cx, |view, cx| {
                let now_ms = view.morph_now_ms();
                view.shell.update_display_refresh_mhz(mhz, now_ms);
                cx.notify();
            });
        });
        let weak_thermal = cx.entity().downgrade();
        let thermal_sub = cx.on_thermal_state_change(move |cx| {
            let thermal = map_gpui_thermal(cx.thermal_state());
            let low_power = cx.power_mode() == PowerMode::LowPower;
            let _ = weak_thermal.update(cx, |view, cx| {
                let now_ms = view.morph_now_ms();
                view.shell.update_platform_thermal_state(thermal, now_ms);
                view.shell.update_platform_low_power(low_power, now_ms);
                cx.notify();
            });
        });
        let activation_sub = cx.observe_window_activation(window, |view, window, cx| {
            view.set_window_dormant(!window.is_window_active());
            cx.notify();
        });
        let visibility_sub =
            cx.observe_window_visibility(window, |view, visibility, window, cx| {
                let dormant = matches!(visibility, gpui::WindowVisibility::Hidden)
                    || !window.is_window_active();
                view.set_window_dormant(dormant);
                cx.notify();
            });
        self.platform_subscriptions.push(display_sub);
        self.platform_subscriptions.push(thermal_sub);
        self.platform_subscriptions.push(activation_sub);
        self.platform_subscriptions.push(visibility_sub);
    }
}

/// Launches the native GPUI desktop window connected to optional `state_dir` and `workspace_root`.
#[cfg(feature = "gpui-native")]
pub fn run_native_window(
    state_dir: Option<PathBuf>,
    workspace_root: Option<PathBuf>,
    kiosk_tv: bool,
    theme_id: ThemeId,
    cvd_safe: bool,
) -> Result<(), String> {
    run_native_window_with_fonts(
        state_dir,
        workspace_root,
        kiosk_tv,
        theme_id,
        cvd_safe,
        None,
    )
}

/// Launches the native GPUI desktop window and registers verified sidecar fonts when requested.
#[cfg(feature = "gpui-native")]
pub fn run_native_window_with_fonts(
    state_dir: Option<PathBuf>,
    workspace_root: Option<PathBuf>,
    kiosk_tv: bool,
    theme_id: ThemeId,
    cvd_safe: bool,
    font_profile: Option<String>,
) -> Result<(), String> {
    run_native_window_with_morph(
        state_dir,
        workspace_root,
        kiosk_tv,
        theme_id,
        cvd_safe,
        font_profile,
        srx_kit::BackdropMode::Auto,
        None,
    )
}

/// Launches the native GPUI desktop window with optional sidecar fonts, backdrop mode, and fidelity pin.
#[cfg(feature = "gpui-native")]
#[allow(clippy::too_many_arguments)]
pub fn run_native_window_with_morph(
    state_dir: Option<PathBuf>,
    workspace_root: Option<PathBuf>,
    kiosk_tv: bool,
    theme_id: ThemeId,
    cvd_safe: bool,
    font_profile: Option<String>,
    backdrop_mode: srx_kit::BackdropMode,
    requested_profile: Option<srx_proto::FidelityProfile>,
) -> Result<(), String> {
    run_native_window_with_morph_level(
        state_dir,
        workspace_root,
        kiosk_tv,
        theme_id,
        cvd_safe,
        font_profile,
        backdrop_mode,
        requested_profile,
        None,
    )
}

#[cfg(feature = "gpui-native")]
#[allow(clippy::too_many_arguments)]
pub fn run_native_window_with_morph_level(
    state_dir: Option<PathBuf>,
    workspace_root: Option<PathBuf>,
    kiosk_tv: bool,
    theme_id: ThemeId,
    cvd_safe: bool,
    font_profile: Option<String>,
    backdrop_mode: srx_kit::BackdropMode,
    requested_profile: Option<srx_proto::FidelityProfile>,
    requested_level_pct: Option<u8>,
) -> Result<(), String> {
    gpui_platform::application()
        .with_quit_mode(gpui::QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            crate::daemon::register_ui_main_thread();
            if std::env::var_os("SRX_STRICT_MAIN_THREAD_IPC").as_deref()
                == Some(std::ffi::OsStr::new("1"))
            {
                crate::daemon::set_strict_main_thread_ipc_guard(true);
            }
            let boot_started = std::time::Instant::now();
            let font_dirs = default_sidecar_font_dirs(std::env::current_exe().ok().as_deref());
            let requested_font_profile = font_profile.clone();
            let bounds = Bounds::centered(None, size(px(1360.0), px(860.0)), cx);
            let dir = state_dir.clone();
            let ws = workspace_root.clone();
            let ws_for_scan = workspace_root.clone();
            #[cfg(target_os = "macos")]
            let titlebar = Some(TitlebarOptions {
                title: Some(SharedString::from("Sharbh")),
                appears_transparent: true,
                traffic_light_position: Some(point(px(14.0), px(14.0))),
            });
            #[cfg(not(target_os = "macos"))]
            let titlebar = Some(TitlebarOptions {
                title: Some(SharedString::from("Sharbh")),
                ..Default::default()
            });
            let initial_refresh_mhz = cx
                .active_display()
                .or_else(|| cx.primary_display())
                .and_then(|d| d.refresh_interval())
                .map(DesktopShell::refresh_mhz_from_interval)
                .unwrap_or(srx_kit::DEFAULT_REFRESH_MHZ);
            let window_background = resolve_native_window_background(
                backdrop_mode,
                initial_refresh_mhz,
                requested_profile,
                kiosk_tv,
                theme_id,
                cfg!(target_os = "macos"),
            );
            let opening = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(880.0), px(560.0))),
                    titlebar,
                    window_background,
                    ..Default::default()
                },
                move |window, cx| {
                    cx.new(|cx| {
                        let handle = cx.focus_handle();
                        // Boot Frame 0 immediately on SystemNative fonts; verify sidecars & scan off-thread.
                        let mut view = SharbhDesktopView::with_workspace_and_fonts_deferred(
                            dir,
                            ws,
                            kiosk_tv,
                            theme_id,
                            cvd_safe,
                            None,
                            &font_dirs,
                        );
                        view.restore_surface_preferences(srx_kit::read_user_global_surface_config());
                        if !kiosk_tv {
                            view.set_surface_config_path(
                                srx_kit::user_global_surface_config_path(),
                            );
                            let _ = view.shell.set_backdrop_mode(backdrop_mode, 0);
                            if let Some(profile) = requested_profile {
                                let pct =
                                    requested_level_pct.unwrap_or_else(|| profile.default_level_pct());
                                let _ = view
                                    .shell
                                    .set_morph_slider(false, pct, Some(profile), 0);
                            }
                        }
                        view.attach_native_platform_probes(window, cx);
                        view.set_focus_handle(handle.clone());
                        view.bootstrap_interactive_window();
                        let open_ms = boot_started.elapsed().as_millis().min(u128::from(u64::MAX)) as u64;
                        view.shell.record_boot_phase_ms("window_open", open_ms);
                        window.focus(&handle, cx);
                        let bg_font_dirs = font_dirs.clone();
                        let bg_font_slug = requested_font_profile.clone();
                        let bg_ws = ws_for_scan.clone();
                        cx.spawn(async move |this: WeakEntity<SharbhDesktopView>, cx: &mut AsyncApp| {
                            // 1. Start persistent 3-lane DaemonWorker and queue initial Refresh (Lane 2).
                            let _ = this.update(cx, |this, cx| {
                                this.pending_deferred_sync = false;
                                this.start_daemon_worker(cx);
                                if this.shell.daemon_state_dir().is_some() {
                                    let _ = this.submit_daemon_action(
                                        DesktopLiveAction::Refresh,
                                        None,
                                        true,
                                    );
                                }
                                this.start_live_stream_loop(cx);
                                cx.notify();
                            });
                            // 2. Run bg_font_verify off-thread BEFORE workspace.rescan().
                            if let Some(slug) = bg_font_slug
                                && slug != "system-native"
                            {
                                let font_t0 = std::time::Instant::now();
                                let font_res = cx
                                    .background_executor()
                                    .spawn(async move {
                                        let resolved = resolve_desktop_font_profile(&slug, &bg_font_dirs);
                                        let raw_bytes = if resolved.sidecar_fonts.is_empty() {
                                            Ok(Vec::new())
                                        } else {
                                            load_verified_sidecar_font_bytes(&resolved)
                                        };
                                        (resolved, raw_bytes)
                                    })
                                    .await;
                                let verify_ms =
                                    font_t0.elapsed().as_millis().min(u128::from(u64::MAX)) as u64;
                                let _ = this.update(cx, |this, cx| {
                                    let (mut resolved, raw_bytes) = font_res;
                                    if let Ok(bytes) = raw_bytes {
                                        if !bytes.is_empty() {
                                            let cows: Vec<Cow<'static, [u8]>> =
                                                bytes.into_iter().map(Cow::Owned).collect();
                                            if let Err(err) = cx.text_system().add_fonts(cows) {
                                                eprintln!(
                                                    "warning: sidecar font registration failed: {err}"
                                                );
                                                resolved = resolve_desktop_font_profile(
                                                    "system-native",
                                                    &[],
                                                );
                                            }
                                        }
                                    } else {
                                        resolved =
                                            resolve_desktop_font_profile("system-native", &[]);
                                    }
                                    this.shell.apply_resolved_font_profile(resolved);
                                    this.shell
                                        .record_boot_phase_ms("bg_font_verify", verify_ms);
                                    this.mark_region_dirty(PartRegion::MainStage);
                                    this.mark_region_dirty(PartRegion::TerminalDock);
                                    cx.notify();
                                });
                            }
                            // 3. Scan workspace off-thread after font verification.
                            if let Some(root) = bg_ws {
                                let scan_t0 = std::time::Instant::now();
                                let scan_res = cx
                                    .background_executor()
                                    .spawn(async move {
                                        crate::workspace::WorkspaceExplorer::scan_dir(&root)
                                    })
                                    .await;
                                let scan_ms =
                                    scan_t0.elapsed().as_millis().min(u128::from(u64::MAX)) as u64;
                                let _ = this.update(cx, |this, cx| {
                                    match scan_res {
                                        Ok(files) => {
                                            let count = files.len();
                                            this.workspace.files = files;
                                            this.shell.boot_state.workspace_scan_deferred = false;
                                            if this.status_message.starts_with("No daemon path set.")
                                                || this.status_message.starts_with("Connecting")
                                            {
                                                this.status_message =
                                                    format!("Indexed {count} workspace files.");
                                            }
                                        }
                                        Err(err) => {
                                            this.status_message =
                                                format!("Workspace scan failed: {err}");
                                        }
                                    }
                                    this.shell.record_boot_phase_ms("workspace_scan", scan_ms);
                                    this.mark_region_dirty(PartRegion::WorkspaceRail);
                                    this.mark_region_dirty(PartRegion::MainStage);
                                    this.mark_region_dirty(PartRegion::StatusBar);
                                    cx.notify();
                                });
                            }
                        })
                        .detach();
                        view
                    })
                },
            );
            cx.spawn(async move |cx| {
                if let Err(err) = opening.await {
                    eprintln!("error: failed to open GPUI window: {err}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
            cx.activate(true);
        });
    Ok(())
}
