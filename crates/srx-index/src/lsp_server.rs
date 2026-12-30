//! Minimal pure-Rust Sharbh-as-LSP-server over Content-Length JSON-RPC 2.0 (`ADR-0035`).

use crate::lsp_client::{decode_lsp_frame, encode_lsp_frame};
use crate::scip::{
    MAX_SCIP_FILE_BYTES, ScipDocument, ScipSymbolDef, ScipSymbolKind, extract_scip_document,
};
use crate::types::IndexError;
use serde_json::{Value, json};
use srx_proto::{PositionEncoding, is_bidi_override, is_invisible_or_control};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, Write};

/// Maximum open documents retained in memory by [`SharbhLspServer`].
pub const MAX_LSP_SERVER_DOCS: usize = 256;
const MAX_WORKSPACE_SYMBOL_QUERY_BYTES: usize = 256;
const MAX_WORKSPACE_SYMBOL_RESULTS: usize = 256;
const MAX_REFERENCE_LOCATIONS: usize = 256;
const MAX_CODE_ACTION_EDITS: usize = 256;
const MAX_COMPLETION_ITEMS: usize = 64;

/// Live diagnostic projection event emitted by [`SharbhLspServer`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LspSurfaceEvent {
    DiagnosticsUpdated {
        uri: String,
        diags: Vec<srx_proto::LspDiagSummary>,
    },
    DocumentClosed {
        uri: String,
    },
}

struct OpenLspDoc {
    text: String,
    scip: ScipDocument,
}

/// Stateful pure-Rust LSP `3.18` server exposing document symbols, hover, definition, and diagnostics.
#[derive(Default)]
pub struct SharbhLspServer {
    docs: BTreeMap<String, OpenLspDoc>,
    position_encoding: PositionEncoding,
    shutdown_requested: bool,
}

impl SharbhLspServer {
    /// Creates a new LSP server defaulting to UTF-16 position encoding.
    #[must_use]
    pub fn new() -> Self {
        Self {
            docs: BTreeMap::new(),
            position_encoding: PositionEncoding::Utf16,
            shutdown_requested: false,
        }
    }

    /// Serves Content-Length framed JSON-RPC 2.0 messages until `exit` or EOF.
    pub fn serve_stdio<R: BufRead, W: Write>(
        &mut self,
        reader: &mut R,
        writer: &mut W,
    ) -> Result<(), IndexError> {
        self.serve_stdio_with_observer(reader, writer, |_| {})
    }

    /// Serves Content-Length framed JSON-RPC 2.0 messages and emits [`LspSurfaceEvent`] updates.
    pub fn serve_stdio_with_observer<R: BufRead, W: Write, F: FnMut(LspSurfaceEvent)>(
        &mut self,
        reader: &mut R,
        writer: &mut W,
        mut on_event: F,
    ) -> Result<(), IndexError> {
        while let Some(msg) = decode_lsp_frame(reader)? {
            let Some(method) = msg.get("method").and_then(Value::as_str) else {
                continue;
            };
            let id = msg.get("id").cloned();
            let params = msg.get("params").unwrap_or(&Value::Null);
            match method {
                "initialize" => {
                    self.position_encoding = negotiate_encoding(params);
                    let result = json!({
                        "capabilities": {
                            "positionEncoding": self.position_encoding.as_lsp_str(),
                            "textDocumentSync": 1,
                            "documentSymbolProvider": true,
                            "workspaceSymbolProvider": true,
                            "hoverProvider": true,
                            "definitionProvider": true,
                            "referencesProvider": true,
                            "codeActionProvider": {
                                "codeActionKinds": ["quickfix"]
                            },
                            "completionProvider": {
                                "resolveProvider": false
                            },
                            "diagnosticProvider": {
                                "interFileDependencies": false,
                                "workspaceDiagnostics": false
                            }
                        },
                        "serverInfo": {
                            "name": "sharbh-lsp",
                            "version": env!("CARGO_PKG_VERSION")
                        }
                    });
                    if let Some(req_id) = id {
                        write_lsp_reply(writer, req_id, Ok(result))?;
                    }
                }
                "initialized" => {}
                "textDocument/didOpen" => {
                    if let Some(doc) = params.get("textDocument")
                        && let (Some(uri), Some(text)) = (
                            doc.get("uri").and_then(Value::as_str),
                            doc.get("text").and_then(Value::as_str),
                        )
                    {
                        self.upsert_doc(uri, text)?;
                        let diags = self.collect_bidi_diagnostics(uri);
                        on_event(LspSurfaceEvent::DiagnosticsUpdated {
                            uri: uri.to_owned(),
                            diags,
                        });
                    }
                }
                "textDocument/didChange" => {
                    if let Some(uri) = params
                        .get("textDocument")
                        .and_then(|d| d.get("uri"))
                        .and_then(Value::as_str)
                        && let Some(text) = params
                            .get("contentChanges")
                            .and_then(Value::as_array)
                            .and_then(|arr| arr.last())
                            .and_then(|c| c.get("text"))
                            .and_then(Value::as_str)
                    {
                        self.upsert_doc(uri, text)?;
                        let diags = self.collect_bidi_diagnostics(uri);
                        on_event(LspSurfaceEvent::DiagnosticsUpdated {
                            uri: uri.to_owned(),
                            diags,
                        });
                    }
                }
                "textDocument/didClose" => {
                    if let Some(uri) = params
                        .get("textDocument")
                        .and_then(|d| d.get("uri"))
                        .and_then(Value::as_str)
                    {
                        self.docs.remove(uri);
                        on_event(LspSurfaceEvent::DocumentClosed {
                            uri: uri.to_owned(),
                        });
                    }
                }
                "textDocument/documentSymbol" => {
                    let uri = doc_uri(params).unwrap_or("");
                    let encoding = self.position_encoding;
                    let items: Vec<Value> = self
                        .docs
                        .get(uri)
                        .map(|doc| {
                            doc.scip
                                .symbols
                                .iter()
                                .map(|s| {
                                    let line0 = s.line.saturating_sub(1);
                                    let name = short_symbol_name(&s.symbol_id);
                                    let end_char: usize =
                                        name.chars().map(|ch| char_units(ch, encoding)).sum();
                                    json!({
                                        "name": name,
                                        "kind": lsp_symbol_kind(s.kind),
                                        "range": {
                                            "start": { "line": line0, "character": 0 },
                                            "end": { "line": line0, "character": end_char }
                                        },
                                        "selectionRange": {
                                            "start": { "line": line0, "character": 0 },
                                            "end": { "line": line0, "character": end_char }
                                        }
                                    })
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    if let Some(req_id) = id {
                        write_lsp_reply(writer, req_id, Ok(Value::Array(items)))?;
                    }
                }
                "textDocument/hover" => {
                    let result = match self.find_symbol_at(params) {
                        Some((_, sym)) => json!({
                            "contents": {
                                "kind": "markdown",
                                "value": format!("```text\n{}\n```", sym.signature)
                            }
                        }),
                        None => Value::Null,
                    };
                    if let Some(req_id) = id {
                        write_lsp_reply(writer, req_id, Ok(result))?;
                    }
                }
                "textDocument/definition" => {
                    let result = match self.find_symbol_at(params) {
                        Some((uri, sym)) => {
                            let line0 = sym.line.saturating_sub(1);
                            json!({
                                "uri": uri,
                                "range": {
                                    "start": { "line": line0, "character": 0 },
                                    "end": { "line": line0, "character": 0 }
                                }
                            })
                        }
                        None => Value::Null,
                    };
                    if let Some(req_id) = id {
                        write_lsp_reply(writer, req_id, Ok(result))?;
                    }
                }
                "textDocument/diagnostic" => {
                    let uri = doc_uri(params).unwrap_or("");
                    let encoding = self.position_encoding;
                    let mut items = Vec::new();
                    if let Some(doc) = self.docs.get(uri) {
                        for (line_idx, line) in doc.text.lines().enumerate() {
                            let mut start = 0usize;
                            for ch in line.chars() {
                                let end = start + char_units(ch, encoding);
                                if is_bidi_override(ch) {
                                    items.push(json!({
                                        "range": {
                                            "start": { "line": line_idx, "character": start },
                                            "end": { "line": line_idx, "character": end }
                                        },
                                        "severity": 1,
                                        "source": "sharbh-lsp",
                                        "message": format!("Trojan-Source BiDi override U+{:04X}", ch as u32)
                                    }));
                                }
                                start = end;
                            }
                        }
                    }
                    if let Some(req_id) = id {
                        write_lsp_reply(
                            writer,
                            req_id,
                            Ok(json!({
                                "kind": "full",
                                "items": items
                            })),
                        )?;
                    }
                }
                "workspace/symbol" => {
                    let items = self.handle_workspace_symbol(params);
                    if let Some(req_id) = id {
                        write_lsp_reply(writer, req_id, Ok(Value::Array(items)))?;
                    }
                }
                "textDocument/references" => {
                    let items = self.handle_references(params);
                    if let Some(req_id) = id {
                        write_lsp_reply(writer, req_id, Ok(Value::Array(items)))?;
                    }
                }
                "textDocument/codeAction" => {
                    let items = self.handle_code_action(params);
                    if let Some(req_id) = id {
                        write_lsp_reply(writer, req_id, Ok(Value::Array(items)))?;
                    }
                }
                "textDocument/completion" => {
                    let list = self.handle_completion(params);
                    if let Some(req_id) = id {
                        write_lsp_reply(writer, req_id, Ok(list))?;
                    }
                }
                "shutdown" => {
                    self.shutdown_requested = true;
                    if let Some(req_id) = id {
                        write_lsp_reply(writer, req_id, Ok(Value::Null))?;
                    }
                }
                "exit" => break,
                _ => {
                    if let Some(req_id) = id {
                        write_lsp_reply(
                            writer,
                            req_id,
                            Err((-32601, format!("method not found: {method}"))),
                        )?;
                    }
                }
            }
        }
        Ok(())
    }

    fn collect_bidi_diagnostics(&self, uri: &str) -> Vec<srx_proto::LspDiagSummary> {
        let encoding = self.position_encoding;
        let mut out = Vec::new();
        if let Some(doc) = self.docs.get(uri) {
            for (line_idx, line) in doc.text.lines().enumerate() {
                let mut start = 0usize;
                for ch in line.chars() {
                    let end = start + char_units(ch, encoding);
                    if is_bidi_override(ch) {
                        out.push(srx_proto::LspDiagSummary {
                            uri: uri.to_owned(),
                            line: u32::try_from(line_idx).unwrap_or(u32::MAX),
                            character: u32::try_from(start).unwrap_or(u32::MAX),
                            severity: 1,
                            code: Some("BIDI".to_owned()),
                            message: format!("Trojan-Source BiDi override U+{:04X}", ch as u32),
                        });
                    }
                    start = end;
                }
            }
        }
        out
    }

    fn upsert_doc(&mut self, uri: &str, text: &str) -> Result<(), IndexError> {
        if !self.docs.contains_key(uri) && self.docs.len() >= MAX_LSP_SERVER_DOCS {
            return Err(IndexError::InvalidInput(format!(
                "LSP server open document cap ({MAX_LSP_SERVER_DOCS}) exceeded"
            )));
        }
        if (text.len() as u64) > MAX_SCIP_FILE_BYTES {
            return Err(IndexError::InvalidInput(
                "LSP document exceeds SCIP file byte limit".to_owned(),
            ));
        }
        let file_id = uri.strip_prefix("file://").unwrap_or(uri);
        let scip = extract_scip_document(file_id, text);
        self.docs.insert(
            uri.to_owned(),
            OpenLspDoc {
                text: text.to_owned(),
                scip,
            },
        );
        Ok(())
    }

    fn find_symbol_at(&self, params: &Value) -> Option<(String, &ScipSymbolDef)> {
        let uri = doc_uri(params)?;
        let line = usize::try_from(params.get("position")?.get("line")?.as_u64()?).ok()?;
        let character =
            usize::try_from(params.get("position")?.get("character")?.as_u64()?).ok()?;
        let doc = self.docs.get(uri)?;
        let line_text = doc.text.lines().nth(line)?;
        let byte_col = character_to_byte(line_text, character, self.position_encoding);
        let ident = extract_ident_at(line_text, byte_col)?;
        for (doc_uri, open) in &self.docs {
            if let Some(sym) = open
                .scip
                .symbols
                .iter()
                .find(|s| short_symbol_name(&s.symbol_id) == ident)
            {
                return Some((doc_uri.clone(), sym));
            }
        }
        None
    }

    fn handle_workspace_symbol(&self, params: &Value) -> Vec<Value> {
        let raw_query = params.get("query").and_then(Value::as_str).unwrap_or("");
        let mut clean_query =
            String::with_capacity(raw_query.len().min(MAX_WORKSPACE_SYMBOL_QUERY_BYTES));
        for ch in raw_query.chars().filter(|c| !is_invisible_or_control(*c)) {
            if clean_query.len() + ch.len_utf8() > MAX_WORKSPACE_SYMBOL_QUERY_BYTES {
                break;
            }
            clean_query.push(ch);
        }
        let query_lower = clean_query.to_ascii_lowercase();
        let encoding = self.position_encoding;
        let mut items = Vec::new();
        for (uri, open) in &self.docs {
            for sym in &open.scip.symbols {
                if items.len() >= MAX_WORKSPACE_SYMBOL_RESULTS {
                    return items;
                }
                let name = short_symbol_name(&sym.symbol_id);
                if !query_lower.is_empty() && !name.to_ascii_lowercase().contains(&query_lower) {
                    continue;
                }
                let line0 = sym.line.saturating_sub(1);
                let end_char = usize::try_from(line0)
                    .ok()
                    .and_then(|idx| open.text.lines().nth(idx))
                    .map_or(0usize, |l| l.chars().map(|c| char_units(c, encoding)).sum());
                items.push(json!({
                    "name": name,
                    "kind": lsp_symbol_kind(sym.kind),
                    "location": {
                        "uri": uri,
                        "range": {
                            "start": { "line": line0, "character": 0 },
                            "end": { "line": line0, "character": end_char }
                        }
                    }
                }));
            }
        }
        items
    }

    fn handle_references(&self, params: &Value) -> Vec<Value> {
        let Some(uri) = doc_uri(params) else {
            return Vec::new();
        };
        let Some(pos) = params.get("position") else {
            return Vec::new();
        };
        let (Some(line_u64), Some(char_u64)) = (
            pos.get("line").and_then(Value::as_u64),
            pos.get("character").and_then(Value::as_u64),
        ) else {
            return Vec::new();
        };
        let (Ok(line_idx), Ok(character)) = (usize::try_from(line_u64), usize::try_from(char_u64))
        else {
            return Vec::new();
        };
        let Some(doc) = self.docs.get(uri) else {
            return Vec::new();
        };
        let Some(line_text) = doc.text.lines().nth(line_idx) else {
            return Vec::new();
        };
        let byte_col = character_to_byte(line_text, character, self.position_encoding);
        let Some(ident) = extract_ident_at(line_text, byte_col) else {
            return Vec::new();
        };
        let include_decl = params
            .get("context")
            .and_then(|c| c.get("includeDeclaration"))
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let decl_loc = if include_decl {
            None
        } else {
            self.find_symbol_at(params).and_then(|(def_uri, sym)| {
                usize::try_from(sym.line.saturating_sub(1))
                    .ok()
                    .map(|line0| (def_uri, line0))
            })
        };
        let encoding = self.position_encoding;
        let is_ident_char = |c: char| c.is_alphanumeric() || c == '_';
        let mut locations = Vec::new();
        for (scan_uri, open) in &self.docs {
            for (scan_line, scan_text) in open.text.lines().enumerate() {
                let is_decl_line = decl_loc.as_ref().is_some_and(|(def_uri, def_line)| {
                    scan_uri == def_uri && scan_line == *def_line
                });
                let mut skipped_decl = false;
                let mut offset = 0usize;
                while offset + ident.len() <= scan_text.len() {
                    let Some(rel) = scan_text[offset..].find(&ident) else {
                        break;
                    };
                    let start = offset + rel;
                    let end = start + ident.len();
                    let left_ok = scan_text[..start]
                        .chars()
                        .next_back()
                        .is_none_or(|c| !is_ident_char(c));
                    let right_ok = scan_text[end..]
                        .chars()
                        .next()
                        .is_none_or(|c| !is_ident_char(c));
                    if left_ok && right_ok {
                        if is_decl_line && !skipped_decl {
                            skipped_decl = true;
                            offset = end;
                            continue;
                        }
                        let start_col = byte_to_character(scan_text, start, encoding);
                        let end_col = byte_to_character(scan_text, end, encoding);
                        locations.push(json!({
                            "uri": scan_uri,
                            "range": {
                                "start": { "line": scan_line, "character": start_col },
                                "end": { "line": scan_line, "character": end_col }
                            }
                        }));
                        if locations.len() >= MAX_REFERENCE_LOCATIONS {
                            return locations;
                        }
                    }
                    offset = end;
                }
            }
        }
        locations
    }

    fn handle_code_action(&self, params: &Value) -> Vec<Value> {
        let Some(uri) = doc_uri(params) else {
            return Vec::new();
        };
        let Some(doc) = self.docs.get(uri) else {
            return Vec::new();
        };
        let req_range = params.get("range").and_then(|r| {
            let start = r.get("start")?;
            let end = r.get("end")?;
            Some((
                usize::try_from(start.get("line")?.as_u64()?).ok()?,
                usize::try_from(start.get("character")?.as_u64()?).ok()?,
                usize::try_from(end.get("line")?.as_u64()?).ok()?,
                usize::try_from(end.get("character")?.as_u64()?).ok()?,
            ))
        });
        let encoding = self.position_encoding;
        let mut edits = Vec::new();
        'lines: for (line_idx, line) in doc.text.lines().enumerate() {
            if let Some((start_line, _, end_line, _)) = req_range
                && (line_idx < start_line || line_idx > end_line)
            {
                continue;
            }
            let mut col = 0usize;
            for ch in line.chars() {
                let end_col = col + char_units(ch, encoding);
                if is_bidi_override(ch) {
                    let in_range = match req_range {
                        Some((start_line, start_char, end_line, end_char))
                            if start_line == end_line && start_char < end_char =>
                        {
                            end_col > start_char && col < end_char
                        }
                        _ => true,
                    };
                    if in_range {
                        edits.push(json!({
                            "range": {
                                "start": { "line": line_idx, "character": col },
                                "end": { "line": line_idx, "character": end_col }
                            },
                            "newText": ""
                        }));
                        if edits.len() >= MAX_CODE_ACTION_EDITS {
                            break 'lines;
                        }
                    }
                }
                col = end_col;
            }
        }
        if edits.is_empty() {
            return Vec::new();
        }
        vec![json!({
            "title": "Strip Trojan-Source BiDi overrides",
            "kind": "quickfix",
            "isPreferred": true,
            "edit": {
                "changes": {
                    uri: edits
                }
            }
        })]
    }

    fn handle_completion(&self, params: &Value) -> Value {
        let empty = || json!({ "isIncomplete": false, "items": [] });
        let Some(uri) = doc_uri(params) else {
            return empty();
        };
        let Some(pos) = params.get("position") else {
            return empty();
        };
        let (Some(line_u64), Some(char_u64)) = (
            pos.get("line").and_then(Value::as_u64),
            pos.get("character").and_then(Value::as_u64),
        ) else {
            return empty();
        };
        let (Ok(line_idx), Ok(character)) = (usize::try_from(line_u64), usize::try_from(char_u64))
        else {
            return empty();
        };
        let Some(doc) = self.docs.get(uri) else {
            return empty();
        };
        let Some(line_text) = doc.text.lines().nth(line_idx) else {
            return empty();
        };
        let byte_col = character_to_byte(line_text, character, self.position_encoding);
        let raw_prefix = extract_prefix_before(line_text, byte_col);
        let mut clean_prefix = String::with_capacity(raw_prefix.len());
        for ch in raw_prefix.chars().filter(|c| !is_invisible_or_control(*c)) {
            if clean_prefix.len() + ch.len_utf8() > MAX_WORKSPACE_SYMBOL_QUERY_BYTES {
                break;
            }
            clean_prefix.push(ch);
        }
        let prefix_lower = clean_prefix.to_ascii_lowercase();
        let mut seen = BTreeSet::new();
        let mut items = Vec::new();
        let mut is_incomplete = false;
        for open in self.docs.values() {
            for sym in &open.scip.symbols {
                let name = short_symbol_name(&sym.symbol_id);
                if !prefix_lower.is_empty() && !name.to_ascii_lowercase().starts_with(&prefix_lower)
                {
                    continue;
                }
                if !seen.insert(name) {
                    continue;
                }
                if items.len() >= MAX_COMPLETION_ITEMS {
                    is_incomplete = true;
                    break;
                }
                items.push(json!({
                    "label": name,
                    "kind": lsp_completion_kind(sym.kind),
                    "detail": sym.signature
                }));
            }
            if is_incomplete {
                break;
            }
        }
        json!({
            "isIncomplete": is_incomplete,
            "items": items
        })
    }
}

fn negotiate_encoding(params: &Value) -> PositionEncoding {
    let supports_utf8 = params
        .get("capabilities")
        .and_then(|c| c.get("general"))
        .and_then(|g| g.get("positionEncodings"))
        .and_then(Value::as_array)
        .is_some_and(|arr| arr.iter().any(|v| v.as_str() == Some("utf-8")));
    if supports_utf8 {
        PositionEncoding::Utf8
    } else {
        PositionEncoding::Utf16
    }
}

/// Returns the number of LSP `character` units that `ch` occupies in `encoding`.
const fn char_units(ch: char, encoding: PositionEncoding) -> usize {
    match encoding {
        PositionEncoding::Utf8 => ch.len_utf8(),
        PositionEncoding::Utf16 => ch.len_utf16(),
        PositionEncoding::Utf32 => 1,
    }
}

/// Converts an LSP `character` offset to a byte index inside one line.
///
/// Clamps offsets past the line end, and moves offsets inside a character to its start.
fn character_to_byte(line: &str, character: usize, encoding: PositionEncoding) -> usize {
    let mut units = 0usize;
    for (byte, ch) in line.char_indices() {
        units += char_units(ch, encoding);
        if units > character {
            return byte;
        }
    }
    line.len()
}

/// Converts a UTF-8 byte index inside one line to an LSP `character` offset.
fn byte_to_character(line: &str, byte_offset: usize, encoding: PositionEncoding) -> usize {
    line.char_indices()
        .take_while(|(idx, _)| *idx < byte_offset)
        .map(|(_, ch)| char_units(ch, encoding))
        .sum()
}

fn doc_uri(params: &Value) -> Option<&str> {
    params
        .get("textDocument")
        .and_then(|d| d.get("uri"))
        .and_then(Value::as_str)
}

fn short_symbol_name(symbol_id: &str) -> &str {
    symbol_id
        .rsplit_once('#')
        .map_or(symbol_id, |(_, name)| name)
}

const fn lsp_symbol_kind(kind: ScipSymbolKind) -> u32 {
    match kind {
        ScipSymbolKind::Function => 12,
        ScipSymbolKind::Method => 6,
        ScipSymbolKind::Struct => 23,
        ScipSymbolKind::Trait => 11,
        ScipSymbolKind::Module => 2,
        ScipSymbolKind::Type => 26,
        ScipSymbolKind::Constant => 14,
    }
}

const fn lsp_completion_kind(kind: ScipSymbolKind) -> u32 {
    match kind {
        ScipSymbolKind::Function => 3,
        ScipSymbolKind::Method => 2,
        ScipSymbolKind::Struct => 22,
        ScipSymbolKind::Trait => 8,
        ScipSymbolKind::Module => 9,
        ScipSymbolKind::Type => 25,
        ScipSymbolKind::Constant => 21,
    }
}

fn extract_prefix_before(line: &str, byte_col: usize) -> &str {
    let clamped = byte_col.min(line.len());
    let is_ident = |c: char| c.is_alphanumeric() || c == '_';
    let mut start = clamped;
    for (idx, ch) in line[..clamped].char_indices().rev() {
        if is_ident(ch) {
            start = idx;
        } else {
            break;
        }
    }
    &line[start..clamped]
}

/// Extracts the Unicode identifier that contains the UTF-8 `byte_col` inside `line`.
///
/// Clamps positions past the line content to the final character, which resolves end-of-line hovers.
fn extract_ident_at(line: &str, byte_col: usize) -> Option<String> {
    if line.is_empty() {
        return None;
    }
    let is_ident = |c: char| c.is_alphanumeric() || c == '_';
    let mut target_start = 0usize;
    let mut target_ch = None;
    for (idx, ch) in line.char_indices() {
        let end = idx + ch.len_utf8();
        target_start = idx;
        target_ch = Some(ch);
        if byte_col < end {
            break;
        }
    }
    let ch = target_ch?;
    if !is_ident(ch) {
        return None;
    }
    let mut start = target_start;
    for (idx, prev) in line[..target_start].char_indices().rev() {
        if is_ident(prev) {
            start = idx;
        } else {
            break;
        }
    }
    let base_end = target_start + ch.len_utf8();
    let mut end = base_end;
    for (rel, next) in line[base_end..].char_indices() {
        if is_ident(next) {
            end = base_end + rel + next.len_utf8();
        } else {
            break;
        }
    }
    Some(line[start..end].to_owned())
}

fn write_lsp_reply<W: Write>(
    writer: &mut W,
    id: Value,
    outcome: Result<Value, (i32, String)>,
) -> Result<(), IndexError> {
    let payload = match outcome {
        Ok(result) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": result
        }),
        Err((code, message)) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": code, "message": message }
        }),
    };
    let frame = encode_lsp_frame(&payload)?;
    writer
        .write_all(&frame)
        .and_then(|()| writer.flush())
        .map_err(|e| IndexError::InvalidInput(format!("LSP reply write failed: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn lsp_server_handles_full_lifecycle_symbols_hover_def_and_bidi_diagnostics()
    -> Result<(), Box<dyn std::error::Error>> {
        let requests = vec![
            json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": { "capabilities": { "general": { "positionEncodings": ["utf-8", "utf-16"] } } }
            }),
            json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} }),
            json!({
                "jsonrpc": "2.0",
                "method": "textDocument/didOpen",
                "params": {
                    "textDocument": {
                        "uri": "file:///repo/main.rs",
                        "text": "fn greet() {}\nfn main() { greet(); }\n"
                    }
                }
            }),
            json!({
                "jsonrpc": "2.0",
                "method": "textDocument/didOpen",
                "params": {
                    "textDocument": {
                        "uri": "file:///repo/evil.rs",
                        "text": "let s = \"a\u{202E}b\";\n"
                    }
                }
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "textDocument/documentSymbol",
                "params": { "textDocument": { "uri": "file:///repo/main.rs" } }
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "textDocument/hover",
                "params": {
                    "textDocument": { "uri": "file:///repo/main.rs" },
                    "position": { "line": 1, "character": 13 }
                }
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "textDocument/definition",
                "params": {
                    "textDocument": { "uri": "file:///repo/main.rs" },
                    "position": { "line": 1, "character": 13 }
                }
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 5,
                "method": "textDocument/diagnostic",
                "params": { "textDocument": { "uri": "file:///repo/evil.rs" } }
            }),
            json!({ "jsonrpc": "2.0", "id": 6, "method": "shutdown", "params": null }),
            json!({ "jsonrpc": "2.0", "method": "exit", "params": null }),
        ];

        let mut input = Vec::new();
        for req in &requests {
            input.extend_from_slice(&encode_lsp_frame(req)?);
        }
        let mut output = Vec::new();
        let mut server = SharbhLspServer::new();
        server.serve_stdio(&mut Cursor::new(input), &mut output)?;

        let mut out_cur = Cursor::new(output);
        let mut replies = Vec::new();
        while let Some(v) = decode_lsp_frame(&mut out_cur)? {
            replies.push(v);
        }
        assert_eq!(replies.len(), 6);
        assert_eq!(
            replies[0]["result"]["capabilities"]["positionEncoding"],
            "utf-8"
        );
        assert_eq!(
            replies[1]["result"].as_array().map(Vec::len).unwrap_or(0),
            2
        );
        let hover_text = replies[2]["result"]["contents"]["value"]
            .as_str()
            .unwrap_or("");
        assert!(hover_text.contains("greet"));
        assert_eq!(replies[3]["result"]["uri"], "file:///repo/main.rs");
        assert_eq!(replies[3]["result"]["range"]["start"]["line"], 0);
        assert_eq!(replies[4]["result"]["kind"], "full");
        assert_eq!(
            replies[4]["result"]["items"].as_array().map(Vec::len),
            Some(1)
        );
        assert_eq!(replies[5]["result"], Value::Null);
        assert!(server.shutdown_requested);
        Ok(())
    }

    fn run_session(requests: &[Value]) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
        let mut input = Vec::new();
        for req in requests {
            input.extend_from_slice(&encode_lsp_frame(req)?);
        }
        let mut output = Vec::new();
        let mut server = SharbhLspServer::new();
        server.serve_stdio(&mut Cursor::new(input), &mut output)?;
        let mut out_cur = Cursor::new(output);
        let mut replies = Vec::new();
        while let Some(v) = decode_lsp_frame(&mut out_cur)? {
            replies.push(v);
        }
        Ok(replies)
    }

    fn init_request(encodings: Value) -> Value {
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "capabilities": { "general": { "positionEncodings": encodings } } }
        })
    }

    fn did_open(uri: &str, text: &str) -> Value {
        json!({
            "jsonrpc": "2.0",
            "method": "textDocument/didOpen",
            "params": { "textDocument": { "uri": uri, "text": text } }
        })
    }

    #[test]
    fn hover_and_definition_resolve_non_ascii_columns_in_utf8()
    -> Result<(), Box<dyn std::error::Error>> {
        let replies = run_session(&[
            init_request(json!(["utf-8"])),
            did_open("file:///repo/main.rs", "fn xy() {}\n// \u{1F600} xy zw\n"),
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "textDocument/hover",
                "params": {
                    "textDocument": { "uri": "file:///repo/main.rs" },
                    "position": { "line": 1, "character": 8 }
                }
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "textDocument/definition",
                "params": {
                    "textDocument": { "uri": "file:///repo/main.rs" },
                    "position": { "line": 1, "character": 8 }
                }
            }),
            json!({ "jsonrpc": "2.0", "method": "exit", "params": null }),
        ])?;
        assert_eq!(
            replies[0]["result"]["capabilities"]["positionEncoding"],
            "utf-8"
        );
        let hover = replies[1]["result"]["contents"]["value"]
            .as_str()
            .unwrap_or("");
        assert!(
            hover.contains("xy"),
            "utf-8 hover must resolve xy, got {hover:?}"
        );
        assert_eq!(replies[2]["result"]["uri"], "file:///repo/main.rs");
        assert_eq!(replies[2]["result"]["range"]["start"]["line"], 0);
        Ok(())
    }

    #[test]
    fn definition_resolves_single_char_ident_after_non_bmp_in_utf16()
    -> Result<(), Box<dyn std::error::Error>> {
        let replies = run_session(&[
            init_request(json!(["utf-16"])),
            did_open("file:///repo/main.rs", "fn g() {}\n\u{1F600}g;\n"),
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "textDocument/hover",
                "params": {
                    "textDocument": { "uri": "file:///repo/main.rs" },
                    "position": { "line": 1, "character": 2 }
                }
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "textDocument/definition",
                "params": {
                    "textDocument": { "uri": "file:///repo/main.rs" },
                    "position": { "line": 1, "character": 2 }
                }
            }),
            json!({ "jsonrpc": "2.0", "method": "exit", "params": null }),
        ])?;
        assert_eq!(
            replies[0]["result"]["capabilities"]["positionEncoding"],
            "utf-16"
        );
        let hover = replies[1]["result"]["contents"]["value"]
            .as_str()
            .unwrap_or("");
        assert!(
            hover.contains('g'),
            "utf-16 hover must resolve g, got {hover:?}"
        );
        assert_eq!(replies[2]["result"]["uri"], "file:///repo/main.rs");
        assert_eq!(replies[2]["result"]["range"]["start"]["line"], 0);
        Ok(())
    }

    #[test]
    fn document_symbol_ranges_stay_consistent_with_non_ascii_lines()
    -> Result<(), Box<dyn std::error::Error>> {
        let replies = run_session(&[
            init_request(json!(["utf-8"])),
            did_open("file:///repo/main.rs", "// \u{1F600}\nfn main() {}\n"),
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "textDocument/documentSymbol",
                "params": { "textDocument": { "uri": "file:///repo/main.rs" } }
            }),
            json!({ "jsonrpc": "2.0", "method": "exit", "params": null }),
        ])?;
        let items = replies[1]["result"].as_array().cloned().unwrap_or_default();
        assert_eq!(items.len(), 1);
        let sym = &items[0];
        assert_eq!(sym["name"], "main");
        assert_eq!(sym["range"]["end"]["character"], 4);
        assert_eq!(sym["selectionRange"]["start"], sym["range"]["start"]);
        assert_eq!(sym["selectionRange"]["end"], sym["range"]["end"]);
        Ok(())
    }

    #[test]
    fn diagnostics_report_bidi_columns_in_utf8() -> Result<(), Box<dyn std::error::Error>> {
        let replies = run_session(&[
            init_request(json!(["utf-8"])),
            did_open("file:///repo/evil.rs", "\u{1F600}\u{202E}\n"),
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "textDocument/diagnostic",
                "params": { "textDocument": { "uri": "file:///repo/evil.rs" } }
            }),
            json!({ "jsonrpc": "2.0", "method": "exit", "params": null }),
        ])?;
        let items = replies[1]["result"]["items"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["range"]["start"]["character"], 4);
        assert_eq!(items[0]["range"]["end"]["character"], 7);
        Ok(())
    }

    #[test]
    fn diagnostics_report_bidi_columns_in_utf16() -> Result<(), Box<dyn std::error::Error>> {
        let replies = run_session(&[
            init_request(json!(["utf-16"])),
            did_open("file:///repo/evil.rs", "\u{1F600}\u{202E}\n"),
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "textDocument/diagnostic",
                "params": { "textDocument": { "uri": "file:///repo/evil.rs" } }
            }),
            json!({ "jsonrpc": "2.0", "method": "exit", "params": null }),
        ])?;
        let items = replies[1]["result"]["items"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0]["range"]["start"]["character"], 2);
        assert_eq!(items[0]["range"]["end"]["character"], 3);
        Ok(())
    }

    #[test]
    fn ascii_positions_remain_unchanged() -> Result<(), Box<dyn std::error::Error>> {
        let replies = run_session(&[
            init_request(json!(["utf-8"])),
            did_open(
                "file:///repo/main.rs",
                "fn greet() {}\nfn main() { greet(); }\n",
            ),
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "textDocument/documentSymbol",
                "params": { "textDocument": { "uri": "file:///repo/main.rs" } }
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "textDocument/hover",
                "params": {
                    "textDocument": { "uri": "file:///repo/main.rs" },
                    "position": { "line": 1, "character": 13 }
                }
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "textDocument/definition",
                "params": {
                    "textDocument": { "uri": "file:///repo/main.rs" },
                    "position": { "line": 1, "character": 13 }
                }
            }),
            json!({ "jsonrpc": "2.0", "method": "exit", "params": null }),
        ])?;
        let items = replies[1]["result"].as_array().cloned().unwrap_or_default();
        assert_eq!(items.len(), 2);
        let greet = items
            .iter()
            .find(|s| s["name"] == "greet")
            .cloned()
            .unwrap_or(Value::Null);
        let main = items
            .iter()
            .find(|s| s["name"] == "main")
            .cloned()
            .unwrap_or(Value::Null);
        assert_eq!(greet["range"]["end"]["character"], 5);
        assert_eq!(main["range"]["end"]["character"], 4);
        let hover = replies[2]["result"]["contents"]["value"]
            .as_str()
            .unwrap_or("");
        assert!(
            hover.contains("greet"),
            "ascii hover must resolve greet, got {hover:?}"
        );
        assert_eq!(replies[3]["result"]["uri"], "file:///repo/main.rs");
        assert_eq!(replies[3]["result"]["range"]["start"]["line"], 0);
        Ok(())
    }

    #[test]
    fn character_to_byte_clamps_and_keeps_unusual_separators() {
        use PositionEncoding::{Utf8, Utf16, Utf32};
        let line = "a\u{1F600}b\u{2028}c";
        for (encoding, b, c) in [(Utf8, 5, 9), (Utf16, 3, 5), (Utf32, 2, 4)] {
            assert_eq!(&line[character_to_byte(line, b, encoding)..], "b\u{2028}c");
            assert_eq!(&line[character_to_byte(line, c, encoding)..], "c");
            assert_eq!(character_to_byte(line, 99, encoding), line.len());
        }
        // An offset inside a multi-unit character moves to the character start.
        assert_eq!(character_to_byte(line, 3, Utf8), 1);
        assert_eq!(character_to_byte(line, 2, Utf16), 1);
        assert_eq!(character_to_byte("", 4, Utf16), 0);
    }

    #[test]
    fn diagnostics_after_line_separator_keep_the_full_column()
    -> Result<(), Box<dyn std::error::Error>> {
        let replies = run_session(&[
            init_request(json!(["utf-16"])),
            did_open(
                "file:///repo/evil.rs",
                "ab\u{2028}\u{202E}\u{1F600}\u{202E}\n",
            ),
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "textDocument/diagnostic",
                "params": { "textDocument": { "uri": "file:///repo/evil.rs" } }
            }),
            json!({ "jsonrpc": "2.0", "method": "exit", "params": null }),
        ])?;
        let items = &replies[1]["result"]["items"];
        assert_eq!(items[0]["range"]["start"]["character"], 3);
        assert_eq!(items[0]["range"]["end"]["character"], 4);
        assert_eq!(items[1]["range"]["start"]["character"], 6);
        Ok(())
    }

    #[test]
    fn serve_stdio_with_observer_emits_bidi_and_close_events()
    -> Result<(), Box<dyn std::error::Error>> {
        let msgs = [
            init_request(json!(["utf-16"])),
            did_open("file:///repo/obs.rs", "let x = 1; // \u{202E}bidi\n"),
            json!({
                "jsonrpc": "2.0",
                "method": "textDocument/didClose",
                "params": { "textDocument": { "uri": "file:///repo/obs.rs" } }
            }),
            json!({ "jsonrpc": "2.0", "method": "exit", "params": null }),
        ];
        let mut input = Vec::new();
        for msg in &msgs {
            input.extend_from_slice(&encode_lsp_frame(msg)?);
        }
        let mut output = Vec::new();
        let mut events = Vec::new();
        let mut server = SharbhLspServer::new();
        server.serve_stdio_with_observer(&mut input.as_slice(), &mut output, |ev| {
            events.push(ev);
        })?;
        assert_eq!(events.len(), 2);
        match &events[0] {
            LspSurfaceEvent::DiagnosticsUpdated { uri, diags } => {
                assert_eq!(uri, "file:///repo/obs.rs");
                assert_eq!(diags.len(), 1);
                assert_eq!(diags[0].code.as_deref(), Some("BIDI"));
                assert_eq!(diags[0].severity, 1);
            }
            other => return Err(format!("expected DiagnosticsUpdated, got {other:?}").into()),
        }
        assert_eq!(
            events[1],
            LspSurfaceEvent::DocumentClosed {
                uri: "file:///repo/obs.rs".to_owned(),
            }
        );
        Ok(())
    }

    #[test]
    fn workspace_symbol_and_references_cross_file_utf16_and_boundaries()
    -> Result<(), Box<dyn std::error::Error>> {
        let replies = run_session(&[
            init_request(json!(["utf-16"])),
            did_open(
                "file:///a.rs",
                "pub fn compute_hash() {}\npub fn compute_hash_v2() {}\n",
            ),
            did_open(
                "file:///b.rs",
                "fn run() { let _ = \"😀\"; compute_hash(); // compute_hash_v2 }\n",
            ),
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "workspace/symbol",
                "params": { "query": "compute\u{202e}_hash" }
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "textDocument/references",
                "params": {
                    "textDocument": { "uri": "file:///b.rs" },
                    "position": { "line": 0, "character": 26 },
                    "context": { "includeDeclaration": true }
                }
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "textDocument/references",
                "params": {
                    "textDocument": { "uri": "file:///b.rs" },
                    "position": { "line": 0, "character": 26 },
                    "context": { "includeDeclaration": false }
                }
            }),
            json!({ "jsonrpc": "2.0", "method": "exit", "params": null }),
        ])?;
        assert_eq!(
            replies[0]["result"]["capabilities"]["workspaceSymbolProvider"],
            true
        );
        assert_eq!(
            replies[0]["result"]["capabilities"]["referencesProvider"],
            true
        );

        let ws_syms = replies[1]["result"]
            .as_array()
            .ok_or("workspace/symbol result not array")?;
        assert_eq!(ws_syms.len(), 2);
        assert_eq!(ws_syms[0]["name"], "compute_hash");
        assert_eq!(ws_syms[0]["location"]["uri"], "file:///a.rs");
        assert_eq!(ws_syms[1]["name"], "compute_hash_v2");

        let refs_all = replies[2]["result"]
            .as_array()
            .ok_or("references result not array")?;
        assert_eq!(refs_all.len(), 2);
        assert_eq!(refs_all[0]["uri"], "file:///a.rs");
        assert_eq!(refs_all[0]["range"]["start"]["line"], 0);
        assert_eq!(refs_all[1]["uri"], "file:///b.rs");
        // UTF-16 length of `fn run() { let _ = "😀"; ` is 25 code units.
        assert_eq!(refs_all[1]["range"]["start"]["character"], 25);
        assert_eq!(refs_all[1]["range"]["end"]["character"], 37);

        let refs_no_decl = replies[3]["result"]
            .as_array()
            .ok_or("references(no decl) result not array")?;
        assert_eq!(refs_no_decl.len(), 1);
        assert_eq!(refs_no_decl[0]["uri"], "file:///b.rs");
        assert_eq!(refs_no_decl[0]["range"]["start"]["character"], 25);
        Ok(())
    }

    #[test]
    fn references_unicode_boundaries_same_line_recur_and_bounded_query()
    -> Result<(), Box<dyn std::error::Error>> {
        let long_query = format!("{}Z", "a".repeat(MAX_WORKSPACE_SYMBOL_QUERY_BYTES));
        let replies = run_session(&[
            init_request(json!(["utf-16"])),
            did_open(
                "file:///u.rs",
                "fn caf() {}\nlet _ = café;\nlet _ = αcaf;\n",
            ),
            did_open("file:///r.rs", "pub fn recur() { recur(); }\n"),
            did_open("file:///q.rs", &format!("fn {}() {{}}\n", "a".repeat(260))),
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "textDocument/references",
                "params": {
                    "textDocument": { "uri": "file:///u.rs" },
                    "position": { "line": 0, "character": 3 },
                    "context": { "includeDeclaration": true }
                }
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "textDocument/references",
                "params": {
                    "textDocument": { "uri": "file:///r.rs" },
                    "position": { "line": 0, "character": 8 },
                    "context": { "includeDeclaration": false }
                }
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 4,
                "method": "workspace/symbol",
                "params": { "query": long_query }
            }),
            json!({ "jsonrpc": "2.0", "method": "exit", "params": null }),
        ])?;

        // "caf" must NOT match "café" or "αcaf".
        let caf_refs = replies[1]["result"]
            .as_array()
            .ok_or("caf references not array")?;
        assert_eq!(caf_refs.len(), 1);
        assert_eq!(caf_refs[0]["range"]["start"]["line"], 0);

        // includeDeclaration=false must exclude the decl at col 7 but keep the call at col 17.
        let recur_refs = replies[2]["result"]
            .as_array()
            .ok_or("recur references not array")?;
        assert_eq!(recur_refs.len(), 1);
        assert_eq!(recur_refs[0]["range"]["start"]["character"], 17);

        // Overlong query is truncated at MAX_WORKSPACE_SYMBOL_QUERY_BYTES so trailing 'Z' is dropped.
        let q_syms = replies[3]["result"]
            .as_array()
            .ok_or("workspace/symbol result not array")?;
        assert_eq!(q_syms.len(), 1);
        assert_eq!(q_syms[0]["location"]["uri"], "file:///q.rs");
        // Direct extract_ident_at on Unicode identifier must preserve full word.
        assert_eq!(
            extract_ident_at("let _ = café;", 9).as_deref(),
            Some("café")
        );
        Ok(())
    }

    #[test]
    fn code_action_strips_trojan_source_bidi_with_utf16_offsets_and_ignores_clean_lines()
    -> Result<(), Box<dyn std::error::Error>> {
        let uri = "file:///bidi.rs";
        let replies = run_session(&[
            init_request(json!(["utf-16"])),
            did_open(uri, "fn clean() {}\nlet s = \"\u{1F600}\u{202E}ok\";\n"),
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "textDocument/codeAction",
                "params": {
                    "textDocument": { "uri": uri },
                    "range": {
                        "start": { "line": 1, "character": 0 },
                        "end": { "line": 1, "character": 15 }
                    },
                    "context": { "diagnostics": [] }
                }
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "textDocument/codeAction",
                "params": {
                    "textDocument": { "uri": uri },
                    "range": {
                        "start": { "line": 0, "character": 0 },
                        "end": { "line": 0, "character": 12 }
                    },
                    "context": { "diagnostics": [] }
                }
            }),
            json!({ "jsonrpc": "2.0", "method": "exit", "params": null }),
        ])?;
        assert_eq!(
            replies[0]["result"]["capabilities"]["codeActionProvider"]["codeActionKinds"],
            json!(["quickfix"])
        );
        assert_eq!(
            replies[0]["result"]["capabilities"]["completionProvider"]["resolveProvider"],
            false
        );
        let actions = replies[1]["result"]
            .as_array()
            .ok_or("codeAction result not array")?;
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0]["kind"], "quickfix");
        assert_eq!(actions[0]["isPreferred"], true);
        let edits = actions[0]["edit"]["changes"][uri]
            .as_array()
            .ok_or("missing quickfix edits")?;
        assert_eq!(edits.len(), 1);
        // `let s = "` (9) + `😀` (2 UTF-16 units) = 11.
        assert_eq!(edits[0]["range"]["start"]["line"], 1);
        assert_eq!(edits[0]["range"]["start"]["character"], 11);
        assert_eq!(edits[0]["range"]["end"]["character"], 12);
        assert_eq!(edits[0]["newText"], "");

        let clean_actions = replies[2]["result"]
            .as_array()
            .ok_or("clean codeAction result not array")?;
        assert!(clean_actions.is_empty());
        Ok(())
    }

    #[test]
    fn completion_filters_workspace_symbols_by_prefix_and_deduplicates()
    -> Result<(), Box<dyn std::error::Error>> {
        let replies = run_session(&[
            init_request(json!(["utf-16"])),
            did_open(
                "file:///a.rs",
                "pub fn alpha_one() {}\npub struct Beta {}\n",
            ),
            did_open(
                "file:///b.rs",
                "pub fn alpha_one() {}\npub fn alpha_two() {}\nlet _ = alp\nlet _ = zzz\n",
            ),
            json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "textDocument/completion",
                "params": {
                    "textDocument": { "uri": "file:///b.rs" },
                    "position": { "line": 2, "character": 11 }
                }
            }),
            json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "textDocument/completion",
                "params": {
                    "textDocument": { "uri": "file:///b.rs" },
                    "position": { "line": 3, "character": 11 }
                }
            }),
            json!({ "jsonrpc": "2.0", "method": "exit", "params": null }),
        ])?;
        let items = replies[1]["result"]["items"]
            .as_array()
            .ok_or("completion items not array")?;
        let labels: Vec<&str> = items.iter().filter_map(|i| i["label"].as_str()).collect();
        assert_eq!(labels, vec!["alpha_one", "alpha_two"]);
        assert_eq!(replies[1]["result"]["isIncomplete"], false);

        let none = replies[2]["result"]["items"]
            .as_array()
            .ok_or("empty completion items not array")?;
        assert!(none.is_empty());
        Ok(())
    }
}
