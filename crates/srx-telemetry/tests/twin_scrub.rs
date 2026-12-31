//! Scrubbing and `4 KiB` ceiling tests for `srx_telemetry::twin` (`RFC-C2`).

use srx_proto::{AdeSpanEvent, SessionId, SpanBucket};
use srx_telemetry::{MAX_TWIN_SKELETON_BYTES, ingest_otlp_error_skeleton};

fn sample_span(attrs: Vec<(String, String)>) -> AdeSpanEvent {
    AdeSpanEvent {
        trace_id: [0xabu8; 16],
        span_id: [0xcdu8; 8],
        parent_span_id: None,
        change_id: None,
        session_id: SessionId([1u8; 16]),
        bucket: SpanBucket::LocalTool,
        operation: "http.request".to_owned(),
        start_unix_ns: 1_000,
        end_unix_ns: 43_000_000,
        status_ok: false,
        dropped_spans_total: 0,
        attrs,
    }
}

#[test]
fn skeleton_scrubs_secrets_drops_headers_and_stamps_policy() -> Result<(), Box<dyn std::error::Error>> {
    let span = sample_span(vec![
        ("authorization".to_owned(), "Bearer secret-token-value".to_owned()),
        ("cookie".to_owned(), "sid=abc".to_owned()),
        ("http.request.body".to_owned(), "{\"password\":\"123\"}".to_owned()),
        ("error_type".to_owned(), "Timeout".to_owned()),
        ("note".to_owned(), "leaked sk-1234567890abcdefghijklmnop".to_owned()),
    ]);
    let s1 = ingest_otlp_error_skeleton(std::slice::from_ref(&span))?;
    let s2 = ingest_otlp_error_skeleton(&[span])?;
    assert_eq!(s1.blake3_digest, s2.blake3_digest);
    assert!(s1.otlp_json.len() <= MAX_TWIN_SKELETON_BYTES);
    assert!(!s1.otlp_json.contains("secret-token-value"));
    assert!(!s1.otlp_json.contains("sid=abc"));
    assert!(!s1.otlp_json.contains("password"));
    assert!(!s1.otlp_json.contains("sk-1234567890abcdefghijklmnop"));
    assert!(s1.otlp_json.contains("srx.policy_applied"));
    assert!(s1.otlp_json.contains("Timeout"));
    Ok(())
}

#[test]
fn skeleton_rejects_raw_dump_empty_and_oversize_batches() {
    assert!(ingest_otlp_error_skeleton(&[]).is_err());

    let dump_span = sample_span(vec![("heap_dump".to_owned(), "ELF...".to_owned())]);
    assert!(ingest_otlp_error_skeleton(&[dump_span]).is_err());

    let mut big_attrs = Vec::new();
    for i in 0..20 {
        big_attrs.push((format!("k{i}"), "x".repeat(400)));
    }
    let big_span = sample_span(big_attrs);
    assert!(ingest_otlp_error_skeleton(&[big_span]).is_err());
}
