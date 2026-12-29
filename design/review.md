# Sharbh Proof-Carrying Review Units (`RFC-A` / `B3-Review`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** `2026-12-29`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Predecessor Brief:** [Closed-Loop Reality-to-Proof ADE](./reality.md) (`ee84c36f2`)
* **References:** [Design Index](./README.md) | [Frontier Architecture](./frontier.md) | [Convergence](./convergence.md) | [Five-Layer Architecture](./rings.md) | [ADR-0026](../adr/0026-tdd.md) | [ADR-0028](../adr/0028-testing.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0036](../adr/0036-spaces.md) | [ADR-0040](../adr/0040-convergence.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This design specifies **`RFC-A` (`B3-Review`)**, the first staged slice of [design/reality.md](./reality.md). It extends Sharbh's existing `ADR-0040` `ReviewUnit` (`crates/srx-proto/src/review.rs`, `KERNEL_V15_DDL` `review_units`) into a **proof-carrying review unit** that cuts human review load across parallel agents without hiding risk or breaking `srx-audit.db` v1.

It also defines **one shared `L0` proof-envelope seam** (`ProofObligation` and `EvidenceRef`) in `crates/srx-proto`, with an optional `counterfactual_diff_digest: Option<ContentDigest>` (`#[serde(default)]`) slot reserved for future `RFC-C1` and Pillar 4 counterfactual replay work. Later RFCs (`RFC-B` cross-repo contracts, `RFC-C1` offline `Red-First` reproducers, and `RFC-C2` `Mandrh` runtime twins) emit digests into this seam without altering `RFC-A`'s review surface or database schema.

All changes stay inside Sharbh's `44` Track A crates (`0` new crates, `0` upward `L0`–`L4` edges), preserve `srx-audit.db` frozen at `user_version = 1`, preserve `SRX_MOBILE_ABI_VERSION = 1` (`8` C-ABI symbols), and carry zero hard dependency on still-`Proposed` `ADR-0038`.

## The Problem

1. **Human review saturates before agent generation does:** Today, parallel agents generate diffs faster than humans can read them. Reviewing boilerplate renames, doc updates, and formatting edits alongside auth, policy, database, or concurrency changes causes rubber-stamping and missed regressions.
2. **Existing `ReviewUnit` lacks risk tiers, proof receipts, and counterexample cards:** `ADR-0040` (`KERNEL_V15_DDL`) tracks `conflict_state`, `graph_completeness`, `intent_groups_cas_blake3`, and `latest_receipt_blake3`, but it does not compute explainable review tiers, prove transitive call-graph safety, block micro-commit splitting ("salami slicing"), or render `< 30 s` failure walkthroughs.
3. **Black-box auto-clear and cache drift erode trust:** Hiding diffs behind an opaque "proven" badge lets `DynamicTest` gaps or stale `SqliteVerifyCache` hits (missing `policy_epoch`, cross-repo contract digest, or schema digest) slip unreviewed into protected branches.
4. **Internal jargon leaks onto user surfaces:** Default UI output that exposes `ReviewUnit`, `CacheKeyV2`, or `EvidenceTier` forces developers to learn engine internals before completing a review.

## Goals

* **Zero-duplication `RFC-A` extension:** Refine `ADR-0040`'s `review_units` and `REVIEW_RANGE` (`0x0DD9..=0x0DDD`) directly, negotiated via `EXT_TAG_CAP_EXT_V2 = 0x0009` with zero primary `u64` `CapFlags` bits consumed.
* **Shared `L0` proof-envelope seam:** Define `ProofObligation`, `EvidenceRef`, and `counterfactual_diff_digest: Option<ContentDigest>` (`#[serde(default)]`) in `#![no_std]` `srx-proto` so `RFC-B`, `RFC-C1`, and Pillar 4 integrate without wire breaks.
* **Explainable three-tier review triage (no opaque numeric points):** Classify every review item as **`Auto-Verified`**, **`Standard Review`**, or **`Walkthrough Required`**, attaching a one-sentence structural trigger for every elevation.
* **Fail-closed blast-radius and anti-salami-slicing gates:** Compute transitive blast radius over the reverse SCIP call graph (treating `Partial`, `Truncated`, or `UnsupportedLang` as `Walkthrough Required`), and aggregate risk cumulatively across linked commits/waves.
* **Collapsed-by-default shadow soak before auto-merge:** Ship `Auto-Verified` collapsed-by-default (requiring human batch approval) for at least `30` days and `>= 500` merged review items (`0` P0/P1 escapes) before allowing opt-in `Tier-0` auto-merge for formatting, docs, and SCIP-verified mechanical refactors under an `OperatorSigned` `Cedar` policy.
* **Compact proof receipts and `< 30 s` counterexample cards:** Display a `1–2` line Proof Receipt (claim proven, unverified assumptions, expand escape hatch) for every `Auto-Verified` item, and concrete input + `<= 5` state lines + expected vs. actual output + real dispositions for `Walkthrough Required` items across `CLI`, `TUI`, `Desktop GUI`, and `Web 0 B JS`.
* **Fresh `CacheKeyV2` and zero-restart kill-switch:** Include `policy_epoch`, `contract_overlay_sha256`, and `twin_schema_sha256` in cache keys, and provide `srx review freeze-autoclear --reason <id>` plus automatic `SystemicFaultStreak` escape tripping.
* **Strict Two-Vocabulary UX and `16 GiB` laptop bounds:** Show Developer Vocabulary only on default surfaces (`review item`, `auto-verified edit`, `failure walkthrough`, `review load`) and auto-pause new agent dispatch when pending human review items exceed `5`.

## Non-Goals

* Adding new Track A runtime crates beyond `44` or adding a second SQLite audit database.
* Altering `srx-audit.db` v1 DDL, adding new `AuditCategory` variants, adding new `breaker_events.kind` values, or modifying `SRX_MOBILE_ABI_VERSION = 1`.
* Auto-clearing behavioral logic changes backed only by `DynamicTest` or `Bucket::NonDeterministic` checks.
* Requiring `Proposed` `ADR-0038` (`KERNEL_V14_DDL` `replay_turns_v2` / `shadow_outbox`) as a hard dependency for `RFC-A`.
* Implementing `RFC-B` cross-repo contracts, `RFC-C1` offline incident reproducers, or `RFC-C2` `Mandrh` runtime twins inside this design.
* Using opaque numeric point budgets, mandatory click-through CAPTCHA wizards, or LLM-generated unanchored narratives to clear high-risk edits.
* Putting `ReviewUnit` domain widgets inside `prangri` or `.sn` contract DSL coupling inside `shulni`.

## Open Questions

*(No open blocking questions remain from `design/reality.md`. Confirm the two mechanical design details in the Technical Plan below during review: (a) two additive companion tables `review_unit_proofs` and `review_autoclear_state` in `KERNEL_V16_DDL` leaving `review_units` untouched for `N-1` readers, and (b) five opcodes `0x0DD9..=0x0DDD` in `REVIEW_RANGE` leaving `0x0DDE..=0x0DDF` free.)*

## Critical User Journeys (CUJs)

### CUJ 1: Collapsed-by-Default Proof Receipt for Mechanical Refactor

* **Given**: A developer opens a wave containing a `14`-file symbol rename and doc update with `graph_completeness = Exact`, zero protected-path hits, zero assertion deletions, and passing `Lane0` checks.
* **When**: The developer runs `srx review` or opens the `Review` view in `TUI`, `Desktop GUI`, or `Web 0 B JS`.
* **Then**: The item renders collapsed under **`Auto-Verified`** with a `1–2` line Proof Receipt stating the claim proven (*"Behavior-preserving rename across 14 files"*), unverified assumptions, and an `Expand diff` / `srx review show --cleared` escape hatch. During the `30`-day / `>= 500`-unit shadow soak, merging still requires a single human batch approval.

### CUJ 2: `< 30 s` Failure Walkthrough for High-Risk Edit or Incomplete Call Graph

* **Given**: An agent modifies a shared parser reachable upstream by `srx-policy`, or `graph_completeness` returns `Partial`.
* **When**: `RFC-A` evaluates the wave (including cumulative edits across sibling commits in the same stack).
* **Then**: The item elevates to **`Walkthrough Required`** citing the one-sentence trigger (e.g., *"Reverse call graph reaches `srx-policy`; graph incomplete"*). The card displays a concrete input, `<= 5` key state-transition lines, expected vs. actual output, `srx test save-counterexample <id>`, and explicit disposition buttons (`Fix code`, `Narrow contract precondition`, or `Accept risk` with reason + expiry). On `Web 0 B JS`, stepping uses `<details>`/`<summary>`, `?step=N`, and `<form method="POST">`.

### CUJ 3: Salami-Splitting Defense Across Parallel Agents

* **Given**: Multiple parallel agents each propose small edits touching a shared authentication helper, and pending human review items reach `5`.
* **When**: A sixth item enters the queue or `LocalRefineryQueue` composes the wave.
* **Then**: Cumulative wave evaluation combines the overlapping semantic cone and escalates the composed set to **`Walkthrough Required`**. New agent dispatch pauses automatically until pending human review items drop below `5`.

### CUJ 4: 3 AM Kill-Switch and Forensic Export

* **Given**: A `P0` incident links back to a previously auto-cleared review item.
* **When**: The operator runs `srx review freeze-autoclear --reason INC-42` and `srx diag incident <review_id>` (or the automatic `SystemicFaultStreak` breaker trips at threshold `1`).
* **Then**: `policy_epoch` increments without restarting `srxd`, every cached auto-clear invalidates immediately via `CacheKeyV2`, all future items demote to mandatory human `Hold`, and `srx diag incident` outputs a scrubbed offline bundle joining `srx-audit.db` v1 `ext_jcs` rows and proof digests in `< 5 s`.

---

## Technical Plan (Architecture)

### 1. Component Topology and Layer Boundaries

`RFC-A` keeps all `44` Track A crates unchanged (`0` new crates, `0` upward `L0`–`L4` edges). Execution stays inside existing lazy workers while `srxd` (`L0`) coordinates metadata, leases, and persistence only.

```mermaid
flowchart LR
    PROTO["L0 srx-proto: ProofObligation, EvidenceRef, ReviewTier, 0x0DD9..=0x0DDD"]
    POLICY["L1 srx-policy: Cedar auto-clear gate + policy_epoch"]
    VERIFY["L1 srx-verify: CacheKeyV2, blast-radius tiering, counterexample card"]
    INDEX["L2 srx-index: Reverse SCIP call graph (GraphCompleteness)"]
    STORE["L0 srx-store: KERNEL_V16_DDL + CAS + frozen srx-audit.db v1 ext_jcs"]
    SRXD["L0 srxd: ReviewLane handlers + max 5 WIP backpressure"]
    SURF["CLI, TUI, Desktop GUI, Web 0 B JS (Developer Vocabulary)"]

    INDEX --> VERIFY
    POLICY --> VERIFY
    PROTO --> STORE
    VERIFY --> STORE
    STORE --> SRXD
    SRXD --> SURF
```

### 2. Shared `L0` Wire Contract (`crates/srx-proto/src/review.rs` & `version.rs`)

Add `#![no_std]` + `alloc` types using `#[serde(deny_unknown_fields)]`:

* **`ProofObligation`:** `{ obligation_id: [u8; 16], kind: ObligationKind, scope_symbol: String, satisfied: bool, evidence_refs: Vec<EvidenceRef>, assumption_summary: String }`
* **`EvidenceRef`:** `{ kind: EvidenceRefKind, blake3_digest: [u8; 32], producer_tier: u8, status: EvidenceRefStatus, counterfactual_diff_digest: Option<[u8; 32]> }` (`#[serde(default)]` reserves the Pillar 4 slot now for zero future wire break; `RFC-B`, `RFC-C1`, and `RFC-C2` populate `kind` and `blake3_digest` without changing `RFC-A`).
* **`ReviewTier`:** Three discrete explainable variants (no opaque numeric score):
  * `AutoVerified` — eligible only when every obligation is satisfied by `Lane0` mechanical/formatting/doc/SCIP-rename proof or `FormalProof` against an `OperatorSigned` spec, reverse SCIP graph is `Exact`, zero protected paths or `unsafe` leaves are hit, zero assertions were deleted, and `Bucket::Deterministic` passed.
  * `StandardReview` — normal deterministic checks passed without reaching a protected boundary or incomplete graph.
  * `WalkthroughRequired` — elevated when any path hits auth, policy, DDL/schema, wire protocol, `unsafe`, concurrency primitives, reverse SCIP reaches a protected crate, `graph_completeness != Exact`, a composed wave overlaps a shared symbol cone, or a `CounterexampleFound` witness exists.
* **`ReviewReceiptCard`:** `{ review_id: [u8; 16], tier: ReviewTier, trigger_sentence: String, claim_proven: String, unverified_assumptions: Vec<String>, batch_approved_required: bool, counterexample_cas_blake3: Option<[u8; 32]>, policy_epoch: u64 }`.
* **`CounterexampleCard`:** `{ card_id: [u8; 16], concrete_input: String, state_steps: Vec<String> (<= 5), expected: String, actual: String, replay_command: String, anchor_digest: [u8; 32] }` (never embeds blind `srx-oracle` holdout source).
* **`ReviewDisposition`:** `FixCode`, `NarrowPrecondition`, `AcceptRisk { reason: String, expires_ns: i64 }`, `BatchApprove`, `BreakGlass { reason: String }`.

Negotiate `RFC-A` using one new bit inside `EXT_TAG_CAP_EXT_V2 = 0x0009` (`EXT_CAP_REVIEW_PROOF_V1`), leaving all `15` free primary `u64` `CapFlags` bits untouched. Allocate five opcodes inside `REVIEW_RANGE` (`0x0DD9..=0x0DDD`, leaving `0x0DDE..=0x0DDF` reserved):

| Opcode | Name | Lane | Role |
| :--- | :--- | :--- | :--- |
| `0x0DD9` | `CMD_REVIEW_PROOF_GET` | `Lane::Review` | Fetch `ReviewReceiptCard` and `ProofObligation` digests for one `review_id`. |
| `0x0DDA` | `CMD_REVIEW_DECIDE` | `Lane::Serial` | Record a `ReviewDisposition` (or audited `--break-glass`) and append `ext_jcs`. |
| `0x0DDB` | `CMD_REVIEW_FREEZE_AUTOCLEAR` | `Lane::Serial` | Increment `policy_epoch`, persist non-rewindable freeze, and demote all pending clears. |
| `0x0DDC` | `CMD_REVIEW_COUNTEREXAMPLE_GET` | `Lane::Review` | Fetch a scrubbed `< 30 s` `CounterexampleCard` from CAS. |
| `0x0DDD` | `CMD_REVIEW_QUEUE_STATUS` | `Lane::Review` | Return pending human count, active `policy_epoch`, freeze state, and WIP pause flag. |

### 3. Additive `KERNEL_V16_DDL` and Frozen `srx-audit.db` v1

Do not alter `review_units` columns (`N-1` readers stay intact) and do not touch `srx-audit.db` DDL (`user_version = 1`, `7` `STRICT` tables, `14` `ABORT` triggers). Create a `.pre-v16.bak` backup retained for `>= 24 h` (or explicit `srx store gc-backup`). Add two `STRICT` companion tables in `crates/srx-store/src/ddl.rs`:

1. **`review_unit_proofs`:**
   * `review_id BLOB PRIMARY KEY` (references `review_units(review_id)`)
   * `wave_id BLOB NOT NULL` (`16` B, groups linked commits for cumulative anti-salami-slicing)
   * `tier TEXT NOT NULL CHECK (tier IN ('AutoVerified','StandardReview','WalkthroughRequired'))`
   * `trigger_sentence TEXT NOT NULL`
   * `proof_bundle_cas_blake3 BLOB NOT NULL` (`32` B, pinned in `cas_pins`)
   * `counterexample_cas_blake3 BLOB NULL` (`32` B)
   * `counterfactual_diff_digest BLOB NULL` (`32` B, reserved Pillar 4 slot)
   * `cache_key_v2_sha256 BLOB NOT NULL` (`32` B)
   * `policy_epoch INTEGER NOT NULL CHECK (policy_epoch >= 1)`
   * `disposition TEXT NULL CHECK (disposition IN ('FixCode','NarrowPrecondition','AcceptRisk','BatchApprove','BreakGlass'))`
   * `disposition_reason TEXT NULL`
   * `expires_ns INTEGER NULL`
   * `updated_ns INTEGER NOT NULL`
2. **`review_autoclear_state`:**
   * `scope_id TEXT PRIMARY KEY` (`'global'` or repo ID)
   * `policy_epoch INTEGER NOT NULL DEFAULT 1 CHECK (policy_epoch >= 1)`
   * `frozen INTEGER NOT NULL DEFAULT 0 CHECK (frozen IN (0, 1))`
   * `freeze_reason TEXT NULL`
   * `shadow_soak_started_ns INTEGER NOT NULL`
   * `shadow_soak_units INTEGER NOT NULL DEFAULT 0 CHECK (shadow_soak_units >= 0)`
   * `updated_ns INTEGER NOT NULL`

All audit records append to `srx-audit.db` v1 using existing `AuditCategory` values (`PolicyDecision`, `OperatorOverride`) and `ext_jcs` key `"srx_review_proof_v1"`. Escape breakers reuse `SystemicFaultStreak` with `scope_id = "autoclear:<repo_id>"`.

### 4. Soundness Mechanics: `CacheKeyV2`, Reverse SCIP, and Shadow Soak

1. **`CacheKeyV2` (`crates/srx-verify/src/lanes.rs`):** Extends `SqliteVerifyCache` keying with `(policy_epoch, contract_overlay_sha256, twin_schema_sha256)` (`[0u8; 32]` when unused in `RFC-A`). Any `freeze-autoclear`, `Cedar` update, or sibling schema shift invalidates prior `AutoVerified` entries immediately.
2. **Transitive Blast Radius (`srx-index` -> `srx-verify`):** Reverse call-graph traversal stops at protected crate/path roots (`srx-policy`, `srx-sandbox`, `srx-proto`, `srx-store`, `srx-vcs`, `auth`, `unsafe`, DDL migrations). Any hit or any `GraphCompleteness != Exact` forces `WalkthroughRequired`.
3. **Cumulative Wave Aggregation (Anti-Salami-Slicing):** Before settling, `srxd` joins all `review_unit_proofs` sharing a `wave_id` (or overlapping file/symbol cone across active unmerged items) and re-evaluates tiering over the union. When pending `StandardReview` + `WalkthroughRequired` items reach `5`, `CMD_REVIEW_QUEUE_STATUS` sets `dispatch_paused = true` and `srxd` pauses spawning new agent tasks until count drops below `5`.
4. **Shadow Soak Gate:** `auto_merge_allowed` stays `false` until `now_ns - shadow_soak_started_ns >= 30 days`, `shadow_soak_units >= 500`, `frozen == 0`, and an `OperatorSigned` `Cedar` policy explicitly enables `Tier-0` auto-merge for formatting, docs, and `Exact`-graph mechanical refactors.
5. **Anchored Counterexample Extraction:** `CounterexampleCard` derives strictly from `Bucket::Deterministic` witnesses (`proptest` shrunk seed, `cvc5` `SatCounterexample`, `Miri` trace, `tpbt1_`/`tpbt2_` token). Unanchored LLM text is marked `AI Review Notes` and blocked from clearing obligations.

### 5. Two-Vocabulary UX and Four-Surface Parity

| Engine Identifier (`--verbose` / JSON) | Developer Label (Default Surfaces) |
| :--- | :--- |
| `ReviewUnit` / `ProofBundle` | **review item** / **auto-verified edit** |
| `CounterexampleCard` | **failure walkthrough** |
| `AutoVerified` / `StandardReview` / `WalkthroughRequired` | **Auto-Verified** / **Standard Review** / **Walkthrough Required** |
| `dispatch_paused` / pending count | **review load** |

* **`CLI` (`srx review`):** `srx review` (3-tier table + `1–2` line receipts), `srx review show --cleared <id>`, `srx review decide <id> --disposition ...`, `srx review freeze-autoclear --reason <id>`, `srx test save-counterexample <id>`, and `srx diag incident <review_id>`. Non-TTY mode exits deterministically without blocking prompts.
* **`TUI` (`srx-tui`):** Keyboard navigation (`j`/`k` across items, `n`/`p` across `<= 5` state steps, `e` to expand cleared diff, `d` for disposition).
* **`Desktop GUI` (`srx-ui`):** Collapsible `Auto-Verified` drawer with Proof Receipt + batch approve button during soak; side-by-side expected/actual `CounterexampleCard`; `TvKioskReadOnly` enforced on mutations.
* **`Web 0 B JS` (`srx-web`):** Strict-CSP HTML using `<details>`/`<summary>`, bookmarkable `?step=N` anchors, Post-Redirect-Get `<form method="POST">` disposition buttons (`Operator` Bearer auth), zero `<script>`, and zero inline `style=`.

## Non-Functional Requirements

* **Security & Policy:** `Bucket::NonDeterministic` never satisfies `ProofObligation` or lowers `ReviewTier`. `Cedar` policy enforces deny-wins on `protectedPath`, `AssertionBalanceGate`, and `OperatorSigned` auto-merge opt-in. Zero blind `srx-oracle` holdout data enters `CounterexampleCard` or `srx diag incident`.
* **Performance & RAM:** `srxd` stays `< 50 MiB` idle RSS (no heavy parser/graph deps linked into `srxd`). `srx diag incident` and `srx review freeze-autoclear` finish in `< 5 s` offline. CAS proof bundles use `<= 2 GiB` LRU quota.
* **Rollout & Rollback:** Additive `KERNEL_V16_DDL` keeps `N-1` `review_units` reads working. `.pre-v16.bak` stays retained `>= 24 h` (or until `srx store gc-backup`). Instant rollback of auto-clear behavior uses `srx review freeze-autoclear --reason <id>` without restarting `srxd`.

## Alternatives Considered

### Alternative A: Monolithic 3-Pillar `v0.3.0` RFC

* **Pros:** Single RFC header and one coordinated rollout story covering twins, cross-repo contracts, and review units.
* **Cons:** Couples low-risk review UX (`RFC-A`) to multi-repo graph invalidation (`RFC-B`) and OS/VM snapshotting (`RFC-C2`), and creates proposed-on-proposed fragility against `ADR-0038`.
* **Reason for Rejection:** Rejected by author: splitting behind one `L0` `ProofObligation` / `EvidenceRef` seam lets `RFC-A` ship cleanly on `ADR-0040` without blocking on `ADR-0038` or `Mandrh`.

### Alternative B: Auto-Clearing Behavioral Edits on `DynamicTest` or Diff Size

* **Pros:** Immediately collapses a larger share of agent pull requests during early trials.
* **Cons:** `DynamicTest` proves only exercised cases, not semantic soundness; diff-size thresholds miss transitive call-graph regressions and allow salami splitting across parallel agents.
* **Reason for Rejection:** Rejected by author: violates Sharbh's epistemic subordination rules and invites silent regressions into protected boundaries. `Auto-Verified` requires `Lane0` mechanical/SCIP-exact proof or `FormalProof` against `OperatorSigned` specs, plus a `30`-day / `>= 500`-item shadow soak.

### Alternative C: Opaque Numeric Review-Budget Point Scoring

* **Pros:** Produces one sortable scalar across heterogeneous pull requests.
* **Cons:** Developers distrust arbitrary point weights, game thresholds via micro-commits, and hit artificial lockouts during production outages.
* **Reason for Rejection:** Rejected by author: discrete explainable tiers (`Auto-Verified`, `Standard Review`, `Walkthrough Required`), cumulative wave aggregation, and audited `--break-glass` give clear reasons and safe outage overrides.

### Alternative D: Altering `review_units` Columns or Adding a Second SQLite Audit Database

* **Pros:** Keeps proof fields inline on `review_units` or isolates audit writes in a dedicated file.
* **Cons:** Mutating `review_units` risks breaking `N-1` readers, and a second SQLite audit database breaks single-WAL atomicity with `srx-kernel.db` and `audit_outbox` (`srx-audit.db` v1 is permanently frozen).
* **Reason for Rejection:** Rejected by author: additive companion tables (`review_unit_proofs`, `review_autoclear_state`) plus frozen `srx-audit.db` v1 `ext_jcs` (`srx_review_proof_v1`) keep zero split-brain and full `N-1` compatibility.

### Alternative E: Consuming Primary `u64` `CapFlags` Bits or Opening a New `0x0DF0` Range

* **Pros:** Avoids reading the extended capability TLV during daemon handshake.
* **Cons:** Primary `u64` `CapFlags` has only `15` free bits left and `0x0DF0..=0x0DFF` is the final free `16`-opcode block before `DRIVE_RANGE` (`0x0E00..=0x0EFF`).
* **Reason for Rejection:** Rejected by author: `EXT_TAG_CAP_EXT_V2 = 0x0009` and `REVIEW_RANGE` free tail `0x0DD9..=0x0DDD` preserve scarce wire runway through `v1.0.0`.

### Alternative F: Mandatory Click-Through Walkthrough Wizards or Unanchored LLM Summaries

* **Pros:** Guarantees users click past warnings and produces readable prose narratives.
* **Cons:** Passive "I read this" checkboxes trigger CAPTCHA fatigue and rubber-stamping; unanchored LLM narratives can fabricate causes detached from deterministic witnesses; stateful wizards break `Web 0 B JS`.
* **Reason for Rejection:** Rejected by author: `< 30 s` `CounterexampleCard`s grounded strictly in `Bucket::Deterministic` witnesses with real dispositions (`Fix code`, `Narrow contract precondition`, `Accept risk`) work identically across `CLI`, `TUI`, `Desktop GUI`, and `Web 0 B JS`.

### Alternative G: New `srx-review` Crate or `prangri` Domain Widgets

* **Pros:** Separates review logic into an isolated Cargo package.
* **Cons:** Breaks the `44`-crate Track A ceiling (`ADR-0034`/`0040`) and leaks domain coupling into `prangri` (`ADR-0009`).
* **Reason for Rejection:** Rejected by author: all `RFC-A` seams fit cleanly inside existing crates (`srx-proto`, `srx-policy`, `srx-verify`, `srx-index`, `srx-store`, `srxd`, `srx`, `srx-tui`, `srx-ui`, `srx-web`).

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` enforces deny-wins auto-clear eligibility and `OperatorSigned` opt-in gates. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Reward-hacking threats drive anti-salami-slicing wave union and shadow-soak gates. |
| [`2512.15374v3`](https://arxiv.org/abs/2512.15374v3) | `validate` | [memory](../research/memory.md) | `SCOPE` informs turning human review dispositions into deterministic future checks. |

## Detailed Implementation Plan

All paths below are relative to the repository root. No new crates are added (`44` Track A crates unchanged).

### Target Files to Create/Modify

#### 1. [`crates/srx-proto/src/review.rs`](../crates/srx-proto/src/review.rs) (Modify)

* **Type / Scope:** `L0` `#![no_std]` + `alloc` wire DTOs.
* **Proposed Changes:** Add `ObligationKind`, `EvidenceRefKind`, `EvidenceRefStatus`, `EvidenceRef` (including `#[serde(default)] counterfactual_diff_digest: Option<[u8; 32]>`), `ProofObligation`, `ReviewTier` (`AutoVerified`, `StandardReview`, `WalkthroughRequired`), `ReviewDisposition` (`FixCode`, `NarrowPrecondition`, `AcceptRisk`, `BatchApprove`, `BreakGlass`), `ReviewReceiptCard`, `CounterexampleCard`, `ReviewDecideReq`, `ReviewFreezeReq`, `ReviewQueueStatusResp`, and `ReviewProofGetResp` with `#[serde(deny_unknown_fields)]`.

#### 2. [`crates/srx-proto/src/version.rs`](../crates/srx-proto/src/version.rs) (Modify)

* **Type / Scope:** `L0` capability and RPC opcode registry.
* **Proposed Changes:** Add `EXT_CAP_REVIEW_PROOF_V1` under `EXT_TAG_CAP_EXT_V2 = 0x0009` (zero primary `u64` `CapFlags` bits consumed). Allocate `CMD_REVIEW_PROOF_GET = 0x0DD9`, `CMD_REVIEW_DECIDE = 0x0DDA`, `CMD_REVIEW_FREEZE_AUTOCLEAR = 0x0DDB`, `CMD_REVIEW_COUNTEREXAMPLE_GET = 0x0DDC`, and `CMD_REVIEW_QUEUE_STATUS = 0x0DDD` inside `REVIEW_RANGE` (`0x0DDE..=0x0DDF` remain reserved).

#### 3. [`crates/srx-policy/policies/baseline.cedar`](../crates/srx-policy/policies/baseline.cedar) (Modify)

* **Type / Scope:** `L1` deny-wins policy rules.
* **Proposed Changes:** Add fail-closed rules forbidding `auto_merge` unless `shadow_soak_passed == true`, `frozen == false`, `evidence_bucket == "deterministic"`, `graph_completeness == "Exact"`, and an `OperatorSigned` opt-in principal attribute is present. Forbid `auto_merge` on any protected path or `unsafe` leaf.

#### 4. [`crates/srx-store/src/ddl.rs`](../crates/srx-store/src/ddl.rs) & [`crates/srx-store/src/kernel_db.rs`](../crates/srx-store/src/kernel_db.rs) (Modify)

* **Type / Scope:** `L0` single-writer SQLite schema and repository methods (`srx-audit.db` stays frozen at `user_version = 1`).
* **Proposed Changes:** Add `KERNEL_V16_USER_VERSION = 16`, `KERNEL_V16_TABLE_COUNT = 86`, and `KERNEL_V16_DDL` defining `review_unit_proofs` and `review_autoclear_state` without modifying `review_units`. Retain `.pre-v16.bak` for `>= 24 h` (until explicit `srx store gc-backup`). Add `upsert_review_unit_proof`, `get_review_unit_proof`, `list_active_review_proofs_for_wave`, `get_autoclear_state`, `freeze_autoclear_scope`, and `increment_shadow_soak_units`. Pin CAS proof and counterexample digests in `cas_pins`.

#### 5. `crates/srx-verify/src/review_proof.rs` (Create) & [`crates/srx-verify/src/lib.rs`](../crates/srx-verify/src/lib.rs) (Modify)

* **Type / Scope:** `L1` deterministic tiering, wave-union evaluator, and counterexample card builder.
* **Proposed Changes:** Implement `evaluate_review_tier(obligations, protected_hits, graph_completeness, assertions_dropped, wave_overlap)` returning `(ReviewTier, trigger_sentence)`. Implement `build_counterexample_card(witness)` accepting only `Bucket::Deterministic` witnesses (`proptest`, `cvc5`, `Miri`, `tpbt1_`/`tpbt2_`), bounding `state_steps` to `<= 5`, and stripping any holdout source fields. Re-export from `crates/srx-verify/src/lib.rs`.

#### 6. [`crates/srx-verify/src/lanes.rs`](../crates/srx-verify/src/lanes.rs) (Modify)

* **Type / Scope:** `L1` verification cache key hardening.
* **Proposed Changes:** Add `CacheKeyV2` extending `SqliteVerifyCache` keying with `(policy_epoch, contract_overlay_sha256, twin_schema_sha256)` so `freeze-autoclear`, policy edits, and future sibling-contract/schema changes invalidate cached clearances immediately.

#### 7. [`crates/srx-index/src/lib.rs`](../crates/srx-index/src/lib.rs) (Modify)

* **Type / Scope:** `L2` reverse call-graph blast-radius query.
* **Proposed Changes:** Expose a bounded reverse transitive SCIP caller query returning `(reached_protected_roots: Vec<String>, completeness: GraphCompleteness)`. Any `Partial`, `Truncated`, or `UnsupportedLang` state fails closed to `WalkthroughRequired`.

#### 8. [`crates/srxd/src/review.rs`](../crates/srxd/src/review.rs), [`crates/srxd/src/rpc_lanes.rs`](../crates/srxd/src/rpc_lanes.rs), & [`crates/srxd/src/lib.rs`](../crates/srxd/src/lib.rs) (Modify)

* **Type / Scope:** `L0` daemon IPC handlers, lane mapping, WIP backpressure, and `srx-audit.db` v1 `ext_jcs` audit writes.
* **Proposed Changes:** Map `0x0DD9`, `0x0DDC`, `0x0DDD` to `Lane::Review` and `0x0DDA`, `0x0DDB` to `Lane::Serial`. Wire handlers checking `SocketPlane` (deny `Worker`). Enforce cumulative wave-union re-tiering, `dispatch_paused = true` when pending human items `>= 5`, zero-restart `freeze_autoclear` incrementing `policy_epoch`, `SystemicFaultStreak` (`scope_id = "autoclear:<repo_id>"`) escape breaker, and `ext_jcs` key `"srx_review_proof_v1"` under existing `AuditCategory` values. Keep `srxd` free of `srx-vcs`, `srx-verify`, `srx-index`, and `srx-oracle` Cargo deps.

#### 9. [`crates/srx/src/review.rs`](../crates/srx/src/review.rs) (Modify)

* **Type / Scope:** Developer-facing `CLI` (`Developer Vocabulary` only by default; engine names under `--verbose` / `--json`).
* **Proposed Changes:** Add `srx review` (3-tier summary + `1–2` line receipts), `srx review show --cleared <id>`, `srx review decide <id> --disposition ...`, `srx review freeze-autoclear --reason <id>`, `srx test save-counterexample <id>`, and `srx diag incident <review_id>` offline forensic export (`< 5 s`).

#### 10. [`crates/srx-tui/src/runtime.rs`](../crates/srx-tui/src/runtime.rs) (Modify)

* **Type / Scope:** Keyboard-first `TUI` review surface.
* **Proposed Changes:** Add `/review` navigation (`j`/`k` across review items, `n`/`p` across `<= 5` failure walkthrough steps, `e` to expand cleared diffs, `d` to submit disposition).

#### 11. [`crates/srx-ui/src/gpui/actions.rs`](../crates/srx-ui/src/gpui/actions.rs) (Modify)

* **Type / Scope:** Native `GPUI` desktop review surface.
* **Proposed Changes:** Add collapsible `Auto-Verified` drawer with Proof Receipt + batch approve action (required during shadow soak), side-by-side expected/actual `failure walkthrough` card, and `TvKioskReadOnly` enforcement on disposition and freeze actions.

#### 12. [`crates/srx-web/src/server.rs`](../crates/srx-web/src/server.rs) & `crates/srx-web/src/review.rs` (Create)

* **Type / Scope:** Zero-JS strict-CSP SSR `/review` supervision surface.
* **Proposed Changes:** Render `GET /review` and `GET /review/<id>?step=N` using native `<details>`/`<summary>`, zero `<script>`, zero inline `style=`, and Post-Redirect-Get `<form method="POST">` disposition/freeze endpoints requiring `Operator` Bearer auth and logging `ALLOW`/`DENY` audit events.

#### 13. Tests (Create / Modify)

* `crates/srx-store/tests/kernel_v16.rs` (Create): `v15 -> v16` migration, `.pre-v16.bak` retention, `review_units` `N-1` read compatibility, `cas_pins`, and `freeze_autoclear_scope` monotonicity.
* `crates/srx-verify/tests/review_proof.rs` (Create): Three-tier classification, `DynamicTest` auto-clear denial, incomplete-graph fail-closed escalation, `<= 5` step `CounterexampleCard` bounds, `CacheKeyV2` invalidation on `policy_epoch` / contract / schema change.
* `crates/srxd/tests/review_proof_rpc_e2e.rs` (Create): All five `0x0DD9..=0x0DDD` opcodes, salami-splitting wave union, `WIP <= 5` pause, zero-restart `freeze-autoclear`, `SystemicFaultStreak` escape breaker, frozen `srx-audit.db` `user_version = 1` check.
* `crates/srx-web/tests/review_web_e2e.rs` (Create): Zero-JS strict `DOCUMENT_CSP`, `?step=N` walkthrough navigation, XSS/BiDi escaping, `403` on unauthenticated `POST`, and live UDS round-trip.

### Verification Plan

* **Build & Architecture:** `cargo xtask arch check --strict` (`44` crates, `0` upward edges, `0` heavy deps in `srxd`), `cargo xtask docs check`, `cargo xtask research check`.
* **Unit & Integration Suites:**
  * `cargo test -p srx-proto --test convergence_wire`
  * `cargo test -p srx-store --test kernel_v16 --test schema_freeze`
  * `cargo test -p srx-verify --test review_proof`
  * `cargo test -p srxd --test review_proof_rpc_e2e`
  * `cargo test -p srx --bin srx review`
  * `cargo test -p srx-tui --lib`
  * `cargo test -p srx-ui --features gpui-headless --lib`
  * `cargo test -p srx-web --test review_web_e2e`
* **Lint & Policy:** `cargo clippy --no-deps -p srx-proto -p srx-policy -p srx-store -p srx-verify -p srx-index -p srxd -p srx -p srx-tui -p srx-web --all-targets -- -D warnings`, plus `cargo deny check` once installed in CI/`PATH`.
* **Shadow Soak Exit Bar:** `>= 30` days AND `>= 500` merged review items in collapsed-by-default shadow mode, `0` P0/P1 false-negative escapes (`< 0.1%` total escape rate), `< 5 s` offline `freeze-autoclear` + `srx diag incident` drill, and `srxd < 50 MiB` idle RSS.

---

<!-- Provenance: Indicates initial structural drafting via EGM. -->

*Drafted with EGM*
