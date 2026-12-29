//! Phase 3 pure-canvas chrome budget and `Zone-0` pierce tests for `srx-tui` (`design/minimal.md`).

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use srx_icons::theme::OutputCapability;
use srx_kernel::PathRedactionContext;
use srx_kit::ChromePosture;
use srx_tui::{LayoutMode, TuiApp, TuiPane, handle_key_event, render_app};

fn render_text(app: &TuiApp, width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut term = Terminal::new(backend).unwrap_or_else(|e| panic!("terminal: {e}"));
    term.draw(|f| render_app(f, app))
        .unwrap_or_else(|e| panic!("draw: {e}"));
    let buf = term.backend().buffer();
    let mut out = String::new();
    for y in 0..height {
        for x in 0..width {
            out.push_str(buf[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

#[test]
fn canvas_default_hides_bottom_hint_and_outer_borders_on_color_terminal() {
    let mut app = TuiApp::new();
    app.output_cap = OutputCapability::TrueColor;
    assert_eq!(app.layout_mode, LayoutMode::Minimal);
    assert_eq!(app.minimal_shell.posture, ChromePosture::Canvas);

    let policy = app.resolved_chrome_policy();
    assert!(policy.mask.hide_status_bar);
    assert!(policy.mask.hide_outer_borders);

    let canvas = render_text(&app, 80, 24);
    assert!(!canvas.contains("[/] cmd  [Ctrl+P] palette  [Tab] pane  [?] help"));
    assert!(!canvas.contains('┌') && !canvas.contains('╭'));

    // Switching to Pinned restores both outer box borders and bottom hint row.
    app.set_chrome_posture(ChromePosture::Pinned);
    let pinned = render_text(&app, 80, 24);
    assert!(pinned.contains("[/] cmd  [Ctrl+P] palette  [Tab] pane  [?] help"));
    assert!(pinned.contains('┌') || pinned.contains('╭'));
}

#[test]
fn no_color_restores_ascii_borders_for_accessibility_floor() {
    let mut app = TuiApp::new();
    app.output_cap = OutputCapability::NoColor;
    assert_eq!(app.minimal_shell.posture, ChromePosture::Canvas);

    let policy = app.resolved_chrome_policy();
    assert!(policy.restore_hc_hairlines);
    assert!(!policy.mask.hide_outer_borders);

    let screen = render_text(&app, 80, 24);
    assert!(
        screen.contains('┌') || screen.contains('+'),
        "expected border restoration under NoColor:\n{screen}"
    );
}

#[test]
fn alt_s_peeks_status_bar_and_esc_dismisses_it() {
    let mut app = TuiApp::new();
    app.output_cap = OutputCapability::TrueColor;
    let ctx = PathRedactionContext::default();

    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Char('s'), KeyModifiers::ALT),
        &ctx,
        None,
        None,
    );
    assert!(app.status_bar_peek_open);
    let peeked = render_text(&app, 80, 24);
    assert!(peeked.contains("[/] cmd  [Ctrl+P] palette  [Tab] pane  [?] help"));

    handle_key_event(
        &mut app,
        KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE),
        &ctx,
        None,
        None,
    );
    assert!(!app.status_bar_peek_open);
    let closed = render_text(&app, 80, 24);
    assert!(!closed.contains("[/] cmd  [Ctrl+P] palette  [Tab] pane  [?] help"));
}

#[test]
fn editor_hides_df_badge_even_when_distraction_free_enabled() {
    let mut app = TuiApp::new();
    app.output_cap = OutputCapability::TrueColor;
    app.active_pane = TuiPane::Editor;
    app.editor.distraction_free = true;

    let screen = render_text(&app, 80, 24);
    assert!(
        !screen.contains("[DF]"),
        "noisy [DF] badge must not render:\n{screen}"
    );
}

#[test]
fn pending_approval_pierces_canvas_mode_unconditionally() {
    use srx_proto::{ApprovalCard, ContentDigest, SessionId, Sha256Digest};
    use srx_tui::ApprovalModal;

    let mut app = TuiApp::new();
    app.output_cap = OutputCapability::TrueColor;
    app.set_chrome_posture(ChromePosture::Canvas);
    let mut modal = ApprovalModal::new(ApprovalCard {
        request_id: [1u8; 16],
        session_id: SessionId([2u8; 16]),
        worktree_label: "wt-main".to_owned(),
        agent_label: "agent-1".to_owned(),
        action_digest: ContentDigest([3u8; 32]),
        challenge_nonce: [4u8; 32],
        card_display_digest: Sha256Digest([5u8; 32]),
        determining_policy_ids: vec!["inv-5-egress-require-approval".to_owned()],
        scope_summary: "exec shell".to_owned(),
        command_preview: "cargo test".to_owned(),
        diff_hunks: Vec::new(),
        impacted_file_count: 1,
        impacted_symbol_count: 1,
        top_impacted_paths: vec!["src/lib.rs".to_owned()],
        action_risk: 2,
        reversible: true,
        tainted: false,
        session_scope_eligible: true,
        prompt_options: vec!["Allow once".to_owned(), "Deny".to_owned()],
        arming_deadzone_ms: 400,
        expires_ns: 9_999_999_999,
    });
    modal.minimized = true;
    app.approval_modal = Some(modal);

    assert!(app.has_pending_approval());
    assert!(app.resolved_chrome_policy().zone0_pierced);
    let screen = render_text(&app, 80, 24);
    assert!(
        screen.contains("[APPROVAL PENDING (Alt+A)]"),
        "expected pending approval beacon in row 0:\n{screen}"
    );
}
