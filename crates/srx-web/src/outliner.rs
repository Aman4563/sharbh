//! Zero-storage SSR Outliner views and sandboxed asset guards (`FF-185`, `design/outliner.md` Wave 3).
//!
//! All SSR routes render strictly `0 B JS` HTML obeying `DOCUMENT_CSP` (`script-src 'none'`),
//! zero `localStorage`/`indexedDB`/`ServiceWorker`, and HTML-escape every untrusted string.

use crate::error::WebError;
use srx_kit::NeighborTreeModel;
use srx_proto::{GraphBacklinksResp, GraphPageListResp, GraphQueryResp, GraphStatusResp};

/// Maximum input bytes permitted for sandboxed Outliner asset serving (`10 MiB`).
pub const MAX_WEB_OUTLINER_ASSET_BYTES: usize = 10 * 1024 * 1024;
/// Maximum vault note file size read for SSR/form outliner routes (`600 KiB`).
pub const MAX_WEB_OUTLINER_FILE_BYTES: u64 = 600 * 1024;

/// Safely reads a vault-relative regular note (`<= 600 KiB`), refusing symlinks and traversal.
pub fn safe_read_vault_note(
    vault_root: &std::path::Path,
    rel_path: &str,
) -> Result<Option<(String, [u8; 32])>, WebError> {
    if !srx_policy::is_safe_vault_rel_path(rel_path) {
        return Err(WebError::Forbidden(
            "Unsafe vault note path rejected.".to_owned(),
        ));
    }
    let mut cur = vault_root.to_path_buf();
    let parts: Vec<&str> = rel_path.split('/').collect();
    for seg in &parts[..parts.len().saturating_sub(1)] {
        cur.push(seg);
        if let Ok(m) = std::fs::symlink_metadata(&cur)
            && (m.file_type().is_symlink() || !m.file_type().is_dir())
        {
            return Err(WebError::Forbidden(
                "Intermediate vault directory is not safe.".to_owned(),
            ));
        }
    }
    let candidate = vault_root.join(rel_path);
    let meta = match std::fs::symlink_metadata(&candidate) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(WebError::BadRequest(format!("stat failed: {e}"))),
    };
    if !meta.file_type().is_file() {
        return Err(WebError::Forbidden(
            "Refusing non-regular file or symlink.".to_owned(),
        ));
    }
    if meta.len() > MAX_WEB_OUTLINER_FILE_BYTES {
        return Err(WebError::BadRequest(
            "Note exceeds 600 KiB outliner limit.".to_owned(),
        ));
    }
    let text =
        std::fs::read_to_string(&candidate).map_err(|e| WebError::BadRequest(format!("{e}")))?;
    let digest = srx_editor::compute_streamed_blake3(&srx_editor::RopeBuffer::from_str(&text));
    Ok(Some((text, digest)))
}

fn is_bidi_or_tag(ch: char) -> bool {
    matches!(
        ch,
        '\u{202A}'..='\u{202E}'
            | '\u{2066}'..='\u{2069}'
            | '\u{200E}'
            | '\u{200F}'
            | '\u{061C}'
            | '\u{FEFF}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

/// Escapes HTML special characters and strips control/BiDi/Unicode-tag characters.
fn html_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if (ch.is_control() && ch != '\n' && ch != '\t') || is_bidi_or_tag(ch) {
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

fn percent_encode_query_value(input: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if ch.is_control() || is_bidi_or_tag(ch) {
            continue;
        }
        if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | '~' | '/') {
            out.push(ch);
        } else {
            let mut buf = [0u8; 4];
            for b in ch.encode_utf8(&mut buf).as_bytes() {
                let _ = write!(&mut out, "%{b:02X}");
            }
        }
    }
    out
}

fn ssr_shell(title: &str, body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{} — Sharbh Outliner</title></head><body><header><nav><a href=\"/notes\">Notes</a> · <a href=\"/journal\">Journal</a> · <a href=\"/agenda\">Agenda</a> · <a href=\"/neighbors\">Neighbors</a> · <a href=\"/srs\">SRS</a> · <a href=\"/graph\">Graph</a> · <a href=\"/datalog\">Datalog</a> · <a href=\"/whiteboard\">Whiteboard</a> · <a href=\"/pdf\">PDF Notes</a> · <a href=\"/outliner\">Editor</a></nav></header><main>{}</main></body></html>",
        html_escape(title),
        body
    )
}

/// Renders the `0 B JS` SSR `/notes` page catalog (`DOCUMENT_CSP`).
pub fn render_notes_page(pages: &GraphPageListResp, status: Option<&GraphStatusResp>) -> String {
    let mut body = String::from("<h1>Notes</h1>");
    if let Some(st) = status {
        body.push_str(&format!(
            "<p data-graph-rev=\"{}\">{} pages · {} blocks · bullet {} · prose {} · worker {}</p>",
            st.graph_rev,
            st.page_count,
            st.block_count,
            st.bullet_page_count,
            st.prose_page_count,
            if st.worker_active {
                "active"
            } else {
                "dormant"
            }
        ));
    } else {
        body.push_str("<p>Graph worker dormant (0 B browser storage).</p>");
    }
    body.push_str("<ul>");
    for page in &pages.pages {
        let grammar = if page.grammar == 0 { "bullet" } else { "prose" };
        body.push_str(&format!(
            "<li><a href=\"/journal?path={}\">{}</a> <small>({})</small></li>",
            percent_encode_query_value(&page.rel_path),
            html_escape(&page.title),
            grammar
        ));
    }
    if pages.pages.is_empty() {
        body.push_str("<li>No indexed pages in this vault.</li>");
    }
    body.push_str("</ul>");
    ssr_shell("Notes", &body)
}

/// Renders the `0 B JS` SSR `/journal` view with optional linked/unlinked backlinks.
pub fn render_journal_page(
    rel_path: &str,
    markdown: &str,
    backlinks: Option<&GraphBacklinksResp>,
) -> String {
    render_journal_page_interactive(rel_path, markdown, backlinks, None, None, false)
}

/// Renders the `0 B JS` interactive `/journal` view with an append-bullet form for Operators.
pub fn render_journal_page_interactive(
    rel_path: &str,
    markdown: &str,
    backlinks: Option<&GraphBacklinksResp>,
    session_token: Option<&str>,
    notice: Option<&str>,
    is_operator: bool,
) -> String {
    let mut body = format!("<h1>{}</h1>", html_escape(rel_path));
    if let Some(msg) = notice {
        body.push_str(&format!("<p role=\"status\">{}</p>", html_escape(msg)));
    }
    if let Some(tok) = session_token
        && is_operator
    {
        body.push_str(&format!(
            "<form method=\"post\" action=\"/outliner/journal/append\">\
<input type=\"hidden\" name=\"session_token\" value=\"{}\">\
<input type=\"hidden\" name=\"rel_path\" value=\"{}\">\
<input type=\"text\" name=\"text\" placeholder=\"Quick capture bullet...\">\
<button type=\"submit\">Append Bullet</button></form>",
            html_escape(tok),
            html_escape(rel_path)
        ));
    }
    body.push_str(&format!("<pre>{}</pre>", html_escape(markdown)));
    if let Some(bl) = backlinks {
        body.push_str(&format!(
            "<section><h2>Backlinks ({})</h2><ul>",
            bl.hits.len()
        ));
        for hit in &bl.hits {
            let kind = if hit.linked { "linked" } else { "unlinked" };
            body.push_str(&format!(
                "<li><strong>{}</strong> [{}]: {}</li>",
                html_escape(&hit.src_slug),
                kind,
                html_escape(&hit.snippet_redacted)
            ));
        }
        body.push_str("</ul></section>");
    }
    ssr_shell(rel_path, &body)
}

/// Renders the `0 B JS` SSR `/agenda` flat query view (`DOCUMENT_CSP`).
pub fn render_agenda_page(query: &GraphQueryResp) -> String {
    let mut body = String::from("<h1>Agenda</h1>");
    if let Some(diag) = &query.diagnostic {
        body.push_str(&format!(
            "<p role=\"alert\">[{}] {}</p>",
            html_escape(&diag.code),
            html_escape(&diag.message)
        ));
    }
    body.push_str("<ul>");
    for row in &query.rows {
        let state = row.task_state.as_deref().unwrap_or("NOTE");
        body.push_str(&format!(
            "<li><strong>{}</strong> · {} — {}</li>",
            html_escape(state),
            html_escape(&row.slug),
            html_escape(&row.body_redacted)
        ));
    }
    if query.rows.is_empty() {
        body.push_str("<li>No matching tasks.</li>");
    }
    body.push_str("</ul>");
    ssr_shell("Agenda", &body)
}

/// Renders the `0 B JS` SSR `/neighbors` 1–2 hop explorer tree (`DOCUMENT_CSP`).
pub fn render_neighbors_page(model: &NeighborTreeModel) -> String {
    let mut body = format!(
        "<h1>Neighbors: {}</h1><p>Depth: {} hop(s) · {} node(s) · {} edge(s)</p><ul>",
        html_escape(&model.center_slug),
        model.max_depth,
        model.nodes.len(),
        model.edges.len()
    );
    for node in &model.nodes {
        body.push_str(&format!(
            "<li>h{} <strong>{}</strong> ({})</li>",
            node.hop,
            html_escape(&node.title),
            html_escape(&node.slug)
        ));
    }
    body.push_str("</ul>");
    ssr_shell("Neighbors", &body)
}

/// Renders the opt-in `/outliner` shell paired with `EDITOR_DOCUMENT_CSP` (0 B storage).
pub fn render_outliner_island_page(rel_path: &str) -> String {
    let body = format!(
        "<h1>Outliner Editor</h1><p>Target: {}</p><p>Zero persistent browser storage (FF-185).</p>",
        html_escape(rel_path)
    );
    ssr_shell("Outliner Editor", &body)
}

/// Renders the `0 B JS` SSR `/outliner` editor with CAS form saves for authenticated Operators.
pub fn render_outliner_editor_page(
    rel_path: &str,
    markdown: &str,
    blake3_hex: &str,
    session_token: Option<&str>,
    notice: Option<&str>,
    is_operator: bool,
) -> String {
    let mut body = format!("<h1>Outliner Editor: {}</h1>", html_escape(rel_path));
    if let Some(msg) = notice {
        body.push_str(&format!("<p role=\"status\">{}</p>", html_escape(msg)));
    }
    if let Some(tok) = session_token
        && is_operator
    {
        body.push_str(&format!(
            "<form method=\"post\" action=\"/outliner/save\">\
<input type=\"hidden\" name=\"session_token\" value=\"{}\">\
<input type=\"hidden\" name=\"rel_path\" value=\"{}\">\
<input type=\"hidden\" name=\"expected_blake3\" value=\"{}\">\
<input type=\"hidden\" name=\"expected_len\" value=\"{}\">\
<textarea name=\"markdown\" rows=\"20\" cols=\"80\">{}</textarea><br>\
<button type=\"submit\">Save Note</button></form>",
            html_escape(tok),
            html_escape(rel_path),
            html_escape(blake3_hex),
            markdown.len(),
            html_escape(markdown)
        ));
    } else {
        body.push_str(&format!(
            "<p>Read-only view (Operator session required to save).</p><pre>{}</pre>",
            html_escape(markdown)
        ));
    }
    body.push_str("<p>Zero persistent browser storage (FF-185).</p>");
    ssr_shell("Outliner Editor", &body)
}

/// Renders the `0 B JS` SSR `/srs` spaced-repetition due queue (`DOCUMENT_CSP`, `FF-234`).
pub fn render_srs_page(cards: &[srx_proto::SrsCardEntry], due_total: u64) -> String {
    let mut body = format!(
        "<h1>SRS Review Queue</h1><p>Due total: {due_total} · Shown: {}</p><ul>",
        cards.len()
    );
    for card in cards {
        body.push_str(&format!(
            "<li><strong>{}</strong> ({}) — ease {} bp · interval {} d · {}</li>",
            html_escape(&card.slug),
            html_escape(&card.rel_path),
            card.ease_bp,
            card.interval_days,
            html_escape(&card.prompt_redacted)
        ));
    }
    if cards.is_empty() {
        body.push_str("<li>No cards due.</li>");
    }
    body.push_str("</ul>");
    ssr_shell("SRS Review", &body)
}

/// Renders the `0 B JS` interactive `/srs` queue with native `<details>` flip and rating forms.
pub fn render_srs_page_interactive(
    cards: &[srx_proto::SrsCardEntry],
    due_total: u64,
    session_token: Option<&str>,
    notice: Option<&str>,
    is_operator: bool,
) -> String {
    let mut body = format!(
        "<h1>SRS Review Queue</h1><p>Due total: {due_total} · Shown: {}</p>",
        cards.len()
    );
    if let Some(msg) = notice {
        body.push_str(&format!("<p role=\"status\">{}</p>", html_escape(msg)));
    }
    body.push_str("<ul>");
    for card in cards {
        let answer = if card.answer_redacted.trim().is_empty() {
            "(no answer body)"
        } else {
            &card.answer_redacted
        };
        body.push_str(&format!(
            "<li><strong>{}</strong> ({}) — ease {} bp · interval {} d · {}<details><summary>Show Answer</summary><p>{}</p></details>",
            html_escape(&card.slug),
            html_escape(&card.rel_path),
            card.ease_bp,
            card.interval_days,
            html_escape(&card.prompt_redacted),
            html_escape(answer)
        ));
        if let Some(tok) = session_token
            && is_operator
        {
            body.push_str(&format!(
                "<form method=\"post\" action=\"/outliner/srs/review\">\
<input type=\"hidden\" name=\"session_token\" value=\"{}\">\
<input type=\"hidden\" name=\"block_id\" value=\"{}\">\
<button type=\"submit\" name=\"rating\" value=\"Again\">Again</button> \
<button type=\"submit\" name=\"rating\" value=\"Hard\">Hard</button> \
<button type=\"submit\" name=\"rating\" value=\"Good\">Good</button> \
<button type=\"submit\" name=\"rating\" value=\"Easy\">Easy</button></form>",
                html_escape(tok),
                card.block_id
            ));
        }
        body.push_str("</li>");
    }
    if cards.is_empty() {
        body.push_str("<li>No cards due.</li>");
    }
    body.push_str("</ul>");
    ssr_shell("SRS Review", &body)
}

/// Renders the `0 B JS` SSR `/graph` page with an escaped static SVG (`DOCUMENT_CSP`, `FF-235`).
pub fn render_graph_page(layout: &srx_proto::GraphForceLayoutResp) -> String {
    let svg = srx_kit::render_force_graph_svg(layout, 960, 640);
    let body = format!(
        "<h1>Knowledge Graph</h1><p>{} node(s) · {} edge(s) · {} iter(s) · rev {}</p>{svg}",
        layout.nodes.len(),
        layout.edges.len(),
        layout.iterations_run,
        layout.graph_rev
    );
    ssr_shell("Knowledge Graph", &body)
}

/// Renders the `0 B JS` SSR `/datalog` query form and escaped results (`DOCUMENT_CSP`).
pub fn render_datalog_page(
    query_expr: &str,
    resp: Option<&srx_proto::GraphDatalogQueryResp>,
) -> String {
    let mut body = format!(
        "<h1>Datalog Query</h1><form method=\"get\" action=\"/datalog\"><input type=\"text\" name=\"q\" value=\"{}\" placeholder=\"Datalog query\"><button type=\"submit\">Run Datalog</button></form>",
        html_escape(query_expr)
    );
    if let Some(r) = resp {
        body.push_str(&format!(
            "<p>Total: {} · rev {} · strata {} · joins {} · depth {}</p>",
            r.total_count, r.graph_rev, r.strata_used, r.joins_used, r.recursive_depth
        ));
        if let Some(diag) = &r.diagnostic {
            body.push_str(&format!(
                "<p role=\"alert\">[{}] {}</p>",
                html_escape(&diag.code),
                html_escape(&diag.message)
            ));
        }
        body.push_str("<ul>");
        for row in &r.rows {
            let state = row.task_state.as_deref().unwrap_or("NOTE");
            body.push_str(&format!(
                "<li><strong>{}</strong> · {} — {}</li>",
                html_escape(state),
                html_escape(&row.slug),
                html_escape(&row.body_redacted)
            ));
        }
        if r.rows.is_empty() {
            body.push_str("<li>No matching rows.</li>");
        }
        body.push_str("</ul>");
    } else if !query_expr.trim().is_empty() {
        body.push_str(
            "<p>Query accepted. Connect an authenticated API session to execute against srxd.</p>",
        );
    } else {
        body.push_str("<p>Enter a Datalog query expression above (0 B browser storage).</p>");
    }
    ssr_shell("Datalog Query", &body)
}

/// Renders the `0 B JS` SSR `/whiteboard` viewer with an escaped static SVG (`DOCUMENT_CSP`).
pub fn render_whiteboard_page(
    slug: &str,
    doc: Option<&srx_kit::WhiteboardDocument>,
    exists: bool,
    blake3_hex: &str,
) -> String {
    render_whiteboard_page_interactive(slug, doc, exists, blake3_hex, None, None, false)
}

/// Renders the `0 B JS` interactive `/whiteboard` page with add/remove forms for Operators.
pub fn render_whiteboard_page_interactive(
    slug: &str,
    doc: Option<&srx_kit::WhiteboardDocument>,
    exists: bool,
    blake3_hex: &str,
    session_token: Option<&str>,
    notice: Option<&str>,
    is_operator: bool,
) -> String {
    let mut body = format!(
        "<h1>Whiteboard: {}</h1><form method=\"get\" action=\"/whiteboard\"><input type=\"text\" name=\"slug\" value=\"{}\" placeholder=\"whiteboard slug\"><button type=\"submit\">Load Board</button></form>",
        html_escape(slug),
        html_escape(slug)
    );
    if let Some(msg) = notice {
        body.push_str(&format!("<p role=\"status\">{}</p>", html_escape(msg)));
    }
    if let Some(tok) = session_token
        && is_operator
    {
        body.push_str(&format!(
            "<form method=\"post\" action=\"/outliner/whiteboard/add\">\
<input type=\"hidden\" name=\"session_token\" value=\"{}\">\
<input type=\"hidden\" name=\"slug\" value=\"{}\">\
<input type=\"hidden\" name=\"expected_blake3\" value=\"{}\">\
<select name=\"kind\"><option value=\"rect\">rect</option><option value=\"text\">text</option><option value=\"page_embed\">page_embed</option><option value=\"block_embed\">block_embed</option></select>\
<input type=\"text\" name=\"label\" placeholder=\"Shape label\">\
<input type=\"text\" name=\"target\" placeholder=\"Optional target\">\
<button type=\"submit\">Add Shape</button></form>",
            html_escape(tok),
            html_escape(slug),
            html_escape(blake3_hex)
        ));
    }
    if exists && let Some(wb) = doc {
        body.push_str(&format!(
            "<p>{} · {} shape(s) · blake3 {}</p>",
            html_escape(&wb.title),
            wb.shapes.len(),
            html_escape(blake3_hex)
        ));
        let mut svg = String::from(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 960 540\" width=\"960\" height=\"540\" role=\"img\">",
        );
        let mut rows = String::from("<ul>");
        for shape in &wb.shapes {
            let x = (u32::from(shape.x_bp) * 960) / 10_000;
            let y = (u32::from(shape.y_bp) * 540) / 10_000;
            let w = ((u32::from(shape.w_bp) * 960) / 10_000).max(20);
            let h = ((u32::from(shape.h_bp) * 540) / 10_000).max(16);
            svg.push_str(&format!(
                "<g data-id=\"{}\"><rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" fill=\"none\" stroke=\"currentColor\" /><text x=\"{}\" y=\"{}\">{}</text></g>",
                html_escape(&shape.id),
                x.saturating_add(6),
                y.saturating_add(16),
                html_escape(&shape.label)
            ));
            rows.push_str(&format!(
                "<li><strong>{}</strong> [{}] ({}, {}) — {}",
                html_escape(&shape.id),
                html_escape(shape.kind.as_str()),
                shape.x_bp,
                shape.y_bp,
                html_escape(&shape.label)
            ));
            if let Some(tok) = session_token
                && is_operator
            {
                rows.push_str(&format!(
                    " <form method=\"post\" action=\"/outliner/whiteboard/remove\">\
<input type=\"hidden\" name=\"session_token\" value=\"{}\">\
<input type=\"hidden\" name=\"slug\" value=\"{}\">\
<input type=\"hidden\" name=\"expected_blake3\" value=\"{}\">\
<input type=\"hidden\" name=\"shape_id\" value=\"{}\">\
<button type=\"submit\">Remove</button></form>",
                    html_escape(tok),
                    html_escape(slug),
                    html_escape(blake3_hex),
                    html_escape(&shape.id)
                ));
            }
            rows.push_str("</li>");
        }
        svg.push_str("</svg>");
        rows.push_str("</ul>");
        body.push_str(&svg);
        body.push_str(&rows);
    } else {
        body.push_str("<p>No whiteboard loaded (whiteboards/&lt;slug&gt;.srx-board.yaml).</p>");
    }
    ssr_shell("Whiteboard", &body)
}

/// Renders the `0 B JS` SSR `/pdf` sidecar annotation viewer (`DOCUMENT_CSP`).
pub fn render_pdf_notes_page(
    stem: &str,
    sidecar: Option<&srx_kit::PdfAnnotationSidecar>,
    exists: bool,
    blake3_hex: &str,
) -> String {
    render_pdf_notes_page_interactive(stem, sidecar, exists, blake3_hex, None, None, false)
}

/// Renders the `0 B JS` interactive `/pdf` sidecar viewer with add/remove forms for Operators.
pub fn render_pdf_notes_page_interactive(
    stem: &str,
    sidecar: Option<&srx_kit::PdfAnnotationSidecar>,
    exists: bool,
    blake3_hex: &str,
    session_token: Option<&str>,
    notice: Option<&str>,
    is_operator: bool,
) -> String {
    let mut body = format!(
        "<h1>PDF Notes: {}</h1><p>Source PDF read-only (annotations stored in sidecar YAML).</p><form method=\"get\" action=\"/pdf\"><input type=\"text\" name=\"stem\" value=\"{}\" placeholder=\"pdf stem\"><button type=\"submit\">Load PDF Notes</button></form>",
        html_escape(stem),
        html_escape(stem)
    );
    if let Some(msg) = notice {
        body.push_str(&format!("<p role=\"status\">{}</p>", html_escape(msg)));
    }
    if let Some(tok) = session_token
        && is_operator
    {
        body.push_str(&format!(
            "<form method=\"post\" action=\"/outliner/pdf/add\">\
<input type=\"hidden\" name=\"session_token\" value=\"{}\">\
<input type=\"hidden\" name=\"stem\" value=\"{}\">\
<input type=\"hidden\" name=\"expected_blake3\" value=\"{}\">\
<input type=\"number\" name=\"page\" value=\"1\" min=\"1\">\
<select name=\"kind\"><option value=\"highlight\">highlight</option><option value=\"sticky_note\">sticky_note</option><option value=\"ink_stroke\">ink_stroke</option></select>\
<input type=\"text\" name=\"note\" placeholder=\"Annotation note\">\
<button type=\"submit\">Add Annotation</button></form>",
            html_escape(tok),
            html_escape(stem),
            html_escape(blake3_hex)
        ));
    }
    if exists && let Some(sc) = sidecar {
        body.push_str(&format!(
            "<p>{} annotation(s) · blake3 {}</p><ul>",
            sc.annotations.len(),
            html_escape(blake3_hex)
        ));
        for a in &sc.annotations {
            body.push_str(&format!(
                "<li><strong>{}</strong> p{} [{}] — {}",
                html_escape(&a.id),
                a.page,
                html_escape(a.kind.as_str()),
                html_escape(&a.note_redacted)
            ));
            if let Some(tok) = session_token
                && is_operator
            {
                body.push_str(&format!(
                    " <form method=\"post\" action=\"/outliner/pdf/remove\">\
<input type=\"hidden\" name=\"session_token\" value=\"{}\">\
<input type=\"hidden\" name=\"stem\" value=\"{}\">\
<input type=\"hidden\" name=\"expected_blake3\" value=\"{}\">\
<input type=\"hidden\" name=\"annot_id\" value=\"{}\">\
<button type=\"submit\">Remove</button></form>",
                    html_escape(tok),
                    html_escape(stem),
                    html_escape(blake3_hex),
                    html_escape(&a.id)
                ));
            }
            body.push_str("</li>");
        }
        body.push_str("</ul>");
    } else {
        body.push_str("<p>No PDF annotation sidecar loaded.</p>");
    }
    ssr_shell("PDF Notes", &body)
}

/// Validates a sandboxed Outliner media asset (`<= 10 MiB`, no `.svg`/`.svgz`, safe vault path).
///
/// Returns the verified MIME type suitable for serving with `Content-Security-Policy: sandbox`
/// and `X-Content-Type-Options: nosniff`.
pub fn validate_web_outliner_asset(rel_path: &str, bytes: &[u8]) -> Result<&'static str, WebError> {
    if !srx_policy::is_safe_vault_rel_path(rel_path) {
        return Err(WebError::Forbidden(
            "Unsafe vault asset path rejected.".to_owned(),
        ));
    }
    let lower = rel_path.trim().to_ascii_lowercase();
    if lower.ends_with(".svg") || lower.ends_with(".svgz") {
        return Err(WebError::BadRequest(
            "SVG embeds are disabled in v0.1.0 outliner.".to_owned(),
        ));
    }
    let expected = if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else {
        return Err(WebError::BadRequest(
            "Unsupported outliner asset extension.".to_owned(),
        ));
    };
    if bytes.len() > MAX_WEB_OUTLINER_ASSET_BYTES {
        return Err(WebError::BadRequest(
            "Asset exceeds 10 MiB limit.".to_owned(),
        ));
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(4096)]).to_ascii_lowercase();
    if head.contains("<svg")
        || head.contains("<!doctype")
        || head.contains("<html")
        || head.contains("<script")
    {
        return Err(WebError::BadRequest(
            "SVG or HTML payloads are disabled in v0.1.0 outliner.".to_owned(),
        ));
    }
    let actual = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    };
    if actual == Some(expected) {
        Ok(expected)
    } else {
        Err(WebError::BadRequest(
            "Unsupported outliner asset format.".to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_proto::{GraphPageSummary, GraphQueryRow, TrustRank};

    fn assert_zero_js_zero_storage(html: &str) {
        let lower = html.to_ascii_lowercase();
        assert!(!lower.contains("<script"), "SSR must emit zero <script>");
        assert!(!lower.contains("localstorage"));
        assert!(!lower.contains("indexeddb"));
        assert!(!lower.contains("serviceworker"));
    }

    #[test]
    fn ssr_pages_escape_markup_and_emit_zero_js_or_storage() {
        let pages = GraphPageListResp {
            graph_rev: 3,
            pages: vec![GraphPageSummary {
                slug: "xss".to_owned(),
                title: "<script>alert(1)</script>".to_owned(),
                namespace: None,
                grammar: 0,
                rel_path: "pages/xss.md".to_owned(),
                trust_rank: TrustRank::RepoUnverified,
                blake3: [0u8; 32],
            }],
            next_cursor: None,
            has_more: false,
            cas_overflow_digest: None,
        };
        let notes = render_notes_page(&pages, None);
        assert_zero_js_zero_storage(&notes);
        assert!(notes.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));

        let journal = render_journal_page("journals/today.md", "- <img src=x onerror=1>", None);
        assert_zero_js_zero_storage(&journal);
        assert!(journal.contains("&lt;img src=x onerror=1&gt;"));

        let agenda = render_agenda_page(&GraphQueryResp {
            graph_rev: 1,
            rows: vec![GraphQueryRow {
                slug: "daily".to_owned(),
                rel_path: "journals/today.md".to_owned(),
                ord: 0,
                body_redacted: "Ship <b>web</b>".to_owned(),
                task_state: Some("TODO".to_owned()),
                priority: Some(1),
                due_ns: None,
                trust_rank: TrustRank::OperatorSigned,
            }],
            next_cursor: None,
            has_more: false,
            cas_overflow_digest: None,
            diagnostic: None,
        });
        assert_zero_js_zero_storage(&agenda);
        assert!(agenda.contains("Ship &lt;b&gt;web&lt;/b&gt;"));

        let neighbors = render_neighbors_page(&NeighborTreeModel {
            center_slug: "alpha".to_owned(),
            max_depth: 1,
            nodes: Vec::new(),
            edges: Vec::new(),
            truncated: false,
        });
        assert_zero_js_zero_storage(&neighbors);

        let island = render_outliner_island_page("journals/today.md");
        assert_zero_js_zero_storage(&island);
    }

    #[test]
    fn asset_guard_rejects_svg_traversal_and_accepts_png() {
        assert!(validate_web_outliner_asset("../escape.png", b"\x89PNG\r\n\x1a\n").is_err());
        assert!(validate_web_outliner_asset("assets/a.svg", b"<svg></svg>").is_err());
        assert!(validate_web_outliner_asset("assets/a.png", b"<svg xmlns='x'/>").is_err());
        assert!(validate_web_outliner_asset("assets/evil.html", b"\x89PNG\r\n\x1a\n\x00").is_err());
        assert!(validate_web_outliner_asset("assets/a.jpg", b"\x89PNG\r\n\x1a\n\x00").is_err());
        assert!(validate_web_outliner_asset("assets/a.jpg", &[0xFF, 0xD8, 0x00]).is_err());
        let mut padded_svg = b"<!-- ".to_vec();
        padded_svg.extend(std::iter::repeat_n(b'x', 80));
        padded_svg.extend_from_slice(b" --><svg/>");
        assert!(validate_web_outliner_asset("assets/pad.png", &padded_svg).is_err());
        assert_eq!(
            validate_web_outliner_asset("assets/ok.png", b"\x89PNG\r\n\x1a\n\x00").ok(),
            Some("image/png")
        );
        assert_eq!(
            validate_web_outliner_asset("assets/ok.jpg", &[0xFF, 0xD8, 0xFF, 0xE0]).ok(),
            Some("image/jpeg")
        );
        assert_eq!(
            validate_web_outliner_asset("assets/ok.webp", b"RIFF\x00\x00\x00\x00WEBP").ok(),
            Some("image/webp")
        );
    }

    #[test]
    fn notes_page_percent_encodes_query_and_strips_bidi_and_tag_chars() {
        let pages = GraphPageListResp {
            graph_rev: 1,
            pages: vec![GraphPageSummary {
                slug: "q".to_owned(),
                title: "Safe\u{202E}\u{E0041}Title".to_owned(),
                namespace: None,
                grammar: 0,
                rel_path: "pages/a&b#c?d.md".to_owned(),
                trust_rank: TrustRank::RepoUnverified,
                blake3: [0u8; 32],
            }],
            next_cursor: None,
            has_more: false,
            cas_overflow_digest: None,
        };
        let html = render_notes_page(&pages, None);
        assert!(html.contains("href=\"/journal?path=pages/a%26b%23c%3Fd.md\""));
        assert!(!html.contains('\u{202E}'));
        assert!(!html.contains('\u{E0041}'));
        assert!(html.contains("SafeTitle"));
    }

    #[test]
    fn srs_and_graph_ssr_pages_escape_untrusted_text_and_emit_zero_js() {
        let cards = vec![srx_proto::SrsCardEntry {
            block_id: 7,
            slug: "<script>bad</script>".to_owned(),
            rel_path: "pages/card.md".to_owned(),
            ord: 0,
            prompt_redacted: "Q & A".to_owned(),
            answer_redacted: String::new(),
            ease_bp: 2500,
            interval_days: 1,
            repetitions: 0,
            lapses: 0,
            due_epoch_s: 1_700_000_000,
            last_rating: None,
        }];
        let srs_html = render_srs_page(&cards, 1);
        assert!(!srs_html.contains("<script>"));
        assert!(srs_html.contains("&lt;script&gt;bad&lt;/script&gt;"));
        assert!(srs_html.contains("Q &amp; A"));

        let layout = srx_proto::GraphForceLayoutResp {
            graph_rev: 2,
            iterations_run: 10,
            truncated: false,
            nodes: vec![srx_proto::GraphLayoutNode {
                slug: "n1".to_owned(),
                title: "<img onerror=1>".to_owned(),
                grammar: 1,
                degree: 1,
                x_bp: 5000,
                y_bp: 5000,
            }],
            edges: Vec::new(),
        };
        let graph_html = render_graph_page(&layout);
        assert!(graph_html.contains("<svg "));
        assert!(!graph_html.contains("<script"));
        assert!(!graph_html.contains("<img onerror"));
        assert!(graph_html.contains("&lt;img onerror=1&gt;"));
    }

    #[test]
    fn datalog_whiteboard_and_pdf_ssr_pages_escape_xss_and_emit_zero_js() {
        let dl = render_datalog_page(
            "<script>x()</script>",
            Some(&srx_proto::GraphDatalogQueryResp {
                graph_rev: 2,
                preset: srx_proto::DatalogResultPreset::Compact,
                strata_used: 1,
                joins_used: 1,
                recursive_depth: 0,
                rows: vec![srx_proto::GraphQueryRow {
                    slug: "<b>s</b>".to_owned(),
                    rel_path: "pages/s.md".to_owned(),
                    ord: 0,
                    body_redacted: "<img onerror=1>".to_owned(),
                    task_state: Some("TODO".to_owned()),
                    priority: None,
                    due_ns: None,
                    trust_rank: TrustRank::RepoUnverified,
                }],
                total_count: 1,
                next_cursor: None,
                has_more: false,
                cas_overflow_digest: None,
                diagnostic: None,
            }),
        );
        assert_zero_js_zero_storage(&dl);
        assert!(dl.contains("action=\"/datalog\""));
        assert!(dl.contains("&lt;script&gt;x()&lt;/script&gt;"));
        assert!(dl.contains("&lt;img onerror=1&gt;"));

        let wb = render_whiteboard_page(
            "arch",
            Some(&srx_kit::WhiteboardDocument {
                version: 1,
                title: "<script>wb</script>".to_owned(),
                shapes: vec![srx_kit::WhiteboardShape {
                    id: "s1".to_owned(),
                    kind: srx_kit::WhiteboardShapeKind::Rect,
                    x_bp: 1000,
                    y_bp: 1000,
                    w_bp: 2000,
                    h_bp: 1000,
                    label: "<img src=x onerror=1>".to_owned(),
                    target: String::new(),
                    from_id: None,
                    to_id: None,
                    color: None,
                }],
            }),
            true,
            "abcd",
        );
        assert_zero_js_zero_storage(&wb);
        assert!(wb.contains("<svg "));
        assert!(wb.contains("&lt;script&gt;wb&lt;/script&gt;"));
        assert!(wb.contains("&lt;img src=x onerror=1&gt;"));

        let pdf = render_pdf_notes_page(
            "paper",
            Some(&srx_kit::PdfAnnotationSidecar {
                version: 1,
                pdf_stem: "paper".to_owned(),
                annotations: vec![srx_kit::PdfAnnotation {
                    id: "a1".to_owned(),
                    page: 3,
                    kind: srx_kit::PdfAnnotKind::Highlight,
                    x_bp: 500,
                    y_bp: 500,
                    w_bp: 1000,
                    h_bp: 400,
                    color: "#f5c542".to_owned(),
                    note_redacted: "<script>p</script>".to_owned(),
                    quote_redacted: None,
                    block_uuid: None,
                }],
            }),
            true,
            "ef01",
        );
        assert_zero_js_zero_storage(&pdf);
        assert!(pdf.contains("Source PDF read-only"));
        assert!(pdf.contains("&lt;script&gt;p&lt;/script&gt;"));
    }
}
