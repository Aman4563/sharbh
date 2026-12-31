# Sharbh Review Units with Proof Metadata (`RFC-A` / `B3-Review`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Implemented (Phase A1: `cf203a90d`..`a487c9980`; Phase A2: `3c2184f1d`; `KERNEL_V16_DDL`, `85` tables)
* **Date:** `2026-12-29`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Predecessor Brief:** [Closed-Loop Reality-to-Proof ADE](./reality.md) (`ee84c36f2`)
* **References:** [Design Index](./README.md) | [Sharbh Concept](./sharbh.md) | [Frontier Architecture](./frontier.md) | [Convergence](./convergence.md) | [Five-Layer Architecture](./rings.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0026](../adr/0026-tdd.md) | [ADR-0028](../adr/0028-testing.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0036](../adr/0036-spaces.md) | [ADR-0038](../adr/0038-frontier.md) | [ADR-0040](../adr/0040-convergence.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This specification defines **`RFC-A` (`B3-Review`)**, the first slice of [design/reality.md](./reality.md). The label `B3-Review` marks Wave `B3` review work for the Sharbh Agentic Development Environment (`ADE`). It extends the [ADR-0040](../adr/0040-convergence.md) `ReviewUnit` (`crates/srx-proto/src/review.rs`, `review_units`) with proof metadata. It reduces human review load without hidden risk or changes to `srx-audit.db` v1.

It also defines one shared `L0` proof-envelope seam (`ProofObligation` and `EvidenceRef`) in `crates/srx-proto`. `EvidenceRef` reserves `counterfactual_diff_digest: Option<[u8; 32]>` for future Pillar 4 counterfactual replay work. Later RFCs (`RFC-B` cross-repo contracts, `RFC-C1` offline `Red-First` reproducers, and `RFC-C2` `Mandrh` runtime twins) emit digests into this seam. They do not change the `RFC-A` database schema or wire format.

The design stays inside the `44` Track A crates in Sharbh (`0` new crates, `0` upward `L0`–`L4` edges). Per [ADR-0034](../adr/0034-rings.md), layers run bottom-up from `L0` (contracts, policy, storage, daemon) to `L4` (clients). It keeps `srx-audit.db` frozen at `user_version = 1` (`7` `STRICT` tables, `14` `ABORT` triggers). It keeps `SRX_MOBILE_ABI_VERSION = 1` (`8` C-ABI symbols) unchanged so mobile clients stay binary-compatible.

Schema versions assign `v14` to Proposed [ADR-0038](../adr/0038-frontier.md), `v15` to Accepted [ADR-0040](../adr/0040-convergence.md) (`84` tables), and `v16` to this RFC (`85` tables). `RFC-A` has zero hard dependency on `ADR-0038`.

**Rollout split:** Because automatic merge stays off during the initial shadow soak, this RFC ships in two slices:

* **Phase A1 (Shadow-Soak MVP):** `srx-proto` (`4` opcodes), `srx-kernel` (`ReviewProofExtV1`), `srx-store` (`1` additive table `review_unit_proofs`; reuse `org_policy_state`), minimal `Cedar` `forbid` rules, `srx-verify`, `srx-index`, `srxd`, `CLI`, and `Web 0 B JS`.
* **Phase A2 (Post-Soak):** `TUI`, `Desktop GUI` (`GPUI`), `OperatorSigned` allowlist activation, `UnfreezeAutoclear` biometric ceremony, and `srx test save-counterexample`. (`NarrowPrecondition` stays outside `RFC-A` in `RFC-B`.)

**Strategic framework scope:** [design/sharbh.md](./sharbh.md) and [design/reality.md](./reality.md) own the six strategic frameworks (`SWOT`, `STRIDE`, `TCO`, `JTBD`, `FMEA`, `GTM`). This RFC states concrete threat, failure, and rollout controls inline.

### Key Terms and Acronyms

* **`ADE`:** Agentic Development Environment.
* **`SCIP`:** Source Code Intelligence Protocol for cross-file call graphs (`rust`, `typescript`, `javascript`, `python`, `go`).
* **`CAS`:** Content-Addressed Storage keyed by BLAKE3 digest.
* **`WIP`:** Work-in-progress count of review items that wait for human action.
* **`JCS`:** RFC 8785 JSON Canonicalization Scheme used in `audit_events.ext_jcs`.
* **`TLV`:** Tag-Length-Value handshake extension frame.
* **`UDS`:** Unix Domain Socket transport between local clients and `srxd`.
* **`BiDi`:** Unicode bidirectional control characters that can spoof displayed code.
* **`Track A` / `prangri` / `shulni`:** Track A is the pure-Rust ADE; `prangri` is the GUI toolkit; `shulni` (`.sn`) is the separate language submodule per [ADR-0009](../adr/0009-shulini.md).
* **`Mandrh` / `Pillar 4`:** `Mandrh` is the runtime twin subsystem per [ADR-0033](../adr/0033-mandrh.md); Pillar 4 adds counterfactual shadow-corpus replay and proof decay.
* **`Lane0`:** Deterministic mechanical, format, documentation, and exact-rename checks.
* **`unsafe` leaves:** Rust functions or blocks that contain `unsafe` code.

## The Problem

1. **Human review saturates before agent output:** Parallel agents create diffs faster than humans read them. Humans miss regressions when routine edits mix with authentication, policy, database, or concurrency changes.
2. **Current `ReviewUnit` lacks risk tiers and walkthroughs:** [ADR-0040](../adr/0040-convergence.md) stores `conflict_state`, `graph_completeness`, `intent_groups_cas_blake3`, and `latest_receipt_blake3`. It does not assign explainable tiers, check transitive call graphs, block split-commit bypasses, or emit `< 30 s` failure walkthroughs.
3. **Opaque clearance erodes trust:** A bare badge hides `DynamicTest` gaps. Unchecked policy epochs allow stale approvals to reach protected branches after policy changes.
4. **Internal names leak onto default views:** Output that prints `ReviewUnit`, `CacheKey`, or `ReviewTier` forces developers to learn internal names before they finish a review.

## Goals

* **Reuse `ADR-0040` seams:** Extend `review_units` and `REVIEW_RANGE` with `4` opcodes (`0x0DD9..=0x0DDB`, `0x0DDD`) and one UTF-8 token in `EXT_TAG_CAP_EXT_V2`. Consume `0` bits from primary `u64` `CapFlags`.
* **Ship one `L0` proof seam:** Add `ProofObligation`, `EvidenceRef`, and `counterfactual_diff_digest: Option<[u8; 32]>` in `srx-proto` so future RFCs integrate cleanly.
* **Assign three discrete tiers:** Classify each review item as **`Auto-Verified`**, **`Standard Review`**, or **`Walkthrough Required`**. Attach a one-sentence structural trigger for each escalation.
* **Fail closed on call graphs and split commits:** Compute a bounded reverse `SCIP` call graph. Treat `Partial`, `Truncated`, or `UnsupportedLang` as `Walkthrough Required`. Group edits that share a symbol cone across recent commits.
* **Run a cohort shadow soak:** Keep `Auto-Verified` collapsed by default with human batch approval. Require `30` distinct active UTC days, `>= 500` merged items per `ObligationKind` cohort, and `0` P0 or P1 escapes before Phase A2 opt-in.
* **Deliver proof receipts and `< 30 s` walkthroughs:** Show a `1–2` line proof receipt for each `Auto-Verified` item. Show a redacted `WalkthroughPayload` card (`<= 5` causal milestones inline) for each `Walkthrough Required` item across `CLI` and `Web 0 B JS` in Phase A1.
* **Provide an emergency freeze:** Reuse `org_policy_state` for monotonic `policy_epoch` and freeze state. Provide `srx review freeze-autoclear` on `Lane::Control` (`< 5 s`, no restart) and `SystemicFaultStreak` escape alerts.
* **Enforce laptop bounds and Two-Vocabulary UX:** Keep `srxd` under `50 MiB` idle RSS on a `16 GiB` laptop and proof `CAS` at `<= 2 GiB`. Pause new agent dispatch when human review load hits `MAX_PENDING_HUMAN_REVIEWS = 5` (`>= 5` pause, `< 5` resume).

## Non-Goals

* Do not add Track A crates beyond `44` or add a second SQLite audit database.
* Do not alter `srx-audit.db` v1 DDL, `AuditCategory`, `breaker_events.kind`, or `SRX_MOBILE_ABI_VERSION = 1`.
* Do not auto-clear behavioral logic backed only by `DynamicTest` or `Bucket::NonDeterministic` checks.
* Do not require Proposed [ADR-0038](../adr/0038-frontier.md) (`KERNEL_V14_DDL`) for `RFC-A`.
* Do not implement `RFC-B`, `RFC-C1`, `RFC-C2`, or `NarrowPrecondition` inside `RFC-A`.
* Do not use numeric point budgets, mandatory click-through wizards, or unanchored LLM prose to clear obligations.
* Do not break Trika or Vyuha walls. Keep domain widgets out of `prangri` and `.sn` links out of `shulni` ([ADR-0009](../adr/0009-shulini.md)). Keep `mandrh -> srx-proto` strictly one-way ([ADR-0033](../adr/0033-mandrh.md)).

## Open Questions

No open blockers remain from [design/reality.md](./reality.md). Reviewers confirm two Phase A1 design choices:

* **`OQ-A1` (Status: Proposed for Confirmation):** Add `1` companion table (`review_unit_proofs`, `KERNEL_V16_TABLE_COUNT = 85`) in `KERNEL_V16_DDL` and reuse `org_policy_state` (`KERNEL_V8_DDL`). Keep `review_units` untouched for `N-1` readers.
* **`OQ-A2` (Status: Proposed for Confirmation):** Allocate `4` opcodes in `REVIEW_RANGE` (`0x0DD9..=0x0DDB`, `0x0DDD`) and drop `0x0DDC`. Return `WalkthroughPayload` inline in `0x0DD9`; keep `0x0DDC` and `0x0DDE..=0x0DDF` free.

## Critical User Journeys (CUJs)

### CUJ 1: Collapsed Proof Receipt for Mechanical Refactor

* **Given:** A change contains a `14`-file rename and documentation edit. `graph_completeness` equals `Exact`, protected-path hits equal `0`, dropped assertions equal `0`, and `Lane0` checks pass.
* **When:** A developer runs `srx review` or opens `GET /review` in `Web 0 B JS`.
* **Then:** The item appears collapsed under **`Auto-Verified`** with a `1–2` line proof receipt (proven claim, unverified assumptions, expand control). The developer runs `srx review show --cleared <id>` to inspect the full diff. During shadow soak, merge still requires `srx review batch-approve` or the `Web 0 B JS` batch-approve form.

### CUJ 2: `< 30 s` Failure Walkthrough or Escalation Path

* **Given:** An agent edits a shared parser that `srx-policy` calls, or `graph_completeness` returns `Partial`.
* **When:** The worker evaluates the edit against recent commits that share a symbol cone.
* **Then:** The item moves to **`Walkthrough Required`** with a one-sentence trigger (for example: *"Reverse call graph reaches `srx-policy`; graph is incomplete."*). `CMD_REVIEW_PROOF_GET` returns a redacted `WalkthroughPayload` inline. `Counterexample` shows concrete input, `<= 5` causal milestones, expected versus actual output, and `replay_argv`; `EscalationPath` covers cases with no witness. Dispositions are `FixCode`, `AcceptRisk` (with reason and expiration timestamp `<= 30 d`), or `BreakGlass` (with reason). `Web 0 B JS` uses `<details>`/`<summary>`, `?step=N`, and cookie-authenticated CSRF `<form method="POST">` endpoints.

### CUJ 3: Split-Commit Defense Across Parallel Agents

* **Given:** Parallel agents submit small edits to a shared authentication helper, and human review load reaches `5` (`>= 5`).
* **When:** A sixth item enters the queue or `LocalRefineryQueue` checks the symbol cone.
* **Then:** Overlap checks across `file_edit_intents`, `semantic_conflict_snapshots`, and the `7`-day SQL query escalate the union to **`Walkthrough Required`**. `srxd` sets `dispatch_paused = true` and pauses new non-remediation agent tasks until review load drops below `5`. Remediation tasks bound to an active `FixCode` review ID continue.

### CUJ 4: Emergency Freeze and Forensic Export

* **Given:** A `P0` incident traces back to a review item marked `AutoVerified`.
* **When:** An operator runs `srx review freeze-autoclear --reason INC-42 --scope global` and `srx diag incident <review_id>` (or `SystemicFaultStreak` trips on a confirmed P0/P1 escape).
* **Then:** `Lane::Control` (`0x0DDB`) executes in `< 5 s` without a `srxd` restart. It increments `org_policy_state.policy_epoch` and sets `freeze_active = 1`. Every cached `AutoVerified` approval becomes stale on clearance check while deterministic `SqliteVerifyCache` tool runs stay warm. Future items default to `WalkthroughRequired`. `srx diag incident <review_id>` writes a redacted offline JSON bundle in `< 5 s`.

---

## Technical Plan (Architecture)

### 1. Component Topology and Worker IPC Seam

`RFC-A` keeps `44` Track A crates unchanged (`0` new crates, `0` upward `L0`–`L4` edges). Heavy graph and proof work runs inside the lazy `srx-verify` / `srx-index` worker process. `srxd` (`L0`) links zero `srx-vcs`, `srx-verify`, `srx-index`, or `srx-oracle` dependencies and stays sole writer to `srx-kernel.db`.

| Layer | Crate | Role in `RFC-A` | Cargo Dependency Constraint |
| :--- | :--- | :--- | :--- |
| `L0` | `srx-proto` | Wire DTOs, `EXT_CAP_REVIEW_PROOF_V1`, `4` opcodes | Zero internal deps above `L0` |
| `L0` | `srx-policy` | `srx.cedarschema`, `baseline.cedar`, `engine.rs`, `paths.rs` | `L0` per [design/rings.md](./rings.md) |
| `L0` | `srx-store` | `KERNEL_V16_DDL` (`review_unit_proofs`), `org_policy_state`, `audit_outbox` | Does not depend on `srx-verify` or `srx-index` |
| `L0` | `srxd` | IPC handlers, `Lane::Control` freeze, WIP backpressure, monotone tier join | Zero deps on `srx-verify`, `srx-index`, `srx-vcs`, `srx-oracle` |
| `L0` | `srx-kernel` | `ReviewProofExtV1` (`"srx_review_proof_v1"`) validator for `audit_events.ext_jcs` | `L0` per `tools/srx-xtask/src/arch.rs:29` and [design/rings.md](./rings.md) |
| `L1` | `srx-verify` | `evaluate_review_tier`, `build_walkthrough_payload`, `CacheKey` reuse | Depends on `srx-proto`, `srx-policy`, `srx-store`; not `srx-index` |
| `L2` | `srx-index` | Bounded reverse `GraphReachability` mapped to `srx_proto::GraphCompleteness` | Separate from `srx-verify` |
| `L1`/`L3` | `srx`, `srx-web` | Phase A1 `CLI` and `Web 0 B JS` clients | Talk to `srxd` over `UDS` only |

```mermaid
flowchart LR
    WORKER_IDX["Lazy Worker: L2 srx-index reverse SCIP query"]
    WORKER_VER["Lazy Worker: L1 srx-verify tier and walkthrough"]
    IPC["Worker IPC: srx-proto DTOs (fail closed on timeout)"]
    SRXD["L0 srxd: sole DB writer and monotone join"]
    KERNEL["L0 srx-kernel.db: review_unit_proofs, org_policy_state, audit_outbox"]
    AUDIT["Frozen srx-audit.db v1: audit_events.ext_jcs"]
    SURFACES["Phase A1 CLI and Web 0 B JS (L1/L3) over UDS"]

    WORKER_IDX --> WORKER_VER
    WORKER_VER --> IPC
    IPC --> SRXD
    SRXD --> KERNEL
    KERNEL --> AUDIT
    SRXD <--> SURFACES
```

Arrows in the diagram represent **runtime data flow over process IPC and storage**, not Cargo dependencies. Worker timeout or crash fails closed to `GraphCompleteness::Partial` and `ReviewTier::WalkthroughRequired`. `srxd` never holds the `kernel_db` mutex across worker IPC. When active items share a symbol cone, `srxd` applies a monotone `max_risk` lattice join over stored flags (`touches_protected_root`, `graph_completeness`, `assertions_dropped`, `obligation_kind`).

### 2. Shared `L0` Wire Contract (`crates/srx-proto/src/review.rs` and `version.rs`)

Crate-level `#![cfg_attr(not(feature = "std"), no_std)]` lives in `crates/srx-proto/src/lib.rs`, which re-exports `pub use review::*;`. All new enums implement `as_str(&self) -> &'static str` and `parse_str(&str) -> Option<Self>` to match SQLite `CHECK` labels (`ConflictState`, `GraphCompleteness`, `ConflictTier`, `EvalStatus`). All new structs use `#[serde(deny_unknown_fields)]`.

* **Decode and validation caps (`MAX_*` constants):** `MAX_TRIGGER_SENTENCE_BYTES = 256`, `MAX_CLAIM_PROVEN_BYTES = 256`, `MAX_DISPOSITION_REASON_BYTES = 1024`, `MAX_ASSUMPTION_ITEMS = 8`, `MAX_ASSUMPTION_ITEM_BYTES = 160`, `MAX_EVIDENCE_REFS = 32`, `MAX_WALKTHROUGH_STEPS = 5`, `MAX_WALKTHROUGH_FIELD_BYTES = 4096`, `MAX_WALKTHROUGH_TOTAL_BYTES = 32768`, `MAX_FREEZE_REASON_BYTES = 256`, `MAX_ACCEPT_RISK_TTL_NS = 30 * 86400 * 1_000_000_000`.
* **`ObligationKind`:** `FormatOnly`, `DocsOnly`, `ScipExactRename`, `DeterministicCheck`, `FormalProof`.
* **`EvidenceRefKind`:** `Lane0Mechanical`, `ScipGraph`, `FormalProof`, `DeterministicWitness`, `ContractCheck`, `CounterfactualReplay`.
* **`EvidenceRefStatus`:** `Passed`, `Failed`, `CounterexampleFound`, `Incomplete`, `Pending`.
* **`EvidenceRef`:** `{ kind: EvidenceRefKind, blake3_digest: [u8; 32], producer_tier: u8, status: EvidenceRefStatus, counterfactual_diff_digest: Option<[u8; 32]> }`.
  * `producer_tier` values: `0` = `Lane0`, `1` = `srx-verify`, `2` = `srx-oracle`, `3` = `Mandrh` (Phase 3).
  * `#[serde(default)]` aids JSON and audit tooling. Because Sharbh RPC uses positional binary `postcard`, `counterfactual_diff_digest` ships in the initial layout now to prevent a future wire break.
* **`ProofObligation`:** `{ obligation_id: [u8; 16], kind: ObligationKind, scope_symbol: String, satisfied: bool, evidence_refs: Vec<EvidenceRef>, assumption_summary: String }`.
* **`ReviewTier`:**
  * `AutoVerified` — Requires non-empty `obligations`. `Lane0` (`FormatOnly`, `DocsOnly`, `ScipExactRename`) or `FormalProof` against an `OperatorSigned` specification must satisfy every obligation. Graph must equal `Exact`, with zero protected-root hits, zero `unsafe` leaves, zero dropped assertions, and zero `CounterexampleFound` evidence.
  * `StandardReview` — Applies when deterministic checks pass with `Exact` graph, zero protected-root hits, zero `unsafe` leaves, and zero `CounterexampleFound`, but `AutoVerified` criteria do not hold.
  * `WalkthroughRequired` — Applies when `obligations` is empty or any protected root or `unsafe` leaf is hit. Also applies when `graph_completeness != Exact`, `assertions_dropped == true`, any `CounterexampleFound` exists, or cone overlap escalates risk.
* **`ReviewDisposition`:** `FixCode`, `AcceptRisk { reason: String, expires_ns: i64 }`, `BatchApprove`, `BreakGlass { reason: String }`. (Defer `NarrowPrecondition` to `RFC-B`.)
* **`ReviewReceiptCard`:** `{ review_id: [u8; 16], tier: ReviewTier, trigger_sentence: String, claim_proven: String, unverified_assumptions: Vec<String>, batch_approval_required: bool, policy_epoch: u64, effective_frozen: bool }`.
* **`CounterexampleCard`:** `{ card_id: [u8; 16], concrete_input: String, state_steps: Vec<String>, expected: String, actual: String, replay_argv: Vec<String>, anchor_digest: [u8; 32] }`. Reject `state_steps.len() > 5` on decode.
* **`WalkthroughPayload`:** Tagged enum `Counterexample(CounterexampleCard)` | `EscalationPath { entry_symbol: String, protected_root: Option<String>, call_chain_summary: String, missing_edge_reason: String }`.
* **Request and response DTOs:**
  * `ReviewProofGetReq`: `{ review_id: [u8; 16] }`.
  * `ReviewProofGetResp`: `{ receipt: ReviewReceiptCard, obligations: Vec<ProofObligation>, walkthrough: Option<WalkthroughPayload>, walkthrough_cas_blake3: Option<[u8; 32]>, global_epoch: u64, repo_epoch: u64, proof_bundle_blake3: [u8; 32], wave_digest: [u8; 32] }`. (`wave_digest` is computed at read time and is not stored.)
  * `ReviewDecideReq`: `{ review_id: [u8; 16], disposition: ReviewDisposition, expected_global_epoch: u64, expected_repo_epoch: u64, expected_tier: ReviewTier, expected_proof_bundle_blake3: [u8; 32], expected_wave_digest: [u8; 32] }`.
  * `ReviewFreezeReq`: `{ scope_id: String, reason: String }` (`scope_id` is `"autoclear:global"` or `"autoclear:<repo_id>"`; `reason` is `1..=256` bytes, no control characters, redacted by `LinearSecretMatcher`).
  * `ReviewQueueStatusResp`: `{ repo_id: String, pending_human_count: u32, max_pending_human: u32, dispatch_paused: bool, global_epoch: u64, repo_epoch: u64, effective_frozen: bool, auto_merge_allowed: bool }`.

**Capability negotiation:** Add `pub const EXT_CAP_REVIEW_PROOF_V1: &str = "review_proof_v1";` as a UTF-8 token inside `EXT_TAG_CAP_EXT_V2 = 0x0009` (`encode_cap_ext_v2` / `decode_cap_ext_v2`, max `64` tokens, `4 KiB`). Primary `u64` `CapFlags` keeps all `14` free bits (`1 << 50..=63`) untouched. When a peer omits `"review_proof_v1"`, `srxd` downgrades cleanly to [ADR-0040](../adr/0040-convergence.md) review responses without proof cards.

**Opcode allocation (`pub mod rpc_kind` in `crates/srx-proto/src/version.rs`):** `REVIEW_RANGE` covers `0x0DD0..=0x0DDF`. Prior opcodes `0x0DD0..=0x0DD8` supply queue lists, and `CMD_RECEIPT_FETCH = 0x0DD4` serves typed `ReceiptBlobV1` only. `RFC-A` allocates `4` opcodes and drops `0x0DDC` (`0x0DDC`, `0x0DDE..=0x0DDF` remain free):

| Opcode | Name | Lane | SocketPlane | Role |
| :--- | :--- | :--- | :--- | :--- |
| `0x0DD9` | `CMD_REVIEW_PROOF_GET` | `Lane::Review` | `Client` / `Admin` (deny `Worker`) | Return `ReviewProofGetResp` with inline redacted `WalkthroughPayload` (`<= 32 KiB`). |
| `0x0DDA` | `CMD_REVIEW_DECIDE` | `Lane::Serial` | `Client` / `Admin` (`BreakGlass` requires `Admin`) | Run atomic CAS disposition update and enqueue `audit_outbox`. |
| `0x0DDB` | `CMD_REVIEW_FREEZE_AUTOCLEAR` | `Lane::Control` | `Client` / `Admin` (deny `Worker`) | Increment `org_policy_state.policy_epoch` and `freeze_epoch`, and set `freeze_active = 1` in `< 5 s`. |
| `0x0DDD` | `CMD_REVIEW_QUEUE_STATUS` | `Lane::Review` | `Client` / `Admin` (deny `Worker`) | Return queue counts, epochs, freeze state, and `dispatch_paused`. |

In `crates/srxd/src/rpc_lanes.rs`, place explicit match arms for `0x0DDA => Self::Serial` and `0x0DDB => Self::Control` **before** `REVIEW_RANGE_START..=REVIEW_RANGE_END => Self::Review`. `Lane::Control` (`4` permits) prevents stalled serial RPCs from blocking emergency freezes. Reads on `0x0DD9` and `0x0DDD` join `org_policy_state` inside a short SQLite read snapshot so they stay coherent with `0x0DDA` and `0x0DDB`.

### 3. Additive `KERNEL_V16_DDL` (`84 -> 85` Tables) and Transactional Audit

Keep `review_units` untouched for `N-1` readers. Keep `srx-audit.db` frozen at `user_version = 1` (`7` `STRICT` tables, `14` `ABORT` triggers). Do **not** add `review_autoclear_state`; reuse `org_policy_state` (`KERNEL_V8_DDL`, already protected by `trg_org_policy_state_no_delete`) under canonical `org_scope` values `"autoclear:global"` and `"autoclear:<repo_id>"`.

Add `KERNEL_V16_USER_VERSION = 16`, `KERNEL_V16_TABLE_COUNT = 85`, and `KERNEL_V16_DDL` in `crates/srx-store/src/ddl.rs` (use `CREATE TABLE` without `IF NOT EXISTS` to match rollback semantics):

1. **Table `review_unit_proofs` (`STRICT`):**
   * `review_id BLOB PRIMARY KEY CHECK (length(review_id) = 16) REFERENCES review_units(review_id) ON DELETE CASCADE`
   * `repo_id TEXT NOT NULL`
   * `obligation_kind TEXT NOT NULL CHECK (obligation_kind IN ('FormatOnly','DocsOnly','ScipExactRename','DeterministicCheck','FormalProof'))`
   * `tier TEXT NOT NULL CHECK (tier IN ('AutoVerified','StandardReview','WalkthroughRequired'))`
   * `trigger_sentence TEXT NOT NULL CHECK (length(trigger_sentence) <= 256)`
   * `touches_protected_root INTEGER NOT NULL DEFAULT 0 CHECK (touches_protected_root IN (0, 1))`
   * `graph_completeness TEXT NOT NULL CHECK (graph_completeness IN ('Exact','Partial','Truncated','UnsupportedLang'))`
   * `assertions_dropped INTEGER NOT NULL DEFAULT 0 CHECK (assertions_dropped IN (0, 1))`
   * `proof_bundle_cas_blake3 BLOB NOT NULL CHECK (length(proof_bundle_cas_blake3) = 32)` (pinned in `cas_pins` with `REVIEW_UNIT_PROOF_CAS_OWNER_KIND = "review_unit_proof"`)
   * `walkthrough_cas_blake3 BLOB NULL CHECK (walkthrough_cas_blake3 IS NULL OR length(walkthrough_cas_blake3) = 32)`
   * `policy_epoch INTEGER NOT NULL CHECK (policy_epoch >= 1)` (stores `repo_epoch`; `global_epoch` lives in `org_policy_state` under `"autoclear:global"`)
   * `disposition TEXT NULL CHECK (disposition IS NULL OR disposition IN ('FixCode','AcceptRisk','BatchApprove','BreakGlass'))`
   * `disposition_reason TEXT NULL CHECK (disposition_reason IS NULL OR length(disposition_reason) <= 1024)`
   * `expires_ns INTEGER NULL` (Unix UTC nanoseconds)
   * `actor_id TEXT NULL`
   * `audit_event_id BLOB NULL CHECK (audit_event_id IS NULL OR length(audit_event_id) = 16)`
   * `updated_ns INTEGER NOT NULL`
   * Conditional `CHECK`s: require non-empty `disposition_reason` for `AcceptRisk` and `BreakGlass`; require non-null `expires_ns` for `AcceptRisk` with `expires_ns > updated_ns` and `expires_ns <= updated_ns + 2592000000000000` (`30` days).
   * Indexes: `idx_review_unit_proofs_open` on `(repo_id, tier, updated_ns) WHERE disposition IS NULL` and `idx_review_unit_proofs_recent` on `(repo_id, updated_ns)`.
2. **Monotonic trigger on `org_policy_state`:** Add `trg_org_policy_state_autoclear_monotonic` (`BEFORE UPDATE` on `org_policy_state WHEN OLD.org_scope LIKE 'autoclear:%'`) to abort any update where `NEW.policy_epoch < OLD.policy_epoch` or `NEW.freeze_epoch < OLD.freeze_epoch`. Seed `"autoclear:global"` lazily on first freeze or during migration.

**Materialized projection and atomic audit:** `review_unit_proofs` stores the latest materialized state only. Every `CMD_REVIEW_DECIDE` and `CMD_REVIEW_FREEZE_AUTOCLEAR` mutation runs inside one `IMMEDIATE` transaction that updates `srx-kernel.db` and writes to `srx-kernel.db::audit_outbox`. Because `audit_outbox` has no `ext_jcs` column (`ddl.rs:1211–1219`), `AuditStore::append_idempotent` (`audit_db.rs:2840–2843`) currently passes `"{}"`, and `normalize_ext_jcs` (`audit_db.rs:2772–2799`) allows only `FINOPS_EXT_JCS_KEY` and `ASSURANCE_EXT_JCS_KEY`, update `audit_db.rs` and `outbox.rs` to extract the `"srx_review_proof_v1"` object from `payload_jcs` and pass it into `append_event_with_ext` (`MAX_AUDIT_EXT_JCS_BYTES = 64 KiB`). Do **not** alter `audit_outbox` DDL or `verify_receipts.ext_jcs` (`VerifyReceiptCasPointer` enforces `#[serde(deny_unknown_fields)]`, `4 KiB` cap). Escape breakers write to `breaker_events` with `BreakerKind::SystemicFaultStreak` and `scope_id = "autoclear:<repo_id>"` (or `"autoclear:global"`). A fault counts when a post-merge P0 or P1 incident links to an `AutoVerified` `review_id`.

**CAS quota and pin lifecycle:** Use `cas_pins.pinned_ns` plus terminal disposition to release pins after `30` days (`AutoVerified`) or `90` days (`WalkthroughRequired`). Quota GC in `crates/srxd/src/review.rs` keeps `CAS` at `<= 2 GiB`, skips active pins, and emits `CasEvicted` in `srx diag incident` when an expired blob is absent. Keep compact hash digests permanently in `srx-audit.db` v1.

**Migration backup and `N-1` rollback:** Write `MIGRATION_BACKUP_PATH_KEY` and `MIGRATION_COMPLETED_NS_KEY` (module-private constants in `kernel_db.rs:51–52`) inside the `v15 -> v16` transaction. Extend `try_cow_clone_pre_ddl_backup` (`kernel_db.rs:283–310`) to call `sync_all()` on the `.pre-v16.bak` descriptor before migration; fail closed on error. `srx-store` refuses to open a database when `user_version > KERNEL_SCHEMA_VERSION`. To roll back after `v16` commits: stop `srxd`, remove `-wal` and `-shm`, rename `.pre-v16.bak` to `srx-kernel.db`, and start the `N-1` binary. That restore drops rows written after upgrade.

### 4. Soundness Mechanics

1. **Clearance freshness (no `CacheKeyV2`):** Keep `SqliteVerifyCache` keyed by current `CacheKey` (`crates/srx-verify/src/types.rs:28–34`). Do **not** add `CacheKeyV2`, because `crates/srx-verify/src/replay_tape.rs:14, 253` already owns `VERIFY_CACHE_V2_PREFIX = "verify_cache/v2"` and `verify_cache_v2_key`. Policy freezes change clearance, not deterministic tool outputs. Enforce `effective_epoch = (global.policy_epoch, repo.policy_epoch)` and `effective_frozen = global.freeze_active || repo.freeze_active` solely on review clearance. `CMD_REVIEW_DECIDE` checks `(expected_global_epoch, expected_repo_epoch, expected_tier, expected_proof_bundle_blake3, expected_wave_digest)` inside one `IMMEDIATE` transaction to block TOCTOU races.
2. **Bounded reverse `SCIP` and `GraphCompleteness` reconciliation:** Reuse `CodeGraphQueryKind::GraphReachability` in `crates/srx-index/src/types.rs`. Map `srx_index::types::GraphCompleteness` onto `srx_proto::review::GraphCompleteness`: `Complete -> Exact`, `Partial -> Partial`, `Stale -> Partial`, and unindexed languages -> `UnsupportedLang`. Reuse the conservative fail-closed semantics of `evaluate_sca_reachability` (`crates/srx-verify/src/advisory.rs`). Bound traversal with `max_depth = 16`, `max_nodes = 4_096`, `timeout_ms = 500`, and a cycle guard; overflow emits `Truncated`.
3. **Expanded protected roots (`crates/srx-policy/src/paths.rs`):** Extend `is_protected_path` to cover `srx-policy`, `srx-sandbox`, `srx-proto`, `srx-store`, `srx-vcs`, `srxd`, `srx-verify`, `srx-oracle`, `srx-kernel`, `srx-sys`, `srx-web`, `Cargo.toml`, `Cargo.lock`, `deny.toml`, `build.rs`, `.githooks/`, `.agents/`, `.srx/`, CI workflows, DDL migrations, `unsafe` leaves, and public contract boundaries (`pub`, `serde`, `#[test]`, `dyn Trait`, macros, `#[cfg(...)]`).
4. **Cone overlap without caller-supplied `wave_id`:** Do not store a spoofable caller `wave_id`. Use `file_edit_intents` (`KERNEL_V2_DDL`) for pre-diff overlap warnings, `semantic_conflict_snapshots` (`KERNEL_V15_DDL`) for post-diff symbol-key union, and a bounded SQL query over recent `review_unit_proofs` (`WHERE repo_id = ? AND updated_ns >= now_ns - 604800000000000 LIMIT 256`).
5. **WIP backpressure (`MAX_PENDING_HUMAN_REVIEWS = 5`):** Scope counts per `(repo_id, operator_id)`. Count `StandardReview`, `WalkthroughRequired`, and shadow-soak `AutoVerified` items with `batch_approval_required = true`. Pause new agent dispatch at `>= 5` and resume below `5`, with atomic check-and-reserve inside `srx-kernel.db` (error code `ReviewQueuePaused`). Exempt remediation tasks bound to an active `FixCode` review ID.
6. **Read-only cohort shadow soak and `SCOPE` learning loop:** Compute soak readiness with a read-only SQL `GROUP BY obligation_kind` query over `review_unit_proofs` joined with `srx-audit.db::breaker_events` (zero mutable counters, zero `increment_shadow_soak_units`). Require `>= 30` distinct UTC days with merged reviews, `>= 500` merged items in each `ObligationKind` cohort, and `0` P0 or P1 escapes. Expand `1-in-N` `AutoVerified` items as uncollapsed canaries during soak. Check `AcceptRisk.expires_ns` at read time so expired rows return to `WalkthroughRequired`. Route normalized recurring `FixCode` and `AcceptRisk` signatures into `rule_rejection_counts` and `review_dismissed_feedback` as rule *proposals* for human sign-off.
7. **Redacted `WalkthroughPayload`:** Derive `CounterexampleCard` only from `Bucket::Deterministic` witnesses (`proptest`, `cvc5`, `Miri`, `tpbt1_`/`tpbt2_`). Project `<= 5` deterministic causal transition milestones inline (trigger input, last valid invariant, first divergence, failing assertion, concrete delta); store the full shrunk witness in `CAS`. Emit `EscalationPath` for `Partial`, `Truncated`, `UnsupportedLang`, or protected-root hits with no failing witness. Run `LinearSecretMatcher::redact`, reject `is_invisible_or_control` / `BiDi` characters, strip blind `srx-oracle` holdout fields (`oracle_view == AuthorView`), use argv vector `replay_argv`, and enforce `<= 4 KiB` per field / `<= 32 KiB` total. Mark unanchored LLM text as `AI Review Notes`; block it from clearing obligations.
8. **Fail-closed `Cedar` policy (`srx.cedarschema`, `baseline.cedar`, `engine.rs`):** `baseline.cedar` ends with `@id("base-permit-safe-defaults") permit (principal, action, resource);`. Declare actions `AutoMergeReview`, `DecideReview`, `BreakGlassReview`, and `FreezeAutoclear` plus `SecurityContext` fields in `srx.cedarschema:10`. Mirror them in Rust `PolicyContext` (and sidecar structs) in `engine.rs`. `build.rs` validates all policies under `ValidationMode::Strict`. In Phase A1, add `@id("inv-review-*")` `forbid` rules. Deny `AutoMergeReview` unconditionally. Deny `Srx::Agent`, `Srx::Worker`, `Srx::Plugin`, `TvKiosk`, `Observer`, and `KioskViewer` on all mutation actions. `BreakGlass` requires `SocketPlane::Admin` and overrides `dispatch_paused` only. Phase A2 adds `OperatorSigned` opt-in allowlist rules and `UnfreezeAutoclear` with `inv-8` remote biometric checks.

### 5. Two-Vocabulary UX and Six-Surface Parity

| Engine Identifier (`--verbose` / `--json`) | Developer Label (Default Surfaces) |
| :--- | :--- |
| `ReviewUnit` | **review item** |
| `AutoVerified` / `StandardReview` / `WalkthroughRequired` | **Auto-Verified** / **Standard Review** / **Walkthrough Required** |
| `ReviewReceiptCard` | **proof receipt** |
| `WalkthroughPayload` (`CounterexampleCard` / `EscalationPath`) | **failure walkthrough** |
| Unanchored LLM note | **AI Review Notes** |
| `dispatch_paused` / `pending_human_count` | **review load** |

* **`CLI` (Phase A1 — `crates/srx/src/main.rs`, `review.rs`, `diag.rs`):**
  * `srx review [--repo <id>] [--cursor <tok>] [--limit <n>]` (list 3-tier queue via `0x0DD0..=0x0DD8` plus `0x0DD9`/`0x0DDD`)
  * `srx review show --cleared <id>`
  * `srx review decide <id> --disposition <fix-code|accept-risk|batch-approve|break-glass> [--reason <text>] [--expires-ns <i64>]`
  * `srx review batch-approve [--repo <id>]`
  * `srx review freeze-autoclear --reason <text> [--scope <global|repo_id>]`
  * `srx diag incident <review_id>` (writes redacted offline JSON bundle in `< 5 s`)
  * Add global `--verbose` and `--json` flags; exit non-zero deterministically in non-TTY mode.
* **`Web 0 B JS` (Phase A1 — `crates/srx-web/src/lib.rs`, `server.rs`, `review.rs`):**
  * Routes: `GET /review`, `GET /review/<id>?step=N`, `POST /review/<id>/decide`, `POST /review/batch-approve`, `POST /review/freeze-autoclear` (`303 See Other` PRG redirects).
  * Emit `document_headers()` (`DOCUMENT_CSP` `script-src 'none'`, `Referrer-Policy: no-referrer`, zero `<script>`, zero inline `style=`). Escape all HTML and `BiDi` characters.
  * Auth: native HTML `<form method="POST">` cannot attach `Authorization: Bearer`. Use `HttpOnly; SameSite=Strict` session cookies plus a hidden per-form CSRF token. Check `Origin` / `Sec-Fetch-Site` and loopback `Host` (`127.0.0.1:<port>`, `[::1]:<port>`, `localhost:<port>`). Validate single-use `srx-kernel.db::approval_nonces` with a deterministic review-session UUID (`session_id` is `NOT NULL`). Update `crates/srx-web/src/security.rs:382` to separate server-set `HttpOnly` cookies from forbidden JS `document.cookie` (`csp.rs:31–42`). Enforce fail-closed auth on `GET` and `POST`: return `401` (`WebError::Unauthorized`) or `403`. Reserve `Bearer` for non-browser clients.
* **`TUI` (Phase A2):** `/review` view route with daemon bridge (`j`/`k` items, `n`/`p` steps, `e` toggle cleared diff, `d` disposition prompt).
* **`Desktop GUI` (Phase A2):** Native `GPUI` collapsible `Auto-Verified` drawer with **proof receipt**, batch-approve button, side-by-side **failure walkthrough**, and `TvKioskReadOnly` guard.
* **`Mobile` (Deferred):** Frozen `SRX_MOBILE_ABI_VERSION = 1` (`8` C-ABI symbols); walkthrough payloads fit inside current `postcard` frames.
* **`TV` (Read-Only):** `TvKioskReadOnly` wallboard displays tier counts and freeze status only; all mutation actions fail closed.

## Non-Functional Requirements

* **Security and Policy:** `Bucket::NonDeterministic` never satisfies `ProofObligation` or lowers `ReviewTier`. `Cedar` enforces deny-wins on `protectedPath`, `AssertionBalanceGate`, and Phase A1 `AutoMergeReview` block. Zero blind `srx-oracle` holdout bytes enter `WalkthroughPayload` or `srx diag incident`.
* **Performance and Memory (`16 GiB` Laptop):** `srxd` stays `< 50 MiB` idle RSS (zero heavy parser or graph dependencies linked). `srx review freeze-autoclear` and `srx diag incident` finish in `< 5 s` offline. Proof `CAS` uses `<= 2 GiB` LRU quota with pin-TTL release.
* **Rollout and Rollback:** Additive `KERNEL_V16_DDL` keeps `N-1` `review_units` reads intact. `.pre-v16.bak` stays retained `>= 24 h` for manual `N-1` restore. Auto-clear rollback uses `srx review freeze-autoclear` in `< 5 s` without a `srxd` restart.

## Alternatives Considered

### Alternative A: Monolithic `v0.3.0` RFC

* **Pros:** One header covers twins, cross-repo contracts, and review units.
* **Cons:** Couples low-risk review UX (`RFC-A`) to multi-repo invalidation (`RFC-B`) and VM snapshots (`RFC-C2`), and creates a dependency on Proposed [ADR-0038](../adr/0038-frontier.md).
* **Reason for Rejection:** Splitting behind one `L0` `ProofObligation` / `EvidenceRef` seam lets `RFC-A` ship on [ADR-0040](../adr/0040-convergence.md) without waiting on `ADR-0038` or `Mandrh`.

### Alternative B: Auto-Clear Behavioral Edits on `DynamicTest` or Diff Size

* **Pros:** Collapses more pull requests before a shadow soak finishes.
* **Cons:** `DynamicTest` proves only exercised cases. Diff-size thresholds miss transitive call-graph regressions and allow split-commit bypasses.
* **Reason for Rejection:** This approach weakens epistemic rigor and lets unverified edits reach protected roots. `AutoVerified` requires `Lane0` proof or `FormalProof` against `OperatorSigned` specifications, plus a `30`-day / `>= 500`-item cohort soak.

### Alternative C: Numeric Review-Budget Point Scores

* **Pros:** Produces one sortable scalar across different pull requests.
* **Cons:** Arbitrary weights reduce auditability, allow split-commit threshold gaming, and block urgent outage fixes.
* **Reason for Rejection:** Discrete tiers, cone-overlap checks, and audited `BreakGlass` give clear triggers and safe outage overrides.

### Alternative D: Alter `review_units` or Add `review_autoclear_state` / Second Audit DB

* **Pros:** Places fields inline on `review_units` or isolates audit writes in a new file.
* **Cons:** Mutating `review_units` breaks `N-1` readers. A second SQLite audit database breaks single-WAL atomicity with `srx-kernel.db::audit_outbox`. `review_autoclear_state` duplicates `org_policy_state`.
* **Reason for Rejection:** One additive table (`review_unit_proofs`), reused `org_policy_state`, and `audit_outbox -> audit_events.ext_jcs` keep dual-database divergence at zero and preserve `N-1` reads.

### Alternative E: Consume Primary `u64` `CapFlags` Bits or Open `0x0DF0`

* **Pros:** Avoids reading the extended capability `TLV` during handshake.
* **Cons:** Primary `u64` `CapFlags` has only `14` free bits (`50..=63`). `0x0DF0..=0x0DFF` is the final free `16`-opcode block before `DRIVE_RANGE` (`0x0E00..=0x0EFF`).
* **Reason for Rejection:** A UTF-8 token in `EXT_TAG_CAP_EXT_V2 = 0x0009` and `4` opcodes (`0x0DD9..=0x0DDB`, `0x0DDD`) preserve unused opcode capacity through `v1.0.0`.

### Alternative F: Mandatory Click-Through Wizards or Unanchored LLM Summaries

* **Pros:** Forces users to click past warnings and prints fluent prose.
* **Cons:** Passive checkboxes trigger approval fatigue. Unanchored LLM prose can invent causes detached from deterministic witnesses. Stateful wizards break `Web 0 B JS`.
* **Reason for Rejection:** `WalkthroughPayload` cards grounded in `Bucket::Deterministic` witnesses with explicit dispositions provide functional parity across `CLI`, `Web 0 B JS`, and Phase A2 surfaces.

### Alternative G: New `srx-review` Crate or `prangri` Domain Widgets

* **Pros:** Isolates review code in a separate Cargo package.
* **Cons:** Breaks the `44`-crate Track A ceiling ([ADR-0034](../adr/0034-rings.md)) and leaks domain logic into `prangri` ([ADR-0009](../adr/0009-shulini.md)).
* **Reason for Rejection:** Every `RFC-A` seam fits inside current Track A crates.

## Research Evidence Base

*Relation labels:* `adopt` = implement mechanism directly; `threat` = mitigate identified risk; `validate` = align design loop with published result.

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` enforces deny-wins auto-clear eligibility and mutation blocks. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` separates untrusted data from control actions for redacted walkthroughs. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Reward-hacking risks motivate cone-overlap checks and cohort shadow soak. |
| [`2512.15374v3`](https://arxiv.org/abs/2512.15374v3) | `validate` | [memory](../research/memory.md) | `SCOPE` guides routing human dispositions into `rule_rejection_counts` proposals. |

## Detailed Implementation Plan

All paths are relative to the repository root. This plan adds `0` new crates (`44` Track A crates unchanged).

### Phase A1 — Shadow-Soak MVP Target Files

1. **[`crates/srx-proto/src/review.rs`](../crates/srx-proto/src/review.rs) (Modify):** Add `ObligationKind`, `EvidenceRefKind`, `EvidenceRefStatus`, `EvidenceRef`, `ProofObligation`, `ReviewTier`, `ReviewDisposition` (no `NarrowPrecondition`), `ReviewReceiptCard`, `CounterexampleCard` (`replay_argv`), `WalkthroughPayload`, `ReviewProofGetReq`, `ReviewProofGetResp`, `ReviewDecideReq` (CAS fields), `ReviewFreezeReq`, `ReviewQueueStatusResp`, `as_str()`/`parse_str()`, and `MAX_*` constants.
2. **[`crates/srx-proto/src/version.rs`](../crates/srx-proto/src/version.rs) (Modify) & [`crates/srx-proto/tests/convergence_wire.rs`](../crates/srx-proto/tests/convergence_wire.rs) (Modify):** Add `pub const EXT_CAP_REVIEW_PROOF_V1: &str = "review_proof_v1";`. Add `CMD_REVIEW_PROOF_GET = 0x0DD9`, `CMD_REVIEW_DECIDE = 0x0DDA`, `CMD_REVIEW_FREEZE_AUTOCLEAR = 0x0DDB`, and `CMD_REVIEW_QUEUE_STATUS = 0x0DDD` inside `pub mod rpc_kind`. Test token round-trip and disjointness.
3. **[`crates/srx-policy/schema/srx.cedarschema`](../crates/srx-policy/schema/srx.cedarschema), [`crates/srx-policy/policies/baseline.cedar`](../crates/srx-policy/policies/baseline.cedar), [`crates/srx-policy/src/engine.rs`](../crates/srx-policy/src/engine.rs), & [`crates/srx-policy/src/paths.rs`](../crates/srx-policy/src/paths.rs) (Modify):** Declare `AutoMergeReview`, `DecideReview`, `BreakGlassReview`, and `FreezeAutoclear` plus `SecurityContext` fields. Add `@id("inv-review-*")` `forbid` rules passing `ValidationMode::Strict`. Expand `is_protected_path` roots in `paths.rs`.
4. **[`crates/srx-kernel/src/audit.rs`](../crates/srx-kernel/src/audit.rs) (Modify):** Define `ReviewProofExtV1` (`"srx_review_proof_v1"`) with `merge_into_ext_jcs` and `extract_from_ext_jcs` helpers matching `FinOpsExtV1` and `AssuranceExtV1`.
5. **[`crates/srx-store/src/ddl.rs`](../crates/srx-store/src/ddl.rs), [`crates/srx-store/src/kernel_db.rs`](../crates/srx-store/src/kernel_db.rs), [`crates/srx-store/src/outbox.rs`](../crates/srx-store/src/outbox.rs), [`crates/srx-store/src/audit_db.rs`](../crates/srx-store/src/audit_db.rs), [`crates/srx-store/src/lib.rs`](../crates/srx-store/src/lib.rs), [`crates/srx-store/tests/schema_freeze.rs`](../crates/srx-store/tests/schema_freeze.rs), & [`crates/srx-store/tests/kernel_v15.rs`](../crates/srx-store/tests/kernel_v15.rs) (Modify):** Add `KERNEL_V16_USER_VERSION = 16`, `KERNEL_V16_TABLE_COUNT = 85`, `KERNEL_V16_DDL` (`review_unit_proofs` plus `trg_org_policy_state_autoclear_monotonic`), `REVIEW_UNIT_PROOF_CAS_OWNER_KIND`, `sync_all()` on `.pre-v16.bak`, and `lib.rs` re-exports. Update `outbox.rs` and `audit_db.rs` to extract `"srx_review_proof_v1"` from `payload_jcs` into `append_event_with_ext` and allowlist `REVIEW_PROOF_EXT_JCS_KEY` in `normalize_ext_jcs`. Update pinned version checks in `schema_freeze.rs` and `kernel_v15.rs`.
6. **`crates/srx-verify/src/review_proof.rs` (Create) & [`crates/srx-verify/src/lib.rs`](../crates/srx-verify/src/lib.rs) (Modify):** Implement `evaluate_review_tier(obligations: &[ProofObligation], protected_hits: &[String], unsafe_leaf: bool, completeness: srx_proto::GraphCompleteness, assertions_dropped: bool, cone_overlap: bool) -> (ReviewTier, String)` (first triggered rule selects `trigger_sentence` in deterministic severity order) and `build_walkthrough_payload(...) -> WalkthroughPayload` with redaction and `<= 32 KiB` bounds. Keep `SqliteVerifyCache` on [`crates/srx-verify/src/types.rs`](../crates/srx-verify/src/types.rs) `CacheKey`.
7. **[`crates/srx-index/src/lib.rs`](../crates/srx-index/src/lib.rs) & [`crates/srx-index/src/scip.rs`](../crates/srx-index/src/scip.rs) (Modify):** Expose `query_reverse_protected_reachability(symbols: &[String], protected_roots: &[String], limits: ReverseQueryLimits) -> (Vec<String>, srx_proto::GraphCompleteness)` reusing `CodeGraphQueryKind::GraphReachability` with `max_depth = 16`, `max_nodes = 4_096`, `timeout_ms = 500`, and cycle guard.
8. **[`crates/srxd/src/review.rs`](../crates/srxd/src/review.rs), [`crates/srxd/src/rpc_lanes.rs`](../crates/srxd/src/rpc_lanes.rs), & [`crates/srxd/src/lib.rs`](../crates/srxd/src/lib.rs) (Modify):** Route `0x0DDA => Lane::Serial` and `0x0DDB => Lane::Control` before `REVIEW_RANGE_START..=REVIEW_RANGE_END => Lane::Review`. Enforce `SocketPlane`, `IMMEDIATE` CAS transactions, `audit_outbox` enqueue, read-time `AcceptRisk` expiry, rolling-window cone check, monotone tier join, `MAX_PENDING_HUMAN_REVIEWS = 5` (`ReviewQueuePaused`), `SystemicFaultStreak`, and `cas_pins` TTL GC.
9. **[`crates/srx/src/main.rs`](../crates/srx/src/main.rs), [`crates/srx/src/review.rs`](../crates/srx/src/review.rs), & [`crates/srx/src/diag.rs`](../crates/srx/src/diag.rs) (Modify):** Add global `--verbose` flag, `srx review` default list view, `show --cleared <id>`, `decide` (`--disposition`, `--reason`, `--expires-ns`), `batch-approve`, `freeze-autoclear` (`--reason`, `--scope`), and `DiagAction::Incident` (`srx diag incident <review_id>`).
10. **[`crates/srx-web/src/lib.rs`](../crates/srx-web/src/lib.rs), [`crates/srx-web/src/server.rs`](../crates/srx-web/src/server.rs), [`crates/srx-web/src/security.rs`](../crates/srx-web/src/security.rs), & `crates/srx-web/src/review.rs` (Create):** Declare `pub mod review;`. Update `security.rs:382` to support server-set `HttpOnly; SameSite=Strict` cookies and CSRF tokens while `csp.rs` blocks JS `document.cookie`. Render `GET /review`, `GET /review/<id>?step=N`, and `POST` routes with `document_headers()`, `Host` allowlist, `approval_nonces`, `303 See Other`, `401`, and `403`.
11. **Tests (Create):**
    * `crates/srx-store/tests/kernel_v16.rs`: Assert `v15 -> v16` migration, `.pre-v16.bak` creation, `review_units` `N-1` reads, `CHECK` constraints, `trg_org_policy_state_autoclear_monotonic`, `user_version > 16` refusal, and `cas_pins` TTL GC.
    * `crates/srx-verify/tests/review_proof.rs`: Assert tier rules, empty-`obligations` fail-closed, `unsafe` leaf and `CounterexampleFound` escalation, `DynamicTest` denial, redaction, holdout stripping, and `<= 32 KiB` bounds.
    * `crates/srxd/tests/review_proof_rpc_e2e.rs`: Assert `Lane::for_kind` for `0x0DD9..=0x0DDB` and `0x0DDD` (and assert `0x0DDC` stays unassigned), CAS mismatch rejection, `audit_outbox` relay output to `audit_events.ext_jcs` with `"srx_review_proof_v1"`, `WIP >= 5` pause (`FixCode` exempt) and `< 5` resume, `< 5 s` `Lane::Control` freeze under serial stall, `SystemicFaultStreak`, and frozen `srx-audit.db` `user_version = 1`.
    * `crates/srx-web/tests/review_web_e2e.rs`: Assert `DOCUMENT_CSP` headers, `?step=N`, XSS/`BiDi` escaping, `401` unauthenticated, `403` unauthorized / bad CSRF / bad `Host`, `303` PRG redirect, and live `UDS` round-trip.
    * Add `srx-policy` strict validation and `srx-index` reverse `GraphReachability` tests inside each crate.

### Phase A2 — Post-Soak Target Files (After Shadow Soak Passes)

* [`crates/srx-tui/src/runtime.rs`](../crates/srx-tui/src/runtime.rs) plus daemon client bridge (`/review` route and `j`/`k`/`n`/`p`/`e`/`d` keybinding conflict check).
* [`crates/srx-ui/src/gpui/actions.rs`](../crates/srx-ui/src/gpui/actions.rs) plus daemon client bridge (collapsible drawer, batch approve, `TvKioskReadOnly` helper).
* `srx-policy` `OperatorSigned` allowlist rules and `UnfreezeAutoclear` (`inv-8` remote biometric ceremony).
* `srx test save-counterexample <id>` and enriched `srx diag incident` bundling.

### Verification Plan

* **Architecture and Docs:** `cargo xtask arch check --strict`, `cargo xtask docs check`, `cargo xtask research check`.
* **Phase A1 Suites:**
  * `cargo test -p srx-proto --test convergence_wire`
  * `cargo test -p srx-policy --lib`
  * `cargo test -p srx-kernel --lib audit`
  * `cargo test -p srx-store --test kernel_v16 --test schema_freeze --test kernel_v15`
  * `cargo test -p srx-verify --test review_proof`
  * `cargo test -p srx-index --lib`
  * `cargo test -p srxd --test review_proof_rpc_e2e`
  * `cargo test -p srx --bin srx review`
  * `cargo test -p srx-web --test review_web_e2e`
* **Lint:** `cargo clippy --no-deps -p srx-proto -p srx-policy -p srx-kernel -p srx-store -p srx-verify -p srx-index -p srxd -p srx -p srx-web --all-targets -- -D warnings`. When Phase A2 lands, add `-p srx-tui -p srx-ui --features gpui-headless`. Run `cargo deny check` when `cargo-deny` is available on `PATH` or in CI.
* **Shadow-Soak Exit Bar:** `>= 30` distinct active UTC days, `>= 500` merged items per `ObligationKind` cohort, `0` P0 or P1 escapes (define P0–P3 escape classes in the runbook), `< 5 s` offline `freeze-autoclear` and `srx diag incident` drill, and `srxd < 50 MiB` idle RSS.

---

<!-- Provenance: Structural draft produced with EGM and updated after Stage 5-9 review. -->
