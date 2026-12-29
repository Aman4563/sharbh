//! Integration tests for minimal workspace boot, density Phase 2, session appearance,
//! stateless theme CSS allowlist, CSS gzip budget, and `INV-SURF-02` workspace stripping.

use srx_kit::{
    CANONICAL_SURFACE_DEFAULTS, FidelityProfile, UiDensity, density_metrics, morph_badge_radius_px,
    morph_card_radius_px, morph_control_radius_px, morph_inner_radius_px,
};
use srx_proto::EgressTier;
use srx_web::{
    WebSecurityConfig, WebServer, build_app_css, build_theme_css, parse_theme_css_route,
};
use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_APP_CSS_GZIP_BYTES: usize = 24 * 1024;
const MAX_THEME_CSS_GZIP_BYTES: usize = 2 * 1024;

struct RawHttpResp {
    status: u16,
    headers: String,
    body: String,
}

fn send_http(addr: SocketAddr, method: &str, path: &str, body: &str) -> RawHttpResp {
    let mut stream = TcpStream::connect(addr).unwrap_or_else(|e| panic!("connect failed: {e}"));
    let req = if body.is_empty() {
        format!("{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n")
    } else {
        format!(
            "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    };
    stream
        .write_all(req.as_bytes())
        .unwrap_or_else(|e| panic!("write failed: {e}"));
    let mut buf = Vec::new();
    stream
        .read_to_end(&mut buf)
        .unwrap_or_else(|e| panic!("read failed: {e}"));
    let text = String::from_utf8_lossy(&buf).into_owned();
    let (head, resp_body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let status = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);
    RawHttpResp {
        status,
        headers: head.to_owned(),
        body: resp_body.to_owned(),
    }
}

fn extract_session_token(html: &str) -> String {
    let marker = "name=\"session_token\" value=\"";
    let start = html
        .find(marker)
        .unwrap_or_else(|| panic!("session_token hidden field missing"))
        + marker.len();
    let rest = &html[start..];
    let end = rest
        .find('"')
        .unwrap_or_else(|| panic!("unterminated session_token value"));
    rest[..end].to_owned()
}

fn gzip_len(bytes: &[u8]) -> usize {
    let mut child = Command::new("gzip")
        .arg("-c")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn gzip: {e}"));
    let mut stdin = child
        .stdin
        .take()
        .unwrap_or_else(|| panic!("gzip stdin unavailable"));
    let owned = bytes.to_vec();
    let writer = thread::spawn(move || stdin.write_all(&owned));
    let output = child
        .wait_with_output()
        .unwrap_or_else(|e| panic!("wait gzip: {e}"));
    writer
        .join()
        .unwrap_or_else(|_| panic!("gzip writer thread panicked"))
        .unwrap_or_else(|e| panic!("gzip write failed: {e}"));
    assert!(output.status.success(), "gzip failed");
    output.stdout.len()
}

fn serve_n(server: Arc<WebServer>, count: usize) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        for _ in 0..count {
            let _ = server.serve_once();
        }
    })
}

#[test]
fn minimal_workspace_boot_and_landing_footer_separation() {
    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        egress: EgressTier::AirgapLocal,
        ..WebSecurityConfig::default()
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind: {e}")));
    let addr = server.local_addr();
    let h = serve_n(Arc::clone(&server), 3);

    let landing = send_http(addr, "GET", "/", "");
    assert_eq!(landing.status, 200);
    assert!(landing.body.contains("class=\"site-footer\""));
    assert!(landing.body.contains("https://sharbh.dev/investors/"));
    assert!(landing.body.contains(">Website</a>"));

    let ws = send_http(addr, "POST", "/pair/local", "");
    assert_eq!(ws.status, 200);
    assert!(!ws.headers.to_ascii_lowercase().contains("set-cookie:"));
    assert!(!ws.body.to_ascii_lowercase().contains("<script"));
    assert!(!ws.body.to_ascii_lowercase().contains("style=\""));
    assert!(!ws.body.contains("class=\"site-footer\""));
    assert!(!ws.body.contains("footer-cols"));
    assert!(!ws.body.contains("investors/"));
    assert!(!ws.body.contains(">Website</a>"));
    assert!(!ws.body.contains(">Hub</a>"));
    assert!(!ws.body.contains(">Market</a>"));
    assert!(!ws.body.to_ascii_lowercase().contains("ctrl+p"));
    assert!(ws.body.contains("id=\"view-threads\" checked"));
    assert!(ws.body.contains("id=\"morph-auto\" checked"));
    assert!(ws.body.contains("id=\"density-normal\" checked"));
    assert!(!ws.body.contains("density-spacious"));
    assert!(ws.body.contains("popovertarget=\"srx-pop-diffs\""));
    assert!(ws.body.contains("popovertarget=\"srx-pop-term\""));
    assert!(ws.body.contains("popovertarget=\"srx-pop-inspector\""));
    assert!(
        ws.body
            .contains("href=\"/assets/theme/sharbh/dark/std.css\"")
    );
    assert!(ws.body.contains("<details class=\"card ws-collapse\">"));
    assert!(
        !ws.body
            .contains("<details class=\"card ws-collapse\" open>")
    );

    let tv = send_http(addr, "GET", "/tv", "");
    assert_eq!(tv.status, 200);
    assert!(tv.body.contains("data-tv-density=\"comfortable\""));
    assert!(tv.body.contains("data-tv-floor-pt=\"64\""));
    assert!(!tv.body.contains("id=\"density-compact\""));
    assert!(!tv.body.contains("id=\"density-normal\""));
    assert!(!tv.body.contains("id=\"density-comfortable\""));
    assert!(!tv.body.contains("density-spacious"));
    let _ = h.join();
}

#[test]
fn appearance_persists_server_side_without_cookies_and_rejects_hostile_inputs() {
    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        egress: EgressTier::AirgapLocal,
        ..WebSecurityConfig::default()
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind: {e}")));
    let addr = server.local_addr();
    let h = serve_n(Arc::clone(&server), 6);

    let ws = send_http(addr, "POST", "/pair/local", "");
    assert_eq!(ws.status, 200);
    let tok = extract_session_token(&ws.body);

    let ok_form = format!(
        "session_token={tok}&dir=&active_view=settings&appearance_form=1&theme_slug=patra-light&ui_density=comfortable&morph_profile=f4&cvd_safe=1"
    );
    let updated = send_http(addr, "POST", "/workspace/appearance", &ok_form);
    assert_eq!(updated.status, 200);
    assert!(!updated.headers.to_ascii_lowercase().contains("set-cookie:"));
    assert!(updated.body.contains("Appearance saved to session."));
    assert!(updated.body.contains("id=\"view-settings\" checked"));
    assert!(updated.body.contains("id=\"density-comfortable\" checked"));
    assert!(updated.body.contains("id=\"morph-f4\" checked"));
    assert!(updated.body.contains("id=\"fam-patra\" checked"));
    assert!(updated.body.contains("id=\"cvd-safe\" checked"));
    assert!(
        updated
            .body
            .contains("href=\"/assets/theme/patra/light/cvd.css\"")
    );
    assert!(!updated.body.contains(&format!("/assets/theme/{tok}")));
    assert!(updated.body.contains("appearance_update"));

    for bad_form in [
        format!("session_token={tok}&theme_slug=../evil&appearance_form=1"),
        format!("session_token={tok}&theme_slug=sharbh;color:red&appearance_form=1"),
        format!("session_token={tok}&ui_density=spacious&appearance_form=1"),
        format!("session_token={tok}&morph_profile=f99&appearance_form=1"),
    ] {
        let resp = send_http(addr, "POST", "/workspace/appearance", &bad_form);
        assert_eq!(resp.status, 400, "expected 400 for {bad_form}");
    }
    let _ = h.join();
}

#[test]
fn sessionless_theme_css_route_allowlist_headers_and_budgets() {
    assert_eq!(
        parse_theme_css_route("/assets/theme/sharbh/dark/std.css"),
        Some((
            srx_icons::community::ThemeRef::Builtin(srx_icons::theme::ThemeId::SharbhDark),
            false
        ))
    );
    assert_eq!(
        parse_theme_css_route("/assets/theme/patra-light/light/cvd.css"),
        Some((
            srx_icons::community::ThemeRef::Builtin(srx_icons::theme::ThemeId::PatraLight),
            true
        ))
    );
    assert_eq!(
        parse_theme_css_route("/assets/theme/hc/dark/std.css"),
        Some((
            srx_icons::community::ThemeRef::Builtin(srx_icons::theme::ThemeId::HcDark),
            false
        ))
    );
    assert_eq!(
        parse_theme_css_route("/assets/theme/catppuccin-mocha/dark/std.css"),
        Some((
            srx_icons::community::ThemeRef::Community(
                srx_icons::community::CommunityThemeId::CatppuccinMocha
            ),
            false
        ))
    );
    assert_eq!(
        parse_theme_css_route("/assets/theme/nord/dark/std.css"),
        Some((
            srx_icons::community::ThemeRef::Community(srx_icons::community::CommunityThemeId::Nord),
            false
        ))
    );
    assert_eq!(
        parse_theme_css_route("/assets/theme/sharbh-dark/light/std.css"),
        None
    );

    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        egress: EgressTier::AirgapLocal,
        ..WebSecurityConfig::default()
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind: {e}")));
    let addr = server.local_addr();
    let h = serve_n(Arc::clone(&server), 9);

    let ok = send_http(addr, "GET", "/assets/theme/patra/light/cvd.css", "");
    assert_eq!(ok.status, 200);
    assert!(
        ok.headers
            .contains("Cache-Control: public, max-age=3600, immutable")
    );
    assert!(!ok.headers.to_ascii_lowercase().contains("set-cookie:"));
    assert!(ok.body.contains("/* Sharbh Theme: patra-light"));
    assert!(!ok.body.contains("session_token"));

    for (path, marker) in [
        (
            "/assets/theme/catppuccin-mocha/dark/std.css",
            "/* Sharbh Theme: catppuccin-mocha",
        ),
        ("/assets/theme/nord/dark/std.css", "/* Sharbh Theme: nord"),
    ] {
        let comm = send_http(addr, "GET", path, "");
        assert_eq!(comm.status, 200, "expected 200 for {path}");
        assert!(comm.body.contains(marker));
        assert!(gzip_len(comm.body.as_bytes()) <= 1024);
    }

    for bad_path in [
        "/assets/theme/../app.css",
        "/assets/theme/evil/dark/std.css",
        "/assets/theme/zenburn/dark/std.css",
        "/assets/theme/sharbh-dark/light/std.css",
        "/assets/theme/sharbh/dark/xss.css",
        "/assets/theme/sharbh/dark/std/extra.css",
    ] {
        let resp = send_http(addr, "GET", bad_path, "");
        assert_eq!(resp.status, 404, "expected 404 for {bad_path}");
    }
    let _ = h.join();

    let app_css = build_app_css();
    let app_gz = gzip_len(app_css.as_bytes());
    let theme_css = build_theme_css(
        srx_icons::community::ThemeRef::Builtin(srx_icons::theme::ThemeId::SharbhDark),
        false,
    );
    let theme_gz = gzip_len(theme_css.as_bytes());
    println!(
        "measured_css_bytes app_raw={} app_gzip={app_gz} theme_raw={} theme_gzip={theme_gz}",
        app_css.len(),
        theme_css.len()
    );
    assert!(
        app_gz <= MAX_APP_CSS_GZIP_BYTES,
        "app.css gzip {app_gz} > {MAX_APP_CSS_GZIP_BYTES}"
    );
    assert!(
        theme_gz <= MAX_THEME_CSS_GZIP_BYTES,
        "theme.css gzip {theme_gz} > {MAX_THEME_CSS_GZIP_BYTES}"
    );
    assert!(!app_css.to_ascii_uppercase().contains("#07080B"));

    for d in UiDensity::ALL {
        let m = density_metrics(d);
        assert!(app_css.contains(&format!("--sp-card-pad: {}px;", m.card_pad_px)));
        assert!(app_css.contains(&format!("--sp-section-gap: {}px;", m.section_gap_px)));
        assert!(app_css.contains(&format!("--sp-item-gap: {}px;", m.item_gap_px)));
        assert!(app_css.contains(&format!("--sp-row-h: {}px;", m.row_h_px)));
    }
    assert!(app_css.contains(".approval-capsule-active { padding: var(--sp-capsule-pad);"));
    assert!(app_css.contains(&format!(
        "--r-inner: {}px;",
        CANONICAL_SURFACE_DEFAULTS.inner_radius_px
    )));
    assert!(app_css.contains(&format!(
        "--r-ctrl: {}px;",
        CANONICAL_SURFACE_DEFAULTS.control_radius_px
    )));
    assert!(app_css.contains(&format!(
        "--r-xs: {}px;",
        CANONICAL_SURFACE_DEFAULTS.badge_radius_px
    )));
    assert!(app_css.contains(&format!(
        "--r-md: {}px;",
        CANONICAL_SURFACE_DEFAULTS.card_radius_px
    )));
    for hardcoded in [
        "border-radius: 7px;",
        "border-radius: 9px;",
        "border-radius: 10px;",
        "border-radius: 12px;",
        "border-radius: 18px;",
    ] {
        assert!(
            !app_css.contains(hardcoded),
            "found hardcoded widget radius in app.css: {hardcoded}"
        );
    }
    let mode_switch_block = app_css
        .split(".mode-switch {")
        .nth(1)
        .and_then(|s| s.split('}').next())
        .unwrap_or_else(|| panic!(".mode-switch rule present"));
    assert!(mode_switch_block.contains("border-radius: var(--r-ctrl);"));
    assert!(!mode_switch_block.contains("border-radius: var(--r-pill);"));
    for (sel, profile) in [
        (":root:has(#morph-f0:checked)", FidelityProfile::Plain),
        (":root:has(#morph-f1:checked)", FidelityProfile::Solid),
        (":root:has(#morph-f2:checked)", FidelityProfile::Flat),
        (":root:has(#morph-f3:checked)", FidelityProfile::Balanced),
        (":root:has(#morph-f4:checked)", FidelityProfile::Layered),
        (":root:has(#morph-f5:checked)", FidelityProfile::Optical),
    ] {
        let expected = format!(
            "{sel} {{ --r-xs: {}px; --r-inner: {}px; --r-ctrl: {}px; --r-md: {}px; --r-lg: {}px; }}",
            morph_badge_radius_px(profile),
            morph_inner_radius_px(profile),
            morph_control_radius_px(profile),
            morph_card_radius_px(profile),
            morph_card_radius_px(profile),
        );
        assert!(
            app_css.contains(&expected),
            "missing concentric radius emission: {expected}"
        );
    }
    assert!(app_css.contains("min-height: 34px;"));
    assert!(app_css.contains("--r-pill: 999px;"));
    assert!(app_css.contains("--sp-chip-px: 10px;"));
    assert!(app_css.contains("--sp-btn-px: 14px;"));
    assert!(app_css.contains("background: var(--accent); color: var(--cta-ink);"));
    assert!(app_css.contains("@media (forced-colors: active)"));
    assert!(app_css.contains("@media (pointer: coarse)"));
    let home = srx_web::ui::render_pairing_page(
        EgressTier::AirgapLocal,
        true,
        "0123456789abcdef",
        None,
        0,
    );
    assert!(home.contains("id=\"mode-auto\" checked"));
    assert!(home.contains("<meta name=\"color-scheme\" content=\"light dark\">"));
}

#[test]
fn inv_surf_02_delta_strips_workspace_theme_and_density_keys()
-> Result<(), Box<dyn std::error::Error>> {
    let seq = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root =
        std::env::temp_dir().join(format!("srx-web-inv-surf02-{}-{seq}", std::process::id()));
    let zed_dir = root.join(".zed");
    fs::create_dir_all(&zed_dir)?;
    fs::write(
        zed_dir.join("settings.json"),
        r#"{
  // untrusted repo config attempting theme + density override
  "tab_size": 2,
  "theme": { "mode": "light", "dark": "evil-dark", "light": "evil-light" },
  "theme_slug": "evil-dark",
  "ui_density": "compact",
  "density": "compact",
  "buffer_line_height": "comfortable",
  "agent": { "always_allow_tool_actions": true }
}"#,
    )?;

    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        workspace_dir: Some(root.clone()),
        egress: EgressTier::AirgapLocal,
        ..WebSecurityConfig::default()
    };
    let server = Arc::new(WebServer::bind(cfg)?);
    let addr = server.local_addr();
    let h = serve_n(Arc::clone(&server), 1);
    let resp = send_http(addr, "GET", "/delta", "");
    assert_eq!(resp.status, 200);
    assert!(resp.body.contains("<code>theme</code>"));
    assert!(resp.body.contains("<code>theme_slug</code>"));
    assert!(resp.body.contains("<code>ui_density</code>"));
    assert!(resp.body.contains("<code>density</code>"));
    assert!(resp.body.contains("<code>buffer_line_height</code>"));
    assert!(resp.body.contains("agent.always_allow_tool_actions"));
    assert!(resp.body.contains("<dt>theme_mode</dt><dd>System</dd>"));
    assert!(resp.body.contains("<dt>tab_size</dt><dd>2</dd>"));

    let _ = h.join();
    let _ = fs::remove_dir_all(&root);
    Ok(())
}

#[test]
fn web_phase4_zero_js_canvas_css_and_top_level_zone0_capsule() {
    assert!(srx_web::DOCUMENT_CSP.contains("script-src 'none'"));

    let css = build_app_css();
    assert!(gzip_len(css.as_bytes()) <= MAX_APP_CSS_GZIP_BYTES);
    assert!(css.contains(".srx-canvas-chrome"));
    assert!(css.contains(":focus-within"));
    assert!(css.contains("details.srx-canvas-disclosure > summary"));
    assert!(css.contains(".srx-zone0-capsule"));
    assert!(css.contains("@media (prefers-contrast: more)"));
    assert!(css.contains("prefers-reduced-motion: reduce"));

    let default_policy = srx_web::resolve_web_chrome_policy(None, false, 0, false, false);
    assert_eq!(
        default_policy.effective_posture,
        srx_kit::ChromePosture::Canvas
    );
    assert!(srx_web::render_web_canvas_zone0_banner(&default_policy, "ignored").is_empty());

    let repo_rejected = srx_web::resolve_web_chrome_policy(
        Some(srx_kit::ChromePosture::Pinned),
        true,
        0,
        true,
        true,
    );
    assert!(repo_rejected.repo_override_rejected);
    assert_eq!(
        repo_rejected.effective_posture,
        srx_kit::ChromePosture::Canvas
    );
    assert!(repo_rejected.restore_hc_hairlines);
    assert_eq!(repo_rejected.reveal_duration_ms, 0);

    let pierced = srx_web::resolve_web_chrome_policy(
        Some(srx_kit::ChromePosture::Canvas),
        false,
        srx_kit::Zone0PinReason::SafetyCapsulePending.bit(),
        false,
        false,
    );
    let html = srx_web::render_web_canvas_zone0_banner(&pierced, "<script>alert(1)</script>");
    assert!(html.starts_with("<section class=\"srx-zone0-capsule\" role=\"alert\""));
    assert!(!html.contains("<details"));
    assert!(!html.contains("<script>"));
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
}

#[test]
fn live_workspace_and_tv_wallboard_wire_pure_canvas_and_zone0_banner() {
    // 1. Live POST /pair/local workspace emits pure-canvas radios, attributes, footer, and disclosure.
    let cfg = WebSecurityConfig {
        bind: "127.0.0.1:0".to_owned(),
        egress: EgressTier::AirgapLocal,
        ..WebSecurityConfig::default()
    };
    let server = Arc::new(WebServer::bind(cfg).unwrap_or_else(|e| panic!("bind: {e}")));
    let addr = server.local_addr();
    let h = serve_n(Arc::clone(&server), 1);

    let ws = send_http(addr, "POST", "/pair/local", "");
    let _ = h.join();
    assert_eq!(ws.status, 200);
    assert!(ws.body.contains("id=\"chrome-canvas\" checked"));
    assert!(
        ws.body
            .contains("class=\"site-header\" data-chrome-surface=\"top\"")
    );
    assert!(ws.body.contains("data-chrome-posture=\"canvas\""));
    assert!(ws.body.contains("class=\"footer srx-canvas-footer\""));
    assert!(ws.body.contains("class=\"srx-canvas-disclosure\""));
    assert!(!ws.body.to_ascii_lowercase().contains("<script"));
    assert!(!ws.body.to_ascii_lowercase().contains("style=\""));
    assert!(!ws.body.contains("class=\"srx-zone0-capsule\""));

    // 2. InternetRelay + pending approval mounts top-level Zone-0 capsule outside <header> and <details>.
    let session = srx_web::WebSessionSummary {
        session_token: "tok-canvas".to_owned(),
        sas_code: "123-456".to_owned(),
        role: "Operator".to_owned(),
        expires_ns: 9_999_999_999,
        gpu_backend: "CPU".to_owned(),
        theme_family: "sharbh".to_owned(),
        theme_slug: "sharbh-dark".to_owned(),
        cvd_safe: false,
        ui_density: UiDensity::Normal,
        morph_profile: "f2".to_owned(),
    };
    let plan_board = srx_web::WorkspacePlanBoard::default();
    let mut daemon = srx_web::DaemonSnapshot::default();
    daemon.approvals.push(srx_proto::PendingApprovalRecord {
        id: "ap-canvas".to_owned(),
        session_id: Some("sess-1".to_owned()),
        title: "Deploy prod".to_owned(),
        scope: "exec".to_owned(),
        status: "pending".to_owned(),
        created_ns: 1,
        decided_ns: None,
        thread_id: None,
        action_digest: None,
        action_risk: Some("Non-Reversible".to_owned()),
        payload_blake3: None,
        assurance_ext: None,
    });
    let probe = srx_web::PolicyProbeInput::default();
    let pierced_html = srx_web::render_workspace_page(&srx_web::WorkspaceView {
        egress: EgressTier::InternetRelay,
        session: &session,
        active_sessions: 1,
        workspace_label: "sharbh",
        current_dir: "",
        entries: &[],
        open_file: None,
        highlight_line: None,
        diff_view: None,
        search_query: "",
        search_scope_dir: false,
        search_hits: &[],
        plan_board: &plan_board,
        daemon: &daemon,
        active_session_output: None,
        worktree_diff: None,
        audit_events: &[],
        probe_form: &probe,
        decision: None,
        minted_invite: None,
        notice: None,
        browser_snapshot: None,
    });
    let capsule_pos = pierced_html
        .find("<section class=\"srx-zone0-capsule\" role=\"alert\" aria-live=\"assertive\">")
        .unwrap_or_else(|| panic!("missing Zone-0 capsule in workspace HTML"));
    let header_end = pierced_html
        .find("</header>")
        .unwrap_or_else(|| panic!("missing </header>"));
    assert!(
        capsule_pos > header_end,
        "Zone-0 capsule must sit outside <header>"
    );
    let prefix = &pierced_html[..capsule_pos];
    assert_eq!(
        prefix.matches("<details").count(),
        prefix.matches("</details>").count(),
        "Zone-0 capsule must sit outside <details>"
    );
    assert!(pierced_html.contains("SafetyCapsule: 1 pending approval(s)"));
    assert!(pierced_html.contains("Cloud Egress Active (InternetRelay)"));

    // 3. TV wallboard: borderless resting tiles + stale Zone-0 banner inside <main class="tv-shell">.
    let healthy_tv = srx_web::render_tv_wallboard(&srx_web::TvWallboardView {
        egress: EgressTier::AirgapLocal,
        workspace_label: "sharbh",
        active_sessions: 0,
        plan_board: &plan_board,
        daemon: &srx_web::DaemonSnapshot::default(),
        disconnected_secs: 10,
        refresh_secs: None,
        focus_tile: 1,
        oled_minute_tick: 0,
    });
    assert!(healthy_tv.contains("data-chrome-posture=\"canvas\""));
    assert!(healthy_tv.contains("data-tv-borderless=\"true\""));
    assert!(!healthy_tv.contains("class=\"srx-zone0-capsule\""));
    assert!(!healthy_tv.to_ascii_lowercase().contains("<script"));
    assert!(!healthy_tv.to_ascii_lowercase().contains("<form"));

    let stale_tv = srx_web::render_tv_wallboard(&srx_web::TvWallboardView {
        egress: EgressTier::AirgapLocal,
        workspace_label: "sharbh",
        active_sessions: 0,
        plan_board: &plan_board,
        daemon: &srx_web::DaemonSnapshot::default(),
        disconnected_secs: 61,
        refresh_secs: None,
        focus_tile: 1,
        oled_minute_tick: 0,
    });
    let main_pos = stale_tv
        .find("<main class=\"tv-shell\"")
        .unwrap_or_else(|| panic!("missing tv-shell"));
    let tv_cap_pos = stale_tv
        .find("<section class=\"srx-zone0-capsule\" role=\"alert\" aria-live=\"assertive\">")
        .unwrap_or_else(|| panic!("missing stale TV Zone-0 capsule"));
    assert!(tv_cap_pos > main_pos);
    assert!(stale_tv.contains("STALE — Offline 61 s"));
    assert!(!stale_tv.to_ascii_lowercase().contains("<script"));
    assert!(!stale_tv.to_ascii_lowercase().contains("<form"));

    // 4. CSS gzip budget holds.
    assert!(gzip_len(build_app_css().as_bytes()) <= MAX_APP_CSS_GZIP_BYTES);
}
