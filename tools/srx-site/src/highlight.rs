use crate::markdown::html_escape;

/// Parse a fenced code block info string into `(lang, optional title)`.
pub fn parse_info_string(info: &str) -> (&str, Option<&str>) {
    let trimmed = info.trim();
    if trimmed.is_empty() {
        return ("text", None);
    }
    let (lang, rest) = match trimmed.split_once(char::is_whitespace) {
        Some((l, r)) => (l, r.trim()),
        None => (trimmed, ""),
    };
    let title = if let Some(pos) = rest.find("title=\"") {
        let after = &rest[pos + 7..];
        after.find('"').map(|end| &after[..end])
    } else if let Some(pos) = rest.find("title=") {
        let after = &rest[pos + 6..];
        Some(after.split_whitespace().next().unwrap_or(after))
    } else {
        None
    };
    (lang, title)
}

/// Render a fenced code block with zero-dependency pure-Rust syntax highlighting.
pub fn highlight_code(info: &str, code: &str) -> String {
    let (lang_raw, title_opt) = parse_info_string(info);
    let lang = lang_raw.to_ascii_lowercase();
    let is_shell = matches!(lang.as_str(), "sh" | "bash" | "shell" | "console" | "zsh");
    let has_prompt = is_shell && code.lines().any(|l| l.trim_start().starts_with("$ "));

    let inner = match lang.as_str() {
        "rust" | "rs" => highlight_rust(code),
        "toml" => highlight_toml(code),
        "yaml" | "yml" => highlight_yaml(code),
        "json" | "jsonc" => highlight_json(code),
        "cedar" => highlight_cedar(code),
        "diff" | "patch" => highlight_diff(code),
        "sh" | "bash" | "shell" | "console" | "zsh" => highlight_shell(code, has_prompt),
        _ => html_escape(code),
    };

    let frame_cls = if has_prompt {
        "code-frame cli-card"
    } else {
        "code-frame"
    };
    let title_html = match title_opt {
        Some(t) if !t.is_empty() => format!("<span class=\"code-title\">{}</span>", html_escape(t)),
        _ => String::new(),
    };
    let hint_html = if has_prompt {
        "<span class=\"cli-hint\">Click command to select</span>"
    } else {
        ""
    };
    let label = if lang_raw.is_empty() {
        "text"
    } else {
        lang_raw
    };

    format!(
        "<div class=\"{frame_cls}\"><div class=\"code-head\"><span class=\"code-lang\">{}</span>{title_html}{hint_html}</div><pre><code>{inner}</code></pre></div>\n",
        html_escape(label)
    )
}

fn push_span(out: &mut String, cls: &str, text: &str) {
    out.push_str("<span class=\"");
    out.push_str(cls);
    out.push_str("\">");
    out.push_str(&html_escape(text));
    out.push_str("</span>");
}

fn consume_rust_char_literal(chars: &[char], start: usize) -> Option<usize> {
    let first = *chars.get(start + 1)?;
    if first == '\\' {
        let esc = *chars.get(start + 2)?;
        match esc {
            'x' => {
                let d1 = *chars.get(start + 3)?;
                let d2 = *chars.get(start + 4)?;
                let close = *chars.get(start + 5)?;
                (d1.is_ascii_hexdigit() && d2.is_ascii_hexdigit() && close == '\'')
                    .then_some(start + 6)
            }
            'u' => {
                if chars.get(start + 3) != Some(&'{') {
                    return None;
                }
                let mut i = start + 4;
                let mut digits = 0usize;
                let mut closed = false;
                while i < chars.len() {
                    let c = chars[i];
                    i += 1;
                    if c == '}' {
                        closed = true;
                        break;
                    }
                    if c.is_ascii_hexdigit() {
                        digits += 1;
                    } else if c != '_' {
                        return None;
                    }
                    if digits > 6 {
                        return None;
                    }
                }
                (closed && digits > 0 && chars.get(i) == Some(&'\'')).then_some(i + 1)
            }
            _ => (chars.get(start + 3) == Some(&'\'')).then_some(start + 4),
        }
    } else if first != '\'' && chars.get(start + 2) == Some(&'\'') {
        Some(start + 3)
    } else {
        None
    }
}

fn find_yaml_colon(line: &str) -> Option<usize> {
    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    let mut iter = line.char_indices().peekable();
    while let Some((idx, ch)) = iter.next() {
        if let Some(q) = in_quote {
            if q == '"' {
                if escaped {
                    escaped = false;
                    continue;
                }
                if ch == '\\' {
                    escaped = true;
                    continue;
                }
            }
            if ch == q {
                in_quote = None;
            }
            continue;
        }
        if ch == '"' || ch == '\'' {
            in_quote = Some(ch);
            continue;
        }
        if ch == '#' && (idx == 0 || line[..idx].ends_with([' ', '\t'])) {
            return None;
        }
        if ch == ':' {
            let next_ok = iter.peek().is_none_or(|&(_, nc)| nc == ' ' || nc == '\t');
            if next_ok && !line[..idx].trim().is_empty() {
                return Some(idx);
            }
        }
    }
    None
}

fn highlight_rust(code: &str) -> String {
    const KWS: &[&str] = &[
        "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
        "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
        "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait", "true",
        "type", "unsafe", "use", "where", "while",
    ];
    const TYPES: &[&str] = &[
        "bool", "char", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "str", "u8",
        "u16", "u32", "u64", "u128", "usize", "Option", "Result", "Some", "None", "Ok", "Err",
        "String", "Vec", "Box", "Arc", "Rc", "Self", "Path", "PathBuf", "BTreeMap", "HashMap",
        "BTreeSet", "HashSet",
    ];

    let chars: Vec<char> = code.chars().collect();
    let mut i = 0usize;
    let mut out = String::with_capacity(code.len().saturating_mul(2));
    let mut after_fn = false;

    while i < chars.len() {
        let ch = chars[i];
        // Line comment
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            let start = i;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            push_span(&mut out, "syn-cmt", &slice(&chars, start, i));
            continue;
        }
        // Block comment (nested)
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            let start = i;
            i += 2;
            let mut depth = 1usize;
            while i < chars.len() && depth > 0 {
                if i + 1 < chars.len() && chars[i] == '/' && chars[i + 1] == '*' {
                    depth += 1;
                    i += 2;
                } else if i + 1 < chars.len() && chars[i] == '*' && chars[i + 1] == '/' {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            push_span(&mut out, "syn-cmt", &slice(&chars, start, i));
            continue;
        }
        // Attribute #[...]
        if ch == '#' && i + 1 < chars.len() && (chars[i + 1] == '[' || chars[i + 1] == '!') {
            let start = i;
            let mut depth = 0i32;
            while i < chars.len() {
                if chars[i] == '[' {
                    depth += 1;
                } else if chars[i] == ']' {
                    depth -= 1;
                    if depth <= 0 {
                        i += 1;
                        break;
                    }
                }
                if chars[i] == '\n' && depth == 0 {
                    break;
                }
                i += 1;
            }
            push_span(&mut out, "syn-prop", &slice(&chars, start, i));
            continue;
        }
        // String literal
        if ch == '"' {
            let start = i;
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 2;
                    continue;
                }
                if chars[i] == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            push_span(&mut out, "syn-str", &slice(&chars, start, i));
            continue;
        }
        // Character literal (not lifetime)
        if ch == '\''
            && let Some(end) = consume_rust_char_literal(&chars, i)
        {
            push_span(&mut out, "syn-str", &slice(&chars, i, end));
            i = end;
            continue;
        }
        // Number literal
        if ch.is_ascii_digit() {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '.')
            {
                i += 1;
            }
            push_span(&mut out, "syn-num", &slice(&chars, start, i));
            continue;
        }
        // Identifier / keyword / macro / type
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word = slice(&chars, start, i);
            if i < chars.len() && chars[i] == '!' && !KWS.contains(&word.as_str()) {
                i += 1;
                let mac = format!("{word}!");
                push_span(&mut out, "syn-mac", &mac);
                after_fn = false;
            } else if after_fn {
                push_span(&mut out, "syn-fn", &word);
                after_fn = false;
            } else if KWS.contains(&word.as_str()) {
                push_span(&mut out, "syn-kw", &word);
                after_fn = word == "fn";
            } else if TYPES.contains(&word.as_str())
                || word.chars().next().is_some_and(|c| c.is_ascii_uppercase())
            {
                push_span(&mut out, "syn-ty", &word);
            } else if i < chars.len() && chars[i] == '(' {
                push_span(&mut out, "syn-fn", &word);
            } else {
                out.push_str(&html_escape(&word));
            }
            continue;
        }
        if matches!(ch, '=' | '-' | '>' | '<' | '&' | '|' | '+' | '*' | ':') {
            push_span(&mut out, "syn-op", &ch.to_string());
        } else {
            out.push_str(&html_escape(&ch.to_string()));
        }
        if !ch.is_whitespace() {
            after_fn = false;
        }
        i += 1;
    }
    out
}

fn highlight_cedar(code: &str) -> String {
    const KWS: &[&str] = &[
        "permit", "forbid", "when", "unless", "if", "then", "else", "in", "like", "has", "is",
        "true", "false",
    ];
    const BUILTINS: &[&str] = &["principal", "action", "resource", "context"];
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0usize;
    let mut out = String::with_capacity(code.len().saturating_mul(2));
    while i < chars.len() {
        let ch = chars[i];
        if ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            let start = i;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            push_span(&mut out, "syn-cmt", &slice(&chars, start, i));
            continue;
        }
        if ch == '@' {
            let start = i;
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            push_span(&mut out, "syn-mac", &slice(&chars, start, i));
            continue;
        }
        if ch == '"' {
            let start = i;
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 2;
                    continue;
                }
                if chars[i] == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            push_span(&mut out, "syn-str", &slice(&chars, start, i));
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word = slice(&chars, start, i);
            if KWS.contains(&word.as_str()) {
                push_span(&mut out, "syn-kw", &word);
            } else if BUILTINS.contains(&word.as_str()) {
                push_span(&mut out, "syn-prop", &word);
            } else if word.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                push_span(&mut out, "syn-ty", &word);
            } else {
                out.push_str(&html_escape(&word));
            }
            continue;
        }
        if ch.is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            push_span(&mut out, "syn-num", &slice(&chars, start, i));
            continue;
        }
        out.push_str(&html_escape(&ch.to_string()));
        i += 1;
    }
    out
}

fn highlight_toml(code: &str) -> String {
    let mut out = String::with_capacity(code.len().saturating_mul(2));
    for line in code.split_inclusive('\n') {
        let (content, nl) = match line.strip_suffix('\n') {
            Some(c) => (c, "\n"),
            None => (line, ""),
        };
        let trimmed = content.trim_start();
        let indent = &content[..content.len() - trimmed.len()];
        out.push_str(indent);
        if trimmed.starts_with('#') {
            push_span(&mut out, "syn-cmt", trimmed);
        } else if trimmed.starts_with('[') && trimmed.ends_with(']') {
            push_span(&mut out, "syn-ty", trimmed);
        } else if let Some((k, v)) = trimmed.split_once('=') {
            push_span(&mut out, "syn-prop", k.trim_end());
            out.push(' ');
            push_span(&mut out, "syn-op", "=");
            out.push(' ');
            highlight_scalar(&mut out, v.trim_start());
        } else {
            out.push_str(&html_escape(trimmed));
        }
        out.push_str(nl);
    }
    out
}

fn highlight_yaml(code: &str) -> String {
    let mut out = String::with_capacity(code.len().saturating_mul(2));
    for line in code.split_inclusive('\n') {
        let (content, nl) = match line.strip_suffix('\n') {
            Some(c) => (c, "\n"),
            None => (line, ""),
        };
        let trimmed = content.trim_start();
        let indent = &content[..content.len() - trimmed.len()];
        out.push_str(indent);
        if trimmed.starts_with('#') {
            push_span(&mut out, "syn-cmt", trimmed);
        } else if let Some(pos) = find_yaml_colon(trimmed) {
            let k = &trimmed[..pos];
            let v = &trimmed[pos + 1..];
            if let Some(rest_key) = k.strip_prefix("- ") {
                push_span(&mut out, "syn-op", "- ");
                push_span(&mut out, "syn-prop", rest_key);
            } else {
                push_span(&mut out, "syn-prop", k);
            }
            push_span(&mut out, "syn-op", ":");
            if !v.is_empty() {
                let ws_len = v.len() - v.trim_start().len();
                out.push_str(&v[..ws_len]);
                highlight_scalar(&mut out, v.trim_start());
            }
        } else if let Some(item) = trimmed.strip_prefix("- ") {
            push_span(&mut out, "syn-op", "- ");
            highlight_scalar(&mut out, item);
        } else {
            out.push_str(&html_escape(trimmed));
        }
        out.push_str(nl);
    }
    out
}

fn highlight_json(code: &str) -> String {
    let chars: Vec<char> = code.chars().collect();
    let mut i = 0usize;
    let mut out = String::with_capacity(code.len().saturating_mul(2));
    while i < chars.len() {
        let ch = chars[i];
        if ch == '"' {
            let start = i;
            i += 1;
            while i < chars.len() {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 2;
                    continue;
                }
                if chars[i] == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            let raw = slice(&chars, start, i);
            let mut look = i;
            while look < chars.len() && chars[look].is_whitespace() {
                look += 1;
            }
            if look < chars.len() && chars[look] == ':' {
                push_span(&mut out, "syn-prop", &raw);
            } else {
                push_span(&mut out, "syn-str", &raw);
            }
            continue;
        }
        if ch.is_ascii_digit()
            || (ch == '-' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit())
        {
            let start = i;
            i += 1;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || matches!(chars[i], '.' | '+' | '-'))
            {
                i += 1;
            }
            push_span(&mut out, "syn-num", &slice(&chars, start, i));
            continue;
        }
        if ch.is_ascii_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_alphabetic() {
                i += 1;
            }
            let w = slice(&chars, start, i);
            if matches!(w.as_str(), "true" | "false" | "null") {
                push_span(&mut out, "syn-kw", &w);
            } else {
                out.push_str(&html_escape(&w));
            }
            continue;
        }
        out.push_str(&html_escape(&ch.to_string()));
        i += 1;
    }
    out
}

fn highlight_shell(code: &str, has_prompt: bool) -> String {
    let mut out = String::with_capacity(code.len().saturating_mul(2));
    for line in code.split_inclusive('\n') {
        let (content, nl) = match line.strip_suffix('\n') {
            Some(c) => (c, "\n"),
            None => (line, ""),
        };
        let trimmed = content.trim_start();
        if trimmed.starts_with('#') {
            push_span(&mut out, "syn-cmt", content);
        } else if has_prompt && let Some(cmd) = trimmed.strip_prefix("$ ") {
            out.push_str("<span class=\"cli-line\"><span class=\"cli-cmd\">");
            highlight_shell_tokens(&mut out, cmd);
            out.push_str("</span></span>");
        } else {
            highlight_shell_tokens(&mut out, content);
        }
        out.push_str(nl);
    }
    out
}

fn highlight_shell_tokens(out: &mut String, line: &str) {
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == ' ' || chars[i] == '\t' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        if chars[i] == '#' {
            push_span(out, "syn-cmt", &slice(&chars, i, chars.len()));
            break;
        }
        let start = i;
        let mut in_quote: Option<char> = None;
        while i < chars.len() {
            let ch = chars[i];
            if let Some(q) = in_quote {
                if q == '"' && ch == '\\' && i + 1 < chars.len() {
                    i += 2;
                    continue;
                }
                i += 1;
                if ch == q {
                    in_quote = None;
                }
                continue;
            }
            if ch == ' ' || ch == '\t' {
                break;
            }
            if ch == '"' || ch == '\'' {
                in_quote = Some(ch);
            }
            i += 1;
        }
        let part = slice(&chars, start, i);
        if part.starts_with('-') && part.len() > 1 {
            push_span(out, "syn-prop", &part);
        } else if part.starts_with('"') || part.starts_with('\'') {
            push_span(out, "syn-str", &part);
        } else if matches!(
            part.as_str(),
            "srx" | "srxd" | "cargo" | "git" | "gh" | "rustup" | "python3" | "sudo"
        ) {
            push_span(out, "syn-fn", &part);
        } else if matches!(part.as_str(), "&&" | "||" | "|" | ">" | ">>") {
            push_span(out, "syn-op", &part);
        } else {
            out.push_str(&html_escape(&part));
        }
    }
}

fn highlight_diff(code: &str) -> String {
    let mut out = String::with_capacity(code.len().saturating_mul(2));
    for line in code.split_inclusive('\n') {
        let (content, nl) = match line.strip_suffix('\n') {
            Some(c) => (c, "\n"),
            None => (line, ""),
        };
        if content.starts_with('+') && !content.starts_with("+++") {
            push_span(&mut out, "syn-add", content);
        } else if content.starts_with('-') && !content.starts_with("---") {
            push_span(&mut out, "syn-del", content);
        } else if content.starts_with("@@") {
            push_span(&mut out, "syn-ty", content);
        } else if content.starts_with("diff ") || content.starts_with("index ") {
            push_span(&mut out, "syn-cmt", content);
        } else {
            out.push_str(&html_escape(content));
        }
        out.push_str(nl);
    }
    out
}

fn highlight_scalar(out: &mut String, val: &str) {
    if val.starts_with('"') || val.starts_with('\'') {
        push_span(out, "syn-str", val);
    } else if matches!(val, "true" | "false" | "null" | "~") {
        push_span(out, "syn-kw", val);
    } else if val
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_digit() || c == '-')
        && val
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    {
        push_span(out, "syn-num", val);
    } else {
        out.push_str(&html_escape(val));
    }
}

fn slice(chars: &[char], start: usize, end: usize) -> String {
    chars[start..end].iter().collect()
}

#[cfg(test)]
mod tests {
    use super::highlight_code;

    #[test]
    fn highlights_nested_rust_comments_char_literals_yaml_urls_and_shell_quotes() {
        let nested = highlight_code("rust", "/* outer /* inner */ still comment */ let x = 1;");
        assert!(
            nested.contains("<span class=\"syn-cmt\">/* outer /* inner */ still comment */</span>")
        );
        assert!(nested.contains("<span class=\"syn-kw\">let</span>"));

        let ch = highlight_code("rust", r#"let q = '"'; let n = 42; let s: &'static str;"#);
        assert!(ch.contains("<span class=\"syn-str\">&#39;&quot;&#39;</span>"));
        assert!(ch.contains("<span class=\"syn-num\">42</span>"));
        assert!(!ch.contains("<span class=\"syn-str\">&#39;static</span>"));

        let yaml_list = highlight_code("yaml", "- https://example.org");
        assert!(!yaml_list.contains("<span class=\"syn-prop\">https</span>"));
        assert!(yaml_list.contains("https://example.org"));

        let yaml_kv = highlight_code("yaml", "url: https://example.org");
        assert!(yaml_kv.contains("<span class=\"syn-prop\">url</span>"));
        assert!(yaml_kv.contains("https://example.org"));

        let sh = highlight_code("sh", r#"srx run --msg "hello world" 'a b'"#);
        assert!(sh.contains("<span class=\"syn-str\">&quot;hello world&quot;</span>"));
        assert!(sh.contains("<span class=\"syn-str\">&#39;a b&#39;</span>"));
    }
}
