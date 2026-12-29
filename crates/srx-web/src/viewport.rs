//! Zero-JS strict-CSP SSR supervision view for split-tier browser takeover (`ADR-0037`).
//!
//! Emits zero `<script>`, zero inline `style=`, zero cookies, and zero Web Storage.

use srx_proto::{ViewportSessionDto, ViewportTakeoverStateDto};

fn is_bidi_or_invisible(ch: char) -> bool {
    srx_proto::is_invisible_format(ch)
}

fn esc(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if (ch.is_control() && ch != '\n') || is_bidi_or_invisible(ch) {
            continue;
        }
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Read-only view model rendered by [`render_browser_takeover_page`].
pub struct BrowserTakeoverViewModel<'a> {
    pub session: Option<&'a ViewportSessionDto>,
    pub dirty_rect_count: usize,
    pub byte_len: u64,
    pub status_message: Option<&'a str>,
    pub error_message: Option<&'a str>,
    pub daemon_connected: bool,
}

fn state_label(state: &ViewportTakeoverStateDto) -> String {
    match state {
        ViewportTakeoverStateDto::AgentActive => "AgentActive".to_owned(),
        ViewportTakeoverStateDto::HumanTakeoverRequested {
            requested_ns,
            expires_ns,
        } => format!("HumanTakeoverRequested (req={requested_ns}, exp={expires_ns})"),
        ViewportTakeoverStateDto::HumanTakeoverActive => "HumanTakeoverActive".to_owned(),
        ViewportTakeoverStateDto::Closed => "Closed".to_owned(),
    }
}

/// Renders `GET /browser` as strict zero-JS HTML compatible with `DOCUMENT_CSP`.
pub fn render_browser_takeover_page(vm: &BrowserTakeoverViewModel<'_>) -> String {
    let mut body = String::new();
    body.push_str("<h1>Browser Takeover Supervision</h1>");
    body.push_str(
        "<p><strong>Posture (ADR-0037):</strong> 0 B JS | form-action &#x27;self&#x27; | \
Tier A Allowlist Only | Tier B Fail-Closed | TvKiosk Denied</p>",
    );
    if !vm.daemon_connected {
        body.push_str("<p><strong>Daemon:</strong> disconnected</p>");
    } else {
        body.push_str("<p><strong>Daemon:</strong> connected</p>");
    }
    if let Some(msg) = vm.status_message {
        body.push_str("<p><strong>Status:</strong> ");
        body.push_str(&esc(msg));
        body.push_str("</p>");
    }
    if let Some(err) = vm.error_message {
        body.push_str("<p><strong>Error:</strong> ");
        body.push_str(&esc(err));
        body.push_str("</p>");
    }

    let active_sid = vm.session.map(|s| s.session_id.as_str()).unwrap_or("");
    let esc_sid = esc(active_sid);

    if let Some(sess) = vm.session {
        body.push_str("<h2>Active Viewport Session</h2>");
        body.push_str("<table><tbody>");
        body.push_str(&format!(
            "<tr><th>session_id</th><td>{}</td></tr>\
<tr><th>tier</th><td>{}</td></tr>\
<tr><th>origin</th><td>{}</td></tr>\
<tr><th>viewport</th><td>{}x{}</td></tr>\
<tr><th>frame_seq</th><td>{}</td></tr>\
<tr><th>dirty_rect_count</th><td>{}</td></tr>\
<tr><th>byte_len</th><td>{}</td></tr>\
<tr><th>state</th><td>{}</td></tr>",
            esc(&sess.session_id),
            esc(sess.tier.as_cedar_str()),
            esc(&sess.origin),
            sess.width,
            sess.height,
            sess.frame_seq,
            vm.dirty_rect_count,
            vm.byte_len,
            esc(&state_label(&sess.state)),
        ));
        body.push_str("</tbody></table>");
    } else {
        body.push_str("<p>No active viewport session selected.</p>");
    }

    body.push_str("<h2>Open Viewport Session</h2>");
    body.push_str(
        "<form method=\"post\" action=\"/browser/open\">\
<label>Session ID <input name=\"session_id\" value=\"vp-1\" required></label> \
<label>URL <input name=\"url\" placeholder=\"https://portal.example.com\" required></label> \
<label>Width <input name=\"width\" value=\"1280\"></label> \
<label>Height <input name=\"height\" value=\"720\"></label> \
<button type=\"submit\">Open</button></form>",
    );

    body.push_str("<h2>Session Controls</h2>");
    body.push_str(&format!(
        "<form method=\"post\" action=\"/browser/pull\">\
<input name=\"session_id\" value=\"{esc_sid}\" placeholder=\"session_id\" required> \
<button type=\"submit\">Pull Frame</button></form>"
    ));
    body.push_str(&format!(
        "<form method=\"post\" action=\"/browser/takeover\">\
<input name=\"session_id\" value=\"{esc_sid}\" placeholder=\"session_id\" required> \
<input type=\"hidden\" name=\"accept\" value=\"false\"> \
<button type=\"submit\">Request Takeover</button></form>"
    ));
    body.push_str(&format!(
        "<form method=\"post\" action=\"/browser/takeover\">\
<input name=\"session_id\" value=\"{esc_sid}\" placeholder=\"session_id\" required> \
<input type=\"hidden\" name=\"accept\" value=\"true\"> \
<button type=\"submit\">Accept Takeover</button></form>"
    ));
    body.push_str(&format!(
        "<form method=\"post\" action=\"/browser/input\">\
<input name=\"session_id\" value=\"{esc_sid}\" placeholder=\"session_id\" required> \
<select name=\"kind\"><option value=\"click\">click</option><option value=\"move\">move</option>\
<option value=\"type\">type</option><option value=\"text\">text</option>\
<option value=\"key\">key</option><option value=\"scroll\">scroll</option>\
<option value=\"pinch\">pinch</option></select> \
<input name=\"payload_json\" value=\"{{}}\" required> \
<button type=\"submit\">Send Input</button></form>"
    ));
    body.push_str(&format!(
        "<form method=\"post\" action=\"/browser/resume\">\
<input name=\"session_id\" value=\"{esc_sid}\" placeholder=\"session_id\" required> \
<button type=\"submit\">Resume Agent</button></form>"
    ));
    body.push_str(&format!(
        "<form method=\"post\" action=\"/browser/close\">\
<input name=\"session_id\" value=\"{esc_sid}\" placeholder=\"session_id\" required> \
<button type=\"submit\">Close Session</button></form>"
    ));

    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<title>Browser Takeover · Sharbh</title></head>\
<body><nav><a href=\"/\">Workspace</a> | <a href=\"/roam\">Roam</a> | \
<a href=\"/browser\">Browser</a> | <a href=\"/spaces\">Spaces</a></nav><main>{body}</main></body></html>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_proto::ViewportTierDto;

    #[test]
    fn renders_zero_js_page_with_all_six_forms_and_escaping() {
        let sess = ViewportSessionDto {
            session_id: "vp-1".to_owned(),
            tier: ViewportTierDto::TierA,
            origin: "https://portal.example.com/<script>alert(1)</script>\u{202E}".to_owned(),
            width: 1280,
            height: 720,
            frame_seq: 4,
            state: ViewportTakeoverStateDto::HumanTakeoverActive,
        };
        let html = render_browser_takeover_page(&BrowserTakeoverViewModel {
            session: Some(&sess),
            dirty_rect_count: 1,
            byte_len: 68,
            status_message: Some("ok <b>done</b>"),
            error_message: Some("err\u{202E}\"'"),
            daemon_connected: true,
        });
        let lower = html.to_ascii_lowercase();
        assert!(!lower.contains("<script"));
        assert!(!lower.contains("style="));
        assert!(!html.contains('\u{202E}'));
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(html.contains("HumanTakeoverActive"));
        assert!(html.contains("TierA"));
        assert!(html.contains("href=\"/spaces\""));
        assert!(html.contains("value=\"text\""));
        assert!(html.contains("value=\"move\""));
        for action in [
            "action=\"/browser/open\"",
            "action=\"/browser/pull\"",
            "action=\"/browser/takeover\"",
            "action=\"/browser/input\"",
            "action=\"/browser/resume\"",
            "action=\"/browser/close\"",
        ] {
            assert!(html.contains(action), "missing form action {action}");
        }
    }

    #[test]
    fn adr0034_viewport_esc_strips_fillers_and_tag_chars() {
        assert_eq!(
            esc("a\u{180E}\u{2028}\u{3164}\u{FFA0}\u{FFF9}\u{E0061}\nb"),
            "a\nb"
        );
    }
}
