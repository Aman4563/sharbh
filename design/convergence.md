# Sharbh Vyuha v0.1.0 Convergence Architecture (`ADR-0040`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** 2026-12-28
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Master Architecture](./architecture.md) | [Five-Layer Architecture](./rings.md) | [Release Roadmap](./roadmap.md) | [Sharbh Vyuha](./vyuha.md) | [Frontier Brief](./frontier.md) | [Enterprise Architecture](./enterprise.md) | [ADR-0001](../adr/0001-ui.md) | [ADR-0008](../adr/0008-microvm.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0038](../adr/0038-frontier.md) | [Workspace Rules](../AGENTS.md)

--------------------------------------------------------------------------------

## Overview

This document defines the bounded **Option B** convergence architecture for `v0.1.0` across all four **Sharbh Vyuha** repositories (`Sharbh`, `Mandrh`, `Prangri`, and `Shulni`). It closes every verified functional gap against `next-gen-ade-v1-spec.md` while keeping all four clean-room architecture walls intact.

This design proposes `ADR-0040`, which amends **only** Decision #2 of [ADR-0034](../adr/0034-rings.md) (`v0.1.0` release scope expands from `21` crates to all `44` workspace crates) and amends [ADR-0008](../adr/0008-microvm.md) to unify `Tier1MicroVm` providers behind `SandboxProvider`. It preserves [ADR-0001](../adr/0001-ui.md) (`gpui` desktop default), [ADR-0009](../adr/0009-shulini.md) (Track A pure-Rust wall), [ADR-0033](../adr/0033-mandrh.md) (one-way `mandrh -> sharbh` consumption), [ADR-0034](../adr/0034-rings.md) Decision #1 (`L0`–`L4` monotonic crate DAG with `0` upward edges), and Principles `P-01` through `P-15`.

Six structural rules define the converged `v0.1.0` release:

1. **Lazy `L2`–`L4` worker fleet:** `srxd` (`L0`, `<50 MiB` idle RSS) stays a small micro-kernel and spawns `L2`–`L4` workers (`srx-index`, `srx-mcp`, `srx-verify`, `srx-oracle`, `srx-collab`, `srx-bots`, `srx-wasm`, `srx-cluster`) on demand over `srx-proto` IPC.
2. **Wire-ABI diamond for `Mandrh`:** `srx-sandbox` drives out-of-process `Mandrh` Firecracker (`mn-vmm` / `mn-attest`) over `0x0D90..=0x0D9F` RPC alongside `Interop` macOS VZ/`apple/containerization` and Windows `nvx`. `mandrh/sharbh-binaries.lock` stays downstream of released `sharbh` tags.
3. **Dual-host `StranglerSeam` for `Prangri`:** `srx-ui` ships `gpui 0.3.x` as the default `120 Hz` GPU desktop editor and co-ships `Prangri` (`SRX_GUI_BACKEND=prangri`, `srx-sbc`, `pn-web`) over `srxd` IPC + `srx-kit`. `Prangri` becomes the default only after a measured `120 Hz` GPU compositor beats `gpui`.
4. **WASI 0.3 lane for `Shulni`:** Compiled `.sn` leaf checks, UI modules, and deterministic eval workloads run inside `L4` `srx-wasm` (`wasmtime 48.0.12`) via `shulni/crates/srx-sn/src/wasm.rs`. Standard `cargo build` needs zero C11/C23 compilers.
5. **Dual-mode state boundary:** Local `L0` `srxd` stays `100%` SQLite-only (`Local Solo Mode` plus `14 d` `BlindMailbox` relay). Optional `L4` `srx-cluster` adds a PostgreSQL HA `StateSyncAdapter` for `Always-On Team/CI Mode`.
6. **Software GA decoupled from hardware labs:** Software `v0.1.0` GA ships across `vyuha-manifest.yaml` on 3-OS CI plus signed `ADEMark` and `cagebench` Track B receipts. Physical hardware labs (`G14`, `RP2350`/`G2`, KVM UKI + `DEF-MN-02`, `120 Hz` GPU `Prangri`) publish signed `Hardware-Certified` `0.1.x` badges independently.

## The Problem

A direct comparison of the four Vyuha repositories (`sharbh`, `mandrh`, `prangri`, `shulni`) against `next-gen-ade-v1-spec.md` and a seven-lens codebase audit expose eight concrete product and engineering gaps:

1. **Fragmented `v0.1.0` supervision loop:** Under [ADR-0034](../adr/0034-rings.md), `v0.1.0` ships only `21` CLI/TUI crates and defers desktop (`srx-ui`), code graph (`srx-index`), on-demand MCP (`srx-mcp`), blind holdouts (`srx-oracle`), mobile/web, bots, intent-grouped review (`ADE-06`), and semantic merge (`ADE-02`) to `v0.2.0`–`v0.4.0`.
2. **Unwired `Tier1MicroVm` and cross-OS sandbox gaps:** `crates/srx-sandbox/src/provider.rs` returns `PlatformMismatch` on `SandboxTier::Tier1MicroVm` and `suspend()`/`resume()`. `srxd` does not dispatch reserved `0x0D90..=0x0D9F` opcodes yet. `probe.rs` has no execution driver for macOS `apple/containerization` and no probe or driver for Windows `nvx`. `mandrh/crates/mn-vmm/src/fc_launch.rs` is only a `250 ms` smoke probe, and twin-VM `PRNG` reseed (`DEF-MN-02`) remains unverified.
3. **No unified `ReviewUnit` or turn-boundary semantic conflict guard:** `VerificationEnvelope`, `srx-audit.db`, `HeadlessDiffReview`, `AnchoredReviewComment`, and `srx-index::scip` exist as separate pieces. No unified `ReviewUnit` binds `intent_groups[]`, `semantic_conflicts[]`, `receipt_ids[]`, and persistent `dismissed_feedback[]`. `LocalRefineryQueue` runs textual `git merge-tree` only.
4. **Incomplete two-way SDLC connectors and sleeping-laptop state gap:** `crates/srx-bots/src/lib.rs` restricts webhooks to `('srx','github','slack','stripe')` and lacks Linear, Jira, CI, Sentry, and Datadog connectors. Pure P2P `iroh` + `loro` cannot receive external webhooks while a laptop sleeps or enforce linearizable team spend and oracle caps across multi-replica K8s pods.
5. **Unwired `L2`–`L4` stubs:** `srx-collab-worker` sleeps in a `50 ms` loop with hardcoded `[1u8; 32]`, and `srx-dream` runs `--self-test` only.
6. **Wire, schema, and linter ceiling limits:** `CapFlags` (`u64`) uses `48` of `64` bits (`16` left). Only `48` contiguous `rpc_kind` opcodes (`0x0DD0..=0x0DFF`) remain before `DRIVE_RANGE`. `tools/srx-xtask/src/arch.rs` (`L211`/`L221`) skips non-`srx` crate prefixes silently.
7. **Broken cross-pillar observability:** `mandrh/crates/mn-cli/src/rpc_router.rs` (`HostRpcFrameHeader`, `12 B`) drops 24-byte `EXT_TAG_TRACE_CTX`. `pn-ffi::RingTelemetrySink` does not bridge into `SrxCapRing`/`srx-telemetry`, and `pn-ffi` panics collapse to `u32::MAX` without metrics.
8. **Four-pillar onboarding friction:** Exposing four internal brand names (`Sharbh`, `Prangri`, `Shulni`, `Mandrh`), ten binaries, and internal gate codes creates a steep cognitive cliff compared with a single `srx` command and six plain-English primitives.

Rescinding `ADR-0001`, `ADR-0009`, `ADR-0033`, and `ADR-0034` to link all four repositories directly would not fix these gaps. It would create a circular `sharbh <-> mandrh/sharbh-binaries.lock` hash cycle, break Windows MSVC (`pn-ffi/build.rs` `-std=c23` and `ar rcs`), break `cargo deny check` (`zlib-rs`/`zbus`/`Unicode-3.0`), replace working `gpui` with a blank CPU `softbuffer` window, and stall GA on physical hardware labs. Option B closes all eight gaps over wire, WASI, and lazy-worker boundaries instead.

## Goals

* **G1 — Full `44`-crate `v0.1.0` parity with `<50 MiB` `srxd`:** Ship all `L0`–`L4` crates in `v0.1.0` while keeping `cargo xtask arch check --strict` at `0` upward edges, `srxd` idle RSS under `50 MiB`, and `srxd` cold start under `150 ms` via lazy out-of-process workers.
* **G2 — Unified `Receipt` and `ReviewUnit` (`ADE-05`, `ADE-06`):** Store immutable `Receipt` bundles in `srxd` CAS with `<4 KiB` SHA-256 pointers in frozen `srx-audit.db` v1 (`0` `ALTER TABLE` changes). Store mutable `ReviewUnit` (`intent_groups[]`, `semantic_conflicts[]`, `receipt_ids[]`, `dismissed_feedback[]`) in additive `srx-kernel.db` (`KERNEL_V15_DDL`, CoW `.pre-v15.bak`) using deterministic AST/SCIP intent grouping (`0` LLM tokens by default).
* **G3 — Turn-boundary semantic conflict guard (`ADE-02`):** Run three-tier checks at turn and merge boundaries (`Tier 0` `git merge-tree` + `file_edit_intents` `<100 ms`, `Tier 1` `srx-index::scip` export-hash diff on turn commit, `Tier 2` `LocalRefineryQueue` verification) without `O(N^2)` keystroke polling.
* **G4 — Deterministic replay and built-in eval runner:** Expose a first-class `srx eval` and `srx replay` workflow over `srx-proto/src/frontier.rs` (`0x0DB0..=0x0DBB`), `srx-verify/src/replay.rs`, `srx-oracle`, and `Shulni` `WASI 0.3` `.sn` eval workloads in `srx-wasm`, gated by hard `EvalUsdCap` breakers.
* **G5 — Unified out-of-process `SandboxProvider` (`ADR-0008` amended):** Wire `srxd` dispatch for `0x0D90..=0x0D9F` (`Mandrh` Linux/appliance Firecracker RPC) alongside `Interop` macOS VZ/`apple/containerization` and Windows `nvx`. Report explicit `SandboxCapability` (`TierA_MemoryFork` vs. `TierB_CowFs` vs. `BestEffort`) per OS and block `Tier A fork_world()` until `DEF-MN-02` passes multi-libc `PRNG` reseed tests.
* **G6 — Two-way SDLC connectors and dual-mode state store:** Support `GitHub`, `Linear`, `Jira`, `CI`, `Sentry`, and `Datadog` inside `L4` `srx-bots` behind `srx-proxy` allowlists, `TrustRank 0` taint walls, `shadow_outbox`, and webhook correlation IDs. Keep `L0` `srxd` `100%` SQLite-only and add an optional `L4` `srx-cluster` PostgreSQL HA `StateSyncAdapter` for always-on team/webhook deployments.
* **G7 — Clean wire, ABI, observability, and UX boundaries:** Allocate `EXT_TAG_CAP_EXT_V2` (`0x0009`), disjoint `REVIEW_RANGE` (`0x0DD0..=0x0DDF`) and `SDLC_RANGE` (`0x0DE0..=0x0DEF`), propagate 24-byte `EXT_TAG_TRACE_CTX` through `Mandrh` RPC and `Receipt`, bridge `pn-ffi` telemetry into `srx-telemetry`, and expose a single plain-English `srx` facade with six primitives and one unified `srx doctor`.
* **G8 — Honest decoupled hardware promotion:** Gate `v0.1.0` GA on 3-OS CI, `cargo deny check`, `arch check --strict`, and signed `ADEMark` + `cagebench` Track B receipts across `vyuha-manifest.yaml`. Promote physical hardware certifications (`G14`, `RP2350`/`G2`, KVM UKI + `DEF-MN-02`, `120 Hz` GPU `Prangri`) as signed `0.1.x` badges without blocking software GA.

## Non-Goals

* **No rescission of core architecture walls:** Do not rescind `ADR-0001`, `ADR-0009`, or `ADR-0033`, and do not amend Principles `P-01` through `P-15`.
* **No premature `gpui` removal:** Do not remove `gpui` or `gpui-headless` from `srx-ui` until `Prangri` ships a measured `120 Hz` GPU compositor with `DESKTOP_ARENA` v2, CJK IME, and `AccessKit` parity.
* **No direct cross-repo Cargo linking:** Do not add `mandrh`, `prangri`, or `shulni` crates as workspace members or path dependencies inside `sharbh/Cargo.toml`.
* **No C11/C23 host build tax:** Do not require `clang`, `-std=c23`, Unix `ar rcs`, or `SRX_SN_BIN` for standard `cargo build` or `cargo test` in `sharbh`.
* **No Postgres or K8s crates in `L0`–`L3`:** Keep PostgreSQL HA and Kubernetes adapters walled strictly inside `L4` `srx-cluster` (verified by `cargo tree`).
* **No bundled `GPL-2.0` kernels or UKI images:** Keep Linux guest kernels and UKI images strictly external (`Interop` discovery or user-run `mn-xtask` recipes).
* **No `ALTER TABLE` on `srx-audit.db` v1:** Keep all `7` append-only tables and RFC 8785 JCS golden vectors unchanged.

## Open Questions

* **OQ-1 — Windows `nvx` runtime pin (`ADR-0008`):** Confirm whether `v0.1.0` Windows `Tier1MicroVm` targets a pinned `microsoft/nvx` CLI binary discovered via `srx doctor` with explicit `Tier2OsSandbox` (`BestEffort`) fallback when WHP or `nvx` is absent, and record the exact SHA-256 manifest schema.
* **OQ-2 — PostgreSQL driver crate for `L4` `srx-cluster`:** Verify which pure-Rust Postgres client crate (`tokio-postgres` + `deadpool-postgres` vs. `sqlx` runtime-only) clears `sharbh/deny.toml` (`rustls` only, zero `openssl-sys`, zero `MPL-2.0`, zero proc-macro build bloat) behind default-off `--features postgres-sync`.
* **OQ-3 — `Prangri` GPU backend selection (post-`v0.1.0` `0.1.x` badge):** `blade-graphics` vs. `wgpu` + `vello_hybrid` remains owned by `prangri`'s standalone `desktop-gpu-spike` and does not block `Sharbh v0.1.0` GA.

## Critical User Journeys (CUJs)

### CUJ 1: Zero-Config Solo Developer Loop (`Local Solo Mode`, `<60 s`)

* **Given:** A developer on macOS, Linux, or Windows with zero `.srx/` config, zero Docker, zero Kubernetes, zero Postgres, and zero C11/C23 compilers.
* **When:** The developer runs `srx`, chooses `Cloud API (Secret Vault)` or `Offline Local`, asks an agent to fix a multi-file bug, and inspects `srx doctor` and `srx review`.
* **Then:** `srxd` starts in `<150 ms` under `<50 MiB` idle RSS, isolates edits in a CoW worktree with `0` leaked secret bytes, runs `Quick Check` / `Target Tests`, mints a CAS `Proof Receipt` anchored in frozen `srx-audit.db` v1, and presents a deterministic intent-grouped `Review Bundle` in CLI/TUI or `gpui` desktop (`srx ui`) without exposing internal pillar names or gate codes.

### CUJ 2: Parallel Worktrees with Turn-Boundary Semantic Conflict Guard and Review Memory

* **Given:** Three parallel agents edit overlapping Rust or TypeScript modules across three CoW worktrees with `srx-index` (`L2`) active on demand.
* **When:** Agent 2 commits a turn that changes a public function signature used by Agent 3, and the developer dismisses a noisy lint note on Agent 1's `Review Bundle`.
* **Then:** `Tier 0` `git merge-tree` + `file_edit_intents` and `Tier 1` `srx-index::scip` export-hash diff detect the cross-branch caller break before PR creation and surface a `SemanticConflict` entry inside the `Review Bundle`. The dismissed note persists in `srx-kernel.db` (`v15` `dismissed_feedback`) and never reappears across CLI, Desktop, Mobile, or GitHub PR sync.

### CUJ 3: Out-of-Process `Tier1MicroVm` Execution via `Mandrh` RPC and Cross-OS `SandboxProvider`

* **Given:** A developer runs an untrusted repository in `SupervisedWave` mode on Linux (with `Mandrh` `mn-vmm` available), macOS 26+ Apple Silicon (`apple/containerization`), or Windows (`nvx` WHP).
* **When:** `srx-agent` requests `SandboxTier::Tier1MicroVm` and invokes a build command and outbound package fetch.
* **Then:** `srx-sandbox` dispatches over `0x0D90..=0x0D9F` (carrying 24-byte `EXT_TAG_TRACE_CTX`) to `Mandrh` on Linux or the OS `Interop` provider on macOS/Windows, routes egress through host `srx-proxy` with `0` secrets inside the guest, records `SandboxCapability` honestly in `srx doctor`, and blocks `Tier A fork_world()` on hosts without verified `DEF-MN-02` `PRNG` reseed support.

### CUJ 4: Deterministic Session Replay and `Shulni` `WASI 0.3` Model/Rule Evaluation

* **Given:** A team wants to test a new frontier or local model and an updated `.agents/rules/` file against `25` recorded historical tasks.
* **When:** The engineer runs `srx eval --suite history --model candidate-x --cap-usd 10`.
* **Then:** `srx-verify` replays each task from its `Restore Point` using `ReplayTapeV2` (`0x0DB0..=0x0DBB`), traps non-reversible external calls in `shadow_outbox` before credential injection, runs `.sn` deterministic verifier workloads inside `L4` `srx-wasm` (`WASI 0.3`), stops immediately if `EvalUsdCap` trips, and outputs a comparative `Proof Receipt` report (pass rate, conflict rate, token cost, trace IDs).

### CUJ 5: Always-On Team SDLC Webhooks and Sleeping-Laptop Mobile Approvals (`Always-On Team/CI Mode`)

* **Given:** A team deploys `L4` `srx-cluster` with optional `--features postgres-sync` (PostgreSQL HA `StateSyncAdapter`) and connects GitHub, Linear, and Sentry webhooks through `srx-bots`.
* **When:** A Sentry alert or Linear issue triggers a fix task while the lead engineer's laptop is closed, and the agent reaches an irreversible `ExternalMutation` gate.
* **Then:** `srx-bots` tags the webhook payload `TrustRank::UntrustedExternal` (`0`), deduplicates via webhook correlation IDs, executes inside an isolated sandbox, pushes a risk-tiered `MobileApprovalCard` via `srx-relay` / PostgreSQL HA state, verifies the phone's signed Ed25519 `ApprovalReceipt`, and posts a compact `Proof Receipt` card back to Linear and GitHub without any raw secret exposure or webhook ping-pong loop.

### CUJ 6: Non-Disruptive `Prangri` `StranglerSeam` Preview and Hardware Badge Promotion (`0.1.x`)

* **Given:** A developer runs `Sharbh v0.1.0` with `gpui 0.3.x` as the default `120 Hz` desktop shell, and later wants to test `Prangri` (`SRX_GUI_BACKEND=prangri`) or deploy `srx-sbc` on a `512 MiB` ARM board.
* **When:** The developer launches `SRX_GUI_BACKEND=prangri srx ui` (or installs a signed `0.1.x` `Hardware-Certified` `vyuha-manifest.yaml` promotion after `Prangri` GPU passes `W1`–`W4`/`VER-SURF-36`).
* **Then:** Both `gpui` and `Prangri` connect to the same `srxd` daemon over `srx-proto` + `srx-kit`, `pn-ffi` telemetry bridges into `srx-telemetry` with `pn_ffi_panic_total` visibility, and any regression rolls back in one restart (`SRX_GUI_BACKEND=gpui`) with zero loss of sessions or `Restore Points`.

--------------------------------------------------------------------------------

## Technical Plan (Architecture)

Option B converges all four **Sharbh Vyuha** pillars at `v0.1.0` over explicit wire, WASI, and lazy-worker seams. Every `L0`–`L4` monotonic dependency wall stays enforced, and zero sibling repository crates enter `sharbh/Cargo.toml`.

### 1. System Topology and Lazy `L2`–`L4` Worker Fleet

`srxd` (`L0`, `<50 MiB` idle RSS, `<150 ms` cold start) stays a minimal micro-kernel supervisor. It never links `rustls`, `iroh`, `wasmtime`, `tree-sitter`, `hyper`, `reqwest`, `postgres`, `kube`, `gpui`, `pn-*`, `sn-*`, or `mn-*`. Instead, `srxd` spawns `L2`–`L4` worker binaries lazily on first RPC and reaps idle workers through `ResourceLeaseBroker`.

```mermaid
flowchart TD
    Facade["Single UX Facade: srx CLI, srx-tui, srx-ui (gpui default)"] --> Daemon["srxd L0 Micro-Kernel (under 50 MiB RSS, SQLite only)"]
    Prangri["Prangri Peer Client (SRX_GUI_BACKEND=prangri, srx-sbc, pn-web)"] -. "srx-proto + srx-kit StranglerSeam" .-> Daemon
    Mobile["srx-mobile and srx-web (L3)"] -. "srx-relay (14d BlindMailbox)" .-> Daemon

    Daemon -->|"L0 Local Storage"| DB["srx-kernel.db v15 + Frozen srx-audit.db v1 + CAS"]
    Daemon -->|"0x0D90..=0x0D9F + TRACE_CTX"| Sandbox["srx-sandbox L0 Router"]
    Sandbox -. "Out-of-Process RPC" .-> Mandrh["Mandrh Firecracker VMM and Attest (Linux)"]
    Sandbox -. "Out-of-Process Interop" .-> OsVm["macOS apple/containerization and Windows nvx"]

    Daemon -. "Lazy IPC (L2)" .-> L2["srx-index (SCIP), srx-mcp, srx-oracle, srx-collab, srx-dream"]
    Daemon -. "Lazy IPC (L4)" .-> Wasm["srx-wasm (wasmtime 48.0.12 WASI 0.3)"]
    Shulni["Shulni .sn Compiled Wasm (srx-sn wasm.rs)"] --> Wasm
    Daemon -. "Lazy IPC (L4)" .-> Bots["srx-bots (6 SDLC Connectors, srx-bots.db)"]
    Daemon -. "Lazy IPC (L4)" .-> Cluster["srx-cluster (K8sJobTarget + Optional Postgres HA StateSyncAdapter)"]
```

* **Zero upward edges across all prefixes (`arch.rs`):** `tools/srx-xtask/src/arch.rs` keeps the exact `44`-crate `LAYER_MAP` (`[11, 10, 8, 5, 10]`) and adds `FORBIDDEN_SIBLING_PREFIXES = ["pn-", "sn-", "mn-"]` before the `dep.starts_with("srx")` filter so sibling crates cannot bypass `cargo xtask arch check --strict`.
* **Lazy worker lifecycle:** `srxd` maps each `L2`–`L4` RPC range to a `WorkerPoolEntry { binary_name, idle_ttl_secs, max_rss_mib, state }`. Idle `L2`–`L4` workers consume `0 MiB` RAM and `0 ms` boot time in `Local Solo Mode`.

### 2. Wire Protocol Extensions, Capability Negotiation, and Trace Context

To stop `CapFlags` (`u64`, `48/64` bits used) exhaustion and keep all `rpc_kind` ranges disjoint, `crates/srx-proto/src/version.rs` adds one TLV extension tag and two disjoint `16`-opcode blocks:

| Wire Constant | Value | Owner Crate | Purpose |
| :--- | :--- | :--- | :--- |
| `EXT_TAG_CAP_EXT_V2` | `0x0009` | `srx-proto` | Carries a sorted list of UTF-8 capability tokens (`"review.v1"`, `"sdlc.v1"`, `"sandbox.tier1.v1"`, `"sync.pg.v1"`) so future capabilities never exhaust `CapFlags` (`u64`). Leaves `0x0008` open for `design/assurance.md`. |
| `REVIEW_RANGE` | `0x0DD0..=0x0DDF` | `srx-proto`, `srxd` | `CMD_REVIEW_UNIT_GET` (`0x0DD0`), `CMD_REVIEW_UNIT_LIST` (`0x0DD1`), `CMD_REVIEW_DISMISS_FEEDBACK` (`0x0DD2`), `CMD_REVIEW_CONFLICTS_CHECK` (`0x0DD3`), `CMD_RECEIPT_FETCH` (`0x0DD4`), `CMD_EVAL_RUN_START` (`0x0DD5`), `CMD_EVAL_RUN_STATUS` (`0x0DD6`), `CMD_EVAL_RUN_COMPARE` (`0x0DD7`). |
| `SDLC_RANGE` | `0x0DE0..=0x0DEF` | `srx-proto`, `srx-bots` | `CMD_SDLC_CONNECTOR_STATUS` (`0x0DE0`), `CMD_SDLC_WEBHOOK_INGEST` (`0x0DE1`), `CMD_SDLC_ISSUE_SYNC` (`0x0DE2`), `CMD_SDLC_RECEIPT_POST` (`0x0DE3`), `CMD_SDLC_CURSOR_RESET` (`0x0DE4`). |

* **Cross-pillar trace propagation (`Mandrh`):** `mandrh/crates/mn-abi/src/rpc.rs` and `mandrh/crates/mn-cli/src/rpc_router.rs` keep the `12`-byte `HostRpcFrameHeader` backward compatible and set flag bit `HOST_RPC_FLAG_TRACE_CTX = 0x0001` to append a `24`-byte `EXT_TAG_TRACE_CTX` trailer (`TraceId(16) || SpanId(8)`). `srxd` attaches the active turn trace context on every `0x0D90..=0x0D9F` call, and `Mandrh` echoes the same trace ID into `AttestationAuditRecord` and `IntentPatch`.
* **Unified ABI manifest:** A single checked ledger (`.srx/abi-manifest.yaml`, validated by `cargo xtask docs check`) tracks all five ABI version counters (`PROTO_MAJOR/MINOR`, `SRX_MOBILE_ABI_VERSION`, `SRX_ABI_VERSION`, `PN_HOST_ABI_VERSION`, `mn-abi-v1`).

### 3. Unified `Receipt` (CAS + Frozen Audit v1) and Mutable `ReviewUnit` (`KERNEL_V15_DDL`)

Sharbh separates immutable proof evidence from mutable review state so `srx-audit.db` stays frozen at `user_version = 1` with zero `ALTER TABLE` changes and zero `64 KiB` `ext_jcs` overflow risk:

1. **Immutable `Receipt` in CAS + `srx-audit.db` v1:** Every verified change writes one canonical `ReceiptBlobV1` (`receipt_id`, `task_id`, `session_id`, `snapshot_id`, `base_commit`, `diff_hash`, `trace_ctx`, `commands[]`, `test_summary`, `runtime_probes`, `semantic_conflicts[]`, `policy_audit`, `cost`) into `srxd` CAS addressed by `BLAKE3` digest. `srx-audit.db::verify_receipts` stores only a compact `<4 KiB` JCS summary pointer (`receipt_cas_digest`, `snapshot_id`, `diff_hash`, `verdict`, `trace_id`) inside `ext_jcs`.
2. **Mutable `ReviewUnit` in `srx-kernel.db` (`KERNEL_V15_DDL`):** Advancing `KERNEL_SCHEMA_VERSION` from `14` (`80` tables) to `15` (`84` tables, guarded by OS CoW `.pre-v15.bak` backup) adds four `STRICT` tables:
   * `review_units` (`review_id BLOB(16)`, `task_id`, `change_id`, `base_commit`, `intent_groups_cas_digest BLOB(32)`, `latest_receipt_digest BLOB(32)`, `conflict_state TEXT`, `updated_ns`).
   * `review_dismissed_feedback` (`dismissal_id BLOB(16)`, `repo_id`, `rule_or_finder_id`, `symbol_fingerprint BLOB(32)`, `reason`, `actor_id`, `created_ns`, `UNIQUE(repo_id, rule_or_finder_id, symbol_fingerprint)`).
   * `semantic_conflict_snapshots` (`conflict_id BLOB(16)`, `worktree_a`, `worktree_b`, `tier TEXT CHECK(tier IN ('tier0_merge','tier1_scip','tier2_refinery'))`, `symbol_key`, `severity`, `resolved_ns`).
   * `eval_runs` (`eval_run_id BLOB(16)`, `suite_name`, `candidate_model`, `rules_sha256 BLOB(32)`, `cap_usd_micros`, `spent_usd_micros`, `tasks_total`, `tasks_passed`, `conflicts_count`, `report_cas_digest BLOB(32)`, `status`, `created_ns`).
3. **Deterministic intent grouping (`0` LLM tokens default):** `srx-vcs` + `srx-index` group changed hunks into `intent_groups[]` by module, symbol call-graph cluster (`SCIP` connected components), and test-to-implementation linkage. Optional LLM phrasing sits behind an explicit user opt-in and `Bucket N` badge so review generation never adds a silent `5K–30K` token tax.
4. **Cross-surface sync:** `srx-collab` replicates `review_units` and `review_dismissed_feedback` via `loro` CRDT and `SignedCobStore` (`CobKind::Review`) across desktop, CLI, mobile, web, and GitHub PR metadata.

### 4. Turn-Boundary Semantic Conflict Guard (`ADE-02`)

To prevent `O(N^2)` CPU and RAM spikes on `16 GiB` laptops (`srx-index` active LSP pool uses `400 MiB–2 GiB`), conflict detection runs strictly at turn and merge boundaries across three tiers:

```mermaid
flowchart LR
    Commit["Agent Turn Commit in CoW Worktree"] --> T0["Tier 0 (under 100 ms): git merge-tree + file_edit_intents"]
    T0 -->|"Textual or Path Overlap"| Flag["Record SemanticConflict in ReviewUnit + SteerDelta"]
    T0 -->|"Clean Textual Merge"| T1["Tier 1 (Lazy srx-index): SCIP Public Export-Hash Diff"]
    T1 -->|"Signature or Caller Break"| Flag
    T1 -->|"Export Hashes Compatible"| T2["Tier 2 (Pre-Merge): LocalRefineryQueue Speculative Build + VerifyLane 0/1"]
    T2 -->|"Pass"| Ready["ReviewUnit Ready to Land"]
    T2 -->|"Fail"| Flag
```

* **Tier 0 (`L1` `srx-vcs`, `<100 ms`):** Checks `file_edit_intents` and runs `git merge-tree --write-tree` against active peer worktree heads.
* **Tier 1 (`L2` `srx-index`, on turn commit):** Computes deterministic `BLAKE3` hashes of exported symbol signatures per modified file via `srx-index::scip::extract_scip_document` and compares against `scip_edges` callers modified in active peer worktrees (`O(changed_exports)` rather than `O(N^2)` full rebuilds).
* **Tier 2 (`L1` `LocalRefineryQueue`):** Runs speculative merged-tree compile and test checks before human merge approval.

### 5. Unified Out-of-Process `SandboxProvider` (`ADR-0008` Amended + `Mandrh` RPC)

`crates/srx-sandbox/src/provider.rs` replaces the unconditional `PlatformMismatch` stub for `SandboxTier::Tier1MicroVm` with `Tier1DispatchRouter`, keeping zero VMM crates inside `srxd`:

| Host OS | `Tier1MicroVm` Out-of-Process Backend | `Tier2OsSandbox` Local Fallback | Snapshot & Egress Capability |
| :--- | :--- | :--- | :--- |
| **Linux (`x86_64` / `aarch64`)** | `MandrhRpcSandbox` (`0x0D90..=0x0D9F` over UDS/`virtio-vsock` to `mn-vmm` Firecracker `>= 1.19.0`) | `bwrap` + `Landlock` + `seccomp-bpf` + `netns` (`Strict`) | `TierA_MemoryFork` gated strictly on passing `DEF-MN-02` multi-libc `PRNG` reseed; `TierB_CowFs` otherwise. |
| **macOS 26+ Apple Silicon** | `AppleContainerSandbox` (`Interop` CLI driver for `apple/containerization`, APFS `clonefile` CoW) | `Seatbelt` (`BestEffort`, explicit `srx doctor` note) | `TierB_CowFs` + host `srx-proxy` egress; `TierA_MemoryFork` unavailable. |
| **Windows 10/11 (`x86_64`)** | `NvxSandbox` (`Interop` CLI driver for pinned `microsoft/nvx` on WHP per `ADR-0008` and `OQ-1`) | Job Objects + AppContainer (`BestEffort`) | `TierB_CowFs` + host `srx-proxy` egress; `TierA_MemoryFork` unavailable. |

* **Explicit capability reporting:** `SandboxCapabilities` adds `memory_fork_verified: bool` and `backend_kind: SandboxBackendKind`. `srxd` routes `0x0D90..=0x0D96` through `rpc_lanes.rs` (`Lane::Sandbox`) to the out-of-process `Mandrh` socket without linking `mn-vmm`.
* **Security gate (`DEF-MN-02`):** `CMD_MN_WORLD_FORK` refuses `ForkTier::TierA` unless `CMD_MN_HOST_STATUS` reports `prng_reseed_verified == true`. Hosts without verified `PRNG` reseed stay on `ForkTier::TierB` (CoW storage + fresh guest boot).
* **Zero circular release cycle:** `sharbh` depends only on `srx-proto` wire definitions (`0x0D90..=0x0D9F`); `mandrh/sharbh-binaries.lock` updates strictly after `sharbh` releases.

### 6. Deterministic Replay and `Shulni` `WASI 0.3` Eval Runner

The built-in eval harness reuses live Track A replay primitives and executes `Shulni` `.sn` eval/verifier modules without C11/C23 host toolchains:

* **Replay spine:** `srx eval` invokes `CMD_EVAL_RUN_START` (`0x0DD5`), which loads historical tasks from `srx-kernel.db::replay_turns_v2` (`0x0DB0..=0x0DBB`), checks out each task's `Restore Point` into a clean CoW worktree, replays recorded turns via `srx-verify/src/replay.rs` (`ReplayExecMode::StubReplayed` or `ReExecutedLive`), and traps non-reversible outbound calls in `shadow_outbox` before `srx-proxy` credential injection.
* **Cost & thrash guard:** Every eval run requires an explicit `EvalUsdCap` (`cap_usd_micros`, default `$10`) enforced in `srx-llm::SpendLeaseLedger` so candidate sweeps cannot starve interactive quotas.
* **Pure-Rust `Shulni` `.sn` WASI lane:** `.sn` verifier scripts, static policy checks, and eval workloads compile via `shulni/crates/srx-sn/src/wasm.rs` (`Backend Tier 2`) into content-addressed `.wasm` modules executed inside `L4` `srx-wasm` (`wasmtime = "=48.0.12"`). Standard `sharbh` builds stay `100%` pure Rust (`#![forbid(unsafe_code)]`, zero C23/`ar rcs` breakage on Windows MSVC).

### 7. Two-Way SDLC Connectors and Dual-Mode State Boundary

* **Six-provider SDLC connectors (`L4` `srx-bots`):** Extend `crates/srx-bots/src/lib.rs` (`BOT_STATE_DDL` and `validate_provider_name`) to allow `('srx','github','slack','stripe','linear','jira','ci','sentry','datadog')`, plus an additive `bot_sdlc_cursors` table (`provider`, `external_id`, `correlation_id`, `last_event_sha256`, `updated_ns`).
* **Anti-injection & anti-loop walls:** Every inbound webhook or issue body enters at `TrustRank::UntrustedExternal` (`0`), crosses `LinearSecretMatcher`, and checks `correlation_id` against outbound `srx` comment digests before spawning a task (preventing infinite bot ping-pong loops). Outbound comments post compact `Proof Receipt` cards through `srx-proxy` allowlists only.
* **Dual-mode state store (`Local Solo` vs. `Always-On Team/CI`):**
  * **Local Solo Mode (default, zero Postgres):** `L0` `srxd` runs `100%` on local SQLite WAL (`srx-kernel.db`, frozen `srx-audit.db` v1) with `srx-relay`'s `14 d` zero-SQLite `BlindMailbox` for asynchronous mobile delivery. `srx bots` and `srx sdlc connect` explicitly state when host-online mode is active.
  * **Always-On Team/CI Mode (optional `L4` `srx-cluster --features postgres-sync`):** Adds `crates/srx-cluster/src/sync.rs` defining `pub trait StateSyncAdapter` (syncing `TaskNode`, `ReviewUnit`, `dismissed_feedback`, `SpendLeaseV1`, `ApprovalReceipt` nonces, and `bot_sdlc_cursors` with linearizable transactions) backed by a pure-Rust TLS (`rustls`) PostgreSQL HA client (resolved under `OQ-2`). A `cargo tree` CI wall forbids any Postgres crate from entering `L0`–`L3`.

### 8. Dual-Host `StranglerSeam`, Observability, UX Facade, and `vyuha-manifest.yaml`

* **Dual-host desktop (`ADR-0001` preserved):** `srx-ui` keeps `gpui 0.3.x` as the default `120 Hz` GPU desktop workbench (triage inbox, intent-grouped `Review Bundle` view, inline mid-flight steering, and `gpui-headless` CI oracle). `Prangri` ships opt-in (`SRX_GUI_BACKEND=prangri`, `srx-sbc`, `pn-web`) over `srxd` IPC + `srx-kit`, promoting to default only in a `0.1.x` badge after passing `W1`–`W4`, `DESKTOP_ARENA` v2, CJK IME, and `VER-SURF-36`.
* **Observability bridges:** Bridge `pn-ffi::RingTelemetrySink` into `SrxCapRing`/`srx-telemetry`, emit scrubbed `pn_ffi_panic_total` and `gpu_reset_total` counters on `srx_ffi_invoke_guarded` failures, and expose `vm_boot_ms`, `vm_uffd_fault_p99_us`, `vm_oom_kills_total`, and bounded stderr tails via `CMD_MN_HOST_STATUS` (`0x0D90`).
* **Single-product UX facade:** End-user CLI `--help`, TUI chrome, desktop UI, and default error text expose only `srx` and six plain-English primitives (`Restore Point`, `Task`, `Session`, `Permission Scope`, `Proof Receipt`, `Review Bundle`). One unified `srx doctor` reports four clear status lines: **Sandbox**, **Secrets Vault**, **UI Renderer**, and **Sync Mode** (`Local Solo` vs. `Always-On Team/CI`), plus `Software-Oracle` vs. `Hardware-Certified` status per capability.
* **Release train (`vyuha-manifest.yaml`):** Software `v0.1.0` GA gates on 3-OS CI, `cargo deny check`, `cargo xtask arch check --strict`, `<50 MiB` `srxd`, and signed `ADEMark` + `cagebench` Track B receipts. Physical hardware labs (`G14` Pi Zero 2 W, `RP2350`/`G2`, bare-metal KVM Firecracker UKI + `DEF-MN-02`, `120 Hz` GPU `Prangri`) publish signed `Hardware-Certified` `0.1.x` badges independently.

--------------------------------------------------------------------------------

## Alternatives Considered

### Alternative A: Full Rescission of `ADR-0001`/`0009`/`0033`/`0034` and Direct 4-Repo Linking

* **Pros:** Presents one unified workspace build and forces immediate adoption of `Prangri`, `Shulni`, and `Mandrh` inside `Sharbh` at `v0.1.0`.
* **Cons:** Violates `P-01`, `P-06`, `P-11`, and `P-12`; cascades into `26+` ADRs across four repos; collides on `deny.toml` (`zlib-rs`, `zbus`, `Unicode-3.0`); breaks Windows MSVC (`pn-ffi/build.rs` `-std=c23` and Unix `ar rcs`); creates a circular `sharbh <-> mandrh/sharbh-binaries.lock` hash cycle; replaces working `gpui` with a blank CPU `softbuffer` window; links `srx-sn`/`sn-base` crates slated for deletion (`shulni/adr/0009`); and deadlocks GA on four physical hardware labs.
* **Reason for Rejection:** Rejected by author after 7-lens Goldfish audit: direct Cargo coupling destroys proven isolation walls without delivering working GPU desktop or live hypervisor runtime any faster than wire/WASI seams.

### Alternative B: Keep `ADR-0034` `21`-Crate `v0.1.0` Cut Intact and Close Spec Gaps in `v0.2.0`–`v0.4.0` (Option A)

* **Pros:** Ships `Sharbh v0.1.0` fastest on the already-measured `21`-crate `L0+L1` CLI/TUI core (`49 ms` cold start, `13 MiB` idle `srxd`) with zero amendment to `ADR-0034`.
* **Cons:** Splits desktop (`srx-ui`), code graph (`srx-index`), on-demand MCP (`srx-mcp`), blind holdouts (`srx-oracle`), intent-grouped `ReviewUnit` (`ADE-06`), semantic merge (`ADE-02`), mobile/web, and two-way SDLC connectors across three later minor releases.
* **Reason for Rejection:** Rejected by author: `v0.1.0` must deliver full functional parity against `next-gen-ade-v1-spec.md` across all `44` crates rather than shipping a CLI/TUI-only first release.

### Alternative C: Phased Lockstep Convergence (`M0 -> M3B`) Merging Track A and Track B (Option C)

* **Pros:** Retains the long-term goal of replacing `gpui` in `M2` and splitting `mandrh-libs` from `mandrh-os` before GA.
* **Cons:** Requires amending constitutional principles `P-06`, `P-11`, and `P-12`, cancelling `shulni/adr/0009` oracle retirement, splitting `Tantrh/mandrh`, and maintaining synchronized 4-repo lockstep governance across every prerelease.
* **Reason for Rejection:** Rejected by author: wire/WASI seam convergence achieves full functional parity at `v0.1.0` with much lower governance and maintenance cost.

### Alternative D: Zero-Postgres OSS (`L4` Single-Replica SQLite or Host-Online Only)

* **Pros:** Keeps zero PostgreSQL client crates anywhere in the workspace.
* **Cons:** Host-online P2P `iroh` + `loro` cannot receive external SDLC webhooks or serve mobile approvals when developer laptops sleep, and single-replica SQLite blocks multi-replica K8s scaling and linearizable team spend/oracle caps in `srx-cluster`.
* **Reason for Rejection:** Rejected by author: optional `L4`-only `--features postgres-sync` gives teams reliable always-on webhook and multi-replica durability while keeping `L0` `srxd` `100%` SQLite-only for solo laptops.

### Alternative E: Continuous Keystroke Semantic Conflict Checks and LLM-Default Intent Clustering

* **Pros:** Flags cross-branch conflicts seconds earlier and produces prose-rich review summaries.
* **Cons:** Pairwise rebuilds across `N` active worktrees scale `O(N^2)` and saturate `16 GiB` laptops (`srx-index` active LSP pool uses `400 MiB–2 GiB`), while LLM intent clustering adds a hidden `5K–30K` token tax on every diff turn.
* **Reason for Rejection:** Rejected by author: three-tier turn-boundary checks (`git merge-tree` -> `SCIP` export-hash diff -> `Refinery`) and deterministic AST/SCIP intent clustering deliver conflict protection and grouped review at `0` LLM tokens.

--------------------------------------------------------------------------------

## Non-Functional Requirements

### Security and Privacy

* **Zero ambient secrets:** Child tools, microVMs, WASI guests, and SDLC connectors never receive raw API keys, `.env` secrets, or SSH sockets. Host `srx-proxy` injects short-lived credentials only on pinned allowlists after `AgentPolicyGate` (`Cedar`) approves.
* **Taint and webhook safety:** Every inbound GitHub, Linear, Jira, CI, Sentry, and Datadog payload enters at `TrustRank::UntrustedExternal` (`0`), crosses `LinearSecretMatcher`, and checks `correlation_id` to block webhook ping-pong loops. Non-reversible side effects trap in `shadow_outbox` during replay/eval.
* **Hypervisor `PRNG` safety (`DEF-MN-02`):** `CMD_MN_WORLD_FORK` blocks `ForkTier::TierA` memory cloning unless `CMD_MN_HOST_STATUS` reports verified multi-libc guest `PRNG` reseed support.
* **Supply-chain and license boundaries:** Core crates stay `Apache-2.0` (`#![forbid(unsafe_code)]` outside audited `*-sys` leaves), `rustls` only (`openssl-sys` forbidden), zero `GPL-2.0` guest kernels/UKIs bundled in release archives, and zero Postgres or K8s crates in `L0`–`L3` (verified by `cargo tree`).

### Performance, Memory, and Token Budgets

* **Micro-kernel budgets (`ADEMark` strict `<`):** `srxd` (`L0`) stays `<50 MiB` idle RSS and `<150 ms` steady-state cold start; unused `L2`–`L4` workers consume `0 MiB` RAM and `0 ms` startup when idle; first-call lazy worker spawn stays `<= 50 ms`.
* **Conflict guard and review budgets:** `Tier 0` `git merge-tree` + `file_edit_intents` runs in `<100 ms`; `Tier 1` `SCIP` export-hash diff scales `O(changed_exports)`; deterministic `ReviewUnit` intent grouping uses `0` LLM tokens.
* **Eval cost ceilings:** Every `srx eval` invocation enforces a hard `EvalUsdCap` (`cap_usd_micros`, default `$10`) inside `SpendLeaseLedger` so candidate sweeps never starve interactive quotas.
* **Desktop and observability overhead:** Default `gpui` desktop stays `<= 180 MiB` PSS (`<= 250 MiB` `VmRSS` @ `1440p`) and `0 Hz` dormant; `HostRpcFrameHeader` trace trailer adds `<= 24 B` per `0x0D90..=0x0D9F` call.

### Rollout, Compatibility, and Rollback

* **Wire and DB compatibility:** `srx-audit.db` stays frozen at `user_version = 1` (`0` `ALTER TABLE` changes). `srx-kernel.db` advances additively `v14 -> v15` after an OS CoW `.pre-v15.bak` backup (`>= 24 h` hold). `EXT_TAG_CAP_EXT_V2` (`0x0009`) and `HOST_RPC_FLAG_TRACE_CTX` remain backward compatible with `N-1` peers.
* **One-restart rollback switches:** Retain `SRX_GUI_BACKEND=gpui|prangri`, `SRX_SANDBOX_BACKEND=local|mandrh|interop`, and `SRX_SYNC_MODE=solo|postgres` so operators can isolate or roll back any subsystem in one daemon restart without losing sessions or `Restore Points`.
* **Staged release gates:** Ship `0.1.0-alpha.1` (spine, wire, `KERNEL_V15_DDL`, `arch.rs`), `0.1.0-alpha.2` (44-crate parity, `WASI 0.3` `.sn` evals, 6 SDLC connectors, optional `L4` Postgres), `0.1.0` GA (3-OS CI + signed `ADEMark` + `cagebench` Track B receipts across `vyuha-manifest.yaml`), and `0.1.x` signed `Hardware-Certified` promotions.

### Strategic Frameworks Crosswalk

| Framework | Canonical Owner | Option B `v0.1.0` Delta |
| :--- | :--- | :--- |
| SWOT Analysis | [design/sharbh.md](./sharbh.md) | Eliminates direct-linking deadlock while delivering full `44`-crate parity at `v0.1.0`. |
| STRIDE Threat Model | [design/sharbh.md](./sharbh.md) | Adds `DEF-MN-02` `Tier A` fork gate, 6-provider `TrustRank 0` webhook walls, and `correlation_id` anti-loop guards. |
| Competitive Positioning & TCO | [design/business.md](./business.md) | Matches all 12 sections of `next-gen-ade-v1-spec.md` at `$0` `Apache-2.0` core plus optional `L4` Postgres HA. |
| JTBD, Personas, & Switching Costs | [design/gtm.md](./gtm.md) | Unifies onboarding behind one `srx` command and six plain-English primitives (`Local Solo` vs. `Always-On Team/CI`). |
| FMEA | [design/landscape.md](./landscape.md) | Covers lazy worker spawn failures, `pn_ffi_panic_total`, Firecracker OOM tails, `.pre-v15.bak` rollback, and `EvalUsdCap` trips. |
| Go-to-Market (GTM) Strategy | [design/gtm.md](./gtm.md) | Ships honest `Software-Oracle` vs. `Hardware-Certified` receipts in `vyuha-manifest.yaml` with zero unmeasured claims. |

--------------------------------------------------------------------------------

### Additional Resources

* `next-gen-ade-v1-spec.md` — Target v1 ADE technical specification benchmarked across all four pillars.
* Option B EGM brainstorm brief (7-lens Goldfish synthesis) — Persistent Option B EGM brainstorm brief incorporating 7 parallel Goldfish reviews.
* [design/rings.md](./rings.md), [design/roadmap.md](./roadmap.md), [design/frontier.md](./frontier.md), [design/vyuha.md](./vyuha.md) — Existing Sharbh architectural baselines.
* [mandrh.md](./mandrh.md) ([Tantrh/mandrh](https://github.com/Tantrh/mandrh/blob/main/design/mandrh.md)), [gui.md](./gui.md) / [renderer.md](./renderer.md) ([Tantrh/prangri](https://github.com/Tantrh/prangri/blob/main/design/architecture.md)), and [shulini.md](./shulini.md) ([Tantrh/shulni](https://github.com/Tantrh/shulni/blob/main/design/shulni.md)) — Sibling pillar specifications.

### Future Improvements

* **Physical `0.1.x` Hardware-Certified Badges:** Promote `Prangri` (`120 Hz` GPU desktop + `G14` Pi Zero 2 W), `Mandrh` (bare-metal KVM Firecracker UKI + `DEF-MN-02` + `TPM PCR 11`), and `Shulni` (`RP2350` `G5` + `7B–14B` `G2`) as signed `0.1.x` badges once physical hardware labs publish measured receipts.
* **Post-`0.1.0` `Prangri` Default Cutover:** Flip desktop default from `gpui` to `Prangri` via a future ADR once `Prangri` beats `gpui` on `W1`–`W4`, `DESKTOP_ARENA` v2, CJK IME, and `VER-SURF-36`.
* **Native `Tree-Sitter` Structural 3-Way Merge:** Extend `Tier 1` `SCIP` conflict detection with clean-room structural auto-merge over workspace `tree-sitter 0.25`.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

All changes below sequence cleanly across `0.1.0-alpha.1` (wire, schema, lazy workers, `arch.rs`), `0.1.0-alpha.2` (44-crate parity, `WASI 0.3` evals, SDLC connectors, optional `L4` Postgres), and `0.1.0` GA (software train receipts). No Rust implementation code appears here; schemas and API signatures define exact contracts.

### Target Files to Create/Modify

#### 1. `adr/0040-convergence.md` (Create) & `adr/0034-rings.md`, `adr/0008-microvm.md`, `adr/README.md` (Modify)
* **Type / Scope:** Architecture Decision Records (`sharbh`).
* **Proposed Changes:** Author `ADR-0040` amending only `ADR-0034` Decision #2 (`21 -> 44` crates at `v0.1.0` via lazy `L2`–`L4` workers), preserving `ADR-0001`, `ADR-0009`, `ADR-0033`, and `P-01`–`P-15`, and amending `ADR-0008` to unify `Mandrh` (`0x0D90..=0x0D9F` RPC), macOS `apple/containerization`, and Windows `nvx` behind `SandboxProvider`. Add amendment notices to `adr/0034-rings.md` and `adr/0008-microvm.md`, promote `adr/0038-frontier.md` to `Accepted`, and sync `adr/README.md`.

#### 2. `crates/srx-proto/src/version.rs`, `crates/srx-proto/src/review.rs` (Create), `crates/srx-proto/src/sdlc.rs` (Create), `crates/srx-proto/src/lib.rs` (Modify)
* **Type / Scope:** Leaf `#![no_std]` Wire Protocol Contract (`L0`).
* **Proposed Changes:** Add `EXT_TAG_CAP_EXT_V2: u16 = 0x0009`, `REVIEW_RANGE` (`0x0DD0..=0x0DDF`), and `SDLC_RANGE` (`0x0DE0..=0x0DEF`) in `version.rs` with disjointness unit tests. Define `#[serde(deny_unknown_fields)]` DTOs in `review.rs` (`ReceiptBlobV1`, `ReviewUnitSummary`, `IntentGroup`, `SemanticConflict`, `DismissedFeedbackRecord`, `EvalRunSpec`, `EvalRunReport`) and `sdlc.rs` (`SdlcProviderKind`, `SdlcWebhookEnvelope`, `SdlcSyncCursor`, `SyncModeKind`).

#### 3. `crates/srx-store/src/ddl.rs` & `crates/srx-store/src/kernel_db.rs` (Modify)
* **Type / Scope:** Local SQLite Storage (`L0`).
* **Proposed Changes:** Bump `KERNEL_SCHEMA_VERSION` from `14` (`80` tables) to `15` (`84` tables) via `KERNEL_V15_DDL` adding `STRICT` tables `review_units`, `review_dismissed_feedback`, `semantic_conflict_snapshots`, and `eval_runs` guarded by OS CoW `.pre-v15.bak` backup. Keep `srx-audit.db` (`audit_db.rs`) untouched at `user_version = 1`; add a `<4 KiB` `verify_receipts` CAS-pointer helper.

#### 4. `crates/srx-sandbox/src/provider.rs`, `crates/srx-sandbox/src/types.rs`, `crates/srx-sandbox-sys/src/probe.rs` (Modify), `crates/srx-sandbox/src/tier1.rs` (Create)
* **Type / Scope:** Cross-OS `SandboxProvider` & Out-of-Process `Tier1MicroVm` Router (`L0`).
* **Proposed Changes:** Replace the unconditional `Tier1MicroVm` `PlatformMismatch` return in `provider.rs` with `Tier1DispatchRouter` in `tier1.rs`, dispatching to `MandrhRpcSandbox` (Linux `0x0D90..=0x0D9F` UDS/`vsock` with `HOST_RPC_FLAG_TRACE_CTX`), `AppleContainerSandbox` (macOS 26+ Apple Silicon `apple/containerization` `Interop`), or `NvxSandbox` (Windows WHP `nvx` `Interop`). Add `SandboxCapability` (`TierA_MemoryFork` gated on `prng_reseed_verified`, `TierB_CowFs`, `BestEffort`) in `types.rs` and add `nvx` CLI/WHP probe in `probe.rs`.

#### 5. `crates/srxd/src/sup.rs`, `crates/srxd/src/rpc_lanes.rs`, `crates/srxd/src/lib.rs`, `crates/srxd/src/mandrh_viewport.rs` (Modify), `crates/srxd/src/review.rs` (Create)
* **Type / Scope:** `L0` Micro-Kernel Daemon & Lazy Worker Supervisor.
* **Proposed Changes:** Add `WorkerPoolEntry` lazy spawn and idle-TTL reaping in `sup.rs` so `L2`–`L4` workers (`srx-index`, `srx-mcp`, `srx-oracle`, `srx-collab`, `srx-dream`, `srx-bots`, `srx-wasm`, `srx-cluster`) stay at `0 MiB` when idle. Wire `rpc_lanes.rs` dispatch for `0x0D90..=0x0D96` (`Lane::Sandbox` to out-of-process `Mandrh` socket), `0x0DD0..=0x0DD7` (`review.rs`), and `0x0DE0..=0x0DE4` (forwarding to lazy `srx-bots`). Propagate `EXT_TAG_TRACE_CTX` end-to-end.

#### 6. `crates/srx-vcs/src/refinery.rs`, `crates/srx-vcs/src/hunk.rs` (Modify), `crates/srx-index/src/scip.rs`, `crates/srx-index/src/graph.rs` (Modify)
* **Type / Scope:** Turn-Boundary Semantic Conflict Guard & Deterministic Intent Clustering (`L1`/`L2`).
* **Proposed Changes:** Add `Tier 0` (`git merge-tree` + `file_edit_intents`) and `Tier 2` (`LocalRefineryQueue`) structured `SemanticConflict` emission in `srx-vcs/src/refinery.rs`, plus deterministic AST/module hunk clustering in `hunk.rs`. Add `export_signature_hashes` and `diff_peer_worktree_exports` in `srx-index/src/scip.rs` and `graph.rs` for `Tier 1` `O(changed_exports)` turn-commit checks.

#### 7. `crates/srx-verify/src/replay.rs`, `crates/srx-verify/src/engine.rs` (Modify), `crates/srx-verify/src/eval.rs` (Create), `crates/srx-wasm/src/runtime.rs` (Modify)
* **Type / Scope:** Deterministic Replay, Built-In Eval Runner, and `Shulni` `WASI 0.3` Execution Lane (`L1`/`L4`).
* **Proposed Changes:** Implement `EvalRunner` in `srx-verify/src/eval.rs` consuming `replay_turns_v2`, `ReplayTapeV2`, and `shadow_outbox` behind mandatory `EvalUsdCap` checks in `SpendLeaseLedger`, emitting CAS `ReceiptBlobV1` comparison reports. Wire `srx-wasm/src/runtime.rs` to execute content-addressed `.wasm` modules emitted by `shulni/crates/srx-sn/src/wasm.rs` (`WASI 0.3`) for deterministic `.sn` verifier and eval workloads.

#### 8. `crates/srx-collab/src/worker.rs`, `crates/srx-collab/src/cob.rs`, `crates/srx-dream/src/worker.rs` (Modify)
* **Type / Scope:** `L2` Stub Closure (`srx-collab-worker` and `srx-dream`).
* **Proposed Changes:** Replace the `50 ms` hardcoded `[1u8; 32]` sleep loop in `srx-collab/src/worker.rs` with live `iroh` + `loro` CRDT replication of `review_units` and `review_dismissed_feedback` anchored in `cob.rs` (`CobKind::Review`). Replace `--self-test`-only execution in `srx-dream/src/worker.rs` with idle `.srx/taste.md` rule consolidation gated by `TrustRank` and `ResourceLeaseBroker`.

#### 9. `crates/srx-bots/src/lib.rs`, `crates/srx-bots/src/webhook.rs`, `crates/srx-bots/src/connector.rs` (Modify), `crates/srx-bots/src/sdlc.rs` (Create)
* **Type / Scope:** Two-Way Six-Provider SDLC Connectors (`L4`).
* **Proposed Changes:** Expand `BOT_STATE_DDL` and `validate_provider_name` in `srx-bots/src/lib.rs` to allow `('srx','github','slack','stripe','linear','jira','ci','sentry','datadog')` and add `bot_sdlc_cursors`. Implement `sdlc.rs` and `webhook.rs` adapters enforcing `TrustRank::UntrustedExternal` (`0`), `LinearSecretMatcher`, outbound `srx-proxy` allowlists, and `correlation_id` loop suppression.

#### 10. `crates/srx-cluster/Cargo.toml`, `crates/srx-cluster/src/lib.rs` (Modify), `crates/srx-cluster/src/sync.rs` (Create)
* **Type / Scope:** Optional `L4` PostgreSQL HA `StateSyncAdapter`.
* **Proposed Changes:** Define `pub trait StateSyncAdapter` in `sync.rs` for linearizable `TaskNode`, `ReviewUnit`, `dismissed_feedback`, `SpendLeaseV1`, `ApprovalReceipt` nonce, and `bot_sdlc_cursors` replication. Gate the pure-Rust TLS (`rustls`) PostgreSQL HA client (resolved under `OQ-2`) strictly behind default-off `--features postgres-sync` so `L0`–`L3` stay Postgres-free.

#### 11. `crates/srx/src/doctor.rs`, `crates/srx/src/main.rs` (Modify), `crates/srx/src/review.rs` (Create), `crates/srx/src/eval.rs` (Create), `crates/srx-ui/src/shell.rs`, `crates/srx-ui/src/backend.rs` (Modify)
* **Type / Scope:** Single-Product Plain-English UX Facade (`L1`/`L2`).
* **Proposed Changes:** Add `srx review`, `srx eval`, and `srx replay` commands (`review.rs`, `eval.rs`) using the six plain-English primitives (`Restore Point`, `Task`, `Session`, `Permission Scope`, `Proof Receipt`, `Review Bundle`). Update `doctor.rs` to print the four traffic-light status lines (**Sandbox**, **Secrets Vault**, **UI Renderer**, **Sync Mode**) plus `Software-Oracle` vs. `Hardware-Certified` status. Keep `gpui` default in `srx-ui/src/shell.rs` and `backend.rs` with `SRX_GUI_BACKEND=gpui|prangri` selection over `srx-kit`.

#### 12. `tools/srx-xtask/src/arch.rs`, `tools/srx-xtask/src/validate.rs`, `.srx/abi-manifest.yaml` (Create), `.srx/vyuha-manifest.yaml` (Create), `design/roadmap.md`, `AGENTS.md` (Modify)
* **Type / Scope:** Build, Layer, ABI, and Release-Train Governance.
* **Proposed Changes:** Add `FORBIDDEN_SIBLING_PREFIXES = ["pn-", "sn-", "mn-"]` in `arch.rs` before the `srx` filter and add a `cargo tree` wall in `validate.rs` banning Postgres crates in `L0`–`L3`. Create `.srx/abi-manifest.yaml` (5 ABI counters) and `.srx/vyuha-manifest.yaml` (software `v0.1.0` + `0.1.x` `Hardware-Certified` badges). Sync `design/roadmap.md` (promote all `44` crates from `21 + 8 + 5 + 10 = 44` into `v0.1.0` via lazy `L2`–`L4` workers) and `AGENTS.md` §6.

#### 13. Sibling Repository Wire & Observability Seams (`mandrh/`, `prangri/`, `shulni/` — Zero Reverse Cargo Edges)
* **`mandrh/crates/mn-abi/src/rpc.rs`, `mandrh/crates/mn-cli/src/rpc_router.rs`, `mandrh/crates/mn-vmm/src/fc_launch.rs` (Modify):** Add `HOST_RPC_FLAG_TRACE_CTX = 0x0001` (`24 B` trace trailer) while keeping `12 B` v1 headers valid; expose `prng_reseed_verified`, `vm_boot_ms`, `vm_uffd_fault_p99_us`, `vm_oom_kills_total`, and bounded stderr tails in `CMD_MN_HOST_STATUS`; enforce `ForkTier::TierA` refusal until `DEF-MN-02` passes.
* **`prangri/crates/pn-ffi/src/fault_ring.rs`, `prangri/crates/pn-ffi/src/host_abi.rs` (Modify):** Emit scrubbed `pn_ffi_panic_total` and `gpu_reset_total` counters on `srx_ffi_invoke_guarded` failures and bridge `RingTelemetrySink` into `SrxCapRing` over IPC.
* **`shulni/crates/srx-sn/src/wasm.rs` (Modify):** Freeze deterministic `WASI 0.3` eval/verifier export ABI for content-addressed `.sn` workloads loaded by `L4` `srx-wasm`.

#### 14. Automated Test Suites (`crates/*/tests/` — Create/Modify)
* `crates/srx-proto/tests/convergence_wire.rs` (Create): Verifies `EXT_TAG_CAP_EXT_V2`, `REVIEW_RANGE`, `SDLC_RANGE` disjointness and `N-1` compatibility.
* `crates/srx-store/tests/kernel_v15.rs` (Create): Verifies `.pre-v15.bak` CoW backup, `KERNEL_V15_DDL` `STRICT` tables, `dismissed_feedback` uniqueness, and frozen `srx-audit.db` v1 hash chain.
* `crates/srx-sandbox/tests/tier1_dispatch.rs` (Create): Verifies `MandrhRpcSandbox` `0x0D90..=0x0D96` + `EXT_TAG_TRACE_CTX`, `DEF-MN-02` `Tier A` block, and macOS/Windows `Interop` capability reporting.
* `crates/srx-verify/tests/eval_and_conflicts.rs` (Create): Verifies `EvalUsdCap` cutoff, `shadow_outbox` trap, `WASI 0.3` `.sn` eval execution, and 3-tier semantic conflict detection.
* `crates/srx-bots/tests/sdlc_connectors.rs` (Create): Verifies 6-provider intake, `TrustRank 0` taint wall, secret scrubbing, and `correlation_id` loop prevention.
* `crates/srx-cluster/tests/postgres_sync_wall.rs` (Create): Verifies `StateSyncAdapter` contract tests and `cargo tree` zero-Postgres check for `L0`–`L3`.

### Verification Plan

* **Compilation & Dependency Walls:**
  * `cargo check --workspace` (macOS, Linux, Windows MSVC — zero C11/C23 compiler required).
  * `cargo xtask arch check --strict` (`0` upward edges across all `44` crates; `0` `pn-`/`sn-`/`mn-` sibling edges).
  * `cargo xtask validate` (`K-INV-15` green; zero `postgres`/`kube` crates in `L0`–`L3` via `cargo tree`).
  * `cargo deny check` (zero banned licenses, zero `openssl-sys`, zero unapproved advisories).
* **Unit, Property, & Contract Tests:**
  * `cargo test --workspace` (all new `convergence_wire`, `kernel_v15`, `tier1_dispatch`, `eval_and_conflicts`, `sdlc_connectors`, and `postgres_sync_wall` suites pass; `srx-ui` `gpui-headless` suite stays green).
  * Sibling contract checks: `cargo test --manifest-path mandrh/Cargo.toml`, `cargo test --manifest-path prangri/Cargo.toml`, `cargo test --manifest-path shulni/Cargo.toml`.
* **Static Analysis, Docs, & Hygiene:**
  * `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
  * `cargo xtask docs check && cargo xtask version check && cargo xtask flow agents check`.
* **Runtime Performance & Confinement Receipts (`0.1.0` GA Gate):**
  * `cargo xtask bench cuj1`: `srxd` idle RSS `< 50 MiB`, cold start `< 150 ms`, `0` leaked secret bytes, `10/10` anti-gaming blocks, `0` leaked CoW worktrees after `SIGKILL`.
  * `srx doctor --json`: verifies all four status lines and honest `Software-Oracle` vs. `Hardware-Certified` reporting against `.srx/vyuha-manifest.yaml`.

--------------------------------------------------------------------------------

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Minimal micro-kernel isolation grounds keeping `srxd` (`L0`) lean with lazy out-of-process `L2`–`L4` workers. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` supplies deny-wins authorization in `AgentPolicyGate` and `srx-proxy` allowlists. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` grounds capability separation and `TrustRank 0` taint walls for six-provider SDLC webhooks. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Reward-hacking misalignment drives immutable `ReceiptBlobV1` proofs and deterministic `srx eval` holdouts. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Fail-safe defaults ground `DEF-MN-02` `Tier A` fork blocking and zero ambient secrets across sandboxes. |
| [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) | `adopt` | [crdt](../research/crdt.md) | `Eg-walker` (`loro`) grounds CRDT replication for `review_units` and `review_dismissed_feedback`. |

--------------------------------------------------------------------------------

*Drafted with EGM*
