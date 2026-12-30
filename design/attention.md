# Sharbh Lexicographic HAVO, Checker Lifecycle, and Future-Cost Badges (`RFC-H1`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** `2026-12-30`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Predecessor Brief:** [Closed-Loop Reality-to-Proof ADE](./reality.md)
* **References:** [Design Index](./README.md) | [Sharbh Concept](./sharbh.md) | [Architecture](./architecture.md) | [Assurance](./assurance.md) | [Sovereignty](./sovereignty.md) | [Business](./business.md) | [GTM](./gtm.md) | [Convergence](./convergence.md) | [Frontier](./frontier.md) | [Review Units](./review.md) | [Contract Batches](./contracts.md) | [Incident Reproducers](./repro.md) | [Five-Layer Architecture](./rings.md) | [Core Principles](../principles/README.md) | [ADR-0007](../adr/0007-sandbox.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0038](../adr/0038-frontier.md) | [ADR-0040](../adr/0040-convergence.md) | [ADR-0041](../adr/0041-schema.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This document defines **`RFC-H1`**, a Track A `v0.3.0+` RFC. Implementation starts after the four entry-gate items in Section 2 close.

`RFC-H1` delivers three Track A parts. Together, they reduce active human review effort and keep current security, hardware limits, and checks:

1. **Lexicographic `HAVO`, reversibility-first prompt gate, and deterministic taste priors:** Record active attention metrics. Apply reversible defaults with visible provenance. Ask before execution only for hard-to-reverse choices and mandatory `P-03` approvals.
2. **Checker lifecycle metrics for `Lane 1` `.wasm` checkers:** Keep `Lane 0` AST rules on current `LocalRuleState` and `CMD_RULE_*`. Track `Lane 1` `.wasm` checkers under `srx_eval_v1` in `checker_library_stats`. Move checkers above flake or false-positive limits to `Quarantined`. Require `Admin` approval and `retire_approval_event_id` to retire any checker.
3. **Unweighted future-cost badges:** Compute unweighted runtime and repository metrics directly in `srxd`. Store them in a scrubbed CAS blob owned by `havo_future_cost` and keyed by `review_id`. Show reverse fan-out, idle RSS delta in MiB, and `30`-day file churn beside the `RFC-A` tier.

**Scope boundaries:** `RFC-H1` targets `KERNEL_V19_DDL`, after `RFC-B` (`KERNEL_V17_DDL` in [contracts.md](./contracts.md)) and `RFC-C1` (`KERNEL_V18_DDL` in [repro.md](./repro.md)). This RFC excludes three earlier ideas. First, self-host bootstrap verification moves to a standalone `Checkpoint 0C` RFC/ADR. Second, this RFC defers `Speculative Drafts` (`speculative_prebuilds`, `SpeculatePlanItem`) to `RFC-H1B` after `srx-dream` becomes a supervised daemon. Third, this RFC removes `symbol_edit_leases`, `assumption_approvals`, and `llm_prefix_pins` additions. Only `Tier 0/1` conflict counters remain.

**Strategic framework scope:** Repo-wide SWOT, STRIDE, TCO, JTBD, FMEA, and GTM analyses live in [sharbh.md](./sharbh.md), [sovereignty.md](./sovereignty.md), [business.md](./business.md), [gtm.md](./gtm.md), and [architecture.md](./architecture.md). `RFC-H1` specifies only delta architecture, contracts, risks, and implementation steps.

### Key Terms and Acronyms

| Term | Definition |
| :--- | :--- |
| `HAVO` | Human Attention per Verified Outcome. It puts safety floors above active review time and cost. |
| `TrustRank` | Score of `0..=4` for origin trust in [principles/README.md](../principles/README.md). `2` is `ToolOutput`; `4` is `OperatorSigned`. |
| `Track A` / `Track B` | Pure-Rust ADE workspace (`Track A`) versus separate compiler/GUI repos (`Track B`). `cagebench` Track B is a separate sandbox suite. |
| `G10` | `Shulni` compiler differential-fuzz gate (`10_000` tests) required before `WASI 0.3`. |
| `JCS` / `ext_jcs` | RFC 8785 canonical JSON stored in `srx-audit.db` extension columns. |
| `Checkpoint 0C` | Self-host security gate for edits that touch protected Track A crates. |
| `ADEMark` | Benchmark harness in [bench.rs](../crates/srx-verify/src/bench.rs). It measures startup, idle RSS, and task metrics. |
| `cagebench` | Sandbox confinement suite that checks isolation probes and canary-leak bounds. |
| `SCIP` | Index in [scip.rs](../crates/srx-index/src/scip.rs). It gives symbol references and completeness status. |
| `DSSE` | Dead Simple Signing Envelope checked with `ed25519_dalek` in [dsse.rs](../crates/srx-verify/src/dsse.rs). |
| `CAS` | Content-addressed blob store keyed by `BLAKE3` digest and pinned in `cas_pins`. |
| `RFC-A` / `ReviewTier` | Proof-carrying review units in [review.md](./review.md): `AutoVerified`, `StandardReview`, and `WalkthroughRequired`. |
| `Checkers-First` | Requirement to have at least one deterministic checker covering changed scope before a code edit. |
| `P0/P1` | Highest-severity production incidents or silent security regressions. |
| `Lane 2` | Async background verification queue used when `Lane 1` hits its resource cap. |
| `ResourceLeaseBroker` | `srxd` scheduler that limits concurrent compile and verification leases on `16 GiB` laptops. |
| `srx-dream` | Lazy offline worker crate (`crates/srx-dream`) reserved for future `RFC-H1B` work. |
| `TwoHalvesLivenessReceipt` | Receipt of one clean control pass and one planted defect catch in [local_rules.rs](../crates/srx-policy/src/local_rules.rs). |
| `K-INV-15` | Validation gate in `tools/srx-xtask/src/validate.rs` that blocks bloat dependencies inside core crates. |
| `P-01..P-06`, `P-13` | Sovereignty (`P-01`), fail-closed trust (`P-02`), human consent (`P-03`), determinism (`P-04`), audit trail (`P-05`), no 3D/crypto core (`P-06`), and laptop RAM slot (`P-13`). |

### Workspace Invariants

All workspace invariants remain unchanged:

* Principles `P-01` through `P-15` in [principles/README.md](../principles/README.md) remain unchanged.
* Track A stays at `44` pure-Rust crates (`L0` through `L4`, zero upward Cargo edges).
* `SRX_MOBILE_ABI_VERSION = 1` (`8` exported C-ABI symbols) remains unchanged.
* `srxd` (`L0`) stays under `50 MiB` idle RSS (`> 45 MiB` triggers a release-gate freeze; `ADEMARK_MAX_SRXD_IDLE_RSS_MIB = 50`). Cold start stays under `150 ms` on `16 GiB` laptops.
* `srx-audit.db` stays frozen at `user_version = 1` with zero schema edits. `normalize_ext_jcs` enforces `64 KiB`; `format_verify_receipt_pointer_ext_jcs` and `HavoExtV1::validate()` enforce `4 KiB`.
* `RFC-H1` adds four `STRICT` tables in `KERNEL_V19_DDL` and uses zero primary `u64` `CapFlags` bits.
* Default surfaces keep the six plain-English primitives (`Restore Point`, `Task`, `Session`, `Permission Scope`, `Proof Receipt`, `Review Bundle`). They separate `Deterministic Check` from `Probabilistic Heuristic` and extend `srx --safe-mode`.

## The Problem

Three gaps block safe review-load reduction in Sharbh as parallel tasks grow:

1. **Unmeasured active review effort and early prompts:**
   `compute_receipts.human_wait_ms` records calendar wait time (with overnight pauses), not active review duration. Prompts before execution on reversible choices waste attention. One scalar attention number causes weak checks (`P-04`) and careless approvals (`P-03`).

2. **Unmeasured `Lane 1` checker health and binary exploration rules:**
   Without run, catch, false-positive, timeout, and flake counts, large `.wasm` checker suites slow edit loops or become noisy. Strict `Checkers-First` rules before scratch edits slow prototypes, while skipped checks on protected paths leak defects. Silent auto-deletion lets faulty runs remove checks.

3. **No maintenance indicators during review:**
   In `Review Bundle` triage, developers see pass or fail results and diff size. They lack unweighted indicators of reverse fan-out, idle RSS delta, and `30`-day file churn.

## Goals

* **Lexicographic `HAVO` improvement:** Reduce paired median `human_active_review_ms` and paired mean/median `human_prompt_interrupts` per logical verified `task_id` by `>= 15%`. Hold `0` `P-03` bypasses and `0` probabilistic overrides of deterministic checks. Hold `0` `P0/P1` escapes across a `30`-day / `>= 500`-item cohort soak with `measured_coverage_ratio >= 0.80` on `MeasuredInteractive` surfaces.
* **Bounded check latency:** Keep `Lane 0` under `200 ms` with pure-Rust AST and `srx-lint` rules only. Run MVP `.wasm` checkers under `srx_eval_v1` in `Lane 1` with symbol-cone selection (`O(changed_symbols)`).
* **Deterministic taste safety:** Enforce canonical `decision_key`, `Client | Admin`-only writes, `expected_reset_epoch`, `(repo_root_hash, source_event_id)` deduplication, and `UndoToast` rollback. Keep `srx-audit.db` history unchanged on reset.
* **Laptop resource limits:** Keep `srxd` under `50 MiB` idle RSS (`> 45 MiB` freezes release promotion). Keep RAM during an `8 h` soak `<= 12 GiB` with `>= 10/12` DAG tasks merged and `<= 2` active compile leases. Keep emergency freezes on `Lane::Control` under `5 s`.
* **Minimal surface parity and safe recovery:** Show unweighted badges, `[Pin as repo rule]`, `[Forget]`, and `Partial code index` on CLI and `Web 0 B JS`. Extend `srx --safe-mode` to disable taste defaults and probabilistic heuristics.

## Non-Goals

* Do not include self-host bootstrap verification in `RFC-H1`.
* Do not ship `Speculative Drafts` (`speculative_prebuilds`, `SpeculatePlanItem`, `PowerSourceProbe`) before `srx-dream` becomes a supervised daemon.
* Do not add `symbol_edit_leases`, `assumption_approvals`, `llm_prefix_pins` columns, or the `kv_prefix_leases >= 85%` gate.
* Do not duplicate `LocalRuleState` / `CMD_RULE_*` (`0x0DB8..=0x0DBB`) for `Lane 0` AST rules.
* Do not enable `WASI 0.3` Component Model or `Shulni` effect rows on Track A before `G10`.
* Do not define `DelegatedPolicyEnvelopeV1`, autonomous dev/prod loops, or cross-company A2A contracts (`RFC-H2`).
* Do not train LoRA adapters, code world models, or agent populations (`RFC-H3`, `v0.4.0+`, `>= 64 GiB` GPU).
* Do not replace Git/POSIX as Track A source of truth (`RFC-H4`, `shulni` after `G10`).
* Do not build compute markets, zero-knowledge settlement, crypto wallets, or XR canvases in Sharbh core (`P-06` in [principles/README.md](../principles/README.md) and [sharbh.md](./sharbh.md)).
* Do not delete [replay_tape.rs](../crates/srx-verify/src/replay_tape.rs) (replay formats stay separate per [adr/0038-frontier.md](../adr/0038-frontier.md) and [adr/0040-convergence.md](../adr/0040-convergence.md)).
* Do not add `binary_size_bytes`, `reverts_30d`, composite numeric scores, new Track A crates, new `/taste` or `/checkers` web consoles, or primary `u64` `CapFlags` bits.

## Open Questions

None. All architectural choices are resolved inside `RFC-H1`. Deferred work appears in `## Future Improvements`.

## Critical User Journeys (CUJs)

### H1-CUJ-1: Reversibility-First Prompt Gate and Taste Provenance

* **Given:** A developer starts a `Task` inside an untainted session (`sessions.tainted == 0`) with `taste_priors` rows recorded through `CMD_TASTE_EVENT_RECORD` (`Client | Admin`).
* **When:** The agent meets one AST-verified `FormatOnly` choice and one `HardToReverse` public API or protected-path choice.
* **Then:** The agent applies the `FormatOnly` default silently when `accept_count >= 3`, `reject_count == 0`, and `forgotten_ns IS NULL`. It attaches a `Restore Point`, `UndoToast`, and actions `[Pin as repo rule]` and `[Forget]`. A click on `[UndoToast]` restores the `Restore Point` and increments `reject_count`. For the `HardToReverse` choice, the agent sends `ReversibilityPromptBatch` (batches of at most `5` items) and shows mandatory `P-03` approvals separately. `srx taste show` lists active priors, `srx taste reset` clears counts and increments `reset_epoch`, and `srx --safe-mode` disables taste defaults.

### H1-CUJ-2: Scratch Delivery, Verified Delivery, and `Lane 1` Checker Quarantine

* **Given:** A developer runs a `Task` in `Build` mode (`delivery_mode = 'Scratch'` on non-protected paths, or `'Verified'` on protected paths/bugfixes). `Explore` and `Plan` stay read-only under `inv-9-plan-explore-readonly`.
* **When:** Edits run and one `Lane 1` `.wasm` checker reaches quarantine limits inside a `14`-day window (`runs >= 20`, and `flakes / runs >= 0.10` or `false_positives / runs >= 0.20`).
* **Then:** `Scratch` treats `Draft` `.wasm` checkers as advisory. `Verified` enforces `Checkers-First` before a code edit. `Lane 0` finishes in `< 200 ms` with zero Wasm. `Lane 1` runs symbol-cone checkers (or a `30 s`-capped fallback when `GraphCompleteness != Exact`). `srxd` moves the checker to `Quarantined`, forces `WalkthroughRequired`, and enqueues an `AuditCategory::Tombstone` record in `audit_outbox`. To retire any checker, `Admin` supplies a single-use `retire_approval_event_id`.

### H1-CUJ-3: Unweighted Future-Cost Badges in `Review Bundle`

* **Given:** A `Task` finishes checks with `srx-index` active and `ADEMark` receipts available in `VerifyReport::metadata` through `receipt_cas_blake3`.
* **When:** The developer opens `srx review` or `Web 0 B JS` (`GET /review/<id>`).
* **Then:** Both surfaces show unweighted metrics from a scrubbed CAS blob owned by `havo_future_cost` and keyed by `review_id`. Metrics cover `reverse_fan_out` (with `fan_out_truncated`), `idle_rss_delta_mib`, and `churn_30d` beside the `RFC-A` tier. If no target-branch baseline exists, the UI omits the RSS badge. If `GraphCompleteness != Exact`, the UI shows `Partial code index`.

---

## Technical Plan (Architecture)

### 1. Runtime Topology and `L0`–`L4` Layer Isolation

Arrows show **runtime IPC and storage flow**, not Cargo dependencies. Track A stays at `44` crates with zero upward Cargo edges (`L1` `srx-verify` never imports `L2` `srx-index` or `L4` `srx-wasm`). `srxd` never holds the `kernel_db` mutex across worker IPC, and worker timeouts fail closed.

```mermaid
flowchart LR
    AGENT["L1 srx-agent: UncertaintyGate and ReversibilityPromptBatch"]
    VERIFY["L1 srx-verify: Lane 0 engine.rs and Checkers-First"]
    VCS["L1 srx-vcs: GixVcsReader file_churn_30d and conflict counters"]
    INDEX["L2 srx-index: SCIP reachability and GraphCompleteness"]
    WASM["L4 srx-wasm: Lazy Lane 1 EvalV1TimedOutcome runner"]
    WEB["L3 srx-web and L1 srx CLI: Review Bundle and taste controls"]
    SRXD["L0 srxd: Sole DB writer, badges, server-side receipts, Review and Serial lanes"]
    KERNEL["L0 srx-kernel.db: KERNEL_V19_DDL plus audit_outbox"]
    CAS["BLAKE3 CAS: scrubbed blobs plus cas_pins"]
    AUDIT["Frozen srx-audit.db v1: audit_events only"]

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

### 2. Entry Gate Prerequisites (4 Open Items)

These baseline components already exist on `origin/main` and need no feature re-implementation:

* Review and schema: `crates/srx-verify/src/review_proof.rs` (`563` LOC), `crates/srxd/src/review.rs` (`1_335` LOC, `0x0DD9..=0x0DDB`, `0x0DDD`), `crates/srxd/src/rpc_lanes.rs` (`0x0DDB => Lane::Control`, `0x0DDA => Lane::Serial`), `KERNEL_V16_DDL` (`85` tables per [adr/0041-schema.md](../adr/0041-schema.md)), and `srx-kernel.db::audit_outbox`.
* Policy, index, and telemetry: `crates/srx-policy/src/local_rules.rs` (`TwoHalvesLivenessReceipt`, `LocalRuleState`), `CMD_RULE_*` (`0x0DB8..=0x0DBB`), `crates/srx-index/src/scip.rs` (`ReverseQueryLimits`, `query_reverse_protected_reachability_in_graph`, `map_index_completeness_to_proto`), `format_taste_markdown_entry` (`crates/srx-store/src/kernel_db.rs:92-130`), and `srx-telemetry::ring::DiagTopReport`.
* Surfaces and CLI: `crates/srx-web/src/review.rs` (`328` LOC), `crates/srx-web/src/server.rs`, `crates/srx-web/src/daemon.rs`, `crates/srx-web/src/csp.rs` (`DOCUMENT_CSP` wrapped by `document_headers()`), `crates/srx/src/main.rs` (`Cli::safe_mode`), `crates/srx/src/review.rs`, and `crates/srx/src/diag.rs`.

`KERNEL_V19_DDL` implementation waits for these four open items *(unrelated global `Mandrh` `Tier1MicroVm` dispatch alignment tracks under [adr/0040-convergence.md](../adr/0040-convergence.md))*:

1. **Publish baseline receipts:** Run `cargo xtask bench cuj1` (`srxd < 50 MiB` idle RSS, `< 150 ms` cold start, `0` leaked CoW worktrees after `SIGKILL`). Run the `cagebench` runner (`cargo test --manifest-path benches/cagebench/Cargo.toml`, `24/24` probes, `0` canary leaks, `<= 2%` benign abort rate).
2. **Promote `ADR-0038`:** Move [adr/0038-frontier.md](../adr/0038-frontier.md) from `Proposed` to `Accepted` after all `9` `Tier 1` tests pass (`cargo test -p srx-store --test kernel_v14`, `cargo test -p srxd --test handshake_caps`, and the `srx-verify` frontier suite).
3. **Merge `RFC-B` (`v0.3.0`, `KERNEL_V17_DDL`):** Complete contract batches defined in [contracts.md](./contracts.md).
4. **Merge `RFC-C1` (`v0.3.0`, `KERNEL_V18_DDL`):** Complete offline incident reproducers defined in [repro.md](./repro.md).

### 3. Wire Contract (`crates/srx-proto/src/version.rs` and `crates/srxd/src/rpc_lanes.rs`)

`RFC-H1` uses zero primary `u64` `CapFlags` bits (`50` of `64` bits are in use). Peers negotiate two UTF-8 constants inside `EXT_TAG_CAP_EXT_V2 = 0x0009` in `crates/srxd/src/server.rs`:

* `EXT_CAP_HAVO_V1 = "havo_v1"`
* `EXT_CAP_CHECKER_LIB_V1 = "checker_lib_v1"`

`RFC-H1` allocates seven contiguous opcodes in the free tail: `HAVO_RANGE_START` (`0x0DF0`) through `HAVO_RANGE_END` (`0x0DF6`). This leaves `0x0DF7..=0x0DFF` (`9` slots) free and keeps `DREAM_START` (`0x0BE0..=0x0BFF`) untouched for `srx-dream` (`RFC-H1B`). Reads run on `Lane::Review` (`2` permits); writes run on `Lane::Serial` (`1` permit). `srxd` adds explicit `Lane::Review` match arms for `0x0DF0`, `0x0DF2`, and `0x0DF5` in `rpc_lanes.rs` and denies `SocketPlane::Worker` on all seven opcodes.

| Opcode | Constant | Admission Lane | `SocketPlane` | Purpose |
| :--- | :--- | :--- | :--- | :--- |
| `0x0DF0` | `CMD_HAVO_SUMMARY_GET` | `Lane::Review` | `Client \| Admin` | Read `HAVO` rollups and segmented coverage ratio |
| `0x0DF1` | `CMD_HAVO_SAMPLE_REPORT` | `Lane::Serial` | `Client \| Admin` (`Admin` for escape backfill) | Idempotent upsert of `HAVO` metrics or `p0_p1_escape = 1` |
| `0x0DF2` | `CMD_TASTE_PRIOR_LIST` | `Lane::Review` | `Client \| Admin` | Read active `taste_priors` rows for `srx taste show` |
| `0x0DF3` | `CMD_TASTE_EVENT_RECORD` | `Lane::Serial` | `Client \| Admin` | Atomically record human taste event and update `taste_priors` |
| `0x0DF4` | `CMD_TASTE_PRIOR_MUTATE` | `Lane::Serial` | `Client \| Admin` | Pin rule (`.srx/taste.md`), set `[Forget]`, or run `ResetAll` |
| `0x0DF5` | `CMD_CHECKER_STATS_LIST` | `Lane::Review` | `Client \| Admin` | Read `Lane 1` `.wasm` `checker_library_stats` rows |
| `0x0DF6` | `CMD_CHECKER_LIFECYCLE_DECIDE` | `Lane::Serial` | `Client \| Admin` (`Admin` for `Quarantined -> Active` and `Retired`) | Promote, quarantine, re-activate, or retire a `Lane 1` checker |

**Downgrade rules (protocol skew `N-1` through `N-4` for remote App Store/MDM clients):** Peers without `EXT_CAP_HAVO_V1` omit `HAVO` badges. They skip `taste_priors` silent defaults and prompt on both `Reversible` and `HardToReverse` items. Peers without `EXT_CAP_CHECKER_LIB_V1` skip quarantine UI actions and fail closed to `WalkthroughRequired` on unknown checker states. Unknown `0x0DF0..=0x0DF6` opcodes map to `ProtoError::UnsupportedExtension` (wire decode) or `DaemonError::BadRequest` (dispatch).

**Concrete DTOs (`crates/srx-proto/src/havo.rs`, `#![cfg_attr(not(feature = "std"), no_std)]` with `alloc::string::String` / `alloc::vec::Vec`, `#[serde(deny_unknown_fields)]`):**

* **Enums (`as_str()` / `parse_str()` that match SQLite `CHECK` labels):**
  * `Reversibility`: `Reversible`, `HardToReverse`.
  * `TasteOutcome`: `Accept`, `Reject`, `UndoToast`.
  * `TasteMutateAction`: `PinRule`, `Forget`, `ResetAll`.
  * `CheckerState`: `Draft`, `Active`, `Quarantined`, `Retired`. *(Scope: `Lane 1` `.wasm` only; `Lane 0` AST stays on `LocalRuleState`.)*
  * `OverrideKind`: `ReversibleUndo`, `HardToReverseOverride`, `PolicyReject`, `SafeModeBypass`.
  * `HavoSurface`: `Cli`, `Tui`, `Desktop`, `WebZeroJs`.
  * `CohortArm`: `Control`, `Treatment`.
* **Constants:** `MAX_REPO_ID_BYTES = 128`, `MAX_DECISION_KEY_BYTES = 128`, `MAX_DEFAULT_VALUE_BYTES = 128`, `MAX_RULE_ID_BYTES = 96`, `MAX_CHECKER_ID_BYTES = 96`, `MAX_OBLIGATION_KIND_BYTES = 64`, `MAX_TASTE_LIST = 128`, `MAX_CHECKER_LIST = 256`, `MAX_WINDOW_DAYS = 90`, `MAX_ACTIVE_REVIEW_MS = 86_400_000`, `MAX_PROMPT_INTERRUPTS = 100`.

| Struct Pair | Exact Fields (Rust Types) | Notes |
| :--- | :--- | :--- |
| `HavoSummaryReq` / `HavoSummaryResp` | Req: `repo_id: String`, `window_days: u16`, `cohort_arm: Option<CohortArm>`. Resp: `median_active_review_ms: Option<u64>`, `mean_interrupts: Option<f64>`, `median_interrupts: Option<u64>`, `interactive_coverage_ratio: f64`, `web_zero_js_count: u64`, `policy_approvals_shown: u64`, `p0_p1_escapes: u64`. | `None` if zero measured rows; `0.0` coverage if zero rows. |
| `HavoSampleReportReq` / `HavoSampleReportResp` | Req: `source_event_id: [u8; 16]`, `task_id: [u8; 16]`, `change_id: [u8; 16]`, `session_id: [u8; 16]`, `review_id: Option<[u8; 16]>`, `repo_id: String`, `obligation_kind: String`, `tier: ReviewTier`, `cohort_arm: Option<CohortArm>`, `surface: HavoSurface`, `active_review_ms: u64`, `human_wait_ms: u64`, `prompt_interrupts: u32`, `policy_approvals_shown: u32`, `assumptions_shown: u32`, `assumptions_overridden: u32`, `override_kind: Option<OverrideKind>`, `cost_micro_usd: u64`, `verified_outcome_digest: Option<[u8; 32]>`, `escape_incident_id: Option<[u8; 16]>`. Resp: `rollup_id: [u8; 16]`, `p0_p1_escape: bool`, `deduped: bool`. | `srxd` derives `surface_measured` (`WebZeroJs => false`), verifies `review_id` belongs to `repo_id`, and rejects client `escape_incident_id`. |
| `TastePriorListReq` / `TastePriorV1` | Req: `repo_root_hash: [u8; 32]`, `include_forgotten: bool`, `limit: u16`. Item: `decision_key: String`, `default_value: String`, `reversibility: Reversibility`, `accept_count: u64`, `reject_count: u64`, `pinned_rule_id: Option<String>`, `forgotten_ns: Option<i64>`, `reset_epoch: u64`, `updated_ns: i64`. | Caps `limit <= MAX_TASTE_LIST`; omits `'__meta__'`. |
| `TasteEventRecordReq` / `TasteEventRecordResp` | Req: `repo_root_hash: [u8; 32]`, `session_id: [u8; 16]`, `decision_key: String`, `default_value: String`, `outcome: TasteOutcome`, `source_event_id: [u8; 16]`, `expected_reset_epoch: u64`, `ast_category_ref: Option<[u8; 32]>`. Resp: `accept_count: u64`, `reject_count: u64`, `reset_epoch: u64`, `deduped: bool`. | No `trust_rank` or `reversibility` on wire. |
| `TastePriorMutateReq` / `TastePriorMutateResp` | Req: `repo_root_hash: [u8; 32]`, `session_id: [u8; 16]`, `expected_reset_epoch: u64`, `action: TasteMutateAction`, `decision_key: Option<String>`, `pinned_rule_id: Option<String>`. Resp: `reset_epoch: u64`, `pinned_path: Option<String>`. | `PinRule` resolves repo root safely (`O_NOFOLLOW`). |
| `CheckerStatsListReq` / `CheckerStatsV1` | Req: `state_filter: Option<CheckerState>`, `limit: u16`. Item: `checker_id: String`, `cas_blake3: [u8; 32]`, `state: CheckerState`, `runs: u64`, `catches: u64`, `false_positives: u64`, `flakes: u64`, `timeout_count: u64`, `p95_ms: u64`, `window_start_ns: i64`, `last_caught_ns: Option<i64>`, `activation_audit_event_id: Option<[u8; 16]>`. | Caps `limit <= MAX_CHECKER_LIST`. |
| `CheckerLifecycleDecideReq` / `Resp` | Req: `checker_id: String`, `cas_blake3: [u8; 32]`, `target_state: CheckerState`, `fixture_digest: Option<[u8; 32]>`, `retire_approval_event_id: Option<[u8; 16]>`. Resp: `state: CheckerState`, `audit_event_id: [u8; 16]`. | `srxd` runs the two-halves fixture; callers send no unsigned receipt booleans. |
| `FutureCostInputV1` | `visited_nodes: u32`, `truncated: bool`, `graph_completeness: GraphCompleteness`, `churn_30d: u32`, `baseline_rss_mib: Option<u64>`, `candidate_rss_mib: Option<u64>`. | Uses `srx_proto::GraphCompleteness`; `into_badges()` converts directly with zero IPC. |
| `FutureCostBadgesV1` | `reverse_fan_out: u32`, `fan_out_truncated: bool`, `graph_completeness: GraphCompleteness`, `idle_rss_delta_mib: Option<i64>`, `churn_30d: u32`. | Stored under `cas_pins` owner `"havo_future_cost"` keyed by `review_id`. |

### 4. Storage Contract (`KERNEL_V19_DDL` in `crates/srx-store/src/ddl.rs`)

Current `srx-kernel.db` is at `KERNEL_V16_USER_VERSION = 16` (`85` `STRICT` tables). `RFC-B` reserves `KERNEL_V17_DDL` (`87`) and `RFC-C1` reserves `KERNEL_V18_DDL` (`88`). `RFC-H1` advances to `KERNEL_V19_USER_VERSION = 19` (`KERNEL_V19_TABLE_COUNT = KERNEL_V18_TABLE_COUNT + 4 = 92`). All `*_ns` columns store positive Unix epoch nanoseconds.

```sql
CREATE TABLE havo_attention_rollups (
    rollup_id BLOB PRIMARY KEY CHECK (length(rollup_id) = 16),
    task_id BLOB NOT NULL CHECK (length(task_id) = 16),
    change_id BLOB NOT NULL CHECK (length(change_id) = 16),
    session_id BLOB NOT NULL CHECK (length(session_id) = 16),
    review_id BLOB NULL CHECK (review_id IS NULL OR length(review_id) = 16),
    repo_id TEXT NOT NULL CHECK (length(repo_id) > 0 AND length(repo_id) <= 128),
    obligation_kind TEXT NOT NULL CHECK (length(obligation_kind) > 0 AND length(obligation_kind) <= 64),
    tier TEXT NOT NULL CHECK (tier IN ('AutoVerified','StandardReview','WalkthroughRequired')),
    cohort_arm TEXT NULL CHECK (cohort_arm IS NULL OR cohort_arm IN ('Control','Treatment')),
    human_active_review_ms INTEGER NOT NULL DEFAULT 0 CHECK (human_active_review_ms >= 0 AND human_active_review_ms <= 86400000),
    surface_measured INTEGER NOT NULL DEFAULT 1 CHECK (surface_measured IN (0, 1)),
    human_wait_ms INTEGER NOT NULL DEFAULT 0 CHECK (human_wait_ms >= 0),
    human_prompt_interrupts INTEGER NOT NULL DEFAULT 0 CHECK (human_prompt_interrupts >= 0 AND human_prompt_interrupts <= 100),
    policy_approvals_shown INTEGER NOT NULL DEFAULT 0 CHECK (policy_approvals_shown >= 0),
    assumptions_shown INTEGER NOT NULL DEFAULT 0 CHECK (assumptions_shown >= 0),
    assumptions_overridden INTEGER NOT NULL DEFAULT 0 CHECK (assumptions_overridden >= 0 AND assumptions_overridden <= assumptions_shown),
    override_kind TEXT NULL CHECK (override_kind IS NULL OR override_kind IN ('ReversibleUndo','HardToReverseOverride','PolicyReject','SafeModeBypass')),
    cost_micro_usd INTEGER NOT NULL DEFAULT 0 CHECK (cost_micro_usd >= 0),
    verified_outcome_digest BLOB NULL CHECK (verified_outcome_digest IS NULL OR length(verified_outcome_digest) = 32),
    p0_p1_escape INTEGER NOT NULL DEFAULT 0 CHECK (p0_p1_escape IN (0, 1)),
    escape_incident_id BLOB NULL CHECK (escape_incident_id IS NULL OR length(escape_incident_id) = 16),
    audit_event_id BLOB NULL CHECK (audit_event_id IS NULL OR length(audit_event_id) = 16),
    created_ns INTEGER NOT NULL CHECK (created_ns > 0),
    updated_ns INTEGER NOT NULL CHECK (updated_ns > 0),
    UNIQUE (task_id, change_id),
    CHECK ((p0_p1_escape = 0 AND escape_incident_id IS NULL) OR (p0_p1_escape = 1 AND escape_incident_id IS NOT NULL)),
    CHECK (assumptions_overridden = 0 OR override_kind IS NOT NULL)
) STRICT;
CREATE INDEX idx_havo_rollups_repo_created ON havo_attention_rollups (repo_id, created_ns);
CREATE INDEX idx_havo_rollups_review ON havo_attention_rollups (review_id);

CREATE TABLE taste_priors (
    repo_root_hash BLOB NOT NULL CHECK (length(repo_root_hash) = 32),
    decision_key TEXT NOT NULL CHECK (length(decision_key) > 0 AND length(decision_key) <= 128),
    default_value TEXT NOT NULL CHECK (length(default_value) > 0 AND length(default_value) <= 128),
    reversibility TEXT NOT NULL CHECK (reversibility IN ('Reversible','HardToReverse')),
    accept_count INTEGER NOT NULL DEFAULT 0 CHECK (accept_count >= 0),
    reject_count INTEGER NOT NULL DEFAULT 0 CHECK (reject_count >= 0),
    pinned_rule_id TEXT NULL CHECK (pinned_rule_id IS NULL OR (length(pinned_rule_id) > 0 AND length(pinned_rule_id) <= 96)),
    forgotten_ns INTEGER NULL CHECK (forgotten_ns IS NULL OR forgotten_ns > 0),
    reset_epoch INTEGER NOT NULL DEFAULT 0 CHECK (reset_epoch >= 0),
    last_event_id BLOB NULL CHECK (last_event_id IS NULL OR length(last_event_id) = 16),
    updated_ns INTEGER NOT NULL CHECK (updated_ns > 0),
    PRIMARY KEY (repo_root_hash, decision_key)
) STRICT;

CREATE TABLE taste_event_dedup (
    repo_root_hash BLOB NOT NULL CHECK (length(repo_root_hash) = 32),
    source_event_id BLOB NOT NULL CHECK (length(source_event_id) = 16),
    created_ns INTEGER NOT NULL CHECK (created_ns > 0),
    PRIMARY KEY (repo_root_hash, source_event_id)
) STRICT;
CREATE INDEX idx_taste_dedup_created ON taste_event_dedup (created_ns);

CREATE TABLE checker_library_stats (
    checker_id TEXT PRIMARY KEY CHECK (length(checker_id) > 0 AND length(checker_id) <= 96),
    cas_blake3 BLOB NOT NULL CHECK (length(cas_blake3) = 32),
    state TEXT NOT NULL CHECK (state IN ('Draft','Active','Quarantined','Retired')),
    runs INTEGER NOT NULL DEFAULT 0 CHECK (runs >= 0),
    catches INTEGER NOT NULL DEFAULT 0 CHECK (catches >= 0 AND catches <= runs),
    false_positives INTEGER NOT NULL DEFAULT 0 CHECK (false_positives >= 0 AND false_positives <= runs),
    flakes INTEGER NOT NULL DEFAULT 0 CHECK (flakes >= 0 AND flakes <= runs),
    timeout_count INTEGER NOT NULL DEFAULT 0 CHECK (timeout_count >= 0),
    p95_ms INTEGER NOT NULL DEFAULT 0 CHECK (p95_ms >= 0),
    window_start_ns INTEGER NOT NULL CHECK (window_start_ns > 0),
    last_caught_ns INTEGER NULL CHECK (last_caught_ns IS NULL OR last_caught_ns > 0),
    liveness_receipt_cas BLOB NULL CHECK (liveness_receipt_cas IS NULL OR length(liveness_receipt_cas) = 32),
    activation_audit_event_id BLOB NULL CHECK (activation_audit_event_id IS NULL OR length(activation_audit_event_id) = 16),
    retire_approval_event_id BLOB NULL CHECK (retire_approval_event_id IS NULL OR length(retire_approval_event_id) = 16),
    updated_ns INTEGER NOT NULL CHECK (updated_ns > 0),
    CHECK (state <> 'Active' OR (liveness_receipt_cas IS NOT NULL AND activation_audit_event_id IS NOT NULL)),
    CHECK (state <> 'Retired' OR retire_approval_event_id IS NOT NULL)
) STRICT;
CREATE INDEX idx_checker_stats_state ON checker_library_stats (state);
CREATE INDEX idx_checker_stats_cas ON checker_library_stats (cas_blake3);
CREATE UNIQUE INDEX uq_checker_retire_approval ON checker_library_stats (retire_approval_event_id)
    WHERE retire_approval_event_id IS NOT NULL;
```

* **CAS owner kinds and retention:** Add `HAVO_CHECKER_CAS_OWNER_KIND = "havo_checker"` and `HAVO_FUTURE_COST_CAS_OWNER_KIND = "havo_future_cost"`. Sweep expired pins through `gc_havo_cas` (modeled on `gc_review_cas` in `crates/srxd/src/review.rs:1134`). `Quarantined` checker pins stay inside the `2 GiB` CAS LRU quota. Hot queries scan a `90`-day window; GC removes `taste_event_dedup` rows older than `90` days and never deletes `havo_attention_rollups` rows with `p0_p1_escape = 1`.
* **Transactional `audit_outbox` commit order:** Every write with `*_cas_blake3` runs three `srxd` steps. First, write the scrubbed `BLAKE3` blob to CAS. Second, inside one `IMMEDIATE` `srx-kernel.db` transaction, commit the table row, `cas_pins`, and an `audit_outbox` entry with `HavoExtV1`. Third, drain `audit_outbox` in FIFO order per `checker_id` through `AuditStore::append_idempotent` into `srx-audit.db::audit_events` only (zero changes to `outbox.rs` table dispatch).
* **`HavoExtV1` schema (`HAVO_EXT_JCS_KEY = "srx_havo_v1"`, `HAVO_EXT_SCHEMA_VER = 1`, `MAX_HAVO_EXT_JCS_BYTES = 4_096`, `#[serde(deny_unknown_fields)]`):** Fields: `schema_ver: u32`, `kind: HavoExtKind` (`TasteEvent | TasteMutate | CheckerLifecycle | HavoEscape`), `target_state: Option<CheckerState>`, `checker_id: Option<String>`, `cas_blake3: Option<String>` (64 lowercase hex), `decision_key: Option<String>`, `reset_epoch: Option<u64>`, `escape_incident_id: Option<String>` (UUID), `retire_approval_event_id: Option<String>` (UUID). Map `TasteEvent`, `TasteMutate`, and `HavoEscape` to `PolicyDecision`. Map `Draft -> Active` and `Quarantined -> Active` to `TaskLifecycle`. Map `Active -> Quarantined` and `Active | Quarantined -> Retired` to `Tombstone` (with `activation_audit_event_id`). Map `Draft -> Retired` and retire-approval events to `OperatorOverride`.
* **Multi-key `ext_jcs` merge:** `normalize_ext_jcs` uses `canonical.contains(KEY)` only as a fast pre-filter before strict top-level JSON object key lookup (`map.get(KEY)`). Extend `normalize_ext_jcs` with `HAVO_EXT_JCS_KEY`. Extend `AuditStore::append_idempotent` with `merge_into_ext_jcs` so `"srx_review_proof_v1"`, `"srx_contract_v1"`, `"srx_twin_v1"`, and `"srx_havo_v1"` coexist without overwrite and reject duplicate keys. `format_verify_receipt_pointer_ext_jcs` remains unchanged for `verify_receipts.ext_jcs` (`4 KiB`).
* **Compact `KernelStore` method signatures:**
  * `upsert_havo_rollup(&self, req: &HavoSampleReportReq, surface_measured: bool, now_ns: i64) -> Result<HavoSampleReportResp, KernelError>`
  * `query_havo_summary(&self, req: &HavoSummaryReq, now_ns: i64) -> Result<HavoSummaryResp, KernelError>`
  * `mark_havo_escape(&self, task_id: [u8; 16], change_id: [u8; 16], incident_id: [u8; 16], now_ns: i64) -> Result<bool, KernelError>`
  * `list_taste_priors(&self, req: &TastePriorListReq) -> Result<Vec<TastePriorV1>, KernelError>`
  * `record_taste_event_tx(&self, req: &TasteEventRecordReq, rev: Reversibility, now_ns: i64) -> Result<TasteEventRecordResp, KernelError>`
  * `mutate_taste_prior_tx(&self, req: &TastePriorMutateReq, now_ns: i64) -> Result<TastePriorMutateResp, KernelError>`
  * `register_draft_checker(&self, checker_id: &str, cas_blake3: [u8; 32], now_ns: i64) -> Result<(), KernelError>`
  * `record_checker_run(&self, checker_id: &str, duration_ms: u64, timed_out: bool, is_flake: bool, is_catch: bool, now_ns: i64) -> Result<CheckerState, KernelError>`
  * `record_checker_false_positive(&self, checker_id: &str, now_ns: i64) -> Result<CheckerState, KernelError>`
  * `apply_checker_lifecycle_tx(&self, req: &CheckerLifecycleDecideReq, receipt_cas: Option<[u8; 32]>, audit_event_id: [u8; 16], now_ns: i64) -> Result<CheckerState, KernelError>`
  * `list_checker_stats(&self, req: &CheckerStatsListReq) -> Result<Vec<CheckerStatsV1>, KernelError>`

### 5. Lexicographic `HAVO`, Reversibility-First Gate, and Taste Rules

* **Operational metric definitions:**
  * `human_active_review_ms`: duration of a focused interactive session with a `30 s` idle cutoff on CLI, TUI, and Desktop. On `Web 0 B JS`, `srxd` sets `surface_measured = 0` and excludes those rows from focus medians.
  * `human_prompt_interrupts`: `1` per `ReversibilityPromptBatch` (split `> 5` `HardToReverse` items into batches of `5`). Mandatory `P-03` approvals increment `policy_approvals_shown` separately. `UndoToast` does not increment `human_prompt_interrupts`.
* **Rollup `UPSERT` and escape rule:** `upsert_havo_rollup` deduplicates retries through `source_event_id`. On `(task_id, change_id)` conflict, it sums incremental counts/durations, keeps `verified_outcome_digest` if either row sets it, sets `surface_measured = MIN(old, new)` (conservative `AND`), and enforces `p0_p1_escape` `0 -> 1` only. Escape backfill requires `Admin` inside `0x0DF1` and also calls `record_review_escape_incident` when `review_id` belongs to an `AutoVerified` proof row.
* **Lexicographic evaluation and cohort gate:** Rank 1 checks safety floors (`0` `P-03` bypasses, `0` probabilistic overrides, `0` `P0/P1` escapes across `30` days and `>= 500` items). It also requires `interactive_coverage_ratio >= 0.80` separate from `WebZeroJs`. Ties on Rank 1 compare Rank 2: sum `human_active_review_ms` and `human_prompt_interrupts` across rows with the same `task_id`. Compare `Control` against `Treatment` `cohort_arm`. Both metrics must drop `>= 15%` independently (paired median for `human_active_review_ms`; paired mean with median check for small-integer `human_prompt_interrupts`). Band `10% to < 15%` pauses promotion; `< 10%` stops taste defaults. Rank 3 compares `cost_micro_usd`.
* **Taste capture and authority:** Legacy `taste_diff_events` stays frozen and read-only for `N-1` compatibility. `CMD_TASTE_EVENT_RECORD` (`0x0DF3`) accepts `Client | Admin` only, checks `sessions.tainted == 0` via `session_id` (taint monotonicity per [assurance.md](./assurance.md)), checks repo-level `reset_epoch` in sentinel row `decision_key = '__meta__'`, and deduplicates `(repo_root_hash, source_event_id)`. Keys match `"<category>:<normalized_slug>"` in ASCII `[a-z0-9:_-]`, length `<= 128` bytes.
* **Static reversibility classifier:** Only AST-verified `FormatOnly` and `DocsOnly` categories (verified through `ast_category_ref` or local AST pass) take the `< 1 ms` `Reversible` path. Private-local refactors stay `HardToReverse` unless a pre-computed `Exact` snapshot has empty `reached_protected_roots`. Public API, schema, wire, dependency, policy, `is_review_protected_path` hits, and unknown categories fail closed to `HardToReverse`. `srxd` runs this classifier on both read and write.
* **Prior lifecycle and `.srx/taste.md`:** Silent defaults apply only when `reversibility == Reversible`, `accept_count >= 3`, `reject_count == 0`, and `forgotten_ns IS NULL`. Reject `Accept` updates while `forgotten_ns IS NOT NULL` until `ResetAll`. If a different `default_value` receives `Accept` while active, reset `accept_count = 1`, `reject_count = 0`, and replace `default_value`. `Reject` increments `reject_count` without rollback. A click on `[UndoToast]` restores the `Restore Point` and increments `reject_count`. `forgotten_ns` stays set until `ResetAll`. `ResetAll` sets counts to `0`, clears `forgotten_ns`, increments `'__meta__'.reset_epoch`, and keeps `.srx/taste.md` unchanged. `[Pin as repo rule]` validates `session_id`, `O_NOFOLLOW`, repo-root confinement, and sanitized `default_value` (no `<!--`, `-->`, BiDi, control chars, or secrets), then writes `.srx/taste.md` through `format_taste_markdown_entry` (`crates/srx-store/src/kernel_db.rs:92-130`). `HardToReverse` rows never auto-apply or silently pin.

### 6. `Lane 1` Checker Lifecycle and Unweighted Future-Cost Badges

* **Mode split:** Keep `Explore` and `Plan` read-only (`inv-9-plan-explore-readonly` stays unchanged). Persist `delivery_mode: Scratch | Verified` inside session metadata in `Build` mode (fail closed to `Verified` when unset or on `is_review_protected_path`; block downgrade from `Verified` to `Scratch`). `Scratch` treats `Draft` `.wasm` checkers as advisory on non-protected paths. `Verified` enforces `Checkers-First` on protected paths or `Bugfix`/`Regression` tasks.
* **`Lane 0` vs. `Lane 1` partition:** `Lane 0` (`< 200 ms`) stays on current `LocalRuleState` and `CMD_RULE_*` (`0x0DB8..=0x0DBB`) with pure-Rust AST rules and zero Wasm. `checker_library_stats` and `0x0DF5..=0x0DF6` manage `Lane 1` MVP `.wasm` checkers (`srx_eval_v1`) only.
* **Execution and `EvalExitClass`:** Keep `EvalV1Outcome` unchanged (`#[serde(deny_unknown_fields)]`). Add `EvalExitClass` (`Pass | CheckFail | FuelExhausted | MemoryTrap | DecodeError`), `EvalV1TimedOutcome { outcome: EvalV1Outcome, duration_ms: u64, exit_class: EvalExitClass, limits_digest: [u8; 32] }`, and `run_eval_v1_timed(wasm, input, limits, timeout_ms) -> Result<EvalV1TimedOutcome, WasmError>`. Use Wasmtime epoch preemption for `timeout_ms` (note: the pure-Rust interpreter relies on deterministic fuel limits). On trap variants, set `outcome.passed = false` and `outcome.status_code = u32::MAX` as fail-closed sentinel. Return `Err(WasmError)` on host/load timeout so timeouts increment `timeout_count`, not `flakes`.
* **Bounded cone fallback:** Filter `Lane 1` through `srx-index::scip::query_reverse_protected_reachability_in_graph` and `ReverseQueryLimits` (`max_depth = 16`, `max_nodes = 4_096`, `timeout_ms = 500`). If `GraphCompleteness != Exact`, a single-crate change with `<= 16` active checkers runs the suite for that crate under `ResourceLeaseBroker`. Larger scopes run active checkers under `ResourceLeaseBroker` up to a `30 s` total wall-clock cap. Defer overflow to `Lane 2` and assign `WalkthroughRequired`. Show `Partial code index` in the UI.
* **Internal `srxd` ingestion and quarantine rules:** Expose `register_draft_checker`, `record_checker_run`, and `record_checker_false_positive` (triggered from `CMD_REVIEW_DISMISS_FEEDBACK` only when `is_false_positive == true`). That handler enforces `SocketPlane::Client | Admin`. Count `TrustRank >= 2` deterministic runs only. Define `flake` as non-identical `(exit_class, outcome.status_code)` on identical `(input_digest, checker_cas, limits_digest)`. Update `p95_ms` with a bounded `64`-sample ring buffer. Define `catch` as a blocked defect before merge. Inside a `14`-day window with `runs >= 20`, auto-quarantine triggers at `flakes / runs >= 0.10` or `false_positives / runs >= 0.20`.

| Transition | Actor / Gate | Counter / Audit Action |
| :--- | :--- | :--- |
| `Draft -> Active` | `Client \| Admin`; `srxd` runs the two-halves fixture in `srx-wasm` and binds receipt to `(checker_id, cas_blake3)`; rejects `cas_blake3` currently `Quarantined` or `Retired` | Store `activation_audit_event_id`; emit `TaskLifecycle` through `audit_outbox` |
| `Active -> Quarantined` | Auto threshold or `Admin` | Keep CAS pinned; emit `AuditCategory::Tombstone` in `audit_events`; force `WalkthroughRequired` |
| `Quarantined -> Active` | `Admin`; `srxd` runs a fresh bound two-halves fixture in `srx-wasm` | Reset `runs`, `catches`, `false_positives`, `flakes`, `timeout_count`, `window_start_ns`; store new `activation_audit_event_id`; emit `TaskLifecycle` |
| `Draft \| Active \| Quarantined -> Retired` | `Admin` + single-use `retire_approval_event_id` (`uq_checker_retire_approval`, `AuditCategory::OperatorOverride` issued by `Admin`, bound to `(checker_id, cas_blake3)`) | Emit `OperatorOverride` only for `Draft -> Retired`; emit `Tombstone` in `audit_events` for `Active` or `Quarantined` |

* **Unweighted future-cost badges:** `srxd` reads `visited_nodes`, `truncated`, and `graph_completeness` from `srx-index`, plus `churn_30d` from `GixVcsReader::file_churn_30d` (`max_commits = 2_000`, `timeout_ms = 500`). It reads `baseline_rss_mib` from the target-branch `VerifyReport::metadata` and `candidate_rss_mib` from the candidate `VerifyReport::metadata`, both dereferenced through `receipt_cas_blake3` (`None` if absent). `srxd` computes `FutureCostBadgesV1` directly with `FutureCostInputV1::into_badges()` (zero `srx-verify` IPC hop) and stores the blob under `cas_pins` owner `"havo_future_cost"` keyed by `review_id`.

### 7. Six-Surface Parity (Minimal Scope)

| Surface | `RFC-H1` Scope |
| :--- | :--- |
| `CLI` (`srx`, `L1`) | Primary surface: `srx taste show\|reset`, `srx --safe-mode`, `srx review` badges/actions, `srx diag top`. |
| `Web 0 B JS` (`srx-web`, `L3`) | Minimal parity: badges and `Partial code index` on `GET /review/<id>`, plus `POST /review/taste/pin` and `POST /review/taste/forget` (reuses [review.md](./review.md) CSRF/`Origin`/`Host`/`read_only`/`303`/escaping/`document_headers()` pattern). Taste reset and checker admin stay on CLI. |
| `TUI` (`srx-tui`) | Deferred beyond shared `srx-kit` `30 s` focus-timer helper. |
| `Desktop GUI` (`srx-ui`) | Deferred beyond shared `srx-kit` `30 s` focus-timer helper. |
| `Mobile` (`SRX_MOBILE_ABI_VERSION = 1`) | Read-only badge display only; zero C-ABI symbol changes. |
| `TV` (`TvKioskReadOnly`) | Excluded from all `0x0DF0..=0x0DF6` mutations by `inv-havo-*`. |

## Non-Functional Requirements

* **Security and Privacy:** Keep `P-01` through `P-05`. Deny `SocketPlane::Worker` on all seven opcodes. Reject tainted sessions and stale `expected_reset_epoch` on `0x0DF3` and `0x0DF4`. Scrub CAS blobs with `LinearSecretMatcher`. Add `HavoPolicyContext` and Cedar `SecurityContext` fields (`actorPlane`, `sessionTainted`, `isReadonlyPeer`, `decisionReversibility`, `checkerTargetState`, `hasBoundRetireApproval`) in `crates/srx-policy/schema/srx.cedarschema`. Add `inv-havo-1` (deny `Agent | Worker | Plugin` on taste and checker writes), `inv-havo-2` (deny `TvKiosk | KioskViewer | Observer` per `inv-review-3`), and `inv-havo-3` (deny non-`Admin` `Quarantined -> Active` / `Retired` and `HardToReverse` auto-apply). Add all `RFC-H1` write actions to `inv-9-plan-explore-readonly`.
* **Performance and Latency:** Keep `srxd` under `50 MiB` idle RSS (`> 45 MiB` freezes release promotion). Keep cold start under `150 ms`. Keep `Lane 0 < 200 ms` (zero Wasm), `taste_priors` lookup `< 1 ms` (`O(1)`), `8 h` soak RAM `<= 12 GiB`, `<= 2` active compile leases, and CAS LRU quota `<= 2 GiB`.
* **Rollout, Migration, and Rollback:** Migrate `v18 -> v19` after `RFC-B` (`v17`) and `RFC-C1` (`v18`) merge. Use current `try_cow_clone_pre_ddl_backup` and `VACUUM INTO ?1` fallback (`crates/srx-store/src/kernel_db.rs:710-720`, `.pre-v19.bak`, mode `0600`, `sync_all()`, `>= 24 h` hold; no backup code change required). Keep `N-1` through `N-4` skew compatibility through `EXT_TAG_CAP_EXT_V2`. Stop taste defaults if paired reduction falls below `10%`.
* **Observability and Diagnostics:** Propagate `EXT_TAG_TRACE_CTX` (`TraceId(16) || SpanId(8)`). Emit `srx.havo.active_review_ms`, `srx.havo.prompt_interrupts`, `srx.havo.policy_approvals_shown`, `srx.havo.assumptions_overridden`, and `srx.havo.verified_outcomes_merged` in `AdeSpanEvent.attrs` (`SpanBucket` keeps all `9` variants). Encode those keys as `intValue` JSON strings in `map_span_to_otlp_json` and keep them in `scrub_span_event`. Reuse `srx-telemetry::ring::DiagTopReport` for `DiagAction::Top` (fetched by `L1` `srx` over `srxd` IPC) with optional `#[serde(default)]` fields for `checker_quarantined_total`, `checker_retired_total`, and `tier01_leaf_conflicts_total`. Leave `DiagBundleV1` unchanged.

## Alternatives Considered

### Alternative A: One Monolithic 18-Capability RFC

* **Pros:** Keeps every horizon inside one document.
* **Cons:** Conflicts with [ADR-0007](../adr/0007-sandbox.md), [ADR-0009](../adr/0009-shulini.md), [ADR-0038](../adr/0038-frontier.md), [ADR-0040](../adr/0040-convergence.md), and [review.md](./review.md). Risks depletion of `CapFlags` (`14` bits left) and opcodes.
* **Decision:** Rejected. Split work across `RFC-H1`, `RFC-H1B`, `Checkpoint 0C` RFC, `RFC-H2`, `RFC-H3`, and `RFC-H4`.

### Alternative B: Bundle Self-Host Bootstrap Verification and `Speculative Drafts` in `RFC-H1`

* **Pros:** Delivers self-host checks and idle warm-up in one migration.
* **Cons:** Mutable `crates/srx-verify` breaks the dirty-worktree threat model. `crates/srx-dream/src/main.rs` lacks a supervised daemon RPC loop.
* **Decision:** Rejected. Split bootstrap verification to a standalone `Checkpoint 0C` RFC/ADR and defer `Speculative Drafts` to `RFC-H1B`.

### Alternative C: Scalar `HAVO` Metric and Prompts on All Choices

* **Pros:** Tracks one number and asks before every uncertain edit.
* **Cons:** One scalar causes weak checks (`P-04`) and careless approvals (`P-03`). Prompts on reversible defaults waste human attention.
* **Decision:** Rejected. Use lexicographic `HAVO` with safety floors above active review time and cost.

### Alternative D: Day-1 `WASI 0.3` Component Model and `Shulni` Effect Rows

* **Pros:** Declares guest capability walls with WIT components immediately.
* **Cons:** Contradicts accepted [ADR-0007](../adr/0007-sandbox.md), [ADR-0009](../adr/0009-shulini.md), and [ADR-0040](../adr/0040-convergence.md) before `G10`.
* **Decision:** Rejected. Keep `srx_eval_v1` MVP `.wasm` with zero host or WASI imports.

### Alternative E: Shared Disk or mmap KV Caches on `16 GiB` Laptops

* **Pros:** Attempts to reuse long repository prefixes across parallel sandboxes.
* **Cons:** Conflicts with [ADR-0038](../adr/0038-frontier.md) `StickyCredentialPool` leases and the `6 GiB` Tier B slot in `P-13`. Causes high NVMe I/O and leaks `TrustRank 0`.
* **Decision:** Rejected. Defer shared KV forks to remote `>= 64 GiB` GPU hosts (`RFC-H3`).

### Alternative F: Always-On Symbol-Level OCC (`symbol_edit_leases`) in `KERNEL_V19_DDL`

* **Pros:** Targets finer parallel writes inside leaf modules.
* **Cons:** Direct `L1 -> L2` calls break [ADR-0034](../adr/0034-rings.md). `srx-index::scip` returns `Partial` on macros and blanket traits. [frontier.md](./frontier.md) rejects lock managers before contention data proves the need.
* **Decision:** Rejected. Keep only `tier01_leaf_conflicts_total` counters.

### Alternative G: Silent Auto-Deletion of `Lane 1` Checkers Above Threshold

* **Pros:** Removes unstable checks without human maintenance steps.
* **Cons:** Faulty or hostile runs can induce flakes and silently remove checks.
* **Decision:** Rejected. Move checkers above threshold to `Quarantined` with `WalkthroughRequired`. Require `Admin` and a unique `retire_approval_event_id` for `Retired`.

### Alternative H: On-Path `srx-onnx` Taste Classifier or Full Log Scans

* **Pros:** Embeddings generalize phrase variants; log scans avoid one SQLite table.
* **Cons:** On-path `srx-onnx` puts `L4` ML inference on the `srxd` hot path. Log scans slow prompts and complicate `[Forget]` and `reset_epoch`.
* **Decision:** Rejected. Materialize deterministic `taste_priors` through `CMD_TASTE_EVENT_RECORD`.

### Alternative I: Composite Numeric Future-Cost Score

* **Pros:** Compresses multiple maintenance signals into one integer.
* **Cons:** Re-introduces opaque score gates rejected in [review.md](./review.md) and encourages arbitrary commit splits.
* **Decision:** Rejected. Emit unweighted metrics beside `RFC-A` discrete tiers.

### Alternative J: Put New `RFC-H1` Read RPCs on `Lane::Control` or Add `Lane::Havo`

* **Pros:** Avoids shared `Lane::Review` capacity or isolates `RFC-H1` writes.
* **Cons:** `crates/srxd/src/rpc_lanes.rs` already maps `15` commands onto `Lane::Control` (`CONTROL_LANE_PERMITS = 4`). A 19th lane (`Lane::Havo`) before contention data is premature.
* **Decision:** Rejected. Put `RFC-H1` reads on `Lane::Review` and writes on `Lane::Serial`.

## Risks & Limits

| Risk or Limit | Trigger / Exposure | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| Adversarial flake burst | Hostile runs induce `>= 10%` `Lane 1` flakes | Could stall `MAX_PENDING_HUMAN_REVIEWS = 5` | Count `TrustRank >= 2` runs only. Separate `is_false_positive` from `AcceptRisk`. Exclude load timeouts. |
| Forged liveness receipt | Caller passes fake JSON on `Draft -> Active` | Unverified `.wasm` checker becomes `Active` | Generate and verify the two-halves receipt server-side inside `srxd`. |
| `checker_id` rename bypass | Caller re-registers a `Quarantined` `cas_blake3` | Bypasses `Admin` re-activation gate | Check `idx_checker_stats_cas` on `Draft -> Active`; reject `Quarantined` or `Retired` digests for non-`Admin`. |
| Taste-prior corruption | Replayed, tainted, or `default_value`-swapped events | Bad silent defaults on `FormatOnly` choices | Deny `Worker`/`Agent`/`Plugin`. Check `sessions.tainted == 0`, `expected_reset_epoch`, and `forgotten_ns`. |
| Split escape ledger | `0x0DF1` backfill skips `SystemicFaultStreak` | `AutoVerified` breaker stays open | Call `record_review_escape_incident` whenever `review_id` is `AutoVerified`. |
| `Lane 1` fallback DoS | Large `Partial` graph triggers full active suite | Saturates laptop CPU and memory | Cap fallback at `30 s` under `ResourceLeaseBroker`; defer overflow to `Lane 2` (`WalkthroughRequired`). |
| `Web 0 B JS` focus gap | `script-src 'none'` blocks idle-cutoff timers | Bias in median focus rollups | Set `surface_measured = 0` server-side. Gate `interactive_coverage_ratio >= 0.80` separately. |
| `Lane::Review` contention | Frequent `HAVO` reads share `2` permits | Slower review UI loads | Bound `MAX_*` page sizes and add `(repo_id, created_ns)`, `(review_id)`, and `(state)` indexes. |
| Migration rollback | Disk full or crash during `v18 -> v19` | Corrupt or unreadable kernel DB | Keep `.pre-v19.bak` through CoW clone or `VACUUM INTO ?1` (`0600`, `sync_all()`, `>= 24 h`). |

## Research Evidence Base

*Relation labels:* `adopt` = use the published mechanism directly; `threat` = mitigate the documented failure mode; `validate` = align design thresholds with published empirical evidence.

| Paper | Relation | Domain | Application in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Micro-kernel isolation keeps `L0` `srxd` under `50 MiB` idle RSS with lazy workers. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` deny-wins policy governs checker retirement and permissions. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` separates trusted control flow from `TrustRank 0` inputs. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Metric-gaming risks require quarantine-first checker lifecycle rules. |
| [`2512.15374v3`](https://arxiv.org/abs/2512.15374v3) | `validate` | [memory](../research/memory.md) | `SCOPE` guides zero-gradient AST rule capture and deterministic taste priors. |

---

## Additional Resources

* Ecosystem roadmap: [vyuha.md](./vyuha.md).
* Source anchors: [ddl.rs](../crates/srx-store/src/ddl.rs), [kernel_db.rs](../crates/srx-store/src/kernel_db.rs), [audit_db.rs](../crates/srx-store/src/audit_db.rs), [audit.rs](../crates/srx-kernel/src/audit.rs), [version.rs](../crates/srx-proto/src/version.rs), [rpc_lanes.rs](../crates/srxd/src/rpc_lanes.rs), [paths.rs](../crates/srx-policy/src/paths.rs), [local_rules.rs](../crates/srx-policy/src/local_rules.rs), [srx.cedarschema](../crates/srx-policy/schema/srx.cedarschema), [scip.rs](../crates/srx-index/src/scip.rs), [eval_v1.rs](../crates/srx-wasm/src/eval_v1.rs), [ring.rs](../crates/srx-telemetry/src/ring.rs), and [server.rs](../crates/srx-web/src/server.rs).

## Future Improvements

* **`Checkpoint 0C` bootstrap security RFC/ADR:** Specify an external immutable previous-generation launcher outside candidate worktrees. Bind it to `is_review_protected_path` with `ed25519_dalek` DSSE signatures only.
* **`RFC-H1B` (`Speculative Drafts`, after `srx-dream` becomes a supervised daemon):** Gate Cedar `forbid` rules on `context.speculative` across all side-effect actions (`baseline.cedar` ends with `base-permit-safe-defaults`). Declare actions in `crates/srx-policy/schema/srx.cedarschema`, require `deny_network = true`, isolate `CARGO_TARGET_DIR`, and reuse `srx_sys::hardware::RawPowerState`. Add `started_on_ac_power`, `yield_reason`, and `oid_algo` plus `NOT NULL` on `worktree_lease_id`.
* **`AdemarkSample::binary_size_bytes` and `reverts_30d`:** Extend `crates/srx-verify/src/bench.rs` and VCS revert data before new badges enter `FutureCostBadgesV1`.
* **`RFC-H2` (`v0.3.0+`):** Human-signed `DelegatedPolicyEnvelopeV1` and ratification workflows for development/production loops and cross-company A2A contracts.
* **`RFC-H3` (`v0.4.0+`, `>= 64 GiB` GPU):** Remote nightly LoRA adapters, code world models, partial-change rankers, and agent evolution that does not widen policy.
* **`RFC-H4` (`shulni/design/`, after `G10`):** Primary semantic graph addressed by content, `.sn` artifacts with proofs, and `WASI 0.3` Component Model output.
* **Excluded concepts:** Compute markets, zero-knowledge settlement, and ambient XR clients stay outside Sharbh core (`P-06` in [principles/README.md](../principles/README.md) and [sharbh.md](./sharbh.md)).

## Detailed Implementation Plan

All changes stay inside the `44` Track A crates with zero upward Cargo edges and zero sibling repository dependencies. Crate layers match `tools/srx-xtask/src/arch.rs`.

### Phase 0: Entry Gate Prerequisites (Complete Before `KERNEL_V19_DDL`)

#### 1. `adr/0038-frontier.md` (`Modify`), `adr/README.md` (`Modify`), and `features/ledger.yaml` (`Modify`)
* **Type / Scope:** Governance and baseline receipts.
* **Proposed Changes:** Run `cargo xtask bench cuj1` and `cargo test --manifest-path benches/cagebench/Cargo.toml`. Record those signed receipts in `adr/0038-frontier.md` and `features/ledger.yaml`. Promote `ADR-0038` to `Accepted` after all `9` `Tier 1` tests pass. Update the `RFC-H1` `items[]` entries (`status`, `sharbh_spec`, `summary`, `decision_note`).

#### 2. `RFC-B` (`v17`) and `RFC-C1` (`v18`) Predecessors
* **Type / Scope:** Mandatory schema predecessors ([contracts.md](./contracts.md), [repro.md](./repro.md)).
* **Proposed Changes:** Merge `KERNEL_V17_DDL` and `KERNEL_V18_DDL` before Phase 1A `KERNEL_V19_DDL` starts.

### Phase 1A: Storage `v19`, Wire, Policy, `srxd` Core, and `UncertaintyGate`

#### 3. `crates/srx-proto/src/havo.rs` (`Create`), `crates/srx-proto/src/review.rs` (`Modify`), `crates/srx-proto/src/version.rs` (`Modify`), and `crates/srx-proto/src/lib.rs` (`Modify`)
* **Type / Scope:** `L0` DTOs and opcode registry.
* **Proposed Changes:** Add the DTOs, enums, `MAX_*` constants, and pure `FutureCostInputV1::into_badges()` from Section 3 (`#![cfg_attr(not(feature = "std"), no_std)]` with `alloc`). Add `#[serde(default)] pub is_false_positive: bool` to `DismissedFeedbackRecord` in `review.rs`. Register `EXT_CAP_HAVO_V1` and `EXT_CAP_CHECKER_LIB_V1` in `EXT_TAG_CAP_EXT_V2 = 0x0009`. Define `HAVO_RANGE_START` (`0x0DF0`) through `HAVO_RANGE_END` (`0x0DF6`) with `0` primary `CapFlags` bits. Update the `version.rs` comment to keep `0x0BE0..=0x0BFF` free for `srx-dream`.

#### 4. `crates/srx-kernel/src/audit.rs` (`Modify`)
* **Type / Scope:** `L0` typed audit extension (`pub use audit::*;` re-exports it).
* **Proposed Changes:** Define `HAVO_EXT_JCS_KEY`, `HAVO_EXT_SCHEMA_VER`, `HavoExtV1`, `HavoExtKind`, `validate()`, `extract_from_ext_jcs()`, `extract_from_payload_jcs()`, and `merge_into_ext_jcs()`. Enforce `MAX_HAVO_EXT_JCS_BYTES = 4_096` and `#[serde(deny_unknown_fields)]`.

#### 5. `crates/srx-policy/schema/srx.cedarschema` (`Modify`), `crates/srx-policy/policies/baseline.cedar` (`Modify`), `crates/srx-policy/src/engine.rs` (`Modify`), `crates/srx-policy/src/local_rules.rs` (`Modify`), and `crates/srx-policy/src/lib.rs` (`Modify`)
* **Type / Scope:** `L0` Cedar schema, policy invariants, and rule helpers.
* **Proposed Changes:** Add the six `SecurityContext` fields and `Srx::Action` entries in `srx.cedarschema` (under `ValidationMode::Strict`). Add `inv-havo-1..3` to `baseline.cedar`. Add all `RFC-H1` write actions to `inv-9-plan-explore-readonly`. Add `HavoPolicyContext` and `CedarPolicyEngine::evaluate_with_havo_attrs(...)` in `engine.rs`, and re-export in `lib.rs`. Keep `LocalRuleState` unchanged for `Lane 0` AST rules.

#### 6. `crates/srx-store/src/ddl.rs` (`Modify`), `crates/srx-store/src/kernel_db.rs` (`Modify`), `crates/srx-store/src/audit_db.rs` (`Modify`), and `crates/srx-store/src/lib.rs` (`Modify`)
* **Type / Scope:** `L0` SQLite persistence and audit outbox adapters.
* **Proposed Changes:** Advance `KERNEL_SCHEMA_VERSION` from `v18` to `KERNEL_V19_USER_VERSION = 19` (`KERNEL_V19_TABLE_COUNT = 92`). Add the four `STRICT` tables and indexes from Section 4. Update fresh-init DDL concatenation and `v18 -> v19` step in `KernelStore::init`. Export `v19` constants, `HAVO_CHECKER_CAS_OWNER_KIND`, and `HAVO_FUTURE_COST_CAS_OWNER_KIND` from `lib.rs`. Implement the `11` `KernelStore` methods from Section 4. Add `HAVO_EXT_JCS_KEY` validation in `normalize_ext_jcs`. Update `AuditStore::append_idempotent` to merge all four RFC `ext_jcs` keys and reject duplicate keys. `try_cow_clone_pre_ddl_backup`, `VACUUM INTO ?1`, and `format_verify_receipt_pointer_ext_jcs` need zero code edits.

#### 7. `crates/srx-agent/src/decision.rs` (`Modify`), `crates/srx-agent/src/prompt.rs` (`Modify`), and `crates/srx-agent/src/lib.rs` (`Modify`)
* **Type / Scope:** `L1` prompt gate and reversibility classifier.
* **Proposed Changes:** Add `pub trait UncertaintyGate { fn classify(&self, req: &DecisionRequest) -> Reversibility; }`. Add `UndoToast { restore_point_id: [u8; 16], decision_key: String, default_value: String }`. Add `ReversibilityPromptBatch` (batches of `5`, wraps `orchestrator.rs::AskQuestionBatch`). Pass `safe_mode: bool` into `UncertaintyGate` checks. Re-export new types in `lib.rs`.

#### 8. `crates/srxd/src/havo.rs` (`Create`), `crates/srxd/src/rpc_lanes.rs` (`Modify`), `crates/srxd/src/server.rs` (`Modify`), `crates/srxd/src/review.rs` (`Modify`), and `crates/srxd/src/lib.rs` (`Modify`)
* **Type / Scope:** `L0` daemon orchestration and IPC admission.
* **Proposed Changes:** Implement handlers for `0x0DF0..=0x0DF6`. Add explicit `Lane::Review` arms for `0x0DF0`, `0x0DF2`, and `0x0DF5` in `rpc_lanes.rs`. Route writes (`0x0DF1`, `0x0DF3`, `0x0DF4`, `0x0DF6`) to `Lane::Serial`. Negotiate `EXT_CAP_HAVO_V1` and `EXT_CAP_CHECKER_LIB_V1` in `server.rs`. Enforce `SocketPlane::Client | Admin` in `handle_review_dismiss_feedback` and call `record_checker_false_positive` when `is_false_positive == true`. Run two-halves activation checks server-side in `srx-wasm`. Compute `FutureCostBadgesV1` through `FutureCostInputV1::into_badges()` and pin under `havo_future_cost`. Add `gc_havo_cas` to match the `gc_review_cas` pattern.

### Phase 1B: `Lane 1` Execution, Surfaces, Telemetry, Tests, and Docs

#### 9. `crates/srx-wasm/src/eval_v1.rs` (`Modify`) and `crates/srx-wasm/src/lib.rs` (`Modify`)
* **Type / Scope:** `L4` checker host for linear-memory MVP `.wasm` modules.
* **Proposed Changes:** Keep `EvalV1Outcome` unchanged. Add `EvalExitClass`, `EvalV1TimedOutcome`, and `run_eval_v1_timed` with Wasmtime epoch preemption (`timeout_ms`). Compute `limits_digest` as `BLAKE3` over canonical fuel and memory limits. Re-export them in `lib.rs`.

#### 10. `crates/srx-verify/src/engine.rs` (`Modify`)
* **Type / Scope:** `L1` `Lane 0` scheduler.
* **Proposed Changes:** Keep `Lane 0` under `200 ms` and limited to pure-Rust AST rules. Enforce `Checkers-First` when `delivery_mode == 'Verified'`. Return an explicit `CheckersFirstMissing` error on uncovered scopes.

#### 11. `crates/srx-index/src/scip.rs` (`Modify`), `crates/srx-vcs/src/gix_reader.rs` (`Modify`), `crates/srx-vcs/src/refinery.rs` (`Modify`), and `crates/srx-vcs/src/lib.rs` (`Modify`)
* **Type / Scope:** `L2` symbol index and `L1` VCS reader and merge queue (zero `L1 -> L2` Cargo edge).
* **Proposed Changes:** Use `ReverseQueryLimits` (`16`, `4_096`, `500 ms`), `query_reverse_protected_reachability_in_graph`, and `map_index_completeness_to_proto` for `srxd` IPC. Add `GixVcsReader::file_churn_30d(&self, path: &str, max_commits: usize, timeout_ms: u64) -> Result<u32, VcsError>` (`2_000`, `500 ms`). Add an atomic `tier01_leaf_conflicts_total() -> u64` getter in `refinery.rs` (same pattern as `scan_range_metrics()`). Re-export in `lib.rs`.

#### 12. `crates/srx-telemetry/src/otlp.rs` (`Modify`), `crates/srx-telemetry/src/ring.rs` (`Modify`), and `crates/srx-telemetry/src/lib.rs` (`Modify`)
* **Type / Scope:** `L3` observability and trace propagation.
* **Proposed Changes:** Keep all `9` `SpanBucket` variants unchanged. Emit `srx.havo.*` keys in `AdeSpanEvent.attrs` with `EXT_TAG_TRACE_CTX`. Encode numeric `srx.havo.*` keys as `intValue` JSON strings in `map_span_to_otlp_json`. Preserve them in `scrub_span_event`. Add optional `#[serde(default)]` counters (`checker_quarantined_total`, `checker_retired_total`, `tier01_leaf_conflicts_total`) to `DiagTopReport`. Re-export getters in `lib.rs`.

#### 13. `crates/srx/src/main.rs` (`Modify`), `crates/srx/src/havo.rs` (`Create`), `crates/srx/src/review.rs` (`Modify`), `crates/srx/src/diag.rs` (`Modify`), `crates/srx-kit/src/controls.rs` (`Modify`), `crates/srx-web/src/review.rs` (`Modify`), `crates/srx-web/src/server.rs` (`Modify`), and `crates/srx-web/src/daemon.rs` (`Modify`)
* **Type / Scope:** `L1` CLI (`srx`), `L1` UI helper (`srx-kit`), and `L3` zero-JS web surface (`srx-web`).
* **Proposed Changes:** Extend `Cli::safe_mode` in `crates/srx/src/main.rs` to disable taste defaults and heuristics. Add `srx taste show|reset` under `Commands`. Extend `srx/src/review.rs` with badges, `[Pin as repo rule]`, `[Forget]`, and `Partial code index`. Add `DiagAction::Top` in `srx/src/diag.rs` (queries `srxd` IPC for `DiagTopReport`; leaves `DiagBundleV1` unchanged). Add the focus-timer helper (`30 s` idle cutoff) in `srx-kit/src/controls.rs`. Render badges and form controls in `srx-web/src/review.rs`. Add IPC helpers in `srx-web/src/daemon.rs`. In `srx-web/src/server.rs`, route `POST /review/taste/pin` and `POST /review/taste/forget` with fields `repo_root_hash`, `decision_key`, `pinned_rule_id`, and `expected_reset_epoch`. Reuse `review.md` CSRF, `Origin`, `Host`, `read_only`, `303`, HTML-escape, and `document_headers()` checks. Emit `surface_measured = 0` on `POST /review/<id>/decide`.

#### 14. Test Suites (`Create` / `Modify`)
* **Files:**
  * `crates/srx-store/tests/kernel_v19.rs` (`Create`)
  * `crates/srx-store/tests/schema_freeze.rs` (`Modify` — `srx_kernel_db_v6_schema_frozen_and_rejects_future_version` and `required` table list)
  * `crates/srx-store/tests/kernel_v16.rs`, `v2_migration.rs`, `mesh_broker_v7.rs`, `quota_pool_v9.rs`, `opencode_v10.rs`, `ptc_checkpoints_v11.rs`, `roam_v12.rs`, `worktree_leases_v13.rs`, `kernel_v14.rs`, `kernel_v15.rs` (`Modify` — update `KERNEL_V16_*` assertions to `KERNEL_V19_*`)
  * `crates/srx-proto/src/version.rs` (`Modify` — add disjoint-opcode unit test for `0x0DF0..=0x0DF6`)
  * `crates/srxd/src/rpc_lanes.rs` (`Modify` — update `moved_commands_map_to_their_lanes`)
  * `crates/srxd/tests/havo_rpc_e2e.rs` (`Create`)
  * `crates/srx-agent/tests/uncertainty_gate.rs` (`Create`)
  * `crates/srx-policy/tests/havo_policy.rs` (`Create`)
  * `crates/srx-wasm/tests/eval_v1_timed.rs` (`Create`)
  * `crates/srx-web/tests/review_web_e2e.rs` (`Modify`)
* **Coverage:**
  * Test `v18 -> v19` migration, `VACUUM INTO ?1` fallback, and all SQLite `CHECK` constraints (`Active`, `Retired`, `uq_checker_retire_approval`, `override_kind`).
  * Test GC pin survival in `gc_havo_cas` and `HavoExtV1` outbox drain with multi-key `ext_jcs` merge.
  * Test `taste_priors` (`'__meta__'`, `accept_count` `2` versus `3`, `reject_count` `1`, conflict reset, `forgotten_ns`, `expected_reset_epoch`, deduplication, `UndoToast` rollback).
  * Test `Worker`/`Agent`/`Plugin` denial on `0x0DF0..=0x0DF6`, `Admin`-only `Quarantined -> Active` / `Retired`, `cas_blake3` rename block, and `inv-havo-1..3` / `inv-9`.
  * Test `EXT_TAG_CAP_EXT_V2` `N-1` through `N-4` downgrade, `Lane::Review` versus `Lane::Control`, and `srx --safe-mode`.
  * Test `EvalV1TimedOutcome`, trap sentinel, flakiness rules, 4-edge checker state table, `FutureCostInputV1::into_badges()`, and `30 s` fallback cap.
  * Test `srx-web` `POST` routes, CSRF, `read_only`, `document_headers()`, and `surface_measured = 0`.

#### 15. `design/attention.md` (`Modify`), `design/README.md` (`Modify`), `adr/0042-attention.md` (`Create`), `adr/0041-schema.md` (`Modify`), `adr/README.md` (`Modify`), `.srx/ste-glossary.toml` (`Modify`), and `design/landscape.md` (`Modify`)
* **Type / Scope:** Documentation, ADR index, and Technical Name registry.
* **Proposed Changes:** Keep `design/attention.md` aligned with merged code. Create `adr/0042-attention.md`. Update `adr/0041-schema.md` ladder with `v19`. Register `HAVO`, `Checkers-First`, `Lane 1`, `Lane 2`, `Web 0 B JS`, and `Track B` in `.srx/ste-glossary.toml`. Mirror them in Section 20 of `design/landscape.md`. Run `cargo xtask docs sync`.

### Verification Plan

* **Compilation, Lint, License, and Layer Gates:**
  * `cargo fmt --all -- --check`
  * `cargo clippy --workspace --all-targets -- -D warnings`
  * `cargo deny check`
  * `cargo xtask arch check --strict` (`44` crates, `0` upward edges, `0` sibling dependencies)
  * `cargo xtask validate --all` (`K-INV-15` unchanged, `SRX_MOBILE_ABI_VERSION = 1`)
  * `cargo xtask docs check && cargo xtask research check && cargo xtask version check && cargo xtask flow agents check`
* **Unit and Integration Tests:**
  * `cargo test -p srx-store --test kernel_v19 --test kernel_v16 --test schema_freeze --test v2_migration`
  * `cargo test -p srxd --test havo_rpc_e2e --test handshake_caps`
  * `cargo test -p srx-agent --test uncertainty_gate`
  * `cargo test -p srx-policy --test havo_policy`
  * `cargo test -p srx-wasm --test eval_v1_timed`
  * `cargo test -p srx-web --test review_web_e2e`
  * `cargo test --workspace`
* **Benchmarks and Cohort Gates:**
  * Run `cargo xtask bench cuj1` unchanged as a regression gate.
  * Require `srxd < 50 MiB` idle RSS; `> 45 MiB` freezes release promotion. Require `< 150 ms` cold start and `0` leaked CoW worktrees after `SIGKILL`.
  * Require `24/24` probes in the `cagebench` benchmark suite, `0` canary leaks, and `<= 2%` benign abort rate.
  * During the `8 h` fault soak, require `>= 10/12` merged DAG tasks. Limit aggregate RAM to `<= 12 GiB` and active compile leases to `<= 2`.
  * Use a paired A/B cohort of at least `500` items over `30` days. Require `0` `P-03` bypasses, `0` probabilistic overrides, `0` `P0/P1` escapes, and `interactive_coverage_ratio >= 0.80`.
  * Pass the cohort when reduction is `>= 15%` for both `human_active_review_ms` and `human_prompt_interrupts`. A band of `10% to < 15%` pauses promotion for investigation. A reduction below `10%` stops taste defaults.

---

<!-- Provenance: Initial structural draft created with EGM. -->
