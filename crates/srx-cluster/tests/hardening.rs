#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Security hardening tests for `srx-cluster` serde, bus, cache, SPIFFE, and K8s checks.

use serde_json::json;
use sha2::{Digest, Sha256};
use srx_cluster::bus::MAX_BUS_PAYLOAD_BYTES;
use srx_cluster::cache::MAX_CACHE_TOTAL_BYTES;
use srx_cluster::{
    BusEnvelope, CACHE_OWNER_MARKER, CachePartitionKey, ClusterEventBus, ClusterOfflineFsm,
    FencedEventBus, HOLD_EXIT_CODE, HoldReason, K8sJobSpec, K8sJobTarget, SpiffeId,
    SpiffePinRegistry, TenantCacheStore, TenantId,
};
use srx_proto::{ContentDigest, IdempotencyKey, PlatformTag, TrustRank};

fn digest(b: u8) -> [u8; 32] {
    [b; 32]
}

fn sha256(bytes: &[u8]) -> ContentDigest {
    ContentDigest(Sha256::digest(bytes).into())
}

fn base_spec(tenant: TenantId, spiffe_id: &str, svid_digest: [u8; 32]) -> K8sJobSpec {
    K8sJobSpec {
        job_name: "job-1".to_owned(),
        namespace: "srx-workers".to_owned(),
        image: format!("ghcr.io/tantrh/worker@sha256:{}", "b".repeat(64)),
        runtime_class: "gvisor".to_owned(),
        active_deadline_seconds: 300,
        tenant,
        trust_rank: TrustRank::ToolOutput,
        cache_key: "cargo-cache-1".to_owned(),
        platform: PlatformTag {
            os: "linux".to_owned(),
            arch: "amd64".to_owned(),
        },
        requires_macos_xcode: false,
        peer_spiffe_id: spiffe_id.to_owned(),
        peer_svid_digest: svid_digest,
        cpu_limit: "1".to_owned(),
        memory_limit: "2Gi".to_owned(),
    }
}

#[test]
fn serde_deserialization_validates_tenant_spiffe_and_denies_unknown_fields()
-> Result<(), Box<dyn std::error::Error>> {
    for bad_tenant in ["../escape", "ACME", "bad tenant", ""] {
        let j = serde_json::to_string(&bad_tenant)?;
        assert!(serde_json::from_str::<TenantId>(&j).is_err());
    }
    for bad_spiffe in [
        "spiffe://sharbh.internal/*",
        "spiffe://sharbh.internal/../root",
        "spiffe://sharbh.internal/...",
    ] {
        let j = serde_json::to_string(&bad_spiffe)?;
        assert!(serde_json::from_str::<SpiffeId>(&j).is_err());
    }

    let bad_env = json!({
        "idempotency_key": vec![1u8; 16],
        "fence_token": 1,
        "topic": "srx.jobs",
        "payload_digest": vec![0u8; 32],
        "payload_bytes": [],
        "extra": true
    });
    assert!(serde_json::from_value::<BusEnvelope>(bad_env).is_err());

    let bad_cache_key = json!({
        "tenant": "acme",
        "trust_rank": "ToolOutput",
        "cache_key": "k1",
        "extra": 1
    });
    assert!(serde_json::from_value::<CachePartitionKey>(bad_cache_key).is_err());
    Ok(())
}

#[test]
fn fenced_bus_rejects_oversize_zero_key_zero_fence_wildcards_reuse_and_bad_ack()
-> Result<(), Box<dyn std::error::Error>> {
    let bus = FencedEventBus::new(0); // clamped to 1
    assert!(matches!(
        bus.advance_fence(0),
        Err(HoldReason::StaleFenceToken { .. })
    ));

    for bad_topic in [
        "srx.jobs.#",
        "srx.jobs.+",
        ".srx.jobs",
        "srx.jobs.",
        "srx..jobs",
        "srx.jobs\u{202E}",
        "",
    ] {
        let env = BusEnvelope {
            idempotency_key: IdempotencyKey([1u8; 16]),
            fence_token: 1,
            topic: bad_topic.to_owned(),
            payload_digest: sha256(b"x"),
            payload_bytes: b"x".to_vec(),
        };
        assert!(
            matches!(bus.publish(&env), Err(HoldReason::WildcardTopicRejected(_))),
            "expected WildcardTopicRejected for {bad_topic:?}"
        );
    }

    // Oversized payload rejected.
    let huge_payload = vec![0x41u8; MAX_BUS_PAYLOAD_BYTES + 1];
    let huge_env = BusEnvelope {
        idempotency_key: IdempotencyKey([2u8; 16]),
        fence_token: 1,
        topic: "srx.cluster.jobs".to_owned(),
        payload_digest: sha256(&huge_payload),
        payload_bytes: huge_payload,
    };
    assert!(matches!(
        bus.publish(&huge_env),
        Err(HoldReason::InvalidJobSpec(_))
    ));

    // All-zero idempotency key rejected.
    let zero_key_env = BusEnvelope {
        idempotency_key: IdempotencyKey([0u8; 16]),
        fence_token: 1,
        topic: "srx.cluster.jobs".to_owned(),
        payload_digest: sha256(b"ok"),
        payload_bytes: b"ok".to_vec(),
    };
    assert!(matches!(
        bus.publish(&zero_key_env),
        Err(HoldReason::InvalidJobSpec(_))
    ));

    // Fence token 0 rejected.
    let zero_fence_env = BusEnvelope {
        idempotency_key: IdempotencyKey([3u8; 16]),
        fence_token: 0,
        topic: "srx.cluster.jobs".to_owned(),
        payload_digest: sha256(b"ok"),
        payload_bytes: b"ok".to_vec(),
    };
    assert!(matches!(
        bus.publish(&zero_fence_env),
        Err(HoldReason::StaleFenceToken { .. })
    ));

    // Ack unpublished seq or 0 rejected.
    assert!(matches!(
        bus.ack("srx.cluster.jobs", 0, 1),
        Err(HoldReason::InvalidJobSpec(_))
    ));
    assert!(matches!(
        bus.ack("srx.cluster.jobs", 1, 1),
        Err(HoldReason::InvalidJobSpec(_))
    ));

    // Publish valid, replay identical succeeds, reuse key with different payload or topic fails.
    let valid = BusEnvelope {
        idempotency_key: IdempotencyKey([9u8; 16]),
        fence_token: 1,
        topic: "srx.cluster.jobs".to_owned(),
        payload_digest: sha256(b"payload-a"),
        payload_bytes: b"payload-a".to_vec(),
    };
    let seq = bus.publish(&valid)?;
    assert_eq!(bus.publish(&valid)?, seq);
    bus.ack("srx.cluster.jobs", seq, 1)?;

    let mut diff_payload = valid.clone();
    diff_payload.payload_bytes = b"payload-b".to_vec();
    diff_payload.payload_digest = sha256(b"payload-b");
    assert!(matches!(
        bus.publish(&diff_payload),
        Err(HoldReason::InvalidJobSpec(_))
    ));

    let mut diff_topic = valid;
    diff_topic.topic = "srx.cluster.other".to_owned();
    assert!(matches!(
        bus.publish(&diff_topic),
        Err(HoldReason::InvalidJobSpec(_))
    ));
    Ok(())
}

#[test]
fn tenant_cache_enforces_total_byte_cap_and_strict_keys() -> Result<(), Box<dyn std::error::Error>>
{
    let tenant = TenantId::parse("acme")?;
    for bad_key in [".", "..", "a?b", "a#b", "a:b", "a b", "a\u{202E}b"] {
        assert!(
            matches!(
                CachePartitionKey::new(tenant.clone(), TrustRank::ToolOutput, bad_key),
                Err(HoldReason::TenantCacheViolation(_))
            ),
            "expected TenantCacheViolation for {bad_key:?}"
        );
    }

    let mut store = TenantCacheStore::new();
    let chunk = vec![0x55u8; 16 * 1024 * 1024]; // 16 MiB
    let count = MAX_CACHE_TOTAL_BYTES / chunk.len();
    for i in 0..count {
        let key =
            CachePartitionKey::new(tenant.clone(), TrustRank::ToolOutput, format!("chunk-{i}"))?;
        let _ = store.put(key, chunk.clone(), CACHE_OWNER_MARKER)?;
    }

    // One more byte exceeds total 64 MiB cap.
    let overflow_key = CachePartitionKey::new(tenant.clone(), TrustRank::ToolOutput, "overflow")?;
    assert!(matches!(
        store.put(overflow_key.clone(), vec![1u8], CACHE_OWNER_MARKER),
        Err(HoldReason::TenantCacheViolation(_))
    ));

    // Overwriting an existing entry with same size still succeeds.
    let k0 = CachePartitionKey::new(tenant.clone(), TrustRank::ToolOutput, "chunk-0")?;
    let _ = store.put(k0, chunk, CACHE_OWNER_MARKER)?;

    // Pruning frees capacity.
    assert_eq!(store.prune_tenant(&tenant), count);
    let _ = store.put(overflow_key, vec![1u8], CACHE_OWNER_MARKER)?;
    Ok(())
}

#[test]
fn spiffe_and_k8s_enforce_derived_dns_image_colons_quantities_and_host_isolation()
-> Result<(), Box<dyn std::error::Error>> {
    assert!(matches!(
        SpiffeId::parse("spiffe://sharbh.internal/ns/.../sa/w"),
        Err(HoldReason::SpiffeIdentityMismatch(_))
    ));
    let id_str = "spiffe://sharbh.internal/ns/srx/sa/worker";
    let mut pins = SpiffePinRegistry::new();
    pins.pin(SpiffeId::parse(id_str)?, digest(0xAB))?;
    assert!(matches!(
        pins.verify_exact(id_str, &[0u8; 32]),
        Err(HoldReason::SpiffeIdentityMismatch(_))
    ));

    let target = K8sJobTarget::new(pins);
    let mut fsm = ClusterOfflineFsm::new();

    // Derived netpol name (`<job>-default-deny`) > 63 chars rejected.
    let mut long_job = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
    long_job.job_name = "a".repeat(55);
    assert!(matches!(
        target.prepare_dispatch(&mut fsm, true, true, &long_job),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // Tenant containing `_` fails derived ResourceQuota DNS label check.
    let mut under_tenant = base_spec(TenantId::parse("tenant_a")?, id_str, digest(0xAB));
    under_tenant.job_name = "ok-job".to_owned();
    assert!(matches!(
        target.prepare_dispatch(&mut fsm, true, true, &under_tenant),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // Malformed image repo colon forms and dot quantities rejected.
    let hex = "c".repeat(64);
    for bad_img in [
        format!(":5000/worker@sha256:{hex}"),
        format!("ghcr.io/worker:@sha256:{hex}"),
        format!("ghcr.io::5000/worker@sha256:{hex}"),
    ] {
        let mut s = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
        s.image = bad_img;
        assert!(matches!(
            target.prepare_dispatch(&mut fsm, true, true, &s),
            Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
        ));
    }
    for bad_qty in [".5", "5."] {
        let mut s = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
        s.cpu_limit = bad_qty.to_owned();
        assert!(matches!(
            target.prepare_dispatch(&mut fsm, true, true, &s),
            Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
        ));
    }

    // Valid manifest sets hostNetwork/hostPID/hostIPC to false.
    let ok = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
    let manifest = target
        .prepare_dispatch(&mut fsm, true, true, &ok)
        .map_err(|(code, r)| format!("exit {code}: {r}"))?;
    let pod_spec = &manifest.job_json["spec"]["template"]["spec"];
    assert_eq!(pod_spec["hostNetwork"], json!(false));
    assert_eq!(pod_spec["hostPID"], json!(false));
    assert_eq!(pod_spec["hostIPC"], json!(false));
    assert_eq!(pod_spec["enableServiceLinks"], json!(false));
    Ok(())
}

#[test]
fn bus_ack_topic_cache_serde_image_pins_and_system_namespaces_fail_closed()
-> Result<(), Box<dyn std::error::Error>> {
    let bus = FencedEventBus::new(1);
    let env = BusEnvelope {
        idempotency_key: IdempotencyKey([0x42u8; 16]),
        fence_token: 1,
        topic: "srx.cluster.alpha".to_owned(),
        payload_digest: sha256(b"msg"),
        payload_bytes: b"msg".to_vec(),
    };
    let seq = bus.publish(&env)?;
    assert!(matches!(
        bus.ack("srx.cluster.beta", seq, 1),
        Err(HoldReason::InvalidJobSpec(_))
    ));
    bus.ack("srx.cluster.alpha", seq, 1)?;

    for bad_key in ["../../etc/passwd", "...", "trailing."] {
        let j = json!({
            "tenant": "acme",
            "trust_rank": "ToolOutput",
            "cache_key": bad_key
        });
        assert!(
            serde_json::from_value::<CachePartitionKey>(j).is_err(),
            "expected rejected CachePartitionKey: {bad_key}"
        );
    }
    let store = TenantCacheStore::new();
    let tenant = TenantId::parse("acme")?;
    let manual_bad = CachePartitionKey {
        tenant: tenant.clone(),
        trust_rank: TrustRank::ToolOutput,
        cache_key: "../bad".to_owned(),
    };
    assert!(matches!(
        store.get(&tenant, TrustRank::ToolOutput, &manual_bad),
        Err(HoldReason::TenantCacheViolation(_))
    ));

    let id_str = "spiffe://sharbh.internal/ns/srx/sa/worker";
    let mut pins = SpiffePinRegistry::new();
    pins.pin(SpiffeId::parse(id_str)?, digest(0xAB))?;
    let target = K8sJobTarget::new(pins);
    let mut fsm = ClusterOfflineFsm::new();
    let hex = "d".repeat(64);
    for bad_img in [
        format!("ghcr.io/tantrh/worker:latest@sha256:{hex}"),
        format!("ghcr.io:0/worker@sha256:{hex}"),
        format!("ghcr.io:99999/worker@sha256:{hex}"),
        format!("ghcr.io/Sharbh/Worker@sha256:{hex}"),
        format!("ghcr.io/./worker@sha256:{hex}"),
    ] {
        let mut s = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
        s.image = bad_img.clone();
        assert!(
            matches!(
                target.prepare_dispatch(&mut fsm, true, true, &s),
                Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
            ),
            "expected InvalidJobSpec for {bad_img}"
        );
    }
    let mut good_port = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
    good_port.image = format!("registry.local:5000/sharbh/worker@sha256:{hex}");
    assert!(
        target
            .prepare_dispatch(&mut fsm, true, true, &good_port)
            .is_ok()
    );

    for sys_ns in ["kube-system", "kube-public", "kube-node-lease"] {
        let mut s = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
        s.namespace = sys_ns.to_owned();
        assert!(
            matches!(
                target.prepare_dispatch(&mut fsm, true, true, &s),
                Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
            ),
            "expected InvalidJobSpec for namespace {sys_ns}"
        );
    }
    Ok(())
}

#[test]
fn cluster_pass2_wasi_world_spiffe_quantity_bus_fence_and_cache_hardening()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_cluster::k8s::WasiPluginBurstSpec;

    let id_str = "spiffe://sharbh.internal/ns/srx/sa/worker";
    let mut pins = SpiffePinRegistry::new();
    pins.pin(SpiffeId::parse(id_str)?, digest(0xAB))?;
    let target = K8sJobTarget::new(pins);
    let mut fsm = ClusterOfflineFsm::new();
    let hex = "e".repeat(64);

    // WASI burst rejects bad wit_world, leading/trailing -/_ plugin_id, and unaligned linear memory.
    let base_burst = |rt: &str, plugin_id: &str, world: &str, mem: u64| {
        let mut job = base_spec(
            TenantId::parse("tenant-a").unwrap_or_else(|e| panic!("{e}")),
            id_str,
            digest(0xAB),
        );
        job.runtime_class = rt.to_owned();
        WasiPluginBurstSpec {
            job,
            plugin_id: plugin_id.to_owned(),
            wit_world: world.to_owned(),
            max_fuel_budget: 1_000_000,
            max_linear_memory_bytes: mem,
        }
    };
    for bad_world in [
        "sharbh:core/@2.0.0",
        "sharbh:core/../evil@2.0.0",
        "sharbh:core/tool--a@2.0.0",
        "sharbh:core/1bad@2.0.0",
        "sharbh:core/bad-@2.0.0",
    ] {
        assert!(
            target
                .prepare_wasi_plugin_burst(
                    &mut fsm,
                    true,
                    true,
                    &base_burst("wasmtime", "acme/lint", bad_world, 131_072)
                )
                .is_err(),
            "expected reject for wit_world {bad_world:?}"
        );
    }
    for bad_pid in ["-acme/lint", "acme_/lint", "acme/-lint", "acme/lint_"] {
        assert!(
            target
                .prepare_wasi_plugin_burst(
                    &mut fsm,
                    true,
                    true,
                    &base_burst("wasmtime", bad_pid, "sharbh:core/tool@2.0.0", 131_072)
                )
                .is_err(),
            "expected reject for plugin_id {bad_pid:?}"
        );
    }
    assert!(
        target
            .prepare_wasi_plugin_burst(
                &mut fsm,
                true,
                true,
                &base_burst("wasmtime", "acme/lint", "sharbh:core/tool@2.0.0", 65_537)
            )
            .is_err()
    );

    // Registry host rejects leading-zero port, unspecified IP, and numeric TLD.
    for bad_img in [
        format!("registry.local:05000/worker@sha256:{hex}"),
        format!("0.0.0.0/worker@sha256:{hex}"),
        format!("registry.123/worker@sha256:{hex}"),
    ] {
        let mut s = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
        s.image = bad_img.clone();
        assert!(
            matches!(
                target.prepare_dispatch(&mut fsm, true, true, &s),
                Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
            ),
            "expected InvalidJobSpec for {bad_img}"
        );
    }

    // Quantities reject leading-zero ints and >12-digit ints while keeping 0.5 valid.
    for bad_cpu in ["01", "00.5", "1234567890123", "1.1234567"] {
        let mut s = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
        s.cpu_limit = bad_cpu.to_owned();
        assert!(matches!(
            target.prepare_dispatch(&mut fsm, true, true, &s),
            Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
        ));
    }
    let mut ok_frac = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xAB));
    ok_frac.cpu_limit = "0.5".to_owned();
    assert!(
        target
            .prepare_dispatch(&mut fsm, true, true, &ok_frac)
            .is_ok()
    );

    // SPIFFE rejects raw IPv4/unspecified and numeric-TLD trust domains.
    for bad_spiffe in ["spiffe://0.0.0.0/ns/a", "spiffe://evil.123/ns/a"] {
        assert!(matches!(
            SpiffeId::parse(bad_spiffe),
            Err(HoldReason::SpiffeIdentityMismatch(_))
        ));
    }

    // FencedEventBus advances active_fence on higher-epoch publish so older epochs fail.
    let bus = FencedEventBus::new(1);
    let hi = BusEnvelope {
        idempotency_key: IdempotencyKey([0x51u8; 16]),
        fence_token: 5,
        topic: "srx.cluster.epoch".to_owned(),
        payload_digest: sha256(b"hi"),
        payload_bytes: b"hi".to_vec(),
    };
    let _ = bus.publish(&hi)?;
    let stale = BusEnvelope {
        idempotency_key: IdempotencyKey([0x52u8; 16]),
        fence_token: 4,
        topic: "srx.cluster.epoch".to_owned(),
        payload_digest: sha256(b"old"),
        payload_bytes: b"old".to_vec(),
    };
    assert!(matches!(
        bus.publish(&stale),
        Err(HoldReason::StaleFenceToken {
            active: 5,
            received: 4
        })
    ));

    // CachePartitionKey rejects leading-dot keys.
    assert!(matches!(
        CachePartitionKey::new(TenantId::parse("acme")?, TrustRank::ToolOutput, ".env"),
        Err(HoldReason::TenantCacheViolation(_))
    ));
    Ok(())
}

#[test]
fn cluster_verified_hub_wasi_burst_enforces_gate_crl_forbid_only_and_digest_pin()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_cluster::VerifiedHubWasiBurstRequest;
    use srx_proto::{HubArtifactClass, HubManifest, TufRevocationMetadata, WasiCapabilityProof};
    use std::collections::BTreeSet;

    let id_str = "spiffe://sharbh.internal/ns/srx/sa/wasi-hub";
    let mut pins = SpiffePinRegistry::new();
    pins.pin(SpiffeId::parse(id_str)?, digest(0xCD))?;
    let target = K8sJobTarget::new(pins);
    let mut fsm = ClusterOfflineFsm::new();

    let artifact_hex = "a".repeat(64);
    let forbid_cedar = r#"forbid (
    principal is Srx::Plugin,
    action == Srx::Action::"InvokeTool",
    resource == Srx::Tool::"forbidden.tool"
);"#;
    let forbid_sha256 = srx_policy::sha256_hex_lower(forbid_cedar.as_bytes());
    let permit_cedar = r#"permit (
    principal is Srx::Plugin,
    action == Srx::Action::"InvokeTool",
    resource == Srx::Tool::"allowed.tool"
);"#;
    let permit_sha256 = srx_policy::sha256_hex_lower(permit_cedar.as_bytes());

    let caps = vec![
        "sharbh:core/cas-store@2.0.0".to_owned(),
        "sharbh:core/event-stream@2.0.0".to_owned(),
    ];
    let allowlist: BTreeSet<String> = caps.iter().cloned().collect();

    let mut job = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xCD));
    job.runtime_class = "wasmtime".to_owned();
    job.image = format!("ghcr.io/tantrh/lint-plugin@sha256:{artifact_hex}");

    let make_manifest = |world: &str, cedar_sha: &str, blind: bool| HubManifest {
        schema_version: 1,
        id: "acme/lint-plugin".to_owned(),
        class: HubArtifactClass::WasiPlugin,
        version: "2.0.0".to_owned(),
        license_spdx: "Apache-2.0".to_owned(),
        sha256: artifact_hex.clone(),
        byte_size: 1024,
        chunk_size: 65_536,
        chunk_sha256s: vec![artifact_hex.clone()],
        mirrors: vec![srx_proto::MirrorLocator {
            url: "https://hub.sharbh.dev/plugins/test-plugin.wasm".to_owned(),
            commit_oid: None,
            provider: "r2".to_owned(),
        }],
        canonical_chat_template: None,
        is_blind_holdout: blind,
        wasi_capability_proof: Some(WasiCapabilityProof {
            wit_world: world.to_owned(),
            declared_capabilities: caps.clone(),
            cedar_policy_sha256: cedar_sha.to_owned(),
            max_fuel_budget: 1_000_000,
            max_linear_memory_bytes: 1_048_576,
            max_wall_timeout_ms: 30_000,
            max_table_elements: 1024,
        }),
    };

    let valid_manifest = make_manifest("sharbh:core/tool-provider@2.0.0", &forbid_sha256, false);

    // 1. Disabled allow_wasi_plugins fails closed.
    let disabled = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &valid_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: false,
        revocation: None,
        sigstore: None,
        now_utc_secs: None,
    };
    assert!(matches!(
        target.prepare_verified_hub_wasi_burst(&mut fsm, true, true, &disabled),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // 2. Blind holdout manifest fails closed.
    let blind_manifest = make_manifest("sharbh:core/tool-provider@2.0.0", &forbid_sha256, true);
    let blind_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &blind_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: None,
        now_utc_secs: None,
    };
    assert!(matches!(
        target.prepare_verified_hub_wasi_burst(&mut fsm, true, true, &blind_req),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // 3. Permit Cedar overlay rejected by forbid-only check.
    let permit_manifest = make_manifest("sharbh:core/tool-provider@2.0.0", &permit_sha256, false);
    let permit_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &permit_manifest,
        cedar_policy_src: permit_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: None,
        now_utc_secs: None,
    };
    assert!(matches!(
        target.prepare_verified_hub_wasi_burst(&mut fsm, true, true, &permit_req),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // 4. Revoked manifest digest in TUF CRL fails closed.
    let crl = TufRevocationMetadata {
        epoch: 7,
        expires_utc_secs: 4_102_444_800,
        revoked_key_ids: Vec::new(),
        revoked_manifest_sha256s: vec![artifact_hex.clone()],
    };
    let revoked_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &valid_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: Some(&crl),
        sigstore: None,
        now_utc_secs: None,
    };
    assert!(matches!(
        target.prepare_verified_hub_wasi_burst(&mut fsm, true, true, &revoked_req),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // 5. Mismatched image @sha256 digest fails closed.
    let mut bad_img_job = job.clone();
    bad_img_job.image = format!("ghcr.io/tantrh/lint-plugin@sha256:{}", "c".repeat(64));
    let mismatch_req = VerifiedHubWasiBurstRequest {
        job: &bad_img_job,
        hub_manifest: &valid_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: None,
        now_utc_secs: None,
    };
    assert!(matches!(
        target.prepare_verified_hub_wasi_burst(&mut fsm, true, true, &mismatch_req),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // 6. Unallowlisted capability fails closed.
    let mut narrow_caps = allowlist.clone();
    narrow_caps.remove("sharbh:core/event-stream@2.0.0");
    let unallowed_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &valid_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &narrow_caps,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: None,
        now_utc_secs: None,
    };
    assert!(matches!(
        target.prepare_verified_hub_wasi_burst(&mut fsm, true, true, &unallowed_req),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // 7. Non-canonical v2 wit_world fails closed.
    let bad_world_manifest = make_manifest("sharbh:core/custom-world@2.0.0", &forbid_sha256, false);
    let bad_world_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &bad_world_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: None,
        now_utc_secs: None,
    };
    assert!(matches!(
        target.prepare_verified_hub_wasi_burst(&mut fsm, true, true, &bad_world_req),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // 8. Valid request emits all verified annotations.
    let ok_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &valid_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: None,
        now_utc_secs: None,
    };
    let manifest = target
        .prepare_verified_hub_wasi_burst(&mut fsm, true, true, &ok_req)
        .map_err(|(_, reason)| reason)?;
    let ann = &manifest.job_json["metadata"]["annotations"];
    assert_eq!(ann["sharbh.dev/plugin-id"], "acme/lint-plugin");
    assert_eq!(
        ann["sharbh.dev/wit-world"],
        "sharbh:core/tool-provider@2.0.0"
    );
    assert_eq!(ann["sharbh.dev/hub-manifest-sha256"], artifact_hex);
    assert_eq!(ann["sharbh.dev/hub-version"], "2.0.0");
    assert_eq!(ann["sharbh.dev/cedar-policy-sha256"], forbid_sha256);
    assert_eq!(ann["sharbh.dev/wasi-fuel-budget"], "1000000");
    assert_eq!(ann["sharbh.dev/wasi-max-memory-bytes"], "1048576");
    assert_eq!(ann["sharbh.dev/wasi-wall-timeout-ms"], "30000");
    assert_eq!(ann["sharbh.dev/wasi-max-table-elements"], "1024");
    assert_eq!(
        ann["sharbh.dev/wasi-capabilities"],
        "sharbh:core/cas-store@2.0.0,sharbh:core/event-stream@2.0.0"
    );

    // 9. Zero or excessive wall-timeout/table-elements, duplicate @sha256:, and injected cap fail closed.
    let mut bad_wall_manifest = valid_manifest.clone();
    if let Some(p) = bad_wall_manifest.wasi_capability_proof.as_mut() {
        p.max_wall_timeout_ms = 0;
    }
    let bad_wall_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &bad_wall_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: None,
        now_utc_secs: None,
    };
    assert!(
        target
            .prepare_verified_hub_wasi_burst(&mut fsm, true, true, &bad_wall_req)
            .is_err()
    );

    let mut huge_table_manifest = valid_manifest.clone();
    if let Some(p) = huge_table_manifest.wasi_capability_proof.as_mut() {
        p.max_table_elements = 1_048_576 + 1;
    }
    let huge_table_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &huge_table_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: None,
        now_utc_secs: None,
    };
    assert!(
        target
            .prepare_verified_hub_wasi_burst(&mut fsm, true, true, &huge_table_req)
            .is_err()
    );

    let mut comma_cap_manifest = valid_manifest.clone();
    if let Some(p) = comma_cap_manifest.wasi_capability_proof.as_mut() {
        p.declared_capabilities.push("bad,cap".to_owned());
    }
    let mut comma_allow = allowlist.clone();
    comma_allow.insert("bad,cap".to_owned());
    let comma_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &comma_cap_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &comma_allow,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: None,
        now_utc_secs: None,
    };
    assert!(
        target
            .prepare_verified_hub_wasi_burst(&mut fsm, true, true, &comma_req)
            .is_err()
    );

    let mut dup_pin_job = job.clone();
    dup_pin_job.image = format!(
        "ghcr.io/tantrh/lint-plugin@sha256:{}@sha256:{}",
        "a".repeat(64),
        artifact_hex
    );
    let dup_pin_req = VerifiedHubWasiBurstRequest {
        job: &dup_pin_job,
        hub_manifest: &valid_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: None,
        now_utc_secs: None,
    };
    assert!(
        target
            .prepare_verified_hub_wasi_burst(&mut fsm, true, true, &dup_pin_req)
            .is_err()
    );
    Ok(())
}

#[test]
fn verified_hub_wasi_plugin_burst_enforces_offline_sigstore_bundle()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_cluster::VerifiedHubWasiBurstRequest;
    use srx_policy::{
        OFFLINE_SIGSTORE_SCHEMA_VERSION, OfflineSigstoreTrustedRoot, TrustedSignerIdentity,
        ed25519_public_key_hex, sign_offline_sigstore_bundle,
    };
    use srx_proto::{HubArtifactClass, HubManifest, WasiCapabilityProof};
    use std::collections::BTreeSet;

    let id_str = "spiffe://sharbh.internal/ns/srx/sa/wasi-sigstore";
    let mut pins = SpiffePinRegistry::new();
    pins.pin(SpiffeId::parse(id_str)?, digest(0xEF))?;
    let target = K8sJobTarget::new(pins);
    let mut fsm = ClusterOfflineFsm::new();

    let artifact_hex = "ab".repeat(32);
    let other_hex = "cd".repeat(32);
    let forbid_cedar = r#"forbid (
    principal is Srx::Plugin,
    action == Srx::Action::"InvokeTool",
    resource == Srx::Tool::"forbidden.tool"
);"#;
    let forbid_sha256 = srx_policy::sha256_hex_lower(forbid_cedar.as_bytes());
    let caps = vec!["sharbh:core/cas-store@2.0.0".to_owned()];
    let allowlist: BTreeSet<String> = caps.iter().cloned().collect();

    let mut job = base_spec(TenantId::parse("tenant-a")?, id_str, digest(0xEF));
    job.runtime_class = "wasmtime".to_owned();
    job.image = format!("ghcr.io/tantrh/signed-plugin@sha256:{artifact_hex}");

    let make_manifest = |sha256: String| HubManifest {
        schema_version: 1,
        id: "acme/signed-plugin".to_owned(),
        class: HubArtifactClass::WasiPlugin,
        version: "2.0.0".to_owned(),
        license_spdx: "Apache-2.0".to_owned(),
        sha256: sha256.clone(),
        byte_size: 1024,
        chunk_size: 65_536,
        chunk_sha256s: vec![sha256],
        mirrors: vec![srx_proto::MirrorLocator {
            url: "https://hub.sharbh.dev/plugins/test-plugin.wasm".to_owned(),
            commit_oid: None,
            provider: "r2".to_owned(),
        }],
        canonical_chat_template: None,
        is_blind_holdout: false,
        wasi_capability_proof: Some(WasiCapabilityProof {
            wit_world: "sharbh:core/tool-provider@2.0.0".to_owned(),
            declared_capabilities: caps.clone(),
            cedar_policy_sha256: forbid_sha256.clone(),
            max_fuel_budget: 1_000_000,
            max_linear_memory_bytes: 1_048_576,
            max_wall_timeout_ms: 30_000,
            max_table_elements: 1024,
        }),
    };

    let signer_seed = [0x61u8; 32];
    let other_signer_seed = [0x62u8; 32];
    let tlog_seed = [0x71u8; 32];
    let signer_id = "repo:Tantrh/plugins";
    let tlog_id = "rekor-local-v1";
    let tlog_origin = "rekor.sharbh.internal/v1";
    let integrated_secs = 1_750_000_000_i64;
    let integrated_ns = integrated_secs * 1_000_000_000;

    let root = OfflineSigstoreTrustedRoot {
        schema_version: OFFLINE_SIGSTORE_SCHEMA_VERSION,
        tlog_id: tlog_id.to_owned(),
        tlog_origin: tlog_origin.to_owned(),
        tlog_public_key_hex: ed25519_public_key_hex(&tlog_seed)?,
        signer_identities: vec![TrustedSignerIdentity {
            id: signer_id.to_owned(),
            public_key_hex: ed25519_public_key_hex(&signer_seed)?,
            valid_from_secs: Some(1_700_000_000),
            valid_until_secs: Some(2_000_000_000),
        }],
    };
    let valid_bundle = sign_offline_sigstore_bundle(
        tlog_id,
        tlog_origin,
        signer_id,
        &artifact_hex,
        integrated_secs,
        &signer_seed,
        &tlog_seed,
        &[],
        0,
    )?;

    // 1. Valid bundle + pinned root succeeds and stamps Sigstore annotations.
    let valid_manifest = make_manifest(artifact_hex.clone());
    let ok_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &valid_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: Some((&valid_bundle, &root)),
        now_utc_secs: None,
    };
    let manifest = target
        .prepare_verified_hub_wasi_burst(&mut fsm, true, true, &ok_req)
        .map_err(|(_, reason)| reason)?;
    let ann = &manifest.job_json["metadata"]["annotations"];
    assert_eq!(ann["sharbh.dev/sigstore-signer-id"], signer_id);
    assert_eq!(ann["sharbh.dev/sigstore-tlog-id"], tlog_id);
    assert_eq!(
        ann["sharbh.dev/sigstore-rekor-integrated-ns"],
        integrated_ns.to_string()
    );
    assert_eq!(ann["sharbh.dev/sigstore-log-index"], "0");

    // 2. Uppercase hub_manifest.sha256 normalizes to match lowercase bundle digest.
    let upper_manifest = make_manifest(artifact_hex.to_ascii_uppercase());
    let upper_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &upper_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: Some((&valid_bundle, &root)),
        now_utc_secs: None,
    };
    assert!(
        target
            .prepare_verified_hub_wasi_burst(&mut fsm, true, true, &upper_req)
            .is_ok()
    );

    // 3. Tampered artifact_signature_hex fails closed.
    let mut tampered_bundle = valid_bundle.clone();
    tampered_bundle.artifact_signature_hex = "00".repeat(64);
    let tampered_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &valid_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: Some((&tampered_bundle, &root)),
        now_utc_secs: None,
    };
    assert!(matches!(
        target.prepare_verified_hub_wasi_burst(&mut fsm, true, true, &tampered_req),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // 4. Bundle signed for a different 64-hex artifact digest fails closed.
    let wrong_digest_bundle = sign_offline_sigstore_bundle(
        tlog_id,
        tlog_origin,
        signer_id,
        &other_hex,
        integrated_secs,
        &signer_seed,
        &tlog_seed,
        &[],
        0,
    )?;
    let wrong_digest_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &valid_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: Some((&wrong_digest_bundle, &root)),
        now_utc_secs: None,
    };
    assert!(matches!(
        target.prepare_verified_hub_wasi_burst(&mut fsm, true, true, &wrong_digest_req),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // 5. Mismatched/untrusted OfflineSigstoreTrustedRoot fails closed.
    let mut wrong_root = root.clone();
    wrong_root.signer_identities[0].public_key_hex = ed25519_public_key_hex(&other_signer_seed)?;
    let wrong_root_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &valid_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: Some((&valid_bundle, &wrong_root)),
        now_utc_secs: None,
    };
    assert!(matches!(
        target.prepare_verified_hub_wasi_burst(&mut fsm, true, true, &wrong_root_req),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // 6. Non-positive TUF CRL expires_utc_secs fails closed.
    let zero_exp_crl = srx_proto::TufRevocationMetadata {
        epoch: 10,
        expires_utc_secs: 0,
        revoked_key_ids: Vec::new(),
        revoked_manifest_sha256s: Vec::new(),
    };
    let zero_exp_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &valid_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: Some(&zero_exp_crl),
        sigstore: Some((&valid_bundle, &root)),
        now_utc_secs: None,
    };
    assert!(matches!(
        target.prepare_verified_hub_wasi_burst(&mut fsm, true, true, &zero_exp_req),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // 7. Revoked Sigstore signer ID, tlog ID, tlog pubkey, or signer pubkey fails closed.
    let decode_pk = |hex: &str| -> Result<[u8; 32], Box<dyn std::error::Error>> {
        if hex.len() != 64 {
            return Err("expected 64 hex chars".into());
        }
        let mut out = [0u8; 32];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)?;
        }
        Ok(out)
    };
    let signer_pk_fp =
        srx_policy::sha256_hex_lower(&decode_pk(&root.signer_identities[0].public_key_hex)?);
    let tlog_pk_fp = srx_policy::sha256_hex_lower(&decode_pk(&root.tlog_public_key_hex)?);
    for revoked_id in [
        signer_id.to_owned(),
        tlog_id.to_owned(),
        root.tlog_public_key_hex.clone(),
        root.signer_identities[0].public_key_hex.clone(),
        format!(
            "SIGSTORE:{}",
            root.signer_identities[0]
                .public_key_hex
                .to_ascii_uppercase()
        ),
        format!("sha256:{signer_pk_fp}"),
        format!("sigstore:sha256:{tlog_pk_fp}"),
    ] {
        let rev_crl = srx_proto::TufRevocationMetadata {
            epoch: 11,
            expires_utc_secs: 4_102_444_800,
            revoked_key_ids: vec![revoked_id],
            revoked_manifest_sha256s: Vec::new(),
        };
        let rev_req = VerifiedHubWasiBurstRequest {
            job: &job,
            hub_manifest: &valid_manifest,
            cedar_policy_src: forbid_cedar,
            allowed_capabilities: &allowlist,
            allow_wasi_plugins: true,
            revocation: Some(&rev_crl),
            sigstore: Some((&valid_bundle, &root)),
            now_utc_secs: None,
        };
        assert!(matches!(
            target.prepare_verified_hub_wasi_burst(&mut fsm, true, true, &rev_req),
            Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
        ));
    }

    // 8. Non-positive now_utc_secs fails closed.
    let bad_clock_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &valid_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: Some((&valid_bundle, &root)),
        now_utc_secs: Some(0),
    };
    assert!(matches!(
        target.prepare_verified_hub_wasi_burst(&mut fsm, true, true, &bad_clock_req),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // 9. Expired TUF CRL relative to now_utc_secs fails closed.
    let expired_crl = srx_proto::TufRevocationMetadata {
        epoch: 12,
        expires_utc_secs: 1_760_000_000,
        revoked_key_ids: Vec::new(),
        revoked_manifest_sha256s: Vec::new(),
    };
    let expired_crl_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &valid_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: Some(&expired_crl),
        sigstore: Some((&valid_bundle, &root)),
        now_utc_secs: Some(1_760_000_000),
    };
    assert!(matches!(
        target.prepare_verified_hub_wasi_burst(&mut fsm, true, true, &expired_crl_req),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // 10. Future-dated Sigstore Rekor integrated time relative to now_utc_secs fails closed.
    let future_rekor_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &valid_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: None,
        sigstore: Some((&valid_bundle, &root)),
        now_utc_secs: Some(integrated_secs - 1),
    };
    assert!(matches!(
        target.prepare_verified_hub_wasi_burst(&mut fsm, true, true, &future_rekor_req),
        Err((HOLD_EXIT_CODE, HoldReason::InvalidJobSpec(_)))
    ));

    // 11. Valid now_utc_secs with fresh CRL and non-future Rekor entry succeeds and emits annotations.
    let fresh_crl = srx_proto::TufRevocationMetadata {
        epoch: 13,
        expires_utc_secs: 1_800_000_000,
        revoked_key_ids: Vec::new(),
        revoked_manifest_sha256s: Vec::new(),
    };
    let timed_ok_req = VerifiedHubWasiBurstRequest {
        job: &job,
        hub_manifest: &valid_manifest,
        cedar_policy_src: forbid_cedar,
        allowed_capabilities: &allowlist,
        allow_wasi_plugins: true,
        revocation: Some(&fresh_crl),
        sigstore: Some((&valid_bundle, &root)),
        now_utc_secs: Some(1_755_000_000),
    };
    let timed_manifest = target
        .prepare_verified_hub_wasi_burst(&mut fsm, true, true, &timed_ok_req)
        .map_err(|(_, reason)| reason)?;
    let timed_ann = &timed_manifest.job_json["metadata"]["annotations"];
    assert_eq!(timed_ann["sharbh.dev/sigstore-signer-id"], signer_id);
    assert_eq!(timed_ann["sharbh.dev/sigstore-tlog-id"], tlog_id);
    assert_eq!(
        timed_ann["sharbh.dev/sigstore-rekor-integrated-ns"],
        integrated_ns.to_string()
    );
    assert_eq!(timed_ann["sharbh.dev/sigstore-log-index"], "0");
    Ok(())
}
