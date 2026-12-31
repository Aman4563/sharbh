//! Daemon RPC handlers for cross-repo contracts and Expand-Migrate-Contract DAGs (`RFC-B`).
//!
//! Runs strictly in `L0` (`srxd`) with zero `srx-vcs`, `srx-verify`, `srx-index`, or `srx-oracle`
//! dependencies. Uses pure-Rust Kahn DAG validation and reverse-topological ordering locally.

use crate::{DaemonError, DaemonRuntime};
use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, ContractPolicyContext, EgressTier, PolicyContext,
    PolicyRequest, PolicyVerdict, SandboxTier, SessionId, TrustRank,
};
use srx_proto::{
    BLAST_RADIUS_COMPENSATING, BLAST_RADIUS_REVERSIBLE, ContractBatchAdvanceReq,
    ContractBatchCreateReq, ContractBatchGetReq, ContractBatchGetResp, ContractBatchListReq,
    ContractBatchListResp, ContractBatchRevertReq, ContractBatchRevertResp, ContractBatchSummary,
    ContractRepoDraft, ContractRepoEntry, ContractRepoState, EXT_CAP_CONTRACTS_V1, SocketPlane,
    SurfaceKind, rpc_kind,
};
use srx_store::{ContractBatchRepoRow, ContractBatchRow};
use srx_sys::{OsClock, SystemClock};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use uuid::Uuid;

/// Verifies that the peer negotiated [`EXT_CAP_CONTRACTS_V1`] inside `EXT_TAG_CAP_EXT_V2`.
pub fn require_contracts_cap(negotiated_caps: &[String]) -> Result<(), DaemonError> {
    if negotiated_caps
        .iter()
        .any(|tok| tok == EXT_CAP_CONTRACTS_V1)
    {
        return Ok(());
    }
    Err(DaemonError::BadRequest(format!(
        "peer omitted required capability token '{EXT_CAP_CONTRACTS_V1}'"
    )))
}

/// Validates contract DAG edges locally inside `L0` `srxd` via Kahn's topological sort.
pub fn validate_contract_dag_local(
    repos: &[ContractRepoDraft],
) -> Result<Vec<String>, DaemonError> {
    let edges: Vec<(String, Vec<String>)> = repos
        .iter()
        .map(|r| (r.repo_id.clone(), r.depends_on.clone()))
        .collect();
    topo_sort_local(&edges)
}

fn topo_sort_local(edges: &[(String, Vec<String>)]) -> Result<Vec<String>, DaemonError> {
    let nodes: BTreeSet<&str> = edges.iter().map(|(id, _)| id.as_str()).collect();
    let mut in_degree: BTreeMap<&str, usize> = BTreeMap::new();
    let mut adjacency: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (id, _) in edges {
        in_degree.insert(id.as_str(), 0);
        adjacency.entry(id.as_str()).or_default();
    }
    for (id, deps) in edges {
        for dep in deps {
            if !nodes.contains(dep.as_str()) {
                return Err(DaemonError::BadRequest(format!(
                    "repo '{id}' depends on unknown repo '{dep}'"
                )));
            }
            adjacency.entry(dep.as_str()).or_default().push(id.as_str());
            if let Some(deg) = in_degree.get_mut(id.as_str()) {
                *deg += 1;
            }
        }
    }
    let mut ready: VecDeque<&str> = in_degree
        .iter()
        .filter_map(|(&k, &d)| (d == 0).then_some(k))
        .collect();
    let mut order = Vec::with_capacity(edges.len());
    while let Some(node) = ready.pop_front() {
        order.push(node.to_owned());
        if let Some(children) = adjacency.get(node) {
            for &child in children {
                if let Some(deg) = in_degree.get_mut(child) {
                    *deg = deg.saturating_sub(1);
                    if *deg == 0 {
                        ready.push_back(child);
                    }
                }
            }
        }
    }
    if order.len() != edges.len() {
        return Err(DaemonError::BadRequest(
            "contract batch dependency graph contains a cycle".to_owned(),
        ));
    }
    Ok(order)
}

fn hex_16_lower(bytes: &[u8; 16]) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(32);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn make_traceparent(batch_seed: &[u8; 16]) -> String {
    let mut trace_id = [0u8; 16];
    trace_id.copy_from_slice(batch_seed);
    if trace_id == [0u8; 16] {
        trace_id[15] = 1;
    }
    let span_hex = &hex_16_lower(batch_seed)[..16];
    format!("00-{}-{span_hex}-01", hex_16_lower(&trace_id))
}

fn compute_manifest_blake3(req: &ContractBatchCreateReq) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"srx.contract.manifest/v1\0");
    hasher.update(&req.project_id);
    hasher.update(req.target_kind.as_str().as_bytes());
    hasher.update(b"\0");
    hasher.update(req.summary.as_bytes());
    for repo in &req.repos {
        hasher.update(b"\0");
        hasher.update(repo.repo_id.as_bytes());
        hasher.update(b":");
        hasher.update(repo.repo_rel_path.as_bytes());
        hasher.update(b":");
        hasher.update(repo.target_branch.as_bytes());
        hasher.update(b":");
        hasher.update(repo.stage.as_str().as_bytes());
    }
    *hasher.finalize().as_bytes()
}

fn batch_summary(row: &ContractBatchRow, repo_count: usize) -> ContractBatchSummary {
    ContractBatchSummary {
        batch_id: row.batch_id,
        project_id: row.project_id,
        contract_tx_id: row.contract_tx_id,
        target_kind: row.target_kind,
        stage: row.stage,
        state: row.state,
        repo_count: repo_count.min(usize::from(u16::MAX)) as u16,
        skew_ok: row.skew_ok,
        revert_verified: row.revert_verified,
        manifest_cas_blake3: row.manifest_cas_blake3,
        updated_ns: row.updated_ns,
    }
}

fn repo_entry(row: ContractBatchRepoRow) -> ContractRepoEntry {
    ContractRepoEntry {
        batch_id: row.batch_id,
        repo_id: row.repo_id,
        repo_rel_path: row.repo_rel_path,
        target_branch: row.target_branch,
        stage: row.stage,
        state: row.state,
        staging_ref: row.staging_ref,
        expected_tip_oid: row.expected_tip_oid,
        revert_commit_oid: row.revert_commit_oid,
        verifier_digest: row.verifier_digest,
        depends_on: row.depends_on,
        updated_ns: row.updated_ns,
    }
}

impl DaemonRuntime {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn evaluate_contract_cedar(
        &self,
        principal_type: &str,
        principal_id: &str,
        surface: SurfaceKind,
        peer_role: &str,
        egress_tier: EgressTier,
        action: &str,
        resource_id: &str,
        contract_ctx: &ContractPolicyContext,
        now_ns: i64,
    ) -> Result<bool, DaemonError> {
        let policy = self
            .policy
            .read()
            .map_err(|_| DaemonError::Policy("policy engine lock poisoned".to_owned()))?;
        let req = PolicyRequest {
            principal_type: principal_type.to_owned(),
            principal_id: principal_id.to_owned(),
            action: action.to_owned(),
            resource_type: "Repo".to_owned(),
            resource_id: resource_id.to_owned(),
            context: PolicyContext {
                session_id: SessionId([0x01; 16]),
                autonomy_mode: AutonomyMode::SupervisedWave,
                sandbox_tier: SandboxTier::Tier2OsSandbox,
                egress_tier,
                agent_mode: AgentMode::Build,
                tainted_by_untrusted_read: false,
                action_consumes_tainted_input: false,
                target_is_pinned_llm_provider: false,
                source_trust_rank: TrustRank::OperatorSigned,
                action_risk: ActionRisk::LocalStateWrite,
                human_approved: contract_ctx.human_confirmed,
                hardware_biometric_verified: false,
                voice_confirmed: false,
                has_verified_tier3_override: false,
                pinned_allowlist_match: true,
                room_shared: false,
                scrubbed_clean: true,
                surface_kind: surface,
                peer_role: peer_role.to_owned(),
                peer_verified: true,
                peer_revoked: false,
                target_url_scheme: None,
                target_url_host: None,
                target_url_path: None,
                expected_source_digest: None,
                declassification: None,
            },
        };
        let decision = policy
            .evaluate_with_contract_attrs(&req, contract_ctx, now_ns)
            .map_err(|e| DaemonError::Policy(e.to_string()))?;
        Ok(decision.verdict == PolicyVerdict::Permit)
    }

    /// Handles `CMD_CONTRACT_BATCH_CREATE` (`0x0DE5`, `Lane::Serial`).
    pub fn handle_contract_batch_create(
        &self,
        plane: SocketPlane,
        actor_id: &str,
        req: &ContractBatchCreateReq,
    ) -> Result<ContractBatchGetResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_CONTRACT_BATCH_CREATE,
            ));
        }
        req.validate()
            .map_err(|m| DaemonError::BadRequest(m.to_owned()))?;
        let _order = validate_contract_dag_local(&req.repos)?;
        let now_ns = SystemClock.now_ns();
        let res_id = Uuid::from_bytes(req.project_id).to_string();
        let permitted = self.evaluate_contract_cedar(
            "User",
            actor_id,
            SurfaceKind::Cli,
            "",
            EgressTier::AirgapLocal,
            "CreateContractBatch",
            &res_id,
            &ContractPolicyContext::default(),
            now_ns,
        )?;
        if !permitted {
            return Err(DaemonError::Policy(
                "Cedar policy denied CreateContractBatch".to_owned(),
            ));
        }
        let manifest = compute_manifest_blake3(req);
        let traceparent = make_traceparent(&req.idempotency_key);
        let (batch, repos, _) = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            db.create_contract_batch_idempotent(
                &req.idempotency_key,
                &req.project_id,
                req.target_kind,
                &req.summary,
                &req.repos,
                &manifest,
                &traceparent,
                actor_id,
                now_ns,
            )
            .map_err(|e| DaemonError::Store(e.to_string()))?
        };
        Ok(ContractBatchGetResp {
            summary: batch_summary(&batch, repos.len()),
            repos: repos.into_iter().map(repo_entry).collect(),
            skew_matrix: Vec::new(),
            traceparent: batch.traceparent,
        })
    }

    /// Handles `CMD_CONTRACT_BATCH_GET` (`0x0DE6`, `Lane::Sdlc`).
    pub fn handle_contract_batch_get(
        &self,
        plane: SocketPlane,
        req: &ContractBatchGetReq,
    ) -> Result<ContractBatchGetResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_CONTRACT_BATCH_GET,
            ));
        }
        let (batch, repos) = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            db.get_contract_batch(&req.batch_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .ok_or_else(|| DaemonError::BadRequest("contract batch not found".to_owned()))?
        };
        Ok(ContractBatchGetResp {
            summary: batch_summary(&batch, repos.len()),
            repos: repos.into_iter().map(repo_entry).collect(),
            skew_matrix: Vec::new(),
            traceparent: batch.traceparent,
        })
    }

    /// Handles `CMD_CONTRACT_BATCH_LIST` (`0x0DE7`, `Lane::Sdlc`).
    pub fn handle_contract_batch_list(
        &self,
        plane: SocketPlane,
        req: &ContractBatchListReq,
    ) -> Result<ContractBatchListResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_CONTRACT_BATCH_LIST,
            ));
        }
        req.validate()
            .map_err(|m| DaemonError::BadRequest(m.to_owned()))?;
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        let rows = db
            .list_contract_batches(req.project_id.as_ref(), req.stage, req.limit)
            .map_err(|e| DaemonError::Store(e.to_string()))?;
        let mut batches = Vec::with_capacity(rows.len());
        for row in rows {
            let count = db
                .get_contract_batch(&row.batch_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .map(|(_, r)| r.len())
                .unwrap_or(0);
            batches.push(batch_summary(&row, count));
        }
        Ok(ContractBatchListResp { batches })
    }

    /// Handles `CMD_CONTRACT_BATCH_VERIFY` (`0x0DE8`, `Lane::Sdlc`).
    pub fn handle_contract_batch_verify(
        &self,
        plane: SocketPlane,
        actor_id: &str,
        req: &srx_proto::ContractBatchVerifyReq,
    ) -> Result<ContractBatchGetResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_CONTRACT_BATCH_VERIFY,
            ));
        }
        let now_ns = SystemClock.now_ns();
        let (current, repos) = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            db.get_contract_batch(&req.batch_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .ok_or_else(|| DaemonError::BadRequest("contract batch not found".to_owned()))?
        };
        if current.manifest_cas_blake3 != req.expected_manifest_blake3 {
            return Err(DaemonError::BadRequest(
                "CAS mismatch: manifest_cas_blake3 changed".to_owned(),
            ));
        }
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"srx.contract.verify/v1\0");
        hasher.update(&current.manifest_cas_blake3);
        hasher.update(&[u8::from(req.dry_run)]);
        let new_manifest = *hasher.finalize().as_bytes();
        let repo_updates: Vec<_> = repos
            .iter()
            .map(|r| {
                (
                    r.repo_id.clone(),
                    ContractRepoState::StagingReady,
                    None,
                    None,
                    Some(new_manifest),
                )
            })
            .collect();
        let (updated, _) = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            db.record_contract_batch_verify_cas(
                &req.batch_id,
                &req.expected_manifest_blake3,
                &new_manifest,
                true,
                true,
                &repo_updates,
                actor_id,
                now_ns,
            )
            .map_err(|e| {
                let msg = e.to_string();
                if msg.contains("CAS mismatch") {
                    DaemonError::BadRequest(msg)
                } else {
                    DaemonError::Store(msg)
                }
            })?
        };
        let refreshed_repos = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            db.get_contract_batch(&req.batch_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .map(|(_, r)| r)
                .unwrap_or_default()
        };
        Ok(ContractBatchGetResp {
            summary: batch_summary(&updated, refreshed_repos.len()),
            repos: refreshed_repos.into_iter().map(repo_entry).collect(),
            skew_matrix: Vec::new(),
            traceparent: updated.traceparent,
        })
    }

    /// Handles `CMD_CONTRACT_BATCH_ADVANCE` (`0x0DE9`, `Lane::Serial`).
    pub fn handle_contract_batch_advance(
        &self,
        plane: SocketPlane,
        actor_id: &str,
        egress_tier: EgressTier,
        req: &ContractBatchAdvanceReq,
    ) -> Result<ContractBatchGetResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_CONTRACT_BATCH_ADVANCE,
            ));
        }
        let now_ns = SystemClock.now_ns();
        let current = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            db.get_contract_batch(&req.batch_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .ok_or_else(|| DaemonError::BadRequest("contract batch not found".to_owned()))?
                .0
        };
        let ctx = ContractPolicyContext {
            skew_ok: current.skew_ok,
            revert_verified: current.revert_verified,
            stage: req.target_stage.as_str().to_owned(),
            human_confirmed: req.human_confirmed,
        };
        let res_id = Uuid::from_bytes(current.project_id).to_string();
        let permitted = self.evaluate_contract_cedar(
            "User",
            actor_id,
            SurfaceKind::Cli,
            "",
            egress_tier,
            "AdvanceContractBatch",
            &res_id,
            &ctx,
            now_ns,
        )?;
        if !permitted {
            return Err(DaemonError::Policy(
                "Cedar policy denied AdvanceContractBatch".to_owned(),
            ));
        }
        let (updated, _) = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            db.advance_contract_batch_cas(
                &req.batch_id,
                req.target_stage,
                req.expected_state,
                &req.expected_manifest_blake3,
                actor_id,
                now_ns,
            )
            .map_err(|e| {
                let msg = e.to_string();
                if msg.contains("CAS mismatch") || msg.contains("cannot advance") {
                    DaemonError::BadRequest(msg)
                } else {
                    DaemonError::Store(msg)
                }
            })?
        };
        let repos = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            db.get_contract_batch(&req.batch_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .map(|(_, r)| r)
                .unwrap_or_default()
        };
        Ok(ContractBatchGetResp {
            summary: batch_summary(&updated, repos.len()),
            repos: repos.into_iter().map(repo_entry).collect(),
            skew_matrix: Vec::new(),
            traceparent: updated.traceparent,
        })
    }

    /// Handles `CMD_CONTRACT_BATCH_REVERT` (`0x0DEA`, `Lane::Control`).
    pub fn handle_contract_batch_revert(
        &self,
        plane: SocketPlane,
        actor_id: &str,
        req: &ContractBatchRevertReq,
    ) -> Result<ContractBatchRevertResp, DaemonError> {
        if plane == SocketPlane::Worker {
            return Err(DaemonError::UnauthorizedPlane(
                rpc_kind::CMD_CONTRACT_BATCH_REVERT,
            ));
        }
        req.validate()
            .map_err(|m| DaemonError::BadRequest(m.to_owned()))?;
        let now_ns = SystemClock.now_ns();
        let current = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            db.get_contract_batch(&req.batch_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .ok_or_else(|| DaemonError::BadRequest("contract batch not found".to_owned()))?
                .0
        };
        let res_id = Uuid::from_bytes(current.project_id).to_string();
        let permitted = self.evaluate_contract_cedar(
            "User",
            actor_id,
            SurfaceKind::Cli,
            "",
            EgressTier::AirgapLocal,
            "RevertContractBatch",
            &res_id,
            &ContractPolicyContext {
                skew_ok: current.skew_ok,
                revert_verified: current.revert_verified,
                stage: current.stage.as_str().to_owned(),
                human_confirmed: true,
            },
            now_ns,
        )?;
        if !permitted {
            return Err(DaemonError::Policy(
                "Cedar policy denied RevertContractBatch".to_owned(),
            ));
        }
        let (updated, repos, event_id) = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            db.revert_contract_batch_cas(
                &req.batch_id,
                req.expected_state,
                req.plan_only,
                &req.reason,
                actor_id,
                now_ns,
            )
            .map_err(|e| {
                let msg = e.to_string();
                if msg.contains("CAS mismatch") {
                    DaemonError::BadRequest(msg)
                } else {
                    DaemonError::Store(msg)
                }
            })?
        };
        let edges: Vec<(String, Vec<String>)> = repos
            .iter()
            .map(|r| (r.repo_id.clone(), r.depends_on.clone()))
            .collect();
        let mut revert_order = topo_sort_local(&edges)?;
        revert_order.reverse();
        let has_landed = repos.iter().any(|r| {
            matches!(
                r.state,
                ContractRepoState::Landed | ContractRepoState::Compensated
            )
        });
        let blast_radius_label = if has_landed {
            BLAST_RADIUS_COMPENSATING.to_owned()
        } else {
            BLAST_RADIUS_REVERSIBLE.to_owned()
        };
        Ok(ContractBatchRevertResp {
            batch_id: updated.batch_id,
            blast_radius_label,
            revert_order,
            audit_event_id: *event_id.as_bytes(),
            state: updated.state,
        })
    }
}
