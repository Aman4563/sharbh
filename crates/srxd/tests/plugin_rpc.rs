#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Integration tests for `srxd` plugin RPC (`0x0F01..=0x0F08`), `--safe-mode`,
//! `Cedar` approval invariants (`TvKiosk`/Agent blocked), and CRL cancel tokens.

use srx_proto::{
    PluginActionReq, PluginActionResp, PluginApproveReq, PluginExplainResp, PluginInstallReq,
    PluginLifecycleState, PluginListResp, PluginRevocationTargetKind, PluginRevokeReq,
    ProtoVersion, RpcEnvelope, SocketPlane, SurfaceKind, TrustRank, rpc_kind,
};
use srxd::{DaemonConfig, DaemonRuntime};
use std::path::PathBuf;
use uuid::Uuid;

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("srxd-plugin-{tag}-{}", Uuid::now_v7()));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn make_env<T: serde::Serialize>(kind: u16, body: &T) -> Result<RpcEnvelope, serde_json::Error> {
    Ok(RpcEnvelope {
        proto_version: ProtoVersion { major: 1, minor: 0 },
        kind,
        ext_bytes: Vec::new(),
        body_bytes: serde_json::to_vec(body)?,
    })
}

#[test]
fn plugin_rpc_lifecycle_safe_mode_cedar_and_cancel_token() -> Result<(), Box<dyn std::error::Error>>
{
    let state_dir = temp_dir("state");
    let workspace = temp_dir("ws");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;
    let digest = format!("blake3:{}", "ab".repeat(32));

    // Worker plane is rejected on mutating plugin RPCs.
    let install_req = PluginInstallReq {
        plugin_id: "acme/lint".to_owned(),
        bundle_cas_digest: digest.clone(),
        manifest_jcs_sha256: format!("sha256:{}", "cd".repeat(32)),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-lint".to_owned(),
        tap_id: None,
        activate: true,
        signer_key_pin: None,
    };
    let install_env = make_env(rpc_kind::PLUGIN_INSTALL, &install_req)?;
    assert!(rt.handle_rpc(SocketPlane::Worker, &install_env).is_err());

    // Client installs and activates plugin.
    let (resp_bytes, _) = rt.handle_rpc(SocketPlane::Client, &install_env)?;
    let resp: PluginActionResp = serde_json::from_slice(&resp_bytes)?;
    assert_eq!(resp.state, PluginLifecycleState::Active);
    assert!(!rt.is_plugin_cancelled("acme/lint"));

    // List reports active plugin with UnboundLocal CRL state.
    let list_env = RpcEnvelope {
        proto_version: ProtoVersion { major: 1, minor: 0 },
        kind: rpc_kind::PLUGIN_LIST,
        ext_bytes: Vec::new(),
        body_bytes: Vec::new(),
    };
    let (list_bytes, _) = rt.handle_rpc(SocketPlane::Client, &list_env)?;
    let list: PluginListResp = serde_json::from_slice(&list_bytes)?;
    assert!(!list.safe_mode);
    assert_eq!(list.plugins.len(), 1);
    assert_eq!(list.plugins[0].plugin_id, "acme/lint");

    // Approve denies Agent and Peer(TvKiosk), permits Human on Cli.
    let agent_approve = PluginApproveReq {
        repo_root_hash_hex: "11".repeat(32),
        plugin_id: "acme/lint".to_owned(),
        bundle_cas_digest: digest.clone(),
        capability_set_sha256: format!("sha256:{}", "22".repeat(32)),
        signer_key_pin: None,
        approval_surface: SurfaceKind::Cli,
        approved_by: "agent-1".to_owned(),
        principal_kind: "Agent".to_owned(),
    };
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_APPROVE, &agent_approve)?
        )
        .is_err()
    );
    let tv_approve = PluginApproveReq {
        principal_kind: "Peer".to_owned(),
        approved_by: "kiosk-1".to_owned(),
        approval_surface: SurfaceKind::TvKiosk,
        ..agent_approve.clone()
    };
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_APPROVE, &tv_approve)?
        )
        .is_err()
    );
    let human_approve = PluginApproveReq {
        principal_kind: "User".to_owned(),
        approved_by: "sarvex".to_owned(),
        approval_surface: SurfaceKind::Cli,
        ..agent_approve
    };
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_APPROVE, &human_approve)?
        )
        .is_ok()
    );

    // Explain returns Cedar decision and policy IDs.
    let (exp_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(
            rpc_kind::PLUGIN_EXPLAIN,
            &PluginActionReq {
                plugin_id: "acme/lint".to_owned(),
            },
        )?,
    )?;
    let explain: PluginExplainResp = serde_json::from_slice(&exp_bytes)?;
    assert_eq!(explain.plugin.plugin_id, "acme/lint");

    // Disable -> Enable -> Revoke (cancel token fires!) -> Remove.
    let act = PluginActionReq {
        plugin_id: "acme/lint".to_owned(),
    };
    let (dis_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_DISABLE, &act)?,
    )?;
    assert_eq!(
        serde_json::from_slice::<PluginActionResp>(&dis_bytes)?.state,
        PluginLifecycleState::Disabled
    );
    let (en_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_ENABLE, &act)?,
    )?;
    assert_eq!(
        serde_json::from_slice::<PluginActionResp>(&en_bytes)?.state,
        PluginLifecycleState::Active
    );
    assert!(!rt.is_plugin_cancelled("acme/lint"));

    let (rev_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(
            rpc_kind::PLUGIN_REVOKE,
            &PluginRevokeReq {
                target_kind: PluginRevocationTargetKind::PluginId,
                target_value: "acme/lint".to_owned(),
                epoch: 1,
                reason: "emergency-test".to_owned(),
                tap_id: "local".to_owned(),
                expires_ns: None,
            },
        )?,
    )?;
    let rev: PluginActionResp = serde_json::from_slice(&rev_bytes)?;
    assert_eq!(rev.state, PluginLifecycleState::Revoked);
    assert_eq!(rev.revoked_count, 1);
    assert!(rt.is_plugin_cancelled("acme/lint"));

    let (rm_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_REMOVE, &act)?,
    )?;
    assert_eq!(
        serde_json::from_slice::<PluginActionResp>(&rm_bytes)?.state,
        PluginLifecycleState::Purged
    );

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&workspace);

    // Safe mode refuses plugin activation and enable.
    let safe_state = temp_dir("safe-state");
    let safe_ws = temp_dir("safe-ws");
    let mut cfg = DaemonConfig::zero_config(safe_state.clone(), safe_ws.clone());
    cfg.safe_mode = true;
    let safe_rt = DaemonRuntime::open(cfg)?;
    assert!(safe_rt.status()?.safe_mode);
    assert!(
        safe_rt
            .handle_rpc(SocketPlane::Client, &install_env)
            .is_err()
    );
    let dormant_install = PluginInstallReq {
        activate: false,
        ..install_req
    };
    assert!(
        safe_rt
            .handle_rpc(
                SocketPlane::Client,
                &make_env(rpc_kind::PLUGIN_INSTALL, &dormant_install)?
            )
            .is_ok()
    );
    assert!(
        safe_rt
            .handle_rpc(
                SocketPlane::Client,
                &make_env(rpc_kind::PLUGIN_ENABLE, &act)?
            )
            .is_err()
    );

    drop(safe_rt);
    let _ = std::fs::remove_dir_all(&safe_state);
    let _ = std::fs::remove_dir_all(&safe_ws);
    Ok(())
}

#[test]
fn plugin_rpc_rejects_malformed_ids_scopes_digests_and_bidi()
-> Result<(), Box<dyn std::error::Error>> {
    let state_dir = temp_dir("bad-input-state");
    let workspace = temp_dir("bad-input-ws");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;
    let valid_digest = format!("blake3:{}", "ab".repeat(32));
    let base_install = PluginInstallReq {
        plugin_id: "acme/lint".to_owned(),
        bundle_cas_digest: valid_digest,
        manifest_jcs_sha256: format!("sha256:{}", "cd".repeat(32)),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-lint".to_owned(),
        tap_id: None,
        activate: false,
        signer_key_pin: None,
    };

    for bad_id in [
        "../evil",
        "Acme/lint",
        "acme/a..b",
        "acme/bad\u{202E}id",
        "noslash",
    ] {
        let mut req = base_install.clone();
        req.plugin_id = bad_id.to_owned();
        assert!(
            rt.handle_rpc(
                SocketPlane::Client,
                &make_env(rpc_kind::PLUGIN_INSTALL, &req)?
            )
            .is_err(),
            "expected bad plugin_id {bad_id:?} to fail"
        );
    }

    let mut bad_digest = base_install.clone();
    bad_digest.bundle_cas_digest = "md5:deadbeef".to_owned();
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_INSTALL, &bad_digest)?
        )
        .is_err()
    );

    let mut bad_scope = base_install;
    bad_scope.scope = "UntrustedRoot".to_owned();
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_INSTALL, &bad_scope)?
        )
        .is_err()
    );

    let bad_revoke = PluginRevokeReq {
        target_kind: PluginRevocationTargetKind::PluginId,
        target_value: "acme/lint".to_owned(),
        epoch: 1,
        reason: "spoof\u{202E}reason".to_owned(),
        tap_id: "local".to_owned(),
        expires_ns: None,
    };
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_REVOKE, &bad_revoke)?
        )
        .is_err()
    );

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&workspace);
    Ok(())
}

#[test]
fn plugin_rpc_ui_slot_patch_list_and_five_fault_quarantine_eviction()
-> Result<(), Box<dyn std::error::Error>> {
    use srx_proto::{
        PluginFaultPushReq, PluginFaultPushResp, PluginUiSlotListResp, PluginUiSlotPatchReq,
        UiSlotNode, UiSlotTree,
    };

    let state_dir = temp_dir("slot-fault-state");
    let workspace = temp_dir("slot-fault-ws");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;
    let digest = format!("blake3:{}", "ef".repeat(32));

    let install_req = PluginInstallReq {
        plugin_id: "acme/slot-demo".to_owned(),
        bundle_cas_digest: digest.clone(),
        manifest_jcs_sha256: format!("sha256:{}", "cd".repeat(32)),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-slot-demo".to_owned(),
        tap_id: None,
        activate: true,
        signer_key_pin: None,
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_INSTALL, &install_req)?,
    )?;

    let slot = UiSlotTree {
        schema_version: 1,
        plugin_id: "acme/slot-demo".to_owned(),
        slot_id: "status".to_owned(),
        title: "Slot Demo".to_owned(),
        nodes: vec![UiSlotNode::Text("Healthy".to_owned())],
    };

    // Mismatched plugin_id and BiDi title must fail closed.
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(
                rpc_kind::PLUGIN_UI_SLOT_PATCH,
                &PluginUiSlotPatchReq {
                    plugin_id: "acme/other".to_owned(),
                    slot: slot.clone(),
                },
            )?
        )
        .is_err()
    );
    let mut bidi_slot = slot.clone();
    bidi_slot.title = "bad\u{202E}title".to_owned();
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(
                rpc_kind::PLUGIN_UI_SLOT_PATCH,
                &PluginUiSlotPatchReq {
                    plugin_id: "acme/slot-demo".to_owned(),
                    slot: bidi_slot,
                },
            )?
        )
        .is_err()
    );

    // Valid slot publishes and is visible via PLUGIN_UI_SLOT_LIST (0x0F0B).
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(
            rpc_kind::PLUGIN_UI_SLOT_PATCH,
            &PluginUiSlotPatchReq {
                plugin_id: "acme/slot-demo".to_owned(),
                slot,
            },
        )?,
    )?;
    let (list_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &RpcEnvelope {
            proto_version: ProtoVersion { major: 1, minor: 0 },
            kind: rpc_kind::PLUGIN_UI_SLOT_LIST,
            ext_bytes: Vec::new(),
            body_bytes: Vec::new(),
        },
    )?;
    let listed: PluginUiSlotListResp = serde_json::from_slice(&list_bytes)?;
    assert!(!listed.safe_mode);
    assert_eq!(listed.slots.len(), 1);
    assert_eq!(listed.slots[0].plugin_id, "acme/slot-demo");

    // 5 faults via PLUGIN_STATE_PUSH (0x0F09) quarantine, cancel, and evict UI slots.
    let fault = PluginFaultPushReq {
        plugin_id: "acme/slot-demo".to_owned(),
        bundle_cas_digest: digest,
        reason: "oom".to_owned(),
    };
    for idx in 1..=4 {
        let (b, _) = rt.handle_rpc(
            SocketPlane::Worker,
            &make_env(rpc_kind::PLUGIN_STATE_PUSH, &fault)?,
        )?;
        let resp: PluginFaultPushResp = serde_json::from_slice(&b)?;
        assert_eq!(resp.crash_count, idx);
        assert!(!resp.quarantined);
    }
    let (b5, _) = rt.handle_rpc(
        SocketPlane::Worker,
        &make_env(rpc_kind::PLUGIN_STATE_PUSH, &fault)?,
    )?;
    let r5: PluginFaultPushResp = serde_json::from_slice(&b5)?;
    assert_eq!(r5.crash_count, 5);
    assert!(r5.quarantined);
    assert_eq!(r5.state, PluginLifecycleState::Quarantined);
    assert!(rt.is_plugin_cancelled("acme/slot-demo"));

    let (after_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &RpcEnvelope {
            proto_version: ProtoVersion { major: 1, minor: 0 },
            kind: rpc_kind::PLUGIN_UI_SLOT_LIST,
            ext_bytes: Vec::new(),
            body_bytes: Vec::new(),
        },
    )?;
    let after: PluginUiSlotListResp = serde_json::from_slice(&after_bytes)?;
    assert!(
        after.slots.is_empty(),
        "quarantined plugin slots must be evicted"
    );

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&workspace);
    Ok(())
}

#[test]
fn plugin_crl_gossip_ingest_enforces_tofu_pin_preserves_tuf_root_and_rejects_bad_clock()
-> Result<(), Box<dyn std::error::Error>> {
    use ed25519_dalek::SigningKey;
    use srx_kernel::collab::{PluginCrlGossipEnvelope, sign_plugin_crl_gossip};
    use srx_proto::{
        PluginCrlGossipIngestReq, PluginCrlGossipIngestResp, PluginUiSlotListResp,
        PluginUiSlotPatchReq, UiSlotNode, UiSlotTree,
    };
    use srx_store::{KernelStore, PluginTapRecord};

    let state_dir = temp_dir("crl-gossip-pin-state");
    let workspace = temp_dir("crl-gossip-pin-ws");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;

    let install_req = PluginInstallReq {
        plugin_id: "acme/gossip-demo".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "ab".repeat(32)),
        manifest_jcs_sha256: format!("sha256:{}", "cd".repeat(32)),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-gossip-demo".to_owned(),
        tap_id: None,
        activate: true,
        signer_key_pin: None,
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_INSTALL, &install_req)?,
    )?;
    let slot = UiSlotTree {
        schema_version: 1,
        plugin_id: "acme/gossip-demo".to_owned(),
        slot_id: "status".to_owned(),
        title: "Gossip Demo".to_owned(),
        nodes: vec![UiSlotNode::Text("Active".to_owned())],
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(
            rpc_kind::PLUGIN_UI_SLOT_PATCH,
            &PluginUiSlotPatchReq {
                plugin_id: "acme/gossip-demo".to_owned(),
                slot,
            },
        )?,
    )?;

    let hex_key = |k: &SigningKey| -> String {
        k.verifying_key()
            .to_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let key_a = SigningKey::from_bytes(&[0x11; 32]);
    let key_b = SigningKey::from_bytes(&[0x22; 32]);
    let pub_a_hex = hex_key(&key_a);
    let pub_b_hex = hex_key(&key_b);
    let now_ns = 1_800_000_000_000_000_000i64;

    let make_signed_env = |tap_id: &str,
                           epoch: u64,
                           revoked: Vec<String>,
                           key: &SigningKey|
     -> Result<String, Box<dyn std::error::Error>> {
        let mut env = PluginCrlGossipEnvelope {
            tap_id: tap_id.to_owned(),
            epoch,
            issued_ns: now_ns,
            expires_ns: now_ns + 3_600 * 1_000_000_000,
            revoked_plugin_ids: revoked,
            revoked_bundle_digests: Vec::new(),
            revoked_signer_pins: Vec::new(),
            signer_pubkey: [0u8; 32],
            sshsig_armor: String::new(),
        };
        sign_plugin_crl_gossip(&mut env, key)?;
        Ok(serde_json::to_string(&env)?)
    };

    let env_e1_a = make_signed_env("hub-pin", 1, Vec::new(), &key_a)?;

    // Scope 1: reject bad clocks and Worker plane, pin epoch 1 (key A), reject spoofed key B.
    for bad_now in [0i64, -1i64] {
        let bad_req = PluginCrlGossipIngestReq {
            tap_id: "hub-pin".to_owned(),
            trusted_pubkey_hex: pub_a_hex.clone(),
            envelope_json: env_e1_a.clone(),
            now_ns: Some(bad_now),
        };
        assert!(
            rt.handle_rpc(
                SocketPlane::Client,
                &make_env(rpc_kind::PLUGIN_CRL_GOSSIP_INGEST, &bad_req)?
            )
            .is_err(),
            "expected non-positive now_ns={bad_now} to fail"
        );
    }

    let e1_req = PluginCrlGossipIngestReq {
        tap_id: "hub-pin".to_owned(),
        trusted_pubkey_hex: pub_a_hex.clone(),
        envelope_json: env_e1_a,
        now_ns: Some(now_ns + 10),
    };
    assert!(
        rt.handle_rpc(
            SocketPlane::Worker,
            &make_env(rpc_kind::PLUGIN_CRL_GOSSIP_INGEST, &e1_req)?
        )
        .is_err()
    );

    let (e1_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_CRL_GOSSIP_INGEST, &e1_req)?,
    )?;
    let e1_resp: PluginCrlGossipIngestResp = serde_json::from_slice(&e1_bytes)?;
    assert_eq!(e1_resp.epoch, 1);

    let env_e2_b = make_signed_env("hub-pin", 2, vec!["acme/gossip-demo".to_owned()], &key_b)?;
    let e2_b_req = PluginCrlGossipIngestReq {
        tap_id: "hub-pin".to_owned(),
        trusted_pubkey_hex: pub_b_hex,
        envelope_json: env_e2_b,
        now_ns: Some(now_ns + 20),
    };
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_CRL_GOSSIP_INGEST, &e2_b_req)?
        )
        .is_err()
    );
    assert!(!rt.is_plugin_cancelled("acme/gossip-demo"));
    drop(rt);

    // Scope 2: verify TOFU pin & unchanged epoch, then seed a sha256: TUF tap root.
    let tuf_root = format!("sha256:{}", "ef".repeat(32));
    {
        let kernel = KernelStore::open(&state_dir.join("srx-kernel.db"))?;
        let pinned_tap = kernel
            .get_plugin_tap("hub-pin")?
            .ok_or("expected hub-pin tap to exist")?;
        assert_eq!(pinned_tap.trust_root_sha256, pub_a_hex);
        assert_eq!(pinned_tap.crl_epoch, 1);

        kernel.upsert_plugin_tap(&PluginTapRecord {
            tap_id: "hub-tuf".to_owned(),
            root_version: 3,
            snapshot_version: 4,
            timestamp_version: 5,
            crl_epoch: 1,
            last_verified_ns: now_ns,
            crl_expires_ns: now_ns + 1_000,
            trust_root_sha256: tuf_root.clone(),
        })?;
    }

    // Scope 3: reopen daemon, attach slot, revoke via key A (uppercase), and update hub-tuf.
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;
    let slot = UiSlotTree {
        schema_version: 1,
        plugin_id: "acme/gossip-demo".to_owned(),
        slot_id: "status".to_owned(),
        title: "Gossip Demo".to_owned(),
        nodes: vec![UiSlotNode::Text("Active".to_owned())],
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(
            rpc_kind::PLUGIN_UI_SLOT_PATCH,
            &PluginUiSlotPatchReq {
                plugin_id: "acme/gossip-demo".to_owned(),
                slot,
            },
        )?,
    )?;

    let env_e2_a = make_signed_env("hub-pin", 2, vec!["acme/gossip-demo".to_owned()], &key_a)?;
    let e2_a_req = PluginCrlGossipIngestReq {
        tap_id: "hub-pin".to_owned(),
        trusted_pubkey_hex: pub_a_hex.to_ascii_uppercase(),
        envelope_json: env_e2_a,
        now_ns: Some(now_ns + 30),
    };
    let (e2_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_CRL_GOSSIP_INGEST, &e2_a_req)?,
    )?;
    let e2_resp: PluginCrlGossipIngestResp = serde_json::from_slice(&e2_bytes)?;
    assert_eq!(e2_resp.epoch, 2);
    assert_eq!(e2_resp.revocations_recorded, 1);
    assert_eq!(e2_resp.plugins_revoked, 1);
    assert!(rt.is_plugin_cancelled("acme/gossip-demo"));

    let (after_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &RpcEnvelope {
            proto_version: ProtoVersion { major: 1, minor: 0 },
            kind: rpc_kind::PLUGIN_UI_SLOT_LIST,
            ext_bytes: Vec::new(),
            body_bytes: Vec::new(),
        },
    )?;
    let after: PluginUiSlotListResp = serde_json::from_slice(&after_bytes)?;
    assert!(after.slots.is_empty());

    let env_tuf_e2 = make_signed_env("hub-tuf", 2, Vec::new(), &key_a)?;
    let tuf_req = PluginCrlGossipIngestReq {
        tap_id: "hub-tuf".to_owned(),
        trusted_pubkey_hex: pub_a_hex.clone(),
        envelope_json: env_tuf_e2,
        now_ns: Some(now_ns + 40),
    };
    let (tuf_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_CRL_GOSSIP_INGEST, &tuf_req)?,
    )?;
    let tuf_resp: PluginCrlGossipIngestResp = serde_json::from_slice(&tuf_bytes)?;
    assert_eq!(tuf_resp.epoch, 2);
    drop(rt);

    // Scope 4: verify hub-pin epoch/pin and hub-tuf sha256: preservation persisted on disk.
    {
        let kernel = KernelStore::open(&state_dir.join("srx-kernel.db"))?;
        let final_pin = kernel
            .get_plugin_tap("hub-pin")?
            .ok_or("expected hub-pin tap to exist")?;
        assert_eq!(final_pin.trust_root_sha256, pub_a_hex);
        assert_eq!(final_pin.crl_epoch, 2);

        let updated_tuf = kernel
            .get_plugin_tap("hub-tuf")?
            .ok_or("expected hub-tuf tap to exist")?;
        assert_eq!(updated_tuf.crl_epoch, 2);
        assert_eq!(updated_tuf.trust_root_sha256, tuf_root);
    }

    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&workspace);
    Ok(())
}

#[test]
fn plugin_install_persists_signer_key_pin_blocks_revoked_signer_and_rejects_bad_revoke_expiry()
-> Result<(), Box<dyn std::error::Error>> {
    use ed25519_dalek::SigningKey;
    use srx_kernel::collab::{PluginCrlGossipEnvelope, sign_plugin_crl_gossip};
    use srx_proto::{
        PluginCrlGossipIngestReq, PluginCrlGossipIngestResp, PluginUiSlotListResp,
        PluginUiSlotPatchReq, UiSlotNode, UiSlotTree,
    };

    let state_dir = temp_dir("signer-pin-state");
    let workspace = temp_dir("signer-pin-ws");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;

    let bare_a = "1a".repeat(32);
    let pin_a = format!("sigstore:{bare_a}");
    let bare_b = "2b".repeat(32);
    let pin_b = format!("sigstore:{bare_b}");

    // 1. Reject BiDi signer_key_pin on PLUGIN_INSTALL.
    let bidi_install = PluginInstallReq {
        plugin_id: "acme/bidi-pin".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "aa".repeat(32)),
        manifest_jcs_sha256: format!("sha256:{}", "bb".repeat(32)),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-bidi-pin".to_owned(),
        tap_id: None,
        activate: true,
        signer_key_pin: Some("sigstore:bad\u{202E}pin".to_owned()),
    };
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_INSTALL, &bidi_install)?
        )
        .is_err()
    );

    // 2. Reject non-positive expires_ns on PLUGIN_REVOKE.
    for bad_exp in [0i64, -1i64] {
        let bad_revoke = PluginRevokeReq {
            target_kind: PluginRevocationTargetKind::SignerKeyPin,
            target_value: pin_a.clone(),
            epoch: 1,
            reason: "bad_exp".to_owned(),
            tap_id: "local".to_owned(),
            expires_ns: Some(bad_exp),
        };
        assert!(
            rt.handle_rpc(
                SocketPlane::Client,
                &make_env(rpc_kind::PLUGIN_REVOKE, &bad_revoke)?
            )
            .is_err(),
            "expected expires_ns={bad_exp} to fail"
        );
    }

    // 3. Install & activate acme/signed-one with pin_a and attach a UI slot.
    let install_one = PluginInstallReq {
        plugin_id: "acme/signed-one".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "11".repeat(32)),
        manifest_jcs_sha256: format!("sha256:{}", "22".repeat(32)),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-signed-one".to_owned(),
        tap_id: None,
        activate: true,
        signer_key_pin: Some(pin_a.clone()),
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_INSTALL, &install_one)?,
    )?;
    let slot_one = UiSlotTree {
        schema_version: 1,
        plugin_id: "acme/signed-one".to_owned(),
        slot_id: "status".to_owned(),
        title: "Signed One".to_owned(),
        nodes: vec![UiSlotNode::Text("OK".to_owned())],
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(
            rpc_kind::PLUGIN_UI_SLOT_PATCH,
            &PluginUiSlotPatchReq {
                plugin_id: "acme/signed-one".to_owned(),
                slot: slot_one,
            },
        )?,
    )?;

    // 4. CRL gossip revoking pin_a revokes, cancels, and evicts acme/signed-one's UI slot.
    let key = SigningKey::from_bytes(&[0x44; 32]);
    let pub_hex: String = key
        .verifying_key()
        .to_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let now_ns = 1_800_000_000_000_000_000i64;
    let mut env = PluginCrlGossipEnvelope {
        tap_id: "hub-signer".to_owned(),
        epoch: 1,
        issued_ns: now_ns,
        expires_ns: now_ns + 3_600 * 1_000_000_000,
        revoked_plugin_ids: Vec::new(),
        revoked_bundle_digests: Vec::new(),
        revoked_signer_pins: vec![bare_a.to_ascii_uppercase()],
        signer_pubkey: [0u8; 32],
        sshsig_armor: String::new(),
    };
    sign_plugin_crl_gossip(&mut env, &key)?;
    let gossip_req = PluginCrlGossipIngestReq {
        tap_id: "hub-signer".to_owned(),
        trusted_pubkey_hex: pub_hex,
        envelope_json: serde_json::to_string(&env)?,
        now_ns: Some(now_ns + 10),
    };
    let (g_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_CRL_GOSSIP_INGEST, &gossip_req)?,
    )?;
    let g_resp: PluginCrlGossipIngestResp = serde_json::from_slice(&g_bytes)?;
    assert_eq!(g_resp.plugins_revoked, 1);
    assert!(rt.is_plugin_cancelled("acme/signed-one"));
    let (after_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &RpcEnvelope {
            proto_version: ProtoVersion { major: 1, minor: 0 },
            kind: rpc_kind::PLUGIN_UI_SLOT_LIST,
            ext_bytes: Vec::new(),
            body_bytes: Vec::new(),
        },
    )?;
    let after: PluginUiSlotListResp = serde_json::from_slice(&after_bytes)?;
    assert!(after.slots.is_empty());

    // 5. Installing acme/signed-two with revoked pin_a fails closed.
    let install_two = PluginInstallReq {
        plugin_id: "acme/signed-two".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "33".repeat(32)),
        manifest_jcs_sha256: format!("sha256:{}", "44".repeat(32)),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-signed-two".to_owned(),
        tap_id: None,
        activate: true,
        signer_key_pin: Some(pin_a),
    };
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_INSTALL, &install_two)?
        )
        .is_err()
    );

    // 6. Bare-hex SignerKeyPin revocation cancels sigstore:<hex>-pinned plugin and blocks reinstall.
    let install_bare = PluginInstallReq {
        plugin_id: "acme/signed-bare".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "55".repeat(32)),
        manifest_jcs_sha256: format!("sha256:{}", "66".repeat(32)),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-signed-bare".to_owned(),
        tap_id: None,
        activate: true,
        signer_key_pin: Some(pin_b.clone()),
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_INSTALL, &install_bare)?,
    )?;
    let revoke_bare = PluginRevokeReq {
        target_kind: PluginRevocationTargetKind::SignerKeyPin,
        target_value: bare_b.to_ascii_uppercase(),
        epoch: 1,
        reason: "compromised_key".to_owned(),
        tap_id: "local".to_owned(),
        expires_ns: None,
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_REVOKE, &revoke_bare)?,
    )?;
    assert!(rt.is_plugin_cancelled("acme/signed-bare"));

    let install_bare_2 = PluginInstallReq {
        plugin_id: "acme/signed-bare-2".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "77".repeat(32)),
        manifest_jcs_sha256: format!("sha256:{}", "88".repeat(32)),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-signed-bare-2".to_owned(),
        tap_id: None,
        activate: true,
        signer_key_pin: Some(pin_b),
    };
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_INSTALL, &install_bare_2)?
        )
        .is_err()
    );

    // 7. Bare uppercase manifest_jcs_sha256 revocation cancels plugin, evicts UI slot, and blocks reinstall.
    let man_hex = "9a".repeat(32);
    let install_man = PluginInstallReq {
        plugin_id: "acme/man-rev".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "91".repeat(32)),
        manifest_jcs_sha256: format!("sha256:{man_hex}"),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-man-rev".to_owned(),
        tap_id: None,
        activate: true,
        signer_key_pin: None,
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_INSTALL, &install_man)?,
    )?;
    let slot_man = UiSlotTree {
        schema_version: 1,
        plugin_id: "acme/man-rev".to_owned(),
        slot_id: "status".to_owned(),
        title: "Manifest Rev".to_owned(),
        nodes: vec![UiSlotNode::Text("OK".to_owned())],
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(
            rpc_kind::PLUGIN_UI_SLOT_PATCH,
            &PluginUiSlotPatchReq {
                plugin_id: "acme/man-rev".to_owned(),
                slot: slot_man,
            },
        )?,
    )?;
    let revoke_man = PluginRevokeReq {
        target_kind: PluginRevocationTargetKind::BundleDigest,
        target_value: man_hex.to_ascii_uppercase(),
        epoch: 1,
        reason: "bad_manifest".to_owned(),
        tap_id: "local".to_owned(),
        expires_ns: None,
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_REVOKE, &revoke_man)?,
    )?;
    assert!(rt.is_plugin_cancelled("acme/man-rev"));
    let (after_man_bytes, _) = rt.handle_rpc(
        SocketPlane::Client,
        &RpcEnvelope {
            proto_version: ProtoVersion { major: 1, minor: 0 },
            kind: rpc_kind::PLUGIN_UI_SLOT_LIST,
            ext_bytes: Vec::new(),
            body_bytes: Vec::new(),
        },
    )?;
    let after_man: PluginUiSlotListResp = serde_json::from_slice(&after_man_bytes)?;
    assert!(after_man.slots.is_empty());

    let install_man_2 = PluginInstallReq {
        plugin_id: "acme/man-rev-2".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "92".repeat(32)),
        manifest_jcs_sha256: format!("sha256:{man_hex}"),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-man-rev-2".to_owned(),
        tap_id: None,
        activate: true,
        signer_key_pin: None,
    };
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_INSTALL, &install_man_2)?
        )
        .is_err()
    );

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&workspace);
    Ok(())
}

#[test]
fn plugin_rpc_signer_key_pin_revocation_is_symmetric_and_case_insensitive()
-> Result<(), Box<dyn std::error::Error>> {
    let state_dir = temp_dir("pin-sym-state");
    let workspace = temp_dir("pin-sym-ws");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;

    let bare_hex = "ab".repeat(32);
    let sigstore_upper = format!("SIGSTORE:{}", bare_hex.to_ascii_uppercase());
    let sigstore_lower = format!("sigstore:{bare_hex}");

    // Empty "sigstore:" / "sha256:" / "sigstore:sha256:" rejected on install and revoke.
    for empty_pin in [
        "sigstore:",
        "SIGSTORE:",
        "sha256:",
        "SHA256:",
        "sigstore:sha256:",
    ] {
        let bad_install = PluginInstallReq {
            plugin_id: "acme/empty-pin".to_owned(),
            bundle_cas_digest: format!("blake3:{}", "11".repeat(32)),
            manifest_jcs_sha256: format!("sha256:{}", "22".repeat(32)),
            scope: "UserGlobal".to_owned(),
            trust_rank: TrustRank::VerifiedArtifact,
            license_spdx: "MIT".to_owned(),
            source_uri: "file:///tmp/acme-empty".to_owned(),
            tap_id: None,
            activate: true,
            signer_key_pin: Some(empty_pin.to_owned()),
        };
        assert!(
            rt.handle_rpc(
                SocketPlane::Client,
                &make_env(rpc_kind::PLUGIN_INSTALL, &bad_install)?
            )
            .is_err()
        );
        let bad_revoke = PluginRevokeReq {
            target_kind: PluginRevocationTargetKind::SignerKeyPin,
            target_value: empty_pin.to_owned(),
            epoch: 1,
            reason: "empty".to_owned(),
            tap_id: "local".to_owned(),
            expires_ns: None,
        };
        assert!(
            rt.handle_rpc(
                SocketPlane::Client,
                &make_env(rpc_kind::PLUGIN_REVOKE, &bad_revoke)?
            )
            .is_err()
        );
    }

    // Install plugin A with bare hex pin, then revoke using SIGSTORE:<UPPER_HEX>.
    let install_a = PluginInstallReq {
        plugin_id: "acme/sym-a".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "33".repeat(32)),
        manifest_jcs_sha256: format!("sha256:{}", "44".repeat(32)),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-sym-a".to_owned(),
        tap_id: None,
        activate: true,
        signer_key_pin: Some(bare_hex.clone()),
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_INSTALL, &install_a)?,
    )?;

    let revoke_upper = PluginRevokeReq {
        target_kind: PluginRevocationTargetKind::SignerKeyPin,
        target_value: sigstore_upper,
        epoch: 1,
        reason: "compromised_key".to_owned(),
        tap_id: "local".to_owned(),
        expires_ns: None,
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_REVOKE, &revoke_upper)?,
    )?;
    assert!(rt.is_plugin_cancelled("acme/sym-a"));

    // Installing plugin B with either bare hex or sigstore:<hex> fails closed.
    for pin in [bare_hex, sigstore_lower] {
        let install_b = PluginInstallReq {
            plugin_id: "acme/sym-b".to_owned(),
            bundle_cas_digest: format!("blake3:{}", "55".repeat(32)),
            manifest_jcs_sha256: format!("sha256:{}", "66".repeat(32)),
            scope: "UserGlobal".to_owned(),
            trust_rank: TrustRank::VerifiedArtifact,
            license_spdx: "MIT".to_owned(),
            source_uri: "file:///tmp/acme-sym-b".to_owned(),
            tap_id: None,
            activate: true,
            signer_key_pin: Some(pin),
        };
        assert!(
            rt.handle_rpc(
                SocketPlane::Client,
                &make_env(rpc_kind::PLUGIN_INSTALL, &install_b)?
            )
            .is_err()
        );
    }

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&workspace);
    Ok(())
}

#[test]
fn plugin_rpc_revoke_fingerprint_mixed_case_digest_and_approve_stored_pin()
-> Result<(), Box<dyn std::error::Error>> {
    let state_dir = temp_dir("fp-rpc-state");
    let workspace = temp_dir("fp-rpc-ws");
    let rt = DaemonRuntime::open(DaemonConfig::zero_config(
        state_dir.clone(),
        workspace.clone(),
    ))?;

    let pk = [0x93u8; 32];
    let pk_hex: String = pk.iter().map(|b| format!("{b:02x}")).collect();
    let pk_fp = srx_policy::sha256_hex_lower(&pk);
    let man_hex = "c4".repeat(32);

    // 1. Live revoke via sha256:<pk_fp> cancels sigstore:<pk_hex> plugin and blocks approve(pin=None).
    let install_fp = PluginInstallReq {
        plugin_id: "acme/fp-rpc".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "71".repeat(32)),
        manifest_jcs_sha256: format!("sha256:{}", "72".repeat(32)),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-fp-rpc".to_owned(),
        tap_id: None,
        activate: true,
        signer_key_pin: Some(format!("sigstore:{pk_hex}")),
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_INSTALL, &install_fp)?,
    )?;
    let revoke_fp = PluginRevokeReq {
        target_kind: PluginRevocationTargetKind::SignerKeyPin,
        target_value: format!("sha256:{pk_fp}"),
        epoch: 1,
        reason: "fp_compromised".to_owned(),
        tap_id: "local".to_owned(),
        expires_ns: None,
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_REVOKE, &revoke_fp)?,
    )?;
    assert!(rt.is_plugin_cancelled("acme/fp-rpc"));

    let approve_without_pin = PluginApproveReq {
        repo_root_hash_hex: "11".repeat(32),
        plugin_id: "acme/fp-rpc".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "71".repeat(32)),
        capability_set_sha256: format!("sha256:{}", "73".repeat(32)),
        signer_key_pin: None,
        approval_surface: SurfaceKind::Cli,
        approved_by: "sarvex".to_owned(),
        principal_kind: "User".to_owned(),
    };
    assert!(
        rt.handle_rpc(
            SocketPlane::Client,
            &make_env(rpc_kind::PLUGIN_APPROVE, &approve_without_pin)?
        )
        .is_err()
    );

    // 2. Live revoke via mixed-case Sha256:<UPPER> cancels matching manifest_jcs_sha256 plugin.
    let install_mixed = PluginInstallReq {
        plugin_id: "acme/mixed-dig".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "81".repeat(32)),
        manifest_jcs_sha256: format!("sha256:{man_hex}"),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-mixed-dig".to_owned(),
        tap_id: None,
        activate: true,
        signer_key_pin: None,
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_INSTALL, &install_mixed)?,
    )?;
    let revoke_mixed = PluginRevokeReq {
        target_kind: PluginRevocationTargetKind::BundleDigest,
        target_value: format!("Sha256:{}", man_hex.to_ascii_uppercase()),
        epoch: 1,
        reason: "mixed_digest".to_owned(),
        tap_id: "local".to_owned(),
        expires_ns: None,
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_REVOKE, &revoke_mixed)?,
    )?;
    assert!(rt.is_plugin_cancelled("acme/mixed-dig"));

    // 3. Non-hex OIDC subject matching stays exact-case on live revoke.
    let install_subj = PluginInstallReq {
        plugin_id: "acme/subj-case".to_owned(),
        bundle_cas_digest: format!("blake3:{}", "91".repeat(32)),
        manifest_jcs_sha256: format!("sha256:{}", "92".repeat(32)),
        scope: "UserGlobal".to_owned(),
        trust_rank: TrustRank::VerifiedArtifact,
        license_spdx: "MIT".to_owned(),
        source_uri: "file:///tmp/acme-subj-case".to_owned(),
        tap_id: None,
        activate: true,
        signer_key_pin: Some("release@sharbh.test".to_owned()),
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_INSTALL, &install_subj)?,
    )?;
    let revoke_wrong_case = PluginRevokeReq {
        target_kind: PluginRevocationTargetKind::SignerKeyPin,
        target_value: "Release@sharbh.test".to_owned(),
        epoch: 1,
        reason: "wrong_case".to_owned(),
        tap_id: "local".to_owned(),
        expires_ns: None,
    };
    rt.handle_rpc(
        SocketPlane::Client,
        &make_env(rpc_kind::PLUGIN_REVOKE, &revoke_wrong_case)?,
    )?;
    assert!(!rt.is_plugin_cancelled("acme/subj-case"));

    drop(rt);
    let _ = std::fs::remove_dir_all(&state_dir);
    let _ = std::fs::remove_dir_all(&workspace);
    Ok(())
}
