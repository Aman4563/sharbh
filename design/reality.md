# Sharbh Closed-Loop Reality-to-Proof ADE

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Active (`RFC-A`, `RFC-B`, `RFC-C1`, `RFC-C2` Implemented; [twin.md](./twin.md), [ADR-0048](../adr/0048-twin.md))
* **Date:** `2026-12-29`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Frontier Architecture](./frontier.md) | [Convergence](./convergence.md) | [Five-Layer Architecture](./rings.md) | [Roadmap](./roadmap.md) | [Benchmarks](./benchmarks.md) | [Testing](./testing.md) | [ADR-0002](../adr/0002-crdt.md) | [ADR-0008](../adr/0008-microvm.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0023](../adr/0023-benchmarks.md) | [ADR-0026](../adr/0026-tdd.md) | [ADR-0028](../adr/0028-testing.md) | [ADR-0032](../adr/0032-codemode.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0035](../adr/0035-protocols.md) | [ADR-0036](../adr/0036-spaces.md) | [ADR-0037](../adr/0037-browser.md) | [ADR-0038](../adr/0038-frontier.md) | [ADR-0040](../adr/0040-convergence.md) | [ADR Index](../adr/README.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This brainstorm brief refines the **Closed-Loop Reality-to-Proof ADE** concept after seven parallel Goldfish reviews (`egm-design`, `egm-codebase-details`, `egm-zoom-out`, `egm-comprehension`, `egm-implementation-readiness`, `egm-structural`, and `egm-inventive-catalyst`).

The initial hypothesis combined three items inside one `v0.3.0+` design: production `OTLP` runtime twins, executable multi-repo contracts with atomic rollback, and proof-carrying `ReviewUnit` triage. The Goldfish reviews found that bundling all three creates a multi-plane design that breaks `16 GiB` laptop budgets, invites PII leaks from production telemetry, invents an impossible cross-forge two-phase commit, and overlaps `ADR-0033`, `ADR-0038`, and `ADR-0040`.

The refined architecture keeps **zero new crates** (`44` Track A crates, `L0` to `L4`, `0` upward edges) and splits the concept into **one shared `L0` proof-envelope seam** (`ProofObligation` and `EvidenceRef`) feeding four staged RFCs:

1. **`RFC-A` (`v0.3.0`, First — `B3-Review`, Implemented in [review.md](./review.md)):** Proof-carrying `ReviewUnit` triage with explainable discrete tiers, compact proof receipts, and anchored counterexample cards (`KERNEL_V16_DDL`, `85` tables).
2. **`RFC-B` (`v0.3.0`, Second — `B3-Contracts`, Implemented in [contracts.md](./contracts.md)):** Skew-safe cross-repo contracts (`N-1` / `N+1` compatibility checks and Expand-Migrate-Contract DAGs) built on `ExportSignatureSnapshot`, `.scip`, Cargo `[patch]` overlays, and `VerifierBackend` (`KERNEL_V17_DDL`, `87` tables).
3. **`RFC-C1` (`v0.3.0`, Third — `B3-Repro`, Implemented in [repro.md](./repro.md)):** Worktree-scoped `Red-First` incident reproducers from scrubbed local or offline fixtures (`KERNEL_V19_DDL`, `89` tables).
4. **`RFC-C2` (`v0.4.0+`, Phase 3 Twin — Implemented in [twin.md](./twin.md), [ADR-0048](../adr/0048-twin.md)):** Optional stateful runtime twins delegated to `Mandrh` `fork_world()` or `Tier1MicroVm` `Interop`, plus upstream-scrubbed `OTLP` error skeletons via `srx-telemetry`.

The `egm-inventive-catalyst` review also added a fourth homeostatic mechanism: **Counterfactual Shadow-Corpus Replay and Assumption-Carrying Proof Decay**. Candidate changes replay against anonymized historical tapes before merge. Merged proofs monitor boundary assumptions after merge and mint blind `srx-oracle` holdouts when reality drifts.

---

## Analysis

### 1. Staged Decomposition and Wire/Schema Hygiene

The three original pillars sit on separate execution planes and cannot ship as one monolithic RFC without coupling low-risk review UX to OS snapshotting. One shared `L0` data contract in `srx-proto` decouples all stages: `ProofObligation` and `EvidenceRef { kind, blake3_digest, producer_tier, status }`.

```mermaid
flowchart LR
    SEAM["L0 Seam (srx-proto ProofObligation and EvidenceRef)"]
    RFCA["RFC-A v0.3.0: B3-Review (ReviewUnit + Proof Receipts)"]
    RFCB["RFC-B v0.3.0: B3-Contracts (Skew-Safe N-1/N+1 DAG)"]
    RFCC1["RFC-C1 v0.3.0: B3-Repro (Offline Red-First Worktree)"]
    RFCC2["RFC-C2 v0.4.0+: Twin (Mandrh fork_world + OTLP)"]
    AUDIT["Frozen srx-audit.db v1 (ext_jcs digests only)"]

    RFCB --> SEAM
    RFCC1 --> SEAM
    RFCC2 --> SEAM
    SEAM --> RFCA
    RFCA --> AUDIT
```

| Stage | Target | Prerequisites | Kernel DDL & Frozen Seams | Wire Allocation (`EXT_TAG_CAP_EXT_V2 = 0x0009`) | New Crates |
| :--- | :--- | :--- | :--- | :--- | ---: |
| **`RFC-A` (`B3-Review`)** | `v0.3.0` (1st — Implemented: [review.md](./review.md)) | Accepted `ADR-0040` (`KERNEL_V15_DDL`, `srx_eval_v1`). Zero hard dep on Proposed `ADR-0038`. | `KERNEL_V16_DDL`: `1` additive companion table (`review_unit_proofs`, reusing `org_policy_state`). `srx-audit.db` v1 untouched (`ext_jcs` key `srx_review_proof_v1`). | `REVIEW_RANGE` `0x0DD9..=0x0DDB`, `0x0DDD` (`0x0DDC`, `0x0DDE..=0x0DDF` free; zero primary `u64` `CapFlags`). | `0` |
| **`RFC-B` (`B3-Contracts`)** | `v0.3.0` (2nd — Implemented: [contracts.md](./contracts.md)) | `RFC-A`, `B3` `.scip` (`FF-017`), `ADR-0036` trust walls. | `KERNEL_V17_DDL`: `contract_batches` and `contract_batch_repos` (`85 -> 87`). `ext_jcs` key `srx_contract_v1`. | `SDLC_RANGE` free tail `0x0DE5..=0x0DEA` (`EXT_CAP_CONTRACTS_V1` in `0x0009`). | `0` |
| **`RFC-C1` (`B3-Repro`)** | `v0.3.0` (3rd — Implemented: [repro.md](./repro.md)) | Accepted `ADR-0038` (`KERNEL_V14_DDL`), `RFC-A`, `RFC-B`, `KERNEL_V18_DDL` (`371d9e53e`). | `KERNEL_V19_DDL`: `incident_reproducers` linked to `replay_turns_v2` (`88 -> 89`). `ext_jcs` key `srx_twin_v1`. | `FRONTIER_RANGE` free tail `0x0DBC..=0x0DBF`; `EXT_CAP_REPRO_V1`. | `0` |
| **`RFC-C2` (Phase 3 Twin)** | `v0.4.0+` (Implemented: [twin.md](./twin.md)) | `srx-telemetry` (`v0.4.0`), `ADR-0008` `Tier1MicroVm`, `ADR-0033` `Mandrh`, `ADR-0007` `WASI 0.3`. | `CAS` + `cas_pins` only; zero new SQLite audit DB. `ext_jcs` key `srx_twin_v1`. | `MANDRH_RANGE` free tail `0x0D99..=0x0D9C` (`EXT_CAP_TWIN_V1` in `0x0009`; `0x0D9D..=0x0D9F` free). | `0` |

**Invariants preserved across all four stages:**

* `srx-audit.db` stays frozen at `user_version = 1` with `7` `STRICT` tables and `14` `ABORT` triggers. Do not add new `AuditCategory` variants or new `breaker_events.kind` values; route auto-clear escapes through `SystemicFaultStreak` / `RollingCleanRate` with `scope_id = "autoclear:<repo_id>"` and namespaced `ext_jcs`.
* `SRX_MOBILE_ABI_VERSION = 1` and its `8` exported C-ABI symbols stay frozen. Send mobile walkthrough cards inside existing `postcard` frames.
* Primary `u64` `CapFlags` keeps its `14` free bits (`1 << 50..=63`) untouched; negotiate each RFC with a UTF-8 capability token inside `EXT_TAG_CAP_EXT_V2 = 0x0009`.
* Trika walls hold (`ADR-0009`, `ADR-0033`): `sharbh` owns `srx-proto`, `srx-eval`, and `RuntimeTwinProvider`; `mandrh` consumes `srx-proto` one-way for `fork_world()`; `shulni` and `prangri` carry zero `v0.3.0` domain coupling.
* `srx-kernel` (`L0`) holds pure state machines and DDL types only; `srxd` never links `srx-vcs`, `srx-verify`, `srx-oracle`, `srx-telemetry`, `rustls`, or `iroh`.

### 2. TRIZ Contradictions, Inventive Transforms, and Homeostatic Pillar 4

Three immutable bounds constrain the design: (1) one-way secret/PII removal cannot keep literal secret bytes, and `Bucket N` can never override `Bucket D`; (2) external Git forges lack distributed two-phase commit; and (3) mechanical proofs certify only explicitly encoded properties, never unstated business intent.

| Contradiction | Inventive Transform | Core Mechanism | Secondary Trade-Off |
| :--- | :--- | :--- | :--- |
| **Incident fidelity** vs. **zero PII/secret custody and deterministic replay** | Extraction at the edge + Inversion + Preliminary Action | Slice only the causal read-set of a failing `trace_id` upstream of the laptop. Drop raw heap dumps and raw prod DB snapshots. Apply format-preserving pseudonymization with an ephemeral per-incident key. Replay boundary I/O stubs via `ReplayTapeV2` inside `AirgapLocal` `srx-oracle`. | Bugs triggered only by exact literal secrets require an explicit `DeclassificationReceipt`. Altered outbound requests can yield `TapeDiverged`. |
| **Atomic cross-repo evolution** vs. **independent merge queues** | Intermediary + Segmentation in Time + Beforehand Cushioning | Replace remote 2PC with a local CoW virtual tree (`multi_repo_projects`) and a 3-stage `Expand -> Migrate -> Contract` DAG inside `LocalRefineryQueue`. Require `N-1`/`N+1` dual-compatibility tests and pre-verified compensating revert DAGs before push. | Dual-version shims stay alive across Stages 1–2 and add one cleanup wave per breaking change. |
| **Zero-review-line speed** vs. **zero silent regressions and anti-smurfing** | Inversion + Dynamics + Blessing in Disguise | Restrict `0`-line auto-clear strictly to formatting, docs, SCIP-verified mechanical refactors, or `FormalProof` against `OperatorSigned` specs. Never auto-clear behavioral logic backed only by `DynamicTest`. Compute blast radius over the **reverse transitive SCIP call graph**; incomplete graphs fail closed to human review. Evaluate composed waves together to block salami splitting. Compile human rejections into `Bucket D` rules and `srx-oracle` holdouts. | Composed-cone escalation can trigger late `Hold` states when parallel agents edit shared modules. Policy thresholds need soak calibration. |
| **Formal contract precision** vs. **zero-PhD UX and 44-crate limit** | Self-Service + Preliminary Action + Extraction | Mine candidate contracts from OpenAPI/Proto schemas, `ReplayTapeV2` traffic, and past annotations as `UnverifiedCandidate` claims for 1-click human ratification. Lower ratified contracts onto `srx-ptc`, `Cedar`, and `srx-verify` with zero new crates. | Mined contracts risk codifying existing bugs until human ratification. Bounded `srx-ptc` scripts cannot express unbounded temporal properties without `VerifyLane 2`. |

**Added Mechanism — Counterfactual Shadow-Corpus Replay and Proof Decay (Pillar 4):**

1. **Pre-merge counterfactual diff:** Before promoting a `ReviewUnit` wave, `LocalRefineryQueue` replays a stratified PII-free `CAS` corpus of historical `ReplayTapeV2` sessions across both `base_oid` and `head_oid`. Each `ReviewUnit` reports identical vs. diverged sessions, exposing silent behavior shifts that pass unit tests. Intentional changes use explicit **Intentional-Delta Masks**.
2. **Post-merge proof decay:** Each proof receipt exports lightweight boundary assumptions (enum ranges, schema digests, cardinality bounds, `policy_epoch`). When live telemetry violates a proof assumption before an outage occurs, Sharbh appends a `ProofDecayed` tombstone via `srx-audit.db` `ext_jcs`, mints a blind `srx-oracle` holdout from the anonymized trace, and opens a pre-incident `Red-First` task.

**Ideal Final Result (IFR):** Routine mechanical edits auto-clear under auditable receipts. High-risk edits carry concrete counterexample cards instead of raw walls of diff. Every incident and human critique compiles into a deterministic check that shrinks future review load.

### 3. Hardware, Token, Storage, and Latency Ceilings (`16 GiB` Laptop)

On a `16 GiB` laptop, the OS, `srx-ui`, `srxd`, and tools consume `6–7.5 GiB` before an agent starts. Running `10–50` local stateful twins and parallel Rust builds causes OOM thrash, Cargo file-lock contention, and provider rate-limit storms.

| Resource | Unbounded Failure Mode | Mandatory Hard Ceiling |
| :--- | :--- | :--- |
| **`srxd` idle RSS** | Twin/OTLP/contract state bloats resident daemon | `< 50 MiB` CI gate; zero new heavy deps in `srxd` |
| **Local compile/verify leases** | Concurrent `rustc` + DB twins exceed `16 GiB` RAM | `<= 2` active compile/verify leases via `ResourceLeaseBroker` |
| **Local stateful twin RAM** | Parallel Postgres/service branches exhaust host | `1` shared CoW base, `<= 2` ephemeral branches, `<= 1.5 GiB` total |
| **Active local worktrees / CAS** | Unpruned `target/` and `ReplayTapeV2` burn `50–250 GiB` | `<= 4` active local worktrees; `<= 2 GiB` CAS tape LRU quota (`7 d` TTL) |
| **Tokens / incident** | Raw `OTLP` JSON + DB schema hits `50K–500K` tokens | `<= 4 KiB` pre-LLM distilled fault summary; `$0.50` repro cap (`<= 3` tries); `$2.00` contract cap (`<= 5` tries) |
| **Swarm WIP backpressure** | `50` agents manufacture unread high-risk queues | Auto-pause new agent dispatch when pending human `ReviewUnit`s `>= 5` (resume `< 5`) |
| **Fleet scale (`> 4` verifying agents)** | Laptop CPU/TPM cannot sustain `10–50` agents | Gated behind `v0.4.0` `srx-cluster` burst |

### 4. Two-Vocabulary UX and Four-Surface Ergonomics

Default output across `CLI`, `TUI`, `Desktop GUI`, and `Web 0 B JS` uses Developer Vocabulary only. Engine identifiers appear only under `--verbose`, diagnostics, or JSON output.

| Engine Term (`--verbose` / JSON) | Developer Term (Default Surfaces) |
| :--- | :--- |
| `ReplayTapeV2` / `IncidentBundleV1` | **incident replay** |
| `DbBranchProvider` / `DbBranchSnapshot` | **isolated DB snapshot** |
| `ReviewUnit` / `ProofBundle` | **auto-verified edit** / **review item** |
| `CounterexampleWitness` | **failure walkthrough** |
| `RiskTier` / `UnreviewedQueueDepth` | **review load** |
| `ContractBatch` / `SkewMatrix` | **cross-repo contract** |

* **Unified verb taxonomy:** `reproduce`, `contract`, `review`, `rollback` share identical semantics across `CLI`, `TUI`, `Desktop GUI`, and `Web 0 B JS`.
* **Persistent 4-stage lifecycle:** `Capture -> Reproduce [Red] -> Verify [Green] -> Review & Apply`. Local read-only steps run automatically; remote pushes, PR updates, contract changes, and rollbacks require human confirmation.
* **No silent auto-clear:** Every auto-cleared edit displays a `1–2` line **Proof Receipt** naming (a) the exact claim proven, (b) unverified assumptions, and (c) an `Expand diff` / `srx review show --cleared` escape hatch.
* **Explainable discrete tiers (no opaque numeric points):** Replace arbitrary score math with three tiers: `Auto-Verified`, `Standard Review`, and `Walkthrough Required`. Each elevation cites its structural trigger in one sentence. Cumulative aggregation across linked commits blocks micro-commit splitting. An audited `--break-glass --reason "..."` override prevents emergency paralysis.
* **`< 30 s` Counterexample Cards:** Show (1) copy-pasteable concrete input, (2) `<= 5` key state-transition lines, and (3) expected vs. actual result with `srx test save-counterexample <id>`. End with real dispositions (`Fix code`, `Narrow contract precondition`, `Accept risk with reason + expiry`), never passive checkboxes. Render via `<details>`/`<summary>`, `?step=N`, and `<form method="POST">` on `Web 0 B JS`.
* **Three-tier zero-config onboarding:** *Tier 0* reproduces from a local failing test, pasted `curl`, or stack trace over local SQLite with zero setup. *Tier 1* auto-binds a local `OTLP` receiver during `srx dev`. *Tier 2* enables opt-in remote `OTLP` + `DbBranchProvider` with a fail-closed redaction preview.
* **Replay Fidelity Badge & divergence view:** Declare captured vs. stubbed boundaries on every replay. When a replay exits green instead of reproducing, show the first span divergence point (*"Why Didn't It Fail?"*) and classify outcomes into `ReproducedRed`, `FixedGreen`, `TwinInfraDiverged`, or `NonDeterministicFlaky`.
* **Explicit rollback blast-radius labels:** Label every `--plan` preview as `Local Workspace [Atomic]`, `Unmerged PR Set [Reversible]`, or `Merged/Deployed/Schema [Compensating Action Required — Non-Atomic]`.

### 5. Existing Codebase Reuse vs. Minimal Net-New Seams

**Reuse directly (zero duplication):**

* `srx-kernel`: `DbBranchProvider`, `DbBranchSnapshot`, `HolisticCheckpoint`, `CheckpointCoordinator`, `WorkDagPlanner`, and namespaced `ext_jcs` (`FinOpsExtV1` precedent).
* `srx-verify`: `VerificationEnvelope`, `EvidenceTier`, `AssuranceRank`, `Disposition`, `evaluate_bug_refutation`, `evaluate_migration_sql`, `ingest_incident_alert`, `ReplayTapeV2` (`replay_tape.rs` and `replay.rs`), `SqliteVerifyCache`, `DiffScopeCeiling`, `AssertionBalanceGate`, `OfflineProofBundle`, and `tpbt1_`/`tpbt2_` tokens.
* `srx-vcs`: `NativeCowStrategyBackend`, `StagingCleanup`, `GhostOdbManager`, `LocalRefineryQueue`, `DeltaLog`, and `AnchoredReviewComment`.
* `srx-oracle` & `srx-mcp` & `srx-telemetry`: `OracleBarrier` (`AuthorView` / `AuditorView`), `DbIntrospect`, `ReadOnlyDbGuard`, `LocalTelemetryStore`, and `OtlpExportConfig`.
* `srx-store`: `holistic_checkpoints`, `multi_repo_projects`, `inbox_events`, `debug_hypotheses`, `debug_probes`, `refinery_queue`, `ghost_commits`, `ai_blame_spans`, `diff_annotations`, `decision_gates`, `taste_diff_events`, and `ReviewUnit` (`KERNEL_V15_DDL`).

**Minimal net-new seams (inside existing crates):**

1. **Clearance epoch check (`srxd` / `org_policy_state`, no `CacheKeyV2`):** Keep `SqliteVerifyCache` on existing `CacheKey` (do not collide with `replay_tape.rs` `verify_cache_v2_key`). Enforce `effective_epoch` and `effective_frozen` at review clearance time so policy freezes invalidate approvals without cold-flushing deterministic tool outputs.
2. **Default local `DbBranchProvider` (`srx-store` / `srx-kernel`):** Pure-Rust SQLite/CoW file-snapshot provider for `AirgapLocal`. Keep Postgres, Dolt, and Neon strictly as opt-in out-of-process `Interop` adapters behind `AgentPolicyGate` and `ScopedReverseProxy`. (`DoltgreSQL` remains disqualified.)
3. **`repo_id`-scoped `LocalRefineryQueue` & staging-ref saga (`srx-vcs`):** Extend single-repo branch locking to `(repo_id, target_branch)` with ephemeral dependency overlays (`[patch]` / workspace override), staging refs (`refs/heads/srx-contract/<batch_id>`), topological landing, and idempotent compensation.
4. **Bounded inbound `OTLP` skeleton parser (`v0.4.0` `srx-telemetry`):** Read exported `OTLP` JSON/NDJSON files or loopback sockets inside a lazy worker (never `srxd`), stripping free-text PII attributes, applying `LinearSecretMatcher`, and tagging all ingested payloads `TrustRank::UntrustedExternal`.

### 6. 3 AM SRE Debuggability, Kill-Switches, and Mandatory Proof Bars

* **One-command forensic bundle (`srx diag incident <id>`):** Joins hash-verified `srx-audit.db` rows, clearance epoch data, risk-tier triggers, twin `ScrubStatus` + `DbBranchSnapshot` LSN + `srx twin diff-divergence`, and per-repo saga state with copy-pasteable `srx contract reconcile` / `compensate` commands.
* **Zero-restart fail-closed kill-switch (`srx review freeze-autoclear --reason <id>`):** Persists a non-rewindable freeze under `scope_id = "autoclear:global"`, bumps `policy_epoch`, and demotes every auto-clear to mandatory human `Hold` without restarting `srxd`.
* **Automatic escape breaker:** Linking a `P0`/`P1` incident back to a previously auto-cleared `ReviewUnit` trips `SystemicFaultStreak` (threshold `1`), halts auto-clear, and forces a new `two-halves` detector rule before re-enabling.
* **Backup retention & expand-contract DDL:** Retain `.pre-vN.bak` until explicit soak confirmation (`>= 24 h` or `srx store gc-backup`), not `10 s`. Correlate every multi-repo step with one immutable `contract_tx_id` and W3C `traceparent`.

| Pillar | Progression | Mandatory Exit Trigger / Proof Bar |
| :--- | :--- | :--- |
| **`RFC-A` (`B3-Review`)** | `Shadow Only` -> `Tier-0 Auto-Clear` -> `Expanded Allowlist` | `>= 30` distinct active UTC days AND `>= 500` merged `ReviewUnit`s per cohort in shadow mode; `0` P0/P1 false-negative escapes; `0` missed seeded auth/concurrency/boundary bugs; `100%` clearance invalidation on `policy_epoch` / freeze change; `< 5 s` offline `freeze-autoclear` + `srx diag incident` drill. |
| **`RFC-B` (`B3-Contracts`)** | `Local Check` -> `Staging-Ref Dry-Run` -> `Saga Landing` | `100%` deterministic recovery when Repo `k` of `N` fails (branch protection, CAS conflict, drop, `SIGKILL`); `0` orphaned worktrees; `100%` of planted breaking ABI/schema changes fail Repo B pre-push (`two-halves` overlay check); `100%` hash-chained receipts per `contract_batch_id`. |
| **`RFC-C1` / `RFC-C2` (Repro & Twin)** | `Manual` -> `Advisory Red-First` -> `Gated Pre-Fix` | `>= 95%` red-first reproduction across `>= 30` seeded faults with `0` flips across `10x` offline `AirgapLocal` replays; `0` planted secret/canary leaks; `100%` of scrub-broken traces emit `TwinInfraDiverged` (never false `FixedGreen`); `0` orphaned DB branches across `100` `SIGKILL` injections; `srxd < 50 MiB` RSS. |

---

## Goals vs. Non-Goals

* **In-Scope Goals:**
  * Ship `RFC-A` (`B3-Review`) first on `ADR-0040`'s `ReviewUnit` with zero new crates, zero new `srx-audit.db` DDL, and zero dependency on Proposed `ADR-0038`.
  * Define one pure-data `L0` `ProofObligation` / `EvidenceRef` seam in `srx-proto` shared by `RFC-A`, `RFC-B`, `RFC-C1`, and `RFC-C2`.
  * Enforce strict Two-Vocabulary UX across `CLI`, `TUI`, `Desktop GUI`, and `Web 0 B JS`.
  * Enforce `16 GiB` laptop ceilings, `TrustRank::UntrustedExternal` quarantine for all external telemetry, clearance `policy_epoch` checks, and zero-restart kill-switches.
  * Reuse existing `srx-kernel`, `srx-verify`, `srx-vcs`, `srx-oracle`, `srx-mcp`, and `srx-store` seams throughout.
* **Out-of-Scope Non-Goals:**
  * Ingesting raw production crash dumps, heap snapshots, or unmasked production database rows onto developer laptops.
  * Executing distributed two-phase commit or force-push "atomic rollback" across remote Git repositories.
  * Auto-clearing behavioral logic changes backed only by `DynamicTest` or `Bucket::NonDeterministic` checks.
  * Adding new Track A runtime crates beyond `44`, modifying `srx-audit.db` v1 DDL, or breaking `SRX_MOBILE_ABI_VERSION = 1`.
  * Duplicating `Mandrh` `fork_world()` (`ADR-0033`) inside `sharbh` or building a custom formal-verification DSL.
  * Claiming `10–50` locally verified stateful-twin agents run concurrently on `16 GiB` laptop hardware.

---

## Alternatives Weighed

* **Monolithic 3-pillar `v0.3.0` RFC:** Rejected because it couples low-risk review UX (`RFC-A`) to multi-repo graph invalidation (`RFC-B`) and OS/VM snapshotting (`RFC-C2`), and creates proposed-on-proposed fragility against `ADR-0038`.
* **Raw production crash-dump and live DB snapshot ingestion onto laptops:** Rejected because arbitrary binary heaps defeat linear regex secret scrubbing, create severe GDPR/HIPAA/SOC2 exposure, and turn live prod payloads into indirect prompt-injection pipes.
* **Atomic remote multi-repo rollback (Git 2PC):** Rejected because independent Git forges have no distributed transaction coordinator and force-push on protected `main` is banned. Replaced with Expand-Verify-Contract DAGs and pre-verified compensating reverts.
* **Auto-clearing behavioral edits on `DynamicTest` or diff-size thresholds:** Rejected because `DynamicTest` cannot prove semantic soundness or stop transitive call-graph regressions and salami splitting.
* **Opaque numeric review-budget point scoring:** Rejected because developers distrust arbitrary point math, game thresholds via micro-commits, and freeze during outages. Replaced with explainable discrete tiers, cumulative wave aggregation, and audited `--break-glass`.
* **In-place mutation of `ReplayTape` v1 or a second SQLite audit database:** Rejected because mutating v1 breaks existing verifiers and a second audit DB creates dual-WAL split-brain against `srx-kernel.db` / `audit_outbox`.
* **Building a standalone runtime twin inside `sharbh`:** Rejected because it duplicates `ADR-0033` `Mandrh` `fork_world()` and breaks one-way `mandrh -> sharbh` architecture.
* **Custom formal-methods contract DSL / new `srx-contract` crate:** Rejected because it fails `< 30 s` developer ergonomics and violates the `44`-crate ceiling. Replaced with mined contracts lowered onto `srx-ptc`, `Cedar`, and `srx-verify`.
* **Bundling Postgres/Dolt/Neon SDKs or `tonic` gRPC into workspace crates:** Rejected because `AGENTS.md` classifies them as `Interop` and `deny.toml` / `srxd` RSS budgets forbid heavy network/DB drivers in core crates.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` enforces deny-wins auto-clear and cross-repo contract policy gates. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` backs `TrustRank::UntrustedExternal` quarantine on ingested telemetry. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Reward-hacking threats drive anti-smurfing risk aggregation and `two-halves` liveness. |
| [`2512.15374v3`](https://arxiv.org/abs/2512.15374v3) | `validate` | [memory](../research/memory.md) | `SCOPE` informs compiling human review critiques into deterministic rules. |

---

## Key Decisions & Staging for Next Steps

### Resolved Decisions
1. Split into `RFC-A` (`B3-Review`), `RFC-B` (`B3-Contracts`), `RFC-C1` (`B3-Repro`), and `RFC-C2` (`v0.4.0+` Twin) behind one `L0` `ProofObligation` / `EvidenceRef` seam.
2. Anchor immediate `egm-draft` work on **`RFC-A` (`B3-Review`)** only, keeping `RFC-A` independent of Proposed `ADR-0038`.
3. Negotiate capabilities strictly via UTF-8 tokens inside `EXT_TAG_CAP_EXT_V2 = 0x0009` and free tails (`REVIEW_RANGE` `0x0DD9..=0x0DDB`, `0x0DDD` with `0x0DDC` dropped; `SDLC_RANGE` `0x0DE5..=0x0DEA`; `FRONTIER_RANGE` `0x0DBC..=0x0DBF`).
4. Keep `srx-audit.db` frozen at `user_version = 1`, `SRX_MOBILE_ABI_VERSION = 1`, and Track A at `44` crates.
5. Fold **Pillar 4 (Counterfactual Shadow-Corpus Replay and Proof Decay)** into the roadmap once `RFC-A` and `RFC-C1` exist.
6. **Auto-clear default posture:** Ship `Auto-Verified` as *collapsed-by-default* (human batch-approve required) during the `30`-day / `>= 500` `ReviewUnit` shadow soak (`0` P0/P1 escapes). Allow opt-in immediate `Tier-0` auto-merge for formatting, docs, and SCIP-verified mechanical refactors only after passing the soak gate under an `OperatorSigned` `Cedar` policy.
7. **`RFC-B` contract target priority:** Target `OpenAPI`/`Protobuf` schemas plus Rust `Cargo` workspace path overlays (`[patch]` / workspace override) first so Sharbh dogfoods cross-repo contracts across `sharbh`, `mandrh`, `shulni`, and `prangri`, with a generic `VerifierBackend` command hook for other consumer test suites.
8. **Pillar 4 seam timing:** Reserve one optional `counterfactual_diff_digest: Option<[u8; 32]>` (`#[serde(default)]` for JSON tooling; shipped upfront for positional `postcard`) slot inside `RFC-A`'s `L0` `EvidenceRef` struct now so `RFC-C1` and Pillar 4 attach later with zero wire break.

### Handoff Readiness
All Step 3 decisions are locked. `RFC-A` (`B3-Review`) is implemented in [review.md](./review.md) (`cf203a90d`..`a487c9980`, `3c2184f1d`; `KERNEL_V16_DDL`, `85` tables). `RFC-B` (`B3-Contracts`) is implemented in [contracts.md](./contracts.md) (`7583cadf2`, `3828e4db3`, `3d52d4bd7`; `KERNEL_V17_DDL`, `87` tables). `RFC-C1` (`B3-Repro`) is implemented in [repro.md](./repro.md) (`929f48c08`, `27d7ebf7b`, `34fc0daba`, `cf9599d30`; `KERNEL_V19_DDL`, `89` tables). `RFC-C2` (`v0.4.0+` Phase 3 Twin) is implemented in [twin.md](./twin.md) (`6e1a97608`, `e29b2ccd4`, `536a77e69`, `8a15c886a`, [ADR-0048](../adr/0048-twin.md); `MANDRH_RANGE` `0x0D99..=0x0D9C`).
