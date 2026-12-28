# Sharbh Vyuha v0.1.0 Convergence Architecture

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1` (target release: `v0.1.0`)
* **Status:** Accepted ([ADR-0040](../adr/0040-convergence.md))
* **Date:** 2026-12-29
* **ADR:** [ADR-0040](../adr/0040-convergence.md) (Accepted)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Master Architecture](./architecture.md) | [Five-Layer Architecture](./rings.md) | [Release Roadmap](./roadmap.md) | [Sharbh Vyuha](./vyuha.md) | [Frontier Brief](./frontier.md) | [Assurance](./assurance.md) | [Sovereignty](./sovereignty.md) | [Enterprise Architecture](./enterprise.md) | [Core Principles](../principles/README.md) | [ADR-0001](../adr/0001-ui.md) | [ADR-0002](../adr/0002-crdt.md) | [ADR-0008](../adr/0008-microvm.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0038](../adr/0038-frontier.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This document defines the **Wire-and-Worker Seam Convergence** architecture across four **Sharbh Vyuha** repositories (`Sharbh`, `Mandrh`, `Prangri`, and `Shulni`). It targets the eight gaps in `## The Problem` and keeps clean-room repository boundaries intact.

[ADR-0040](../adr/0040-convergence.md) is Accepted (`OQ-1`, `OQ-2`, and `OQ-3` resolved). It amends [ADR-0002](../adr/0002-crdt.md), [ADR-0008](../adr/0008-microvm.md), [ADR-0034](../adr/0034-rings.md) Decision #2, [design/roadmap.md](./roadmap.md), and `AGENTS.md` §6. This design keeps `ADR-0001` (`gpui` desktop default), `ADR-0009` (Track A pure-Rust boundary), `ADR-0033` (one-way `mandrh` to `sharbh` dependency), `ADR-0034` Decision #1 (`L0`–`L4` DAG), and Principles `P-01` through `P-15`.

Six rules define the architecture:

1. **Lazy `L2`–`L4` worker pool:** `srxd` (`L0`) stays under `50 MiB` idle RSS. It spawns `srx-index`, `srx-mcp`, `srx-oracle`, `srx-collab`, `srx-dream`, `srx-bots`, `srx-wasm`, and `srx-cluster` on demand over `srx-proto` IPC.
2. **Optional `Mandrh` Interop RPC:** `srx-sandbox` drives optional out-of-process `Mandrh` Firecracker (`mn-vmm` / `mn-attest`) over `0x0D90..=0x0D98` RPC. This preserves one-way `ADR-0033` because `Sharbh` releases never wait on `Mandrh`.
3. **External `Prangri` peer client:** `srx-ui` stays native `gpui 0.3.x`. `Prangri` (`srx-gui`, `srx-sbc`, `pn-web`) connects as an external peer client over `srx-proto` and reports fault telemetry over an IPC opcode.
4. **Pure-Rust and MVP Wasm eval lane:** `v0.1.0` eval workflows run pure-Rust replay plus optional linear-memory MVP `.wasm` verifiers (`srx_eval_v1`). Full `WASI 0.3` Component Model support moves after `Shulni` gate `G10`.
5. **Single-owner state boundary:** `L0` `srxd` uses local SQLite WAL only. `srx-collab` uses clean-room `LocalCrdtStore` (zero `loro` or `MPL-2.0`). `L4` `srx-cluster` keeps `StateSyncAdapter` as a zero-dependency trait seam (`K-INV-15` intact; PostgreSQL HA client lives in `H2` `Tantrh/sharbh-enterprise`).
6. **Software GA separate from hardware badges:** Software `v0.1.0` GA relies on 3-OS CI and signed `ADEMark` plus `cagebench` Track B receipts. Release badges live in `features/ledger.yaml` and `tools/srx-xtask/src/package/manifests.rs`. No `vyuha-manifest.yaml` or `.srx/abi-manifest.yaml` file is created, per [design/vyuha.md](./vyuha.md) `NG1`.

Note: `adr/0038-frontier.md` stays `Status: Proposed` until its `CUJ 1` receipt exit trigger completes. Physical hardware labs (`G14`, `RP2350` at `G5`, `7B–14B` at `G2`, KVM UKI plus `DEF-MN-02`, and GPU `Prangri`) publish `Hardware-Certified` `0.1.x` badges independently.

---

## Definitions

| Term | Definition |
| :--- | :--- |
| `Sharbh` | Track A pure-Rust Agentic Development Environment (ADE) workspace (`sharbh`). |
| `Mandrh` | Agentic OS substrate (`mandrh`) that supplies Firecracker microVMs, attestation, and hardened Unified Kernel Image (UKI) recipes. |
| `Prangri` | Native GUI toolkit (`prangri`) that supplies `srx-gui`, `srx-sbc` single-board clients, and `pn-web`. |
| `Shulni` | Track B programming language (`.sn`) compiler (`shulni`). |
| `L0`–`L4` | Monotonic crate layers in `tools/srx-xtask/src/arch.rs`: `L0` (`11` kernel/wire crates), `L1` (`10` local ADE crates), `L2` (`8` index/oracle/collab/dream crates), `L3` (`5` client/relay crates), `L4` (`10` plugin/bot/cluster/wasm crates). |
| `ADEMark` | Sharbh performance benchmark suite that enforces strict `<50 MiB` `srxd` idle RSS and `<150 ms` cold start. |
| `cagebench` | Sandbox confinement benchmark suite. Its `Track B` denotes sandbox escape and anti-gaming checks (distinct from `Shulni` Track B). |
| `ADE-02`, `ADE-05`, `ADE-06` | Specification IDs in external `next-gen-ade-v1-spec.md` for semantic merge conflict detection (`ADE-02`), proof receipts (`ADE-05`), and intent-grouped review (`ADE-06`). |
| `DEF-MN-02` | Open `Mandrh` defect where cloned twin microVMs can share guest `PRNG` state across multiple C libraries (for example `glibc` and `musl`). |
| `G2`, `G5`, `G10`, `G14` | Pillar hardware and compiler gates: `G2` (`Shulni` `7B–14B` local model test), `G5` (`RP2350` microcontroller target), `G10` (`Shulni` `10,000` differential fuzz tests for `sn-emit-wasm`), `G14` (Raspberry Pi Zero 2 W display test). |
| `W1`–`W4`, `VER-SURF-36`, `DESKTOP_ARENA` | `Prangri` GPU compositor waves (`W1`–`W4`), surface parity gate (`VER-SURF-36`), and GPU memory arena v2 (`DESKTOP_ARENA`). |
| `K-INV-15` | `tools/srx-xtask/src/validate.rs` workspace dependency check run by `cargo xtask validate --all` (or `--k-inv-15`). |
| `VZ`, `WHP`, `UKI`, `SCIP`, `uffd`, `COB`, `DTO` | Apple Virtualization framework (`VZ`), Windows Hypervisor Platform (`WHP`), Unified Kernel Image (`UKI`), Source Code Intelligence Protocol (`SCIP`), Linux `userfaultfd` (`uffd`), Change Object (`COB`), Data Transfer Object (`DTO`). |
| `BlindMailbox` | Zero-SQLite `14 d` encrypted mailbox relay inside `srx-relay` for offline-host mobile delivery. |
| `shadow_outbox` | `srx-kernel.db` table that captures non-reversible outbound calls during replay or eval before credential injection. |
| `TrustRank 0` | Lowest trust tier (`TrustRank::UntrustedExternal`) for external webhooks, issue bodies, and untrusted web content. |
| `Bucket N` | Explicit user-visible cost tier badge shown before optional LLM token spend occurs. |
| `VerifyLane 0/1` | Fast static lint/AST checks (`VerifyLane 0`) and targeted build/test checks (`VerifyLane 1`) in `srx-verify`. |
| `ResourceLeaseBroker` | `srxd` arbiter that enforces worker memory caps and priority tiers. |
| `SignedCobStore` | Signed peer-ref object store in `srx-collab` (`CobKind::Review`). |
| `AgentPolicyGate` | Deny-wins `Cedar` authorization gate enforced before tool calls or egress. |
| `LinearSecretMatcher` | Linear-time secret scanner that scrubs credentials from logs, webhooks, and receipts. |
| `srx-agent`, `srx-oracle`, `srx-mcp`, `srx-dream` | `L1` agent loop (`srx-agent`), `L2` blind holdout evaluator (`srx-oracle`), `L2` on-demand MCP client (`srx-mcp`), and `L2` idle rule consolidator (`srx-dream`). |
| `K8sJobTarget` | Kubernetes Job execution adapter inside `L4` `srx-cluster`. |

### Two-Vocabulary Crosswalk

| User-Facing Primitive | Internal Sharbh Type or Store | Primary Spec Source |
| :--- | :--- | :--- |
| `Restore Point` | `snapshot_id` / `HolisticCheckpoint` | [rings.md](./rings.md) |
| `Task` | `TaskNode` | [architecture.md](./architecture.md) |
| `Session` | `SessionId` / `replay_turns_v2` | [frontier.md](./frontier.md) |
| `Permission Scope` | `AgentPolicyGate` (`Cedar` grants) | [rings.md](./rings.md) |
| `Proof Receipt` | `ReceiptBlobV1` (`BLAKE3` CAS) + `srx-audit.db::verify_receipts` | [frontier.md](./frontier.md) |
| `Review Bundle` | `ReviewUnit` (`srx-kernel.db` `v15`) | This document (`### 3.`) |

---

## The Problem

A comparison of `sharbh`, `mandrh`, `prangri`, and `shulni` against external `next-gen-ade-v1-spec.md` shows eight gaps:

1. **Deferred supervision loop:** Under `ADR-0034`, `v0.1.0` ships `21` CLI and TUI crates. Desktop (`srx-ui`), code graph (`srx-index`), MCP (`srx-mcp`), holdouts (`srx-oracle`), mobile/web, bots, `ADE-06`, and `ADE-02` wait for `v0.2.0`–`v0.4.0`.
2. **Unwired `Tier1MicroVm` and misreported probes:** `crates/srx-sandbox/src/provider.rs::spawn_internal()` returns `PlatformMismatch` on `Tier1MicroVm`, `suspend()`, and `resume()`. Yet `probe_capabilities()` already advertises `Tier1MicroVm` and `Strict`. `probe.rs` lacks Windows `WHP` and `nvx` probes. `mandrh/crates/mn-vmm/src/fc_launch.rs` executes a `250 ms` sleep-and-kill startup check, and `DEF-MN-02` is unverified.
3. **Fragmented review and conflict state:** `verify_receipts`, `AnchoredReviewComment`, and `srx-index::scip` operate separately. No unified `ReviewUnit` ties intent groups, conflict snapshots, receipt digests, and dismissed findings together.
4. **Incomplete SDLC providers and offline-host gap:** `crates/srx-bots/src/lib.rs` limits `CHECK (provider IN (...))` to `srx`, `github`, `slack`, and `stripe`. Pure P2P sync misses webhooks while a developer laptop is offline.
5. **Security and CLI gaps in `srx-collab` and `srx-dream`:** `crates/srx-collab/src/bin/srx-collab-worker.rs` runs a `50 ms` sleep loop outside `--stdio-ipc` and defaults `local_node_id` to `[1u8; 32]` under `--iroh-p2p`. `crates/srx-dream/src/main.rs` exposes `--self-test` only, while `src/worker.rs` already implements `DreamWorker`.
6. **Wire and linter ceilings:** `CapFlags` (`u64`) uses `48` of `64` bits. Only `48` contiguous `rpc_kind` opcodes (`0x0DD0..=0x0DFF`) remain before `DRIVE_RANGE`. `tools/srx-xtask/src/arch.rs` ignores non-`srx` crate prefixes and skips `[dev-dependencies]` and `[build-dependencies]`.
7. **Disconnected cross-pillar telemetry:** `mandrh/crates/mn-abi/src/rpc.rs` rejects any non-zero `flags` byte (`ReservedFlagsSet`) and drops trace context. `prangri/crates/pn-ffi/src/lib.rs::srx_ffi_invoke_guarded` maps panics to `SRX_FFI_PANIC_STATUS` (`u32::MAX`) without telemetry counters.
8. **Four-pillar onboarding cliff:** End users face four internal names, ten binaries, and gate codes instead of one `srx` CLI and six plain-English primitives.

Direct four-repository Cargo linking would introduce `sharbh` and `mandrh/sharbh-binaries.lock` release cycles, license collisions in `deny.toml`, and optional `pn-ffi/build.rs` `-std=c23` / `ar rcs` host build requirements under `link-wave2`/`link-wave3`. Wire, Wasm, and lazy-worker boundaries avoid those collisions.

---

## Goals

* **G1 — Full `44`-crate build and `<50 MiB` `srxd`:** Ship all `L0`–`L4` crates (`21 + 8 + 5 + 10 = 44`) in `v0.1.0`. Keep `srxd` idle RSS under `50 MiB`, steady-state cold start under `150 ms`, and `0` upward DAG edges.
* **G2 — Unified `ReceiptBlobV1` and `ReviewUnit` (`ADE-05`, `ADE-06`):** Store immutable `ReceiptBlobV1` objects in `srxd` CAS addressed by `32 B` `BLAKE3` digests. Keep `srx-audit.db` frozen at `user_version = 1` with `<4 KiB` summary pointers in `ext_jcs`. Store mutable `ReviewUnit` rows in additive `srx-kernel.db` `v15` with deterministic AST/module intent grouping (`0` LLM tokens by default).
* **G3 — Turn-boundary conflict guard (`ADE-02`):** Run `Tier 0` (`git merge-tree` plus `file_edit_intents`, `<100 ms`), `Tier 1` (non-truncated `SCIP` export-hash heuristic in `srx-index`), and `Tier 2` (`LocalRefineryQueue`).
* **G4 — Deterministic replay and MVP Wasm eval runner:** Expose `srx eval` and `srx replay` over `ReplayTurnRecordV2` and `shadow_outbox` with hard `EvalUsdCap` spend limits and optional linear-memory MVP `.wasm` verifiers (`srx_eval_v1`).
* **G5 — Honest out-of-process `SandboxCapabilities` (`ADR-0008`):** Match `probe_capabilities()` to real executable drivers. Route optional Linux `Mandrh` Firecracker over `0x0D90..=0x0D98` RPC alongside opt-in macOS `apple/containerization`. Move Windows `nvx` to opt-in post-`v0.1.0` (`BestEffort` Job Objects plus AppContainer at `v0.1.0`). Block `ForkTier::TierA` until `DEF-MN-02` passes multi-libc `PRNG` reseed tests.
* **G6 — Six SDLC providers and clear state custody:** Support `github`, `linear`, `jira`, `ci`, `sentry`, and `datadog` inside `L4` `srx-bots` (alongside existing `srx`, `slack`, and `stripe`). Require human-authored trigger rules before `TrustRank 0` webhooks launch tasks. Keep `StateSyncAdapter` zero-dependency in `L4` `srx-cluster` (`H2` `Tantrh/sharbh-enterprise` owns the PostgreSQL client).
* **G7 — Extensible wire framing and plain-English UX:** Add `EXT_TAG_CAP_EXT_V2` (`0x0009`), `REVIEW_RANGE` (`0x0DD0..=0x0DDF`), `SDLC_RANGE` (`0x0DE0..=0x0DEF`), and negotiated `HOST_RPC_FLAG_EXT_TLV` (`0x0001`). Expose `srx` with six primitives and a four-line `srx doctor`.
* **G8 — Receipt-backed maturity in existing ledgers:** Gate software `v0.1.0` GA on 3-OS CI, `cargo deny check`, `cargo xtask arch check --strict`, `cargo xtask validate --all`, and signed `ADEMark` plus `cagebench` Track B receipts recorded in `features/ledger.yaml` and `tools/srx-xtask/src/package/manifests.rs`.

---

## Non-Goals

* Do not rescind `ADR-0001`, `ADR-0009`, or `ADR-0033`.
* Do not remove `gpui` or `gpui-headless` from `srx-ui`.
* Do not add `mandrh`, `prangri`, or `shulni` crates as workspace members or path dependencies in `sharbh/Cargo.toml`.
* Do not require C11 or C23 compilers for standard `cargo build` or `cargo test` in `sharbh`.
* Do not add `vyuha-manifest.yaml` or `.srx/abi-manifest.yaml` (per [design/vyuha.md](./vyuha.md) `NG1`).
* Do not bundle `GPL-2.0` guest kernels or UKI images.
* Do not run `ALTER TABLE` on `srx-audit.db` v1 (`7` append-only tables).
* Do not allow PostgreSQL or Kubernetes crates inside `L0`–`L3`.

---

## Resolved Decisions

All three architecture questions resolved on `2026-12-29` and are recorded in [ADR-0040](../adr/0040-convergence.md):

| ID | Decision | Owner | Status |
| :--- | :--- | :--- | :--- |
| `OQ-1` | Move Windows `microsoft/nvx` `Tier1MicroVm` to opt-in post-`v0.1.0`. Windows `v0.1.0` reports accurate `BestEffort` Job Objects plus AppContainer. Fix `provider.rs::probe_capabilities()` now. | Maintainer | Resolved (`ADR-0040`) |
| `OQ-2` | Keep `StateSyncAdapter` as a zero-dependency trait seam inside `L4` `srx-cluster` (`K-INV-15` intact). Keep the PostgreSQL HA client inside `H2` `Tantrh/sharbh-enterprise`. Use clean-room `LocalCrdtStore` in `srx-collab`. | Maintainer | Resolved (`ADR-0040`) |
| `OQ-3` | Keep `44`-crate `v0.1.0` scope (`21 + 8 + 5 + 10 = 44`) through lazy `L2`–`L4` workers. Explicitly amend `ADR-0034` Decision #2, `ADR-0008`, `ADR-0002`, `design/roadmap.md`, and `AGENTS.md` §6. | Maintainer | Resolved (`ADR-0040`) |

---

## Critical User Journeys

### CNV-CUJ-1: Zero-Config Solo Loop (`Local Solo Mode`, `<60 s`)

* **Given:** A developer on macOS, Linux, or Windows has no `.srx/` config, Docker, Kubernetes, PostgreSQL, or C11/C23 compiler.
* **When:** The developer starts `srx`, selects `Cloud API (Secret Vault)` or `Offline Local`, submits a multi-file fix task, and runs `srx doctor` and `srx review`.
* **Then:** First-run setup finishes in `<60 s`. `srxd` starts in `<150 ms` under `50 MiB` idle RSS. Edits isolate in a CoW worktree with `0` leaked secret bytes. `VerifyLane 0` and `VerifyLane 1` write a `BLAKE3` CAS `Proof Receipt` anchored in frozen `srx-audit.db` v1 and render a `Review Bundle`.

### CNV-CUJ-2: Parallel Worktrees and Persistent Dismissed Findings

* **Given:** Three agents edit shared modules in three CoW worktrees with `srx-index` (`L2`) active.
* **When:** Agent 2 commits a public signature change used by Agent 3, and the developer dismisses a noisy lint finding on Agent 1.
* **Then:** `Tier 0` `git merge-tree` and `Tier 1` `SCIP` export-hash comparison record a `SemanticConflict` entry in the `Review Bundle`. The dismissal persists in `review_dismissed_feedback` across CLI, Desktop, and Mobile sync while that row remains active.

### CNV-CUJ-3: Out-of-Process `Tier1MicroVm` Dispatch

* **Given:** A developer runs an untrusted repository on Linux (with optional `Mandrh` `mn-vmm`), macOS 26+ Apple Silicon (`apple/containerization`), or Windows (`BestEffort` at `v0.1.0`; `nvx` opt-in post-`v0.1.0`).
* **When:** `srx-agent` requests `SandboxTier::Tier1MicroVm` and executes a build with outbound fetches.
* **Then:** `srx-sandbox` routes Linux requests over `0x0D90..=0x0D98` RPC (with negotiated `EXT_TAG_TRACE_CTX`) or invokes the pinned OS `Interop` driver. Egress crosses host `srx-proxy` with `0` guest secrets. `srx doctor` prints accurate `SandboxCapabilities`, and `WorldForkV2` rejects `ForkTier::TierA` until `DEF-MN-02` passes.

### CNV-CUJ-4: Deterministic Replay and MVP Wasm Evaluation

* **Given:** A team compares a candidate model and updated rules against `25` recorded tasks.
* **When:** The engineer runs `srx eval --suite history --model candidate-x --cap-usd 10`.
* **Then:** The `srxd` eval coordinator replays each task from its `Restore Point` with `ReplayTapeV2` and traps external mutations in `shadow_outbox`. Optional `.wasm` verifiers execute in `srx-wasm` under the `srx_eval_v1` linear-memory MVP ABI. Runs halt cleanly at `EvalUsdCap` with per-task resume checkpoints and a CAS comparison report.

### CNV-CUJ-5: Two-Way SDLC Webhooks and Mobile Approvals

* **Given:** A team enables `srx-bots` with human-authored trigger rules for GitHub, Linear, and Sentry webhooks (with `H2` `StateSyncAdapter` backends when deployed always-on).
* **When:** A webhook matches a trusted trigger rule while the developer laptop is offline, and the agent reaches an `ExternalMutation` gate.
* **Then:** `srx-bots` verifies HMAC signatures, tags inbound text `TrustRank 0`, enforces `hop_count <= 2`, and runs inside an isolated sandbox. It sends a risk-tiered `MobileApprovalCard` with untrusted prose visually separated, verifies the signed Ed25519 `ApprovalReceipt`, and posts a compact `Proof Receipt` comment.

### CNV-CUJ-6: External `Prangri` Peer Client Preview

* **Given:** A developer runs `Sharbh` with native `gpui 0.3.x` desktop (`srx-ui`).
* **When:** The developer starts the standalone `Prangri` `srx-gui` peer client against the same `srxd` socket.
* **Then:** Both clients speak `srx-proto` over the same daemon state. `Prangri` reports `pn_ffi_panic_total` and `gpu_reset_total` over the generic `srx-proto` client telemetry opcode. If `srx-gui` stops, `srx-ui`, sessions, and `Restore Points` stay intact.

---

## Technical Plan

### 1. System Topology and Lazy Worker Pool

`srxd` (`L0`, `<50 MiB` idle RSS, `<150 ms` cold start) supervises lazy `L2`–`L4` worker binaries over `srx-proto` IPC. It never links `rustls`, `iroh`, `wasmtime`, `tree-sitter`, `hyper`, `reqwest`, `postgres`, `kube`, `gpui`, `pn-*`, `sn-*`, `mn-*`, `srx-sn`, or `srx-sbc`.

```mermaid
flowchart TD
    Facade["UX Surface: srx CLI, srx-tui, srx-ui (gpui only)"] --> Daemon["srxd L0 Micro-Kernel (under 50 MiB RSS, SQLite WAL)"]
    Prangri["Prangri External Peer (srx-gui, srx-sbc, pn-web)"] -.->|"srx-proto + client telemetry"| Daemon
    Mobile["srx-mobile and srx-web (L3)"] -.->|"srx-relay (14 d BlindMailbox)"| Daemon

    Daemon -->|"L0 Storage"| DB["srx-kernel.db v15 + Frozen srx-audit.db v1 + BLAKE3 CAS"]
    Daemon -->|"0x0D90..=0x0D98 + optional EXT_TLV"| Sandbox["srx-sandbox L0 Router"]
    Sandbox -.->|"Optional Interop RPC"| Mandrh["Mandrh Firecracker VMM and Attest (Linux)"]
    Sandbox -.->|"Optional Interop CLI"| OsVm["macOS apple/containerization (Windows nvx post-v0.1.0)"]

    Daemon -.->|"Lazy IPC (L2)"| L2["srx-index, srx-mcp, srx-oracle, srx-collab, srx-dream"]
    Daemon -.->|"Lazy IPC (L4)"| Wasm["srx-wasm (MVP .wasm srx_eval_v1)"]
    Daemon -.->|"Lazy IPC (L4)"| Bots["srx-bots (6 SDLC providers, srx-bots.db v2)"]
    Daemon -.->|"Optional L4"| Cluster["srx-cluster (K8sJobTarget + StateSyncAdapter seam)"]
```

* **Complete dependency check (`arch.rs`):** `tools/srx-xtask/src/arch.rs` scans `[dependencies]`, `[dev-dependencies]`, and `[build-dependencies]`. It blocks `FORBIDDEN_SIBLING_PREFIXES = ["pn-", "sn-", "mn-"]`, `FORBIDDEN_SIBLING_NAMES = ["srx-sn", "srx-sbc"]`, and path prefixes `mandrh/`, `prangri/`, and `shulni/`.
* **Worker pool lifecycle:** `WorkerPoolEntry` specifies `{ binary_name, cli_args, idle_ttl_secs, max_rss_mib, spawn_timeout_ms, max_restarts, priority }`. Stopped workers use `0 MiB` of worker RSS after `idle_ttl_secs`.
* **Active RSS and fault control:** `ResourceLeaseBroker` enforces one global active-worker RSS ceiling and priority order (`Interactive > Verification > Eval > BackgroundBot`). Exceeded `max_rss_mib` triggers graceful terminate-and-respawn. Repeated crashes use exponential backoff (`1 s` to `60 s`) and `srxd` reaps orphan child PIDs on startup.

### 2. Wire Protocol Extensions and Trace Context

`crates/srx-proto/src/version.rs` adds one extension TLV tag and two disjoint `16`-opcode blocks (`16` opcodes stay free at `0x0DF0..=0x0DFF`):

| Wire Constant | Value | Owner | Status / Purpose |
| :--- | :--- | :--- | :--- |
| `EXT_TAG_CAP_EXT_V2` | `0x0009` | `srx-proto` | Length-prefixed UTF-8 token list (`u16` count + `u16` len bytes; max `64` tokens, `4 KiB`). Leaves `0x0008` open for [design/assurance.md](./assurance.md). |
| `MANDRH_RANGE` | `0x0D90..=0x0D9F` | `srx-proto`, `srxd` | Existing `0x0D90..=0x0D96` (`HostStatus`, `WorldFork`, `WorldCommit`, `WorldAbort`, `AttestQuote`, `UkiStatus`, `UkiBless`); new `HostStatusV2` (`0x0D97`), `WorldForkV2` (`0x0D98`); `0x0D99..=0x0D9F` reserved. |
| `REVIEW_RANGE` | `0x0DD0..=0x0DDF` | `srx-proto`, `srxd` | Assigned `0x0DD0..=0x0DD7`; `0x0DD8..=0x0DDF` reserved. |
| `SDLC_RANGE` | `0x0DE0..=0x0DEF` | `srx-proto`, `srx-bots` | Assigned `0x0DE0..=0x0DE4`; `0x0DE5..=0x0DEF` reserved. |

* **Backward-compatible `Mandrh` TLV trailer:** `mandrh/crates/mn-abi/src/rpc.rs` keeps the `12 B` `HostRpcFrameHeader`. After capability negotiation, senders set `HOST_RPC_FLAG_EXT_TLV = 0x0001` and append a length-prefixed TLV trailer **after** the payload (excluded from `payload_len`). Tag `EXT_TAG_TRACE_CTX = 0x0001` carries `24 B` (`TraceId(16) || SpanId(8)`). Decoders reject `flags & !0x0001 != 0`. Older `N-1` peers receive `flags = 0` only.
* **Strict DTO evolution:** All v1 wire structs use `#[serde(deny_unknown_fields)]`. Additive evolution uses new `EXT_TAG_CAP_EXT_V2` tokens and new opcodes, never new fields inside v1 DTOs.
* **ABI counter verification:** `tools/srx-xtask/src/validate.rs` and existing C-header `_Static_assert` checks validate `PROTO_MAJOR/MINOR`, `SRX_MOBILE_ABI_VERSION`, `SRX_ABI_VERSION`, `PN_HOST_ABI_VERSION`, and `mn-abi-v1` directly (no `.srx/abi-manifest.yaml`).

#### Opcode-to-DTO Mapping

| Opcode | Name | Request DTO | Response DTO |
| :--- | :--- | :--- | :--- |
| `0x0DD0` | `CMD_REVIEW_UNIT_GET` | `ReviewUnitIdReq` | `ReviewUnitSummary` |
| `0x0DD1` | `CMD_REVIEW_UNIT_LIST` | `ReviewUnitListReq` | `Vec<ReviewUnitSummary>` |
| `0x0DD2` | `CMD_REVIEW_DISMISS_FEEDBACK` | `DismissedFeedbackRecord` | `DismissAck` |
| `0x0DD3` | `CMD_REVIEW_CONFLICTS_CHECK` | `ConflictCheckReq` | `Vec<SemanticConflict>` |
| `0x0DD4` | `CMD_RECEIPT_FETCH` | `CasDigestReq` | `ReceiptBlobV1` |
| `0x0DD5` | `CMD_EVAL_RUN_START` | `EvalRunSpec` | `EvalRunStatusResp` |
| `0x0DD6` | `CMD_EVAL_RUN_STATUS` | `EvalRunIdReq` | `EvalRunStatusResp` |
| `0x0DD7` | `CMD_EVAL_RUN_COMPARE` | `EvalCompareReq` | `EvalRunReport` |
| `0x0DE0` | `CMD_SDLC_CONNECTOR_STATUS` | `EmptyReq` | `Vec<SdlcSyncCursor>` |
| `0x0DE1` | `CMD_SDLC_WEBHOOK_INGEST` | `SdlcWebhookEnvelope` | `WebhookIngestAck` |
| `0x0DE2` | `CMD_SDLC_ISSUE_SYNC` | `SdlcIssueSyncReq` | `SdlcSyncCursor` |
| `0x0DE3` | `CMD_SDLC_RECEIPT_POST` | `SdlcReceiptPostReq` | `SdlcPostAck` |
| `0x0DE4` | `CMD_SDLC_CURSOR_RESET` | `SdlcCursorResetReq` | `SdlcSyncCursor` |

*(Client telemetry opcode for external `Prangri` peer error counters uses one slot in `0x0DD8..=0x0DDF` or an existing `srx-telemetry` frame assigned in `srx-proto/src/version.rs`.)*

#### Core DTO Fields (`srx-proto/src/review.rs` and `sdlc.rs`)

| DTO | Fields |
| :--- | :--- |
| `ReceiptBlobV1` | `receipt_id: [u8;16]`, `task_id: [u8;16]`, `session_id: [u8;16]`, `snapshot_id: [u8;32]`, `base_commit: [u8;32]`, `diff_blake3: [u8;32]`, `trace_ctx: Option<[u8;24]>`, `commands: Vec<ScrubbedCmd>`, `test_summary: TestSummary`, `semantic_conflicts: Vec<SemanticConflict>`, `policy_audit_id: [u8;16]`, `cost_usd_micros: u64` |
| `ReviewUnitSummary` | `review_id: [u8;16]`, `task_id: [u8;16]`, `change_id: String`, `base_commit: [u8;32]`, `intent_groups_cas_blake3: [u8;32]`, `latest_receipt_blake3: Option<[u8;32]>`, `conflict_state: ConflictState`, `graph_completeness: GraphCompleteness`, `updated_ns: i64` |
| `IntentGroup` | `group_id: [u8;16]`, `module_path: String`, `symbol_keys: Vec<String>`, `hunk_ids: Vec<String>`, `test_paths: Vec<String>`, `source: IntentSource` (`DeterministicAst`, `OptInLlm`) |
| `SemanticConflict` | `conflict_id: [u8;16]`, `worktree_a: String`, `worktree_b: String`, `tier: ConflictTier` (`Tier0Merge`, `Tier1Scip`, `Tier2Refinery`), `symbol_key: String`, `severity: ConflictSeverity` (`Info`, `Warn`, `Block`), `completeness: GraphCompleteness`, `resolved_ns: Option<i64>` |
| `DismissedFeedbackRecord` | `dismissal_id: [u8;16]`, `repo_id: String`, `rule_or_finding_id: String`, `symbol_fingerprint: [u8;32]`, `reason: String`, `actor_id: String`, `created_ns: i64` |
| `EvalRunSpec` | `eval_run_id: [u8;16]`, `suite_name: String`, `candidate_model: String`, `rules_sha256: [u8;32]`, `cap_usd_micros: u64`, `exec_mode: ReplayExecMode`, `wasm_verifier_blake3: Option<[u8;32]>` |
| `EvalRunReport` | `eval_run_id: [u8;16]`, `tasks_total: u32`, `tasks_passed: u32`, `conflicts_count: u32`, `spent_usd_micros: u64`, `report_cas_blake3: [u8;32]`, `status: EvalStatus` |
| `SdlcProviderKind` | Enum: `Srx`, `GitHub`, `Slack`, `Stripe`, `Linear`, `Jira`, `Ci`, `Sentry`, `Datadog` |
| `SdlcWebhookEnvelope` | `provider: SdlcProviderKind`, `delivery_id: String`, `origin_trace_id: [u8;16]`, `hop_count: u8`, `trust_rank: u8` (`0`), `payload_sha256: [u8;32]`, `body_cas_blake3: [u8;32]`, `received_ns: i64` |
| `SdlcSyncCursor` | `provider: SdlcProviderKind`, `external_id: String`, `correlation_id: String`, `last_event_sha256: [u8;32]`, `updated_ns: i64` |
| `SyncModeKind` | Enum: `LocalSolo`, `AlwaysOnTeamCi` |

### 3. Unified Receipt and ReviewUnit (`KERNEL_V15_DDL`)

1. **`BLAKE3` CAS receipts and frozen `srx-audit.db` v1:** Every verified change writes a `LinearSecretMatcher`-scrubbed `ReceiptBlobV1` to `srxd` CAS addressed by `32 B` `BLAKE3` digest. Note that `srx-audit.db` keeps its existing `SHA-256` `row_hash` and `SHA-384` tree hashes untouched. `verify_receipts.ext_jcs` stores only a `<4 KiB` pointer JSON (`receipt_cas_blake3`, `snapshot_id`, `diff_blake3`, `verdict`, `trace_id`) and fails closed on overflow above `4 KiB`.
2. **Crash-safe 3-step commit order and GC pins:** Follow the `ADR-0038` order: (a) write CAS blob; (b) insert `srx-kernel.db` row plus `cas_pins` entry; (c) append `srx-audit.db::verify_receipts` row. CAS GC never evicts digests pinned by `verify_receipts`, `review_units`, or `eval_runs`. `AuditStore::export_verified` bundles referenced CAS blobs. Retention and erasure commands delete unpinned user blobs or crypto-shred encrypted payload envelopes while the audit hash chain stays intact.
3. **Backup and migration (`v14 -> v15`):** Create `.pre-v15.bak` with OS CoW reflink first. Fall back to a synced regular file copy on filesystems without reflink (for example `ext4` or Windows). Keep `.pre-v15.bak` for at least `24 h`; prune it on the next `srxd` startup after `24 h`.
4. **Additive `KERNEL_V15_DDL` (`80 -> 84` `STRICT` tables):**

```sql
CREATE TABLE IF NOT EXISTS review_units (
    review_id BLOB PRIMARY KEY CHECK (length(review_id) = 16),
    task_id BLOB NOT NULL CHECK (length(task_id) = 16),
    change_id TEXT NOT NULL,
    base_commit BLOB NOT NULL CHECK (length(base_commit) = 32),
    intent_groups_cas_blake3 BLOB NOT NULL CHECK (length(intent_groups_cas_blake3) = 32),
    latest_receipt_blake3 BLOB NULL CHECK (latest_receipt_blake3 IS NULL OR length(latest_receipt_blake3) = 32),
    conflict_state TEXT NOT NULL CHECK (conflict_state IN ('Clean','Warn','Blocked','Unknown')),
    graph_completeness TEXT NOT NULL CHECK (graph_completeness IN ('Exact','Partial','Truncated','UnsupportedLang')),
    updated_ns INTEGER NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS idx_review_units_task ON review_units(task_id);

CREATE TABLE IF NOT EXISTS review_dismissed_feedback (
    dismissal_id BLOB PRIMARY KEY CHECK (length(dismissal_id) = 16),
    repo_id TEXT NOT NULL,
    rule_or_finding_id TEXT NOT NULL,
    symbol_fingerprint BLOB NOT NULL CHECK (length(symbol_fingerprint) = 32),
    reason TEXT NOT NULL,
    actor_id TEXT NOT NULL,
    created_ns INTEGER NOT NULL,
    UNIQUE(repo_id, rule_or_finding_id, symbol_fingerprint)
) STRICT;

CREATE TABLE IF NOT EXISTS semantic_conflict_snapshots (
    conflict_id BLOB PRIMARY KEY CHECK (length(conflict_id) = 16),
    worktree_a TEXT NOT NULL,
    worktree_b TEXT NOT NULL,
    tier TEXT NOT NULL CHECK (tier IN ('tier0_merge','tier1_scip','tier2_refinery')),
    symbol_key TEXT NOT NULL,
    severity TEXT NOT NULL CHECK (severity IN ('Info','Warn','Block')),
    completeness TEXT NOT NULL CHECK (completeness IN ('Exact','Partial','Truncated','UnsupportedLang')),
    resolved_ns INTEGER NULL
) STRICT;
CREATE INDEX IF NOT EXISTS idx_conflicts_unresolved ON semantic_conflict_snapshots(resolved_ns);

CREATE TABLE IF NOT EXISTS eval_runs (
    eval_run_id BLOB PRIMARY KEY CHECK (length(eval_run_id) = 16),
    suite_name TEXT NOT NULL,
    candidate_model TEXT NOT NULL,
    rules_sha256 BLOB NOT NULL CHECK (length(rules_sha256) = 32),
    cap_usd_micros INTEGER NOT NULL CHECK (cap_usd_micros > 0),
    spent_usd_micros INTEGER NOT NULL DEFAULT 0 CHECK (spent_usd_micros >= 0),
    tasks_total INTEGER NOT NULL CHECK (tasks_total >= 0),
    tasks_passed INTEGER NOT NULL DEFAULT 0 CHECK (tasks_passed >= 0 AND tasks_passed <= tasks_total),
    conflicts_count INTEGER NOT NULL DEFAULT 0 CHECK (conflicts_count >= 0),
    resume_cursor INTEGER NOT NULL DEFAULT 0 CHECK (resume_cursor >= 0 AND resume_cursor <= tasks_total),
    report_cas_blake3 BLOB NULL CHECK (report_cas_blake3 IS NULL OR length(report_cas_blake3) = 32),
    status TEXT NOT NULL CHECK (status IN ('Queued','Running','PausedCap','Completed','Failed')),
    created_ns INTEGER NOT NULL
) STRICT;
```

5. **Normalized `symbol_fingerprint` and deterministic intent grouping:** Compute `symbol_fingerprint` as `BLAKE3(normalized_ast_kind || '\0' || normalized_name || '\0' || canonical_rel_path)` with whitespace removed so formatting edits do not resurrect dismissed notes. Group changed hunks inside `srx-vcs/src/hunk.rs` by module path and test-file name patterns (`0` LLM tokens; no `tree-sitter` dependency in `srx-vcs`). Optional LLM summaries sit behind a user opt-in and `Bucket N` badge.
6. **Peer sync:** `srx-collab` replicates `review_units` and `review_dismissed_feedback` with its clean-room `LocalCrdtStore` (`crates/srx-collab/src/crdt.rs`, zero `loro`) and existing `CobKind::Review` (`crates/srx-collab/src/lib.rs:156-160`).

### 4. Turn-Boundary Semantic Conflict Guard

```mermaid
flowchart LR
    Commit["Agent Turn Commit in CoW Worktree"] --> T0["Tier 0 (L1 srx-vcs, under 100 ms): file_edit_intents + git merge-tree"]
    T0 -->|"Textual or Path Overlap"| Flag["Record SemanticConflict + SteerDelta"]
    T0 -->|"Clean Textual Merge"| T1["Tier 1 (srxd to L2 srx-index): Normalized SCIP Export Hashes"]
    T1 -->|"Signature Break or Partial"| Flag
    T1 -->|"Compatible (Exact)"| T2["Tier 2 (L1 LocalRefineryQueue): Speculative Build + VerifyLane 0/1"]
    T2 -->|"Pass"| Ready["ReviewUnit Ready"]
    T2 -->|"Fail"| Flag
```

* **Tier 0 (`L1` `srx-vcs`):** Checks `file_edit_intents` (`srx-kernel.db` existing intent lock records) and probes `git --version` for `git >= 2.38` (`GPL-2.0` `Interop`) with a `100 ms` timeout. Older or missing `git` falls back to `file_edit_intents` only and marks `completeness = Partial`.
* **Tier 1 (`srxd` -> `L2` `srx-index`):** `srxd` coordinates `L1` to `L2` without any upward crate edge. `crates/srx-index/src/scip.rs` hashes normalized non-truncated signature spans (with zero `160 B` truncation) and propagates `GraphCompleteness` (`Exact`, `Partial`, `Truncated`, `UnsupportedLang`). Supported languages remain `.rs`, `.ts/.tsx`, `.js/.jsx`, `.py`, and `.go`. `Tier 1` is a heuristic early warning, not a substitute for `Tier 2`.
* **Tier 2 (`L1` `LocalRefineryQueue`):** Runs speculative merged-tree compile and `VerifyLane 0/1` tests before human merge approval.

### 5. Unified Out-of-Process `SandboxCapabilities`

| Host OS | `Tier1MicroVm` Backend | `Tier2OsSandbox` Fallback | Snapshot and Egress |
| :--- | :--- | :--- | :--- |
| Linux (`x86_64` / `aarch64`) | Optional `MandrhRpcSandbox` (`0x0D90..=0x0D98` over UDS `0600` + `SO_PEERCRED` to `mn-vmm` Firecracker `>= 1.19.0`) | `bwrap` + `Landlock` + `seccomp-bpf` + `netns` (`Strict`) | `ForkTier::TierA` blocked unless `HostStatusV2` reports `prng_reseed_verified == true`; `ForkTier::TierB` (`CoW FS`) otherwise. |
| macOS 26+ Apple Silicon | `AppleContainerSandbox` (`Interop` CLI driver for `apple/containerization`, APFS `clonefile` CoW) | `Seatbelt` (`BestEffort`) | `ForkTier::TierB` + host `srx-proxy` egress; `TierA` unavailable. |
| Windows 10/11 (`x86_64`) | Opt-in post-`v0.1.0` (`microsoft/nvx`) | Job Objects + AppContainer (`BestEffort`) | `ForkTier::TierB` + host `srx-proxy` egress; `TierA` unavailable. |

* **Honest capability probes:** Fix `crates/srx-sandbox/src/provider.rs::probe_capabilities()` so it never reports `Tier1MicroVm` or `Strict` unless an executable driver is present and reachable. Add `memory_fork_verified: bool` and `backend_kind: SandboxBackendKind` to `SandboxCapabilities` (`crates/srx-sandbox/src/types.rs`). Fail closed when a policy requests `Strict` and no `Strict` or `Tier1MicroVm` backend exists.
* **IPC security and hygiene:** Require UDS mode `0600`, `SO_PEERCRED` peer-UID check, per-op timeouts (`5 s` status, `30 s` fork/commit), and orphan Firecracker cleanup on `srxd` restart. Remove `DEFAULT_LOCAL_RPC_PEER_ID` and `DEFAULT_SLOT_A_BACKUP` placeholders in `mandrh/crates/mn-cli/src/rpc_router.rs`.
* **External CLI pinning:** Require fixed absolute paths, SHA-256 verification, and safe path-canonicalized CoW writeback (no symlink escape) for `apple/containerization` and Windows `nvx`.

### 6. Deterministic Replay and MVP Wasm Eval Runner

* **Layer-clean coordinator:** Keep `srx-verify` strictly in `L1`. Place the `EvalRunner` coordinator in `srxd` (`L0` IPC orchestrator), calling `srx-verify` (`L1`), `srx-oracle` (`L2`), and `srx-wasm` (`L4`) over `srx-proto`.
* **`ReplayTapeV2` and probe budgets:** Define `ReplayTapeV2` over existing `ReplayTurnRecordV2` (`crates/srx-proto/src/frontier.rs`). Reuse `shadow_outbox` before credential injection. Mint a distinct `campaign_id` per eval run so `srx-oracle`'s `<= 3` holdout probe cap never collides with interactive tasks or leaks holdout text.
* **Spend limit and crash safety:** Enforce `EvalUsdCap` (`cap_usd_micros`, default `$10`) with `srx-llm::lease::SpendReservationGuard` with automatic drop-release on `SIGINT` and per-task `resume_cursor` checkpoints (`PausedCap`).
* **Linear-memory MVP `.wasm` (`srx_eval_v1`):** Run optional verifier plugins inside `crates/srx-wasm/src/aot.rs` (`--features aot-wasmtime`, `wasmtime = "=48.0.12"`) with pure-Rust `ParsedWasmModule` fallback when `aot-wasmtime` is off. Freeze `srx_eval_v1` as two core MVP exports (`eval_check(ptr: u32, len: u32) -> u32`, `cabi_realloc`) with `0` ambient WASI imports, fuel limits, and linear-memory caps.

### 7. Two-Way SDLC Connectors and State Boundary

* **Six SDLC providers within nine allowed names:** Keep existing `srx`, `slack`, and `stripe`; add `linear`, `jira`, `ci`, `sentry`, and `datadog` alongside `github` (`6` SDLC providers total). Reconcile `RelayBridgeKind::Discord` in `crates/srx-bots/src/connector.rs` separately.
* **`srx-bots.db` `v1 -> v2` table-rebuild migration:** Bump `PRAGMA user_version` from `1` to `2` after backup. Rebuild `bot_webhook_seen` and `bot_webhook_dlq` with the expanded `CHECK (provider IN (...))` list (SQLite ignores `CREATE TABLE IF NOT EXISTS` on existing tables). Add:

```sql
CREATE TABLE IF NOT EXISTS bot_sdlc_cursors (
    provider TEXT NOT NULL CHECK (provider IN ('srx','github','slack','stripe','linear','jira','ci','sentry','datadog')),
    external_id TEXT NOT NULL,
    correlation_id TEXT NOT NULL,
    origin_trace_id BLOB NOT NULL CHECK (length(origin_trace_id) = 16),
    hop_count INTEGER NOT NULL CHECK (hop_count >= 0 AND hop_count <= 2),
    last_event_sha256 BLOB NOT NULL CHECK (length(last_event_sha256) = 32),
    updated_ns INTEGER NOT NULL,
    PRIMARY KEY (provider, external_id)
) STRICT;
```

* **`CaMeL`-aligned webhook safety:** Inbound `TrustRank 0` payloads never drive control flow directly. Task dispatch requires a human-authored trusted trigger rule bound to allowlisted senders, per-provider `WebhookProviderProfile` HMAC-SHA256 verification, timestamp skew cap (`<= 300 s`), rate limits, and spend caps. Oversized payloads above `960 KiB` return HTTP `413` and log to DLQ. When `MAX_WEBHOOK_SEEN_NONCES` (`65_536`) fills, fail closed into DLQ. Track `origin_trace_id` and reject cycles with `hop_count > 2` (`LoopDetected` DLQ).
* **State custody:** `Local Solo Mode` runs local SQLite WAL plus `srx-relay`'s `14 d` `BlindMailbox`. `Always-On Team/CI Mode` uses external `H2` `Tantrh/sharbh-enterprise` implementations of `StateSyncAdapter` (append-only facts in signed log; linearizable `SpendLeaseV1` and single-use `ApprovalReceipt` nonces owned strictly by `srx-cluster`). `L4` `srx-cluster` stays zero-dependency in `sharbh` (`K-INV-15` intact).

### 8. Peer GUI Telemetry, Plain-English UX, and Release Receipts

* **Native `gpui` desktop and external `Prangri` peer:** Keep `srx-ui` native on `gpui 0.3.x` (`--features gpui-native` / `gpui-headless`; note `default = []`). `Prangri` (`srx-gui`, `srx-sbc`, `pn-web`) connects as an external `srx-proto` peer client and never adds a toolkit switch inside `srx-ui/src/backend.rs`.
* **Observability bridges:** Expose `vm_boot_ms`, `vm_uffd_fault_p99_us`, `vm_oom_kills_total`, `prng_reseed_verified`, and a `4 KiB`-capped stderr tail in `HostStatusV2` (`0x0D97`). Inside `prangri`, emit scrubbed `pn_ffi_panic_total` and `gpu_reset_total` from `prangri/crates/pn-ffi/src/lib.rs::srx_ffi_invoke_guarded` and forward `FfiFaultRing` (`prangri/crates/pn-ffi/src/fault_ring.rs`) snapshots over a generic `srx-proto` client telemetry opcode.
* **Plain-English UX and `srx doctor --json`:** User-facing help text exposes `srx` and the six primitives in `## Definitions`. `DoctorReport` (`#[serde(default)]` additions) exposes four status lines (`sandbox`, `secrets_vault`, `ui_renderer`, `sync_mode`) plus `certification` (`SoftwareOracle` or `HardwareCertified`).
* **Release badges:** Record capability maturity and signed `0.1.x` hardware certifications in `features/ledger.yaml` and `tools/srx-xtask/src/package/manifests.rs`.

---

## Alternatives Considered

| Alternative | Scope | ADR Impact | Build / License Risk | GA Blocker |
| :--- | :--- | :--- | :--- | :--- |
| Direct 4-repo Cargo linking | Single workspace | Cascades across 4 repos | `deny.toml` collisions, `lock` cycle, optional `-std=c23` | 4 physical hardware labs |
| Keep `ADR-0034` `21`-crate `v0.1.0` | `L0`+`L1` CLI/TUI | None | Lowest | `CUJ 1` receipts only |
| Phased lockstep convergence (`M0 -> M3B`) | Merged Track A/B | Amends `P-06`, `P-11`, `P-12` | High 4-repo lockstep tax | Unbuilt GPU + `mandrh` split |
| Zero-Postgres always-on SQLite | Single replica | None | Low | Offline webhooks + HA caps |
| Continuous keystroke `SCIP` + LLM grouping | Live checks | None | High CPU/RAM + token cost | `16 GiB` laptop saturation |

* **Direct 4-repo Cargo linking:** Couples `sharbh` and `mandrh/sharbh-binaries.lock` into a release cycle, hits `deny.toml` mismatches (`zlib-rs`, `zbus`, `Unicode-3.0`), pulls optional `pn-ffi/build.rs` `-std=c23` / `ar rcs` host steps, and replaces `gpui` with a CPU-only `softbuffer` backend without GPU compositing.
* **Keep `ADR-0034` `21`-crate `v0.1.0`:** Ships fastest on `L0`+`L1` CLI/TUI, but defers desktop, code graph, MCP, holdouts, review, and SDLC features to `v0.2.0`–`v0.4.0`.
* **Phased lockstep convergence (`M0 -> M3B`):** Amends constitutional principles `P-06`, `P-11`, and `P-12`, halts `shulni/adr/0009` cleanup, and splits `Tantrh/mandrh` before GA.
* **Zero-Postgres always-on SQLite:** Cannot receive external webhooks on offline laptops or enforce linearizable spend caps across multi-replica Kubernetes pods.
* **Continuous keystroke `SCIP` and LLM-default grouping:** Pairwise checks across `N` worktrees scale `O(N^2)` and exhaust memory on `16 GiB` laptops (estimated `400 MiB–2 GiB` LSP pool); LLM-default grouping adds an estimated `5K–30K` token cost per diff turn.

---

## Non-Functional Requirements

### Security and Privacy

* **Zero ambient secrets:** Child tools, microVMs, Wasm plugins, and SDLC connectors receive zero raw API keys, `.env` values, or SSH sockets. Host `srx-proxy` injects short-lived credentials on pinned allowlists after `AgentPolicyGate` approves.
* **Taint and replay safety:** Webhooks enter at `TrustRank 0`, pass `LinearSecretMatcher`, require trusted trigger rules, and cap cycles at `hop_count <= 2`. `ReceiptBlobV1` scrubs secrets before CAS write. Non-reversible replay actions trap in `shadow_outbox`.
* **Hypervisor safety:** `WorldForkV2` rejects `ForkTier::TierA` unless `HostStatusV2` reports `prng_reseed_verified == true`.
* **Supply-chain rules:** Core crates stay `Apache-2.0`, `rustls` only (`openssl-sys` banned), zero bundled `GPL-2.0` kernels/UKIs, and zero PostgreSQL or Kubernetes crates in `L0`–`L3` (`cargo xtask validate --all`).

### Performance, Memory, and Token Budgets

* **`srxd` (`L0`):** Idle RSS `<50 MiB`; steady-state cold start `<150 ms` (`ADEMark` strict upper bound).
* **Lazy workers:** Stopped workers use `0 MiB` of worker RSS after `idle_ttl_secs`. Fork plus IPC handshake targets `<= 50 ms`; heavy warm-up budgets (`wasmtime` Cranelift, LSP, `iroh`, SQLite WAL) track separately per worker.
* **Conflict checks and evals:** `Tier 0` targets `<100 ms`; `Tier 1` scales `O(changed_exports)`; deterministic intent grouping uses `0` LLM tokens; `EvalUsdCap` defaults to `$10`.
* **Desktop and RPC overhead:** `gpui` desktop stays `<= 180 MiB` PSS (`<= 250 MiB` `VmRSS` at `1440p`) and `0 Hz` dormant. `EXT_TAG_TRACE_CTX` adds `28 B` (`4 B` TLV header + `24 B` payload) on traced frames.

### Rollout, Compatibility, and Rollback

* **Compatibility:** `srx-audit.db` stays frozen at `user_version = 1`. `srx-kernel.db` migrates `v14 -> v15` after `.pre-v15.bak` (`>= 24 h` hold). `EXT_TAG_CAP_EXT_V2` and negotiated `HOST_RPC_FLAG_EXT_TLV` preserve `N-1` peers.
* **Rollback switches:** `SRX_SANDBOX_BACKEND=local|mandrh|interop` swaps sandboxes (note: switching to `local` changes the isolation boundary). `SRX_SYNC_MODE=solo|postgres` changes sync mode; moving from `postgres` back to `solo` requires an explicit export and reconciliation step.
* **Crash recovery:** On startup, `srxd` reaps orphan child PIDs and removes leaked temporary CoW worktrees recorded in `worktree_leases` after `SIGKILL`.
* **Milestones:** `0.1.0-alpha.1` (ADRs, wire, `KERNEL_V15_DDL`, `arch.rs`/`validate.rs`, worker pool), `0.1.0-alpha.2` (sandboxes, evals, stubs closed, 6 SDLC providers, `StateSyncAdapter` seam), `0.1.0 GA` (3-OS CI + signed `ADEMark` + `cagebench` Track B receipts).

---

## Risks & Limits

| Risk / Limit | Failure Mode | Mitigation | Detection |
| :--- | :--- | :--- | :--- |
| State split-brain | Nonce replay or stale spend cap across SQLite, `LocalCrdtStore`, and external HA backends | Zero-dep `StateSyncAdapter` seam (`K-INV-15` intact); single owner per consistency class | `sync_wall.rs` contract test |
| `Mandrh` hang or skew | `srxd` blocks or sends `flags != 0` to `N-1` peer | Capability-negotiated `HOST_RPC_FLAG_EXT_TLV`, `0600` + `SO_PEERCRED`, per-op timeouts | `mandrh_rpc.rs` `N-1` test + timeouts |
| `SCIP` false negatives | Unflagged break in >`5`-language repo, macro, or trait impl | Non-truncated span hashes, `GraphCompleteness` flag, mandatory `Tier 2` build/test | `ReviewUnit.graph_completeness` |
| CAS orphan GC / PII | Missing audit proof blob or unredacted secret in CAS | `ADR-0038` 3-step commit order, `cas_pins`, `LinearSecretMatcher`, crypto-shred erasure | `kernel_v15.rs` pin & scrub tests |
| Webhook DoS / injection | `TrustRank 0` issue triggers unwanted task or loop | Human-authored trigger rules, HMAC, rate/spend caps, `hop_count <= 2`, `CacheFull` DLQ | `sdlc_connectors.rs` + DLQ metrics |
| Eval reward hacking | Candidate model reads holdout text or burns quota | Scoped `campaign_id`, `<= 3` probe cap, `shadow_outbox`, `EvalUsdCap` | `eval_runs` status + `SpendReservationGuard` |
| Active-worker RAM spike | Multiple spawned workers exhaust `16 GiB` laptop | Global `ResourceLeaseBroker` RSS cap, priority preemption, `max_rss_mib` respawn | `sup_pool.rs` pressure test |
| `44`-crate GA delay | Late `L2`–`L4` bugs stall `v0.1.0` | Explicit phase exit gates and lazy worker isolation | `alpha.1` / `alpha.2` CI gates |

---

## Strategic Frameworks Crosswalk

| Framework | Canonical Owner | Planned Option Delta |
| :--- | :--- | :--- |
| SWOT Analysis | [sharbh.md](./sharbh.md) | Targets full parity without cross-repo Cargo cycles. |
| STRIDE Threat Model | [sovereignty.md](./sovereignty.md) | Plans `DEF-MN-02` gate, `TrustRank 0` trigger rules, `SO_PEERCRED`, and `hop_count <= 2`. |
| Competitive Positioning & TCO | [business.md](./business.md) | Plans `$0` `Apache-2.0` core covering all `12` sections of `next-gen-ade-v1-spec.md`. |
| JTBD, Personas, & Switching Costs | [gtm.md](./gtm.md) | Plans one `srx` CLI and six plain-English primitives. |
| FMEA | [architecture.md](./architecture.md) | Plans coverage for worker crashes, `pn_ffi_panic_total`, `.pre-v15.bak` fallback, and `EvalUsdCap`. |
| Go-to-Market (GTM) Strategy | [gtm.md](./gtm.md) | Plans receipt-derived `Software-Oracle` and `Hardware-Certified` badges in `features/ledger.yaml`. |

---

## Additional Resources

* `next-gen-ade-v1-spec.md` — External non-repository target ADE specification (`v1` four-phase roadmap).
* [rings.md](./rings.md), [roadmap.md](./roadmap.md), [frontier.md](./frontier.md), [vyuha.md](./vyuha.md), [assurance.md](./assurance.md) — Sharbh architectural baselines.
* [mandrh.md](./mandrh.md) ([Tantrh/mandrh](https://github.com/Tantrh/mandrh/blob/main/design/mandrh.md)), [gui.md](./gui.md) / [renderer.md](./renderer.md) ([Tantrh/prangri](https://github.com/Tantrh/prangri/blob/main/design/architecture.md)), [shulini.md](./shulini.md) ([Tantrh/shulni](https://github.com/Tantrh/shulni/blob/main/design/shulni.md)) — Sibling pillar specifications.

---

## Future Improvements

* **`Prangri` GPU backend choice (post-`v0.1.0`):** `blade-graphics` versus `wgpu` plus `vello_hybrid` stays owned by `prangri`'s standalone spike.
* **Post-`v0.1.0` `Prangri` default cutover:** Evaluate switching the desktop default only after `Prangri` passes `W1`–`W4`, `DESKTOP_ARENA` v2, CJK IME, `VER-SURF-36`, `<= 180 MiB` PSS, and `120 Hz` p99 frame time `<= 8.3 ms`.
* **Full `WASI 0.3` Component Model:** Enable `wasmtime-wasi` and `component-model` in `srx-wasm` only after `Shulni` `sn-emit-wasm` passes `G10` (`10,000` differential fuzz programs).
* **Physical `0.1.x` `Hardware-Certified` badges:** Publish signed badges for `G14` (Pi Zero 2 W), `RP2350` (`G5`), `7B–14B` (`G2`), and bare-metal KVM Firecracker UKI plus `DEF-MN-02` plus `TPM PCR 11`.

---

## Detailed Implementation Plan

Changes target three milestones: `0.1.0-alpha.1`, `0.1.0-alpha.2`, and `0.1.0 GA`. Each item lists its phase and prerequisites.

### Target Files to Create/Modify

#### 1. `adr/0040-convergence.md` (Create); `adr/0034-rings.md`, `adr/0008-microvm.md`, `adr/0038-frontier.md`, `adr/README.md` (Modify)
* **Type / Scope:** Architecture Decision Records (`sharbh`).
* **Phase:** `0.1.0-alpha.1` (Completed with [ADR-0040](../adr/0040-convergence.md)).
* **Proposed Changes:** Write `ADR-0040` with explicit links to every amended document. Add amendment notices to `adr/0034-rings.md` and `adr/0008-microvm.md`. Replace stale `MIT` wording in `adr/0008-microvm.md` with `Apache-2.0`. Update stale `KERNEL_V13_USER_VERSION = 13` text in `adr/0038-frontier.md` to `v14`. Keep `adr/0038-frontier.md` `Proposed` until its `CUJ 1` receipt exit trigger completes. Sync `adr/README.md`.

#### 2. `crates/srx-proto/src/version.rs`, `crates/srx-proto/src/lib.rs` (Modify); `crates/srx-proto/src/review.rs`, `crates/srx-proto/src/sdlc.rs` (Create)
* **Type / Scope:** Leaf `#![no_std]` wire protocol (`L0`).
* **Phase:** `0.1.0-alpha.1` (prereq: Item 1).
* **Proposed Changes:** Add `EXT_TAG_CAP_EXT_V2 = 0x0009`, `HostStatusV2 = 0x0D97`, `WorldForkV2 = 0x0D98`, `REVIEW_RANGE` (`0x0DD0..=0x0DDF`), and `SDLC_RANGE` (`0x0DE0..=0x0DEF`). Mark unassigned tail opcodes reserved. Define the `11` `#[serde(deny_unknown_fields)]` wire structs listed in `### 2.`. Re-export `review` and `sdlc` in `lib.rs`.

#### 3. `crates/srx-store/src/ddl.rs`, `crates/srx-store/src/kernel_db.rs`, `crates/srx-store/src/audit_db.rs`, `crates/srx-store/src/lib.rs` (Modify)
* **Type / Scope:** Local SQLite storage (`L0`).
* **Phase:** `0.1.0-alpha.1` (prereq: Item 2).
* **Proposed Changes:** Increase `KERNEL_SCHEMA_VERSION` from `14` (`80` tables) to `15` (`84` tables). Add the four `STRICT` tables in `### 3.` to `ddl.rs`. Implement `.pre-v15.bak` CoW backup with regular-copy fallback and `24 h` prune in `kernel_db.rs`. Add the `<4 KiB` `verify_receipts` CAS-pointer helper and blob-bundling export hook in `audit_db.rs` without schema changes. Export `KERNEL_V15_*` constants in `lib.rs`.

#### 4. `crates/srx-sandbox/src/provider.rs`, `crates/srx-sandbox/src/types.rs`, `crates/srx-sandbox/src/lib.rs`, `crates/srx-sandbox-sys/src/probe.rs` (Modify); `crates/srx-sandbox/src/tier1.rs` (Create)
* **Type / Scope:** Out-of-process `SandboxCapabilities` router (`L0`).
* **Phase:** `0.1.0-alpha.2` (prereq: Item 2, Item 13 `mandrh`).
* **Proposed Changes:** Fix `provider.rs::probe_capabilities()` to match live `spawn()` support. Wire `Tier1DispatchRouter` in `tier1.rs` for optional `MandrhRpcSandbox` (`0x0D90..=0x0D98`, UDS `0600` + `SO_PEERCRED`) and `AppleContainerSandbox` (pinned path + SHA-256). Keep Windows on `BestEffort` Job Objects plus AppContainer at `v0.1.0` (`nvx` opt-in post-`v0.1.0`). Keep `suspend()`/`resume()` `PlatformMismatch` unless backend supports them. Add `memory_fork_verified` and `backend_kind` to `SandboxCapabilities` and `#[serde(default)]` fields to `DoctorReport` in `types.rs`. Export `tier1` in `lib.rs`. Add `WHP`/`nvx` fields to `HostSandboxProbe` and `probe_windows()` in `probe.rs` for future opt-in discovery.

#### 5. `crates/srxd/src/sup.rs`, `crates/srxd/src/rpc_lanes.rs`, `crates/srxd/src/lib.rs`, `crates/srxd/src/main.rs` (Modify); `crates/srxd/src/mandrh_rpc.rs`, `crates/srxd/src/review.rs`, `crates/srxd/src/eval.rs` (Create)
* **Type / Scope:** `L0` daemon and lazy worker supervisor.
* **Phase:** `0.1.0-alpha.1` (prereq: Items 2–3).
* **Proposed Changes:** Add `WorkerPoolEntry` lazy spawn, `idle_ttl_secs`, `max_rss_mib` respawn, crash backoff, and orphan reaping in `sup.rs`. Keep `mandrh_viewport.rs` strictly on `0x0DA0..=0x0DA5`; put `0x0D90..=0x0D98` dispatch in `mandrh_rpc.rs`. Add `Lane::Sandbox` (`2` permits), `Lane::Review` (`2`), and `Lane::Sdlc` (`2`) in `rpc_lanes.rs`. Put `0x0DD0..=0x0DD4` handlers in `review.rs` and `EvalRunner` orchestration (`0x0DD5..=0x0DD7`) in `eval.rs`. Re-export modules in `lib.rs` and register CLI/startup orphan GC hooks in `main.rs`. *(Note: `srx-cluster` has no `[[bin]]` target today.)*

#### 6. `crates/srx-vcs/src/refinery.rs`, `crates/srx-vcs/src/hunk.rs`, `crates/srx-vcs/src/lib.rs`, `crates/srx-index/src/scip.rs`, `crates/srx-index/src/store.rs`, `crates/srx-index/src/lib.rs` (Modify)
* **Type / Scope:** Conflict guard and deterministic hunk grouping (`L1`/`L2`).
* **Phase:** `0.1.0-alpha.2` (prereq: Item 5).
* **Proposed Changes:** Add `Tier 0` (`git >= 2.38` probe, `100 ms` timeout, `file_edit_intents` fallback) and `Tier 2` `SemanticConflict` output in `refinery.rs`. Add module-path and test-link hunk grouping in `hunk.rs` without `tree-sitter`. Remove `160 B` truncation in `scip.rs` and add `export_signature_hashes` and `diff_peer_worktree_exports` backed by `store.rs` (not `graph.rs`, which indexes Markdown outliner graphs). Export updated functions in both `lib.rs` files.

#### 7. `crates/srx-verify/src/replay.rs`, `crates/srx-verify/src/lib.rs`, `crates/srx-wasm/Cargo.toml`, `crates/srx-wasm/src/aot.rs`, `crates/srx-wasm/src/main.rs` (Modify)
* **Type / Scope:** `ReplayTapeV2` and optional linear-memory MVP `.wasm` (`L1`/`L4`).
* **Phase:** `0.1.0-alpha.2` (prereq: Item 5).
* **Proposed Changes:** Keep `srx-verify` strictly in `L1`. Define `ReplayTapeV2` over `ReplayTurnRecordV2` in `replay.rs` and export in `lib.rs`. Wire `srx_eval_v1` linear-memory MVP execution in `crates/srx-wasm/src/aot.rs` (`--features aot-wasmtime`) with pure-Rust `ParsedWasmModule` fallback in `main.rs`. Do not add `wasmtime-wasi` or `component-model` in `srx-wasm/Cargo.toml`.

#### 8. `crates/srx-collab/src/bin/srx-collab-worker.rs`, `crates/srx-dream/Cargo.toml`, `crates/srx-dream/src/lib.rs`, `crates/srx-dream/src/main.rs` (Modify)
* **Type / Scope:** `L2` worker fixes (`srx-collab-worker` and `srx-dream`).
* **Phase:** `0.1.0-alpha.2` (prereq: Item 3).
* **Proposed Changes:** In `crates/srx-collab/src/bin/srx-collab-worker.rs` (`--features collab-live`), reject default `[1u8; 32]` identity key under `--iroh-p2p` and keep `LocalCrdtStore` (zero `loro`) with existing `CobKind::Review` (`crates/srx-collab/src/lib.rs:156-160`). In `srx-dream/src/main.rs`, replace `--self-test`-only CLI mode with idle `DreamWorker` dispatch writing rules to `$XDG_STATE_HOME/srx/rules/` (per [design/frontier.md](./frontier.md)), gated by `TrustRank` and `ResourceLeaseBroker`. Update `srx-dream/Cargo.toml` and `lib.rs` exports.

#### 9. `crates/srx-bots/src/lib.rs`, `crates/srx-bots/src/webhook.rs`, `crates/srx-bots/src/connector.rs` (Modify); `crates/srx-bots/src/sdlc.rs` (Create)
* **Type / Scope:** Six SDLC providers (`L4`).
* **Phase:** `0.1.0-alpha.2` (prereq: Items 2, 5).
* **Proposed Changes:** Add `v1 -> v2` `srx-bots.db` table-rebuild migration for `bot_webhook_seen` and `bot_webhook_dlq` (`CHECK` list with `9` names) plus `bot_sdlc_cursors` DDL in `lib.rs`. Add `WebhookProviderProfile` variants (`Linear`, `Jira`, `Ci`, `Sentry`, `Datadog`) with HMAC, skew cap, `960 KiB` oversize rejection, and `CacheFull` DLQ in `webhook.rs`. Reconcile `RelayBridgeKind::Discord` in `connector.rs`. Implement trusted trigger rule matching and `hop_count <= 2` guards in `sdlc.rs`.

#### 10. `crates/srx-cluster/Cargo.toml`, `crates/srx-cluster/src/lib.rs` (Modify); `crates/srx-cluster/src/sync.rs` (Create)
* **Type / Scope:** `L4` zero-dependency `StateSyncAdapter` seam.
* **Phase:** `0.1.0-alpha.2` (prereq: Item 2).
* **Proposed Changes:** Define `pub trait StateSyncAdapter` (methods: `put_fact`, `acquire_lease`, `consume_nonce`, `put_cursor`) in `sync.rs` and export in `lib.rs`. Keep `srx-cluster/Cargo.toml` zero-dependency (`K-INV-15` intact; PostgreSQL HA client lives in `H2` `Tantrh/sharbh-enterprise`).

#### 11. `crates/srx/src/doctor.rs`, `crates/srx/src/main.rs`, `crates/srx-ui/src/main.rs` (Modify); `crates/srx/src/review.rs`, `crates/srx/src/eval.rs`, `crates/srx/src/replay.rs` (Create)
* **Type / Scope:** Plain-English CLI and native `gpui` desktop (`L1`/`L2`).
* **Phase:** `0.1.0-alpha.2` (prereq: Items 5–7).
* **Proposed Changes:** Add `srx review`, `srx eval`, and `srx replay` subcommands with `--json` output and register them in `crates/srx/src/main.rs`. Update `doctor.rs` to print the four status lines (`sandbox`, `secrets_vault`, `ui_renderer`, `sync_mode`) plus `SoftwareOracle` or `HardwareCertified`. Keep `srx-ui` native `gpui` (`--features gpui-native`) and note IPC endpoint flags in `crates/srx-ui/src/main.rs`. Do not add a `Prangri` switch to `srx-ui/src/backend.rs`.

#### 12. `tools/srx-xtask/src/arch.rs`, `tools/srx-xtask/src/validate.rs`, `tools/srx-xtask/src/main.rs`, `features/ledger.yaml`, `design/roadmap.md`, `AGENTS.md` (Modify)
* **Type / Scope:** Dependency checks, ABI validation, and ledger sync.
* **Phase:** `0.1.0-alpha.1` (prereq: Item 1).
* **Proposed Changes:** In `arch.rs`, scan `[dependencies]`, `[dev-dependencies]`, and `[build-dependencies]` and block `pn-`, `sn-`, `mn-`, `srx-sn`, `srx-sbc`, and sibling path prefixes. In `validate.rs`, enforce `postgres`, `kube`, `k8s-openapi`, `openssl-sys`, and `libpq` bans in `L0`–`L3` plus the five ABI counter checks. Add `bench cuj1` to `print_usage` in `tools/srx-xtask/src/main.rs`. Record receipt-derived badges in `features/ledger.yaml`. Keep `design/roadmap.md` and `AGENTS.md` §6 synced to `ADR-0040`.

#### 13. Sibling Repository Wire and Telemetry Seams (`mandrh/`, `prangri/`, `shulni/`)
* **Type / Scope:** Out-of-process sibling contracts (zero reverse Cargo edges in `sharbh`).
* **Phase:** `0.1.0-alpha.2` (prereq: Item 2).
* **Proposed Changes:**
  * `mandrh/crates/mn-abi/src/rpc.rs` and `mn-cli/src/rpc_router.rs`: Add negotiated `HOST_RPC_FLAG_EXT_TLV = 0x0001`, `HostStatusV2 = 0x0D97` (`4 KiB` stderr cap), `WorldForkV2 = 0x0D98` (`ForkTier: u8`). Remove placeholder peer and backup constants.
  * `prangri/crates/pn-ffi/src/lib.rs` and `fault_ring.rs`: Emit scrubbed `pn_ffi_panic_total` and `gpu_reset_total` in `srx_ffi_invoke_guarded`. Forward `FfiFaultRing` snapshots over the `srx-proto` client telemetry opcode.
  * `shulni/crates/srx-sn/src/wasm.rs`: Optionally target `srx_eval_v1` MVP export ABI after `G10` passes.

#### 14. Automated Test Suites (`crates/*/tests/` — Create)
* **Type / Scope:** Unit, contract, and layer-compliant integration tests.
* **Phase:** `0.1.0-alpha.1` / `0.1.0-alpha.2` (paired with each item above).
* **Proposed Changes:**
  * `crates/srx-proto/tests/convergence_wire.rs`: Tests `EXT_TAG_CAP_EXT_V2`, opcode range separation, `deny_unknown_fields`, and `N-1` framing.
  * `crates/srx-store/tests/kernel_v15.rs`: Tests `KERNEL_V15_DDL`, `.pre-v15.bak` copy fallback, `cas_pins` GC protection, and `<4 KiB` `verify_receipts` overflow error.
  * `crates/srx-sandbox/tests/tier1_dispatch.rs`: Tests `probe_capabilities()` honesty, `0x0D90..=0x0D98` RPC, `DEF-MN-02` `TierA` block, and pinned CLI driver validation.
  * `crates/srxd/tests/sup_pool_and_eval.rs`: Tests lazy spawn, `idle_ttl_secs`, `max_rss_mib` respawn, `Lane::Sandbox` permits, `EvalRunner` orchestration, and `EvalUsdCap` cutoff.
  * `crates/srx-vcs/tests/hunk_cluster.rs` and `crates/srx-index/tests/scip_exports.rs`: Tests module-path clustering, `git >= 2.38` fallback, non-truncated export hashes, and `GraphCompleteness`.
  * `crates/srx-wasm/tests/eval_mvp.rs`: Tests `srx_eval_v1` fuel and linear-memory caps (with and without `aot-wasmtime`).
  * `crates/srx-collab/tests/worker_identity.rs` and `crates/srx-dream/tests/idle_dispatch.rs`: Tests `[1u8; 32]` rejection under `--iroh-p2p` and `$XDG_STATE_HOME/srx/rules/` writes.
  * `crates/srx-bots/tests/sdlc_connectors.rs`: Tests `v1 -> v2` rebuild migration, HMAC, `960 KiB` cap, `CacheFull` DLQ, trusted trigger rule, and `hop_count <= 2`.
  * `crates/srx-cluster/tests/sync_wall.rs`: Tests `StateSyncAdapter` contract and `L0`–`L3` dependency check.
  * `crates/srx/tests/convergence_cli.rs`: Tests `srx review`, `srx eval`, `srx replay`, and `srx doctor --json`.

### Verification Plan

* **Compilation and dependency checks:**
  * `cargo check --workspace` (macOS, Linux, Windows MSVC — zero C11/C23 compiler needed).
  * `cargo xtask arch check --strict` (`0` upward edges; `0` sibling crate or path edges across all three dep tables).
  * `cargo xtask validate --all` (`K-INV-15` `cargo tree` checks pass; zero `postgres`, `kube`, `k8s-openapi`, `openssl-sys`, `libpq` in `L0`–`L3`).
  * `cargo deny check`.
* **Test suites (including feature-gated targets):**
  * `cargo test --workspace`.
  * `cargo test -p srx-ui --features gpui-headless`.
  * `cargo test -p srx-wasm --features aot-wasmtime`.
  * `cargo test -p srx-collab --features collab-live`.
  * `cargo test --manifest-path mandrh/Cargo.toml`.
  * `cargo test --manifest-path prangri/Cargo.toml` and `cargo test --manifest-path prangri/crates/pn-ffi/Cargo.toml`.
  * `cargo test --manifest-path shulni/Cargo.toml`.
* **Repository checks:**
  * `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`.
  * `cargo xtask docs check && cargo xtask version check && cargo xtask flow agents check`.
* **GA receipt checks:**
  * `cargo xtask bench cuj1`: `srxd` idle RSS `<50 MiB`, cold start `<150 ms`, `0` leaked secret bytes, `cagebench` Track B anti-gaming suite pass, `0` leaked CoW worktrees after `SIGKILL`.
  * `srx doctor --json`: matches schema for `sandbox`, `secrets_vault`, `ui_renderer`, `sync_mode`, and `certification` against `features/ledger.yaml`.

---

## Research Evidence Base

| Paper | Relation | Domain | Relevance to This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Minimal micro-kernel isolation supports a lean `L0` `srxd` with lazy `L2`–`L4` workers. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` provides deny-wins authorization in `AgentPolicyGate` and `srx-proxy`. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` requires trusted control flow separate from `TrustRank 0` webhook payloads. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Reward hacking drives immutable `ReceiptBlobV1` proofs and scoped `srx-oracle` holdouts. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Fail-safe defaults justify the `DEF-MN-02` `TierA` block and zero ambient secrets. |
| [`10.1016/j.jpdc.2017.08.003`](https://doi.org/10.1016/j.jpdc.2017.08.003) | `adopt` | [crdt](../research/crdt.md) | Delta-state CRDTs match `LocalCrdtStore` replication of `review_units` and `review_dismissed_feedback`. |
