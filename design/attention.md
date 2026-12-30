# Sharbh Lexicographic HAVO, Checker Lifecycle, and Future-Cost Badges (`RFC-H1`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** `2026-12-30`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Sharbh Concept](./sharbh.md) | [Convergence](./convergence.md) | [Frontier Architecture](./frontier.md) | [Reality-to-Proof ADE](./reality.md) | [Review Units](./review.md) | [Five-Layer Architecture](./rings.md) | [Core Principles](../principles/README.md) | [Feature Wishlist](../features/wishlist.md) | [ADR-0007](../adr/0007-sandbox.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0028](../adr/0028-testing.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0038](../adr/0038-frontier.md) | [ADR-0040](../adr/0040-convergence.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This document defines **`RFC-H1`**, the first Track A `v0.2.0` RFC. Implementation starts after the three open `H0` prerequisites close.

`RFC-H1` delivers three cohesive Track A pillars that reduce active human review effort without weaker security, hardware limits, or checks:

1. **Lexicographic `HAVO` (Human Attention per Verified Outcome), reversibility-first prompt gate, and deterministic taste priors:** Record active attention metrics, apply reversible defaults with provenance, and ask upfront only for hard-to-reverse decisions and mandatory `P-03` approvals.
2. **Checker lifecycle metrics and quarantine-first rules:** Separate Scratch Exploration from Verified Delivery. Keep `Lane 0` (`< 200 ms`) pure-Rust AST checks only. Run `srx_eval_v1` linear-memory MVP `.wasm` checkers in `Lane 1`. Quarantine noisy checkers with `srx-audit.db` tombstones. Require a human `ApprovalReceipt` to retire an active checker.
3. **Unweighted future-cost badges:** Emit unweighted runtime and repository metrics (`SCIP` fan-out, `ADEMark` idle RSS delta, and `30`-day churn and revert counts) into `RFC-A` `EvidenceRef` blobs for `Review Bundle` triage.

**Scope boundaries:** `RFC-H1` targets `KERNEL_V19_DDL`, strictly after `RFC-B` (`KERNEL_V17_DDL`) and `RFC-C1` (`KERNEL_V18_DDL`) in [reality.md](./reality.md). Three earlier ideas stay outside `RFC-H1`. First, `N-1` self-host bootstrap verification moves to a standalone `Checkpoint 0C` security RFC/ADR. Second, `Speculative Drafts` (`speculative_prebuilds`, `SpeculatePlanItem`) defer to `RFC-H1B` after `srx-dream` becomes a supervised worker daemon. Third, `symbol_edit_leases` and the `llm_prefix_pins` additions are removed (only `Tier 0/1` contention counters remain).

**Strategic framework scope:** Repo-wide SWOT, STRIDE, TCO, JTBD, FMEA, and GTM analyses live in [sharbh.md](./sharbh.md) and [reality.md](./reality.md). `RFC-H1` specifies only delta architecture, contracts, risks, and implementation steps.

### Key Terms and Acronyms

| Term | Definition |
| :--- | :--- |
| `HAVO` | Human Attention per Verified Outcome. Lexicographic metric placing safety floors above active review time and cost. |
| `TrustRank` | Five-level origin trust score (`0..=4`) defined in [principles/README.md](../principles/README.md). Ranks `0` and `1` cannot mutate `taste_priors`. |
| `Checkpoint 0C` | Self-hosting security gate where Sharbh changes touch protected Track A crates and require external verification. |
| `ADEMark` | Deterministic benchmark harness in `crates/srx-verify/src/bench.rs` measuring startup, idle RSS, and task metrics. |
| `cagebench` | Track B sandbox confinement suite proving isolation probes and canary-leak bounds. |
| `SCIP` | Source Code Intelligence Protocol index inside `crates/srx-index/src/scip.rs` providing symbol references and completeness status. |
| `DSSE` | Dead Simple Signing Envelope verified by `ed25519_dalek` in `crates/srx-verify/src/dsse.rs`. |
| `CAS` | Content-addressed blob store keyed by `BLAKE3` digest and pinned via `cas_pins`. |

All workspace invariants remain intact:

* Principles `P-01` through `P-15` in [principles/README.md](../principles/README.md) remain unchanged.
* Track A stays at `44` pure-Rust crates (`L0` to `L4`, zero upward Cargo edges).
* `srxd` (`L0`) stays under `50 MiB` idle RSS and under `150 ms` cold start on `16 GiB` laptops.
* `srx-audit.db` stays frozen at `user_version = 1` with `64 KiB` DB cap on `audit_events.ext_jcs` (`< 4 KiB` `RFC-H1` convention) and `4 KiB` hard cap on `verify_receipts.ext_jcs`.
* `RFC-H1` adds four `STRICT` tables in `KERNEL_V19_DDL` (`havo_attention_rollups`, `taste_priors`, `assumption_approvals`, `checker_library_stats`) and uses zero primary `u64` `CapFlags` bits.
* Default user surfaces keep the six plain-English primitives (`Restore Point`, `Task`, `Session`, `Permission Scope`, `Proof Receipt`, `Review Bundle`), separate `Deterministic Check` from `Probabilistic Heuristic`, and ship `srx --safe-mode`.

## The Problem

Three operational gaps prevent Sharbh from safe review-load reduction as parallel tasks grow:

1. **Unmeasured active review effort and inverted prompts:**
   Current `compute_receipts.human_wait_ms` records calendar wait time (which covers overnight pauses), not active review duration. Upfront prompts on reversible choices waste attention. One scalar attention number invites unsafe approval habits (`P-03`) and weaker checks (`P-04`).

2. **Unmeasured checker health and binary exploration friction:**
   Without per-checker run, catch, false-positive, and flake counts, large checker suites slow edit loops or turn noisy. Strict Checkers-First rules before scratch prototypes slow exploration, while skipped checks on protected paths leak defects. Silent auto-deletion lets faulty runs evict real checks.

3. **Absent maintenance visibility during review:**
   In `Review Bundle` triage, developers see pass or fail results and diff size. They lack unweighted indicators of blast radius, idle RSS delta, and recent churn or reverts.

## Goals

* **Lexicographic `HAVO` improvement with hard safety floors:** Cut median `human_active_review_ms` and `human_prompt_interrupts` per logical verified `task_id` by `>= 15%` in paired A/B tests on held-out issues. Hold `0` `P-03` consent bypasses, `0` probabilistic heuristic overrides of deterministic checks, and `0` P0/P1 silent regressions over a `30`-day / `>= 500`-item cohort soak.
* **Metric bands and halt trigger:** Treat `>= 15%` median reduction as target pass, `10%–14.9%` as hold and investigate, and `< 10%` as halt for rule-based taste automation.
* **Bounded check latency:** Keep `Lane 0` under `200 ms` with pure-Rust AST and `srx-lint` rules only. Run `srx_eval_v1` linear-memory MVP `.wasm` checkers in `Lane 1` with symbol-cone selection (`O(changed_symbols)`).
* **Deterministic taste safety:** Enforce canonical `decision_key` capture, `TrustRank >= 2` write checks, `[UndoToast]` rejection feedback, and `reset_epoch` isolation without audit history deletion.
* **Laptop resource limits:** Keep `srxd` under `50 MiB` idle RSS (freeze new `RFC-H1` additions at `> 45 MiB`). Keep `8 h` hostile soak RAM `<= 12 GiB` (`>= 10/12` DAG tasks merged, `<= 2` active compile leases). Keep emergency freezes on `Lane::Control` under `5 s` without restart.
* **Surface parity and safe recovery:** Show unweighted badges, `[Pin as repo rule]`, `[Forget]`, and `Partial code index` across CLI and `Web 0 B JS` (`/review`), and ship `srx --safe-mode` to disable taste defaults and probabilistic heuristics immediately.

## Non-Goals

* Move `N-1` self-host bootstrap verification out of `RFC-H1` to a standalone `Checkpoint 0C` security RFC/ADR.
* Defer `Speculative Drafts` (`speculative_prebuilds`, `SpeculatePlanItem`, `PowerSourceProbe` gate) until `srx-dream` ships as a supervised worker daemon (`RFC-H1B`).
* Omit `symbol_edit_leases`, `0x0BE9`, `"symbol_occ_v1"`, the six `llm_prefix_pins` columns, and the `kv_prefix_leases >= 85%` gate.
* Defer `WASI 0.3` Component Model and `Shulni` effect rows on Track A (post-`G10` per [ADR-0007](../adr/0007-sandbox.md), [ADR-0009](../adr/0009-shulini.md), and [ADR-0040](../adr/0040-convergence.md)).
* Defer `DelegatedPolicyEnvelopeV1`, autonomous dev/prod loops, and cross-company A2A negotiation to `RFC-H2`.
* Defer nightly per-repo LoRA adapters, code world models, and agent populations to `RFC-H3` (`v0.4.0+`, `>= 64 GiB` GPU).
* Keep Git/POSIX as Track A source of truth; defer a primary semantic graph to `RFC-H4` (`shulni` post-`G10`).
* Exclude compute markets, zero-knowledge settlement, crypto wallets, and XR canvases from Sharbh core (see Section 5 `Anti-Features Developers Reject` of [features/wishlist.md](../features/wishlist.md)).
* Keep `crates/srx-verify/src/replay_tape.rs` intact (`ADR-0040` and `ADR-0038` replay formats remain separate per [review.md](./review.md)).
* Omit binary-size deltas from `FutureCostBadgesV1` until `AdemarkSample::binary_size_bytes` lands. Omit composite numeric scores, new Track A crates, and primary `u64` `CapFlags` bits.

## Open Questions

None. The 5-stage Goldfish review narrowed `RFC-H1` to three cohesive pillars on `KERNEL_V19_DDL`. Deferred items sit in `## Future Improvements`.

## Critical User Journeys (CUJs)

### H1-CUJ-1: Reversibility-First Prompt Gate and Taste Provenance

* **Given:** A developer starts a `Task` in a trusted repo with `taste_priors` rows created through `CMD_TASTE_EVENT_RECORD` (`TrustRank >= 2`).
* **When:** The agent meets one `Reversible` format choice and one `HardToReverse` public API or protected-path choice.
* **Then:** The agent applies the `Reversible` choice silently when `accept_count >= 3`, `reject_count == 0`, and `forgotten_ns IS NULL`. It attaches a `Restore Point`, an `UndoToast`, and provenance actions `[Pin as repo rule]` and `[Forget]`. A click on `[UndoToast]` increments `reject_count`. The agent sends `AskQuestionBatch` (at most `5` bullets tagged by reversibility) for the `HardToReverse` choice and shows mandatory `P-03` approvals separately. `srx taste show` lists active priors, `srx taste reset` zeros counts and increments `reset_epoch`, and `srx --safe-mode` disables taste defaults immediately.

### H1-CUJ-2: Scratch Exploration, Verified Delivery, and Checker Quarantine

* **Given:** A developer runs a `Session` (`sessions.agent_mode = 'Explore'`) or a `Task` (`'Build'`, `'Plan'`, or `'General'`). Both `Lane 0` AST checks and `Lane 1` `.wasm` checkers are registered.
* **When:** Edits run and one `Lane 1` checker meets quarantine thresholds (`runs >= 20` in `14` days, and `flakes / runs >= 0.10` or `false_positives / runs >= 0.20`).
* **Then:** Scratch Exploration treats new checkers as advisory. Verified Delivery requires Checkers-First before edits on bugfixes, regressions, and `is_review_protected_path` targets. `Lane 0` finishes in `< 200 ms` with zero Wasm. `Lane 1` runs symbol-cone checkers (or crate/full active suite when `GraphCompleteness != Exact`). The noisy checker moves automatically to `Quarantined`, triggers `WalkthroughRequired`, and appends a tombstone in `srx-audit.db::tombstones`. Retirement to `Retired` requires a human `ApprovalReceipt` verified in `srx-audit.db`.

### H1-CUJ-3: Unweighted Future-Cost Badges in `Review Bundle`

* **Given:** A `Task` completes verification with `srx-index` available and `ADEMark` baseline metrics stored for the target branch.
* **When:** The developer opens the `Review Bundle` via `srx review` or `Web 0 B JS` (`GET /review`).
* **Then:** Both surfaces show unweighted runtime and repository metrics from a scrubbed `EvidenceRef` CAS blob. Metrics cover `SCIP` reverse fan-out, `ADEMark` idle RSS delta, and `30`-day churn and revert counts beside the `RFC-A` tier. When `GraphCompleteness != Exact`, the UI displays a `Partial code index` badge. No composite numeric score gates merges.

## Technical Plan (Architecture)

### 1. Runtime Topology and `L0`–`L4` Layer Isolation

Arrows below show **runtime IPC and storage flow**, not Cargo dependencies. Track A stays at `44` crates with zero upward Cargo edges (`L1` `srx-verify` never imports `L2` `srx-index` or `L4` `srx-wasm`). `srxd` never holds the `kernel_db` mutex across worker IPC, and every worker timeout fails closed.

```mermaid
flowchart TD
    AGENT["L1 srx-agent: UncertaintyGate and Explore or Build mode"]
    VERIFY["L1 srx-verify: Lane 0 AST and FutureCostProxyEvaluator"]
    VCS["L1 srx-vcs: gix_reader churn and Tier 0/1 conflict counters"]
    INDEX["L2 srx-index: SCIP reverse reachability and GraphCompleteness"]
    WASM["L4 srx-wasm: Lazy Lane 1 EvalV1TimedOutcome runner"]
    WEB["L2 srx-web and L1 srx CLI: Review Bundle and taste controls"]
    SRXD["L0 srxd: Sole DB writer, IPC assembler, Lane Review and Serial"]
    KERNEL["L0 srx-kernel.db: KERNEL_V19_DDL (4 new STRICT tables)"]
    CAS["BLAKE3 CAS: scrubbed blobs plus cas_pins"]
    AUDIT["Frozen srx-audit.db v1: tombstones and HavoExtV1 pointers"]

    AGENT --> SRXD
    VERIFY --> SRXD
    VCS --> SRXD
    INDEX --> SRXD
    WASM --> SRXD
    WEB --> SRXD
    SRXD -- "1. write blob" --> CAS
    SRXD -- "2. txn and cas_pins" --> KERNEL
    SRXD -- "3. append pointer" --> AUDIT
```

### 2. `H0` Entry Gate Prerequisites (3 Open Items)

These prerequisites already exist on `origin/main` and need no re-implementation:

* Review and schema: `crates/srx-verify/src/review_proof.rs` (`563` LOC), `crates/srxd/src/review.rs` (`1,335` LOC, `0x0DD9..=0x0DDB`, `0x0DDD`), `crates/srxd/src/rpc_lanes.rs` (`0x0DDB => Lane::Control`, `0x0DDA => Lane::Serial`), `KERNEL_V16_DDL` (`85` tables), and `srx-audit.db::tombstones`.
* Hardware, policy, and index: `crates/srx-sandbox/src/provider.rs` (omits `Tier1MicroVm` without a driver), `crates/srx-sys/src/hardware.rs` (`RawPowerState`), `crates/srx-policy/src/local_rules.rs` (`TwoHalvesLivenessReceipt`), and `crates/srx-index/src/scip.rs` (`ReverseQueryLimits`, `query_reverse_protected_reachability_in_graph`, `map_index_completeness_to_proto`).
* Surfaces: `crates/srx-web/src/review.rs` (`316` LOC), `crates/srx/src/review.rs`, and `crates/srx/src/diag.rs`.

`KERNEL_V19_DDL` implementation waits for these three open `H0` items:

1. **Publish baseline receipts:** Record signed `CUJ 1` `ADEMark` (`srxd < 50 MiB` idle RSS, `< 150 ms` cold start, `0` leaked CoW worktrees post-`SIGKILL`). Record `cagebench` Track B receipts (`24/24` probes, `0` canary leaks, `<= 2%` benign abort).
2. **Promote `ADR-0038`:** Move [adr/0038-frontier.md](../adr/0038-frontier.md) from `Proposed` to `Accepted` after all `9` `Tier 1` tests pass.
3. **Decide `MandrhRpcSandbox` dispatch wiring:** Finalize dispatch wiring in `crates/srxd/src/mandrh_rpc.rs` so advertised capabilities match live daemon behavior.

### 3. Wire Contract (`crates/srx-proto/src/version.rs` and `crates/srxd/src/rpc_lanes.rs`)

Zero primary `u64` `CapFlags` bits are spent (`50` of `64` bits are in use). Peers negotiate two UTF-8 tokens inside `EXT_TAG_CAP_EXT_V2 = 0x0009`:

* `"havo_v1"`
* `"checker_lib_v1"`

`RFC-H1` allocates nine opcodes in the unused `DREAM_START` band (`0x0BE0..=0x0BE8`), so `0x0BE9..=0x0BFF` stay free. All routine read RPCs run on `Lane::Review` (`2` permits) so polling never starves `Lane::Control` (`4` permits for `CMD_PING`, `CMD_SHUTDOWN`, and `0x0DDB`). All write RPCs run on `Lane::Serial`.

| Opcode | Constant | Admission Lane | `SocketPlane` | Purpose |
| :--- | :--- | :--- | :--- | :--- |
| `0x0BE0` | `CMD_HAVO_SUMMARY_GET` | `Lane::Review` | `Client \| Admin` | Read `HAVO` rollups and safety-floor status |
| `0x0BE1` | `CMD_HAVO_SAMPLE_REPORT` | `Lane::Serial` | `Client \| Admin` | Report `human_active_review_ms`, `human_prompt_interrupts`, or escape incident link |
| `0x0BE2` | `CMD_TASTE_PRIOR_LIST` | `Lane::Review` | `Client \| Admin` | Read active `taste_priors` rows for `srx taste show` |
| `0x0BE3` | `CMD_TASTE_EVENT_RECORD` | `Lane::Serial` | `Client \| Admin \| Worker` (`TrustRank >= 2`) | Atomically record taste event and update `taste_priors` |
| `0x0BE4` | `CMD_TASTE_PRIOR_MUTATE` | `Lane::Serial` | `Client \| Admin` | Pin rule, set `[Forget]`, or run `srx taste reset` |
| `0x0BE5` | `CMD_ASSUMPTION_LIST` | `Lane::Review` | `Client \| Admin` | List `assumption_approvals` rows for a task |
| `0x0BE6` | `CMD_ASSUMPTION_DECIDE` | `Lane::Serial` | `Client \| Admin` | Record disposition on an assumption |
| `0x0BE7` | `CMD_CHECKER_STATS_LIST` | `Lane::Review` | `Client \| Admin` | Read `checker_library_stats` health and quarantine status |
| `0x0BE8` | `CMD_CHECKER_LIFECYCLE_DECIDE` | `Lane::Serial` | `Client \| Admin` | Promote, quarantine, restore, or retire checker |

**Downgrade rules (`N-1` / `N-4`):** Peers without `"havo_v1"` omit `HAVO` badges, skip `taste_priors` silent defaults, and prompt explicitly on `HardToReverse` items. Peers without `"checker_lib_v1"` skip quarantine UI actions and fail closed to `WalkthroughRequired` on unknown checker states.

**DTO contracts (`crates/srx-proto/src/havo.rs`, `#![no_std]`-compatible, `#[serde(deny_unknown_fields)]`):**

| DTO | Key Fields | Bounds / Constants |
| :--- | :--- | :--- |
| `HavoSummaryReq` / `HavoSummaryResp` | `repo_id`, `window_days`, `median_active_review_ms`, `unmeasured_web_count`, `median_interrupts`, `policy_approvals_shown`, `p0_p1_escapes` | `MAX_REPO_ID_BYTES = 128`, `window_days <= 90` |
| `HavoSampleReportReq` / `HavoSampleReportResp` | `task_id`, `change_id`, `session_id`, `review_id`, `active_review_ms`, `surface_measured`, `prompt_interrupts`, `policy_approvals_shown`, `escape_incident_id` | `active_review_ms <= 86_400_000`, `prompt_interrupts <= 100` |
| `TastePriorListReq` / `TastePriorListResp` | `repo_root_hash`, `include_forgotten`, `limit`, `items: Vec<TastePriorV1>` | `MAX_TASTE_LIST = 128`, `MAX_DECISION_KEY_BYTES = 128` |
| `TasteEventRecordReq` / `TasteEventRecordResp` | `repo_root_hash`, `decision_key`, `reversibility`, `outcome` (`Accept` \| `Reject` \| `UndoToast`), `trust_rank`, `source_event_id` | Rejects `trust_rank < 2`; ASCII `[a-z0-9:_-]` |
| `TastePriorMutateReq` / `TastePriorMutateResp` | `repo_root_hash`, `action` (`PinRule` \| `Forget` \| `ResetAll`), `decision_key`, `pinned_rule_id` | `MAX_RULE_ID_BYTES = 96` |
| `AssumptionListReq` / `AssumptionListResp` | `task_id`, `items: Vec<AssumptionItemV1>` | `MAX_ASSUMPTIONS_PER_TASK = 32` |
| `AssumptionDecideReq` / `AssumptionDecideResp` | `approval_id`, `disposition` (`Approved` \| `Overridden` \| `AutoAppliedReversible`), `provenance_key` | `MAX_PROVENANCE_KEY_BYTES = 128` |
| `CheckerStatsListReq` / `CheckerStatsListResp` | `state_filter`, `limit`, `items: Vec<CheckerStatsV1>` | `MAX_CHECKER_LIST = 256`, `MAX_CHECKER_ID_BYTES = 96` |
| `CheckerLifecycleDecideReq` / `CheckerLifecycleDecideResp` | `checker_id`, `target_state`, `liveness_receipt_cas`, `retire_approval_event_id` | `Active` needs receipt CAS; `Retired` needs audit ID |
| `FutureCostInputV1` / `FutureCostBadgesV1` | `reverse_fan_out`, `graph_completeness`, `idle_rss_delta_kib`, `churn_30d`, `reverts_30d` | No binary-size field; no composite score |

### 4. Storage Contract (`KERNEL_V19_DDL` in `crates/srx-store/src/ddl.rs`)

Live `srx-kernel.db` sits at `KERNEL_V16_USER_VERSION = 16` (`85` `STRICT` tables). [reality.md](./reality.md) reserves `KERNEL_V17_DDL` for `RFC-B` and `KERNEL_V18_DDL` for `RFC-C1`. `RFC-H1` targets `KERNEL_V19_USER_VERSION = 19` and adds exactly four `STRICT` tables. All `*_ns` columns store Unix epoch nanoseconds.

```sql
-- 1. Raw HAVO facts (UNIQUE deduplicates retries per pair; rollups aggregate by task_id and RFC-A symbol-cone union)
CREATE TABLE havo_attention_rollups (
    rollup_id BLOB PRIMARY KEY CHECK (length(rollup_id) = 16),
    task_id BLOB NOT NULL CHECK (length(task_id) = 16),
    change_id BLOB NOT NULL CHECK (length(change_id) = 16),
    session_id BLOB NOT NULL CHECK (length(session_id) = 16),
    review_id BLOB NULL CHECK (review_id IS NULL OR length(review_id) = 16),
    repo_id TEXT NOT NULL CHECK (length(repo_id) <= 128),
    obligation_kind TEXT NOT NULL CHECK (length(obligation_kind) <= 64),
    tier TEXT NOT NULL CHECK (tier IN ('AutoVerified','StandardReview','WalkthroughRequired')),
    human_active_review_ms INTEGER NOT NULL DEFAULT 0 CHECK (human_active_review_ms >= 0),
    surface_measured INTEGER NOT NULL DEFAULT 1 CHECK (surface_measured IN (0, 1)),
    human_wait_ms INTEGER NOT NULL DEFAULT 0 CHECK (human_wait_ms >= 0),
    human_prompt_interrupts INTEGER NOT NULL DEFAULT 0 CHECK (human_prompt_interrupts >= 0),
    policy_approvals_shown INTEGER NOT NULL DEFAULT 0 CHECK (policy_approvals_shown >= 0),
    assumptions_shown INTEGER NOT NULL DEFAULT 0 CHECK (assumptions_shown >= 0),
    assumptions_overridden INTEGER NOT NULL DEFAULT 0 CHECK (assumptions_overridden >= 0),
    override_kind TEXT NULL CHECK (override_kind IS NULL OR override_kind IN ('ReversibleUndo','HardToReverseOverride','PolicyReject','SafeModeBypass')),
    cost_micro_usd INTEGER NOT NULL DEFAULT 0 CHECK (cost_micro_usd >= 0),
    verified_outcome_digest BLOB NULL CHECK (verified_outcome_digest IS NULL OR length(verified_outcome_digest) = 32),
    p0_p1_escape INTEGER NOT NULL DEFAULT 0 CHECK (p0_p1_escape IN (0, 1)),
    escape_incident_id BLOB NULL CHECK (escape_incident_id IS NULL OR length(escape_incident_id) = 16),
    audit_event_id BLOB NULL CHECK (audit_event_id IS NULL OR length(audit_event_id) = 16),
    created_ns INTEGER NOT NULL,
    updated_ns INTEGER NOT NULL,
    UNIQUE (task_id, change_id)
) STRICT;

-- 2. Materialized deterministic taste priors (updated atomically via CMD_TASTE_EVENT_RECORD)
CREATE TABLE taste_priors (
    repo_root_hash BLOB NOT NULL CHECK (length(repo_root_hash) = 32),
    decision_key TEXT NOT NULL CHECK (length(decision_key) <= 128),
    reversibility TEXT NOT NULL CHECK (reversibility IN ('Reversible','HardToReverse')),
    accept_count INTEGER NOT NULL DEFAULT 0 CHECK (accept_count >= 0),
    reject_count INTEGER NOT NULL DEFAULT 0 CHECK (reject_count >= 0),
    pinned_rule_id TEXT NULL CHECK (pinned_rule_id IS NULL OR length(pinned_rule_id) <= 96),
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
    provenance_key TEXT NULL CHECK (provenance_key IS NULL OR length(provenance_key) <= 128),
    audit_event_id BLOB NULL CHECK (audit_event_id IS NULL OR length(audit_event_id) = 16),
    updated_ns INTEGER NOT NULL,
    UNIQUE (task_id, assumption_hash)
) STRICT;

-- 4. Checker lifecycle stats (Active needs liveness receipt; Retired needs verified audit ID)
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
    window_start_ns INTEGER NOT NULL,
    last_caught_ns INTEGER NULL,
    liveness_receipt_cas BLOB NULL CHECK (liveness_receipt_cas IS NULL OR length(liveness_receipt_cas) = 32),
    retire_approval_event_id BLOB NULL CHECK (retire_approval_event_id IS NULL OR length(retire_approval_event_id) = 16),
    updated_ns INTEGER NOT NULL,
    CHECK (state <> 'Active' OR liveness_receipt_cas IS NOT NULL),
    CHECK (state <> 'Retired' OR retire_approval_event_id IS NOT NULL)
) STRICT;
```

**Three-step CAS commit order:** Every write with `*_cas_blake3` runs three direct `srxd` steps. First, write the scrubbed `BLAKE3` blob to CAS. Second, commit the `srx-kernel.db` row and `cas_pins` entry inside one SQLite transaction. Third, append a typed `HavoExtV1` (`"srx_havo_v1"`, `< 4 KiB` convention inside `audit_events.ext_jcs`'s `64 KiB` DB cap) pointer to frozen `srx-audit.db` v1. `verify_receipts.ext_jcs` keeps its `4 KiB` cap. Checker quarantine and retirement records write directly to `srx-audit.db::tombstones`.

### 5. Lexicographic `HAVO`, Reversibility-First Gate, and Taste Capture Rules

* **Operational metric definitions:**
  * `human_active_review_ms`: focused interactive session duration with a `30 s` idle cutoff on CLI, TUI, and Desktop. On `Web 0 B JS` (`script-src 'none'`), rows set `surface_measured = 0` and are excluded from median focus rollups.
  * `human_prompt_interrupts`: `1` per `AskQuestionBatch`. Mandatory `P-03` approvals increment `policy_approvals_shown` separately. `UndoToast` does not increment `human_prompt_interrupts`.
* **Lexicographic evaluation:** Rank 1 compares hard safety floors (`0` `P-03` bypasses, `0` probabilistic overrides of deterministic checks, `0` P0/P1 escapes across `30` days / `>= 500` items). Ties on Rank 1 compare Rank 2 (median `human_active_review_ms` and `human_prompt_interrupts` per logical `task_id` plus `RFC-A` symbol-cone union), then Rank 3 (`cost_micro_usd`).
* **Escape backfill:** `record_review_escape_incident` (or `escape_incident_id` on `CMD_HAVO_SAMPLE_REPORT`) sets `p0_p1_escape = 1` on linked rows.
* **Canonical `decision_key` and capture path:** Legacy `taste_diff_events`, `decision_gates`, and `review_dismissed_feedback` lack `repo_root_hash`, `decision_key`, and `reversibility`. `RFC-H1` leaves those tables intact and routes new taste signals through `CMD_TASTE_EVENT_RECORD`. Keys follow `"<category>:<normalized_slug>"` with ASCII `[a-z0-9:_-]`, length `<= 128` bytes. `srxd` rejects `TrustRank 0` and `TrustRank 1` writes (`TrustRank >= 2` required).
* **Deterministic static reversibility classifier (`crates/srx-agent/src/decision.rs`):** Maps known format, comment, and private-local refactor categories to `Reversible`. Maps public API, schema, wire, dependency, policy, and any `is_review_protected_path` hit to `HardToReverse`. Unknown categories fail closed to `HardToReverse`.
* **Prompt gate and reset semantics:** `Reversible` decisions look up `taste_priors` (`< 1 ms` `O(1)` by `(repo_root_hash, decision_key)`). Silent default application requires `accept_count >= 3`, `reject_count == 0`, and `forgotten_ns IS NULL`. It attaches a `Restore Point`, `UndoToast` (a click calls `CMD_TASTE_EVENT_RECORD` with `UndoToast` to increment `reject_count`), and provenance actions `[Pin as repo rule]` and `[Forget]`. `srx taste reset` zeros `accept_count` and `reject_count` and increments `reset_epoch`. It preserves `srx-audit.db` history. `srx --safe-mode` disables taste defaults and probabilistic heuristics on every call.

### 6. Checker Lifecycle (`Lane 0` vs. `Lane 1`) and Unweighted Future-Cost Badges

* **Mode split:** Scratch Exploration maps to `sessions.agent_mode = 'Explore'` and treats new checkers as advisory. Verified Delivery maps to `'Build'`, `'Plan'`, or `'General'` and enforces Checkers-First before edits on bugfixes, regressions, and `is_review_protected_path` targets.
* **Execution lanes:** `Lane 0` (`< 200 ms`) runs pure-Rust AST and `srx-lint` rules with zero Wasm. `Lane 1` runs `srx_eval_v1` linear-memory MVP `.wasm` checkers (zero host or WASI imports) in lazy `L4` `srx-wasm`. `crates/srx-wasm/src/eval_v1.rs` keeps `EvalV1Outcome` unchanged (`#[serde(deny_unknown_fields)]`) and adds peer struct `EvalV1TimedOutcome` plus `EvalExitClass`.
* **Cone fallback rule:** `Lane 1` filters checkers via `srx-index::scip::query_reverse_protected_reachability_in_graph` and `ReverseQueryLimits` (`DEFAULT_REVERSE_MAX_DEPTH = 16`, `DEFAULT_REVERSE_MAX_NODES = 4_096`, `DEFAULT_REVERSE_TIMEOUT_MS = 500`). When `GraphCompleteness != Exact`, `srxd` widens `Lane 1` selection to the crate or full active suite and displays `Partial code index`.
* **Metric definitions and quarantine defaults:**
  * `flake`: non-identical `EvalExitClass` across identical `(input_digest, checker_cas)`.
  * `false_positive`: human override recorded on that checker result in `Review Bundle`.
  * `catch`: defect blocked before merge.
  * Defaults: `min_runs = 20` inside a `14`-day window. Auto-quarantine triggers when `flakes / runs >= 0.10` or `false_positives / runs >= 0.20`.
* **State transitions:** Reuse `srx-policy::local_rules::TwoHalvesLivenessReceipt` for `Draft -> Active`. SQLite enforces `CHECK (state <> 'Active' OR liveness_receipt_cas IS NOT NULL)`. `Active -> Quarantined` writes to `srx-audit.db::tombstones`, keeps CAS blobs pinned, and forces `WalkthroughRequired` on every covered scope. `Active`/`Quarantined -> Retired` requires `srxd` to verify `retire_approval_event_id` exists in `srx-audit.db` before commit and writes a retirement tombstone.
* **Unweighted future-cost badges:** `L0` `srxd` collects inputs via IPC from `srx-index` (`reverse_fan_out`, `graph_completeness`), `srx-vcs::gix_reader` / `ai_blame_spans` (`churn_30d`, `reverts_30d`), and `srx-verify::bench::AdemarkSample` (`idle_rss_delta_kib`). `srxd` passes `FutureCostInputV1` to `L1` `FutureCostProxyEvaluator` (`crates/srx-verify/src/future_cost.rs`), which outputs `FutureCostBadgesV1` into a scrubbed CAS `EvidenceRef` blob. Binary-size deltas are absent until `AdemarkSample::binary_size_bytes` lands.

## Alternatives Considered

### Alternative A: One Monolithic 18-Capability RFC

* **Pros:** Keeps every roadmap horizon inside one document.
* **Cons:** Collides with [ADR-0007](../adr/0007-sandbox.md), [ADR-0009](../adr/0009-shulini.md), [ADR-0038](../adr/0038-frontier.md), [ADR-0040](../adr/0040-convergence.md), and `RFC-A`. Risks depletion of `CapFlags` (`14` bits left) and contiguous opcodes.
* **Decision:** Rejected. Decompose net-new work across `RFC-H1`, `RFC-H1B`, `Checkpoint 0C` RFC, `RFC-H2`, `RFC-H3`, and `RFC-H4`. Keep a planned umbrella map separate (not yet created).

### Alternative B: Bundle `N-1` Bootstrap Verification and `Speculative Drafts` in `RFC-H1`

* **Pros:** Delivers self-host checks and idle warm-up in one migration.
* **Cons:** Mutable `crates/srx-verify` breaks the dirty-worktree threat model and conflates `ed25519_dalek` DSSE with OpenSSH `SSHSIG`. `srx-dream/src/main.rs` lacks a supervised daemon RPC loop, and Cedar `forbid` rules on one action miss side effects under `base-permit-safe-defaults`.
* **Decision:** Rejected. Split `N-1` bootstrap to a standalone `Checkpoint 0C` security RFC/ADR and defer `Speculative Drafts` to `RFC-H1B`.

### Alternative C: Scalar `HAVO` Metric and Upfront Prompts on All Choices

* **Pros:** Tracks one number and asks before every uncertain edit.
* **Cons:** One scalar invites weak checks (`P-04`) and careless approvals (`P-03`). Upfront prompts on reversible defaults waste human attention.
* **Decision:** Rejected. Use lexicographic `HAVO` with hard safety floors above active review time and cost.

### Alternative D: Day-1 `WASI 0.3` Component Model and `Shulni` Effect Rows

* **Pros:** Declares guest capability walls with WIT components immediately.
* **Cons:** Contradicts accepted [ADR-0007](../adr/0007-sandbox.md), [ADR-0009](../adr/0009-shulini.md), and [ADR-0040](../adr/0040-convergence.md) before `Shulni` passes `G10`.
* **Decision:** Rejected. Keep `srx_eval_v1` linear-memory MVP `.wasm` with zero host or WASI imports.

### Alternative E: Shared Disk or mmap KV Caches on `16 GiB` Laptops

* **Pros:** Attempts to reuse long repository prefixes across parallel sandboxes.
* **Cons:** Conflicts with `ADR-0038` in-memory `StickyCredentialPool` leases and `P-13`'s `<= 6.0 GiB` Tier B accelerator slot, thrashes NVMe during `rustc` builds, and risks `TrustRank 0` leaks.
* **Decision:** Rejected. Drop the six `llm_prefix_pins` columns from `RFC-H1` and defer shared KV forks to off-box `>= 64 GiB` GPU hosts (`RFC-H3`).

### Alternative F: Always-On Symbol-Level OCC (`symbol_edit_leases`) in `KERNEL_V19_DDL`

* **Pros:** Targets finer parallel writes inside leaf modules.
* **Cons:** Direct `L1 -> L2` calls break [ADR-0034](../adr/0034-rings.md). `srx-index::scip` falls back to `Partial` on macros and blanket traits. Automatic retries waste tokens and break `P-09`. [frontier.md](./frontier.md) rejects lock managers before contention data proves the need.
* **Decision:** Rejected. Delete `symbol_edit_leases` from `RFC-H1` and retain only `tier01_leaf_conflicts_total` counters.

### Alternative G: Silent Auto-Deletion of Noisy Checkers

* **Pros:** Removes noisy checks without human maintenance steps.
* **Cons:** Faulty or hostile runs can induce flakes and silently remove real invariant checks.
* **Decision:** Rejected. Transition noisy checkers to `Quarantined` with `WalkthroughRequired` and require a verified human `ApprovalReceipt` for `Retired`.

### Alternative H: On-Path `srx-onnx` Taste Classifier or Full Log Scans

* **Pros:** Embeddings generalize phrasing variants; on-read scans drop one SQLite table.
* **Cons:** On-path `srx-onnx` puts `L2` ML inference on the `srxd` hot path and threatens `< 50 MiB` RSS. Log scans slow prompts and complicate `[Forget]` and `reset_epoch`.
* **Decision:** Rejected. Materialize deterministic `taste_priors` via sole-writer `CMD_TASTE_EVENT_RECORD` transactions.

### Alternative I: Composite Numeric Future-Cost Score

* **Pros:** Compresses multiple maintenance signals into one sortable integer.
* **Cons:** Re-introduces opaque score-based gates rejected in [review.md](./review.md) and invites commit-split games.
* **Decision:** Rejected. Emit unweighted runtime and repository metrics alongside `RFC-A` discrete tiers.

### Alternative J: Routine Read RPCs on `Lane::Control`

* **Pros:** Avoids selection of a separate lane for `HAVO` list queries.
* **Cons:** `CONTROL_LANE_PERMITS = 4` shares capacity with `CMD_PING`, `CMD_SHUTDOWN`, and emergency freeze `0x0DDB`. Read polling can starve emergency freezes.
* **Decision:** Rejected. Route all `RFC-H1` reads to `Lane::Review` and all mutations to `Lane::Serial`.

## Risks & Limits

| Risk or Limit | Trigger / Exposure | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| Adversarial flake injection | Untrusted runs induce `>= 10%` `Lane 1` flakes | Could silence real checks if auto-deleted | Quarantine keeps CAS pinned, writes `tombstones`, and forces `WalkthroughRequired`. |
| Taste-prior poisoning | Prompt injection or `TrustRank 0/1` input emits fake accepts | Silent bad defaults on reversible actions | `CMD_TASTE_EVENT_RECORD` rejects `TrustRank < 2`; unknown/protected keys stay `HardToReverse`; `[UndoToast]` and `--safe-mode` recover fast. |
| `Web 0 B JS` focus-time gap | `script-src 'none'` prevents idle-cutoff JS timers | Missing `human_active_review_ms` on web reviews | Mark `surface_measured = 0` and exclude web rows from median focus rollups. |
| `Lane::Review` contention | Heavy `HAVO`/checker polling shares `2` permits with `RFC-A` reads | Slower review UI loads | Bound `MAX_*` page sizes and keep `Lane::Control` strictly for emergency freezes and health probes. |
| Unbounded table growth | Long-lived repos accumulate rollups and forgotten priors | Larger `srx-kernel.db` footprint | Retain bounded `90`-day hot query windows and archive aged `havo_attention_rollups` via existing retention policy. |
| `KERNEL_V19_DDL` migration rollback | Disk full, symlink attack, or crash during schema bump | Corrupt or unreadable kernel DB | Take `.pre-v19.bak` via CoW clone or `sync_all()` non-symlink regular-copy fallback; hold `>= 24 h`. |

## Non-Functional Requirements

* **Security and Privacy:** Keep `P-01` through `P-05`. Block `TrustRank 0` and `TrustRank 1` from `CMD_TASTE_EVENT_RECORD`. Scrub CAS blobs via `LinearSecretMatcher` before write. Enforce `SocketPlane` rules (`Worker` denied on all RPCs except `0x0BE3` with `TrustRank >= 2`), `srx-audit.db` verification of `retire_approval_event_id`, and `CHECK` constraints on `Active` and `Retired`.
* **Performance and Latency:** Keep `srxd` `< 50 MiB` idle RSS (freeze new `RFC-H1` additions at `> 45 MiB`) and `< 150 ms` cold start. Keep `Lane 0 < 200 ms` (zero Wasm), `taste_priors` lookup `< 1 ms` (`O(1)`), `8 h` hostile soak RAM `<= 12 GiB`, `<= 2` active compile leases, and CAS LRU quota `<= 2 GiB`.
* **Rollout, Migration, and Rollback:** Migrate strictly `v18 -> v19` after `RFC-B` (`v17`) and `RFC-C1` (`v18`) land. Take `.pre-v19.bak` before DDL (`>= 24 h` hold). Maintain `N-1` and `N-4` skew compatibility through `EXT_TAG_CAP_EXT_V2`. Keep `0x0DDB` on `Lane::Control` (`< 5 s` halt) and `srx --safe-mode` on clients. Halt taste automation if paired A/B reduction is `< 10%` (`10%–14.9%` holds for investigation; `>= 15%` passes).
* **Observability and Diagnostics:** Propagate `EXT_TAG_TRACE_CTX` (`TraceId(16) || SpanId(8)`) across `srx-index`, `srx-wasm`, `srx-verify`, and `srxd`. Emit `human_active_review_ms`, `human_prompt_interrupts`, `policy_approvals_shown`, `assumptions_overridden`, and `verified_outcomes_merged` inside `AdeSpanEvent.attrs` keys (`SpanBucket` keeps all `9` variants unchanged) and `HavoExtV1`. Expose counters in `srx diag top` and `srx diag incident <id>`: `checker_quarantined_total`, `checker_retired_total`, and `tier01_leaf_conflicts_total`.

---

## Additional Resources

* Design baselines: [convergence.md](./convergence.md) (`ADR-0040`), [frontier.md](./frontier.md) (`ADR-0038`), [review.md](./review.md) (`RFC-A`), [reality.md](./reality.md), [vyuha.md](./vyuha.md), [principles/README.md](../principles/README.md), and [features/wishlist.md](../features/wishlist.md).
* Live code references: `crates/srx-store/src/ddl.rs`, `crates/srx-store/src/kernel_db.rs`, `crates/srx-store/src/audit_db.rs`, `crates/srx-kernel/src/audit.rs`, `crates/srx-proto/src/version.rs`, `crates/srxd/src/rpc_lanes.rs`, `crates/srx-policy/src/paths.rs`, `crates/srx-policy/src/local_rules.rs`, `crates/srx-policy/src/engine.rs`, `crates/srx-index/src/scip.rs`, and `crates/srx-wasm/src/eval_v1.rs`.

## Future Improvements

* **`Checkpoint 0C` bootstrap security RFC/ADR:** Specify an external immutable `N-1` launcher outside candidate worktrees. Bind it to `is_review_protected_path` (`crates/srx-policy/src/paths.rs`) with `ed25519_dalek` DSSE signatures only.
* **`RFC-H1B` (`Speculative Drafts`, after `srx-dream` becomes a supervised worker daemon):** Gate Cedar `forbid` rules on `context.speculative` across all side-effect actions (`baseline.cedar` ends with `base-permit-safe-defaults`). Declare actions in `crates/srx-policy/schema/srx.cedarschema`, require `deny_network = true` sandbox rules, isolate `CARGO_TARGET_DIR`, and reuse `srx_sys::hardware::RawPowerState`. Add schema fields `started_on_ac_power`, `yield_reason`, `oid_algo`, and `worktree_lease_id IS NOT NULL` (plus fence token, TTL, and reaper if `symbol_edit_leases` reopens).
* **`AdemarkSample::binary_size_bytes`:** Extend `crates/srx-verify/src/bench.rs` to add binary-size deltas to `FutureCostBadgesV1`.
* **`RFC-H2` (`v0.3.0+`):** Human-signed `DelegatedPolicyEnvelopeV1` (tighten-only, `Lane::Control` revocation) and ratification workflows for dev/prod loops and cross-company A2A contracts.
* **`RFC-H3` (`v0.4.0+`, `>= 64 GiB` GPU):** Off-box nightly LoRA adapters, code world models, partial-change rankers, and agent evolution that does not widen policy.
* **`RFC-H4` (`shulni/design/`, post-`G10`):** Primary content-addressed semantic graph, proof-carrying `.sn` artifacts, and `WASI 0.3` Component Model output.
* **Excluded / quarantined concepts ([features/wishlist.md](../features/wishlist.md) §5):** Compute markets, zero-knowledge settlement, and ambient XR clients stay outside Sharbh core (`Anti-Features Developers Reject`).

## Research Evidence Base

*Relation labels:* `adopt` = use the published mechanism directly; `threat` = mitigate the documented failure mode; `validate` = align design thresholds with published empirical evidence.

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Micro-kernel isolation keeps `L0` `srxd` lean with lazy workers. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` deny-wins policy governs checker retirement and permissions. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` separates trusted control flow from `TrustRank 0` inputs. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Reward-hacking risks motivate quarantine-first checker lifecycle rules. |
| [`2512.15374v3`](https://arxiv.org/abs/2512.15374v3) | `validate` | [memory](../research/memory.md) | `SCOPE` guides zero-gradient AST rule capture and deterministic taste priors. |

## Detailed Implementation Plan

All changes stay inside the `44` Track A crates with zero upward Cargo edges and zero sibling repository dependencies. Exact crate layers match `tools/srx-xtask/src/arch.rs`.

### Phase 0: Open `H0` Prerequisites (Complete Before `KERNEL_V19_DDL`)

#### 1. `adr/0038-frontier.md` (`Modify`), `adr/README.md` (`Modify`), and `features/ledger.yaml` (`Modify`)
* **Type / Scope:** Governance and baseline receipt records.
* **Proposed Changes:** Record signed `CUJ 1` `ADEMark` and `cagebench` Track B receipts and promote `ADR-0038` from `Proposed` to `Accepted` after all `9` `Tier 1` tests pass. Update `features/ledger.yaml` `items[]` entries (`status`, `sharbh_spec`, `summary`, `decision_note`) for the accepted `RFC-H1` items.

#### 2. `crates/srxd/src/mandrh_rpc.rs` (`Modify`)
* **Type / Scope:** `L0` daemon sandbox dispatch wiring.
* **Proposed Changes:** Confirm `MandrhRpcSandbox` dispatch wiring matches `crates/srx-sandbox/src/provider.rs` (`L0`), which already omits `Tier1MicroVm` when no driver is present.

### Phase 1A: Storage `v19`, Wire, Policy, `srxd` Core, and `UncertaintyGate`

#### 3. `crates/srx-proto/src/havo.rs` (`Create`), `crates/srx-proto/src/version.rs` (`Modify`), and `crates/srx-proto/src/lib.rs` (`Modify`)
* **Type / Scope:** `L0` `#![no_std]`-compatible DTOs and opcode registry.
* **Proposed Changes:** Add the `#[serde(deny_unknown_fields)]` `*Req`/`*Resp`/`*V1` structs, `FutureCostInputV1`, `FutureCostBadgesV1`, `MAX_*` decode caps, and `as_str()`/`parse_str()` helpers that match SQLite `CHECK` labels. Register `"havo_v1"` and `"checker_lib_v1"` in `EXT_TAG_CAP_EXT_V2 = 0x0009`. Allocate `0x0BE0..=0x0BE8` in `DREAM_START` (`0` primary `CapFlags` bits).

#### 4. `crates/srx-kernel/src/audit.rs` (`Modify`) and `crates/srx-kernel/src/lib.rs` (`Modify`)
* **Type / Scope:** `L0` typed audit extension schema.
* **Proposed Changes:** Define `HavoExtV1` keyed by `"srx_havo_v1"` (`schema_ver = 1`, bounded fields) to match `ReviewProofExtV1`, `FinOpsExtV1`, and `AssuranceExtV1`.

#### 5. `crates/srx-policy/src/engine.rs` (`Modify`) and `crates/srx-policy/src/local_rules.rs` (`Modify`)
* **Type / Scope:** `L0` policy context and local rule checks.
* **Proposed Changes:** Add sidecar `HavoPolicyContext` in `engine.rs` (`srx.cedarschema` stays on `ValidationMode::Strict`). Reuse `TwoHalvesLivenessReceipt` and quarantine helpers in `local_rules.rs`. Reject `TrustRank 0` and `TrustRank 1` taste writes.

#### 6. `crates/srx-store/src/ddl.rs` (`Modify`), `crates/srx-store/src/kernel_db.rs` (`Modify`), `crates/srx-store/src/audit_db.rs` (`Modify`), and `crates/srx-store/src/lib.rs` (`Modify`)
* **Type / Scope:** `L0` SQLite persistence and audit adapters.
* **Proposed Changes:** Advance `KERNEL_SCHEMA_VERSION` from `v18` (after `RFC-B` `v17` and `RFC-C1` `v18`) to `KERNEL_V19_USER_VERSION = 19` with the four `STRICT` tables above. Extend `try_cow_clone_pre_ddl_backup` for `.pre-v19.bak` with `sync_all()` plus a regular non-symlink copy fallback (`>= 24 h` hold). Export `v19` constants from `lib.rs`. Wire `HavoExtV1` validation inside `normalize_ext_jcs` (`audit_events.ext_jcs` `64 KiB` DB cap, `< 4 KiB` `RFC-H1` convention; `verify_receipts.ext_jcs` stays `4 KiB`). Write checker quarantine and retirement records to `srx-audit.db::tombstones`.

#### 7. `crates/srx-agent/src/decision.rs` (`Modify`) and `crates/srx-agent/src/prompt.rs` (`Modify`)
* **Type / Scope:** `L1` agent prompt gate and reversibility classifier.
* **Proposed Changes:** Add `UncertaintyGate` trait, deterministic static classifier (fails closed to `HardToReverse` on unknown categories or `is_review_protected_path` hits), `UndoToast`, `AskQuestionBatch` (`<= 5` bullets), and `--safe-mode` propagation. Map Scratch Exploration to `sessions.agent_mode = 'Explore'` and Verified Delivery to `'Build'`, `'Plan'`, or `'General'`.

#### 8. `crates/srxd/src/havo.rs` (`Create`), `crates/srxd/src/rpc_lanes.rs` (`Modify`), `crates/srxd/src/server.rs` (`Modify`), and `crates/srxd/src/lib.rs` (`Modify`)
* **Type / Scope:** `L0` daemon orchestration and IPC admission.
* **Proposed Changes:** Implement handlers for `0x0BE0..=0x0BE8`. Route reads (`0x0BE0`, `0x0BE2`, `0x0BE5`, `0x0BE7`) to `Lane::Review` and mutations (`0x0BE1`, `0x0BE3`, `0x0BE4`, `0x0BE6`, `0x0BE8`) to `Lane::Serial`. Enforce `SocketPlane` checks (`Worker` denied except `0x0BE3` with `TrustRank >= 2`), atomic `taste_priors` updates, `record_review_escape_incident`, and `srx-audit.db` verification of `retire_approval_event_id`.

### Phase 1B: Checker Lifecycle, Future-Cost Badges, Surfaces, Telemetry, and Tests

#### 9. `crates/srx-wasm/src/eval_v1.rs` (`Modify`)
* **Type / Scope:** `L4` linear-memory MVP `.wasm` checker host.
* **Proposed Changes:** Keep `EvalV1Outcome` unchanged (`#[serde(deny_unknown_fields)]`). Add peer struct `EvalV1TimedOutcome` and `EvalExitClass` enum to report duration and exit class with zero host or WASI imports.

#### 10. `crates/srx-verify/src/future_cost.rs` (`Create`), `crates/srx-verify/src/lanes.rs` (`Modify`), and `crates/srx-verify/src/lib.rs` (`Modify`)
* **Type / Scope:** `L1` verification helpers.
* **Proposed Changes:** Implement `FutureCostProxyEvaluator`. It accepts `FutureCostInputV1` from `srxd` and returns `FutureCostBadgesV1` for scrubbed `EvidenceRef` CAS blobs (zero `srx-index` or `srx-vcs` deps, zero binary-size field). Enforce Scratch Exploration vs. Verified Delivery Checkers-First rules and keep `Lane 0 < 200 ms` pure-Rust AST only.

#### 11. `crates/srx-index/src/scip.rs` (`Modify`) and `crates/srx-vcs/src/refinery.rs` (`Modify`)
* **Type / Scope:** `L2` symbol index and `L1` merge queue (zero `L1 -> L2` Cargo edge).
* **Proposed Changes:** Reuse `ReverseQueryLimits` (`16`, `4_096`, `500 ms`), `query_reverse_protected_reachability_in_graph`, and `map_index_completeness_to_proto` to supply `srxd` IPC inputs and widen `Lane 1` selection when `GraphCompleteness != Exact`. Emit `tier01_leaf_conflicts_total` counters from `srx-vcs`.

#### 12. `crates/srx-telemetry/src/otlp.rs` (`Modify`) and `crates/srx-telemetry/src/ring.rs` (`Modify`)
* **Type / Scope:** `L3` observability and trace propagation.
* **Proposed Changes:** Leave 9-variant `SpanBucket` unchanged. Emit `human_active_review_ms`, `human_prompt_interrupts`, `policy_approvals_shown`, `assumptions_overridden`, and `verified_outcomes_merged` via `AdeSpanEvent.attrs` keys with `EXT_TAG_TRACE_CTX`. Export `checker_quarantined_total`, `checker_retired_total`, and `tier01_leaf_conflicts_total`.

#### 13. `crates/srx/src/main.rs` (`Modify`), `crates/srx/src/havo.rs` (`Create`), `crates/srx/src/review.rs` (`Modify`), `crates/srx/src/diag.rs` (`Modify`), `crates/srx-kit/src/controls.rs` (`Modify`), and `crates/srx-web/src/review.rs` (`Modify`)
* **Type / Scope:** `L1` CLI (`srx`), `L1` renderer-agnostic UI view models (`srx-kit`), and `L2` `Web 0 B JS` review surface (`srx-web`).
* **Proposed Changes:** Add global `--safe-mode` and `srx taste show|reset`. Extend `srx/src/review.rs` and `srx/src/diag.rs` (`RFC-A` commands already present) with unweighted badges, `[Pin as repo rule]`, `[Forget]`, `Partial code index`, and new diagnostic counters. Add form-POST, CSRF, and `DOCUMENT_CSP` HTML output in `crates/srx-web/src/review.rs` for `Web 0 B JS` parity. Keep Two-Vocabulary labels in `srx-kit`.

#### 14. Test Suites (`Create` / `Modify`)
* **Files:**
  * `crates/srx-store/tests/kernel_v19.rs` (`Create`)
  * `crates/srx-store/tests/schema_freeze.rs` (`Modify`)
  * `crates/srx-store/tests/kernel_v16.rs` (`Modify` — keep historical `v15 -> v16` fixture valid)
  * `crates/srxd/tests/havo_rpc_e2e.rs` (`Create`)
  * `crates/srx-verify/tests/h1_future_cost.rs` (`Create`)
  * `crates/srx-agent/tests/uncertainty_gate.rs` (`Create`)
  * `crates/srx-policy/tests/havo_policy.rs` (`Create`)
  * `crates/srx-wasm/tests/eval_v1_timed.rs` (`Create`)
  * `crates/srx-web/tests/review_web_e2e.rs` (`Modify`)
* **Coverage:** Test `v18 -> v19` migration, `.pre-v19.bak` CoW and regular-copy fallback, `CHECK` constraints (`Active` receipt, `Retired` audit ID, `override_kind`), `cas_pins` GC survival, `taste_priors` edge cases (`accept_count` `2` vs. `3`, `reject_count` `1`, `forgotten_ns`, `reset_epoch`, `[UndoToast]`, `TrustRank 0`/`1`), `--safe-mode`, `SocketPlane` denial for `Worker` except `0x0BE3`, `EXT_TAG_CAP_EXT_V2` `N-1`/`N-4` downgrade, `Lane::Review` vs. `Lane::Control` freeze headroom, `EvalV1TimedOutcome`, `FutureCostBadgesV1`, `TwoHalvesLivenessReceipt`, `GraphCompleteness != Exact` cone expansion, and `srx-web` CSRF/CSP HTML output.

#### 15. `design/attention.md` (`Modify`), `design/README.md` (`Modify`), `adr/0041-attention.md` (`Create` — unassigned on `origin/main`), `adr/README.md` (`Modify`), and `design/landscape.md` (`Modify`)
* **Type / Scope:** Documentation, ADR index, and ASD-STE100 Technical Name registry.
* **Proposed Changes:** Keep `design/attention.md` aligned to landed code, create `adr/0041-attention.md`, register declared Technical Names in Section 20 of `design/landscape.md`, and run `cargo xtask docs sync`.

### Verification Plan

* **Compilation, Lint, License, and Layer Gates:**
  * `cargo fmt --all -- --check`
  * `cargo clippy --workspace --all-targets -- -D warnings`
  * `cargo deny check`
  * `cargo xtask arch check --strict` (`44` crates, `0` upward edges, `0` sibling dependencies)
  * `cargo xtask validate --all` (`K-INV-15` intact, `SRX_MOBILE_ABI_VERSION = 1`)
  * `cargo xtask docs check && cargo xtask research check && cargo xtask version check && cargo xtask flow agents check`
* **Unit and Integration Tests:**
  * `cargo test -p srx-store --test kernel_v19 --test kernel_v16 --test schema_freeze`
  * `cargo test -p srxd --test havo_rpc_e2e --test handshake_caps`
  * `cargo test -p srx-verify --test h1_future_cost`
  * `cargo test -p srx-agent --test uncertainty_gate`
  * `cargo test -p srx-policy --test havo_policy`
  * `cargo test -p srx-wasm --test eval_v1_timed`
  * `cargo test -p srx-web --test review_web_e2e`
  * `cargo test --workspace`
* **Benchmarks and Cohort Gates:**
  * `cargo xtask bench cuj1` (runs unchanged as a regression gate). Require `srxd < 50 MiB` idle RSS (freeze new `RFC-H1` additions at `> 45 MiB`), `< 150 ms` cold start, and `0` leaked CoW worktrees post-`SIGKILL`. Require `cagebench` Track B `24/24` probes, `0` canary leaks, and `<= 2%` benign abort.
  * `8 h` hostile soak: `>= 10/12` DAG tasks merged, `<= 12 GiB` aggregate RAM, `<= 2` active compile leases.
  * Paired A/B cohort soak (`30` days / `>= 500` items): require `0` `P-03` bypasses, `0` probabilistic overrides, and `0` P0/P1 escapes. Median `human_active_review_ms` and `human_prompt_interrupts` reduction `>= 15%` passes. Band `10%–14.9%` holds for investigation, and `< 10%` halts taste defaults.

---

<!-- Provenance: Initial structural draft created with EGM. -->

*Drafted with EGM*
