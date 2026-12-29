#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Out-of-process `srx-telemetry` CLI helper (`ADR-0035`, `FF-115`).
//!
//! Verifies opt-in `OTLP` (`semconv-genai-dev`) export defaults, endpoint hardening,
//! secret scrubbing, and scrubbed `SARIF 2.1.0` output without phone-home egress.

use serde_json::{Value, json};
use srx_proto::{AdeSpanEvent, SessionId, SpanBucket};
use srx_telemetry::{
    OtlpExportConfig, SarifFinding, SarifSeverity, TelemetryError, build_sarif_log,
    export_otlp_batch, validate_otlp_endpoint,
};
use std::process::ExitCode;

fn run_otlp_check() -> Result<Value, String> {
    let fake_secret = format!("{}{}", "sk-", "proj-1234567890abcdefghij1234567890");
    let span = AdeSpanEvent {
        trace_id: [0x11u8; 16],
        span_id: 1u64.to_le_bytes(),
        parent_span_id: None,
        change_id: None,
        session_id: SessionId([0x22u8; 16]),
        bucket: SpanBucket::Llm,
        operation: "chat".to_owned(),
        start_unix_ns: 1_700_000_000_000_000_000,
        end_unix_ns: 1_700_000_000_050_000_000,
        status_ok: true,
        dropped_spans_total: 0,
        attrs: vec![
            ("provider_name".to_owned(), "local".to_owned()),
            ("request_model".to_owned(), "qwen".to_owned()),
            ("note".to_owned(), format!("tok={fake_secret}")),
        ],
    };

    if !matches!(
        export_otlp_batch(&OtlpExportConfig::default(), std::slice::from_ref(&span)),
        Err(TelemetryError::OptInRequired)
    ) {
        return Err("default OTLP export did not fail closed with OptInRequired".to_owned());
    }

    if validate_otlp_endpoint("http://user@127.0.0.1:4318/v1/traces").is_ok() {
        return Err("OTLP endpoint with userinfo was not rejected".to_owned());
    }

    let cfg = OtlpExportConfig {
        enabled: true,
        endpoint: Some("http://127.0.0.1:4318/v1/traces".to_owned()),
        include_prompt_text: false,
    };
    let batch = export_otlp_batch(&cfg, &[span]).map_err(|e| e.to_string())?;
    let has_spans = batch["resourceSpans"]
        .as_array()
        .is_some_and(|arr| !arr.is_empty());
    if !has_spans {
        return Err("OTLP batch missing resourceSpans".to_owned());
    }
    let batch_text = batch.to_string();
    if !batch_text.contains("gen_ai.operation.name") || !batch_text.contains("gen_ai.provider.name")
    {
        return Err("OTLP batch missing semconv-genai-dev attributes".to_owned());
    }
    if batch_text.contains(&fake_secret) {
        return Err("OTLP batch leaked fake secret".to_owned());
    }

    let sarif = build_sarif_log(
        "srx-telemetry",
        &[SarifFinding {
            rule_id: "SRX-TEL-001".to_owned(),
            message: format!("diag tok={fake_secret}"),
            relative_path: "src/lib.rs".to_owned(),
            start_line: 1,
            start_column: 1,
            severity: SarifSeverity::Note,
        }],
    )
    .map_err(|e| e.to_string())?;
    let sarif_version = sarif["version"].as_str().unwrap_or("");
    if sarif_version != "2.1.0" {
        return Err(format!("unexpected SARIF version '{sarif_version}'"));
    }
    if sarif.to_string().contains(&fake_secret) {
        return Err("SARIF log leaked fake secret".to_owned());
    }

    Ok(json!({
        "status": "ok",
        "semconv": "semconv-genai-dev",
        "opt_in_enforced": true,
        "endpoint_hardened": true,
        "scrubbed": true,
        "sarif_version": sarif_version,
    }))
}

fn print_help() {
    println!("srx-telemetry {}", env!("CARGO_PKG_VERSION"));
    println!("USAGE:");
    println!("  srx-telemetry otlp-check [--json]");
    println!("  srx-telemetry --self-test [--json]");
    println!("  srx-telemetry --help");
    println!("  srx-telemetry --version");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    match refs.as_slice() {
        ["--help"] | ["-h"] => {
            print_help();
            ExitCode::SUCCESS
        }
        ["--version"] | ["-V"] => {
            println!("srx-telemetry {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        ["otlp-check"] | ["--self-test"] => match run_otlp_check() {
            Ok(_) => {
                println!(
                    "srx-telemetry otlp-check OK: semconv=semconv-genai-dev opt_in_enforced=true endpoint_hardened=true scrubbed=true"
                );
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        ["otlp-check", "--json"]
        | ["--json", "otlp-check"]
        | ["--self-test", "--json"]
        | ["--json", "--self-test"] => match run_otlp_check() {
            Ok(val) => {
                println!("{val}");
                ExitCode::SUCCESS
            }
            Err(err) => {
                println!("{}", json!({ "status": "fail", "error": err }));
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("error: invalid arguments");
            print_help();
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn otlp_check_enforces_opt_in_semconv_and_scrubbing() -> Result<(), String> {
        let val = run_otlp_check()?;
        assert_eq!(val["status"], "ok");
        assert_eq!(val["semconv"], "semconv-genai-dev");
        assert_eq!(val["opt_in_enforced"], true);
        assert_eq!(val["endpoint_hardened"], true);
        assert_eq!(val["scrubbed"], true);
        assert_eq!(val["sarif_version"], "2.1.0");
        Ok(())
    }
}
