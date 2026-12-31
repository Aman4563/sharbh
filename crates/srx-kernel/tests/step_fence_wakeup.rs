#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Tier 1 external tests for Step Fence, wakeup predicates, env manifests, and context receipts (`ADR-0044`).

use srx_kernel::{
    CONTEXT_RECEIPT_EXT_JCS_KEY, CONTEXT_RECEIPT_EXT_SCHEMA_VER, ContextReceiptExtV1,
    MAX_CONTEXT_RECEIPT_EXT_JCS_BYTES, SilentCheckPredicate, TasksManifest, WorkspaceTrustStore,
    compute_step_fence_blake3, validate_env_ready_path,
};

#[test]
fn step_fence_blake3_is_deterministic_and_sensitive() {
    let tid = [0x42u8; 16];
    let d1 = compute_step_fence_blake3(&tid, 1, Some("build"), "Running");
    let d2 = compute_step_fence_blake3(&tid, 1, Some("build"), "Running");
    let d3 = compute_step_fence_blake3(&tid, 2, Some("build"), "Running");
    let d4 = compute_step_fence_blake3(&tid, 1, Some("test"), "Running");
    assert_eq!(d1, d2);
    assert_ne!(d1, d3);
    assert_ne!(d1, d4);
}

#[test]
fn silent_check_predicate_and_env_manifest_validation() {
    let pred = SilentCheckPredicate::TaskStateIn {
        task_id_hex: "aa".repeat(16),
        states: vec!["Completed".to_owned()],
    };
    assert_eq!(pred.trigger_kind(), "task_state");
    let json = serde_json::to_string(&pred).unwrap_or_else(|e| panic!("encode pred: {e}"));
    let back: SilentCheckPredicate =
        serde_json::from_str(&json).unwrap_or_else(|e| panic!("decode pred: {e}"));
    assert_eq!(back, pred);

    assert!(validate_env_ready_path("/healthz").is_ok());
    assert!(validate_env_ready_path("healthz").is_err());
    assert!(validate_env_ready_path("/a/../b").is_err());

    let toml = r#"
version = 1

[env.api]
command = "cargo"
args = ["run", "-p", "api"]
port_count = 2
ready_path = "/health"
ttl_secs = 600
env_allowlist = ["APP_ENV"]
"#;
    let manifest = TasksManifest::from_toml(toml).unwrap_or_else(|e| panic!("parse tasks: {e}"));
    assert!(manifest.env.contains_key("api"));

    let mut trust = WorkspaceTrustStore::default();
    let d = [0x55u8; 32];
    assert!(!trust.is_env_approved("ws-1", "api", &d));
    trust.approve_env("ws-1", "api", d);
    assert!(trust.is_env_approved("ws-1", "api", &d));
    assert!(!trust.is_env_approved("ws-1", "api", &[0x66u8; 32]));
    trust.revoke_env("ws-1", "api");
    assert!(!trust.is_env_approved("ws-1", "api", &d));
}

#[test]
fn context_receipt_ext_v1_roundtrips_and_enforces_size_bound() {
    let r = ContextReceiptExtV1 {
        schema_ver: CONTEXT_RECEIPT_EXT_SCHEMA_VER,
        system_prompt_blake3: "aa".repeat(32),
        context_bundle_blake3: "bb".repeat(32),
        tool_schema_blake3: "cc".repeat(32),
        input_bytes: 2048,
        redacted_fields: 2,
    };
    let merged = r
        .merge_into_ext_jcs("{\"other\":1}")
        .unwrap_or_else(|e| panic!("merge: {e}"));
    assert!(merged.contains(CONTEXT_RECEIPT_EXT_JCS_KEY));
    let parsed = ContextReceiptExtV1::extract_from_ext_jcs(&merged)
        .unwrap_or_else(|e| panic!("extract: {e}"));
    assert_eq!(parsed, Some(r));
    assert_eq!(MAX_CONTEXT_RECEIPT_EXT_JCS_BYTES, 2048);

    let bad = ContextReceiptExtV1 {
        schema_ver: 99,
        system_prompt_blake3: "aa".repeat(32),
        context_bundle_blake3: "bb".repeat(32),
        tool_schema_blake3: "cc".repeat(32),
        input_bytes: 1,
        redacted_fields: 0,
    };
    assert!(bad.validate().is_err());
}
