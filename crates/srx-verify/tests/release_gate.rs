#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Checkpoint `0F` release gate: `srx-verify` never emits `Disposition::Ship` (#1478).

use std::collections::BTreeMap;

use srx_proto::{
    AssuranceRank, Bucket, ChangeId, ContentDigest, Disposition, EvidenceTier, Oid, ProtoVersion,
    RepoHashAlgo, Sha384Digest, Verdict, VerificationEnvelope, VerificationStatus, VerifyLane,
};
use srx_verify::{
    CacheKey, FailureAttribution, SqliteVerifyCache, VerifyCache, VerifyReport,
    compute_disposition, is_ship_grade,
};

fn ship_report() -> VerifyReport {
    let tree = Sha384Digest([9u8; 48]);
    let tree_oid = Oid::from_slice(RepoHashAlgo::Sha256, &[2u8; 32])
        .unwrap_or_else(|| panic!("invalid tree_oid"));
    VerifyReport {
        envelope: VerificationEnvelope {
            schema_version: ProtoVersion::CURRENT,
            envelope_id: [1u8; 16],
            change_id: ChangeId([1u8; 16]),
            tree_oid,
            pre_tree_sha384: tree,
            post_tree_sha384: tree,
            bucket: Bucket::Deterministic,
            tier: EvidenceTier::FormalProof,
            status: VerificationStatus::Verified,
            verdict: Verdict::Pass,
            verifier_id: "gate-test".to_owned(),
            tool_version: "0.0.1".to_owned(),
            eval_utc: "2026-12-30T00:00:00Z".to_owned(),
            duration_ms: 1,
            evidence_digest: ContentDigest([3u8; 32]),
            read_only_verified: true,
            summary: "pass".to_owned(),
        },
        lane: VerifyLane::Lane0,
        assurance_rank: AssuranceRank::DeterministicProof,
        disposition: Disposition::Ship,
        attribution: FailureAttribution::NotApplicable,
        cache_key: CacheKey {
            tree_sha384: tree,
            tool_id: "gate-test".to_owned(),
            tool_version: "0.0.1".to_owned(),
            rule_pack_sha256: [4u8; 32],
            lane_config_sha256: [5u8; 32],
        },
        recorded_ns: 1,
        replay_tokens: Vec::new(),
        findings: Vec::new(),
        metadata: BTreeMap::new(),
    }
}

#[test]
fn lattice_never_yields_ship() {
    assert_eq!(
        compute_disposition(&[ship_report(), ship_report()]),
        Disposition::ShipEligible
    );
}

#[test]
fn ship_grade_stays_as_strict_as_the_uncapped_lattice() {
    let mut eligible = ship_report();
    eligible.disposition = Disposition::ShipEligible;
    let mut advisory = ship_report();
    advisory.envelope.bucket = Bucket::NonDeterministic;
    let mut prototype = ship_report();
    prototype.assurance_rank = AssuranceRank::ExperimentalPrototype;

    assert!(is_ship_grade(&[ship_report()]));
    assert!(!is_ship_grade(&[]));
    assert!(!is_ship_grade(&[eligible]));
    assert!(!is_ship_grade(&[ship_report(), advisory]));
    assert!(!is_ship_grade(&[prototype]));
}

#[test]
fn memory_cache_never_returns_ship() {
    let report = ship_report();
    let key = report.cache_key.clone();
    let mut cache = VerifyCache::new();
    assert!(cache.insert(report));
    assert_eq!(
        cache.get(&key).map(|r| r.disposition),
        Some(Disposition::ShipEligible)
    );
}

#[test]
fn sqlite_cache_never_returns_ship() {
    let report = ship_report();
    let cache = SqliteVerifyCache::open_in_memory().unwrap_or_else(|e| panic!("open: {e}"));
    assert!(
        cache
            .insert(&report, 1)
            .unwrap_or_else(|e| panic!("insert: {e}"))
    );
    let stored = cache
        .get(&report.cache_key, 2)
        .unwrap_or_else(|e| panic!("get: {e}"));
    assert_eq!(
        stored.map(|r| r.disposition),
        Some(Disposition::ShipEligible)
    );
}
