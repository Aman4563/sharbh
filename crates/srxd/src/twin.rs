//! Daemon RPC handlers for `RFC-C2` stateful runtime twins (`0x0D99..=0x0D9C`).
//!
//! Runs strictly in `L0` (`srxd`) with zero hypervisor, `srx-telemetry`, or `srx-verify` crates.
//! Delegates execution through [`srx_sandbox::RuntimeTwinProvider`], enforces `Cedar`
//! `inv-twin-*` invariants, reuses `cas_pins` (`"runtime_twin"`), `worktree_leases`, and frozen
//! `srx-audit.db` v1 (`"srx_twin_v1"`).

use crate::{DaemonError, DaemonRuntime};
use srx_kernel::{TWIN_EXT_SCHEMA_VER, TwinExtV1};
use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, EgressTier, PolicyContext, PolicyRequest, PolicyVerdict,
    SandboxTier, SessionId, SurfaceKind, TrustRank, TwinPolicyContext,
};
use srx_proto::{
    EXT_CAP_TWIN_V1, MAX_CONCURRENT_LAPTOP_TWINS, SocketPlane, TwinBackendKind, TwinDiffVerdict,
    TwinLifecycleState, TwinReplayStepReq, TwinReplayStepResp, TwinSnapshotDiffReq,
    TwinSnapshotDiffResp, TwinSpawnReq, TwinSpawnResp, TwinStatusEntry, TwinTeardownReq,
    TwinTeardownResp, rpc_kind,
};
use srx_sandbox::{
    RuntimeTwinProvider, TwinInfraError, TwinProviderHandle, TwinSpawnRequest, TwinStepRequest,
    verify_fork_reseed_barrier,
};
use srx_sys::{OsClock, SystemClock};
use std::collections::{BTreeMap, BTreeSet};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::time::Instant;
use uuid::Uuid;

/// Runtime record tracked for one spawned or recently stopped twin handle.
#[derive(Debug, Clone)]
pub struct ActiveTwinRecord {
    pub handle: TwinProviderHandle,
    pub repro_id: [u8; 16],
    pub lease_id: [u8; 16],
    pub skeleton_blake3: [u8; 32],
    pub state: TwinLifecycleState,
    pub spawned_at: Instant,
    pub last_state_digest: [u8; 32],
    pub last_reproduced_failure: bool,
    pub last_infra_diverged: bool,
    pub last_entries: BTreeMap<String, String>,
}

/// Thread-safe registry isolated from `Lane::Sandbox` so `Lane::Control` teardown never stalls.
#[derive(Default)]
pub struct TwinRegistry {
    records: Mutex<BTreeMap<[u8; 16], ActiveTwinRecord>>,
}

impl TwinRegistry {
    /// Returns the number of currently active VM twins.
    pub fn active_count(&self) -> usize {
        self.records
            .lock()
            .map(|m| {
                m.values()
                    .filter(|r| r.state == TwinLifecycleState::Active)
                    .count()
            })
            .unwrap_or(MAX_CONCURRENT_LAPTOP_TWINS)
    }

    /// Returns read-only summaries for CLI, TUI, Desktop, Web, Mobile, and TV surfaces.
    pub fn list_status(&self) -> Vec<TwinStatusEntry> {
        let Ok(guard) = self.records.lock() else {
            return Vec::new();
        };
        guard
            .values()
            .map(|r| TwinStatusEntry {
                twin_id: r.handle.twin_id,
                repro_id: r.repro_id,
                backend: r.handle.backend,
                state: r.state,
                memory_mib: r.handle.memory_mib,
                elapsed_ms: u64::try_from(r.spawned_at.elapsed().as_millis()).unwrap_or(u64::MAX),
                skeleton_blake3: r.skeleton_blake3,
            })
            .collect()
    }
}

/// Verifies that the peer negotiated [`EXT_CAP_TWIN_V1`] inside `EXT_TAG_CAP_EXT_V2`.
pub fn require_twin_cap(negotiated_caps: &[String]) -> Result<(), DaemonError> {
    if negotiated_caps.iter().any(|tok| tok == EXT_CAP_TWIN_V1) {
        return Ok(());
    }
    Err(DaemonError::BadRequest(format!(
        "peer omitted required capability token '{EXT_CAP_TWIN_V1}'"
    )))
}

fn lower_hex_32(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn twin_policy_request(
    plane: SocketPlane,
    actor: &str,
    action: &str,
    egress_tier: EgressTier,
) -> PolicyRequest {
    let principal_type = match plane {
        SocketPlane::Worker => "Worker",
        SocketPlane::Client | SocketPlane::Admin => "User",
    };
    PolicyRequest {
        principal_type: principal_type.to_owned(),
        principal_id: actor.to_owned(),
        action: action.to_owned(),
        resource_type: "Repo".to_owned(),
        resource_id: "sharbh".to_owned(),
        context: PolicyContext {
            session_id: SessionId([0u8; 16]),
            autonomy_mode: AutonomyMode::PairXp,
            sandbox_tier: SandboxTier::Tier1MicroVm,
            egress_tier,
            agent_mode: AgentMode::Build,
            tainted_by_untrusted_read: false,
            action_consumes_tainted_input: false,
            target_is_pinned_llm_provider: false,
            source_trust_rank: TrustRank::OperatorSigned,
            action_risk: ActionRisk::LocalReversible,
            human_approved: true,
            hardware_biometric_verified: false,
            voice_confirmed: false,
            has_verified_tier3_override: false,
            pinned_allowlist_match: true,
            room_shared: false,
            scrubbed_clean: true,
            surface_kind: SurfaceKind::Cli,
            peer_role: "Operator".to_owned(),
            peer_verified: true,
            peer_revoked: false,
            target_url_scheme: None,
            target_url_host: None,
            target_url_path: None,
            expected_source_digest: None,
            declassification: None,
        },
    }
}

fn infra_err_to_daemon(err: TwinInfraError) -> DaemonError {
    DaemonError::Policy(format!("TwinInfraDiverged: {err}"))
}

fn evaluate_twin_policy(
    runtime: &DaemonRuntime,
    plane: SocketPlane,
    actor: &str,
    action: &str,
    egress_tier: EgressTier,
    twin_ctx: &TwinPolicyContext,
    now_ns: i64,
) -> Result<(), DaemonError> {
    let req = twin_policy_request(plane, actor, action, egress_tier);
    let decision = runtime
        .policy
        .read()
        .map_err(|_| DaemonError::Store("policy lock poisoned".to_owned()))?
        .evaluate_with_twin_attrs(&req, twin_ctx, now_ns)
        .map_err(|e| DaemonError::Policy(e.to_string()))?;
    match decision.verdict {
        PolicyVerdict::Permit => Ok(()),
        PolicyVerdict::Forbid { rule_id } => Err(DaemonError::Policy(rule_id)),
        PolicyVerdict::RequireApproval { advice_reason } => {
            Err(DaemonError::Policy(advice_reason))
        }
        PolicyVerdict::RequireDeclassification { rule_id, .. } => {
            Err(DaemonError::Policy(rule_id))
        }
    }
}

/// Reaps stale `runtime-twin://` `worktree_leases` and matching `cas_pins` left after `SIGKILL`.
pub fn reap_stale_runtime_twins(runtime: &DaemonRuntime) {
    let now_ns = SystemClock.now_ns();
    let Ok(db) = runtime.kernel_db.lock() else {
        return;
    };
    let _ = db.reap_stale_runtime_twin_leases(now_ns, |pid| {
        if pid == 0 {
            return None;
        }
        let alive = Command::new("kill")
            .args(["-0", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if alive { Some(1) } else { None }
    });
}

impl DaemonRuntime {
    /// Overrides the [`RuntimeTwinProvider`] used for `RFC-C2` twin RPCs (tests/custom drivers).
    pub fn with_twin_provider(mut self, provider: std::sync::Arc<dyn RuntimeTwinProvider>) -> Self {
        self.twin_provider = provider;
        self
    }

    /// Returns read-only summaries of active and recently stopped runtime twins.
    pub fn list_twin_statuses(&self) -> Vec<TwinStatusEntry> {
        self.twin_registry.list_status()
    }

    /// Handles `CMD_MN_TWIN_SPAWN` (`0x0D99`, `Lane::Sandbox`).
    pub fn handle_twin_spawn(
        &self,
        plane: SocketPlane,
        actor: &str,
        req: &TwinSpawnReq,
    ) -> Result<TwinSpawnResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(rpc_kind::CMD_MN_TWIN_SPAWN));
        }
        req.validate()
            .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
        if let Some(skel) = &req.skeleton_json {
            let actual = *blake3::hash(skel.as_bytes()).as_bytes();
            if actual != req.skeleton_blake3 {
                return Err(DaemonError::BadRequest(
                    "skeleton_json BLAKE3 digest does not match skeleton_blake3".to_owned(),
                ));
            }
        }
        let now_ns = SystemClock.now_ns();
        let active_count = self.twin_registry.active_count() as i64;
        let probed_backend = match self.twin_provider.probe_twin_backend(req.backend) {
            Ok(b) => b,
            Err(err) => {
                let ext = TwinExtV1 {
                    schema_ver: TWIN_EXT_SCHEMA_VER,
                    action: "twin_spawn".to_owned(),
                    repro_id: Some(Uuid::from_bytes(req.repro_id).hyphenated().to_string()),
                    trace_id: None,
                    outcome: Some("TwinInfraDiverged".to_owned()),
                    scrub_mode: None,
                    declassification_receipt_id: None,
                    bundle_blake3: Some(lower_hex_32(&req.skeleton_blake3)),
                    counterfactual_diff_digest: None,
                    assumption_id: None,
                };
                if let Ok(db) = self.kernel_db.lock() {
                    let _ = db.enqueue_twin_lifecycle_audit(&ext, actor, now_ns);
                }
                return Err(infra_err_to_daemon(err));
            }
        };
        let twin_ctx = TwinPolicyContext {
            egress_policy: match req.egress_tier {
                EgressTier::AirgapLocal => "AirgapLocal",
                EgressTier::LanVpnMesh => "LanVpnMesh",
                EgressTier::InternetRelay => "InternetRelay",
            }
            .to_owned(),
            backend: probed_backend.as_str().to_owned(),
            downgrade_attempted: !matches!(
                probed_backend,
                TwinBackendKind::Mandrh | TwinBackendKind::Tier1MicroVm
            ),
            active_count,
            is_worker_plane: plane == SocketPlane::Worker,
            is_readonly_peer: false,
            memory_mib: i64::from(req.memory_mib),
        };
        evaluate_twin_policy(
            self,
            plane,
            actor,
            "SpawnRuntimeTwin",
            req.egress_tier,
            &twin_ctx,
            now_ns,
        )?;

        let twin_id = *Uuid::now_v7().as_bytes();
        let parent_vm_gen_id = [0u8; 16];
        {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            db.pin_runtime_twin_cas(req.skeleton_blake3, twin_id, now_ns)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
        }

        let spawn_req = TwinSpawnRequest {
            twin_id,
            repro_id: req.repro_id,
            parent_vm_gen_id,
            skeleton_blake3: req.skeleton_blake3,
            backend: probed_backend,
            memory_mib: req.memory_mib,
            egress_tier: req.egress_tier,
            repo_id: req.repo_id.clone(),
            base_oid: req.base_oid.clone(),
        };
        let handle = match self.twin_provider.spawn_twin(&spawn_req) {
            Ok(h) => h,
            Err(err) => {
                if let Ok(db) = self.kernel_db.lock() {
                    let _ = db.unpin_runtime_twin_cas(twin_id);
                    let ext = TwinExtV1 {
                        schema_ver: TWIN_EXT_SCHEMA_VER,
                        action: "twin_spawn".to_owned(),
                        repro_id: Some(Uuid::from_bytes(req.repro_id).hyphenated().to_string()),
                        trace_id: None,
                        outcome: Some("TwinInfraDiverged".to_owned()),
                        scrub_mode: None,
                        declassification_receipt_id: None,
                        bundle_blake3: Some(lower_hex_32(&req.skeleton_blake3)),
                        counterfactual_diff_digest: None,
                        assumption_id: None,
                    };
                    let _ = db.enqueue_twin_lifecycle_audit(&ext, actor, now_ns);
                }
                return Err(infra_err_to_daemon(err));
            }
        };
        if let Err(err) = verify_fork_reseed_barrier(parent_vm_gen_id, &handle) {
            let _ = self.twin_provider.teardown_twin(&handle, true);
            if let Ok(db) = self.kernel_db.lock() {
                let _ = db.unpin_runtime_twin_cas(twin_id);
            }
            return Err(infra_err_to_daemon(err));
        }

        let lease_id = *Uuid::now_v7().as_bytes();
        {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            db.acquire_worktree_lease(lease_id, handle.pid.max(1), 1, &handle.worktree_path, now_ns)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            let ext = TwinExtV1 {
                schema_ver: TWIN_EXT_SCHEMA_VER,
                action: "twin_spawn".to_owned(),
                repro_id: Some(Uuid::from_bytes(req.repro_id).hyphenated().to_string()),
                trace_id: None,
                outcome: Some("Pending".to_owned()),
                scrub_mode: None,
                declassification_receipt_id: None,
                bundle_blake3: Some(lower_hex_32(&req.skeleton_blake3)),
                counterfactual_diff_digest: None,
                assumption_id: None,
            };
            db.enqueue_twin_lifecycle_audit(&ext, actor, now_ns)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
        }

        let resp = TwinSpawnResp {
            twin_id,
            backend_used: handle.backend,
            vm_gen_id: handle.vm_gen_id,
            prng_reseeded: handle.prng_reseeded,
            memory_mib: handle.memory_mib,
            lease_id,
            skeleton_blake3: req.skeleton_blake3,
        };
        self.twin_registry
            .records
            .lock()
            .map_err(|_| DaemonError::Store("twin_registry lock poisoned".to_owned()))?
            .insert(
                twin_id,
                ActiveTwinRecord {
                    handle,
                    repro_id: req.repro_id,
                    lease_id,
                    skeleton_blake3: req.skeleton_blake3,
                    state: TwinLifecycleState::Active,
                    spawned_at: Instant::now(),
                    last_state_digest: [0u8; 32],
                    last_reproduced_failure: false,
                    last_infra_diverged: false,
                    last_entries: BTreeMap::new(),
                },
            );
        Ok(resp)
    }

    /// Handles `CMD_MN_TWIN_REPLAY_STEP` (`0x0D9A`, `Lane::Sandbox`).
    pub fn handle_twin_replay_step(
        &self,
        plane: SocketPlane,
        actor: &str,
        req: &TwinReplayStepReq,
    ) -> Result<TwinReplayStepResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_MN_TWIN_REPLAY_STEP,
            ));
        }
        req.validate()
            .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
        let (handle, repro_id, skel_digest) = {
            let guard = self
                .twin_registry
                .records
                .lock()
                .map_err(|_| DaemonError::Store("twin_registry lock poisoned".to_owned()))?;
            let rec = guard
                .get(&req.twin_id)
                .ok_or_else(|| DaemonError::BadRequest("unknown twin_id".to_owned()))?;
            if rec.state != TwinLifecycleState::Active {
                return Err(DaemonError::BadRequest("twin is not active".to_owned()));
            }
            (rec.handle.clone(), rec.repro_id, rec.skeleton_blake3)
        };
        let now_ns = SystemClock.now_ns();
        let twin_ctx = TwinPolicyContext {
            egress_policy: "AirgapLocal".to_owned(),
            backend: handle.backend.as_str().to_owned(),
            downgrade_attempted: false,
            active_count: 1,
            is_worker_plane: false,
            is_readonly_peer: false,
            memory_mib: i64::from(handle.memory_mib),
        };
        evaluate_twin_policy(
            self,
            plane,
            actor,
            "StepRuntimeTwin",
            EgressTier::AirgapLocal,
            &twin_ctx,
            now_ns,
        )?;
        let step_res = self
            .twin_provider
            .replay_step(
                &handle,
                &TwinStepRequest {
                    step_seq: req.step_seq,
                    command: req.command.clone(),
                    args: req.args.clone(),
                    timeout_ms: req.timeout_ms,
                },
            )
            .map_err(infra_err_to_daemon)?;
        let snap = self.twin_provider.capture_snapshot(&handle).ok();
        let outcome_str = if step_res.infra_diverged {
            "TwinInfraDiverged"
        } else if step_res.exit_code != 0 {
            "ReproducedRed"
        } else {
            "FixedGreen"
        };
        {
            let mut guard = self
                .twin_registry
                .records
                .lock()
                .map_err(|_| DaemonError::Store("twin_registry lock poisoned".to_owned()))?;
            if let Some(rec) = guard.get_mut(&req.twin_id) {
                rec.last_state_digest = step_res.state_digest;
                rec.last_reproduced_failure = !step_res.infra_diverged && step_res.exit_code != 0;
                rec.last_infra_diverged = step_res.infra_diverged;
                if let Some(s) = snap {
                    rec.last_entries = s.entries;
                }
                if step_res.infra_diverged {
                    rec.state = TwinLifecycleState::InfraDiverged;
                }
            }
        }
        let ext = TwinExtV1 {
            schema_ver: TWIN_EXT_SCHEMA_VER,
            action: "twin_step".to_owned(),
            repro_id: Some(Uuid::from_bytes(repro_id).hyphenated().to_string()),
            trace_id: None,
            outcome: Some(outcome_str.to_owned()),
            scrub_mode: None,
            declassification_receipt_id: None,
            bundle_blake3: Some(lower_hex_32(&skel_digest)),
            counterfactual_diff_digest: None,
            assumption_id: None,
        };
        if let Ok(db) = self.kernel_db.lock() {
            let _ = db.enqueue_twin_lifecycle_audit(&ext, actor, now_ns);
        }
        Ok(TwinReplayStepResp {
            twin_id: req.twin_id,
            step_seq: req.step_seq,
            exit_code: step_res.exit_code,
            state_digest: step_res.state_digest,
            infra_diverged: step_res.infra_diverged,
            detail: step_res.detail,
        })
    }

    /// Handles `CMD_MN_TWIN_SNAPSHOT_DIFF` (`0x0D9B`, `Lane::Review`).
    pub fn handle_twin_snapshot_diff(
        &self,
        plane: SocketPlane,
        actor: &str,
        req: &TwinSnapshotDiffReq,
    ) -> Result<TwinSnapshotDiffResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_MN_TWIN_SNAPSHOT_DIFF,
            ));
        }
        req.validate()
            .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
        let now_ns = SystemClock.now_ns();
        evaluate_twin_policy(
            self,
            plane,
            actor,
            "DiffRuntimeTwin",
            EgressTier::AirgapLocal,
            &TwinPolicyContext::default(),
            now_ns,
        )?;
        let (base, cand) = {
            let guard = self
                .twin_registry
                .records
                .lock()
                .map_err(|_| DaemonError::Store("twin_registry lock poisoned".to_owned()))?;
            let b = guard
                .get(&req.base_twin_id)
                .ok_or_else(|| DaemonError::BadRequest("unknown base_twin_id".to_owned()))?
                .clone();
            let c = guard
                .get(&req.candidate_twin_id)
                .ok_or_else(|| DaemonError::BadRequest("unknown candidate_twin_id".to_owned()))?
                .clone();
            (b, c)
        };
        if base.skeleton_blake3 != req.skeleton_blake3 || cand.skeleton_blake3 != req.skeleton_blake3
        {
            return Err(DaemonError::BadRequest(
                "twin skeleton_blake3 does not match diff request".to_owned(),
            ));
        }
        let mut keys = BTreeSet::new();
        for k in base.last_entries.keys() {
            keys.insert(k.as_str());
        }
        for k in cand.last_entries.keys() {
            keys.insert(k.as_str());
        }
        let mut changed_keys = Vec::new();
        for k in keys {
            if base.last_entries.get(k) != cand.last_entries.get(k) {
                changed_keys.push(k.to_owned());
            }
        }
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"srx.twin.diff.v1\0");
        hasher.update(&req.skeleton_blake3);
        hasher.update(&base.last_state_digest);
        hasher.update(&cand.last_state_digest);
        for k in &changed_keys {
            hasher.update(&(k.len() as u32).to_be_bytes());
            hasher.update(k.as_bytes());
        }
        let diff_digest = *hasher.finalize().as_bytes();
        let (verdict, proof_decayed, detail) =
            if base.last_infra_diverged || cand.last_infra_diverged {
                (
                    TwinDiffVerdict::TwinInfraDiverged,
                    false,
                    "infra diverged during twin execution",
                )
            } else if base.last_reproduced_failure && !cand.last_reproduced_failure {
                (TwinDiffVerdict::FixedGreen, false, "candidate fixed failure")
            } else if cand.last_reproduced_failure {
                (
                    TwinDiffVerdict::ReproducedRed,
                    false,
                    "candidate still reproduces failure",
                )
            } else if base.last_state_digest != cand.last_state_digest || !changed_keys.is_empty() {
                (
                    TwinDiffVerdict::ProofDecayed,
                    true,
                    "assumption changed across snapshots",
                )
            } else {
                (TwinDiffVerdict::Identical, false, "snapshots identical")
            };
        let ext = TwinExtV1 {
            schema_ver: TWIN_EXT_SCHEMA_VER,
            action: if proof_decayed {
                "proof_decayed".to_owned()
            } else {
                "twin_diff".to_owned()
            },
            repro_id: req
                .repro_id
                .map(|id| Uuid::from_bytes(id).hyphenated().to_string()),
            trace_id: None,
            outcome: if verdict == TwinDiffVerdict::TwinInfraDiverged {
                Some("TwinInfraDiverged".to_owned())
            } else if verdict == TwinDiffVerdict::FixedGreen {
                Some("FixedGreen".to_owned())
            } else if verdict == TwinDiffVerdict::ReproducedRed {
                Some("ReproducedRed".to_owned())
            } else {
                None
            },
            scrub_mode: None,
            declassification_receipt_id: None,
            bundle_blake3: Some(lower_hex_32(&req.skeleton_blake3)),
            counterfactual_diff_digest: Some(lower_hex_32(&diff_digest)),
            assumption_id: None,
        };
        if let Ok(db) = self.kernel_db.lock() {
            let _ = db.enqueue_twin_lifecycle_audit(&ext, actor, now_ns);
        }
        Ok(TwinSnapshotDiffResp {
            verdict,
            counterfactual_diff_digest: diff_digest,
            base_digest: base.last_state_digest,
            candidate_digest: cand.last_state_digest,
            proof_decayed,
            changed_keys,
            detail: detail.to_owned(),
        })
    }

    /// Handles `CMD_MN_TWIN_TEARDOWN` (`0x0D9C`, `Lane::Control`).
    pub fn handle_twin_teardown(
        &self,
        plane: SocketPlane,
        actor: &str,
        req: &TwinTeardownReq,
    ) -> Result<TwinTeardownResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_MN_TWIN_TEARDOWN,
            ));
        }
        req.validate()
            .map_err(|e| DaemonError::BadRequest(e.to_string()))?;
        let now_ns = SystemClock.now_ns();
        evaluate_twin_policy(
            self,
            plane,
            actor,
            "TeardownRuntimeTwin",
            EgressTier::AirgapLocal,
            &TwinPolicyContext::default(),
            now_ns,
        )?;
        let (handle, lease_id, repro_id, skel_digest) = {
            let mut guard = self
                .twin_registry
                .records
                .lock()
                .map_err(|_| DaemonError::Store("twin_registry lock poisoned".to_owned()))?;
            let rec = guard
                .get_mut(&req.twin_id)
                .ok_or_else(|| DaemonError::BadRequest("unknown twin_id".to_owned()))?;
            rec.state = TwinLifecycleState::Stopped;
            (
                rec.handle.clone(),
                rec.lease_id,
                rec.repro_id,
                rec.skeleton_blake3,
            )
        };
        let teardown_ok = self
            .twin_provider
            .teardown_twin(&handle, req.force_sigkill)
            .is_ok();
        let (released_lease, unpinned_cas) = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db lock poisoned".to_owned()))?;
            let rel = db
                .release_worktree_lease(lease_id, now_ns)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            let unpin = db
                .unpin_runtime_twin_cas(req.twin_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
            let ext = TwinExtV1 {
                schema_ver: TWIN_EXT_SCHEMA_VER,
                action: "twin_teardown".to_owned(),
                repro_id: Some(Uuid::from_bytes(repro_id).hyphenated().to_string()),
                trace_id: None,
                outcome: if teardown_ok {
                    None
                } else {
                    Some("TwinInfraDiverged".to_owned())
                },
                scrub_mode: None,
                declassification_receipt_id: None,
                bundle_blake3: Some(lower_hex_32(&skel_digest)),
                counterfactual_diff_digest: None,
                assumption_id: None,
            };
            let _ = db.enqueue_twin_lifecycle_audit(&ext, actor, now_ns);
            (rel, unpin)
        };
        Ok(TwinTeardownResp {
            twin_id: req.twin_id,
            released_lease,
            unpinned_cas,
            terminated_state: if teardown_ok {
                TwinLifecycleState::Stopped
            } else {
                TwinLifecycleState::InfraDiverged
            },
        })
    }
}
