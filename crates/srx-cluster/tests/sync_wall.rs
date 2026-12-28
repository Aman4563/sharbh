#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Contract tests for the zero-dependency `StateSyncAdapter` trait seam (`ADR-0040`).

use srx_cluster::{
    ApprovalNonce, InMemoryStateSyncAdapter, SpendLeaseRequest, StateSyncAdapter, StateSyncError,
    SyncFact,
};
use srx_proto::{SdlcProviderKind, SdlcSyncCursor, SyncModeKind};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn put_fact_is_idempotent_and_rejects_digest_conflicts() -> TestResult {
    let adapter = InMemoryStateSyncAdapter::new(SyncModeKind::LocalSolo, 10_000);
    assert_eq!(adapter.mode(), SyncModeKind::LocalSolo);

    let fact = SyncFact {
        fact_id: [0x11; 16],
        namespace: "reviews".to_owned(),
        payload_cas_blake3: [0x22; 32],
        created_ns: 100,
    };
    assert!(adapter.put_fact(&fact)?);
    assert!(!adapter.put_fact(&fact)?);

    let conflict = SyncFact {
        payload_cas_blake3: [0x33; 32],
        ..fact
    };
    assert!(matches!(
        adapter.put_fact(&conflict),
        Err(StateSyncError::Conflict(_))
    ));
    Ok(())
}

#[test]
fn consume_nonce_rejects_zero_and_replays() -> TestResult {
    let adapter = InMemoryStateSyncAdapter::new(SyncModeKind::AlwaysOnTeamCi, 10_000);
    let zero = ApprovalNonce {
        nonce: [0u8; 32],
        actor_id: "sarvex".to_owned(),
        approval_id: [0x01; 16],
        consumed_ns: 10,
    };
    assert!(matches!(
        adapter.consume_nonce(&zero),
        Err(StateSyncError::InvalidInput(_))
    ));

    let valid = ApprovalNonce {
        nonce: [0xAB; 32],
        ..zero
    };
    adapter.consume_nonce(&valid)?;
    assert_eq!(
        adapter.consume_nonce(&valid),
        Err(StateSyncError::NonceReplay)
    );
    Ok(())
}

#[test]
fn acquire_lease_enforces_monotonic_epochs_and_spend_cap() -> TestResult {
    let adapter = InMemoryStateSyncAdapter::new(SyncModeKind::AlwaysOnTeamCi, 1_000);
    let g1 = adapter.acquire_lease(&SpendLeaseRequest {
        lease_id: [0x01; 16],
        scope_id: "team-a".to_owned(),
        amount_usd_micros: 600,
        ttl_secs: 60,
        now_ns: 1_000,
    })?;
    let g2 = adapter.acquire_lease(&SpendLeaseRequest {
        lease_id: [0x02; 16],
        scope_id: "team-a".to_owned(),
        amount_usd_micros: 400,
        ttl_secs: 60,
        now_ns: 2_000,
    })?;
    assert!(g2.fenced_epoch > g1.fenced_epoch);

    let err = adapter.acquire_lease(&SpendLeaseRequest {
        lease_id: [0x03; 16],
        scope_id: "team-a".to_owned(),
        amount_usd_micros: 1,
        ttl_secs: 60,
        now_ns: 3_000,
    });
    assert_eq!(err, Err(StateSyncError::SpendCapExceeded));
    Ok(())
}

#[test]
fn put_cursor_enforces_monotonic_timestamp_and_non_empty_ids() -> TestResult {
    let adapter = InMemoryStateSyncAdapter::new(SyncModeKind::LocalSolo, 1_000);
    let bad = SdlcSyncCursor {
        provider: SdlcProviderKind::Linear,
        external_id: "".to_owned(),
        correlation_id: "c1".to_owned(),
        last_event_sha256: [0x01; 32],
        updated_ns: 100,
    };
    assert!(matches!(
        adapter.put_cursor(&bad),
        Err(StateSyncError::InvalidInput(_))
    ));

    let c1 = SdlcSyncCursor {
        external_id: "LIN-7".to_owned(),
        ..bad.clone()
    };
    adapter.put_cursor(&c1)?;
    let c2 = SdlcSyncCursor {
        updated_ns: 200,
        last_event_sha256: [0x02; 32],
        ..c1.clone()
    };
    adapter.put_cursor(&c2)?;
    assert_eq!(
        adapter.get_cursor(SdlcProviderKind::Linear, "LIN-7")?,
        Some(c2)
    );
    assert!(matches!(
        adapter.put_cursor(&c1),
        Err(StateSyncError::Conflict(_))
    ));
    Ok(())
}
