//! Control/ANSI/BiDi stripping, secret/JWT/URL-userinfo/email redaction (`ADR-0038`).

use crate::{LinearSecretMatcher, SecretMatcher, is_invisible_format};

/// Replacement marker emitted by [`scrub_text_value`].
pub const REDACTED_MARKER: &str = "[REDACTED:SRX]";

/// Strips ANSI escape sequences, control characters, and invisible/BiDi scalars.
pub fn strip_control_and_bidi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    for nc in chars.by_ref() {
                        if ('@'..='~').contains(&nc) {
                            break;
                        }
                    }
                }
                Some(']' | 'P' | '_' | '^' | 'X') => {
                    let _ = chars.next();
                    let mut prev_esc = false;
                    for nc in chars.by_ref() {
                        if nc == '\x07' || (prev_esc && nc == '\\') {
                            break;
                        }
                        prev_esc = nc == '\x1b';
                    }
                }
                _ => {}
            }
            continue;
        }
        if is_invisible_format(c) || ('\u{0080}'..='\u{009F}').contains(&c) {
            continue;
        }
        if matches!(c, '\r' | '\n' | '\t') {
            out.push(' ');
            continue;
        }
        if c.is_control() {
            continue;
        }
        out.push(c);
    }
    out
}

fn redact_auth_scheme(input: &str, scheme: &str, redactions: &mut usize) -> String {
    let lower = input.to_ascii_lowercase();
    let mut out = String::with_capacity(input.len());
    let mut pos = 0usize;
    while let Some(rel) = lower[pos..].find(scheme) {
        let match_idx = pos + rel;
        let after_scheme = match_idx + scheme.len();
        let left_ok = match_idx == 0
            || !input[..match_idx]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        out.push_str(&input[pos..after_scheme]);
        if !left_ok {
            pos = after_scheme;
            continue;
        }
        let ws_len = input[after_scheme..]
            .bytes()
            .take_while(|b| *b == b' ' || *b == b'\t')
            .count();
        let tok_start = after_scheme + ws_len;
        out.push_str(&input[after_scheme..tok_start]);
        let tail = &input[tok_start..];
        if tail.starts_with(REDACTED_MARKER) {
            out.push_str(REDACTED_MARKER);
            pos = tok_start + REDACTED_MARKER.len();
            continue;
        }
        let tok_len = tail
            .bytes()
            .take_while(|b| {
                !b.is_ascii_whitespace() && !matches!(*b, b';' | b'"' | b'\'' | b',' | b')' | b'>')
            })
            .count();
        if tok_len > 0 {
            out.push_str(REDACTED_MARKER);
            *redactions += 1;
            pos = tok_start + tok_len;
        } else {
            pos = tok_start;
        }
    }
    out.push_str(&input[pos..]);
    out
}

fn redact_jwts(input: &str, redactions: &mut usize) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(pos) = rest.find("eyJ") {
        out.push_str(&rest[..pos]);
        let candidate = &rest[pos..];
        let tok_len = candidate
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || matches!(*b, b'-' | b'_' | b'.'))
            .count();
        let token = &candidate[..tok_len];
        let core = token.trim_end_matches('.');
        let trailing = &token[core.len()..];
        let is_jwt = core.len() >= 20
            && core.split('.').count() == 3
            && core.split('.').all(|p| !p.is_empty());
        if is_jwt {
            out.push_str(REDACTED_MARKER);
            out.push_str(trailing);
            *redactions += 1;
        } else {
            out.push_str(token);
        }
        rest = &candidate[tok_len..];
    }
    out.push_str(rest);
    out
}

fn redact_url_userinfo(input: &str, redactions: &mut usize) -> String {
    let mut out = String::with_capacity(input.len());
    let mut pos = 0usize;
    while let Some(rel) = input[pos..].find("://") {
        let sep_idx = pos + rel;
        let auth_start = sep_idx + 3;
        let scheme_start = input[pos..sep_idx]
            .rfind(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')))
            .map_or(pos, |idx| pos + idx + 1);
        let scheme = &input[scheme_start..sep_idx];
        out.push_str(&input[pos..auth_start]);
        if scheme.eq_ignore_ascii_case("spiffe") {
            pos = auth_start;
            continue;
        }
        let tail = &input[auth_start..];
        let auth_len = tail
            .bytes()
            .take_while(|b| {
                !b.is_ascii_whitespace()
                    && !matches!(
                        *b,
                        b'/' | b'?' | b'#' | b'"' | b'\'' | b',' | b')' | b'>' | b';'
                    )
            })
            .count();
        let auth = &tail[..auth_len];
        if let Some(at_idx) = auth.rfind('@') {
            let userinfo = &auth[..at_idx];
            if !userinfo.is_empty() && userinfo != REDACTED_MARKER {
                out.push_str(REDACTED_MARKER);
                out.push_str(&auth[at_idx..]);
                *redactions += 1;
            } else {
                out.push_str(auth);
            }
        } else {
            out.push_str(auth);
        }
        pos = auth_start + auth_len;
    }
    out.push_str(&input[pos..]);
    out
}

fn is_email_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'%' | b'+' | b'-' | b'@')
}

fn redact_emails_delimited(input: &str, redactions: &mut usize) -> String {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if !is_email_byte(bytes[i]) {
            let Some(ch) = input[i..].chars().next() else {
                break;
            };
            out.push(ch);
            i += ch.len_utf8();
            continue;
        }
        let start = i;
        while i < bytes.len() && is_email_byte(bytes[i]) {
            i += 1;
        }
        let run = &input[start..i];
        let leading_dots = run.bytes().take_while(|b| *b == b'.').count();
        let trailing_dots = run.bytes().rev().take_while(|b| *b == b'.').count();
        if leading_dots + trailing_dots >= run.len() {
            out.push_str(run);
            continue;
        }
        let core_start = start + leading_dots;
        let core_end = i - trailing_dots;
        let core = &input[core_start..core_end];
        let in_spiffe = input[..core_start]
            .to_ascii_lowercase()
            .ends_with("spiffe://");
        if !in_spiffe && looks_like_email(core) {
            out.push_str(&input[start..core_start]);
            out.push_str(REDACTED_MARKER);
            out.push_str(&input[core_end..i]);
            *redactions += 1;
        } else {
            out.push_str(run);
        }
    }
    out
}

fn redact_bearer_and_emails(input: &str, redactions: &mut usize) -> String {
    let s1 = redact_auth_scheme(input, "bearer ", redactions);
    let s2 = redact_auth_scheme(&s1, "basic ", redactions);
    let s3 = redact_jwts(&s2, redactions);
    let s4 = redact_url_userinfo(&s3, redactions);
    redact_emails_delimited(&s4, redactions)
}

fn looks_like_email(token: &str) -> bool {
    let Some((local, domain)) = token.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !local.contains(':')
}

/// Scrubs a single text value with control/ANSI/invisible stripping,
/// `LinearSecretMatcher`, Bearer/Basic/JWT, URL userinfo, and email redaction.
pub fn scrub_text_value(raw: &str) -> (String, usize) {
    let stage0 = strip_control_and_bidi(raw);
    let (stage1, hits) = LinearSecretMatcher::new().redact(&stage0);
    let mut redactions = hits as usize;
    let stage2 = redact_bearer_and_emails(&stage1, &mut redactions);
    (stage2, redactions)
}
