//! `Tier 1` tests for `ADR-0038` `kv_prefix_leases` and `ShadowEval` spend cap.

use async_trait::async_trait;
use srx_llm::{
    AccountHandle, AuthKind, BlobDigest, LlmError, SHADOW_EVAL_MAX_BUDGET_PCT, SpendLeaseLedger,
    StickyCredentialPool, TokenRefresher, TrustRing, shadow_eval_cap_micro_usd,
};
use srx_proto::{
    ContentDigest, DEFAULT_KV_PREFIX_LEASE_TTL_SECS, KvPrefixLeaseSpec, OrgKeySig,
    SPEND_LEASE_V1_SCHEMA_VER, SpendLeaseV1, TrustRank,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

struct NoopRefresher;

#[async_trait]
impl TokenRefresher for NoopRefresher {
    async fn refresh(&self, _account: &AccountHandle) -> Result<(), LlmError> {
        Ok(())
    }
}

fn sample_spec(trust_rank: TrustRank, isolated_cache_key: bool) -> KvPrefixLeaseSpec {
    KvPrefixLeaseSpec {
        lease_id: [0x42; 16],
        provider_id: String::from("anthropic"),
        model_id: String::from("claude-sonnet"),
        prefix_sha256: [0x77; 32],
        prefix_tokens: 4_096,
        ttl_secs: DEFAULT_KV_PREFIX_LEASE_TTL_SECS,
        write_premium_bp: 2_500,
        read_discount_bp: 9_000,
        min_cache_tokens: 1_024,
        trust_rank,
        isolated_cache_key,
    }
}

fn sample_spend_lease(budget_micro_usd: u64) -> SpendLeaseV1 {
    SpendLeaseV1 {
        schema_ver: SPEND_LEASE_V1_SCHEMA_VER,
        lease_id: String::from("01950000-0000-7000-8000-000000000099"),
        org_scope: String::from("acme"),
        signer_set_epoch: 1,
        cost_center: Some(String::from("eng-core")),
        principal_scope: String::from("agent:shadow"),
        budget_micro_usd,
        max_request_micro_usd: None,
        issued_ns: 1_000_000_000_000,
        expires_ns: 2_000_000_000_000,
        allow_local_fallback: true,
        signature: OrgKeySig {
            key_id: String::from("k1"),
            signature_hex: "00".repeat(64),
        },
    }
}

#[test]
fn kv_prefix_lease_enforces_breakeven_taint_wall_and_300s_ttl() {
    let clock = Arc::new(AtomicI64::new(100_000_000_000));
    let clock_ref = Arc::clone(&clock);
    let pool = StickyCredentialPool::with_clock(
        Arc::new(NoopRefresher),
        Arc::new(move || clock_ref.load(Ordering::Relaxed)),
    );

    let spec = sample_spec(TrustRank::VerifiedArtifact, false);
    assert_eq!(spec.ttl_secs, 300);
    assert_eq!(spec.breakeven_hit_rate_bp(), 2_174);

    // At or below breakeven rejects fail-closed.
    assert!(pool.admit_kv_prefix_lease(spec.clone(), 2_174).is_err());

    // TrustRank 0 (UntrustedExternal) without isolated cache key rejects fail-closed.
    let tainted = sample_spec(TrustRank::UntrustedExternal, false);
    assert!(pool.admit_kv_prefix_lease(tainted, 9_000).is_err());

    // Above breakeven admits and tracks hits within 300 s TTL.
    let admitted = pool
        .admit_kv_prefix_lease(spec.clone(), 2_175)
        .unwrap_or_else(|e| panic!("expected admit: {e}"));
    assert_eq!(admitted.hit_count, 0);

    clock.store(100_000_000_000 + 299_000_000_000, Ordering::Relaxed);
    let hit = pool
        .lookup_kv_prefix_lease(spec.lease_id)
        .unwrap_or_else(|| panic!("expected live lease at 299s"));
    assert_eq!(hit.hit_count, 1);

    // Past 300 s expires and evicts.
    clock.store(100_000_000_000 + 301_000_000_000, Ordering::Relaxed);
    assert!(pool.lookup_kv_prefix_lease(spec.lease_id).is_none());
}

#[test]
fn shadow_eval_spend_cap_and_drop_auto_release() {
    assert_eq!(SHADOW_EVAL_MAX_BUDGET_PCT, 10);
    assert_eq!(shadow_eval_cap_micro_usd(1_000_000), 100_000);

    let ledger = Arc::new(
        SpendLeaseLedger::new(sample_spend_lease(1_000_000), 0)
            .unwrap_or_else(|e| panic!("ledger init: {e}")),
    );
    let now_ns = 1_500_000_000_000;

    // Exceeding 10% session ceiling fails closed even if caller passes larger cap.
    assert!(matches!(
        ledger.reserve_shadow_eval("leg-over", "req-1", "tgt-1", 100_001, 500_000, now_ns),
        Err(LlmError::SpendLeaseExceeded {
            requested_micro_usd: 100_001,
            remaining_micro_usd: 100_000,
            ..
        })
    ));

    // Caller cap tighter than 10% is respected.
    assert!(matches!(
        ledger.reserve_shadow_eval("leg-tight", "req-2", "tgt-1", 50_001, 50_000, now_ns),
        Err(LlmError::SpendLeaseExceeded {
            requested_micro_usd: 50_001,
            remaining_micro_usd: 50_000,
            ..
        })
    ));

    // Valid reservation charges while held, then auto-releases on drop with zero residual charge.
    {
        let _guard = ledger
            .reserve_shadow_eval("leg-ok", "req-3", "tgt-1", 80_000, 100_000, now_ns)
            .unwrap_or_else(|e| panic!("expected shadow reservation: {e}"));
        let snap = ledger.snapshot();
        assert_eq!(snap.reserved_micro_usd, 80_000);
        assert_eq!(snap.settled_micro_usd, 0);
    }
    let after = ledger.snapshot();
    assert_eq!(after.reserved_micro_usd, 0);
    assert_eq!(after.settled_micro_usd, 0);
    assert_eq!(after.remaining_micro_usd, 1_000_000);
}

#[tokio::test]
async fn route_with_prefix_lease_pins_live_lease_and_respects_expiry_and_provider() {
    let clock = Arc::new(AtomicI64::new(200_000_000_000));
    let clock_ref = Arc::clone(&clock);
    let pool = StickyCredentialPool::with_clock(
        Arc::new(NoopRefresher),
        Arc::new(move || clock_ref.load(Ordering::Relaxed)),
    );
    let acct = AccountHandle("acct-1".to_owned());
    pool.add_account_with_ring(
        "anthropic",
        acct.clone(),
        1,
        AuthKind::OAuth,
        TrustRing::OrgZdr,
    )
    .await;

    let spec = sample_spec(TrustRank::VerifiedArtifact, false);
    pool.admit_kv_prefix_lease(spec.clone(), 5_000)
        .unwrap_or_else(|e| panic!("admit lease: {e}"));
    let fallback = BlobDigest(ContentDigest([0xAA; 32]));

    // Provider mismatch or missing lease falls back without incrementing hit_count.
    let (_g_missing, hit_missing) = pool
        .route_with_prefix_lease(
            "anthropic",
            "t-wrong",
            [0xFF; 16],
            fallback,
            Some(TrustRing::OrgZdr),
            false,
        )
        .await
        .unwrap_or_else(|e| panic!("route missing lease: {e}"));
    assert!(hit_missing.is_none());

    // Live lease hits, increments hit_count, and pins thread to acct-1.
    let (guard, matched) = pool
        .route_with_prefix_lease(
            "anthropic",
            "t-lease",
            spec.lease_id,
            fallback,
            Some(TrustRing::OrgZdr),
            false,
        )
        .await
        .unwrap_or_else(|e| panic!("route live lease: {e}"));
    assert_eq!(guard.handle(), &acct);
    assert_eq!(matched.map(|e| e.hit_count), Some(1));
    drop(guard);

    // Wrong provider on a live lease does not match or bump hit_count.
    let openai_acct = AccountHandle("acct-oai".to_owned());
    pool.add_account_with_ring("openai", openai_acct, 1, AuthKind::OAuth, TrustRing::OrgZdr)
        .await;
    let (_g_oai, wrong_provider) = pool
        .route_with_prefix_lease(
            "openai",
            "t-oai",
            spec.lease_id,
            fallback,
            Some(TrustRing::OrgZdr),
            false,
        )
        .await
        .unwrap_or_else(|e| panic!("route wrong provider: {e}"));
    assert!(wrong_provider.is_none());
    assert_eq!(
        pool.lookup_kv_prefix_lease(spec.lease_id)
            .map(|e| e.hit_count),
        Some(2)
    );

    // After TTL expiry, lease is evicted and falls back cleanly.
    clock.store(200_000_000_000 + 301_000_000_000, Ordering::Relaxed);
    let (_g_exp, expired) = pool
        .route_with_prefix_lease(
            "anthropic",
            "t-lease",
            spec.lease_id,
            fallback,
            Some(TrustRing::OrgZdr),
            false,
        )
        .await
        .unwrap_or_else(|e| panic!("route expired lease: {e}"));
    assert!(expired.is_none());
}

#[test]
fn run_shadow_eval_bounded_settles_ok_and_releases_on_err() {
    let ledger = Arc::new(
        SpendLeaseLedger::new(sample_spend_lease(1_000_000), 0)
            .unwrap_or_else(|e| panic!("ledger init: {e}")),
    );
    let now_ns = 1_500_000_000_000;

    // Over 10% cap fails closed without calling closure.
    let mut called = false;
    let over = ledger.run_shadow_eval_bounded(
        "leg-cap",
        "req-cap",
        "tgt-cap",
        100_001,
        500_000,
        now_ns,
        || {
            called = true;
            Ok((1u32, 1))
        },
    );
    assert!(matches!(over, Err(LlmError::SpendLeaseExceeded { .. })));
    assert!(!called);

    // Error inside closure auto-releases reservation.
    let aborted: Result<(), LlmError> = ledger.run_shadow_eval_bounded(
        "leg-err",
        "req-err",
        "tgt-err",
        50_000,
        100_000,
        now_ns,
        || {
            assert_eq!(ledger.snapshot().reserved_micro_usd, 50_000);
            Err(LlmError::StreamCancelled)
        },
    );
    assert!(matches!(aborted, Err(LlmError::StreamCancelled)));
    assert_eq!(ledger.snapshot().reserved_micro_usd, 0);
    assert_eq!(ledger.snapshot().settled_micro_usd, 0);

    // Ok closure settles actual cost and leaves zero reserved.
    let value = ledger
        .run_shadow_eval_bounded(
            "leg-ok",
            "req-ok",
            "tgt-ok",
            50_000,
            100_000,
            now_ns,
            || {
                assert_eq!(ledger.snapshot().reserved_micro_usd, 50_000);
                Ok((42u32, 12_345))
            },
        )
        .unwrap_or_else(|e| panic!("shadow ok: {e}"));
    assert_eq!(value, 42);
    assert_eq!(ledger.snapshot().reserved_micro_usd, 0);
    assert_eq!(ledger.snapshot().settled_micro_usd, 12_345);
}
