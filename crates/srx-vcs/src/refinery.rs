//! Idempotent `RefineryQueue`, bisection, crash recovery, and bounded `TasteDiffFeed` (`VCS-05, 06, 09`).

use crate::audit::is_bidi_override;
use crate::runner::validate_ref_name;
use crate::schema::validate_canonical_oid;
use crate::{
    RefineryBatch, RefineryItem, RefineryQueue, RefineryState, TasteDiffEvent, TasteDiffFeed,
    VcsError,
};
use serde::{Deserialize, Serialize};
use srx_policy::{LinearSecretMatcher, ScrubStatus, SecretMatcher};
use srx_proto::{IdempotencyKey, Oid};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

static TIER01_LEAF_CONFLICTS_TOTAL: AtomicU64 = AtomicU64::new(0);

/// Returns cumulative `Tier 0` / `Tier 1` leaf conflicts recorded by [`evaluate_tier0_conflicts`].
pub fn tier01_leaf_conflicts_total() -> u64 {
    TIER01_LEAF_CONFLICTS_TOTAL.load(Ordering::Relaxed)
}

/// Maximum queued items permitted in [`LocalRefineryQueue`].
pub const MAX_REFINERY_QUEUE_ITEMS: usize = 4_096;
/// Maximum required verification lanes permitted per [`RefineryItem`].
pub const MAX_REFINERY_REQUIRED_LANES: usize = 64;
/// Maximum byte length permitted for one verification lane label.
pub const MAX_REFINERY_LANE_BYTES: usize = 128;
const MAX_TASTE_EVENTS: usize = 4_096;
const MAX_TASTE_HUNK_BYTES: usize = 16 * 1024;
const MAX_TASTE_META_BYTES: usize = 1024;

/// Result of speculative `git merge-tree --write-tree` batch verification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MergeTreeOutcome {
    Clean {
        tree_oid: Oid,
    },
    Conflict {
        tree_oid: Option<Oid>,
        conflicting_paths: Vec<String>,
    },
}

/// Three-button human resolution options for `RefineryState::ConflictWaiting` (`VCS-09`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictResolutionAction {
    RebaseOntoTipAndReverify,
    KeepOursAndReverify,
    DropAndReject,
}

/// Deterministic recovery plan after a `Refinery` crash or CAS mismatch (`VCS-09`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefineryRecoveryPlan {
    NoActiveWork,
    ResumeVerify {
        batch_id: u64,
    },
    AlreadyLanded {
        batch_id: u64,
    },
    ConflictWaiting {
        batch_id: u64,
        expected_tip: Option<Oid>,
        actual_tip: Oid,
        available_actions: [ConflictResolutionAction; 3],
        requires_verify_lane_rerun: bool,
    },
}

/// Thread-safe local merge queue with idempotency, per-branch locks, and bisection (`VCS-06, 09`).
pub struct LocalRefineryQueue {
    inner: Mutex<QueueState>,
    taste_feed: Arc<dyn TasteDiffFeed>,
}

struct QueueState {
    next_queue_id: u64,
    next_batch_id: u64,
    queued: VecDeque<RefineryItem>,
    all_items: HashMap<u64, RefineryItem>,
    item_repos: HashMap<u64, String>,
    by_idempotency: HashMap<IdempotencyKey, (u64, [u8; 32])>,
    batches: Vec<RefineryBatch>,
    batch_branches: HashMap<u64, (String, String)>,
    active_batches_by_branch: HashMap<(String, String), HashSet<u64>>,
    active_items_by_branch: HashMap<(String, String), u64>,
}

impl Default for LocalRefineryQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl LocalRefineryQueue {
    /// Creates an empty merge queue with a new [`InMemoryTasteDiffFeed`].
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(QueueState {
                next_queue_id: 1,
                next_batch_id: 1,
                queued: VecDeque::new(),
                all_items: HashMap::new(),
                item_repos: HashMap::new(),
                by_idempotency: HashMap::new(),
                batches: Vec::new(),
                batch_branches: HashMap::new(),
                active_batches_by_branch: HashMap::new(),
                active_items_by_branch: HashMap::new(),
            }),
            taste_feed: Arc::new(InMemoryTasteDiffFeed::new()),
        }
    }

    /// Attaches a shared [`TasteDiffFeed`] destination for `record_decision`.
    pub fn with_taste_feed(mut self, feed: Arc<dyn TasteDiffFeed>) -> Self {
        self.taste_feed = feed;
        self
    }

    /// Returns a handle to the attached [`TasteDiffFeed`].
    pub fn taste_feed(&self) -> Arc<dyn TasteDiffFeed> {
        Arc::clone(&self.taste_feed)
    }

    /// Rejects a text conflict from `git merge-tree` before human review (`ADE-02`).
    pub fn preflight_merge_tree(
        &self,
        writer: &crate::HardenedGitWriter,
        base: &Oid,
        head: &Oid,
    ) -> Result<MergeTreeOutcome, VcsError> {
        let outcome = writer.merge_tree_check(base, head)?;
        if let MergeTreeOutcome::Conflict {
            conflicting_paths, ..
        } = &outcome
        {
            return Err(VcsError::Io(format!(
                "refinery merge-tree conflict before review: {}",
                conflicting_paths.join(",")
            )));
        }
        Ok(outcome)
    }

    /// Returns the stored [`RefineryBatch`] for `batch_id`, if present.
    pub fn get_batch(&self, batch_id: u64) -> Result<Option<RefineryBatch>, VcsError> {
        let guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("Refinery lock failed after a thread panic".to_owned()))?;
        Ok(guard
            .batches
            .iter()
            .find(|b| b.batch_id == batch_id)
            .cloned())
    }

    /// Enqueues an item scoped to `(repo_id, target_branch)` for multi-repo lock isolation (`RFC-B`).
    pub fn enqueue_for_repo(&self, repo_id: &str, mut item: RefineryItem) -> Result<u64, VcsError> {
        validate_canonical_oid(&item.head_oid)?;
        validate_ref_name(&item.target_branch, "target_branch")?;
        if repo_id.len() > 128
            || repo_id
                .chars()
                .any(|c| c.is_control() || is_bidi_override(c))
        {
            return Err(VcsError::Io(
                "refinery item contains invalid repo_id".to_owned(),
            ));
        }
        if item.required_lanes.len() > MAX_REFINERY_REQUIRED_LANES {
            return Err(VcsError::Io(
                "refinery item exceeds required_lanes limit".to_owned(),
            ));
        }
        for lane in &item.required_lanes {
            if lane.is_empty()
                || lane.len() > MAX_REFINERY_LANE_BYTES
                || lane.chars().any(|c| c.is_control() || is_bidi_override(c))
            {
                return Err(VcsError::Io(
                    "refinery item contains invalid verification lane".to_owned(),
                ));
            }
        }
        let fingerprint = fingerprint_item(&item);

        let mut guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("Refinery lock failed after a thread panic".to_owned()))?;
        if let Some(&(existing_id, existing_fp)) = guard.by_idempotency.get(&item.idempotency_key) {
            if existing_fp == fingerprint {
                return Ok(existing_id);
            }
            return Err(VcsError::RefCasConflict {
                ref_name: format!("refinery:idempotency_mismatch:{}", item.target_branch),
            });
        }
        if guard.queued.len() >= MAX_REFINERY_QUEUE_ITEMS
            || guard.all_items.len() >= MAX_REFINERY_QUEUE_ITEMS.saturating_mul(4)
        {
            return Err(VcsError::Io("refinery queue capacity exceeded".to_owned()));
        }
        let id = guard.next_queue_id;
        guard.next_queue_id = guard.next_queue_id.saturating_add(1);
        item.queue_id = id;
        item.state = RefineryState::Queued;
        guard
            .by_idempotency
            .insert(item.idempotency_key, (id, fingerprint));
        guard.item_repos.insert(id, repo_id.to_owned());
        guard.all_items.insert(id, item.clone());
        guard.queued.push_back(item);
        Ok(id)
    }

    /// Marks an item from `step_next` as terminal and releases its `(repo_id, target_branch)` lock.
    pub fn complete_item(&self, queue_id: u64, state: RefineryState) -> Result<(), VcsError> {
        if !matches!(state, RefineryState::Landed | RefineryState::Rejected) {
            return Err(VcsError::Io(
                "complete_item requires Landed or Rejected state".to_owned(),
            ));
        }
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("Refinery lock failed after a thread panic".to_owned()))?;
        let repo = guard.item_repos.get(&queue_id).cloned().unwrap_or_default();
        let Some(item) = guard.all_items.get_mut(&queue_id) else {
            return Err(VcsError::Io(format!("unknown Refinery item {queue_id}")));
        };
        let key = (repo, item.target_branch.clone());
        item.state = state;
        if guard.active_items_by_branch.get(&key) == Some(&queue_id) {
            guard.active_items_by_branch.remove(&key);
        }
        Ok(())
    }

    /// Splits a failed batch in half for bisection (`VCS-09`).
    pub fn bisect_batch(
        &self,
        batch_id: u64,
    ) -> Result<Option<(RefineryBatch, RefineryBatch)>, VcsError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("Refinery lock failed after a thread panic".to_owned()))?;
        let Some(pos) = guard.batches.iter().position(|b| b.batch_id == batch_id) else {
            return Err(VcsError::Io(format!("unknown Refinery batch {batch_id}")));
        };
        let parent_state = guard.batches[pos].state;
        if !matches!(
            parent_state,
            RefineryState::Batched | RefineryState::Verifying | RefineryState::Rebasing
        ) {
            return Err(VcsError::Io(format!(
                "batch {batch_id} in state {parent_state:?} cannot bisect"
            )));
        }
        let parent_items = guard.batches[pos].item_ids.clone();
        let parent_head = guard.batches[pos].head_oid;
        let next_depth = guard.batches[pos].bisect_depth.saturating_add(1);
        let branch = guard
            .batch_branches
            .get(&batch_id)
            .cloned()
            .unwrap_or_default();

        if parent_items.len() < 2 {
            guard.batches[pos].state = RefineryState::Rejected;
            for item_id in &parent_items {
                if let Some(it) = guard.all_items.get_mut(item_id) {
                    it.state = RefineryState::Rejected;
                }
            }
            release_batch_lock(&mut guard.active_batches_by_branch, &branch, batch_id);
            return Ok(None);
        }

        let mid = parent_items.len() / 2;
        let left_items = parent_items[..mid].to_vec();
        let right_items = parent_items[mid..].to_vec();
        let left_head = left_items
            .last()
            .and_then(|id| guard.all_items.get(id))
            .map_or(parent_head, |it| it.head_oid);
        let right_head = right_items
            .last()
            .and_then(|id| guard.all_items.get(id))
            .map_or(parent_head, |it| it.head_oid);

        guard.batches[pos].state = RefineryState::Bisecting;

        let left_id = guard.next_batch_id;
        guard.next_batch_id = guard.next_batch_id.saturating_add(1);
        let right_id = guard.next_batch_id;
        guard.next_batch_id = guard.next_batch_id.saturating_add(1);

        let left = RefineryBatch {
            batch_id: left_id,
            item_ids: left_items.clone(),
            head_oid: left_head,
            bisect_depth: next_depth,
            state: RefineryState::Verifying,
        };
        let right = RefineryBatch {
            batch_id: right_id,
            item_ids: right_items.clone(),
            head_oid: right_head,
            bisect_depth: next_depth,
            state: RefineryState::Verifying,
        };

        for id in left_items.iter().chain(right_items.iter()) {
            if let Some(it) = guard.all_items.get_mut(id) {
                it.state = RefineryState::Verifying;
            }
        }
        guard.batch_branches.insert(left_id, branch.clone());
        guard.batch_branches.insert(right_id, branch.clone());
        let active = guard.active_batches_by_branch.entry(branch).or_default();
        active.remove(&batch_id);
        active.insert(left_id);
        active.insert(right_id);
        guard.batches.push(left.clone());
        guard.batches.push(right.clone());
        Ok(Some((left, right)))
    }

    /// Reconciles active batch state after a crash or CAS mismatch for `(repo_id, target_branch)`.
    pub fn reconcile_after_crash(
        &self,
        target_branch: &str,
        actual_tip: &Oid,
        expected_tip: Option<&Oid>,
    ) -> Result<RefineryRecoveryPlan, VcsError> {
        self.reconcile_after_crash_for_repo("", target_branch, actual_tip, expected_tip)
    }

    /// Reconciles active batch state after a crash or CAS mismatch scoped to `(repo_id, target_branch)`.
    pub fn reconcile_after_crash_for_repo(
        &self,
        repo_id: &str,
        target_branch: &str,
        actual_tip: &Oid,
        expected_tip: Option<&Oid>,
    ) -> Result<RefineryRecoveryPlan, VcsError> {
        validate_canonical_oid(actual_tip)?;
        if let Some(exp) = expected_tip {
            validate_canonical_oid(exp)?;
        }
        let branch_key = (repo_id.to_owned(), target_branch.to_owned());
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("Refinery lock failed after a thread panic".to_owned()))?;
        let Some(active_set) = guard.active_batches_by_branch.get(&branch_key) else {
            return Ok(RefineryRecoveryPlan::NoActiveWork);
        };
        let Some(&batch_id) = active_set.iter().min() else {
            guard.active_batches_by_branch.remove(&branch_key);
            return Ok(RefineryRecoveryPlan::NoActiveWork);
        };
        let Some(pos) = guard.batches.iter().position(|b| b.batch_id == batch_id) else {
            release_batch_lock(&mut guard.active_batches_by_branch, &branch_key, batch_id);
            return Ok(RefineryRecoveryPlan::NoActiveWork);
        };
        if guard.batches[pos].head_oid.algo != actual_tip.algo {
            return Err(VcsError::HashAlgoMismatch {
                expected: guard.batches[pos].head_oid.algo,
                found: actual_tip.algo,
            });
        }
        if guard.batches[pos].head_oid == *actual_tip {
            guard.batches[pos].state = RefineryState::Landed;
            let ids = guard.batches[pos].item_ids.clone();
            for id in ids {
                if let Some(it) = guard.all_items.get_mut(&id) {
                    it.state = RefineryState::Landed;
                }
            }
            release_batch_lock(&mut guard.active_batches_by_branch, &branch_key, batch_id);
            return Ok(RefineryRecoveryPlan::AlreadyLanded { batch_id });
        }
        if expected_tip.is_none_or(|exp| exp != actual_tip) {
            guard.batches[pos].state = RefineryState::ConflictWaiting;
            let ids = guard.batches[pos].item_ids.clone();
            for id in ids {
                if let Some(it) = guard.all_items.get_mut(&id) {
                    it.state = RefineryState::ConflictWaiting;
                }
            }
            return Ok(RefineryRecoveryPlan::ConflictWaiting {
                batch_id,
                expected_tip: expected_tip.copied(),
                actual_tip: *actual_tip,
                available_actions: [
                    ConflictResolutionAction::RebaseOntoTipAndReverify,
                    ConflictResolutionAction::KeepOursAndReverify,
                    ConflictResolutionAction::DropAndReject,
                ],
                requires_verify_lane_rerun: true,
            });
        }
        guard.batches[pos].state = RefineryState::Verifying;
        let ids = guard.batches[pos].item_ids.clone();
        for id in ids {
            if let Some(it) = guard.all_items.get_mut(&id) {
                it.state = RefineryState::Verifying;
            }
        }
        Ok(RefineryRecoveryPlan::ResumeVerify { batch_id })
    }

    /// Resolves a `ConflictWaiting` batch. Always run `VerifyLane` again before you land the batch (`VCS-09`).
    pub fn resolve_conflict(
        &self,
        batch_id: u64,
        action: ConflictResolutionAction,
        rebased_head_oid: Option<Oid>,
    ) -> Result<RefineryBatch, VcsError> {
        if let Some(ref oid) = rebased_head_oid {
            validate_canonical_oid(oid)?;
        }
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("Refinery lock failed after a thread panic".to_owned()))?;
        let Some(pos) = guard.batches.iter().position(|b| b.batch_id == batch_id) else {
            return Err(VcsError::Io(format!("unknown Refinery batch {batch_id}")));
        };
        if guard.batches[pos].state != RefineryState::ConflictWaiting {
            return Err(VcsError::Io(format!(
                "batch {batch_id} is not in ConflictWaiting state"
            )));
        }
        if let Some(ref oid) = rebased_head_oid
            && oid.algo != guard.batches[pos].head_oid.algo
        {
            return Err(VcsError::HashAlgoMismatch {
                expected: guard.batches[pos].head_oid.algo,
                found: oid.algo,
            });
        }
        let (next_state, release_branch) = match action {
            ConflictResolutionAction::RebaseOntoTipAndReverify
            | ConflictResolutionAction::KeepOursAndReverify => {
                if let Some(oid) = rebased_head_oid {
                    guard.batches[pos].head_oid = oid;
                }
                (RefineryState::Verifying, false)
            }
            ConflictResolutionAction::DropAndReject => (RefineryState::Rejected, true),
        };
        guard.batches[pos].state = next_state;
        let ids = guard.batches[pos].item_ids.clone();
        let out = guard.batches[pos].clone();
        for id in ids {
            if let Some(it) = guard.all_items.get_mut(&id) {
                it.state = next_state;
            }
        }
        if release_branch && let Some(branch) = guard.batch_branches.get(&batch_id).cloned() {
            release_batch_lock(&mut guard.active_batches_by_branch, &branch, batch_id);
        }
        Ok(out)
    }
}

impl RefineryQueue for LocalRefineryQueue {
    fn enqueue(&self, item: RefineryItem) -> Result<u64, VcsError> {
        self.enqueue_for_repo("", item)
    }

    fn step_next(&self) -> Result<Option<RefineryItem>, VcsError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("Refinery lock failed after a thread panic".to_owned()))?;
        let Some(pos) = guard.queued.iter().position(|it| {
            let repo = guard
                .item_repos
                .get(&it.queue_id)
                .cloned()
                .unwrap_or_default();
            let key = (repo, it.target_branch.clone());
            !guard.active_batches_by_branch.contains_key(&key)
                && !guard.active_items_by_branch.contains_key(&key)
        }) else {
            return Ok(None);
        };
        let Some(mut item) = guard.queued.remove(pos) else {
            return Ok(None);
        };
        let repo = guard
            .item_repos
            .get(&item.queue_id)
            .cloned()
            .unwrap_or_default();
        item.state = RefineryState::Verifying;
        guard
            .active_items_by_branch
            .insert((repo, item.target_branch.clone()), item.queue_id);
        guard.all_items.insert(item.queue_id, item.clone());
        Ok(Some(item))
    }

    fn claim_batch(&self, max_batch: usize) -> Result<Option<RefineryBatch>, VcsError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("Refinery lock failed after a thread panic".to_owned()))?;
        if guard.queued.is_empty() || max_batch == 0 {
            return Ok(None);
        }
        let Some(target_key) = guard
            .queued
            .iter()
            .find(|it| {
                let repo = guard
                    .item_repos
                    .get(&it.queue_id)
                    .cloned()
                    .unwrap_or_default();
                let key = (repo, it.target_branch.clone());
                !guard.active_batches_by_branch.contains_key(&key)
                    && !guard.active_items_by_branch.contains_key(&key)
            })
            .map(|it| {
                let repo = guard
                    .item_repos
                    .get(&it.queue_id)
                    .cloned()
                    .unwrap_or_default();
                (repo, it.target_branch.clone())
            })
        else {
            return Ok(None);
        };

        let mut item_ids = Vec::new();
        let mut head_oid = None;
        let mut remaining = VecDeque::with_capacity(guard.queued.len());
        while let Some(mut item) = guard.queued.pop_front() {
            let repo = guard
                .item_repos
                .get(&item.queue_id)
                .cloned()
                .unwrap_or_default();
            if (repo, item.target_branch.clone()) == target_key && item_ids.len() < max_batch {
                item.state = RefineryState::Batched;
                head_oid = Some(item.head_oid);
                item_ids.push(item.queue_id);
                guard.all_items.insert(item.queue_id, item);
            } else {
                remaining.push_back(item);
            }
        }
        guard.queued = remaining;

        let Some(head_oid) = head_oid else {
            return Ok(None);
        };
        let batch_id = guard.next_batch_id;
        guard.next_batch_id = guard.next_batch_id.saturating_add(1);
        let batch = RefineryBatch {
            batch_id,
            item_ids,
            head_oid,
            bisect_depth: 0,
            state: RefineryState::Batched,
        };
        guard.batch_branches.insert(batch_id, target_key.clone());
        guard
            .active_batches_by_branch
            .entry(target_key)
            .or_default()
            .insert(batch_id);
        guard.batches.push(batch.clone());
        Ok(Some(batch))
    }

    fn record_batch_state(&self, batch_id: u64, state: RefineryState) -> Result<(), VcsError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("Refinery lock failed after a thread panic".to_owned()))?;
        let Some(pos) = guard.batches.iter().position(|b| b.batch_id == batch_id) else {
            return Err(VcsError::Io(format!("unknown Refinery batch {batch_id}")));
        };
        let prev = guard.batches[pos].state;
        if !is_valid_transition(prev, state) {
            return Err(VcsError::Io(format!(
                "invalid Refinery transition from {prev:?} to {state:?}"
            )));
        }
        guard.batches[pos].state = state;
        let ids = guard.batches[pos].item_ids.clone();
        for id in ids {
            if let Some(it) = guard.all_items.get_mut(&id) {
                it.state = state;
            }
        }
        if matches!(state, RefineryState::Landed | RefineryState::Rejected)
            && let Some(branch) = guard.batch_branches.get(&batch_id).cloned()
        {
            release_batch_lock(&mut guard.active_batches_by_branch, &branch, batch_id);
        }
        Ok(())
    }

    fn record_decision(&self, event: TasteDiffEvent) -> Result<(), VcsError> {
        self.taste_feed.append(&event)
    }
}

/// Bounded append-only `TasteDiffFeed` with `event_id` deduplication and secret checks (`VCS-05`).
pub struct InMemoryTasteDiffFeed {
    inner: Mutex<FeedState>,
    matcher: LinearSecretMatcher,
    max_events: usize,
    max_hunk_bytes: usize,
}

struct FeedState {
    next_seq: u64,
    events: VecDeque<(u64, TasteDiffEvent)>,
    seen: HashMap<String, [u8; 32]>,
}

impl Default for InMemoryTasteDiffFeed {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryTasteDiffFeed {
    /// Creates an empty taste diff feed with bounded defaults.
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(FeedState {
                next_seq: 0,
                events: VecDeque::new(),
                seen: HashMap::new(),
            }),
            matcher: LinearSecretMatcher::new(),
            max_events: MAX_TASTE_EVENTS,
            max_hunk_bytes: MAX_TASTE_HUNK_BYTES,
        }
    }
}

impl TasteDiffFeed for InMemoryTasteDiffFeed {
    fn append(&self, event: &TasteDiffEvent) -> Result<(), VcsError> {
        if event.event_id.is_empty()
            || event.event_id.len() > MAX_TASTE_META_BYTES
            || event.repo_id.len() > MAX_TASTE_META_BYTES
            || event.file_path.len() > MAX_TASTE_META_BYTES
            || event
                .reason_code
                .as_deref()
                .is_some_and(|s| s.len() > MAX_TASTE_META_BYTES)
        {
            return Err(VcsError::Io("taste diff metadata exceeds limit".to_owned()));
        }
        if event.unified_hunk.len() > self.max_hunk_bytes {
            return Err(VcsError::Io(format!(
                "taste diff hunk exceeds {} bytes",
                self.max_hunk_bytes
            )));
        }
        for meta in [
            event.event_id.as_str(),
            event.repo_id.as_str(),
            event.file_path.as_str(),
            event.reason_code.as_deref().unwrap_or(""),
        ] {
            if meta.chars().any(|c| c.is_control() || is_bidi_override(c)) {
                return Err(VcsError::Io(
                    "taste diff metadata contains control or bidi character".to_owned(),
                ));
            }
        }
        for field in [
            event.event_id.as_str(),
            event.repo_id.as_str(),
            event.file_path.as_str(),
            event.reason_code.as_deref().unwrap_or(""),
            event.unified_hunk.as_str(),
        ] {
            if matches!(
                self.matcher.scan(field.as_bytes()),
                ScrubStatus::SecretFound { .. }
            ) {
                return Err(VcsError::BootstrapSecretRejected {
                    path: event.file_path.clone(),
                });
            }
        }
        let fp = fingerprint_taste_event(event);
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("taste feed lock failed after a thread panic".to_owned()))?;
        if let Some(&existing_fp) = guard.seen.get(&event.event_id) {
            if existing_fp == fp {
                return Ok(());
            }
            return Err(VcsError::RefCasConflict {
                ref_name: format!("taste-event-conflict:{}", event.event_id),
            });
        }
        while guard.events.len() >= self.max_events {
            if let Some((_, evicted)) = guard.events.pop_front() {
                guard.seen.remove(&evicted.event_id);
            }
        }
        let seq = guard.next_seq;
        guard.next_seq = guard.next_seq.saturating_add(1);
        guard.seen.insert(event.event_id.clone(), fp);
        guard.events.push_back((seq, event.clone()));
        Ok(())
    }

    fn read_since(&self, cursor: u64, limit: usize) -> Result<Vec<TasteDiffEvent>, VcsError> {
        let guard = self
            .inner
            .lock()
            .map_err(|_| VcsError::Io("taste feed lock failed after a thread panic".to_owned()))?;
        Ok(guard
            .events
            .iter()
            .filter(|(seq, _)| *seq >= cursor)
            .take(limit)
            .map(|(_, ev)| ev.clone())
            .collect())
    }
}

fn release_batch_lock(
    active: &mut HashMap<(String, String), HashSet<u64>>,
    branch: &(String, String),
    batch_id: u64,
) {
    if let Some(set) = active.get_mut(branch) {
        set.remove(&batch_id);
        if set.is_empty() {
            active.remove(branch);
        }
    }
}

fn is_valid_transition(from: RefineryState, to: RefineryState) -> bool {
    if from == to {
        return true;
    }
    match from {
        RefineryState::Queued => matches!(
            to,
            RefineryState::Batched | RefineryState::Verifying | RefineryState::Rejected
        ),
        RefineryState::Batched => matches!(
            to,
            RefineryState::Rebasing
                | RefineryState::Verifying
                | RefineryState::Bisecting
                | RefineryState::ConflictWaiting
                | RefineryState::ReadyToLand
                | RefineryState::Landed
                | RefineryState::Rejected
        ),
        RefineryState::Rebasing => matches!(
            to,
            RefineryState::Verifying
                | RefineryState::Bisecting
                | RefineryState::ConflictWaiting
                | RefineryState::Rejected
        ),
        RefineryState::Verifying => matches!(
            to,
            RefineryState::ReadyToLand
                | RefineryState::Landed
                | RefineryState::Bisecting
                | RefineryState::ConflictWaiting
                | RefineryState::Rejected
        ),
        RefineryState::Bisecting => matches!(
            to,
            RefineryState::Verifying | RefineryState::ConflictWaiting | RefineryState::Rejected
        ),
        RefineryState::ConflictWaiting => {
            matches!(to, RefineryState::Verifying | RefineryState::Rejected)
        }
        RefineryState::ReadyToLand => matches!(
            to,
            RefineryState::Landed | RefineryState::ConflictWaiting | RefineryState::Rejected
        ),
        RefineryState::Landed | RefineryState::Rejected => false,
    }
}

fn hash_lp(h: &mut blake3::Hasher, bytes: &[u8]) {
    h.update(&(bytes.len() as u64).to_le_bytes());
    h.update(bytes);
}

fn fingerprint_item(item: &RefineryItem) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(&item.change_id.0);
    h.update(&[item.head_oid.algo as u8]);
    h.update(&item.head_oid.bytes);
    hash_lp(&mut h, item.target_branch.as_bytes());
    h.update(&(item.required_lanes.len() as u64).to_le_bytes());
    for lane in &item.required_lanes {
        hash_lp(&mut h, lane.as_bytes());
    }
    *h.finalize().as_bytes()
}

fn fingerprint_taste_event(ev: &TasteDiffEvent) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    hash_lp(&mut h, ev.event_id.as_bytes());
    h.update(&ev.change_id.0);
    hash_lp(&mut h, ev.repo_id.as_bytes());
    h.update(&[ev.decision as u8, ev.reviewer_kind as u8]);
    hash_lp(&mut h, ev.file_path.as_bytes());
    hash_lp(&mut h, ev.unified_hunk.as_bytes());
    match &ev.reason_code {
        Some(rc) => {
            h.update(&[1]);
            hash_lp(&mut h, rc.as_bytes());
        }
        None => {
            h.update(&[0]);
        }
    }
    h.update(&ev.decided_ns.to_le_bytes());
    *h.finalize().as_bytes()
}

/// Timeout budget for the Tier 0 `git --version` probe (`100 ms`, `ADR-0040`).
pub const TIER0_GIT_PROBE_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(100);

/// Minimum `git` version providing `git merge-tree --write-tree` (`2.38.0`).
pub const MIN_MERGE_TREE_GIT_VERSION: crate::GitVersion = crate::GitVersion {
    major: 2,
    minor: 38,
    patch: 0,
};

/// Returns `true` when `version` supports `git merge-tree --write-tree`.
pub fn supports_git_merge_tree_write_tree(version: crate::GitVersion) -> bool {
    version >= MIN_MERGE_TREE_GIT_VERSION
}

/// Pair of worktrees and their active `file_edit_intents` paths for Tier 0 conflict screening.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tier0IntentOverlap {
    pub worktree_a: String,
    pub worktree_b: String,
    pub rel_paths_a: Vec<String>,
    pub rel_paths_b: Vec<String>,
}

fn deterministic_conflict_id(
    tier_tag: &str,
    worktree_a: &str,
    worktree_b: &str,
    key: &str,
) -> [u8; 16] {
    let mut h = blake3::Hasher::new();
    hash_lp(&mut h, tier_tag.as_bytes());
    hash_lp(&mut h, worktree_a.as_bytes());
    hash_lp(&mut h, worktree_b.as_bytes());
    hash_lp(&mut h, key.as_bytes());
    let mut id = [0u8; 16];
    id.copy_from_slice(&h.finalize().as_bytes()[..16]);
    id
}

/// Evaluates Tier 0 conflicts from `file_edit_intents` overlap and optional `git merge-tree` result.
///
/// Falls back to `GraphCompleteness::Partial` when `git` is missing or older than `2.38.0`.
pub fn evaluate_tier0_conflicts(
    overlap: &Tier0IntentOverlap,
    git_version: Option<crate::GitVersion>,
    merge_tree_outcome: Option<&MergeTreeOutcome>,
) -> Vec<srx_proto::SemanticConflict> {
    use std::collections::BTreeSet;

    let has_modern_git = git_version.is_some_and(supports_git_merge_tree_write_tree);
    let completeness = if has_modern_git && merge_tree_outcome.is_some() {
        srx_proto::GraphCompleteness::Exact
    } else {
        srx_proto::GraphCompleteness::Partial
    };

    let mut conflicts = Vec::new();
    let mut blocked_paths = BTreeSet::new();
    if has_modern_git
        && let Some(MergeTreeOutcome::Conflict {
            conflicting_paths, ..
        }) = merge_tree_outcome
    {
        for path in conflicting_paths {
            blocked_paths.insert(path.clone());
            conflicts.push(srx_proto::SemanticConflict {
                conflict_id: deterministic_conflict_id(
                    "tier0",
                    &overlap.worktree_a,
                    &overlap.worktree_b,
                    path,
                ),
                worktree_a: overlap.worktree_a.clone(),
                worktree_b: overlap.worktree_b.clone(),
                tier: srx_proto::ConflictTier::Tier0Merge,
                symbol_key: path.clone(),
                severity: srx_proto::ConflictSeverity::Block,
                completeness,
                resolved_ns: None,
            });
        }
    }

    let set_a: BTreeSet<&str> = overlap.rel_paths_a.iter().map(String::as_str).collect();
    let set_b: BTreeSet<&str> = overlap.rel_paths_b.iter().map(String::as_str).collect();
    for path in set_a.intersection(&set_b) {
        if blocked_paths.contains(*path) {
            continue;
        }
        conflicts.push(srx_proto::SemanticConflict {
            conflict_id: deterministic_conflict_id(
                "tier0",
                &overlap.worktree_a,
                &overlap.worktree_b,
                path,
            ),
            worktree_a: overlap.worktree_a.clone(),
            worktree_b: overlap.worktree_b.clone(),
            tier: srx_proto::ConflictTier::Tier0Merge,
            symbol_key: (*path).to_owned(),
            severity: srx_proto::ConflictSeverity::Warn,
            completeness,
            resolved_ns: None,
        });
    }
    if !conflicts.is_empty() {
        TIER01_LEAF_CONFLICTS_TOTAL.fetch_add(conflicts.len() as u64, Ordering::Relaxed);
    }
    conflicts
}

/// Converts a speculative Tier 2 `MergeTreeOutcome::Conflict` into `SemanticConflict` records.
pub fn tier2_conflicts_from_merge_outcome(
    worktree_a: &str,
    worktree_b: &str,
    outcome: &MergeTreeOutcome,
) -> Vec<srx_proto::SemanticConflict> {
    let MergeTreeOutcome::Conflict {
        conflicting_paths, ..
    } = outcome
    else {
        return Vec::new();
    };
    conflicting_paths
        .iter()
        .map(|path| srx_proto::SemanticConflict {
            conflict_id: deterministic_conflict_id("tier2", worktree_a, worktree_b, path),
            worktree_a: worktree_a.to_owned(),
            worktree_b: worktree_b.to_owned(),
            tier: srx_proto::ConflictTier::Tier2Refinery,
            symbol_key: path.clone(),
            severity: srx_proto::ConflictSeverity::Block,
            completeness: srx_proto::GraphCompleteness::Exact,
            resolved_ns: None,
        })
        .collect()
}

#[cfg(test)]
mod tier01_counter_tests {
    use super::*;

    #[test]
    fn evaluate_tier0_conflicts_increments_leaf_conflict_counter() {
        let before = tier01_leaf_conflicts_total();
        let overlap = Tier0IntentOverlap {
            worktree_a: "wt-a".to_owned(),
            worktree_b: "wt-b".to_owned(),
            rel_paths_a: vec!["src/lib.rs".to_owned()],
            rel_paths_b: vec!["src/lib.rs".to_owned()],
        };
        let conflicts = evaluate_tier0_conflicts(&overlap, None, None);
        assert_eq!(conflicts.len(), 1);
        assert!(tier01_leaf_conflicts_total() >= before.saturating_add(1));
    }
}
