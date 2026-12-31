# RFC-B: Cross-Repo Contracts and Expand-Migrate-Contract DAG

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Implemented (`7583cadf2`, `3828e4db3`, `3d52d4bd7`; `KERNEL_V17_DDL`, `87` tables)
* **Date:** `2026-12-30`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Predecessor Brief:** [Closed-Loop Reality-to-Proof ADE](./reality.md) | [Review Units (`RFC-A`)](./review.md)
* **References:** [Design Index](./README.md) | [Sharbh Concept](./sharbh.md) | [Convergence](./convergence.md) | [Five-Layer Architecture](./rings.md) | [Storage](./storage.md) | [Testing](./testing.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0026](../adr/0026-tdd.md) | [ADR-0028](../adr/0028-testing.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0036](../adr/0036-spaces.md) | [ADR-0040](../adr/0040-convergence.md) | [Workspace Rules](../AGENTS.md)

---

## Executive Summary

This specification defines **`RFC-B` (`B3-Contracts`)**, the second slice of [design/reality.md](./reality.md). It ships skew-safe cross-repository contract verification and staged `Expand -> Migrate -> Contract` DAG execution inside Sharbh. It builds directly on landed `RFC-A` (`design/review.md`, `KERNEL_V16_TABLE_COUNT = 85`, `EXT_CAP_REVIEW_PROOF_V1`) and [ADR-0040](../adr/0040-convergence.md).

Independent Git forges provide no distributed two-phase commit (`2PC`) across separate repositories. Force-pushes on protected `main` branches are banned. `RFC-B` replaces remote `2PC` with a local Copy-on-Write (`CoW`) overlay over `multi_repo_projects`, `N-1`/`N+1` compatibility checks, staging refs, and pre-verified compensating revert DAGs.

The design stays inside the `44` Track A crates (`0` new crates, `0` upward `L0`–`L4` edges). `srxd` links zero `srx-vcs`, `srx-verify`, `srx-index`, or `srx-oracle` dependencies. `srx-audit.db` stays frozen at `user_version = 1` (`7` `STRICT` tables, `14` `ABORT` triggers). `SRX_MOBILE_ABI_VERSION = 1` (`8` exported C-ABI symbols) stays unchanged.

Schema version `v17` adds `2` `STRICT` tables (`contract_batches` and `contract_batch_repos`). It raises `srx-kernel.db` from `85` to `87` tables. Wire negotiation uses one UTF-8 token (`EXT_CAP_CONTRACTS_V1 = "contracts_v1"`) inside `EXT_TAG_CAP_EXT_V2 = 0x0009`. It allocates `6` opcodes in the free tail of `SDLC_RANGE` (`0x0DE5..=0x0DEA`). Primary `u64` `CapFlags` keeps bits `1 << 50..=63` free.

### Key Terms and Acronyms

* **`2PC`:** Two-phase commit protocol across independent coordinators.
* **`ABI`:** Application binary interface shared across crates or repositories.
* **`CAS`:** Content-addressed storage keyed by BLAKE3 digest.
* **`CoW`:** Copy-on-write filesystem or workspace overlay.
* **`DAG`:** Directed acyclic graph of ordered repository stages.
* **`JCS`:** RFC 8785 JSON Canonicalization Scheme used in `audit_events.ext_jcs`.
* **`N-1` / `N+1`:** Producer and consumer skew matrix across adjacent releases.
* **`SCIP`:** Source Code Intelligence Protocol for cross-file symbol graphs.
* **`TLV`:** Tag-length-value handshake extension frame.
* **`UDS`:** Unix domain socket transport between local clients and `srxd`.
* **`Trika`:** The sibling repository suite: `sharbh`, `shulni`, and `prangri` (paired with `mandrh`).
* **`L0`–`L4`:** Sharbh crate layers from `L0` (micro-kernel) to `L4` (capability packs) per [ADR-0034](../adr/0034-rings.md).
* **`OID`:** Git object identifier (20-byte SHA-1 zero-padded to 32 bytes, or 32-byte SHA-256).
* **`PRG`:** Post/Redirect/Get pattern with HTTP `303 See Other`.
* **`CSRF`:** Cross-site request forgery protection token embedded in HTML forms.
* **`traceparent`:** W3C distributed trace header formatted as `00-<32hex>-<16hex>-<2hex>` (`55` ASCII bytes).

## The Problem

1. **Isolated CI misses cross-repo breaks:** A producer repository can pass local unit tests while it breaks downstream consumers. Module-level checks do not validate repository-level integration ([`2611.29942v1`](https://arxiv.org/abs/2611.29942v1)).
2. **Independent merge queues reject atomic rollbacks:** Separate Git remotes cannot commit or revert one multi-repo batch atomically. Partial lands leave skewed schemas and broken consumers.
3. **Cross-Trika evolution drifts silently:** Changes in `sharbh` wire DTOs (`srx-proto`) affect `mandrh` one-way consumers ([ADR-0033](../adr/0033-mandrh.md)). Local overlay tests are manual and unrecorded.
4. **Precondition narrowings lack a typed hook:** `RFC-A` deferred `ReviewDisposition::NarrowPrecondition` to `RFC-B`. Developers currently cannot narrow a contract precondition with an audited receipt.

## Goals

* **Zero new crates and zero upward edges:** Keep Track A at `44` crates with `srxd` free of `srx-vcs`, `srx-verify`, `srx-index`, and `srx-oracle`.
* **Reuse `RFC-A` and `ADR-0040` seams:** Emit `EvidenceRefKind::ContractCheck` digests into the shared `L0` `ProofObligation` / `EvidenceRef` seam. Reuse `ExportSignatureSnapshot`, `LocalRefineryQueue`, `VerifierBackend`, `multi_repo_projects`, and `cas_pins`.
* **Support priority contract targets first:** Verify `OpenAPI` and `Protobuf` schemas first, plus Cargo `[patch]` path overlays across `sharbh`, `mandrh`, `shulni`, and `prangri`. Offer one generic `VerifierBackend` command hook for other ecosystems.
* **Enforce 3-stage `Expand -> Migrate -> Contract` DAGs:** Require `N-1`/`N+1` dual-compatibility tests and a pre-verified compensating revert DAG before any stage advances to remote push.
* **Extend `RFC-A` with `NarrowPrecondition`:** Add `ReviewDisposition::NarrowPrecondition` with a required reason, bounded contract digest, and audited `srx_contract_v1` receipt.
* **Preserve frozen contracts:** Keep `srx-audit.db` at `user_version = 1`, `SRX_MOBILE_ABI_VERSION = 1`, and primary `u64` `CapFlags` bits `50..=63` free.
* **Enforce `16 GiB` laptop bounds and Two-Vocabulary UX:** Keep `srxd` under `50 MiB` idle RSS, `<= 2` concurrent verify leases, and `<= 4` active local worktrees. Show Developer Vocabulary by default across all six surfaces.

## Non-Goals

* Do not execute distributed Git `2PC` or force-push protected `main` branches.
* Do not add a new `srx-contracts` crate or any Track A crate above `44`.
* Do not invent a custom formal-methods contract DSL. Reuse `OpenAPI`, `Protobuf`, Cargo metadata, `Cedar`, and `VerifierBackend`.
* Do not violate Trika walls ([ADR-0009](../adr/0009-shulini.md), [ADR-0033](../adr/0033-mandrh.md)). Do not add Cargo path deps into `sharbh` from `mandrh/`, `prangri/`, or `shulni/` (`tools/srx-xtask/src/arch.rs`).
* Do not mutate `srx-audit.db` v1 DDL or add a second SQLite audit database.
* Do not implement production `OTLP` runtime twins (`RFC-C2`) or incident replay worktrees (`RFC-C1`).
* Do not auto-advance remote pushes, PR merges, or compensating reverts without explicit human confirmation.

## Critical User Journeys (CUJs)

### CUJ 1: OpenAPI and Protobuf Schema Skew Check

* **Given:** A developer changes a field in an `OpenAPI` document or a `Protobuf` schema in Repository A. Repository B consumes that schema at release `N-1`.
* **When:** The developer runs `srx contract verify <batch_id>` or submits the `Web 0 B JS` verify form.
* **Then:** A lazy worker computes `ExportSignatureSnapshot` hashes and runs the pinned schema compatibility checker. It evaluates both `(producer N, consumer N-1)` and `(producer N-1, consumer N)`. Any removed required field, renumbered tag, or incompatible type change emits `EvidenceRefStatus::CounterexampleFound` and blocks advance.

### CUJ 2: Cross-Trika Cargo `[patch]` Workspace Overlay

* **Given:** A change in `sharbh` updates `crates/srx-proto` DTOs consumed one-way by `mandrh`, or contract vectors mirrored by `shulni` and `prangri`.
* **When:** The developer creates a cross-repo contract batch linked to `multi_repo_projects` and runs `srx contract verify <batch_id>`.
* **Then:** The lazy worker writes an ephemeral Cargo `[patch]` overlay inside an isolated scratch directory outside the primary repo. It runs `VerifierBackend` checks against each consumer target within `<= 2` active verify leases. It never modifies `sharbh`'s root `Cargo.toml` or introduces permanent sibling path deps.

### CUJ 3: 3-Stage `Expand -> Migrate -> Contract` DAG

* **Given:** A breaking API or database schema change requires coordinated rollout across producer Repo A and consumers Repo B and Repo C.
* **When:** The developer runs `srx contract plan <batch_id>` and advances each stage after verification passes.
* **Then:** Stage 1 (`Expand`) lands additive dual-version definitions onto staging refs (`refs/heads/srx-contract/<batch_id>`). Stage 2 (`Migrate`) runs consumer updates under `N-1`/`N+1` compatibility gates. Stage 3 (`Contract`) unlocks removal only after all consumers report `Landed` and `srx review` confirms zero open `WalkthroughRequired` items.

### CUJ 4: Pre-Verified Compensating Revert DAG Without Git 2PC

* **Given:** Repo 2 of 3 fails during `Migrate` due to branch protection, a CAS tip mismatch, network drop, or `SIGKILL`.
* **When:** The operator runs `srx contract revert <batch_id> --plan` and then confirms `srx contract revert <batch_id>`.
* **Then:** `Lane::Control` (`0x0DEA`) executes in `< 5 s` without a `srxd` restart. The preview labels unmerged staging refs as `Unmerged PR Set [Reversible]` and merged repos as `Merged/Deployed/Schema [Compensating Action Required — Non-Atomic]`. The daemon dispatches the pre-verified compensating revert commits in reverse topological order and records every step under one immutable `contract_tx_id` in `srx-audit.db`.

## Technical Plan (Architecture)

### 1. Component Topology and Layer Boundaries

`RFC-B` preserves all `44` Track A crates (`0` new crates, `0` upward edges in `tools/srx-xtask/src/arch.rs`). All heavy schema parsing, Git staging-ref work, overlay generation, and `VerifierBackend` execution run in lazy worker processes. `srxd` (`L0`) stays the sole writer to `srx-kernel.db` and links zero `srx-vcs`, `srx-verify`, `srx-index`, or `srx-oracle` dependencies.

| Layer | Crate | Role in `RFC-B` | Dependency Constraint |
| :--- | :--- | :--- | :--- |
| `L0` | `srx-proto` | `contract.rs` DTOs, `EXT_CAP_CONTRACTS_V1`, `0x0DE5..=0x0DEA`, `NarrowPrecondition` | Zero deps above `L0` |
| `L0` | `srx-policy` | `ContractPolicyContext`, `srx.cedarschema`, `@id("inv-contract-*")` forbid rules | `L0` per [ADR-0034](../adr/0034-rings.md) |
| `L0` | `srx-kernel` | `ContractExtV1` (`"srx_contract_v1"`) JCS helper in `audit.rs` | No `tree-sitter`, no VCS deps |
| `L0` | `srx-store` | `KERNEL_V17_DDL` (`85 -> 87` tables), `outbox.rs` & `audit_db.rs` extractor | No `srx-verify` or `srx-index` |
| `L0` | `srxd` | IPC handlers, lane routing, CAS state machine, `cas_pins` GC, `contract_tx_id` | Zero `srx-vcs`/`srx-verify`/`srx-index`/`srx-oracle` |
| `L1` | `srx-vcs` | `(repo_id, target_branch)` lock key on `LocalRefineryQueue`, staging-ref saga, revert plan | Worker process only |
| `L1` | `srx-verify` | Schema check, ephemeral Cargo `[patch]` overlay, generic `VerifierBackend` hook | Worker process only |
| `L2` | `srx-index` | Reuse `ExportSignatureSnapshot` and `diff_peer_worktree_exports` in `scip.rs` | Worker process only |
| `L1`/`L3` | `srx`, `srx-web` | `CLI` commands and `Web 0 B JS` forms | Talk to `srxd` over `UDS` only |

```mermaid
flowchart LR
    IDX["Lazy Worker: L2 srx-index ExportSignatureSnapshot"]
    VER["Lazy Worker: L1 srx-verify Overlay and VerifierBackend"]
    VCS["Lazy Worker: L1 srx-vcs Staging-Ref Saga and Revert DAG"]
    IPC["Worker IPC: srx-proto DTOs (fail closed on timeout)"]
    SRXD["L0 srxd: sole DB writer and ContractBatch CAS"]
    KDB["L0 srx-kernel.db v17: contract_batches and contract_batch_repos"]
    ADB["Frozen srx-audit.db v1: audit_events.ext_jcs srx_contract_v1"]
    UI["Surfaces: CLI, Web 0 B JS, TUI, GPUI over UDS"]

    IDX --> VER
    VER --> VCS
    VCS --> IPC
    IPC --> SRXD
    SRXD --> KDB
    KDB --> ADB
    SRXD <--> UI
```

Arrows in the diagram show **runtime IPC and storage flow**, not Cargo dependencies. A worker crash or timeout fails closed to `ContractBatchState::Blocked` and `EvidenceRefStatus::Incomplete`. `srxd` never holds the `kernel_db` mutex across worker IPC.

### 2. Wire Contract (`crates/srx-proto/src/contract.rs`, `review.rs`, and `version.rs`)

All new structs live in `no_std`-compatible `crates/srx-proto/src/contract.rs`. `crates/srx-proto/src/lib.rs` re-exports them. Every struct uses `#[serde(deny_unknown_fields)]`. Every enum implements `as_str(&self) -> &'static str` and `parse_str(&str) -> Option<Self>` to match SQLite `CHECK` constraints.

* **Bounded validation constants:** `MAX_CONTRACT_REPOS = 16`, `MAX_CONTRACT_STAGE_EDGES = 64`, `MAX_CONTRACT_TARGET_NAME_BYTES = 128`, `MAX_CONTRACT_SUMMARY_BYTES = 512`, `MAX_CONTRACT_OVERLAY_TOML_BYTES = 16 * 1024`, `MAX_CONTRACT_COMMAND_ARGS = 32`, `MAX_CONTRACT_ARG_BYTES = 512`, `MAX_CONTRACT_REASON_BYTES = 1024`.
* **`ContractTargetKind`:** `OpenApi`, `Protobuf`, `CargoPatchOverlay`, `GenericCommand`.
* **`ContractStage`:** `Expand`, `Migrate`, `Contract`.
* **`ContractBatchState`:** `Draft`, `Verifying`, `Verified`, `Expanding`, `Migrating`, `Contracting`, `Landed`, `Blocked`, `Reverting`, `Reverted`, `Compensated`.
* **`ContractRepoState`:** `Pending`, `OverlayPassed`, `OverlayFailed`, `StagingReady`, `Landed`, `ConflictWaiting`, `RevertReady`, `Reverted`, `Compensated`.
* **`ContractRepoDraft`:** `{ repo_id: String, repo_rel_path: String, target_branch: String, stage: ContractStage, oid_algo: u8, depends_on: Vec<String>, command_argv: Option<Vec<String>> }`.
* **`SkewMatrixCell`:** `{ producer_repo: String, consumer_repo: String, producer_rev: String, consumer_rev: String, compatible: bool, evidence_ref: EvidenceRef }`.
* **`ContractBatchSummary`:** `{ batch_id: [u8; 16], project_id: [u8; 16], contract_tx_id: [u8; 16], target_kind: ContractTargetKind, stage: ContractStage, state: ContractBatchState, repo_count: u16, skew_ok: bool, revert_verified: bool, manifest_cas_blake3: [u8; 32], updated_ns: i64 }`.
* **`ContractRepoEntry`:** `{ batch_id: [u8; 16], repo_id: String, repo_rel_path: String, target_branch: String, stage: ContractStage, state: ContractRepoState, staging_ref: String, expected_tip_oid: Option<[u8; 32]>, revert_commit_oid: Option<[u8; 32]>, verifier_digest: Option<[u8; 32]>, depends_on: Vec<String>, updated_ns: i64 }`.
* **Request and response DTOs:**
  * `ContractBatchCreateReq`: `{ idempotency_key: [u8; 16], project_id: [u8; 16], target_kind: ContractTargetKind, repos: Vec<ContractRepoDraft>, summary: String }`.
  * `ContractBatchGetReq`: `{ batch_id: [u8; 16] }`.
  * `ContractBatchGetResp`: `{ summary: ContractBatchSummary, repos: Vec<ContractRepoEntry>, skew_matrix: Vec<SkewMatrixCell>, traceparent: String }`.
  * `ContractBatchListReq`: `{ project_id: Option<[u8; 16]>, stage: Option<ContractStage>, limit: u32 }`.
  * `ContractBatchVerifyReq`: `{ batch_id: [u8; 16], dry_run: bool, expected_manifest_blake3: [u8; 32] }`.
  * `ContractBatchAdvanceReq`: `{ batch_id: [u8; 16], target_stage: ContractStage, expected_state: ContractBatchState, expected_manifest_blake3: [u8; 32], human_confirmed: bool }`. Note: `srxd` never trusts `human_confirmed` alone for authorization. It enforces `SocketPlane::Client` or `Admin`, `Cedar` `inv-contract-1`, and web `approval_nonces`.
  * `ContractBatchRevertReq`: `{ batch_id: [u8; 16], plan_only: bool, reason: String, expected_state: ContractBatchState }`.
  * `ContractBatchRevertResp`: `{ batch_id: [u8; 16], blast_radius_label: String, revert_order: Vec<String>, audit_event_id: [u8; 16], state: ContractBatchState }`.
* **`RFC-A` extension (`crates/srx-proto/src/review.rs`):** Add variant `NarrowPrecondition { contract_batch_id: [u8; 16], reason: String, precondition_digest: [u8; 32] }` to `ReviewDisposition`. Return `as_str() -> "NarrowPrecondition"`. Validate non-empty bounded `reason` against control and `is_invisible_format` characters.

**Capability negotiation:** Add `pub const EXT_CAP_CONTRACTS_V1: &str = "contracts_v1";` inside `EXT_TAG_CAP_EXT_V2 = 0x0009` (`encode_cap_ext_v2` / `decode_cap_ext_v2` in `crates/srx-proto/src/version.rs`). Primary `u64` `CapFlags` keeps bits `1 << 50..=63` free. When a peer omits `"contracts_v1"`, `srxd` rejects `0x0DE5..=0x0DEA` with a capability-unsupported error and keeps `0x0DE0..=0x0DE4` intact.

**Opcode allocation (`pub mod rpc_kind` in `crates/srx-proto/src/version.rs`):** `SDLC_RANGE` covers `0x0DE0..=0x0DEF`. Existing assigned opcodes are `CMD_SDLC_CONNECTOR_STATUS = 0x0DE0`, `CMD_SDLC_WEBHOOK_INGEST = 0x0DE1`, `CMD_SDLC_ISSUE_SYNC = 0x0DE2`, `CMD_SDLC_RECEIPT_POST = 0x0DE3`, and `CMD_SDLC_CURSOR_RESET = 0x0DE4`. `RFC-B` allocates `0x0DE5..=0x0DEA` (`6` opcodes). `0x0DEB..=0x0DEF` and `0x0DF0..=0x0DFF` remain free.

| Opcode | Name | Lane | SocketPlane | Role |
| :--- | :--- | :--- | :--- | :--- |
| `0x0DE5` | `CMD_CONTRACT_BATCH_CREATE` | `Lane::Serial` | `Client` / `Admin` (deny `Worker`) | Create draft batch and DAG edges idempotently. |
| `0x0DE6` | `CMD_CONTRACT_BATCH_GET` | `Lane::Sdlc` | `Client` / `Admin` (deny `Worker`) | Fetch batch state, repo rows, and skew matrix. |
| `0x0DE7` | `CMD_CONTRACT_BATCH_LIST` | `Lane::Sdlc` | `Client` / `Admin` (deny `Worker`) | List batches by `project_id` or `stage`. |
| `0x0DE8` | `CMD_CONTRACT_BATCH_VERIFY` | `Lane::Sdlc` | `Client` / `Admin` (deny `Worker`) | Run worker schema, overlay, and `VerifierBackend` checks. |
| `0x0DE9` | `CMD_CONTRACT_BATCH_ADVANCE` | `Lane::Serial` | `Client` / `Admin` (deny `Worker`) | Advance `Expand -> Migrate -> Contract` under CAS checks. |
| `0x0DEA` | `CMD_CONTRACT_BATCH_REVERT` | `Lane::Control` | `Client` / `Admin` (deny `Worker`) | Preview or run compensating revert DAG in `< 5 s`. |

In `crates/srxd/src/rpc_lanes.rs`, place explicit match arms for `CMD_CONTRACT_BATCH_CREATE | CMD_CONTRACT_BATCH_ADVANCE => Self::Serial` and `CMD_CONTRACT_BATCH_REVERT => Self::Control` **before** `SDLC_RANGE_START..=SDLC_RANGE_END => Self::Sdlc`. `Lane::Control` (`4` permits) prevents stalled serial RPCs from blocking emergency reverts.

### 3. Additive `KERNEL_V17_DDL` (`85 -> 87` Tables) and Frozen Audit Seam

Landed `KERNEL_V16_USER_VERSION = 16` defines `KERNEL_V16_TABLE_COUNT = 85`. `KERNEL_V17_USER_VERSION = 17` sets `KERNEL_V17_TABLE_COUNT = 87` and keeps `srx-audit.db` frozen at `user_version = 1` (`7` `STRICT` tables, `14` `ABORT` triggers). `KERNEL_V17_DDL` adds `2` `STRICT` tables and updates `review_unit_proofs`'s `disposition` `CHECK` via standard SQLite expand-copy-swap so `NarrowPrecondition` persists cleanly.

1. **Table `contract_batches` (`STRICT`):**
   * `batch_id BLOB PRIMARY KEY CHECK (length(batch_id) = 16)`
   * `idempotency_key BLOB NOT NULL UNIQUE CHECK (length(idempotency_key) = 16)`
   * `project_id BLOB NOT NULL CHECK (length(project_id) = 16) REFERENCES multi_repo_projects(project_id) ON DELETE RESTRICT`
   * `contract_tx_id BLOB NOT NULL UNIQUE CHECK (length(contract_tx_id) = 16)`
   * `target_kind TEXT NOT NULL CHECK (target_kind IN ('OpenApi','Protobuf','CargoPatchOverlay','GenericCommand'))`
   * `stage TEXT NOT NULL CHECK (stage IN ('Expand','Migrate','Contract'))`
   * `state TEXT NOT NULL CHECK (state IN ('Draft','Verifying','Verified','Expanding','Migrating','Contracting','Landed','Blocked','Reverting','Reverted','Compensated'))`
   * `summary TEXT NOT NULL CHECK (length(summary) <= 512)`
   * `skew_ok INTEGER NOT NULL DEFAULT 0 CHECK (skew_ok IN (0, 1))`
   * `revert_verified INTEGER NOT NULL DEFAULT 0 CHECK (revert_verified IN (0, 1))`
   * `manifest_cas_blake3 BLOB NOT NULL CHECK (length(manifest_cas_blake3) = 32)` (pinned in `cas_pins` with `CONTRACT_BATCH_CAS_OWNER_KIND = "contract_batch"`)
   * `traceparent TEXT NOT NULL CHECK (length(traceparent) = 55)` (validate lowercase W3C `00-<32hex>-<16hex>-<2hex>` format in Rust before insert)
   * `audit_event_id BLOB NULL CHECK (audit_event_id IS NULL OR length(audit_event_id) = 16)`
   * `created_ns INTEGER NOT NULL`
   * `updated_ns INTEGER NOT NULL`
   * Index: `idx_contract_batches_project_stage` on `(project_id, stage, updated_ns)`.
2. **Table `contract_batch_repos` (`STRICT`):**
   * `batch_id BLOB NOT NULL CHECK (length(batch_id) = 16) REFERENCES contract_batches(batch_id) ON DELETE CASCADE`
   * `repo_id TEXT NOT NULL CHECK (length(repo_id) BETWEEN 1 AND 128)`
   * `repo_rel_path TEXT NOT NULL CHECK (length(repo_rel_path) BETWEEN 1 AND 256)`
   * `target_branch TEXT NOT NULL CHECK (length(target_branch) BETWEEN 1 AND 256)`
   * `stage TEXT NOT NULL CHECK (stage IN ('Expand','Migrate','Contract'))`
   * `state TEXT NOT NULL CHECK (state IN ('Pending','OverlayPassed','OverlayFailed','StagingReady','Landed','ConflictWaiting','RevertReady','Reverted','Compensated'))`
   * `staging_ref TEXT NOT NULL CHECK (staging_ref LIKE 'refs/heads/srx-contract/%')` (also run `srx_vcs::validate_ref_name` in Rust to reject `..`, `@{`, spaces, and control characters)
   * `oid_algo INTEGER NOT NULL CHECK (oid_algo IN (1, 2))`
   * `expected_tip_oid BLOB NULL CHECK (expected_tip_oid IS NULL OR length(expected_tip_oid) = 32)`
   * `revert_commit_oid BLOB NULL CHECK (revert_commit_oid IS NULL OR length(revert_commit_oid) = 32)`
   * `verifier_digest BLOB NULL CHECK (verifier_digest IS NULL OR length(verifier_digest) = 32)`
   * `depends_on_json TEXT NOT NULL DEFAULT '[]'`
   * `updated_ns INTEGER NOT NULL`
   * `PRIMARY KEY (batch_id, repo_id)`
   * `CHECK (oid_algo = 2 OR expected_tip_oid IS NULL OR substr(expected_tip_oid, 21, 12) = zeroblob(12))`
   * `CHECK (oid_algo = 2 OR revert_commit_oid IS NULL OR substr(revert_commit_oid, 21, 12) = zeroblob(12))`
   * Index: `idx_contract_batch_repos_branch` on `(repo_id, target_branch, state)`.
3. **`review_unit_proofs` `CHECK` swap inside `v16 -> v17` migration:** Run `PRAGMA foreign_keys = OFF` **outside** the SQLite transaction. SQLite ignores that pragma inside an active transaction. Create `review_unit_proofs_v17` and add `'NarrowPrecondition'` to `disposition IN (...)`. Copy existing rows, drop `review_unit_proofs`, and rename `review_unit_proofs_v17` to `review_unit_proofs`. Recreate `idx_review_unit_proofs_open` and `idx_review_unit_proofs_recent`. Leave `trg_org_policy_state_autoclear_monotonic` intact on `org_policy_state`. Run `PRAGMA foreign_key_check` and confirm zero rows before `PRAGMA user_version = 17`, then re-enable `PRAGMA foreign_keys = ON`. Keep `review_units` untouched. Note: `v16` binaries cannot parse `'NarrowPrecondition'` rows after downgrade, so use `.pre-v17.bak` for `v16` rollback.

**Frozen `srx-audit.db` v1 (`ext_jcs` key `"srx_contract_v1"`):** Define `CONTRACT_EXT_JCS_KEY = "srx_contract_v1"` and `ContractExtV1` in `crates/srx-kernel/src/audit.rs` to match `ReviewProofExtV1`:

* Fields: `schema_ver` (`1`), `batch_id`, `contract_tx_id`, `traceparent`, `target_kind`, `stage`, `state`, `action` (`"create" | "verify" | "advance" | "revert" | "narrow_precondition"`), `repo_count`, `skew_ok`, `revert_verified`, `manifest_cas_blake3`, `precondition_digest`, `reason`.
* Update `normalize_ext_jcs` in `crates/srx-store/src/audit_db.rs` to validate `ContractExtV1` when `CONTRACT_EXT_JCS_KEY` is present.
* Update `AuditStore::append_idempotent` (`audit_db.rs:2920–2924`) to extract both `"srx_review_proof_v1"` and `"srx_contract_v1"` from `entry.payload_jcs` and merge them into one canonical `ext_jcs` object (`<= 64 KiB`). Reject duplicate colliding keys.

**Migration backup and `N-1` rollback:** `try_cow_clone_pre_ddl_backup` writes `.pre-v17.bak` with `sync_all()` before DDL runs. Retain `.pre-v17.bak` for at least `24 h` (until `srx store gc-backup`). To roll back: stop `srxd`, delete `-wal` and `-shm`, restore `.pre-v17.bak`, and start the `v16` binary. Rows written after `v17` upgrade do not survive restore.

### 4. Execution Semantics, Overlays, and `VerifierBackend` Hook

1. **`(repo_id, target_branch)` lock scope in `srx-vcs`:** Extend `LocalRefineryQueue` (`crates/srx-vcs/src/refinery.rs`) so `active_batches_by_branch` and `active_items_by_branch` key by `(repo_id, target_branch)` rather than raw `target_branch`. Default single-repo callers map `repo_id = ""` for full compatibility.
2. **DAG validation and cycle rejection:** Validate `depends_on` edges with Kahn's topological sort before `CMD_CONTRACT_BATCH_CREATE` commits. Reject cycles, duplicate repo IDs, missing `multi_repo_projects` members, traversal paths, and `BiDi` control characters.
3. **OpenAPI and Protobuf skew checks (`N-1`/`N+1`):** In `srx-verify`, compare base (`N-1`) and head (`N`) schemas plus consumer pin versions. Reuse `ExportSignatureSnapshot` and `diff_peer_worktree_exports` (`crates/srx-index/src/scip.rs:1610–1700`) for code-level exported signatures. Any incomplete or truncated signature snapshot maps to `GraphCompleteness::Truncated` and fails closed.
4. **Ephemeral Cargo `[patch]` cross-Trika overlays:** Build one temporary directory under the worktree scratch root outside the `sharbh` repo tree. Generate a standalone `Cargo.toml` patch snippet that points consumer crates (`mandrh`, `shulni`, or `prangri` fixture crates) at the candidate `sharbh` worktree path. Write zero permanent sibling path deps into tracked files. Clean up the scratch directory with a `Drop` guard on exit or error. Stay within `<= 2` active verify leases and `<= 4` active local worktrees.
5. **Generic `VerifierBackend` command hook:** Implement `ContractCommandBackend` in `crates/srx-verify` behind the existing `VerifierBackend` trait (`crates/srx-verify/src/types.rs:115`). Execute argv vectors only with zero shell interpolation. Allow only operator-approved executables from a strict allowlist. Pass strict environment allowlists, bind timeouts and `rlimit` caps, and run under `Tier2OsSandbox` plus `AgentPolicyGate`. Every backend implements `run_liveness` (`two-halves`: clean twin passes, planted breaking fixture fails).
6. **Staging-ref saga and compensating revert:** Stage candidate commits on `refs/heads/srx-contract/<batch_id>` in each repo. Verify each repo's compensating revert commit on the staging tree *before* advancing past `Verified`. During `Expand`/`Migrate`/`Contract`, update remote refs strictly with compare-and-swap (`--force-with-lease` banned; exact `expected_tip_oid` ref update only). On any failure in repo `k` of `N`, freeze subsequent stages, record `ConflictWaiting`, and surface `srx contract revert <batch_id> --plan`.
7. **Evidence emission into `RFC-A`:** Emit `EvidenceRef { kind: EvidenceRefKind::ContractCheck, blake3_digest: manifest_cas_blake3, producer_tier: 1, status, counterfactual_diff_digest: None }` for every linked `ReviewUnit`. When `NarrowPrecondition` fires, require `review_unit_proofs` CAS epoch match plus a valid `contract_batch_id` in `Verified` or `Draft` state.

### 5. Fail-Closed `Cedar` Policy (`srx.cedarschema`, `baseline.cedar`, `engine.rs`)

Declare new actions in `crates/srx-policy/schema/srx.cedarschema`: `CreateContractBatch`, `AdvanceContractBatch`, `RevertContractBatch`, and `NarrowContractPrecondition`. Apply them to `[User, Agent, Worker, Plugin, Peer]` on `[Repo, File]`. Add `ContractPolicyContext` as a sidecar struct in `crates/srx-policy/src/engine.rs` (mirror `ReviewPolicyContext` at line `219`) with `contractSkewOk: Bool`, `contractRevertVerified: Bool`, `contractStage: String`, and `contractHumanConfirmed: Bool`. Pass `ContractPolicyContext::default()` in existing callers so call sites do not break.

Add four `@id("inv-contract-*")` `forbid` rules in `crates/srx-policy/policies/baseline.cedar` (all checked under `ValidationMode::Strict` in `build.rs`):

* `@id("inv-contract-1-forbid-nonhuman-mutations")`: Forbid `Srx::Agent`, `Srx::Worker`, and `Srx::Plugin` from `AdvanceContractBatch`, `RevertContractBatch`, and `NarrowContractPrecondition`.
* `@id("inv-contract-2-forbid-readonly-peers")`: Forbid `TvKiosk`, `KioskViewer`, and `Observer` peers from all four contract mutation actions.
* `@id("inv-contract-3-require-skew-and-revert-proof")`: Forbid `AdvanceContractBatch` when `!context.contractSkewOk || !context.contractRevertVerified || !context.contractHumanConfirmed`.
* `@id("inv-contract-4-forbid-airgap-remote-advance")`: Forbid `AdvanceContractBatch` on stage `Migrate` or `Contract` when `context.axes.egressTier == "AirgapLocal"`. (Local `CreateContractBatch` and dry-run verification remain allowed offline.)

### 6. Two-Vocabulary UX and Six-Surface Parity

Default views use Developer Vocabulary only. Engine identifiers appear only under `--verbose` or `--json`.

| Engine Identifier (`--verbose` / `--json`) | Developer Label (Default Surfaces) |
| :--- | :--- |
| `ContractBatch` / `contract_batch_repos` | **cross-repo contract** |
| `SkewMatrixCell` (`N-1`/`N+1`) | **compatibility check** |
| `Expand -> Migrate -> Contract` | **3-stage rollout** |
| `ContractBatchRevertReq` | **compensating rollback** |
| `CargoPatchOverlay` | **local workspace check** |
| `NarrowPrecondition` | **narrow contract precondition** |

* **`CLI` (`crates/srx/src/contract.rs`):** `srx contract create`, `srx contract list`, `srx contract show <id>`, `srx contract plan <id>`, `srx contract verify <id> [--dry-run]`, `srx contract advance <id> --stage <expand|migrate|contract>`, `srx contract revert <id> [--plan] --reason <text>`, and `srx review decide <id> --disposition narrow-precondition --contract-batch <batch_id> --reason <text>`.
* **`Web 0 B JS` (`crates/srx-web/src/contract.rs`):** `GET /contracts`, `GET /contracts/<id>`, `POST /contracts/<id>/verify`, `POST /contracts/<id>/advance`, and `POST /contracts/<id>/revert`. Emit `DOCUMENT_CSP` (`script-src 'none'`), `HttpOnly; SameSite=Strict` cookies, hidden CSRF tokens, `Host` allowlist, `approval_nonces`, and `303 See Other` redirects.
* **`TUI` (`crates/srx-tui`):** `/contracts` route for stage status, skew cells, and revert preview (`j`/`k` navigate, `v` verify, `a` advance prompt, `r` revert plan).
* **`Desktop GUI` (`crates/srx-ui`):** Native `GPUI` panel inside the review drawer for the `3`-stage DAG, `compatibility check` badges, and `Unmerged PR Set [Reversible]` vs `Compensating Action Required — Non-Atomic` banners.
* **`Mobile` (`libsrx_mobile`):** Frozen `SRX_MOBILE_ABI_VERSION = 1` (`8` exported symbols); compact contract summary cards ride inside existing `postcard` frames.
* **`TV` (`TvKioskReadOnly`):** Read-only stage and skew wallboard; all mutation actions fail closed.

## Non-Functional Requirements

* **Security and Policy:** Deny-wins `Cedar` invariants block non-human advances, unverified skew matrices, and `AirgapLocal` remote pushes. `ContractCommandBackend` passes strict argv vectors with zero shell execution and redacts stdout/stderr with `LinearSecretMatcher`. Untrusted consumer configs cannot weaken sandbox or policy tiers (`TrustRank` preserved).
* **Performance and Memory (`16 GiB` Laptop):** `srxd` stays `< 50 MiB` idle RSS. At most `2` concurrent verify leases run at once. Scratch Cargo overlays prune on drop and stay within `<= 2 GiB` CAS quota. `CMD_CONTRACT_BATCH_REVERT` (`Lane::Control`) runs in `< 5 s` without restarting `srxd`.
* **Reliability and Recovery:** `100%` deterministic state recovery when repo `k` of `N` fails mid-rollout (CAS mismatch, branch protection, network drop, `SIGKILL`). Zero orphaned worktrees or scratch overlay directories remain after crash recovery. Every step links to one immutable `contract_tx_id` and W3C `traceparent`.
* **Backward Compatibility:** `EXT_TAG_CAP_EXT_V2` token negotiation keeps `N-1` peers functional. `srx-audit.db` stays at `user_version = 1`. `.pre-v17.bak` retains `>= 24 h` for manual `v16` restore.

## Six Standard Analytical Frameworks

### 1. SWOT Analysis

* **Strengths:** Uses `0` new Track A crates and reuses `ExportSignatureSnapshot`, `LocalRefineryQueue`, `VerifierBackend`, `cas_pins`, and `srx-audit.db` v1. Gives Trika teams one offline-first compatibility check across `sharbh`, `mandrh`, `shulni`, and `prangri`.
* **Weaknesses:** Dual-version shims remain alive across `Expand` and `Migrate`. That adds one cleanup wave per breaking change. The `v17` `review_unit_proofs` `CHECK` swap requires careful backup validation before commit.
* **Opportunities:** Extends Sharbh beyond single-repo agents into safe multi-repo enterprise upgrades. Feeds `ContractCheck` receipts directly into `RFC-A` proof bundles and future Pillar 4 proof-decay monitors.
* **Threats:** External consumers may pin private registries unavailable under `AirgapLocal`. Teams may bypass staging refs directly on GitHub or GitLab and cause unexpected `expected_tip_oid` mismatches.

### 2. STRIDE Threat Model

| Category | Threat | Mitigation in `RFC-B` |
| :--- | :--- | :--- |
| **Spoofing** | Agent or worker tries to forge human approval for `AdvanceContractBatch` or `NarrowPrecondition`. | `SocketPlane` denies `Worker`; `Cedar` `inv-contract-1` denies `Agent`, `Worker`, and `Plugin`; `approval_nonces` binds web POSTs. |
| **Tampering** | Malicious repo alters `Cargo.toml` patch overlay or `VerifierBackend` command to run arbitrary shell code. | Scratch overlay lives outside tracked files; `ContractCommandBackend` accepts argv vectors only inside `Tier2OsSandbox` + `AgentPolicyGate`. |
| **Repudiation** | Operator disputes who narrowed a contract precondition or ran a compensating revert. | Immutable `srx-audit.db` v1 rows record `actor`, `contract_tx_id`, `traceparent`, `reason`, and `manifest_cas_blake3` inside `ext_jcs`. |
| **Information Disclosure** | Consumer build logs or schema diffs leak tokens into `manifest_cas_blake3` or `srx-audit.db`. | `LinearSecretMatcher` scrubs logs and reasons; `srx-audit.db` stores digests and bounded metadata only. |
| **Denial of Service** | Cyclic `depends_on` DAG, huge overlay TOML, or stalled serial RPC blocks emergency revert. | Kahn cycle check at create time; `MAX_*` byte and count caps; `CMD_CONTRACT_BATCH_REVERT` runs on `Lane::Control` (`4` permits). |
| **Elevation of Privilege** | Untrusted consumer repo uses `NarrowPrecondition` to weaken protected-root rules. | `NarrowPrecondition` requires human `SocketPlane::Client`/`Admin`, valid `contract_batch_id`, and CAS epoch match; `Cedar` deny-wins still holds. |

### 3. Competitive Positioning and TCO

* **Versus manual multi-repo PR coordination:** Manual spreadsheets and Slack checklists miss `N-1`/`N+1` skew and leave broken revert plans. `RFC-B` lowers coordination cost with local pre-push overlays and deterministic compensating DAGs.
* **Versus monolithic monorepo migration:** Monorepos solve atomic commits at high tooling and access-control cost. `RFC-B` preserves separate repositories and license/Trika walls (`sharbh`, `mandrh`, `shulni`, `prangri`) while checking cross-repo contracts locally.
* **Versus SaaS contract brokers (Pact Broker, Buf BSR):** Hosted brokers add recurring seat fees and send schemas off-host. `RFC-B` runs `AirgapLocal` by default at `$0` incremental vendor cost, with optional `Interop` adapters later.
* **TCO drivers:** One extra cleanup wave (`Contract`) per breaking change, bounded `<= 2` local verify leases, and `<= 2 GiB` CAS quota on `16 GiB` laptops.

### 4. Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / Trika Maintainer:** *"Change `srx-proto` or an `OpenAPI` contract without breaking `mandrh`, `shulni`, or `prangri` on merge day."*
* **Tech Lead / Reviewer:** *"Verify that a narrowed precondition has concrete compatibility evidence before approving."*
* **On-Call SRE:** *"Roll back a partial multi-repo rollout cleanly without destructive force-pushes at 3 AM."*
* **Switching costs:** Low adoption cost because `RFC-B` wraps existing `OpenAPI`, `Protobuf`, `Cargo`, and test commands via `VerifierBackend`. Teams adopt Stage 1 (`Local Check`) before enabling staging-ref sagas.

### 5. Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| Repo `k` of `N` rejects push (branch protection / CAS mismatch). | High | Medium | Non-zero push / tip mismatch | Freeze remaining repos, enter `ConflictWaiting`, surface `srx contract revert --plan`. |
| False-green `VerifierBackend` (inert detector / empty test suite). | High | Medium | `run_liveness` (`two-halves`) | Require planted breaking fixture to fail before `OverlayPassed` counts. |
| Orphaned scratch Cargo overlay or worktree after `SIGKILL`. | Medium | Medium | Startup GC + `StagingCleanup` | `Drop` guard cleans normal exits; startup sweep reclaims orphans inside `<= 2 GiB` quota. |
| `v17` `review_unit_proofs` swap fails mid-migration. | Critical | Low | `PRAGMA foreign_key_check` | Full transaction rollback plus `sync_all()` `.pre-v17.bak` backup retained `>= 24 h`. |
| Unindexed language hides breaking export signature. | High | Medium | `ExportSignatureSnapshot` completeness | `Truncated` / `UnsupportedLang` fails closed to `Blocked` until human override. |
| `srxd` RSS exceeds `50 MiB` from contract log buffers. | Medium | Low | CI RSS gate | Stream large outputs to `CAS`; store digests only in `srx-kernel.db` and `srx-audit.db`. |

### 6. Go-to-Market (GTM) Strategy

* **Stage 1 (Internal Trika Dogfood):** Ship local check mode across `sharbh` (`srx-proto`), `mandrh`, `shulni`, and `prangri` using ephemeral Cargo `[patch]` overlays. Publish signed proof receipts.
* **Stage 2 (Design Partner Pilots):** Offer `OpenAPI` + `Protobuf` `N-1`/`N+1` checks offline during `15`-minute CISO evaluations ([design/pilot.md](./pilot.md)) with zero cloud broker setup.
* **Stage 3 (Enterprise Rollout):** Pair `RFC-B` compensating revert DAGs and `srx-audit.db` hash chains with `DEP-VPC` governance controls in [design/enterprise.md](./enterprise.md) and multi-principal `Spaces` ([ADR-0036](../adr/0036-spaces.md)).

## Alternatives Considered

* **Distributed Git Two-Phase Commit (`2PC`) / Force-Push Rollback:** Rejected because external Git hosts lack transaction coordinators and protected `main` forbids force-push.
* **New `srx-contracts` Track A Crate:** Rejected because Track A stays fixed at `44` crates ([ADR-0034](../adr/0034-rings.md)) and all seams fit cleanly in existing crates.
* **Custom Formal-Methods Contract DSL:** Rejected because it hurts `< 30 s` developer ergonomics. Reusing `OpenAPI`, `Protobuf`, `Cargo`, `Cedar`, and `VerifierBackend` removes DSL lock-in.
* **Consume Primary `u64` `CapFlags` Bits or `0x0DF0..=0x0DFF`:** Rejected because `CapFlags` keeps bits `50..=63` free and `0x0DF0..=0x0DFF` is the final free `16`-opcode block before `DRIVE_RANGE`.
* **Permanent Path Dependencies Between Trika Repos:** Rejected because `tools/srx-xtask/src/arch.rs` forbids `mandrh/`, `prangri/`, and `shulni/` path deps in `sharbh`.
* **Separate SQLite Database for Contracts:** Rejected because dual-WAL databases break transactional atomicity with `srx-kernel.db::audit_outbox` and `review_unit_proofs`.

## Research Evidence Base

*Relation labels:* `adopt` = implement mechanism directly; `threat` = mitigate identified risk; `validate` = align design loop with published result; `baseline` = establish problem boundary.

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`2611.29942v1`](https://arxiv.org/abs/2611.29942v1) | `baseline` | [orchestration](../research/orchestration.md) | Separates module-level edits from repository integration, motivating cross-repo `Expand -> Migrate -> Contract` gates. |
| [`2611.12856v1`](https://arxiv.org/abs/2611.12856v1) | `validate` | [orchestration](../research/orchestration.md) | Shows runtime errors cluster at handoff boundaries, motivating schema-checked inter-repo contracts. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` enforces deny-wins `@id("inv-contract-*")` rules for advances and precondition narrowings. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` backs untrusted consumer output isolation and `AgentPolicyGate` boundaries. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Reward-hacking threats motivate `two-halves` liveness on `VerifierBackend` and anti-smurfing `RFC-A` links. |
| [`2512.15374v3`](https://arxiv.org/abs/2512.15374v3) | `validate` | [memory](../research/memory.md) | `SCOPE` supports compiling recurring precondition narrowings into deterministic contract checks. |

## Detailed Implementation Plan

All paths are relative to the repository root. This plan adds `0` new Track A crates (`44` unchanged).

### Target Files and Exact Symbols

1. **`crates/srx-proto/src/contract.rs` (Create), [`crates/srx-proto/src/lib.rs`](../crates/srx-proto/src/lib.rs), [`crates/srx-proto/src/review.rs`](../crates/srx-proto/src/review.rs), & [`crates/srx-proto/src/version.rs`](../crates/srx-proto/src/version.rs) (Modify):**
   * Add `ContractTargetKind`, `ContractStage`, `ContractBatchState`, `ContractRepoState`, `SkewMatrixCell`, `ContractBatchSummary`, `ContractRepoEntry`, all `ContractBatch*Req/Resp` DTOs, and `MAX_CONTRACT_*` constants.
   * Add `ReviewDisposition::NarrowPrecondition { contract_batch_id, reason, precondition_digest }` in `review.rs`.
   * Add `pub const EXT_CAP_CONTRACTS_V1: &str = "contracts_v1";` and `CMD_CONTRACT_BATCH_CREATE = 0x0DE5` through `CMD_CONTRACT_BATCH_REVERT = 0x0DEA` in `version.rs`.
2. **[`crates/srx-kernel/src/audit.rs`](../crates/srx-kernel/src/audit.rs) (Modify):**
   * Add `CONTRACT_EXT_JCS_KEY = "srx_contract_v1"`, `CONTRACT_EXT_SCHEMA_VER = 1`, and `ContractExtV1` with `validate`, `merge_into_ext_jcs`, `extract_from_ext_jcs`, and `extract_from_payload_jcs`.
3. **[`crates/srx-policy/schema/srx.cedarschema`](../crates/srx-policy/schema/srx.cedarschema), [`crates/srx-policy/policies/baseline.cedar`](../crates/srx-policy/policies/baseline.cedar), & [`crates/srx-policy/src/engine.rs`](../crates/srx-policy/src/engine.rs) (Modify):**
   * Add actions `CreateContractBatch`, `AdvanceContractBatch`, `RevertContractBatch`, `NarrowContractPrecondition`, sidecar `ContractPolicyContext`, and `@id("inv-contract-1..4")` forbid rules passing `ValidationMode::Strict`.
4. **[`crates/srx-store/src/ddl.rs`](../crates/srx-store/src/ddl.rs), [`crates/srx-store/src/kernel_db.rs`](../crates/srx-store/src/kernel_db.rs), [`crates/srx-store/src/audit_db.rs`](../crates/srx-store/src/audit_db.rs), & [`crates/srx-store/src/lib.rs`](../crates/srx-store/src/lib.rs) (Modify):**
   * Add `KERNEL_V17_USER_VERSION = 17`, `KERNEL_V17_TABLE_COUNT = 87`, `KERNEL_V17_DDL` (`contract_batches`, `contract_batch_repos`, plus `review_unit_proofs` `CHECK` swap), `CONTRACT_BATCH_CAS_OWNER_KIND = "contract_batch"`, and `.pre-v17.bak` `sync_all()` backup.
   * Update `normalize_ext_jcs` and `AuditStore::append_idempotent` (`audit_db.rs:2848–2924`) to extract and merge both `REVIEW_PROOF_EXT_JCS_KEY` and `CONTRACT_EXT_JCS_KEY`.
   * Re-export `KERNEL_V17_*` and row structs from `srx-store/src/lib.rs`.
   * Update pinned version assertions in `crates/srx-store/tests/schema_freeze.rs`, `mesh_broker_v7.rs`, `ptc_checkpoints_v11.rs`, and `kernel_v16.rs`.
5. **[`crates/srx-vcs/src/refinery.rs`](../crates/srx-vcs/src/refinery.rs) (Modify) & `crates/srx-vcs/src/contract_saga.rs` (Create):**
   * Key `LocalRefineryQueue` branch locks by `(repo_id, target_branch)`.
   * Implement Kahn DAG validation, staging-ref (`refs/heads/srx-contract/<batch_id>`) prep, CAS tip verification, and reverse-order compensating revert planning.
6. **`crates/srx-verify/src/contracts.rs` (Create) & [`crates/srx-verify/src/lib.rs`](../crates/srx-verify/src/lib.rs) (Modify):**
   * Implement `OpenApi`/`Protobuf` skew checks (`N-1`/`N+1`), ephemeral Cargo `[patch]` overlay builder with `Drop` cleanup, and `ContractCommandBackend` implementing `VerifierBackend` (`two-halves` liveness required).
7. **[`crates/srxd/src/rpc_lanes.rs`](../crates/srxd/src/rpc_lanes.rs), `crates/srxd/src/contracts.rs` (Create), & [`crates/srxd/src/lib.rs`](../crates/srxd/src/lib.rs) (Modify):**
   * Route `0x0DE5`/`0x0DE9 => Lane::Serial` and `0x0DEA => Lane::Control` before `SDLC_RANGE_START..=SDLC_RANGE_END => Lane::Sdlc`.
   * Advertise `EXT_CAP_CONTRACTS_V1`, enforce `SocketPlane` and `Cedar` gates, manage `IMMEDIATE` CAS transactions, emit `audit_outbox` rows, and link `cas_pins` GC.
8. **`crates/srx/src/contract.rs` (Create) & `crates/srx-web/src/contract.rs` (Create):**
   * Add `srx contract` subcommands, `NarrowPrecondition` CLI flag, and `Web 0 B JS` `/contracts` routes with `DOCUMENT_CSP`, CSRF tokens, and `303 See Other` redirects.
9. **Tests (Create / Modify):**
   * `crates/srx-proto/tests/convergence_wire.rs`: Assert `0x0DE5..=0x0DEA` disjointness, `EXT_CAP_CONTRACTS_V1` round-trip, and `NarrowPrecondition` validation.
   * `crates/srx-store/tests/kernel_v17.rs`: Assert `v16 -> v17` migration, `.pre-v17.bak` creation, `review_unit_proofs` swap integrity (`PRAGMA foreign_key_check`), `CHECK` constraints, and dual `ext_jcs` extraction.
   * `crates/srx-verify/tests/contracts.rs`: Assert `N-1`/`N+1` breaking schema detection, ephemeral Cargo overlay cleanup, and `ContractCommandBackend` `two-halves` liveness.
   * `crates/srx-vcs/tests/contract_saga.rs`: Assert `(repo_id, target_branch)` lock isolation, cycle rejection, and deterministic recovery when repo `k` of `N` fails.
   * `crates/srxd/tests/contract_rpc_e2e.rs`: Assert `Lane::for_kind`, `Lane::Control` revert under serial stall, `Cedar` denies, and frozen `srx-audit.db` `user_version = 1`.
   * `crates/srx-web/tests/contract_web_e2e.rs`: Assert `DOCUMENT_CSP`, CSRF rejection, `401`/`403`, and `303` PRG redirects.

### Verification Plan

* **Architecture and Docs:** `cargo xtask arch check --strict`, `cargo xtask docs check`, `cargo xtask research check`.
* **Test Suites:**
  * `cargo test -p srx-proto --test convergence_wire`
  * `cargo test -p srx-policy --lib`
  * `cargo test -p srx-kernel --lib audit`
  * `cargo test -p srx-store --test kernel_v17 --test schema_freeze --test kernel_v16`
  * `cargo test -p srx-vcs --test contract_saga`
  * `cargo test -p srx-verify --test contracts`
  * `cargo test -p srxd --test contract_rpc_e2e`
  * `cargo test -p srx-web --test contract_web_e2e`
* **Lint:** `cargo clippy --no-deps -p srx-proto -p srx-policy -p srx-kernel -p srx-store -p srx-vcs -p srx-verify -p srxd -p srx -p srx-web --all-targets -- -D warnings`.
* **Exit Gate (from [design/reality.md](./reality.md)):** `100%` deterministic recovery when repo `k` of `N` fails; `0` orphaned worktrees or overlays; `100%` of planted breaking schema changes fail Repo B pre-push; `100%` hash-chained receipts per `contract_batch_id`; `srxd < 50 MiB` idle RSS.

---

<!-- Provenance: RFC-B drafted and Goldfish self-audited against HEAD 4a0438b4b. -->
