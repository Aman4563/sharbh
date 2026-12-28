//! Zero-JS strict-CSP SSR supervision view for multi-principal Team Spaces (`ADR-0036`).
//!
//! Emits zero `<script>`, zero inline `style=`, zero cookies, and zero Web Storage.

use crate::security::PendingApprovalEdit;
use srx_proto::{SpaceDagSyncResp, SpaceSummaryDto};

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

pub(crate) fn pct_encode_query(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

pub(crate) fn validate_space_id(space_id: &str) -> Result<(), crate::error::WebError> {
    if space_id.is_empty()
        || space_id.len() > 64
        || space_id.chars().any(|c| {
            c.is_control() || srx_proto::is_invisible_format(c) || srx_proto::is_bidi_override(c)
        })
    {
        return Err(crate::error::WebError::BadRequest(
            "space_id must be 1..=64 ASCII bytes matching [a-z0-9][a-z0-9_-]*.".to_owned(),
        ));
    }
    let bytes = space_id.as_bytes();
    if !(bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit())
        || !bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-' || *b == b'_')
    {
        return Err(crate::error::WebError::BadRequest(
            "space_id must be 1..=64 ASCII bytes matching [a-z0-9][a-z0-9_-]*.".to_owned(),
        ));
    }
    Ok(())
}

pub(crate) fn map_spaces_status_code(code: &str) -> Option<&'static str> {
    match code {
        "created" => Some("Team Space created."),
        "role_granted" => Some("Team Space role granted."),
        "member_removed" => Some("Team Space member removed and epoch rotated."),
        "epoch_rotated" => Some("Team Space encryption epoch rotated."),
        "edit_confirmed" => Some("Edited approval confirmed."),
        _ => None,
    }
}

/// Read-only view model rendered by [`render_spaces_page`].
pub struct SpacesSupervisionViewModel<'a> {
    pub spaces: &'a [SpaceSummaryDto],
    pub selected_space: Option<&'a str>,
    pub sync_snapshot: Option<&'a SpaceDagSyncResp>,
    pub pending_edit: Option<&'a PendingApprovalEdit>,
    pub status_message: Option<&'a str>,
    pub error_message: Option<&'a str>,
    pub daemon_connected: bool,
}

/// Renders `GET /spaces` as strict zero-JS HTML compatible with `DOCUMENT_CSP`.
pub fn render_spaces_page(vm: &SpacesSupervisionViewModel<'_>) -> String {
    let mut body = String::new();
    body.push_str("<h1>Team Spaces Supervision</h1>");
    body.push_str(
        "<p><strong>Posture (ADR-0036):</strong> 0 B JS | form-action &#x27;self&#x27; | \
Single-Use CAS | Zero-Echo Secret Block (422) | Epoch Rotate On Remove | TvKiosk Denied</p>",
    );
    if vm.daemon_connected {
        body.push_str("<p><strong>Daemon:</strong> connected</p>");
    } else {
        body.push_str("<p><strong>Daemon:</strong> disconnected</p>");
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

    body.push_str("<h2>Active Spaces</h2>");
    if vm.spaces.is_empty() {
        body.push_str("<p>No Team Spaces registered.</p>");
    } else {
        body.push_str(
            "<table><thead><tr><th>space_id</th><th>epoch</th><th>members</th>\
<th>revoked</th><th>heads</th><th>action</th></tr></thead><tbody>",
        );
        for sp in vm.spaces {
            body.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td>\
<td><a href=\"/spaces?space={}\">Inspect</a></td></tr>",
                esc(&sp.space_id),
                sp.current_epoch,
                sp.member_count,
                sp.revoked_count,
                sp.head_count,
                pct_encode_query(&sp.space_id),
            ));
        }
        body.push_str("</tbody></table>");
    }

    let selected = vm
        .selected_space
        .or_else(|| vm.spaces.first().map(|s| s.space_id.as_str()))
        .unwrap_or("");
    let esc_selected = esc(selected);

    if let Some(sync) = vm.sync_snapshot {
        body.push_str("<h2>DAG Sync Snapshot</h2>");
        body.push_str(&format!(
            "<table><tbody>\
<tr><th>space_id</th><td>{}</td></tr>\
<tr><th>current_epoch</th><td>{}</td></tr>\
<tr><th>missing_nodes</th><td>{}</td></tr>\
</tbody></table>",
            esc(&sync.space_id),
            sync.current_epoch,
            sync.missing_nodes_json.len(),
        ));
    }

    if let Some(pe) = vm.pending_edit {
        body.push_str("<h2>Step 2: Confirm Edited Approval</h2>");
        body.push_str(&format!(
            "<table><tbody>\
<tr><th>request_id</th><td>{}</td></tr>\
<tr><th>action_digest_hex</th><td>{}</td></tr>\
<tr><th>edited_patch_sha256_hex</th><td>{}</td></tr>\
<tr><th>requires_step_up</th><td>{}</td></tr>\
</tbody></table>",
            esc(&pe.request_id),
            esc(&pe.action_digest_hex),
            esc(&pe.edited_patch_sha256_hex),
            pe.requires_step_up,
        ));
        body.push_str("<pre>");
        body.push_str(&esc(&pe.edited_patch));
        body.push_str("</pre>");
        body.push_str(&format!(
            "<form method=\"post\" action=\"/spaces/edit/confirm\">\
<input type=\"hidden\" name=\"space_id\" value=\"{esc_selected}\">\
<input type=\"hidden\" name=\"request_id_hex\" value=\"{}\">\
<input type=\"hidden\" name=\"expected_digest_hex\" value=\"{}\">\
<label>Step-Up Receipt <input name=\"step_up_receipt_hex\" placeholder=\"optional unless ExternalMutation\"></label> \
<button type=\"submit\">Confirm Edit</button></form>",
            esc(&pe.request_id),
            esc(&pe.edited_patch_sha256_hex),
        ));
    }

    body.push_str("<h2>Step 1: Edit Before Approve Preview</h2>");
    body.push_str(&format!(
        "<form method=\"post\" action=\"/spaces/edit/preview\">\
<label>Space ID <input name=\"space_id\" value=\"{esc_selected}\" required></label> \
<label>Request ID (32 hex) <input name=\"request_id_hex\" required></label> \
<label>Action Digest (64 hex) <input name=\"action_digest_hex\" required></label> \
<label>Requires Step-Up <select name=\"requires_step_up\"><option value=\"false\">false</option>\
<option value=\"true\">true</option></select></label> \
<label>Edited Patch <textarea name=\"edited_patch\" required></textarea></label> \
<button type=\"submit\">Stage Preview</button></form>"
    ));

    body.push_str("<h2>Signed DAG Operations</h2>");
    body.push_str(
        "<form method=\"post\" action=\"/spaces/create\">\
<label>Space ID <input name=\"space_id\" required></label> \
<label>Genesis Node JSON <input name=\"genesis_node_json\" required></label> \
<label>Epoch Header JSON <input name=\"epoch_header_json\"></label> \
<button type=\"submit\">Create Space</button></form>",
    );
    body.push_str(&format!(
        "<form method=\"post\" action=\"/spaces/role-grant\">\
<label>Space ID <input name=\"space_id\" value=\"{esc_selected}\" required></label> \
<label>Node JSON <input name=\"node_json\" required></label> \
<button type=\"submit\">Grant Role</button></form>"
    ));
    body.push_str(&format!(
        "<form method=\"post\" action=\"/spaces/member-remove\">\
<label>Space ID <input name=\"space_id\" value=\"{esc_selected}\" required></label> \
<label>Node JSON <input name=\"node_json\" required></label> \
<label>Epoch Header JSON <input name=\"epoch_header_json\"></label> \
<button type=\"submit\">Remove Member</button></form>"
    ));
    body.push_str(&format!(
        "<form method=\"post\" action=\"/spaces/rotate-epoch\">\
<label>Space ID <input name=\"space_id\" value=\"{esc_selected}\" required></label> \
<label>Node JSON <input name=\"node_json\" required></label> \
<label>Epoch Header JSON <input name=\"epoch_header_json\"></label> \
<button type=\"submit\">Rotate Epoch</button></form>"
    ));

    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<title>Team Spaces · Sharbh</title></head>\
<body><nav><a href=\"/\">Workspace</a> | <a href=\"/roam\">Roam</a> | \
<a href=\"/browser\">Browser</a> | <a href=\"/spaces\">Spaces</a></nav><main>{body}</main></body></html>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_zero_js_spaces_page_with_escaping_and_all_forms() {
        let spaces = [SpaceSummaryDto {
            space_id: "team-<script>".to_owned(),
            current_epoch: 3,
            member_count: 4,
            revoked_count: 1,
            head_count: 1,
        }];
        let sync = SpaceDagSyncResp {
            space_id: "team-alpha".to_owned(),
            missing_nodes_json: vec!["{}".to_owned()],
            current_epoch: 3,
            current_epoch_header_json: None,
        };
        let pe = PendingApprovalEdit {
            session_id: "sess-1".to_owned(),
            request_id: "11".repeat(16),
            action_digest_hex: "22".repeat(32),
            edited_patch: "diff --git a/x b/x\u{202E}<b>ok</b>".to_owned(),
            edited_patch_sha256_hex: "33".repeat(32),
            requires_step_up: true,
            expires_ns: 999,
        };
        let html = render_spaces_page(&SpacesSupervisionViewModel {
            spaces: &spaces,
            selected_space: Some("team-alpha"),
            sync_snapshot: Some(&sync),
            pending_edit: Some(&pe),
            status_message: Some("staged"),
            error_message: Some("warn\u{202E}<img src=x>"),
            daemon_connected: true,
        });
        let lower = html.to_ascii_lowercase();
        assert!(!lower.contains("<script"));
        assert!(!lower.contains("style="));
        assert!(!html.contains('\u{202E}'));
        assert!(html.contains("team-&lt;script&gt;"));
        assert!(html.contains("&lt;b&gt;ok&lt;/b&gt;"));
        assert!(html.contains(&format!(
            "name=\"expected_digest_hex\" value=\"{}\"",
            "33".repeat(32)
        )));
        for action in [
            "action=\"/spaces/edit/preview\"",
            "action=\"/spaces/edit/confirm\"",
            "action=\"/spaces/create\"",
            "action=\"/spaces/role-grant\"",
            "action=\"/spaces/member-remove\"",
            "action=\"/spaces/rotate-epoch\"",
        ] {
            assert!(html.contains(action), "missing form action {action}");
        }
    }

    #[test]
    fn strips_unicode_tags_validates_space_id_and_allowlists_status_codes() {
        let escaped = esc("ok\u{E0041}\u{00AD}\u{3164}\u{202E}!");
        assert_eq!(escaped, "ok!");

        assert!(validate_space_id("team-web_1").is_ok());
        for bad in [
            "",
            "Team-Web",
            "team\r\nweb",
            "team&x=1",
            "../team",
            "team\u{202E}1",
            "-team",
        ] {
            assert!(
                validate_space_id(bad).is_err(),
                "expected rejection for space_id {bad:?}"
            );
        }

        assert_eq!(
            map_spaces_status_code("edit_confirmed"),
            Some("Edited approval confirmed.")
        );
        assert_eq!(map_spaces_status_code("phished message"), None);
    }
}
