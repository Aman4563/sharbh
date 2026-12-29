# Disk-Bounded Multi-Repo Developer Workflow (Sharbh Vyuha)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** 2026-12-29
* **Standard:** ASD-STE100 Issue 9
* **Cross-References:** [Workspace Rules](../AGENTS.md) | [Parallel Workflows](./workflows.md) | [Roadmap](./roadmap.md) | [Architecture](./architecture.md)

---

## Overview

This document specifies a unified, disk-bounded developer workflow across `sharbh`, `shulni`, `prangri`, and `mandrh`. One pre-installed, `std`-only `srx-flow` binary governs all four repositories through declarative per-repo `.srx/flow.yaml` manifests. The workflow keeps `10–30+` concurrent agent waves within a hard `30–40 GiB` (`36 GiB` target) local SSD footprint while it preserves the existing Git submodule layout, per-repo Git identities, and standalone repository buildability.

This design extends [workflows.md](./workflows.md) as a Pass 3 storage and multi-repo specification (companion document `design/storage.md`). It separates `30+` thin editing worktrees from a bounded pool of `2–4` fixed-path canonical build slots, adds two-speed verification, moves lean Cargo profiles into each repository, removes `cargo run` from all Git and agent hooks, and adds a three-tier pure-Rust disk reaper.

## The Problem

Multi-agent development across `sharbh`, `shulni`, `prangri`, and `mandrh` exhausts local SSD space during parallel build waves. Measurements on the maintainer macOS APFS host show `865 GiB / 927 GiB` used (`94%`, `62 GiB` free). The four repositories and their `27` detached worktrees currently hold `~36 GiB` at rest:

* `~/Knowledge/sharbh`: `12 GiB` (`mandrh/target` `4.8 GiB`, `tools/srx-*/target` `2.6 GiB`, orphaned `crates/srx-*/target` `2.1 GiB`, `.git` `693 MiB`, `brand/` `217 MiB`).
* `27` detached worktrees under `~/Knowledge/worktrees/{sharbh,shulni,prangri,mandrh}-*`: `~24 GiB` (individual trees reach `5.3 GiB`).
* `~/.grok`: `3.8 GiB` (includes unmanaged agent-spawned worktrees such as `shulni/d58e17f5`).

Although `829 GiB` (`95.9%`) sits outside these four repositories (including `240+` non-Vyuha directories in `~/Knowledge/worktrees`), active `10–30`-agent Rust waves quickly add `50–150+ GiB` and trigger `ENOSPC`. Six structural defects cause this bloat:

1. **Coupled editing worktrees and build directories:** Every detached worktree spawns its own `target/` (`1–5 GiB`) with default `debug = 2` DWARF symbols and `incremental/` caches.
2. **Repeated `cargo run` hook compilation:** All four `.cargo/config.toml` files alias `cargo xtask` to `cargo run --manifest-path ...`. Git hooks (`.githooks/*`, including `reference-transaction` and `prangri/.githooks/pre-push`) and rendered PreToolUse hooks (`tools/srx-flow/src/doors.rs`) invoke `cargo xtask` repeatedly inside every worktree.
3. **55 excluded standalone tool manifests:** Standalone crates (`17+8` in `sharbh`, `11` in `shulni`, `10` in `prangri`, `9` in `mandrh`) build into separate local `target/` trees. `tools/srx-xtask/src/dispatch.rs` (`install_tools`) leaves `10` release `tools/srx-*/target` trees on disk (`2.6 GiB`), and `tools/srx-xtask/src/tdd.rs` spawns unshared `target/` trees in `/var/folders/...`.
4. **Linear asset duplication:** Standard `git worktree add` writes fresh physical copies of `brand/` (`217 MiB` in `sharbh`, `183 MiB` in `prangri`, `149 MiB` in `shulni`) into every worktree.
5. **Leaked worktrees without reclamation:** Interrupted or finished agent sessions leave dirty and clean worktrees behind forever with no active-lease tracking, TTL eviction, or free-disk floor.
6. **Live multi-repo bugs in `tools/srx-flow`:** Today `worktree.rs` places submodule worktrees inside `sharbh/worktrees/`, `queue.rs` collides across repos on one `.srx-target-refinery` directory, `queue.rs` and `guard.rs` hardcode `sarvex.jatasra@gmail.com` (corrupting `sarvex@tantrh.com` commits in `shulni`, `prangri`, and `mandrh`), `queue.rs` writes `queue.tsv` non-atomically and holds `FlowLock` across `600 s` builds, and `mandrh` lacks `flow` support.

## Goals

* **Hard managed disk ceiling:** Hold total local SSD consumption across all four repositories, `30+` concurrent worktrees, build slots, caches, and `.git` stores to `<= 36 GiB` (within the `30–40 GiB` cap), enforced by explicit sub-quotas:
  * `4` repo persistent slot bases: `<= 12 GiB`.
  * Shared Refinery `sccache` (`zstd`, `Apache-2.0`): `<= 6 GiB`.
  * Active slot transient deltas (`2–4` slots): `<= 6 GiB`.
  * `30+` thin editing worktrees + content-hashed bin-cache: `<= 4 GiB`.
  * `.git` object stores + bounded parked refs: `<= 3 GiB`.
  * Safety headroom + host free floor: `>= 5 GiB` budget headroom and `>= 25 GiB` non-purgeable host free space (`statfs`).
* **Zero `cargo run` in hooks and tool dispatch:** Pre-install `srx-flow` and `{srx,sn,pn,mn}-xtask` via atomic `rename()` into a content-hashed bin-cache; auto-detect local `*-xtask` edits and rebuild them in a build slot.
* **Zero global Cargo pollution:** Keep user-global `~/.cargo/config.toml` untouched so unrelated Rust repositories on the host experience zero behavior change.
* **Full validator parity across worktrees:** Hydrate worktrees on macOS APFS (and Linux Btrfs/XFS) via `clonefile` / reflink from a clean golden tree (`0 B` extra physical cost with full `brand/`), with binary-subdir-only sparse-checkout fallback on `ext4`/NTFS.
* **Unified 4-repo control plane with zero lockstep coupling:** Govern `sharbh`, `shulni`, `prangri`, and `mandrh` through declarative `.srx/flow.yaml` manifests while preserving submodule topology, `mandrh -> sharbh` one-way dependency rules, per-repo Git/DCO identities, and per-repo landing modes (`refinery/verified` in `sharbh`; direct signed `HEAD:main` in `shulni`, `prangri`, and `mandrh`).
* **Safe, lossless dirty-worktree reclamation:** Protect live sessions with active PID/heartbeat leases; archive idle dirty worktrees into `.gitignore`-filtered, `<= 50 MiB`-capped `refs/srx/parked/<repo>/<slug>/<ts>` snapshots with one-command `srx-flow restore <slug>`.
* **Immediate Phase 0 baseline reclaim:** Safely reclaim `~31 GiB` of existing dead 4-repo targets and stale worktrees (`CACHEDIR.TAG` + unlocked `.cargo-lock` dry-run verified) and emit a read-only audit of the remaining `829 GiB` on disk.
* **Pure-Rust `std`-only control plane:** Keep `tools/srx-flow` strictly `std`-only with `#![forbid(unsafe_code)]`, using bounded OS commands (`cp -cR`, `cp --reflink=auto -R`, `df -Pk`, `tmutil`).

## Non-Goals

* Auto-deleting unmanaged external worktrees or non-Vyuha files among the `829 GiB` outside these four repositories (read-only audit and stderr warnings only).
* Modifying global `~/.cargo/config.toml` for non-Sharbh repositories.
* Absorbing `{sn,pn,mn}-xtask` domain checks into `srx-flow`, adding reverse Cargo edges across the four repositories, or forcing Refinery unsigned staging or unified Git identities onto `shulni`, `prangri`, or `mandrh`.
* Rewriting Git history (`git filter-repo`) or migrating `brand/` binaries to Git LFS in v1.
* Covering `gateway`, `hub`, `catalog`, or `.github` in v1 (adoptable later via `.srx/flow.yaml` with zero code changes).
* Treating client-side PreToolUse hooks or local Git hooks as fail-closed security boundaries (UX hygiene only; OS sandboxes and remote branch rulesets enforce custody).
* Requiring the optional `36 GiB` quota-capped APFS volume/sparseimage (`srx-flow init-volume`) by default on macOS (opt-in advanced mode).

## Open Questions

* **Question 1 (Build-slot concurrency formula):** Should default `CARGO_BUILD_JOBS` per active slot use `floor(physical_cores / active_slots)` dynamically on slot acquire, or a static per-host config cap in `~/.config/srx/flow.yaml` (default `2` slots × `4` jobs)?
* **Question 2 (Parked snapshot TTL default):** Should `refs/srx/parked/*` expire after `7` days (tighter `.git/objects` cap) or `14` days (longer human recovery window)?
* **Question 3 (`pn-xtask` standalone build seam):** `prangri/crates/pn-xtask/Cargo.toml` currently lacks `[workspace]` and depends on `pn-core = { path = "../pn-core" }`. Should `pn-xtask` keep that workspace dependency (building through the shared `prangri` tools slot) or drop `pn-core` to match `std`-only `srx-xtask`/`sn-xtask`/`mn-xtask`?

## Critical User Journeys (CUJs)

### CUJ 1: High-Concurrency 30-Agent Wave Across Four Repositories

* **Given:** A macOS APFS host with `>= 60 GiB` free disk, pre-installed `srx-flow` and `{srx,sn,pn,mn}-xtask`, `.srx/flow.yaml` in all four repos, and `2` active build slots configured (`4` jobs each).
* **When:** `30` concurrent agents call `srx-flow start --repo <repo> <slug>` across `sharbh`, `shulni`, `prangri`, and `mandrh`, edit source files, run `srx-flow cargo check -p <crate>`, and land commits (via `srx-flow enqueue` in `sharbh` or direct signed `HEAD:main` in `shulni`/`prangri`/`mandrh`).
* **Then:** All `30` worktrees hydrate from golden trees at near-zero physical cost with zero local `target/` directories and correct per-repo Git identities; builds execute inside fixed canonical slots with compiler diagnostics rewritten back to each worktree's path; total managed disk stays `<= 36 GiB` and swap does not spike.

### CUJ 2: Agent Edits `*-xtask` or `brand/` Inside a Thin Worktree

* **Given:** An agent works in `~/Knowledge/worktrees/prangri-fix-site` where pre-installed `pn-xtask` exists in `~/.srx/bin/`.
* **When:** The agent edits `crates/pn-xtask/src/docs.rs` and `brand/tokens.toml`, then runs `srx-flow xtask docs check` and `srx-flow xtask site check`.
* **Then:** The `srx-flow` freshness check detects the modified `pn-xtask` tree hash, rebuilds `pn-xtask` inside a shared `tools-target` slot, prints a one-line banner noting the rebuilt binary, and validates `brand/tokens.toml` with zero missing-file errors.

### CUJ 3: Raw `cargo` or `rust-analyzer` Guardrail Protection

* **Given:** An external agent harness or IDE opens a managed thin worktree `~/Knowledge/worktrees/sharbh-auth` and attempts to run raw `cargo test` or launches `rust-analyzer`.
* **When:** The PreToolUse hook intercepts raw `cargo test` inside the thin worktree, and `rust-analyzer` reads committed `.vscode/settings.json`.
* **Then:** The hook denies raw `cargo test` with one copy-pasteable replacement command (`Run: srx-flow cargo test`), `rust-analyzer` writes flycheck artifacts into the single per-repo external RA cache directory instead of `<worktree>/target`, and unrelated Rust repos on the host remain unaffected.

### CUJ 4: Idle Dirty Worktree Parked and Restored Without Loss

* **Given:** An agent leaves uncommitted edits plus a `200 MiB` stray log file in `~/Knowledge/worktrees/shulni-ir-pass`, exits its session (heartbeat lease expires), and exceeds the idle TTL while managed disk approaches `30 GiB`.
* **When:** The Tier 2 reaper runs during the next wave admission or scheduled sweep.
* **Then:** The reaper skips active-leased worktrees, snapshots tracked and `.gitignore`-allowed source edits (`<= 50 MiB` cap) via a temporary `GIT_INDEX_FILE` into `refs/srx/parked/shulni/ir-pass/<ts>`, logs the skipped `200 MiB` log file instead of ingesting it into `.git/objects`, removes the worktree directory, and prints the exact restore command. Running `srx-flow restore ir-pass` recreates the worktree with all source edits intact.

### CUJ 5: Tier 3 Free-Disk Floor and APFS Snapshot Pin-Back Protection

* **Given:** External non-Vyuha files or macOS Time Machine local snapshots drop real non-purgeable `statfs` free space below `25 GiB`, or post-sweep physical reclaim drops below `50%` of deleted apparent bytes.
* **When:** An agent runs `srx-flow start` or requests a build slot.
* **Then:** `srx-flow` runs Tier 1 and Tier 2 reclamation first (without writing new Git objects if already below the hard floor), throttles build slots (`4 -> 2 -> 1`), and if free space remains below `25 GiB`, fails closed with a compact per-bucket disk breakdown (including APFS snapshot pin-back warning and unmanaged worktree sizes) and exact recovery commands.

## Technical Plan (Architecture)

### High-Level Architecture

The workflow separates editing checkouts from Rust build storage across all four repositories (`sharbh`, `shulni`, `prangri`, and `mandrh`) under one pre-installed host control plane (`srx-flow`) and four pre-installed repo verification binaries (`{srx,sn,pn,mn}-xtask`).

```mermaid
flowchart LR
    M["Repo Manifest (.srx/flow.yaml x4)"] --> F["srx-flow Control Plane (~/.srx/bin)"]
    H["Host Policy (~/.config/srx/flow.yaml)"] --> F
    F --> G["Golden Trees (~/.local/state/srx/golden)"]
    G -->|"APFS clonefile / reflink (0 B unchanged)"| W["30+ Thin Editing Worktrees (zero target/)"]
    W -->|"delta sync + path rewrite"| S["2-4 Fixed Canonical Build Slots (slot-0..k)"]
    W -->|"hash-verified exec"| X["Pre-Installed *-xtask Binaries + tools-target"]
    S -->|"fast cargo check -p (workers)"| W
    W -->|"enqueue (sharbh) / signed push (sub-repos)"| Q["Split-Lock Queue + Refinery Slot"]
    Q -->|"write-only sccache (max 6 GiB)"| C["Isolated sccache Store"]
    F --> R["3-Tier Pure-Rust Reaper + statfs Gate"]
    R -->|"Tier 1-2 reclaim / refs/srx/parked/*"| W
    R -->|"AdeSpanEvent JSONL + disk report"| T["Observability & Audit Log"]
```

### Two-Plane Ownership Boundary and Declarative Schemas

To avoid lockstep coupling across `sharbh`, `shulni`, `prangri`, and `mandrh` (and respect the strict one-way `mandrh -> sharbh` boundary), responsibilities split cleanly across two planes:

1. **Host Control Plane (`srx-flow`, 1 binary in `~/.srx/bin/`):** Pure Rust `std`-only with `#![forbid(unsafe_code)]`. Owns cross-repo disk accounting, golden trees, thin editing worktree lifecycle, canonical build-slot leasing, content-hashed tool dispatch, PreToolUse raw-`cargo` hygiene, `AdeSpanEvent` telemetry, and the three-tier disk reaper. Reads repo traits strictly from `.srx/flow.yaml`; contains zero hardcoded repo emails, layouts, or domain checks.
2. **Repo Verification Plane (`{srx,sn,pn,mn}-xtask`, 4 binaries in `~/.srx/bin/`):** Each repository owns its domain validators (`docs check`, `track check`, `gates check`, `site check`, `uki-check`, `k0`, `agents render`). Every repository stays buildable and verifiable standalone without `srx-flow`.

Each repository commits one declarative `.srx/flow.yaml` manifest:

```yaml
schema_version: 1
repo_id: shulni                     # sharbh | shulni | prangri | mandrh
worktree_prefix: shulni
landing_mode: direct-main           # refinery | direct-main
submodule_recurse: false
git_identity:
  name: sarvex
  email: sarvex@tantrh.com
  require_dco_signoff: true
xtask:
  binary: sn-xtask
  manifest_path: crates/sn-xtask/Cargo.toml
  source_paths:
    - crates/sn-xtask
    - Cargo.lock
sparse_fallback_excludes:
  - brand/generated
  - brand/print
  - brand/fonts
  - brand/assets/raster
ra_target_key: shulni
tools_manifests:
  - crates/sn-xtask/Cargo.toml
  - crates/sn-site/Cargo.toml
  - crates/sn-verify/Cargo.toml
```

Each developer host stores local budget and concurrency overrides in `~/.config/srx/flow.yaml`:

```yaml
schema_version: 1
worktree_root: ~/Knowledge/worktrees
state_root: ~/.local/state/srx
bin_root: ~/.srx/bin
budget_gib: 36
free_floor_gib: 25
sub_quotas_gib:
  slot_bases: 12
  sccache: 6
  slot_deltas: 6
  worktrees_and_bins: 4
  git_objects: 3
slots:
  max_active: 2                     # bounded 2..=4; throttled 4->2->1 on disk pressure
  jobs_per_slot: 4                  # invariant: max_active * jobs_per_slot <= physical_cores
reaper:
  mode: enforce                     # audit | tier1 | tier2 | enforce
  idle_park_hours: 24
  parked_ttl_days: 14
  max_parked_file_mib: 10
  max_parked_total_mib: 50
volume_mode: standard               # standard (tmutil addexclusion) | apfs-quota (opt-in)
repos:
  sharbh: ~/Knowledge/sharbh
  shulni: ~/Knowledge/sharbh/shulni
  prangri: ~/Knowledge/sharbh/prangri
  mandrh: ~/Knowledge/sharbh/mandrh
```

### Submodule-Safe Worktree Lifecycle and Golden-Tree Hydration

1. **Root resolution and identity safety (Phase 0 bug fixes):**
   * `resolve_worktree_root` resolves `SRX_WORKTREE_ROOT`, then `worktree_root` from `~/.config/srx/flow.yaml`. When neither is set, it detects submodule `.git` pointer files (`gitdir: ../.git/modules/<name>`) and walks past the superproject root so submodule worktrees never land inside `sharbh/worktrees/`.
   * Remove the legacy `sharbh-<slug>` lookup fallback for non-`sharbh` repos so slugs cannot collide across repositories.
   * Set `submodule.recurse=false` in every thin `sharbh` worktree so the `6` submodules declared in `.gitmodules` never multiply `30x`.
   * Configure repo-local `user.name`, `user.email`, and `core.hooksPath` from `.srx/flow.yaml` during `srx-flow start` and fail closed on commit/promote identity mismatch.
2. **Golden-tree APFS `clonefile` / Linux reflink hydration:**
   * Maintain one clean, read-only golden checkout per repo at `<state_root>/golden/<repo>` tracked to `origin/main` (updated atomically under a per-repo lock when `origin/main` moves).
   * On macOS APFS and Linux Btrfs/XFS, `srx-flow start --repo <repo> <slug>` creates detached Git admin metadata with `git worktree add --no-checkout --detach`, populates the working directory via bounded `cp -cR` (macOS) or `cp --reflink=auto -R` (Linux) from the golden tree, and refreshes index stat metadata (`git reset --quiet HEAD`). All `30+` worktrees receive full `brand/` and full source trees at `0 B` extra physical cost until a file changes.
3. **Non-reflink fallback (`ext4`, NTFS):**
   * Enable `git config extensions.worktreeConfig true` in `<common_git_dir>/config` first so sparse rules never leak to the primary checkout or sibling worktrees.
   * Run `git worktree add --no-checkout --detach`, apply per-worktree cone exclusions (`git config --worktree`) strictly to `sparse_fallback_excludes` (heavy binary subdirs only, keeping `brand/*.md`, `brand/*.toml`, `brand/themes/*.toml`, and `brand/assets/mark.svg` checked out), then run `git checkout`.
   * Update `validate.rs`, `srx-docgen`, `sn-xtask`, `pn-xtask`, and `mn-xtask` to report `Skipped (sparse-checkout)` when `core.sparseCheckout=true` hides binary asset dirs.
4. **Active session lease tracking:**
   * Extend `.srx-worktree.meta` (`0600`) with `repo_id`, `hydration_mode`, `heartbeat_epoch`, and `lease_lock_path` (`<state_root>/leases/<repo>-<slug>.lock`).
   * Active `srx-flow` commands and agent hooks refresh `heartbeat_epoch` and acquire a shared lease lock so Tier 2 eviction never deletes a worktree while an agent awaits LLM or user responses.

### Fixed Canonical Build Slots, Two-Speed Verification, and Cargo Isolation

1. **Fixed canonical slot architecture (`slots.rs`):**
   * Each active repo owns `1..=max_active` fixed-path slots under `<state_root>/slots/<repo>/slot-{0..k}`, each containing `slot.lock` (permanent non-unlinked `std::fs::File::lock`), `src/` (canonical checkout path), and `target/` (persistent `CARGO_TARGET_DIR`).
   * Because `src/` and `target/` paths never change across the `30` editing worktrees, Cargo `.fingerprint/*` and `.d` entries remain valid across agent tasks instead of busting on every slug path. Any APFS CoW base-to-slot `target/` seeding is gated behind a Phase 1 smoke benchmark proving `>70%` fingerprint reuse; otherwise slots remain persistent in place and demote idle repo targets when above the `12 GiB` base quota.
2. **Delta sync and diagnostic path rewriter:**
   * `srx-flow cargo [--full-debug] [--wait <sec> | --no-wait] -- <cargo args...>` acquires a slot lease (emitting structured stderr progress such as `Waiting for build slot (queue 2/2, active: sharbh-a, prangri-b)...`), syncs the editing worktree's `HEAD` commit plus tracked/untracked source diff into `slot/src`, and runs Cargo from `slot/src`.
   * `srx-flow` injects `CARGO_TARGET_DIR=<slot>/target`, `CARGO_BUILD_JOBS=<jobs_per_slot>`, `CARGO_INCREMENTAL=0`, and `CARGO_ENCODED_RUSTFLAGS` with `--remap-path-prefix=<slot>/src=/srx/src` and `--remap-path-prefix=<cargo_home>=/srx/cargo` (preserving existing `[target.'cfg(target_env = "msvc")']` `/STACK:8388608` flags on Windows).
   * A streaming line rewriter maps `/srx/src/...` and `<slot>/src/...` compiler diagnostics and backtraces back to the editing worktree's real path (`~/Knowledge/worktrees/<repo>-<slug>/...`) so IDEs and agents never edit ephemeral slot copies.
   * On slot release, `srx-flow` prunes linked test and example binaries inside `<slot>/target/debug/deps/` (retaining `.rlib` and `.rmeta` dependency artifacts) so hashed test executables cannot accumulate.
3. **Two-speed verification and CPU/swap bounds:**
   * **Fast worker speed:** Worker iterations default to scoped metadata checks (`srx-flow cargo check -p <crate>` or `clippy -p <crate>`), which produce `.rmeta` files without linking (~10x smaller than linked test binaries) and enforce `active_slots * jobs_per_slot <= physical_cores` to prevent `8–16 GiB` macOS swap spills.
   * **Async Refinery speed (`sharbh`):** Workers enqueue unsigned commits into a split-lock queue; Refinery holds a sub-millisecond `queue.lock` for atomic `queue.tsv` updates (temp file + `fsync` + `rename()`) and runs full workspace `cargo test` and aggregate sync in its dedicated repo-namespaced Refinery slot (`<state_root>/slots/<repo>/refinery/`) without blocking `enqueue()`.
   * **Repo-local lean profiles and `rust-analyzer`:** Add `[profile.dev]` and `[profile.test]` (`debug = "line-tables-only"`, plus `[profile.dev-full]` inheriting `dev` with `debug = 2`) in all four root `Cargo.toml` files. Keep `~/.cargo/config.toml` untouched. Commit `.vscode/settings.json` (and Zed settings) directing `rust-analyzer.cargo.targetDir` to `<state_root>/ra/<repo>`.
   * **Refinery-isolated `sccache`:** Store `sccache` (`Apache-2.0`, `zstd`) inside `<state_root>/sccache` with `SCCACHE_CACHE_SIZE=6G`. Only Refinery slots enable `RUSTC_WRAPPER=sccache` writes; untrusted worker slots run read-only or bypass `sccache` so same-UID workers cannot poison verification builds.

### Content-Hashed Tool Dispatch and Hook Modernization

1. **Atomic content-hashed binary installation:**
   * Install `srx-flow` and `{srx,sn,pn,mn}-xtask` into `~/.srx/bin/` via write-to-temp + `chmod 0555` + atomic `rename()` (preventing Apple Silicon Mach-O `CS_KILL` `SIGKILL` on in-place overwrite, with rename-aside handling on Windows).
   * Write a sidecar `<bin>.stamp` containing the pure-Rust SHA-256 digest of the repo's `xtask.source_paths` tree (`report::sha256_hex`).
2. **Stale-binary auto-detection (`srx-flow xtask`):**
   * On every `srx-flow xtask <args...>` or `.githooks/*` call, `srx-flow` checks `git status --porcelain -- <xtask.source_paths>` and compares the worktree tree hash against `<bin>.stamp` (<5 ms).
   * **Hash match:** `exec()` the pre-installed binary immediately (`0 ms` build, `0 B` worktree disk).
   * **Local edit or mismatch:** Acquire the repo's shared `tools-target` slot (`<state_root>/tools-target/<repo>`), compile into `~/.srx/bin-cache/<bin>-<hash>`, print a one-line banner (`[srx-flow] rebuilt <bin> from local worktree edits`), and `exec()`.
3. **Eliminating `cargo run` across hooks and the `55` excluded manifests:**
   * Update `.githooks/{pre-commit,commit-msg,pre-push,reference-transaction}` across all four repos to `exec` `~/.srx/bin/{srx,sn,pn,mn}-xtask` (via `srx-flow xtask`) directly, replacing raw `cargo clippy/test/run` in `prangri/.githooks/pre-push`.
   * Update `tools/srx-flow/src/doors.rs` so rendered hooks across all 7 agent runtimes call `srx-flow hook-guard --runtime <name>` directly instead of `cargo xtask flow hook-guard`.
   * Update `tools/srx-xtask/src/dispatch.rs` (`install_tools`) to pass shared `CARGO_TARGET_DIR=<state_root>/tools-target/sharbh` instead of building into `10` local `tools/srx-*/target` dirs, fix `tools/srx-xtask/src/tdd.rs` to use a build slot instead of `/var/folders/...`, fix `tools/srx-xtask/src/main.rs` hardcoded `target/debug/srx-mesh`, and add `flow` delegation to `mandrh/crates/mn-xtask`.

### Three-Tier Pure-Rust Disk Reaper and APFS Safety

1. **Physical disk accounting and APFS snapshot detection (`reaper.rs`):**
   * Measure physical free space strictly via bounded `df -Pk <state_root>` (Unix) or `fsutil volume diskfree` (Windows) — never `du`, which double-counts APFS clones `2–4x`.
   * Track logical sub-quotas per non-cloned root (`slot_bases`, `sccache`, `slot_deltas`, `worktrees_and_bins`, `git_objects`) and scan for stray `target/CACHEDIR.TAG` directories inside thin worktrees.
   * After every Tier 1–2 sweep, compute `reclaim_ratio = delta_free_bytes / deleted_apparent_bytes`. If `reclaim_ratio < 0.5`, emit an APFS local-snapshot pin-back warning (`tmutil listlocalsnapshots /`).
   * On macOS default mode (`volume_mode: standard`), `srx-flow doctor --fix` applies `tmutil addexclusion` to `<state_root>`. Opt-in `srx-flow init-volume` (`volume_mode: apfs-quota`) provisions a `36 GiB` backup-excluded APFS volume or `.sparseimage` holding golden trees, slots, `sccache`, and `bin-cache`.
2. **Synchronous admission-control backpressure:**
   * Every `srx-flow start` and `srx-flow cargo` call checks managed usage against `budget_gib` (`36 GiB`) and physical free space against `free_floor_gib` (`25 GiB`) before spawning `rustc` or creating a worktree.
   * At `70%` and `85%` of `budget_gib`, `srx-flow` automatically steps active build-slot concurrency down (`4 -> 2 -> 1`) and runs Tier 1 sweep synchronously.
3. **Tiered reclamation cascade:**
   * **Tier 1 (Lossless):** Prune expired slot executables, trim `bin-cache` LRU, expire `refs/srx/parked/*` past `parked_ttl_days` (running `git gc --auto` only when `free_bytes > 2 * git_objects_bytes`), remove clean merged worktrees, and run `git worktree prune` under the per-repo `FlowLock`.
   * **Tier 2 (Lease-Checked Parked Snapshots):** For dirty worktrees idle past `idle_park_hours` with **no active lease lock or recent heartbeat**, build a snapshot using a temporary `GIT_INDEX_FILE` (never mutating the live index; conflict-safe tree fallback when stage `> 0` entries exist). Enforce `.gitignore` rules plus `max_parked_file_mib` (`10 MiB`) and `max_parked_total_mib` (`50 MiB`); log skipped oversized files in the commit body manifest instead of ingesting them into `.git/objects`. Write `refs/srx/parked/<repo>/<slug>/<ts>` (preserving read/restore compatibility for legacy `refs/sharbh/ghost/*`), record dirty submodule OIDs in `Srx-Submodule-Parked: <repo>=<oid>` trailers, remove the worktree, and expose `srx-flow parked list` and `srx-flow restore <slug>`.
   * **Tier 3 (Fail-Closed Floor & Deadlock Breaker):** If physical free space stays below `free_floor_gib` (`25 GiB`), refuse new worktrees and build slots with a compact bucket table (including unmanaged external worktrees) and exact recovery commands (`srx-flow reap --aggressive`, `srx-flow disk report`). If already below `free_floor_gib` when Tier 2 triggers, skip Git object writes and save a bounded gzipped `git diff` into a pre-reserved `<state_root>/spill/` directory to prevent `ENOSPC` deadlock.

### Observability, Guardrails, and Custody Boundaries

* **Telemetry (`srx-flow disk report --json` & `AdeSpanEvent`):** Append structured JSONL events to `<common_git_dir>/srx-flow/events.jsonl` and `<state_root>/events.jsonl` (with `K-INV-12` secret redaction) recording `volume.free_bytes`, `apfs.reclaim_ratio`, `budget.*_bytes`, `orphaned_targets_bytes`, `sccache.hit_rate`, `slot.id`, `slot.acquire_wait_ms`, `slot.full_rebuild_detected`, `xtask.fast_path_hits`, `guardrail.raw_cargo_*`, and `reaper.evictions_total`.
* **Raw-`cargo` PreToolUse guardrail (UX hygiene):** Scoped strictly to managed thin worktree paths; rolls out in `warn` mode first, then `deny` mode with a single copy-pasteable replacement (`Run: srx-flow cargo <args>`) and logged `SRX_ALLOW_RAW_CARGO=1` break-glass. Emits unmanaged-worktree warnings to `stderr` only on `start`, `status`, `disk`, and `reap` (never during `cargo` or `xtask` runs).
* **Custody boundary honesty:** Client-side hooks and PreToolUse checks are best-effort UX hygiene, never fail-closed security boundaries. Real custody relies on `0555` hash-verified `~/.srx/bin` binaries, Refinery-only `sccache` write isolation, OS sandboxes (`srx-sandbox`), and remote branch rulesets.

## Alternatives Considered

### Alternative A: Global `~/.cargo/config.toml` Shared `target-dir` and Lean Profiles

* **Pros:** Catches every raw `cargo` command with zero wrapper code and requires no per-repo profile edits.
* **Cons:** Leaks Sharbh's `debug = "line-tables-only"`, `CARGO_INCREMENTAL=0`, `sccache`, and `target-dir` settings into every unrelated Rust repository on the host. Funnels all four workspaces and `55` excluded manifests into one `.cargo-lock` queue, causing build serialization and cross-workspace fingerprint thrashing.
* **Reason for Rejection:** Rejected by author: global Cargo mutation breaks unrelated host projects and degrades concurrent multi-repo throughput. Replaced with repo-local `[profile.dev]` + `[profile.dev-full]`, `srx-flow`-injected per-slot `CARGO_TARGET_DIR`, and committed `rust-analyzer` target settings.

### Alternative B: APFS `clonefile` of a Warm Base `target/` into `30` Unique Worktree Paths

* **Pros:** Starts each worktree's `target/` at `0 B` physical blocks on macOS APFS and lets `cargo` run directly in each worktree's `cwd`.
* **Cons:** Cargo hashes exact absolute paths (`CARGO_MANIFEST_DIR`, `OUT_DIR`, `.d` files) in `.fingerprint/*`. Running `cargo` from `30` unique worktree paths invalidates workspace fingerprints, forces full recompilation of workspace crates and C `build.rs` crates (`rusqlite`, `ring`, `tree-sitter`, `gpui_platform_apple`), breaks APFS extent sharing, and requires copying multi-GiB trees on non-reflink filesystems (`ext4`, NTFS).
* **Reason for Rejection:** Rejected by author: absolute-path fingerprint invalidation turns zero-copy clones into full rebuilds and multiplies SSD deltas across `30` worktrees. Replaced with `2–4` fixed canonical slot paths plus a streaming diagnostic path rewriter (gating any CoW base-to-slot seeding on a Phase 1 `>70%` fingerprint-reuse benchmark).

### Alternative C: Blanket `git sparse-checkout` Excluding All of `brand/`

* **Pros:** Cuts `549 MiB` of duplicated brand files per checkout wave across `sharbh`, `prangri`, and `shulni` on every filesystem without CoW support.
* **Cons:** Breaks live validators in all four repos (`validate.rs:2898` requires `brand/assets`, `srx-docgen/src/check.rs:146-156` verifies links to `brand/*.md` and `brand/tokens.toml`, `shulni` protects `brand/themes/shulni.toml`, `prangri` verifies `brand/tokens.toml` parity in `pn-site check`, and `mandrh` requires `brand/assets/mark.svg` and `brand/themes/mandrh.toml`). AI agents also mistake sparse exclusions for deleted files and recreate invalid stubs.
* **Reason for Rejection:** Rejected by author: blanket exclusion breaks mandatory repo checks and triggers agent hallucinations. Replaced with APFS `clonefile` / Linux reflink golden-tree hydration (full `brand/` at `0 B` unchanged cost) and binary-subdir-only sparse fallback on `ext4`/NTFS.

### Alternative D: Single Synchronous `2–4` Slot Pool for All Worker Builds and Tests

* **Pros:** Simpler execution path because every worker runs full `cargo test` inside the same leased slot without an asynchronous Refinery step.
* **Cons:** Queueing analysis shows `30` agents triggering `60 s` full builds every `3 min` yield utilization `rho > 2.5`, overflowing `2–4` slots, expiring `600 s` timeouts, and triggering LLM retry storms. Four simultaneous full-link runs also spill `8–16 GiB` into macOS APFS swap.
* **Reason for Rejection:** Rejected by author: synchronous full builds saturate `2–4` slots and exhaust RAM/swap at `30` agents. Replaced with two-speed verification (fast `.rmeta`-only `cargo check -p <crate>` bounded by `active_slots * jobs_per_slot <= physical_cores`, plus async batched Refinery tests).

### Alternative E: Shared Writable `sccache` Across Untrusted Workers and Refinery

* **Pros:** Maximizes cache hit rate because worker compilations warm the same `sccache` store that Refinery reads.
* **Cons:** Under same-UID execution, a prompt-injected worker or compromised `build.rs` can poison local `sccache` objects later consumed by Refinery verification builds before human promotion to `origin/main`.
* **Reason for Rejection:** Rejected by author: shared worker write access breaks verification custody. Replaced with Refinery-only writable `sccache` inside `<state_root>/sccache` (`<= 6 GiB`).

### Alternative F: New Multi-Repo Daemon and New Standalone Workflow Specification

* **Pros:** Clean-slate codebase and independent lifecycle decoupled from `sharbh`'s existing `tools/srx-flow` crate.
* **Cons:** Duplicates existing `std`-only primitives already shipped in `tools/srx-flow` (`repo_prefix_for`, `FlowLock`, `sweep_worktrees`, ghost snapshots, `AdeSpanEvent` logging) and splits authority with [design/workflows.md](./workflows.md).
* **Reason for Rejection:** Rejected by author: violates YAGNI and creates two-source documentation drift. Replaced by fixing the six live multi-repo bugs in `tools/srx-flow`, adding `.srx/flow.yaml`, and publishing this spec as an explicit extension of [design/workflows.md](./workflows.md).

### Alternative G: Blind `rm -rf **/target` Cleanup and Uncapped `git add -A` Graveyard Snapshots

* **Pros:** Minimal code for reclaiming orphan targets and saving dirty worktrees before eviction.
* **Cons:** Blind `rm -rf` can delete source modules or fixtures named `target` and corrupt live builds. Uncapped `git add -A` ingests multi-GiB untracked logs or binaries into `.git/objects` permanently (defeating `git gc`), mutates live worktree indices, and fails on unmerged conflict indices.
* **Reason for Rejection:** Rejected by author: unacceptable data-loss and `.git` bloat risks. Replaced with `CACHEDIR.TAG` + unlocked `.cargo-lock` dry-run sweeps and temp-index, `.gitignore`-filtered, `<= 50 MiB`-capped `refs/srx/parked/*` snapshots.

### Alternative H: Mandatory `36 GiB` APFS Quota Volume and Syscall Wrapper Crate (`rustix`/`libc`)

* **Pros:** Enforces the `36 GiB` ceiling at the macOS kernel layer for every host from day one and avoids spawning `cp`/`df`/`tmutil` subprocesses.
* **Cons:** Mandatory APFS volume or `.sparseimage` setup adds mount/compaction friction on first run and introduces external dependencies or `unsafe` FFI into `tools/srx-flow`, which currently enforces zero third-party crates and `#![forbid(unsafe_code)]`.
* **Reason for Rejection:** Rejected by author: keep standard `~/Knowledge/worktrees` + `tmutil addexclusion` + `statfs` admission control as the zero-setup macOS default, offer the `36 GiB` APFS quota volume (`srx-flow init-volume`) as an opt-in advanced mode, and keep `tools/srx-flow` strictly `std`-only with bounded OS commands.

---

## Non-Functional Requirements

### Security and Custody

* **UX hygiene vs. real custody:** Client-side PreToolUse hooks and local `.githooks/*` remain best-effort UX hygiene. Real custody stays enforced by `0555` hash-verified binaries in `~/.srx/bin/`, Refinery-only `sccache` writes, OS sandboxes (`srx-sandbox`), SSH-signed promotion to `origin/main`, and remote branch rulesets.
* **Secret and blob hygiene:** Tier 2 parked snapshots enforce `.gitignore`, cap single files at `10 MiB` and total payload at `50 MiB`, and apply `K-INV-12` redaction to `AdeSpanEvent` logs.
* **Cross-repo identity isolation:** Every commit and promotion check reads `git_identity` from the repo's `.srx/flow.yaml` and fails closed on mismatch (`Sarvex ☠ Jatasra <sarvex.jatasra@gmail.com>` in `sharbh`; `sarvex <sarvex@tantrh.com>` with DCO `-s` in `shulni`, `prangri`, and `mandrh`).

### Performance, Memory, and Storage Footprint

* **Disk ceiling:** Total managed footprint across all four repos stays `<= 36 GiB` (`<= 12 GiB` bases, `<= 6 GiB` `sccache`, `<= 6 GiB` slot deltas, `<= 4 GiB` worktrees + bin-cache, `<= 3 GiB` `.git` + parked refs, `>= 5 GiB` headroom) with a `>= 25 GiB` non-purgeable `statfs` host free floor.
* **Hook latency:** Pre-installed content-hashed `*-xtask` dispatch completes hash check and `exec()` in `< 5 ms` (down from multi-second `cargo run` startup and compilation).
* **Swap and CPU ceiling:** Enforce `active_slots * jobs_per_slot <= physical_cores` (default `2 * 4 = 8` jobs) and throttle `4 -> 2 -> 1` at `70%` / `85%` disk utilization so concurrent Rust builds never spill `8–16 GiB` into macOS swap.
* **Subprocess safety:** All `git`, `cp`, `df`, `tmutil`, and `cargo` child processes run through `run_command_bounded` with hard timeouts and capped `stdout`/`stderr` buffers (`4 MiB` / `256 KiB`).

### Rollout and Rollback

* **Five-phase progressive rollout:** Phase 0 (6 live `srx-flow` bug fixes + `disk report` + dry-run orphan cleanup) -> Phase 1 (repo-local lean profiles + fixed canonical slots + fingerprint benchmark + isolated `sccache`) -> Phase 2 (atomic content-hashed `*-xtask` binaries + zero-`cargo-run` hooks + APFS golden-tree worktrees) -> Phase 3 (raw-`cargo` PreToolUse guardrail `warn` -> `deny` + `rust-analyzer` target config) -> Phase 4 (three-tier reaper `audit` -> Tier 1 -> Tier 2 -> Tier 3 + opt-in `init-volume`).
* **Immediate rollback switches:**
  * Halt reaper actions instantly: `SRX_REAPER_MODE=audit` (or `reaper.mode: audit` in `~/.config/srx/flow.yaml`).
  * Disable raw-`cargo` denials instantly: `SRX_CARGO_GUARD=warn` (or per-command `SRX_ALLOW_RAW_CARGO=1`).
  * Disable golden-tree / sparse hydration: `SRX_HYDRATION_MODE=full-git`.
  * Recover any Tier 2 parked worktree until TTL expiry: `srx-flow restore <slug>` (or `git worktree add <path> refs/srx/parked/<repo>/<slug>/<ts>`).
  * Revert `extensions.worktreeConfig` on non-CoW hosts: disable sparse-checkout in sparse worktrees, remove `config.worktree`, unset `extensions.worktreeConfig`, and reset `core.repositoryformatversion = 0`.

### Additional Resources

* [Parallel Workflows](./workflows.md)
* [Sharbh Workspace Rules](../AGENTS.md)
* [Shulni Workspace Rules](https://github.com/Tantrh/shulni/blob/main/AGENTS.md)
* [Prangri Workspace Rules](https://github.com/Tantrh/prangri/blob/main/AGENTS.md)
* [Mandrh Workspace Rules](https://github.com/Tantrh/mandrh/blob/main/AGENTS.md)
* [Worktree Commit Skill](../.agents/skills/worktree-commit/SKILL.md)

### Future Improvements

* **Adopt additional Vyuha repositories (`gateway`, `hub`, `catalog`, `.github`):** Add `.srx/flow.yaml` in each repo and register it in `~/.config/srx/flow.yaml` with zero `srx-flow` code changes.
* **External binary asset separation for `brand/`:** Move large generated binary renders (`brand/generated/`, `brand/print/`) out of Git history into release artifact storage so `.git/objects/pack` stays small over multi-year history.
* **Graduation into `srxd` / `srx-vcs` at Checkpoint `0A`–`0C`:** Migrate `slots.rs` and `reaper.rs` traits behind `WorktreeBootstrapRunner` and `RefineryQueue` per the 1-to-1 graduation map in [design/workflows.md](./workflows.md).

## Detailed Implementation Plan

This unified implementation plan sequences changes across five progressive phases (`Phase 0` through `Phase 4`) across `sharbh`, `shulni`, `prangri`, and `mandrh`. Every touched file lists exact behavioral changes and rationale without embedding implementation code.

### Target Files to Create, Modify, or Delete

#### Phase 0 — Multi-Repo `srx-flow` Bug Fixes, Declarative Config, and Safe Orphan Cleanup

##### 1. `tools/srx-flow/src/config.rs` (Create)
* **Type / Scope:** Pure-Rust `std`-only manifest parser (`sharbh`).
* **Proposed Changes:** Define `RepoFlowConfig` (`.srx/flow.yaml`) and `HostFlowConfig` (`~/.config/srx/flow.yaml`) structs and a minimal strict YAML parser (rejecting duplicate keys and unknown schema versions). Expose `load_repo_config(repo_root)`, `load_host_config()`, and `resolve_repo_by_id(id)` so all four repositories share one host control plane without hardcoded emails or paths.

##### 2. `.srx/flow.yaml`, `shulni/.srx/flow.yaml`, `prangri/.srx/flow.yaml`, `mandrh/.srx/flow.yaml` (Create — 4 files)
* **Type / Scope:** Declarative per-repo workflow manifests across all four repositories.
* **Proposed Changes:** Commit each repository's `repo_id`, `worktree_prefix`, `landing_mode` (`refinery` in `sharbh`; `direct-main` in `shulni`/`prangri`/`mandrh`), `submodule_recurse: false`, exact `git_identity` (`Sarvex ☠ Jatasra <sarvex.jatasra@gmail.com>` in `sharbh`; `sarvex <sarvex@tantrh.com>` with `require_dco_signoff: true` in the three sub-repos), `xtask` binary/source paths, `sparse_fallback_excludes`, `ra_target_key`, and `tools_manifests`.

##### 3. `tools/srx-flow/src/worktree.rs` (Modify)
* **Type / Scope:** Worktree lifecycle and root resolution (`sharbh`).
* **Proposed Changes:**
  * Fix `resolve_worktree_root`: read `SRX_WORKTREE_ROOT`, then `HostFlowConfig::worktree_root`; when falling back to relative paths, inspect `.git` for submodule `gitdir: ../.git/modules/<name>` pointers and step above the superproject root so submodule worktrees never land inside `sharbh/worktrees/`.
  * Remove the legacy `sharbh-<slug>` lookup fallback for non-`sharbh` repos to prevent cross-repo slug collisions.
  * Configure repo-local `user.name`, `user.email`, `core.hooksPath`, and `submodule.recurse=false` from `RepoFlowConfig` inside `start_worktree`.
  * Extend `WorktreeMeta` (`.srx-worktree.meta`, `0600`) with `repo_id`, `hydration_mode`, `heartbeat_epoch`, and `lease_lock_path`.
  * Add `detect_orphaned_targets(roots)` requiring both `CACHEDIR.TAG` presence and an unlocked `.cargo-lock` (`try_lock`) before reporting or deleting stale `target/` directories (covering Phase 0 dry-run cleanup of `2.1 GiB` orphaned `crates/srx-*/target`, `2.6 GiB` `tools/srx-*/target`, and stale worktree targets).

##### 4. `tools/srx-flow/src/queue.rs` and `tools/srx-flow/src/lock.rs` (Modify)
* **Type / Scope:** Single-writer queue locking, atomic persistence, and repo-namespaced targets (`sharbh`).
* **Proposed Changes:**
  * Split `FlowLock` into a short-lived `queue.lock` (protecting only `queue.tsv` mutation) and independent slot locks (`slot-N.lock`, `refinery.lock`) so `600 s` Refinery builds never block `enqueue()`.
  * Replace non-atomic `fs::write` of `queue.tsv` with temp-file write + `sync_all()` + atomic `rename()`.
  * Namespace `REFINERY_TARGET_DIR_NAME` by `repo_id` (`<state_root>/slots/<repo_id>/refinery/target`) so concurrent runs across the four repos never collide.
  * Replace hardcoded `user.email=sarvex.jatasra@gmail.com` with `RepoFlowConfig::git_identity` and fail closed on identity mismatch.

##### 5. `tools/srx-flow/src/guard.rs`, `tools/srx-flow/src/doors.rs`, and `tools/srx-flow/src/main.rs` (Modify)
* **Type / Scope:** CLI routing, doctor diagnostics, and multi-repo recognition (`sharbh`).
* **Proposed Changes:**
  * Add `"mandrh"` to `detect_rule_profile` (`doors.rs`) and repo profile dispatch (`main.rs`).
  * Fix stale `crates/srx-*` binary checks and install hints in `guard.rs` (`run_doctor_checked`) to point to `tools/srx-*`.
  * Replace hardcoded `sharbh` maintainer email in `guard.rs` with `RepoFlowConfig::git_identity`.
  * Wire new CLI subcommands in `main.rs`: `cargo`, `xtask`, `disk report [--json]`, `reap [--mode <audit|tier1|tier2|enforce>] [--aggressive]`, `park <slug>`, `parked list`, `restore <slug>`, `clean-orphans [--dry-run]`, and `init-volume`.

##### 6. `shulni/crates/sn-xtask/src/flow.rs`, `prangri/crates/pn-xtask/src/flow.rs`, `mandrh/crates/mn-xtask/src/flow.rs`, and `mandrh/crates/mn-xtask/src/main.rs` (Modify / Create)
* **Type / Scope:** Sub-repo `srx-flow` delegation (`shulni`, `prangri`, `mandrh`).
* **Proposed Changes:** Fix stale `crates/srx-flow` install hints in `sn-xtask/src/flow.rs` and `pn-xtask/src/flow.rs` to point to `tools/srx-flow` and `~/.srx/bin/srx-flow`. Create `mandrh/crates/mn-xtask/src/flow.rs` and register the `flow` subcommand in `mn-xtask/src/main.rs` to match `sn-xtask` and `pn-xtask`.

---

#### Phase 1 — Repo-Local Lean Cargo Profiles, Fixed Canonical Build Slots, and Isolated `sccache`

##### 7. `Cargo.toml`, `shulni/Cargo.toml`, `prangri/Cargo.toml`, and `mandrh/Cargo.toml` (Modify — 4 files)
* **Type / Scope:** Workspace Cargo build profiles across all four repositories.
* **Proposed Changes:** Add `[profile.dev]` and `[profile.test]` with `debug = "line-tables-only"`, plus an opt-in `[profile.dev-full]` (`inherits = "dev"`, `debug = 2`) for interactive `lldb`/`gdb` sessions. Leave user-global `~/.cargo/config.toml` untouched.

##### 8. `tools/srx-flow/src/slots.rs` (Create)
* **Type / Scope:** Fixed canonical build-slot pool, delta sync, diagnostic path rewriter, and `sccache` isolation (`sharbh`).
* **Proposed Changes:**
  * Manage `<state_root>/slots/<repo_id>/slot-{0..k}` (`slot.lock`, `src/`, `target/`) and `<state_root>/tools-target/<repo_id>`.
  * Implement `acquire_slot(repo_id, wait_policy)`: enforce admission-control backpressure (`4 -> 2 -> 1` at `70%`/`85%` budget), emit stderr queue position updates when busy, and enforce `active_slots * jobs_per_slot <= physical_cores`.
  * Implement `sync_worktree_to_slot(worktree_path, slot_src)`: update `slot/src` to match the editing worktree's `HEAD` plus tracked and `.gitignore`-allowed dirty files.
  * Construct `CARGO_TARGET_DIR`, `CARGO_BUILD_JOBS`, `CARGO_INCREMENTAL=0`, and `CARGO_ENCODED_RUSTFLAGS` (`--remap-path-prefix=<slot_src>=/srx/src`, `--remap-path-prefix=<cargo_home>=/srx/cargo`), appending existing Windows MSVC `-C link-arg=/STACK:8388608` when `cfg(target_env = "msvc")` applies.
  * Implement `stream_rewrite_diagnostics(child_pipes, slot_src, worktree_path)` rewriting `/srx/src/...` and `<slot_src>/...` back to the editing worktree path on `stdout`/`stderr`.
  * Isolate `sccache` writes strictly to Refinery slots (`SCCACHE_DIR=<state_root>/sccache`, `SCCACHE_CACHE_SIZE=6G`); run worker slots without writable `sccache`.
  * Prune hashed test/example binaries from `<slot>/target/debug/deps/` on slot release while keeping `.rlib` and `.rmeta` artifacts.
  * Include a `slots benchmark` helper measuring fingerprint reuse and `sccache` hit rate across consecutive runs before enabling any optional CoW base-to-slot seeding.

---

#### Phase 2 — Content-Hashed Atomic `*-xtask` Dispatch, Zero-`cargo-run` Hooks, and Golden-Tree Hydration

##### 9. `tools/srx-flow/src/xtask_shim.rs` (Create)
* **Type / Scope:** Content-hashed binary installer and freshness-checking dispatcher (`sharbh`).
* **Proposed Changes:**
  * Compute a pure-Rust SHA-256 digest (`report::sha256_hex`) across `RepoFlowConfig::xtask.source_paths` (`< 5 ms`).
  * Install `srx-flow` and `{srx,sn,pn,mn}-xtask` into `~/.srx/bin/` via write-to-temp + `chmod 0555` + atomic `rename()` (with rename-aside on Windows) and write `<bin>.stamp`.
  * In `dispatch_xtask(repo_root, args)`: check `git status --porcelain -- <source_paths>` and compare tree hash to `<bin>.stamp`. On match, `exec()` `~/.srx/bin/<bin>`. On local edit or mismatch, build via `<state_root>/tools-target/<repo_id>`, cache in `~/.srx/bin-cache/<bin>-<hash>`, print a one-line rebuild banner, and `exec()`.

##### 10. `tools/srx-xtask/src/dispatch.rs`, `tools/srx-xtask/src/tdd.rs`, and `tools/srx-xtask/src/main.rs` (Modify)
* **Type / Scope:** Remove hardcoded `target/` assumptions and tool-build leaks (`sharbh`).
* **Proposed Changes:**
  * Update `dispatch.rs` (`install_tools`) to compile all `tools/srx-*` crates using shared `CARGO_TARGET_DIR=<state_root>/tools-target/sharbh` (or `cargo build --message-format=json` artifact lookup) and install via atomic temp-file + `rename()` instead of leaving `10` local `tools/srx-*/target` directories.
  * Update `tdd.rs` to route merge-base replay builds into an acquired build slot / `CARGO_TARGET_DIR` (eliminating `/var/folders/.../target` leaks) and fix stale `crates/<tier2>` paths to `tools/<tier2>`.
  * Update `main.rs` (`mesh soak`) to resolve `srx-mesh` from `CARGO_TARGET_DIR` instead of hardcoded `repo_root/target/debug/srx-mesh`.

##### 11. `.githooks/{commit-msg,pre-commit,pre-push,reference-transaction}`, `shulni/.githooks/{commit-msg,pre-commit}`, `prangri/.githooks/{commit-msg,pre-commit,pre-push}`, and `mandrh/.githooks/{commit-msg,pre-commit}` (Modify — 11 files)
* **Type / Scope:** Minimal POSIX Git hook trampolines across all four repositories.
* **Proposed Changes:** Replace `exec cargo xtask hook ...` with direct invocation of `~/.srx/bin/srx-flow xtask hook ...` (falling back to `cargo xtask` only if `~/.srx/bin/srx-flow` is absent). Replace raw `cargo clippy --workspace`, `cargo test --workspace`, and `cargo run --release --manifest-path crates/pn-site/Cargo.toml` in `prangri/.githooks/pre-push` with `srx-flow xtask hook pre-push`.

##### 12. `tools/srx-flow/src/doors.rs` and `shulni/crates/sn-xtask/src/agents.rs` (Modify)
* **Type / Scope:** Rendered agent hook and MCP configs across the Core 7 agent runtimes (`sharbh`, `shulni`).
* **Proposed Changes:**
  * Update `doors.rs` so rendered `.claude/settings.json`, `.gemini/settings.json`, `.codex/hooks.json`, `.cursor/hooks.json`, and `.grok/hooks/sharbh-flow.json` call `~/.srx/bin/srx-flow hook-guard --runtime <name>` directly instead of `cargo xtask flow hook-guard`.
  * Update `shulni/crates/sn-xtask/src/agents.rs` to reference pre-installed `srx-sn` (with fallback) instead of raw `cargo run --quiet -p srx-sn -- mcp`.

##### 13. `tools/srx-flow/src/worktree.rs` (Hydration Extension) + `tools/srx-xtask/src/validate.rs`, `tools/srx-docgen/src/check.rs`, `shulni/crates/sn-xtask/src/docs.rs`, `prangri/crates/pn-xtask/src/docs.rs`, `mandrh/crates/mn-xtask/src/main.rs` (Modify)
* **Type / Scope:** Golden-tree APFS/reflink hydration and sparse-fallback validator parity across all four repositories.
* **Proposed Changes:**
  * Add golden-tree sync (`<state_root>/golden/<repo_id>`) and bounded `cp -cR` (macOS APFS) / `cp --reflink=auto -R` (Linux Btrfs/XFS) hydration inside `start_worktree`, refreshing index stats with `git reset --quiet HEAD`.
  * Add non-CoW fallback: enable `extensions.worktreeConfig=true`, run `git worktree add --no-checkout --detach`, apply per-worktree cone rules for `sparse_fallback_excludes`, and run `git checkout`.
  * Update the five repo validators (`validate.rs`, `srx-docgen/src/check.rs`, `sn-xtask/src/docs.rs`, `pn-xtask/src/docs.rs`, `mn-xtask/src/main.rs`) to emit `Skipped (sparse-checkout)` instead of hard-failing when `core.sparseCheckout=true` hides binary asset subdirectories.

---

#### Phase 3 — Raw-`cargo` Guardrails and `rust-analyzer` Redirection

##### 14. `tools/srx-flow/src/guard.rs` (Modify)
* **Type / Scope:** PreToolUse shell guardrail (`sharbh` control plane across all four repos).
* **Proposed Changes:** Extend `eval_hook_guard_with_room_a` to detect raw `cargo build|test|clippy|check|run` commands targeting a managed thin worktree path (ignoring read-only `cargo metadata`, `cargo fmt`, and non-managed paths). Support `SRX_CARGO_GUARD=warn|deny|off` (roll out `warn` first, then `deny`), emit one copy-pasteable replacement (`Run: srx-flow cargo <args>`), and allow logged break-glass via `SRX_ALLOW_RAW_CARGO=1`.

##### 15. `.vscode/settings.json`, `shulni/.vscode/settings.json`, `prangri/.vscode/settings.json`, and `mandrh/.vscode/settings.json` (Create or Modify — 4 files)
* **Type / Scope:** Editor `rust-analyzer` flycheck configuration across all four repositories.
* **Proposed Changes:** Set `rust-analyzer.cargo.targetDir` to the single per-repo external cache directory (`~/.local/state/srx/ra/<repo_id>`) so IDE sessions inside thin worktrees never create local multi-GiB `target/` directories.

---

#### Phase 4 — Three-Tier Pure-Rust Disk Reaper, Parked Snapshots, Telemetry, and Docs Sync

##### 16. `tools/srx-flow/src/reaper.rs` (Create)
* **Type / Scope:** Physical disk accounting, admission backpressure, 3-tier reaper, parked snapshots, telemetry, and opt-in APFS quota volume setup (`sharbh`).
* **Proposed Changes:**
  * Query real non-purgeable free bytes via bounded `df -Pk <state_root>` (Unix) or `fsutil volume diskfree` (Windows) — never `du` for physical free space.
  * Compute logical per-bucket usage (`slot_bases`, `sccache`, `slot_deltas`, `worktrees_and_bins`, `git_objects`, `orphaned_targets`, `unmanaged_worktrees`) for `srx-flow disk report --json`.
  * Compute `reclaim_ratio` after sweeps and alert when `< 0.5` (APFS local snapshot pin-back). Apply `tmutil addexclusion <state_root>` in `doctor --fix`, and implement opt-in `srx-flow init-volume` for a `36 GiB` backup-excluded APFS volume/sparseimage.
  * Implement Tier 1 (lossless slot executable pruning, `bin-cache` LRU, expired `refs/srx/parked/*` cleanup with `free_bytes > 2 * git_objects_bytes` `git gc` guard, clean merged worktree removal).
  * Implement Tier 2 (lease/heartbeat check, temporary `GIT_INDEX_FILE` conflict-safe snapshot, `.gitignore` + `10 MiB`/file + `50 MiB`/total caps with skipped-file manifest, `refs/srx/parked/<repo>/<slug>/<ts>` + legacy `refs/sharbh/ghost/*` restore compatibility, `Srx-Submodule-Parked` trailers, `parked list`, `restore <slug>`).
  * Implement Tier 3 (fail-closed refusal below `25 GiB` free floor with compact bucket table + emergency gzipped `git diff` spill to `<state_root>/spill/` if already below floor during Tier 2).
  * Append `AdeSpanEvent` JSONL records to `<common_git_dir>/srx-flow/events.jsonl` and `<state_root>/events.jsonl` with `K-INV-12` redaction; print unmanaged-worktree warnings to `stderr` only on `start`, `status`, `disk`, and `reap`.

##### 17. `tools/srx-flow/src/lib.rs` (Modify)
* **Type / Scope:** Crate module wiring (`sharbh`).
* **Proposed Changes:** Export new modules `pub mod config;`, `pub mod slots;`, `pub mod xtask_shim;`, and `pub mod reaper;`.

##### 18. Documentation, Rules, and Skills Synchronization Across Four Repositories (Modify / Create)
* **Files:**
  * `design/storage.md` (Create — finalized copy of this spec), `design/workflows.md` (Modify — Pass 3 amendment removing stale `crates/srx-*` and `scripts/*.sh` paths and linking `design/storage.md`), `design/README.md` (Modify — register `design/storage.md`).
  * `.agents/rules/sharbh.md`, `.agents/skills/worktree-commit/SKILL.md`, `shulni/.agents/rules/shulni.md`, `prangri/.agents/rules/prangri.md`, `mandrh/.agents/rules/mandrh.md` (Modify — document the 5-command `srx-flow` workflow `start`, `cargo`, `xtask`, `restore`, `land`, then run `agents render` and `agents check` across all four repos so `AGENTS.md`, `GEMINI.md`, and Core 7 hook configs stay zero-drift).

##### 19. Unit and Integration Test Suite (`tools/srx-flow/tests/storage_workflow.rs` — Create)
* **Type / Scope:** Pure-Rust integration tests for `tools/srx-flow`.
* **Proposed Changes:** Cover `.srx/flow.yaml` parsing & duplicate-key rejection, submodule `resolve_worktree_root` escape test, atomic `queue.tsv` + split-lock concurrency test, diagnostic path rewriter test, `xtask` content-hash rebuild detection, `CACHEDIR.TAG` orphan safety (ensuring non-Cargo `target/` dirs are never touched), Tier 2 active-lease protection + `<= 50 MiB` blob cap + unmerged-index fallback + `restore` round-trip, and Tier 3 fail-closed floor + spill-diff deadlock breaker.

---

### Verification Plan

* **Compilation and Static Analysis (zero external crates, `#![forbid(unsafe_code)]`):**
  * `cargo check --manifest-path tools/srx-flow/Cargo.toml --all-targets`
  * `cargo clippy --manifest-path tools/srx-flow/Cargo.toml --all-targets -- -D warnings`
  * `cargo fmt --manifest-path tools/srx-flow/Cargo.toml -- --check`
  * Equivalent `fmt`, `clippy`, and `test` checks for `tools/srx-xtask`, `shulni/crates/sn-xtask`, `prangri/crates/pn-xtask`, and `mandrh/crates/mn-xtask`.
* **Unit and Integration Tests:**
  * `cargo test --manifest-path tools/srx-flow/Cargo.toml` — all unit tests and `tests/storage_workflow.rs` pass (`100%` pass rate across all 5 CUJs and rollback switches).
* **Phase 0 Baseline Reclaim Verification:**
  * Run `srx-flow clean-orphans --dry-run` and confirm zero false positives (every flagged path carries `CACHEDIR.TAG` and unlocked `.cargo-lock`).
  * Run `srx-flow clean-orphans` and `srx-flow disk report --json`; verify physical free space (`df -Pk`) increases by `~25–31 GiB` and `orphaned_targets_bytes == 0`.
* **Phase 1 Fingerprint & `sccache` Smoke Benchmark:**
  * Run `srx-flow slots benchmark --repo sharbh` across two distinct editing worktrees mapped into `slot-0`: verify zero full third-party rebuild (`slot.full_rebuild_detected == false`), compiler diagnostic paths rewrite cleanly to the editing worktree, and Refinery `sccache` hit rate exceeds `70%` on repeated builds.
* **Phase 2–4 End-to-End Load and Disk-Cap Validation:**
  * Spawn `30` thin worktrees across `sharbh`, `shulni`, `prangri`, and `mandrh` (`srx-flow start`), run parallel `srx-flow xtask docs check` and `srx-flow cargo check -p <crate>`, and confirm:
    * `xtask` dispatch latency `< 5 ms` on clean trees and automatic slot rebuild on edited `*-xtask`.
    * Zero `target/` directories created inside any of the `30` worktrees (`orphaned_targets_bytes == 0`).
    * Total managed footprint stays `<= 36 GiB` and each sub-quota stays within budget in `srx-flow disk report --json`.
    * Simulated idle dirty worktree (with `200 MiB` stray log) parks under `refs/srx/parked/*` (`<= 50 MiB`), skips the `200 MiB` file, and restores cleanly via `srx-flow restore <slug>`.
* **Four-Repo Governance and Doc Checks:**
  * Run `cargo xtask docs check`, `cargo xtask agents check`, and repo-specific gates (`validate`, `gates check`, `site check`, `uki-check`) across `sharbh`, `shulni`, `prangri`, and `mandrh`.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1017/s0956796820000088`](https://doi.org/10.1017/s0956796820000088) | `adopt` | [editor](../research/editor.md) | Incremental build-system theory grounds fixed canonical build slots, content-hashed `xtask` dispatch, and cache-reuse invariants. |
| [`2503.13657v3`](https://arxiv.org/abs/2503.13657) | `threat` | [orchestration](../research/orchestration.md) | Multi-agent failure modes justify active-lease eviction protection, isolated `sccache` writes, and two-speed verification. |

---

<!-- Provenance: Indicates initial structural drafting via EGM. -->

*Drafted with EGM*
