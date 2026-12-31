#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests verifying exclusive `ResourceLeaseBroker` slots for local weights (`Q7`, `#1561`).

use srx_kernel::{ResourceLeaseBroker, WorkerId};
use srx_llm::{
    DEFAULT_LOCAL_WEIGHT_LEASE_TTL_NS, LlmError, ModelResidencyRequest, ResourceLease,
    UNIFIED_16GB_MB, VramLeaseGuard,
};
use srx_store::KernelStore;
use std::sync::{Arc, Barrier};
use std::thread;

const SIXTEEN_GIB: u64 = 16 * 1024 * 1024 * 1024;
const FOUR_GIB: u64 = 4 * 1024 * 1024 * 1024;
const BASE_NOW_NS: i64 = 1_700_000_000_000_000_000;

fn broker_16gb() -> Arc<KernelStore> {
    let store = KernelStore::open_in_memory().unwrap_or_else(|e| panic!("open kernel store: {e}"));
    store.set_host_budget_bytes(SIXTEEN_GIB);
    Arc::new(store)
}

fn worker_id(tag: u8) -> WorkerId {
    serde_json::from_str(&format!("\"00000000-0000-7000-8000-0000000000{tag:02x}\""))
        .unwrap_or_else(|e| panic!("parse worker id: {e}"))
}

#[test]
fn two_16gb_models_cannot_load_at_once_on_16gb_host() {
    let broker = broker_16gb();
    let holder_a = worker_id(0xA1);
    let holder_b = worker_id(0xB2);
    let holder_c = worker_id(0xC3);

    let lease_a = ResourceLease::acquire_local_weights(
        Arc::clone(&broker),
        holder_a,
        "model-a-16gb",
        SIXTEEN_GIB,
        DEFAULT_LOCAL_WEIGHT_LEASE_TTL_NS,
        BASE_NOW_NS,
    )
    .unwrap_or_else(|e| panic!("model A lease should succeed: {e}"));
    assert_eq!(lease_a.model_label(), "model-a-16gb");
    assert_eq!(lease_a.reserved_bytes(), SIXTEEN_GIB);

    let err_b = ResourceLease::acquire_local_weights(
        Arc::clone(&broker),
        holder_b,
        "model-b-16gb",
        SIXTEEN_GIB,
        DEFAULT_LOCAL_WEIGHT_LEASE_TTL_NS,
        BASE_NOW_NS,
    );
    assert!(
        matches!(err_b, Err(LlmError::InsufficientMemory { .. })),
        "second 16 GiB model must be denied, got {err_b:?}"
    );

    let err_c = ResourceLease::acquire_local_weights(
        Arc::clone(&broker),
        holder_c,
        "model-c-4gb",
        FOUR_GIB,
        DEFAULT_LOCAL_WEIGHT_LEASE_TTL_NS,
        BASE_NOW_NS,
    );
    assert!(
        matches!(err_c, Err(LlmError::InsufficientMemory { .. })),
        "smaller model must also be denied while exclusive slot is active, got {err_c:?}"
    );

    lease_a
        .release(BASE_NOW_NS + 1_000)
        .unwrap_or_else(|e| panic!("release model A: {e}"));

    let lease_b = ResourceLease::acquire_local_weights(
        Arc::clone(&broker),
        holder_b,
        "model-b-16gb",
        SIXTEEN_GIB,
        DEFAULT_LOCAL_WEIGHT_LEASE_TTL_NS,
        BASE_NOW_NS + 2_000,
    )
    .unwrap_or_else(|e| panic!("model B should acquire after A unloads: {e}"));
    assert_eq!(lease_b.reserved_bytes(), SIXTEEN_GIB);
    lease_b
        .release(BASE_NOW_NS + 3_000)
        .unwrap_or_else(|e| panic!("release model B: {e}"));
    assert!(
        broker
            .list_active_grants(BASE_NOW_NS + 4_000)
            .unwrap_or_else(|e| panic!("list grants: {e}"))
            .is_empty()
    );
}

#[test]
fn drop_releases_weight_lease_for_next_model() {
    let broker = broker_16gb();
    {
        let _lease_a = ResourceLease::acquire_local_weights(
            Arc::clone(&broker),
            worker_id(0xD1),
            "model-a-drop",
            SIXTEEN_GIB,
            DEFAULT_LOCAL_WEIGHT_LEASE_TTL_NS,
            BASE_NOW_NS,
        )
        .unwrap_or_else(|e| panic!("model A lease should succeed: {e}"));
    }

    let lease_b = ResourceLease::acquire_local_weights(
        Arc::clone(&broker),
        worker_id(0xD2),
        "model-b-after-drop",
        SIXTEEN_GIB,
        DEFAULT_LOCAL_WEIGHT_LEASE_TTL_NS,
        BASE_NOW_NS + 1_000,
    )
    .unwrap_or_else(|e| panic!("model B should acquire after A drops: {e}"));
    lease_b
        .release(BASE_NOW_NS + 2_000)
        .unwrap_or_else(|e| panic!("release model B: {e}"));
}

#[test]
fn concurrent_16gb_model_loads_allow_strictly_one_winner() {
    let broker = broker_16gb();
    let barrier = Arc::new(Barrier::new(2));
    let mut handles = Vec::with_capacity(2);

    for idx in 0..2 {
        let b = Arc::clone(&broker);
        let bar = Arc::clone(&barrier);
        handles.push(thread::spawn(move || {
            bar.wait();
            ResourceLease::acquire_local_weights(
                b,
                worker_id(0xE0 + idx),
                format!("concurrent-{idx}"),
                SIXTEEN_GIB,
                DEFAULT_LOCAL_WEIGHT_LEASE_TTL_NS,
                BASE_NOW_NS,
            )
        }));
    }

    let mut winners = Vec::new();
    let mut denied = 0usize;
    for handle in handles {
        match handle.join().unwrap_or_else(|_| panic!("worker panicked")) {
            Ok(lease) => winners.push(lease),
            Err(LlmError::InsufficientMemory { .. }) => denied += 1,
            Err(other) => panic!("unexpected lease error: {other}"),
        }
    }
    assert_eq!(winners.len(), 1, "exactly one 16 GiB model may win");
    assert_eq!(denied, 1, "exactly one 16 GiB model must be denied");

    drop(winners);

    let follow_up = ResourceLease::acquire_local_weights(
        Arc::clone(&broker),
        worker_id(0xE9),
        "post-race-16gb",
        SIXTEEN_GIB,
        DEFAULT_LOCAL_WEIGHT_LEASE_TTL_NS,
        BASE_NOW_NS + 1_000,
    )
    .unwrap_or_else(|e| panic!("follow-up acquire should succeed after winner drops: {e}"));
    follow_up
        .release(BASE_NOW_NS + 2_000)
        .unwrap_or_else(|e| panic!("release follow-up: {e}"));
}

#[test]
fn vram_lease_guard_admit_and_lease_enforces_exclusivity_without_poisoning_hysteresis() {
    let broker = broker_16gb();
    let mut guard_a = VramLeaseGuard::new(UNIFIED_16GB_MB);
    let mut guard_b = VramLeaseGuard::new(UNIFIED_16GB_MB);

    let req_a = ModelResidencyRequest {
        model_label: "model-a-q8".to_owned(),
        weights_mb: 8_000,
        kv_cache_q8_mb: 1_024,
        kv_quant: "Q8_0".to_owned(),
    };
    let req_b = ModelResidencyRequest {
        model_label: "model-b-q8".to_owned(),
        weights_mb: 8_000,
        kv_cache_q8_mb: 1_024,
        kv_quant: "Q8_0".to_owned(),
    };

    let lease_a = guard_a
        .admit_and_lease(
            Arc::clone(&broker),
            worker_id(0xF1),
            &req_a,
            UNIFIED_16GB_MB,
            BASE_NOW_NS,
        )
        .unwrap_or_else(|e| panic!("guard A should admit and lease: {e}"));

    let err_b = guard_b.admit_and_lease(
        Arc::clone(&broker),
        worker_id(0xF2),
        &req_b,
        UNIFIED_16GB_MB,
        BASE_NOW_NS,
    );
    assert!(
        matches!(
            err_b,
            Err(LlmError::InsufficientMemory {
                required_mb: 9_024,
                budget_mb: 13_824,
            })
        ),
        "guard B must be denied while guard A holds lease, got {err_b:?}"
    );

    drop(lease_a);

    // Retry at the exact same timestamp: broker denial must have rolled back hysteresis.
    let lease_b = guard_b
        .admit_and_lease(
            Arc::clone(&broker),
            worker_id(0xF2),
            &req_b,
            UNIFIED_16GB_MB,
            BASE_NOW_NS,
        )
        .unwrap_or_else(|e| panic!("guard B should acquire at same timestamp after drop: {e}"));
    lease_b
        .release(BASE_NOW_NS + 1_000)
        .unwrap_or_else(|e| panic!("release lease B: {e}"));
}
