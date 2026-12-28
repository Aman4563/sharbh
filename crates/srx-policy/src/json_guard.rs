#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Shared depth-capped duplicate-key-rejecting JSON parser and Unicode scanner (`SRX-ASSURE-01`, `06`).

use serde::de::{self, DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};
use std::fmt;

/// Maximum JSON nesting depth accepted by [`parse_json_no_duplicate_keys`].
pub const MAX_JSON_DEPTH: usize = 64;
/// Maximum total JSON values (nodes) accepted by [`parse_json_no_duplicate_keys`].
pub const MAX_JSON_TOTAL_NODES: usize = 65_536;

/// Controls whether ZWNJ (`U+200C`), ZWJ (`U+200D`), and VS-16 (`U+FE0F`) are allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnicodeScanMode {
    /// Reject all invisible format characters, BiDi overrides, Tags, and Variation Selectors.
    StrictIdentifier,
    /// Allow `U+200C` (ZWNJ), `U+200D` (ZWJ), and `U+FE0F` (VS-16) for Indic, Persian, and emoji text.
    ContentText,
}

const fn is_variation_selector(c: char) -> bool {
    matches!(
        c,
        '\u{180B}'..='\u{180D}' | '\u{180F}' | '\u{FE00}'..='\u{FE0F}' | '\u{E0100}'..='\u{E01EF}'
    )
}

/// Returns `true` if `s` contains any Unicode code point disallowed under `mode`.
pub fn has_forbidden_unicode(s: &str, mode: UnicodeScanMode) -> bool {
    s.chars().any(|c| match mode {
        UnicodeScanMode::StrictIdentifier => {
            c.is_control() || crate::is_invisible_format(c) || is_variation_selector(c)
        }
        UnicodeScanMode::ContentText => {
            if matches!(c, '\n' | '\r' | '\t' | '\u{200C}' | '\u{200D}' | '\u{FE0F}') {
                false
            } else {
                c.is_control() || crate::is_invisible_format(c) || is_variation_selector(c)
            }
        }
    })
}

fn sanitize_key_for_error(key: &str) -> String {
    key.chars()
        .filter(|&c| !c.is_control() && !crate::is_invisible_format(c) && !is_variation_selector(c))
        .take(64)
        .collect()
}

struct StrictValueSeed<'a> {
    depth: usize,
    max_depth: usize,
    nodes: &'a mut usize,
}

impl<'de> DeserializeSeed<'de> for StrictValueSeed<'_> {
    type Value = Value;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: Deserializer<'de>,
    {
        if self.depth > self.max_depth {
            return Err(de::Error::custom(format!(
                "json nesting depth exceeds limit {}",
                self.max_depth
            )));
        }
        *self.nodes = self.nodes.saturating_add(1);
        if *self.nodes > MAX_JSON_TOTAL_NODES {
            return Err(de::Error::custom(format!(
                "json node count exceeds limit {MAX_JSON_TOTAL_NODES}"
            )));
        }
        deserializer.deserialize_any(StrictValueVisitor {
            depth: self.depth,
            max_depth: self.max_depth,
            nodes: self.nodes,
        })
    }
}

struct StrictValueVisitor<'a> {
    depth: usize,
    max_depth: usize,
    nodes: &'a mut usize,
}

impl<'de> Visitor<'de> for StrictValueVisitor<'_> {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("any valid JSON value without duplicate object keys")
    }

    fn visit_bool<E>(self, v: bool) -> Result<Self::Value, E> {
        Ok(Value::Bool(v))
    }

    fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E> {
        Ok(Value::Number(Number::from(v)))
    }

    fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E> {
        Ok(Value::Number(Number::from(v)))
    }

    fn visit_f64<E>(self, v: f64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Number::from_f64(v)
            .map(Value::Number)
            .ok_or_else(|| de::Error::custom("non-finite JSON number rejected"))
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E> {
        Ok(Value::String(v.to_owned()))
    }

    fn visit_string<E>(self, v: String) -> Result<Self::Value, E> {
        Ok(Value::String(v))
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(Value::Null)
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let next_depth = self.depth.saturating_add(1);
        if next_depth > self.max_depth {
            return Err(de::Error::custom(format!(
                "json nesting depth exceeds limit {}",
                self.max_depth
            )));
        }
        let mut out = Vec::new();
        while let Some(elem) = seq.next_element_seed(StrictValueSeed {
            depth: next_depth,
            max_depth: self.max_depth,
            nodes: self.nodes,
        })? {
            out.push(elem);
        }
        Ok(Value::Array(out))
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let next_depth = self.depth.saturating_add(1);
        if next_depth > self.max_depth {
            return Err(de::Error::custom(format!(
                "json nesting depth exceeds limit {}",
                self.max_depth
            )));
        }
        let mut out = Map::new();
        while let Some(key) = map.next_key::<String>()? {
            if out.contains_key(&key) {
                return Err(de::Error::custom(format!(
                    "duplicate JSON key '{}'",
                    sanitize_key_for_error(&key)
                )));
            }
            let val = map.next_value_seed(StrictValueSeed {
                depth: next_depth,
                max_depth: self.max_depth,
                nodes: self.nodes,
            })?;
            out.insert(key, val);
        }
        Ok(Value::Object(out))
    }
}

/// Parses raw UTF-8 JSON bytes while rejecting duplicate keys at every nesting level and enforcing `max_depth`.
pub fn parse_json_no_duplicate_keys(raw: &[u8], max_depth: usize) -> Result<Value, String> {
    if raw.is_empty() {
        return Err("empty JSON payload".to_owned());
    }
    let effective_depth = max_depth.min(MAX_JSON_DEPTH);
    let mut nodes = 0usize;
    let mut de = serde_json::Deserializer::from_slice(raw);
    let value = StrictValueSeed {
        depth: 0,
        max_depth: effective_depth,
        nodes: &mut nodes,
    }
    .deserialize(&mut de)
    .map_err(|e| e.to_string())?;
    de.end().map_err(|e| e.to_string())?;
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_guard_rejects_nested_dup_and_deep_obj() {
        assert!(parse_json_no_duplicate_keys(br#"{"a":1,"a":2}"#, MAX_JSON_DEPTH).is_err());
        assert!(
            parse_json_no_duplicate_keys(br#"{"outer":[{"x":1,"x":2}]}"#, MAX_JSON_DEPTH).is_err()
        );
        let deep_65 = format!("{}{}", "[".repeat(65), "]".repeat(65));
        assert!(parse_json_no_duplicate_keys(deep_65.as_bytes(), MAX_JSON_DEPTH).is_err());
        let ok_64 = format!("{}{}", "[".repeat(64), "]".repeat(64));
        assert!(parse_json_no_duplicate_keys(ok_64.as_bytes(), MAX_JSON_DEPTH).is_ok());

        let escaped = br#"{"k":"\u202Eevil"}"#;
        let parsed = parse_json_no_duplicate_keys(escaped, MAX_JSON_DEPTH)
            .unwrap_or_else(|e| panic!("parse failed: {e}"));
        let s = parsed["k"].as_str().unwrap_or("");
        assert!(has_forbidden_unicode(s, UnicodeScanMode::StrictIdentifier));
        assert!(has_forbidden_unicode(s, UnicodeScanMode::ContentText));
        assert!(!has_forbidden_unicode(
            "a\u{200D}b\u{FE0F}",
            UnicodeScanMode::ContentText
        ));
        assert!(has_forbidden_unicode(
            "a\u{200D}b",
            UnicodeScanMode::StrictIdentifier
        ));
        assert!(has_forbidden_unicode(
            "a\u{FE0F}b",
            UnicodeScanMode::StrictIdentifier
        ));
    }

    #[test]
    fn json_guard_enforces_control_chars_node_budget_depth_cap_and_error_sanitization() {
        for bad in ["\0", "\x1b", "\u{009B}", "\u{180B}"] {
            assert!(has_forbidden_unicode(
                bad,
                UnicodeScanMode::StrictIdentifier
            ));
            assert!(has_forbidden_unicode(bad, UnicodeScanMode::ContentText));
        }
        for ws_ctrl in ["\n", "\r", "\t"] {
            assert!(has_forbidden_unicode(
                ws_ctrl,
                UnicodeScanMode::StrictIdentifier
            ));
            assert!(!has_forbidden_unicode(
                ws_ctrl,
                UnicodeScanMode::ContentText
            ));
        }

        // Caller-supplied max_depth > MAX_JSON_DEPTH is clamped.
        let deep_65 = format!("{}{}", "[".repeat(65), "]".repeat(65));
        assert!(parse_json_no_duplicate_keys(deep_65.as_bytes(), 10_000).is_err());

        // Node count budget enforced.
        let mut too_many = String::from("[");
        for i in 0..=MAX_JSON_TOTAL_NODES {
            if i > 0 {
                too_many.push(',');
            }
            too_many.push('0');
        }
        too_many.push(']');
        assert!(parse_json_no_duplicate_keys(too_many.as_bytes(), MAX_JSON_DEPTH).is_err());

        // Duplicate-key errors strip ANSI/BiDi sequences.
        let dup_err = parse_json_no_duplicate_keys(
            br#"{"a\u001b\u202Eb":1,"a\u001b\u202Eb":2}"#,
            MAX_JSON_DEPTH,
        )
        .err()
        .unwrap_or_default();
        assert!(dup_err.contains("duplicate JSON key 'ab'"));
        assert!(!dup_err.contains('\x1b'));
        assert!(!dup_err.contains('\u{202E}'));
    }
}
