//! Zero-JS strict-CSP SSR views for Pi Roam parity (`FF-242`, `FF-248`, `INV-SURF-06`).
//!
//! Emits zero `<script>`, zero inline `style=`, zero cookies, and zero Web Storage.

use srx_kit::ROAM_ONBOARDING_STEPS;

fn esc(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_control() && ch != '\n' {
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

fn page_shell(title: &str, body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>{} · Sharbh Roam</title></head>\
<body><nav><a href=\"/roam\">Home</a> | <a href=\"/places\">Places</a> | <a href=\"/inbox\">Inbox</a> | \
<a href=\"/invites\">Invites</a> | <a href=\"/steps\">Steps</a> | <a href=\"/session-info\">Session Info</a> | \
<a href=\"/canvas\">Canvas</a> | <a href=\"/widgets\">Widgets</a> | <a href=\"/search\">Search</a> | \
<a href=\"/tv\">TV</a></nav><main>{body}</main></body></html>",
        esc(title)
    )
}

/// Renders `GET /roam` (Home launcher + 12-step **Craft Your Sharbh** onboarding).
pub fn render_roam_home(completed_mask: u32, start_app: &str) -> String {
    let mut steps_html = String::new();
    for (idx, label) in ROAM_ONBOARDING_STEPS.iter().enumerate() {
        let done = (completed_mask & (1u32 << idx)) != 0;
        let mark = if done { "[done]" } else { "[todo]" };
        steps_html.push_str(&format!("<li>{mark} {}. {}</li>", idx + 1, esc(label)));
    }
    page_shell(
        "Home",
        &format!(
            "<h1>Sharbh Roam Home</h1><p>Start view: <code>{}</code> · Zero-JS strict CSP.</p>\
<section><h2>App Launcher</h2><ul><li><a href=\"/places\">Places &amp; Things</a></li>\
<li><a href=\"/canvas\">Collaborative Canvas</a></li><li><a href=\"/widgets\">Declarative Widgets</a></li>\
<li><a href=\"/inbox\">Unified Request Inbox</a></li></ul></section>\
<section><h2>Craft Your Sharbh (12 Steps)</h2><ol>{steps_html}</ol></section>",
            esc(start_app)
        ),
    )
}

/// Renders `GET /places` (Places & Things tree, content vs config toggle, Pinned, Archive).
pub fn render_roam_places(show_all_things: bool) -> String {
    let mode_lbl = if show_all_things {
        "All Things (Content + Config)"
    } else {
        "Content First"
    };
    page_shell(
        "Places",
        &format!(
            "<h1>Places &amp; Things</h1><p>View: <strong>{mode_lbl}</strong></p>\
<p><a href=\"/places?all=1\">Show all things</a> | <a href=\"/places\">Content only</a></p>\
<form method=\"post\" action=\"/places/create\"><label>New Place <input name=\"title\" required></label>\
<button type=\"submit\">Create Place</button></form>\
<section><h2>Global</h2><p>Inherited defaults flow down unless overridden or disabled.</p></section>"
        ),
    )
}

/// Renders `GET /inbox` (Unified Request Inbox: Question, Elevation, MakeThing, SignIn).
pub fn render_roam_inbox(pending_count: usize) -> String {
    page_shell(
        "Inbox",
        &format!(
            "<h1>Unified Request Inbox</h1><p>Pending requests: <strong>{pending_count}</strong></p>\
<p>Agent Admin elevations require explicit human ApprovalReceipt.</p>\
<ul><li>No unverified automatic grants allowed.</li></ul>"
        ),
    )
}

/// Renders `GET /invites` (Scoped invite link builder + 4-rung role matrix).
pub fn render_roam_invites() -> String {
    page_shell(
        "Invites & Roles",
        "<h1>Invites &amp; Roles</h1>\
<p>Roles: <code>Viewer</code> &lt; <code>Participant</code> &lt; <code>Editor</code> &lt; <code>Admin</code> (invite links never grant Admin directly).</p>\
<form method=\"post\" action=\"/invites/create\">\
<label>Role <select name=\"role\"><option>viewer</option><option selected>participant</option><option>editor</option></select></label>\
<label>TTL secs <input name=\"ttl_secs\" type=\"number\" value=\"3600\"></label>\
<label>Max uses <input name=\"max_uses\" type=\"number\" value=\"0\"></label>\
<button type=\"submit\">Create Invite (/r/&lt;slug&gt;)</button></form>",
    )
}

/// Renders `GET /steps` (Agent run Steps timeline).
pub fn render_roam_steps() -> String {
    page_shell(
        "Steps",
        "<h1>Agent Steps Timeline</h1><ol><li>Hydrate Place &amp; inherited Things (done)</li>\
<li>Verify Cedar &amp; 4-rung role ticks (done)</li></ol>",
    )
}

/// Renders `GET /session-info` (6-tab inspector: Overview, Trace, Prompt, Context, Data, Tasks).
pub fn render_roam_session_info() -> String {
    page_shell(
        "Session Info",
        "<h1>Session Info (6 Tabs)</h1>\
<details open><summary>Overview</summary><p>Single-host pure-Rust control plane.</p></details>\
<details><summary>Trace</summary><p>Correlated via EXT_TAG_TRACE_CTX.</p></details>\
<details><summary>Prompt</summary><p>Lean system prompt + active Place instructions.</p></details>\
<details><summary>Context</summary><p>Read-only context summary and pending Inbox count.</p></details>\
<details><summary>Data</summary><p>KERNEL_V12 STRICT SQLite tables.</p></details>\
<details><summary>Tasks</summary><p>No stuck background tasks.</p></details>",
    )
}

/// Renders `GET /canvas` (Collaborative Canvas SVG preview + note-to-agent form).
pub fn render_roam_canvas() -> String {
    page_shell(
        "Canvas",
        "<h1>Collaborative Canvas</h1>\
<svg viewBox=\"0 0 400 180\" role=\"img\" aria-label=\"Shared Canvas\">\
<rect x=\"1\" y=\"1\" width=\"398\" height=\"178\" fill=\"none\" stroke=\"currentColor\"/></svg>\
<form method=\"post\" action=\"/canvas/op\"><label>Note to Agent <input name=\"text\" required></label>\
<button type=\"submit\">Send Snapshot Note</button></form>",
    )
}

/// Renders `GET /widgets` (Declarative zero-JS widgets with explicit download confirmation).
pub fn render_roam_widgets() -> String {
    page_shell(
        "Widgets",
        "<h1>Declarative Widgets (0 B JS)</h1>\
<p>All widgets render as declarative UiSlotTree cards with zero arbitrary iframe JavaScript.</p>\
<p>Downloads require explicit user confirmation.</p>",
    )
}

/// Renders `GET /search` (Cross-session scrubbed committed message search).
pub fn render_roam_search(query: &str) -> String {
    page_shell(
        "Message Search",
        &format!(
            "<h1>Message Search</h1><form method=\"get\" action=\"/search\">\
<label>Query <input name=\"q\" value=\"{}\"></label><button type=\"submit\">Search</button></form>\
<p>Searches scrubbed committed text without waking idle session workers.</p>",
            esc(query)
        ),
    )
}

#[cfg(test)]
mod roam_web_tests {
    use super::*;

    #[test]
    fn all_roam_ssr_pages_emit_zero_js_zero_inline_style_and_zero_storage() {
        let pages = [
            render_roam_home(0b11, "home"),
            render_roam_places(false),
            render_roam_inbox(2),
            render_roam_invites(),
            render_roam_steps(),
            render_roam_session_info(),
            render_roam_canvas(),
            render_roam_widgets(),
            render_roam_search("<script>alert(1)</script>"),
        ];
        for html in &pages {
            assert!(!html.contains("<script"));
            assert!(!html.contains("style="));
            assert!(!html.contains("localStorage"));
            assert!(!html.contains("indexedDB"));
            assert!(!html.contains("serviceWorker"));
        }
    }
}
