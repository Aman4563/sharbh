# Disk-Bounded Multi-Repo Developer Workflow (Sharbh Vyuha)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft (5-Stage EGM Reviewed — Lean Revision)
* **Date:** 2026-12-30
* **Standard:** ASD-STE100 Issue 9
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [Parallel Workflows](./workflows.md) | [Roadmap](./roadmap.md) | [Architecture](./architecture.md)

## Overview

The Sharbh Vyuha comprises four core Rust repositories: `sharbh` (the main ADE) and three Git submodules (`shulni`, `prangri`, and `mandrh`). Three additional submodules (`gateway`, `hub`, and `catalog`) sit outside this specification in v1. `mandrh` enforces a strict one-way dependency edge (`mandrh -> sharbh`) with zero reverse Cargo edges.

This specification defines a lean, disk-bounded developer workflow across `sharbh`, `shulni`, `prangri`, and `mandrh`. One pre-installed, `std`-only `srx-flow` binary governs all four repositories through declarative `.srx/flow.yaml` manifests and host policy in `~/.config/srx/flow.yaml`. The design holds `10–30+` concurrent agent waves within a `36 GiB` default hard ceiling (`30–40 GiB` configurable) while it preserves submodule topology, per-repository Git identities, and standalone repository buildability.

This document extends [workflows.md](./workflows.md) (Pass 3 storage revision) with five minimal mechanisms:
1. Six multi-repository bug fixes in `tools/srx-flow` plus safe `CACHEDIR.TAG` orphan cleanup.
2. Leased external `CARGO_TARGET_DIR` build slots executed directly in each worktree `cwd` with repo-local lean Cargo profiles.
3. Reuse of `~/.local/bin` and `tools/srx-xtask/src/dispatch.rs` to remove `cargo run` from Git and agent hooks.
4. Plain detached worktrees with `submodule.recurse=false` and zero local `target/` directories.
5. A two-cap disk gate (`<= 36 GiB` managed total and `>= 25 GiB` host free space) paired with hardened ghost snapshots.

## Terminology

| Term | Definition |
| :--- | :--- |
| `Vyuha` | The multi-repository Sharbh ecosystem (`sharbh`, `shulni`, `prangri`, `mandrh`, plus deferred `gateway`, `hub`, `catalog`). |
| `Refinery` | Single-writer merge queue in `sharbh` (`tools/srx-flow/src/queue.rs`) that batches commits, regenerates aggregates, and verifies `refinery/verified` before human SSH promotion to `origin/main`. |
| `AdeSpanEvent` | Structured JSONL telemetry record for Agentic Development Environment (`ADE`) runs (`specs/proto.md`). |
| `K-INV-12` | Kernel secret-redaction invariant applied before log persistence (`specs/kernel.md`). |
| `Core 7` | The seven agent runtimes rendered by `.agents/` rules (Antigravity, Claude Code, Codex, Cursor, Gemini CLI, Grok, and OpenCode). |
| `Room A` | Isolated external reference directory (`SRX_ROOM_A_DIR`) kept outside `sharbh` and its worktrees (`design/labs.md`). |
| `srx-sandbox` | OS confinement layer that enforces real security boundaries beyond local UX hooks (`specs/sandbox.md`). |

## The Problem

Parallel agent waves across `sharbh`, `shulni`, `prangri`, and `mandrh` exhaust local SSD space. Measurements on the maintainer macOS APFS host show `865 GiB / 927 GiB` used (`94%`, `62 GiB` free). The four repositories and their `27` detached worktrees hold `~36 GiB` at rest:

* `~/Knowledge/sharbh`: `12 GiB` (`mandrh/target` `4.8 GiB`, `tools/srx-*/target` `2.6 GiB`, orphaned `crates/srx-*/target` `2.1 GiB`, `.git` `693 MiB`, `brand/` `217 MiB`).
* `27` detached worktrees under `~/Knowledge/worktrees/{sharbh,shulni,prangri,mandrh}-*`: `~24 GiB` (individual worktrees reach `5.3 GiB`).

Another `829 GiB` (`95.9%`) sits outside these four repositories. That external footprint includes `240+` non-Vyuha directories in `~/Knowledge/worktrees` and `~/.grok` (`3.8 GiB`, with unmanaged worktrees such as `shulni/d58e17f5`). Active `10–30`-agent Rust waves add `50–150+ GiB` and trigger `ENOSPC`. Five structural defects drive this bloat:

1. **Per-worktree `target/` multiplication:** Every detached worktree builds its own `target/` directory (`1–5 GiB`) with default `debug = 2` DWARF symbols and incremental caches.
2. **Repeated `cargo run` hook compilation:** All four `.cargo/config.toml` files alias `cargo xtask` to `cargo run`. Git hooks (including `reference-transaction` and `prangri/.githooks/pre-push`) and rendered PreToolUse hooks invoke `cargo xtask` on every commit or tool call.
3. **Standalone excluded manifests:** `55` excluded crates across the four repositories (`25` in `sharbh`, `11` in `shulni`, `10` in `prangri`, `9` in `mandrh`) build into local `target/` directories. `install_tools` leaves `10` release `tools/srx-*/target` directories on disk (`2.6 GiB`), and `tdd.rs` spawns unshared `target/` trees in `/var/folders/...`.
4. **Unreclaimed worktrees:** Interrupted or finished agent sessions leave worktrees on disk indefinitely without TTL eviction or a free-space gate.
5. **Six multi-repository bugs in `tools/srx-flow`:** `resolve_worktree_root` places submodule worktrees inside `sharbh/worktrees/`. Non-`sharbh` lookups fall back to `sharbh-<slug>`. `queue.rs` shares one `.srx-target-refinery` path across repositories and writes `queue.tsv` non-atomically while it holds `FlowLock` across `600 s` builds. `queue.rs` and `guard.rs` hardcode `sarvex.jatasra@gmail.com`. `doors.rs`, `main.rs`, `report.rs`, and `mn-xtask` lack `mandrh` support.

## Goals

* **Two-cap disk ceiling:** Hold total managed local SSD usage across all four repositories to `<= 36 GiB` (configurable `30–40 GiB`) and enforce a host physical free floor of `>= 25 GiB` via bounded `df -Pk` (Unix) or `fsutil volume diskfree` (Windows).
* **Zero per-worktree `target/` directories:** Run `cargo` in each editing worktree `cwd` against `2–4` leased external `CARGO_TARGET_DIR` slots (`CARGO_INCREMENTAL=0`, static `CARGO_BUILD_JOBS=4`, repo-local `debug = "line-tables-only"`).
* **Zero `cargo run` in Git and agent hooks:** Reuse `~/.local/bin` and `tools/srx-xtask/src/dispatch.rs` (with shared `tools-target`) so hooks invoke pre-installed binaries directly across all four repositories and all `Core 7` agent runtimes.
* **Zero global Cargo mutation:** Leave user-global `~/.cargo/config.toml` untouched so unrelated Rust repositories on the host experience zero behavior change.
* **Full validator parity with plain worktrees:** Use standard `git worktree add --detach` without nested submodule checkout so all four repositories keep `100%` validator parity and zero Git format-version bumps.
* **Unified four-repository control plane:** Govern `sharbh`, `shulni`, `prangri`, and `mandrh` via `.srx/flow.yaml` and host-pinned trust allowlists in `~/.config/srx/flow.yaml`. Preserve `mandrh -> sharbh` one-way rules, per-repository Git/DCO identities, and per-repository landing modes (`refinery/verified` in `sharbh`; direct signed `HEAD:main` in `shulni`, `prangri`, and `mandrh`).
* **Bounded dirty-worktree recovery:** Harden existing `write_ghost_snapshot` (`refs/sharbh/ghost/<repo>-<slug>-<ts>`) with exclusive lease checks, file `mtime` quiescence, temporary `GIT_INDEX_FILE`, `.gitignore` filters, `10 MiB` per-file and `50 MiB` total caps, and `srx-flow restore --repo <id> <slug>`.
* **Immediate Phase 0 reclaim:** Remove orphaned Cargo `target/` directories verified by `CACHEDIR.TAG` and unlocked `.cargo-lock` (expected `~25–31 GiB` on the reference host) and print a read-only audit of external disk usage.
* **Pure-Rust `std`-only control plane:** Keep `tools/srx-flow` strictly `std`-only with `#![forbid(unsafe_code)]` and zero third-party crates.

## Non-Goals

* Do not delete unmanaged external worktrees or non-Vyuha files among the `829 GiB` outside these four repositories (read-only audit and stderr warnings only).
* Do not mutate user-global `~/.cargo/config.toml` for unrelated host repositories.
* Do not build shadow-checkout `slot/src/` mirrors, streaming diagnostic path rewriters, or custom `rsync` delta engines in v1.
* Do not add `sccache` daemons, golden-tree clones, `git sparse-checkout` validator skips, APFS `.sparseimage` volume provisioners, or `<state_root>/spill/` engines in v1.
* Do not absorb `{sn,pn,mn}-xtask` domain checks into `srx-flow` or force `sharbh` Refinery staging onto `shulni`, `prangri`, or `mandrh`.
* Do not rewrite Git history (`git filter-repo`) or migrate `brand/` assets to Git LFS in v1.
* Do not cover `gateway`, `hub`, `catalog`, or `.github` in v1 (adopt later via `.srx/flow.yaml`).
* Do not treat client-side PreToolUse hooks or local Git hooks as fail-closed security boundaries.

## Critical User Journeys (CUJs)

### CUJ 1: High-Concurrency 30-Agent Wave Across Four Repositories

* **Given:** A macOS, Linux, or Windows host with `>= 60 GiB` free space, pre-installed binaries in `~/.local/bin`, `.srx/flow.yaml` in all four repositories, and `max_active_global: 2` (`jobs_per_slot: 4`).
* **When:** `30` concurrent agents run `srx-flow start --repo <id> <slug>`, edit source files, run `srx-flow cargo check -p <crate>`, and land commits (`srx-flow enqueue` in `sharbh`; direct signed `HEAD:main` in `shulni`, `prangri`, and `mandrh`).
* **Then:** All `30` detached worktrees stay free of local `target/` directories and keep correct per-repository Git identities. Compiler diagnostics report real worktree paths natively. Total managed SSD usage stays `<= 36 GiB`.

### CUJ 2: Local `*-xtask` Edit Without Silent Staleness

* **Given:** An agent works in `~/Knowledge/worktrees/prangri-fix-site` with `~/.local/bin/pn-xtask` installed.
* **When:** The agent edits `crates/pn-xtask/src/docs.rs` or `crates/pn-core/src/lib.rs` and runs `srx-flow xtask --rebuild docs check` (or runs `install-tools`).
* **Then:** `srx-flow` detects the modified source tree via `prebuilt_is_fresh`, refuses silent execution of unverified edited tool code without `--rebuild`, builds into `<state_root>/tools-target/prangri` on explicit `--rebuild`, and validates `brand/tokens.toml` with zero missing-file errors.

### CUJ 3: Raw `cargo` and `rust-analyzer` Protection

* **Given:** An external agent harness or IDE opens a managed worktree `~/Knowledge/worktrees/sharbh-auth`.
* **When:** The agent attempts raw `cargo test` or `cargo xtask docs check` inside the worktree, and `rust-analyzer` reads the generated gitignored `.vscode/settings.json`.
* **Then:** The PreToolUse hook blocks raw `cargo` in `deny` mode with an exact replacement command (`Run: srx-flow cargo test`), `rust-analyzer` writes flycheck outputs into `<state_root>/ra/sharbh`, and unrelated Rust repositories remain untouched.

### CUJ 4: Idle Dirty Worktree Snapshot and Restore

* **Given:** An agent leaves tracked edits, a small untracked `.rs` file, and a `200 MiB` untracked log in `~/Knowledge/worktrees/shulni-ir-pass`, exits its session, and leaves all files untouched past `idle_park_hours`.
* **When:** `srx-flow reap` or admission cleanup runs.
* **Then:** The sweeper acquires an exclusive lease lock, skips active or conflicted worktrees, snapshots `.gitignore`-allowed files (`<= 10 MiB` per file, `<= 50 MiB` total) via a temporary `GIT_INDEX_FILE` into `refs/sharbh/ghost/shulni-ir-pass-<ts>`, logs the skipped `200 MiB` file in the commit message, and removes the worktree. Running `srx-flow restore --repo shulni ir-pass` restores the uncommitted edits atop the original base commit.

### CUJ 5: Free-Space Floor and APFS Snapshot Pin-Back Guard

* **Given:** External files or macOS APFS local snapshots reduce physical free space (`df -Pk`) below `25 GiB`.
* **When:** An agent runs `srx-flow start` or `srx-flow cargo`.
* **Then:** `srx-flow` runs lossless cleanup first (merged worktrees and slot test binaries). If physical free space stays below `25 GiB`, `srx-flow` fails closed, prints per-directory usage (plus unmanaged external worktree totals and a read-only `tmutil listlocalsnapshots /` hint on macOS), and exits non-zero.

## Technical Plan (Architecture)

### High-Level Architecture

The architecture separates `30+` plain editing worktrees from `2–4` leased external `CARGO_TARGET_DIR` slots across all four repositories. `sharbh` continues to route merges through `Refinery`; `shulni`, `prangri`, and `mandrh` push signed commits directly to `origin/main`.

```mermaid
flowchart LR
    M["Repo Manifest (.srx/flow.yaml x4)"] --> F["srx-flow Control Plane (~/.local/bin)"]
    H["Host Policy & Trust Allowlist (~/.config/srx/flow.yaml)"] --> F
    F --> W["30+ Plain Detached Worktrees (zero target/)"]
    W -->|"cwd=worktree, leased CARGO_TARGET_DIR"| S["2-4 External Target Slots (slot-0..k)"]
    W -->|"direct exec (~/.local/bin/*-xtask)"| X["Pre-Installed xtask + tools-target"]
    W -->|"enqueue (sharbh)"| Q["Split-Lock Queue + Refinery Target"]
    Q -->|"verified wave, SSH promote"| O["origin/main"]
    W -->|"direct signed push (shulni/prangri/mandrh)"| O
    F --> G["2-Cap Disk Gate (max 36 GiB / min 25 GiB free)"]
    G -->|"sweep + hardened refs/sharbh/ghost/*"| W
    G -->|"AdeSpanEvent JSONL + disk report"| T["Observability & Audit Log"]
```

### Two-Plane Ownership Boundary and Declarative Schemas

Responsibilities split across two independent planes so all four repositories stay standalone-buildable with zero reverse Cargo edges:

1. **Host Control Plane (`~/.local/bin/srx-flow`):** Pure Rust `std`-only binary (`#![forbid(unsafe_code)]`). It manages cross-repository disk accounting, worktree lifecycle, external `CARGO_TARGET_DIR` slot leasing, PreToolUse raw-`cargo` hygiene, `AdeSpanEvent` logs, and ghost snapshots.
2. **Repository Verification Plane (`~/.local/bin/{srx,sn,pn,mn}-xtask`):** Each repository owns its domain validators (`docs check`, `track check`, `gates check`, `site check`, `uki-check`, `k0`, `agents check`).

`tools/srx-flow` reuses the strict block YAML 1.2 parser from `tools/srx-track/src/yaml.rs` (capped at `64 KiB` via `lock::read_regular_utf8_capped`, with BiDi and duplicate-key rejection).

Each repository commits `.srx/flow.yaml`:

```yaml
schema_version: 1
repo_id: shulni                     # sharbh | shulni | prangri | mandrh
worktree_prefix: shulni
landing_mode: direct-main           # refinery | direct-main
hooks_path: .githooks
xtask:
  binary: sn-xtask
  manifest_path: crates/sn-xtask/Cargo.toml
  source_paths:
    - crates/sn-xtask
    - Cargo.lock
```

Host-owned `~/.config/srx/flow.yaml` stores local limits and pins trusted repository identities (preventing untrusted worktree edits to `.srx/flow.yaml` from spoofing emails or paths):

```yaml
schema_version: 1
worktree_root: ~/Knowledge/worktrees
state_root: ~/.local/state/srx
bin_root: ~/.local/bin
budget_gib: 36                      # default hard cap; configurable 30-40 GiB
free_floor_gib: 25
slots:
  max_active_global: 2              # global cross-repo concurrency cap (1..=4)
  max_slots_per_repo: 2             # persistent target directories per repo
  jobs_per_slot: 4                  # clamped to max(1, physical_cores / max_active_global)
  default_wait_secs: 180
guardrails:
  cargo_guard: warn                 # warn | deny | off
reaper:
  mode: enforce                     # audit | tier1 | tier2 | enforce
  idle_park_hours: 24
  ghost_ttl_days: 14
  max_ghost_file_mib: 10
  max_ghost_total_mib: 50
repos:
  sharbh:
    path: ~/Knowledge/sharbh
    git_name: "Sarvex ☠ Jatasra"
    git_email: sarvex.jatasra@gmail.com
    signer_principal: sarvex@sharbh
    require_dco_signoff: true
  shulni:
    path: ~/Knowledge/sharbh/shulni
    git_name: sarvex
    git_email: sarvex@tantrh.com
    signer_principal: sarvex@sharbh
    require_dco_signoff: true
  prangri:
    path: ~/Knowledge/sharbh/prangri
    git_name: sarvex
    git_email: sarvex@tantrh.com
    signer_principal: sarvex@sharbh
    require_dco_signoff: true
  mandrh:
    path: ~/Knowledge/sharbh/mandrh
    git_name: sarvex
    git_email: sarvex@tantrh.com
    signer_principal: sarvex@sharbh
    require_dco_signoff: true
```

### Worktree Lifecycle and Six Multi-Repository Bug Fixes

1. **Submodule-safe root resolution:** `resolve_worktree_root` checks `SRX_WORKTREE_ROOT`, then `HostFlowConfig::worktree_root`. When unset, it detects submodule `.git` pointer files (`gitdir: ../.git/modules/<name>`) and steps above the superproject root so submodule worktrees never land inside `sharbh/worktrees/`.
2. **Slug and identity isolation:** Remove the legacy `sharbh-<slug>` lookup fallback for non-`sharbh` repositories. Validate repo identity and `signer_principal` against host-pinned `~/.config/srx/flow.yaml` entries and fail closed on mismatch. Serialize shared `<common_git_dir>/config` writes under `queue.lock`.
3. **Plain detached checkouts:** Create worktrees with `git worktree add --detach` without `--recurse-submodules`, so nested submodules stay uninitialized, `core.repositoryformatversion` stays `0`, and all repository validators pass unmodified.
4. **Lease and heartbeat metadata:** Extend `.srx-worktree.meta` `key=value` records (surfaced on `WorktreeInfo`) with `repo_id` and `heartbeat_epoch`, backed by per-worktree lock files under `<state_root>/leases/<repo>-<slug>.lock`.

### Leased External `CARGO_TARGET_DIR` Slots and Lean Profiles

1. **In-place `cwd` execution with external target slots:** Each repository maintains up to `max_slots_per_repo` persistent target directories under `<state_root>/slots/<repo>/slot-{0..k}`, gated by a global pool of `max_active_global` lockfiles under `<state_root>/slots/global-{0..m}.lock`. `srx-flow cargo [--full-debug] [--wait <sec> | --no-wait] [--] <cargo args...>` acquires one global slot lock and one repository target slot lock via `File::try_lock()` with bounded jittered backoff (never blocking indefinitely without timeout). It runs `cargo` directly in the editing worktree `cwd` with `CARGO_TARGET_DIR=<slot_target>`, `CARGO_INCREMENTAL=0`, and `CARGO_BUILD_JOBS=<jobs_per_slot>`.
2. **Why `cwd` execution beats shadow checkouts:** Third-party crates in `~/.cargo/registry/src` share identical paths across all worktrees, so `deps/` stays warm without shadow source mirrors, `CARGO_ENCODED_RUSTFLAGS` overrides, or diagnostic path rewriters. Compiler paths, `Cargo.lock` updates, snapshot tests, and Git-calling tests work natively.
3. **Two-speed verification and executable pruning:** Worker inner loops run scoped metadata checks (`srx-flow cargo check -p <crate>` or `clippy -p <crate>`), which produce `.rmeta` files without heavy linking. On slot release, `srx-flow` deletes linked test and example executables inside `<slot_target>/debug/deps/` while it keeps `.rlib` and `.rmeta` artifacts. In `sharbh`, Refinery holds a short-lived `queue.lock` for atomic `queue.tsv` writes (reusing `doors.rs::write_regular_atomic`) and runs full workspace tests inside `<state_root>/slots/sharbh/refinery/target` without blocking `enqueue()`. In `direct-main` repositories (`shulni`, `prangri`, `mandrh`), workers run scoped `-p <crate>` checks during iteration and run full workspace tests once right before signed `HEAD:main` push.
4. **Repo-local profiles and `rust-analyzer`:** Commit `[profile.dev]` and `[profile.test]` (`debug = "line-tables-only"`) plus `[profile.dev-full]` (`inherits = "dev"`, `debug = 2`) in all four root `Cargo.toml` files. Add `.vscode/settings.json` to `.gitignore` in all four repositories; `srx-flow start` and `srx-flow doctor --fix` generate `.vscode/settings.json` with the resolved absolute path `<state_root>/ra/<repo_id>` (avoiding cross-platform `~` failures and `REUSE.toml` conflicts). Leave `~/.cargo/config.toml` untouched.

### Pre-Installed `~/.local/bin` Dispatch and Hook Modernization

1. **Reuse `~/.local/bin` and `tools/srx-xtask/src/dispatch.rs`:** Keep `~/.local/bin` as the single pre-installed binary root for `srx-flow` and `{srx,sn,pn,mn}-xtask`. Fix `dispatch.rs::install_tools` and `build_tool_command` to set `CARGO_TARGET_DIR=<state_root>/tools-target/<repo>` and install via atomic temp-file (`OpenOptionsExt::mode(0o755)` on Unix per `.srx/clippy-std/clippy.toml`; rename-aside on Windows) + `fs::rename`.
2. **Explicit opt-in for edited `*-xtask` code:** Reuse `dispatch.rs::prebuilt_is_fresh` (extended to cover workspace `Cargo.toml`, `rust-toolchain.toml`, and `crates/pn-core` for `pn-xtask`). On clean match, `srx-flow xtask` invokes `~/.local/bin/<repo>-xtask` (spawn + signal/exit forwarding on Windows; `exec` on Unix). If worktree `*-xtask` sources are modified, `srx-flow xtask` warns and requires explicit `--rebuild` (building into `<state_root>/tools-target/<repo>`) rather than silently executing untrusted edits.
3. **Zero `cargo run` in Git and agent hooks:** Update all `11` `.githooks/*` shims across the four repositories to call `~/.local/bin/{srx,sn,pn,mn}-xtask` directly (falling back to `cargo xtask` with `CARGO_TARGET_DIR=<state_root>/tools-target/<repo>` on standalone clones without `srx-flow`). Implement `hook pre-push` in `prangri/crates/pn-xtask`. Update `tools/srx-flow/src/doors.rs`, `shulni/crates/sn-xtask/src/{agents.rs,agents_core.rs}`, `prangri/crates/pn-xtask/src/{agents.rs,agents_core.rs}`, `mandrh/crates/mn-xtask/src/agents.rs`, and `.agents/hooks.yaml` across all four repositories so rendered PreToolUse hooks invoke `~/.local/bin/srx-flow hook-guard` directly.
4. **Close internal `cargo` leaks:** Route internal Cargo calls inside `queue.rs`, `tdd.rs` (keeping `crates/srx-icons` separate from `tools/*`), `main.rs` (`mesh soak`), `{pn,sn}-xtask/src/site.rs`, and `mn-xtask/src/main.rs` through `CARGO_TARGET_DIR=<state_root>/tools-target/<repo>`.

### Two-Cap Disk Gate and Hardened Ghost Snapshots

1. **Two enforced caps and complete visibility:** `srx-flow disk report --json` measures physical free space strictly via bounded `df -Pk <state_root>` (`10 s` timeout on Unix) or `fsutil volume diskfree` (Windows). It reports per-directory logical sizes for every managed path (`slots/`, `refinery/`, `tools-target/`, `ra/`, managed worktrees, `.git` stores, and orphaned `target/CACHEDIR.TAG` directories) plus unmanaged external worktrees. Enforcement checks only two hard caps: total managed usage `<= 36 GiB` and physical host free space `>= 25 GiB`.
2. **Projected footprint across 30 concurrent agents:**
   * `4` repositories × `2` leased `CARGO_TARGET_DIR` slots (`line-tables-only`, `CARGO_INCREMENTAL=0`, pruned test binaries): `~12–16 GiB`.
   * Shared `refinery`, `tools-target`, and `ra` target directories: `~6–8 GiB`.
   * `30` plain detached worktrees (zero `target/`, uninitialized submodules): `~4–6 GiB`.
   * `4` `.git` object stores: `~1.5–2 GiB`.
   * **Projected total:** `~23.5–32 GiB` (`<= 36 GiB` cap).
3. **Lossless cleanup and hardened ghost snapshots:** Before `start` or `cargo` when managed usage exceeds `36 GiB` or free space drops below `25 GiB`, `srx-flow` runs lossless cleanup (slot test-binary pruning, LRU eviction of idle secondary slot targets and `ra/` caches, and `sweep_worktrees` for clean merged worktrees under `queue.lock`). For idle dirty worktrees past `idle_park_hours`, `srx-flow reap` acquires an exclusive lease lock, verifies newest file `mtime` quiescence (protecting active human IDE edits), skips conflicted indices (`stage > 0`) with a warning, and runs hardened `worktree.rs::write_ghost_snapshot` using a temporary `GIT_INDEX_FILE`, `.gitignore` rules, and `10 MiB` per-file / `50 MiB` total caps into `refs/sharbh/ghost/<repo>-<slug>-<ts>`. `srx-flow restore --repo <id> <slug> [--ref <ref>]` recreates the worktree at the snapshot parent (`HEAD^`) and reapplies the captured diff as uncommitted edits. Expired ghost refs past `ghost_ttl_days` (`14` days) delete and trigger `git gc --prune=now` only when `free_bytes > 2 * git_objects_bytes`.
4. **Fail-closed floor and macOS snapshot guidance:** If physical free space stays below `25 GiB`, `srx-flow` refuses new worktrees and build slots, prints the per-directory disk report and unmanaged worktree totals, and on macOS prints a read-only `tmutil listlocalsnapshots /` hint (`doctor --fix` applies `tmutil addexclusion <state_root>`). Unmanaged worktree warnings print to `stderr` only on `start`, `status`, `disk`, and `reap`.

## Risks & Limits

| Risk or Limit | Impact | Mitigation |
| :--- | :--- | :--- |
| External host data (`829 GiB`, `95.9%` of SSD) fills the disk outside the four repositories | `ENOSPC` during builds despite managed cap | Enforce physical `>= 25 GiB` `df -Pk` free floor before every wave and print top unmanaged worktrees in `disk report`. |
| APFS local Time Machine snapshots pin deleted blocks on root volume | Physical free space fails to rise after cleanup | Apply `tmutil addexclusion <state_root>` in `doctor --fix`, avoid write-amplifying `git gc` below floor, and print `tmutil listlocalsnapshots /` hint. |
| Same-UID agents bypass PreToolUse hooks or overwrite `~/.local/bin` | Unmanaged local `target/` directories or stale binaries | Classify local hooks as UX hygiene; detect stray `target/CACHEDIR.TAG` directories in `disk report`; enforce custody via `srx-sandbox` and remote branch rulesets. |
| Heavy `direct-main` `pre-push` tests contend on `2` global slots at `30` agents | Queue wait latency under burst completions | Workers use fast `cargo check -p <crate>` during iteration; bounded `try_lock` wait reports queue progress (`--wait <sec>` / `--no-wait`). |
| Workspace crate fingerprint churn across worktrees sharing one `CARGO_TARGET_DIR` | Recompilation of edited workspace crates | Third-party crates in `~/.cargo/registry/src` stay cached; benchmark `srx-flow slots benchmark` in Phase 1 before adding optional `sccache`. |
| Single-host scope and `30+` worktrees with `brand/` (`~4–6 GiB`) | Higher non-target baseline if `brand/` grows | Monitor `worktrees` size in `disk report`; move large generated renders out of Git in a future asset track if needed. |

## Alternatives Considered

### Alternative A: Global `~/.cargo/config.toml` Shared `target-dir` and Lean Profiles

* **Pros:** Catches every raw `cargo` command with zero wrapper code and zero per-repository profile edits.
* **Cons:** Leaks Sharbh `debug = "line-tables-only"`, `CARGO_INCREMENTAL=0`, and `target-dir` settings into every unrelated Rust repository on the host. Serializes all four workspaces and `55` excluded crates behind one `.cargo-lock`.
* **Reason for Rejection:** Global Cargo mutation breaks unrelated host projects and degrades multi-repository build throughput. Sharbh uses repo-local Cargo profiles, leased per-repository target slots, and gitignored per-worktree `rust-analyzer` settings.

### Alternative B: Shadow-Checkout Canonical Build Slots (`slot/src/`) with Diagnostic Path Rewriter

* **Pros:** Keeps source paths identical across all `30` editing worktrees.
* **Cons:** Discards mutating Cargo outputs (`Cargo.lock`, `cargo clippy --fix`, snapshot tests), breaks runtime `CARGO_MANIFEST_DIR` and Git-calling tests, breaks `--message-format=json` and ANSI spans via stream rewriting, and requires a bespoke mtime-preserving file mirror.
* **Reason for Rejection:** Shadow checkouts create high complexity and silent data-loss bugs when plain leased external `CARGO_TARGET_DIR` slots executed in worktree `cwd` already reuse third-party `deps/` natively.

### Alternative C: Dual Golden-Tree CoW Hydration and `git sparse-checkout` Excluding `brand/`

* **Pros:** Saves `~150–217 MiB` of duplicated `brand/` files per worktree.
* **Cons:** Golden-tree `cp -cR` risks `.git` pointer clobbering, OID races, and read-only permission inheritance. `sparse-checkout` bumps `core.repositoryformatversion` to `1`, breaks live validators across all four repositories, and requires modifying five validator implementations to skip missing directories.
* **Reason for Rejection:** Disproportionate complexity for `~4–6 GiB` across `30` worktrees compared to `50–150+ GiB` from `target/` directories. Plain `git worktree add --detach` keeps `100%` validator parity.

### Alternative D: Shared Writable `sccache` or Two-Daemon `sccache` in v1

* **Pros:** Potential cross-slot `.rlib` cache reuse after target eviction.
* **Cons:** Shared same-UID `sccache` exposes Refinery verification to worker cache poisoning. Splitting into two daemons doubles daemon lifecycle failure modes, splits the disk budget, and does not cache linking or `build.rs`.
* **Reason for Rejection:** Premature complexity before leased external `CARGO_TARGET_DIR` slots + `cargo check -p` are measured in Phase 1.

### Alternative E: Five Rigid Sub-Quotas, APFS `.sparseimage` Provisioner, and `<state_root>/spill/` Engine

* **Pros:** Enforces per-directory quotas and kernel-level image caps.
* **Cons:** Five rigid sub-quotas thrash unequally sized repositories. `.sparseimage` files require mount management and manual `hdiutil compact`. Empty `spill/` directories reserve `0 B`, `git diff` drops untracked files, and `std`-only Rust lacks gzip.
* **Reason for Rejection:** Over-engineered for a `4%` slice of host disk. Two hard caps (`<= 36 GiB` managed total, `>= 25 GiB` physical free floor) plus hardened ghost snapshots achieve safety with minimal code.

### Alternative F: Separate `~/.srx/bin` Cache, Custom YAML Parser, and New `refs/srx/parked/*` Namespace

* **Pros:** Clean-slate naming and isolated directories.
* **Cons:** Reinvents existing `~/.local/bin` + `tools/srx-xtask/src/dispatch.rs`, `tools/srx-track/src/yaml.rs`, `tools/srx-flow/src/doors.rs::write_regular_atomic`, and `tools/srx-flow/src/worktree.rs::write_ghost_snapshot`, while auto-executing untrusted edited `xtask` code violates `AGENTS.md` §1.
* **Reason for Rejection:** Duplicates tested codebase utilities and weakens security boundaries.

## Non-Functional Requirements

### Security and Custody

* **Custody boundaries:** Local Git hooks, PreToolUse raw-`cargo` checks, and `~/.local/bin` binaries are best-effort UX hygiene. Real custody relies on `srx-sandbox`, SSH-signed promotion to `origin/main`, and remote branch rulesets.
* **Trusted host allowlist:** `srx-flow` reads repository identity, `signer_principal`, and trusted paths from host-owned `~/.config/srx/flow.yaml` and rejects untrusted overrides in worktree `.srx/flow.yaml`.
* **Snapshot and log hygiene:** Ghost snapshots enforce `.gitignore`, cap single files at `10 MiB` and total payload at `50 MiB`, and apply `K-INV-12` redaction to `AdeSpanEvent` JSONL logs.

### Performance, Memory, and Storage Footprint

* **Disk caps:** Managed usage stays `<= 36 GiB` (`30–40 GiB` configurable) with a `>= 25 GiB` physical host free floor (`df -Pk` / `fsutil`).
* **Hook latency target:** Pre-installed binary dispatch from `~/.local/bin` must complete freshness check and launch in `< 10 ms`.
* **CPU and RAM discipline:** Enforce `max_active_global * jobs_per_slot <= physical_cores` (static `2 * 4 = 8` on `>= 8`-core hosts) to bound peak `rustc`/linker RAM pressure on `16–64 GiB` developer hosts.
* **Subprocess bounds:** All child commands (`git`, `df`, `fsutil`, `tmutil`, `cargo`) execute via `worktree.rs::run_command_bounded` (`10 s` for disk probes, `30 s` for Git, `600 s` for Cargo builds).

### Rollout and Rollback

* **Five incremental phases:** Phase 0 (6 `srx-flow` bug fixes, `config`, `disk report`, dry-run orphan cleanup) -> Phase 1 (repo-local lean profiles, leased external `CARGO_TARGET_DIR` slots, benchmark) -> Phase 2 (`~/.local/bin` `dispatch.rs` reuse, zero-`cargo-run` hooks across all 4 repos, `pn-xtask hook pre-push`, internal `cargo` leak fixes) -> Phase 3 (raw-`cargo` PreToolUse guardrail `warn` -> `deny`, gitignored `.vscode/settings.json` generation) -> Phase 4 (hardened `write_ghost_snapshot`, `restore`, `reap`, cross-spec docs sync, integration tests).
* **Immediate rollback switches:**
  * Halt reaper actions: `SRX_REAPER_MODE=audit` (or `reaper.mode: audit`).
  * Downgrade or bypass raw-`cargo` guardrail: `SRX_CARGO_GUARD=warn` (or `SRX_CARGO_GUARD=off`, or per-command `SRX_ALLOW_RAW_CARGO=1`).
  * Recover any ghost-snapshotted worktree: `srx-flow restore --repo <id> <slug>`.
  * Revert to default `cargo` builds: unset slot wrapper and pass `--profile dev-full` when full DWARF debug info is needed.

## Additional Resources

* [Parallel Workflows](./workflows.md)
* [Sharbh Workspace Rules](../AGENTS.md)
* [Shulni Workspace Rules](https://github.com/Tantrh/shulni/blob/main/AGENTS.md)
* [Prangri Workspace Rules](https://github.com/Tantrh/prangri/blob/main/AGENTS.md)
* [Mandrh Workspace Rules](https://github.com/Tantrh/mandrh/blob/main/AGENTS.md)
* [Worktree Commit Skill](../.agents/skills/worktree-commit/SKILL.md)

## Future Improvements

* **Adopt additional Vyuha repositories (`gateway`, `hub`, `catalog`, `.github`):** Add `.srx/flow.yaml` in each repository and register it in `~/.config/srx/flow.yaml`.
* **Optional benchmarked `sccache`:** Enable isolated `sccache` in a later wave only if Phase 1 benchmarks show leased external `CARGO_TARGET_DIR` slots miss build latency targets.
* **External binary asset separation for `brand/`:** Move large generated binary renders (`brand/generated/`, `brand/print/`) out of Git history into release artifact storage.
* **Runtime graduation (`0A`–`0C`):** Graduate `slots.rs` and `reaper.rs` traits behind `srx-vcs::WorktreeBootstrapRunner` and `RefineryQueue` per [workflows.md](./workflows.md).

## Detailed Implementation Plan

This implementation plan sequences changes in five phases (`Phase 0` through `Phase 4`) for `sharbh`, `shulni`, `prangri`, and `mandrh`. Every phase compiles and passes tests independently.

### Target Files to Create or Modify

#### Phase 0 — Multi-Repo Bug Fixes, Declarative Config, Read-Only Disk Report, and Orphan Cleanup

##### 1. `tools/srx-flow/src/config.rs` (Create) and `tools/srx-flow/src/lib.rs` (Modify)
* **Type / Scope:** Strict YAML manifest loader (`sharbh`).
* **Proposed Changes:**
  * Reuse the strict block YAML 1.2 parser from `tools/srx-track/src/yaml.rs`.
  * Read `.srx/flow.yaml` (`RepoFlowConfig`) and `~/.config/srx/flow.yaml` (`HostFlowConfig`) through `lock::read_regular_utf8_capped` with a `64 KiB` cap.
  * Reject symlinks, duplicate keys, unknown schema versions, and BiDi or control characters.
  * Expand leading `~` against `HOME` (Unix) or `USERPROFILE` (Windows).
  * Validate repository `git_name`, `git_email`, and `signer_principal` against host-pinned entries in `HostFlowConfig`.
  * Export `pub mod config;` in `tools/srx-flow/src/lib.rs`.

##### 2. `.srx/flow.yaml`, `shulni/.srx/flow.yaml`, `prangri/.srx/flow.yaml`, and `mandrh/.srx/flow.yaml` (Create — 4 files)
* **Type / Scope:** Declarative repository workflow manifests across all four repositories.
* **Proposed Changes:**
  * Commit `schema_version`, `repo_id`, `worktree_prefix`, `landing_mode`, `hooks_path`, and `xtask` (`binary`, `manifest_path`, `source_paths`).
  * Include `crates/pn-core` inside `prangri/.srx/flow.yaml` `xtask.source_paths`.
  * Omit unused `tools_manifests` and `ra_target_key` fields.

##### 3. `tools/srx-flow/src/worktree.rs` (Modify)
* **Type / Scope:** Worktree lifecycle, root resolution, and orphan target scanner (`sharbh`).
* **Proposed Changes:**
  * Fix `resolve_worktree_root` to read `SRX_WORKTREE_ROOT`, then `HostFlowConfig::worktree_root`.
  * Detect submodule `.git` pointer files (`gitdir: ../.git/modules/<name>`) and step above the superproject root when relative fallback runs.
  * Remove the legacy `sharbh-<slug>` lookup fallback for non-`sharbh` repositories.
  * Extend `.srx-worktree.meta` `key=value` fields and `WorktreeInfo` with `repo_id` and `heartbeat_epoch` (keep legacy files readable when fields are absent).
  * Configure repository-local Git identity from `HostFlowConfig` inside `start_worktree` under `queue.lock`.
  * Add `detect_orphaned_targets(roots)` requiring both `CACHEDIR.TAG` and an unlocked `.cargo-lock` (`try_lock`) before dry-run listing or deletion.

##### 4. `tools/srx-flow/src/queue.rs` and `tools/srx-flow/src/lock.rs` (Modify)
* **Type / Scope:** Split queue locks, atomic persistence, and repository-namespaced targets (`sharbh`).
* **Proposed Changes:**
  * Split `FlowLock` into short-lived `queue.lock` (for `queue.tsv` and `git worktree prune`) and independent `refinery.lock`.
  * Replace non-atomic `fs::write` of `queue.tsv` with `doors::write_regular_atomic` (hoisted into `lock.rs`).
  * Namespace Refinery target paths by `repo_id` (`<state_root>/slots/<repo_id>/refinery/target`).
  * Read author/committer identity from `HostFlowConfig` and fail closed on mismatch.
  * Pass `CARGO_TARGET_DIR=<state_root>/tools-target/<repo_id>` (or pre-installed binary) inside `eval_subset` and `check_dependency_lane`.

##### 5. `tools/srx-flow/src/disk.rs` (Create), `tools/srx-flow/src/lib.rs` (Modify), and `tools/srx-flow/src/report.rs` (Modify)
* **Type / Scope:** Read-only physical disk accounting and `"mandrh"` profile support (`sharbh`).
* **Proposed Changes:**
  * Implement `disk_report(host_cfg)` in `disk.rs` using bounded `df -Pk <state_root>` (`10 s` timeout on Unix) or `fsutil volume diskfree` (Windows).
  * Emit versioned JSON (`schema_version: 1`, `free_bytes`, `free_floor_bytes`, `managed_total_bytes`, `budget_bytes`, `buckets` covering `slots`, `refinery`, `tools_target`, `ra`, `worktrees`, `git_objects`, `orphaned_targets_bytes`, and `unmanaged_worktrees_bytes`).
  * Export `pub mod disk;` in `tools/srx-flow/src/lib.rs`.
  * Add `MANDRH_SURFACES` and the `"mandrh"` match arm to `report.rs::allowed_surfaces_for_profile`.

##### 6. `tools/srx-flow/src/guard.rs`, `tools/srx-flow/src/doors.rs`, and `tools/srx-flow/src/main.rs` (Modify)
* **Type / Scope:** Phase 0 CLI wiring, `mandrh` recognition, and doctor fixes (`sharbh`).
* **Proposed Changes:**
  * Add `"mandrh"` to `doors.rs::detect_rule_profile`, generalize `CURSOR_RULE_HEADER`, and support `mandrh/.agents/hooks.yaml` schema.
  * Fix stale `crates/srx-*` checks and install hints in `guard.rs::run_doctor_checked` to point to `tools/srx-*`.
  * Replace hardcoded maintainer email and `"sarvex@sharbh"` in `guard.rs` with `HostFlowConfig` lookup.
  * Wire Phase 0 CLI commands in `main.rs`: `disk report [--json]`, `clean-orphans [--dry-run]`, `doctor [--fix]`, and `--repo <id|path>` resolution.
  * Update `main.rs` help text to include `mandrh`.

##### 7. `shulni/crates/sn-xtask/src/flow.rs`, `prangri/crates/pn-xtask/src/flow.rs`, `mandrh/crates/mn-xtask/src/flow.rs`, and `mandrh/crates/mn-xtask/src/main.rs` (Modify / Create)
* **Type / Scope:** Sub-repository `srx-flow` delegation (`shulni`, `prangri`, `mandrh`).
* **Proposed Changes:**
  * Update stale `crates/srx-flow` install hints to `tools/srx-flow` and add new Phase 0–4 subcommands and flags to `VALUE_FLAGS` in `sn-xtask/src/flow.rs` and `pn-xtask/src/flow.rs`.
  * Create `mandrh/crates/mn-xtask/src/flow.rs` and register the `flow` subcommand in `mandrh/crates/mn-xtask/src/main.rs`.

---

#### Phase 1 — Repo-Local Lean Cargo Profiles and Leased External `CARGO_TARGET_DIR` Slots

##### 8. `Cargo.toml`, `shulni/Cargo.toml`, `prangri/Cargo.toml`, and `mandrh/Cargo.toml` (Modify — 4 files)
* **Type / Scope:** Workspace Cargo build profiles across all four repositories.
* **Proposed Changes:**
  * Add `[profile.dev]` and `[profile.test]` with `debug = "line-tables-only"`.
  * Add opt-in `[profile.dev-full]` (`inherits = "dev"`, `debug = 2`).
  * Keep `~/.cargo/config.toml` untouched.

##### 9. `tools/srx-flow/src/slots.rs` (Create), `tools/srx-flow/src/lib.rs` (Modify), and `tools/srx-flow/src/main.rs` (Modify)
* **Type / Scope:** Leased external `CARGO_TARGET_DIR` pool (`sharbh`).
* **Proposed Changes:**
  * Manage `max_active_global` global lockfiles (`<state_root>/slots/global-{0..m}.lock`) and up to `max_slots_per_repo` target directories (`<state_root>/slots/<repo_id>/slot-{0..k}/target`).
  * Acquire locks via `File::try_lock()` with bounded jittered backoff (`--wait <sec>` default `180`, or `--no-wait`). Print queue status to `stderr` when all slots are busy.
  * Run `cargo` directly in the editing worktree `cwd` with `CARGO_TARGET_DIR=<slot_target>`, `CARGO_INCREMENTAL=0`, and static `CARGO_BUILD_JOBS` (`min(jobs_per_slot, max(1, physical_cores / max_active_global))`).
  * Support `--full-debug` (appends `--profile dev-full` to Cargo arguments).
  * Enforce the two-cap disk gate (`<= 36 GiB` managed total, `>= 25 GiB` `df -Pk`/`fsutil` free space) before build execution.
  * Prune linked test and example executables inside `<slot_target>/debug/deps/` on slot release while keeping `.rlib` and `.rmeta` artifacts.
  * Implement `slots benchmark --repo <id>` to measure warm build reuse across two distinct worktrees sharing `slot-0`.
  * Export `pub mod slots;` in `lib.rs` and wire `cargo` and `slots benchmark` in `main.rs`.

---

#### Phase 2 — `~/.local/bin` Dispatch Reuse, Zero-`cargo-run` Hooks, and Internal `cargo` Leak Fixes

##### 10. `tools/srx-xtask/src/dispatch.rs`, `tools/srx-xtask/src/tdd.rs`, `tools/srx-xtask/src/main.rs`, and `tools/srx-xtask/src/validate.rs` (Modify)
* **Type / Scope:** Prebuilt binary install, shared tools target, and hook validation (`sharbh`).
* **Proposed Changes:**
  * Update `dispatch.rs::install_tools` and `build_tool_command` to set `CARGO_TARGET_DIR=<state_root>/tools-target/sharbh` and use atomic temp-file (`OpenOptionsExt::mode(0o755)` on Unix) + `fs::rename` into `~/.local/bin`.
  * Extend `dispatch.rs::prebuilt_is_fresh` to check workspace `Cargo.toml` and `rust-toolchain.toml`.
  * Update `tdd.rs` to route merge-base replay builds through `CARGO_TARGET_DIR=<state_root>/tools-target/sharbh`, accept both `crates/` and `tools/` in `parse_crate_rel`, preserve `crates/srx-icons` (do not rewrite `srx-icons` to `tools/`), and check `CARGO_TARGET_DIR` in `find_trusted_verify_bin`.
  * Update `main.rs` (`mesh soak`) to resolve `srx-mesh` from `CARGO_TARGET_DIR`.
  * Update `validate.rs::check_git_hooks` to accept `~/.local/bin/srx-xtask` and `srx-flow xtask hook` trampolines.

##### 11. `tools/srx-flow/src/main.rs` (Phase 2 Wiring), `prangri/crates/pn-xtask/src/{main.rs,hook.rs,site.rs}`, `shulni/crates/sn-xtask/src/site.rs`, and `mandrh/crates/mn-xtask/src/main.rs` (Modify)
* **Type / Scope:** `srx-flow xtask` command, `prangri` `pre-push`, and sub-repository `CARGO_TARGET_DIR` propagation.
* **Proposed Changes:**
  * Wire `srx-flow xtask [--rebuild] <args...>` in `tools/srx-flow/src/main.rs`: launch `~/.local/bin/<repo>-xtask` (`exec` on Unix; child spawn with exit-code forwarding on Windows) when clean, or warn and require `--rebuild` into `<state_root>/tools-target/<repo_id>` when local `xtask.source_paths` differ.
  * Add `hook pre-push` to `prangri/crates/pn-xtask/src/main.rs` and `hook.rs` to run workspace `clippy`, `test`, and `pn-site check` via `CARGO_TARGET_DIR=<state_root>/tools-target/prangri`.
  * Pass shared `CARGO_TARGET_DIR=<state_root>/tools-target/<repo>` in `pn-xtask/src/site.rs`, `sn-xtask/src/site.rs`, and `mn-xtask/src/main.rs` (`sync_site` and `run_mn_json_check`).

##### 12. `.githooks/{commit-msg,pre-commit,pre-push,reference-transaction}`, `shulni/.githooks/{commit-msg,pre-commit}`, `prangri/.githooks/{commit-msg,pre-commit,pre-push}`, and `mandrh/.githooks/{commit-msg,pre-commit}` (Modify — 11 files)
* **Type / Scope:** POSIX Git hook trampolines across all four repositories.
* **Proposed Changes:**
  * Execute `~/.local/bin/{srx,sn,pn,mn}-xtask hook <name> "$@"` directly when installed.
  * Fall back to `CARGO_TARGET_DIR="${SRX_STATE_ROOT:-$HOME/.local/state/srx}/tools-target/<repo>" cargo xtask hook <name> "$@"` on standalone clones where `~/.local/bin/<repo>-xtask` is absent.
  * Replace raw `cargo clippy`, `cargo test`, and `cargo run` in `prangri/.githooks/pre-push` with the `pn-xtask hook pre-push` trampoline.

##### 13. `tools/srx-flow/src/doors.rs`, `shulni/crates/sn-xtask/src/{agents.rs,agents_core.rs}`, `prangri/crates/pn-xtask/src/{agents.rs,agents_core.rs}`, `mandrh/crates/mn-xtask/src/agents.rs`, and `{.agents,shulni/.agents,prangri/.agents,mandrh/.agents}/hooks.yaml` (Modify — 10 files)
* **Type / Scope:** Rendered agent hook and MCP configs across all four repositories (`Core 7` runtimes).
* **Proposed Changes:**
  * Update `doors.rs`, `sn-xtask/src/agents_core.rs`, `pn-xtask/src/agents_core.rs` (updating locked `EXPECTED_AGENTS_CORE_SHA256` constants in `agents.rs`), `mn-xtask/src/agents.rs`, and all four `.agents/hooks.yaml` files so rendered PreToolUse hooks invoke `~/.local/bin/srx-flow hook-guard --runtime <name>` (falling back cleanly if absent) instead of `cargo xtask hook pre-tool`.
  * Update `shulni/crates/sn-xtask/src/agents.rs` to invoke `~/.local/bin/srx-sn mcp` when installed, falling back to `CARGO_TARGET_DIR=<state_root>/tools-target/shulni cargo run --quiet -p srx-sn -- mcp`.

---

#### Phase 3 — Raw-`cargo` Guardrail and Gitignored `rust-analyzer` Redirection

##### 14. `tools/srx-flow/src/guard.rs` (Modify)
* **Type / Scope:** PreToolUse shell guardrail (`sharbh` control plane across all four repositories).
* **Proposed Changes:**
  * Extend `eval_hook_guard_with_room_a` to detect raw `cargo build|test|clippy|check|run|xtask` commands inside managed worktrees (allowing `cargo metadata`, `cargo fmt`, and non-managed directories).
  * Default `SRX_CARGO_GUARD` to `warn` (configurable via `guardrails.cargo_guard` in `~/.config/srx/flow.yaml`, flipped to `deny` after Phase 3 validation).
  * Emit an exact command replacement (`Run: srx-flow cargo <args>` or `Run: srx-flow xtask <args>`) and support logged override via `SRX_ALLOW_RAW_CARGO=1`.

##### 15. `.gitignore`, `shulni/.gitignore`, `prangri/.gitignore`, `mandrh/.gitignore`, and `tools/srx-flow/src/{worktree.rs,guard.rs}` (Modify)
* **Type / Scope:** Gitignored per-worktree `rust-analyzer` target configuration across all four repositories.
* **Proposed Changes:**
  * Add `.vscode/settings.json` to `.gitignore` in all four repositories (preserving `REUSE.toml` compliance without tracking host paths).
  * Generate `.vscode/settings.json` inside `srx-flow start` and `srx-flow doctor --fix` setting `rust-analyzer.cargo.targetDir` to the resolved absolute path `<state_root>/ra/<repo_id>`.

---

#### Phase 4 — Hardened Ghost Snapshots, Reaper, Cross-Spec Docs Sync, and Tests

##### 16. `tools/srx-flow/src/reaper.rs` (Create), `tools/srx-flow/src/{worktree.rs,lib.rs,main.rs}` (Modify)
* **Type / Scope:** Two-cap reaper, hardened ghost snapshots, restore command, and telemetry (`sharbh`).
* **Proposed Changes:**
  * Implement `reap(host_cfg, mode)` enforcing `<= 36 GiB` managed total and `>= 25 GiB` `df -Pk`/`fsutil` free floor.
  * Run lossless cleanup first: slot test-binary pruning, LRU eviction of idle secondary slot targets and `ra/` caches, and `sweep_worktrees` under `queue.lock`.
  * Harden `worktree.rs::write_ghost_snapshot` in place (`refs/sharbh/ghost/<repo>-<slug>-<ts>`): acquire exclusive lease lock, verify newest file `mtime` exceeds `idle_park_hours`, skip conflicted (`stage > 0`) worktrees with a warning, build tree with a temporary `GIT_INDEX_FILE`, honor `.gitignore`, enforce `10 MiB` per-file and `50 MiB` total caps, and log skipped files in the commit body.
  * Implement `srx-flow restore --repo <id> <slug> [--ref <ref>]` to create a detached worktree at `ghost^1` and apply the ghost diff as uncommitted edits.
  * Delete expired ghost refs past `ghost_ttl_days` (`14` days) and run `git gc --prune=now` only when `free_bytes > 2 * git_objects_bytes`.
  * Apply `tmutil addexclusion <state_root>` inside `doctor --fix` on macOS, emit `AdeSpanEvent` JSONL records (`K-INV-12` redacted), and print unmanaged external worktree warnings to `stderr` only on `start`, `status`, `disk`, and `reap`.
  * Export `pub mod reaper;` in `lib.rs` and wire `reap` and `restore` in `main.rs`.

##### 17. Documentation, Rules, and Skills Synchronization Across Four Repositories (Modify)
* **Type / Scope:** Cross-spec reconciliation and `Core 7` agent rule projection.
* **Proposed Changes:**
  * Update `Status` in `design/storage.md` to `Accepted` after Phase 4 verification.
  * Update `design/workflows.md` (Resolution #4) and `design/roadmap.md` (`ADE-01`) to reconcile leased external `CARGO_TARGET_DIR` slots and remove stale `crates/srx-*` / `scripts/*.sh` references.
  * Update `.agents/rules/sharbh.md`, `.agents/skills/worktree-commit/SKILL.md`, `shulni/.agents/rules/shulni.md`, `prangri/.agents/rules/prangri.md`, and `mandrh/.agents/rules/mandrh.md` to document `srx-flow start`, `srx-flow cargo`, `srx-flow xtask`, and `srx-flow restore`.
  * Render and verify agent rules: run `cargo xtask flow agents render && cargo xtask flow agents check` in `sharbh`, and `cargo xtask agents render && cargo xtask agents check` in `shulni`, `prangri`, and `mandrh`.

##### 18. `tools/srx-flow/tests/storage_workflow.rs` (Create)
* **Type / Scope:** Pure-Rust integration test suite (`sharbh`).
* **Proposed Changes:**
  * Add deterministic tests mapped 1:1 to CUJs 1–5 and rollback flags:
    * YAML parsing (`64 KiB` cap, duplicate-key rejection, host allowlist enforcement).
    * Submodule `resolve_worktree_root` escape test and cross-repository slug isolation.
    * Atomic `queue.tsv` write (`write_regular_atomic`) and split-lock concurrency test.
    * `File::try_lock()` slot wait timeout (`--wait` / `--no-wait`) and `--full-debug` flag propagation.
    * `prebuilt_is_fresh` detection across edited `xtask` and `crates/pn-core` (refusing silent execution without `--rebuild`).
    * Phase 3 PreToolUse guardrail (`warn`, `deny`, `off`, `SRX_ALLOW_RAW_CARGO=1`, `cargo metadata`/`cargo fmt` allowlist, non-managed path passthrough).
    * `CACHEDIR.TAG` orphan safety (confirm non-Cargo `target` directories remain untouched).
    * Hardened ghost snapshot active-lease lock, `mtime` quiescence, conflicted-index skip, `10 MiB`/`50 MiB` cap with skipped-file manifest, and `restore --repo` SHA-256 round-trip onto `HEAD^`.
    * Two-cap fail-closed floor (`< 25 GiB`) and `SRX_REAPER_MODE=audit` rollback switch.

### Verification Plan

* **Compilation and Static Analysis (zero external crates, `#![forbid(unsafe_code)]`, `clippy-std` clean):**
  * `cargo check --manifest-path tools/srx-flow/Cargo.toml --all-targets`
  * `cargo clippy --manifest-path tools/srx-flow/Cargo.toml --all-targets -- -D warnings`
  * `cargo fmt --manifest-path tools/srx-flow/Cargo.toml -- --check`
  * Run equivalent `fmt`, `clippy`, and `test` checks for `tools/srx-xtask`, `shulni/crates/sn-xtask`, `prangri/crates/pn-xtask`, and `mandrh/crates/mn-xtask`.
* **Unit and Integration Tests:**
  * `cargo test --manifest-path tools/srx-flow/Cargo.toml` — verify `100%` pass rate across all unit tests and all `9` test groups in `tests/storage_workflow.rs`.
* **Phase 0 Orphan Reclaim Verification:**
  * Run `srx-flow clean-orphans --dry-run` and confirm every reported path contains `CACHEDIR.TAG` and an unlocked `.cargo-lock`.
  * Run `srx-flow clean-orphans` and `srx-flow disk report --json`; assert `orphaned_targets_bytes == 0` and verify physical free space (`df -Pk`) rises by at least the reported reclaimed bytes (reference-host baseline: `~25–31 GiB`).
* **Phase 1 Slot Benchmark Verification:**
  * Run `srx-flow slots benchmark --repo sharbh` across two distinct worktrees sharing `slot-0`; assert zero third-party crate recompilation, native worktree file paths in diagnostics, and zero local `<worktree>/target` directories.
* **Phase 2–4 Load and Disk-Cap Verification:**
  * Create `30` detached worktrees across `sharbh`, `shulni`, `prangri`, and `mandrh` (`srx-flow start`), run parallel `srx-flow xtask docs check` and `srx-flow cargo check -p <crate>`, and assert:
    * Pre-installed `~/.local/bin/*-xtask` launch latency `< 10 ms` on clean trees.
    * `orphaned_targets_bytes == 0` across all `30` worktrees.
    * `managed_total_bytes <= 36 GiB` in `srx-flow disk report --json`.
    * Idle dirty worktree with a `200 MiB` stray log snapshots under `refs/sharbh/ghost/*` (`<= 50 MiB`), records the skipped `200 MiB` file in its manifest, and restores via `srx-flow restore --repo <id> <slug>` with exit code `0` and identical SHA-256 digests for all kept files.
* **Four-Repository Governance Checks:**
  * In `sharbh`: `cargo xtask docs sync && cargo xtask docs check && cargo xtask flow agents check && cargo xtask validate`.
  * In `shulni`, `prangri`, and `mandrh`: `cargo xtask docs check && cargo xtask agents check` plus repository gates (`gates check`, `site check`, `uki-check`).

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1017/s0956796820000088`](https://doi.org/10.1017/s0956796820000088) | `adopt` | [editor](../research/editor.md) | Incremental build-system theory grounds shared external target reuse and `prebuilt_is_fresh` invalidation invariants. |
| [`2503.13657v3`](https://arxiv.org/abs/2503.13657v3) | `threat` | [orchestration](../research/orchestration.md) | Multi-agent failure modes justify exclusive lease checks, `mtime` quiescence, and fail-closed disk floors. |
