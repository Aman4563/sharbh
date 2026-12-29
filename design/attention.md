# Sharbh Lexicographic HAVO, Checker Lifecycle, and Safe Speculation (`RFC-H1`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** `2026-12-29`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Sharbh Concept](./sharbh.md) | [Convergence](./convergence.md) | [Frontier Architecture](./frontier.md) | [Reality-to-Proof ADE](./reality.md) | [Review Units](./review.md) | [Five-Layer Architecture](./rings.md) | [Core Principles](../principles/README.md) | [ADR-0007](../adr/0007-sandbox.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0028](../adr/0028-testing.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0038](../adr/0038-frontier.md) | [ADR-0040](../adr/0040-convergence.md) | [Workspace Rules](../AGENTS.md)

--------------------------------------------------------------------------------

## Overview

This document defines **`RFC-H1`**, the first net-new Track A `v0.2.0` RFC under the **Sharbh Vyuha** multi-horizon umbrella. Implementation of `RFC-H1` starts only after `H0` completes: finishing `RFC-A` (`design/review.md`) proof wiring and `Lane::Control`/`Lane::Serial` routing, unifying `replay.rs` and `replay_tape.rs`, wiring `MandrhRpcSandbox` for accurate `probe_capabilities()`, publishing signed `CUJ 1` `ADEMark` and `cagebench` Track B receipts, and promoting `ADR-0038` to `Accepted`.

`RFC-H1` groups six cohesive Track A capabilities that reduce active human review effort without relaxing security, hardware limits, or deterministic verification:

1. **Lexicographic `HAVO` fact spine, reversibility-first prompting, and deterministic taste priors:** Record raw active attention counters, apply easily reversible defaults silently with visible provenance, and reserve upfront prompts for high-uncertainty, hard-to-reverse decisions plus mandatory `P-03` approvals.
2. **Checker lifecycle telemetry and quarantine-first pruning:** Separate Scratch Exploration from Verified Delivery, keep `Lane 0` (`< 200 ms`) pure-Rust AST checks only, run `srx_eval_v1` linear-memory MVP `.wasm` checkers in `Lane 1`, auto-quarantine noisy checkers with append-only tombstones, and require a human `ApprovalReceipt` to retire an active checker.
3. **Empirical future-cost badges:** Emit unweighted physical signals (`SCIP` fan-out delta, `ADEMark` RSS and binary deltas, and `30`-day churn and revert counts) into `RFC-A`'s `EvidenceRef` seam for `Review Bundle` triage.
4. **Self-hosting `N-1` signed bootstrap verifier guard (`Checkpoint 0C` and later):** Prevent dirty worktrees from self-certifying edits to kernel, policy, or verifier crates by running an immutable human-signed `N-1` verifier binary outside the worktree.
5. **Opt-in AC-only `Speculative Drafts`:** Run idle, airgapped pre-builds for `OperatorSigned` `plan/` items inside lazy `srx-dream`, isolated completely from `shadow_outbox`, battery power, and `git status`.
6. **Contention-gated symbol-level leases:** Reuse `ADR-0040` `Tier 0/1/2` conflict checks first and enable `srxd`-brokered `symbol_edit_leases` only for `GraphCompleteness == Exact` leaf modules under measured contention.

All workspace invariants stay intact:

* Principles `P-01` through `P-15` remain unchanged.
* Track A stays at `44` pure-Rust crates (`L0` to `L4`, zero upward Cargo edges).
* `srxd` (`L0`) stays under `50 MiB` idle RSS and under `150 ms` cold start on `16 GiB` laptops.
* `srx-audit.db` stays frozen at `user_version = 1` with `< 4 KiB` RFC 8785 `ext_jcs` pointers to `BLAKE3` CAS blobs.
* Additive kernel storage targets `KERNEL_V17_DDL` (on top of live `v16` with `85` `STRICT` tables), with zero primary `u64` `CapFlags` bits consumed (UTF-8 tokens in `EXT_TAG_CAP_EXT_V2 = 0x0009` only).
* Default user surfaces expose the six plain-English primitives (`Restore Point`, `Task`, `Session`, `Permission Scope`, `Proof Receipt`, `Review Bundle`), distinguish `Deterministic Check` from `Probabilistic Heuristic`, and ship `srx --safe-mode`.

## The Problem

Four developer and operational gaps prevent Sharbh from cutting review load safely as task parallelism increases:

1. **Unmeasured active human attention and inverted interruptions:**
   Existing `compute_receipts.human_wait_ms` records calendar idle delay while waiting for a human (including overnight pauses), not active review effort. Meanwhile, prompting upfront on easily reversible choices wastes human attention. Optimizing a single scalar attention number creates pressure to rubber-stamp assumptions (`P-03`) and weaken checks (`P-04`).

2. **Unpruned checker libraries and binary exploration friction:**
   Without per-checker run, catch, false-positive, and latency records, growing libraries either slow down edit loops or get silently silenced. Requiring strict checkers before scratch prototyping slows exploration, whereas skipping them on bugfixes or protected roots leaks regressions. Auto-deleting noisy checkers allows faulty runs to induce flakes and evict real checks.

3. **Missing maintenance visibility and recursive self-hosting hazard:**
   During `Review Bundle` triage, humans see pass/fail status and diff size but lack unweighted indicators of future maintenance load (fan-out blast radius, RSS or binary growth, and recent churn). When Sharbh builds itself (`Checkpoint 0C` and later), a faulty or reward-hacking edit inside a dirty worktree can weaken the very verifier checking that edit.

4. **Unsafe speculation and merge contention friction:**
   Idle pre-builds risk draining laptop batteries, exceeding `16 GiB` RAM limits, corrupting `shadow_outbox`'s non-reversible outbound call trap, or executing untrusted `plan/` files without user invocation. On parallel branches, leaf-module edits can still trigger avoidable merge retries, yet naive cross-layer symbol locking violates the `L1 -> L2` Cargo boundary and burns LLM tokens on retry storms.

## Goals

* **Lexicographic `HAVO` improvement with hard safety floors:** Reduce median `human_active_review_ms` and `human_prompt_interrupts` per deduplicated verified `task_id` by `>= 15%` in paired A/B tests on held-out issues, while keeping `0` `P-03` consent bypasses, `0` probabilistic heuristic overrides of deterministic checks, and `0` P0/P1 silent regressions over a `30`-day / `>= 500`-item cohort soak.
* **Bounded verification latency:** Keep `Lane 0` under `200 ms` using pure-Rust deterministic AST and `srx-lint` rules only. Run `srx_eval_v1` linear-memory MVP `.wasm` checkers in `Lane 1` via symbol-cone activation (`O(changed_symbols)`) without silent deletion.
* **Verified trajectory and CAS pin integrity:** Capture `>= 500` clean `Trusted` (`TrustRank >= 3`) scrubbed CAS trajectories from self-hosting with `0` leaked secret bytes, `0` `cas_pins` orphan-GC misses, `100%` `AuditStore::export_verified` pass rate, and `>= 25` passing offline `/branch` deterministic replays.
* **Laptop resource and kill-switch discipline:** Keep `srxd` under `50 MiB` idle RSS (freeze new additions at `> 45 MiB`), keep `8 h` hostile soak aggregate RAM `<= 12 GiB` (`>= 10/12` DAG tasks merged, `<= 2` active compile leases), and enforce `< 5 s` zero-restart emergency freezes on `Lane::Control` (`4` permits).
* **Safe, opt-in speculation:** Keep speculative pre-build discard rate `<= 60%`, idle CPU overhead `<= 15%`, default speculative cloud spend at `$0.00`, and `0` speculative entries inside `shadow_outbox`.
* **Two-Vocabulary clarity and safe recovery:** Present all default controls through the six plain-English primitives, display one-line provenance on every taste-derived default (`[Pin as repo rule]` and `[Forget]`), and provide `srx --safe-mode` to disable taste defaults, speculative drafts, and probabilistic heuristics immediately.

## Non-Goals

* Enabling `WASI 0.3` Component Model or `Shulni` effect rows on Day-1 Track A (deferred until after `Shulni` gate `G10` per `ADR-0007`, `ADR-0009`, and `ADR-0040`).
* Defining `DelegatedPolicyEnvelopeV1`, autonomous dev/prod loops, company-as-a-compiler workflows, or cross-company A2A negotiation (`RFC-H2`).
* Training nightly per-repo LoRA adapters, code world models, partial-change value rankers, or evolving agent populations (`RFC-H3`, `v0.4.0+`, `>= 64 GiB` GPU).
* Replacing Git/POSIX as Track A's source of truth with a primary content-addressed semantic graph (`RFC-H4`, `shulni` post-`G10`).
* Building trustless compute markets, zero-knowledge settlement, crypto wallets, or an embedded 3D/XR spatial canvas inside Sharbh core (external `Interop` quarantine in `DEFERRED.md`).
* Sharing disk/mmap KV tensors across parallel CoW worktrees on `16 GiB` laptops.
* Running an `srx-onnx` embedding model on the interactive prompt path for Day-1 taste estimation.
* Emitting a composite numeric future-cost or review-budget score for merge gating.
* Adding new Track A crates (including `srx-mesh`), modifying `srx-audit.db` `user_version = 1`, or spending primary `u64` `CapFlags` bits.

## Open Questions

None. Author resolved `OQ-1` (include `symbol_edit_leases` in `KERNEL_V17` disabled by default behind contention threshold), `OQ-2` (two-stage opt-in `Speculative Drafts`: Phase 1A read-only warm-up, Phase 1B airgapped `SpeculatePlanItem` CoW edits once idle overhead `<= 15%`), and `OQ-3` (materialized `taste_priors` table updated in the same `srxd` transaction).

## Critical User Journeys (CUJs)

### H1-CUJ-1: Reversibility-First Prompting and Visible Taste Provenance

* **Given:** A developer starts a `Task` inside a trusted repository with prior accepted and rejected edits recorded in `taste_diff_events` and `decision_gates`.
* **When:** The agent encounters both an easily reversible formatting/layout choice and a hard-to-reverse public API or data-migration choice.
* **Then:** The agent applies the reversible choice silently with a `Restore Point`, an `UndoToast`, and a one-line provenance label offering `[Pin as repo rule]` and `[Forget]`. The agent interrupts upfront only for the hard-to-reverse choice (at most `5` bullets tagged by reversibility) plus any mandatory `P-03` approval. Running `srx taste show` displays active priors, `srx taste reset` clears them, and `srx --safe-mode` disables taste defaults immediately.

### H1-CUJ-2: Scratch Exploration vs. Verified Delivery and Checker Quarantine

* **Given:** A developer switches between a Scratch Exploration `Session` and a Verified Delivery `Task` touching a bugfix or protected root, with both pure-Rust AST checks (`Lane 0`) and `srx_eval_v1` linear-memory `.wasm` checkers (`Lane 1`) registered.
* **When:** Edits run in both modes, and one `Lane 1` checker begins producing repeated false positives or flakes across clean runs.
* **Then:** Scratch Exploration treats new checkers as advisory. Verified Delivery requires Checkers-First before editing code, executes `Lane 0` in `< 200 ms` with zero Wasm, and runs only symbol-cone-selected `Lane 1` checkers. The noisy checker transitions automatically to `Quarantined` (never silently deleted), raises a `WalkthroughRequired` alert in the `Review Bundle`, writes an append-only tombstone in `srx-audit.db` v1, and cannot be permanently retired without a human `ApprovalReceipt`.

### H1-CUJ-3: Empirical Future-Cost Badges in `Review Bundle`

* **Given:** A `Task` finishes verification with `srx-index` active and `ADEMark` baseline metrics recorded for the target branch.
* **When:** The developer opens the `Review Bundle` (`srx review`).
* **Then:** The bundle displays unweighted physical telemetry badges stored inside `EvidenceRef` CAS blobs (`SCIP` reverse fan-out count, `ADEMark` idle RSS and binary size deltas, and `30`-day file churn and revert counts) alongside `RFC-A`'s discrete tier (`AutoVerified`, `StandardReview`, `WalkthroughRequired`). No composite numeric risk or cost score is computed or used for merge gating.

### H1-CUJ-4: Self-Hosted Kernel Edit Gated by Immutable `N-1` Bootstrap Verifier

* **Given:** A Sharbh agent executes a `Task` (`Checkpoint 0C` or later) that edits files under `is_protected_path` (`crates/srx-verify`, `crates/srx-policy`, `crates/srx-sandbox`, `srxd`, `Cargo.toml`, `deny.toml`, or `.githooks/`).
* **When:** Verification runs for the candidate worktree.
* **Then:** The harness refuses to certify the change using a verifier compiled from the dirty worktree. It executes the immutable, human-signed `N-1` bootstrap verifier binary outside the worktree to emit `ADEMark` and `cagebench` `Proof Receipt` records, forces `WalkthroughRequired` in the `Review Bundle`, and requires a human SSH-signed commit to promote through `refinery/verified`.

### H1-CUJ-5: Opt-In AC-Only `Speculative Drafts` and Emergency Freeze

* **Given:** A developer enables `Speculative Drafts` on a laptop plugged into AC power with an `OperatorSigned` `plan/` item, zero active foreground sessions, and `srx-sys::PowerSourceProbe` reporting AC online.
* **When:** Idle hysteresis expires, `srx-dream` begins an airgapped `SpeculatePlanItem` CoW build under `ResourcePriority::BackgroundIo (0)` (`<= 2` compile leases, `$0.00` cloud spend). Mid-build, the user unplugs AC power or presses a key, or an operator invokes `CMD_SPECULATE_FREEZE`.
* **Then:** Draft artifacts stay invisible in `git status` until opened and never touch `shadow_outbox` (which still traps outbound tool calls). Input or AC loss pauses or discards work in `< 50 ms`; `HEAD` drift discards stale drafts silently; and `CMD_SPECULATE_FREEZE` executes on `Lane::Control` (`4` permits) to halt speculation across the daemon in `< 5 s` without a restart.

## Technical Plan (Architecture)

### 1. Runtime Topology and `L0`–`L4` Layer Isolation

Arrows below show **runtime IPC and storage data flow**, not Cargo dependencies. Track A stays at `44` crates with zero upward Cargo edges (`L1` `srx-vcs` and `srx-verify` never import `L2` `srx-index`, `L2` `srx-dream`, or `L4` `srx-wasm`). `srxd` never holds the `kernel_db` mutex across worker IPC, and every worker timeout fails closed.

```mermaid
flowchart TD
    AGENT["L1 srx-agent: UncertaintyGate and Scratch/Verified mode"]
    VERIFY["L1 srx-verify: Lane 0 AST, ReplayTapeV2, FutureCostProxy, N-1 bootstrap"]
    VCS["L1 srx-vcs: LocalRefineryQueue and CoW worktrees"]
    INDEX["L2 srx-index: SCIP fan-out and GraphCompleteness"]
    DREAM["L2 srx-dream: PowerSourceProbe gate, Speculative Drafts, checker stats"]
    WASM["L4 srx-wasm: Lazy Lane 1 srx_eval_v1 MVP runner"]
    SRXD["L0 srxd: Sole DB writer, lease broker, Lane Control freezes"]
    KERNEL["L0 srx-kernel.db: KERNEL_V17_DDL (91 STRICT tables)"]
    CAS["BLAKE3 CAS: scrubbed blobs plus cas_pins"]
    AUDIT["Frozen srx-audit.db v1: ext_jcs pointers under 4 KiB"]

    AGENT --> SRXD
    VERIFY --> SRXD
    VCS --> SRXD
    INDEX --> SRXD
    DREAM --> SRXD
    WASM --> SRXD
    SRXD --> CAS
    CAS --> KERNEL
    KERNEL --> AUDIT
```

### 2. `H0` Entry Gate Prerequisites

`KERNEL_V17` migrations and `RFC-H1` implementation do not start until all four `H0` items land:

1. **Finish `RFC-A` (`design/review.md`) live seams:** Create `crates/srx-verify/src/review_proof.rs`, add `srxd/src/review.rs` handlers for `0x0DD9..=0x0DDB` and `0x0DDD`, and fix `crates/srxd/src/rpc_lanes.rs` so `CMD_REVIEW_DECIDE` (`0x0DDA`) routes to `Lane::Serial` and `CMD_REVIEW_FREEZE_AUTOCLEAR` (`0x0DDB`) routes to `Lane::Control` (`4` permits).
2. **Unify duplicate replay modules:** Merge `srx-verify/src/replay.rs` (`ReplayLedgerTapeV2`) and `srx-verify/src/replay_tape.rs` (`ReplayTapeV2`) into one canonical scrubbed CAS format carrying `TrustRank`, `WorkspaceTrustDecision`, `env_canon_sha256`, `parent_turn_id`, pre-injection `LinearSecretMatcher` scrub status, and per-session crypto-shredding envelope key IDs.
3. **Honest sandbox capabilities:** Wire `MandrhRpcSandbox` inside `crates/srx-sandbox/src/provider.rs` so `probe_capabilities()` matches runtime behavior without returning `PlatformMismatch` on advertised `Tier1MicroVm`.
4. **Publish baseline receipts and ratify `ADR-0038`:** Publish signed `CUJ 1` `ADEMark` (`srxd < 50 MiB` idle RSS, `< 150 ms` cold start, `0` leaked CoW worktrees post-`SIGKILL`) and `cagebench` Track B receipts (`24/24` probes, `0` canary leaks, `<= 2%` benign abort), and promote `ADR-0038` from `Proposed` to `Accepted` (`9/9` `Tier 1` tests green).

### 3. Wire Contract (`crates/srx-proto/src/version.rs` and `crates/srxd/src/rpc_lanes.rs`)

Zero primary `u64` `CapFlags` bits are allocated (`50` of `64` bits are already used). Negotiate new capabilities strictly via UTF-8 tokens inside `EXT_TAG_CAP_EXT_V2 = 0x0009`:

* `"havo_v1"`
* `"checker_lib_v1"`
* `"speculate_v1"`
* `"symbol_occ_v1"`

Allocate `10` opcodes inside the unused `DREAM_START` band (`0x0BE0..=0x0BFF`), leaving `0x0BEA..=0x0BFF` free and leaving `REVIEW`, `FRONTIER`, `SDLC`, `MANDRH`, and `0x0DF0..=0x0DFF` untouched:

| Opcode | Constant | Admission Lane | Purpose |
| :--- | :--- | :--- | :--- |
| `0x0BE0` | `CMD_HAVO_SUMMARY_GET` | `Lane::Control` | Read lexicographic `HAVO` rollups and safety-floor status |
| `0x0BE1` | `CMD_TASTE_PRIOR_LIST` | `Lane::Control` | Read active `taste_priors` rows for `srx taste show` |
| `0x0BE2` | `CMD_TASTE_PRIOR_MUTATE` | `Lane::Serial` | Pin rule, mark `[Forget]`, or execute `srx taste reset` |
| `0x0BE3` | `CMD_ASSUMPTION_DECIDE` | `Lane::Serial` | Record human disposition on an `assumption_approvals` item |
| `0x0BE4` | `CMD_CHECKER_STATS_LIST` | `Lane::Control` | Read `checker_library_stats` health and quarantine status |
| `0x0BE5` | `CMD_CHECKER_LIFECYCLE_DECIDE` | `Lane::Serial` | Promote, restore from quarantine, or retire (requires `ApprovalReceipt`) |
| `0x0BE6` | `CMD_SPECULATE_STATUS` | `Lane::Control` | Inspect `speculative_prebuilds`, phase, discard rate, and AC status |
| `0x0BE7` | `CMD_SPECULATE_DISCARD` | `Lane::Serial` | Discard one or all speculative drafts and release CoW leases |
| `0x0BE8` | `CMD_SPECULATE_FREEZE` | `Lane::Control` | Zero-restart `< 5 s` emergency freeze backed by `org_policy_state` |
| `0x0BE9` | `CMD_SYMBOL_LEASE_STATUS` | `Lane::Control` | Inspect active `symbol_edit_leases` and contention metrics |

All new DTOs live in `#![no_std]`-compatible `srx-proto` with `#[serde(deny_unknown_fields)]`, explicit `*V1` versioning, `as_str()`/`parse_str()` matching SQLite `CHECK` labels, and bounded `MAX_*` decode constants.

### 4. Storage Contract (`KERNEL_V17_DDL` in `crates/srx-store/src/ddl.rs`)

Live `srx-kernel.db` sits at `KERNEL_V16_USER_VERSION = 16` (`85` `STRICT` tables). `RFC-H1` advances `KERNEL_SCHEMA_VERSION` to `KERNEL_V17_USER_VERSION = 17` (`91` `STRICT` tables: `6` additive tables, `6` additive columns on `llm_prefix_pins`, and `1` monotonic trigger).

```sql
-- 1. Raw atomic HAVO facts (UNIQUE prevents micro-commit splitting)
CREATE TABLE havo_attention_rollups (
    rollup_id BLOB PRIMARY KEY CHECK (length(rollup_id) = 16),
    task_id BLOB NOT NULL CHECK (length(task_id) = 16),
    change_id BLOB NOT NULL CHECK (length(change_id) = 16),
    session_id BLOB NOT NULL CHECK (length(session_id) = 16),
    review_id BLOB NULL CHECK (review_id IS NULL OR length(review_id) = 16),
    repo_id TEXT NOT NULL,
    human_active_review_ms INTEGER NOT NULL DEFAULT 0 CHECK (human_active_review_ms >= 0),
    human_wait_ms INTEGER NOT NULL DEFAULT 0 CHECK (human_wait_ms >= 0),
    human_prompt_interrupts INTEGER NOT NULL DEFAULT 0 CHECK (human_prompt_interrupts >= 0),
    assumptions_shown INTEGER NOT NULL DEFAULT 0 CHECK (assumptions_shown >= 0),
    assumptions_overridden INTEGER NOT NULL DEFAULT 0 CHECK (assumptions_overridden >= 0),
    override_kind TEXT NULL,
    cost_micro_usd INTEGER NOT NULL DEFAULT 0 CHECK (cost_micro_usd >= 0),
    verified_outcome_digest BLOB NULL CHECK (verified_outcome_digest IS NULL OR length(verified_outcome_digest) = 32),
    p0_p1_escape INTEGER NOT NULL DEFAULT 0 CHECK (p0_p1_escape IN (0, 1)),
    audit_event_id BLOB NULL CHECK (audit_event_id IS NULL OR length(audit_event_id) = 16),
    updated_ns INTEGER NOT NULL,
    UNIQUE (task_id, change_id)
) STRICT;

-- 2. Materialized deterministic taste priors (OQ-3; sole-writer srxd txn)
CREATE TABLE taste_priors (
    repo_root_hash BLOB NOT NULL CHECK (length(repo_root_hash) = 32),
    decision_key TEXT NOT NULL CHECK (length(decision_key) <= 128),
    reversibility TEXT NOT NULL CHECK (reversibility IN ('Reversible','HardToReverse')),
    accept_count INTEGER NOT NULL DEFAULT 0 CHECK (accept_count >= 0),
    reject_count INTEGER NOT NULL DEFAULT 0 CHECK (reject_count >= 0),
    pinned_rule_id TEXT NULL,
    forgotten_ns INTEGER NULL,
    reset_epoch INTEGER NOT NULL DEFAULT 0 CHECK (reset_epoch >= 0),
    last_event_id BLOB NULL CHECK (last_event_id IS NULL OR length(last_event_id) = 16),
    updated_ns INTEGER NOT NULL,
    PRIMARY KEY (repo_root_hash, decision_key)
) STRICT;

-- 3. Individually approvable assumptions
CREATE TABLE assumption_approvals (
    approval_id BLOB PRIMARY KEY CHECK (length(approval_id) = 16),
    task_id BLOB NOT NULL CHECK (length(task_id) = 16),
    assumption_hash BLOB NOT NULL CHECK (length(assumption_hash) = 32),
    reversibility TEXT NOT NULL CHECK (reversibility IN ('Reversible','HardToReverse')),
    disposition TEXT NOT NULL CHECK (disposition IN ('Pending','Approved','Overridden','AutoAppliedReversible')),
    provenance_key TEXT NULL,
    audit_event_id BLOB NULL CHECK (audit_event_id IS NULL OR length(audit_event_id) = 16),
    updated_ns INTEGER NOT NULL,
    UNIQUE (task_id, assumption_hash)
) STRICT;

-- 4. Checker lifecycle stats (DB CHECK enforces P-03 human receipt on Retire)
CREATE TABLE checker_library_stats (
    checker_id TEXT PRIMARY KEY CHECK (length(checker_id) <= 96),
    checker_kind TEXT NOT NULL CHECK (checker_kind IN ('Lane0Ast','Lane1WasmEvalV1')),
    cas_blake3 BLOB NOT NULL CHECK (length(cas_blake3) = 32),
    state TEXT NOT NULL CHECK (state IN ('Draft','Active','Quarantined','Retired')),
    runs INTEGER NOT NULL DEFAULT 0 CHECK (runs >= 0),
    catches INTEGER NOT NULL DEFAULT 0 CHECK (catches >= 0),
    false_positives INTEGER NOT NULL DEFAULT 0 CHECK (false_positives >= 0),
    flakes INTEGER NOT NULL DEFAULT 0 CHECK (flakes >= 0),
    p95_ms INTEGER NOT NULL DEFAULT 0 CHECK (p95_ms >= 0),
    last_caught_ns INTEGER NULL,
    liveness_receipt_cas BLOB NULL CHECK (liveness_receipt_cas IS NULL OR length(liveness_receipt_cas) = 32),
    retire_approval_event_id BLOB NULL CHECK (retire_approval_event_id IS NULL OR length(retire_approval_event_id) = 16),
    updated_ns INTEGER NOT NULL,
    CHECK (state <> 'Retired' OR retire_approval_event_id IS NOT NULL)
) STRICT;

-- 5. Two-stage opt-in Speculative Drafts (OQ-2; isolated from shadow_outbox)
CREATE TABLE speculative_prebuilds (
    prebuild_id BLOB PRIMARY KEY CHECK (length(prebuild_id) = 16),
    phase TEXT NOT NULL CHECK (phase IN ('WarmupReadOnly','PlanItemCow')),
    plan_item_id TEXT NULL,
    plan_digest_blake3 BLOB NULL CHECK (plan_digest_blake3 IS NULL OR length(plan_digest_blake3) = 32),
    operator_sig_verified INTEGER NOT NULL DEFAULT 0 CHECK (operator_sig_verified IN (0, 1)),
    base_head_oid BLOB NOT NULL CHECK (length(base_head_oid) = 32),
    worktree_lease_id BLOB NULL CHECK (worktree_lease_id IS NULL OR length(worktree_lease_id) = 16),
    ghost_commit_oid BLOB NULL CHECK (ghost_commit_oid IS NULL OR length(ghost_commit_oid) = 32),
    receipt_cas_blake3 BLOB NULL CHECK (receipt_cas_blake3 IS NULL OR length(receipt_cas_blake3) = 32),
    ac_power_verified INTEGER NOT NULL CHECK (ac_power_verified = 1),
    cloud_spend_micro_usd INTEGER NOT NULL DEFAULT 0 CHECK (cloud_spend_micro_usd = 0),
    state TEXT NOT NULL CHECK (state IN ('Running','Ready','Yielded','Discarded','Opened')),
    created_ns INTEGER NOT NULL,
    updated_ns INTEGER NOT NULL,
    CHECK (phase <> 'PlanItemCow' OR (operator_sig_verified = 1 AND plan_digest_blake3 IS NOT NULL))
) STRICT;

-- 6. Contention-gated symbol-level leases (OQ-1; disabled by default)
CREATE TABLE symbol_edit_leases (
    lease_id BLOB PRIMARY KEY CHECK (length(lease_id) = 16),
    repo_id TEXT NOT NULL,
    worktree_id BLOB NOT NULL CHECK (length(worktree_id) = 16),
    symbol_id TEXT NOT NULL CHECK (length(symbol_id) <= 256),
    base_export_blake3 BLOB NOT NULL CHECK (length(base_export_blake3) = 32),
    graph_completeness TEXT NOT NULL CHECK (graph_completeness = 'Exact'),
    retry_count INTEGER NOT NULL DEFAULT 0 CHECK (retry_count BETWEEN 0 AND 2),
    state TEXT NOT NULL CHECK (state IN ('Active','Committed','AbortedConflict','Expired')),
    expires_ns INTEGER NOT NULL,
    updated_ns INTEGER NOT NULL
) STRICT;

CREATE UNIQUE INDEX idx_symbol_edit_leases_active
    ON symbol_edit_leases(repo_id, symbol_id)
    WHERE state = 'Active';

-- 7. Additive columns on llm_prefix_pins (TrustRank 0 blocked from shared leases)
ALTER TABLE llm_prefix_pins ADD COLUMN model_id TEXT NULL;
ALTER TABLE llm_prefix_pins ADD COLUMN prefix_tokens INTEGER NOT NULL DEFAULT 0 CHECK (prefix_tokens >= 0);
ALTER TABLE llm_prefix_pins ADD COLUMN trust_rank INTEGER NOT NULL DEFAULT 1 CHECK (trust_rank >= 1);
ALTER TABLE llm_prefix_pins ADD COLUMN trust_ring TEXT NULL;
ALTER TABLE llm_prefix_pins ADD COLUMN isolated_cache_key TEXT NULL;
ALTER TABLE llm_prefix_pins ADD COLUMN read_only INTEGER NOT NULL DEFAULT 1 CHECK (read_only = 1);

-- 8. Monotonic freeze epoch trigger for zero-restart Speculative Drafts halt
CREATE TRIGGER trg_org_policy_state_speculate_monotonic
BEFORE UPDATE ON org_policy_state
WHEN OLD.org_scope LIKE 'speculate:%'
 AND (NEW.policy_epoch < OLD.policy_epoch OR NEW.freeze_epoch < OLD.freeze_epoch)
BEGIN
    SELECT RAISE(ABORT, 'srx-kernel.db org_policy_state speculate epochs are monotonic');
END;
```

Every write referencing `*_cas_blake3` obeys the strict 3-step commit order: (a) write the scrubbed `BLAKE3` CAS blob first, (b) commit the `srx-kernel.db` row and `cas_pins(digest, owner_kind, owner_id)` inside one SQLite transaction second, and (c) append a `< 4 KiB` RFC 8785 JCS pointer carrying `"schema_ver": 1` to frozen `srx-audit.db` v1 `audit_events.ext_jcs` third.

### 5. Lexicographic `HAVO`, Reversibility-First Prompt Gate, and Deterministic Taste Engine

* **Lexicographic evaluation:** Evaluation compares **Rank 1** hard safety floors first (`0` `P-03` bypasses, `0` probabilistic heuristic overrides of deterministic checks, `0` P0/P1 silent regressions over `30` days / `>= 500` items). Only ties on Rank 1 compare **Rank 2** (median `human_active_review_ms` and `human_prompt_interrupts` per deduplicated verified `task_id`), followed by **Rank 3** (`cost_micro_usd` and token count).
* **Reversibility-first `UncertaintyGate` (`srx-agent`):** Each decision is classified as `Reversible` (formatting, local naming, non-breaking local refactor) or `HardToReverse` (public API, schema or wire change, dependency change, protected root, or any `P-03` action).
  * `Reversible` choices consult `taste_priors` (`< 1 ms` `O(1)` lookup by `(repo_root_hash, decision_key)`). When `accept_count >= 3`, `reject_count == 0`, and `forgotten_ns IS NULL`, the choice applies silently with a `Restore Point`, an `UndoToast`, and a one-line provenance label offering `[Pin as repo rule]` and `[Forget]`.
  * `HardToReverse` choices emit `AskQuestionBatch` capped at `<= 5` bullets tagged by reversibility, plus mandatory `P-03` approvals.
* **Atomic `srxd` updates:** `srxd` updates `taste_priors` inside the same transaction as `taste_diff_events`, `decision_gates`, and `review_dismissed_feedback`. `srx taste show` lists priors, `srx taste reset` increments `reset_epoch` without erasing audit history, and `srx --safe-mode` disables taste defaults, speculative drafts, and probabilistic heuristics immediately.

### 6. Checker Lifecycle (`Lane 0` vs. `Lane 1`), `FutureCostProxyEvaluator`, and `N-1` Bootstrap Guard

* **Scratch Exploration vs. Verified Delivery:** Scratch sessions treat new checkers as advisory. Verified Delivery requires Checkers-First before editing code on bugfixes, regressions, and `is_protected_path` targets.
* **Execution lanes:** `Lane 0` (`< 200 ms`) executes pure-Rust deterministic AST and `srx-lint` rules only (zero Wasm). `Lane 1` executes `srx_eval_v1` linear-memory MVP `.wasm` checkers (zero host or WASI imports) in lazy `L4` `srx-wasm`, filtered by `srx-index` reverse symbol cone (`O(changed_symbols)`).
* **Lifecycle state machine:** `Draft -> Active` requires a `TwoHalvesLivenessReceipt` (one clean control pass plus one planted defect catch). Crossing flake or false-positive thresholds transitions `Active -> Quarantined` automatically, raises `WalkthroughRequired` in the `Review Bundle`, and writes an append-only tombstone in `srx-audit.db` v1 (CAS blob stays pinned via `cas_pins` for one-command restore). `Active/Quarantined -> Retired` requires a human `ApprovalReceipt` enforced by SQLite `CHECK (state <> 'Retired' OR retire_approval_event_id IS NOT NULL)`.
* **Empirical future-cost badges:** `FutureCostProxyEvaluator` (`srx-verify`) reads `scip_edges` fan-out, `gix_reader::scan_range_metrics` and `ai_blame_spans` `30`-day churn and reverts, and `evaluate_ademark` idle RSS and binary deltas. It writes unweighted fields into a scrubbed CAS `EvidenceRef` blob attached to `RFC-A`'s discrete tiers (`AutoVerified`, `StandardReview`, `WalkthroughRequired`), with zero composite numeric score.
* **Self-hosting `N-1` bootstrap verifier (`Checkpoint 0C` and later):** Edits touching `is_protected_path` (`crates/srx-verify`, `crates/srx-policy`, `crates/srx-sandbox`, `srxd`, `Cargo.toml`, `deny.toml`, `.githooks/`) never certify against a verifier built from the dirty worktree. `srx-verify` validates the `SHA-256` digest and Ed25519/SSH signature of an external immutable `N-1` bootstrap verifier binary via `srx-verify::dsse`, runs it to emit `ADEMark` and `cagebench` `Proof Receipt` blobs, forces `WalkthroughRequired`, and lands solely through human SSH-signed promotion on `refinery/verified`.

### 7. Two-Stage Opt-In `Speculative Drafts` (`OQ-2`) and Cedar `SpeculatePlanItem`

* **`PowerSourceProbe` (`srx-sys`):** Adds `is_on_ac_power() -> Option<bool>` (fail-closed: `None` blocks speculation) wired into `srx-dream::rules::IdleResourceGate` alongside `active_foreground_sessions == 0`, idle hysteresis, and RAM headroom.
* **Phase 1A (default upon opt-in):** Read-only base-invariant warm-up (`SCIP` export hash refresh, `cargo check` cache warming, `ReceiptBlobV1` verification) under `ResourcePriority::BackgroundIo (0)`, `<= 2` active compile leases, `<= 12 GiB` aggregate RAM, and `< 50 ms` yield on user input or AC loss.
* **Phase 1B (explicit second opt-in after idle overhead measures `<= 15%`):** Airgapped disposable CoW `worktree_leases` and `ghost_commits` for `OperatorSigned` `plan/` digests only (`$0.00` cloud spend, invisible in `git status` until opened, silent discard on `HEAD` drift).
* **Cedar isolation (`crates/srx-policy/policies/baseline.cedar`):** Add a distinct action `Srx::Action::"SpeculatePlanItem"` that unconditionally forbids `EgressHttp`, `InjectSecret`, `ForcePush`, and writes outside the leased CoW worktree while leaving `inv-3e-plan-dispatch-*` untouched. Any outbound tool call attempted during speculation traps into `shadow_outbox` fail-closed.

### 8. Contention-Gated `symbol_edit_leases` (`OQ-1`)

* Disabled by default at `v0.2.0` launch. `ADR-0040` `Tier 0` (`file_edit_intents` plus `git merge-tree`, `< 100 ms`) and `Tier 1` (`srxd`-brokered `SCIP` export hashes) run first and record leaf-module false-conflict metrics.
* When enabled above the configured contention threshold, `L0` `srxd` brokers leases between `L2` `srx-index` (supplying `symbol_id`, `base_export_blake3`, and `GraphCompleteness`) and `L1` `srx-vcs` (`LocalRefineryQueue`), maintaining zero `L1 -> L2` Cargo edges.
* Any `Partial`, `Truncated`, or `UnsupportedLang` graph result, proc-macro, blanket trait impl, or `Cargo.toml` edit refuses optimistic leasing, displays a `Partial code index` badge, and serializes directly through `Tier 2` `LocalRefineryQueue`. Conflicting leaf edits roll back and retry at most `2` times (`retry_count <= 2`, respecting `P-09`).

## Alternatives Considered

### Alternative A: Single Monolithic 18-Capability RFC and ADR

* **Pros:** Keeps every horizon and cross-repository capability in one document.
* **Cons:** Collides with `ADR-0007`, `ADR-0009`, `ADR-0038`, `ADR-0040`, and `RFC-A`. Risks exhausting primary `u64` `CapFlags` (`14` bits left) and contiguous `rpc_kind` opcodes (`16` untouched slots at `0x0DF0..=0x0DFF`). Stalls `v0.2.0` behind post-`G10` compiler work and `>= 64 GiB` GPU tracks.
* **Reason for Rejection:** Rejected by author: decomposing into one non-normative umbrella map (`design/havo.md`), folding overlaps into live RFCs, and staging net-new work across `RFC-H1` through `RFC-H4` protects `v0.2.0` delivery and wire headroom.

### Alternative B: Scalar `HAVO` Metric and Upfront Questions on All Uncertain Choices

* **Pros:** Uses one headline number and collects explicit human input before every uncertain edit.
* **Cons:** Optimizing one scalar invites Goodhart click-through fatigue on assumption lists (`P-03`), weakens verification rules (`P-04`), and misses regressions that surface after `7` days. Interrupting upfront on easily reversible defaults wastes human attention.
* **Reason for Rejection:** Rejected by author: Lexicographic `HAVO` places hard safety floors (`0` `P-03` bypasses, `0` probabilistic overrides, `0` P0/P1 escapes over `30` days / `>= 500` items) strictly above active review time and cost, and reversibility-first prompting applies reversible defaults silently with `UndoToast` and visible provenance.

### Alternative C: Day-1 `WASI 0.3` Component Model and `Shulni` Effect Rows in Track A

* **Pros:** Expresses guest capability boundaries using WIT components on Day 1.
* **Cons:** Contradicts accepted `ADR-0007`, `ADR-0009`, and `ADR-0040`. Live `crates/srx-wasm/Cargo.toml` omits `wasmtime-wasi` and `component-model` and links `wasmtime` only behind default-off `aot-wasmtime`. Adds build and supply-chain cost before `Shulni` passes `G10`.
* **Reason for Rejection:** Rejected by author: Track A stays on linear-memory `srx_eval_v1` MVP `.wasm` (zero host or WASI imports) plus pure-Rust `srx-ptc` until `Shulni` passes `G10` (`10,000` differential fuzz tests).

### Alternative D: Speculative Pre-Builds Inside `shadow_outbox` or Single-Switch Full Edits (`OQ-2`)

* **Pros:** Reuses an existing `KERNEL_V14` table and exposes one user toggle for speculative builds.
* **Cons:** `shadow_outbox` (`ADR-0038`) traps non-reversible outbound tool calls pre-credential-injection (`mcp_read_only_hint_ignored = 1`), so storing reversible build drafts there floods human approvals or weakens the trap. `baseline.cedar` `inv-3e` forbids non-human `DispatchPlanTask` calls. Enabling full CoW edits immediately risks tripping the `60%` discard stop-loss before idle overhead is measured.
* **Reason for Rejection:** Rejected by author: keep `shadow_outbox` strictly for outbound calls, isolate drafts in `speculative_prebuilds` behind Cedar `SpeculatePlanItem`, and phase opt-in into Phase 1A (read-only warm-up) before Phase 1B (`OperatorSigned` CoW edits once idle overhead `<= 15%`).

### Alternative E: Disk or mmap Shared `kv_prefix_leases` Across CoW Worktrees on `16 GiB` Laptops

* **Pros:** Attempts to avoid re-reading long repository prefixes across parallel local sandboxes.
* **Cons:** Collides with `ADR-0038` in-memory `StickyCredentialPool` cloud routing leases, violates `P-13`'s single exclusive `<= 6.0 GB` Tier B accelerator slot, causes NVMe thrash against concurrent `rustc` builds, and leaks `TrustRank 0` context across worktrees.
* **Reason for Rejection:** Rejected by author: keep `llm_prefix_pins` strictly as `TrustRank >= 1` partitioned routing leases (`read_only = 1`), and defer shared immutable KV forks to off-box `>= 64 GiB` GPU hosts (`RFC-H3`).

### Alternative F: Always-On Symbol-Level OCC in `LocalRefineryQueue` or Deferring `symbol_edit_leases` Out of `KERNEL_V17` (`OQ-1`)

* **Pros:** Always-on OCC maximizes parallel leaf writes; deferring DDL keeps `KERNEL_V17` smaller.
* **Cons:** Direct `L1` `srx-vcs` calls into `L2` `srx-index` violate `ADR-0034` (`0` upward edges). `srx-index::scip` is a 5-language line/brace scanner that falls back to `Partial` on proc-macros and blanket traits. Automatic LLM retries burn `3x` to `10x` tokens (`P-09`). Conversely, omitting `symbol_edit_leases` forces another schema migration if leaf contention appears in `v0.2.0`.
* **Reason for Rejection:** Rejected by author: include `symbol_edit_leases` in `KERNEL_V17` disabled by default, brokered by `L0` `srxd` with zero `L1 -> L2` Cargo edges, restricted to `GraphCompleteness == Exact` leaf modules and max `2` retries.

### Alternative G: Silent Auto-Pruning of High-Flake or High-False-Positive Checkers

* **Pros:** Keeps verification fast without interrupting humans to maintain the checker library.
* **Cons:** Allows faulty or adversarial runs to induce flakes and silently evict active security or invariant checks.
* **Reason for Rejection:** Rejected by author: noisy checkers transition automatically to `Quarantined` with a `WalkthroughRequired` alert and an append-only `srx-audit.db` tombstone, while `Retired` requires a human `ApprovalReceipt` enforced by SQLite `CHECK`.

### Alternative H: Local `srx-onnx` Embedding Taste Classifier or On-Read Event Table Scanning (`OQ-3`)

* **Pros:** Embeddings generalize across phrasing; on-read aggregation avoids one `KERNEL_V17` table.
* **Cons:** Running `srx-onnx` on every interactive prompt puts `L2` ML inference on the `srxd` hot path and threatens `srxd < 50 MiB`. On-read scans over growing event logs slow interactive prompts and complicate per-key `[Forget]` tombstones and `srx taste reset`.
* **Reason for Rejection:** Rejected by author: materialize deterministic `taste_priors` in `KERNEL_V17`, updated inside the same sole-writer `srxd` transaction as raw event tables for `< 1 ms` `O(1)` lookup and auditable reset.

### Alternative I: Composite Numeric Future-Cost Score for Merge Gating

* **Pros:** Compresses blast radius, churn, and resource growth into a single sortable number.
* **Cons:** Re-introduces opaque review-budget scoring rejected in `RFC-A` (`design/review.md`) and invites split-commit gaming around arbitrary score cutoffs.
* **Reason for Rejection:** Rejected by author: `FutureCostProxyEvaluator` emits unweighted physical telemetry badges (`SCIP` fan-out, `ADEMark` RSS and binary deltas, and `30`-day churn and reverts) into `EvidenceRef` alongside `RFC-A`'s discrete tiers.

### Alternative J: In-Tree `srx-mesh` Crate, `vyuha-manifest.yaml`, Hard 4-Item Cut, or Day-1 Wedge Only

* **Pros:** Adds a single named mesh crate, a shared cross-repo manifest, or shrinks planning scope immediately.
* **Cons:** `srx-mesh` violates the `44`-crate cap (`ADR-0034`/`ADR-0040`). `vyuha-manifest.yaml` violates `design/vyuha.md` `NG1`. Dropping the four furthest-horizon capabilities or all `v0.3.0+` horizons breaks Day-1 one-way-door alignment (trajectory envelope fields, policy-epoch revocation anchors, and `shulni`/`mandrh` seams).
* **Reason for Rejection:** Rejected by author: reuse `srx-remote`, `srx-cluster`, and `srx-llm`, record receipts in `features/ledger.yaml` and `srx-audit.db` v1, and retain all `18` capabilities in the umbrella map with staged RFCs and zero-footprint external `Interop` quarantine.

## Non-Functional Requirements

* **Security and Privacy:** Preserve `P-01` through `P-05`. Block `TrustRank 0` from `llm_prefix_pins` and local rules. Scrub every trajectory blob via `LinearSecretMatcher` before writing CAS and wrap per-session blobs with crypto-shredding envelope keys for GDPR erasure. Enforce Cedar `SpeculatePlanItem` confinement, immutable `N-1` bootstrap signature verification, and SQLite-level `CHECK` enforcement for human `ApprovalReceipt` on checker retirement.
* **Performance and Latency:** Keep `srxd` under `50 MiB` idle RSS (freeze new `RFC-H1` additions at `> 45 MiB`) and under `150 ms` cold start. Keep `Lane 0` under `200 ms` (zero Wasm), `taste_priors` lookup under `1 ms` (`O(1)`), speculative yield under `50 ms` on input or AC loss, active compile leases `<= 2`, `8 h` hostile soak RAM `<= 12 GiB`, and CAS LRU quota `<= 2 GiB`.
* **Rollout, Migration, and Rollback:** Run `v16 -> v17` migration behind a CoW `.pre-v17.bak` backup (synced regular-copy fallback on ext4 and Windows, `>= 24 h` hold). Maintain `N-1` and `N-4` peer compatibility through `EXT_TAG_CAP_EXT_V2`. Keep emergency freezes (`0x0DDB`, `0x0BE8`) on `Lane::Control` (`< 5 s` zero-restart halt) and `srx --safe-mode` for instant client bypass. Trigger `H1 -> H2` stop-loss if zero-gradient rules cut `HAVO` by `< 10%`, speculative discard exceeds `60%`, or idle CPU overhead exceeds `15%`.
* **3 AM SRE Observability:** Propagate `EXT_TAG_TRACE_CTX` (`TraceId(16) || SpanId(8)`) across `srx-index`, `srx-wasm`, `srx-dream`, `srx-verify`, and `Mandrh`. Emit `human_active_review_ms`, `human_prompt_interrupts`, `assumptions_overridden`, and `verified_outcomes_merged` on `AdeSpanEvent` and `audit_events.ext_jcs`. Expose read-only counters in `srx diag top` and `srx diag incident <id>`: `speculative_evictions_total`, `ac_power_skips_total`, `shadow_outbox_trapped_total`, `checker_pruned_total`, `kv_prefix_lease_hit_bp`, and `symbol_lease_conflicts_total`.

--------------------------------------------------------------------------------

### Additional Resources

* Architecture baselines: [convergence.md](./convergence.md) (`ADR-0040`), [frontier.md](./frontier.md) (`ADR-0038`), [review.md](./review.md) (`RFC-A`), [reality.md](./reality.md), [vyuha.md](./vyuha.md), and [principles/README.md](../principles/README.md) (`P-01` through `P-15`).
* Live code references: `crates/srx-store/src/ddl.rs` (`KERNEL_V16_DDL`), `crates/srx-proto/src/version.rs`, `crates/srxd/src/rpc_lanes.rs`, `crates/srx-dream/src/rules.rs`, and `crates/srx-policy/policies/baseline.cedar`.

### Future Improvements

* **`RFC-H2` (`v0.3.0+`):** Human-signed `DelegatedPolicyEnvelopeV1` (tighten-only, `Lane::Control` revocation via `org_policy_state`) and proposal-and-ratification workflows for dev/prod loops, company-as-a-compiler, and cross-company A2A contracts.
* **`RFC-H3` (`v0.4.0+`, `>= 64 GiB` GPU):** Off-box nightly per-repo LoRA adapters, probabilistic code world and partial-change value rankers (`SearchUsdCap`), and non-policy-widening agent evolution (`cedar_smt` plus `Zone 0`/`Zone 1` immutability).
* **`RFC-H4` (`shulni/design/`, post-`G10`):** Primary content-addressed semantic graph, proof-carrying `.sn` artifacts, deterministic `.sn`/Git export views, and `WASI 0.3` Component Model emission.
* **External `Interop` quarantine (`DEFERRED.md`):** Out-of-process adapters for compute markets and zero-knowledge settlement (`Mandrh` core keeps `mn-attest` TEE/UKI attestation only) and external ambient spatial XR peer clients (core respects `P-06` §4).

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Minimal micro-kernel isolation grounds keeping `L0` `srxd` lean with lazy workers. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` deny-wins authorization enforces `SpeculatePlanItem` and checker retirement. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` separates trusted control flow from `TrustRank 0` inputs and prefix leases. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Reward-hacking risks motivate `N-1` bootstrap verification and quarantine-first pruning. |
| [`2403.19708v3`](https://arxiv.org/abs/2403.19708v3) | `adopt` | [decoding](../research/decoding.md) | `CachedAttention` grounds `TrustRank >= 1` partitioned `llm_prefix_pins`. |
| [`2512.15374v3`](https://arxiv.org/abs/2512.15374v3) | `validate` | [memory](../research/memory.md) | `SCOPE` guides zero-gradient AST rule capture and deterministic taste priors. |

## Detailed Implementation Plan

### Target Files to Create, Modify, or Delete

All changes stay inside the existing `44` Track A crates with zero upward Cargo edges and zero sibling repository dependencies.

#### Phase 0: `H0` Entry Gate Prerequisites (Complete Before `KERNEL_V17`)

#### 1. `crates/srx-verify/src/review_proof.rs` (`Create`) and `crates/srx-verify/src/lib.rs` (`Modify`)
* **Type / Scope:** `L1` verification library module.
* **Proposed Changes:** Complete `RFC-A` (`design/review.md`) proof-bundle classification, discrete tier assignment (`AutoVerified`, `StandardReview`, `WalkthroughRequired`), and bounded walkthrough generation so `RFC-H1` empirical badges attach to a finished `EvidenceRef` pipeline.

#### 2. `crates/srxd/src/review.rs` (`Modify`) and `crates/srxd/src/rpc_lanes.rs` (`Modify`)
* **Type / Scope:** `L0` daemon RPC handler and lane admission table.
* **Proposed Changes:** Implement handlers for `0x0DD9..=0x0DDB` and `0x0DDD`. Move `CMD_REVIEW_DECIDE` (`0x0DDA`) from `Lane::Review` to `Lane::Serial`, and move `CMD_REVIEW_FREEZE_AUTOCLEAR` (`0x0DDB`) from `Lane::Review` to `Lane::Control` (`4` permits) so saturated review queues cannot block emergency freezes.

#### 3. `crates/srx-verify/src/replay.rs` (`Modify`), `crates/srx-verify/src/replay_tape.rs` (`Delete`), and `crates/srx-verify/src/lib.rs` (`Modify`)
* **Type / Scope:** `L1` deterministic replay tape consolidation.
* **Proposed Changes:** Merge `ReplayLedgerTapeV2` and `ReplayTapeV2` into one canonical scrubbed CAS envelope carrying `TrustRank`, `WorkspaceTrustDecision`, `env_canon_sha256`, `parent_turn_id`, pre-injection `LinearSecretMatcher` scrub status, and per-session crypto-shredding envelope key IDs. Remove `replay_tape.rs` and re-export the unified API from `lib.rs`.

#### 4. `crates/srx-sandbox/src/provider.rs` (`Modify`)
* **Type / Scope:** `L1` sandbox provider discovery.
* **Proposed Changes:** Wire `MandrhRpcSandbox` so `probe_capabilities()` reports `Tier1MicroVm` accurately without returning `PlatformMismatch` on advertised platforms.

#### 5. `adr/0038-frontier.md` (`Modify`), `adr/README.md` (`Modify`), and `features/ledger.yaml` (`Modify`)
* **Type / Scope:** Architecture decision record and receipt ledger.
* **Proposed Changes:** Record signed `CUJ 1` `ADEMark` and `cagebench` Track B confinement receipts and promote `ADR-0038` from `Proposed` to `Accepted` once all `9` `Tier 1` tests pass.

#### Phase 1: `RFC-H1` Core Implementation (`v0.2.0`)

#### 6. `crates/srx-proto/src/havo.rs` (`Create`), `crates/srx-proto/src/version.rs` (`Modify`), and `crates/srx-proto/src/lib.rs` (`Modify`)
* **Type / Scope:** `L0` `#![no_std]`-compatible wire protocol DTOs and opcode registry.
* **Proposed Changes:** Define `#[serde(deny_unknown_fields)]` `*V1` DTOs (`HavoSummaryV1`, `TastePriorV1`, `AssumptionDecisionV1`, `CheckerStatsV1`, `SpeculateStatusV1`, `SymbolLeaseStatusV1`), `MAX_*` decode caps, and `as_str()`/`parse_str()` helpers matching SQLite `CHECK` labels. Register UTF-8 tokens (`"havo_v1"`, `"checker_lib_v1"`, `"speculate_v1"`, `"symbol_occ_v1"`) in `EXT_TAG_CAP_EXT_V2 = 0x0009` and allocate `0x0BE0..=0x0BE9` in `DREAM_START` (`0` primary `CapFlags` bits).

#### 7. `crates/srx-sys/src/hardware.rs` (`Modify`) and `crates/srx-sys/src/lib.rs` (`Modify`)
* **Type / Scope:** `L0` cross-platform OS hardware probe.
* **Proposed Changes:** Add `PowerSourceProbe` trait with macOS, Linux, and Windows AC-power probes (`is_on_ac_power() -> Option<bool>`). Return `None` when unknown so callers fail closed and block speculation.

#### 8. `crates/srx-policy/policies/baseline.cedar` (`Modify`), `crates/srx-policy/src/engine.rs` (`Modify`), and `crates/srx-policy/src/local_rules.rs` (`Modify`)
* **Type / Scope:** `L0` Cedar authorization policy and rule gates.
* **Proposed Changes:** Add `Srx::Action::"SpeculatePlanItem"` forbidding `EgressHttp`, `InjectSecret`, `ForcePush`, and writes outside the leased CoW worktree while leaving `inv-3e-plan-dispatch-*` untouched. Require human `ApprovalReceipt` for checker retirement and reject `TrustRank 0` on `llm_prefix_pins`.

#### 9. `crates/srx-store/src/ddl.rs` (`Modify`), `crates/srx-store/src/kernel_db.rs` (`Modify`), and `crates/srx-store/src/audit_db.rs` (`Modify`)
* **Type / Scope:** `L0` SQLite persistence and audit chain adapters.
* **Proposed Changes:** Advance `KERNEL_SCHEMA_VERSION` from `16` (`85` tables) to `17` (`91` `STRICT` tables) with CoW `.pre-v17.bak` backup (and synced regular-copy fallback on ext4 and Windows, `>= 24 h` hold). Add `havo_attention_rollups`, `taste_priors`, `assumption_approvals`, `checker_library_stats`, `speculative_prebuilds`, `symbol_edit_leases`, six additive `llm_prefix_pins` columns, and `trg_org_policy_state_speculate_monotonic`. Enforce sole-writer transactional `taste_priors` updates and `cas_pins` registration. Keep `srx-audit.db` frozen at `user_version = 1` and allowlist `havo_v1` and `checker_tombstone_v1` keys inside `normalize_ext_jcs`.

#### 10. `crates/srx-verify/src/future_cost.rs` (`Create`), `crates/srx-verify/src/bootstrap.rs` (`Create`), `crates/srx-verify/src/lanes.rs` (`Modify`), and `crates/srx-verify/src/lib.rs` (`Modify`)
* **Type / Scope:** `L1` verification engine extensions.
* **Proposed Changes:** Implement `FutureCostProxyEvaluator` emitting unweighted `SCIP` fan-out, `ADEMark` RSS and binary deltas, and `30`-day churn and revert counts into scrubbed `EvidenceRef` CAS blobs. Add external immutable `N-1` bootstrap verifier execution with `dsse` and `SHA-256` validation for `is_protected_path` edits (`WalkthroughRequired`). Enforce Scratch Exploration (advisory) vs. Verified Delivery (Checkers-First) and keep `Lane 0` (`< 200 ms`) pure-Rust AST only with zero Wasm.

#### 11. `crates/srx-agent/src/decision.rs` (`Modify`) and `crates/srx-agent/src/prompt.rs` (`Modify`)
* **Type / Scope:** `L1` agent prompt gating and reversibility classifier.
* **Proposed Changes:** Implement reversibility-first `UncertaintyGate`. Apply `Reversible` choices silently when `taste_priors` meets thresholds (`accept_count >= 3`, `reject_count == 0`, `forgotten_ns IS NULL`) with a `Restore Point`, `UndoToast`, and one-line provenance (`[Pin as repo rule]`, `[Forget]`). Emit `AskQuestionBatch` (`<= 5` bullets tagged by reversibility) for `HardToReverse` choices plus mandatory `P-03` approvals. Bypass taste priors under `--safe-mode`.

#### 12. `crates/srx-dream/src/rules.rs` (`Modify`), `crates/srx-dream/src/worker.rs` (`Modify`), and `crates/srx-dream/src/main.rs` (`Modify`)
* **Type / Scope:** `L2` lazy background worker for speculation and checker lifecycle.
* **Proposed Changes:** Wire `PowerSourceProbe` into `IdleResourceGate`. Implement Phase 1A read-only base-invariant warm-up and Phase 1B gated airgapped `SpeculatePlanItem` CoW pre-builds under `ResourcePriority::BackgroundIo (0)` (`<= 2` compile leases, `$0.00` cloud spend, `< 50 ms` input/AC yield, invisible in `git status`, silent discard on `HEAD` drift). Automate `Active -> Quarantined` checker transitions and replace the `--self-test`-only binary entry with supervised worker IPC.

#### 13. `crates/srx-index/src/scip.rs` (`Modify`) and `crates/srx-vcs/src/refinery.rs` (`Modify`)
* **Type / Scope:** `L2` symbol index and `L1` merge queue (zero `L1 -> L2` Cargo edge).
* **Proposed Changes:** Expose reverse symbol-cone queries and `GraphCompleteness` metadata from `srx-index` for `srxd` IPC brokering. Persist `LocalRefineryQueue` leaf-module contention counters and accept `srxd`-issued `symbol_edit_leases` (`retry_count <= 2`, serializing `Partial`, macro, trait, and `Cargo.toml` edits immediately).

#### 14. `crates/srx-wasm/src/eval_v1.rs` (`Modify`)
* **Type / Scope:** `L4` linear-memory MVP `.wasm` checker host.
* **Proposed Changes:** Record per-checker elapsed `ms` and deterministic exit class for `checker_library_stats` while keeping zero host or WASI imports (`WASI 0.3` remains deferred post-`G10`).

#### 15. `crates/srxd/src/havo.rs` (`Create`), `crates/srxd/src/rpc_lanes.rs` (`Modify`), `crates/srxd/src/server.rs` (`Modify`), and `crates/srxd/src/lib.rs` (`Modify`)
* **Type / Scope:** `L0` daemon orchestration, IPC routing, and emergency freeze control.
* **Proposed Changes:** Implement handlers for `0x0BE0..=0x0BE9`, route read RPCs and `CMD_SPECULATE_FREEZE` (`0x0BE8`) onto `Lane::Control` (`4` permits), route mutating RPCs onto `Lane::Serial`, broker `symbol_edit_leases` between `srx-index` and `srx-vcs`, enforce `< 5 s` zero-restart `org_policy_state` freezes, and write append-only `srx-audit.db` tombstones on checker quarantine and retirement.

#### 16. `crates/srx-telemetry/src/otlp.rs` (`Modify`) and `crates/srx-telemetry/src/ring.rs` (`Modify`)
* **Type / Scope:** `L4` observability and trace propagation.
* **Proposed Changes:** Emit `human_active_review_ms`, `human_prompt_interrupts`, `assumptions_overridden`, and `verified_outcomes_merged` alongside the six SRE counters (`speculative_evictions_total`, `ac_power_skips_total`, `shadow_outbox_trapped_total`, `checker_pruned_total`, `kv_prefix_lease_hit_bp`, `symbol_lease_conflicts_total`) with `EXT_TAG_TRACE_CTX` propagated across workers and `Mandrh`.

#### 17. `crates/srx/src/main.rs` (`Modify`), `crates/srx/src/havo.rs` (`Create`), `crates/srx/src/review.rs` (`Modify`), `crates/srx/src/diag.rs` (`Modify`), and `crates/srx-kit/src/controls.rs` (`Modify`)
* **Type / Scope:** `L1` CLI commands and `L2` renderer-agnostic UI view models.
* **Proposed Changes:** Add global `--safe-mode`, `srx taste show|reset`, unweighted future-cost badges and one-line provenance actions (`[Pin as repo rule]`, `[Forget]`, `Partial code index` badge) in `srx review`, SRE counters in `srx diag top` and `srx diag incident <id>`, and Two-Vocabulary labels (`Deterministic Check` vs. `Probabilistic Heuristic`) in `srx-kit`.

#### 18. `crates/srx-store/tests/kernel_v17.rs` (`Create`), `crates/srxd/tests/havo_rpc_e2e.rs` (`Create`), and `crates/srx-verify/tests/h1_bootstrap_and_cost.rs` (`Create`)
* **Type / Scope:** Tier 1 integration and contract test suites.
* **Proposed Changes:** Verify `v16 -> v17` migration with CoW and regular-copy backup/rollback, SQLite `CHECK` invariants (human `ApprovalReceipt` on `Retired`, `TrustRank >= 1` on `llm_prefix_pins`, `operator_sig_verified = 1` on `PlanItemCow`), `cas_pins` survival across orphan GC, `EXT_TAG_CAP_EXT_V2` `N-1`/`N-4` negotiation, `Lane::Control` freeze preemption under saturated `Lane::Review`, `PowerSourceProbe` fail-closed AC blocking, `shadow_outbox` isolation, immutable `N-1` bootstrap signature rejection on tampered binaries, and `Lane 0 < 200 ms` zero-Wasm timing.

#### 19. `design/attention.md` (`Create`; keep `design/havo.md` reserved for the non-normative umbrella pointer), `design/README.md` (`Modify`), `adr/0041-attention.md` (`Create`), `adr/README.md` (`Modify`), `features/ledger.yaml` (`Modify`), and `design/landscape.md` (`Modify`)
* **Type / Scope:** Documentation, ADR index, receipt ledger, and ASD-STE100 Technical Name registry.
* **Proposed Changes:** Register the finalized design doc, ADR, `RFC-H1` receipts, and declared Technical Names in Section 20 of `design/landscape.md`, then run `cargo xtask docs sync`.

### Verification Plan

* **Compilation, Lint, License, and Layer Gates:**
  * `cargo fmt --all -- --check`
  * `cargo clippy --workspace --all-targets -- -D warnings`
  * `cargo deny check`
  * `cargo xtask arch check --strict` (`44` crates, `0` upward edges, `0` sibling dependencies)
  * `cargo xtask validate --all` (`K-INV-15` intact, `SRX_MOBILE_ABI_VERSION = 1`)
  * `cargo xtask docs check && cargo xtask version check && cargo xtask flow agents check`
* **Unit and Integration Tests:**
  * `cargo test -p srx-store --test kernel_v17 --test schema_freeze`
  * `cargo test -p srxd --test havo_rpc_e2e --test handshake_caps`
  * `cargo test -p srx-verify --test h1_bootstrap_and_cost`
  * `cargo test --workspace`
* **Benchmarks, Receipts, and Soak Gates (`H0 -> H1` and `H1 -> H2`):**
  * `cargo xtask bench cuj1`: `srxd < 50 MiB` idle RSS (freeze new additions at `> 45 MiB`), `< 150 ms` cold start, `0` leaked CoW worktrees post-`SIGKILL`, `cagebench` Track B `24/24` probes, `0` canary leaks.
  * `8 h` hostile soak: `>= 10/12` DAG tasks merged, `<= 12 GiB` aggregate RAM, `<= 2` active compile leases.
  * Trajectory and replay gate: `>= 500` clean `Trusted` (`TrustRank >= 3`) scrubbed trajectories from self-hosting (`0` secret leaks, `0` `cas_pins` GC misses, `100%` `AuditStore::export_verified`), and `>= 25` passing offline `/branch` deterministic replays.
  * Paired A/B and stop-loss gate: `>= 15%` median reduction in `human_active_review_ms` and `human_prompt_interrupts` per deduplicated verified `task_id` (`0` `P-03` bypasses, `0` probabilistic overrides, `0` P0/P1 escapes over `30` days / `>= 500` items), `kv_prefix_leases` hit rate `>= 85%`, speculative discard rate `<= 60%`, and idle CPU overhead `<= 15%`.

--------------------------------------------------------------------------------

<!-- Provenance: Indicates initial structural drafting via EGM. -->

*Drafted with EGM*
