//! `srx contract` CLI subcommands for cross-repo contracts (`RFC-B`).
//!
//! Uses Developer Vocabulary by default (`cross-repo contract`, `compatibility check`,
//! `3-stage rollout`, `compensating rollback`). Engine identifiers appear only under
//! `--verbose` or `--json`.

use clap::Subcommand;
use srx_proto::{
    BLAST_RADIUS_COMPENSATING, BLAST_RADIUS_REVERSIBLE, ContractBatchAdvanceReq,
    ContractBatchCreateReq, ContractBatchGetReq, ContractBatchGetResp, ContractBatchListReq,
    ContractBatchListResp, ContractBatchRevertReq, ContractBatchRevertResp, ContractBatchVerifyReq,
    ContractRepoDraft, ContractRepoState, ContractStage, ContractTargetKind, SocketPlane, rpc_kind,
};
use std::path::PathBuf;
use uuid::Uuid;

#[cfg(unix)]
use crate::client::rpc_call_structured;
#[cfg(unix)]
use crate::{default_state_dir, print_or_json};

/// Subcommands under `srx contract`.
#[derive(Debug, Clone, Subcommand)]
pub enum ContractAction {
    /// Create a cross-repo contract rollout batch.
    Create {
        #[arg(long)]
        project: String,
        #[arg(long, default_value = "openapi")]
        target: String,
        #[arg(long)]
        summary: String,
        /// Repository spec in `repo_id:rel_path:branch:stage` format. Repeat per repo.
        #[arg(long = "repo", required = true)]
        repos: Vec<String>,
        /// Dependency edge in `repo_id:depends_on_repo_id` format. Repeat per edge.
        #[arg(long = "depends-on")]
        depends_on: Vec<String>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// List cross-repo contract batches.
    List {
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        stage: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: u32,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Show details for one cross-repo contract batch.
    Show {
        batch_id: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Show the 3-stage rollout plan and compensating rollback blast radius.
    Plan {
        batch_id: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Run compatibility checks for one cross-repo contract batch.
    Verify {
        batch_id: String,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Advance a verified cross-repo contract batch to the next stage.
    Advance {
        batch_id: String,
        #[arg(long)]
        stage: String,
        #[arg(long)]
        confirm: bool,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Preview or run a compensating rollback for a cross-repo contract batch.
    Revert {
        batch_id: String,
        #[arg(long)]
        plan: bool,
        #[arg(long)]
        reason: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

/// Parses a target kind label into [`ContractTargetKind`].
pub fn parse_target_kind(raw: &str) -> Result<ContractTargetKind, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "openapi" => Ok(ContractTargetKind::OpenApi),
        "protobuf" | "proto" => Ok(ContractTargetKind::Protobuf),
        "cargo-patch" | "cargo_patch" | "cargopatchoverlay" => {
            Ok(ContractTargetKind::CargoPatchOverlay)
        }
        "command" | "generic" | "genericcommand" => Ok(ContractTargetKind::GenericCommand),
        other => Err(format!(
            "unknown target '{other}'; expected openapi, protobuf, cargo-patch, or command"
        )),
    }
}

/// Parses a stage label into [`ContractStage`].
pub fn parse_stage(raw: &str) -> Result<ContractStage, String> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "expand" => Ok(ContractStage::Expand),
        "migrate" => Ok(ContractStage::Migrate),
        "contract" => Ok(ContractStage::Contract),
        other => Err(format!(
            "unknown stage '{other}'; expected expand, migrate, or contract"
        )),
    }
}

/// Parses a `repo_id:rel_path:branch:stage` spec and attaches `--depends-on` edges.
pub fn parse_repo_specs(
    repo_specs: &[String],
    dep_edges: &[String],
) -> Result<Vec<ContractRepoDraft>, String> {
    let mut out = Vec::with_capacity(repo_specs.len());
    for spec in repo_specs {
        let parts: Vec<&str> = spec.split(':').collect();
        if parts.len() != 4 {
            return Err(format!(
                "invalid --repo '{spec}'; expected repo_id:rel_path:branch:stage"
            ));
        }
        let stage = parse_stage(parts[3])?;
        out.push(ContractRepoDraft {
            repo_id: parts[0].to_owned(),
            repo_rel_path: parts[1].to_owned(),
            target_branch: parts[2].to_owned(),
            stage,
            oid_algo: 1,
            depends_on: Vec::new(),
            command_argv: None,
        });
    }
    for edge in dep_edges {
        let (repo_id, dep_id) = edge
            .split_once(':')
            .ok_or_else(|| format!("invalid --depends-on '{edge}'; expected repo_id:dep_id"))?;
        let target = out
            .iter_mut()
            .find(|r| r.repo_id == repo_id)
            .ok_or_else(|| format!("--depends-on references unknown repo '{repo_id}'"))?;
        target.depends_on.push(dep_id.to_owned());
    }
    Ok(out)
}

/// Formats one cross-repo contract batch using Developer Vocabulary by default.
pub fn format_contract_summary(resp: &ContractBatchGetResp, verbose: bool) -> String {
    let id = Uuid::from_bytes(resp.summary.batch_id);
    let skew_label = if resp.summary.skew_ok {
        "passed"
    } else {
        "pending"
    };
    let rollback_label = if resp.summary.revert_verified {
        "ready"
    } else {
        "pending"
    };
    let blast = if resp.repos.iter().any(|r| {
        matches!(
            r.state,
            ContractRepoState::Landed | ContractRepoState::Compensated
        )
    }) {
        BLAST_RADIUS_COMPENSATING
    } else {
        BLAST_RADIUS_REVERSIBLE
    };
    if verbose {
        format!(
            "ContractBatch {id}\n  target={}\n  stage={}\n  state={}\n  repos={}\n  skew_ok={}\n  revert_verified={}\n  blast={blast}\n  traceparent={}\n",
            resp.summary.target_kind.as_str(),
            resp.summary.stage.as_str(),
            resp.summary.state.as_str(),
            resp.summary.repo_count,
            resp.summary.skew_ok,
            resp.summary.revert_verified,
            resp.traceparent,
        )
    } else {
        let target_dev = match resp.summary.target_kind {
            ContractTargetKind::OpenApi => "OpenAPI schema",
            ContractTargetKind::Protobuf => "Protobuf schema",
            ContractTargetKind::CargoPatchOverlay => "local workspace check",
            ContractTargetKind::GenericCommand => "custom check",
        };
        format!(
            "cross-repo contract {id}\n  type: {target_dev}\n  3-stage rollout: {} ({})\n  compatibility check: {skew_label}\n  compensating rollback: {rollback_label}\n  repositories: {}\n  impact: {blast}\n",
            resp.summary.stage.as_str(),
            resp.summary.state.as_str(),
            resp.summary.repo_count,
        )
    }
}

fn parse_uuid_16(raw: &str, label: &str) -> Result<[u8; 16], String> {
    if let Ok(u) = Uuid::parse_str(raw.trim()) {
        return Ok(*u.as_bytes());
    }
    let clean = raw.trim();
    if clean.len() == 32 && clean.bytes().all(|b| b.is_ascii_hexdigit()) {
        let mut out = [0u8; 16];
        for (i, pair) in clean.as_bytes().as_chunks::<2>().0.iter().enumerate() {
            let s = std::str::from_utf8(pair).map_err(|_| format!("invalid {label}"))?;
            out[i] = u8::from_str_radix(s, 16).map_err(|_| format!("invalid {label}"))?;
        }
        return Ok(out);
    }
    Err(format!("{label} must be a UUID or 32 hex chars"))
}

/// Dispatches `srx contract` actions against `srxd`.
pub fn cmd_contract(
    action: ContractAction,
    global_json: bool,
    verbose: bool,
) -> Result<(), String> {
    #[cfg(not(unix))]
    {
        let _ = (action, global_json, verbose);
        return Err("srx contract requires a local Unix daemon socket".to_owned());
    }
    #[cfg(unix)]
    match action {
        ContractAction::Create {
            project,
            target,
            summary,
            repos,
            depends_on,
            state_dir,
            json,
        } => {
            let req = ContractBatchCreateReq {
                idempotency_key: *Uuid::now_v7().as_bytes(),
                project_id: parse_uuid_16(&project, "project")?,
                target_kind: parse_target_kind(&target)?,
                repos: parse_repo_specs(&repos, &depends_on)?,
                summary,
            };
            req.validate().map_err(str::to_owned)?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: ContractBatchGetResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_CONTRACT_BATCH_CREATE,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let human = format_contract_summary(&resp, verbose);
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            print_or_json(&val, json || global_json, &human)
        }
        ContractAction::List {
            project,
            stage,
            limit,
            state_dir,
            json,
        } => {
            let req = ContractBatchListReq {
                project_id: project
                    .as_deref()
                    .map(|p| parse_uuid_16(p, "project"))
                    .transpose()?,
                stage: stage.as_deref().map(parse_stage).transpose()?,
                limit,
            };
            req.validate().map_err(str::to_owned)?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: ContractBatchListResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_CONTRACT_BATCH_LIST,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let mut human = String::new();
            for b in &resp.batches {
                human.push_str(&format!(
                    "{}  {}  {}  repos={}  compatibility={}\n",
                    Uuid::from_bytes(b.batch_id),
                    b.stage.as_str(),
                    b.state.as_str(),
                    b.repo_count,
                    if b.skew_ok { "passed" } else { "pending" }
                ));
            }
            if human.is_empty() {
                human.push_str("No cross-repo contracts found.\n");
            }
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            print_or_json(&val, json || global_json, &human)
        }
        ContractAction::Show {
            batch_id,
            state_dir,
            json,
        }
        | ContractAction::Plan {
            batch_id,
            state_dir,
            json,
        } => {
            let req = ContractBatchGetReq {
                batch_id: parse_uuid_16(&batch_id, "batch_id")?,
            };
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let resp: ContractBatchGetResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_CONTRACT_BATCH_GET,
                &req,
            )
            .map_err(|e| e.to_string())?;
            let human = format_contract_summary(&resp, verbose);
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            print_or_json(&val, json || global_json, &human)
        }
        ContractAction::Verify {
            batch_id,
            dry_run,
            state_dir,
            json,
        } => {
            let id = parse_uuid_16(&batch_id, "batch_id")?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let cur: ContractBatchGetResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_CONTRACT_BATCH_GET,
                &ContractBatchGetReq { batch_id: id },
            )
            .map_err(|e| e.to_string())?;
            let resp: ContractBatchGetResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_CONTRACT_BATCH_VERIFY,
                &ContractBatchVerifyReq {
                    batch_id: id,
                    dry_run,
                    expected_manifest_blake3: cur.summary.manifest_cas_blake3,
                },
            )
            .map_err(|e| e.to_string())?;
            let human = format_contract_summary(&resp, verbose);
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            print_or_json(&val, json || global_json, &human)
        }
        ContractAction::Advance {
            batch_id,
            stage,
            confirm,
            state_dir,
            json,
        } => {
            let id = parse_uuid_16(&batch_id, "batch_id")?;
            let target_stage = parse_stage(&stage)?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let cur: ContractBatchGetResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_CONTRACT_BATCH_GET,
                &ContractBatchGetReq { batch_id: id },
            )
            .map_err(|e| e.to_string())?;
            let resp: ContractBatchGetResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_CONTRACT_BATCH_ADVANCE,
                &ContractBatchAdvanceReq {
                    batch_id: id,
                    target_stage,
                    expected_state: cur.summary.state,
                    expected_manifest_blake3: cur.summary.manifest_cas_blake3,
                    human_confirmed: confirm,
                },
            )
            .map_err(|e| e.to_string())?;
            let human = format_contract_summary(&resp, verbose);
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            print_or_json(&val, json || global_json, &human)
        }
        ContractAction::Revert {
            batch_id,
            plan,
            reason,
            state_dir,
            json,
        } => {
            let id = parse_uuid_16(&batch_id, "batch_id")?;
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let cur: ContractBatchGetResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_CONTRACT_BATCH_GET,
                &ContractBatchGetReq { batch_id: id },
            )
            .map_err(|e| e.to_string())?;
            let resp: ContractBatchRevertResp = rpc_call_structured(
                &dir,
                SocketPlane::Client,
                rpc_kind::CMD_CONTRACT_BATCH_REVERT,
                &ContractBatchRevertReq {
                    batch_id: id,
                    plan_only: plan,
                    reason,
                    expected_state: cur.summary.state,
                },
            )
            .map_err(|e| e.to_string())?;
            let human = format!(
                "compensating rollback {}\n  state: {}\n  impact: {}\n  order: {}\n",
                Uuid::from_bytes(resp.batch_id),
                resp.state.as_str(),
                resp.blast_radius_label,
                resp.revert_order.join(" -> "),
            );
            let val = serde_json::to_value(&resp).map_err(|e| e.to_string())?;
            print_or_json(&val, json || global_json, &human)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use srx_proto::{ContractBatchState, ContractBatchSummary};

    #[test]
    fn parses_targets_stages_and_repo_specs() {
        assert_eq!(
            parse_target_kind("cargo-patch"),
            Ok(ContractTargetKind::CargoPatchOverlay)
        );
        assert_eq!(parse_stage("migrate"), Ok(ContractStage::Migrate));
        let repos = parse_repo_specs(
            &[
                "sharbh:crates/srx-proto:main:expand".to_owned(),
                "mandrh:mandrh-core:main:migrate".to_owned(),
            ],
            &["mandrh:sharbh".to_owned()],
        )
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(repos.len(), 2);
        assert_eq!(repos[1].depends_on, vec!["sharbh"]);
        assert!(parse_repo_specs(&["bad".to_owned()], &[]).is_err());
    }

    #[test]
    fn formats_developer_vocabulary_by_default_and_engine_ids_when_verbose() {
        let resp = ContractBatchGetResp {
            summary: ContractBatchSummary {
                batch_id: [0x11; 16],
                project_id: [0x22; 16],
                contract_tx_id: [0x33; 16],
                target_kind: ContractTargetKind::CargoPatchOverlay,
                stage: ContractStage::Expand,
                state: ContractBatchState::Verified,
                repo_count: 2,
                skew_ok: true,
                revert_verified: true,
                manifest_cas_blake3: [0x44; 32],
                updated_ns: 1_000,
            },
            repos: Vec::new(),
            skew_matrix: Vec::new(),
            traceparent: "00-0123456789abcdef0123456789abcdef-0123456789abcdef-01".to_owned(),
        };
        let dev = format_contract_summary(&resp, false);
        assert!(dev.contains("cross-repo contract"));
        assert!(dev.contains("local workspace check"));
        assert!(dev.contains("compatibility check: passed"));
        assert!(dev.contains("compensating rollback: ready"));
        assert!(!dev.contains("ContractBatch"));

        let eng = format_contract_summary(&resp, true);
        assert!(eng.contains("ContractBatch"));
        assert!(eng.contains("skew_ok=true"));
        assert!(eng.contains("traceparent="));
    }
}
