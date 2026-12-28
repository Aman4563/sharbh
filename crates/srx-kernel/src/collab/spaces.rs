//! Pure `L0` multi-principal Team Space membership DAG and atomic epoch rotation (`ADR-0036`).
//!
//! Kept in `srx-kernel` (`L0`) and re-exported by `srx-collab` (`L2`) so `srxd` stays free of
//! any `L0 -> L2` Cargo edge.

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_proto::PeerRole;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use thiserror::Error;

/// Maximum active principal seats permitted in one Team Space (`ADR-0036`).
pub const MAX_SPACE_SEATS: usize = 64;
/// Domain separation prefix for signed [`SpaceDagNode`] records.
pub const SPACE_DAG_SIGN_DOMAIN: &[u8] = b"SRX-SPACE-DAG-V1\0";
/// Maximum DAG nodes accepted in a single [`merge_space_dag`] call.
pub const MAX_SPACE_DAG_NODES: usize = 16_384;
/// Maximum parent references allowed on one [`SpaceDagNode`].
pub const MAX_SPACE_DAG_PARENTS: usize = 64;
/// Maximum UTF-8 byte length for a `space_id`.
pub const MAX_SPACE_ID_BYTES: usize = 64;
/// Maximum serialized byte length for a single wrapped member DEK stanza.
pub const MAX_MEMBER_STANZA_BYTES: usize = 16_384;

mod sig64 {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(bytes: &[u8; 64], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_bytes(bytes.as_slice())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[u8; 64], D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = Vec::<u8>::deserialize(deserializer)?;
        if raw.len() != 64 {
            return Err(serde::de::Error::invalid_length(raw.len(), &"64 bytes"));
        }
        let mut out = [0u8; 64];
        out.copy_from_slice(&raw);
        Ok(out)
    }
}

/// Typed errors emitted by multi-principal Space DAG validation and merge rules.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SpaceError {
    #[error("invalid space input: {0}")]
    InvalidInput(String),
    #[error("invalid space DAG node signature or hash")]
    InvalidSignature,
    #[error("unauthorized role for space operation")]
    UnauthorizedRole,
    #[error("LastAdminProtected: cannot remove the sole remaining Space Operator")]
    LastAdminProtected,
    #[error("KeyEquivocationDetected: mutual concurrent admin removals halted")]
    KeyEquivocationDetected,
    #[error("SpaceSeatLimitExceeded: Space exceeds {MAX_SPACE_SEATS} seats")]
    SpaceSeatLimitExceeded,
    #[error("ObsoleteEpoch: write epoch {provided} does not match current epoch {current}")]
    ObsoleteEpoch { provided: u64, current: u64 },
    #[error("unknown or already-removed space member")]
    UnknownMember,
    #[error("space cryptographic failure: {0}")]
    Crypto(String),
    #[error("PqcUnavailable: envelope_ver >= 2 requires opt-in identity-pqc")]
    PqcUnavailable,
}

/// Signed operation carried by one [`SpaceDagNode`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum SpaceDagOp {
    Genesis {
        space_id: String,
        epoch: u64,
        epoch_header_sha256: [u8; 32],
        dek_commitment_sha256: [u8; 32],
    },
    AddMember {
        member_pk: [u8; 32],
        role: PeerRole,
        epoch: u64,
        epoch_header_sha256: [u8; 32],
    },
    GrantRole {
        member_pk: [u8; 32],
        role: PeerRole,
    },
    RotateEpoch {
        new_epoch: u64,
        epoch_header_sha256: [u8; 32],
        dek_commitment_sha256: [u8; 32],
    },
    RemoveMemberAndRotate {
        removed_pk: [u8; 32],
        new_epoch: u64,
        epoch_header_sha256: [u8; 32],
        new_dek_commitment_sha256: [u8; 32],
    },
}

/// One signed node inside a Space's causal `SpaceMembershipDag`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpaceDagNode {
    pub node_hash: [u8; 32],
    pub space_id: String,
    pub parent_hashes: Vec<[u8; 32]>,
    pub author_pk: [u8; 32],
    pub op: SpaceDagOp,
    pub created_ns: i64,
    #[serde(with = "sig64")]
    pub sig: [u8; 64],
}

/// One principal-key wrapped Space DEK stanza stored in a detached epoch header.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemberDekStanza {
    pub member_pk: [u8; 32],
    pub envelope_ver: u16,
    pub stanza_bytes: Vec<u8>,
}

/// Detached CAS object storing per-principal wrapped Space DEKs for one epoch.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DetachedEpochHeader {
    pub space_id: String,
    pub epoch: u64,
    pub dek_commitment_sha256: [u8; 32],
    pub stanzas: Vec<MemberDekStanza>,
}

impl DetachedEpochHeader {
    /// Computes the canonical SHA-256 digest of this header using RFC 8785 JCS.
    pub fn header_sha256(&self) -> Result<[u8; 32], SpaceError> {
        validate_space_id(&self.space_id)?;
        let val = serde_json::to_value(self).map_err(|e| SpaceError::Crypto(e.to_string()))?;
        let jcs = crate::to_jcs(&val).map_err(|e| SpaceError::Crypto(e.to_string()))?;
        let mut h = Sha256::new();
        h.update(b"SRX-SPACE-EPOCH-HDR-V1\0");
        h.update(jcs.as_bytes());
        let d = h.finalize();
        let mut out = [0u8; 32];
        out.copy_from_slice(&d);
        Ok(out)
    }

    /// Validates seat cap, exact active-member coverage, and opt-in `identity-pqc` gating.
    pub fn validate_detached_header(
        &self,
        active_members: &BTreeMap<[u8; 32], PeerRole>,
        require_pqc: bool,
    ) -> Result<(), SpaceError> {
        validate_space_id(&self.space_id)?;
        if self.epoch == 0 {
            return Err(SpaceError::InvalidInput("epoch must be >= 1".to_owned()));
        }
        if self.dek_commitment_sha256 == [0u8; 32] {
            return Err(SpaceError::InvalidInput(
                "dek_commitment_sha256 must be non-zero".to_owned(),
            ));
        }
        if active_members.len() > MAX_SPACE_SEATS || self.stanzas.len() > MAX_SPACE_SEATS {
            return Err(SpaceError::SpaceSeatLimitExceeded);
        }
        if require_pqc && !cfg!(feature = "identity-pqc") {
            return Err(SpaceError::PqcUnavailable);
        }
        let mut seen = BTreeSet::new();
        for stanza in &self.stanzas {
            if !active_members.contains_key(&stanza.member_pk) {
                return Err(SpaceError::UnknownMember);
            }
            if !seen.insert(stanza.member_pk) {
                return Err(SpaceError::InvalidInput(
                    "duplicate member stanza in epoch header".to_owned(),
                ));
            }
            if stanza.stanza_bytes.is_empty() || stanza.stanza_bytes.len() > MAX_MEMBER_STANZA_BYTES
            {
                return Err(SpaceError::InvalidInput(
                    "stanza_bytes length out of bounds".to_owned(),
                ));
            }
            if require_pqc && stanza.envelope_ver < 2 {
                return Err(SpaceError::PqcUnavailable);
            }
        }
        if seen.len() != active_members.len() {
            return Err(SpaceError::InvalidInput(
                "epoch header must wrap DEK for every active member".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Deterministic merged state of a Space's causal `SpaceMembershipDag`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MergedSpaceState {
    pub space_id: String,
    pub current_epoch: u64,
    pub current_epoch_header_sha256: [u8; 32],
    pub current_dek_commitment_sha256: [u8; 32],
    pub members: BTreeMap<[u8; 32], PeerRole>,
    pub revoked_members: BTreeSet<[u8; 32]>,
    pub heads: BTreeSet<[u8; 32]>,
    pub historical_epochs: BTreeMap<u64, [u8; 32]>,
}

fn validate_space_id(space_id: &str) -> Result<(), SpaceError> {
    if space_id.is_empty()
        || space_id.len() > MAX_SPACE_ID_BYTES
        || space_id
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        return Err(SpaceError::InvalidInput("invalid space_id".to_owned()));
    }
    Ok(())
}

#[derive(Serialize)]
struct SpaceNodeSignBody<'a> {
    space_id: &'a str,
    parent_hashes: &'a [[u8; 32]],
    author_pk: &'a [u8; 32],
    op: &'a SpaceDagOp,
    created_ns: i64,
}

/// Computes the domain-separated SHA-256 hash and signing preimage of a [`SpaceDagNode`].
pub fn compute_space_node_hash(
    space_id: &str,
    parent_hashes: &[[u8; 32]],
    author_pk: &[u8; 32],
    op: &SpaceDagOp,
    created_ns: i64,
) -> Result<[u8; 32], SpaceError> {
    validate_space_id(space_id)?;
    if parent_hashes.len() > MAX_SPACE_DAG_PARENTS {
        return Err(SpaceError::InvalidInput(
            "too many parent hashes".to_owned(),
        ));
    }
    let body = SpaceNodeSignBody {
        space_id,
        parent_hashes,
        author_pk,
        op,
        created_ns,
    };
    let val = serde_json::to_value(&body).map_err(|e| SpaceError::Crypto(e.to_string()))?;
    let jcs = crate::to_jcs(&val).map_err(|e| SpaceError::Crypto(e.to_string()))?;
    let mut h = Sha256::new();
    h.update(SPACE_DAG_SIGN_DOMAIN);
    h.update(jcs.as_bytes());
    let d = h.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&d);
    Ok(out)
}

/// Constructs and Ed25519-signs a [`SpaceDagNode`].
pub fn sign_space_dag_node(
    space_id: &str,
    parent_hashes: Vec<[u8; 32]>,
    signing_key: &SigningKey,
    op: SpaceDagOp,
    created_ns: i64,
) -> Result<SpaceDagNode, SpaceError> {
    let mut sorted_parents = parent_hashes;
    sorted_parents.sort();
    sorted_parents.dedup();
    let author_pk = signing_key.verifying_key().to_bytes();
    let node_hash =
        compute_space_node_hash(space_id, &sorted_parents, &author_pk, &op, created_ns)?;
    let sig = signing_key.sign(&node_hash).to_bytes();
    Ok(SpaceDagNode {
        node_hash,
        space_id: space_id.to_owned(),
        parent_hashes: sorted_parents,
        author_pk,
        op,
        created_ns,
        sig,
    })
}

/// Verifies a [`SpaceDagNode`]'s canonical hash and Ed25519 signature.
pub fn verify_space_dag_node(node: &SpaceDagNode) -> Result<(), SpaceError> {
    validate_space_id(&node.space_id)?;
    if node.parent_hashes.len() > MAX_SPACE_DAG_PARENTS {
        return Err(SpaceError::InvalidInput(
            "too many parent hashes".to_owned(),
        ));
    }
    let expected_hash = compute_space_node_hash(
        &node.space_id,
        &node.parent_hashes,
        &node.author_pk,
        &node.op,
        node.created_ns,
    )?;
    if expected_hash != node.node_hash {
        return Err(SpaceError::InvalidSignature);
    }
    let vk = VerifyingKey::from_bytes(&node.author_pk).map_err(|_| SpaceError::InvalidSignature)?;
    if vk.is_weak() {
        return Err(SpaceError::InvalidSignature);
    }
    let sig = Signature::from_bytes(&node.sig);
    vk.verify_strict(&node.node_hash, &sig)
        .map_err(|_| SpaceError::InvalidSignature)
}

#[derive(Clone, Debug)]
struct LocalState {
    epoch: u64,
    epoch_header_sha256: [u8; 32],
    dek_commitment_sha256: [u8; 32],
    members: BTreeMap<[u8; 32], PeerRole>,
    revoked: BTreeSet<[u8; 32]>,
    historical_epochs: BTreeMap<u64, [u8; 32]>,
}

fn count_admins(members: &BTreeMap<[u8; 32], PeerRole>) -> usize {
    members
        .values()
        .filter(|r| **r == PeerRole::Operator)
        .count()
}

fn are_concurrent(
    ancestors: &BTreeMap<[u8; 32], BTreeSet<[u8; 32]>>,
    a: &[u8; 32],
    b: &[u8; 32],
) -> bool {
    if a == b {
        return false;
    }
    let a_anc_b = ancestors.get(b).is_some_and(|s| s.contains(a));
    let b_anc_a = ancestors.get(a).is_some_and(|s| s.contains(b));
    !a_anc_b && !b_anc_a
}

/// Validates and deterministically merges a Space's causal `SpaceMembershipDag`.
pub fn merge_space_dag(nodes: &[SpaceDagNode]) -> Result<MergedSpaceState, SpaceError> {
    if nodes.is_empty() {
        return Err(SpaceError::InvalidInput("empty space DAG".to_owned()));
    }
    if nodes.len() > MAX_SPACE_DAG_NODES {
        return Err(SpaceError::InvalidInput(
            "space DAG exceeds MAX_SPACE_DAG_NODES".to_owned(),
        ));
    }

    let expected_space_id = nodes[0].space_id.clone();
    validate_space_id(&expected_space_id)?;

    let mut by_hash: BTreeMap<[u8; 32], &SpaceDagNode> = BTreeMap::new();
    let mut genesis_hashes = Vec::new();
    for node in nodes {
        if node.space_id != expected_space_id {
            return Err(SpaceError::InvalidInput(
                "mixed space_id in DAG merge".to_owned(),
            ));
        }
        verify_space_dag_node(node)?;
        if by_hash.insert(node.node_hash, node).is_some() {
            return Err(SpaceError::InvalidInput(
                "duplicate node_hash in DAG".to_owned(),
            ));
        }
        if matches!(node.op, SpaceDagOp::Genesis { .. }) {
            if !node.parent_hashes.is_empty() {
                return Err(SpaceError::InvalidInput(
                    "genesis node must have zero parents".to_owned(),
                ));
            }
            genesis_hashes.push(node.node_hash);
        } else if node.parent_hashes.is_empty() {
            return Err(SpaceError::InvalidInput(
                "non-genesis node must have at least one parent".to_owned(),
            ));
        }
    }
    if genesis_hashes.len() != 1 {
        return Err(SpaceError::InvalidInput(
            "space DAG must contain exactly one genesis node".to_owned(),
        ));
    }

    // Build adjacency and verify all parents exist.
    let mut children: BTreeMap<[u8; 32], Vec<[u8; 32]>> = BTreeMap::new();
    let mut indegree: BTreeMap<[u8; 32], usize> = BTreeMap::new();
    let mut has_children: BTreeSet<[u8; 32]> = BTreeSet::new();
    for (&hash, node) in &by_hash {
        indegree.entry(hash).or_insert(0);
        for parent in &node.parent_hashes {
            if !by_hash.contains_key(parent) {
                return Err(SpaceError::InvalidInput(
                    "missing parent node in DAG".to_owned(),
                ));
            }
            children.entry(*parent).or_default().push(hash);
            has_children.insert(*parent);
            *indegree.entry(hash).or_insert(0) += 1;
        }
    }

    // Deterministic topological sort via Kahn's algorithm ordered by node_hash.
    let mut ready: BTreeSet<[u8; 32]> = indegree
        .iter()
        .filter(|&(_, &deg)| deg == 0)
        .map(|(&h, _)| h)
        .collect();
    let mut topo = Vec::with_capacity(by_hash.len());
    while let Some(hash) = ready.pop_first() {
        topo.push(hash);
        if let Some(ch_list) = children.get(&hash) {
            for &ch in ch_list {
                if let Some(deg) = indegree.get_mut(&ch) {
                    *deg = deg.saturating_sub(1);
                    if *deg == 0 {
                        ready.insert(ch);
                    }
                }
            }
        }
    }
    if topo.len() != by_hash.len() {
        return Err(SpaceError::InvalidInput(
            "cycle detected in space DAG".to_owned(),
        ));
    }

    // Compute ancestor sets for concurrency detection.
    let mut ancestors: BTreeMap<[u8; 32], BTreeSet<[u8; 32]>> = BTreeMap::new();
    for &hash in &topo {
        let mut set = BTreeSet::new();
        if let Some(node) = by_hash.get(&hash) {
            for p in &node.parent_hashes {
                set.insert(*p);
                if let Some(p_anc) = ancestors.get(p) {
                    set.extend(p_anc.iter().copied());
                }
            }
        }
        ancestors.insert(hash, set);
    }

    // Check mutual concurrent admin removals FIRST -> KeyEquivocationDetected.
    let removals: Vec<(&SpaceDagNode, [u8; 32])> = topo
        .iter()
        .filter_map(|h| {
            let n = *by_hash.get(h)?;
            if let SpaceDagOp::RemoveMemberAndRotate { removed_pk, .. } = &n.op {
                Some((n, *removed_pk))
            } else {
                None
            }
        })
        .collect();
    for (i, (a, a_removed)) in removals.iter().enumerate() {
        for (b, b_removed) in &removals[i + 1..] {
            if are_concurrent(&ancestors, &a.node_hash, &b.node_hash)
                && a.author_pk == *b_removed
                && b.author_pk == *a_removed
            {
                return Err(SpaceError::KeyEquivocationDetected);
            }
        }
    }

    // Validate each node against its causal parent state and compute local views.
    let mut states: BTreeMap<[u8; 32], LocalState> = BTreeMap::new();
    for &hash in &topo {
        let Some(node) = by_hash.get(&hash).copied() else {
            return Err(SpaceError::InvalidInput("missing node in topo".to_owned()));
        };
        if let SpaceDagOp::Genesis {
            space_id,
            epoch,
            epoch_header_sha256,
            dek_commitment_sha256,
        } = &node.op
        {
            if space_id != &expected_space_id {
                return Err(SpaceError::InvalidInput(
                    "genesis space_id mismatch".to_owned(),
                ));
            }
            if *epoch == 0 || *dek_commitment_sha256 == [0u8; 32] {
                return Err(SpaceError::InvalidInput(
                    "genesis epoch and DEK commitment must be non-zero".to_owned(),
                ));
            }
            let mut members = BTreeMap::new();
            members.insert(node.author_pk, PeerRole::Operator);
            let mut historical_epochs = BTreeMap::new();
            historical_epochs.insert(*epoch, *epoch_header_sha256);
            states.insert(
                hash,
                LocalState {
                    epoch: *epoch,
                    epoch_header_sha256: *epoch_header_sha256,
                    dek_commitment_sha256: *dek_commitment_sha256,
                    members,
                    revoked: BTreeSet::new(),
                    historical_epochs,
                },
            );
            continue;
        }

        // Combine causal parent states.
        let mut combined = merge_local_states(&node.parent_hashes, &states, &by_hash, &ancestors)?;
        if combined.revoked.contains(&node.author_pk) {
            return Err(SpaceError::UnauthorizedRole);
        }
        let author_role = combined
            .members
            .get(&node.author_pk)
            .copied()
            .ok_or(SpaceError::UnauthorizedRole)?;
        if author_role != PeerRole::Operator {
            return Err(SpaceError::UnauthorizedRole);
        }
        apply_op_to_local(&mut combined, &node.op)?;
        states.insert(hash, combined);
    }

    let heads: BTreeSet<[u8; 32]> = by_hash
        .keys()
        .copied()
        .filter(|h| !has_children.contains(h))
        .collect();
    let head_vec: Vec<[u8; 32]> = heads.iter().copied().collect();
    let final_local = if head_vec.len() == 1 {
        states
            .get(&head_vec[0])
            .cloned()
            .ok_or_else(|| SpaceError::InvalidInput("missing head state".to_owned()))?
    } else {
        merge_local_states(&head_vec, &states, &by_hash, &ancestors)?
    };
    if count_admins(&final_local.members) == 0 {
        return Err(SpaceError::LastAdminProtected);
    }

    Ok(MergedSpaceState {
        space_id: expected_space_id,
        current_epoch: final_local.epoch,
        current_epoch_header_sha256: final_local.epoch_header_sha256,
        current_dek_commitment_sha256: final_local.dek_commitment_sha256,
        members: final_local.members,
        revoked_members: final_local.revoked,
        heads,
        historical_epochs: final_local.historical_epochs,
    })
}

fn apply_op_to_local(state: &mut LocalState, op: &SpaceDagOp) -> Result<(), SpaceError> {
    match op {
        SpaceDagOp::Genesis { .. } => {
            Err(SpaceError::InvalidInput("unexpected genesis op".to_owned()))
        }
        SpaceDagOp::AddMember {
            member_pk,
            role,
            epoch,
            epoch_header_sha256,
        } => {
            if state.revoked.contains(member_pk) {
                return Err(SpaceError::UnauthorizedRole);
            }
            if !state.members.contains_key(member_pk) && state.members.len() >= MAX_SPACE_SEATS {
                return Err(SpaceError::SpaceSeatLimitExceeded);
            }
            if *epoch < state.epoch {
                return Err(SpaceError::ObsoleteEpoch {
                    provided: *epoch,
                    current: state.epoch,
                });
            }
            state.members.insert(*member_pk, *role);
            if *epoch > state.epoch {
                state.epoch = *epoch;
                state.epoch_header_sha256 = *epoch_header_sha256;
                state.historical_epochs.insert(*epoch, *epoch_header_sha256);
            }
            Ok(())
        }
        SpaceDagOp::GrantRole { member_pk, role } => {
            if state.revoked.contains(member_pk) || !state.members.contains_key(member_pk) {
                return Err(SpaceError::UnknownMember);
            }
            let prev = state.members.get(member_pk).copied();
            if prev == Some(PeerRole::Operator)
                && *role != PeerRole::Operator
                && count_admins(&state.members) <= 1
            {
                return Err(SpaceError::LastAdminProtected);
            }
            state.members.insert(*member_pk, *role);
            Ok(())
        }
        SpaceDagOp::RotateEpoch {
            new_epoch,
            epoch_header_sha256,
            dek_commitment_sha256,
        } => {
            if *new_epoch <= state.epoch {
                return Err(SpaceError::ObsoleteEpoch {
                    provided: *new_epoch,
                    current: state.epoch,
                });
            }
            if *dek_commitment_sha256 == [0u8; 32]
                || *dek_commitment_sha256 == state.dek_commitment_sha256
            {
                return Err(SpaceError::InvalidInput(
                    "RotateEpoch must supply a fresh DEK commitment".to_owned(),
                ));
            }
            state.epoch = *new_epoch;
            state.epoch_header_sha256 = *epoch_header_sha256;
            state.dek_commitment_sha256 = *dek_commitment_sha256;
            state
                .historical_epochs
                .insert(*new_epoch, *epoch_header_sha256);
            Ok(())
        }
        SpaceDagOp::RemoveMemberAndRotate {
            removed_pk,
            new_epoch,
            epoch_header_sha256,
            new_dek_commitment_sha256,
        } => {
            let role = state
                .members
                .get(removed_pk)
                .copied()
                .ok_or(SpaceError::UnknownMember)?;
            if role == PeerRole::Operator && count_admins(&state.members) <= 1 {
                return Err(SpaceError::LastAdminProtected);
            }
            if *new_epoch <= state.epoch {
                return Err(SpaceError::ObsoleteEpoch {
                    provided: *new_epoch,
                    current: state.epoch,
                });
            }
            if *new_dek_commitment_sha256 == [0u8; 32]
                || *new_dek_commitment_sha256 == state.dek_commitment_sha256
            {
                return Err(SpaceError::InvalidInput(
                    "RemoveMemberAndRotate must generate a fresh DEK".to_owned(),
                ));
            }
            state.members.remove(removed_pk);
            state.revoked.insert(*removed_pk);
            state.epoch = *new_epoch;
            state.epoch_header_sha256 = *epoch_header_sha256;
            state.dek_commitment_sha256 = *new_dek_commitment_sha256;
            state
                .historical_epochs
                .insert(*new_epoch, *epoch_header_sha256);
            Ok(())
        }
    }
}

fn merge_local_states(
    parents: &[[u8; 32]],
    states: &BTreeMap<[u8; 32], LocalState>,
    by_hash: &BTreeMap<[u8; 32], &SpaceDagNode>,
    ancestors: &BTreeMap<[u8; 32], BTreeSet<[u8; 32]>>,
) -> Result<LocalState, SpaceError> {
    if parents.len() == 1 {
        return states
            .get(&parents[0])
            .cloned()
            .ok_or_else(|| SpaceError::InvalidInput("missing parent state".to_owned()));
    }

    // Collect union of revocations across parent branches.
    let mut revoked = BTreeSet::new();
    let mut max_epoch = 0u64;
    let mut latest_header = [0u8; 32];
    let mut latest_dek = [0u8; 32];
    let mut historical_epochs = BTreeMap::new();
    let mut branch_members: Vec<([u8; 32], &LocalState)> = Vec::new();
    let mut epoch_advancing_branches = 0usize;

    for p in parents {
        let s = states
            .get(p)
            .ok_or_else(|| SpaceError::InvalidInput("missing parent state".to_owned()))?;
        revoked.extend(s.revoked.iter().copied());
        historical_epochs.extend(s.historical_epochs.iter().map(|(k, v)| (*k, *v)));
        if s.epoch >= max_epoch {
            max_epoch = s.epoch;
            latest_header = s.epoch_header_sha256;
            latest_dek = s.dek_commitment_sha256;
        }
        if let Some(n) = by_hash.get(p)
            && matches!(
                n.op,
                SpaceDagOp::RotateEpoch { .. } | SpaceDagOp::RemoveMemberAndRotate { .. }
            )
        {
            epoch_advancing_branches += 1;
        }
        branch_members.push((*p, s));
    }

    // Collect nodes reachable exclusively in a revoked author's concurrent branch so
    // revocation dominates concurrent writes by the removed principal.
    let mut common_ancestors: Option<BTreeSet<[u8; 32]>> = None;
    for p in parents {
        let mut s = ancestors.get(p).cloned().unwrap_or_default();
        s.insert(*p);
        common_ancestors = Some(match common_ancestors {
            None => s,
            Some(prev) => prev.intersection(&s).copied().collect(),
        });
    }
    let common = common_ancestors.unwrap_or_default();
    let mut dominated_ops = BTreeSet::new();
    for (&hash, node) in by_hash {
        let in_branch = parents
            .iter()
            .any(|p| p == &hash || ancestors.get(p).is_some_and(|a| a.contains(&hash)));
        if in_branch && !common.contains(&hash) && revoked.contains(&node.author_pk) {
            dominated_ops.insert(hash);
        }
    }

    // Reconstruct active members from common base + non-dominated ops in deterministic order.
    let mut replay_order = VecDeque::new();
    let mut seen_replay = BTreeSet::new();
    for p in parents {
        let mut branch_set = ancestors.get(p).cloned().unwrap_or_default();
        branch_set.insert(*p);
        for h in branch_set {
            if !common.contains(&h) && !dominated_ops.contains(&h) && seen_replay.insert(h) {
                replay_order.push_back(h);
            }
        }
    }
    let mut members: BTreeMap<[u8; 32], PeerRole> = BTreeMap::new();
    for (p, s) in &branch_members {
        if dominated_ops.contains(p) {
            continue;
        }
        for (&pk, &role) in &s.members {
            if revoked.contains(&pk) {
                continue;
            }
            members.entry(pk).or_insert(role);
        }
    }
    // Apply non-dominated GrantRole / AddMember updates deterministically.
    let mut sorted_replay: Vec<[u8; 32]> = replay_order.into_iter().collect();
    sorted_replay.sort();
    for h in sorted_replay {
        if let Some(node) = by_hash.get(&h) {
            match &node.op {
                SpaceDagOp::AddMember {
                    member_pk, role, ..
                } if !revoked.contains(member_pk) => {
                    if !members.contains_key(member_pk) && members.len() >= MAX_SPACE_SEATS {
                        return Err(SpaceError::SpaceSeatLimitExceeded);
                    }
                    members.insert(*member_pk, *role);
                }
                SpaceDagOp::GrantRole { member_pk, role }
                    if !revoked.contains(member_pk) && members.contains_key(member_pk) =>
                {
                    members.insert(*member_pk, *role);
                }
                _ => {}
            }
        }
    }
    for pk in &revoked {
        members.remove(pk);
    }

    // Concurrent epoch-advancing forks merge at `max(parent_epochs) + 1`.
    let merged_epoch = if epoch_advancing_branches >= 2 {
        max_epoch.saturating_add(1)
    } else {
        max_epoch
    };

    Ok(LocalState {
        epoch: merged_epoch,
        epoch_header_sha256: latest_header,
        dek_commitment_sha256: latest_dek,
        members,
        revoked,
        historical_epochs,
    })
}

/// Checks whether `writer_pk` may write under `write_epoch` in the merged Space state.
pub fn check_write_epoch(
    state: &MergedSpaceState,
    writer_pk: &[u8; 32],
    write_epoch: u64,
) -> Result<(), SpaceError> {
    if state.revoked_members.contains(writer_pk) {
        return Err(SpaceError::UnauthorizedRole);
    }
    let role = state
        .members
        .get(writer_pk)
        .copied()
        .ok_or(SpaceError::UnauthorizedRole)?;
    if !matches!(role, PeerRole::Operator | PeerRole::Collaborator) {
        return Err(SpaceError::UnauthorizedRole);
    }
    if write_epoch != state.current_epoch {
        return Err(SpaceError::ObsoleteEpoch {
            provided: write_epoch,
            current: state.current_epoch,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sk(seed: u8) -> SigningKey {
        SigningKey::from_bytes(&[seed; 32])
    }

    fn pk(seed: u8) -> [u8; 32] {
        sk(seed).verifying_key().to_bytes()
    }

    fn digest(tag: u8) -> [u8; 32] {
        [tag; 32]
    }

    #[test]
    fn remove_member_and_rotate_enforces_fresh_dek_obsolete_epoch_and_last_admin() {
        let admin_a = sk(1);
        let admin_b = sk(2);
        let collab = sk(3);
        let observer = sk(4);
        let kiosk = sk(5);

        let g = match sign_space_dag_node(
            "space-1",
            vec![],
            &admin_a,
            SpaceDagOp::Genesis {
                space_id: "space-1".to_owned(),
                epoch: 1,
                epoch_header_sha256: digest(0x11),
                dek_commitment_sha256: digest(0xA1),
            },
            10,
        ) {
            Ok(n) => n,
            Err(e) => panic!("genesis: {e}"),
        };
        let add_b = match sign_space_dag_node(
            "space-1",
            vec![g.node_hash],
            &admin_a,
            SpaceDagOp::AddMember {
                member_pk: pk(2),
                role: PeerRole::Operator,
                epoch: 1,
                epoch_header_sha256: digest(0x11),
            },
            20,
        ) {
            Ok(n) => n,
            Err(e) => panic!("add_b: {e}"),
        };
        let add_c = match sign_space_dag_node(
            "space-1",
            vec![add_b.node_hash],
            &admin_a,
            SpaceDagOp::AddMember {
                member_pk: pk(3),
                role: PeerRole::Collaborator,
                epoch: 1,
                epoch_header_sha256: digest(0x11),
            },
            30,
        ) {
            Ok(n) => n,
            Err(e) => panic!("add_c: {e}"),
        };
        let add_obs = match sign_space_dag_node(
            "space-1",
            vec![add_c.node_hash],
            &admin_a,
            SpaceDagOp::AddMember {
                member_pk: pk(4),
                role: PeerRole::Observer,
                epoch: 1,
                epoch_header_sha256: digest(0x11),
            },
            35,
        ) {
            Ok(n) => n,
            Err(e) => panic!("add_obs: {e}"),
        };
        let add_kiosk = match sign_space_dag_node(
            "space-1",
            vec![add_obs.node_hash],
            &admin_a,
            SpaceDagOp::AddMember {
                member_pk: pk(5),
                role: PeerRole::KioskViewer,
                epoch: 1,
                epoch_header_sha256: digest(0x11),
            },
            36,
        ) {
            Ok(n) => n,
            Err(e) => panic!("add_kiosk: {e}"),
        };

        // Reusing old DEK commitment fails closed.
        let stale_dek = match sign_space_dag_node(
            "space-1",
            vec![add_kiosk.node_hash],
            &admin_a,
            SpaceDagOp::RemoveMemberAndRotate {
                removed_pk: pk(3),
                new_epoch: 2,
                epoch_header_sha256: digest(0x22),
                new_dek_commitment_sha256: digest(0xA1),
            },
            40,
        ) {
            Ok(n) => n,
            Err(e) => panic!("stale_dek: {e}"),
        };
        assert!(matches!(
            merge_space_dag(&[
                g.clone(),
                add_b.clone(),
                add_c.clone(),
                add_obs.clone(),
                add_kiosk.clone(),
                stale_dek,
            ]),
            Err(SpaceError::InvalidInput(_))
        ));

        // Valid removal with fresh DEK advances epoch to 2.
        let rm_c = match sign_space_dag_node(
            "space-1",
            vec![add_kiosk.node_hash],
            &admin_a,
            SpaceDagOp::RemoveMemberAndRotate {
                removed_pk: pk(3),
                new_epoch: 2,
                epoch_header_sha256: digest(0x22),
                new_dek_commitment_sha256: digest(0xA2),
            },
            41,
        ) {
            Ok(n) => n,
            Err(e) => panic!("rm_c: {e}"),
        };
        let state = match merge_space_dag(&[
            g.clone(),
            add_b.clone(),
            add_c.clone(),
            add_obs.clone(),
            add_kiosk.clone(),
            rm_c.clone(),
        ]) {
            Ok(s) => s,
            Err(e) => panic!("merge: {e}"),
        };
        assert_eq!(state.current_epoch, 2);
        assert!(state.revoked_members.contains(&pk(3)));
        assert!(check_write_epoch(&state, &pk(1), 2).is_ok());
        assert!(matches!(
            check_write_epoch(&state, &pk(1), 1),
            Err(SpaceError::ObsoleteEpoch {
                provided: 1,
                current: 2
            })
        ));
        assert!(matches!(
            check_write_epoch(&state, &pk(3), 2),
            Err(SpaceError::UnauthorizedRole)
        ));
        assert!(matches!(
            check_write_epoch(&state, &pk(4), 2),
            Err(SpaceError::UnauthorizedRole)
        ));
        assert!(matches!(
            check_write_epoch(&state, &pk(5), 2),
            Err(SpaceError::UnauthorizedRole)
        ));

        // Non-operator (Collaborator) cannot append membership ops.
        let collab_add = match sign_space_dag_node(
            "space-1",
            vec![add_c.node_hash],
            &collab,
            SpaceDagOp::RotateEpoch {
                new_epoch: 2,
                epoch_header_sha256: digest(0x99),
                dek_commitment_sha256: digest(0xB9),
            },
            42,
        ) {
            Ok(n) => n,
            Err(e) => panic!("collab_add: {e}"),
        };
        assert!(matches!(
            merge_space_dag(&[g.clone(), add_b.clone(), add_c.clone(), collab_add]),
            Err(SpaceError::UnauthorizedRole)
        ));
        let _ = (observer, kiosk);

        // Removing admin_b leaves admin_a as sole admin; removing admin_a fails LastAdminProtected.
        let rm_b = match sign_space_dag_node(
            "space-1",
            vec![rm_c.node_hash],
            &admin_a,
            SpaceDagOp::RemoveMemberAndRotate {
                removed_pk: pk(2),
                new_epoch: 3,
                epoch_header_sha256: digest(0x33),
                new_dek_commitment_sha256: digest(0xA3),
            },
            50,
        ) {
            Ok(n) => n,
            Err(e) => panic!("rm_b: {e}"),
        };
        let rm_a_self = match sign_space_dag_node(
            "space-1",
            vec![rm_b.node_hash],
            &admin_a,
            SpaceDagOp::RemoveMemberAndRotate {
                removed_pk: pk(1),
                new_epoch: 4,
                epoch_header_sha256: digest(0x44),
                new_dek_commitment_sha256: digest(0xA4),
            },
            60,
        ) {
            Ok(n) => n,
            Err(e) => panic!("rm_a_self: {e}"),
        };
        assert!(matches!(
            merge_space_dag(&[g, add_b, add_c, add_obs, add_kiosk, rm_c, rm_b, rm_a_self]),
            Err(SpaceError::LastAdminProtected)
        ));
        let _ = admin_b;
    }

    #[test]
    fn mutual_concurrent_admin_removals_halt_with_key_equivocation() {
        let admin_a = sk(10);
        let admin_b = sk(11);
        let g = match sign_space_dag_node(
            "space-eq",
            vec![],
            &admin_a,
            SpaceDagOp::Genesis {
                space_id: "space-eq".to_owned(),
                epoch: 1,
                epoch_header_sha256: digest(1),
                dek_commitment_sha256: digest(2),
            },
            1,
        ) {
            Ok(n) => n,
            Err(e) => panic!("g: {e}"),
        };
        let add_b = match sign_space_dag_node(
            "space-eq",
            vec![g.node_hash],
            &admin_a,
            SpaceDagOp::AddMember {
                member_pk: pk(11),
                role: PeerRole::Operator,
                epoch: 1,
                epoch_header_sha256: digest(1),
            },
            2,
        ) {
            Ok(n) => n,
            Err(e) => panic!("add_b: {e}"),
        };
        let a_rm_b = match sign_space_dag_node(
            "space-eq",
            vec![add_b.node_hash],
            &admin_a,
            SpaceDagOp::RemoveMemberAndRotate {
                removed_pk: pk(11),
                new_epoch: 2,
                epoch_header_sha256: digest(3),
                new_dek_commitment_sha256: digest(4),
            },
            3,
        ) {
            Ok(n) => n,
            Err(e) => panic!("a_rm_b: {e}"),
        };
        let b_rm_a = match sign_space_dag_node(
            "space-eq",
            vec![add_b.node_hash],
            &admin_b,
            SpaceDagOp::RemoveMemberAndRotate {
                removed_pk: pk(10),
                new_epoch: 2,
                epoch_header_sha256: digest(5),
                new_dek_commitment_sha256: digest(6),
            },
            3,
        ) {
            Ok(n) => n,
            Err(e) => panic!("b_rm_a: {e}"),
        };
        assert!(matches!(
            merge_space_dag(&[g, add_b, a_rm_b, b_rm_a]),
            Err(SpaceError::KeyEquivocationDetected)
        ));
    }

    #[test]
    fn seat_limit_exceeded_at_65_and_detached_header_validation() {
        let admin = sk(1);
        let mut nodes = Vec::new();
        let g = match sign_space_dag_node(
            "space-64",
            vec![],
            &admin,
            SpaceDagOp::Genesis {
                space_id: "space-64".to_owned(),
                epoch: 1,
                epoch_header_sha256: digest(1),
                dek_commitment_sha256: digest(2),
            },
            1,
        ) {
            Ok(n) => n,
            Err(e) => panic!("g: {e}"),
        };
        let mut parent = g.node_hash;
        nodes.push(g);
        for i in 2..=64u8 {
            let n = match sign_space_dag_node(
                "space-64",
                vec![parent],
                &admin,
                SpaceDagOp::AddMember {
                    member_pk: pk(i),
                    role: PeerRole::Collaborator,
                    epoch: 1,
                    epoch_header_sha256: digest(1),
                },
                i64::from(i),
            ) {
                Ok(n) => n,
                Err(e) => panic!("add {i}: {e}"),
            };
            parent = n.node_hash;
            nodes.push(n);
        }
        let state_64 = match merge_space_dag(&nodes) {
            Ok(s) => s,
            Err(e) => panic!("merge 64: {e}"),
        };
        assert_eq!(state_64.members.len(), 64);

        // Detached header with 64 active seats validates cleanly (require_pqc = false).
        let stanzas = state_64
            .members
            .keys()
            .map(|m| MemberDekStanza {
                member_pk: *m,
                envelope_ver: 1,
                stanza_bytes: vec![0xAA; 64],
            })
            .collect();
        let hdr = DetachedEpochHeader {
            space_id: "space-64".to_owned(),
            epoch: 1,
            dek_commitment_sha256: digest(2),
            stanzas,
        };
        assert!(
            hdr.validate_detached_header(&state_64.members, false)
                .is_ok()
        );
        assert!(hdr.header_sha256().is_ok());
        if !cfg!(feature = "identity-pqc") {
            assert!(matches!(
                hdr.validate_detached_header(&state_64.members, true),
                Err(SpaceError::PqcUnavailable)
            ));
        }

        // Seat 65 fails closed with SpaceSeatLimitExceeded.
        let n65 = match sign_space_dag_node(
            "space-64",
            vec![parent],
            &admin,
            SpaceDagOp::AddMember {
                member_pk: pk(65),
                role: PeerRole::Collaborator,
                epoch: 1,
                epoch_header_sha256: digest(1),
            },
            65,
        ) {
            Ok(n) => n,
            Err(e) => panic!("add 65: {e}"),
        };
        nodes.push(n65);
        assert!(matches!(
            merge_space_dag(&nodes),
            Err(SpaceError::SpaceSeatLimitExceeded)
        ));
    }

    #[test]
    fn revocation_dominates_concurrent_write_by_removed_admin() {
        let admin_a = sk(20);
        let admin_b = sk(21);
        let g = match sign_space_dag_node(
            "space-dom",
            vec![],
            &admin_a,
            SpaceDagOp::Genesis {
                space_id: "space-dom".to_owned(),
                epoch: 1,
                epoch_header_sha256: digest(1),
                dek_commitment_sha256: digest(2),
            },
            1,
        ) {
            Ok(n) => n,
            Err(e) => panic!("g: {e}"),
        };
        let add_b = match sign_space_dag_node(
            "space-dom",
            vec![g.node_hash],
            &admin_a,
            SpaceDagOp::AddMember {
                member_pk: pk(21),
                role: PeerRole::Operator,
                epoch: 1,
                epoch_header_sha256: digest(1),
            },
            2,
        ) {
            Ok(n) => n,
            Err(e) => panic!("add_b: {e}"),
        };
        let a_rm_b = match sign_space_dag_node(
            "space-dom",
            vec![add_b.node_hash],
            &admin_a,
            SpaceDagOp::RemoveMemberAndRotate {
                removed_pk: pk(21),
                new_epoch: 2,
                epoch_header_sha256: digest(3),
                new_dek_commitment_sha256: digest(4),
            },
            3,
        ) {
            Ok(n) => n,
            Err(e) => panic!("a_rm_b: {e}"),
        };
        let b_adds_c = match sign_space_dag_node(
            "space-dom",
            vec![add_b.node_hash],
            &admin_b,
            SpaceDagOp::AddMember {
                member_pk: pk(22),
                role: PeerRole::Collaborator,
                epoch: 1,
                epoch_header_sha256: digest(1),
            },
            3,
        ) {
            Ok(n) => n,
            Err(e) => panic!("b_adds_c: {e}"),
        };
        let merged = match merge_space_dag(&[g, add_b, a_rm_b, b_adds_c]) {
            Ok(s) => s,
            Err(e) => panic!("merge: {e}"),
        };
        assert!(merged.revoked_members.contains(&pk(21)));
        assert!(!merged.members.contains_key(&pk(21)));
        assert!(!merged.members.contains_key(&pk(22)));
        assert_eq!(merged.current_epoch, 2);
    }

    #[test]
    fn concurrent_admin_rotations_merge_to_max_plus_one() {
        let admin_a = sk(30);
        let admin_b = sk(31);
        let g = match sign_space_dag_node(
            "space-fork",
            vec![],
            &admin_a,
            SpaceDagOp::Genesis {
                space_id: "space-fork".to_owned(),
                epoch: 1,
                epoch_header_sha256: digest(1),
                dek_commitment_sha256: digest(2),
            },
            1,
        ) {
            Ok(n) => n,
            Err(e) => panic!("g: {e}"),
        };
        let add_b = match sign_space_dag_node(
            "space-fork",
            vec![g.node_hash],
            &admin_a,
            SpaceDagOp::AddMember {
                member_pk: pk(31),
                role: PeerRole::Operator,
                epoch: 1,
                epoch_header_sha256: digest(1),
            },
            2,
        ) {
            Ok(n) => n,
            Err(e) => panic!("add_b: {e}"),
        };
        let rot_a = match sign_space_dag_node(
            "space-fork",
            vec![add_b.node_hash],
            &admin_a,
            SpaceDagOp::RotateEpoch {
                new_epoch: 2,
                epoch_header_sha256: digest(3),
                dek_commitment_sha256: digest(4),
            },
            3,
        ) {
            Ok(n) => n,
            Err(e) => panic!("rot_a: {e}"),
        };
        let rot_b = match sign_space_dag_node(
            "space-fork",
            vec![add_b.node_hash],
            &admin_b,
            SpaceDagOp::RotateEpoch {
                new_epoch: 2,
                epoch_header_sha256: digest(5),
                dek_commitment_sha256: digest(6),
            },
            3,
        ) {
            Ok(n) => n,
            Err(e) => panic!("rot_b: {e}"),
        };
        let merged = match merge_space_dag(&[g, add_b, rot_a, rot_b]) {
            Ok(s) => s,
            Err(e) => panic!("merge: {e}"),
        };
        assert_eq!(merged.current_epoch, 3);
    }

    #[test]
    fn verify_space_dag_node_rejects_weak_small_order_ed25519_key() {
        let mut weak_pk = [0u8; 32];
        weak_pk[0] = 1; // Ed25519 identity point (order 1, weak)
        let op = SpaceDagOp::Genesis {
            space_id: "space-weak".to_owned(),
            epoch: 1,
            epoch_header_sha256: digest(1),
            dek_commitment_sha256: digest(2),
        };
        let node_hash = match compute_space_node_hash("space-weak", &[], &weak_pk, &op, 1) {
            Ok(h) => h,
            Err(e) => panic!("hash: {e}"),
        };
        let node = SpaceDagNode {
            node_hash,
            space_id: "space-weak".to_owned(),
            parent_hashes: Vec::new(),
            author_pk: weak_pk,
            op,
            created_ns: 1,
            sig: [0u8; 64],
        };
        assert_eq!(
            verify_space_dag_node(&node),
            Err(SpaceError::InvalidSignature)
        );
    }
}
