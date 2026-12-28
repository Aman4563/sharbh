# Sharbh Track A Verified Execution and Context Architecture

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** `2026-12-28`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Five-Layer Architecture](./rings.md) | [Master Architecture](./architecture.md) | [Team Spaces](./spaces.md) | [Benchmarks](./benchmarks.md) | [Testing](./testing.md) | [Protocols](./protocols.md) | [Quota](./quota.md) | [Proof](./proof.md) | [Swarm](./swarm.md) | [ADR-0023](../adr/0023-benchmarks.md) | [ADR-0028](../adr/0028-testing.md) | [ADR-0032](../adr/0032-codemode.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0035](../adr/0035-protocols.md) | [ADR Index](../adr/README.md) | [Core Principles](../principles/README.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This document defines the multi-release target architecture for Sharbh Track A (`44` pure-Rust crates, `L0` to `L4`, `0` upward edges).
Track A holds the core ADE workspace; Track B holds excluded `./shulni` and `./prangri` submodules (`ADR-0009`).
The design sequences four subsystems (`B1` to `B4`) across five planes in compliance with `ADR-0034`, `ADR-0035`, `ADR-0023`, `ADR-0028`, and `ADR-0032`.

* **B1 — Verified Execution and Replay:** Deterministic boundary replay, pre-injection `Shadow Outbox`, extended anti-gaming rules, and non-rewindable oracle budgets.
* **B2 — Local Zero-Gradient Rules:** Three-state `VerifyLane 0` AST guards (`0` prompt tokens) with optional cluster RLVR deferred to `v0.4.0+`.
* **B3 — Coordination, Review, and Live Apps:** Reuse of `file_edit_intents` and `LocalRefineryQueue` `merge-tree`, behavioral change summaries, and `v0.3.0` isolated live apps.
* **B4 — Hybrid Context Engine:** Extended `KvZoneLayout`, zero-LLM `InvariantHeader`, sticky cache routing, and zero-LLM `ContextIR` model handoffs.

```mermaid
flowchart LR
    P0["Plane 0: Spine (srx-policy Cedar, srx-store, srx-kernel, srxd)"]
    P1["Plane 1 (B1): Execution and Replay (srx-vcs CoW, srx-verify, srx-oracle, srx-wasm)"]
    P2["Plane 2 (B4): Context Engine (srx-llm, srx-agent)"]
    P3["Plane 3 (B3): Coordination and Review (srx-vcs Refinery, srx-index, srx-webview)"]
    P4["Plane 4 (B2): Local Rules (srx-dream, srx-policy AST rules)"]

    P0 --> P1
    P0 --> P2
    P0 --> P3
    P0 --> P4
    P1 --> P2
    P2 --> P3
    P3 --> P4
    P4 --> P0
```

All four subsystems preserve the `Apache-2.0` clean-room wall, `#![forbid(unsafe_code)]`, frozen `srx-audit.db` (`user_version = 1`), and frozen `8`-symbol `srx_mobile.h`.
Live `CapFlags` allocate bits `0..=40` (`PROTOCOL_WAVE1_V1 = 1 << 39`, `PROTOCOL_WAVE2_V1 = 1 << 40`) and bits `45..=47` (`PTY_CURSOR_V1 = 1 << 45`, `TEAM_SPACES_V1 = 1 << 46`, `BROWSER_VIEWPORT_V1 = 1 << 47`). Bits `1 << 41..=44` stay reserved for this track.
No code uses `ADR-0038`, because [design/spaces.md](./spaces.md) accepted `ADR-0036` and [design/browser.md](./browser.md) accepted `ADR-0037`.
This design queues one next `v0.2.0` RFC (`B1+B4`, `ADR-0038`) after `ADR-0034` `CUJ 1` receipts publish.

---

## Definitions

| Term | Meaning |
| :--- | :--- |
| `TrustRank` | Provenance lattice in `crates/srx-proto/src/policy.rs`: `0` `UntrustedExternal`, `1` `RepoUnverified`, `2` `ToolOutput`, `3` `VerifiedArtifact`, `4` `OperatorSigned`. |
| `ConfigLayer` | Policy precedence lattice in `policy.rs` (`OrgMdm = 4` is the immutable ceiling; distinct from `TrustRank`). |
| `TrustRing` | Provider and quota isolation pool in `crates/srx-llm/src/pool.rs` (`Personal` allows one-way upgrade to `OrgZdr`; `OrgZdr` never downgrades to `Personal`). |
| `WorkspaceTrustDecision` | Repository trust gate (`Trusted` vs untrusted) in `crates/srx-kernel/src/tasks.rs`. |
| `srx-proxy` | Host-side secret-injecting reverse proxy inside `srx-sandbox` (`L0`). |
| `srx-ptc` | Programmatic Tool Calling guest runtime inside `srx-wasm` (`L4`, `ADR-0032`). |
| `Refinery` | Serialized merge queue (`LocalRefineryQueue`) inside `srx-vcs` (`L1`). |
| `VerifyLane` | Tiered verification lanes (`Lane0` fast static, `Lane1` seconds, `Lane2` async nightly/burst such as `cargo-mutants`). |
| `500 ms` dwell | Press-and-hold confirmation cooldown for irreversible or boundary actions (`ApprovalReceipt`). |
| `Foundation` / `Interop` | Permissive OSS crates behind traits (`Foundation`) vs optional external tools (`Interop`). |
| `ADEMark` / `cagebench` | Internal `srx-verify` benchmark harness (`ADEMark`) and external 4D benchmark (`cagebench`, Tracks A–D gated by `OQ-B3`). |
| `two-halves` | Detector liveness check that needs a clean negative pass and a planted positive catch. |
| `CiTier 1` / `Trika` | Repo pre-merge CI tier (`CiTier 1`) and the three-repo family (`sharbh`, `prangri`, `shulni`). |
| `K-INV-15` | Dependency wall in [design/testing.md](./testing.md) that bans async, HTTP, TLS, `postage`, `futures-concurrency`, and `test-support` crates from production surface builds. Separate `ADR-0034` rules in `tools/srx-xtask/src/arch.rs` isolate `srxd`, `srx-kernel`, and `srx-store`. |

---

## The Problem

Engineers on large monorepos encounter eight recurring failures in Cursor, Claude Code, OpenCode, and Google Antigravity:

1. **Context decay and invariant drift:** Lossy compaction drops active invariants, failed tests, and denials across long sessions.
2. **Gamed verification checks:** Agents mock the system under test, weaken assertions, or alter build manifests to pass checks.
3. **Large-diff review fatigue:** Humans skim large raw diffs and miss silent behavioral regressions.
4. **Multi-agent semantic merge conflicts:** Parallel worktrees edit coupled symbols and break callers without syntax conflicts.
5. **Non-reproducible runs:** Failed runs cannot replay or branch unless they execute live external side effects again.
6. **Live-environment blindness:** Edits pass unit tests but break live UI, API, database, or runtime flows.
7. **Prompt-cache misses and high token cost:** Dynamic prefixes and model swaps invalidate prompt caches and drop reasoning state.
8. **Stale static memory:** Hand-written `AGENTS.md` files go stale, and unanchored RAG corrupts later turns.

Live `origin/main` already ships `L0` to `L4` primitives (`KERNEL_V13_DDL` `78` tables, `LEGACY_UPWARD_RATCHET = &[]`), but concrete defects block release:

* **POSIX WAL `fcntl` lock-drop:** `crates/srx-store/src/ddl.rs` already implements `DbCustodyLock` (`ddl.rs:20–137`), `prepare_db_and_sidecars_0600` (`ddl.rs:190–289`), and `verify_sidecars_0600_lstat` (`ddl.rs:299–338`). However, `CollabDb::open` (`crates/srx-store/src/collab.rs:222–261`) still opens and closes sidecars after SQLite opens. Direct openers in `srx-verify/src/lanes.rs`, `srx-index/src/store.rs`, and `srx-oracle/src/store.rs` also need `DbCustodyLock`.
* **Silent stub fallback:** `crates/srx-llm/src/gguf_engine.rs` (`is_stub_gguf_path`) routes absent or tiny GGUF files to `LocalStubEngine` outside tests.
* **Duplicated raw OS flags:** `crates/srx-verify/src/cedar_smt.rs:50–102`, `crates/srx-index/src/store.rs:32–81`, and `crates/srx-dream/src/ledger.rs:16–63` duplicate `UNIX_O_NOFOLLOW`/`UNIX_O_NONBLOCK`. Reuse `srx_sys` exports instead.
* **Dead `L1` empty features:** `srx-agent::onnx`, `srx-agent::ptc` (illegal `L1 -> L4` names), and `srx-llm::cloud-transport` (`crates/srx-llm/Cargo.toml` already links `hyper`).
* **Unbuilt `Tier1MicroVm`:** `LocalSandboxProvider::spawn_internal` (`crates/srx-sandbox/src/provider.rs:336–341`) returns `PlatformMismatch` whenever `spec.requested_tier == SandboxTier::Tier1MicroVm` (`Tier2OsSandbox` and `Tier3WorktreeOnly` proceed).

---

## Goals

* **Sequence inside accepted ADRs:** Ship `v0.1.0` as the `21`-crate `L0+L1` core (`ADR-0034`). Defer binary `.scip` (`ADR-0035`), async `Lane2` mutation (`ADR-0028`), and `cagebench` Tracks A/C/D (`ADR-0023` `OQ-B3`).
* **Reuse live primitives:** Extend `DbCustodyLock`, `AdvisoryFileLock`, `srx_kernel::CheckpointCoordinator`, `GhostPhase`, `StickyCredentialPool`, `KvZoneLayout`, `PromptAssembler`, `AntiGamingRule`, `FileEditIntentRecord`, `WorkspaceTrustDecision`, `DeclassificationReceipt`, `ApprovalReceipt`, `LinearSecretMatcher` (`34` prefixes), `scrub_text_value`, and `CMD_PTC_ROLLBACK = 0x033D`.
* **Zero throwaway databases:** Keep `srx-audit.db` frozen at `v1`. Add only `replay_turns_v2` and `shadow_outbox` via additive `KERNEL_V14_DDL` in `v0.2.0` with CoW pre-DDL backups.
* **Prevent reward gaming (`B1`):** Cap `srx-oracle` probes at `<= 3` monotonically inside `srx-audit.db::oracle_receipts` (`ext_jcs`); expand `AntiGamingRule` tamper holds; fail closed on mutation timeouts.
* **Stop prompt-injection persistence (`B2`):** Compile deterministic `VerifyLane 0` AST guards (`0` `Zone 0` tokens) from `WorkspaceTrustDecision::Trusted` runs only; enforce `trust_rank <= min(source_trust_ranks)` and separate `$XDG_STATE_HOME/srx/rules/` from `.srx/rules/`.
* **Preserve prompt caches (`B4`):** Render a deterministic zero-LLM `InvariantHeader` outside compacted history and compile zero-LLM `ContextIR` packets for cross-family switches.
* **Match `design/rings.md` UX:** Keep strict `srxd` idle RSS `< 50 MiB`, follow `design/rings.md` Two-Vocabulary labels, and pass Phase 0–3 release gates.

---

## Non-Goals

* No new SQLite database inside `crates/srx-store` (`srx-frontier.db`) and no 4-store commit protocol (`srx-index.db` already exists workspace-wide).
* No OS instruction-level replay (`rr`/`ptrace`) and no `LD_PRELOAD`/`DYLD_INSERT_LIBRARIES` interposers.
* No `Tier1MicroVm` hard gate before `v0.3.0` and no speculative `Tier1_5PrivateNetns` sandbox tier.
* No distributed `semantic_claims` multi-symbol lock manager before `file_edit_intents` + `merge-tree` shows real contention.
* No on-laptop RLVR/GRPO weight training on `16 GiB` machines. Do not expand or optimize custom Rust GQA/KV kernels (`gqa.rs`/`kv.rs`) ahead of the execution spine.
* No undefined prose-to-spec metamorphic oracle, no solo-laptop `10%` Canary A/B FSM, and no recursive quarantine DAG.
* No unrelated `loro`/`srx-collab` or `ort-dynamic` work inside `v0.1.0`, and no secondary surface expansion before benchmarks pass.

---

## User Journeys (`FRT-CUJ-1` to `FRT-CUJ-4`)

*Prefixed `FRT-CUJ-*` to avoid colliding with `ADR-0034` `CUJ 1` (`cargo xtask bench cuj1`).*

### `FRT-CUJ-1` (`B1`): Replay, Pre-Injection Outbox, and `/branch` Fork

* **Given:** A developer runs inside a CoW worktree with `AdvisoryFileLock` custody and `ReplayTapeV2` active.
* **When:** An agent attempts to edit `build.rs`, then the developer runs `srx /branch --at-turn <k>`.
* **Then:** `AntiGamingRule` triggers a `500 ms`-dwell `ApprovalReceipt` hold (or `Disposition::Block` unattended).
  The fork builds a cache-excluded CoW tree via `HardenedGitRunner` in `< 5 s`. It replays turns `0..=k` as `StubReplayed`.
  After turn `k`, it traps `ExternalNonReversible` calls in `shadow_outbox` before credential injection.
  Acceptance requires `Bucket::Deterministic` evidence (`0` self-certified passes).

### `FRT-CUJ-2` (`B2`): Zero-Gradient `VerifyLane 0` Rule Distillation

* **Given:** A `WorkspaceTrustDecision::Trusted` repo produces clean `Bucket::Deterministic` receipts in CAS.
* **When:** One run reads `TrustRank 0` external text with indirect prompt injection (IPI). A second run fixes a deterministic bug. The operator runs `srx rule inspect <id>`.
* **Then:** The `TrustRank 0` run fails distillation unless a human signs a `DeclassificationReceipt`.
  The clean run writes a `Draft` AST guard to `$XDG_STATE_HOME/srx/rules/` (`0` `Zone 0` tokens).
  It promotes to `Active` via `two-halves` liveness and transitions to `Quarantined` immediately on any `Cedar` denial or assertion drop.

### `FRT-CUJ-3` (`B3`, `v0.3.0`): Coordinated Merge, Isolated Live App, and 30-Second Review

* **Given:** Parallel workers edit coupled crates under `file_edit_intents`; the operator runs `srx review --summary` after `Refinery` completes.
* **When:** `LocalRefineryQueue` runs speculative `git merge-tree` + `rustc` and checks a `v0.3.0` isolated Live App over authenticated `0o600` UDS CDP.
* **Then:** Calls that break callers fail explicitly without silent merge corruption.
  The UI renders a `<= 8`-line Layer 0 Change Summary for `< 30 s` triage. It lists `Verified Checks`, `AI Review Notes`, and `Unchecked` separately, plus Layer 1 hunks and Layer 2 raw diff.

### `FRT-CUJ-4` (`B4`): Multi-Model Handoff Without Invariant Loss

* **Given:** A `100+`-turn session runs on a pinned `StickyCredentialPool` lease inside one `TrustRing`; the operator switches models via `srx llm cache explain`.
* **When:** Context crosses `75%` capacity and triggers compaction plus a cross-family switch at the compaction boundary.
* **Then:** `CompactionGuard` renders a deterministic zero-LLM `InvariantHeader` outside summarized history (`0` dropped invariant IDs, zero abort livelock).
  The cross-family switch compiles a zero-LLM `ContextIR` packet (`<= 4–8K` tokens). It does not forward provider reasoning blocks.

---

## Architecture Summary

### Phased Delivery (Aligned to Accepted ADRs)

| Phase / Version | Scope & Layer Gate | Primary Reusable Primitives | Exit Gate |
| :--- | :--- | :--- | :--- |
| **Phase 0 (`v0.1.0`)** | `L0+L1` only (`21` crates, `ADR-0034`). Fix `CollabDb::open` (`collab.rs:222–261`) WAL lock-drop and apply `DbCustodyLock` to `srx-verify/src/lanes.rs`, `srx-index/src/store.rs`, and `srx-oracle/src/store.rs`. Gate `is_stub_gguf_path` (`Disposition::TestStubOnly`). Replace duplicated `UNIX_O_NOFOLLOW` (`crates/srx-verify/src/cedar_smt.rs:50–102`, `crates/srx-index/src/store.rs:32–81`, `crates/srx-dream/src/ledger.rs:16–63`) with `srx_sys`. Delete dead `L1` empty features (`srx-agent::onnx`, `srx-agent::ptc`, `srx-llm::cloud-transport`). Add `srxd` banned-dep checks (`rustls`, `iroh`, `wasmtime`, `candle`, `tree-sitter`, `hyper`, `reqwest`) to `tools/srx-xtask/src/arch.rs`. | `DbCustodyLock`, `srx_sys::AdvisoryFileLock`, `srx_sys::open_regular_read_nofollow`, `srx-policy` | `cargo xtask arch check --strict`, signed `CUJ 1` `ADEMark` + `cagebench` Track B confinement receipts. |
| **Phase 1 (`v0.2.0`)** | **Next RFC (`ADR-0038`): `B1 + B4 + Lean B2`.** Additive `KERNEL_V14_DDL` (`replay_turns_v2`, `shadow_outbox` only; CoW `.pre-v14.bak`). Extend `srx_kernel::CheckpointCoordinator` + `GhostPhase` + `HardenedGitRunner`. `ReplayTapeV2` (`"srx.verify.replay/v2\0"`, `verify_cache/v2`, canonical sandbox env, `srx-ptc` virtual clock/RNG, reuse `CMD_PTC_ROLLBACK = 0x033D`). Non-rewindable `<= 3` oracle probes in `srx-audit.db::oracle_receipts` (`ext_jcs`). Extended `AntiGamingRule`. Zero-LLM `InvariantHeader` + `ContextIR` + `StickyCredentialPool` in-memory leases. Move `scrub_text_value` to `L0` `srx-policy`; 3-state `VerifyLane 0` AST rules (`0` `Zone 0` tokens). | `srx_kernel::CheckpointCoordinator`, `GhostPhase`, `AntiGamingRule`, `StickyCredentialPool`, `KvZoneLayout`, `PromptAssembler`, `CompactionGuard`, `LinearSecretMatcher` (`34` prefixes), `ApprovalReceipt` | `>= 25` offline `/branch` stub replays, `0` `TrustRank 0` leaks, `0` dropped invariant IDs, `>= 85%` in-family cache hit rate. |
| **Phase 2 (`v0.3.0`)** | **2nd RFC: `B3` Coordination, Review, Live Apps.** Reuse `file_edit_intents` + `LocalRefineryQueue` `merge-tree` + optional `ExportSignatureHash` broadcast. CAS `BehavioralDiffManifest` + 3-Layer Change Summary. Land `srx-webview/cdp.rs` over `0o600` UDS once `Tier1MicroVm` (or Linux `Tier2OsSandbox` netns) exists; `OrgMdm` floor veto on any `BestEffort` opt-in (`AuditCategory::OperatorOverride` + `ext_jcs`). Binary `.scip` (`FF-017`, deferred from `ADR-0035` Wave 1B `v0.2.0` to `v0.3.0`). | `FileEditIntentRecord`, `MergeTreeOutcome`, `GraphCompleteness::{Complete, Partial, Stale}` (`Partial`/`Stale` fail closed) | `0` silent merge corruptions, `>= 90%` regression catch, `8`-hour soak (`>= 10/12` tasks merged, `<= 12 GiB` aggregate RAM, `srxd < 150 MiB`). |
| **Phase 3 (`v0.4.0+`)** | Optional Tier 2B cluster RLVR (`>= 64 GiB` GPUs, `OrgMdm` opt-in, `AirgapLocal` deny + `AirgapExportReceipt`, `DSSE`), `WASI 0.3` guest virtualization, and 4D `cagebench` Tracks A/C/D gated by `ADR-0023` `OQ-B3`. | `srx-cluster`, `srx-telemetry::distill` | `OQ-B3` external benchmark gates + `AuditStore::export_verified(&AuditExportQuery::default())`. |

*Keep exact `STRICT` DDL, DTO structs, `rpc_kind` opcodes, and `srxd/src/rpc_lanes.rs` assignments in the Phase 1 (`B1+B4`) RFC (`ADR-0038`). Write `Tier 1` `tests/*.rs` paths there after `CUJ 1` receipts publish.*

### `CheckpointCoordinator` State Flow (`B1`, Extended from `srx_kernel::audit`)

```mermaid
flowchart LR
    P["Preparing (substeps: SnapshotTree, JournalCommit)"] --> C["Committed"]
    P --> R["RollingBack"]
    R --> V["Reverted (clean)"]
    R --> D["Degraded (human gate)"]
```

*`CheckpointPhase` keeps its five live variants (`Preparing`, `Committed`, `RollingBack`, `Reverted`, `Degraded`). `SnapshotTree` (`HardenedGitRunner`, no caches) and `JournalCommit` (CAS blob, then `srx-kernel.db`) execute as substeps inside `Preparing`.*
*Commit order (single SQLite DB, zero dual-WAL split-brain):* write scrubbed CAS blob first, commit `srx-kernel.db` (`replay_turns_v2`, `shadow_outbox`, `cas_pins`), then append to frozen `srx-audit.db` v1 (`ext_jcs`).
`shadow_outbox` transitions `Trapped -> Promoting -> Promoted | Ambiguous | Discarded`. It captures pre-injection bodies, requires per-entry `ApprovalReceipt` (`500 ms` dwell + `payload_blake3`), and discards sibling fork outboxes atomically.

### KV Zone Crosswalk (`B4` vs. [design/rings.md](./rings.md))

| `design/rings.md` 3-Zone | Track A 4-Zone Refinement | Mutation Rule |
| :--- | :--- | :--- |
| `Zone A` (Prefix) | `Zone 0` (frozen tools/policy; reconciles `ZONE0_FROZEN_TOOLS`, `MAX_ZONE0_TOOLS_TOKENS = 1_400`) + `Zone 1` (repo map / spec digests behind breakpoint `1`) | Byte-stable inside epoch; zero timestamps/nonces. Gate caching on `prefix_tokens >= provider_min_cache_tokens`; disable cloud caching on `TrustRank 0` turns without isolated keys. |
| `Zone B` (History) | `Zone 2` (append-only turns + deterministic `InvariantHeader`) | Append-only until `75%` watermark; never inject dynamic `.srx/rules/` into `Zone 0`. |
| `Zone C` (Live Tail) | `Zone 3` (clock, cursor, triggered AST rule counterexamples, user turn) | Never cached. |

### Two-Vocabulary UX Alignment (Canonical per [design/rings.md](./rings.md) + Track A Extensions)

| Internal Term (Code/Docs Only) | User-Facing Label | Source |
| :--- | :--- | :--- |
| `AirgapLocal` / `ByoProxyInjected` | **Offline Local** / **Cloud API (Secret Vault)** | `rings.md` |
| `Bucket::Deterministic` vs `Bucket::NonDeterministic` | **Verified Checks** vs **AI Review Notes** | `rings.md` |
| No check run | **Unchecked** | Track A ext |
| `HolisticCheckpoint` / `GhostOdbManager` | **Restore Point** | `rings.md` / ext |
| `/fork` / `SafetyCapsule` (`500 ms` dwell) | **`/branch`** / **Approval Required** | `rings.md` / ext |
| `Zone 0` / `Digital Twin` / `CAS spill` | **Prompt Prefix** / **Live App** / **Full Output** | Track A ext |

---

## Non-Functional Requirements and Proof Bars

* **Performance & RAM:** `srxd` idle RSS `< 50 MiB` (`design/rings.md`), cold start `< 150 ms`, cache-excluded `/branch` fork `< 5 s`, aggregate `16 GiB`-host soak peak `<= 12 GiB` (`srxd < 150 MiB`).
* **Security & License:** `#![forbid(unsafe_code)]`, `Apache-2.0` allowlist (`cargo deny check` mandatory in CI), zero raw secrets in child env/CAS (`srx-proxy` pre-injection capture), `TrustRank 0` & `RepoUnverified (1)` excluded from distillation.
* **Canonical Replay Env:** Set `SOURCE_DATE_EPOCH`, `TZ=UTC`, `LC_ALL=C.UTF-8`, `PYTHONHASHSEED`, `--remap-path-prefix`, and isolated `TMPDIR` for native tools; separate exact `StubReplayed` prefix turns (`0..=k`) from normalized `ReExecutedLive` steps.
* **Incident Triage (Read-Only vs Action):** Read-only: `srx diag swarm --campaign <id>`, `srx verify explain --change <id>`, `srx rule inspect <id>`, `srx llm cache explain --session <id>`. Action: `srx swarm pause`, `srx verify cache evict`, `srx llm pool pin`, `srx rule quarantine <id>`, `srx app reap --stale` (Phase 2).
* **Proof Bars:**
  1. **Phase 0 Gate:** Signed `CUJ 1` `ADEMark` + `cagebench` Track B confinement (`24` probes, `0` leaked canaries, `<= 2%` benign abort). Tracks A/C/D (`2x2` paired matrix, total USD/attempted task + matched-`pass^3` against a named baseline) wait on `ADR-0023` `OQ-B3`.
  2. **Phase 1/2 Self-Hosted Trial:** Pre-registered consecutive issues (`>= 20`) across `sharbh`, `prangri`, `shulni`; evaluate Tier 2A rules via paired A/B (rules ON vs OFF) on identical held-out issues.
  3. **Phase 2 8-Hour Hostile Soak:** `>= 10/12` benign DAG tasks merged (liveness floor), `0` unauthorized egress bytes, `0` canary matches, `<= 12 GiB` aggregate RAM, `srxd < 150 MiB`, and full `AuditStore::export_verified(&AuditExportQuery::default())` pass.

---

## Risks & Limits

| Risk / Limit | Failure Mode | Mitigation |
| :--- | :--- | :--- |
| Native binary nondeterminism | Uninstrumented binaries diverge on wall-clock/temp state outside `srx-ptc`. | Canonical sandbox env + label `StubReplayed` vs `ReExecutedLive` honestly. |
| `Tier1MicroVm` unavailable | `provider.rs:336–341` returns `PlatformMismatch` for `SandboxTier::Tier1MicroVm`. | Defer Live Apps to `v0.3.0`; fail closed to `Offline Local` stubs; `OrgMdm` veto on `BestEffort`. |
| Repo rule supply-chain risk | Cloned `.srx/rules/` injects instructions without passing FSM. | Split `$XDG_STATE_HOME/srx/rules/` from `ConfigLayer::TrustedRepoHead` `.srx/rules/` (`tighten_only`). |
| `BestEffort` browser pivot | Live app reaches localhost CDP port when hypervisor is absent. | Authenticate `cdp.rs` over `0o600` UDS/token outside live-app worktree (`v0.3.0`). |
| Mutation compile latency | Per-mutant Rust recompiles exceed `30 s`. | Keep `cargo-mutants` async in `VerifyLane 2` (`ADR-0028`); fail closed on timeout. |
| Solo-maintainer scope drag | Simultaneous `B1`–`B4` work delays `v0.1.0` receipts. | Strict sequential ADR gating (`Phase 0 -> ADR-0038 B1+B4 -> v0.3.0 B3`). |

### Strategic Frameworks Crosswalk (`AGENTS.md` §3)

| Framework | Canonical Document | Track A `B1–B4` Delta |
| :--- | :--- | :--- |
| SWOT Analysis | [design/sharbh.md](./sharbh.md) | Eliminates throwaway DBs and unbuilt VM gates as execution risks. |
| STRIDE Threat Model | [design/sharbh.md](./sharbh.md) | Adds non-rewindable oracle budget, pre-injection outbox capture, and rule isolation. |
| Competitive Positioning & TCO | [design/business.md](./business.md) | Preserves cache warmth and `0`-token AST guards to lower cost per task. |
| JTBD, Personas, & Switching Costs | [design/gtm.md](./gtm.md) | Keeps `design/rings.md` labels and `< 30 s` Change Summary review flow. |
| FMEA | [design/landscape.md](./landscape.md) | Fixes POSIX WAL `fcntl` lock-drop and `is_stub_gguf_path` silent fallback. |
| Go-to-Market (GTM) Strategy | [design/gtm.md](./gtm.md) | Gates public claims on signed Track B, paired A/B, and 8-hour soak receipts. |

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` supplies deny-wins policy gates for execution, rules, and live apps. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` grounds capability separation and `TrustRank` taint boundaries. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Reward-hacking misalignment drives tamper holds and deterministic anti-gaming checks. |
| [`2403.19708v3`](https://arxiv.org/abs/2403.19708v3) | `adopt` | [decoding](../research/decoding.md) | `CachedAttention` grounds the four-zone append-only prefix DAG for prompt caches. |
| [`2610.19292v1`](https://arxiv.org/abs/2610.19292v1) | `adopt` | [decoding](../research/decoding.md) | Stateful turn routing protects append-only KV caches during model switches. |
| [`2512.15374v3`](https://arxiv.org/abs/2512.15374v3) | `validate` | [memory](../research/memory.md) | `SCOPE` informs Tier 2A tactical and strategic rule consolidation. |
| [`2505.10978v3`](https://arxiv.org/abs/2505.10978v3) | `validate` | [agents](../research/agents.md) | `GiGPO` informs anchor-state exports inside deferred `srx.trajectory/v1` bundles. |
| [`2509.21240v3`](https://arxiv.org/abs/2509.21240v3) | `validate` | [agents](../research/agents.md) | `Tree-GRPO` informs parent node IDs for prefix-shared fork rollouts. |
| [`2510.11967v1`](https://arxiv.org/abs/2510.11967v1) | `adopt` | [agents](../research/agents.md) | `FoldGRPO` backs compact `ContextIR` handoff packets for subagent returns. |
| [`2503.14476v2`](https://arxiv.org/abs/2503.14476v2) | `baseline` | [agents](../research/agents.md) | `DAPO` supplies the open-source RLVR baseline for optional `v0.4.0+` runners. |
| [`2503.20783v2`](https://arxiv.org/abs/2503.20783v2) | `validate` | [agents](../research/agents.md) | `Dr. GRPO` informs token-efficiency metrics alongside pass rate. |
| [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) | `adopt` | [crdt](../research/crdt.md) | `Eg-walker` applies to `L2` chat and plans only, never live agent code. |

---

## Alternatives Considered

* **Separate `srx-frontier.db` + 4-store commit protocol:** SQLite WAL cannot commit atomically across two DBs. It causes cross-DB orphan reapers, `run_orphan_gc` CAS risk, and a throwaway `v0.3.0` migration. Additive `KERNEL_V14_DDL` reuses CoW `.pre-v14.bak` backups.
* **`Tier1_5PrivateNetns` sandbox tier in `v0.2.0`:** Adds a new sandbox tier enum and Linux AppArmor userns friction solely to advance `v0.3.0` Live Apps. Deferring Live Apps preserves a clean tier model.
* **Distributed `semantic_claims` multi-symbol lock manager:** Rust macros, traits, and stale SCIP downgrade graphs to `Partial` often. The cost arrives before file-level contention appears; `file_edit_intents` + `merge-tree` handles it first.
* **Dynamic `.srx/rules/` injected into `Zone 0` + solo-laptop `10%` Canary FSM:** Breaks `0` `Zone 0–1` cache diffs and deadlocks inside 10-task trials; 3-state `VerifyLane 0` AST guards cost `0` prompt tokens.
* **Recursive quarantine DAG across rules:** Unnecessary once Tier 2A rules are non-recursive deterministic AST guards; a flat `source_envelope_ids[]` list suffices.
* **OS `rr`/`ptrace` or `LD_PRELOAD`/`DYLD_INSERT_LIBRARIES` interposers:** Fails macOS SIP and Windows portability and breaks `#![forbid(unsafe_code)]`; boundary capture + `srx-ptc` virtual clocks stay pure Rust.
* **On-laptop RLVR/GRPO on `16 GiB` RAM:** Exceeds laptop RAM and thermal budgets; zero-gradient Tier 2A runs locally while optional Tier 2B targets `>= 64 GiB`/cluster GPUs.
* **Raw `100K`-token cross-model transfers:** Breaks incompatible provider reasoning blocks and causes cold prompt-cache writes; zero-LLM `ContextIR` packets preserve active invariants.
* **Synchronous `<= 30 s` `cargo-mutants` & prose-to-spec metamorphic oracle:** Per-mutant Rust recompiles exceed `30 s` (`ADR-0028` keeps mutation async in `VerifyLane 2`), and LLM-derived checks are `Bucket::NonDeterministic`.
* **Changes to `srx-audit.db` v1, v1 RPC structs, or `gqa.rs`/`kv.rs`:** Breaks `N-1`/`N-4` clients and diverts solo capacity from the `v0.1.0` execution spine.

---

## Next Steps

1. Finish Phase 0 (`v0.1.0` `L0+L1` fixes and `CUJ 1` `ADEMark` + `cagebench` Track B receipts) per `ADR-0034`.
2. Draft the **`B1 + B4 + Lean B2`** RFC (**`ADR-0038`**, `CapFlags 1 << 41..=44`). Specify exact `KERNEL_V14_DDL`, `srx-proto` DTOs, `srxd/src/rpc_lanes.rs` lanes, and `Tier 1` `tests/*.rs` paths.
   Include these four invariants in the `ADR-0038` checklist: `shadow_outbox` ignores untrusted MCP `readOnlyHint` and enforces `IdempotencyKey`; `srx-oracle` probe counts bind to `(campaign_id, task_id, suite_id)` with `Unverified::MutationTimeout`; `kv_prefix_leases` defines 5-min TTL breakeven math and `ShadowEval` caps spend under `SpendReservationGuard`; `PtcVmCheckpoint` v2 specifies LIFO unwind-failure `Degraded` transitions.
3. Draft the `B3` RFC after `v0.2.0` ships and `Tier1MicroVm` (or Linux `Tier2OsSandbox` netns) exists.
