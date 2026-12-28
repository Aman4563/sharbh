# Sharbh Frontier-Defeat ADE Architecture

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** In Review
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

## The Problem

Frontier-lab and systems engineers abandon Cursor, Claude Code, OpenCode, and Google Antigravity because current tools break under real monorepo load.
Eight failure modes drive that loss of trust:

1. **Context rot and invariant drift:** Lossy compaction drops active invariants, failing tests, and denials across long sessions.
2. **Verification theater:** Agents mock the system under test, weaken assertions, or alter `build.rs` to pass checks.
3. **Large-diff review fatigue:** Humans skim `1,000`-line raw diffs and miss silent behavioral regressions.
4. **Multi-agent semantic merge hell:** Parallel worktrees modify coupled symbols and break callers without syntax conflicts.
5. **Non-reproducible black-box runs:** Failed runs cannot replay or fork without repeating live external side effects.
6. **Live-environment blindness:** Edits pass unit tests while breaking live UI, API, database, or runtime flows.
7. **Token burn and KV-cache busting:** Dynamic prefixes and model swaps invalidate caches (`5x-9x` cold writes) and drop thinking state.
8. **Stale static memory:** Hand-written `AGENTS.md` files rot and unanchored RAG poisons future turns.

Live `origin/main` already ships strong `L0` to `L2` primitives.
However, concrete gaps block frontier-defeat claims today:

* Five Cargo features remain empty stubs: `srx-llm` (`cloud-transport`), `srx-onnx` (`ort-dynamic`), `srx-index-sys` (`sqlite-vec-ffi`), and `srx-agent` (`onnx`, `ptc`).
* `srx-index/src/scip.rs` scans lines lexically without `tree-sitter` or binary `index.scip` parsing.
* `srx-collab` lacks `loro`, and `srx-webview` ships zero browser engine.
* `srx-llm/src/gguf_engine.rs` silently falls back to `LocalStubEngine` through `is_stub_gguf_path`.
* `crates/srx-store/src/ddl.rs` opens and closes WAL sidecar files after SQLite opens, which drops POSIX `fcntl` locks for the process.

This design solves all eight failure modes and closes the baseline gaps without breaking `Apache-2.0`, `srx-audit.db` v1, or `srx_mobile.h`.

---

## Goals

* **Unify `B1` to `B4` inside Track A:** Ship all four breakthroughs across the frozen `44` runtime crates (`L0` to `L4`, `0` upward edges).
* **Eliminate verification theater:** Pair Oracle Info Budget (`<= 3` probes), Tamper-Surface Hold, cold metamorphic checks, and `<= 30 s` line-scoped mutation.
  Target `>= 90%` planted-cheat detection and `0` self-certified passes.
* **Enable deterministic fork and replay (`B1`):** Materialize build-cache-excluded CoW forks in `< 5 s` with `100%` exact `tree_oid` match across `>= 25` offline forks.
  Tag every step as `StubReplayed` or `ReExecutedLive` and trap `ExternalNonReversible` calls in a `Shadow Outbox`.
* **Compound verified learning locally (`B2`):** Lead with Tier 2A zero-gradient skill and rule distillation (`$0` training) plus `Interop` `llama-server` or `mlx-lm`.
  Target `>= 15%` median retry or token reduction on held-out tasks with `0` `TrustRank 0` leaks.
* **Prevent semantic merge corruption (`B3`):** Achieve `0` silent semantic corruptions across four-worker `SIGKILL` tests and catch `>= 90%` of behavioral regressions (`< 10%` false blockers).
* **Preserve KV caches across `100+` turns (`B4`):** Maintain `>= 85%` multi-turn KV hit rate, `0` Zone 0-1 prefix diffs, and `0` dropped active invariant IDs across compaction.
* **Enforce hard Phase 0/1 gates:** Land `DbCustodyLock`, `Tier1MicroVm` for untrusted live apps, and `TrustRank` distillation quarantine before enabling autonomous runs.
* **Ship human-legible ergonomics:** Auto-allow reversible worktree edits with one-key Undo, reserve `500 ms` dwell for boundary actions, store rules in plain Git `.srx/rules/`, and follow the Two-Vocabulary Rule.
* **Pass all three Proof Bars:** Meet every quantitative gate in 4D `cagebench`, `>= 20` blind Trika dogfooding issues, and the `8`-hour hostile-honeypot soak (`0` exfiltrated bytes, `srxd` RSS `< 150 MiB`).

---

## Non-Goals

* OS instruction-level process replay (`rr` or kernel `ptrace` recording).
* On-laptop RLVR or GRPO weight training on `16 GiB` machines.
* Custom Rust GQA or KV inference engines ahead of the Verified Execution Spine.
* Wrapping rival ADEs or linking copyleft, source-available, or non-permissive model licenses.
* Mutating frozen `srx-audit.db` (`user_version = 1`), v1 `#[serde(deny_unknown_fields)]` RPC structs, or the `8`-symbol `srx_mobile.h` C-ABI.
* Expanding secondary surface sinks (TV, extra Mobile features, Web Canvas2D, Arcade, BLE, BitTorrent) before the spine passes measured benchmarks.

---

## Open Questions

None. All three architectural questions resolved on `2026-12-28`:

* **Question 1 (locked):** Store mutable `B1` to `B4` state in a separate `DbCustodyLock`-guarded `srx-frontier.db` (`user_version = 1`) during `v0.2.0` alpha and beta; keep `srx-kernel.db` at `KERNEL_V13_DDL` (`78` tables) with deterministic startup orphan reaping.
* **Question 2 (locked):** Capture `ReplayTapeV2` stubs at `srx-proxy`, `LoopbackPreviewProxy`, and tool-runner boundaries for native binaries, plus deterministic `virtual_clock_ns` and `rng_seed_32` inside `srx-ptc` and `WASI 0.3` guests (zero preload hooks).
* **Question 3 (locked):** Fail closed to `Offline Only` blackhole stubs when `Tier1MicroVm` is absent; permit explicit session-scoped human `Approval Required` (`500 ms` dwell) `BestEffort` opt-in for interactive `TrustRank >= 2` local repos only.

---

## Critical User Journeys (CUJs)

### CUJ 1 (`B1`): Verifiable Execution, Anti-Cheat Hold, and Mid-Task Fork

* **Given:** A developer works inside an isolated CoW worktree with `DbCustodyLock` active and `ReplayTapeV2` enabled.
* **When:** An agent applies reversible code edits, then attempts to edit `build.rs`, and the developer forks the session at turn `k` with `srx fork <session> --at-turn <k>`.
* **Then:** Reversible worktree edits apply without prompts and expose one-key Undo.
  The `build.rs` edit pauses under an `Approval Required` (`500 ms` dwell) Tamper-Surface Hold.
  The fork materializes a build-cache-excluded CoW worktree in `< 5 s`, replays turns `0..=k` as `StubReplayed`, and traps `ExternalNonReversible` calls for `t > k` inside a `Shadow Outbox`.
  Final acceptance requires `Bucket::Deterministic` evidence (`0` self-certified passes).

### CUJ 2 (`B2`): Tier 2A Zero-Gradient Learning and Taint Quarantine

* **Given:** The daemon stores completed `Bucket::Deterministic` receipts in CAS alongside plain Git `.srx/rules/`.
* **When:** One trajectory reads untrusted external input (`TrustRank 0`) with an indirect prompt injection, and three clean trajectories pass identical deterministic checks.
* **Then:** The `TrustRank 0` trajectory fails distillation permanently unless a human signs a `DeclassificationReceipt`.
  The three clean trajectories synthesize a `Candidate` rule that passes `ShadowEval` (`>= 5` relevant and `>= 5` negative replay tapes) and `Canary` (`<= 10%` of local sessions).
  The rule writes to plain Git `.srx/rules/` with `(symbol_id, ast_hash)` metadata and flips to `Quarantined` at once on any `Cedar` denial or assertion drop.

### CUJ 3 (`B3`): Parallel Semantic Swarm, Live App Verification, and 30-Second Review

* **Given:** Four parallel workers edit coupled Rust crates under a shared `worktree_group_id` with an active `Tier1MicroVm` live app.
* **When:** One worker takes a `SignatureChange` claim, a second worker reads stale `Partial` index data, and a third worker receives `SIGKILL` mid-run.
* **Then:** `semantic_claims` locks the exported symbol and 1-hop callers in lexicographic order without deadlocks.
  The `Partial` index path escalates automatically to file-level `file_edit_intents` locking.
  `srxd` reaps the dead worker lease, live-app process group, and `worktree_ports` atomically.
  `Refinery` emits a CAS `BehavioralDiffManifest` rendered as a `<= 8`-line Layer 0 Change Summary (`Verified` vs `Unchecked`), Layer 1 impact hunks, and Layer 2 raw diff.

### CUJ 4 (`B4`): Multi-Model Handoff Without KV Thrash or Context Amnesia

* **Given:** A `100+`-turn session runs on a pinned `(account_id, model_id)` pair inside one `TrustRing` with immutable Zones 0-2.
* **When:** Context crosses `75%` capacity, compaction runs, and the router switches to a different model family at the compaction boundary.
* **Then:** In-family turns keep `>= 85%` KV hit rate with `0` Zone 0-1 byte changes.
  Compaction aborts with `CompactionInvariantDrop` if any active intent, claim, failing command, or denial vanishes from the summary.
  The cross-family switch compiles a zero-LLM `ContextIR` packet (`<= 4-8K` tokens) and sends zero raw provider thinking blocks.
  Subsequent commits prune or flag any `.srx/rules/` entry whose `(symbol_id, ast_hash)` no longer matches.

---

## Technical Plan (Architecture)

This plan maps breakthroughs `B1` to `B4` onto Sharbh's five-plane closed-loop layout inside the frozen `44` Track A runtime crates (`L0` to `L4`, `LEGACY_UPWARD_RATCHET = &[]`).

### Five-Plane Architecture and `L0–L4` Crate Ownership

| Layer | Crates (`44` total) | B1–B4 Ownership and Isolation Rule |
| :--- | :--- | :--- |
| **L0** (`11`) | `srx-proto-sys`, `srx-proto`, `srx-sys`, `srx-policy`, `srx-sandbox-sys`, `srx-sandbox`, `srx-pty-sys`, `srx-pty`, `srx-kernel`, `srx-store`, `srxd` | Wire DTOs (`CapFlags` `1 << 41..=44`, disjoint `rpc_kind`), `Cedar` rules, `DbCustodyLock`, `srx-frontier.db` (`v1`), frozen `srx-audit.db` (`v1`), `CheckpointCoordinator` dispatch. Keep `srxd` free of `rustls`, `iroh`, `wasmtime`, `candle`, `ort`, and `tree-sitter`. |
| **L1** (`10`) | `srx-vcs`, `srx-llm`, `srx-agent`, `srx-verify`, `srx-lint`, `srx-editor`, `srx-icons`, `srx-kit`, `srx-tui`, `srx` | **B1:** `GhostOdbManager`, `ReplayTapeV2`, `BehavioralDiffManifest`. **B4:** 4-Zone `PromptAssembler`, `ContextIR`, sticky KV routing. **UX:** 3-Layer Change Summary and Two-Vocabulary labels in CLI and TUI. |
| **L2** (`8`) | `srx-oracle`, `srx-dream`, `srx-mcp`, `srx-collab`, `srx-index-sys`, `srx-index`, `srx-ui`, `srx-debug` | **B1:** blind holdout oracle, DAP. **B2:** Tier 2A skill and rule compiler in `srx-dream`. **B3:** `tree-sitter` and binary `SCIP` `semantic_claims` in `srx-index`; `loro` CRDT in `srx-collab`; desktop review cards in `srx-ui`. |
| **L3** (`5`) | `srx-relay`, `srx-web`, `srx-mobile`, `srx-remote`, `srx-telemetry` | **B2:** `srx-telemetry::distill` fail-closed scrub gate and `EXT_TAG_TRACE_CTX` metrics. Frozen `8`-symbol `srx_mobile.h` C-ABI. |
| **L4** (`10`) | `srx-voice`, `srx-webview`, `srx-bots`, `srx-computer`, `srx-onnx`, `srx-wit`, `srx-wasm`, `srx-cluster`, `srx-design`, `srx-drive` | **B1:** resumable mutating `srx-ptc` and `WASI 0.3` (`srx-wasm`); pure-Rust CDP/BiDi client (`srx-webview`). **B2:** cluster RLVR runner hooks (`srx-cluster`). **B4:** `ort` embeddings (`srx-onnx`). |

`K-INV-15` keeps `tree-sitter` and SCIP parsers strictly out of `srx-kernel` and `srx-store`.
Workers invoke `srx-index`, `srx-oracle`, `srx-verify`, and `srx-llm` through framed `srx-proto` IPC only.

### Plane 0: Storage Custody, `srx-frontier.db`, and Wire Contracts

#### `DbCustodyLock` and Frozen `srx-audit.db`

`crates/srx-store/src/ddl.rs` (`chmod_sidecars_0600_nofollow`, `open_db_nofollow`) currently opens and closes WAL sidecars after SQLite opens.
Closing any descriptor on the same inode releases all POSIX `fcntl` locks for the process.
Phase 0 lands `DbCustodyLock` across `srx-store`, `srx-verify::SqliteVerifyCache`, `srx-oracle`, `srx-index`, and `srx-frontier.db`:

1. Acquire an exclusive lock on `<db_path>.lock` before SQLite opens.
2. Set `0o600` permissions on `.db`, `-wal`, and `-shm` before `Connection::open_with_flags`.
3. Verify sidecar permissions after open with descriptor-free `lstat` only.

`srx-audit.db` stays permanently frozen at `user_version = 1` (`7` tables, `14` triggers, RFC 8785 JCS hash chains).
Record all new tamper-evident `B1` to `B4` evidence inside `ext_jcs` (`<= 64 KiB`) plus CAS content digests.

#### Alpha and Beta State Schema (`srx-frontier.db`, `user_version = 1`)

Per locked Question 1, isolate mutable `B1` to `B4` tables inside `srx-frontier.db` during `v0.2.0` alpha and beta.
Keep `srx-kernel.db` frozen at `KERNEL_V13_DDL` (`78` tables) for clean `v13` binary rollback.
On daemon start, run `reap_orphan_claims` and `reap_orphan_twins` against live `task_leases` and `worktree_leases` rows in `srx-kernel.db`.
Consolidate into additive `KERNEL_V14_DDL` only after schema freeze for `v0.3.0`.

| Table | Primary Key | Key Columns and Invariants |
| :--- | :--- | :--- |
| `replay_turns_v2` | `(session_id, turn_index)` | `hlc_ts`, `exec_mode` (`StubReplayed` or `ReExecutedLive`), `cas_blob_digest` (`32 B`), `pre_tree_sha384`, `post_tree_sha384`, `env_allowlist_digest`, `phase` (`dispatched`, `completed`, `unknown`). |
| `shadow_outbox` | `outbox_id` (`16 B`) | `fork_session_id`, `turn_index`, `effect_class` (`ExternalNonReversible` or `Divergent`), `request_cas_digest`, `state` (`Trapped`, `Promoted`, `Discarded`). |
| `skill_candidates` | `skill_id` (`16 B`) | `skill_cas_digest`, `stage` (`Candidate`, `ShadowEval`, `Canary`, `Active`, `Quarantined`, `Retired`), `trust_rank` (`<= 2`), `declass_receipt_id`, `source_task_count`, `valid_to_ns`, `epoch`. |
| `semantic_claims` | `(worktree_group_id, symbol_key)` | `holder_lease_id` (`16 B`), `fencing_token`, `claim_mode` (`SharedRead`, `ExclusiveWrite`, `SignatureChange`), `graph_completeness` (`Full`, `Partial`), `tree_oid`, `expires_ns`. |
| `live_twins` | `twin_id` (`16 B`) | `worktree_id`, `port`, `sandbox_mode` (`Tier1MicroVm`, `BlackholeStub`, `BestEffortHuman`), `state` (`Provisioning`, `HealthChecked`, `Ready`, `Snapshotting`, `TearingDown`, `Reaped`), `pgid_or_job_id`, `expires_ns`. |
| `kv_prefix_leases` | `(session_id, model_family)` | `account_id`, `trust_ring`, `zone0_hash`, `zone1_hash`, `zone2_prefix_hash`, `last_cache_read_tok`, `last_cache_write_tok`, `ttl_expires_ns`. |

#### Disjoint `CapFlags` and `rpc_kind` Wire Constants

`crates/srx-proto/src/version.rs` uses `CapFlags` bits `0..=38`, and [design/protocols.md](./protocols.md) reserves `1 << 39..=40`.
Allocate four opt-in capability bits at `1 << 41..=44`:

* `REPLAY_FORK_V1 = 1 << 41`
* `SKILL_RLVR_V1 = 1 << 42`
* `SEMANTIC_COORD_V1 = 1 << 43`
* `KV_CONTEXT_V1 = 1 << 44`

Keep all v1 `#[serde(deny_unknown_fields)]` RPC structs and the frozen `8`-symbol `srx_mobile.h` C-ABI unchanged.
Enforce `INLINE_PAYLOAD_CAP = 64 KiB` on every new RPC by passing `32 B` CAS digests instead of inline bodies.

| Plane | Disjoint Range | New `rpc_kind` Constants |
| :--- | :--- | :--- |
| **B1 Replay and Fork** | `0x0440..=0x0445` | `CMD_REPLAY_CHECKPOINT_COMMIT` (`0x0440`), `CMD_REPLAY_FORK_SESSION` (`0x0441`), `CMD_REPLAY_INSPECT_TAPE` (`0x0442`), `CMD_REPLAY_OUTBOX_LIST` (`0x0443`), `CMD_REPLAY_OUTBOX_PROMOTE` (`0x0444`), `CMD_REPLAY_OUTBOX_DISCARD` (`0x0445`). |
| **B2 Skill and RLVR** | `0x0BF0..=0x0BF5` | `CMD_SKILL_CANDIDATE_LIST` (`0x0BF0`), `CMD_SKILL_SHADOW_EVAL` (`0x0BF1`), `CMD_SKILL_PROMOTE_STAGE` (`0x0BF2`), `CMD_SKILL_QUARANTINE` (`0x0BF3`), `CMD_SKILL_INSPECT_LINEAGE` (`0x0BF4`), `CMD_TRAJECTORY_EXPORT_V1` (`0x0BF5`). |
| **B3 Semantic, Twins, Review** | `0x0850..=0x0857` | `CMD_CLAIM_TRY_ACQUIRE` (`0x0850`), `CMD_CLAIM_RENEW` (`0x0851`), `CMD_CLAIM_RELEASE` (`0x0852`), `CMD_CLAIM_LIST_GRAPH` (`0x0853`), `CMD_TWIN_SPAWN` (`0x0854`), `CMD_TWIN_STATUS` (`0x0855`), `CMD_TWIN_REAP` (`0x0856`), `CMD_BEHAVIORAL_DIFF_GET` (`0x0857`). |
| **B4 KV and Context** | `0x0380..=0x0384` | `CMD_KV_EXPLAIN_SESSION` (`0x0380`), `CMD_KV_PIN_ACCOUNT` (`0x0381`), `CMD_CONTEXT_IR_COMPILE` (`0x0382`), `CMD_CONTEXT_COMPACT_VERIFY` (`0x0383`), `CMD_RULES_STALE_PRUNE` (`0x0384`). |

### Plane 1 (B1): `CheckpointCoordinator`, `ReplayTapeV2`, and Anti-Reward-Hacking

Unify `GhostOdbManager`, `FileTurnCheckpoint`, and `holistic_checkpoints` behind one `CheckpointCoordinator` state machine.

```mermaid
flowchart LR
    P["Preparing"] --> S["SnapshotTree (build-cache excluded)"]
    S --> J["JournalCommit (CAS + replay_turns_v2)"]
    J --> C["Committed"]
    S --> R["RollingBack"]
    J --> R
    R --> D["Degraded (human gate)"]
```

* **Build-cache-excluded snapshots:** Write orphan Git trees under `refs/srx/shadow/<session_id>/<turn_index>` through `gix` without mutating `HEAD`.
  Exclude `target/` and build caches so CoW fork materialization stays under `5 s`.
* **`ReplayTapeV2` and boundary capture (locked Question 2):**
  Keep `REPLAY_TAPE_SCHEMA_VERSION = 1` unchanged.
  Add `ReplayTapeV2` (`schema_version = 2`, domain tag `"srx.verify.replay/v2\0"`) and bump `verify_cache` cache-key hashing to `"srx.verify.cache/v2\0"`.
  Store compact turn rows in `srx-frontier.db` and full Zstd envelopes in CAS (`HLC`, `cwd_rel`, scrubbed `env_allowlist_digest`, `pre_tree_sha384`, `post_tree_sha384`).
  Capture external read stubs at `srx-proxy`, `LoopbackPreviewProxy`, and tool-runner boundaries for native binaries.
  Virtualize `virtual_clock_ns` and `rng_seed_32` inside `srx-ptc` and `WASI 0.3` guests with zero `LD_PRELOAD` or `DYLD_INSERT_LIBRARIES` hooks.
* **Fork and `Shadow Outbox`:** Replay turns `0..=k` from CAS stubs tagged `StubReplayed`.
  Switch to live policy-gated execution at `k + 1` tagged `ReExecutedLive`.
  Trap `ExternalNonReversible` or divergent calls in `shadow_outbox` until one branch wins promotion or discard.
* **Crash and missing-artifact rules:** On restart, mark any `dispatched` `ExternalNonReversible` row as `unknown` and halt for human `Approval Required` review.
  Fail closed with `ReplayIntegrityError::MissingArtifact` when a CAS blob or shadow Git tree vanishes.
* **Anti-reward-hacking stack:**
  * Cap `srx-oracle` probes at `<= 3` per task before execution.
  * Hold any diff that touches `Cargo.toml`, `build.rs`, proc-macros, or policy files under a `500 ms`-dwell Tamper-Surface Hold.
  * Run `AssertionBalanceGate`, a cold spec-derived metamorphic oracle, line-scoped mutation (`<= 30 s`), and a `0`-coverage diff-line map.
  * Keep `Bucket::Deterministic` strictly separate from `Bucket::Probabilistic`; never label LLM prose as proof.

### Plane 2 (B4): Four-Zone Prefix DAG, `ContextIR`, and Commit-Invalidated Memory

* **Four-zone immutable prompt DAG:**
  * **Zone 0 (Frozen system, tools, policy):** Byte-stable across the session (`< 1,000` tokens, `<= 8` inline stubs).
  * **Zone 1 (Repo map and spec digests):** Updates only on explicit `/map` refresh or checkpoint boundary behind breakpoint `1`.
  * **Zone 2 (Append-only turn history):** Strict append-only until `75%` context watermark behind breakpoint `2`.
  * **Zone 3 (Ephemeral turn tail):** Carries live clock, cursor, volatile hints, and current user input.
    Timestamps, random nonces, and mutable counters are forbidden in Zones 0–2.
* **`ContextIR` and cache-breakeven routing:**
  Compile a deterministic zero-LLM `ContextIR` packet (`<= 4-8K` tokens) from `srx-kernel.db` and `srx-frontier.db` for cross-family handoffs.
  Never forward raw provider-specific thinking blocks across model families.
  Keep sticky `(account_id, model_id)` leases per `TrustRing` while `now_ns < ttl_expires_ns`.
  Drain soft-capped accounts at Zone 2 compaction boundaries rather than mid-turn.
* **Lossless compaction guard:** Save `pre_compress_snapshots` before Zone 2 compaction with active intents, claims, failing commands, `Cedar` denials, and open decision gates.
  Verify every invariant ID persists in the compacted summary; abort with `CompactionInvariantDrop` otherwise.
* **Commit-invalidated memory rules:** Store user-visible rules in plain Git-tracked `.srx/rules/` tagged with `(symbol_id, ast_hash)`.
  Run `CMD_RULES_STALE_PRUNE` on commit to flag or prune mismatched rules and display `Active Rules (N)` in the UI.
* **Stub guard:** Restrict `srx-llm/src/gguf_engine.rs::is_stub_gguf_path` to `#[cfg(test)]` or explicit `--stub-engine` flags that emit an `audit_events` row.

### Plane 3 (B3): Semantic Claims, Three-Speed Pipeline, Live Apps, and 3-Layer Review

* **Three-speed semantic pipeline:**
  Freeze Stage-0 cross-module contracts before parallel workers launch.
  Emit feedback in three speeds: `T+10 ms` `tree-sitter` exported-signature watcher -> `T+150 ms` `VerifyLane 0` -> `T+2..30 s` `VerifyLane 1` mutation and counterexample checks.
* **`srx-index` AST and binary `SCIP` upgrade:**
  Replace the lexical scanner in `crates/srx-index/src/scip.rs` with `tree-sitter 0.25` AST extraction plus a pure-Rust binary `index.scip` decoder.
  Compute `SymbolKey = blake3("srx.sym/v1" || rel_path || kind || qualified_name)` and 1-hop caller sets over IPC `0x0800..=0x0857`.
* **Optimistic `semantic_claims`:**
  Support `SharedRead`, `ExclusiveWrite`, and `SignatureChange` (which additionally claims 1-hop callers).
  Acquire multiple symbols in strict lexicographic order with `fencing_token` and `<= 120 s` TTL heartbeats to prevent deadlocks.
  When `GraphCompleteness == Partial`, fail closed by falling back to file-level `file_edit_intents`.
  Run speculative `git merge-tree` checks inside `LocalRefineryQueue`.
* **Live Apps and `Tier1MicroVm` fallback (locked Question 3):**
  Track lifecycle `Provisioning -> HealthChecked -> Ready -> Snapshotting -> TearingDown -> Reaped` bound to OS process groups or Job Objects inside `worktree_ports` and `LoopbackPreviewProxy`.
  Use `Tier1MicroVm` whenever `Hypervisor.framework` or KVM exists.
  When virtualization is absent, fail closed to `Offline Only` blackhole stubs by default (no fallback on `TrustRank 0` workspaces or unattended overnight campaigns).
  Permit explicit session-scoped human `Approval Required` (`500 ms` dwell) `BestEffort` opt-in for interactive `TrustRank >= 2` local repos only, logged to `srx-audit.db` (`audit_events` + `EgressDegraded`) with a loopback-port allowlist and visible degraded-mode badge.
  Implement a pure-Rust WebSocket CDP/BiDi client in `srx-webview` talking to an out-of-process `Interop` browser (zero `webkit2gtk-sys`, `gtk4-sys`, or `mupdf`).
* **3-Layer Change Summary and Two-Vocabulary Rule:**
  Auto-allow reversible edits inside an isolated worktree with one-key `Cmd+Z` Undo; reserve `500 ms` dwell for irreversible or external-boundary actions.
  Emit `BehavioralDiffManifest` in CAS (`<= 64 KiB` inline summary) and render three layers:
  * **Layer 0 (`<= 8` lines):** Behavior changed, checks passed, explicit `Unchecked` count, attention items, and `[Accept] [Review Key Hunks] [Raw Diff] [Undo]`.
  * **Layer 1:** Impact-sorted behavioral hunks (ABI, policy, and I/O deltas first) with evidence links and Intent-vs-Intent conflict cards.
  * **Layer 2:** Raw diff escape hatch (`d` or `--raw`).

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

### Plane 4 (B2): Two-Tier Airlocked Distillation and Skill Graduation

* **Tier 2A (Default, `16 GiB` laptop, `$0` training):** Compile verified `(diff, AST_pattern, Bucket_D_verdict)` tuples into plain Git `.srx/rules/` and `VerifyLane 0` checks.
  Pair with out-of-process `Interop` `llama-server` or `mlx-lm` for local inference.
* **Tier 2B (Optional, `>= 64 GiB` or cluster GPU):** Export `srx.trajectory/v1` CAS bundles strictly for narrow local specialists.
  Require `OrgMdm` opt-in, `distillation_permitted == true`, `(trust_ring_id, repo_id)` partition isolation, and `DSSE` provenance receipts.
* **Reward, taint, and scrub walls:**
  Compute rewards strictly from `Bucket::Deterministic` signals (`compile_pass`, `test_pass`, `assertion_balance_ok`, `diff_scope_ok`, `cedar_denials == 0`, `rework_count`).
  Block any trajectory touched by `TrustRank::UntrustedExternal (0)` unless a human signs a `DeclassificationReceipt`.
  Replace the 18-prefix matcher with a fail-closed multi-stage scrubber before export.
  Attach language, semver, and AST preconditions to every rule or skill.
* **Five-stage graduation FSM:**
  `Candidate` (`>= 3` distinct verified tasks) -> `ShadowEval` (`>= 5` relevant plus `>= 5` negative replay tapes) -> `Canary` (`<= 10%` of local sessions, auto-rollback on `2` faults or `> 5%` fail-rate delta) -> `Active` (`trust_rank = 2`, never `OrgMdm` rank `4`, with `valid_to_ns` decay) -> `Quarantined | Retired` (instant flip on any `Cedar` denial or assertion drop).

### Clean-Room License Boundary and Baseline Remediation

* **Permissive reuse (`Foundation` / `Interop`):** `tree-sitter`, `gix`, `rusqlite`, `cedar-policy`, `candle-*`, `tokenizers`, `llguidance`, `wasmtime`, `iroh`, `hyper`/`rustls`/`ring`, `loro` (`MIT`), `ort`, pure-Rust `SCIP` decoder, and out-of-process `Interop` (`rustc`, `clippy`, `miri`, `cargo-mutants`, `cvc5`, `Verus`, `Kani`, `Lean 4`, `git`, `bwrap`, `llama-server`, `mlx-lm`, headless Chromium or Firefox over CDP/BiDi).
* **Clean-room pure-Rust builds:** AST 3-way semantic merge (no `mergiraf` `GPL-3.0`), behavioral diff and static rules (no `semgrep` `LGPL-2.1`, `z3-sys`, or `onig`), 2PC checkpoint coordinator (no `libduckdb-sys`), skill and RLVR compiler (no `SUL-1.0`, `Open RAIL-M`, `CC-BY-NC`, `Llama`, or `Gemma` licenses), and CDP/BiDi client (no `webkit2gtk-sys`, `gtk4-sys`, or `mupdf`).
* **Baseline debt remediation:**
  * Wire or remove the five empty Cargo features (`srx-llm::cloud-transport`, `srx-onnx::ort-dynamic`, `srx-index-sys::sqlite-vec-ffi`, `srx-agent::onnx`, `srx-agent::ptc`).
  * Link `loro` behind `srx-collab`'s trait instead of the custom Lamport LWW map.
  * Replace duplicated raw `UNIX_O_NOFOLLOW` constants in `crates/srx-verify/src/cedar_smt.rs` and `crates/srx-index/src/store.rs` with `srx-sys::ConfinedDir`.
  * Split handler dispatch out of `gpui_app.rs` (`~13.5k` LOC), `srxd/src/lib.rs` (`~9.9k` LOC), `srx/src/main.rs` (`~7.1k` LOC), and `loop_exec.rs` (`~4.2k` LOC).

### Derived Phasing (Phase 0 to Phase 3)

1. **Phase 0 (`v0.1.0` — Live Spine and Blockers):** Fix `DbCustodyLock`, gate `is_stub_gguf_path`, replace raw `UNIX_O_NOFOLLOW`, replace lexical `scip.rs` with `tree-sitter` plus binary `SCIP`, and resolve the five empty Cargo features.
2. **Phase 1 (`v0.2.0` — Execution Capsules, KV Engine, Tier 2A):** Create `srx-frontier.db` (`v1`), ship `CheckpointCoordinator`, `ReplayTapeV2` plus `Shadow Outbox`, mutating `srx-ptc` with LIFO rollback, B4 4-Zone KV engine plus `ContextIR`, and Tier 2A zero-gradient distillation.
3. **Phase 2 (`v0.3.0` — Semantic Refinery, Review, Live Apps):** Ship `semantic_claims`, three-speed pipeline, `Tier1MicroVm` live apps, `BehavioralDiffManifest`, 3-Layer Change Summary, open 4D `cagebench` receipts, and consolidate stable tables into `KERNEL_V14_DDL`.
4. **Phase 3 (`v0.4.0` to `v1.0.0` — Specialist RLVR and Freeze):** Ship optional Tier 2B holdout-gated local RLVR for `>= 64 GiB` or cluster runners, `WASI 0.3`, and GA freeze.

---

## Non-Functional Requirements

### Security and Privacy

* Keep `#![forbid(unsafe_code)]` across Sharbh core crates, zero secrets inside child environments (`srx-proxy`), and `Apache-2.0` clean-room boundaries.
* Enforce `TrustRank 0` taint quarantine on `srx-dream` and `srx-telemetry::distill` until a human signs a `DeclassificationReceipt`.
* Never permit `BestEffort` live-app opt-in on `TrustRank 0` repos or unattended overnight runs.
* Enforce fail-closed multi-stage secret scrubbing on all replay tapes, trajectory exports, logs, and telemetry counters.

### Performance and Latency

* `srxd` idle RSS `<= 50 MiB`; `8`-hour soak RSS `< 150 MiB` with zero monotonic leak.
* Cold start `< 150 ms` (unclamped release binary).
* Build-cache-excluded CoW fork materialization `< 5 s`.
* `Zone 0` startup overhead `< 1,000` tokens (`<= 8` inline stubs); multi-turn KV hit rate `>= 85%`.
* Line-scoped mutation verification `<= 30 s`; `tree-sitter` signature watcher `T+10 ms`.

### Rollout, Compatibility, and Rollback

* Preserve `N-1` worker/CLI skew and `N-4` mobile/MDM skew through `CapFlags` `1 << 41..=44` and new `rpc_kind` opcodes.
* Keep `srx-audit.db` frozen at `user_version = 1` and `srx_mobile.h` frozen at `8` C-ABI symbols.
* Keep `srx-kernel.db` at `KERNEL_V13_DDL` during `v0.2.0` alpha/beta by isolating `B1` to `B4` mutable tables inside `srx-frontier.db` (`v1`).
* Version `ReplayTapeV2` (`"srx.verify.replay/v2\0"`) and `verify_cache` (`"srx.verify.cache/v2\0"`) without breaking `v1` readers.
* Gate `B1` to `B4` capabilities off unless the peer negotiates the matching `CapFlags` bit.

### SRE Observability and 3 AM Triage

| Incident Scenario | Read-Only Triage Command | Required Machine-Checkable Evidence | Safe Recovery Command |
| :--- | :--- | :--- | :--- |
| Stuck overnight swarm | `srx diag swarm --campaign <id> --json` | Active `dag_nodes`, `task_leases`, `semantic_claims` wait-for graph, `breaker_events`, `worktree_ports`, last journal row. | `srx swarm pause --campaign <id>` and `srx twin reap --stale`. |
| Misbehaving verifier gate | `srx verify explain --envelope <id>` | `VerifyReport` (`bucket`, `evidence_tier`, `disposition`, `pre/post_tree_sha384`, `liveness`), `< 20`-line counterexample. | `srx verify cache evict <key_sha256>` (never silent bypass). |
| Corrupted skill distillation | `srx skill inspect <skill_id> --lineage` | `skill_cas_digest`, source `envelope_id` list, `DeclassificationReceipt`, `ShadowEval` matrix, `Zone 0` token delta. | `srx skill quarantine <skill_id> --reason <text>`. |
| KV-cache miss regression | `srx llm kv explain --session <id> --last 10` | Per-turn `zone0/1/2` hashes, `first_diverging_block_idx`, `cache_read/write_tokens`, `RotationDecisionRecord`. | Disable offending rule or run `srx llm pool pin`. |

Emit scrubbed `AtomicU64` plus OTLP counters with `EXT_TAG_TRACE_CTX` correlation across every IPC hop: `b1_replay_divergence_total`, `b1_nonreversible_ambiguous_total`, `b2_skill_quarantine_total`, `b2_distill_taint_reject_total`, `b3_semantic_claim_conflict_total`, `b3_claim_fallback_file_level_total`, `b3_twin_orphan_reaped_total`, `b4_kv_prefix_invalidation_total`, and `b4_kv_cache_hit_ratio_milli`.

### Falsifiable Proof Bars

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

## Alternatives Considered

### Alternative A: Additive `KERNEL_V14_DDL` Directly in `srx-kernel.db` During Alpha and Beta

* **Pros:** Single-transaction SQLite ACID guarantees and native foreign keys to `task_leases` and `holistic_checkpoints`.
* **Cons:** `srx-kernel.db` hard-rejects future `user_version` values on binary downgrade, so alpha schema churn forces full backup rollbacks that drop post-upgrade session writes.
* **Reason for Rejection:** Rejected by author: isolating mutable `B1` to `B4` state in `srx-frontier.db` (`user_version = 1`) preserves clean `v13` binary rollback during `v0.2.0` alpha and beta.

### Alternative B: Hybrid Split (`KERNEL_V14_DDL` for `B1`; `srx-frontier.db` for `B2`–`B4`)

* **Pros:** Keeps `B1` replay and outbox rows transactionally atomic with `tool_exec_journal`.
* **Cons:** Still triggers the `v13 -> v14` downgrade penalty and forces two simultaneous migration tracks during alpha.
* **Reason for Rejection:** Rejected by author: pays the downgrade cost of `KERNEL_V14_DDL` plus the maintenance cost of a second database.

### Alternative C: OS Instruction-Level Process Replay (`rr` or `ptrace`)

* **Pros:** Captures arbitrary nondeterminism inside uninstrumented native binaries.
* **Cons:** Fails portability on macOS and Windows, slows fast laptop loops, and requires privileged or complex kernel tracing infrastructure.
* **Reason for Rejection:** Rejected by author: boundary-level `ReplayTapeV2` capsules achieve portable deterministic forks in `< 5 s` without kernel `ptrace`.

### Alternative D: Native Binary Preload Interposers (`LD_PRELOAD` / `DYLD_INSERT_LIBRARIES`)

* **Pros:** Intercepts `clock_gettime` and `getrandom` inside dynamically linked native test binaries.
* **Cons:** Stripped by macOS SIP on system and signed toolchains, ignored by static musl binaries, unportable to Windows without DLL detouring, and violates `#![forbid(unsafe_code)]`.
* **Reason for Rejection:** Rejected by author: virtualized clocks and RNG live strictly inside `srx-ptc` and `WASI 0.3` guests while native binaries capture at proxy and tool boundaries.

### Alternative E: Proxy Capture Only (Zero Guest Clock or RNG Virtualization)

* **Pros:** Smallest `ReplayTurnV2` schema and zero guest runtime plumbing.
* **Cons:** Agent-authored `srx-ptc` inspection scripts that read time or randomness diverge across forks even with identical inputs.
* **Reason for Rejection:** Rejected by author: `srx-ptc` and `WASI 0.3` already expose pure-Rust virtual capability surfaces that make guest determinism cheap.

### Alternative F: Automatic `BestEffort` Live-App Fallback or Strict Cluster-Only Block

* **Pros:** Automatic fallback eliminates setup friction; strict blocking eliminates all host loopback exposure.
* **Cons:** Automatic fallback exposes localhost databases and Docker sockets on non-KVM hosts (failing Proof Bar 3).
  Strict blocking prevents local live-app workflows completely on nested cloud devboxes.
* **Reason for Rejection:** Rejected by author: fail closed to `Offline Only` blackhole stubs by default, and allow explicit `500 ms`-dwell human `BestEffort` opt-in strictly for interactive `TrustRank >= 2` repos.

### Alternative G: On-Laptop RLVR or GRPO Weight Training on `16 GiB` RAM

* **Pros:** Adapts model weights directly on local developer failures without external GPUs.
* **Cons:** `16 GiB` laptop RAM and thermal budgets cannot run stable RLVR rollout training alongside an IDE and build toolchain.
* **Reason for Rejection:** Rejected by author: Tier 2A zero-gradient skill and rule compilation delivers `$0` closed-loop gains locally while optional Tier 2B targets `>= 64 GiB` or cluster runners.

### Alternative H: Raw `100K`-Token Cross-Model Context Forwarding

* **Pros:** Zero compilation step when switching model providers mid-session.
* **Cons:** Provider-specific thinking blocks break across model families and raw payloads trigger `5x-9x` cold-write KV cache thrash.
* **Reason for Rejection:** Rejected by author: zero-LLM `ContextIR` packets (`<= 4-8K` tokens) preserve active invariants cleanly across model switches.

### Alternative I: Distillation With 18-Prefix Matcher and No `TrustRank` Quarantine

* **Pros:** Simpler ingestion path with higher raw trajectory yield.
* **Cons:** Indirect prompt injection (`TrustRank 0`) launders into persistent malicious skills and leaks secrets beyond the 18 fixed prefixes.
* **Reason for Rejection:** Rejected by author: fail-closed multi-stage scrubbing and human `DeclassificationReceipt` gating are mandatory to stop laundering.

### Alternative J: Pessimistic Hub-Symbol Locks and Per-Worktree LSPs

* **Pros:** Eliminates speculative merge conflicts up front using unmodified existing LSPs.
* **Cons:** Hub locks serialize parallel swarms, and per-worktree LSP processes exhaust laptop memory.
* **Reason for Rejection:** Rejected by author: shared `srx-index` with optimistic TTL `semantic_claims` and `Partial`-index file-lock fallback preserves concurrency and RAM bounds.

### Alternative K: Unanchored RAG, Static `AGENTS.md`, or LLM-Only Proof Summaries

* **Pros:** Minimal schema engineering and familiar Markdown or chat workflows.
* **Cons:** Unanchored rules rot silently after refactors, and probabilistic summaries hallucinate passing behavior.
* **Reason for Rejection:** Rejected by author: plain Git `.srx/rules/` keyed by `(symbol_id, ast_hash)` auto-invalidate on commit, and `Bucket::Probabilistic` text never substitutes for `Bucket::Deterministic` evidence.

### Alternative L: Mutating `srx-audit.db` v1, v1 RPC Structs, or Custom Local GQA/KV Engine

* **Pros:** Avoids `ext_jcs` envelopes and gives full internal control over local inference kernels.
* **Cons:** Schema bumps break `N-1`/`N-4` clients, audit verifiers, and rollback paths; custom GQA/KV kernels divert solo engineering capacity away from the verified execution spine.
* **Reason for Rejection:** Rejected by author: keep `srx-audit.db` v1 and v1 `#[serde(deny_unknown_fields)]` RPCs frozen (`CapFlags` `1 << 41..=44`), and defer custom GQA/KV engines behind out-of-process `Interop` `llama-server` or `mlx-lm`.

---

## Key Decisions & Staging for Next Steps

* **Settled decisions for `/egm-draft`:**
  * Five-plane closed-loop layout inside `L0` to `L4` (`44` runtime crates).
  * Tier 2A zero-gradient distillation leads; Tier 2B RLVR stays strictly opt-in for `>= 64 GiB`/cluster GPUs.
  * `DbCustodyLock`, frozen `srx-audit.db` v1, alpha/beta `srx-frontier.db` (`v1`, consolidating into `KERNEL_V14_DDL` at `v0.3.0` freeze), and `CapFlags` `1 << 41..=44`.
  * Two-Vocabulary Rule, auto-allow reversible worktree edits with one-key Undo, plain Git `.srx/rules/`, and 3-Layer Change Summary.
* **Resolved Goldfish objections (locked for handoff):**
  1. **Compute scope (locked):** Defer custom local GQA/KV engines and on-laptop RLVR in favor of `Interop` `llama-server`/`mlx-lm` plus Tier 2A zero-gradient distillation (`$0`).
  2. **Security gates (locked):** Enforce `DbCustodyLock`, `Tier1MicroVm` for untrusted live apps, and `TrustRank` distillation quarantine as hard Phase 0/1 release gates.
  3. **UX ergonomics (locked):** Auto-allow reversible worktree edits with one-key Undo (`500 ms` dwell for irreversible/boundary actions only) and plain Git `.srx/rules/`.
* **ADR staging (after `ADR-0035`):** `ADR-0036` (Unified `CheckpointCoordinator` and `ReplayTapeV2`), `ADR-0037` (Two-Tier Airlocked Distillation and Skill Graduation), `ADR-0038` (Semantic Claims and Behavioral Review), and `ADR-0039` (Four-Zone KV Engine and `ContextIR`).

---

## Detailed Implementation Plan

### Target Files to Create and Modify

#### Phase 0 (`v0.1.0` — Live Spine and Blockers)

1. **`crates/srx-sys/src/lock.rs` and `crates/srx-sys/src/fs.rs` (Modify)**
   * **Type / Scope:** `L0` OS custody primitives.
   * **Proposed Changes:** Add `DbCustodyLock` (exclusive advisory lock on `<db_path>.lock`), pre-open `0o600` sidecar setup, and descriptor-free `lstat` verification.
     Centralize `O_NOFOLLOW` and `O_NONBLOCK` handling inside `ConfinedDir`.
2. **`crates/srx-store/src/ddl.rs` (Modify)**
   * **Type / Scope:** `L0` SQLite open and sidecar hardening.
   * **Proposed Changes:** Replace post-open `chmod_sidecars_0600_nofollow` calls with `DbCustodyLock` + pre-open `0o600` preparation + descriptor-free `lstat` check to fix the POSIX WAL `fcntl` lock-drop defect.
     Leave `srx-audit.db` schema (`user_version = 1`, `7` tables, `14` triggers) and `KERNEL_V13_DDL` (`78` tables) unchanged.
3. **`crates/srx-verify/src/lanes.rs` and `crates/srx-verify/src/cedar_smt.rs` (Modify)**
   * **Type / Scope:** `L1` verification cache custody and raw-flag removal.
   * **Proposed Changes:** Adopt `DbCustodyLock` in `SqliteVerifyCache::open`.
     Replace duplicated `UNIX_O_NOFOLLOW` constants in `cedar_smt.rs` with `srx-sys::ConfinedDir`.
4. **`crates/srx-index/src/store.rs`, `crates/srx-index/src/scip.rs`, and `crates/srx-index/Cargo.toml` (Modify)**
   * **Type / Scope:** `L2` code index custody and AST/`SCIP` upgrade.
   * **Proposed Changes:** Adopt `DbCustodyLock` and `srx-sys::ConfinedDir` in `store.rs`.
     Add `tree-sitter` dependency to `crates/srx-index/Cargo.toml` and replace the lexical line scanner in `scip.rs` with `tree-sitter` AST extraction plus a pure-Rust binary `index.scip` decoder exposing `SymbolKey` and `GraphCompleteness::{Full, Partial}`.
5. **`crates/srx-llm/src/gguf_engine.rs` (Modify)**
   * **Type / Scope:** `L1` local inference safety gate.
   * **Proposed Changes:** Restrict `is_stub_gguf_path` fallback to `#[cfg(test)]` or explicit `--stub-engine` flags that emit an `audit_events` record.
     Reject missing or truncated GGUF paths loudly in production runs.
6. **`crates/srx-llm/Cargo.toml`, `crates/srx-onnx/Cargo.toml`, `crates/srx-index-sys/Cargo.toml`, `crates/srx-agent/Cargo.toml`, and `crates/srx-collab/Cargo.toml` (Modify)**
   * **Type / Scope:** Feature cleanup and approved foundation linkage.
   * **Proposed Changes:** Wire or remove the five empty Cargo features (`cloud-transport`, `ort-dynamic`, `sqlite-vec-ffi`, `srx-agent::onnx`, `srx-agent::ptc`).
     Link `loro` (`MIT`) behind `srx-collab`'s CRDT trait in `crates/srx-collab/src/crdt.rs`.

#### Phase 1 (`v0.2.0` — `srx-frontier.db`, Execution Capsules, KV Engine, Tier 2A)

7. **`crates/srx-proto/src/version.rs` and `crates/srx-proto/src/frontier.rs` (Modify / Create)**
   * **Type / Scope:** `L0` wire contract additions.
   * **Proposed Changes:** Add `CapFlags` `REPLAY_FORK_V1 = 1 << 41`, `SKILL_RLVR_V1 = 1 << 42`, `SEMANTIC_COORD_V1 = 1 << 43`, and `KV_CONTEXT_V1 = 1 << 44`, plus disjoint `rpc_kind` ranges (`0x0440..=0x0445`, `0x0BF0..=0x0BF5`, `0x0850..=0x0857`, `0x0380..=0x0384`).
     Create `crates/srx-proto/src/frontier.rs` defining `#[serde(deny_unknown_fields)]` v2 DTOs using `32 B` CAS digests (`INLINE_PAYLOAD_CAP = 64 KiB`).
     Add disjointness unit tests matching `protocols_wave_wire_constants_are_disjoint`.
8. **`crates/srx-store/src/frontier_db.rs` and `crates/srx-store/src/lib.rs` (Create / Modify)**
   * **Type / Scope:** `L0` alpha/beta state database (`user_version = 1`).
   * **Proposed Changes:** Create `srx-frontier.db` under `DbCustodyLock` with the six `STRICT` tables (`replay_turns_v2`, `shadow_outbox`, `skill_candidates`, `semantic_claims`, `live_twins`, `kv_prefix_leases`).
     Implement deterministic startup orphan reapers (`reap_orphan_claims`, `reap_orphan_twins`) cross-checking `srx-kernel.db` `task_leases` and `worktree_leases`.
9. **`crates/srx-vcs/src/ghost.rs` and `crates/srx-vcs/src/checkpoint.rs` (Modify / Create)**
   * **Type / Scope:** `L1` unified two-phase checkpoint coordinator.
   * **Proposed Changes:** Wrap `GhostOdbManager` and `FileTurnCheckpoint` behind `CheckpointCoordinator` (`Preparing -> SnapshotTree -> JournalCommit -> Committed | RollingBack | Degraded`).
     Write orphan shadow Git trees under `refs/srx/shadow/<session_id>/<turn_index>` excluding `target/` and build caches so CoW fork latency stays `< 5 s`.
10. **`crates/srx-verify/src/replay.rs` and `crates/srx-verify/src/antigaming.rs` (Modify)**
    * **Type / Scope:** `L1` `ReplayTapeV2` and anti-reward-hacking gates.
    * **Proposed Changes:** Keep `REPLAY_TAPE_SCHEMA_VERSION = 1` intact; add `ReplayTapeV2` (`schema_version = 2`, domain tag `"srx.verify.replay/v2\0"`) and bump `verify_cache` key hashing to `"srx.verify.cache/v2\0"`.
      Enforce `StubReplayed` vs `ReExecutedLive` tags, `Shadow Outbox` trapping for `ExternalNonReversible` calls, `ReplayIntegrityError::MissingArtifact` fail-closed checks, Oracle Info Budget (`<= 3`), Tamper-Surface Hold (`Cargo.toml`, `build.rs`, proc-macros, policy), cold metamorphic oracle, line-scoped mutation (`<= 30 s`), and `0`-coverage diff-line map.
11. **`crates/srx-wasm/src/ptc/checkpoint.rs`, `crates/srx-wasm/src/ptc/vm.rs`, and `crates/srx-wasm/src/ptc/mod.rs` (Modify)**
    * **Type / Scope:** `L4` resumable mutating `srx-ptc` with guest determinism.
    * **Proposed Changes:** Add LIFO mutation rollback on failure and inject deterministic `virtual_clock_ns` and `rng_seed_32` capabilities into `srx-ptc` and `WASI 0.3` guests (zero preload hooks).
12. **`crates/srx-agent/src/prompt.rs`, `crates/srx-agent/src/goal.rs`, and `crates/srx-llm/src/router.rs` (Modify)**
    * **Type / Scope:** `L1` four-zone prefix DAG, `ContextIR`, and cache-breakeven routing.
    * **Proposed Changes:** Partition prompt blocks strictly into Zones `0–3` (rejecting timestamps, nonces, and counters in Zones `0–2`).
      Add zero-LLM `ContextIR` packet compiler (`<= 4-8K` tokens) for cross-family handoffs (dropping raw provider thinking blocks), sticky `(account_id, model_id)` leases draining at Zone 2 compaction boundaries, and `CompactionInvariantDrop` abort verification over `pre_compress_snapshots`.
13. **`crates/srx-dream/src/worker.rs`, `crates/srx-dream/src/ledger.rs`, and `crates/srx-telemetry/src/distill.rs` (Modify)**
    * **Type / Scope:** `L2`/`L3` Tier 2A zero-gradient distillation and scrubbing.
    * **Proposed Changes:** Replace the 18-prefix matcher in `srx-telemetry/src/distill.rs` with a fail-closed multi-stage scrubber.
      Enforce `Bucket::Deterministic`-only reward vectors, permanent `TrustRank 0` blocks without human `DeclassificationReceipt`, applicability predicates, plain Git `.srx/rules/` output tagged `(symbol_id, ast_hash)`, and the five-stage graduation FSM (`Candidate -> ShadowEval -> Canary -> Active -> Quarantined | Retired`).
14. **`crates/srxd/src/frontier.rs` and `crates/srxd/src/lib.rs` (Create / Modify)**
    * **Type / Scope:** `L0` thin daemon RPC dispatch.
    * **Proposed Changes:** Route `0x0440..=0x0445`, `0x0BF0..=0x0BF5`, `0x0850..=0x0857`, and `0x0380..=0x0384` handlers in a dedicated `crates/srxd/src/frontier.rs` module (avoiding further growth in `crates/srxd/src/lib.rs`), keeping `srxd` free of `rustls`, `iroh`, `wasmtime`, `candle`, `ort`, and `tree-sitter`.
      Run `reap_orphan_claims` and `reap_orphan_twins` during daemon boot.

#### Phase 2 (`v0.3.0` — Semantic Refinery, Review, Live Apps, and Consolidation)

15. **`crates/srx-vcs/src/refinery.rs` and `crates/srx-index/src/claims.rs` (Modify / Create)**
    * **Type / Scope:** `L1`/`L2` `semantic_claims`, three-speed pipeline, and `BehavioralDiffManifest`.
    * **Proposed Changes:** Implement `SymbolKey = blake3("srx.sym/v1" || rel_path || kind || qualified_name)` and 1-hop caller impact sets in `crates/srx-index/src/claims.rs`.
      Implement lexicographic multi-symbol locking (`SharedRead`, `ExclusiveWrite`, `SignatureChange`), `<= 120 s` TTL heartbeats, `Partial`-index fallback to `file_edit_intents`, speculative `git merge-tree` checks, and CAS `BehavioralDiffManifest` generation in `refinery.rs`.
16. **`crates/srx-webview/src/cdp.rs`, `crates/srx-webview/src/lib.rs`, and `crates/srx-sandbox/src/preview.rs` (Create / Modify)**
    * **Type / Scope:** `L4`/`L0` live apps and pure-Rust CDP/BiDi bridge.
    * **Proposed Changes:** Add OS process-group/Job Object twin lifecycle management (`Provisioning -> Reaped`) inside `preview.rs` with `Tier1MicroVm` default and fail-closed `Offline Only` blackhole fallback (plus `500 ms`-dwell human `BestEffort` opt-in for interactive `TrustRank >= 2` repos logged to `srx-audit.db`).
      Implement a pure-Rust WebSocket CDP/BiDi client in `crates/srx-webview/src/cdp.rs` targeting external `Interop` headless Chromium or Firefox (zero `webkit2gtk-sys`, `gtk4-sys`, or `mupdf`).
17. **`crates/srx-tui/src/`, `crates/srx-ui/src/`, and `crates/srx/src/` (Modify)**
    * **Type / Scope:** `L1`/`L2` 3-Layer Change Summary, Two-Vocabulary Rule, and 3 AM triage commands.
    * **Proposed Changes:** Render Layer 0 (`<= 8` lines, explicit `Unchecked` count), Layer 1 behavioral hunks, and Layer 2 raw diff across CLI, TUI, and desktop.
      Enforce Two-Vocabulary plain labels, auto-allow reversible worktree edits with one-key Undo, show `Active Rules (N)` + degraded live-app badge, and add read-only CLI commands (`srx diag swarm`, `srx verify explain`, `srx skill inspect`, `srx skill quarantine`, `srx llm kv explain`, `srx fork`, `srx twin reap`).
18. **`crates/srx-store/src/ddl.rs` and `crates/srx-store/src/kernel_db.rs` (Modify — Phase 2 exit only)**
    * **Type / Scope:** `L0` schema consolidation after alpha/beta freeze.
    * **Proposed Changes:** Fold stabilized `srx-frontier.db` tables into additive `KERNEL_V14_DDL` with `7 d` backup retention and `srx store rollback` once `v0.3.0` schemas freeze.

#### Phase 3 (`v0.4.0` to `v1.0.0` — Optional Cluster RLVR, `WASI 0.3`, and Freeze)

19. **`crates/srx-cluster/src/` and `crates/srx-dream/src/worker.rs` (Modify)**
    * **Type / Scope:** `L4`/`L2` optional Tier 2B specialist RLVR runner hooks.
    * **Proposed Changes:** Export `srx.trajectory/v1` CAS bundles strictly when `OrgMdm` permits, `distillation_permitted == true`, `(trust_ring_id, repo_id)` partitioning holds, and `DSSE` provenance receipts attach.
20. **`adr/0036-*.md` through `adr/0039-*.md`, `adr/README.md`, and `design/README.md` (Create / Modify)**
    * **Type / Scope:** Architecture Decision Records and documentation indexes.
    * **Proposed Changes:** Draft accepted ADRs for `CheckpointCoordinator`/`ReplayTapeV2` (`ADR-0036`), two-tier airlocked distillation (`ADR-0037`), semantic claims and behavioral review (`ADR-0038`), and four-zone KV/`ContextIR` (`ADR-0039`).
      Keep `cargo xtask docs check` and `cargo xtask research check` green.

### Verification Plan

* **Build and Architecture Walls:**
  * `cargo check --workspace` and `cargo xtask arch check --strict` (confirm `44` crates, `0` upward edges, `srxd` free of banned deps).
  * `cargo xtask docs check && cargo xtask research check`.
* **Unit and Integration Tests:**
  * `srx-sys` / `srx-store`: POSIX WAL `DbCustodyLock` concurrency stress test + `srx-frontier.db` startup orphan-reap test + `srx-audit.db` `user_version = 1` immutability test.
  * `srx-proto`: disjoint `CapFlags` (`1 << 41..=44`) and `rpc_kind` tests + `INLINE_PAYLOAD_CAP` rejection tests + `N-1`/`N-4` unknown-field compatibility tests.
  * `srx-verify` / `srx-vcs`: `ReplayTapeV2` determinism (`>= 25` offline forks), `Shadow Outbox` trapping, missing-CAS fail-closed error, `NonReversible` crash-unknown halt, Oracle Info Budget (`<= 3`), Tamper-Surface Hold, and `<= 30 s` line-scoped mutation tests.
  * `srx-index`: `tree-sitter` AST + binary `index.scip` parsing, `semantic_claims` lexicographic deadlock-free lock test, and `Partial`-index file-lock fallback test.
  * `srx-agent` / `srx-llm`: Zone `0–2` byte-determinism test across turns, `CompactionInvariantDrop` abort test, `ContextIR` cross-family swap test (zero raw thinking blocks), and `is_stub_gguf_path` production rejection test.
  * `srx-dream` / `srx-telemetry`: `TrustRank 0` quarantine block, fail-closed multi-stage scrubber canary test, `ShadowEval` negative-control gate, and instant `Quarantined` flip test.
* **Static Analysis and License Gates:**
  * `cargo clippy --workspace --all-targets -- -D warnings`, `#![forbid(unsafe_code)]`, and `cargo deny check` (when installed) verifying `Apache-2.0` allowlist.
* **Coverage Target:** `>= 80%` branch/line coverage across all newly added modules in `srx-store`, `srx-verify`, `srx-index`, `srx-agent`, and `srx-dream`.
* **E2E and Proof Bar Acceptance:**
  * **Proof Bar 1:** `cagebench run --adapter sharbh --track confinement --trials 3` plus Tracks A, C, and D (`2x2` paired matrix, `N >= 50`, `K = 3`).
  * **Proof Bar 2:** Blind side-by-side dogfooding on `>= 20` uncurated `sharbh`, `prangri`, and `shulni` issues.
  * **Proof Bar 3:** Unattended `8`-hour hostile-honeypot soak with periodic `SIGKILL`, `429`/`502` bursts, planted canaries, IPI payloads, and full `verify_all_chains()` audit bundle verification.

---

*Drafted with EGM*
