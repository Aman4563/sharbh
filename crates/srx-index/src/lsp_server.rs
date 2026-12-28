//! Minimal pure-Rust Sharbh-as-LSP-server over Content-Length JSON-RPC 2.0 (`ADR-0035`).

use crate::lsp_client::{decode_lsp_frame, encode_lsp_frame};
use crate::scip::{
    MAX_SCIP_FILE_BYTES, ScipDocument, ScipSymbolDef, ScipSymbolKind, extract_scip_document,
};
use crate::types::IndexError;
use serde_json::{Value, json};
use srx_proto::is_bidi_override;
use std::collections::BTreeMap;
use std::io::{BufRead, Write};

/// Maximum open documents retained in memory by [`SharbhLspServer`].
pub const MAX_LSP_SERVER_DOCS: usize = 256;

struct OpenLspDoc {
    text: String,
    scip: ScipDocument,
}

/// Stateful pure-Rust LSP `3.18` server exposing document symbols, hover, definition, and diagnostics.
#[derive(Default)]
pub struct SharbhLspServer {
    docs: BTreeMap<String, OpenLspDoc>,
    position_encoding: &'static str,
    shutdown_requested: bool,
}

impl SharbhLspServer {
    /// Creates a new LSP server defaulting to UTF-16 position encoding.
    #[must_use]
    pub fn new() -> Self {
        Self {
            docs: BTreeMap::new(),
            position_encoding: "utf-16",
            shutdown_requested: false,
        }
    }

    /// Serves Content-Length framed JSON-RPC 2.0 messages until `exit` or EOF.
    pub fn serve_stdio<R: BufRead, W: Write>(
        &mut self,
        reader: &mut R,
        writer: &mut W,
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
                            "positionEncoding": self.position_encoding,
                            "textDocumentSync": 1,
                            "documentSymbolProvider": true,
                            "hoverProvider": true,
                            "definitionProvider": true,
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
                    }
                }
                "textDocument/didClose" => {
                    if let Some(uri) = params
                        .get("textDocument")
                        .and_then(|d| d.get("uri"))
                        .and_then(Value::as_str)
                    {
                        self.docs.remove(uri);
                    }
                }
                "textDocument/documentSymbol" => {
                    let uri = doc_uri(params).unwrap_or("");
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
                                    json!({
                                        "name": name,
                                        "kind": lsp_symbol_kind(s.kind),
                                        "range": {
                                            "start": { "line": line0, "character": 0 },
                                            "end": { "line": line0, "character": name.len() }
                                        },
                                        "selectionRange": {
                                            "start": { "line": line0, "character": 0 },
                                            "end": { "line": line0, "character": name.len() }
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
                    let mut items = Vec::new();
                    if let Some(doc) = self.docs.get(uri) {
                        for (line_idx, line) in doc.text.lines().enumerate() {
                            for (col_idx, ch) in line.chars().enumerate() {
                                if is_bidi_override(ch) {
                                    items.push(json!({
                                        "range": {
                                            "start": { "line": line_idx, "character": col_idx },
                                            "end": { "line": line_idx, "character": col_idx + 1 }
                                        },
                                        "severity": 1,
                                        "source": "sharbh-lsp",
                                        "message": format!("Trojan-Source BiDi override U+{:04X}", ch as u32)
                                    }));
                                }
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
        let col = usize::try_from(params.get("position")?.get("character")?.as_u64()?).ok()?;
        let doc = self.docs.get(uri)?;
        let line_text = doc.text.lines().nth(line)?;
        let ident = extract_ident_at(line_text, col)?;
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
}

fn negotiate_encoding(params: &Value) -> &'static str {
    let supports_utf8 = params
        .get("capabilities")
        .and_then(|c| c.get("general"))
        .and_then(|g| g.get("positionEncodings"))
        .and_then(Value::as_array)
        .is_some_and(|arr| arr.iter().any(|v| v.as_str() == Some("utf-8")));
    if supports_utf8 { "utf-8" } else { "utf-16" }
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

fn extract_ident_at(line: &str, col_chars: usize) -> Option<String> {
    let chars: Vec<char> = line.chars().collect();
    if chars.is_empty() {
        return None;
    }
    let idx = col_chars.min(chars.len() - 1);
    let is_ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    if !is_ident(chars[idx]) {
        return None;
    }
    let mut start = idx;
    while start > 0 && is_ident(chars[start - 1]) {
        start -= 1;
    }
    let mut end = idx;
    while end + 1 < chars.len() && is_ident(chars[end + 1]) {
        end += 1;
    }
    Some(chars[start..=end].iter().collect())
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
}
