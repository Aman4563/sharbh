//! Zero-JS strict-CSP SSR supervision view for verified execution (`ADR-0038`).
//!
//! Emits zero `<script>`, zero inline `style=`, zero cookies, and zero Web Storage.

fn esc(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if (ch.is_control() && ch != '\n')
            || srx_proto::is_invisible_format(ch)
            || srx_proto::is_bidi_override(ch)
        {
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

/// Read-only view model rendered by [`render_frontier_page`].
pub struct FrontierViewModel<'a> {
    pub session_hex: &'a str,
    pub branch_hex: &'a str,
    pub replay_turns: &'a [serde_json::Value],
    pub outbox_entries: &'a [serde_json::Value],
    pub local_rules: &'a [serde_json::Value],
    pub status_message: Option<&'a str>,
    pub error_message: Option<&'a str>,
    pub daemon_connected: bool,
}

/// Renders `GET /frontier` as strict zero-JS HTML compatible with `DOCUMENT_CSP`.
pub fn render_frontier_page(vm: &FrontierViewModel<'_>) -> String {
    let mut body = String::new();
    body.push_str("<h1>Frontier Verified Execution</h1>");
    body.push_str(
        "<p><strong>Posture (ADR-0038):</strong> 0 B JS | form-action &#x27;self&#x27; | \
Operator Role Required for Mutations | Fail-Closed</p>",
    );
    body.push_str(if vm.daemon_connected {
        "<p><strong>Daemon:</strong> connected</p>"
    } else {
        "<p><strong>Daemon:</strong> disconnected</p>"
    });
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

    let esc_session = esc(vm.session_hex);
    let esc_branch = esc(vm.branch_hex);

    body.push_str("<h2>Replay Tape (v2)</h2>");
    if vm.replay_turns.is_empty() {
        body.push_str("<p>No replay turns loaded.</p>");
    } else {
        body.push_str("<table><thead><tr><th>turn_seq</th><th>exec_mode</th></tr></thead><tbody>");
        for turn in vm.replay_turns {
            let seq = turn["turn_seq"].as_u64().unwrap_or(0);
            let mode = turn["exec_mode"].as_str().unwrap_or("unknown");
            body.push_str(&format!("<tr><td>{seq}</td><td>{}</td></tr>", esc(mode)));
        }
        body.push_str("</tbody></table>");
    }

    body.push_str("<h2>Shadow Outbox</h2>");
    if vm.outbox_entries.is_empty() {
        body.push_str("<p>No shadow outbox entries loaded.</p>");
    } else {
        body.push_str(
            "<table><thead><tr><th>tool_name</th><th>state</th>\
<th>readOnlyHint ignored</th></tr></thead><tbody>",
        );
        for entry in vm.outbox_entries {
            let tool = entry["tool_name"].as_str().unwrap_or("unknown");
            let state = entry["state"].as_str().unwrap_or("unknown");
            let ignored = entry["mcp_read_only_hint_ignored"]
                .as_bool()
                .unwrap_or(true);
            body.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{ignored}</td></tr>",
                esc(tool),
                esc(state)
            ));
        }
        body.push_str("</tbody></table>");
    }
    body.push_str(&format!(
        "<form method=\"post\" action=\"/frontier/outbox/discard\">\
<label>Session ID <input name=\"session_id\" value=\"{esc_session}\" placeholder=\"32 hex chars\" required></label> \
<label>Keep Branch ID <input name=\"keep_branch_id\" value=\"{esc_branch}\" placeholder=\"32 hex chars\" required></label> \
<button type=\"submit\">Discard Sibling Outboxes</button></form>"
    ));

    body.push_str("<h2>Local AST Rules</h2>");
    if vm.local_rules.is_empty() {
        body.push_str("<p>No local AST rules loaded.</p>");
    } else {
        body.push_str(
            "<table><thead><tr><th>rule_id</th><th>state</th><th>trust_rank</th></tr></thead><tbody>",
        );
        for rule in vm.local_rules {
            let id = rule["rule_id"].as_str().unwrap_or("unknown");
            let state = rule["state"].as_str().unwrap_or("unknown");
            let rank = rule["trust_rank"].as_str().unwrap_or("unknown");
            body.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
                esc(id),
                esc(state),
                esc(rank)
            ));
        }
        body.push_str("</tbody></table>");
    }
    body.push_str(
        "<form method=\"post\" action=\"/frontier/rules/promote\">\
<label>Rule ID <input name=\"rule_id\" placeholder=\"rule-id\" required></label> \
<label>Detector ID <input name=\"detector_id\" placeholder=\"detector-id\" required></label> \
<label>Clean digest <input name=\"clean_control_digest\" placeholder=\"64 hex chars\" required></label> \
<label>Planted digest <input name=\"planted_positive_digest\" placeholder=\"64 hex chars\" required></label> \
<label><input type=\"checkbox\" name=\"clean_control_ok\" value=\"1\"> Clean control OK</label> \
<label><input type=\"checkbox\" name=\"planted_positive_ok\" value=\"1\"> Planted positive OK</label> \
<label><input type=\"checkbox\" name=\"bucket_deterministic\" value=\"1\"> Deterministic bucket</label> \
<button type=\"submit\">Promote Rule</button></form>",
    );
    body.push_str(
        "<form method=\"post\" action=\"/frontier/rules/quarantine\">\
<label>Rule ID <input name=\"rule_id\" placeholder=\"rule-id\" required></label> \
<button type=\"submit\">Quarantine Rule</button></form>",
    );

    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<title>Frontier · Sharbh</title></head>\
<body><nav><a href=\"/\">Workspace</a> | <a href=\"/roam\">Roam</a> | \
<a href=\"/browser\">Browser</a> | <a href=\"/spaces\">Spaces</a> | \
<a href=\"/frontier\">Frontier</a></nav><main>{body}</main></body></html>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_zero_js_frontier_page_with_escaping_and_forms() {
        let turns = vec![serde_json::json!({
            "turn_seq": 3,
            "exec_mode": "stub_replayed"
        })];
        let entries = vec![serde_json::json!({
            "tool_name": "gh<script>alert(1)</script>\u{202E}\u{E0041}\u{00AD}",
            "state": "trapped",
            "mcp_read_only_hint_ignored": true
        })];
        let rules = vec![serde_json::json!({
            "rule_id": "no-unwrap",
            "state": "draft",
            "trust_rank": "verified_artifact"
        })];
        let html = render_frontier_page(&FrontierViewModel {
            session_hex: "11111111111111111111111111111111",
            branch_hex: "22222222222222222222222222222222",
            replay_turns: &turns,
            outbox_entries: &entries,
            local_rules: &rules,
            status_message: Some("ok <b>done</b>"),
            error_message: Some("err\u{202E}\"'"),
            daemon_connected: true,
        });
        let lower = html.to_ascii_lowercase();
        assert!(!lower.contains("<script"));
        assert!(!lower.contains("style="));
        assert!(!html.contains('\u{202E}'));
        assert!(!html.contains('\u{E0041}'));
        assert!(!html.contains('\u{00AD}'));
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(html.contains("stub_replayed"));
        assert!(html.contains("trapped"));
        assert!(html.contains("no-unwrap"));
        for action in [
            "action=\"/frontier/outbox/discard\"",
            "action=\"/frontier/rules/promote\"",
            "action=\"/frontier/rules/quarantine\"",
        ] {
            assert!(html.contains(action), "missing {action}");
        }
    }
}
