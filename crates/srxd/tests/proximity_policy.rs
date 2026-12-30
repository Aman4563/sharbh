#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Proximity decisions use the daemon's active policy set: baseline, org overlays, and bundles.

use ed25519_dalek::SigningKey;
use sha2::{Digest, Sha256};
use srx_policy::{OrgQuorumTrustRoot, sign_org_mdm_v2};
use srx_proto::{
    CMD_ORG_MDM_RELOAD, CMD_POLICY_BUNDLE_RELOAD, OrgMdmEnvelopeV2, PolicyBundleReloadReq,
    ProtoVersion, RpcEnvelope, SocketPlane, rpc_kind,
};
use srxd::{
    DaemonConfig, DaemonError, DaemonRuntime, ProximityEnableReq, ProximityEnqueueReq,
    ProximityStatusDto,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const FORBID_PROXIMITY: &str =
    "forbid (principal, action == Srx::Action::\"ProximitySync\", resource);\n";

const FORBID_AGENT_WRITE: &str = "forbid (principal, action == Srx::Action::\"WriteFile\", \
     resource) when { principal is Srx::Agent };\n";

struct TempDirs {
    base: PathBuf,
}

impl TempDirs {
    fn new(tag: &str) -> Result<Self, std::io::Error> {
        let base =
            std::env::temp_dir().join(format!("srxd-prox-pol-{tag}-{}", uuid::Uuid::now_v7()));
        fs::create_dir_all(base.join("state"))?;
        fs::create_dir_all(base.join("work"))?;
        Ok(Self { base })
    }

    fn open(&self) -> Result<DaemonRuntime, DaemonError> {
        let mut config = DaemonConfig::zero_config(self.base.join("state"), self.base.join("work"));
        config.cli_overrides_jcs = Some(r#"{"egress":"LanVpnMesh"}"#.to_owned());
        DaemonRuntime::open(config)
    }
}

impl Drop for TempDirs {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

fn call<T: serde::Serialize>(
    rt: &DaemonRuntime,
    plane: SocketPlane,
    kind: u16,
    body: &T,
) -> Result<Result<Vec<u8>, DaemonError>, serde_json::Error> {
    let env = RpcEnvelope {
        proto_version: ProtoVersion::CURRENT,
        kind,
        body_bytes: serde_json::to_vec(body)?,
        ext_bytes: Vec::new(),
    };
    Ok(rt.handle_rpc(plane, &env).map(|(bytes, _)| bytes))
}

fn apply_bundle(rt: &DaemonRuntime, bundle: &str) -> TestResult {
    let req = PolicyBundleReloadReq {
        bundle: bundle.to_owned(),
        bundle_sha256: Sha256::digest(bundle.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
    };
    call(rt, SocketPlane::Admin, CMD_POLICY_BUNDLE_RELOAD, &req)??;
    Ok(())
}

fn enable(rt: &DaemonRuntime) -> Result<Result<Vec<u8>, DaemonError>, serde_json::Error> {
    call(
        rt,
        SocketPlane::Client,
        rpc_kind::CMD_PROXIMITY_ENABLE,
        &ProximityEnableReq {
            ttl_secs: Some(300),
        },
    )
}

fn is_active(rt: &DaemonRuntime) -> Result<bool, Box<dyn std::error::Error>> {
    let bytes = call(rt, SocketPlane::Client, rpc_kind::CMD_PROXIMITY_STATUS, &())??;
    let status: ProximityStatusDto = serde_json::from_slice(&bytes)?;
    Ok(status.active)
}

fn assert_denied(result: Result<Vec<u8>, DaemonError>) {
    match result {
        Err(DaemonError::BadRequest(msg)) => {
            assert!(msg.contains("denied by policy"), "unexpected reason: {msg}");
        }
        other => panic!("expected a policy denial, got {other:?}"),
    }
}

#[test]
fn a_forbid_bundle_denies_proximity_enable_also_after_a_restart() -> TestResult {
    let dirs = TempDirs::new("bundle")?;
    let rt = dirs.open()?;
    apply_bundle(&rt, FORBID_PROXIMITY)?;

    assert_denied(enable(&rt)?);
    assert!(!is_active(&rt)?);

    drop(rt);
    let restarted = dirs.open()?;
    assert_denied(enable(&restarted)?);
    Ok(())
}

#[test]
fn a_forbid_bundle_stops_an_active_session() -> TestResult {
    let dirs = TempDirs::new("active")?;
    let rt = dirs.open()?;
    enable(&rt)??;
    assert!(is_active(&rt)?);

    apply_bundle(&rt, FORBID_PROXIMITY)?;

    assert!(!is_active(&rt)?);
    let enqueue = call(
        &rt,
        SocketPlane::Client,
        rpc_kind::CMD_PROXIMITY_ENQUEUE,
        &ProximityEnqueueReq {
            byte_len: 128,
            confirm_large: false,
            change_id: None,
        },
    )?;
    assert!(matches!(enqueue, Err(DaemonError::BadRequest(_))));
    Ok(())
}

#[test]
fn an_unrelated_bundle_keeps_the_active_session() -> TestResult {
    let dirs = TempDirs::new("unrelated")?;
    let rt = dirs.open()?;
    enable(&rt)??;

    apply_bundle(&rt, FORBID_AGENT_WRITE)?;

    assert!(is_active(&rt)?);
    Ok(())
}

#[test]
fn an_org_overlay_on_disk_denies_proximity_enable() -> TestResult {
    let dirs = TempDirs::new("overlay")?;
    fs::write(
        dirs.base.join("state").join("org-overlays.json"),
        serde_json::to_vec(&serde_json::json!({
            "schema_ver": 1,
            "overlays": { "acme": FORBID_PROXIMITY },
        }))?,
    )?;
    let rt = dirs.open()?;

    assert_denied(enable(&rt)?);
    Ok(())
}

#[test]
fn an_org_mdm_reload_stops_an_active_session() -> TestResult {
    let dirs = TempDirs::new("mdm")?;
    let rt = dirs.open()?;
    let k1 = SigningKey::from_bytes(&[0x11u8; 32]);
    let k2 = SigningKey::from_bytes(&[0x22u8; 32]);
    let k3 = SigningKey::from_bytes(&[0x33u8; 32]);
    let mut keys = BTreeMap::new();
    for (id, key) in [("k1", &k1), ("k2", &k2), ("k3", &k3)] {
        keys.insert(id.to_owned(), key.verifying_key().to_bytes());
    }
    rt.register_org_quorum_root(
        "acme",
        OrgQuorumTrustRoot {
            signer_set_epoch: 1,
            keys,
        },
    )?;
    enable(&rt)??;
    assert!(is_active(&rt)?);

    let mut reload = OrgMdmEnvelopeV2 {
        schema_ver: 2,
        org_scope: "acme".to_owned(),
        signer_set_epoch: 1,
        policy_epoch: 1,
        not_after_ns: i64::MAX / 4,
        max_wall_ns: 86_400_000_000_000,
        cedar_payload: FORBID_PROXIMITY.to_owned(),
        signatures: Vec::new(),
    };
    reload.signatures = vec![
        sign_org_mdm_v2(&reload, "k1", &k1),
        sign_org_mdm_v2(&reload, "k2", &k2),
    ];
    call(&rt, SocketPlane::Admin, CMD_ORG_MDM_RELOAD, &reload)??;

    assert!(!is_active(&rt)?);
    assert_denied(enable(&rt)?);
    Ok(())
}
