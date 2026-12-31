//! Cross-repo contract DAG validation, staging-ref CAS saga, and compensating revert planning (`RFC-B`).

use crate::VcsError;
use crate::runner::{
    HardenedGitRunner, oid_to_hex, parse_oid_hex, validate_ref_name, zero_oid_hex,
};
use crate::schema::validate_canonical_oid;
use srx_proto::{
    BLAST_RADIUS_COMPENSATING, BLAST_RADIUS_REVERSIBLE, CONTRACT_STAGING_REF_PREFIX,
    ContractRepoDraft, ContractRepoEntry, ContractRepoState, Oid, RepoHashAlgo,
    validate_contract_rel_path,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;

/// Pre-verified compensating revert plan computed in reverse topological order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompensatingRevertPlan {
    pub blast_radius_label: &'static str,
    pub revert_order: Vec<String>,
    pub has_landed_repos: bool,
}

/// Deterministic recovery outcome when repository `k` of `N` fails mid-rollout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartialFailureRecovery {
    pub failed_repo_id: String,
    pub frozen_downstream_repos: Vec<String>,
    pub updated_states: BTreeMap<String, ContractRepoState>,
}

/// Formats the canonical staging ref for one contract batch (`refs/heads/srx-contract/<hex>`).
pub fn staging_ref_for_batch(batch_id: &[u8; 16]) -> Result<String, VcsError> {
    let mut hex = String::with_capacity(32);
    for b in batch_id {
        use std::fmt::Write as _;
        let _ = write!(hex, "{b:02x}");
    }
    let ref_name = format!("{CONTRACT_STAGING_REF_PREFIX}{hex}");
    validate_ref_name(&ref_name, "staging_ref")?;
    Ok(ref_name)
}

/// Validates contract repository DAG edges with Kahn's topological sort (`RFC-B`).
///
/// Rejects cycles, duplicate repo IDs, unknown dependencies, invalid branch names,
/// and traversal paths.
pub fn validate_contract_dag(repos: &[ContractRepoDraft]) -> Result<Vec<String>, VcsError> {
    if repos.is_empty() {
        return Err(VcsError::Io(
            "contract batch requires at least one repo".to_owned(),
        ));
    }
    let mut ids = BTreeSet::new();
    for repo in repos {
        repo.validate().map_err(|m| VcsError::Io(m.to_owned()))?;
        validate_ref_name(&repo.target_branch, "target_branch")?;
        validate_contract_rel_path(&repo.repo_rel_path).map_err(|m| VcsError::Io(m.to_owned()))?;
        if !ids.insert(repo.repo_id.as_str()) {
            return Err(VcsError::Io(format!(
                "duplicate repo_id '{}'",
                repo.repo_id
            )));
        }
    }
    let edges: Vec<(String, Vec<String>)> = repos
        .iter()
        .map(|r| (r.repo_id.clone(), r.depends_on.clone()))
        .collect();
    topo_sort_edges(&edges)
}

/// Computes a reverse-topological compensating revert plan over persisted repo entries.
///
/// Enforces that every `Landed` repository already carries a pre-verified `revert_commit_oid`.
pub fn plan_compensating_revert(
    repos: &[ContractRepoEntry],
) -> Result<CompensatingRevertPlan, VcsError> {
    let edges: Vec<(String, Vec<String>)> = repos
        .iter()
        .map(|r| (r.repo_id.clone(), r.depends_on.clone()))
        .collect();
    let mut order = topo_sort_edges(&edges)?;
    order.reverse();

    let mut has_landed_repos = false;
    for repo in repos {
        if repo.state == ContractRepoState::Landed {
            has_landed_repos = true;
            if repo.revert_commit_oid.is_none() {
                return Err(VcsError::Io(format!(
                    "landed repo '{}' lacks pre-verified revert_commit_oid",
                    repo.repo_id
                )));
            }
        }
    }
    let blast_radius_label = if has_landed_repos {
        BLAST_RADIUS_COMPENSATING
    } else {
        BLAST_RADIUS_REVERSIBLE
    };
    Ok(CompensatingRevertPlan {
        blast_radius_label,
        revert_order: order,
        has_landed_repos,
    })
}

/// Stages a candidate commit on `refs/heads/srx-contract/<batch_id>` using strict CAS.
pub fn prepare_staging_ref(
    runner: &HardenedGitRunner,
    repo_root: &Path,
    batch_id: &[u8; 16],
    candidate_oid: &Oid,
    expected_old_oid: Option<&Oid>,
) -> Result<String, VcsError> {
    let staging_ref = staging_ref_for_batch(batch_id)?;
    advance_ref_cas(
        runner,
        repo_root,
        &staging_ref,
        expected_old_oid,
        candidate_oid,
    )?;
    Ok(staging_ref)
}

/// Updates one Git ref strictly via compare-and-swap (`git update-ref <ref> <new> <old>`).
///
/// Never passes `--force` or `--force-with-lease`.
pub fn advance_ref_cas(
    runner: &HardenedGitRunner,
    repo_root: &Path,
    ref_name: &str,
    expected_old_oid: Option<&Oid>,
    new_oid: &Oid,
) -> Result<(), VcsError> {
    validate_ref_name(ref_name, "ref_name")?;
    validate_canonical_oid(new_oid)?;
    if let Some(old) = expected_old_oid {
        validate_canonical_oid(old)?;
        if old.algo != new_oid.algo {
            return Err(VcsError::HashAlgoMismatch {
                expected: old.algo,
                found: new_oid.algo,
            });
        }
    }
    let new_hex = oid_to_hex(new_oid);
    let old_hex = match expected_old_oid {
        Some(old) => oid_to_hex(old),
        None => zero_oid_hex(new_oid.algo).to_owned(),
    };
    let (code, _, stderr) = runner.run_status(
        repo_root,
        &["update-ref", ref_name, &new_hex, &old_hex],
        &[],
    )?;
    if code == 0 {
        return Ok(());
    }
    let err = String::from_utf8_lossy(&stderr);
    if err.contains("expected") || err.contains("is at") || err.contains("cannot lock ref") {
        return Err(VcsError::RefCasConflict {
            ref_name: ref_name.to_owned(),
        });
    }
    Err(VcsError::Io(format!(
        "git update-ref {ref_name} failed (exit {code}): {}",
        err.trim()
    )))
}

/// Computes and verifies a compensating revert tree for `candidate_oid` relative to `base_oid`.
///
/// Uses `git commit-tree` with the base tree and `candidate_oid` as parent, keeping the
/// working tree untouched and returning the verified revert commit OID.
pub fn verify_compensating_revert_on_staging(
    runner: &HardenedGitRunner,
    repo_root: &Path,
    base_oid: &Oid,
    candidate_oid: &Oid,
) -> Result<Oid, VcsError> {
    validate_canonical_oid(base_oid)?;
    validate_canonical_oid(candidate_oid)?;
    if base_oid.algo != candidate_oid.algo {
        return Err(VcsError::HashAlgoMismatch {
            expected: base_oid.algo,
            found: candidate_oid.algo,
        });
    }
    let base_hex = oid_to_hex(base_oid);
    let cand_hex = oid_to_hex(candidate_oid);
    let (tree_code, tree_out, tree_err) = runner.run_status(
        repo_root,
        &["rev-parse", &format!("{base_hex}^{{tree}}")],
        &[],
    )?;
    if tree_code != 0 {
        return Err(VcsError::Io(format!(
            "resolve base tree failed: {}",
            String::from_utf8_lossy(&tree_err).trim()
        )));
    }
    let tree_hex = String::from_utf8_lossy(&tree_out).trim().to_owned();
    let (c_code, c_out, c_err) = runner.run_status(
        repo_root,
        &[
            "commit-tree",
            &tree_hex,
            "-p",
            &cand_hex,
            "-m",
            "chore(contract): pre-verified compensating revert",
        ],
        &[
            ("GIT_AUTHOR_NAME", "Sharbh Contract Bot"),
            ("GIT_AUTHOR_EMAIL", "contracts@sharbh.local"),
            ("GIT_COMMITTER_NAME", "Sharbh Contract Bot"),
            ("GIT_COMMITTER_EMAIL", "contracts@sharbh.local"),
        ],
    )?;
    if c_code != 0 {
        return Err(VcsError::Io(format!(
            "create compensating revert commit failed: {}",
            String::from_utf8_lossy(&c_err).trim()
        )));
    }
    let revert_hex = String::from_utf8_lossy(&c_out).trim().to_owned();
    let revert_oid = parse_oid_hex(&revert_hex)?;
    if revert_oid.algo != base_oid.algo {
        return Err(VcsError::HashAlgoMismatch {
            expected: base_oid.algo,
            found: revert_oid.algo,
        });
    }
    Ok(revert_oid)
}

/// Computes deterministic recovery states when `failed_repo_id` fails mid-rollout.
///
/// Marks the failed repo `ConflictWaiting` and freezes all transitive downstream dependents
/// while leaving already-`Landed` repositories unchanged.
pub fn recover_after_partial_failure(
    repos: &[ContractRepoEntry],
    failed_repo_id: &str,
) -> Result<PartialFailureRecovery, VcsError> {
    if !repos.iter().any(|r| r.repo_id == failed_repo_id) {
        return Err(VcsError::Io(format!(
            "unknown failed_repo_id '{failed_repo_id}'"
        )));
    }
    let mut dependents: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for repo in repos {
        for dep in &repo.depends_on {
            dependents
                .entry(dep.as_str())
                .or_default()
                .push(repo.repo_id.as_str());
        }
    }
    let mut frozen = BTreeSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(failed_repo_id);
    while let Some(curr) = queue.pop_front() {
        if let Some(children) = dependents.get(curr) {
            for &child in children {
                if frozen.insert(child.to_owned()) {
                    queue.push_back(child);
                }
            }
        }
    }

    let mut updated_states = BTreeMap::new();
    for repo in repos {
        let next = if repo.repo_id == failed_repo_id {
            ContractRepoState::ConflictWaiting
        } else if frozen.contains(&repo.repo_id) && repo.state != ContractRepoState::Landed {
            ContractRepoState::Pending
        } else {
            repo.state
        };
        updated_states.insert(repo.repo_id.clone(), next);
    }

    Ok(PartialFailureRecovery {
        failed_repo_id: failed_repo_id.to_owned(),
        frozen_downstream_repos: frozen.into_iter().collect(),
        updated_states,
    })
}

fn topo_sort_edges(edges: &[(String, Vec<String>)]) -> Result<Vec<String>, VcsError> {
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
                return Err(VcsError::Io(format!(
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
        return Err(VcsError::Io(
            "contract batch dependency graph contains a cycle".to_owned(),
        ));
    }
    Ok(order)
}

/// Reads the current OID for `ref_name` if it exists, returning `Ok(None)` if unborn/missing.
pub fn read_ref_oid(
    runner: &HardenedGitRunner,
    repo_root: &Path,
    ref_name: &str,
    algo: RepoHashAlgo,
) -> Result<Option<Oid>, VcsError> {
    validate_ref_name(ref_name, "ref_name")?;
    let (code, stdout, _) = runner.run_status(
        repo_root,
        &["rev-parse", "--verify", "--quiet", ref_name],
        &[],
    )?;
    if code != 0 {
        return Ok(None);
    }
    let hex = String::from_utf8_lossy(&stdout).trim().to_owned();
    if hex.is_empty() {
        return Ok(None);
    }
    let oid = parse_oid_hex(&hex)?;
    if oid.algo != algo {
        return Err(VcsError::HashAlgoMismatch {
            expected: algo,
            found: oid.algo,
        });
    }
    Ok(Some(oid))
}
