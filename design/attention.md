# RFC-H1: Lexicographic HAVO, Lane 0 Checkers-First, and Future-Cost Badges

* **Author:** Sarvex ☠ Jatasra (@sarvex) <sarvex.jatasra@gmail.com>
* **Version:** `0.0.1`
* **Status:** Implemented (`2883a02bc`, `4216cb0eb`, `dcc080f4c`, `346f65209`, `7b4c980ac`; [ADR-0045](../adr/0045-attention.md))
* **Standard:** ASD-STE100 Issue 9

---

## Overview

`RFC-H1` defines the Track A design for **Human Attention per Verified Outcome (`HAVO`)** inside Sharbh. It landed on schema `KERNEL_V21_DDL` (`94` tables) after `RFC-B` (`v17`, `7583cadf2`), `v18` (`371d9e53e`), `RFC-C1` (`v19`, `cf9599d30`), and Multica (`v20`, `91` tables, [ADR-0044](../adr/0044-multica.md)). Commit receipts: Wave 1 `2883a02bc`, Wave 2 `4216cb0eb`, Wave 3 `dcc080f4c`, and Wave 4A `346f65209` / `7b4c980ac`. See [ADR-0045](../adr/0045-attention.md).

`RFC-H1` delivers three Track A parts with zero new crates and zero upward Cargo edges:

1. **Lexicographic `HAVO` and deterministic `taste_priors`:** Measure active review time, prompt interrupts, and `P0/P1` escapes with zero composite score. Apply silent defaults only for AST-verified `FormatOnly` and `DocsOnly` choices with `>= 3` accepts and `0` rejects. Store repository `reset_epoch` in current `org_policy_state` (`KERNEL_V8_DDL`).
2. **`Lane 0` `Checkers-First` and `DeliveryMode`:** Keep `Lane 0` pure-Rust AST rules on current `srx_proto::LocalRuleState` and `CMD_RULE_*` (`0x0DB8..=0x0DBB`). Enforce `Checkers-First` on `Verified` sessions and protected paths with zero Wasm overhead. Postpone lifecycle statistics for `Lane 1` `.wasm` checkers to `RFC-H1C`.
3. **Unweighted future-cost badges:** Compute `FutureCostBadgesV1` (`reverse_fan_out`, `reverse_truncated`, `graph_completeness`, and `churn_30d`) once inside the current `RFC-A` ([review.md](./review.md)) proof producer. Return it via `ReviewProofGetV2Resp` on `0x0DD9` only when peers negotiate `EXT_CAP_HAVO_V1`.

Round 1 through Round 5 reviews removed subsystems that lack prerequisites from `RFC-H1`. First, `Checkpoint 0C` (self-host bootstrap security) splits into [bootstrap.md](./bootstrap.md) and [ADR-0042](../adr/0042-bootstrap.md). Second, `RFC-H1` postpones `Speculative Drafts` to `RFC-H1B` until `srx-dream` (local background daemon) runs as a supervised daemon. Third, `RFC-H1` postpones `Lane 1` `.wasm` checker lifecycle (`checker_library_stats`, `0x0DF6..=0x0DF7`) to `RFC-H1C` until a production `srx_eval_v1` suite exists. Fourth, `symbol_edit_leases`, `assumption_approvals`, `llm_prefix_pins`, `CohortArm`, `idle_rss_delta_mib`, and `DiagTopReport` changes stay out of `RFC-H1`. Only `Tier 0` and `Tier 1` sandbox conflict counters remain.

Repository-wide SWOT, STRIDE, TCO, JTBD, FMEA, and GTM analyses appear in [sharbh.md](./sharbh.md), [sovereignty.md](./sovereignty.md), [business.md](./business.md), [gtm.md](./gtm.md), and [architecture.md](./architecture.md). `RFC-H1` specifies only changes to architecture, contracts, risks, and the [Detailed Implementation Plan](#detailed-implementation-plan).

### Key Terms and Acronyms

| Term | Definition |
| :--- | :--- |
| `ADEMark` | Sharbh benchmark harness and budget gates in [bench.rs](../crates/srx-verify/src/bench.rs) (`srxd < 50 MiB` idle RSS). |
| `AST` | Abstract Syntax Tree produced by source parsers such as `tree-sitter` or `ast-grep-core`. |
| `CapFlags` | Primary `u64` handshake bitmask in [version.rs](../crates/srx-proto/src/version.rs) (`52` of `64` bits used; `12` bits free). |
| `CAS` | Content-Addressed Storage keyed by `BLAKE3` digest (`2 GiB` LRU quota). |
| `Checkers-First` | Requirement to have at least one active deterministic checker that covers the changed scope before a code edit. |
| `CSRF` | Cross-Site Request Forgery token check on HTML `POST` forms. |
| `DAG` | Directed Acyclic Graph of parallel tasks scheduled by Sharbh. |
| `DSSE` | Dead Simple Signing Envelope for cryptographic provenance receipts. |
| `EXT_TAG_CAP_EXT_V2` | Handshake TLV extension tag `0x0009` that negotiates UTF-8 capability strings without primary `CapFlags` bits. |
| `EXT_TAG_TRACE_CTX` | Handshake TLV extension tag `0x0001` that carries distributed trace context across RPC calls. |
| `HAVO` | Human Attention per Verified Outcome. Lexicographic tuple of safety limits (Rank 1) before attention costs (Rank 2). |
| `IPC Admission Lane` | Concurrency permit pool in [rpc_lanes.rs](../crates/srxd/src/rpc_lanes.rs), such as `Lane::Control`, `Lane::Review`, and `Lane::Serial`. |
| `JCS` | JSON Canonicalization Scheme (RFC 8785) used for deterministic hashes and audit rows. |
| `L0`–`L4` | Crate layers in `tools/srx-xtask/src/arch.rs`: `L0` kernel/daemon/policy/store, `L1` VCS/verify/agent/CLI/kit, `L2` index, `L3` telemetry/web, `L4` wasm/onnx. |
| `Lane 0` | Pure-Rust AST verification lane (`< 200 ms`, zero Wasm, zero network). |
| `Lane 1` | Seconds-scale verification lane in `crates/srx-proto/src/policy.rs`: `proptest`, `turmoil`, `Miri`, `cvc5`, `Kani` (`.wasm` lifecycle postponed to `RFC-H1C`). |
| `Lane 2` | Asynchronous merge or burst verification lane: `Verus`, `Lean 4`, `VVAH`, `Strix`, `cargo-fuzz`. |
| `LocalRuleState` | Lifecycle enum for `Lane 0` AST rules defined in `srx-proto` and managed by `CMD_RULE_*` (`0x0DB8..=0x0DBB`). |
| `MDM` | Mobile Device Management profile used for enterprise device controls. |
| `OTLP` | OpenTelemetry Protocol export format for spans and metrics. |
| `P-01..P-15` | Core Sharbh principles in [principles/README.md](../principles/README.md); they exclude a 3D or cryptocurrency core (`P-06`). `P-03` mandates human consent for irreversible actions. `P-04` mandates deterministic verification. |
| `ReviewUnit` | Review units with attached proofs in [review.md](./review.md): `AutoVerified`, `StandardReview`, and `WalkthroughRequired`. |
| `SCIP` | Source Code Intelligence Protocol graph indexed by `srx-index`. |
| `SRX-ASSURE-01..03, 05..08` | Preventive assurance controls in [assurance.md](./assurance.md) that block disallowed dependencies inside core crates. |
| `SRX_MOBILE_ABI_VERSION` | Frozen C-ABI version (`1`) exported by `crates/srx-mobile/src/lib.rs` (`8` exported symbols). |
| `srx_eval_v1` | Guest ABI for `.wasm` with zero imports and linear memory in [eval_v1.rs](../crates/srx-wasm/src/eval_v1.rs) (lifecycle postponed to `RFC-H1C`). |
| `srx-kit` | UI helper crate (`L1`, pure Rust) shared by `srx-tui` and `srx-ui`. |
| `Tier 0/1` | Merge-queue conflict tiers tracked by `tier01_leaf_conflicts_total` in `crates/srx-vcs/src/refinery.rs`. |
| `Tier 1` tests | Required acceptance test tier (`9` tests) before `ADR-0038` moves from `Proposed` to `Accepted`. |
| `Tier B` | The `6 GiB` local-model memory slot defined by `P-13` in [principles/README.md](../principles/README.md). |
| `Track A` / `Track B` | The `44` pure-Rust crates in Sharbh (`Track A`) versus separate compiler and GUI repositories (`Track B`: `shulni`, `prangri`, `mandrh`). |
| `TrustRank` | Origin trust score (`0..=4`) in `crates/srx-proto/src/policy.rs`: `0` `UntrustedExternal`, `1` `RepoUnverified`, `2` `ToolOutput`, `3` `VerifiedArtifact`, `4` `OperatorSigned`. |
| `TwoHalvesLivenessReceipt` | Receipt of one clean control pass and one planted defect catch in [local_rules.rs](../crates/srx-policy/src/local_rules.rs). |
| `Vyuha` | Sharbh multi-repository roadmap documented in [vyuha.md](./vyuha.md). |
| `Web 0 B JS` | Server-rendered HTML surface with zero JavaScript enforced by `script-src 'none'` in `DOCUMENT_CSP`. |

### Workspace Invariants

* **Zero new crates:** Track A stays at `44` pure-Rust crates (`L0` through `L4`, zero upward Cargo edges).
* **Daemon memory cap:** `srxd` keeps idle RSS below `50 MiB` (`> 45 MiB` freezes release promotion) and cold start below `150 ms`.
* **Frozen audit store:** `srx-audit.db` stays at `user_version = 1` (`7` tables, `14` triggers). Add `HavoExtV1` only in `ext_jcs` (the JSON extension column on `srx-audit.db::audit_events`).
* **Frozen primary handshake bits:** `RFC-H1` uses zero primary `u64` bits in `CapFlags`.
* **Frozen mobile ABI:** `SRX_MOBILE_ABI_VERSION = 1` stays unchanged with zero new C-ABI exports.
* **Pure-Rust baseline:** Keep `Edition 2024`, Cargo resolver `3`, and `Apache-2.0` (`LICENSE`) with DCO `Signed-off-by:`.

## The Problem

Sharbh tracks calendar `human_wait_ms` inside `compute_receipts`, which mixes idle pauses with active review time. That leaves four gaps:

1. **Scalar metric risk:** One scalar attention number can create an incentive for weak checks (`P-04`) and less thorough approvals (`P-03`). Prompts on reversible choices interrupt developers without a safety benefit.
2. **Stale preference capture:** Table `taste_diff_events` logs edits but cannot materialize bounded silent defaults or apply `[Forget]` and `reset_epoch`.
3. **All-or-nothing exploration rules:** Without `Scratch` versus `Verified` modes, strict `Checkers-First` gates slow early prototypes.
4. **No future-cost signals:** Reviewers lack unweighted signals for reverse fan-out and `30`-day file churn.

## Goals

* **Lexicographic `HAVO` improvement:** Reduce paired median `human_active_review_ms` and paired mean `human_prompt_interrupts` per logical `(task_id, change_id)` by `>= 15%` (with `median_treatment <= median_control`). Hold `0` `P-03` bypasses and `0` probabilistic overrides of deterministic checks. Hold `0` `P0/P1` escapes across a `30`-day / `>= 500`-item cohort soak. Require `interactive_coverage_ratio >= 0.80` on `Cli`, `Tui`, and `Desktop` surfaces.
* **`Lane 0` `Checkers-First`:** Enforce active `Lane 0` AST rules (`SteLintBackend` built-in map in `RFC-H1`) on `Verified` sessions and protected paths in `< 200 ms` with zero Wasm.
* **Bounded future-cost badges:** Compute `FutureCostBadgesV1` once inside the current `RFC-A` proof producer with zero new worker IPC layers.
* **Parallel merge throughput:** Track `tier01_leaf_conflicts_total` from `srx-vcs/src/refinery.rs` on the `12`-task DAG benchmark suite; target `>= 10` tasks merged with zero human rebases.
* **Safe-mode kill switch:** Extend `srx --safe-mode` to disable taste defaults and probabilistic heuristics.

## Non-Goals

* Do not run self-host kernel promotion (`Checkpoint 0C`) inside `RFC-H1`.
* Do not ship `Speculative Drafts` (`speculative_prebuilds`, `SpeculatePlanItem`, `RFC-H1B`) inside `RFC-H1`.
* Do not ship lifecycle statistics for `Lane 1` `.wasm` checkers (`checker_library_stats`, `0x0DF6..=0x0DF7`, `EXT_CAP_CHECKER_LIB_V1`, `RFC-H1C`) inside `RFC-H1`.
* Do not ship autonomous development and production loops, `DelegatedPolicyEnvelopeV1`, or cross-company agent-to-agent (`A2A`) contracts (`RFC-H2`).
* Do not ship nightly LoRA adapters, code world models, partial-change rankers, or agent evolution (`RFC-H3`).
* Do not ship a primary semantic graph addressed by content or `WASI 0.3` Component Model output (`RFC-H4`).
* Do not add compute markets, cryptocurrency wallets, zero-knowledge settlement, or ambient XR clients (`P-06`).
* Do not add `symbol_edit_leases`, `assumption_approvals`, `llm_prefix_pins`, `CohortArm`, or `havo_event_dedup`.
* Do not add `idle_rss_delta_mib`, `binary_size_bytes`, `reverts_30d`, composite numeric scores, or new Track A crates.
* Do not add `/taste` or `/checkers` web consoles, `DiagTopReport` changes, or primary `u64` bits in `CapFlags`.

### Deferred Follow-Up RFCs

* **`Checkpoint 0C` bootstrap security RFC/ADR ([bootstrap.md](./bootstrap.md), [ADR-0042](../adr/0042-bootstrap.md)):** Specify an external, immutable launcher from the previous generation outside candidate worktrees. Bind it to `is_bootstrap_protected_path` with `ed25519_dalek` DSSE signatures only.
* **`RFC-H1B` (`Speculative Drafts`, after `srx-dream` runs as a supervised daemon):** Gate Cedar `forbid` rules on `context.speculative` across all side-effect actions (`baseline.cedar` ends with `base-permit-safe-defaults`). Declare actions in `crates/srx-policy/schema/srx.cedarschema`. Require `deny_network = true`. Isolate `CARGO_TARGET_DIR`. Reuse `srx_sys::hardware::RawPowerState`. Add `started_on_ac_power`, `yield_reason`, and `oid_algo` plus `NOT NULL` on `worktree_lease_id`.
* **`RFC-H1C` (`Lane 1` `.wasm` checker lifecycle, after a production `srx_eval_v1` suite exists):** Add `checker_library_stats`, `0x0DF6..=0x0DF7`, and `EXT_CAP_CHECKER_LIB_V1` only when `.wasm` checkers reach `runs >= 20` per `14`-day window. Reuse `LocalRuleState` and current `approval_nonces`/`consumed_receipts` instead of cross-DB `audit_db` lookups. Require a `14`-day sliding window, false-positive deduplication, and unconditional rejection of `Retired` digests for all actors. Define affected-scope and clear rules for `Quarantined` `WalkthroughRequired` overrides. Use deterministic fuel caps and outer worker-process timeouts (no Wasmtime epoch-ticker thread).
* **Deferred `FutureCostBadgesV1` fields:** Add `idle_rss_delta_mib`, `binary_size_bytes`, and `reverts_30d` after `AdemarkSample` (`crates/srx-verify/src/bench.rs`, benchmark sample struct) records `os`, `arch`, `profile`, and binary size.
* **`RFC-H2` (`v0.3.0+`):** Human-signed `DelegatedPolicyEnvelopeV1` and ratification workflows for development/production loops and cross-company `A2A` contracts.
* **`RFC-H3` (`v0.4.0+`, `>= 64 GiB` GPU):** Remote nightly LoRA adapters, code world models, partial-change rankers, and agent evolution that does not widen policy.
* **`RFC-H4` (`shulni/design/`, after language gate `G10`):** Primary semantic graph addressed by content, `.sn` (Shulni source) artifacts with proofs, and `WASI 0.3` Component Model output.
* **Excluded concepts:** Compute markets, zero-knowledge settlement, and ambient XR clients stay outside Sharbh core (`P-06` in [principles/README.md](../principles/README.md) and [sharbh.md](./sharbh.md)).

## Open Questions

None. `RFC-H1` resolves all in-scope architectural choices. Deferred work appears in [Deferred Follow-Up RFCs](#deferred-follow-up-rfcs).

## Critical User Journeys (CUJs)

### H1-CUJ-1: Reversibility-First Prompt Gate and Taste Provenance

* **Given:** A clean repository on `KERNEL_V21_DDL` with `EXT_CAP_HAVO_V1` active and `sessions.tainted == 0`.
* **When:** The agent encounters one AST-verified `FormatOnly` choice (`>= 3` accepts, `0` rejects, not forgotten) and six `HardToReverse` choices.
* **Then:** `srxd` applies the `FormatOnly` default silently in `< 1 ms`, shows `UndoToast`, and batches the `HardToReverse` items (at most `5` per prompt batch). `srx taste show` lists active priors. `srx taste reset` clears counts and increments `org_policy_state.policy_epoch`. `srx --safe-mode` disables taste defaults.

### H1-CUJ-2: Scratch Delivery and Verified `Lane 0` `Checkers-First`

* **Given:** A developer switches between `Scratch` and `Verified` delivery modes in `Build` session mode (`Explore` and `Plan` session modes stay read-only).
* **When:** The developer applies edits across protected and non-protected paths.
* **Then:** `Scratch` enforces `Checkers-First` only on `is_review_protected_path` files (and switches to `Verified` for the session lifetime when an edit touches a protected path). `Verified` enforces `Checkers-First` on protected paths and `Bugfix`/`Regression` tasks. `Lane 0` finishes in `< 200 ms` with zero Wasm and returns `VerifyError::CheckersFirstMissing` on uncovered scopes.

### H1-CUJ-3: Unweighted Future-Cost Badges on `srx review` and `Web 0 B JS`

* **Given:** An `RFC-A` proof bundle carries `FutureCostBadgesV1` computed once during proof creation.
* **When:** A reviewer opens `srx review` or `GET /review/<id>`.
* **Then:** Both surfaces show `reverse_fan_out` and `churn_30d`. When `GraphCompleteness != Exact`, the UI adds `Partial code index` next to `reverse_fan_out` only. On `Web 0 B JS`, `srxd` records `HavoSurface::WebZeroJs` with `surface_measured = 0` inside `handle_review_decide` and omits focus medians.

## Technical Plan (Architecture)

### 1. Runtime Topology and `L0`–`L4` Layer Isolation

Diagram arrows show runtime IPC only, not Cargo dependencies. `L0` `srxd` stays free of upward edges to `L1`–`L4` and sibling repositories (`shulni`, `prangri`, `mandrh`).

```mermaid
flowchart LR
    CLI["srx / srx-kit (L1)"] -->|"0x0DF0, 0x0DF2 (Lane::Review)"| DAEMON["srxd (L0)"]
    WEB["srx-web (L3)"] -->|"0x0DF0, 0x0DF2, 0x0DD9"| DAEMON
    CLI -->|"0x0DF1, 0x0DF3, 0x0DF4, 0x0DF5 (Lane::Serial)"| DAEMON
    PROOF["RFC-A Proof Producer (L1/L2)"] -->|"batch files_churn_30d + SCIP"| BADGES["FutureCostBadgesV1 (RFC-A Bundle)"]
    BADGES -->|"stored in ReviewProofBundleV1"| KDB["srx-kernel.db v21 (94 tables)"]
    DAEMON -->|"ReviewProofGetV2Resp (EXT_CAP_HAVO_V1)"| WEB
    DAEMON --> POLICY["srx-policy (L0 Cedar + JSON guard)"]
    DAEMON --> KDB
    DAEMON --> ADB["srx-audit.db v1 (frozen, HavoExtV1)"]
    DAEMON --> TEL["srx-telemetry (L3 scrub.rs server stamp)"]
    VERIFY["srx-verify (L1 Lane 0)"] -->|"SteLintBackend built-in map"| DAEMON
```

### 2. Entry Gate Prerequisites (4 Items)

Verified live baseline on `origin/main` at `d8062ee77` (prior review target `d8bfb4f34`):

* Review and schema: `crates/srx-verify/src/review_proof.rs` (`563` LOC), `crates/srxd/src/review.rs` (`1_338` LOC, `0x0DD9..=0x0DDB`, `0x0DDD`), `crates/srxd/src/rpc_lanes.rs` (`0x0DDB => Lane::Control`, `0x0DDA => Lane::Serial`), `KERNEL_V17_DDL` (`87` tables after `RFC-B` `7583cadf2`), and `srx-kernel.db::audit_outbox`.
* Policy, index, and telemetry: `crates/srx-policy/src/local_rules.rs` (`TwoHalvesLivenessReceipt`), `srx_proto::LocalRuleState`, `CMD_RULE_*` (`0x0DB8..=0x0DBB`), `crates/srx-index/src/scip.rs` (`ReverseQueryLimits`, `query_reverse_protected_reachability_in_graph`, `map_index_completeness_to_proto`), `format_taste_markdown_entry` (`crates/srx-store/src/kernel_db.rs:92-132`), and `crates/srx-telemetry/src/scrub.rs` (`stamp_policy_applied`).
* Surfaces and CLI: `crates/srx-web/src/review.rs` (`328` LOC), `crates/srx-web/src/server.rs`, `crates/srx-web/src/daemon.rs`, `crates/srx-web/src/csp.rs` (`DOCUMENT_CSP`), `crates/srx-web/src/security.rs:168` (`document_headers()`), `crates/srx/src/main.rs` (`Cli::safe_mode`), `crates/srx/src/review.rs`, and `crates/srx/src/diag.rs`.

Close these items before `RFC-H1` Phase 1A starts (`RFC-B` is complete):

1. **Publish baseline receipts:** Run `cargo xtask bench cuj1 --out .srx/bench/cuj1-baseline.json --json` (`cuj1` is the `ADEMark` end-to-end daemon benchmark). Confirm `srxd < 50 MiB` idle RSS, `< 150 ms` cold start, and `0` leaked CoW worktrees after `SIGKILL`. Run `cargo xtask bench cagebench --require-cagebench` (`tools/srx-xtask/src/bench.rs:466`). Use an unmounted `Tantrh/cagebench` `v0.0.3+` binary or signed receipt (`cagebench` tests sandbox probes). Confirm `24/24` probes, `0` canary leaks, and `<= 2%` benign abort rate.
2. **Promote `ADR-0038`:** Move [adr/0038-frontier.md](../adr/0038-frontier.md) from `Proposed` to `Accepted` after all `9` `Tier 1` tests pass. Run `cargo test -p srx-store --test kernel_v14`, `cargo test -p srxd --test handshake_caps`, and the `srx-verify` frontier suite.
3. **`RFC-B` (`KERNEL_V17_DDL` — Complete):** Landed in `7583cadf2` (`[contracts.md](./contracts.md)`, `0x0DE5..=0x0DEA`, `87` tables).
4. **`RFC-C1` (`KERNEL_V19_DDL` — Complete):** Landed in `cf9599d30` ([repro.md](./repro.md), `0x0DBC..=0x0DBF`, `89` tables; `v18` used by `371d9e53e`).

### 3. Wire Contract

This contract updates `crates/srx-proto/src/version.rs`, `crates/srx-proto/src/havo.rs`, `crates/srxd/src/rpc_lanes.rs`, and `crates/srxd/src/server.rs`. `RFC-H1` uses zero primary `u64` bits in `CapFlags` (`52` of `64` bits are in use; `12` bits stay free). Peers negotiate one UTF-8 constant inside `EXT_TAG_CAP_EXT_V2 = 0x0009` in `crates/srxd/src/server.rs`:

* `EXT_CAP_HAVO_V1 = "havo_v1"` — gates `0x0DF0..=0x0DF5` and `ReviewProofGetV2Resp` on `0x0DD9`.

`RFC-H1` allocates `6` opcodes in `HAVO_RANGE_START` (`0x0DF0`) through `HAVO_RANGE_END` (`0x0DF5`). `0x0DF6..=0x0DFF` (`10` slots) stay free (`0x0DF6..=0x0DF7` reserved for `RFC-H1C`). The range from `DREAM_START` (`0x0BE0..=0x0BFF`) stays free for `srx-dream`. Reads run on `Lane::Review` (`2` permits); writes run on `Lane::Serial` (`1` permit). Add explicit match arms for `Lane::Review` before the wildcard fallback in `rpc_lanes.rs`.

| Opcode | Constant | Admission Lane | Allowed `SocketPlane` | Purpose |
| :--- | :--- | :--- | :--- | :--- |
| `0x0DF0` | `CMD_HAVO_SUMMARY_GET` | `Lane::Review` | `Client \| Admin` | Read lexicographic `HAVO` summary metrics. |
| `0x0DF1` | `CMD_HAVO_SAMPLE_REPORT` | `Lane::Serial` | `Client \| Admin` | Insert immutable `HAVO` attention sample row. |
| `0x0DF2` | `CMD_TASTE_PRIOR_LIST` | `Lane::Review` | `Client \| Admin` | List `taste_priors` plus `org_policy_state` `reset_epoch`. |
| `0x0DF3` | `CMD_TASTE_EVENT_RECORD` | `Lane::Serial` | `Client \| Admin` | Record deduplicated `Accept`, `Reject`, or `UndoToast` event. |
| `0x0DF4` | `CMD_TASTE_PRIOR_MUTATE` | `Lane::Serial` | `Client \| Admin` | Run `PinRule`, `Forget`, or `ResetAll` mutation. |
| `0x0DF5` | `CMD_HAVO_ESCAPE_RECORD` | `Lane::Serial` | `Admin` only | Insert `P0/P1` escape row and trip `AutoVerified` breaker. |

`SocketPlane` (`Client`, `Worker`, `Admin`) separates IPC caller privilege. All six opcodes deny `SocketPlane::Worker`. Policy `inv-havo-2` denies mutations from read-only `TvKiosk`, `KioskViewer`, and `Observer` peers. Remote App Store and Mobile Device Management (`MDM`) clients keep zero access to `0x0DF0..=0x0DF5`.

Repositories use two identifiers. `repo_id: String` is the logical repository label in `HAVO` rollups. `repo_root_hash: [u8; 32]` is the `BLAKE3` hash of the canonical repository root path for `taste_priors`, `taste_event_dedup`, and `org_policy_state`.

Data Transfer Objects (`DTOs`) live in `crates/srx-proto/src/havo.rs` (`#![cfg_attr(not(feature = "std"), no_std)]` with `alloc`) and use `#[serde(deny_unknown_fields)]`. Because Sharbh RPC uses positional binary `postcard`, never put `skip_serializing_if` on wire DTOs.

* **Enums:**
  * `DeliveryMode { Scratch, Verified }` (`Default::Verified`)
  * `TaskKind { Feature, Refactor, Bugfix, Regression }` (`Default::Feature`)
  * `HavoSurface { Cli, Tui, Desktop, WebZeroJs }`
  * `Reversibility { Reversible, HardToReverse }`
  * `TasteEventKind { Accept, Reject, UndoToast }`
  * `TasteMutateAction { PinRule, Forget, ResetAll }`
  * `OverrideKind { None, AcceptRisk, BreakGlass, Unfreeze }`
  * `EscapeSeverity { P0, P1 }`
* **Bounds constants:** `MAX_TASTE_LIST = 256`, `MAX_TASTE_KEY_BYTES = 128`, `MAX_TASTE_VALUE_BYTES = 128`, `MAX_TASTE_PRIORS_PER_REPO = 1_024`, `MAX_HAVO_SUMMARY_ROWS = 50_000`.

| Struct / Pair | Exact Fields (Rust Types) | Notes |
| :--- | :--- | :--- |
| `HavoSummaryReq` / `HavoSummaryResp` | Req: `repo_id: String`, `window_days: u16` (`1..=90`). Resp: `median_active_review_ms: Option<u64>`, `mean_interrupts: Option<f64>`, `median_interrupts: Option<u64>`, `interactive_coverage_ratio: f64`, `web_zero_js_count: u64`, `policy_approvals_shown: u64`, `p03_bypasses: u64`, `probabilistic_overrides: u64`, `p0_p1_escapes: u64`, `truncated: bool`. | `None` if zero measured rows; `0.0` coverage if zero non-web rows. `srxd` returns `0` for `p03_bypasses` and `probabilistic_overrides` until audit emitters land. `p0_p1_escapes` uses unbounded indexed `COUNT(*)`. |
| `HavoSampleReportReq` / `HavoSampleReportResp` | Req: `source_event_id: [u8; 16]`, `task_id: [u8; 16]`, `change_id: [u8; 16]`, `session_id: [u8; 16]`, `review_id: Option<[u8; 16]>`, `repo_id: String`, `surface: HavoSurface`, `obligation_kind: ObligationKind`, `tier: ReviewTier`, `active_review_ms: u64`, `human_wait_ms: u64`, `prompt_interrupts: u16`, `policy_approvals_shown: u16`, `assumptions_overridden: u16`, `override_kind: OverrideKind`, `cost_micro_usd: u64`, `verified_outcome_digest: Option<[u8; 32]>`. Resp: `deduped: bool`. | When `review_id` is `Some(_)`, `srxd` checks `review_unit_proofs.repo_id == req.repo_id` and derives `tier`. |
| `HavoEscapeRecordReq` / `HavoEscapeRecordResp` | Req: `source_event_id: [u8; 16]`, `repo_id: String`, `review_id: [u8; 16]`, `severity: EscapeSeverity`, `reason: String`, `escape_incident_id: String`. Resp: `deduped: bool`, `breaker_tripped: bool`. | `Admin` only (`0x0DF5`). Deduplicates on `source_event_id` before calling `record_review_escape_incident` for `AutoVerified` reviews. |
| `TastePriorListReq` / `TastePriorListResp` | Req: `repo_root_hash: [u8; 32]`, `include_forgotten: bool`, `limit: u16`. Resp: `reset_epoch: u64`, `items: Vec<TastePriorV1>`. `TastePriorV1`: `decision_key: String`, `default_value: String`, `reversibility: Reversibility`, `accept_count: u64`, `reject_count: u64`, `pinned_rule_id: Option<String>`, `forgotten_ns: Option<i64>`, `reset_epoch: u64`, `updated_ns: i64`. | Caps `limit <= MAX_TASTE_LIST`. Ordered `updated_ns DESC, decision_key ASC`. Reads `reset_epoch` from `org_policy_state` (`0` if absent). |
| `TasteEventRecordReq` / `TasteEventRecordResp` | Req: `repo_root_hash: [u8; 32]`, `source_event_id: [u8; 16]`, `session_id: [u8; 16]`, `decision_key: String`, `default_value: String`, `obligation_kind: Option<ObligationKind>`, `ast_category_ref: Option<[u8; 32]>`, `kind: TasteEventKind`, `expected_reset_epoch: u64`. Resp: `deduped: bool`, `accept_count: u64`, `reject_count: u64`, `reset_epoch: u64`. | Fails closed if `expected_reset_epoch != current` or `sessions.tainted != 0`. Server sets `Reversible` only for `Some(FormatOnly \| DocsOnly)` with `ast_category_ref`; else `HardToReverse`. |
| `TastePriorMutateReq` / `TastePriorMutateResp` | Req: `repo_root_hash: [u8; 32]`, `decision_key: Option<String>`, `pinned_rule_id: Option<String>`, `action: TasteMutateAction`, `expected_reset_epoch: u64`. Resp: `reset_epoch: u64`, `audit_event_id: [u8; 16]`. | `Forget` and `ResetAll` stay exempt from `sessions.tainted == 0`. `PinRule` derives `session_id` server-side and fails closed if unlinked. |
| `FutureCostBadgesV1` / `ReviewProofGetV2Resp` | `FutureCostBadgesV1`: `reverse_fan_out: u32`, `reverse_truncated: bool`, `graph_completeness: GraphCompleteness`, `churn_30d: Option<u32>`. `ReviewProofGetV2Resp`: `v1: ReviewProofGetResp`, `future_cost: Option<FutureCostBadgesV1>`. | `srxd` leaves `ReviewProofGetResp` (`0x0DD9`) unchanged and dispatches `ReviewProofGetV2Resp` only when peers negotiate `EXT_CAP_HAVO_V1`. |

### 4. Storage Contract (`KERNEL_V21_DDL` in `crates/srx-store/src/ddl.rs`)

Baseline before `RFC-H1`: `KERNEL_V16_USER_VERSION = 16` (`85` tables), `RFC-B` `v17` (`87` tables, `7583cadf2`), `v18` (`88` tables, `371d9e53e` `best_effort_acknowledgments`), `RFC-C1` `v19` (`89` tables, `cf9599d30`), and Multica `v20` (`91` tables, [ADR-0044](../adr/0044-multica.md)). `RFC-H1` advances `KERNEL_SCHEMA_VERSION` to `KERNEL_V21_USER_VERSION = 21` (`KERNEL_V21_TABLE_COUNT = 94`: `+3` new `STRICT` tables, no `IF NOT EXISTS`) plus one trigger on current `org_policy_state` (`KERNEL_V8_DDL`). Keep `taste_diff_events` unchanged and read-only. All `*_ns` timestamps store positive nanoseconds since the Unix epoch. All `u64` columns enforce `<= i64::MAX` per `checked_i64` in `crates/srx-store/src/audit_db.rs:198`.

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
    obligation_kind TEXT NOT NULL CHECK (obligation_kind IN ('FormatOnly','DocsOnly','ScipExactRename','DeterministicCheck','FormalProof')),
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
CREATE INDEX idx_havo_rollups_escapes ON havo_attention_rollups (repo_id, created_ns) WHERE p0_p1_escape = 1;

CREATE TABLE taste_priors (
    repo_root_hash BLOB NOT NULL CHECK (length(repo_root_hash) = 32),
    decision_key TEXT NOT NULL CHECK (length(decision_key) > 0 AND length(decision_key) <= 128),
    default_value TEXT NOT NULL CHECK (length(default_value) > 0 AND length(default_value) <= 128),
    reversibility TEXT NOT NULL CHECK (reversibility IN ('Reversible','HardToReverse')),
    accept_count INTEGER NOT NULL DEFAULT 0 CHECK (accept_count >= 0),
    reject_count INTEGER NOT NULL DEFAULT 0 CHECK (reject_count >= 0),
    pinned_rule_id TEXT NULL CHECK (pinned_rule_id IS NULL OR length(pinned_rule_id) <= 128),
    forgotten_ns INTEGER NULL CHECK (forgotten_ns IS NULL OR forgotten_ns > 0),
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

* **`org_policy_state` bootstrap values:** First `ResetAll` for `org_scope = 'taste:<hex(repo_root_hash)>'` inserts `signer_set_epoch = 0`, `policy_epoch = 1`, `not_after_ns = i64::MAX`, `max_wall_ns = 0`, and `updated_ns = now_ns`.
* **Retention and replay bound:** Routine queries scan a `90`-day window. `prune_taste_event_dedup` runs at daemon startup and every `24 h`, removes rows older than `90` days, and keeps `(repo_root_hash, source_event_id)` for `90` days regardless of `reset_epoch`.

#### `HavoExtV1` Schema and `ext_jcs` Custody

Keep `srx-audit.db` frozen at `user_version = 1`. Add `HAVO_EXT_JCS_KEY = "srx_havo_v1"`, `HAVO_EXT_SCHEMA_VER = 1`, `MAX_HAVO_EXT_JCS_BYTES = 2048`, `HavoExtKind { TasteEvent, TasteMutate, HavoEscape }`, and `HavoExtV1` (`#[serde(deny_unknown_fields)]`) inside `crates/srx-kernel/src/audit.rs`:

* Fields: `pub schema_ver: u32`, `pub kind: HavoExtKind`, `pub decision_key: Option<String>` (`<= 128` bytes, ASCII `[a-z0-9:_-]`), `pub reset_epoch: Option<u64>`, `pub escape_incident_id: Option<String>` (`<= 128` bytes, `BiDi`/control/`LinearSecretMatcher` checks).
* `audit_outbox` `payload_jcs` wrapper: `{"srx_havo_v1": { ... }}`. Use `AuditCategory::PolicyDecision` for `TasteEvent` and `TasteMutate`; use `AuditCategory::OperatorOverride` for `HavoEscape`.

| `HavoExtKind` | Required Fields | Forbidden Fields |
| :--- | :--- | :--- |
| `TasteEvent` | `schema_ver`, `kind`, `decision_key`, `reset_epoch` | `escape_incident_id` |
| `TasteMutate` | `schema_ver`, `kind`, `reset_epoch` (`decision_key` required except `ResetAll`) | `escape_incident_id` |
| `HavoEscape` | `schema_ver`, `kind`, `escape_incident_id` | `decision_key`, `reset_epoch` |

Drain `audit_outbox` in global `outbox_seq` FIFO order through `AuditStore::append_idempotent` into `srx-audit.db::audit_events` only. Do not edit `crates/srx-store/src/outbox.rs`.

**Multi-key `ext_jcs` preservation (zero Cargo cycle):** Do not add `srx-policy` to `crates/srx-store/Cargo.toml` (`crates/srx-kernel/Cargo.toml:23` already depends on `srx-policy`). Re-export `parse_json_no_duplicate_keys` and `MAX_JSON_DEPTH` from `crates/srx-kernel/src/lib.rs:33-35` (defined in `crates/srx-policy/src/json_guard.rs:183`, re-exported at `crates/srx-policy/src/lib.rs:75`). Extract `extract_namespaced_ext_jcs(ext_jcs: &str, key: &str) -> Result<Option<Value>, String>` and `merge_namespaced_ext_jcs(ext_jcs: &str, key: &str, value: Value, max_bytes: usize) -> Result<String, String>` in `crates/srx-kernel/src/audit.rs`. Return an error for duplicate JSON keys or top-level extension keys that collide (do not silently overwrite). Migrate `FinOpsExtV1`, `ReviewProofExtV1`, and `AssuranceExtV1` to `merge_namespaced_ext_jcs`. Update `normalize_ext_jcs` (`audit_db.rs:2855-2880`) and `append_idempotent` to parse received `ext_jcs` and `payload_jcs` with `srx_kernel::parse_json_no_duplicate_keys(raw, srx_kernel::MAX_JSON_DEPTH)`. Use top-level object-key lookup (no `.contains(...)`). Validate `HAVO_EXT_JCS_KEY`. Preserve all sibling keys that do not collide. Keep `format_verify_receipt_pointer_ext_jcs` capped at `4 KiB`.

#### `KernelStore` Methods (`8` total in `crates/srx-store/src/kernel_db.rs`)

* `record_havo_event(&self, req: &HavoSampleReportReq, derived_tier: ReviewTier, surface_measured: bool, now_ns: i64) -> Result<bool, KernelError>` (`INSERT OR IGNORE`, returns `deduped`)
* `record_havo_escape_event(&self, req: &HavoEscapeRecordReq, derived_tier: ReviewTier, now_ns: i64) -> Result<bool, KernelError>` (`INSERT OR IGNORE`, `p0_p1_escape = 1`, zero duration deltas)
* `query_havo_summary(&self, repo_id: &str, since_ns: i64, max_rows: usize) -> Result<HavoSummaryRows, KernelError>` (plus unbounded indexed `COUNT(*)` for `p0_p1_escapes`)
* `list_taste_priors(&self, repo_root_hash: &[u8; 32], include_forgotten: bool, limit: usize) -> Result<Vec<TastePriorV1>, KernelError>`
* `get_taste_reset_epoch(&self, repo_root_hash: &[u8; 32]) -> Result<u64, KernelError>` (reads `org_policy_state`, returns `0` if absent)
* `record_taste_event_tx(&self, req: &TasteEventRecordReq, derived_rev: Reversibility, now_ns: i64) -> Result<TasteEventRecordResp, KernelError>`
* `mutate_taste_prior_tx(&self, req: &TastePriorMutateReq, now_ns: i64) -> Result<TastePriorMutateResp, KernelError>`
* `prune_taste_event_dedup(&self, cutoff_ns: i64) -> Result<u64, KernelError>`

### 5. Lexicographic `HAVO`, Reversibility-First Gate, and Taste Rules

* **Active review timer (`Cli`, `Tui`, `Desktop`):** Measure `human_active_review_ms` in `srx-kit` (`FocusTimer` in `crates/srx-kit/src/focus.rs`) with a `30 s` idle cutoff (`human_wait_ms` keeps calendar time). On `Web 0 B JS`, `srxd::handle_review_decide` emits `0x0DF1` with `surface: HavoSurface::WebZeroJs` and `surface_measured = 0`, and excludes those rows from focus medians.
* **Immutable event rollups and escape recording:** `record_havo_event` writes one immutable row per `source_event_id` (`INSERT OR IGNORE`). `query_havo_summary` groups rows by `(task_id, change_id)` at read time (capped at `MAX_HAVO_SUMMARY_ROWS = 50_000`; sets `truncated = true` when hit). It sums numeric deltas per group. It excludes `WebZeroJs` and `p0_p1_escape = 1` rows from focus medians. Cohort soak rows require `verified_outcome_digest IS NOT NULL`. Escape recording runs only on `CMD_HAVO_ESCAPE_RECORD` (`0x0DF5`, `Admin` only). It verifies `review_unit_proofs.repo_id == req.repo_id`. It deduplicates on `source_event_id` in `havo_attention_rollups`. For `AutoVerified` reviews, it calls `record_review_escape_incident` (`crates/srxd/src/review.rs:1086`, actor from `Admin` socket identity). For other tiers, it writes `havo_attention_rollups` and `HavoExtKind::HavoEscape` without a call to `SystemicFaultStreak` (the `RFC-A` autoclear circuit breaker).
* **Lexicographic promotion gate (offline eval harness):** Rank 1 checks safety limits. Require `0` `P-03` bypasses, `0` probabilistic overrides, and `0` `P0/P1` escapes over `30` days (`>= 500` items). Compute `interactive_coverage_ratio = measured_non_web_events / total_non_web_events` across `Cli`, `Tui`, and `Desktop` (separate from `WebZeroJs`). Require `>= 0.80`; return `0.0` if zero non-web rows exist. Rank 2 compares `Control` and `Treatment` offline inside `crates/srx-verify/src/bench.rs` and `eval_runs` (`KERNEL_V15_DDL` offline evaluation table). Use paired median for `human_active_review_ms`. Use paired mean with median check (`median_treatment <= median_control`) for `human_prompt_interrupts` (two-sample `95%` bootstrap CI). If either metric drops by `10%` to `< 15%`, pause promotion. If either metric drops by `< 10%`, stop taste defaults.
* **Taint and epoch gate:** `CMD_TASTE_EVENT_RECORD` (`0x0DF3`) accepts `Client | Admin` only. Input with `TrustRank 0` sets `sessions.tainted = 1` monotonically for that session (per [assurance.md](./assurance.md)). `0x0DF3` checks `sessions.tainted == 0` through `session_id`, checks repository `reset_epoch` in `org_policy_state`, and deduplicates `(repo_root_hash, source_event_id)`. Keys match `"<category>:<normalized_slug>"` in ASCII `[a-z0-9:_-]`. Canonicalize `default_value`. Trim ASCII whitespace. Collapse repeated internal spaces to one space. Reject control, invisible, bidirectional (`BiDi`) characters, `<!--`, `-->`, `\n`, and `\r`. Scan with `LinearSecretMatcher` (`srx-policy` linear-time secret scanner) at both `0x0DF3` write and `0x0DF4` pin. `0x0DF3` sets `Reversible` only when `obligation_kind` is `Some(FormatOnly | DocsOnly)` with a valid `ast_category_ref`; otherwise it fails closed to `HardToReverse` and never downgrades a `HardToReverse` row.
* **Reversibility-first prompt gate:** Only AST-verified `FormatOnly` and `DocsOnly` categories take the `< 1 ms` `Reversible` path. Private-local refactors stay `HardToReverse` in `RFC-H1`. A future RFC may relax this only with a pre-computed `Exact` snapshot and empty `reached_protected_roots`. `P-03` actions, protected paths, and `srx --safe-mode` always stay `HardToReverse`. Batch deferred `HardToReverse` prompts with `ReversibilityPromptBatch` (at most `5` items per batch, which wraps `crates/srx-agent/src/orchestrator.rs::AskQuestionBatch`).

#### Materialized `taste_priors` State Transitions

Emit silent defaults only when `accept_count >= 3`, `reject_count == 0`, `forgotten_ns IS NULL`, and `reversibility == Reversible`. Enforce `MAX_TASTE_PRIORS_PER_REPO = 1_024` (reject new keys when full). `UndoToast.restore_point_id` references the local undo snapshot created on silent apply.

| Current State | Event / Action | Column Updates |
| :--- | :--- | :--- |
| Active (`forgotten_ns IS NULL`) | `Accept` (same `default_value`) | `accept_count += 1`; `reversibility = max_restrictive(old, derived)`. |
| Active | `Accept` (different `default_value`) | `default_value = new`; `accept_count = 1`; keep `reject_count` unchanged. |
| Active | `Reject` (same `default_value`) | `reject_count += 1`. |
| Active | `UndoToast` (same `default_value`) | `reject_count += 1`; `accept_count = accept_count.saturating_sub(1)`. |
| Active | `Reject` / `UndoToast` (different `default_value`) | Return `KernelError::InvalidInput("StaleDefault")`; zero change. |
| Forgotten (`forgotten_ns IS NOT NULL`) | `Accept` / `Reject` / `UndoToast` | Reject update (`KernelError::PolicyDenied`). |
| Any | `Forget` (exempt from taint check) | Set `forgotten_ns = now_ns`. |
| Any | `ResetAll` (exempt from taint check) | Bump `org_policy_state.policy_epoch`; set `accept_count = 0`, `reject_count = 0`, `forgotten_ns = NULL`, `reset_epoch = new_epoch`; keep `pinned_rule_id`. |

`[Pin as repo rule]` derives `session_id` server-side from persisted review context and fails closed if unlinked (never use placeholder `SessionId([0x01; 16])`). It validates `sessions.tainted == 0`, reads `prompt_input_ranks` from `session_nodes.trust_rank` (the session turn table), and computes `proposed_rank = TrustRank::propagate_min(&prompt_input_ranks).min_rank(TrustRank::ToolOutput)` (fail closed if empty or `UntrustedExternal`). Inside `Lane::Serial`, it formats single-line `body` ``- `<decision_key>`: `<default_value>` (pinned)`` with `format_taste_markdown_entry` (`crates/srx-store/src/kernel_db.rs:92-132`). It writes `.srx/taste.md` with ancestor and leaf `O_NOFOLLOW`, a temp file, `fsync`, and atomic rename. It then commits the database row.

### 6. `Lane 0` `Checkers-First` and Unweighted Future-Cost Badges

Store `delivery_mode: DeliveryMode` (`Scratch | Verified`, default `Verified`) in the runtime state of `srx-agent`. Set it with `--delivery-mode scratch|verified`. Make zero DDL changes to `sessions`. Restarts default fail-closed to `Verified`. If an edit touches any `is_review_protected_path` file (defined in `crates/srx-policy/src/paths.rs`), mode switches to `Verified` for the session lifetime. Evaluate `is_review_protected_path` directly on `VerifyRequest::changed_paths`. `TaskKind` (`Feature | Refactor | Bugfix | Regression`) comes from the session task descriptor.

| `DeliveryMode` | `is_review_protected_path` | `TaskKind` | `Checkers-First` Required? |
| :--- | :---: | :--- | :---: |
| `Verified` | `true` | any | Yes |
| `Verified` | `false` | `Bugfix` or `Regression` | Yes |
| `Verified` | `false` | `Feature` or `Refactor` | No |
| `Scratch` | `true` | any (switches to `Verified`) | Yes |
| `Scratch` | `false` | any | No |

* **`Lane 0` execution:** `Lane 0` runs only pure-Rust AST rules under `200 ms` with zero Wasm. In `RFC-H1`, `Checkers-First` uses the built-in `Lane 0` checker map (currently `.md` through `SteLintBackend`). Empty `changed_paths` is trivially covered. General `LocalAstRuleRecord` path scoping postpones to a follow-up. If a changed path matches no active checker that passes, `Lane 0` returns `VerifyError::CheckersFirstMissing { uncovered_paths }`.
* **Future-cost badges (`FutureCostBadgesV1`):** Compute once during review-proof creation inside the `L1`/`L2` `RFC-A` proof producer (`crates/srx/src/review.rs` calling `srx-index` worker, never on `GET /review/<id>`). Store `FutureCostBadgesV1` in `ReviewProofBundleV1` (`REVIEW_UNIT_PROOF_CAS_OWNER_KIND` at `crates/srx-store/src/kernel_db.rs:283`) with zero new CAS owner kinds. Reuse `srx-index::scip::query_reverse_protected_reachability_in_graph` with unchanged `ReverseQueryLimits` (`max_depth = 16`, `max_nodes = 4_096`, `timeout_ms = 500`) so `reverse_fan_out` counts reverse-reachable protected roots. Batch `GixVcsReader::files_churn_30d(&[&str], 2_000, 500)` (distinct commits touching any path in slice), and set `churn_30d = None` on `VcsError::Timeout`. Return `ReviewProofGetV2Resp` on `0x0DD9` only when peers negotiate `EXT_CAP_HAVO_V1`.

### 7. Six-Surface Parity (Minimal Scope)

| Surface | `RFC-H1` Scope | Follow-Up Scope |
| :--- | :--- | :--- |
| `Web 0 B JS` | Add badges, `Partial code index`, `[Pin as repo rule]`, and `[Forget]` on `GET /review/<id>` plus `POST /review/taste/pin` and `POST /review/taste/forget` (reuses CSRF, `Origin`, `Host`, `read_only`, `303` redirect, HTML escape, and `document_headers()` at `crates/srx-web/src/security.rs:168`). Taste reset stays on CLI. | — |
| `CLI` | Add `srx taste show|reset`, `srx --safe-mode`, `--delivery-mode scratch|verified`, badges, `[Pin as repo rule]`, `[Forget]`, and `Partial code index` on `srx review`. | — |
| `TUI` | Add shared `30 s` `FocusTimer` helper in `crates/srx-kit/src/focus.rs`. | Wire `TUI` views and timer hooks. |
| `Desktop` | Share `FocusTimer` helper in `crates/srx-kit/src/focus.rs`. | Wire `Desktop` views and timer hooks. |
| `Mobile` | Zero changes to `SRX_MOBILE_ABI_VERSION = 1`. | Read-only badges via `ReviewProofGetV2Resp` (`0x0DD9`). |
| `TV` | Read-only projection contract; `inv-havo-2` blocks all mutations. | Wire `TV` wallboard view. |

## Non-Functional Requirements

* **Security and privacy:** Map `SocketPlane::{Client, Worker, Admin}` to Cedar `context.actorPlane` (`"Client"`, `"Worker"`, `"Admin"`). `srxd` binds `Srx::Agent` for agent-proxied `Client` calls and `Srx::User` for direct human CLI/UI calls. Add `inv-havo-1` to deny taste writes and escape backfill from `Agent`, `Worker`, `Plugin`, and unverified or revoked `Peer` (aligned with `inv-review-2`). Add `inv-havo-2` to deny mutations from `TvKiosk`, `KioskViewer`, and `Observer` per `inv-review-3` (forbids read-only peer mutations). Add `inv-havo-3` to require `context.actorPlane == "Admin"` on `BackfillHavoEscape` only. Require `sessionTainted == false` on `RecordTasteEvent` and `PinRule` (exempt `Forget` and `ResetAll`). Scrub `default_value` with `LinearSecretMatcher` at `0x0DF3` write and `0x0DF4` pin.
* **Performance and bounds:** Keep `Lane 0` under `200 ms` with zero Wasm. Keep `taste_priors` lookup under `1 ms` (`O(1)`). Keep `srxd` idle RSS under `50 MiB` (`> 45 MiB` freezes release promotion) and `query_havo_summary` capped at `MAX_HAVO_SUMMARY_ROWS = 50_000`.
* **Migration and rollback:** Use current `try_cow_clone_pre_ddl_backup` and `VACUUM INTO ?1` fallback (`crates/srx-store/src/kernel_db.rs:710-720`). Keep `.pre-v20.bak` at mode `0600` with `sync_all()` for `>= 24 h`. Leave backup code unchanged. Keep `srx --safe-mode` as the runtime kill switch if paired reduction in either metric falls below `10%`.
* **Observability:** Emit five keys in `AdeSpanEvent.attrs` with `EXT_TAG_TRACE_CTX` and OTLP `intValue` strings. Keys: `srx.havo.active_review_ms`, `srx.havo.prompt_interrupts`, `srx.havo.policy_approvals_shown`, `srx.havo.assumptions_overridden`, and `srx.havo.verified_outcomes_merged` (count of merged outcomes). Stamp them server-side in `crates/srx-telemetry/src/scrub.rs` after the `"srx."` drop loop as `scrub.rs:51, 99` does for `stamp_policy_applied`. Leave `srx-telemetry::ring::DiagTopReport` and `DiagBundleV1` unchanged.

## Alternatives Considered

### Alternative A: Single 18-Capability RFC

* **Pros:** One review covers all `Vyuha` items.
* **Cons:** Can exhaust `CapFlags` (`13` bits left) and opcodes. Couples Track A work to `>= 64 GiB` GPUs and `shulni`.
* **Decision:** Reject. Ship `RFC-H1` and postpone `Checkpoint 0C`, `RFC-H1B`, `RFC-H1C`, `RFC-H2`, `RFC-H3`, and `RFC-H4`.

### Alternative B: Self-Host Kernel Promotion Inside `RFC-H1`

* **Pros:** Tests self-hosting earlier.
* **Cons:** Changes to `crates/srx-verify` during self-host verification break `P-04` and require a trusted external bootstrap binary.
* **Decision:** Reject. Move to `Checkpoint 0C`.

### Alternative C: Scalar `HAVO` Metric and Prompts on All Choices

* **Pros:** One metric and no `taste_priors` table.
* **Cons:** Can create an incentive for weak checks (`P-04`). Prompts on reversible choices interrupt developers without a safety benefit.
* **Decision:** Reject. Keep lexicographic `HAVO` and reversibility-first prompts.

### Alternative D: Immediate `Lane 1` `.wasm` Checker Lifecycle (`checker_library_stats`)

* **Pros:** Tracks `.wasm` quarantine rates from day one.
* **Cons:** Zero production `srx_eval_v1` checkers exist yet. Adds `0x0DF6..=0x0DF7`, `EXT_CAP_CHECKER_LIB_V1`, cross-DB approval lookup, and `14`-day bucket blobs before any `.wasm` checker runs in production.
* **Decision:** Reject. Postpone to `RFC-H1C` after a real `.wasm` checker suite runs.

### Alternative E: Shared Disk or `mmap` KV Caches on `16 GiB` Laptops

* **Pros:** Lowers repeated prompt latency.
* **Cons:** Breaks `StickyCredentialPool` (per-agent credential isolation), exceeds the `6 GiB` `Tier B` slot in `P-13`, increases NVMe I/O, and can leak untrusted `TrustRank 0` data across sandboxes.
* **Decision:** Reject.

### Alternative F: Optimistic Concurrency Control (`OCC`) Across `srx-index`

* **Pros:** Narrower lock scope on parallel reads.
* **Cons:** `srx-index::scip` returns `Partial` on macros and blanket trait implementations. Adds retries without safety proof.
* **Decision:** Reject. Keep `Tier 0` and `Tier 1` conflict counters.

### Alternative G: `CohortArm` and `DiagTopReport` Changes in `L0`

* **Pros:** Exposes A/B arms and counters inside daemon RPCs.
* **Cons:** Leaves unused rollout fields in permanent `no_std` DTOs and DDL. `DiagTopReport` (`L3`, `deny_unknown_fields`) creates prohibited upward edges and breaks `N-1..=N-4` clients.
* **Decision:** Reject. Compute cohorts offline in the eval harness and keep `DiagTopReport` frozen.

### Alternative H: `'__meta__'` Sentinel Row in `taste_priors`

* **Pros:** Avoids a read from another table.
* **Cons:** Forces placeholder `NOT NULL CHECK` values and a special-case filter in every reader.
* **Decision:** Reject. Reuse `org_policy_state` (`KERNEL_V8_DDL`) under `org_scope = 'taste:<hex(repo_root_hash)>'`.

### Alternative I: Weighted Future-Cost Score Gate

* **Pros:** One number to gate merges.
* **Cons:** Re-introduces composite score gates, hides unit mismatches (`ms`, `MiB`, commits), and can cause developers to split commits to lower the score.
* **Decision:** Reject. Show unweighted `FutureCostBadgesV1` only.

### Alternative J: Put New `RFC-H1` Read RPCs on `Lane::Control` or Add `Lane::Havo`

* **Pros:** Isolates reads from `Lane::Review`.
* **Cons:** `crates/srxd/src/rpc_lanes.rs` already maps `15` commands onto `Lane::Control` (`CONTROL_LANE_PERMITS = 4`). Adding a `20th` lane (`Lane::Havo`) before contention measurements adds complexity without measured need.
* **Decision:** Reject. Use `Lane::Review` for reads and `Lane::Serial` for writes.

## Risks & Limits

| Risk | Trigger | Impact | Mitigation |
| :--- | :--- | :--- | :--- |
| `0x0DF5` escape skips `SystemicFaultStreak` | Escape recorded only in `havo_attention_rollups` | `AutoVerified` remains enabled instead of failing closed | Deduplicate on `source_event_id` and call `record_review_escape_incident` for `AutoVerified` reviews inside `0x0DF5`. |
| Unwanted silent defaults | Taste prior drifts after change | Unwanted format edits | Restrict silent defaults to `FormatOnly` and `DocsOnly`. Keep `reject_count` sticky until `ResetAll`. Keep `UndoToast` active. Check `srx --safe-mode`. |
| Secret pasted into `default_value` | Sensitive text passed to `0x0DF3` or `0x0DF4` | Secret stored in `taste_priors` or `.srx/taste.md` | Scan with `LinearSecretMatcher` and reject `BiDi`, control, `<!--`, `-->`, `\n`, and `\r` at both `0x0DF3` write and `0x0DF4` pin. |
| Incomplete `SCIP` graph | Macro or blanket trait implementation | Under-counted `reverse_fan_out` | Store `reverse_truncated` and `graph_completeness`; render `Partial code index` next to `reverse_fan_out`. |
| `Web 0 B JS` focus gap | `script-src 'none'` blocks idle-cutoff timers | Bias in median focus rollups | Set `surface_measured = 0` server-side on `HavoSurface::WebZeroJs`. Gate `interactive_coverage_ratio >= 0.80` on `Cli`, `Tui`, and `Desktop`. |
| `Lane::Review` contention | Frequent `HAVO` reads share `2` permits | Slower review UI loads | Bound `MAX_*` page sizes and add `(repo_id, created_ns)` and `(review_id)` indexes. |
| `Lane::Serial` pin latency | File write inside `0x0DF4` lock | Brief pause on serial writes | Use bounded temp file, `fsync`, and atomic rename inside `Lane::Serial` for rare manual pins. |
| Migration rollback | Disk full or crash during `v20 -> v21` | Corrupt or unreadable kernel database | Keep `.pre-v21.bak` through CoW clone or `VACUUM INTO ?1` (`0600`, `sync_all()`, `>= 24 h`). |

## Research Evidence Base

*Relation labels:* `adopt` = use the published mechanism directly; `threat` = mitigate the documented failure mode; `validate` = align design thresholds with published evidence.

| Paper | Relation | Domain | Application in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Micro-kernel isolation supports the `< 50 MiB` idle RSS budget for `L0` `srxd` with lazy workers. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` deny-wins policy governs taste writes, escape recording, and peer permissions. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` separates trusted control flow from `TrustRank 0` inputs. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Risks of metric manipulation require strict Rank 1 safety limits before Rank 2 optimization. |
| [`2512.15374v3`](https://arxiv.org/abs/2512.15374v3) | `validate` | [memory](../research/memory.md) | `SCOPE` guides zero-gradient AST rule capture and deterministic taste priors. |

## Baseline References

* Ecosystem roadmap: [vyuha.md](./vyuha.md) and review baseline [review.md](./review.md).
* Source anchors: [ddl.rs](../crates/srx-store/src/ddl.rs), [kernel_db.rs](../crates/srx-store/src/kernel_db.rs), [audit_db.rs](../crates/srx-store/src/audit_db.rs), [outbox.rs](../crates/srx-store/src/outbox.rs), [audit.rs](../crates/srx-kernel/src/audit.rs), [version.rs](../crates/srx-proto/src/version.rs), [rpc_lanes.rs](../crates/srxd/src/rpc_lanes.rs), [review.rs](../crates/srxd/src/review.rs), [paths.rs](../crates/srx-policy/src/paths.rs), [local_rules.rs](../crates/srx-policy/src/local_rules.rs), [srx-policy/src/lib.rs](../crates/srx-policy/src/lib.rs), [srx.cedarschema](../crates/srx-policy/schema/srx.cedarschema), [scip.rs](../crates/srx-index/src/scip.rs), [refinery.rs](../crates/srx-vcs/src/refinery.rs), [bench.rs](../crates/srx-verify/src/bench.rs), [review_proof.rs](../crates/srx-verify/src/review_proof.rs), [eval_v1.rs](../crates/srx-wasm/src/eval_v1.rs), [ring.rs](../crates/srx-telemetry/src/ring.rs), [scrub.rs](../crates/srx-telemetry/src/scrub.rs), [server.rs](../crates/srx-web/src/server.rs), [security.rs](../crates/srx-web/src/security.rs), and [tools/srx-xtask/src/bench.rs](../tools/srx-xtask/src/bench.rs).

## Detailed Implementation Plan

All changes stay inside the `44` Track A crates with zero upward Cargo edges and zero sibling repository dependencies (`shulni`, `prangri`, `mandrh`). Crate layers match `tools/srx-xtask/src/arch.rs`.

### Phase 0 — Entry Gate (Must Close Before Phase 1A)

#### 1. `adr/0038-frontier.md` (`Modify`), `adr/README.md` (`Modify`), and `features/ledger.yaml` (`Modify`)

* **Proposed Changes:** Run `cargo xtask bench cuj1 --out .srx/bench/cuj1-baseline.json --json`. Run `cargo xtask bench cagebench --require-cagebench`. Record the receipt hashes in `adr/0038-frontier.md`. Promote `ADR-0038` to `Accepted` after all `9` `Tier 1` tests pass. Update `adr/README.md`. In `features/ledger.yaml` (feature catalog ledger), update the `RFC-H1` `items[]` fields (`status`, `sharbh_spec`, `summary`, `decision_note`).

#### 2. Predecessor RFCs (`External Prerequisite`)

* **Prerequisites:** `RFC-B` ([contracts.md](./contracts.md), `KERNEL_V17_DDL` = `87`) is on `main` (`7583cadf2`). `v18` (`88`, `371d9e53e`) and `RFC-C1` ([repro.md](./repro.md), `KERNEL_V19_DDL` = `89`, `cf9599d30`) are on `main`. Rebase `RFC-H1` onto `v19`.

### Phase 1A — `L0` and `L1` Core Contracts

#### 3. `crates/srx-proto/src/havo.rs` (`Create`), `crates/srx-proto/src/version.rs` (`Modify`), and `crates/srx-proto/src/lib.rs` (`Modify`)

* **Proposed Changes:** In `havo.rs`, add Section 3 DTOs, `DeliveryMode`, `TaskKind`, `EscapeSeverity`, `MAX_*` constants, `TastePriorListResp`, and `ReviewProofGetV2Resp`. Use `#![cfg_attr(not(feature = "std"), no_std)]` with `alloc`. Leave `ReviewProofGetResp` (`review.rs:879`) unchanged. In `version.rs`, add `EXT_CAP_HAVO_V1` and `HAVO_RANGE_START..=HAVO_RANGE_END` (`0x0DF0..=0x0DF5`). Add a comment in `version.rs` that marks `0x0BE0..=0x0BFF` for `srx-dream`. Re-export `havo` in `lib.rs`.

#### 4. `crates/srx-kernel/src/audit.rs` (`Modify`) and `crates/srx-kernel/src/lib.rs` (`Modify`)

* **Proposed Changes:** In `lib.rs:33-35`, re-export `parse_json_no_duplicate_keys` and `MAX_JSON_DEPTH` from `srx_policy`. In `audit.rs`, extract `extract_namespaced_ext_jcs(ext_jcs, key)` and `merge_namespaced_ext_jcs(ext_jcs, key, value, max_bytes)`. Make them reject duplicate JSON keys and extension key collisions. Migrate `FinOpsExtV1`, `ReviewProofExtV1`, and `AssuranceExtV1` to `merge_namespaced_ext_jcs`. Define `HAVO_EXT_JCS_KEY`, `HAVO_EXT_SCHEMA_VER`, `MAX_HAVO_EXT_JCS_BYTES = 2048`, `HavoExtV1`, `HavoExtKind`, and `HavoExtV1::validate()`.

#### 5. `crates/srx-policy/schema/srx.cedarschema` (`Modify`), `crates/srx-policy/policies/baseline.cedar` (`Modify`), `crates/srx-policy/src/engine.rs` (`Modify`), and `crates/srx-policy/src/lib.rs` (`Modify`)

* **Proposed Changes:** In `srx.cedarschema`, use `ValidationMode::Strict`. Add `4` `SecurityContext` fields: `actorPlane: String`, `sessionTainted: Bool`, `isReadonlyPeer: Bool`, and `decisionReversibility: String`. Add `6` `Srx::Action` entries (`appliesTo` `[User, Agent, Worker, Plugin, Peer]` on `[Repo, File]`): `ReadHavoSummary`, `ReportHavoSample`, `BackfillHavoEscape`, `ListTastePriors`, `RecordTasteEvent`, and `MutateTastePrior`. Set current callers and the `11` `evaluate_with_*` wrappers (`engine.rs:1485-1780`) to `""`, `false`, `false`, and `"HardToReverse"`. In `baseline.cedar`, add `inv-havo-1..3` (scope `inv-havo-3` to `BackfillHavoEscape`). Append the `4` write actions to `inv-9-plan-explore-readonly` (forbids writes in `Plan`/`Explore` mode). Add `HavoPolicyContext` (`Default`) and `CedarPolicyEngine::evaluate_with_havo_attrs(...)` in `engine.rs`. Re-export `HavoPolicyContext` in `lib.rs`. Leave `LocalRuleState` in `srx-proto` and `local_rules.rs` unchanged.

#### 6. `crates/srx-store/src/ddl.rs` (`Modify`), `crates/srx-store/src/kernel_db.rs` (`Modify`), `crates/srx-store/src/audit_db.rs` (`Modify`), and `crates/srx-store/src/lib.rs` (`Modify`)

* **Landed Changes (`2883a02bc`):** Do not add `srx-policy` to `crates/srx-store/Cargo.toml`. In `ddl.rs`, advanced `KERNEL_SCHEMA_VERSION` from `20` to `21` (`KERNEL_V21_USER_VERSION = 21`, `KERNEL_V21_TABLE_COUNT = 94`, no `IF NOT EXISTS`). Added `havo_attention_rollups`, `taste_priors`, `taste_event_dedup`, and `trg_org_policy_state_taste_monotonic`. In `kernel_db.rs`, updated DDL concatenation for new databases. Added the `v20 -> v21` migration step in `KernelStore::init`. Implemented the Section 4 `KernelStore` methods (mapping taste errors to `KernelError::PolicyDenied` or `KernelError::InvalidInput`). In `audit_db.rs`, updated `normalize_ext_jcs` (`2855-2880`) and `append_idempotent` to call `srx_kernel::parse_json_no_duplicate_keys` with `srx_kernel::MAX_JSON_DEPTH`. Used top-level key lookup instead of `.contains(...)`. Validated `HAVO_EXT_JCS_KEY` and preserved non-colliding sibling keys generically. Left `try_cow_clone_pre_ddl_backup`, `VACUUM INTO ?1`, `outbox.rs`, and `format_verify_receipt_pointer_ext_jcs` unchanged. Re-exported `KERNEL_V21_DDL`, `KERNEL_V21_TABLE_COUNT`, `KERNEL_V21_USER_VERSION`, and new types in `lib.rs`.

#### 7. `crates/srx-agent/src/decision.rs` (`Modify`) and `crates/srx-agent/src/lib.rs` (`Modify`)

* **Proposed Changes:** In `decision.rs`, add `DecisionCategory { FormatOnly, DocsOnly, PrivateRefactor, Other }` and `DecisionRequest` (`category`, `changed_paths`, `ast_category_ref: Option<[u8; 32]>`, `graph_completeness`, `reached_protected_roots`, `task_kind`). Add `pub fn classify_reversibility(req: &DecisionRequest, safe_mode: bool) -> Reversibility`. Add `UndoToast { restore_point_id, decision_key, default_value }`. Add `ReversibilityPromptBatch::chunk_into_batches(items: Vec<DecisionRequest>) -> Vec<AskQuestionBatch>` (`<= 5` items per batch; `["Approve", "Reject"]` options; `AskQuestionBatch::validate` has no cap). Store session `DeliveryMode` (default `Verified`). Lock it to `Verified` for the session lifetime when a path matches `is_review_protected_path`. Re-export the new items in `lib.rs`.

#### 8. `crates/srxd/src/havo.rs` (`Create`), `crates/srxd/src/review.rs` (`Modify`), `crates/srxd/src/rpc_lanes.rs` (`Modify`), `crates/srxd/src/server.rs` (`Modify`), and `crates/srxd/src/lib.rs` (`Modify`)

* **Proposed Changes:** In `rpc_lanes.rs`, route reads (`0x0DF0`, `0x0DF2`) to `Lane::Review` and writes (`0x0DF1`, `0x0DF3`, `0x0DF4`, `0x0DF5`) to `Lane::Serial`. In `server.rs`, negotiate `EXT_CAP_HAVO_V1` in `EXT_TAG_CAP_EXT_V2`. Deny `SocketPlane::Worker` on `0x0DF0..=0x0DF5`. Return `ReviewProofGetV2Resp` on `0x0DD9` when `EXT_CAP_HAVO_V1` is active. In `review.rs`, add `#[serde(default, skip_serializing_if = "Option::is_none")] pub future_cost: Option<FutureCostBadgesV1>` on `ReviewProofBundleV1`. Add `havo_v1_negotiated: bool` to `handle_review_proof_get`. Emit `0x0DF1` (`HavoSurface::WebZeroJs`) inside `handle_review_decide`. In `havo.rs`, implement the `6` handlers. Server-derive `Reversible` on `0x0DF3`. Run `temp + fsync + rename` (ancestor and leaf `O_NOFOLLOW`) inside `Lane::Serial` on `0x0DF4` before the DB commit. Schedule `prune_taste_event_dedup` at daemon startup and every `24 h`. Re-export `havo` in `lib.rs`.

### Phase 1B — Verification, Telemetry, Surfaces, Tests, and Docs

#### 9. `crates/srx-verify/src/types.rs` (`Modify`) and `crates/srx-verify/src/engine.rs` (`Modify`)

* **Proposed Changes:** In `types.rs`, add `#[serde(default)] pub delivery_mode: DeliveryMode` and `#[serde(default)] pub task_kind: TaskKind` on `VerifyRequest` (imported from `srx-proto`). Add `VerifyError::CheckersFirstMissing { uncovered_paths: Vec<String> }`. Update affected `VerifyRequest` constructors. In `engine.rs`, keep `Lane 0` under `200 ms` with pure-Rust AST rules only. Enforce the Section 6 `Checkers-First` matrix using the built-in `Lane 0` map (`.md` via `SteLintBackend`). Return `VerifyError::CheckersFirstMissing` for uncovered scopes.

#### 10. `crates/srx-vcs/src/gix_reader.rs` (`Modify`), `crates/srx-vcs/src/refinery.rs` (`Modify`), and `crates/srx-vcs/src/lib.rs` (`Modify`)

* **Proposed Changes:** In `gix_reader.rs`, add `GixVcsReader::files_churn_30d(&self, paths: &[&str], max_commits: usize, timeout_ms: u64) -> Result<u32, VcsError>` (distinct commits touching any path in `paths`, `max_commits = 2_000`, `timeout_ms = 500`, `VcsError::Timeout` on timeout). Use hardened fallback `git log --since=30.days -n 2000 --format=%H -- <paths>` for SHA-256 or `reftable`. In `refinery.rs`, increment atomic `TIER01_LEAF_CONFLICTS_TOTAL` inside `evaluate_tier0_conflicts` (`refinery.rs:823`). Re-export `tier01_leaf_conflicts_total() -> u64` in `lib.rs`. Reuse `ReverseQueryLimits` (`max_depth = 16`, `max_nodes = 4_096`, `timeout_ms = 500`) in `crates/srx-index/src/scip.rs` unchanged.

#### 11. `crates/srx-telemetry/src/otlp.rs` (`Modify`) and `crates/srx-telemetry/src/scrub.rs` (`Modify`)

* **Proposed Changes:** Keep all `9` `SpanBucket` variants and `ring::DiagTopReport` unchanged. Add `pub struct HavoSpanMetrics` with the `5` numeric fields. Add additive `scrub_span_event_with_havo` in `scrub.rs` and `map_span_to_otlp_json_with_havo` in `otlp.rs` (current 3-argument functions forward `None`). Reserve `+ 5` slots against `MAX_SPAN_ATTRS` when `Some`. Stamp the `5` `srx.havo.*` keys after the `"srx."` drop loop in `scrub.rs`. Add explicit `intValue` match arms in `otlp.rs:81-86`.

#### 12. `crates/srx/src/main.rs` (`Modify`), `crates/srx/src/havo.rs` (`Create`), `crates/srx/src/review.rs` (`Modify`), `crates/srx-kit/src/focus.rs` (`Create`), `crates/srx-kit/src/lib.rs` (`Modify`), `crates/srx-web/src/review.rs` (`Modify`), `crates/srx-web/src/server.rs` (`Modify`), and `crates/srx-web/src/daemon.rs` (`Modify`)

* **Proposed Changes:** In `crates/srx/src/main.rs`, extend `Cli::safe_mode` to disable taste defaults and probabilistic heuristics. Add `--delivery-mode` (`scratch|verified`, default `verified`, `ValueEnum`). Add `Taste` inside `#[command(flatten)]` `AgentCommands` (`srx taste show|reset` with `--repo`, `--state-dir`, `--include-forgotten` on `show`, `--json`). Add CLI handlers in `crates/srx/src/havo.rs`. Extend `crates/srx/src/review.rs` with badges, `[Pin as repo rule]`, `[Forget]`, `Partial code index`, and proof-worker call for `FutureCostBadgesV1`. In `crates/srx-kit/src/focus.rs`, add `FocusTimer { idle_cutoff_ms: u64, active_ms: u64, last_input_ns: Option<i64> }` (`new(30_000)`, ignore `now_ns < last_input_ns`, `finish(now_ns)` adds clamped trailing interval). Re-export `FocusTimer` in `crates/srx-kit/src/lib.rs`. In `crates/srx-web/src/review.rs`, add `future_cost: Option<FutureCostBadgesV1>`, `taste_priors: Vec<TastePriorV1>`, `repo_root_hash: [u8; 32]`, and `expected_reset_epoch: u64` to `ReviewDetailPageModel`. Add IPC helpers in `crates/srx-web/src/daemon.rs`. In `crates/srx-web/src/server.rs`, route `POST /review/taste/pin` and `POST /review/taste/forget` with form fields `review_id`, `csrf_token`, `repo_root_hash`, `decision_key`, `expected_reset_epoch`, and optional `pinned_rule_id`. Redirect `303 See Other` to `/review/<review_id>` and reuse [review.md](./review.md) security checks (`document_headers()` at `security.rs:168`).

#### 13. Test Suites (`Create` / `Modify`)

* **Current pinned suites (`Modify` — update `KERNEL_V20_*` to `KERNEL_V21_*` = `94` tables):**
  * `crates/srx-store/tests/schema_freeze.rs` (keep historical `v6` test name; add `KERNEL_V17..V21_USER_VERSION` assertions on line `32` and new tables in `required`)
  * `crates/srx-store/tests/kernel_v16.rs` (update `PRAGMA user_version = 20` to `22` on line `96`, and `KERNEL_V16_*` in `migration_backup_path_for` on line `87` to `KERNEL_V21_*`)
  * `crates/srx-store/tests/v2_migration.rs` (`TABLE_COUNT` only); `mesh_broker_v7.rs`, `quota_pool_v9.rs`, `opencode_v10.rs`, `ptc_checkpoints_v11.rs`, `roam_v12.rs`, `worktree_leases_v13.rs`, `kernel_v14.rs`, `kernel_v15.rs`, `kernel_v17.rs`, `kernel_v18.rs`, and `kernel_v19.rs` update both `USER_VERSION` and `TABLE_COUNT` (plus `migration_backup_path_for`)
  * `crates/srxd/src/rpc_lanes.rs` (`moved_commands_map_to_their_lanes`)
* **New and extended tests:**
  * `crates/srx-store/tests/kernel_v21.rs` (`Create`): Test the `v20 -> v21` migration, `VACUUM INTO ?1` fallback, and `trg_org_policy_state_taste_monotonic`. Test SQLite `CHECK` constraints (`override_kind`, `p0_p1_escape`, `obligation_kind`, `forgotten_ns`). Test that `ext_jcs` holds four keys and rejects duplicate keys.
  * `crates/srx-store/tests/taste_priors.rs` (`Create`): Test `org_policy_state` bootstrap and `reset_epoch`. Check silent defaults off at `accept_count = 2` and on at `3`. Test that `reject_count` stays set on an alternate `default_value` `Accept`. Test `StaleDefault`, `forgotten_ns`, `LinearSecretMatcher` on write, `<!--`/`-->` rejection, deduplication, and `UndoToast` rollback.
  * `crates/srxd/tests/havo_rpc.rs` (`Create`): Test `Worker` denial on `0x0DF0..=0x0DF5` and `Admin`-only `0x0DF5` idempotency. Test `Agent | Plugin` denial on taste writes and `Peer` parity. Test that tainted sessions allow `Forget` and `ResetAll`. Test `ReviewProofGetV2Resp` vs `ReviewProofGetResp` framing on `0x0DD9`. Verify `inv-havo-1..3` and `inv-9-plan-explore-readonly`.
  * `crates/srx-verify/tests/checkers_first.rs` (`Create`): Test the `DeliveryMode` × `protected_path` × `TaskKind` matrix, session-lifetime `Scratch -> Verified` switch, and `VerifyError::CheckersFirstMissing`.
  * `crates/srx-telemetry/tests/havo_otlp.rs` (`Create`): Test the `5` `srx.havo.*` keys, the `intValue` string format, `+ 5` slot reservation, and the server-side stamp in `scrub_span_event_with_havo`.
  * `crates/srx-web/tests/review_web_e2e.rs` (`Modify`): Test `POST /review/taste/pin`, `POST /review/taste/forget`, CSRF checks, `read_only`, `document_headers()`, `303` redirects, and server-derived `surface_measured = 0`.

#### 14. `design/attention.md` (`Modify`), `design/README.md` (`Modify`), `adr/0045-attention.md` (`Create`), `adr/0041-schema.md` (`Modify`), `adr/README.md` (`Modify`), and `.srx/ste-glossary.toml` (`Modify`)

* **Landed Status:** Aligned `design/attention.md` and `design/README.md` with merged code (`2883a02bc`, `4216cb0eb`, `dcc080f4c`, `346f65209`, `7b4c980ac`). Created [adr/0045-attention.md](../adr/0045-attention.md) (`Status: Accepted`; `0044` was taken by Multica [ADR-0044](../adr/0044-multica.md)). Registered `ADR-0045` in `adr/README.md`. Added `v20` (`91` tables) and `v21` (`94` tables) to `adr/0041-schema.md`. Registered `HAVO`, `ADEMark`, `Checkers-First`, `TwoHalvesLivenessReceipt`, `CapFlags`, `Lane 0`, `Lane 1`, `Lane 2`, `Web 0 B JS`, and `Track B` in `.srx/ste-glossary.toml`.

### Verification Plan

Run every gate below before you mark `RFC-H1` complete:

1. **Workspace checks:**
   * `cargo fmt --all --check`
   * `cargo clippy --workspace --all-targets -- -D warnings`
   * `cargo test --workspace`
   * `cargo xtask arch check --strict`
   * `cargo xtask docs sync && cargo xtask docs check`
   * `cargo xtask research check`
   * `cargo xtask validate`
2. **Performance gates:** Run the unmodified `cargo xtask bench cuj1` suite as a regression gate. Require `srxd < 50 MiB` idle RSS. Idle RSS `> 45 MiB` freezes release promotion. Require all `24` `cagebench` probes to pass, `0` canary leaks, and a benign abort rate `<= 2%`. Keep aggregate RAM `<= 12 GiB` and active compile leases `<= 2` (`P-13` laptop budget).
3. **Offline cohort soak (`30` days):** Evaluate at least `500` items in the offline eval harness (`crates/srx-verify/src/bench.rs` and `eval_runs`). Require `0` `P-03` bypasses, `0` probabilistic overrides of deterministic checks, and `0` `P0/P1` escapes. Require `interactive_coverage_ratio >= 0.80` on `Cli`, `Tui`, and `Desktop`.
4. **Promotion decision:** The cohort passes when paired median `human_active_review_ms` and paired mean `human_prompt_interrupts` both drop by `>= 15%` and `median_treatment <= median_control`. If either metric drops by `10%` to `< 15%`, pause promotion until the root-cause review completes. If either metric drops by `< 10%`, disable taste defaults.
