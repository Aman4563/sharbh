//! Pure-Rust bounded `SCIP` semantic symbol and cross-file call-graph extractor (`FF-017`).

use crate::overlay::{GitignoreMatcher, is_excluded_index_path};
use crate::store::is_bidi_override;
#[cfg(unix)]
use crate::store::{UNIX_O_NOFOLLOW, UNIX_O_NONBLOCK};
use crate::types::{GraphCompleteness, IndexError, MAX_GRAPH_TRAVERSAL_NODES};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Read;
use std::path::Path;

/// Maximum source files scanned by [`scan_workspace_scip_documents`].
pub const MAX_SCIP_FILES_PER_WORKSPACE: usize = 4_096;
/// Maximum byte size accepted per source file (`512 KiB`).
pub const MAX_SCIP_FILE_BYTES: u64 = 512 * 1024;
/// Maximum symbols emitted per source file.
pub const MAX_SCIP_SYMBOLS_PER_FILE: usize = 512;
/// Maximum call/reference edges emitted per source file.
pub const MAX_SCIP_EDGES_PER_FILE: usize = 2_048;

const MAX_SCIP_SIGNATURE_BYTES: usize = 160;
const MAX_SCIP_WALK_DEPTH: usize = 24;
const MAX_SCIP_WALK_DIRS: usize = 32_768;
const MAX_SCIP_WALK_ENTRIES: usize = 131_072;

/// Canonical symbol category recorded inside `scip_symbols`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ScipSymbolKind {
    Function,
    Method,
    Struct,
    Trait,
    Module,
    Type,
    Constant,
}

impl ScipSymbolKind {
    /// Returns the canonical lowercase string label.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Function => "function",
            Self::Method => "method",
            Self::Struct => "struct",
            Self::Trait => "trait",
            Self::Module => "module",
            Self::Type => "type",
            Self::Constant => "constant",
        }
    }

    /// Parses a stored label, defaulting unrecognized values to [`Self::Function`].
    pub fn from_str_lossy(raw: &str) -> Self {
        match raw.to_ascii_lowercase().as_str() {
            "method" => Self::Method,
            "struct" => Self::Struct,
            "trait" => Self::Trait,
            "module" => Self::Module,
            "type" => Self::Type,
            "constant" => Self::Constant,
            _ => Self::Function,
        }
    }
}

/// Extracted `SCIP` symbol definition with 1-based line number.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScipSymbolDef {
    pub symbol_id: String,
    pub kind: ScipSymbolKind,
    pub file_id: String,
    pub line: u32,
    pub signature: String,
}

/// Directed `SCIP` call or implementation edge.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScipCallEdge {
    pub from_symbol: String,
    pub to_symbol: String,
    pub edge_kind: String,
    pub weight: f32,
}

/// Extracted `SCIP` symbols and edges for one source file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScipDocument {
    pub file_id: String,
    pub language: String,
    pub symbols: Vec<ScipSymbolDef>,
    pub edges: Vec<ScipCallEdge>,
}

/// Summary returned after ingesting `SCIP` documents into `srx-index.db`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScipGraphSummary {
    pub files_indexed: usize,
    pub symbols_indexed: usize,
    pub edges_indexed: usize,
    pub completeness: GraphCompleteness,
}

fn detect_language(file_id: &str) -> Option<&'static str> {
    let lower = file_id.to_ascii_lowercase();
    if lower.ends_with(".rs") {
        Some("rust")
    } else if lower.ends_with(".ts") || lower.ends_with(".tsx") {
        Some("typescript")
    } else if lower.ends_with(".js") || lower.ends_with(".jsx") {
        Some("javascript")
    } else if lower.ends_with(".py") {
        Some("python")
    } else if lower.ends_with(".go") {
        Some("go")
    } else {
        None
    }
}

fn canonical_symbol_id(file_id: &str, name: &str) -> String {
    format!("scip:{file_id}#{name}")
}

fn short_name_of(symbol_id: &str) -> &str {
    symbol_id
        .rsplit_once('#')
        .map(|(_, name)| name)
        .unwrap_or(symbol_id)
}

fn trim_signature(line: &str) -> String {
    let trimmed = line.trim();
    if trimmed.len() <= MAX_SCIP_SIGNATURE_BYTES {
        return trimmed.to_owned();
    }
    let mut end = MAX_SCIP_SIGNATURE_BYTES;
    while end > 0 && !trimmed.is_char_boundary(end) {
        end -= 1;
    }
    trimmed[..end].to_owned()
}

fn take_ident(s: &str) -> Option<&str> {
    let trimmed = s.trim_start();
    let end = trimmed
        .char_indices()
        .take_while(|(idx, ch)| {
            if *idx == 0 {
                ch.is_ascii_alphabetic() || *ch == '_'
            } else {
                ch.is_ascii_alphanumeric() || *ch == '_'
            }
        })
        .map(|(idx, ch)| idx + ch.len_utf8())
        .last()?;
    (end > 0).then_some(&trimmed[..end])
}

fn is_keyword(ident: &str) -> bool {
    matches!(
        ident,
        "if" | "else"
            | "for"
            | "while"
            | "loop"
            | "match"
            | "switch"
            | "case"
            | "return"
            | "fn"
            | "func"
            | "function"
            | "def"
            | "class"
            | "struct"
            | "enum"
            | "trait"
            | "impl"
            | "mod"
            | "let"
            | "const"
            | "var"
            | "new"
            | "typeof"
            | "sizeof"
            | "await"
            | "async"
            | "catch"
            | "with"
            | "yield"
            | "import"
            | "from"
            | "export"
            | "pub"
            | "Some"
            | "None"
            | "Ok"
            | "Err"
            | "Vec"
            | "String"
            | "println"
            | "eprintln"
            | "format"
            | "assert"
            | "assert_eq"
            | "panic"
            | "print"
            | "len"
            | "range"
            | "super"
            | "self"
            | "Self"
            | "this"
            | "true"
            | "false"
            | "null"
            | "nil"
    )
}

fn extract_calls_from_line(cleaned: &str) -> Vec<String> {
    let bytes = cleaned.as_bytes();
    let mut callees = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let ident = &cleaned[start..i];
            let mut j = i;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'(' && !is_keyword(ident) && ident.len() >= 2 {
                // Skip Rust macro bangs already absent because bytes[j] == b'('.
                callees.push(ident.to_owned());
            }
        } else {
            i += 1;
        }
    }
    callees
}

fn parse_decl(trimmed: &str, language: &str) -> Option<(ScipSymbolKind, String, Option<String>)> {
    match language {
        "rust" => {
            let stripped = trimmed
                .strip_prefix("pub(crate) ")
                .or_else(|| trimmed.strip_prefix("pub(super) "))
                .or_else(|| trimmed.strip_prefix("pub "))
                .unwrap_or(trimmed);
            let stripped = stripped
                .strip_prefix("async ")
                .or_else(|| stripped.strip_prefix("unsafe "))
                .or_else(|| stripped.strip_prefix("const "))
                .unwrap_or(stripped);
            if let Some(rest) = stripped.strip_prefix("fn ") {
                let name = take_ident(rest)?;
                return Some((ScipSymbolKind::Function, name.to_owned(), None));
            }
            if let Some(rest) = stripped.strip_prefix("struct ") {
                let name = take_ident(rest)?;
                return Some((ScipSymbolKind::Struct, name.to_owned(), None));
            }
            if let Some(rest) = stripped.strip_prefix("enum ") {
                let name = take_ident(rest)?;
                return Some((ScipSymbolKind::Type, name.to_owned(), None));
            }
            if let Some(rest) = stripped.strip_prefix("trait ") {
                let name = take_ident(rest)?;
                return Some((ScipSymbolKind::Trait, name.to_owned(), None));
            }
            if let Some(rest) = stripped.strip_prefix("mod ") {
                let name = take_ident(rest)?;
                return Some((ScipSymbolKind::Module, name.to_owned(), None));
            }
            if let Some(rest) = stripped.strip_prefix("type ") {
                let name = take_ident(rest)?;
                return Some((ScipSymbolKind::Type, name.to_owned(), None));
            }
            if let Some(rest) = stripped.strip_prefix("impl ") {
                let rest = rest.trim_start();
                if let Some((trait_part, for_part)) = rest.split_once(" for ") {
                    let trait_name = take_ident(trait_part.trim_start_matches('<'))?;
                    let target_name = take_ident(for_part)?;
                    return Some((
                        ScipSymbolKind::Type,
                        target_name.to_owned(),
                        Some(trait_name.to_owned()),
                    ));
                }
            }
            None
        }
        "typescript" | "javascript" => {
            let stripped = trimmed
                .strip_prefix("export default ")
                .or_else(|| trimmed.strip_prefix("export "))
                .unwrap_or(trimmed);
            let stripped = stripped.strip_prefix("async ").unwrap_or(stripped);
            if let Some(rest) = stripped.strip_prefix("function ") {
                let name = take_ident(rest)?;
                return Some((ScipSymbolKind::Function, name.to_owned(), None));
            }
            if let Some(rest) = stripped.strip_prefix("class ") {
                let name = take_ident(rest)?;
                let iface = rest
                    .split_once("implements ")
                    .and_then(|(_, r)| take_ident(r))
                    .map(str::to_owned);
                return Some((ScipSymbolKind::Struct, name.to_owned(), iface));
            }
            if let Some(rest) = stripped.strip_prefix("interface ") {
                let name = take_ident(rest)?;
                return Some((ScipSymbolKind::Trait, name.to_owned(), None));
            }
            if let Some(rest) = stripped.strip_prefix("type ") {
                let name = take_ident(rest)?;
                return Some((ScipSymbolKind::Type, name.to_owned(), None));
            }
            if let Some(rest) = stripped.strip_prefix("const ") {
                let name = take_ident(rest)?;
                if rest.contains("=>") {
                    return Some((ScipSymbolKind::Function, name.to_owned(), None));
                }
            }
            None
        }
        "python" => {
            let stripped = trimmed.strip_prefix("async ").unwrap_or(trimmed);
            if let Some(rest) = stripped.strip_prefix("def ") {
                let name = take_ident(rest)?;
                return Some((ScipSymbolKind::Function, name.to_owned(), None));
            }
            if let Some(rest) = stripped.strip_prefix("class ") {
                let name = take_ident(rest)?;
                let base = rest
                    .split_once('(')
                    .and_then(|(_, r)| take_ident(r))
                    .map(str::to_owned);
                return Some((ScipSymbolKind::Struct, name.to_owned(), base));
            }
            None
        }
        "go" => {
            if let Some(rest) = trimmed.strip_prefix("func ") {
                let rest = rest.trim_start();
                if let Some(after_recv) = rest.strip_prefix('(') {
                    let (_, after_paren) = after_recv.split_once(')')?;
                    let name = take_ident(after_paren)?;
                    return Some((ScipSymbolKind::Method, name.to_owned(), None));
                }
                let name = take_ident(rest)?;
                return Some((ScipSymbolKind::Function, name.to_owned(), None));
            }
            if let Some(rest) = trimmed.strip_prefix("type ") {
                let name = take_ident(rest)?;
                let kind = if rest.contains(" interface") {
                    ScipSymbolKind::Trait
                } else if rest.contains(" struct") {
                    ScipSymbolKind::Struct
                } else {
                    ScipSymbolKind::Type
                };
                return Some((kind, name.to_owned(), None));
            }
            None
        }
        _ => None,
    }
}

/// Strips strings, line comments, and cross-line block comments/multi-line literals.
fn strip_code_line(
    line: &str,
    language: &str,
    block_comment_depth: &mut usize,
    in_multiline_quote: &mut Option<&'static str>,
) -> String {
    let mut out = String::with_capacity(line.len());
    let bytes = line.as_bytes();
    let mut i = 0usize;
    let mut in_quote: Option<u8> = None;

    while i < bytes.len() {
        if let Some(delim) = *in_multiline_quote {
            if line[i..].starts_with(delim) {
                i += delim.len();
                *in_multiline_quote = None;
                out.push(' ');
                continue;
            }
            out.push(' ');
            i += line[i..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        if *block_comment_depth > 0 {
            if language == "rust" && i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*'
            {
                *block_comment_depth += 1;
                i += 2;
                continue;
            }
            if i + 1 < bytes.len() && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                *block_comment_depth -= 1;
                i += 2;
                out.push(' ');
                continue;
            }
            i += 1;
            continue;
        }
        let b = bytes[i];
        if let Some(q) = in_quote {
            if b == b'\\' && i + 1 < bytes.len() {
                i += 2;
                continue;
            }
            if b == q {
                in_quote = None;
            }
            out.push(' ');
            i += 1;
            continue;
        }
        if language == "python" {
            if b == b'#' {
                break;
            }
            if line[i..].starts_with("\"\"\"") {
                *in_multiline_quote = Some("\"\"\"");
                i += 3;
                out.push(' ');
                continue;
            }
            if line[i..].starts_with("'''") {
                *in_multiline_quote = Some("'''");
                i += 3;
                out.push(' ');
                continue;
            }
        } else {
            if i + 1 < bytes.len() && b == b'/' && bytes[i + 1] == b'/' {
                break;
            }
            if i + 1 < bytes.len() && b == b'/' && bytes[i + 1] == b'*' {
                *block_comment_depth = 1;
                i += 2;
                continue;
            }
        }
        if b == b'"' || b == b'\'' || b == b'`' {
            in_quote = Some(b);
            out.push(' ');
            i += 1;
            continue;
        }
        let ch_len = line[i..].chars().next().map_or(1, char::len_utf8);
        out.push_str(&line[i..i + ch_len]);
        i += ch_len;
    }
    out
}

fn line_indent(raw: &str) -> usize {
    raw.bytes()
        .take_while(|b| *b == b' ' || *b == b'\t')
        .map(|b| if b == b'\t' { 4 } else { 1 })
        .sum()
}

fn is_rust_impl_header(trimmed: &str) -> bool {
    let rest = trimmed.strip_prefix("unsafe ").unwrap_or(trimmed);
    rest.starts_with("impl ") || rest.starts_with("impl<")
}

/// Extracts bounded `SCIP` symbol definitions and call edges from one source file.
pub fn extract_scip_document(file_id: &str, source: &str) -> ScipDocument {
    let language = detect_language(file_id).unwrap_or("text");
    let mut symbols = Vec::new();
    let mut edges = Vec::new();
    let mut seen_symbols = BTreeSet::new();
    let mut seen_edges = BTreeSet::new();
    let mut current_fn: Option<String> = None;
    let mut block_comment_depth = 0usize;
    let mut in_multiline_quote: Option<&'static str> = None;
    let mut brace_depth = 0usize;
    let mut impl_scope_depth: Option<usize> = None;
    let mut fn_scope_depth: Option<usize> = None;
    let mut py_class_indent: Option<usize> = None;
    let mut py_fn_indent: Option<usize> = None;

    for (idx, raw_line) in source.lines().enumerate() {
        let line_no = u32::try_from(idx.saturating_add(1)).unwrap_or(u32::MAX);
        let cleaned = strip_code_line(
            raw_line,
            language,
            &mut block_comment_depth,
            &mut in_multiline_quote,
        );
        let trimmed = cleaned.trim();
        let opens = cleaned.bytes().filter(|&b| b == b'{').count();
        let closes = cleaned.bytes().filter(|&b| b == b'}').count();
        let depth_before = brace_depth;
        let depth_after = brace_depth.saturating_add(opens).saturating_sub(closes);

        if trimmed.is_empty() {
            brace_depth = depth_after;
            if let Some(d) = fn_scope_depth
                && brace_depth <= d
            {
                current_fn = None;
                fn_scope_depth = None;
            }
            if let Some(d) = impl_scope_depth
                && brace_depth <= d
            {
                impl_scope_depth = None;
            }
            continue;
        }

        let indent = line_indent(raw_line);
        if language == "python" {
            if let Some(fi) = py_fn_indent
                && indent <= fi
            {
                current_fn = None;
                py_fn_indent = None;
            }
            if let Some(ci) = py_class_indent
                && indent <= ci
            {
                py_class_indent = None;
            }
        }

        let rust_impl_header = language == "rust" && is_rust_impl_header(trimmed);
        if let Some((kind, name, impl_target)) = parse_decl(trimmed, language) {
            let sym_id = canonical_symbol_id(file_id, &name);
            if let Some(target) = impl_target {
                if edges.len() < MAX_SCIP_EDGES_PER_FILE
                    && seen_edges.insert((sym_id.clone(), target.clone(), "implements".to_owned()))
                {
                    edges.push(ScipCallEdge {
                        from_symbol: sym_id.clone(),
                        to_symbol: target,
                        edge_kind: "implements".to_owned(),
                        weight: 1.0,
                    });
                }
                if rust_impl_header && opens > closes {
                    impl_scope_depth = Some(depth_before);
                }
            } else if symbols.len() < MAX_SCIP_SYMBOLS_PER_FILE
                && seen_symbols.insert(sym_id.clone())
            {
                let effective_kind = if (language == "rust"
                    && matches!(kind, ScipSymbolKind::Function)
                    && impl_scope_depth.is_some())
                    || (language == "python"
                        && matches!(kind, ScipSymbolKind::Function)
                        && py_class_indent.is_some_and(|ci| indent > ci))
                {
                    ScipSymbolKind::Method
                } else {
                    kind
                };
                symbols.push(ScipSymbolDef {
                    symbol_id: sym_id.clone(),
                    kind: effective_kind,
                    file_id: file_id.to_owned(),
                    line: line_no,
                    signature: trim_signature(raw_line),
                });
                if language == "python" && matches!(effective_kind, ScipSymbolKind::Struct) {
                    py_class_indent = Some(indent);
                }
                if matches!(
                    effective_kind,
                    ScipSymbolKind::Function | ScipSymbolKind::Method
                ) {
                    current_fn = Some(sym_id);
                    if language == "python" {
                        py_fn_indent = Some(indent);
                    } else {
                        fn_scope_depth = Some(depth_before);
                    }
                }
            }
            if let Some((_, body_after_brace)) = trimmed.split_once('{')
                && let Some(enclosing) = current_fn.as_deref()
            {
                let enclosing_short = short_name_of(enclosing);
                for callee in extract_calls_from_line(body_after_brace) {
                    if callee == enclosing_short || edges.len() >= MAX_SCIP_EDGES_PER_FILE {
                        continue;
                    }
                    if seen_edges.insert((enclosing.to_owned(), callee.clone(), "calls".to_owned()))
                    {
                        edges.push(ScipCallEdge {
                            from_symbol: enclosing.to_owned(),
                            to_symbol: callee,
                            edge_kind: "calls".to_owned(),
                            weight: 1.0,
                        });
                    }
                }
            }
            brace_depth = depth_after;
            if let Some(d) = fn_scope_depth
                && closes > 0
                && brace_depth <= d
            {
                current_fn = None;
                fn_scope_depth = None;
            }
            if let Some(d) = impl_scope_depth
                && closes > 0
                && brace_depth <= d
            {
                impl_scope_depth = None;
            }
            continue;
        }

        if rust_impl_header && opens > closes {
            impl_scope_depth = Some(depth_before);
        }

        if let Some(enclosing) = current_fn.as_deref() {
            let enclosing_short = short_name_of(enclosing);
            for callee in extract_calls_from_line(trimmed) {
                if callee == enclosing_short || edges.len() >= MAX_SCIP_EDGES_PER_FILE {
                    continue;
                }
                if seen_edges.insert((enclosing.to_owned(), callee.clone(), "calls".to_owned())) {
                    edges.push(ScipCallEdge {
                        from_symbol: enclosing.to_owned(),
                        to_symbol: callee,
                        edge_kind: "calls".to_owned(),
                        weight: 1.0,
                    });
                }
            }
        }
        brace_depth = depth_after;
        if let Some(d) = fn_scope_depth
            && closes > 0
            && brace_depth <= d
        {
            current_fn = None;
            fn_scope_depth = None;
        }
        if let Some(d) = impl_scope_depth
            && closes > 0
            && brace_depth <= d
        {
            impl_scope_depth = None;
        }
    }

    ScipDocument {
        file_id: file_id.to_owned(),
        language: language.to_owned(),
        symbols,
        edges,
    }
}

/// Resolves bare callee and trait names into canonical `scip:<file>#<symbol>` IDs across files.
pub fn resolve_cross_file_edges(docs: &[ScipDocument]) -> (Vec<ScipSymbolDef>, Vec<ScipCallEdge>) {
    let mut all_symbols: Vec<ScipSymbolDef> = Vec::new();
    let mut by_file_and_name: BTreeMap<(&str, &str), &str> = BTreeMap::new();
    let mut global_by_name: BTreeMap<&str, &str> = BTreeMap::new();

    for doc in docs {
        for sym in &doc.symbols {
            if all_symbols.len() >= MAX_GRAPH_TRAVERSAL_NODES {
                break;
            }
            all_symbols.push(sym.clone());
        }
    }
    for sym in &all_symbols {
        let short = short_name_of(&sym.symbol_id);
        by_file_and_name
            .entry((sym.file_id.as_str(), short))
            .or_insert(sym.symbol_id.as_str());
        global_by_name
            .entry(short)
            .or_insert(sym.symbol_id.as_str());
    }

    let mut resolved_edges = Vec::new();
    let mut seen = BTreeSet::new();
    for doc in docs {
        for edge in &doc.edges {
            if resolved_edges.len() >= MAX_GRAPH_TRAVERSAL_NODES {
                break;
            }
            let target = if edge.to_symbol.starts_with("scip:") {
                edge.to_symbol.clone()
            } else if let Some(local) =
                by_file_and_name.get(&(doc.file_id.as_str(), edge.to_symbol.as_str()))
            {
                (*local).to_owned()
            } else if let Some(global) = global_by_name.get(edge.to_symbol.as_str()) {
                (*global).to_owned()
            } else {
                continue;
            };
            if target == edge.from_symbol {
                continue;
            }
            if seen.insert((
                edge.from_symbol.clone(),
                target.clone(),
                edge.edge_kind.clone(),
            )) {
                resolved_edges.push(ScipCallEdge {
                    from_symbol: edge.from_symbol.clone(),
                    to_symbol: target,
                    edge_kind: edge.edge_kind.clone(),
                    weight: edge.weight,
                });
            }
        }
    }

    (all_symbols, resolved_edges)
}

fn read_capped_source_file(path: &Path) -> Option<String> {
    let meta = fs::symlink_metadata(path).ok()?;
    if meta.file_type().is_symlink()
        || !meta.file_type().is_file()
        || meta.len() > MAX_SCIP_FILE_BYTES
    {
        return None;
    }
    let file = {
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            fs::OpenOptions::new()
                .read(true)
                .custom_flags(UNIX_O_NOFOLLOW | UNIX_O_NONBLOCK)
                .open(path)
                .ok()?
        }
        #[cfg(not(unix))]
        {
            fs::File::open(path).ok()?
        }
    };
    let open_meta = file.metadata().ok()?;
    if !open_meta.file_type().is_file() || open_meta.len() > MAX_SCIP_FILE_BYTES {
        return None;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if open_meta.dev() != meta.dev() || open_meta.ino() != meta.ino() {
            return None;
        }
    }
    let mut bytes = Vec::new();
    file.take(MAX_SCIP_FILE_BYTES.saturating_add(1))
        .read_to_end(&mut bytes)
        .ok()?;
    if (bytes.len() as u64) > MAX_SCIP_FILE_BYTES || bytes.contains(&0) {
        return None;
    }
    String::from_utf8(bytes).ok()
}

/// Walks a workspace root without following symlinks and extracts bounded `SCIP` documents.
///
/// Returns `(docs, truncated)`.
pub fn scan_workspace_scip_documents(root: &Path) -> Result<(Vec<ScipDocument>, bool), IndexError> {
    if root.as_os_str().is_empty()
        || root
            .to_string_lossy()
            .chars()
            .any(|c| c == '\0' || char::is_control(c) || is_bidi_override(c))
    {
        return Err(IndexError::InvalidInput(
            "workspace root must be non-empty and free of control or BiDi characters".to_owned(),
        ));
    }
    let root_meta = fs::symlink_metadata(root)
        .map_err(|e| IndexError::InvalidInput(format!("cannot stat workspace root: {e}")))?;
    if root_meta.file_type().is_symlink() || !root_meta.file_type().is_dir() {
        return Err(IndexError::InvalidInput(
            "workspace root must be a regular non-symlink directory".to_owned(),
        ));
    }
    let canon_root = fs::canonicalize(root)
        .map_err(|e| IndexError::InvalidInput(format!("cannot canonicalize root: {e}")))?;
    let gitignore = GitignoreMatcher::load_root_gitignore(&canon_root);

    let mut stack: Vec<(std::path::PathBuf, usize)> = vec![(canon_root.clone(), 0)];
    let mut files: Vec<(String, std::path::PathBuf)> = Vec::new();
    let mut dirs_visited = 0usize;
    let mut entries_visited = 0usize;
    let mut truncated = false;

    while let Some((dir, depth)) = stack.pop() {
        if depth > MAX_SCIP_WALK_DEPTH {
            continue;
        }
        dirs_visited = dirs_visited.saturating_add(1);
        if dirs_visited > MAX_SCIP_WALK_DIRS {
            truncated = true;
            break;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut children: Vec<std::path::PathBuf> = Vec::new();
        for entry_res in entries {
            entries_visited = entries_visited.saturating_add(1);
            if entries_visited > MAX_SCIP_WALK_ENTRIES {
                truncated = true;
                break;
            }
            if let Ok(entry) = entry_res {
                children.push(entry.path());
            }
        }
        if truncated {
            break;
        }
        children.sort();
        for child in children {
            let Ok(meta) = fs::symlink_metadata(&child) else {
                continue;
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            let Ok(rel) = child.strip_prefix(&canon_root) else {
                continue;
            };
            let rel_str = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            if rel_str.is_empty()
                || is_excluded_index_path(&rel_str)
                || rel_str.split('/').any(|s| s.eq_ignore_ascii_case(".srx"))
            {
                continue;
            }
            let is_dir = meta.file_type().is_dir();
            if gitignore.is_ignored(&rel_str, is_dir) {
                continue;
            }
            if is_dir {
                stack.push((child, depth + 1));
            } else if meta.file_type().is_file() && detect_language(&rel_str).is_some() {
                if files.len() >= MAX_SCIP_FILES_PER_WORKSPACE {
                    truncated = true;
                    break;
                }
                files.push((rel_str, child));
            }
        }
        if truncated {
            break;
        }
    }

    files.sort_by(|a, b| a.0.cmp(&b.0));
    let mut docs = Vec::with_capacity(files.len());
    for (rel_path, abs_path) in files {
        if let Some(source) = read_capped_source_file(&abs_path) {
            docs.push(extract_scip_document(&rel_path, &source));
        }
    }
    Ok((docs, truncated))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_workspace_scip_documents_extracts_regular_files() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!(
            "srx-index-scip-scan-{}-{stamp}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        if let Err(e) = fs::create_dir_all(dir.join("src")) {
            panic!("mkdir failed: {e}");
        }
        if let Err(e) = fs::write(dir.join("src/lib.rs"), b"pub fn hello() {}\n") {
            panic!("write failed: {e}");
        }
        let (docs, truncated) = match scan_workspace_scip_documents(&dir) {
            Ok(res) => res,
            Err(e) => panic!("scan failed: {e}"),
        };
        assert!(!truncated);
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].file_id, "src/lib.rs");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn scip_ignores_block_comments_and_tracks_brace_and_python_scopes() {
        let rust_src = "\
/*
fn fake() {
    evil_call();
}
*/
pub fn free_fn() {
    helper();
}
top_level_noise();

impl Foo {
  fn two_space_method(&self) {
    inner_a();
  }
\tfn tab_method(&self) {
\t\tinner_b();
\t}
}
pub fn after_impl() {}
";
        let doc = extract_scip_document("src/lib.rs", rust_src);
        let names: Vec<(&str, ScipSymbolKind)> = doc
            .symbols
            .iter()
            .map(|s| (short_name_of(&s.symbol_id), s.kind))
            .collect();
        assert!(!names.iter().any(|(n, _)| *n == "fake"));
        assert!(names.contains(&("free_fn", ScipSymbolKind::Function)));
        assert!(names.contains(&("two_space_method", ScipSymbolKind::Method)));
        assert!(names.contains(&("tab_method", ScipSymbolKind::Method)));
        assert!(names.contains(&("after_impl", ScipSymbolKind::Function)));
        assert!(!doc.edges.iter().any(|e| e.to_symbol == "evil_call"));
        assert!(!doc.edges.iter().any(|e| e.to_symbol == "top_level_noise"));

        let py_src = "\
class Worker:
    def run(self):
        \"\"\"
        def fake_py():
            bad_py()
        \"\"\"
        work()

def top_fn():
    other()
";
        let py_doc = extract_scip_document("app/worker.py", py_src);
        let py_names: Vec<(&str, ScipSymbolKind)> = py_doc
            .symbols
            .iter()
            .map(|s| (short_name_of(&s.symbol_id), s.kind))
            .collect();
        assert!(py_names.contains(&("run", ScipSymbolKind::Method)));
        assert!(py_names.contains(&("top_fn", ScipSymbolKind::Function)));
        assert!(!py_names.iter().any(|(n, _)| *n == "fake_py"));
        assert!(!py_doc.edges.iter().any(|e| e.to_symbol == "bad_py"));
    }
}
