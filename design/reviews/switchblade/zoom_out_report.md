# Stage 5 — Initial Zoom Out & Inventive Catalyst Report

* **Target:** `design/switchblade.md` (lines 1..359)
* **Standard:** `zoom-out-standard.md`
* **Context:** Local repository files inside `/Users/sarvex/Knowledge/sharbh` (external URLs excluded)
* **Verdict:** **Changes Requested (Blockers Present)**

---

## Part A: Skeptical Architect (`egm-zoom-out`) Findings

### Z5-1 [Blocker] — Monolithic 8-Workstream Scope Bundle
* **Scope:** `Overview`, `The Problem`, `Goals`, `Technical Plan (Architecture)` (`FeatureRange`, lines 1–304), `Detailed Implementation Plan` (22 target file groups)
* **Rationale:** Bundles eight independent workstreams across 12+ crates and 3 repositories solely because they were inspired by Switchblade: (1) `DeepLinkGuard` 4-mode grammar and `Cedar` verbs; (2) `plugin_id` `/` bugfix, `WasmHostDispatcher`, `[ext.commands]` DSL, and `PinnedAllowRule::auth_header_spec`; (3) `DesktopShell` host-seam refactor and `TraceV1` shrinking harness; (4) C FFI `-Werror` / `_Static_assert` gates and `Miri` hooks; (5) hybrid portable config sync (`ADR-0025` vaults + dotfiles export/import + `sync_scope`); (6) `cargo xtask release` notarization, Authenticode, and `< 15 MB` binary gate; (7) `v0.2.0+` `ocpatch-v1` whole-`.app`/Windows staged swap and `VACUUM INTO` DB rollback; (8) `ADR-0009` Decision 1 amendment for 3-OS Track B desktop peer launchers, 6 IPC opcodes, and excluded-crate count reconciliation (`16` vs. `14`/`12`/`11`).
* **Recommendation:** Split into direct bugfix PRs (`plugin_id` mismatch, `WasmHostDispatcher`), targeted edits inside owning docs (`design/workbench.md`, `design/testing.md`, `design/settings.md`), and defer or drop speculative Track B desktop launcher and `[ext.commands]` scope.

### Z5-2 [Blocker] — Wire Collisions and Duplicated Ownership with `design/workbench.md`
* **Scope:** `Open Questions`, `Technical Plan §1, §3, §4`, `Rollout, Compatibility, and Rollback`, `Detailed Implementation Plan` items 6, 8, 9, 13
* **Rationale:**
  * `CapFlags::LAUNCHER_DISPATCH_V1 = 1 << 32` collides directly with `CapFlags::CHAT_STREAM_V1 = 1 << 32` already allocated in `design/workbench.md`.
  * `CMD_COMMAND_EXECUTE = 0x00D9` collides with `design/workbench.md`, which explicitly retires `0x00D9` and specifies an `srx-docgen` retired-token CI lint rejecting `0x00D9` in active normative docs.
  * Independently re-specifies `BackendDriver` extraction (`crates/srx-ui/src/daemon.rs`), `DropPasteGuard` plain-text `<...>` stripping (`crates/srx-ui/src/security.rs`, unmotivated in Problem or Goals), and provider auth header generalization (`crates/srx-sandbox/src/proxy_server.rs`), all owned by `design/workbench.md`.

### Z5-3 [Blocker] — Contradictions with Live Shipped Infrastructure
* **Scope:** `The Problem` (gaps 4–5), `Goals` (`G-4`, `G-5`, `G-6`), `CUJ 4`, `Technical Plan §1, §4, §5`, `Detailed Implementation Plan` items 12, 17, 18
* **Rationale:**
  * `srx ask` already exists at `crates/srx/src/main.rs:635` (`#[command(visible_alias = "ask")] Chat`).
  * `crates/srx/src/update.rs` (2,133 lines) already implements `srx update` with `InstallOrigin` detection, `SSHSIG` Ed25519 verification, and offline `--from-dir`; `crates/srx/src/main.rs:724` already has `srx upgrade` (`ocpatch-v1`); `crates/srx-store/src/kernel_db.rs:46–50` already implements `MIGRATION_BACKUP_HOLD_NS = 10_000_000_000` (`10 s`) and `migration_backup_path` (`VACUUM INTO`). Introducing `srx self-update` fragments three update entrypoints.
  * `srx-pqc-sys` and `srx-mobile` are pure-Rust crates (zero `cc` build dependency, no `build.rs`) exporting `extern "C"` symbols, not C `-sys` leaves. `ADR-0009` Decision 4 already mandates `-std=c11 -pedantic-errors -Werror` for Track B `shulni/crates/srx-sn`.

### Z5-4 [Major] — Speculative Track B 3-OS Desktop Launcher and Premature IPC
* **Scope:** `Glossary`, `The Problem` (gap 5), `Goals` (`G-8`), `CUJ 5`, `Technical Plan §1` (`0x00DA`, `0x00DB`), `Technical Plan §6`, `Detailed Implementation Plan` items 1, 6, 10, 22
* **Rationale:** `ADR-0009` Decision 1 intentionally bounds Track B to SBC/MCU workloads gated on `G0`, `G2`, and `G14`. Adding `CapFlags::LAUNCHER_DISPATCH_V1`, `0x00DA`, and `0x00DB` to Track A `srx-proto` and `srxd` strictly for an unbuilt external experiment violates YAGNI. Reusing `SRX_GUI_BACKEND=gpui` conflates in-process `StranglerSeam` switching with out-of-process peer client selection.

### Z5-5 [Major] — Speculative `[ext.commands]` DSL Duplicating `ADR-0015` Primitives
* **Scope:** `Glossary` (`Command Class`), `The Problem` (gap 2), `Goals` (`G-3`), `CUJ 2`, `Technical Plan §1` (`0x00D9`), `Technical Plan §3`, `Detailed Implementation Plan` items 4, 6, 7, 11, 20
* **Rationale:** `design/plugins.md` already defines 9 contribution types (`Skill`, `Rule`, `Subagent`, `Hook`, `McpServer`, `UiSlot`, `Theme`, `Language`, `WasmComponent`). Adding `[ext.commands]` with `BLAKE3` pinning and `SafetyCapsule` subset renewal overlaps `Skill`, `UiSlot`, and `McpServer`. The proposed `[a-z0-9-]` regex also narrows `crates/srx-mcp/src/plugin.rs:189` (`[a-z0-9_-]`), risking regressions on underscore IDs.

### Z5-6 [Major] — Unnecessary 3-OS Native Global Hotkey FFI
* **Scope:** `Glossary` (`Global Hotkey`), `Goals` (`G-4`), `Technical Plan §1`, `Detailed Implementation Plan` item 13
* **Rationale:** Deprecated macOS Carbon `RegisterEventHotKey`, Windows `RegisterHotKey`, and Wayland `GlobalShortcuts` D-Bus clients conflict with workspace `unsafe_code = "forbid"`. A fast `srx palette` IPC CLI command lets users bind native OS/WM shortcuts without adding unsafe FFI or D-Bus crates to Track A.

### Z5-7 [Major] — Custom `TraceV1` DSL Duplicating `proptest`
* **Scope:** `The Problem` (gap 3), `Goals` (`G-2`), `CUJ 3`, `Technical Plan §4`, `Rollout`, `Detailed Implementation Plan` items 14, 15, 16
* **Rationale:** Root `Cargo.toml:169` already includes `proptest = "1"`. Building a bespoke 1-char ASCII DSL (`TraceV1`), custom `[T1:SIM]` format, `SRX_SIM_REPLAY=<seed:steps>` parser, and `TRACE_SHRINK_GATE_MODE` variable duplicates `proptest` enum-action shrinking, `proptest-regressions/`, and `PROPTEST_CASES`.

### Z5-8 [Major] — Over-Engineered Dotfiles CAS Alongside `ADR-0025`
* **Scope:** `Goals` (`G-7`), `Open Questions` (`OQ-1`), `Technical Plan §5`, `Alternative J`, `Detailed Implementation Plan` items 11, 12
* **Rationale:** Plain `~/.config/srx/config.toml` already supports Git/dotfiles managers (`chezmoi`, `stow`, `nix`), and `ADR-0025` already defines encrypted `Vault0` and `Vault1` sync. A separate `srx config export/import --portable` monotonic-CAS engine adds dual serialization maintenance without demonstrated need.

### Z5-9 [Major] — Implementation Weeds Leaking into FeatureRange (`1..304`)
* **Scope:** `FeatureRange` (lines 1–304): `Open Questions`, `Goals`, `CUJ 3`, `Technical Plan §1–§6`, `NFRs`
* **Rationale:** Bit offsets (`1 << 32`), hex opcodes (`0x00D6..=0x00DB`), TLV byte counts, exact Rust identifiers (`srx_wit::validate_canonical_plugin_id`, `#[serde(default)] pub auth_header_spec`), compiler flags (`-Wall -Wextra -Wconversion -Wshadow -Werror`, `/W4 /WX`), OS calls (`RegisterEventHotKey`, `O_NOFOLLOW`), and CI variable names leak out of the Detailed Implementation Plan into high-level sections.

### Z5-10 [Nit] — Manual Excluded-Crate Count Patching
* **Scope:** `The Problem` (gap 5), `Detailed Implementation Plan` items 1, 2
* **Rationale:** Manually editing `16` across `adr/0009-shulini.md`, `design/roadmap.md`, and `design/testing.md` patches a symptom; derived workspace counts belong behind `srx-docgen` sync markers (`AGENTS.md` §4).

---

## Part B: Inventive Catalyst (`egm-inventive-catalyst`) Findings

### IC5-1 [Blocker] — `CapFlags` Bit-32 Collision and Root Fix for Bookkeeping Drift
* **Scope:** `Technical Plan §1`, `Detailed Implementation Plan` #1–#2 & #6; `design/workbench.md:183`; `crates/srx-proto/src/version.rs:212`
* **Contradiction & Resolution:** Both `LAUNCHER_DISPATCH_V1` and `CHAT_STREAM_V1` claim `1 << 32`. Allocate `>= 1 << 33` (or reserve one permanent `EXT_CAP_TLV_V1` bit for additive handshake capability lists), add `<!-- srx:sync:start:excluded-crates -->` in `srx-docgen`, and add a pure-Rust `cargo xtask` duplicate-bit/opcode check across `specs/proto.md` and `crates/srx-proto`.

### IC5-2 [Blocker] — Whole-DB `VACUUM INTO` Rollback Rewinds Non-Rewindable Security State
* **Scope:** `Technical Plan §5`, `CUJ 4`, `NFRs`; `design/plugins.md` §4
* **Contradiction & Resolution:** Rewinding all `67` tables of `srx-kernel.db` resurrects revoked plugins (`plugin_revocations`, `plugin_taps`) and stale policy epochs. Full `VACUUM INTO` also scales `O(DB size)`, threatening the `< 15 s` SLA on multi-GiB workspaces, and a fixed `10 s` timer conflates Gatekeeper/Defender first-launch delays with crashes. Use: (1) `N-1` additive migrations so rollback needs zero DB rewind in the common case; (2) WAL truncate plus APFS `clonefile` / Linux `FICLONE` CoW clone (falling back to `VACUUM INTO`); (3) merge-forward / relocate non-rewindable security tables; (4) two-phase boot gate starting the `10 s` timer only after `BOOT_STARTED` (with an outer launch timeout and monotonic rollback counter).

### IC5-3 [Major] — Three Overlapping Index Paths (`0x00D7`, `0x00DA`, `0x00DB`)
* **Scope:** `Technical Plan §1 & §6`; `design/workbench.md:192-196`
* **Resolution:** Publish one immutable, versioned action/session snapshot from `srxd` (atomic `O_NOFOLLOW` file swap or sealed `SCM_RIGHTS` SHM buffer) and broadcast only generation-bump events on a `"launcher"` topic over existing `CMD_EVENTS_SUBSCRIBE` (`0x00CE`). Collapses `0x00DA`/`0x00DB` into `0x00CE` and eliminates per-keystroke `0x00D7` IPC hops.

### IC5-4 [Major] — Brittle `BLAKE3` Pinning for OS Binaries and Missing Declarative HTTP Subtype
* **Scope:** `Technical Plan §3`
* **Resolution:** Every OS or Homebrew upgrade breaks raw `BLAKE3` pins on `git`/`rg`/`curl`, causing approval fatigue. Segment pinning by provenance (strict `BLAKE3` on user/CAS binaries; canonical root-owned path plus OS signature/Team ID on system binaries), and consider a shell-free Declarative HTTP subtype routed directly through `srx-proxy` (`PinnedAllowRule`, `BrokerSecretRef`, `AuthHeaderSpec`) instead of `curl` or `0G` Wasm HTTP shims.

### IC5-5 [Major] — One-Way `TraceV1` Replay Lacks Differential Real-Surface Oracle
* **Scope:** `Technical Plan §4`, `Alternative I`; `design/testing.md:17-22`
* **Resolution:** Bugs confined to GPUI (`cx.stop_propagation()`, IME bounds, `DropPasteGuard` MIME dispatch) never fail headless `srx-kit`. Define a shared `UiSemanticSnapshot` across `srx-kit`, `srx-ui` (`gpui-headless`), and `Prangri` (`G6`), running a fixed corpus differentially in `CiTier 1` and differential fuzzing in nightly `CiTier 2`.

### IC5-6 [Major] — Dual-Authority Conflict and Layer Ambiguity in Hybrid Portable Config
* **Scope:** `Technical Plan §5`, `Alternative J`; `design/identity.md:60-61,260`; `design/settings.md:15-25`
* **Resolution:** Keep frozen `#[repr(u8)] ConfigLayer` unchanged by modeling `local.toml` and `config.toml` as sub-file precedence inside `ConfigLayer::UserGlobal`, keeping `OrgMdm > Cli > Env > UserGlobal(local > portable) > TrustedRepo > BuiltIn`. Enforce single write authority (`vault_epoch` checks on `import --portable`, or `sync.authority = "dotfiles"` pausing CRDT writes) to prevent ping-pong overwrites.

### IC5-7 [Major] — Multi-OS Track B Desktop Expansion Dilutes Stop-Loss Firewall
* **Scope:** `Goal G-8`, `Technical Plan §6`; `adr/0009-shulini.md:23-43`
* **Resolution:** Gate the `ADR-0009` desktop-launcher addendum behind passing `G14` (and `G0`/`G2`), limit the initial proof-point to **one** host OS (`Palette32` overlay), and extract OS Global Hotkey and `srx://` trigger plumbing into Track A so Track B stays a thin disposable IPC client.

### IC5-8 [Nit] — Avoidable Daemon Hop on Global Hotkey Wake
* **Scope:** `Technical Plan §1`, `Alternative D`
* **Resolution:** When an in-process UI Global Hotkey fires, unhide the pre-allocated `Dormant0Hz` overlay synchronously and latch window-scoped keystrokes against the local immutable index snapshot (`CMD_PALETTE_SUMMON` reserved strictly for out-of-process CLI triggers).
