//! Zero-JS SSR HTML renderers for `RFC-B` cross-repo contract rollout pages.

use crate::review::escape_review_html;
use srx_proto::{
    BLAST_RADIUS_COMPENSATING, BLAST_RADIUS_REVERSIBLE, ContractBatchGetResp, ContractBatchSummary,
    ContractRepoState, ContractTargetKind,
};
use std::fmt::Write as _;

fn hex_16_lower(bytes: &[u8; 16]) -> String {
    let mut out = String::with_capacity(32);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn dev_target_label(kind: ContractTargetKind) -> &'static str {
    match kind {
        ContractTargetKind::OpenApi => "OpenAPI schema",
        ContractTargetKind::Protobuf => "Protobuf schema",
        ContractTargetKind::CargoPatchOverlay => "local workspace check",
        ContractTargetKind::GenericCommand => "custom check",
    }
}

/// View model for `GET /contracts`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractListPageModel {
    pub batches: Vec<ContractBatchSummary>,
    pub notice: Option<String>,
    pub read_only: bool,
}

/// View model for `GET /contracts/<id>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContractDetailPageModel {
    pub detail: ContractBatchGetResp,
    pub csrf_token: String,
    pub notice: Option<String>,
    pub read_only: bool,
}

fn render_contract_shell(title: &str, body_html: &str) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<title>{} · Sharbh</title>\
<link rel=\"stylesheet\" href=\"/assets/app.css\">\
<link rel=\"stylesheet\" href=\"/assets/theme/sharbh/dark/std.css\">\
</head><body>\
<header class=\"site-header\"><div class=\"header-inner\">\
<a class=\"brand\" href=\"/\"><span class=\"brand-mark\">SR</span>SHARBH WEB <span class=\"badge badge-ok\">0 B JS</span></a>\
<nav class=\"nav-primary\" aria-label=\"Contracts navigation\">\
<a href=\"/\">Workspace</a>\
<a href=\"/review\">Review</a>\
<a href=\"/contracts\">Contracts</a>\
<a href=\"/browser\">Browser</a>\
<a href=\"/spaces\">Spaces</a>\
<a href=\"/frontier\">Frontier</a>\
</nav></div></header>\
<main class=\"wrap srx-prose\">{body_html}</main>\
<footer class=\"footer\">Sharbh Web &middot; Apache-2.0 &middot; 0 Web Storage &middot; 0 B JS</footer>\
</body></html>",
        escape_review_html(title)
    )
}

/// Renders the `0 B JS` cross-repo contract list page.
pub fn render_contract_list_page(model: &ContractListPageModel) -> String {
    let mut body = String::with_capacity(2048);
    body.push_str(
        "<section class=\"card\"><h1>Cross-Repo Contracts</h1>\
         <p>3-stage rollout status with compatibility checks and compensating rollbacks.</p>",
    );
    if let Some(notice) = &model.notice {
        let _ = write!(
            body,
            "<p role=\"status\">{}</p>",
            escape_review_html(notice)
        );
    }
    if model.read_only {
        body.push_str("<p>Read-only session: changes are disabled.</p>");
    }
    if model.batches.is_empty() {
        body.push_str("<p>No cross-repo contracts found.</p>");
    } else {
        body.push_str("<table class=\"srx-table\"><thead><tr><th>Contract</th><th>Type</th><th>Stage</th><th>State</th><th>Compatibility</th><th>Repos</th></tr></thead><tbody>");
        for b in &model.batches {
            let id_hex = hex_16_lower(&b.batch_id);
            let _ = write!(
                body,
                "<tr><td><a href=\"/contracts/{id_hex}\">{id_hex}</a></td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                escape_review_html(dev_target_label(b.target_kind)),
                escape_review_html(b.stage.as_str()),
                escape_review_html(b.state.as_str()),
                if b.skew_ok { "passed" } else { "pending" },
                b.repo_count,
            );
        }
        body.push_str("</tbody></table>");
    }
    body.push_str("</section>");
    render_contract_shell("Cross-Repo Contracts", &body)
}

/// Renders the `0 B JS` cross-repo contract detail page with CSRF-protected POST forms.
pub fn render_contract_detail_page(model: &ContractDetailPageModel) -> String {
    let id_hex = hex_16_lower(&model.detail.summary.batch_id);
    let has_landed = model.detail.repos.iter().any(|r| {
        matches!(
            r.state,
            ContractRepoState::Landed | ContractRepoState::Compensated
        )
    });
    let blast = if has_landed {
        BLAST_RADIUS_COMPENSATING
    } else {
        BLAST_RADIUS_REVERSIBLE
    };
    let mut body = String::with_capacity(4096);
    let _ = write!(
        body,
        "<section class=\"card\"><nav><a href=\"/contracts\">Back to cross-repo contracts</a></nav>\
         <h1>Cross-Repo Contract {id_hex}</h1>\
         <p role=\"note\">{}</p>",
        escape_review_html(blast)
    );
    if let Some(notice) = &model.notice {
        let _ = write!(
            body,
            "<p role=\"status\">{}</p>",
            escape_review_html(notice)
        );
    }
    let _ = write!(
        body,
        "<dl class=\"kv\">\
         <dt>Type</dt><dd>{}</dd>\
         <dt>3-stage rollout</dt><dd>{} ({})</dd>\
         <dt>Compatibility check</dt><dd>{}</dd>\
         <dt>Compensating rollback</dt><dd>{}</dd>\
         </dl>\
         <h2>Repositories</h2><ul>",
        escape_review_html(dev_target_label(model.detail.summary.target_kind)),
        escape_review_html(model.detail.summary.stage.as_str()),
        escape_review_html(model.detail.summary.state.as_str()),
        if model.detail.summary.skew_ok {
            "passed"
        } else {
            "pending"
        },
        if model.detail.summary.revert_verified {
            "ready"
        } else {
            "pending"
        },
    );
    for repo in &model.detail.repos {
        let _ = write!(
            body,
            "<li><strong>{}</strong> ({}) — {} — branch {}</li>",
            escape_review_html(&repo.repo_id),
            escape_review_html(repo.stage.as_str()),
            escape_review_html(repo.state.as_str()),
            escape_review_html(&repo.target_branch),
        );
    }
    body.push_str("</ul></section>");
    if !model.read_only {
        let csrf = escape_review_html(&model.csrf_token);
        let _ = write!(
            body,
            "<section class=\"card\"><h2>Actions</h2>\
             <form method=\"post\" action=\"/contracts/{id_hex}/verify\">\
             <input type=\"hidden\" name=\"csrf_token\" value=\"{csrf}\">\
             <button type=\"submit\">Run compatibility check</button></form>\
             <form method=\"post\" action=\"/contracts/{id_hex}/advance\">\
             <input type=\"hidden\" name=\"csrf_token\" value=\"{csrf}\">\
             <input type=\"hidden\" name=\"stage\" value=\"Expand\">\
             <input type=\"hidden\" name=\"confirm\" value=\"true\">\
             <button type=\"submit\">Advance Expand stage</button></form>\
             <form method=\"post\" action=\"/contracts/{id_hex}/revert\">\
             <input type=\"hidden\" name=\"csrf_token\" value=\"{csrf}\">\
             <label>Reason <input type=\"text\" name=\"reason\" required maxlength=\"1024\"></label>\
             <button type=\"submit\">Run compensating rollback</button></form></section>"
        );
    }
    render_contract_shell(&format!("Cross-Repo Contract {id_hex}"), &body)
}
