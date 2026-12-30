//! Zero-JS SSR HTML renderers for `RFC-C1` causal incident reproducers.

use crate::review::escape_review_html;
use srx_proto::{ReproInspectResp, ReproOutcome};
use std::fmt::Write as _;

fn hex_16_lower(bytes: &[u8; 16]) -> String {
    let mut out = String::with_capacity(32);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// View model for `GET /repro`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReproListPageModel {
    pub items: Vec<ReproInspectResp>,
    pub notice: Option<String>,
    pub read_only: bool,
}

/// View model for `GET /repro/<id>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReproDetailPageModel {
    pub item: ReproInspectResp,
    pub csrf_token: String,
    pub notice: Option<String>,
    pub read_only: bool,
}

/// Renders the `0 B JS` incident replay list page.
pub fn render_repro_list_page(model: &ReproListPageModel) -> String {
    let mut out = String::with_capacity(2048);
    out.push_str(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <title>Incident Replays — Sharbh</title></head><body>\
         <main><h1>Incident Replays</h1>\
         <p>Offline replays scrubbed at the edge before laptop transfer.</p>",
    );
    if let Some(notice) = &model.notice {
        let _ = write!(
            out,
            "<p role=\"status\">{}</p>",
            escape_review_html(notice)
        );
    }
    if model.read_only {
        out.push_str("<p>Read-only session: replay triggers are disabled.</p>");
    }
    if model.items.is_empty() {
        out.push_str("<p>No incident replays recorded.</p>");
    } else {
        out.push_str("<table><thead><tr><th>Replay</th><th>Trace</th><th>Status</th><th>Scrub</th><th>Assumptions</th></tr></thead><tbody>");
        for item in &model.items {
            let id_hex = hex_16_lower(&item.repro_id);
            let decay = if item.proof_decayed {
                "assumption changed"
            } else {
                "intact"
            };
            let _ = write!(
                out,
                "<tr><td><a href=\"/repro/{id_hex}\">{id_hex}</a></td><td>{}</td><td>{}</td><td>{}</td><td>{decay}</td></tr>",
                escape_review_html(&item.trace_id),
                escape_review_html(item.outcome.dev_label()),
                escape_review_html(item.scrub_mode.dev_label()),
            );
        }
        out.push_str("</tbody></table>");
    }
    out.push_str("</main></body></html>");
    out
}

/// Renders the `0 B JS` incident replay detail page with `Why Did It Not Fail?` panel.
pub fn render_repro_detail_page(model: &ReproDetailPageModel) -> String {
    let id_hex = hex_16_lower(&model.item.repro_id);
    let mut out = String::with_capacity(2048);
    out.push_str(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <title>Incident Replay Detail — Sharbh</title></head><body>\
         <main><nav><a href=\"/repro\">Back to incident replays</a></nav>",
    );
    let _ = write!(
        out,
        "<h1>Incident Replay {id_hex}</h1>\
         <p>Trace: {} | Repo: {} | Status: {} | Scrub: {}</p>",
        escape_review_html(&model.item.trace_id),
        escape_review_html(&model.item.repo_id),
        escape_review_html(model.item.outcome.dev_label()),
        escape_review_html(model.item.scrub_mode.dev_label()),
    );
    if let Some(notice) = &model.notice {
        let _ = write!(
            out,
            "<p role=\"status\">{}</p>",
            escape_review_html(notice)
        );
    }
    if model.item.proof_decayed {
        out.push_str(
            "<p role=\"alert\">Assumption changed: a live trace violated a recorded boundary.</p>",
        );
    }
    if let Some(div) = &model.item.divergence {
        let _ = write!(
            out,
            "<section><h2>Why Did It Not Fail?</h2>\
             <p>Replay mismatch at turn {} on <code>{}</code>: {}</p></section>",
            div.turn_seq,
            escape_review_html(&div.span_key),
            escape_review_html(&div.reason),
        );
    } else if model.item.outcome == ReproOutcome::TwinInfraDiverged {
        out.push_str(
            "<section><h2>Scrub Error</h2><p>This trace failed privacy checks and was not marked fixed.</p></section>",
        );
    }
    let _ = write!(
        out,
        "<p>Airgap only: {} | Scrubbed fields: {}</p>",
        if model.item.fidelity.airgap_only {
            "yes"
        } else {
            "no"
        },
        model.item.fidelity.dropped_fields,
    );
    if !model.read_only {
        let csrf = escape_review_html(&model.csrf_token);
        let _ = write!(
            out,
            "<form method=\"post\" action=\"/repro/{id_hex}/run\">\
             <input type=\"hidden\" name=\"csrf_token\" value=\"{csrf}\">\
             <input type=\"hidden\" name=\"repeat\" value=\"3\">\
             <button type=\"submit\">Run incident replay</button></form>\
             <form method=\"post\" action=\"/repro/shadow\">\
             <input type=\"hidden\" name=\"csrf_token\" value=\"{csrf}\">\
             <input type=\"hidden\" name=\"repro_id\" value=\"{id_hex}\">\
             <button type=\"submit\">Run historical regression check</button></form>"
        );
    }
    out.push_str("</main></body></html>");
    out
}
