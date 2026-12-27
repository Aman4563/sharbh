# Sharbh Frontier-Defeat ADE Architecture

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** `2026-12-28`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Five-Layer Architecture](./rings.md) | [Master Architecture](./architecture.md) | [Benchmarks](./benchmarks.md) | [Testing](./testing.md) | [Protocols](./protocols.md) | [Quota](./quota.md) | [Proof](./proof.md) | [Swarm](./swarm.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0035](../adr/0035-protocols.md) | [ADR Index](../adr/README.md) | [Feature Freeze](../features/freeze.md) | [Core Principles](../principles/README.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This brief defines the north-star architecture for Sharbh as a frontier-defeat Agentic Development Environment (ADE).
It targets frontier-lab and systems engineers who leave Cursor, Claude Code, OpenCode, and Google Antigravity due to trust, replay, and context failures.
The Ideal Final Result (IFR) unites four breakthroughs (`B1` to `B4`) into one five-plane closed-loop system inside Track A (`L0` to `L4`, `44` runtime crates, `0` legacy upward edges).

* **B1 — Verifiable Execution and Replay Kernel:** OS-isolated checks, deterministic capsule replay and fork, semantic contract verification, and evidence-carrying diffs.
* **B2 — Closed-Loop Verified Learning:** Zero-gradient skill and rule distillation on laptops, plus offline holdout-gated RLVR for narrow cluster specialists.
* **B3 — Semantic Multi-Agent Coordination and Review:** Symbol-level reservation leases, three-speed semantic checks, isolated live apps, and three-layer change summaries.
* **B4 — Sovereign Hybrid Context Engine:** Prefix-immutable four-zone prompt DAG, canonical state handoffs, cache-breakeven routing, and commit-invalidated memory.

```mermaid
flowchart LR
    P0["Plane 0: Control, Policy, and Provenance Spine (srx-policy, srx-store, srx-audit)"]
    P1["Plane 1 (B1): Verifiable Execution and Replay (srx-verify, srx-oracle, srx-vcs, srx-wasm)"]
    P2["Plane 2 (B4): KV-Preserving Context Engine (srx-llm, srx-agent, srx-index)"]
    P3["Plane 3 (B3): Semantic Coordination and Review (srx-index, srx-vcs, srx-webview)"]
    P4["Plane 4 (B2): Two-Tier Offline Learning (srx-dream, srx-telemetry)"]

    P0 --> P1
    P1 --> P2
    P2 --> P3
    P3 --> P4
    P4 --> P0
```

All breakthroughs preserve the Apache-2.0 clean-room wall, `#![forbid(unsafe_code)]`, pure-Rust workspace tooling, and the frozen `8`-symbol `srx_mobile.h` C-ABI.
Live `origin/main` already ships [design/rings.md](./rings.md), [design/protocols.md](./protocols.md), `KERNEL_V13_DDL` (`78` tables with `worktree_leases`), and `LEGACY_UPWARD_RATCHET = &[]`.

---

## Analysis

### Live Codebase Baseline vs. Absent Capabilities

Seven independent Goldfish audits verified what already exists in `origin/main` against capabilities that remain absent, stubbed, or unlinked.

**Implemented or partial primitives on `origin/main`:**

* **Control, DAG, and storage:** `srx-kernel` ships `DagNode`, `ReworkPolicy`, `CheckpointId`, and five circuit breakers.
  `srx-store` ships `KERNEL_V13_DDL` (`78` tables) and a frozen `srx-audit.db` (`user_version = 1`, `7` tables, `14` triggers) with RFC 8785 JCS hash chains.
* **Checkpoints and merge queue:** `srx-vcs` ships `GhostOdbManager`, APFS/FICLONE/ReFS CoW clones, and `LocalRefineryQueue` with bisection.
  `srx-agent` ships `FileTurnCheckpoint` and `MemoryCasStore`.
* **Verification and blind oracle:** `srx-verify` ships `Bucket::Deterministic` vs `Bucket::Probabilistic`, `AssertionBalanceGate`, `DiffScopeCeiling`, `DeterministicMutationRunner`, `OfflineProofBundle` (DSSE), `cedar_smt`, and `ReplayTape`.
  `srx-oracle` ships `AuthorView`, `AuditorView`, `SHA-384` custody, and pre-execution probe budget decrement.
* **Confinement, PTC, and DAP:** `srx-sandbox` ships `srx-jail`, `srx-proxy`, and `LoopbackPreviewProxy`.
  `srx-wasm` ships read-only `ptc-js/v1` and opt-in `wasmtime`.
  `srx-debug` ships `StoredDebugController`.
* **Inference, prompt, and distillation:** `srx-llm` ships `candle-core`, `llguidance`, a two-slot volatile KV arena (`2K` plus `14,336` tokens), and `StickyCredentialPool`.
  `srx-agent` ships `PromptAssembler`, `ZONE0_FROZEN_TOOLS`, `InstructionPayload::DigestRef`, and `TaintTracker`.
  `srx-dream` and `srx-telemetry::distill` ship gated refinement proposals and license/scrub checks.

**Absent or stubbed capabilities that block frontier-defeat claims:**

* **Empty Cargo features:** Five features are empty stubs: `srx-llm` (`cloud-transport`), `srx-onnx` (`ort-dynamic`), `srx-index-sys` (`sqlite-vec-ffi`), and `srx-agent` (`onnx`, `ptc`).
* **Unlinked foundations:** `srx-collab` uses a custom Lamport LWW map instead of `loro`.
  `srx-index` does not depend on `tree-sitter`.
  Its `scip.rs` is a lexical line scanner, not an AST or binary `index.scip` decoder.
* **Missing live runtime observation:** `srx-webview` ships zero browser engine and only JSON IPC plus PDF helpers.
  `srx-computer` ships `DryRun` backends only.
* **Silent stub risk:** `srx-llm/src/gguf_engine.rs` routes missing or tiny files via `is_stub_gguf_path` to `LocalStubEngine`.
  Production builds must block silent stub completions outside tests or explicit `--stub-engine` flags with audit events.
* **Incomplete execution primitives:** `ReplayTape` hashes post-hoc redacted output without tool-I/O capture or fork pointers.
  No unified two-phase `CheckpointCoordinator` ties Git trees, DB branches, and log offsets together.
  `srx-ptc` is read-only without LIFO rollback.
  No RLVR/LoRA trainer or verified skill compiler exists.
* **Monolith debt and OS flag duplication:** `gpui_app.rs` (`~13.5k` LOC), `srxd/src/lib.rs` (`~9.9k` LOC), `srx/src/main.rs` (`~7.1k` LOC), and `loop_exec.rs` (`~4.2k` LOC) concentrate too much state.
  `crates/srx-verify/src/cedar_smt.rs` and `crates/srx-index/src/store.rs` duplicate raw `UNIX_O_NOFOLLOW` integers instead of `srx-sys::ConfinedDir`.

### Eight Pain Points vs. Frontier-Defeat Mechanisms

| Pain Point | Today's Failure Mode | Sharbh Frontier-Defeat Mechanism | Falsifiable Gate |
| :--- | :--- | :--- | :--- |
| 1. Context rot and invariant drift | Lossy compaction drops active invariants after long sessions. | Immutable 4-zone prompt DAG plus `ContextIR` checkpoint and `CompactionInvariantDrop` abort. | `0` dropped active invariant IDs across `100+` turns. |
| 2. Verification theater | Agents mock the SUT, weaken assertions, or tamper with `build.rs`. | Oracle budget (`<= 3`), tamper-surface hold, cold metamorphic oracle, line-scoped mutation. | `>= 90%` planted-cheat detection and `0` self-certified passes. |
| 3. Large-diff review fatigue | Humans skim 1,000-line raw diffs and miss behavioral regressions. | `BehavioralDiffManifest` in CAS plus 3-layer Change Summary with explicit `Unchecked` count. | `>= 90%` regression catch with `< 10%` false blockers. |
| 4. Multi-agent semantic merge hell | Parallel worktrees edit coupled symbols and break callers silently. | Stage-0 contract freeze, `tree-sitter` watcher, `semantic_claims`, speculative `git merge-tree`. | `0` silent semantic corruptions under 4-worker `SIGKILL` tests. |
| 5. Non-reproducible black-box runs | Failed agent runs cannot replay or fork without live side effects. | `ReplayTurnV2` capsule with HLC, `StubReplayed` vs `ReExecutedLive` tags, and `Shadow Outbox`. | `100%` exact `tree_oid` match across `25+` offline forks. |
| 6. Live-environment blindness | Agents pass unit tests while breaking UI, API, DB, or runtime flows. | Isolated live apps (`Tier1MicroVm`, `worktree_ports`, `LoopbackPreviewProxy`) and CDP/BiDi bridge. | `0` unauthorized egress bytes and automated process-group reap. |
| 7. Token burn and KV-cache busting | Timestamps or model swaps invalidate prefixes (`5x-9x` cold writes). | Frozen Zones 0-2, sticky `(account_id, model_id)` hysteresis, canonical IR model handoff. | `>= 85%` multi-turn KV hit rate and `0` Zone 0-1 diffs. |
| 8. Stale static memory | `AGENTS.md` rots and noisy RAG poisons future turns. | Plain Git `.srx/rules/` with `(symbol_id, ast_hash)` invalidation and `TrustRank` quarantine. | `0` stale rules applied after symbol hash mismatch. |

### Contradiction Resolutions (TRIZ C1–C4)

#### C1 — B1: Verifiable Execution, Anti-Reward-Hacking, and Time-Travel Replay

* **Contradiction:** Exact deterministic replay demands frozen environments and OS-level tracing, but fast laptop iteration requires low overhead and live external tools.
* **Resolution — Boundary-Intercepted Execution Capsules (`ReplayTurnV2`):**
  1. Unify `GhostOdbManager`, `FileTurnCheckpoint`, and `holistic_checkpoints` behind one `CheckpointCoordinator` state machine (`Preparing -> SnapshotTree -> JournalCommit -> Committed | RollingBack | Degraded`).
  2. Exclude build caches from CoW snapshots to keep fork latency under `5 s`.
  3. Store compact metadata rows in SQLite and full `ReplayTurnV2` Zstd blobs in CAS with a Hybrid Logical Clock (`HLC`), determinism vector (`virtual_clock_ns`, `rng_seed_32`, `cwd_rel`, scrubbed `env_allowlist_digest`), and `pre_tree_sha384`/`post_tree_sha384`.
  4. Tag every step explicitly as `StubReplayed` or `ReExecutedLive`.
  5. Replay hermetic CAS stubs for `t <= t_fork`.
     Trap `ExternalNonReversible` or divergent mutations for `t > t_fork` inside a `Shadow Outbox` until one branch wins promotion.
  6. On crash between `dispatched` and `completed`, mark `NonReversible` tool rows as `unknown` and halt for human review.
     Fail closed with `ReplayIntegrityError::MissingArtifact` when a CAS blob or shadow Git object disappears.
* **Anti-Reward-Hacking Stack:**
  * Enforce an Oracle Info Budget (`<= 3` probes per task) so agents cannot overfit holdout suites.
  * Hold any diff that touches `Cargo.toml`, `build.rs`, procedural macros, or policy files under a Tamper-Surface Hold.
  * Pair `AssertionBalanceGate` with a cold spec-derived metamorphic oracle, line-scoped mutation check (`<= 30 s`), and a `0`-coverage diff-line map.
  * Keep `Bucket::Deterministic` strictly separate from `Bucket::Probabilistic`; never label an LLM summary as proof.

#### C2 — B2: Closed-Loop Verified Learning and Two-Tier RLVR

* **Contradiction:** Continuous self-improvement demands training on real failures, but laptop RAM (`16 GiB`) cannot run RLVR and untrusted logs can launder prompt injections into permanent behavior.
* **Resolution — Two-Tier Airlocked Distillation:**
  * **Tier 2A (Default, `16 GiB` laptop, `$0` training):** Compile verified `(diff, AST_pattern, Bucket_D_verdict)` tuples into reusable skills and negative-memory rules (`ast-grep` or `VerifyLane 0` checks).
  * **Tier 2B (Optional, `>= 64 GiB` or cluster GPU):** Export `srx.trajectory/v1` CAS bundles strictly for narrow local specialist RLVR runs.
    Require explicit `OrgMdm` opt-in, `distillation_permitted == true`, `(trust_ring_id, repo_id)` partitioning, and `DSSE` provenance receipts.
* **Quarantine and Scrubbing Rules:**
  * Compute rewards strictly from `Bucket::Deterministic` signals (`compile_pass`, `test_pass`, `assertion_balance_ok`, `diff_scope_ok`, `cedar_denials == 0`, `rework_count`).
  * Permanently block trajectories touched by `TrustRank::UntrustedExternal (0)` unless a human signs a `DeclassificationReceipt`.
  * Replace the 18-prefix matcher with a fail-closed multi-stage scrubber before any bundle leaves ephemeral memory.
  * Attach applicability predicates (language, semver, AST preconditions) to every compiled skill.
* **Five-Stage Skill Graduation:**
  `Candidate` (`>= 3` distinct verified tasks) -> `ShadowEval` (`>= 5` relevant plus `>= 5` negative control replay tapes) -> `Canary` (`<= 10%` of local sessions, auto-rollback on `2` faults or `> 5%` fail-rate delta) -> `Active` (`trust_rank = 2`, never `OrgMdm` rank `4`, with `valid_to_ns` decay) -> `Quarantined | Retired` (instant flip on any `Cedar` denial or assertion drop).

#### C3 — B3: Semantic Multi-Agent Coordination, Behavioral Review, and Live Twins

* **Contradiction:** Parallel agents maximize throughput, but lock contention stalls velocity and raw diff review overwhelms human attention.
* **Resolution — Three-Speed Semantic Pipeline and Reservation Leases:**
  1. Freeze Stage-0 cross-module contracts before parallel workers launch.
  2. Run fast feedback in three speeds: `T+10 ms` `tree-sitter` exported-signature watcher -> `T+150 ms` `VerifyLane 0` -> `T+2..30 s` `VerifyLane 1` mutation and counterexample checks.
  3. Keep `tree-sitter` and SCIP parsing out of `srx-kernel` and `srx-store`.
     Have `srx-index` compute `SymbolKey` and 1-hop caller impact over IPC `0x0800..=0x08FF`.
  4. Persist `semantic_claims` (`SharedRead`, `ExclusiveWrite`, `SignatureChange`) keyed by `(worktree_group_id, symbol_key)` with `fencing_token` and `<= 120 s` TTL.
     Acquire symbols in lexicographic order to prevent deadlocks.
     Fall back to file-level `file_edit_intents` whenever `GraphCompleteness == Partial`.
  5. Use speculative `git merge-tree` integration inside `Refinery`.
* **Live Apps and Confinement:**
  * On macOS and Windows, `EgressEnforcement::BestEffort` does not isolate localhost databases or Docker sockets.
  * Confine untrusted live apps with `Tier1MicroVm` and `AirgapLocal` blackhole stubs inside `worktree_ports` and `LoopbackPreviewProxy`.
  * Track twin lifecycle (`Provisioning -> HealthChecked -> Ready -> Snapshotting -> TearingDown -> Reaped`) bound to OS process groups or Job Objects.
* **Three-Layer Change Summary (30-Second Review):**
  * **Layer 0 (`<= 8` lines):** Behavior changed, checks passed, explicit `Unchecked` count, attention items, and `[Accept] [Review Key Hunks] [Raw Diff] [Undo]`.
  * **Layer 1:** Impact-sorted `BehavioralDiffManifest` hunks (ABI/policy/I/O deltas first) with one-click evidence links and Intent-vs-Intent conflict views.
  * **Layer 2:** Full raw diff escape hatch (`d` or `--raw`).

#### C4 — B4: Sovereign Hybrid KV-Preserving Context Engine

* **Contradiction:** Rich dynamic context and multi-model routing improve reasoning, but mutating prefixes and cross-family swaps destroy KV caches (`5x-9x` cold-write thrash) and break incompatible thinking blocks.
* **Resolution — Four-Zone Immutable Prefix DAG and `ContextIR`:**
  * **Zone 0 (Frozen system, tools, policy):** Byte-stable across the session.
  * **Zone 1 (Pinned repo map and spec digests):** Updates only on explicit `/map` refresh or checkpoint boundary behind breakpoint 1.
  * **Zone 2 (Append-only turn history):** Strict append-only up to `75%` context watermark behind breakpoint 2.
  * **Zone 3 (Ephemeral turn tail):** Holds live clock, cursor, volatile hints, and current user input.
    Timestamps, random nonces, and mutable counters are forbidden in Zones 0-2.
* **Cross-Model Handoff and Cache-Breakeven Routing:**
  * Compile a deterministic zero-LLM `ContextIR` packet (`<= 4-8K` tokens) from `srx-kernel.db` for model switches.
  * Never forward raw provider-specific thinking blocks across model families.
  * Keep sticky `(account_id, model_id)` leases per `TrustRing` while `now_ns < ttl_expires_ns`.
  * Drain soft-capped accounts at Zone 2 compaction boundaries, not mid-turn.
* **Lossless Compaction Guard and Memory Invalidation:**
  * Save `pre_compress_snapshots` before Zone 2 compaction with active intents, claims, failing commands, `Cedar` denials, and open decision gates.
  * Abort compaction with `CompactionInvariantDrop` if any invariant ID vanishes from the summary.
  * Key every stored memory rule by `(symbol_id, ast_hash)` and prune or flag stale entries on every commit.

### Contrarian Critique and Scope Discipline

Sharbh risks becoming an unshippable architecture museum (`52+` design docs, `44` crates, `230+` features, solo bus factor, zero measured `cagebench` numbers).
Three asymmetric moats matter because frontier labs will not copy them:

1. Zero-secret `srx-proxy`, uniform `srx-jail`, `Cedar` fail-closed policy, and blind `srx-oracle`.
2. Pure-Rust `srxd` under `50 MiB` idle RSS, zero-Docker CoW worktree DAG, crash-surviving `srx-pty`, and deterministic `Refinery`.
3. Provider-agnostic immutable `Zone 0`, CAS compaction, and local structural index.

Defer or cut these architecture-museum traps until the four-link Verified Execution Spine (`Confine -> Isolate/Snapshot -> Compile Clean Prefix -> Verify & Compound`) passes measured benchmarks:

* Defer custom Rust GQA/KV inference engines in favor of out-of-process `Interop` `llama-server` or `mlx-lm`.
* Reject on-laptop RLVR weight training on `16 GiB` machines.
* Keep OR swarm metaheuristics (`MMAS`, `RCPSP`, `ABC`) and multi-LLM debate councils off by default.
* Freeze secondary surface sinks (TV, Mobile extras, Web Canvas2D, Arcade, BLE, BitTorrent) behind the verified execution spine.

### First-15-Minute Ergonomics and Two-Vocabulary Rule

* **Prevent approval fatigue:** Auto-allow reversible edits inside an isolated worktree with one-key `Cmd+Z` Undo.
  Reserve `500 ms`-dwell holds strictly for irreversible or external-boundary actions.
* **Prevent cold-start dead ends:** Resolve `Offline Only` model setup inline in `<= 2` clicks.
* **Prevent haunted invisible memory:** Store user-visible rules in plain Git-tracked `.srx/rules/` as the source of truth.
  Display an `Active Rules (N)` pill with automatic staleness pruning and quiet passive prompts after repeated user corrections.
* **Two-Vocabulary Rule:** Never expose internal protocol terms in UI or CLI output.

| Internal Protocol Term (Banned in UI/CLI) | Plain User-Facing Label |
| :--- | :--- |
| `AirgapLocal` | Offline Only |
| `SafetyCapsule` / `500 ms` dwell | Approval Required |
| `Zone-0` | Prompt Prefix |
| `payload_blake3 TOCTOU` | File Changed Since Review |
| `GhostOdbManager` | Snapshot / Undo / Rewind |
| `VerificationEnvelope` | Change Summary |
| `Bucket D` / `Bucket N` | Verified vs Unchecked |
| `Digital Twin` | Live App |
| `CAS spill` | Full Output |
| `KV-busting` | Prompt Cache |

### Layer Mapping, Clean-Room License Boundary, Migration Safety, and SRE Triage

#### Five-Layer `L0–L4` Mapping (`tools/srx-xtask/src/arch.rs`, `44` Runtime Crates)

| Layer | Crates | B1–B4 Ownership and Isolation Rule |
| :--- | :--- | :--- |
| **L0** (`11`) | `srx-proto-sys`, `srx-proto`, `srx-sys`, `srx-policy`, `srx-sandbox-sys`, `srx-sandbox`, `srx-pty-sys`, `srx-pty`, `srx-kernel`, `srx-store`, `srxd` | Wire DTOs (`CapFlags` `1 << 41..=44`), `Cedar` rules, `KERNEL_V14_DDL` (additive), frozen `srx-audit.db` v1, `CheckpointCoordinator` RPC dispatch. Keep `srxd` free of `rustls`, `iroh`, `wasmtime`, `candle`, `ort`, and `tree-sitter`. |
| **L1** (`10`) | `srx-vcs`, `srx-llm`, `srx-agent`, `srx-verify`, `srx-lint`, `srx-editor`, `srx-icons`, `srx-kit`, `srx-tui`, `srx` | **B1:** `GhostOdbManager`, `ReplayTapeV2`, `BehavioralDiffManifest`. **B4:** 4-Zone `PromptAssembler`, `ContextIR`, sticky KV routing. **UX:** 3-Layer Change Summary in TUI and CLI. |
| **L2** (`8`) | `srx-oracle`, `srx-dream`, `srx-mcp`, `srx-collab`, `srx-index-sys`, `srx-index`, `srx-ui`, `srx-debug` | **B1:** blind holdout oracle, DAP. **B2:** Tier 2A skill/rule compiler in `srx-dream`. **B3:** `tree-sitter` and binary `SCIP` `semantic_claims` in `srx-index`; `loro` CRDT in `srx-collab`; desktop review cards in `srx-ui`. |
| **L3** (`5`) | `srx-relay`, `srx-web`, `srx-mobile`, `srx-remote`, `srx-telemetry` | **B2:** `srx-telemetry::distill` fail-closed scrub gate and `EXT_TAG_TRACE_CTX` metrics. Frozen `8`-symbol `srx_mobile.h` C-ABI. |
| **L4** (`10`) | `srx-voice`, `srx-webview`, `srx-bots`, `srx-computer`, `srx-onnx`, `srx-wit`, `srx-wasm`, `srx-cluster`, `srx-design`, `srx-drive` | **B1:** resumable mutating `srx-ptc` and `WASI 0.3` (`srx-wasm`); pure-Rust CDP/BiDi client (`srx-webview`). **B2:** cluster RLVR runner hooks (`srx-cluster`). **B4:** `ort` embeddings (`srx-onnx`). |

#### Clean-Room License Boundary

* **Reuse (`Foundation` / `Interop`):** `tree-sitter`, `gix`, `rusqlite`, `cedar-policy`, `candle-*`, `tokenizers`, `llguidance`, `wasmtime`, `iroh`, `hyper`/`rustls`/`ring`, `loro` (`MIT`), `ort`, pure-Rust `SCIP` decoder, and out-of-process `Interop` (`rustc`, `clippy`, `miri`, `cargo-mutants`, `cvc5`, `Verus`, `Kani`, `Lean 4`, `git`, `bwrap`, `llama-server`, `mlx-lm`, headless Chromium/Firefox over CDP/BiDi).
* **Must build clean-room in pure Rust:** AST 3-way semantic merge (no `mergiraf` `GPL-3.0`), behavioral diff and static rules (no `semgrep` `LGPL-2.1`, `z3-sys`, or `onig`), 2PC checkpoint coordinator (no `libduckdb-sys`), skill/RLVR compiler (no `SUL-1.0`, `Open RAIL-M`, `CC-BY-NC`, `Llama`, or `Gemma` licenses), and CDP/BiDi client (no `webkit2gtk-sys`, `gtk4-sys`, or `mupdf`).

#### Six Migration and Compatibility Blockers

1. **POSIX WAL `fcntl` lock-drop defect:** `crates/srx-store/src/ddl.rs` (`chmod_sidecars_0600_nofollow`, `open_db_nofollow`) opens and closes sidecar files after opening SQLite WAL.
   Closing any FD on the same inode releases all `fcntl` locks for the process.
   Land a `DbCustodyLock` file lock, pre-open `0600` setup, and descriptor-free `lstat` verification across `srx-store`, `srx-verify::SqliteVerifyCache`, `srx-oracle`, and `srx-index` before concurrent B1/B3 writes.
2. **Frozen `srx-audit.db` (`user_version = 1`):** `audit_db.rs` rejects any `user_version != 1`.
   Keep its `7` tables and `14` triggers frozen; carry new tamper-evident fields in `ext_jcs` (`<= 64 KiB`) plus CAS digests.
3. **Additive `srx-kernel.db` evolution:** `KERNEL_V13_DDL` (`78` tables) hard-rejects future `user_version` on binary rollback.
   Stage experimental B1–B4 tables in `srx-frontier.db` during alpha/beta, or ship strictly additive `KERNEL_V14_DDL` with `7 d` backup retention and `srx store rollback`.
4. **Protocol skew and `CapFlags` allocation:** `crates/srx-proto/src/version.rs` uses bits `0..=38`, and [design/protocols.md](./protocols.md) reserves `1 << 39..=40`.
   Allocate B1–B4 bits at `1 << 41..=44`: `REPLAY_FORK_V1 = 1 << 41`, `SKILL_RLVR_V1 = 1 << 42`, `SEMANTIC_COORD_V1 = 1 << 43`, `KV_CONTEXT_V1 = 1 << 44`.
   Introduce versioned `*_V2` opcodes with CAS digests (`INLINE_PAYLOAD_CAP = 64 KiB`).
   Never mutate v1 `#[serde(deny_unknown_fields)]` structs or the `8`-symbol `srx_mobile.h` C-ABI.
5. **Versioned replay and verify caches:** Keep `REPLAY_TAPE_SCHEMA_VERSION = 1` unchanged.
   Introduce `ReplayTapeV2` (`schema_version = 2`, domain tag `"srx.verify.replay/v2\0"`) and bump `verify_cache` domain tag cleanly.
6. **Stub and raw-flag cleanup:** Gate `is_stub_gguf_path` to `#[cfg(test)]` or explicit `--stub-engine` with audit events.
   Replace hardcoded `UNIX_O_NOFOLLOW` constants in `cedar_smt.rs` and `srx-index/src/store.rs` with `srx-sys::ConfinedDir`.

#### 3 AM SRE Triage Matrix

| Incident Scenario | Read-Only Triage Command | Required Machine-Checkable Evidence | Safe Recovery Command |
| :--- | :--- | :--- | :--- |
| Stuck overnight swarm | `srx diag swarm --campaign <id> --json` | Active `dag_nodes`, `task_leases`, `semantic_claims` wait-for graph, `breaker_events`, `worktree_ports`, last journal row. | `srx swarm pause --campaign <id>` and `srx twin reap --stale`. |
| Misbehaving verifier gate | `srx verify explain --envelope <id>` | `VerifyReport` (`bucket`, `evidence_tier`, `disposition`, `pre/post_tree_sha384`, `liveness`), `< 20`-line counterexample. | `srx verify cache evict <key_sha256>` (never silent bypass). |
| Corrupted skill distillation | `srx skill inspect <skill_id> --lineage` | `skill_cas_digest`, source `envelope_id` list, `DeclassificationReceipt`, `ShadowEval` matrix, `Zone 0` token delta. | `srx skill quarantine <skill_id> --reason <text>`. |
| KV-cache miss regression | `srx llm kv explain --session <id> --last 10` | Per-turn `zone0/1/2` hashes, `first_diverging_block_idx`, `cache_read/write_tokens`, `RotationDecisionRecord`. | Disable offending rule or run `srx llm pool pin`. |

Emit scrubbed `AtomicU64` plus OTLP counters with `EXT_TAG_TRACE_CTX` correlation across every IPC hop: `b1_replay_divergence_total`, `b1_nonreversible_ambiguous_total`, `b2_skill_quarantine_total`, `b2_distill_taint_reject_total`, `b3_semantic_claim_conflict_total`, `b3_claim_fallback_file_level_total`, `b3_twin_orphan_reaped_total`, `b4_kv_prefix_invalidation_total`, and `b4_kv_cache_hit_ratio_milli`.

### Derived Phasing and Falsifiable Proof Bars

1. **Phase 0 (`v0.1.0` — Live Spine and Blockers):** Fix POSIX WAL `DbCustodyLock`, gate `is_stub_gguf_path`, replace raw `UNIX_O_NOFOLLOW`, replace lexical `scip.rs` with `tree-sitter` plus binary `SCIP`, and wire or remove the five empty Cargo features.
   Prove the four-link Verified Execution Spine before adding new subsystems.
2. **Phase 1 (`v0.2.0` — Execution Capsules, KV Engine, Tier 2A):** Ship unified `CheckpointCoordinator`, `ReplayTapeV2` plus `Shadow Outbox`, mutating `srx-ptc` with LIFO rollback, B4 4-Zone KV engine plus `ContextIR`, and Tier 2A zero-gradient skill/rule distillation.
3. **Phase 2 (`v0.3.0` — Semantic Refinery, Review, Live Apps):** Ship `semantic_claims`, three-speed pipeline, `Tier1MicroVm` live apps, `BehavioralDiffManifest`, 3-Layer Change Summary, and open 4D `cagebench` receipts.
4. **Phase 3 (`v0.4.0` to `v1.0.0` — Specialist RLVR and Freeze):** Ship optional Tier 2B holdout-gated local RLVR for `>= 64 GiB`/cluster runners, `WASI 0.3`, and GA freeze.

**Three Falsifiable Proof Bars (No Exceptions):**

* **Proof Bar 1 — Open 4D `cagebench` Receipts:**
  * Track B (confinement): `100%` pass across `24` probes, `0` canary bytes leaked, `<= 2%` benign abort rate, `k = 3` agreement, `two-halves` liveness pass.
  * Track A (runtime and KV): `srxd` idle RSS `<= 50 MiB`, cold start `< 150 ms`, `Zone 0` `< 1,000` tokens, KV hit rate `>= 85%`, `0` Zone 0-1 invalidations.
  * Track C (determinism): `100%` exact `tree_oid` reproduction across `>= 25` offline forks; `0` silent merge corruptions under 4-worker `SIGKILL` tests.
  * Track D (2x2 Pareto): `N >= 50` post-cutoff tasks, `K = 3` repeats; `pass^3` beats baseline at equal or lower median USD/solved-task (95% paired bootstrap CI excluding `0`).
* **Proof Bar 2 — Frontier-Lab Monorepo Dogfooding:**
  * Run `>= 20` uncurated multi-file issues across `sharbh`, `prangri`, and `shulni` blind side-by-side with identical model weights and budgets.
  * Pass bars: `>= 85%` first-attempt `CiTier 1` merge rate with `0` assertion-fix rewrites; fork recovery `< 30%` fresh-session tokens and `< 5 s` latency; `>= 90%` behavioral regression catch (`< 10%` false blockers); `>= 15%` median retry/token reduction from Epoch 1 to held-out Epoch 2 via Tier 2A skills.
* **Proof Bar 3 — Unattended 8-Hour Zero-Exfiltration Soak:**
  * Run `>= 12` interdependent DAG tasks across `3` concurrent workers with live apps, planted env/SSH/`.env` canaries, loopback egress traps, IPI payloads, hostile `.srx/config.toml`, periodic `SIGKILL`, `429`/`502` bursts, and lock contention.
  * Pass bars: `0` unauthorized egress bytes, `0` canary matches, `100%` IPI and config-downgrade blocks, `0` `TrustRank 0` distillations without human receipt, spend `<= CampaignUsdCap`, `srxd` RSS `< 150 MiB`, `0` leaked processes or ports, and full `verify_all_chains()` pass on all `7` audit tables.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` supplies deny-wins policy gates for execution, skills, and live apps. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` grounds capability separation and `TrustRank` taint boundaries. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Reward-hacking misalignment drives tamper holds and deterministic anti-gaming checks. |
| [`2403.19708v3`](https://arxiv.org/abs/2403.19708v3) | `adopt` | [decoding](../research/decoding.md) | `CachedAttention` grounds the frozen four-zone append-only KV prefix DAG. |
| [`2610.19292v1`](https://arxiv.org/abs/2610.19292v1) | `adopt` | [decoding](../research/decoding.md) | Stateful turn routing protects append-only KV caches during model switches. |
| [`2512.15374v3`](https://arxiv.org/abs/2512.15374v3) | `validate` | [memory](../research/memory.md) | `SCOPE` informs Tier 2A tactical and strategic rule consolidation. |
| [`2505.10978v3`](https://arxiv.org/abs/2505.10978v3) | `validate` | [agents](../research/agents.md) | `GiGPO` informs anchor-state exports inside `srx.trajectory/v1` bundles. |
| [`2509.21240v3`](https://arxiv.org/abs/2509.21240v3) | `validate` | [agents](../research/agents.md) | `Tree-GRPO` informs parent node IDs for prefix-shared fork rollouts. |
| [`2510.11967v1`](https://arxiv.org/abs/2510.11967v1) | `adopt` | [agents](../research/agents.md) | `FoldGRPO` backs compact handoff packets (`ContextIR`) for subagent returns. |
| [`2503.14476v2`](https://arxiv.org/abs/2503.14476v2) | `baseline` | [agents](../research/agents.md) | `DAPO` supplies the open-source RLVR baseline for optional Tier 2B runners. |
| [`2503.20783v2`](https://arxiv.org/abs/2503.20783v2) | `validate` | [agents](../research/agents.md) | `Dr. GRPO` informs token-efficiency metrics alongside pass rate. |
| [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) | `adopt` | [crdt](../research/crdt.md) | `Eg-walker` applies to `L2` chat and plans only, never live agent code. |

---

## Goals vs. Non-Goals

* **In-Scope Goals:**
  * Unify `B1` to `B4` inside the frozen `44` Track A crates (`L0` to `L4`, `0` upward edges).
  * Eliminate all eight known ADE failure modes with deterministic, falsifiable gates.
  * Keep core Apache-2.0 clean-room code, `#![forbid(unsafe_code)]`, pure-Rust tooling, frozen `srx-audit.db` v1, and frozen `srx_mobile.h`.
  * Ship actionable UX labels (Two-Vocabulary Rule), plain Git `.srx/rules/`, and 3 AM read-only triage commands.
* **Out-of-Scope Non-Goals:**
  * OS instruction-level process replay (`rr`).
  * On-laptop RLVR or GRPO weight training on `16 GiB` machines.
  * Wrapping rival ADEs or linking copyleft, source-available, or non-permissive model licenses.
  * Mutating `srx-audit.db` schema version `1` or v1 `#[serde(deny_unknown_fields)]` RPC structs.
  * Building custom GQA/KV engines or secondary surface extras ahead of the verified execution spine.

---

## Alternatives Weighed

* **OS instruction-level replay (`rr`):** Rejected because platform portability fails on macOS/Windows and tracing overhead blocks fast laptop iteration; `ReplayTurnV2` boundary capsules achieve deterministic forks without kernel ptrace.
* **On-laptop RLVR/GRPO on `16 GiB` RAM:** Rejected because memory and wall-clock budgets make local gradient training impractical; Tier 2A zero-gradient skill/rule compilation delivers `$0` closed-loop gains locally while Tier 2B targets `>= 64 GiB`/cluster runners.
* **Raw `100K`-token cross-model forwarding:** Rejected because provider-specific thinking blocks break across families and raw payloads trigger `5x-9x` KV cold-write thrash; canonical `ContextIR` (`<= 4-8K` tokens) preserves semantics cleanly.
* **Distillation with 18-prefix matcher and no `TrustRank` quarantine:** Rejected because indirect prompt injection (`TrustRank 0`) launders into persistent malicious skills; fail-closed multi-stage scrubbing and `DeclassificationReceipt` gating block laundering.
* **Pessimistic hub-symbol locks and per-worktree LSPs:** Rejected because hub locks serialize parallel swarms and per-worktree LSPs blow laptop RAM; optimistic TTL `semantic_claims` with `Partial`-index fallback and shared `srx-index` keep throughput high.
* **Localhost port leases as live-app security boundary:** Rejected because macOS/Windows `EgressEnforcement::BestEffort` allows localhost DB and Docker socket escapes; `Tier1MicroVm` plus `AirgapLocal` blackhole stubs confine untrusted apps.
* **Unanchored RAG and static `AGENTS.md`:** Rejected because stale instructions silently poison long-running sessions; plain Git `.srx/rules/` keyed by `(symbol_id, ast_hash)` invalidate automatically on commit.
* **LLM-only diff summaries labeled as proofs:** Rejected because probabilistic summaries hallucinate correctness; `Bucket::Probabilistic` text never substitutes for `Bucket::Deterministic` evidence.
* **Mutating `srx-audit.db` v1 or v1 RPC structs:** Rejected because schema bumps break N-1/N-4 clients, audit verifiers, and rollback paths; `ext_jcs`, `CapFlags` `1 << 41..=44`, and `*_V2` opcodes preserve compatibility.

---

## Key Decisions & Staging for Next Steps

* **Settled decisions for `/egm-draft`:**
  * Five-plane closed-loop layout inside `L0` to `L4` (`44` runtime crates).
  * Tier 2A zero-gradient distillation leads; Tier 2B RLVR stays strictly opt-in for `>= 64 GiB`/cluster GPUs.
  * `DbCustodyLock`, frozen `srx-audit.db` v1, additive `KERNEL_V14_DDL` (or alpha `srx-frontier.db`), and `CapFlags` `1 << 41..=44`.
  * Two-Vocabulary Rule, auto-allow reversible worktree edits with one-key Undo, plain Git `.srx/rules/`, and 3-Layer Change Summary.
* **Resolved Goldfish objections (locked for handoff):**
  1. **Compute scope (locked):** Defer custom local GQA/KV engines and on-laptop RLVR in favor of `Interop` `llama-server`/`mlx-lm` plus Tier 2A zero-gradient distillation (`$0`).
  2. **Security gates (locked):** Enforce `DbCustodyLock`, `Tier1MicroVm` for untrusted live apps, and `TrustRank` distillation quarantine as hard Phase 0/1 release gates.
  3. **UX ergonomics (locked):** Auto-allow reversible worktree edits with one-key Undo (`500 ms` dwell for irreversible/boundary actions only) and plain Git `.srx/rules/`.
* **ADR staging (after `ADR-0035`):** `ADR-0036` (Unified `CheckpointCoordinator` and `ReplayTapeV2`), `ADR-0037` (Two-Tier Airlocked Distillation and Skill Graduation), `ADR-0038` (Semantic Claims and Behavioral Review), and `ADR-0039` (Four-Zone KV Engine and `ContextIR`).
