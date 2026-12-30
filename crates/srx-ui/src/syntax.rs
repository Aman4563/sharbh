//! Pure-Rust bounded line syntax tokenizer mapped onto `srx-icons` `SyntaxTokens`.
//!
//! Enforces `INV-SURF-15` (`MAX_SYNTAX_LINE_BYTES = 4_096`) and returns sorted,
//! non-overlapping UTF-8 char-boundary byte ranges with zero external dependencies.

use srx_icons::theme::{Rgba8, SyntaxTokens};
use std::ops::Range;

/// Maximum line length in bytes tokenized; longer lines render as plain text (`INV-SURF-15`).
pub const MAX_SYNTAX_LINE_BYTES: usize = 4_096;

/// Semantic token role mapped onto the 20-role `SyntaxTokens` theme contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyntaxRole {
    Keyword,
    KeywordControl,
    Function,
    TypeName,
    String,
    Number,
    Comment,
    CommentDoc,
    Operator,
    Property,
    Attribute,
    MacroCall,
    Tag,
}

impl SyntaxRole {
    /// Maps this role onto the stable `srx_editor::TokenStore` `scope_id`.
    #[must_use]
    pub const fn to_scope_id(self) -> u16 {
        match self {
            Self::Comment => 1,
            Self::Keyword => 2,
            Self::String => 3,
            Self::Number => 4,
            Self::TypeName => 5,
            Self::Function => 6,
            Self::Operator => 8,
            Self::Attribute => 11,
            Self::MacroCall => 12,
            Self::KeywordControl => 13,
            Self::CommentDoc => 14,
            Self::Property => 15,
            Self::Tag => 16,
        }
    }

    /// Recovers a [`SyntaxRole`] from an `srx_editor::TokenStore` `scope_id`.
    #[must_use]
    pub const fn from_scope_id(id: u16) -> Option<Self> {
        match id {
            1 => Some(Self::Comment),
            2 => Some(Self::Keyword),
            3 => Some(Self::String),
            // Grammar constants and booleans (10) use the number color.
            4 | 10 => Some(Self::Number),
            5 => Some(Self::TypeName),
            6 => Some(Self::Function),
            8 => Some(Self::Operator),
            11 => Some(Self::Attribute),
            12 => Some(Self::MacroCall),
            13 => Some(Self::KeywordControl),
            14 => Some(Self::CommentDoc),
            15 => Some(Self::Property),
            16 => Some(Self::Tag),
            _ => None,
        }
    }

    /// Returns ordered TextMate scope selectors for Sublime color-scheme matching.
    #[must_use]
    pub const fn textmate_scopes(self) -> &'static [&'static str] {
        match self {
            Self::Keyword => &["keyword", "storage.type", "storage.modifier"],
            Self::KeywordControl => &["keyword.control", "keyword"],
            Self::Function => &["entity.name.function", "support.function"],
            Self::TypeName => &["entity.name.type", "support.type", "entity.name.struct"],
            Self::String => &["string", "string.quoted"],
            Self::Number => &["constant.numeric", "constant"],
            Self::Comment => &["comment", "comment.line"],
            Self::CommentDoc => &[
                "comment.documentation",
                "comment.block.documentation",
                "comment",
            ],
            Self::Operator => &["keyword.operator", "punctuation"],
            Self::Property => &[
                "variable.other.member",
                "meta.property-name",
                "support.type.property-name",
            ],
            Self::Attribute => &["entity.other.attribute-name", "meta.attribute"],
            Self::MacroCall => &[
                "support.macro",
                "entity.name.function.macro",
                "entity.name.function",
            ],
            Self::Tag => &["entity.name.tag"],
        }
    }

    /// Projects this token role onto a compiled [`SyntaxTokens`] palette.
    pub const fn color(self, syn: &SyntaxTokens) -> Rgba8 {
        match self {
            Self::Keyword => syn.keyword,
            Self::KeywordControl => syn.keyword_control,
            Self::Function => syn.function,
            Self::TypeName => syn.type_name,
            Self::String => syn.string,
            Self::Number => syn.number,
            Self::Comment => syn.comment,
            Self::CommentDoc => syn.comment_doc,
            Self::Operator => syn.operator,
            Self::Property => syn.property,
            Self::Attribute => syn.attribute,
            Self::MacroCall => syn.macro_call,
            Self::Tag => syn.tag,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lang {
    Rust,
    Shulni,
    TomlYaml,
    Json,
    Markdown,
    Cedar,
    Shell,
    Script,
    Plain,
}

fn detect_lang(rel_path: &str) -> Lang {
    let lower = rel_path.to_ascii_lowercase();
    if lower.ends_with(".rs") {
        Lang::Rust
    } else if lower.ends_with(".sn") {
        Lang::Shulni
    } else if lower.ends_with(".toml") || lower.ends_with(".yaml") || lower.ends_with(".yml") {
        Lang::TomlYaml
    } else if lower.ends_with(".json") || lower.ends_with(".jsonl") {
        Lang::Json
    } else if lower.ends_with(".md") || lower.ends_with(".markdown") {
        Lang::Markdown
    } else if lower.ends_with(".cedar") {
        Lang::Cedar
    } else if lower.ends_with(".sh") || lower.ends_with(".bash") || lower.ends_with(".zsh") {
        Lang::Shell
    } else if lower.ends_with(".ts")
        || lower.ends_with(".tsx")
        || lower.ends_with(".js")
        || lower.ends_with(".jsx")
        || lower.ends_with(".py")
        || lower.ends_with(".swift")
        || lower.ends_with(".kt")
        || lower.ends_with(".go")
    {
        Lang::Script
    } else {
        Lang::Plain
    }
}

/// Tokenizes one line into sorted, non-overlapping UTF-8 byte ranges.
pub fn tokenize_line(rel_path: &str, line: &str) -> Vec<(Range<usize>, SyntaxRole)> {
    if line.is_empty() || line.len() > MAX_SYNTAX_LINE_BYTES {
        return Vec::new();
    }
    match detect_lang(rel_path) {
        Lang::Rust => lex_c_like(line, true, false),
        Lang::Shulni => lex_shulni_line(line),
        Lang::Cedar => lex_c_like(line, false, true),
        Lang::Script => lex_c_like(line, false, false),
        Lang::TomlYaml => lex_kv_line(line, true),
        Lang::Json => lex_json_line(line),
        Lang::Markdown => lex_markdown_line(line),
        Lang::Shell => lex_shell_line(line),
        Lang::Plain => Vec::new(),
    }
}

fn is_ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_cont(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn consume_quoted(line: &str, mut i: usize, quote: u8) -> usize {
    let bytes = line.as_bytes();
    i += 1;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\\' && i + 1 < bytes.len() {
            let step = line[i + 1..].chars().next().map_or(1, char::len_utf8);
            i += 1 + step;
            continue;
        }
        let step = line[i..].chars().next().map_or(1, char::len_utf8);
        i += step;
        if b == quote {
            break;
        }
    }
    i
}

fn consume_number(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_alphanumeric() || b == b'_' || b == b'.' {
            i += 1;
        } else {
            break;
        }
    }
    i
}

fn is_control_kw(word: &str) -> bool {
    matches!(
        word,
        "if" | "else"
            | "match"
            | "for"
            | "while"
            | "loop"
            | "return"
            | "break"
            | "continue"
            | "async"
            | "await"
            | "then"
            | "elif"
            | "fi"
            | "case"
            | "when"
            | "unless"
    )
}

fn is_lang_kw(word: &str, is_rust: bool, is_cedar: bool) -> bool {
    if is_cedar {
        return matches!(
            word,
            "permit"
                | "forbid"
                | "principal"
                | "action"
                | "resource"
                | "in"
                | "is"
                | "has"
                | "like"
                | "true"
                | "false"
                | "context"
        );
    }
    if is_rust {
        return matches!(
            word,
            "fn" | "pub"
                | "struct"
                | "enum"
                | "impl"
                | "trait"
                | "let"
                | "mut"
                | "const"
                | "static"
                | "use"
                | "mod"
                | "where"
                | "type"
                | "ref"
                | "move"
                | "in"
                | "as"
                | "crate"
                | "self"
                | "Self"
                | "super"
                | "unsafe"
                | "extern"
                | "true"
                | "false"
                | "dyn"
        );
    }
    matches!(
        word,
        "fn" | "func"
            | "fun"
            | "def"
            | "class"
            | "struct"
            | "enum"
            | "interface"
            | "type"
            | "let"
            | "var"
            | "val"
            | "const"
            | "import"
            | "export"
            | "from"
            | "package"
            | "return"
            | "true"
            | "false"
            | "null"
            | "None"
            | "nil"
            | "self"
            | "this"
    )
}

fn lex_c_like(line: &str, is_rust: bool, is_cedar: bool) -> Vec<(Range<usize>, SyntaxRole)> {
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let trimmed = line.trim_start();
    let indent = line.len() - trimmed.len();
    if is_rust && (trimmed.starts_with("#[") || trimmed.starts_with("#![")) {
        out.push((indent..line.len(), SyntaxRole::Attribute));
        return out;
    }
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
            let role = if bytes.get(i + 2) == Some(&b'/') || bytes.get(i + 2) == Some(&b'!') {
                SyntaxRole::CommentDoc
            } else {
                SyntaxRole::Comment
            };
            out.push((i..line.len(), role));
            break;
        }
        if !is_rust && !is_cedar && b == b'#' && bytes.get(i + 1) != Some(&b'[') {
            out.push((i..line.len(), SyntaxRole::Comment));
            break;
        }
        if b == b'"' || (!is_rust && b == b'\'') {
            let end = consume_quoted(line, i, b);
            out.push((i..end, SyntaxRole::String));
            i = end;
            continue;
        }
        if is_rust
            && b == b'\''
            && let Some(end) = consume_rust_char_literal(line, i)
        {
            out.push((i..end, SyntaxRole::String));
            i = end;
            continue;
        }
        if b.is_ascii_digit() {
            let end = consume_number(bytes, i);
            out.push((i..end, SyntaxRole::Number));
            i = end;
            continue;
        }
        if is_ident_start(b) {
            let start = i;
            i += 1;
            while i < bytes.len() && is_ident_cont(bytes[i]) {
                i += 1;
            }
            let word = &line[start..i];
            if is_rust && bytes.get(i) == Some(&b'!') && bytes.get(i + 1) != Some(&b'=') {
                i += 1;
                out.push((start..i, SyntaxRole::MacroCall));
                continue;
            }
            if is_control_kw(word) {
                out.push((start..i, SyntaxRole::KeywordControl));
            } else if is_lang_kw(word, is_rust, is_cedar) {
                out.push((start..i, SyntaxRole::Keyword));
            } else if bytes.get(i) == Some(&b'(') {
                out.push((start..i, SyntaxRole::Function));
            } else if word.as_bytes().first().is_some_and(u8::is_ascii_uppercase) {
                out.push((start..i, SyntaxRole::TypeName));
            }
            continue;
        }
        if matches!(
            b,
            b'=' | b':' | b'+' | b'-' | b'*' | b'/' | b'!' | b'<' | b'>' | b'&' | b'|' | b'?'
        ) {
            out.push((i..i + 1, SyntaxRole::Operator));
            i += 1;
            continue;
        }
        let step = line[i..].chars().next().map_or(1, char::len_utf8);
        i += step;
    }
    out
}

fn consume_rust_char_literal(line: &str, start: usize) -> Option<usize> {
    let rest = &line[start + 1..];
    if let Some(after_bs) = rest.strip_prefix('\\') {
        if let Some(after_x) = after_bs.strip_prefix('x') {
            let bytes = after_x.as_bytes();
            if bytes.len() >= 3
                && bytes[0].is_ascii_hexdigit()
                && bytes[1].is_ascii_hexdigit()
                && bytes[2] == b'\''
            {
                return Some(start + 1 + 2 + 2 + 1);
            }
            return None;
        }
        if let Some(after_u) = after_bs.strip_prefix("u{") {
            let mut hex_digits = 0usize;
            for (idx, b) in after_u.bytes().enumerate() {
                if b == b'}' {
                    if (1..=6).contains(&hex_digits)
                        && after_u.as_bytes().get(idx + 1) == Some(&b'\'')
                    {
                        return Some(start + 1 + 3 + idx + 2);
                    }
                    return None;
                }
                if b == b'_' {
                    continue;
                }
                if b.is_ascii_hexdigit() {
                    hex_digits += 1;
                    if hex_digits > 6 {
                        return None;
                    }
                } else {
                    return None;
                }
            }
            return None;
        }
        let ch = after_bs.chars().next()?;
        if ch == '\n' || ch == '\r' {
            return None;
        }
        if after_bs[ch.len_utf8()..].starts_with('\'') {
            return Some(start + 1 + 1 + ch.len_utf8() + 1);
        }
        return None;
    }
    let ch = rest.chars().next()?;
    if matches!(ch, '\'' | '\\' | '\n' | '\r') {
        return None;
    }
    if rest[ch.len_utf8()..].starts_with('\'') {
        return Some(start + 1 + ch.len_utf8() + 1);
    }
    None
}

fn find_kv_separator(trimmed: &str, allow_single_quote: bool) -> Option<usize> {
    let bytes = trimmed.as_bytes();
    let mut i = 0usize;
    let mut in_quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        match in_quote {
            Some(b'"') => {
                if b == b'\\' && i + 1 < bytes.len() {
                    let step = trimmed[i + 1..].chars().next().map_or(1, char::len_utf8);
                    i += 1 + step;
                } else if b == b'"' {
                    in_quote = None;
                    i += 1;
                } else {
                    i += trimmed[i..].chars().next().map_or(1, char::len_utf8);
                }
            }
            Some(b'\'') => {
                if b == b'\'' && bytes.get(i + 1) == Some(&b'\'') {
                    i += 2;
                } else if b == b'\'' {
                    in_quote = None;
                    i += 1;
                } else {
                    i += trimmed[i..].chars().next().map_or(1, char::len_utf8);
                }
            }
            _ => {
                if b == b'#' {
                    return None;
                }
                if b == b'"' || (allow_single_quote && b == b'\'') {
                    in_quote = Some(b);
                    i += 1;
                } else if b == b'\\' && i + 1 < bytes.len() {
                    let step = trimmed[i + 1..].chars().next().map_or(1, char::len_utf8);
                    i += 1 + step;
                } else if b == b'=' || b == b':' {
                    return Some(i);
                } else {
                    i += trimmed[i..].chars().next().map_or(1, char::len_utf8);
                }
            }
        }
    }
    None
}

fn lex_kv_line(line: &str, allow_single_quote: bool) -> Vec<(Range<usize>, SyntaxRole)> {
    let mut out = Vec::new();
    let trimmed = line.trim_start();
    let indent = line.len() - trimmed.len();
    if trimmed.starts_with('#') {
        out.push((indent..line.len(), SyntaxRole::Comment));
        return out;
    }
    if trimmed.starts_with('[') {
        out.push((indent..line.len(), SyntaxRole::Tag));
        return out;
    }
    let mut val_start = indent;
    if let Some(sep_rel) = find_kv_separator(trimmed, allow_single_quote)
        && !trimmed[..sep_rel].trim().is_empty()
    {
        out.push((indent..indent + sep_rel, SyntaxRole::Property));
        out.push((indent + sep_rel..indent + sep_rel + 1, SyntaxRole::Operator));
        val_start = indent + sep_rel + 1;
    }
    lex_inline_values(line, val_start, allow_single_quote, &mut out);
    out
}

fn is_shulni_kw(word: &str) -> bool {
    matches!(
        word,
        "pub"
            | "use"
            | "as"
            | "const"
            | "struct"
            | "enum"
            | "interface"
            | "impl"
            | "extern"
            | "fn"
            | "let"
            | "mut"
            | "in"
            | "requires"
            | "ensures"
            | "true"
            | "false"
    )
}

fn is_shulni_effect(word: &str) -> bool {
    matches!(
        word,
        "Alloc" | "BlockFfi" | "Entropy" | "Io" | "PqcKem" | "PqcSign" | "Task" | "Timer"
    )
}

fn is_shulni_type(word: &str) -> bool {
    matches!(
        word,
        "U8" | "U16"
            | "U32"
            | "U64"
            | "I8"
            | "I16"
            | "I32"
            | "I64"
            | "F32"
            | "F64"
            | "Bool"
            | "Unit"
            | "Str"
            | "Bytes"
            | "Option"
            | "Result"
            | "Handle"
            | "Secret"
            | "ArenaSlice"
            | "LockGuard"
    )
}

fn lex_shulni_line(line: &str) -> Vec<(Range<usize>, SyntaxRole)> {
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
            let role = if bytes.get(i + 2) == Some(&b'/') || bytes.get(i + 2) == Some(&b'!') {
                SyntaxRole::CommentDoc
            } else {
                SyntaxRole::Comment
            };
            out.push((i..line.len(), role));
            break;
        }
        if b == b'@' && bytes.get(i + 1).is_some_and(|c| is_ident_start(*c)) {
            let start = i;
            i += 1;
            while i < bytes.len() && is_ident_cont(bytes[i]) {
                i += 1;
            }
            out.push((start..i, SyntaxRole::Attribute));
            continue;
        }
        if b == b'"' {
            let end = consume_quoted(line, i, b'"');
            out.push((i..end, SyntaxRole::String));
            i = end;
            continue;
        }
        if b.is_ascii_digit() {
            let end = consume_number(bytes, i);
            out.push((i..end, SyntaxRole::Number));
            i = end;
            continue;
        }
        if is_ident_start(b) {
            let start = i;
            i += 1;
            while i < bytes.len() && is_ident_cont(bytes[i]) {
                i += 1;
            }
            let word = &line[start..i];
            if is_control_kw(word) {
                out.push((start..i, SyntaxRole::KeywordControl));
            } else if is_shulni_kw(word) {
                out.push((start..i, SyntaxRole::Keyword));
            } else if is_shulni_effect(word) {
                out.push((start..i, SyntaxRole::Tag));
            } else if bytes.get(i) == Some(&b'(') {
                out.push((start..i, SyntaxRole::Function));
            } else if is_shulni_type(word)
                || word.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
            {
                out.push((start..i, SyntaxRole::TypeName));
            }
            continue;
        }
        if matches!(
            b,
            b'=' | b':' | b'+' | b'-' | b'*' | b'/' | b'!' | b'<' | b'>' | b'&' | b'|' | b'?'
        ) {
            out.push((i..i + 1, SyntaxRole::Operator));
            i += 1;
            continue;
        }
        let step = line[i..].chars().next().map_or(1, char::len_utf8);
        i += step;
    }
    out
}

fn lex_json_line(line: &str) -> Vec<(Range<usize>, SyntaxRole)> {
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            let end = consume_quoted(line, i, b'"');
            let mut look = end;
            while look < bytes.len() && bytes[look].is_ascii_whitespace() {
                look += 1;
            }
            let role = if bytes.get(look) == Some(&b':') {
                SyntaxRole::Property
            } else {
                SyntaxRole::String
            };
            out.push((i..end, role));
            i = end;
            continue;
        }
        if (b == b'-' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)) || b.is_ascii_digit() {
            let end = consume_json_number(bytes, i);
            out.push((i..end, SyntaxRole::Number));
            i = end;
            continue;
        }
        if is_ident_start(b) {
            let start = i;
            i += 1;
            while i < bytes.len() && is_ident_cont(bytes[i]) {
                i += 1;
            }
            if matches!(&line[start..i], "true" | "false" | "null") {
                out.push((start..i, SyntaxRole::Keyword));
            }
            continue;
        }
        let step = line[i..].chars().next().map_or(1, char::len_utf8);
        i += step;
    }
    out
}

fn lex_markdown_line(line: &str) -> Vec<(Range<usize>, SyntaxRole)> {
    let mut out = Vec::new();
    let trimmed = line.trim_start();
    let indent = line.len() - trimmed.len();
    if trimmed.starts_with('#') {
        out.push((indent..line.len(), SyntaxRole::Tag));
        return out;
    }
    if trimmed.starts_with("```") {
        out.push((indent..line.len(), SyntaxRole::Comment));
        return out;
    }
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'`' {
            let start = i;
            i += 1;
            while i < bytes.len() && bytes[i] != b'`' {
                i += line[i..].chars().next().map_or(1, char::len_utf8);
            }
            if i < bytes.len() {
                i += 1;
            }
            out.push((start..i, SyntaxRole::String));
            continue;
        }
        i += line[i..].chars().next().map_or(1, char::len_utf8);
    }
    out
}

fn consume_json_number(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    if bytes.get(i) == Some(&b'-') {
        i += 1;
    }
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if bytes.get(i) == Some(&b'.') && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
    }
    if bytes.get(i).is_some_and(|&c| c == b'e' || c == b'E') {
        let mut look = i + 1;
        if bytes.get(look).is_some_and(|&c| c == b'+' || c == b'-') {
            look += 1;
        }
        if bytes.get(look).is_some_and(u8::is_ascii_digit) {
            i = look;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
        }
    }
    i
}

fn consume_single_quoted_literal(line: &str, mut i: usize) -> usize {
    let bytes = line.as_bytes();
    i += 1;
    while i < bytes.len() {
        let step = line[i..].chars().next().map_or(1, char::len_utf8);
        let b = bytes[i];
        i += step;
        if b == b'\'' {
            break;
        }
    }
    i
}

fn lex_shell_line(line: &str) -> Vec<(Range<usize>, SyntaxRole)> {
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\\' && i + 1 < bytes.len() {
            let step = line[i + 1..].chars().next().map_or(1, char::len_utf8);
            i += 1 + step;
            continue;
        }
        if b == b'#'
            && (i == 0
                || bytes[i - 1].is_ascii_whitespace()
                || matches!(bytes[i - 1], b';' | b'&' | b'|' | b'('))
        {
            out.push((i..line.len(), SyntaxRole::Comment));
            break;
        }
        if b == b'$' && bytes.get(i + 1) == Some(&b'\'') {
            let end = consume_quoted(line, i + 1, b'\'');
            out.push((i..end, SyntaxRole::String));
            i = end;
            continue;
        }
        if b == b'\'' {
            let end = consume_single_quoted_literal(line, i);
            out.push((i..end, SyntaxRole::String));
            i = end;
            continue;
        }
        if b == b'"' {
            let end = consume_quoted(line, i, b'"');
            out.push((i..end, SyntaxRole::String));
            i = end;
            continue;
        }
        if b.is_ascii_digit() {
            let prev_ident = i > 0 && is_ident_cont(bytes[i - 1]);
            if !prev_ident {
                let end = consume_number(bytes, i);
                out.push((i..end, SyntaxRole::Number));
                i = end;
                continue;
            }
        }
        if is_ident_start(b) {
            let start = i;
            i += 1;
            while i < bytes.len() && is_ident_cont(bytes[i]) {
                i += 1;
            }
            let word = &line[start..i];
            if is_control_kw(word) || matches!(word, "do" | "done" | "esac" | "in") {
                out.push((start..i, SyntaxRole::KeywordControl));
            } else if matches!(
                word,
                "true" | "false" | "export" | "local" | "readonly" | "function"
            ) {
                out.push((start..i, SyntaxRole::Keyword));
            }
            continue;
        }
        let step = line[i..].chars().next().map_or(1, char::len_utf8);
        i += step;
    }
    out
}

fn lex_inline_values(
    line: &str,
    start_offset: usize,
    allow_single_quote: bool,
    out: &mut Vec<(Range<usize>, SyntaxRole)>,
) {
    let bytes = line.as_bytes();
    let mut i = start_offset;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'#' {
            out.push((i..line.len(), SyntaxRole::Comment));
            break;
        }
        if b == b'"' || (allow_single_quote && b == b'\'') {
            let end = consume_quoted(line, i, b);
            out.push((i..end, SyntaxRole::String));
            i = end;
            continue;
        }
        if b.is_ascii_digit() {
            let prev_ident = i > start_offset && is_ident_cont(bytes[i - 1]);
            if !prev_ident {
                let end = consume_number(bytes, i);
                out.push((i..end, SyntaxRole::Number));
                i = end;
                continue;
            }
        }
        if is_ident_start(b) {
            let start = i;
            i += 1;
            while i < bytes.len() && is_ident_cont(bytes[i]) {
                i += 1;
            }
            let word = &line[start..i];
            if matches!(word, "true" | "false" | "null") {
                out.push((start..i, SyntaxRole::Keyword));
            }
            continue;
        }
        let step = line[i..].chars().next().map_or(1, char::len_utf8);
        i += step;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_rust_tokens_and_char_boundaries() {
        let line = "pub fn greet() -> String { println!(\"héllo\"); } // ok";
        let spans = tokenize_line("src/lib.rs", line);
        assert!(
            spans
                .iter()
                .any(|(r, role)| &line[r.clone()] == "pub" && *role == SyntaxRole::Keyword)
        );
        assert!(
            spans
                .iter()
                .any(|(r, role)| &line[r.clone()] == "greet" && *role == SyntaxRole::Function)
        );
        assert!(
            spans
                .iter()
                .any(|(r, role)| &line[r.clone()] == "String" && *role == SyntaxRole::TypeName)
        );
        assert!(
            spans
                .iter()
                .any(|(r, role)| &line[r.clone()] == "println!" && *role == SyntaxRole::MacroCall)
        );
        assert!(
            spans
                .iter()
                .any(|(r, role)| &line[r.clone()] == "\"héllo\"" && *role == SyntaxRole::String)
        );
        assert!(
            spans
                .iter()
                .any(|(r, role)| &line[r.clone()] == "// ok" && *role == SyntaxRole::Comment)
        );
        for (r, _) in &spans {
            assert!(line.is_char_boundary(r.start));
            assert!(line.is_char_boundary(r.end));
        }
    }

    #[test]
    fn highlights_toml_markdown_and_caps_oversized_lines() {
        let toml = "edition = \"2024\"";
        let ts = tokenize_line("Cargo.toml", toml);
        assert!(ts.iter().any(|(_, role)| *role == SyntaxRole::Property));
        assert!(ts.iter().any(|(_, role)| *role == SyntaxRole::String));

        let md = "# Title `code`";
        let ms = tokenize_line("README.md", md);
        assert_eq!(ms.len(), 1);
        assert_eq!(ms[0].1, SyntaxRole::Tag);

        let huge = "a".repeat(MAX_SYNTAX_LINE_BYTES + 1);
        assert!(tokenize_line("src/big.rs", &huge).is_empty());
    }

    #[test]
    fn highlights_shulni_effects_contracts_and_attributes() {
        let line = "@crypto_leaf pub fn seal(k: Secret<U32>, h: Handle<U8>) -> U32 ! {Io} requires k != 0 ensures true // ok";
        let spans = tokenize_line("wave3/pn_core/src/overlay.sn", line);
        assert!(
            spans
                .iter()
                .any(|(r, role)| &line[r.clone()] == "@crypto_leaf"
                    && *role == SyntaxRole::Attribute)
        );
        assert!(
            spans
                .iter()
                .any(|(r, role)| &line[r.clone()] == "pub" && *role == SyntaxRole::Keyword)
        );
        assert!(
            spans
                .iter()
                .any(|(r, role)| &line[r.clone()] == "requires" && *role == SyntaxRole::Keyword)
        );
        assert!(
            spans
                .iter()
                .any(|(r, role)| &line[r.clone()] == "ensures" && *role == SyntaxRole::Keyword)
        );
        assert!(
            spans
                .iter()
                .any(|(r, role)| &line[r.clone()] == "Io" && *role == SyntaxRole::Tag)
        );
        assert!(
            spans
                .iter()
                .any(|(r, role)| &line[r.clone()] == "Secret" && *role == SyntaxRole::TypeName)
        );
        assert!(
            spans
                .iter()
                .any(|(r, role)| &line[r.clone()] == "Handle" && *role == SyntaxRole::TypeName)
        );
        assert!(
            spans
                .iter()
                .any(|(r, role)| &line[r.clone()] == "seal" && *role == SyntaxRole::Function)
        );
        assert!(
            spans
                .iter()
                .any(|(r, role)| &line[r.clone()] == "// ok" && *role == SyntaxRole::Comment)
        );
        for (r, _) in &spans {
            assert!(line.is_char_boundary(r.start));
            assert!(line.is_char_boundary(r.end));
        }

        let utf8_line = "let msg: Str = \"héllo\" /// doc";
        let u_spans = tokenize_line("main.sn", utf8_line);
        assert!(
            u_spans.iter().any(
                |(r, role)| &utf8_line[r.clone()] == "\"héllo\"" && *role == SyntaxRole::String
            )
        );
        assert!(
            u_spans
                .iter()
                .any(|(r, role)| &utf8_line[r.clone()] == "/// doc"
                    && *role == SyntaxRole::CommentDoc)
        );
        for (r, _) in &u_spans {
            assert!(utf8_line.is_char_boundary(r.start));
            assert!(utf8_line.is_char_boundary(r.end));
        }
    }

    #[test]
    fn syntax_role_scope_id_roundtrips_all_variants() {
        for role in [
            SyntaxRole::Keyword,
            SyntaxRole::KeywordControl,
            SyntaxRole::Function,
            SyntaxRole::TypeName,
            SyntaxRole::String,
            SyntaxRole::Number,
            SyntaxRole::Comment,
            SyntaxRole::CommentDoc,
            SyntaxRole::Operator,
            SyntaxRole::Property,
            SyntaxRole::Attribute,
            SyntaxRole::MacroCall,
            SyntaxRole::Tag,
        ] {
            assert_eq!(SyntaxRole::from_scope_id(role.to_scope_id()), Some(role));
        }
        assert_eq!(SyntaxRole::from_scope_id(0), None);
        assert_eq!(SyntaxRole::from_scope_id(999), None);
    }

    #[test]
    fn lexes_utf8_rust_chars_escaped_kv_keys_json_numbers_and_posix_shell_quotes() {
        let rust_line =
            "let a = ('é', '🦀', '\\'', '\\x7f', '\\u{1F600}'); fn f<'a>(s: &'static str) {}";
        let rs = tokenize_line("src/main.rs", rust_line);
        let rs_strings: Vec<&str> = rs
            .iter()
            .filter(|(_, role)| *role == SyntaxRole::String)
            .map(|(r, _)| &rust_line[r.clone()])
            .collect();
        assert_eq!(
            rs_strings,
            vec!["'é'", "'🦀'", "'\\''", "'\\x7f'", "'\\u{1F600}'"]
        );
        for (r, _) in &rs {
            assert!(rust_line.is_char_boundary(r.start));
            assert!(rust_line.is_char_boundary(r.end));
        }

        let toml = "\"a \\\"b\\\" = c\" = 1";
        let ts = tokenize_line("Cargo.toml", toml);
        assert!(
            ts.iter()
                .any(|(r, role)| toml[r.clone()].trim() == "\"a \\\"b\\\" = c\""
                    && *role == SyntaxRole::Property)
        );
        assert!(
            ts.iter()
                .any(|(r, role)| &toml[r.clone()] == "=" && *role == SyntaxRole::Operator)
        );
        assert!(
            ts.iter()
                .any(|(r, role)| &toml[r.clone()] == "1" && *role == SyntaxRole::Number)
        );

        let yaml_sq = "'x:y': true";
        let ys = tokenize_line("cfg.yaml", yaml_sq);
        assert!(
            ys.iter()
                .any(|(r, role)| &yaml_sq[r.clone()] == "'x:y'" && *role == SyntaxRole::Property)
        );
        assert!(
            ys.iter()
                .any(|(r, role)| &yaml_sq[r.clone()] == "true" && *role == SyntaxRole::Keyword)
        );

        let yaml_dq = "\"k:1\": \"v\"";
        let yds = tokenize_line("cfg.yaml", yaml_dq);
        assert!(
            yds.iter()
                .any(|(r, role)| &yaml_dq[r.clone()] == "\"k:1\"" && *role == SyntaxRole::Property)
        );
        assert!(
            yds.iter()
                .any(|(r, role)| &yaml_dq[r.clone()] == "\"v\"" && *role == SyntaxRole::String)
        );

        let json = "{\"a\": -42, \"b\": -3.14e-2, \"c\": 1e+5}";
        let js = tokenize_line("data.json", json);
        let nums: Vec<&str> = js
            .iter()
            .filter(|(_, role)| *role == SyntaxRole::Number)
            .map(|(r, _)| &json[r.clone()])
            .collect();
        assert_eq!(nums, vec!["-42", "-3.14e-2", "1e+5"]);

        let sh = "echo 'foo\\' && echo \"a\\\"b\" $'it\\'s' foo#bar # trailing";
        let ss = tokenize_line("run.sh", sh);
        let sh_strings: Vec<&str> = ss
            .iter()
            .filter(|(_, role)| *role == SyntaxRole::String)
            .map(|(r, _)| &sh[r.clone()])
            .collect();
        assert_eq!(sh_strings, vec!["'foo\\'", "\"a\\\"b\"", "$'it\\'s'"]);
        let sh_comments: Vec<&str> = ss
            .iter()
            .filter(|(_, role)| *role == SyntaxRole::Comment)
            .map(|(r, _)| &sh[r.clone()])
            .collect();
        assert_eq!(sh_comments, vec!["# trailing"]);
    }
}
