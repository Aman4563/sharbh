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
<body><nav><a href=\"/roam\">Home</a> | <a href=\"/places\">Places</a> | <a href=\"/roam/plugins\">Plugins</a> | <a href=\"/inbox\">Inbox</a> | \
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

/// Renders `GET /roam/plugins` (44 built-in + installed plugins, verdicts, zero-JS toggle forms).
pub fn render_roam_plugins(
    plugins: &[srx_proto::RoamPluginRowDto],
    is_operator: bool,
) -> String {
    let mut rows = String::new();
    for p in plugins {
        let state = format!("{:?}", p.verdict);
        let action = if is_operator && !p.required && p.verdict != srx_proto::RoamPluginVerdict::Refused && p.verdict != srx_proto::RoamPluginVerdict::Shadowed {
            let next_val = if p.enabled { "false" } else { "true" };
            let btn_lbl = if p.enabled { "Disable" } else { "Enable" };
            format!(
                "<form method=\"post\" action=\"/roam/plugins/toggle\">\
<input type=\"hidden\" name=\"name\" value=\"{}\">\
<input type=\"hidden\" name=\"enabled\" value=\"{next_val}\">\
<button type=\"submit\">{btn_lbl}</button></form>",
                esc(&p.name)
            )
        } else if p.required {
            "<span>Required</span>".to_owned()
        } else {
            String::new()
        };
        rows.push_str(&format!(
            "<tr><td><code>{}</code></td><td>{}</td><td>{state}</td><td>{}</td><td>{action}</td></tr>",
            esc(&p.name),
            esc(&p.title),
            esc(&p.description)
        ));
    }
    page_shell(
        "Plugins",
        &format!(
            "<h1>Roam Plugins ({})</h1><p>Manifests are validated without executing plugin code.</p>\
<table><thead><tr><th>Name</th><th>Title</th><th>State</th><th>Description</th><th>Action</th></tr></thead>\
<tbody>{rows}</tbody></table>",
            plugins.len()
        ),
    )
}

/// Renders `GET /places` with live `srxd` places/things data.
pub fn render_roam_places_live(
    show_all_things: bool,
    places: &[srx_proto::RoamPlaceDto],
    things: &[srx_proto::RoamThingDto],
) -> String {
    let mode_lbl = if show_all_things {
        "All Things (Content + Config)"
    } else {
        "Content First"
    };
    let mut list = String::new();
    for p in places {
        list.push_str(&format!(
            "<li><code>{}</code> — {} {}</li>",
            esc(&p.place_id),
            esc(&p.title),
            if p.archived { "[archived]" } else { "" }
        ));
    }
    if list.is_empty() {
        list.push_str("<li><code>global</code> — Global (inherited defaults)</li>");
    }
    page_shell(
        "Places",
        &format!(
            "<h1>Places &amp; Things</h1><p>View: <strong>{mode_lbl}</strong> · {} thing(s)</p>\
<p><a href=\"/places?all=1\">Show all things</a> | <a href=\"/places\">Content only</a></p>\
<form method=\"post\" action=\"/places/create\"><label>New Place <input name=\"title\" required></label>\
<button type=\"submit\">Create Place</button></form>\
<ul>{list}</ul>",
            things.len()
        ),
    )
}

/// Renders `GET /inbox` with live pending items from `srxd`.
pub fn render_roam_inbox_live(items: &[srx_proto::RoamInboxItemDto]) -> String {
    let pending = items.iter().filter(|i| i.status == "pending").count();
    let mut html = String::new();
    for i in items {
        html.push_str(&format!(
            "<li><code>{}</code> — {} ({})</li>",
            esc(&i.request_id),
            esc(&i.title),
            esc(&i.status)
        ));
    }
    if html.is_empty() {
        html.push_str("<li>No pending requests.</li>");
    }
    page_shell(
        "Inbox",
        &format!(
            "<h1>Unified Request Inbox</h1><p>Pending requests: <strong>{pending}</strong></p>\
<p>Agent Admin elevations require explicit human ApprovalReceipt.</p><ul>{html}</ul>"
        ),
    )
}

/// Renders `GET /invites` with live invites from `srxd`.
pub fn render_roam_invites_live(invites: &[srx_proto::RoamInviteDto]) -> String {
    let mut html = String::new();
    for inv in invites {
        html.push_str(&format!(
            "<li><code>/r/{}</code> — place={} role={:?} uses={}/{}</li>",
            esc(&inv.slug),
            esc(&inv.scope_place_id),
            inv.role,
            inv.used_count,
            inv.max_uses
        ));
    }
    if html.is_empty() {
        html.push_str("<li>No invites created yet.</li>");
    }
    page_shell(
        "Invites & Roles",
        &format!(
            "<h1>Invites &amp; Roles</h1>\
<p>Roles: <code>Viewer</code> &lt; <code>Participant</code> &lt; <code>Editor</code> &lt; <code>Admin</code> (invite links never grant Admin directly).</p>\
<form method=\"post\" action=\"/invites/create\">\
<label>Role <select name=\"role\"><option>viewer</option><option selected>participant</option><option>editor</option></select></label>\
<label>TTL secs <input name=\"ttl_secs\" type=\"number\" value=\"3600\"></label>\
<label>Max uses <input name=\"max_uses\" type=\"number\" value=\"0\"></label>\
<button type=\"submit\">Create Invite (/r/&lt;slug&gt;)</button></form><ul>{html}</ul>"
        ),
    )
}

/// Renders `GET /search` with live hits from `srxd`.
pub fn render_roam_search_live(query: &str, hits: &[srx_proto::RoamMessageHitDto]) -> String {
    let mut html = String::new();
    for h in hits {
        html.push_str(&format!(
            "<li><code>{}</code> [{}]: {}</li>",
            esc(&h.session_id),
            esc(&h.sender_label),
            esc(&h.snippet)
        ));
    }
    page_shell(
        "Message Search",
        &format!(
            "<h1>Message Search</h1><form method=\"get\" action=\"/search\">\
<label>Query <input name=\"q\" value=\"{}\"></label><button type=\"submit\">Search</button></form>\
<p>Searches scrubbed committed text without waking idle session workers.</p><ul>{html}</ul>",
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
            render_roam_plugins(&[], true),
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
