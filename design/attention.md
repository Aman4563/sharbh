# RFC-H1: Lexicographic HAVO, Lane 0 Checkers-First, and Future-Cost Badges

* **Author:** Sarvex ☠ Jatasra (@sarvex) <sarvex.jatasra@gmail.com>
* **Version:** `0.0.1`
* **Status:** Draft (`v0.3.0+` target; entry-gate prerequisites remain open)
* **Standard:** ASD-STE100 Issue 9

---

## Overview

`RFC-H1` defines the Track A design for **Human Attention per Verified Outcome (`HAVO`)** inside Sharbh. It targets `v0.3.0+` and schema `KERNEL_V19_DDL` (`91` tables) after `RFC-B` (`v17`) and `RFC-C1` (`v18`). Implementation starts after the four entry-gate items in Technical Plan §2 close.

`RFC-H1` delivers three Track A parts with zero new crates and zero upward Cargo edges:

1. **Lexicographic `HAVO` and deterministic `taste_priors`:** Measure active review time, prompt interrupts, and `P0/P1` escapes with zero composite score. Apply silent defaults only for AST-verified `FormatOnly` and `DocsOnly` choices with `>= 3` accepts and `0` rejects. Store repository `reset_epoch` in existing `org_policy_state` (`KERNEL_V8_DDL`).
2. **`Lane 0` `Checkers-First` and `DeliveryMode`:** Keep `Lane 0` pure-Rust AST rules on existing `srx_proto::LocalRuleState` and `CMD_RULE_*` (`0x0DB8..=0x0DBB`). Enforce `Checkers-First` on `Verified` sessions and protected paths without Wasm overhead. Defer `Lane 1` `.wasm` checker lifecycle statistics to `RFC-H1C`.
3. **Unweighted future-cost badges:** Compute `FutureCostBadgesV1` (`reverse_fan_out`, `idle_rss_delta_mib`, and `churn_30d`) once inside the existing `RFC-A` proof worker. Expose it on `ReviewProofGetResp` only when peers negotiate `EXT_CAP_HAVO_V1`.

Round 1 through Round 4 reviews removed premature subsystems from `RFC-H1`. First, `Checkpoint 0C` (self-host bootstrap security) splits into its own RFC/ADR. Second, `Speculative Drafts` defer to `RFC-H1B` after `srx-dream` becomes a supervised daemon. Third, `Lane 1` `.wasm` checker lifecycle (`checker_library_stats`, `0x0DF5..=0x0DF6`) defers to `RFC-H1C` until a production `srx_eval_v1` suite exists. Fourth, `symbol_edit_leases`, `assumption_approvals`, `llm_prefix_pins`, `CohortArm`, and `DiagTopReport` changes stay out of `RFC-H1`. Only `Tier 0` and `Tier 1` sandbox conflict counters remain.

Repository-wide SWOT, STRIDE, TCO, JTBD, FMEA, and GTM analyses appear in [sharbh.md](./sharbh.md), [sovereignty.md](./sovereignty.md), [business.md](./business.md), [gtm.md](./gtm.md), and [architecture.md](./architecture.md). `RFC-H1` specifies only changes to architecture, contracts, risks, and a Detailed Implementation Plan at the end.

### Key Terms and Acronyms

| Term | Definition |
| :--- | :--- |
| `HAVO` | Human Attention per Verified Outcome. Lexicographic tuple of safety limits (Rank 1) before attention costs (Rank 2). |
| `ADEMark` | Sharbh benchmark harness and budget gates in [bench.rs](../crates/srx-verify/src/bench.rs) (`srxd < 50 MiB` idle RSS). |
| `TrustRank` | Origin trust score (`0..=4`) in [principles/README.md](../principles/README.md): `0` `UntrustedExternal`, `1` `LocalUnverified`, `2` `ToolOutput`, `3` `VerifiedArtifact`, `4` `OperatorSigned`. |
| `Track A` / `Track B` | Sharbh's `44` pure-Rust crates (`Track A`) versus separate compiler and GUI repositories (`Track B`: `shulni`, `prangri`, `mandrh`). |
| `L0`–`L4` | Crate layers in `tools/srx-xtask/src/arch.rs`: `L0` kernel/daemon/policy/store, `L1` VCS/verify/agent/CLI/kit, `L2` index, `L3` telemetry/web, `L4` wasm/onnx. |
| `Lane 0` | Fast pure-Rust AST verification lane (`< 200 ms`, zero Wasm, zero network). |
| `Lane 1` | Sandboxed `.wasm` and semantic-cone verification lane (`30 s` cap; lifecycle statistics deferred to `RFC-H1C`). |
| `IPC Admission Lane` | Concurrency permit pool in [rpc_lanes.rs](../crates/srxd/src/rpc_lanes.rs), such as `Lane::Control`, `Lane::Review`, and `Lane::Serial`. |
| `Tier 0/1` | Merge-queue conflict tiers tracked by `tier01_leaf_conflicts_total` in `crates/srx-vcs/src/refinery.rs`. |
| `Tier 1` tests | Required acceptance test tier (`9` tests) before `ADR-0038` moves from `Proposed` to `Accepted`. |
| `Tier B` | The `6 GiB` local-model memory slot defined by `P-13` in [principles/README.md](../principles/README.md). |
| `ReviewUnit` | Review units with attached proofs in [review.md](./review.md): `AutoVerified`, `StandardReview`, and `WalkthroughRequired`. |
| `Checkers-First` | Requirement to have at least one active deterministic checker that covers the changed scope before a code edit. |
| `srx_eval_v1` | Zero-import linear-memory `.wasm` guest ABI in [eval_v1.rs](../crates/srx-wasm/src/eval_v1.rs) (lifecycle governance deferred to `RFC-H1C`). |
| `TwoHalvesLivenessReceipt` | Receipt of one clean control pass and one planted defect catch in [local_rules.rs](../crates/srx-policy/src/local_rules.rs). |
| `LocalRuleState` | Lifecycle enum for `Lane 0` AST rules defined in `srx-proto` and managed by `CMD_RULE_*` (`0x0DB8..=0x0DBB`). |
| `CapFlags` | Primary `u64` handshake bitmask in [version.rs](../crates/srx-proto/src/version.rs) (`51` of `64` bits used; `13` bits free). |
| `EXT_TAG_CAP_EXT_V2` | Handshake TLV extension tag `0x0009` that negotiates UTF-8 capability strings without primary `CapFlags` bits. |
| `EXT_TAG_TRACE_CTX` | Handshake TLV extension tag `0x0001` that carries distributed trace context across RPC calls. |
| `Web 0 B JS` | Zero-JavaScript server-rendered HTML web surface enforced by `script-src 'none'` in `DOCUMENT_CSP`. |
| `MDM` | Mobile Device Management profile used for enterprise device controls. |
| `srx-kit` | `L1` pure-Rust UI helper crate shared by `srx-tui` and `srx-ui`. |
| `SRX_MOBILE_ABI_VERSION` | Frozen C-ABI version (`1`) exported by `crates/srx-mobile/src/lib.rs` (`8` exported symbols). |
| `SRX-ASSURE-01..03, 05..08` | Preventive assurance controls in [assurance.md](./assurance.md) that block disallowed dependencies inside core crates. |
| `P-01..P-15` | Core Sharbh principles in [principles/README.md](../principles/README.md), including no 3D or cryptocurrency core (`P-06`). |

### Workspace Invariants

* **Zero new crates:** Track A stays at `44` pure-Rust crates (`L0` through `L4`, zero upward Cargo edges).
* **Daemon memory cap:** `srxd` keeps idle RSS below `50 MiB` (`> 45 MiB` freezes release promotion) and cold start below `150 ms`.
* **Frozen audit store:** `srx-audit.db` stays at `user_version = 1` (`7` tables, `14` triggers). Add `HavoExtV1` only in `ext_jcs`.
* **Frozen primary handshake bits:** `RFC-H1` uses zero primary `u64` bits in `CapFlags`.
* **Frozen mobile ABI:** `SRX_MOBILE_ABI_VERSION = 1` stays unchanged with zero new C-ABI exports.
* **Pure-Rust baseline:** Keep `Edition 2024`, Cargo resolver `3`, and `Apache-2.0` (`LICENSE`) with DCO `Signed-off-by:`.

## The Problem

Sharbh tracks calendar `human_wait_ms` inside `compute_receipts`, which mixes idle pauses with active review time. That leaves four concrete gaps:

1. **Scalar metric risk:** One scalar attention number can create an incentive for weak checks (`P-04`) and less thorough approvals (`P-03`). Prompts on reversible choices interrupt developers unnecessarily.
2. **Stale preference capture:** Legacy `taste_diff_events` logs edits but cannot materialize bounded silent defaults or honor `[Forget]` and `reset_epoch`.
3. **All-or-nothing exploration rules:** Without `Scratch` versus `Verified` modes, strict `Checkers-First` gates add friction to early prototypes.
4. **Missing future-cost signals:** Reviewers lack unweighted signals for reverse fan-out, idle RSS change, and `30`-day file churn.

## Goals

* **Lexicographic `HAVO` improvement:** Reduce paired median `human_active_review_ms` and paired mean/median `human_prompt_interrupts` per logical verified `task_id` by `>= 15%`. Hold `0` `P-03` bypasses and `0` probabilistic overrides of deterministic checks. Hold `0` `P0/P1` escapes across a `30`-day / `>= 500`-item cohort soak. Require `interactive_coverage_ratio >= 0.80` on `Cli`, `Tui`, and `Desktop` surfaces.
* **`Lane 0` `Checkers-First`:** Enforce active `Lane 0` AST rules (`LocalRuleState`, `CMD_RULE_*`) on `Verified` sessions and protected paths in `< 200 ms` with zero Wasm.
* **Bounded future-cost badges:** Compute `FutureCostBadgesV1` once inside the existing `RFC-A` proof worker with zero new worker IPC layers.
* **Parallel merge throughput:** Track `tier01_leaf_conflicts_total` from `srx-vcs/src/refinery.rs` for `>= 10` of `12` scheduled DAG tasks merged with zero human rebases.
* **Safe-mode kill switch:** Extend `srx --safe-mode` to disable taste defaults and probabilistic heuristics.

## Non-Goals

* Do not run self-host kernel promotion (`Checkpoint 0C`) inside `RFC-H1`.
* Do not ship `Speculative Drafts` (`speculative_prebuilds`, `SpeculatePlanItem`, `RFC-H1B`) inside `RFC-H1`.
* Do not ship `Lane 1` `.wasm` checker lifecycle statistics (`checker_library_stats`, `0x0DF5..=0x0DF6`, `EXT_CAP_CHECKER_LIB_V1`, `RFC-H1C`) inside `RFC-H1`.
* Do not ship autonomous development and production loops, `DelegatedPolicyEnvelopeV1`, or cross-company agent-to-agent (`A2A`) contracts (`RFC-H2`).
* Do not ship nightly LoRA adapters, code world models, partial-change rankers, or agent evolution (`RFC-H3`).
* Do not ship a primary semantic graph addressed by content or `WASI 0.3` Component Model output (`RFC-H4`).
* Do not add compute markets, cryptocurrency wallets, zero-knowledge settlement, or ambient XR clients (`P-06`).
* Do not add `symbol_edit_leases`, `assumption_approvals`, `llm_prefix_pins`, `CohortArm`, or `havo_event_dedup`.
* Do not add `binary_size_bytes`, `reverts_30d`, composite numeric scores, or new Track A crates.
* Do not add `/taste` or `/checkers` web consoles, `DiagTopReport` changes, or primary `u64` bits in `CapFlags`.

### Deferred Follow-Up RFCs

* **`Checkpoint 0C` bootstrap security RFC/ADR:** Specify an external, immutable launcher from the previous generation outside candidate worktrees. Bind it to `is_review_protected_path` with `ed25519_dalek` DSSE signatures only.
* **`RFC-H1B` (`Speculative Drafts`, after `srx-dream` becomes a supervised daemon):** Gate Cedar `forbid` rules on `context.speculative` across all side-effect actions (`baseline.cedar` ends with `base-permit-safe-defaults`). Declare actions in `crates/srx-policy/schema/srx.cedarschema`, require `deny_network = true`, isolate `CARGO_TARGET_DIR`, and reuse `srx_sys::hardware::RawPowerState`. Add `started_on_ac_power`, `yield_reason`, and `oid_algo` plus `NOT NULL` on `worktree_lease_id`.
* **`RFC-H1C` (`Lane 1` `.wasm` checker lifecycle, after a production `srx_eval_v1` suite exists):** Add `checker_library_stats`, `0x0DF5..=0x0DF6`, and `EXT_CAP_CHECKER_LIB_V1` only when `.wasm` checkers reach `runs >= 20` per `14`-day window. Reuse `LocalRuleState` and existing `approval_nonces`/`consumed_receipts` instead of cross-DB `audit_db` lookups. Require a rolling `14`-day window, false-positive deduplication, and unconditional rejection of `Retired` digests for all actors. Define blast-radius and clear rules for `Quarantined` `WalkthroughRequired` overrides. Use deterministic fuel caps and outer worker-process timeouts (no Wasmtime epoch-ticker thread).
* **`AdemarkSample::binary_size_bytes` and `reverts_30d`:** Extend `crates/srx-verify/src/bench.rs` and VCS revert data before new badges enter `FutureCostBadgesV1`.
* **`RFC-H2` (`v0.3.0+`):** Human-signed `DelegatedPolicyEnvelopeV1` and ratification workflows for development/production loops and cross-company `A2A` contracts.
* **`RFC-H3` (`v0.4.0+`, `>= 64 GiB` GPU):** Remote nightly LoRA adapters, code world models, partial-change rankers, and agent evolution that does not widen policy.
* **`RFC-H4` (`shulni/design/`, after `G10`):** Primary semantic graph addressed by content, `.sn` artifacts with proofs, and `WASI 0.3` Component Model output.
* **Excluded concepts:** Compute markets, zero-knowledge settlement, and ambient XR clients stay outside Sharbh core (`P-06` in [principles/README.md](../principles/README.md) and [sharbh.md](./sharbh.md)).

## Open Questions

None. `RFC-H1` resolves all architectural choices. Deferred work appears in [Deferred Follow-Up RFCs](#deferred-follow-up-rfcs).

## Critical User Journeys (CUJs)

### H1-CUJ-1: Reversibility-First Prompt Gate and Taste Provenance

* **Given:** A clean repository on `KERNEL_V19_DDL` with `EXT_CAP_HAVO_V1` active and `sessions.tainted == 0`.
* **When:** The agent encounters one AST-verified `FormatOnly` choice (`>= 3` accepts, `0` rejects, not forgotten) and six `HardToReverse` choices.
* **Then:** `srxd` applies the `FormatOnly` default silently in `< 1 ms`, shows `UndoToast`, and batches the `HardToReverse` items (at most `5` per prompt batch). `srx taste show` lists active priors. `srx taste reset` clears counts and increments `org_policy_state.policy_epoch`. `srx --safe-mode` disables taste defaults.

### H1-CUJ-2: Scratch Delivery and Verified `Lane 0` `Checkers-First`

* **Given:** A developer switches between `Scratch` and `Verified` delivery modes in `Build` mode (`Explore` and `Plan` stay read-only).
* **When:** The developer applies edits across protected and non-protected paths.
* **Then:** `Scratch` enforces `Checkers-First` only on `is_review_protected_path` files (and permanently ratchets to `Verified` on contact). `Verified` enforces `Checkers-First` on protected paths and `Bugfix`/`Regression` tasks. `Lane 0` finishes in `< 200 ms` with zero Wasm and returns `VerifyError::CheckersFirstMissing` on uncovered scopes.

### H1-CUJ-3: Unweighted Future-Cost Badges on `srx review` and `Web 0 B JS`

* **Given:** An `RFC-A` proof bundle carries `FutureCostBadgesV1` computed once during proof creation.
* **When:** A reviewer opens `srx review` or `GET /review/<id>`.
* **Then:** Both surfaces show `reverse_fan_out`, `idle_rss_delta_mib`, and `churn_30d` (or `Partial code index` when `GraphCompleteness != Exact`). On `Web 0 B JS`, `POST /review/<id>/decide` reports `HavoSurface::WebZeroJs` so `srxd` sets `surface_measured = 0` and omits focus medians.

## Technical Plan (Architecture)

### 1. Runtime Topology and `L0`–`L4` Layer Isolation

Diagram arrows show runtime IPC only, not Cargo dependencies. `L0` `srxd` stays free of upward edges to `L1`–`L4` and sibling repositories (`shulni`, `prangri`, `mandrh`).

```mermaid
flowchart LR
    CLI["srx / srx-kit / srx-web (L1/L3)"] -->|"0x0DF0, 0x0DF2 (Lane::Review)"| DAEMON["srxd (L0)"]
    CLI -->|"0x0DF1, 0x0DF3, 0x0DF4 (Lane::Serial)"| DAEMON
    PROOF["RFC-A Proof Worker (L1)"] -->|"batches files_churn_30d + SCIP"| BADGES["FutureCostBadgesV1 (RFC-A Bundle)"]
    BADGES -->|"EXT_CAP_HAVO_V1 optional field"| CLI
    DAEMON --> POLICY["srx-policy (L0 Cedar + JSON guard)"]
    DAEMON --> KDB["srx-kernel.db v19 (91 tables)"]
    DAEMON --> ADB["srx-audit.db v1 (frozen, HavoExtV1)"]
    DAEMON --> TEL["srx-telemetry (L3 scrub.rs server stamp)"]
    VERIFY["srx-verify (L1 Lane 0)"] -->|"LocalRuleState AST checks"| DAEMON
```

### 2. Entry Gate Prerequisites (4 Open Items)

Verified live baseline on commit `04190dc2e` (`264278124` on `origin/main`):

* Review and schema: `crates/srx-verify/src/review_proof.rs` (`563` LOC), `crates/srxd/src/review.rs` (`1_338` LOC, `0x0DD9..=0x0DDB`, `0x0DDD`), `crates/srxd/src/rpc_lanes.rs` (`0x0DDB => Lane::Control`, `0x0DDA => Lane::Serial`), `KERNEL_V16_DDL` (`85` tables per [adr/0041-schema.md](../adr/0041-schema.md)), and `srx-kernel.db::audit_outbox`.
* Policy, index, and telemetry: `crates/srx-policy/src/local_rules.rs` (`TwoHalvesLivenessReceipt`), `srx_proto::LocalRuleState`, `CMD_RULE_*` (`0x0DB8..=0x0DBB`), `crates/srx-index/src/scip.rs` (`ReverseQueryLimits`, `query_reverse_protected_reachability_in_graph`, `map_index_completeness_to_proto`), `format_taste_markdown_entry` (`crates/srx-store/src/kernel_db.rs:92-132`), and `crates/srx-telemetry/src/scrub.rs` (`stamp_policy_applied`).
* Surfaces and CLI: `crates/srx-web/src/review.rs` (`328` LOC), `crates/srx-web/src/server.rs`, `crates/srx-web/src/daemon.rs`, `crates/srx-web/src/csp.rs` (`DOCUMENT_CSP`), `crates/srx-web/src/security.rs:168` (`document_headers()`), `crates/srx/src/main.rs` (`Cli::safe_mode`), `crates/srx/src/review.rs`, and `crates/srx/src/diag.rs`.

Close these four items before `RFC-H1` Phase 1A starts:

1. **Publish baseline receipts:** Run `cargo xtask bench cuj1 --out .srx/bench/cuj1-baseline.json --json`. Confirm `srxd < 50 MiB` idle RSS, `< 150 ms` cold start, and `0` leaked CoW worktrees after `SIGKILL`. Run `cargo xtask bench cagebench --require-cagebench` (`tools/srx-xtask/src/bench.rs:466`, unmounted `Tantrh/cagebench` `v0.0.3+` binary or signed receipt, `24/24` probes, `0` canary leaks, `<= 2%` benign abort rate).
2. **Promote `ADR-0038`:** Move [adr/0038-frontier.md](../adr/0038-frontier.md) from `Proposed` to `Accepted` after all `9` `Tier 1` tests pass. Run `cargo test -p srx-store --test kernel_v14`, `cargo test -p srxd --test handshake_caps`, and the `srx-verify` frontier suite.
3. **Merge `RFC-B` (`KERNEL_V17_DDL`):** Land [contracts.md](./contracts.md) (`0x0DE5..=0x0DEA`, `87` tables).
4. **Merge `RFC-C1` (`KERNEL_V18_DDL`):** Land [repro.md](./repro.md) (`0x0DBC..=0x0DBF`, `88` tables).

### 3. Wire Contract (`crates/srx-proto/src/version.rs` and `crates/srxd/src/rpc_lanes.rs`)

`RFC-H1` uses zero primary `u64` bits in `CapFlags` (`51` of `64` bits are in use; `13` bits stay free). Peers negotiate one UTF-8 constant inside `EXT_TAG_CAP_EXT_V2 = 0x0009` in `crates/srxd/src/server.rs`:

* `EXT_CAP_HAVO_V1 = "havo_v1"` — gates `0x0DF0..=0x0DF4` and optional `ReviewProofGetResp::future_cost`.

`RFC-H1` allocates `5` opcodes in the unallocated opcode range `HAVO_RANGE_START` (`0x0DF0`) through `HAVO_RANGE_END` (`0x0DF4`). `0x0DF5..=0x0DFF` (`11` slots) stay unallocated (`0x0DF5..=0x0DF6` noted for `RFC-H1C`). `DREAM_START` (`0x0BE0..=0x0BFF`) stays unallocated for `srx-dream`. Reads run on `Lane::Review` (`2` permits); writes run on `Lane::Serial` (`1` permit). Add explicit match arms for `Lane::Review` before the wildcard fallback in `rpc_lanes.rs`.

| Opcode | Constant | Admission Lane | Allowed `SocketPlane` | Purpose |
| :--- | :--- | :--- | :--- | :--- |
| `0x0DF0` | `CMD_HAVO_SUMMARY_GET` | `Lane::Review` | `Client \| Admin` | Read lexicographic `HAVO` summary metrics. |
| `0x0DF1` | `CMD_HAVO_SAMPLE_REPORT` | `Lane::Serial` | `Client \| Admin` (`Admin` for escape backfill) | Insert immutable `HAVO` event or `p0_p1_escape = 1`. |
| `0x0DF2` | `CMD_TASTE_PRIOR_LIST` | `Lane::Review` | `Client \| Admin` | List `taste_priors` plus `org_policy_state` `reset_epoch`. |
| `0x0DF3` | `CMD_TASTE_EVENT_RECORD` | `Lane::Serial` | `Client \| Admin` | Record deduplicated `Accept`, `Reject`, or `UndoToast` event. |
| `0x0DF4` | `CMD_TASTE_PRIOR_MUTATE` | `Lane::Serial` | `Client \| Admin` | Run `PinRule`, `Forget`, or `ResetAll` mutation. |

All five opcodes deny `SocketPlane::Worker`. Read-only `TvKiosk`, `KioskViewer`, and `Observer` peers are denied on mutations (`inv-havo-2`). Remote App Store and Mobile Device Management (`MDM`) clients keep zero access to `0x0DF0..=0x0DF4`.

Data Transfer Objects (`DTOs`) live in `crates/srx-proto/src/havo.rs` (`#![cfg_attr(not(feature = "std"), no_std)]` with `alloc`) and use `#[serde(deny_unknown_fields)]`:

* **Enums:**
  * `HavoSurface { Cli, Tui, Desktop, WebZeroJs }`
  * `Reversibility { Reversible, HardToReverse }`
  * `TasteEventKind { Accept, Reject, UndoToast }`
  * `TasteMutateAction { PinRule, Forget, ResetAll }`
  * `OverrideKind { None, AcceptRisk, BreakGlass, Unfreeze }`
* **Bounds constants:** `MAX_TASTE_LIST = 256`, `MAX_TASTE_KEY_BYTES = 128`, `MAX_TASTE_VALUE_BYTES = 128`, `MAX_HAVO_SUMMARY_ROWS = 50_000`.

| Struct / Pair | Exact Fields (Rust Types) | Notes |
| :--- | :--- | :--- |
| `HavoSummaryReq` / `HavoSummaryResp` | Req: `repo_id: String`, `window_days: u16`. Resp: `median_active_review_ms: Option<u64>`, `mean_interrupts: Option<f64>`, `median_interrupts: Option<u64>`, `interactive_coverage_ratio: f64`, `web_zero_js_count: u64`, `policy_approvals_shown: u64`, `p03_bypasses: u64`, `probabilistic_overrides: u64`, `p0_p1_escapes: u64`. | `None` if zero measured rows; `0.0` coverage if zero non-web rows. `p03_bypasses` and `probabilistic_overrides` read from `srx-audit.db`. |
| `HavoSampleReportReq` / `HavoSampleReportResp` | Req: `source_event_id: [u8; 16]`, `task_id: [u8; 16]`, `change_id: [u8; 16]`, `session_id: [u8; 16]`, `review_id: Option<[u8; 16]>`, `repo_id: String`, `surface: HavoSurface`, `obligation_kind: String`, `tier: ReviewTier`, `active_review_ms: u64`, `human_wait_ms: u64`, `prompt_interrupts: u16`, `policy_approvals_shown: u16`, `assumptions_overridden: u16`, `override_kind: OverrideKind`, `cost_micro_usd: u64`, `verified_outcome_digest: Option<[u8; 32]>`, `escape_incident_id: Option<String>`. Resp: `deduped: bool`, `p0_p1_escape: bool`. | Rejects `escape_incident_id` when `SocketPlane != Admin`; `escape_incident_id: Some(_)` sets `p0_p1_escape = 1`. When `review_id` is `Some(_)`, `srxd` derives `tier` from `review_unit_proofs`. |
| `TastePriorListReq` / `TastePriorListResp` | Req: `repo_root_hash: [u8; 32]`, `include_forgotten: bool`, `limit: u16`. Resp: `reset_epoch: u64`, `items: Vec<TastePriorV1>`. `TastePriorV1`: `decision_key: String`, `default_value: String`, `reversibility: Reversibility`, `accept_count: u64`, `reject_count: u64`, `pinned_rule_id: Option<String>`, `forgotten_ns: Option<i64>`, `reset_epoch: u64`, `updated_ns: i64`. | Caps `limit <= MAX_TASTE_LIST`. Reads `reset_epoch` from `org_policy_state` (`0` if absent). |
| `TasteEventRecordReq` / `TasteEventRecordResp` | Req: `repo_root_hash: [u8; 32]`, `source_event_id: [u8; 16]`, `session_id: [u8; 16]`, `decision_key: String`, `default_value: String`, `reversibility: Reversibility`, `kind: TasteEventKind`, `expected_reset_epoch: u64`. Resp: `deduped: bool`, `accept_count: u64`, `reject_count: u64`, `reset_epoch: u64`. | Fails closed if `expected_reset_epoch != current` or `sessions.tainted != 0`. Scans `default_value` with `LinearSecretMatcher`. |
| `TastePriorMutateReq` / `TastePriorMutateResp` | Req: `repo_root_hash: [u8; 32]`, `decision_key: Option<String>`, `pinned_rule_id: Option<String>`, `action: TasteMutateAction`, `expected_reset_epoch: u64`. Resp: `reset_epoch: u64`, `audit_event_id: [u8; 16]`. | `Forget` and `ResetAll` stay exempt from `sessions.tainted == 0`. `PinRule` derives `session_id` server-side from the authenticated review context. |
| `FutureCostBadgesV1` | `reverse_fan_out: u32`, `reverse_truncated: bool`, `graph_completeness: GraphCompleteness`, `idle_rss_delta_mib: Option<i64>`, `churn_30d: Option<u32>`. | Reuses `srx_proto::GraphCompleteness`. Attached optionally on `ReviewProofGetResp` only when `EXT_CAP_HAVO_V1` is negotiated. |

### 4. Storage Contract (`KERNEL_V19_DDL` in `crates/srx-store/src/ddl.rs`)

Baseline before `RFC-H1`: `KERNEL_V16_USER_VERSION = 16` (`85` `STRICT` tables), `RFC-B` `v17` (`87` tables), and `RFC-C1` `v18` (`88` tables). `RFC-H1` advances `KERNEL_SCHEMA_VERSION` to `KERNEL_V19_USER_VERSION = 19` (`KERNEL_V19_TABLE_COUNT = 91`: `+3` new `STRICT` tables) plus one trigger on existing `org_policy_state` (`KERNEL_V8_DDL`). Keep `taste_diff_events` untouched and read-only. All `*_ns` timestamps store positive nanoseconds since the Unix epoch. All `u64` columns enforce `<= i64::MAX` (matching `checked_i64` in `crates/srx-store/src/audit_db.rs:198`).

```sql
CREATE TABLE havo_attention_rollups (
    source_event_id BLOB PRIMARY KEY CHECK (length(source_event_id) = 16),
    task_id BLOB NOT NULL CHECK (length(task_id) = 16),
    change_id BLOB NOT NULL CHECK (length(change_id) = 16),
    session_id BLOB NOT NULL CHECK (length(session_id) = 16),
    review_id BLOB NULL CHECK (review_id IS NULL OR length(review_id) = 16),
    repo_id TEXT NOT NULL CHECK (length(repo_id) > 0 AND length(repo_id) <= 256),
    surface TEXT NOT NULL CHECK (surface IN ('Cli','Tui','Desktop','WebZeroJs')),
    surface_measured INTEGER NOT NULL CHECK (surface_measured IN (0, 1)),
    obligation_kind TEXT NOT NULL CHECK (length(obligation_kind) > 0 AND length(obligation_kind) <= 64),
    tier TEXT NOT NULL CHECK (tier IN ('AutoVerified','StandardReview','WalkthroughRequired')),
    active_review_ms INTEGER NOT NULL CHECK (active_review_ms >= 0 AND active_review_ms <= 86400000),
    human_wait_ms INTEGER NOT NULL CHECK (human_wait_ms >= 0),
    prompt_interrupts INTEGER NOT NULL CHECK (prompt_interrupts >= 0 AND prompt_interrupts <= 100),
    policy_approvals_shown INTEGER NOT NULL CHECK (policy_approvals_shown >= 0 AND policy_approvals_shown <= 100),
    assumptions_overridden INTEGER NOT NULL CHECK (assumptions_overridden >= 0 AND assumptions_overridden <= 100),
    override_kind TEXT NOT NULL CHECK (override_kind IN ('None','AcceptRisk','BreakGlass','Unfreeze')),
    cost_micro_usd INTEGER NOT NULL CHECK (cost_micro_usd >= 0),
    verified_outcome_digest BLOB NULL CHECK (verified_outcome_digest IS NULL OR length(verified_outcome_digest) = 32),
    p0_p1_escape INTEGER NOT NULL DEFAULT 0 CHECK (p0_p1_escape IN (0, 1)),
    escape_incident_id TEXT NULL CHECK (escape_incident_id IS NULL OR (length(escape_incident_id) > 0 AND length(escape_incident_id) <= 128)),
    created_ns INTEGER NOT NULL CHECK (created_ns > 0),
    CHECK (p0_p1_escape = 0 OR escape_incident_id IS NOT NULL)
) STRICT;
CREATE INDEX idx_havo_rollups_repo_time ON havo_attention_rollups (repo_id, created_ns);
CREATE INDEX idx_havo_rollups_task_change ON havo_attention_rollups (task_id, change_id);
CREATE INDEX idx_havo_rollups_review ON havo_attention_rollups (review_id) WHERE review_id IS NOT NULL;

CREATE TABLE taste_priors (
    repo_root_hash BLOB NOT NULL CHECK (length(repo_root_hash) = 32),
    decision_key TEXT NOT NULL CHECK (length(decision_key) > 0 AND length(decision_key) <= 128),
    default_value TEXT NOT NULL CHECK (length(default_value) > 0 AND length(default_value) <= 128),
    reversibility TEXT NOT NULL CHECK (reversibility IN ('Reversible','HardToReverse')),
    accept_count INTEGER NOT NULL DEFAULT 0 CHECK (accept_count >= 0),
    reject_count INTEGER NOT NULL DEFAULT 0 CHECK (reject_count >= 0),
    pinned_rule_id TEXT NULL CHECK (pinned_rule_id IS NULL OR length(pinned_rule_id) <= 128),
    forgotten_ns INTEGER NULL,
    reset_epoch INTEGER NOT NULL DEFAULT 0 CHECK (reset_epoch >= 0),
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

CREATE TRIGGER trg_org_policy_state_taste_monotonic
BEFORE UPDATE ON org_policy_state
WHEN OLD.org_scope LIKE 'taste:%'
 AND NEW.policy_epoch < OLD.policy_epoch
BEGIN
    SELECT RAISE(ABORT, 'srx-kernel.db org_policy_state taste reset_epoch is monotonic');
END;
```

* **Retention and replay bound:** Routine queries scan a `90`-day window. `prune_taste_event_dedup` removes `taste_event_dedup` rows older than `90` days (bounds replay protection to `90` days inside the current `reset_epoch`).
* **`HavoExtV1` schema and `audit_outbox` custody:** Keep `srx-audit.db` frozen at `user_version = 1`. Add `HAVO_EXT_JCS_KEY = "srx_havo_v1"`, `HAVO_EXT_SCHEMA_VER = 1`, `HavoExtKind { TasteEvent, TasteMutate, HavoEscape }`, and `HavoExtV1` (`#[serde(deny_unknown_fields)]`) inside `crates/srx-kernel/src/audit.rs`. Wrap `audit_outbox` `payload_jcs` as `{"srx_havo_v1": { ... }}`. Validate required and forbidden fields per `HavoExtKind`:

| `HavoExtKind` | Required Fields | Forbidden Fields |
| :--- | :--- | :--- |
| `TasteEvent` | `schema_ver`, `kind`, `decision_key`, `reset_epoch` | `escape_incident_id` |
| `TasteMutate` | `schema_ver`, `kind`, `reset_epoch` (`decision_key` required except `ResetAll`) | `escape_incident_id` |
| `HavoEscape` | `schema_ver`, `kind`, `escape_incident_id` | `decision_key`, `reset_epoch` |

* **Outbox drain:** Drain `audit_outbox` in global `outbox_seq` FIFO order through `AuditStore::append_idempotent` into `srx-audit.db::audit_events` only. Do not edit `crates/srx-store/src/outbox.rs` (sequential `audit_outbox` -> `audit_events` drain).
* **Multi-key `ext_jcs` preservation and duplicate-key rejection:** Add `srx-policy.workspace = true` to `crates/srx-store/Cargo.toml` (both `L0`). Extract shared `extract_namespaced_ext_jcs` and `merge_namespaced_ext_jcs` helpers in `crates/srx-kernel/src/audit.rs`. Error on duplicate JSON keys or colliding top-level extension keys (do not silently overwrite). Parse incoming `ext_jcs` and `payload_jcs` with `srx_policy::parse_json_no_duplicate_keys` (`crates/srx-policy/src/lib.rs:76`). Keep `"srx_review_proof_v1"` (`RFC-A`), `"srx_contract_v1"` (`RFC-B`), `"srx_twin_v1"` (`RFC-C1`), and `"srx_havo_v1"` (`RFC-H1`) coexisting without overwrite. Keep `format_verify_receipt_pointer_ext_jcs` capped at `4 KiB`.
* **`KernelStore` methods (`7` total in `crates/srx-store/src/kernel_db.rs`):**
  * `record_havo_event(&self, req: &HavoSampleReportReq, derived_tier: ReviewTier, surface_measured: bool, p0_p1_escape: bool, now_ns: i64) -> Result<bool, KernelError>` (`INSERT OR IGNORE`, returns `deduped`)
  * `query_havo_summary(&self, repo_id: &str, since_ns: i64, max_rows: usize) -> Result<HavoSummaryRows, KernelError>`
  * `list_taste_priors(&self, repo_root_hash: &[u8; 32], include_forgotten: bool, limit: usize) -> Result<Vec<TastePriorV1>, KernelError>`
  * `get_taste_reset_epoch(&self, repo_root_hash: &[u8; 32]) -> Result<u64, KernelError>` (reads `org_policy_state` `'taste:<hex(repo_root_hash)>'`, returns `0` if absent)
  * `record_taste_event_tx(&self, req: &TasteEventRecordReq, now_ns: i64) -> Result<TasteEventRecordResp, KernelError>`
  * `mutate_taste_prior_tx(&self, req: &TastePriorMutateReq, now_ns: i64) -> Result<TastePriorMutateResp, KernelError>`
  * `prune_taste_event_dedup(&self, cutoff_ns: i64) -> Result<u64, KernelError>`

### 5. Lexicographic `HAVO`, Reversibility-First Gate, and Taste Rules

* **Active review timer (`Cli`, `Tui`, `Desktop`):** Measure `human_active_review_ms` in `srx-kit` (`FocusTimer`) using a `30 s` idle cutoff (`human_wait_ms` keeps calendar time). On `Web 0 B JS`, `POST /review/<id>/decide` sends `surface: HavoSurface::WebZeroJs`, so `srxd` sets `surface_measured = 0` and excludes those rows from focus medians.
* **Immutable event rollups and escape backfill:** `record_havo_event` writes one immutable row per `source_event_id` (`INSERT OR IGNORE`). `query_havo_summary` aggregates per `(task_id, change_id)` at read time (capped at `MAX_HAVO_SUMMARY_ROWS = 50_000`) and separates `surface_measured` from unmeasured counts. Escape backfill requires `Admin` inside `0x0DF1` (`escape_incident_id: Some(_)` sets `p0_p1_escape = 1`), inserts an escape event row with zero duration deltas, calls `record_review_escape_incident` (`crates/srxd/src/review.rs:1086`), and enqueues `HavoExtKind::HavoEscape`. When `review_id` is `Some(_)`, `srxd` derives `tier` from `review_unit_proofs` and rejects mismatches.
* **Lexicographic promotion gate (offline eval harness):** Rank 1 checks safety limits. Require `0` `P-03` bypasses, `0` probabilistic overrides, and `0` `P0/P1` escapes over `30` days (`>= 500` items). Compute `interactive_coverage_ratio = measured_non_web_events / total_non_web_events` across `Cli`, `Tui`, and `Desktop` (`>= 0.80`, separate from `WebZeroJs`; `0.0` if zero non-web rows). Rank 2 compares `Control` and `Treatment` offline inside `crates/srx-verify/src/bench.rs` / `eval_runs`. Use paired median for `human_active_review_ms`. Use paired mean with median check for `human_prompt_interrupts` (stratified task matching or two-sample bootstrap CI). If either metric drops `10%` to `< 15%`, pause promotion. If either metric drops `< 10%`, stop taste defaults.
* **Taint and epoch gate:** `CMD_TASTE_EVENT_RECORD` (`0x0DF3`) accepts `Client | Admin` only. Reading `TrustRank 0` untrusted input flips `sessions.tainted = 1` monotonically for that session (per [assurance.md](./assurance.md)). `0x0DF3` checks `sessions.tainted == 0` through `session_id`, checks repository-level `reset_epoch` in `org_policy_state` (`org_scope = 'taste:<hex(repo_root_hash)>'`), and deduplicates `(repo_root_hash, source_event_id)`. Keys match `"<category>:<normalized_slug>"` in ASCII `[a-z0-9:_-]`. Canonicalize `default_value`. Trim ASCII whitespace and collapse internal spaces. Reject control, invisible, and bidirectional (`BiDi`) characters. Scan with `LinearSecretMatcher` at both `0x0DF3` ingest and `0x0DF4` pin.
* **Reversibility-first prompt gate:** Only AST-verified `FormatOnly` and `DocsOnly` categories (verified through `ast_category_ref` or local AST pass) take the `< 1 ms` `Reversible` path. Private-local refactors stay `HardToReverse` unless a pre-computed `Exact` snapshot has empty `reached_protected_roots` (symbols that touch security-critical roots). `P-03` actions, protected paths, and `srx --safe-mode` always stay `HardToReverse`. Batch non-blocking `HardToReverse` prompts with `ReversibilityPromptBatch` (at most `5` items per batch, wrapping `orchestrator.rs::AskQuestionBatch`).
* **Materialized `taste_priors` rules:** Emit silent defaults only when `accept_count >= 3`, `reject_count == 0`, `forgotten_ns IS NULL`, and `reversibility == Reversible`. Require `Reject` and `UndoToast` to match the stored `default_value` (otherwise return `StaleDefault`). When a different `default_value` receives `Accept`, set `accept_count = 1`, replace `default_value`, and keep `reject_count` unchanged (sticky until explicit `ResetAll`). `[Forget]` sets `forgotten_ns`, blocks `Accept` updates, and stays exempt from `sessions.tainted == 0`. `ResetAll` increments `org_policy_state.policy_epoch`, updates all matching `taste_priors` rows in one `IMMEDIATE` transaction, and stays exempt from `sessions.tainted == 0`. `[Pin as repo rule]` derives `session_id` server-side from the authenticated review context, validates `sessions.tainted == 0`, `O_NOFOLLOW`, and repository-root confinement, and prepares sanitized `.srx/taste.md` before acquiring `Lane::Serial`. It calls `format_taste_markdown_entry(body, TrustRank::ToolOutput, &prompt_input_ranks)` (`crates/srx-store/src/kernel_db.rs:92-132`) with `prompt_input_ranks` read from `session_nodes.trust_rank`.

### 6. `Lane 0` `Checkers-First` and Unweighted Future-Cost Badges

* **`DeliveryMode` and `Checkers-First`:** Store `delivery_mode: DeliveryMode` (`Scratch | Verified`, default `Verified`) inside `srx-agent` session runtime state (set through CLI `--delivery-mode scratch|verified`; zero `sessions` table DDL change). Restarts default fail-closed to `Verified`. Touching any `is_review_protected_path` file (defined in `crates/srx-policy/src/paths.rs`) permanently ratchets `Scratch` to `Verified`. `TaskKind` (`Feature | Refactor | Bugfix | Regression`) comes from the session task descriptor:

| `DeliveryMode` | `is_review_protected_path` | `TaskKind` | `Checkers-First` Required? |
| :--- | :---: | :--- | :---: |
| `Verified` | `true` | any | Yes |
| `Verified` | `false` | `Bugfix` or `Regression` | Yes |
| `Verified` | `false` | `Feature` or `Refactor` | No |
| `Scratch` | `true` | any (ratchets to `Verified`) | Yes |
| `Scratch` | `false` | any | No |

* **`Lane 0` execution:** `Lane 0` stays pure-Rust AST rules under `200 ms` with zero Wasm and reuses `srx_proto::LocalRuleState`, `TwoHalvesLivenessReceipt`, and `CMD_RULE_*` (`0x0DB8..=0x0DBB`). Uncovered scope means any changed path matching no active passing `Lane 0` AST rule (`LocalRuleState::Active`), returning `VerifyError::CheckersFirstMissing { uncovered_paths }`.
* **Future-cost badges (`FutureCostBadgesV1`):** Compute once during review-proof creation inside the existing `L1` `RFC-A` proof worker (never on `GET /review/<id>`). Store alongside `REVIEW_UNIT_PROOF_CAS_OWNER_KIND` (`crates/srx-store/src/kernel_db.rs:283`) with zero new CAS owner kinds and zero `gc_havo_cas` sweep. Reuse `srx-index::scip::query_reverse_protected_reachability_in_graph` (`ReverseQueryLimits` unchanged: `max_depth = 16`, `max_nodes = 4_096`, `timeout_ms = 500`) and batch `GixVcsReader::files_churn_30d(&[&str], 2_000, 500)` (`churn_30d = None` on timeout). Read `VerifyReport::metadata` keys `"srx.bench.idle_rss_mib"`, `"srx.bench.os"`, `"srx.bench.arch"`, and `"srx.bench.profile"` from target-branch and candidate proof bundles. Compute checked `i128` subtraction (`idle_rss_delta_mib: Option<i64>`) only when `(os, arch, profile)` match; otherwise return `None`. Attach `future_cost` on `ReviewProofGetResp` only when peers negotiate `EXT_CAP_HAVO_V1`.

### 7. Six-Surface Parity (Minimal Scope)

| Surface | `RFC-H1` Scope |
| :--- | :--- |
| `Web 0 B JS` | Add badges, `Partial code index`, `[Pin as repo rule]`, and `[Forget]` on `GET /review/<id>` plus `POST /review/taste/pin` and `POST /review/taste/forget`. Reuse the CSRF, `Origin`, `Host`, `read_only`, `303` redirect, HTML-escape, and `document_headers()` (`crates/srx-web/src/security.rs:168`) checks from [review.md](./review.md). Taste reset stays on CLI. |
| `CLI` | Add `srx taste show|reset`, `srx --safe-mode` extension, `--delivery-mode scratch|verified`, and future-cost badges on `srx review`. |
| `TUI` | Render badges, `UndoToast`, and `ReversibilityPromptBatch` using the shared `30 s` `FocusTimer` helper in `srx-kit`. |
| `Desktop` | Render badges, `UndoToast`, and `ReversibilityPromptBatch` using the shared `30 s` `FocusTimer` helper in `srx-kit`. |
| `Mobile` | Read-only badges through existing `ReviewUnit` payload. Zero changes to `SRX_MOBILE_ABI_VERSION = 1`. |
| `TV` | Read-only `HAVO` summary projection only. `inv-havo-2` blocks all mutations. |

## Non-Functional Requirements

* **Security and privacy:** Map `SocketPlane::{Client, Worker, Admin}` to Cedar `context.actorPlane` (`"Client"`, `"Worker"`, `"Admin"`). Add `inv-havo-1` to deny `Agent`, `Worker`, `Plugin`, and `Peer when { !principal.verified || principal.revoked }` on taste writes and escape backfill. Add `inv-havo-2` to deny `TvKiosk`, `KioskViewer`, and `Observer` (matching `inv-review-3`). Add `inv-havo-3` to require `context.actorPlane == "Admin"` for `BackfillHavoEscape` and forbid `HardToReverse` auto-apply. Scrub `default_value` with `LinearSecretMatcher` at `0x0DF3` ingest and `0x0DF4` pin. Keep `Forget` and `ResetAll` exempt from `sessions.tainted == 0`.
* **Performance and bounds:** Keep `Lane 0` under `200 ms` with zero Wasm. Keep `taste_priors` lookup under `1 ms` (`O(1)`). Keep `srxd` idle RSS under `50 MiB` (`> 45 MiB` freezes release promotion) and `query_havo_summary` capped at `MAX_HAVO_SUMMARY_ROWS = 50_000`.
* **Migration and rollback:** Use current `try_cow_clone_pre_ddl_backup` and `VACUUM INTO ?1` fallback (`crates/srx-store/src/kernel_db.rs:710-720`). Keep `.pre-v19.bak` at mode `0600` with `sync_all()` for `>= 24 h`. Leave backup code unchanged. Keep `srx --safe-mode` as the runtime kill switch if paired reduction in either metric falls below `10%`.
* **Observability:** Emit five exact keys (`srx.havo.active_review_ms`, `srx.havo.prompt_interrupts`, `srx.havo.policy_approvals_shown`, `srx.havo.assumptions_overridden`, `srx.havo.verified_outcomes_merged`, count of verified review outcomes merged) through `AdeSpanEvent.attrs` with `EXT_TAG_TRACE_CTX` and OTLP `intValue` strings. Stamp them server-side in `crates/srx-telemetry/src/scrub.rs` after the `"srx."` drop loop (matching `stamp_policy_applied` at `scrub.rs:51, 99`). Leave `srx-telemetry::ring::DiagTopReport` and `DiagBundleV1` unchanged.

## Alternatives Considered

### Alternative A: Single 18-Capability RFC

* **Pros:** One review covers all Vyuha items.
* **Cons:** Can exhaust `CapFlags` (`13` bits left) and opcodes. Couples Track A work to `>= 64 GiB` GPUs and `shulni`.
* **Decision:** Reject. Ship `RFC-H1` and defer `Checkpoint 0C`, `RFC-H1B`, `RFC-H1C`, `RFC-H2`, `RFC-H3`, and `RFC-H4`.

### Alternative B: Self-Host Kernel Promotion Inside `RFC-H1`

* **Pros:** Tests self-hosting earlier.
* **Cons:** Editing `crates/srx-verify` during self-host verification breaks `P-04` and requires a trusted external bootstrap binary.
* **Decision:** Reject. Move to `Checkpoint 0C`.

### Alternative C: Scalar `HAVO` Metric and Prompts on All Choices

* **Pros:** One metric and no `taste_priors` table.
* **Cons:** Can create an incentive for weak checks (`P-04`). Prompts on reversible choices interrupt developers unnecessarily.
* **Decision:** Reject. Keep lexicographic `HAVO` and reversibility-first prompting.

### Alternative D: Immediate `Lane 1` `.wasm` Checker Lifecycle (`checker_library_stats`)

* **Pros:** Tracks `.wasm` quarantine rates from day one.
* **Cons:** Zero production `srx_eval_v1` checkers exist yet. Adds `0x0DF5..=0x0DF6`, `EXT_CAP_CHECKER_LIB_V1`, cross-DB approval lookup, and `14`-day bucket blobs before proven need.
* **Decision:** Reject. Defer to `RFC-H1C` after a real `.wasm` checker suite runs.

### Alternative E: Shared Disk or `mmap` KV Caches on `16 GiB` Laptops

* **Pros:** Lowers repeated prompt latency.
* **Cons:** Breaks `StickyCredentialPool` isolation, exceeds the `6 GiB` `Tier B` slot in `P-13`, increases NVMe I/O, and can leak untrusted `TrustRank 0` data across sandboxes.
* **Decision:** Reject.

### Alternative F: Optimistic Concurrency Control (`OCC`) Across `srx-index`

* **Pros:** Finer parallel locking in theory.
* **Cons:** `srx-index::scip` returns `Partial` on macros and blanket trait implementations. Adds retries without safety proof.
* **Decision:** Reject. Keep `Tier 0` and `Tier 1` conflict counters.

### Alternative G: `CohortArm` and `DiagTopReport` Changes in `L0`

* **Pros:** Exposes A/B arms and counters inside daemon RPCs.
* **Cons:** Leaves rollout dead weight in permanent `no_std` DTOs and DDL. `DiagTopReport` (`L3`, `deny_unknown_fields`) creates illegal upward edges and breaks `N-1..=N-4` clients.
* **Decision:** Reject. Compute cohorts offline in the eval harness and keep `DiagTopReport` frozen.

### Alternative H: `'__meta__'` Sentinel Row in `taste_priors`

* **Pros:** Avoids reading another table.
* **Cons:** Forces fake `NOT NULL CHECK` values and special-case filtering in every reader.
* **Decision:** Reject. Reuse `org_policy_state` (`KERNEL_V8_DDL`) under `org_scope = 'taste:<hex(repo_root_hash)>'`.

### Alternative I: Weighted Future-Cost Score Gate

* **Pros:** One number to gate merges.
* **Cons:** Re-introduces composite score gates, hides unit mismatches (`ms`, `MiB`, commits), and can cause developers to split commits to lower the score.
* **Decision:** Reject. Show unweighted `FutureCostBadgesV1` only.

### Alternative J: Put New `RFC-H1` Read RPCs on `Lane::Control` or Add `Lane::Havo`

* **Pros:** Isolates reads from `Lane::Review`.
* **Cons:** `crates/srxd/src/rpc_lanes.rs` already maps `15` commands onto `Lane::Control` (`CONTROL_LANE_PERMITS = 4`). A `20th` lane (`Lane::Havo`) before contention data is premature.
* **Decision:** Reject. Use `Lane::Review` for reads and `Lane::Serial` for writes.

## Risks & Limits

| Risk | Trigger | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| `0x0DF1` backfill skips `SystemicFaultStreak` | Escape recorded only in `havo_attention_rollups` | `AutoVerified` remains enabled instead of failing closed | Call `record_review_escape_incident` inside `0x0DF1` when `escape_incident_id` is `Some(_)`. |
| Unwanted silent defaults | Taste prior drifts after change | Unwanted formatting edits | Restrict silent defaults to `FormatOnly`/`DocsOnly`, keep `reject_count` sticky until `ResetAll`, keep `UndoToast`, and check `srx --safe-mode`. |
| Secret pasted into `default_value` | Sensitive text passed to `0x0DF3` or `0x0DF4` | Secret stored in `taste_priors` or `.srx/taste.md` | Scan with `LinearSecretMatcher` and reject `BiDi`/control characters at both `0x0DF3` ingest and `0x0DF4` pin. |
| Incomplete `SCIP` graph | Macro or blanket trait implementation | Under-counted `reverse_fan_out` | Store `reverse_truncated` and `graph_completeness`; render `Partial code index`. |
| `Web 0 B JS` focus gap | `script-src 'none'` blocks idle-cutoff timers | Bias in median focus rollups | Set `surface_measured = 0` server-side on `HavoSurface::WebZeroJs`. Gate `interactive_coverage_ratio >= 0.80` on `Cli`, `Tui`, and `Desktop`. |
| `Lane::Review` contention | Frequent `HAVO` reads share `2` permits | Slower review UI loads | Bound `MAX_*` page sizes and add `(repo_id, created_ns)` and `(review_id)` indexes. |
| `Lane::Serial` head-of-line blocking | File I/O inside `0x0DF4` lock | Stalls unrelated daemon writes | Sanitize and prepare `.srx/taste.md` before acquiring `Lane::Serial`. |
| Migration rollback | Disk full or crash during `v18 -> v19` | Corrupt or unreadable kernel database | Keep `.pre-v19.bak` through CoW clone or `VACUUM INTO ?1` (`0600`, `sync_all()`, `>= 24 h`). |

## Research Evidence Base

*Relation labels:* `adopt` = use the published mechanism directly; `threat` = mitigate the documented failure mode; `validate` = align design thresholds with published empirical evidence.

| Paper | Relation | Domain | Application in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Micro-kernel isolation keeps `L0` `srxd` under `50 MiB` idle RSS with lazy workers. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` deny-wins policy governs taste writes, escape backfill, and peer permissions. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` separates trusted control flow from `TrustRank 0` inputs. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Risks of metric manipulation require strict Rank 1 safety limits before Rank 2 optimization. |
| [`2512.15374v3`](https://arxiv.org/abs/2512.15374v3) | `validate` | [memory](../research/memory.md) | `SCOPE` guides zero-gradient AST rule capture and deterministic taste priors. |

### Baseline References

* Ecosystem roadmap: [vyuha.md](./vyuha.md).
* Source anchors: [ddl.rs](../crates/srx-store/src/ddl.rs), [kernel_db.rs](../crates/srx-store/src/kernel_db.rs), [audit_db.rs](../crates/srx-store/src/audit_db.rs), [audit.rs](../crates/srx-kernel/src/audit.rs), [version.rs](../crates/srx-proto/src/version.rs), [rpc_lanes.rs](../crates/srxd/src/rpc_lanes.rs), [paths.rs](../crates/srx-policy/src/paths.rs), [local_rules.rs](../crates/srx-policy/src/local_rules.rs), [srx.cedarschema](../crates/srx-policy/schema/srx.cedarschema), [scip.rs](../crates/srx-index/src/scip.rs), [bench.rs](../crates/srx-verify/src/bench.rs), [dsse.rs](../crates/srx-verify/src/dsse.rs), [replay_tape.rs](../crates/srx-verify/src/replay_tape.rs), [eval_v1.rs](../crates/srx-wasm/src/eval_v1.rs), [ring.rs](../crates/srx-telemetry/src/ring.rs), and [server.rs](../crates/srx-web/src/server.rs).

## Detailed Implementation Plan

All changes stay inside the `44` Track A crates with zero upward Cargo edges and zero sibling repository dependencies (`shulni`, `prangri`, `mandrh`). Crate layers match `tools/srx-xtask/src/arch.rs`.

### Phase 0 — Entry Gate (Must Close Before Phase 1A)

#### 1. `adr/0038-frontier.md` (`Modify`), `adr/README.md` (`Modify`), and `features/ledger.yaml` (`Modify`)

* **Proposed Changes:** Run `cargo xtask bench cuj1 --out .srx/bench/cuj1-baseline.json --json`. Run `cargo xtask bench cagebench --require-cagebench`. Record resulting receipt hashes in `adr/0038-frontier.md`. Promote `ADR-0038` to `Accepted` after all `9` `Tier 1` tests pass. Update `adr/README.md`. In `features/ledger.yaml`, update matching `RFC-H1` `items[]` fields (`status`, `sharbh_spec`, `summary`, `decision_note`).

#### 2. Predecessor RFCs (`External Prerequisite`)

* **Proposed Changes:** Merge `RFC-B` ([contracts.md](./contracts.md), `KERNEL_V17_DDL` = `87`) and `RFC-C1` ([repro.md](./repro.md), `KERNEL_V18_DDL` = `88`) onto `main`. Rebase `RFC-H1` onto `v18`.

### Phase 1A — `L0` and `L1` Core Contracts

#### 3. `crates/srx-proto/src/havo.rs` (`Create`), `crates/srx-proto/src/review.rs` (`Modify`), `crates/srx-proto/src/version.rs` (`Modify`), and `crates/srx-proto/src/lib.rs` (`Modify`)

* **Proposed Changes:** In `havo.rs`, add Section 3 DTOs (without `CohortArm` or `FutureCostInputV1`), enums, `MAX_*` constants, and `TastePriorListResp` (`#![cfg_attr(not(feature = "std"), no_std)]` with `alloc`). In `review.rs`, add `#[serde(default, skip_serializing_if = "Option::is_none")] pub future_cost: Option<FutureCostBadgesV1>` on `ReviewProofGetResp` (leave `DismissedFeedbackRecord` unchanged). In `version.rs`, add `EXT_CAP_HAVO_V1` and `HAVO_RANGE_START..=HAVO_RANGE_END` (`0x0DF0..=0x0DF4`). Add a comment in `version.rs` noting `0x0BE0..=0x0BFF` stays reserved for `srx-dream`. Re-export `havo` in `lib.rs`.

#### 4. `crates/srx-kernel/src/audit.rs` (`Modify`)

* **Proposed Changes:** `L0` typed audit extension (re-exported via `pub use audit::*;`). Extract shared `extract_namespaced_ext_jcs` and `merge_namespaced_ext_jcs` helpers that reject duplicate JSON keys and colliding extension keys. Define `HAVO_EXT_JCS_KEY`, `HAVO_EXT_SCHEMA_VER`, `HavoExtV1`, `HavoExtKind::{TasteEvent, TasteMutate, HavoEscape}`, and `HavoExtV1::validate()`.

#### 5. `crates/srx-policy/schema/srx.cedarschema` (`Modify`), `crates/srx-policy/policies/baseline.cedar` (`Modify`), `crates/srx-policy/src/engine.rs` (`Modify`), and `crates/srx-policy/src/lib.rs` (`Modify`)

* **Proposed Changes:** In `srx.cedarschema`, add `4` `SecurityContext` fields (`actorPlane: String`, `sessionTainted: Bool`, `isReadonlyPeer: Bool`, `decisionReversibility: String`) and `6` `Srx::Action` entries (`ReadHavoSummary`, `ReportHavoSample`, `BackfillHavoEscape`, `ListTastePriors`, `RecordTasteEvent`, `MutateTastePrior`) under `ValidationMode::Strict`. Default existing callers in `engine.rs` to `""`, `false`, `false`, and `"HardToReverse"`. In `baseline.cedar`, add `inv-havo-1..3` and append the four write actions to `inv-9-plan-explore-readonly`. Add `HavoPolicyContext` and `CedarPolicyEngine::evaluate_with_havo_attrs(...)` in `engine.rs`. Re-export `HavoPolicyContext` in `lib.rs`. Leave `LocalRuleState` unchanged in `srx-proto` and `local_rules.rs` unchanged.

#### 6. `crates/srx-store/Cargo.toml` (`Modify`), `crates/srx-store/src/ddl.rs` (`Modify`), `crates/srx-store/src/kernel_db.rs` (`Modify`), `crates/srx-store/src/audit_db.rs` (`Modify`), and `crates/srx-store/src/lib.rs` (`Modify`)

* **Proposed Changes:** In `Cargo.toml`, add `srx-policy.workspace = true` (both `L0`). In `ddl.rs`, advance `KERNEL_SCHEMA_VERSION` from `18` to `19` (`KERNEL_V19_USER_VERSION = 19`, `KERNEL_V19_TABLE_COUNT = 91`), add Section 4 DDL (`havo_attention_rollups`, `taste_priors`, `taste_event_dedup`), and add `trg_org_policy_state_taste_monotonic`. In `kernel_db.rs`, update DDL concatenation for fresh databases, add the `v18 -> v19` migration step in `KernelStore::init`, and implement the `7` `KernelStore` methods from Section 4. In `audit_db.rs`, update `AuditStore::append_idempotent` to parse with `srx_policy::parse_json_no_duplicate_keys` and merge `"srx_review_proof_v1"`, `"srx_contract_v1"`, `"srx_twin_v1"`, and `"srx_havo_v1"` without overwrite. Leave `try_cow_clone_pre_ddl_backup`, `VACUUM INTO ?1`, `outbox.rs`, and `format_verify_receipt_pointer_ext_jcs` unchanged. Re-export new types in `lib.rs`.

#### 7. `crates/srx-agent/src/decision.rs` (`Modify`) and `crates/srx-agent/src/lib.rs` (`Modify`)

* **Proposed Changes:** In `decision.rs`, add `DecisionRequest` (`category`, `changed_paths`, `ast_category_ref`, `graph_completeness`, `reached_protected_roots`, `task_kind`), `pub trait UncertaintyGate { fn classify(&self, req: &DecisionRequest, safe_mode: bool) -> Reversibility; }`, `DeterministicUncertaintyGate`, `UndoToast { restore_point_id, decision_key, default_value }`, and `ReversibilityPromptBatch::chunk_into_batches` (at most `5` items per batch; wraps `orchestrator.rs::AskQuestionBatch`). Store session `DeliveryMode` (default `Verified`, permanent ratchet on `is_review_protected_path`). Re-export `DecisionRequest`, `UncertaintyGate`, `DeterministicUncertaintyGate`, `UndoToast`, and `ReversibilityPromptBatch` in `lib.rs`.

#### 8. `crates/srxd/src/havo.rs` (`Create`), `crates/srxd/src/rpc_lanes.rs` (`Modify`), `crates/srxd/src/server.rs` (`Modify`), and `crates/srxd/src/lib.rs` (`Modify`)

* **Proposed Changes:** In `rpc_lanes.rs`, route reads (`0x0DF0`, `0x0DF2`) to `Lane::Review` and writes (`0x0DF1`, `0x0DF3`, `0x0DF4`) to `Lane::Serial`. In `server.rs`, negotiate `EXT_CAP_HAVO_V1` in `EXT_TAG_CAP_EXT_V2`, deny `SocketPlane::Worker` on `0x0DF0..=0x0DF4`, and gate `ReviewProofGetResp::future_cost` on `EXT_CAP_HAVO_V1`. In `havo.rs`, implement the `5` handlers. Enforce `Admin`-only `escape_incident_id` and server-derived `tier` on `0x0DF1`. Call `record_review_escape_incident` on escape backfill. Exempt `Forget` and `ResetAll` from taint checks on `0x0DF4`. Prepare `.srx/taste.md` before acquiring `Lane::Serial`. Re-export `havo` in `lib.rs`.

### Phase 1B — Verification, Telemetry, Surfaces, Tests, and Docs

#### 9. `crates/srx-verify/src/types.rs` (`Modify`) and `crates/srx-verify/src/engine.rs` (`Modify`)

* **Proposed Changes:** In `types.rs`, add `DeliveryMode { Scratch, Verified }`, `TaskKind { Feature, Refactor, Bugfix, Regression }`, fields `delivery_mode` and `task_kind` on `VerifyRequest`, and `VerifyError::CheckersFirstMissing { uncovered_paths: Vec<String> }`. In `engine.rs`, keep `Lane 0` under `200 ms` with pure-Rust AST rules only, enforce the Section 6 `Checkers-First` matrix, and return `VerifyError::CheckersFirstMissing` on uncovered scopes.

#### 10. `crates/srx-vcs/src/gix_reader.rs` (`Modify`), `crates/srx-vcs/src/refinery.rs` (`Modify`), and `crates/srx-vcs/src/lib.rs` (`Modify`)

* **Proposed Changes:** In `gix_reader.rs`, add batch `GixVcsReader::files_churn_30d(&self, paths: &[&str], max_commits: usize, timeout_ms: u64) -> Result<u32, VcsError>` (`max_commits = 2_000`, `timeout_ms = 500`, single history walk). In `refinery.rs`, add atomic `tier01_leaf_conflicts_total() -> u64` (same pattern as `gix_reader.rs::scan_range_metrics()`). Re-export `tier01_leaf_conflicts_total` in `lib.rs`. Reuse existing `ReverseQueryLimits` (`max_depth = 16`, `max_nodes = 4_096`, `timeout_ms = 500`) in `crates/srx-index/src/scip.rs` unchanged.

#### 11. `crates/srx-telemetry/src/otlp.rs` (`Modify`) and `crates/srx-telemetry/src/scrub.rs` (`Modify`)

* **Proposed Changes:** Keep all `9` `SpanBucket` variants and `ring::DiagTopReport` unchanged. In `otlp.rs`, emit the `5` exact `srx.havo.*` keys in `AdeSpanEvent.attrs` with `EXT_TAG_TRACE_CTX` and encode numeric keys as `intValue` JSON strings in `map_span_to_otlp_json`. In `scrub.rs`, stamp those `5` keys server-side after the `"srx."` drop loop (same pattern as `stamp_policy_applied` at `scrub.rs:51, 99`).

#### 12. `crates/srx/src/main.rs` (`Modify`), `crates/srx/src/havo.rs` (`Create`), `crates/srx/src/review.rs` (`Modify`), `crates/srx-kit/src/controls.rs` (`Modify`), `crates/srx-kit/src/lib.rs` (`Modify`), `crates/srx-web/src/review.rs` (`Modify`), `crates/srx-web/src/server.rs` (`Modify`), and `crates/srx-web/src/daemon.rs` (`Modify`)

* **Proposed Changes:** In `crates/srx/src/main.rs`, extend `Cli::safe_mode` to disable taste defaults and probabilistic heuristics, and add `Taste` (`show [--repo <path>] [--state-dir <path>] [--include-forgotten] [--json]` and `reset [--repo <path>] [--state-dir <path>] [--json]`) inside `AgentCommands`. Add CLI handlers in `crates/srx/src/havo.rs`. Extend `crates/srx/src/review.rs` with badges, `[Pin as repo rule]`, `[Forget]`, and `Partial code index`. In `crates/srx-kit/src/controls.rs`, add `FocusTimer { idle_cutoff_ms: u64, active_ms: u64, last_input_ns: Option<i64> }` (`new(30_000)`, `on_input(now_ns)`, `finish(now_ns) -> u64`) and re-export it in `crates/srx-kit/src/lib.rs`. In `crates/srx-web/src/review.rs`, add `future_cost`, `taste_priors`, `repo_root_hash`, and `expected_reset_epoch` to `ReviewDetailPageModel`. Add IPC helpers in `crates/srx-web/src/daemon.rs`. In `crates/srx-web/src/server.rs`, route `POST /review/taste/pin` and `POST /review/taste/forget` (server-derived `session_id`, `303 See Other` to `Location: /review/<review_id>`). Reuse the checks from [review.md](./review.md): CSRF, `Origin`, `Host`, `read_only`, `303` redirect, HTML escape, and `document_headers()` (`crates/srx-web/src/security.rs:168`). On `POST /review/<id>/decide`, send `0x0DF1` with `surface: HavoSurface::WebZeroJs` so `srxd` sets `surface_measured = 0`.

#### 13. Test Suites (`Create` / `Modify`)

* **Existing pinned suites (`Modify` — update `KERNEL_V18_*`, currently `KERNEL_V16_*` on `04190dc2e`, to `KERNEL_V19_*` = `91` tables):**
  * `crates/srx-store/tests/schema_freeze.rs` (`srx_kernel_db_v6_schema_frozen_and_rejects_future_version` keeps its historical `v6` name; add `havo_attention_rollups`, `taste_priors`, `taste_event_dedup` to `required`)
  * `crates/srx-store/tests/kernel_v16.rs` (bump hardcoded `PRAGMA user_version = 17` -> `20` and `.pre-v16.bak` -> `.pre-v19.bak`)
  * `crates/srx-store/tests/v2_migration.rs` (`TABLE_COUNT` only), `mesh_broker_v7.rs`, `quota_pool_v9.rs`, `opencode_v10.rs`, `ptc_checkpoints_v11.rs`, `roam_v12.rs`, `worktree_leases_v13.rs`, `kernel_v14.rs`, `kernel_v15.rs`, plus `kernel_v17.rs` and `kernel_v18.rs` added by `RFC-B` and `RFC-C1`
  * `crates/srxd/src/rpc_lanes.rs` (`moved_commands_map_to_their_lanes`)
* **New and extended tests:**
  * `crates/srx-store/tests/kernel_v19.rs` (`Create`): Test the `v18 -> v19` migration, the `VACUUM INTO ?1` fallback, SQLite `CHECK` constraints (`override_kind`, `p0_p1_escape`), `trg_org_policy_state_taste_monotonic`, and `ext_jcs` four-key coexistence with duplicate-key rejection.
  * `crates/srx-store/tests/taste_priors.rs` (`Create`): Test `org_policy_state` `reset_epoch`. Check silent defaults off at `accept_count = 2` and on at `3`. Test sticky `reject_count` on alternate `default_value` `Accept`. Test `StaleDefault` on mismatched `Reject` or `UndoToast`. Test `forgotten_ns`, `LinearSecretMatcher` at ingest, deduplication, and `UndoToast` rollback.
  * `crates/srxd/tests/havo_rpc.rs` (`Create`): Test `Worker` denial on `0x0DF0..=0x0DF4`. Test `Agent | Plugin` denial on taste writes and escape backfill. Test unverified and revoked `Peer` denial. Test `Forget` and `ResetAll` allowed on tainted sessions. Verify `inv-havo-1..3` and `inv-9-plan-explore-readonly`.
  * `crates/srx-verify/tests/checkers_first.rs` (`Create`): Test the `DeliveryMode` × `protected_path` × `TaskKind` matrix, permanent `Scratch -> Verified` ratchet, and `VerifyError::CheckersFirstMissing`.
  * `crates/srx-telemetry/tests/havo_otlp.rs` (`Create`): Test the `5` `srx.havo.*` keys, `intValue` encoding, and server-side stamping in `scrub_span_event`.
  * `crates/srx-web/tests/review_web_e2e.rs` (`Modify`): Test `POST /review/taste/pin`, `POST /review/taste/forget`, CSRF checks, `read_only`, `document_headers()`, `303` redirects, and server-derived `surface_measured = 0`.

#### 14. `design/attention.md` (`Modify`), `design/README.md` (`Modify`), `adr/0042-attention.md` (`Create`), `adr/0041-schema.md` (`Modify`), `adr/README.md` (`Modify`), and `.srx/ste-glossary.toml` (`Modify`)

* **Proposed Changes:** Keep `design/attention.md` aligned with merged code and register its updated status in `design/README.md`. Create `adr/0042-attention.md` (`Status: Accepted`; use the next free sequential ADR number if `0042` is already assigned after `RFC-B`/`RFC-C1` merge) and register it in `adr/README.md`. Add `v19` (`91` tables) to the schema-version table in `adr/0041-schema.md`. Register `HAVO`, `ADEMark`, `Checkers-First`, `TwoHalvesLivenessReceipt`, `CapFlags`, `Lane 1`, `Lane 2`, `Web 0 B JS`, and `Track B` in `.srx/ste-glossary.toml`.

### Verification Plan

Run every gate below before marking `RFC-H1` complete:

1. **Workspace checks:** Run `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo xtask arch check --strict`, `cargo xtask docs check`, `cargo xtask research check`, and `cargo xtask validate`.
2. **Performance gates:** Run the unmodified `cargo xtask bench cuj1` suite as a regression gate. Require `srxd < 50 MiB` idle RSS. Idle RSS `> 45 MiB` freezes release promotion. Require `24/24` passing `cagebench` probes, `0` canary leaks, and `<= 2%` benign abort rate. Keep aggregate RAM `<= 12 GiB`. Keep active compile leases `<= 2`.
3. **Offline cohort soak (`30` days):** Evaluate at least `500` items in the offline eval harness (`crates/srx-verify/src/bench.rs` / `eval_runs`). Require `0` `P-03` bypasses, `0` probabilistic overrides of deterministic checks, `0` `P0/P1` escapes, and `interactive_coverage_ratio >= 0.80` on `Cli`, `Tui`, and `Desktop`.
4. **Promotion decision:** The cohort passes when paired median `human_active_review_ms` and paired mean (with median check) `human_prompt_interrupts` both drop by `>= 15%`. If either metric drops `10%` to `< 15%`, pause promotion until the root-cause review completes. If either metric drops `< 10%`, disable taste defaults.
