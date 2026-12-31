#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! External Tier 1 test for `K-INV-12` redacted `ContextReceiptExtV1` generation in `srx-agent`.

use srx_agent::{build_context_receipt_ext_v1, merge_context_receipt_into_ext_jcs};
use srx_kernel::{
    BreakerConfig, ContextReceiptExtV1, FINOPS_EXT_SCHEMA_VER, FinOpsBucket, FinOpsExtV1,
    MAX_CONTEXT_RECEIPT_EXT_JCS_BYTES,
};
use srx_store::{AuditStore, ComputeReceiptRow};
use std::collections::BTreeMap;

#[test]
fn context_receipt_redacts_secrets_and_coexists_with_finops_in_audit_store() {
    let secret = "sk-ant-api03-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";
    let receipt = build_context_receipt_ext_v1(
        "system prompt",
        &format!("context with {secret}"),
        r#"{"tools":[]}"#,
    )
    .unwrap_or_else(|e| panic!("build receipt: {e}"));
    assert_eq!(receipt.redacted_fields, 1);
    assert_eq!(receipt.system_prompt_blake3.len(), 64);

    let finops = FinOpsExtV1 {
        schema_ver: FINOPS_EXT_SCHEMA_VER,
        bucket: FinOpsBucket::Llm,
        estimated: false,
        cost_center: Some("solo".to_owned()),
        pricing_rev: None,
        route_attestation_sha256: None,
        spend_lease_id: None,
        traceparent: None,
        billing_tags: BTreeMap::new(),
    };
    let finops_jcs = finops
        .merge_into_ext_jcs("{}")
        .unwrap_or_else(|e| panic!("finops jcs: {e}"));
    let merged = merge_context_receipt_into_ext_jcs(
        &finops_jcs,
        "system prompt",
        &format!("context with {secret}"),
        r#"{"tools":[]}"#,
    )
    .unwrap_or_else(|e| panic!("merge receipt: {e}"));
    assert!(merged.len() <= MAX_CONTEXT_RECEIPT_EXT_JCS_BYTES);
    assert_eq!(
        FinOpsExtV1::extract_from_ext_jcs(&merged).unwrap_or(None),
        Some(finops)
    );
    assert_eq!(
        ContextReceiptExtV1::extract_from_ext_jcs(&merged).unwrap_or(None),
        Some(receipt)
    );

    let audit = AuditStore::open_in_memory(BreakerConfig::default())
        .unwrap_or_else(|e| panic!("open audit: {e}"));
    audit
        .append_compute_receipt(&ComputeReceiptRow {
            receipt_id: [0xAA; 16],
            idempotency_key: [0xBB; 16],
            request_digest: [1u8; 32],
            change_id: [2u8; 16],
            target_id: "local-llm".to_owned(),
            input_digest: [3u8; 32],
            duration_ms: 12,
            llm_ms: 10,
            cost_micro_usd: 42,
            ext_jcs: merged,
            created_ns: 1_000,
        })
        .unwrap_or_else(|e| panic!("append receipt: {e}"));
}
