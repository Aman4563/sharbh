# Sharbh Lexicographic HAVO, Checker Lifecycle, and Future-Cost Badges (`RFC-H1`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** `2026-12-30`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Sharbh Concept](./sharbh.md) | [Architecture](./architecture.md) | [Sovereignty](./sovereignty.md) | [Business](./business.md) | [GTM](./gtm.md) | [Convergence](./convergence.md) | [Frontier](./frontier.md) | [Reality-to-Proof ADE](./reality.md) | [Review Units](./review.md) | [Five-Layer Architecture](./rings.md) | [Core Principles](../principles/README.md) | [ADR-0007](../adr/0007-sandbox.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0028](../adr/0028-testing.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0038](../adr/0038-frontier.md) | [ADR-0040](../adr/0040-convergence.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This document defines **`RFC-H1`**, a Track A `v0.3.0+` RFC. Implementation starts after the five entry-gate items in Section 2 close.

`RFC-H1` delivers three Track A pillars. Together, they lower active human review effort while they keep current security, hardware limits, and checks:

1. **Lexicographic `HAVO`, reversibility-first prompt gate, and deterministic taste priors:** Record active attention metrics. Apply reversible defaults with visible provenance. Ask before execution only for hard-to-reverse choices and mandatory `P-03` approvals.
2. **Checker lifecycle metrics and quarantine-first rules:** Separate scratch work from verified delivery in `Build` mode. Keep `Lane 0` (`< 200 ms`) for pure-Rust AST checks only. Run MVP `.wasm` checkers under `srx_eval_v1` in `Lane 1`. Quarantine noisy checkers with `audit_outbox` records. Require a human `ApprovalReceipt` to retire an Active or Quarantined checker.
3. **Unweighted future-cost badges:** Emit unweighted runtime and repository metrics for `Review Bundle` triage. Put them in a scrubbed CAS blob referenced by `future_cost_cas_blake3`. Metrics cover reverse fan-out, idle RSS delta in MiB, and `30`-day file churn.

**Scope boundaries:** `RFC-H1` targets `KERNEL_V19_DDL`, strictly after `RFC-B` (`KERNEL_V17_DDL`) and `RFC-C1` (`KERNEL_V18_DDL`) in [reality.md](./reality.md). This RFC excludes three earlier ideas. First, self-host bootstrap verification moves to a standalone `Checkpoint 0C` RFC/ADR. Second, this RFC defers `Speculative Drafts` (`speculative_prebuilds`, `SpeculatePlanItem`) to `RFC-H1B` after `srx-dream` becomes a supervised daemon. Third, this RFC removes `symbol_edit_leases`, `assumption_approvals`, and `llm_prefix_pins` additions. Only `Tier 0/1` conflict counters remain.

**Strategic framework scope:** Repo-wide SWOT, STRIDE, TCO, JTBD, FMEA, and GTM analyses live in [sharbh.md](./sharbh.md), [sovereignty.md](./sovereignty.md), [business.md](./business.md), [gtm.md](./gtm.md), and [architecture.md](./architecture.md). `RFC-H1` specifies only delta architecture, contracts, risks, and implementation steps.

### Key Terms and Acronyms

| Term | Definition |
| :--- | :--- |
| `HAVO` | Human Attention per Verified Outcome. It puts safety floors above active review time and cost. |
| `TrustRank` | Five-level origin trust score (`0..=4`) in [principles/README.md](../principles/README.md). `2` is `ToolOutput`; `4` is `OperatorSigned`. |
| `Track A` / `Track B` | Pure-Rust ADE workspace (`Track A`) versus separate compiler/GUI repos (`Track B`). `cagebench` Track B is a separate sandbox suite. |
| `G10` | `Shulni` compiler differential-fuzz gate (`10,000` tests) required before `WASI 0.3`. |
| `JCS` / `ext_jcs` | RFC 8785 canonical JSON stored in `srx-audit.db` extension columns. |
| `Checkpoint 0C` | Self-host security gate for edits that touch protected Track A crates. |
| `ADEMark` | Benchmark harness in `crates/srx-verify/src/bench.rs`. It measures startup, idle RSS, and task metrics. |
| `cagebench` | Sandbox confinement suite that checks isolation probes and canary-leak bounds. |
| `SCIP` | Index in `crates/srx-index/src/scip.rs`. It gives symbol references and completeness status. |
| `DSSE` | Dead Simple Signing Envelope checked with `ed25519_dalek` in `crates/srx-verify/src/dsse.rs`. |
| `CAS` | Content-addressed blob store keyed by `BLAKE3` digest and pinned in `cas_pins`. |
| `P-03`, `P-04`, `P-05`, `P-09`, `P-13` | Human consent (`P-03`), determinism (`P-04`), audit trail (`P-05`), retry cap (`P-09`), and laptop RAM slot (`P-13`). See [principles/README.md](../principles/README.md). |

### Workspace Invariants

All workspace invariants remain intact:

* Principles `P-01` through `P-15` in [principles/README.md](../principles/README.md) remain unchanged.
* Track A stays at `44` pure-Rust crates (`L0` through `L4`, zero upward Cargo edges).
* `srxd` (`L0`) stays under `50 MiB` idle RSS and under `150 ms` cold start on `16 GiB` laptops.
* `srx-audit.db` stays frozen at `user_version = 1` with zero schema edits. `normalize_ext_jcs` enforces `64 KiB`; `format_verify_receipt_pointer_ext_jcs` and `HavoExtV1::validate()` enforce `4 KiB`.
* `RFC-H1` adds four `STRICT` tables in `KERNEL_V19_DDL` and uses zero primary `u64` `CapFlags` bits.
* Default surfaces keep the six plain-English primitives (`Restore Point`, `Task`, `Session`, `Permission Scope`, `Proof Receipt`, `Review Bundle`). They separate `Deterministic Check` from `Probabilistic Heuristic` and extend `srx --safe-mode`.

## The Problem

Three gaps block safe review-load reduction in Sharbh as parallel tasks grow:

1. **Unmeasured active review effort and early prompts:**
   `compute_receipts.human_wait_ms` records calendar wait time (with overnight pauses), not active review duration. Prompts before execution on reversible choices waste attention. One scalar attention number causes weak checks (`P-04`) and careless approvals (`P-03`).

2. **Unmeasured checker health and binary exploration rules:**
   Without run, catch, false-positive, and flake counts, large checker suites slow edit loops or become noisy. Strict Checkers-First rules before scratch edits slow prototypes, while skipped checks on protected paths leak defects. Silent auto-deletion lets faulty runs remove real checks.

3. **No maintenance indicators during review:**
   In `Review Bundle` triage, developers see pass or fail results and diff size. They lack unweighted indicators of reverse fan-out, idle RSS delta, and recent file churn.

## Goals

* **Lexicographic `HAVO` improvement:** Cut paired median `human_active_review_ms` and paired mean/median `human_prompt_interrupts` per logical verified `task_id` by `>= 15%`. Hold `0` `P-03` bypasses and `0` probabilistic overrides of deterministic checks. Hold `0` P0/P1 escapes across a `30`-day / `>= 500`-item cohort soak with `measured_coverage_ratio >= 0.80`.
* **Bounded check latency:** Keep `Lane 0` under `200 ms` with pure-Rust AST and `srx-lint` rules only. Run MVP `.wasm` checkers under `srx_eval_v1` in `Lane 1` with symbol-cone selection (`O(changed_symbols)`).
* **Deterministic taste safety:** Enforce canonical `decision_key`, `Client | Admin`-only writes, `expected_reset_epoch`, `source_event_id` dedup, and `UndoToast` rollback. Keep `srx-audit.db` history intact on reset.
* **Laptop resource limits:** Keep `srxd` under `50 MiB` idle RSS (`> 45 MiB` is a release gate freeze). Keep RAM during an `8 h` soak `<= 12 GiB` (`>= 10/12` DAG tasks merged, `<= 2` active compile leases). Keep emergency freezes on `Lane::Control` under `5 s`.
* **Surface parity and safe recovery:** Show unweighted badges, `[Pin as repo rule]`, `[Forget]`, and `Partial code index` on CLI and `Web 0 B JS`. Extend `srx --safe-mode` to disable taste defaults and probabilistic heuristics.

## Non-Goals

* Do not include self-host bootstrap verification in `RFC-H1`.
* Do not ship `Speculative Drafts` (`speculative_prebuilds`, `SpeculatePlanItem`, `PowerSourceProbe`) before `srx-dream` becomes a supervised daemon.
* Do not add `symbol_edit_leases`, `assumption_approvals`, `llm_prefix_pins` columns, or the `kv_prefix_leases >= 85%` gate.
* Do not enable `WASI 0.3` Component Model or `Shulni` effect rows on Track A before `G10`.
* Do not define `DelegatedPolicyEnvelopeV1`, autonomous dev/prod loops, or cross-company A2A contracts (`RFC-H2`).
* Do not train LoRA adapters, code world models, or agent populations (`RFC-H3`, `v0.4.0+`, `>= 64 GiB` GPU).
* Do not replace Git/POSIX as Track A source of truth (`RFC-H4`, `shulni` after `G10`).
* Do not build compute markets, zero-knowledge settlement, crypto wallets, or XR canvases in Sharbh core (see `P-06` in [principles/README.md](../principles/README.md) and [sharbh.md](./sharbh.md)).
* Do not delete `crates/srx-verify/src/replay_tape.rs` (replay formats stay separate per [adr/0038-frontier.md](../adr/0038-frontier.md) and [adr/0040-convergence.md](../adr/0040-convergence.md)).
* Do not add `binary_size_bytes`, `reverts_30d`, composite numeric scores, new Track A crates, or primary `u64` `CapFlags` bits.

## Open Questions

None. All architectural choices are resolved inside `RFC-H1`. Deferred work sits in `## Future Improvements`.

## Critical User Journeys (CUJs)

### H1-CUJ-1: Reversibility-First Prompt Gate and Taste Provenance

* **Given:** A developer starts a `Task` in an untainted trusted repository with `taste_priors` rows recorded through `CMD_TASTE_EVENT_RECORD` (`Client | Admin`).
* **When:** The agent meets one AST-verified `FormatOnly` choice and one `HardToReverse` public API or protected-path choice.
* **Then:** The agent applies the `FormatOnly` default silently when `accept_count >= 3`, `reject_count == 0`, and `forgotten_ns IS NULL`. It attaches a `Restore Point`, `UndoToast`, and actions `[Pin as repo rule]` and `[Forget]`. A click on `[UndoToast]` restores the `Restore Point` and increments `reject_count`. For the `HardToReverse` choice, the agent sends `ReversibilityPromptBatch` (batches of at most `5` items) and shows mandatory `P-03` approvals separately. `srx taste show` lists active priors, `srx taste reset` clears counts and increments `reset_epoch`, and `srx --safe-mode` disables taste defaults.

### H1-CUJ-2: Scratch Delivery, Verified Delivery, and Checker Quarantine

* **Given:** A developer runs a `Task` in `Build` mode (`delivery_mode = 'Scratch'` on non-protected paths, or `'Verified'` on protected paths/bugfixes). `Explore` and `Plan` stay read-only under `inv-9-plan-explore-readonly`.
* **When:** Edits run and one `Lane 1` checker crosses quarantine limits inside a tumbling `14`-day window (`runs >= 20`, and `flakes / runs >= 0.10` or `false_positives / runs >= 0.20`).
* **Then:** `Scratch` treats `Draft` checkers as advisory. `Verified` enforces Checkers-First before edits. `Lane 0` finishes in `< 200 ms` with zero Wasm. `Lane 1` runs symbol-cone checkers (or a capped fallback when `GraphCompleteness != Exact`). `srxd` moves the noisy checker to `Quarantined`, triggers `WalkthroughRequired`, and enqueues an `audit_outbox` record. Retirement to `Retired` requires `SocketPlane::Admin` and a bound `retire_approval_event_id`.

### H1-CUJ-3: Unweighted Future-Cost Badges in `Review Bundle`

* **Given:** A `Task` finishes checks with `srx-index` active and an `ADEMark` baseline in `verify_receipts` for the target branch.
* **When:** The developer opens `srx review` or `Web 0 B JS` (`GET /review`).
* **Then:** Both surfaces show unweighted metrics from a scrubbed CAS blob linked by `future_cost_cas_blake3`. Metrics cover `reverse_fan_out` (with `fan_out_truncated`), `idle_rss_delta_mib`, and `churn_30d` beside the `RFC-A` tier. If no baseline exists, the UI omits the RSS badge. If `GraphCompleteness != Exact`, the UI shows `Partial code index`.

---

## Technical Plan (Architecture)

### 1. Runtime Topology and `L0`–`L4` Layer Isolation

Arrows show **runtime IPC and storage flow**, not Cargo dependencies. Track A stays at `44` crates with zero upward Cargo edges (`L1` `srx-verify` never imports `L2` `srx-index` or `L4` `srx-wasm`). `srxd` never holds the `kernel_db` mutex across worker IPC, and worker timeouts fail closed.

```mermaid
flowchart TD
    AGENT["L1 srx-agent: UncertaintyGate and ReversibilityPromptBatch"]
    VERIFY["L1 srx-verify: Lane 0 AST and FutureCostProxyEvaluator"]
    VCS["L1 srx-vcs: GixVcsReader file_churn_30d and conflict counters"]
    INDEX["L2 srx-index: SCIP reachability and GraphCompleteness"]
    WASM["L4 srx-wasm: Lazy Lane 1 EvalV1TimedOutcome runner"]
    WEB["L3 srx-web and L1 srx CLI: Review Bundle and taste controls"]
    SRXD["L0 srxd: Sole DB writer, IPC assembler, Review and Serial lanes"]
    KERNEL["L0 srx-kernel.db: KERNEL_V19_DDL plus audit_outbox"]
    CAS["BLAKE3 CAS: scrubbed blobs plus cas_pins"]
    AUDIT["Frozen srx-audit.db v1: audit_events and tombstones"]

    AGENT --> SRXD
    VERIFY --> SRXD
    VCS --> SRXD
    INDEX --> SRXD
    WASM --> SRXD
    WEB --> SRXD
    SRXD -- "1. write blob" --> CAS
    SRXD -- "2. IMMEDIATE tx + cas_pins + outbox" --> KERNEL
    SRXD -- "3. drain audit_outbox" --> AUDIT
```

### 2. Entry Gate Prerequisites (5 Open Items)

These baseline components already exist on `origin/main` and need no changes:

* Review and schema: `crates/srx-verify/src/review_proof.rs` (`563` LOC), `crates/srxd/src/review.rs` (`1,335` LOC, `0x0DD9..=0x0DDB`, `0x0DDD`), `crates/srxd/src/rpc_lanes.rs` (`0x0DDB => Lane::Control`, `0x0DDA => Lane::Serial`), `KERNEL_V16_DDL` (`85` tables), and `srx-kernel.db::audit_outbox`.
* Hardware, policy, and index: `crates/srx-sandbox/src/provider.rs`, `crates/srx-sandbox/src/tier1.rs` (`Tier1DispatchRouter`, `MandrhRpcSandboxConfig`), `crates/srx-sys/src/hardware.rs` (`RawPowerState`), `crates/srx-policy/src/local_rules.rs` (`TwoHalvesLivenessReceipt`), `crates/srx-index/src/scip.rs` (`ReverseQueryLimits`, `query_reverse_protected_reachability_in_graph`, `map_index_completeness_to_proto`), and `format_taste_markdown_entry` (`crates/srx-store/src/kernel_db.rs:94-130`).
* Surfaces and CLI: `crates/srx-web/src/review.rs` (`316` LOC), `crates/srx-web/src/server.rs`, `crates/srx-web/src/csp.rs` (`DOCUMENT_CSP`), `crates/srx/src/main.rs` (`Cli::safe_mode`), `crates/srx/src/review.rs`, and `crates/srx/src/diag.rs`.

`KERNEL_V19_DDL` implementation waits for these five open items:

1. **Publish baseline receipts:** Run `cargo xtask bench cuj1` (`srxd < 50 MiB` idle RSS, `< 150 ms` cold start, `0` leaked CoW worktrees after `SIGKILL`). Run the `cagebench` runner (`24/24` probes, `0` canary leaks, `<= 2%` benign abort rate).
2. **Promote `ADR-0038`:** Move [adr/0038-frontier.md](../adr/0038-frontier.md) from `Proposed` to `Accepted` after all `9` `Tier 1` tests pass.
3. **Align `Tier1DispatchRouter::with_mandrh` (global release gate):** Verify `MandrhRpcSandboxConfig` (`crates/srx-sandbox/src/tier1.rs`) and `crates/srxd/src/mandrh_rpc.rs` match advertised capabilities. This is a global release gate, not a technical dependency of `RFC-H1`.
4. **Land `RFC-B` (`v0.3.0`, `KERNEL_V17_DDL`):** Complete contract batches defined in [reality.md](./reality.md).
5. **Land `RFC-C1` (`v0.3.0`, `KERNEL_V18_DDL`):** Complete offline incident reproducers defined in [reality.md](./reality.md).

### 3. Wire Contract (`crates/srx-proto/src/version.rs` and `crates/srxd/src/rpc_lanes.rs`)

`RFC-H1` uses zero primary `u64` `CapFlags` bits (`50` of `64` bits are in use). Peers negotiate two UTF-8 constants inside `EXT_TAG_CAP_EXT_V2 = 0x0009`:

* `EXT_CAP_HAVO_V1 = "havo_v1"`
* `EXT_CAP_CHECKER_LIB_V1 = "checker_lib_v1"`

`RFC-H1` allocates seven contiguous opcodes in `HAVO_RANGE_START = 0x0BE0..=HAVO_RANGE_END = 0x0BE6` (inside `DREAM_START`), so `0x0BE7..=0x0BFF` stay free. Reads run on `Lane::Review` (`2` permits); writes run on `Lane::Serial` (`1` permit). `srxd` denies `SocketPlane::Worker` on all seven opcodes.

| Opcode | Constant | Admission Lane | `SocketPlane` | Purpose |
| :--- | :--- | :--- | :--- | :--- |
| `0x0BE0` | `CMD_HAVO_SUMMARY_GET` | `Lane::Review` | `Client \| Admin` | Read `HAVO` rollups and coverage ratio |
| `0x0BE1` | `CMD_HAVO_SAMPLE_REPORT` | `Lane::Serial` | `Client \| Admin` (`Admin` for escape backfill) | Upsert `HAVO` metrics or mark `p0_p1_escape = 1` |
| `0x0BE2` | `CMD_TASTE_PRIOR_LIST` | `Lane::Review` | `Client \| Admin` | Read active `taste_priors` rows for `srx taste show` |
| `0x0BE3` | `CMD_TASTE_EVENT_RECORD` | `Lane::Serial` | `Client \| Admin` | Atomically record human taste event and update `taste_priors` |
| `0x0BE4` | `CMD_TASTE_PRIOR_MUTATE` | `Lane::Serial` | `Client \| Admin` | Pin rule (`.srx/taste.md`), set `[Forget]`, or run `ResetAll` |
| `0x0BE5` | `CMD_CHECKER_STATS_LIST` | `Lane::Review` | `Client \| Admin` | Read `checker_library_stats` health and state |
| `0x0BE6` | `CMD_CHECKER_LIFECYCLE_DECIDE` | `Lane::Serial` | `Client \| Admin` (`Admin` for `Restore`/`Retired`) | Promote, quarantine, restore, or retire checker |

**Downgrade rules (protocol skew `N-1` / `N-4`):** Peers without `EXT_CAP_HAVO_V1` omit `HAVO` badges, skip `taste_priors` silent defaults, and prompt on both `Reversible` and `HardToReverse` items. Peers without `EXT_CAP_CHECKER_LIB_V1` skip quarantine UI actions and fail closed to `WalkthroughRequired` on unknown checker states. Unknown `0x0BE0..=0x0BE6` opcodes return `UnsupportedCapability`. *(Note: "previous-generation binary" means the self-host `Checkpoint 0C` verifier, distinct from `N-1` protocol skew.)*

**Concrete DTOs (`crates/srx-proto/src/havo.rs`, `#![no_std]`, `#[serde(deny_unknown_fields)]`):**

* **Enums (`as_str()` / `parse_str()` matching SQLite `CHECK` labels):**
  * `Reversibility`: `Reversible`, `HardToReverse`.
  * `TasteOutcome`: `Accept`, `Reject`, `UndoToast`.
  * `TasteMutateAction`: `PinRule`, `Forget`, `ResetAll`.
  * `CheckerKind`: `Lane0Ast`, `Lane1WasmEvalV1`.
  * `CheckerState`: `Draft`, `Active`, `Quarantined`, `Retired`.
  * `OverrideKind`: `ReversibleUndo`, `HardToReverseOverride`, `PolicyReject`, `SafeModeBypass`.
  * `HavoSurface`: `Cli`, `Tui`, `Desktop`, `WebZeroJs`.
* **Constants:** `MAX_REPO_ID_BYTES = 128`, `MAX_DECISION_KEY_BYTES = 128`, `MAX_DEFAULT_VALUE_BYTES = 128`, `MAX_RULE_ID_BYTES = 96`, `MAX_CHECKER_ID_BYTES = 96`, `MAX_OBLIGATION_KIND_BYTES = 64`, `MAX_TASTE_LIST = 128`, `MAX_CHECKER_LIST = 256`, `MAX_WINDOW_DAYS = 90`, `MAX_ACTIVE_REVIEW_MS = 86_400_000`, `MAX_PROMPT_INTERRUPTS = 100`.

| Struct Pair | Exact Fields (Rust Types) | Notes |
| :--- | :--- | :--- |
| `HavoSummaryReq` / `HavoSummaryResp` | Req: `repo_id: String`, `window_days: u16`. Resp: `median_active_review_ms: Option<u64>`, `mean_interrupts: Option<f64>`, `median_interrupts: Option<u64>`, `measured_coverage_ratio: f64`, `unmeasured_web_count: u64`, `policy_approvals_shown: u64`, `p0_p1_escapes: u64`. | `None` if zero measured rows. |
| `HavoSampleReportReq` / `HavoSampleReportResp` | Req: `task_id: [u8; 16]`, `change_id: [u8; 16]`, `session_id: [u8; 16]`, `review_id: Option<[u8; 16]>`, `repo_id: String`, `obligation_kind: String`, `tier: ReviewTier`, `surface: HavoSurface`, `active_review_ms: u64`, `human_wait_ms: u64`, `prompt_interrupts: u32`, `policy_approvals_shown: u32`, `assumptions_shown: u32`, `assumptions_overridden: u32`, `override_kind: Option<OverrideKind>`, `cost_micro_usd: u64`, `verified_outcome_digest: Option<[u8; 32]>`, `escape_incident_id: Option<[u8; 16]>`. Resp: `rollup_id: [u8; 16]`, `p0_p1_escape: bool`. | `srxd` derives `surface_measured` from `surface` (`WebZeroJs => false`). |
| `TastePriorListReq` / `TastePriorV1` | Req: `repo_root_hash: [u8; 32]`, `include_forgotten: bool`, `limit: u16`. Item: `decision_key: String`, `default_value: String`, `reversibility: Reversibility`, `accept_count: u64`, `reject_count: u64`, `pinned_rule_id: Option<String>`, `forgotten_ns: Option<i64>`, `reset_epoch: u64`, `updated_ns: i64`. | Caps `limit <= MAX_TASTE_LIST`. |
| `TasteEventRecordReq` / `TasteEventRecordResp` | Req: `repo_root_hash: [u8; 32]`, `decision_key: String`, `default_value: String`, `outcome: TasteOutcome`, `source_event_id: [u8; 16]`, `expected_reset_epoch: u64`. Resp: `accept_count: u64`, `reject_count: u64`, `reset_epoch: u64`, `deduped: bool`. | No `trust_rank` or `reversibility` on wire. |
| `TastePriorMutateReq` / `TastePriorMutateResp` | Req: `repo_root_hash: [u8; 32]`, `action: TasteMutateAction`, `decision_key: Option<String>`, `pinned_rule_id: Option<String>`. Resp: `reset_epoch: u64`, `pinned_path: Option<String>`. | `PinRule` writes `.srx/taste.md` through `format_taste_markdown_entry`. |
| `CheckerStatsListReq` / `CheckerStatsV1` | Req: `state_filter: Option<CheckerState>`, `limit: u16`. Item: `checker_id: String`, `checker_kind: CheckerKind`, `cas_blake3: [u8; 32]`, `state: CheckerState`, `runs: u64`, `catches: u64`, `false_positives: u64`, `flakes: u64`, `p95_ms: u64`, `window_start_ns: i64`, `last_caught_ns: Option<i64>`, `activation_audit_event_id: Option<[u8; 16]>`. | Caps `limit <= MAX_CHECKER_LIST`. |
| `CheckerLifecycleDecideReq` / `Resp` | Req: `checker_id: String`, `cas_blake3: [u8; 32]`, `target_state: CheckerState`, `liveness_receipt_cas: Option<[u8; 32]>`, `retire_approval_event_id: Option<[u8; 16]>`. Resp: `state: CheckerState`, `audit_event_id: [u8; 16]`. | `Admin` required for `Restore` and `Retired`. |
| `FutureCostInputV1` | `visited_nodes: u32`, `truncated: bool`, `graph_completeness: IndexCompleteness`, `churn_30d: u32`, `baseline_rss_mib: Option<u64>`, `candidate_rss_mib: Option<u64>`. | Built by `srxd` from IPC and `verify_receipts`. |
| `FutureCostBadgesV1` | `reverse_fan_out: u32`, `fan_out_truncated: bool`, `graph_completeness: IndexCompleteness`, `idle_rss_delta_mib: Option<i64>`, `churn_30d: u32`. | Stored in CAS via `future_cost_cas_blake3`. |

### 4. Storage Contract (`KERNEL_V19_DDL` in `crates/srx-store/src/ddl.rs`)

Live `srx-kernel.db` is at `KERNEL_V16_USER_VERSION = 16` (`85` `STRICT` tables). [reality.md](./reality.md) reserves `KERNEL_V17_DDL` for `RFC-B` and `KERNEL_V18_DDL` for `RFC-C1`. `RFC-H1` advances to `KERNEL_V19_USER_VERSION = 19` with `KERNEL_V19_TABLE_COUNT = KERNEL_V18_TABLE_COUNT + 4`. All `*_ns` columns store Unix epoch nanoseconds.

```sql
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
CREATE INDEX idx_havo_rollups_repo_created ON havo_attention_rollups (repo_id, created_ns);
CREATE INDEX idx_havo_rollups_review ON havo_attention_rollups (review_id);

CREATE TABLE taste_priors (
    repo_root_hash BLOB NOT NULL CHECK (length(repo_root_hash) = 32),
    decision_key TEXT NOT NULL CHECK (length(decision_key) <= 128),
    default_value TEXT NOT NULL CHECK (length(default_value) <= 128),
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

CREATE TABLE taste_event_dedup (
    source_event_id BLOB PRIMARY KEY CHECK (length(source_event_id) = 16),
    created_ns INTEGER NOT NULL
) STRICT;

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
    activation_audit_event_id BLOB NULL CHECK (activation_audit_event_id IS NULL OR length(activation_audit_event_id) = 16),
    retire_approval_event_id BLOB NULL CHECK (retire_approval_event_id IS NULL OR length(retire_approval_event_id) = 16),
    updated_ns INTEGER NOT NULL,
    CHECK (state <> 'Active' OR (liveness_receipt_cas IS NOT NULL AND activation_audit_event_id IS NOT NULL)),
    CHECK (state <> 'Retired' OR retire_approval_event_id IS NOT NULL)
) STRICT;
CREATE INDEX idx_checker_stats_state ON checker_library_stats (state);
```

* **CAS owner kinds and retention:** Add `HAVO_CHECKER_CAS_OWNER_KIND = "havo_checker"` and `HAVO_FUTURE_COST_CAS_OWNER_KIND = "havo_future_cost"`. Sweep expired pins through `gc_havo_cas` (following `gc_review_cas` in `crates/srxd/src/review.rs:1134`). `Quarantined` checker pins stay inside the `2 GiB` CAS LRU quota. Hot queries scan a `90`-day window; retention never deletes rows with `p0_p1_escape = 1`.
* **Transactional `audit_outbox` commit order:** Every write with `*_cas_blake3` runs three `srxd` steps. First, write the scrubbed `BLAKE3` blob to CAS. Second, in one `IMMEDIATE` `srx-kernel.db` transaction, commit the table row, `cas_pins`, and an `audit_outbox` entry with `HavoExtV1`. Third, drain `audit_outbox` through `AuditStore::append_idempotent` into frozen `srx-audit.db` v1.
* **`HavoExtV1` schema (`"srx_havo_v1"`, `MAX_HAVO_EXT_JCS_BYTES = 4096`):** Fields: `schema_ver: u32` (`1`), `kind: String` (`TasteEvent` | `TasteMutate` | `CheckerLifecycle` | `HavoEscape`), `checker_id: Option<String>`, `cas_blake3: Option<String>`, `decision_key: Option<String>`, `reset_epoch: Option<u64>`. Use existing `AuditCategory` values: `PolicyDecision` (taste), `TaskLifecycle` (activate/quarantine), `OperatorOverride` (retire approval), and `Tombstone` (retract prior event). Checker tombstones target strictly `AuditTable::AuditEvents` with `activation_audit_event_id`.
* **`ext_jcs` cap note:** `normalize_ext_jcs` enforces `64 KiB` and uses substring matching (`canonical.contains(KEY)`), so `HavoExtV1` strings must avoid `"srx_finops_v1"`, `"srx_assure_v1"`, and `"srx_review_proof_v1"`. `format_verify_receipt_pointer_ext_jcs` and `HavoExtV1::validate()` enforce the `4 KiB` cap.
* **`KernelStore` methods:** `upsert_havo_rollup`, `query_havo_summary`, `mark_havo_escape`, `list_taste_priors`, `record_taste_event_tx`, `mutate_taste_prior_tx`, `register_draft_checker`, `record_checker_run`, `record_checker_false_positive`, `apply_checker_lifecycle_tx`, `list_checker_stats`.

### 5. Lexicographic `HAVO`, Reversibility-First Gate, and Taste Rules

* **Operational metric definitions:**
  * `human_active_review_ms`: focused interactive session duration with a `30 s` idle cutoff on CLI, TUI, and Desktop. On `Web 0 B JS`, `srxd` sets `surface_measured = 0` and excludes those rows from median focus rollups.
  * `human_prompt_interrupts`: `1` per `ReversibilityPromptBatch` (if `> 5` `HardToReverse` items arise, split into batches of `5`). Mandatory `P-03` approvals increment `policy_approvals_shown` separately. `UndoToast` does not increment `human_prompt_interrupts`.
* **Rollup `UPSERT` and escape rule:** On `(task_id, change_id)` conflict, `upsert_havo_rollup` sums incremental counts/durations, keeps the maximum `verified_outcome_digest` presence, and enforces monotonic `p0_p1_escape` (`0 -> 1` only). `escape_incident_id` backfill requires `SocketPlane::Admin` inside `0x0BE1` and does not call `AutoVerified`-only `record_review_escape_incident`.
* **Lexicographic evaluation and cohort gate:** Rank 1 checks safety floors (`0` `P-03` bypasses, `0` probabilistic overrides, `0` P0/P1 escapes across `30` days / `>= 500` items, `measured_coverage_ratio >= 0.80`). Ties on Rank 1 compare Rank 2: sum `human_active_review_ms` and `human_prompt_interrupts` across rows that share `task_id`. Both metrics must drop `>= 15%` independently (paired median for `human_active_review_ms`; paired mean with median check for small-integer `human_prompt_interrupts`). Band `10%–14.9%` pauses promotion; `< 10%` halts taste defaults. Rank 3 compares `cost_micro_usd`.
* **Taste capture and authority:** Legacy `taste_diff_events`, `decision_gates`, and `review_dismissed_feedback` stay untouched. `CMD_TASTE_EVENT_RECORD` accepts `Client | Admin` only, rejects tainted sessions (`sessions.tainted != 0`), rejects stale `expected_reset_epoch`, and deduplicates `source_event_id` in `taste_event_dedup`. `srxd` derives `TrustRank` from the authenticated plane (`SRX-ASSURE-04`). Keys match `"<category>:<normalized_slug>"` in ASCII `[a-z0-9:_-]`, length `<= 128` bytes.
* **Static reversibility classifier:** Only AST-verified `FormatOnly` and `DocsOnly` categories take the unconditional `< 1 ms` `Reversible` fast path. Private-local refactors stay `HardToReverse` unless a pre-computed `Exact` snapshot shows empty `reached_protected_roots`. Public API, schema, wire, dependency, policy, `is_review_protected_path` hits, and unknown categories fail closed to `HardToReverse`. `srxd` re-runs this classifier on read and write.
* **Prior lifecycle and `.srx/taste.md`:** Silent defaults apply only when `reversibility == Reversible`, `accept_count >= 3`, `reject_count == 0`, and `forgotten_ns IS NULL`. If a different `default_value` receives `Accept`, reset `accept_count = 1`, `reject_count = 0`, and replace `default_value`. A click on `[UndoToast]` restores the `Restore Point` and increments `reject_count`. `forgotten_ns` suppresses the prior monotonically until `ResetAll`. `ResetAll` sets counts to `0`, clears `forgotten_ns`, increments `reset_epoch`, and keeps `.srx/taste.md` intact. `[Pin as repo rule]` writes `.srx/taste.md` on explicit human approval through `format_taste_markdown_entry` (`crates/srx-store/src/kernel_db.rs:94-130`). `HardToReverse` rows never auto-apply or silently pin.

### 6. Checker Lifecycle and Unweighted Future-Cost Badges

* **Mode split:** Keep `Explore` and `Plan` read-only (`inv-9-plan-explore-readonly` stays intact). Add session tag `delivery_mode: Scratch | Verified` inside `Build` mode. `Scratch` treats `Draft` checkers as advisory on non-protected paths. `Verified` enforces Checkers-First on protected paths or `Bugfix`/`Regression` tasks. At least one deterministic `Lane 0` or `Lane 1` checker must cover the changed scope before code edit.
* **Execution lanes and `EvalExitClass`:** `Lane 0` (`< 200 ms`) runs pure-Rust AST and `srx-lint` rules with zero Wasm. `Lane 1` runs MVP `.wasm` checkers under `srx_eval_v1` in lazy `L4` `srx-wasm`. Keep `EvalV1Outcome` unchanged (`#[serde(deny_unknown_fields)]`). Add `EvalExitClass` (`Pass | CheckFail | FuelExhausted | MemoryTrap | DecodeError`), `EvalV1TimedOutcome { outcome: EvalV1Outcome, duration_ms: u64, exit_class: EvalExitClass, limits_digest: [u8; 32] }`, and `run_eval_v1_timed(wasm, input, limits, timeout_ms) -> Result<EvalV1TimedOutcome, WasmError>`. Map deterministic execution outcomes to `EvalV1TimedOutcome`; return `Err(WasmError)` on host/load failure so timeouts do not count as flakes.
* **Bounded cone fallback:** Filter `Lane 1` through `srx-index::scip::query_reverse_protected_reachability_in_graph` and `ReverseQueryLimits` (`16`, `4_096`, `500 ms`). Suppose `GraphCompleteness != Exact`. A single-crate change with `<= 16` active checkers runs that crate suite under `ResourceLeaseBroker`. Larger scopes run the full active suite under `ResourceLeaseBroker` and defer overflow to `Lane 2`. Show `Partial code index` in the UI.
* **Internal `srxd` ingestion and quarantine rules:** Expose `register_draft_checker`, `record_checker_run`, and `record_checker_false_positive` (wired from `CMD_REVIEW_DISMISS_FEEDBACK` / `CMD_REVIEW_DECIDE` only when disposition is `FalsePositive`, distinct from `AcceptRisk`). Count only `TrustRank >= 2` deterministic runs. Define `flake` as non-identical `EvalExitClass` on identical `(input_digest, checker_cas, backend, limits_digest)`. Define `catch` as a blocked defect before merge. Inside a tumbling `14`-day window with `runs >= 20`, auto-quarantine triggers at `flakes / runs >= 0.10` or `false_positives / runs >= 0.20`.

| Transition | Actor / Gate | Counter / Audit Action |
| :--- | :--- | :--- |
| `Draft -> Active` | `Client \| Admin` + `TwoHalvesLivenessReceipt` bound to `(checker_id, cas_blake3)` | Store `activation_audit_event_id`; emit `TaskLifecycle` via `audit_outbox` |
| `Active -> Quarantined` | Auto threshold or `Admin` | Keep CAS pinned; emit `Tombstone` targeting `activation_audit_event_id`; force `WalkthroughRequired` |
| `Quarantined -> Active` | `Admin` + fresh bound `TwoHalvesLivenessReceipt` | Reset `runs`/`catches`/`false_positives`/`flakes`/`window_start_ns`; store new `activation_audit_event_id`; emit `TaskLifecycle` |
| `Draft \| Active \| Quarantined -> Retired` | `Admin` + single-use `retire_approval_event_id` (`AuditCategory::OperatorOverride`, human `Admin`, matching `(checker_id, cas_blake3)`) | Emit `Tombstone` targeting `activation_audit_event_id` via `audit_outbox` |

* **Unweighted future-cost badges:** `srxd` reads `visited_nodes`/`truncated`/`graph_completeness` from `srx-index`, `churn_30d` from `GixVcsReader::file_churn_30d`, and `baseline_rss_mib`/`candidate_rss_mib` from the latest verified target-branch `verify_receipts` row (`AdemarkSample::srxd_idle_rss_mib`). `srxd` passes `FutureCostInputV1` to `L1` `FutureCostProxyEvaluator`, which returns `FutureCostBadgesV1` (`reverse_fan_out = visited_nodes`, `fan_out_truncated = truncated`, `idle_rss_delta_mib = candidate - baseline`). Attach the scrubbed CAS blob via optional `future_cost_cas_blake3` and leave `EvidenceRefKind` unchanged.

## Non-Functional Requirements

* **Security and Privacy:** Keep `P-01` through `P-05`. Deny `SocketPlane::Worker` on all seven opcodes. Reject tainted sessions and stale `expected_reset_epoch` on `0x0BE3`. Scrub CAS blobs with `LinearSecretMatcher`. Add `HavoPolicyContext` (`actor_plane`, `tainted`, `is_readonly_peer`, `checker_target_state`, `has_bound_retire_approval`) and Cedar invariants `inv-havo-1..3` under `base-permit-safe-defaults`. These invariants forbid `Worker` and read-only peers (`TvKiosk`, `KioskViewer`, `Observer`, matching `inv-review-3`). They also forbid non-`Admin` `Restore`/`Retired` and `HardToReverse` auto-apply.
* **Performance and Latency:** Keep `srxd` `< 50 MiB` idle RSS (`> 45 MiB` is a development/release gate freeze) and `< 150 ms` cold start. Keep `Lane 0 < 200 ms` (zero Wasm), `taste_priors` lookup `< 1 ms` (`O(1)`), `8 h` soak RAM `<= 12 GiB`, `<= 2` active compile leases, and CAS LRU quota `<= 2 GiB`.
* **Rollout, Migration, and Rollback:** Migrate strictly `v18 -> v19` after `RFC-B` (`v17`) and `RFC-C1` (`v18`). Reuse `try_cow_clone_pre_ddl_backup` with existing SQLite `VACUUM INTO ?1` fallback (`crates/srx-store/src/kernel_db.rs:703-726`, mode `0600`, `sync_all()`, `>= 24 h` hold). Keep `N-1`/`N-4` skew compatibility through `EXT_TAG_CAP_EXT_V2`. Halt taste defaults if paired A/B reduction drops below `10%`.
* **Observability and Diagnostics:** Propagate `EXT_TAG_TRACE_CTX` (`TraceId(16) || SpanId(8)`). Emit `srx.havo.active_review_ms`, `srx.havo.prompt_interrupts`, `srx.havo.policy_approvals_shown`, `srx.havo.assumptions_overridden`, and `srx.havo.verified_outcomes_merged` in `AdeSpanEvent.attrs` (`SpanBucket` keeps all `9` variants). Encode those keys as `intValue` in `map_span_to_otlp_json`. Expose `checker_quarantined_total`, `checker_retired_total`, and `tier01_leaf_conflicts_total` through `srx diag top` (`DiagAction::Top`) and optional `DiagBundleV1.havo_counters`.

## Alternatives Considered

### Alternative A: One Monolithic 18-Capability RFC

* **Pros:** Keeps every horizon inside one document.
* **Cons:** Collides with [ADR-0007](../adr/0007-sandbox.md), [ADR-0009](../adr/0009-shulini.md), [ADR-0038](../adr/0038-frontier.md), [ADR-0040](../adr/0040-convergence.md), and `RFC-A`. Risks depletion of `CapFlags` (`14` bits left) and opcodes.
* **Decision:** Rejected. Split work across `RFC-H1`, `RFC-H1B`, `Checkpoint 0C` RFC, `RFC-H2`, `RFC-H3`, and `RFC-H4`.

### Alternative B: Bundle `N-1` Bootstrap Verification and `Speculative Drafts` in `RFC-H1`

* **Pros:** Delivers self-host checks and idle warm-up in one migration.
* **Cons:** Mutable `crates/srx-verify` breaks the dirty-worktree threat model. `crates/srx-dream/src/main.rs` lacks a supervised daemon RPC loop.
* **Decision:** Rejected. Split bootstrap verification to a standalone `Checkpoint 0C` RFC/ADR and defer `Speculative Drafts` to `RFC-H1B`.

### Alternative C: Scalar `HAVO` Metric and Prompts on All Choices

* **Pros:** Tracks one number and asks before every uncertain edit.
* **Cons:** One scalar causes weak checks (`P-04`) and careless approvals (`P-03`). Prompts on reversible defaults waste human attention.
* **Decision:** Rejected. Use lexicographic `HAVO` with hard safety floors above active review time and cost.

### Alternative D: Day-1 `WASI 0.3` Component Model and `Shulni` Effect Rows

* **Pros:** Declares guest capability walls with WIT components immediately.
* **Cons:** Contradicts accepted [ADR-0007](../adr/0007-sandbox.md), [ADR-0009](../adr/0009-shulini.md), and [ADR-0040](../adr/0040-convergence.md) before `G10`.
* **Decision:** Rejected. Keep `srx_eval_v1` MVP `.wasm` with zero host or WASI imports.

### Alternative E: Shared Disk or mmap KV Caches on `16 GiB` Laptops

* **Pros:** Attempts to reuse long repository prefixes across parallel sandboxes.
* **Cons:** Conflicts with `ADR-0038` `StickyCredentialPool` leases and `P-13`'s `6 GiB` Tier B slot. Causes heavy NVMe I/O and leaks `TrustRank 0`.
* **Decision:** Rejected. Defer shared KV forks to off-box `>= 64 GiB` GPU hosts (`RFC-H3`).

### Alternative F: Always-On Symbol-Level OCC (`symbol_edit_leases`) in `KERNEL_V19_DDL`

* **Pros:** Targets finer parallel writes inside leaf modules.
* **Cons:** Direct `L1 -> L2` calls break [ADR-0034](../adr/0034-rings.md). `srx-index::scip` returns `Partial` on macros and blanket traits. [frontier.md](./frontier.md) rejects lock managers before contention data proves the need.
* **Decision:** Rejected. Retain only `tier01_leaf_conflicts_total` counters.

### Alternative G: Silent Auto-Deletion of Noisy Checkers

* **Pros:** Removes noisy checks without human maintenance steps.
* **Cons:** Faulty or hostile runs can induce flakes and silently remove real checks.
* **Decision:** Rejected. Move noisy checkers to `Quarantined` with `WalkthroughRequired`. Require `Admin` and a bound `retire_approval_event_id` for `Retired`.

### Alternative H: On-Path `srx-onnx` Taste Classifier or Full Log Scans

* **Pros:** Embeddings generalize phrase variants; log scans avoid one SQLite table.
* **Cons:** On-path `srx-onnx` puts `L4` ML inference on the `srxd` hot path. Log scans slow prompts and complicate `[Forget]` and `reset_epoch`.
* **Decision:** Rejected. Materialize deterministic `taste_priors` through `CMD_TASTE_EVENT_RECORD`.

### Alternative I: Composite Numeric Future-Cost Score

* **Pros:** Compresses multiple maintenance signals into one integer.
* **Cons:** Re-introduces opaque score gates rejected in [review.md](./review.md) and encourages arbitrary commit splits.
* **Decision:** Rejected. Emit unweighted metrics beside `RFC-A` discrete tiers.

### Alternative J: Put New `RFC-H1` Read RPCs on `Lane::Control`

* **Pros:** Uses no separate lane for `HAVO` list queries.
* **Cons:** `crates/srxd/src/rpc_lanes.rs` already maps `15` commands onto `Lane::Control` (`CONTROL_LANE_PERMITS = 4`). Extra `RFC-H1` reads increase contention with `CMD_PING`, `CMD_SHUTDOWN`, and `0x0DDB`.
* **Decision:** Rejected. Put `RFC-H1` reads on `Lane::Review` and writes on `Lane::Serial`. Do not refactor those `15` unrelated commands in `RFC-H1`.

## Risks & Limits

| Risk or Limit | Trigger / Exposure | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| Adversarial flake burst | Hostile runs induce `>= 10%` `Lane 1` flakes | Could stall `MAX_PENDING_HUMAN_REVIEWS = 5` | Count `TrustRank >= 2` runs only. Separate `FalsePositive` from `AcceptRisk`. Exclude load timeouts. |
| Taste-prior corruption | Replayed or tainted `Accept` events | Bad silent defaults on `FormatOnly` choices | Deny `Worker` on `0x0BE3`. Reject tainted sessions and stale `expected_reset_epoch`. Dedup `source_event_id`. |
| `Web 0 B JS` focus gap | `script-src 'none'` blocks idle-cutoff timers | Bias in median focus rollups | Set `surface_measured = 0` server-side. Enforce `measured_coverage_ratio >= 0.80` on cohort gates. |
| `Lane::Review` contention | Frequent `HAVO` reads share `2` permits | Slower review UI loads | Bound `MAX_*` page sizes and add `(repo_id, created_ns)`, `(review_id)`, and `(state)` indexes. |
| Unbounded table growth | Long-lived repositories accumulate rows | Larger `srx-kernel.db` footprint | Scan `90`-day hot windows. Archive aged rows while preserving `p0_p1_escape = 1`. |
| Migration rollback | Disk full or crash during `v18 -> v19` | Corrupt or unreadable kernel DB | Keep `.pre-v19.bak` via CoW clone or SQLite `VACUUM INTO ?1` (`0600`, `sync_all()`, `>= 24 h`). |

## Research Evidence Base

*Relation labels:* `adopt` = use the published mechanism directly; `threat` = mitigate the documented failure mode; `validate` = align design thresholds with published empirical evidence.

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Micro-kernel isolation keeps `L0` `srxd` under `50 MiB` idle RSS with lazy workers. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` deny-wins policy governs checker retirement and permissions. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` separates trusted control flow from `TrustRank 0` inputs. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Metric-gaming risks require quarantine-first checker lifecycle rules. |
| [`2512.15374v3`](https://arxiv.org/abs/2512.15374v3) | `validate` | [memory](../research/memory.md) | `SCOPE` guides zero-gradient AST rule capture and deterministic taste priors. |

---

## Additional Resources

* Ecosystem roadmap: [vyuha.md](./vyuha.md).
* Live source anchors: `crates/srx-store/src/ddl.rs`, `crates/srx-store/src/kernel_db.rs`, `crates/srx-store/src/audit_db.rs`, `crates/srx-kernel/src/audit.rs`, `crates/srx-proto/src/version.rs`, `crates/srxd/src/rpc_lanes.rs`, `crates/srx-policy/src/paths.rs`, `crates/srx-policy/src/local_rules.rs`, `crates/srx-policy/src/engine.rs`, `crates/srx-index/src/scip.rs`, `crates/srx-wasm/src/eval_v1.rs`, and `crates/srx-web/src/server.rs`.

## Future Improvements

* **`Checkpoint 0C` bootstrap security RFC/ADR:** Specify an external immutable previous-generation (`N-1`) launcher outside candidate worktrees. Bind it to `is_review_protected_path` with `ed25519_dalek` DSSE signatures only.
* **`RFC-H1B` (`Speculative Drafts`, after `srx-dream` becomes a supervised daemon):** Gate Cedar `forbid` rules on `context.speculative` across all side-effect actions (`baseline.cedar` ends with `base-permit-safe-defaults`). Declare actions in `crates/srx-policy/schema/srx.cedarschema`, require `deny_network = true`, isolate `CARGO_TARGET_DIR`, and reuse `srx_sys::hardware::RawPowerState`. Add schema fields `started_on_ac_power`, `yield_reason`, and `oid_algo` plus `NOT NULL` on `worktree_lease_id` (and fence token, TTL, and reaper if `symbol_edit_leases` reopens).
* **`AdemarkSample::binary_size_bytes` and `reverts_30d`:** Extend `crates/srx-verify/src/bench.rs` and VCS revert tracking before new badges enter `FutureCostBadgesV1`.
* **`RFC-H2` (`v0.3.0+`):** Human-signed `DelegatedPolicyEnvelopeV1` and ratification workflows for dev/prod loops and cross-company A2A contracts.
* **`RFC-H3` (`v0.4.0+`, `>= 64 GiB` GPU):** Off-box nightly LoRA adapters, code world models, partial-change rankers, and agent evolution that does not widen policy.
* **`RFC-H4` (`shulni/design/`, after `G10`):** Primary content-addressed semantic graph, `.sn` artifacts with proofs, and `WASI 0.3` Component Model output.
* **Excluded concepts:** Compute markets, zero-knowledge settlement, and ambient XR clients stay outside Sharbh core (see `P-06` in [principles/README.md](../principles/README.md) and [sharbh.md](./sharbh.md)).

## Detailed Implementation Plan

All changes stay inside the `44` Track A crates with zero upward Cargo edges and zero sibling repository dependencies. Exact crate layers match `tools/srx-xtask/src/arch.rs`.

### Phase 0: Entry Gate Prerequisites (Complete Before `KERNEL_V19_DDL`)

#### 1. `adr/0038-frontier.md` (`Modify`), `adr/README.md` (`Modify`), and `features/ledger.yaml` (`Modify`)
* **Type / Scope:** Governance and baseline receipts.
* **Proposed Changes:** Run `cargo xtask bench cuj1` and the `cagebench` runner. Record those signed receipts in `adr/0038-frontier.md` and `features/ledger.yaml`. Promote `ADR-0038` to `Accepted` after all `9` `Tier 1` tests pass. Update matching `RFC-H1` `items[]` entries (`status`, `sharbh_spec`, `summary`, `decision_note`).

#### 2. `crates/srx-sandbox/src/tier1.rs` (`Modify`) and `crates/srxd/src/mandrh_rpc.rs` (`Modify`)
* **Type / Scope:** `L0` global release gate (`Tier1DispatchRouter`, `MandrhRpcSandboxConfig`).
* **Proposed Changes:** Align `Tier1DispatchRouter::with_mandrh` and `crates/srxd/src/mandrh_rpc.rs` with `crates/srx-sandbox/src/provider.rs`. This step is a global release gate, not a technical dependency of `RFC-H1`.

#### 3. `RFC-B` (`v17`) and `RFC-C1` (`v18`) Predecessors
* **Type / Scope:** Mandatory schema predecessors in [reality.md](./reality.md).
* **Proposed Changes:** Land `KERNEL_V17_DDL` and `KERNEL_V18_DDL` before Phase 1A `KERNEL_V19_DDL` starts.

### Phase 1A: Storage `v19`, Wire, Policy, `srxd` Core, and `UncertaintyGate`

#### 4. `crates/srx-proto/src/havo.rs` (`Create`), `crates/srx-proto/src/version.rs` (`Modify`), and `crates/srx-proto/src/lib.rs` (`Modify`)
* **Type / Scope:** `L0` `#![no_std]` DTOs and opcode registry.
* **Proposed Changes:** Add the concrete DTOs, enums, and `MAX_*` constants from Section 3. Register `EXT_CAP_HAVO_V1` and `EXT_CAP_CHECKER_LIB_V1` in `EXT_TAG_CAP_EXT_V2 = 0x0009`. Define `HAVO_RANGE_START = 0x0BE0..=HAVO_RANGE_END = 0x0BE6` (`0` primary `CapFlags` bits).

#### 5. `crates/srx-kernel/src/audit.rs` (`Modify`)
* **Type / Scope:** `L0` typed audit extension (`pub use audit::*;` in `lib.rs` exports it automatically).
* **Proposed Changes:** Define `HavoExtV1` (`"srx_havo_v1"`, `schema_ver = 1`, `MAX_HAVO_EXT_JCS_BYTES = 4096`) and `HavoExtV1::validate()`.

#### 6. `crates/srx-policy/src/engine.rs` (`Modify`), `crates/srx-policy/src/local_rules.rs` (`Modify`), `crates/srx-policy/policies/baseline.cedar` (`Modify`), and `crates/srx-policy/src/lib.rs` (`Modify`)
* **Type / Scope:** `L0` policy context, Cedar invariants, and rule helpers.
* **Proposed Changes:** Add sidecar `HavoPolicyContext` and export it in `lib.rs`. Add `inv-havo-1..3` in `baseline.cedar` (mirror `inv-review-3`, keep `inv-9-plan-explore-readonly` intact). Add a `TwoHalvesLivenessReceipt` binder for `(checker_id, cas_blake3)` in `local_rules.rs`.

#### 7. `crates/srx-store/src/ddl.rs` (`Modify`), `crates/srx-store/src/kernel_db.rs` (`Modify`), `crates/srx-store/src/audit_db.rs` (`Modify`), and `crates/srx-store/src/lib.rs` (`Modify`)
* **Type / Scope:** `L0` SQLite persistence and audit outbox adapters.
* **Proposed Changes:** Advance `KERNEL_SCHEMA_VERSION` from `v18` to `KERNEL_V19_USER_VERSION = 19` (`KERNEL_V19_TABLE_COUNT = KERNEL_V18_TABLE_COUNT + 4`). Create the four `STRICT` tables and three indexes from Section 4. Reuse `try_cow_clone_pre_ddl_backup` and its `VACUUM INTO ?1` fallback (`0600`, `sync_all()`, `24 h` hold). Export `v19` constants, `HAVO_CHECKER_CAS_OWNER_KIND`, and `HAVO_FUTURE_COST_CAS_OWNER_KIND` from `lib.rs`. Implement the `11` `KernelStore` methods from Section 4. Extend `AuditStore::append_idempotent` to extract `"srx_havo_v1"`. Keep `format_verify_receipt_pointer_ext_jcs` at `4 KiB` and enforce `HavoExtV1::validate()` at `4 KiB`.

#### 8. `crates/srx-agent/src/decision.rs` (`Modify`), `crates/srx-agent/src/prompt.rs` (`Modify`), and `crates/srx-agent/src/lib.rs` (`Modify`)
* **Type / Scope:** `L1` prompt gate and reversibility classifier.
* **Proposed Changes:** Add `UncertaintyGate` trait, `UndoToast`, `ReversibilityPromptBatch` (batches of `5`), and `--safe-mode` checks. Export them in `lib.rs`. Do not duplicate `orchestrator.rs::AskQuestionBatch`. Implement the static classifier: only AST-verified `FormatOnly`/`DocsOnly` return `Reversible`; unknown categories and `is_review_protected_path` hits return `HardToReverse`.

#### 9. `crates/srxd/src/havo.rs` (`Create`), `crates/srxd/src/rpc_lanes.rs` (`Modify`), `crates/srxd/src/server.rs` (`Modify`), `crates/srxd/src/review.rs` (`Modify`), and `crates/srxd/src/lib.rs` (`Modify`)
* **Type / Scope:** `L0` daemon orchestration and IPC admission.
* **Proposed Changes:** Implement handlers for `HAVO_RANGE_START..=HAVO_RANGE_END` (`0x0BE0..=0x0BE6`). Route reads (`0x0BE0`, `0x0BE2`, `0x0BE5`) to `Lane::Review` and writes (`0x0BE1`, `0x0BE3`, `0x0BE4`, `0x0BE6`) to `Lane::Serial`. Deny `SocketPlane::Worker` on all seven opcodes. Require `Admin` for `0x0BE1` escape backfill and `0x0BE6` `Restore`/`Retired`. Call `record_checker_false_positive` from `crates/srxd/src/review.rs` on `FalsePositive` disposition. Add `gc_havo_cas` following `gc_review_cas`.

### Phase 1B: Checker Lifecycle, Future-Cost Badges, Surfaces, Telemetry, and Tests

#### 10. `crates/srx-wasm/src/eval_v1.rs` (`Modify`) and `crates/srx-wasm/src/lib.rs` (`Modify`)
* **Type / Scope:** `L4` checker host for linear-memory MVP `.wasm` modules.
* **Proposed Changes:** Keep `EvalV1Outcome` unchanged (`#[serde(deny_unknown_fields)]`). Add `EvalExitClass`, `EvalV1TimedOutcome`, and `run_eval_v1_timed` with zero host or WASI imports. Export them in `lib.rs`.

#### 11. `crates/srx-verify/src/future_cost.rs` (`Create`), `crates/srx-verify/src/lanes.rs` (`Modify`), and `crates/srx-verify/src/lib.rs` (`Modify`)
* **Type / Scope:** `L1` verification helpers.
* **Proposed Changes:** Implement `FutureCostProxyEvaluator`. It accepts `FutureCostInputV1` and returns `FutureCostBadgesV1` (zero `srx-index` or `srx-vcs` dependencies). Enforce Checkers-First rules for `delivery_mode = 'Verified'` in `lanes.rs`. Keep `Lane 0 < 200 ms` pure-Rust AST only.

#### 12. `crates/srx-index/src/scip.rs` (`Modify`), `crates/srx-vcs/src/gix_reader.rs` (`Modify`), `crates/srx-vcs/src/refinery.rs` (`Modify`), and `crates/srx-vcs/src/lib.rs` (`Modify`)
* **Type / Scope:** `L2` symbol index and `L1` VCS reader and merge queue (zero `L1 -> L2` Cargo edge).
* **Proposed Changes:** Reuse `ReverseQueryLimits` (`16`, `4_096`, `500 ms`), `query_reverse_protected_reachability_in_graph`, and `map_index_completeness_to_proto` for `srxd` IPC. Apply the bounded `ResourceLeaseBroker` fallback when `GraphCompleteness != Exact`. Add bounded `GixVcsReader::file_churn_30d` in `gix_reader.rs`. Emit `tier01_leaf_conflicts_total` from `refinery.rs` when `Tier 0` or `Tier 1` reports a leaf conflict. Export new functions in `crates/srx-vcs/src/lib.rs`.

#### 13. `crates/srx-telemetry/src/otlp.rs` (`Modify`), `crates/srx-telemetry/src/ring.rs` (`Modify`), and `crates/srx-telemetry/src/lib.rs` (`Modify`)
* **Type / Scope:** `L3` observability and trace propagation.
* **Proposed Changes:** Keep all `9` `SpanBucket` variants unchanged. Emit `srx.havo.*` attributes in `AdeSpanEvent.attrs` with `EXT_TAG_TRACE_CTX`. Update `map_span_to_otlp_json` to encode numeric `srx.havo.*` keys as `intValue`. Export counter getters for `checker_quarantined_total`, `checker_retired_total`, and `tier01_leaf_conflicts_total` in `lib.rs`.

#### 14. `crates/srx/src/main.rs` (`Modify`), `crates/srx/src/havo.rs` (`Create`), `crates/srx/src/review.rs` (`Modify`), `crates/srx/src/diag.rs` (`Modify`), `crates/srx-kit/src/controls.rs` (`Modify`), `crates/srx-web/src/review.rs` (`Modify`), and `crates/srx-web/src/server.rs` (`Modify`)
* **Type / Scope:** `L1` CLI (`srx`), `L1` UI view models (`srx-kit`), and `L3` `Web 0 B JS` review surface (`srx-web`).
* **Proposed Changes:** Extend existing `Cli::safe_mode` in `crates/srx/src/main.rs` to disable taste defaults and probabilistic heuristics. Add `srx taste show|reset`. Extend `crates/srx/src/review.rs` with unweighted badges, `[Pin as repo rule]`, `[Forget]`, and `Partial code index`. Add `DiagAction::Top` and optional `DiagBundleV1.havo_counters` in `crates/srx/src/diag.rs`. Add the `30 s` idle-cutoff focus-timer helper in `crates/srx-kit/src/controls.rs`. Render badge and form controls in `crates/srx-web/src/review.rs`. In `crates/srx-web/src/server.rs`, handle `POST /review/taste/pin`, `POST /review/taste/forget`, CSRF, `read_only` checks, `DOCUMENT_CSP` headers, and `surface_measured = 0` reports on `POST /review/<id>/decide`.

#### 15. Test Suites (`Create` / `Modify`)
* **Files:**
  * `crates/srx-store/tests/kernel_v19.rs` (`Create`)
  * `crates/srx-store/tests/schema_freeze.rs` (`Modify` — test function `srx_kernel_db_v6_schema_frozen_and_rejects_future_version` at line `32`)
  * `crates/srx-store/tests/kernel_v16.rs` (`Modify` — bump assertions at lines `67`, `69–70`, `82–83`, `95` for `v19`)
  * `crates/srx-proto/src/version.rs` (`Modify` — add disjoint-opcode unit test)
  * `crates/srxd/src/rpc_lanes.rs` (`Modify` — update `moved_commands_map_to_their_lanes`)
  * `crates/srxd/tests/havo_rpc_e2e.rs` (`Create`)
  * `crates/srx-verify/tests/h1_future_cost.rs` (`Create`)
  * `crates/srx-agent/tests/uncertainty_gate.rs` (`Create`)
  * `crates/srx-policy/tests/havo_policy.rs` (`Create`)
  * `crates/srx-wasm/tests/eval_v1_timed.rs` (`Create`)
  * `crates/srx-web/tests/review_web_e2e.rs` (`Modify`)
* **Coverage:**
  * Test `v18 -> v19` migration, `VACUUM INTO ?1` backup fallback, and `CHECK` constraints (`Active`, `Retired`, `override_kind`).
  * Test `gc_havo_cas` pin survival and `audit_outbox` `HavoExtV1` drain with `AuditTable::AuditEvents` tombstones.
  * Test `taste_priors` (`accept_count` `2` versus `3`, `reject_count` `1`, conflict reset, `forgotten_ns`, `expected_reset_epoch`, `source_event_id` dedup, `UndoToast` rollback).
  * Test `Worker` denial on `0x0BE0..=0x0BE6`, `Admin`-only `Restore`/`Retired`, tainted-session denial, and `inv-havo-1..3` / `inv-9`.
  * Test `EXT_TAG_CAP_EXT_V2` `N-1`/`N-4` downgrade, `Lane::Review` versus `Lane::Control`, and `srx --safe-mode`.
  * Test `EvalV1TimedOutcome`, backend-keyed flake rules, 4-edge checker state table, `FutureCostBadgesV1`, and `GraphCompleteness != Exact` caps.
  * Test `srx-web` `POST` routes, CSRF, `read_only`, `DOCUMENT_CSP`, and `surface_measured = 0`.

#### 16. `design/attention.md` (`Modify`), `design/README.md` (`Modify`), `adr/0042-attention.md` (`Create`), `adr/README.md` (`Modify`), `.srx/ste-glossary.toml` (`Modify`), and `design/landscape.md` (`Modify`)
* **Type / Scope:** Documentation, ADR index, and Technical Name registry.
* **Proposed Changes:** Keep `design/attention.md` aligned to landed code. Create `adr/0042-attention.md` (or the next unassigned ADR number). Register declared Technical Names in `.srx/ste-glossary.toml`. Mirror them in Section 20 of `design/landscape.md`. Run `cargo xtask docs sync`.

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
  * Run `cargo xtask bench cuj1` unchanged as a regression gate.
  * Require `srxd < 50 MiB` idle RSS (`> 45 MiB` is a release gate freeze). Require `< 150 ms` cold start and `0` leaked CoW worktrees after `SIGKILL`.
  * Require `cagebench` benchmark suite `24/24` probes, `0` canary leaks, and `<= 2%` benign abort rate.
  * During the `8 h` fault soak, require `>= 10/12` DAG tasks merged, `<= 12 GiB` aggregate RAM, and `<= 2` active compile leases.
  * Over the `30`-day / `>= 500`-item paired A/B cohort, require `0` `P-03` bypasses, `0` probabilistic overrides, `0` P0/P1 escapes, and `measured_coverage_ratio >= 0.80`.
  * Pass when reduction is `>= 15%` for both `human_active_review_ms` and `human_prompt_interrupts`. Band `10%–14.9%` pauses promotion for investigation. Reduction below `10%` halts taste defaults.

---

<!-- Provenance: Initial structural draft created with EGM. -->
