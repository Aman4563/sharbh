//! Scrubbed `OTLP` error skeleton intake for `RFC-C2` runtime twins (`design/twin.md`).

use crate::error::TelemetryError;
use crate::otlp::map_span_to_otlp_json;
use crate::scrub::scrub_span_event;
use serde_json::{Value, json};
use srx_policy::LinearSecretMatcher;
use srx_proto::{AdeSpanEvent, is_invisible_or_control};

/// Hard ceiling for one distilled scrubbed `OTLP` error skeleton (`4 KiB`).
pub const MAX_TWIN_SKELETON_BYTES: usize = 4 * 1024;

/// Attribute keys dropped unconditionally during skeleton intake (raw dumps, headers, bodies).
const FORBIDDEN_SKELETON_KEYS: &[&str] = &[
    "authorization",
    "proxyauthorization",
    "cookie",
    "setcookie",
    "xapikey",
    "xauthtoken",
    "httprequestbody",
    "httpresponsebody",
    "dbstatementraw",
    "heapdump",
    "coredump",
    "rawdump",
    "dbdump",
    "envdump",
];

/// Distilled, policy-scrubbed `OTLP` skeleton ready for `CAS` pinning (`owner_kind = "runtime_twin"`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScrubbedOtlpSkeleton {
    pub trace_id: String,
    pub span_count: usize,
    pub redaction_count: usize,
    pub otlp_json: String,
    pub blake3_digest: [u8; 32],
}

fn key_alnum(raw: &str) -> String {
    raw.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn is_forbidden_dump_key(key: &str) -> bool {
    let alnum = key_alnum(key);
    FORBIDDEN_SKELETON_KEYS.contains(&alnum.as_str())
        || alnum.contains("heapdump")
        || alnum.contains("coredump")
}

fn hex_16(bytes: &[u8; 16]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(32);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Scrubs an `OTLP` span batch into a deterministic `<= 4 KiB` skeleton with `BLAKE3` digest.
///
/// Always drops prompt text, stamps `srx.policy_applied = "true"`, rejects raw heap/core/DB dumps
/// outright, strips sensitive headers and bodies, re-scans serialized output with
/// [`LinearSecretMatcher`], and fails closed on residual secrets or invisible/BiDi characters.
pub fn ingest_otlp_error_skeleton(
    spans: &[AdeSpanEvent],
) -> Result<ScrubbedOtlpSkeleton, TelemetryError> {
    if spans.is_empty() {
        return Err(TelemetryError::InvalidConfig(
            "OTLP skeleton span batch must not be empty".to_owned(),
        ));
    }
    let trace_id = hex_16(&spans[0].trace_id);
    let mut mapped_spans: Vec<Value> = Vec::with_capacity(spans.len());
    let mut total_redactions = 0usize;

    for span in spans {
        let mut filtered_attrs = Vec::with_capacity(span.attrs.len());
        for (k, v) in &span.attrs {
            let alnum = key_alnum(k);
            if matches!(alnum.as_str(), "heapdump" | "coredump" | "rawdump" | "dbdump") {
                return Err(TelemetryError::InvalidConfig(format!(
                    "raw dump attribute '{k}' is forbidden in runtime twin skeletons"
                )));
            }
            if is_forbidden_dump_key(k) {
                total_redactions += 1;
                continue;
            }
            filtered_attrs.push((k.clone(), v.clone()));
        }
        let filtered = AdeSpanEvent {
            attrs: filtered_attrs,
            ..span.clone()
        };
        let (_clean, hits) = scrub_span_event(&filtered, false, true);
        total_redactions += hits;
        mapped_spans.push(map_span_to_otlp_json(&filtered, false, true));
    }

    let payload = json!({
        "trace_id": trace_id,
        "spans": mapped_spans,
    });
    let otlp_json = serde_json::to_string(&payload)
        .map_err(|e| TelemetryError::Serialization(format!("serialize OTLP skeleton: {e}")))?;

    if otlp_json.len() > MAX_TWIN_SKELETON_BYTES {
        return Err(TelemetryError::InvalidConfig(format!(
            "scrubbed OTLP skeleton ({} bytes) exceeds {MAX_TWIN_SKELETON_BYTES} bytes",
            otlp_json.len()
        )));
    }
    if otlp_json.chars().any(is_invisible_or_control) {
        return Err(TelemetryError::InvalidConfig(
            "scrubbed OTLP skeleton contains forbidden control or invisible characters".to_owned(),
        ));
    }
    let matcher = LinearSecretMatcher::new();
    if !matcher.find_matches(otlp_json.as_bytes()).is_empty() {
        return Err(TelemetryError::InvalidConfig(
            "scrubbed OTLP skeleton still contains secret material".to_owned(),
        ));
    }

    let blake3_digest = *blake3::hash(otlp_json.as_bytes()).as_bytes();
    Ok(ScrubbedOtlpSkeleton {
        trace_id,
        span_count: spans.len(),
        redaction_count: total_redactions,
        otlp_json,
        blake3_digest,
    })
}
