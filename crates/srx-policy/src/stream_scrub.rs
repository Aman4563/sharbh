//! Streaming secret scrubber and two-state token redactor (`K-INV-12`).

use crate::scrub::REDACTED_MARKER;
use crate::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::is_invisible_or_control;
use zeroize::Zeroizing;

const OVERLAP_BYTES: usize = 256;
const PREFIX_HOLDBACK_BYTES: usize = 64;
const MAX_REDACT_DISCARD_BYTES: usize = 8 * 1024;

const TOKEN_PREFIXES: &[&str] = &[
    "AKIA",
    "ASIA",
    "hf_",
    "srx_gw_",
    "srx_hub_",
    "srx_zen_",
    "srx_go_",
    "ghp_",
    "gho_",
    "ghs_",
    "ghu_",
    "ghr_",
    "github_pat_",
    "sk-ant-",
    "sk-proj-",
    "sk-",
    "xoxb-",
    "xoxp-",
    "xoxa-",
    "xoxs-",
    "xoxr-",
    "AIzaSy",
    "glpat-",
    "pypi-AgEI",
    "whsec_",
    "sk_live_",
    "rk_live_",
    "eyJ",
];

const CASE_INSENSITIVE_TOKEN_PREFIXES: &[&str] =
    &["SRX-PQC-SK1:", "SRX-PQC-WRAP1:", "SRX-RK1-", "SRX-SECRET:"];

const BEARER_PREFIXES: &[&str] = &["Bearer ", "Bearer\t"];
const PEM_BEGIN_PREFIX: &str = "-----BEGIN ";
const PEM_END_PREFIX: &str = "-----END ";

/// Scans and redacts plaintext, URL, hex, base64, and JSON-unicode secrets across chunk splits.
pub struct StreamingSecretScrubber {
    matcher: LinearSecretMatcher,
    tail: Zeroizing<Vec<u8>>,
}

impl Default for StreamingSecretScrubber {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamingSecretScrubber {
    /// Creates a new streaming secret scrubber with an empty overlap window.
    pub fn new() -> Self {
        Self {
            matcher: LinearSecretMatcher::new(),
            tail: Zeroizing::new(Vec::new()),
        }
    }

    /// Scans one byte chunk combined with the trailing window from the previous chunk.
    pub fn push_chunk(&mut self, chunk: &[u8]) -> ScrubStatus {
        let mut combined = Zeroizing::new(Vec::with_capacity(self.tail.len() + chunk.len()));
        combined.extend_from_slice(&self.tail);
        combined.extend_from_slice(chunk);

        let mut total_matches = 0u32;
        if let ScrubStatus::SecretFound { match_count } = self.matcher.scan(&combined) {
            total_matches = total_matches.saturating_add(match_count);
        }

        let text = String::from_utf8_lossy(&combined);
        for decoded in decode_variants(&text) {
            if let ScrubStatus::SecretFound { match_count } = self.matcher.scan(decoded.as_bytes())
            {
                total_matches = total_matches.saturating_add(match_count);
            }
        }

        let keep = combined.len().min(OVERLAP_BYTES);
        self.tail.clear();
        self.tail
            .extend_from_slice(&combined[combined.len() - keep..]);

        if total_matches > 0 {
            ScrubStatus::SecretFound {
                match_count: total_matches,
            }
        } else {
            ScrubStatus::Clean
        }
    }

    /// Redacts plaintext matches from a UTF-8 string.
    pub fn redact(&self, input: &str) -> (String, u32) {
        self.matcher.redact(input)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RedactMode {
    PassThrough,
    Token {
        discarded: usize,
        require_dot: bool,
        saw_dot: bool,
    },
    BearerHeader {
        saw_token_byte: bool,
        discarded: usize,
    },
    PemBody {
        discarded: usize,
        saw_end_marker: bool,
    },
}

/// Two-state `O(1)` streaming token redactor for live LLM and tool output (`K-INV-12`).
///
/// Safe text flushes immediately while holding back at most `64` trailing bytes that could start
/// a secret prefix. Once a secret prefix matches, this automaton emits `[REDACTED:SRX]` once and
/// discards bytes until the terminator without flushing raw secret tails on overflow.
pub struct StreamingTokenRedactor {
    mode: RedactMode,
    pending: Zeroizing<String>,
    prev_byte: Option<u8>,
    redactions: u32,
}

impl Default for StreamingTokenRedactor {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamingTokenRedactor {
    /// Creates a new two-state streaming token redactor in `PassThrough` mode.
    pub fn new() -> Self {
        Self {
            mode: RedactMode::PassThrough,
            pending: Zeroizing::new(String::new()),
            prev_byte: None,
            redactions: 0,
        }
    }

    /// Returns total redactions emitted so far.
    pub fn redaction_count(&self) -> u32 {
        self.redactions
    }

    /// Processes one UTF-8 delta chunk and returns the scrubbed prefix safe to emit now.
    pub fn push_str(&mut self, chunk: &str) -> String {
        if chunk.is_empty() {
            return String::new();
        }
        self.pending.push_str(chunk);
        self.drain(false)
    }

    /// Flushes remaining safe bytes at end-of-stream and resets internal buffers.
    pub fn finish(&mut self) -> String {
        let out = self.drain(true);
        self.pending.clear();
        self.mode = RedactMode::PassThrough;
        self.prev_byte = None;
        out
    }

    fn drain(&mut self, eof: bool) -> String {
        let mut out = String::new();
        let buf = std::mem::take(&mut *self.pending);
        let bytes = buf.as_bytes();
        let mut pos = 0usize;

        while pos < bytes.len() {
            match self.mode {
                RedactMode::PassThrough => {
                    let prev = if pos == 0 {
                        self.prev_byte
                    } else {
                        Some(bytes[pos - 1])
                    };
                    if let Some((prefix, kind)) = match_secret_prefix(&bytes[pos..], prev) {
                        pos += prefix.len();
                        self.redactions = self.redactions.saturating_add(1);
                        out.push_str(REDACTED_MARKER);
                        self.mode = kind;
                        self.prev_byte = bytes.get(pos.saturating_sub(1)).copied();
                        continue;
                    }
                    if !eof && could_be_secret_prefix(&bytes[pos..], prev) {
                        let hold = bytes.len() - pos;
                        if hold <= PREFIX_HOLDBACK_BYTES {
                            break;
                        }
                    }
                    let ch_len = utf8_char_len_at(bytes, pos);
                    let next = (pos + ch_len).min(bytes.len());
                    if let Ok(seg) = std::str::from_utf8(&bytes[pos..next]) {
                        out.push_str(seg);
                    }
                    self.prev_byte = bytes.get(next.saturating_sub(1)).copied();
                    pos = next;
                }
                RedactMode::Token {
                    mut discarded,
                    require_dot,
                    mut saw_dot,
                } => {
                    let b = bytes[pos];
                    if is_token_byte(b) {
                        if b == b'.' {
                            saw_dot = true;
                        }
                        discarded = discarded.saturating_add(1);
                        pos += 1;
                        let _ = discarded.min(MAX_REDACT_DISCARD_BYTES);
                        self.mode = RedactMode::Token {
                            discarded,
                            require_dot,
                            saw_dot,
                        };
                        self.prev_byte = Some(b);
                    } else {
                        let _ = require_dot;
                        let _ = saw_dot;
                        self.mode = RedactMode::PassThrough;
                    }
                }
                RedactMode::BearerHeader {
                    mut saw_token_byte,
                    mut discarded,
                } => {
                    let b = bytes[pos];
                    if !saw_token_byte && matches!(b, b' ' | b'\t') {
                        pos += 1;
                        discarded = discarded.saturating_add(1);
                        self.mode = RedactMode::BearerHeader {
                            saw_token_byte,
                            discarded,
                        };
                        self.prev_byte = Some(b);
                    } else if is_token_byte(b) {
                        saw_token_byte = true;
                        pos += 1;
                        discarded = discarded.saturating_add(1);
                        let _ = discarded.min(MAX_REDACT_DISCARD_BYTES);
                        self.mode = RedactMode::BearerHeader {
                            saw_token_byte,
                            discarded,
                        };
                        self.prev_byte = Some(b);
                    } else {
                        self.mode = RedactMode::PassThrough;
                    }
                }
                RedactMode::PemBody {
                    mut discarded,
                    saw_end_marker,
                } => {
                    let rest = &bytes[pos..];
                    if !saw_end_marker {
                        if let Some(rel) =
                            find_subslice_ignore_ascii_case(rest, PEM_END_PREFIX.as_bytes())
                        {
                            let step = rel + PEM_END_PREFIX.len();
                            pos += step;
                            discarded = discarded.saturating_add(step);
                            self.mode = RedactMode::PemBody {
                                discarded,
                                saw_end_marker: true,
                            };
                            self.prev_byte = bytes.get(pos.saturating_sub(1)).copied();
                        } else if !eof && rest.len() > PEM_END_PREFIX.len() {
                            let drop_len = rest.len() - PEM_END_PREFIX.len();
                            pos += drop_len;
                            discarded = discarded.saturating_add(drop_len);
                            let _ = discarded.min(MAX_REDACT_DISCARD_BYTES);
                            self.mode = RedactMode::PemBody {
                                discarded,
                                saw_end_marker: false,
                            };
                            self.prev_byte = bytes.get(pos.saturating_sub(1)).copied();
                            break;
                        } else if eof {
                            pos = bytes.len();
                            self.mode = RedactMode::PassThrough;
                        } else {
                            break;
                        }
                    } else if let Some(rel) = find_subslice(rest, b"-----") {
                        let step = rel + 5;
                        pos += step;
                        self.prev_byte = bytes.get(pos.saturating_sub(1)).copied();
                        self.mode = RedactMode::PassThrough;
                    } else if !eof && rest.len() > 5 {
                        let drop_len = rest.len() - 5;
                        pos += drop_len;
                        discarded = discarded.saturating_add(drop_len);
                        let _ = discarded.min(MAX_REDACT_DISCARD_BYTES);
                        self.mode = RedactMode::PemBody {
                            discarded,
                            saw_end_marker: true,
                        };
                        self.prev_byte = bytes.get(pos.saturating_sub(1)).copied();
                        break;
                    } else if eof {
                        pos = bytes.len();
                        self.mode = RedactMode::PassThrough;
                    } else {
                        break;
                    }
                }
            }
        }

        if pos < bytes.len() && !eof {
            let rem = String::from_utf8_lossy(&bytes[pos..]).into_owned();
            *self.pending = rem;
        }
        out
    }
}

fn find_subslice_ignore_ascii_case(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|w| w.eq_ignore_ascii_case(needle))
}

fn match_secret_prefix(slice: &[u8], prev: Option<u8>) -> Option<(&'static str, RedactMode)> {
    let pem_b = PEM_BEGIN_PREFIX.as_bytes();
    if slice.len() >= pem_b.len() && slice[..pem_b.len()].eq_ignore_ascii_case(pem_b) {
        return Some((
            PEM_BEGIN_PREFIX,
            RedactMode::PemBody {
                discarded: 0,
                saw_end_marker: false,
            },
        ));
    }
    for prefix in BEARER_PREFIXES {
        let bearer_b = prefix.as_bytes();
        if slice.len() >= bearer_b.len()
            && slice[..bearer_b.len()].eq_ignore_ascii_case(bearer_b)
            && has_left_boundary(prev, bearer_b)
        {
            return Some((
                prefix,
                RedactMode::BearerHeader {
                    saw_token_byte: false,
                    discarded: 0,
                },
            ));
        }
    }
    for prefix in CASE_INSENSITIVE_TOKEN_PREFIXES {
        let pb = prefix.as_bytes();
        if slice.len() >= pb.len() && slice[..pb.len()].eq_ignore_ascii_case(pb) {
            return Some((
                prefix,
                RedactMode::Token {
                    discarded: 0,
                    require_dot: false,
                    saw_dot: false,
                },
            ));
        }
    }
    for prefix in TOKEN_PREFIXES {
        let pb = prefix.as_bytes();
        if slice.starts_with(pb) && has_left_boundary(prev, pb) {
            let is_jwt = *prefix == "eyJ";
            if is_jwt {
                let after = &slice[pb.len()..];
                if after.is_empty() || !is_token_byte(after[0]) {
                    continue;
                }
            }
            return Some((
                prefix,
                RedactMode::Token {
                    discarded: 0,
                    require_dot: is_jwt,
                    saw_dot: false,
                },
            ));
        }
    }
    None
}

fn could_be_secret_prefix(slice: &[u8], prev: Option<u8>) -> bool {
    if slice.is_empty() {
        return false;
    }
    let pem_b = PEM_BEGIN_PREFIX.as_bytes();
    if slice.len() <= pem_b.len() && pem_b[..slice.len()].eq_ignore_ascii_case(slice) {
        return true;
    }
    for prefix in BEARER_PREFIXES {
        let bearer_b = prefix.as_bytes();
        if slice.len() <= bearer_b.len()
            && bearer_b[..slice.len()].eq_ignore_ascii_case(slice)
            && has_left_boundary(prev, bearer_b)
        {
            return true;
        }
    }
    for prefix in CASE_INSENSITIVE_TOKEN_PREFIXES {
        let pb = prefix.as_bytes();
        if slice.len() <= pb.len() && pb[..slice.len()].eq_ignore_ascii_case(slice) {
            return true;
        }
    }
    for prefix in TOKEN_PREFIXES {
        let pb = prefix.as_bytes();
        if pb.starts_with(slice) && has_left_boundary(prev, pb) {
            return true;
        }
    }
    false
}

fn has_left_boundary(prev: Option<u8>, matched: &[u8]) -> bool {
    let Some(prev) = prev else {
        return true;
    };
    if matched == b"hf_" {
        return !prev.is_ascii_alphanumeric() && prev != b'_';
    }
    match matched.first() {
        Some(first) if first.is_ascii_alphanumeric() => !prev.is_ascii_alphanumeric(),
        _ => true,
    }
}

fn is_token_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'/' | b'+' | b'=')
}

fn utf8_char_len_at(bytes: &[u8], pos: usize) -> usize {
    let b = bytes[pos];
    if b < 0x80 {
        1
    } else if b & 0xE0 == 0xC0 {
        2
    } else if b & 0xF0 == 0xE0 {
        3
    } else if b & 0xF8 == 0xF0 {
        4
    } else {
        1
    }
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn strip_ansi_and_invisible(input: &str) -> Zeroizing<String> {
    let mut out = Zeroizing::new(String::with_capacity(input.len()));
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
        if is_invisible_or_control(c) {
            continue;
        }
        out.push(c);
    }
    out
}

fn decode_variants(input: &str) -> Vec<Zeroizing<String>> {
    let mut out = Vec::new();
    if input
        .chars()
        .any(|c| c == '\x1b' || is_invisible_or_control(c))
    {
        out.push(strip_ansi_and_invisible(input));
    }
    if input.contains('%') {
        let first = Zeroizing::new(decode_url_percent(input));
        if first.contains('%') && first.as_str() != input {
            let second = Zeroizing::new(decode_url_percent(&first));
            out.push(second);
        }
        out.push(first);
    }
    if input.contains("\\u") {
        out.push(Zeroizing::new(decode_json_unicode(input)));
    }
    if let Some(hex_decoded) = try_decode_hex_runs(input) {
        out.push(Zeroizing::new(hex_decoded));
    }
    for b64 in try_decode_base64_tokens(input) {
        out.push(Zeroizing::new(b64));
    }
    out
}

fn decode_url_percent(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2]))
        {
            out.push((hi << 4) | lo);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn decode_json_unicode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' && chars.peek() == Some(&'u') {
            let mut look = chars.clone();
            let _ = look.next();
            if look.peek() == Some(&'{') {
                let _ = look.next();
                let mut hex = String::new();
                let mut closed = false;
                for c in look.by_ref() {
                    if c == '}' {
                        closed = true;
                        break;
                    }
                    if !c.is_ascii_hexdigit() || hex.len() >= 6 {
                        break;
                    }
                    hex.push(c);
                }
                if closed
                    && !hex.is_empty()
                    && let Ok(code) = u32::from_str_radix(&hex, 16)
                    && let Some(decoded) = char::from_u32(code)
                {
                    chars = look;
                    if !is_invisible_or_control(decoded) {
                        out.push(decoded);
                    }
                    continue;
                }
            } else {
                let mut hex = String::with_capacity(4);
                let mut valid = true;
                for _ in 0..4 {
                    match look.next() {
                        Some(c) if c.is_ascii_hexdigit() => hex.push(c),
                        _ => {
                            valid = false;
                            break;
                        }
                    }
                }
                if valid
                    && let Ok(code) = u32::from_str_radix(&hex, 16)
                    && let Some(decoded) = char::from_u32(code)
                {
                    chars = look;
                    if !is_invisible_or_control(decoded) {
                        out.push(decoded);
                    }
                    continue;
                }
            }
        }
        out.push(ch);
    }
    out
}

fn try_decode_hex_runs(input: &str) -> Option<String> {
    let mut found = false;
    let mut out = Vec::new();
    for token in input.split(|c: char| !c.is_ascii_hexdigit()) {
        if token.len() >= 16 && token.len() % 2 == 0 {
            let mut buf = Vec::with_capacity(token.len() / 2);
            let b = token.as_bytes();
            let mut i = 0;
            while i + 1 < b.len() {
                if let (Some(hi), Some(lo)) = (hex_val(b[i]), hex_val(b[i + 1])) {
                    buf.push((hi << 4) | lo);
                }
                i += 2;
            }
            if let Ok(s) = std::str::from_utf8(&buf) {
                found = true;
                out.push(s.to_owned());
            }
        }
    }
    if found { Some(out.join(" ")) } else { None }
}

fn try_decode_base64_tokens(input: &str) -> Vec<String> {
    let mut results = Vec::new();
    for token in input
        .split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '-' | '_' | '=')))
    {
        if token.len() >= 16
            && let Some(decoded) = decode_base64(token)
            && let Ok(text) = String::from_utf8(decoded)
        {
            results.push(text);
        }
    }
    results
}

fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let clean = input.trim_end_matches('=');
    if clean.len() % 4 == 1 {
        return None;
    }
    let mut buf = 0u32;
    let mut bits = 0u8;
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    for byte in clean.bytes() {
        let val = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        };
        buf = (buf << 6) | u32::from(val);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    Some(out)
}

const fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_split_token_prefix_across_chunks() {
        let mut r = StreamingTokenRedactor::new();
        let mut out = String::new();
        out.push_str(&r.push_str("key=sk-"));
        out.push_str(&r.push_str("ant-"));
        out.push_str(&r.push_str("api03-SECRETVALUE123456 next"));
        out.push_str(&r.finish());
        assert_eq!(out, "key=[REDACTED:SRX] next");
        assert_eq!(r.redaction_count(), 1);
    }

    #[test]
    fn redacts_split_bearer_and_pem_blocks() {
        let mut r = StreamingTokenRedactor::new();
        let mut out = String::new();
        out.push_str(&r.push_str("Auth: Bea"));
        out.push_str(&r.push_str("rer tok_abc123\n-----BEG"));
        out.push_str(&r.push_str("IN PRIVATE KEY-----\nMIIE"));
        out.push_str(&r.push_str("secretbody\n-----END PRIVATE KEY-----\ndone"));
        out.push_str(&r.finish());
        assert_eq!(out, "Auth: [REDACTED:SRX]\n[REDACTED:SRX]\ndone");
        assert_eq!(r.redaction_count(), 2);
    }

    #[test]
    fn safe_text_flushes_immediately_and_word_prefixes_do_not_false_trigger() {
        let mut r = StreamingTokenRedactor::new();
        assert_eq!(r.push_str("hello task_id "), "hello task_id ");
        assert_eq!(r.push_str("world"), "world");
        assert_eq!(r.finish(), "");
        assert_eq!(r.redaction_count(), 0);
    }

    #[test]
    fn streaming_scrubber_catches_split_secret() {
        let mut scrubber = StreamingSecretScrubber::new();
        let part_a = "tok=gh";
        let part_b = "p_123456789012345678901234567890123456";
        assert_eq!(scrubber.push_chunk(part_a.as_bytes()), ScrubStatus::Clean);
        assert!(matches!(
            scrubber.push_chunk(part_b.as_bytes()),
            ScrubStatus::SecretFound { .. }
        ));
    }

    #[test]
    fn streaming_redactor_and_scrubber_catch_case_insensitive_embedded_and_escaped_srx_keys() {
        for sample in [
            "prefixsrx-rk1-secret tail",
            "fooSRX-PQC-SK1:abc123 tail",
            "barSrx-Pqc-Wrap1:xyz789 tail",
        ] {
            let mut r = StreamingTokenRedactor::new();
            let mut out = r.push_str(sample);
            out.push_str(&r.finish());
            assert!(
                out.contains("[REDACTED:SRX]"),
                "expected redaction for {sample}, got {out}"
            );
            let lower = out.to_ascii_lowercase();
            assert!(
                !lower.contains("srx-rk1-")
                    && !lower.contains("srx-pqc-sk1:")
                    && !lower.contains("srx-pqc-wrap1:"),
                "leaked key prefix in {out}"
            );
            assert_eq!(r.redaction_count(), 1);
        }

        let mut split = StreamingTokenRedactor::new();
        let mut out = String::new();
        out.push_str(&split.push_str("foo"));
        out.push_str(&split.push_str("sRx-"));
        out.push_str(&split.push_str("pQc-Sk1:"));
        out.push_str(&split.push_str("secret end"));
        out.push_str(&split.finish());
        assert_eq!(out, "foo[REDACTED:SRX] end");
        assert_eq!(split.redaction_count(), 1);

        for escaped in [
            r"S\u200bRX-RK1-secret",
            r"S\u{200b}RX-PQC-SK1:abc123",
            r"s\u{3164}rx-pqc-wrap1:xyz789",
        ] {
            let mut scrubber = StreamingSecretScrubber::new();
            assert!(
                matches!(
                    scrubber.push_chunk(escaped.as_bytes()),
                    ScrubStatus::SecretFound { .. }
                ),
                "expected escaped secret detection for {escaped}"
            );
        }
    }

    #[test]
    fn stream_redactor_scrubs_split_lowercase_pem_mixed_bearer_and_srx_secret() {
        for (sample, leaked) in [
            (
                "pre -----begin private key-----\nm34streampem\n-----end private key----- post",
                "m34streampem",
            ),
            ("hdr BeArEr m34streambearer end", "m34streambearer"),
            ("val srx-secret:m34streamsrx end", "m34streamsrx"),
        ] {
            for step in [1usize, 3usize] {
                let mut redactor = StreamingTokenRedactor::new();
                let mut out = String::new();
                let bytes = sample.as_bytes();
                for chunk in bytes.chunks(step) {
                    out.push_str(&redactor.push_str(std::str::from_utf8(chunk).unwrap_or("")));
                }
                out.push_str(&redactor.finish());
                assert!(
                    out.contains(REDACTED_MARKER),
                    "missing redaction marker for step={step} sample={sample:?}: {out:?}"
                );
                assert!(
                    !out.contains(leaked),
                    "leaked {leaked} for step={step}: {out:?}"
                );
            }
        }
    }
}
