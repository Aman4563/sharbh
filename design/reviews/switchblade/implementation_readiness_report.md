# Stage 9 — Implementation Readiness, Codebase Details, and Style Report

* **Target:** `design/switchblade.md` (DetailedRange lines 305..359)
* **Standard:** `implementation-readiness-standard.md`, `AGENTS.md` §4, `.srx/ste-glossary.toml`
* **Context:** Local repository files inside `/Users/sarvex/Knowledge/sharbh` (external URLs excluded)
* **Verdict:** **FAIL**

---

## Part A: Implementation Readiness (`egm-implementation-readiness`) Findings

### IR9-1 [Blocker] — Mandatory Files Missing from Target Files Write Allowlist
* **Scope:** Items 4, 7, 10, 12, 13, 17, 18, 19
* **Missing files:**
  * `crates/srx-mcp/Cargo.toml` (if calling `srx-wit`; prefer placing validator in `srx-proto`).
  * `crates/srx-policy/schema/srx.cedarschema` and `crates/srx-policy/policies/baseline.cedar` (embedded by `engine.rs`; Cedar actions cannot carry Rust tuple payloads like `InvokeDeepLink(LinkActionMode)`).
  * `crates/srxd/src/lib.rs` (owns `DaemonRuntime` dispatch and `srx-audit.db` writes). Also map `0x00D6..=0x00DB` to `srxd::rpc_lanes::Lane::{Control, Serial, Relay, Mcp, Git, Swarm, Pty, Quota}`, not client lanes `0/1/2`.
  * `crates/srx-kernel/src/config.rs`, `crates/srx-sandbox/src/types.rs` (`DoctorReport`), `crates/srx-sandbox/src/lib.rs` (re-exports).
  * `crates/srx-store` (`VACUUM INTO` owner; `srx-sandbox` has no `rusqlite` dependency).
  * `.github/workflows/ci.yml` and `.github/workflows/release.yml` (for `FFI_WERROR_GATE_MODE`, `TRACE_SHRINK_GATE_MODE`, `BINARY_SIZE_GATE_MODE`).

### IR9-2 [Blocker] — Contradictory `plugin_id` Rules and Unupdated `verify_plugin_manifest`
* **Scope:** Items 3, 4, 5
* **Finding:** `crates/srx-wit/src/manifest.rs:401-421` (`verify_plugin_manifest`) still rejects `/` and enforces `len <= 64`, breaking `<ns>/<name>` loads even after updating `validate_plugin_id`. Rules conflict across `[a-z0-9-]` vs `[a-z0-9_-]`, `allow_builtin: bool` (`srx/*`), alphanumeric leading char, and Windows reserved names (`CON`, `NUL`, etc.). Existing fixtures (`"demo-plugin"`) must migrate.

### IR9-3 [Blocker] — Unspecified `WasmHostDispatcher` ABI and `K-INV-15` Transport
* **Scope:** Item 5
* **Finding:** `module.rs:91-97` passes only `args: &[i32]` and `memory: &mut [u8]`; linear-memory marshaling for `sharbh:core@1.0.0` strings/bytes, injected host-service trait on `SandboxedWasmHost`, `LoadedPlugin.caps` enforcement, and `K-INV-15`-clean proxy transport are unspecified.

### IR9-4 [Blocker] — Missing Request/Response/Event DTO Schemas for `0x00D6..=0x00DB`
* **Scope:** Items 6, 10
* **Finding:** Zero field definitions, caps, codec (`JSON` vs `postcard` + `serde_repr`), `N-1` additive rules, `0x00DB` subscribe lifecycle, fallback when `LAUNCHER_DISPATCH_V1` is absent, or `0x00DA` pagination under `48 KiB` safe inline cap.

### IR9-5 [Blocker] — Live `srx ask` Collision and Conflicting Updater Entrypoints
* **Scope:** Items 12, 18
* **Finding:** `crates/srx/src/main.rs:552-553` already defines `#[command(visible_alias = "ask")] Chat` (`clap` panic on duplicate `"ask"`). Three update CLIs collide: `CUJ 4` `srx self-update`, `AgentCommands::Update(UpdateArgs)` (`SSHSIG`, flat struct with no subcommands), and `HostCommands::Upgrade` (`ocpatch-v1`). Adding `epoch: u64` to `OcpatchManifest` breaks `ocpatch_manifest_signing_bytes` unless domain bumps to `srx.ocpatch.v2\0`.

### IR9-6 [Blocker] — `unsafe_code = "forbid"` Blocks OS Global Hotkeys in `srx-ui` and `srx-sys`
* **Scope:** Item 13
* **Finding:** Both `crates/srx-ui/Cargo.toml` and `crates/srx-sys/Cargo.toml` forbid `unsafe_code` and carry zero Carbon/Win32/D-Bus deps. Specify either a `GlobalHotkeyProvider` trait defaulting to `AvailabilityHold` or an allowlisted `-sys` leaf crate.

### IR9-7 [Blocker] — Cyclic Dependency (`srx-kit -> srx-ui`) for `DropPasteGuard` and Missing Feature Gate
* **Scope:** Item 14
* **Finding:** `DropPasteGuard` lives in `crates/srx-ui/src/security.rs:226`, not `srx-kit`. `srx-kit` cannot depend on `srx-ui`. `CommandPalette`, `OverlayDispatcher`, and `WorkbenchLayoutV2` also require `#[cfg(feature = "editor")]` (`crates/srx-kit/src/lib.rs:18-35`).

### IR9-8 [Blocker] — Wrong C `-sys` Targets and `Miri` in Pre-Commit
* **Scope:** Item 17
* **Finding:** `srx-pqc-sys` compiles no C code (`abi/srx_pqc_sys.h` already has `_Static_assert`s), and `srx-mobile/src/ffi.rs` defines zero `#[repr(C)]` structs (`srx_mobile.h` has only scalar/opaque functions). Specify how `Miri` avoids breaking stable-Rust `.githooks/pre-commit`.

### IR9-9 [Major] — Unspecified `[ext.commands]` TOML Schema and `known_features` Callers
* **Scope:** Item 4 (`crates/srx-mcp/src/plugin.rs:348`).

### IR9-10 [Major] — Incomplete `AuthHeaderSpec` Stripping and Validation Contract
* **Scope:** Item 8 (`proxy_server.rs:1236` strips only `authorization`/`x-api-key` and types `injected_auth` as `Option<(&'static str, Zeroizing<String>)>`).

### IR9-11 [Major] — Underspecified `DeepLinkGuard` Grammar, `DropPasteGuard` API Change, and Cold-Start Handoff
* **Scope:** Item 9 (`security.rs:24-42,249`).

### IR9-12 [Major] — Missing `UiHostServices`/`BackendDriver` Signatures and `TraceV1` Grammar
* **Scope:** Items 13, 14, 15, 16 (`shell.rs:130`).

### IR9-13 [Major] — Unspecified Portable Config Schema, `DiagBundleV1` Compat, `--safe-mode` Propagation, and Release Env Vars
* **Scope:** Items 11, 12, 18, 19 (`diag.rs:42-76`, missing `srx-ui/src/main.rs` and `srxd/src/main.rs`, `InstallOrigin::Nix`, signing env vars).

### IR9-14 [Major] — Mixed Wave Tags and Incomplete Edge-Case Test Matrix
* **Scope:** Items 1–21 and `Verification Plan` (split `Wave 0/1`, `Wave 1/2`, `Wave 1/3` into sequential wave gates with explicit measurement commands).

### IR9-15 [Nit] — `design/testing.md` Tier Allowlist Update for `srx-flagship*`
* **Scope:** Items 1, 2 (classify `srx-flagship` and `srx-flagship-sys` when updating `14 -> 16` excluded crates).

### IR9-16 [Nit] — `0x00D5` Reservation Note and Missing `cargo test` Feature Flags
* **Scope:** Wire table and `Verification Plan` (`daemon_rpc.rs` ends at `0x00D4`; add `--features gpui-headless` for `srx-ui` and `--features proxy` for `srx-sandbox`).

---

## Part B: Codebase Details Audit (`egm-codebase-details`) Findings

### CD9-1 [Blocker] — `verify_plugin_manifest`, `srx-mcp -> srx-wit` Dependency (`ed25519-dalek`), and Dropped Checks
* **Citations:** `manifest.rs:169-192,344-361,429`, `srx-wasm/src/main.rs:159`, `srx-mcp/Cargo.toml:15-25`, `srx-wit/Cargo.toml:15`, `plugin.rs:171-198`, `runtime.rs:145-146`. Place `validate_canonical_plugin_id` in `srx-proto` (already shared by all three crates).

### CD9-2 [Blocker] — `DropPasteGuard` Cycle, `#[cfg(feature = "editor")]`, and `check_kit_clock_hygiene`
* **Citations:** `srx-kit/src/lib.rs:18-22`, `srx-ui/src/security.rs:219`, `srx-ui/src/lib.rs:64`, `srx-xtask/src/gui.rs:554,607-642`, `srx-mobile/Cargo.toml:25`.

### CD9-3 [Blocker] — Missing `srx.cedarschema` / `baseline.cedar` and Invalid Parameterized Action Syntax
* **Citations:** `engine.rs:22-23,1124`, `srx.cedarschema:99-152`, `baseline.cedar:1-667`.

### CD9-4 [Blocker] — Existing Pure-Rust `-sys` Structure and `verify_linked_c_harness` in `pqc.rs`
* **Citations:** `srx-pqc-sys/Cargo.toml:1-47`, `srx_pqc_sys.h:54-85`, `srx_mobile.h:1-50`, `crates/srx-xtask/src/pqc.rs:753-783` (already invokes `clang`/`cc` with `-O2 -std=c11 -pedantic-errors -Werror -ffp-contract=off`).

### CD9-5 [Blocker] — `CapFlags` Bit-32 (`CHAT_STREAM_V1`) and Retired `0x00D9` Collisions with `workbench.md`
* **Citations:** `version.rs:233`, `daemon_rpc.rs:133-138`, `design/workbench.md:313,413-417`.

### CD9-6 [Major] — Live `srx ask` (`main.rs:630-632`), Dual Update CLIs (`main.rs:629,716`), and `DoctorReport` Owner (`provider.rs`)
* **Citations:** `crates/srx/src/main.rs:629-632,716-719`, `update.rs:109-128`, `diag.rs:22-35`, `srx-sandbox/src/types.rs:212-235`.

### CD9-7 [Major] — `WasmHostDispatcher` Trait vs. Concrete Struct Conflation
* **Citations:** `module.rs:88-111`, `srx-wasm/Cargo.toml:24-33`, `sharbh-core.wit:8-10`.

### CD9-8 [Major] — `proxy_server.rs` `injected_auth` Type, Dynamic Header Stripping, and `PinnedAllowRule` Struct-Literal Ripple
* **Citations:** `srx-sandbox/src/types.rs:117-125`, `proxy_server.rs:947-985,1123-1146`.

### CD9-9 [Major] — Missing `crates/srxd/src/lib.rs` and `rpc_lanes::Lane` vs. `IpcLane` Naming Mismatch
* **Citations:** `srxd/src/server.rs:1268-1390`, `rpc_lanes.rs:33-79`, `srx-ui/src/daemon.rs:1166-1174`.

### CD9-10 [Major] — Missed `srx_sys::detect_host_probes()` Calls (`shell.rs:695,714`) and `srx-ui` `#![forbid(unsafe_code)]`
* **Citations:** `shell.rs:139,695-714`, `srx-ui/src/lib.rs:1`.

### CD9-11 [Major] — Missing `srx-store` (`kernel_db.rs`) Seam, `OcpatchManifest` Serde/Signing, and `srx-xtask/src/package/`
* **Citations:** `updater.rs:51-135`, `srx/src/update.rs:1554-1695` (package managers already skipped), `srx-store/src/lib.rs:35-42`, `srx-xtask/src/release.rs:1,2131`.

### CD9-12 [Major] — `cargo test` Omits `--features gpui-headless` and `--features proxy`
* **Citations:** `srx-ui/Cargo.toml:20-25`, `gpui_headless_e2e.rs:1`, `srx-sandbox/Cargo.toml:10-26`, `srx-sandbox/src/lib.rs:14-15`.

### CD9-13 [Nit] — `cargo xtask track check` Verifies Zero Track A -> Track B Edges
* **Citations:** `crates/srx-xtask/src/main.rs:88`.

### CD9-14 [Nit] — Existing `DropPasteGuard` Unit Test at `crates/srx-ui/src/gpui/input.rs:568`

### CD9-15 [Nit] — Canonical `VaultId::AppearanceWallboard` and `VaultId::Workspace` Enum Names
* **Citations:** `crates/srx/src/diag.rs:126-135`.

### CD9-16 [Nit] — `crates/srx-drive/src/workloads.rs` Is 7,667 Lines Long
* Use a dedicated module (e.g., `crates/srx-drive/src/sim_fuzz.rs`) instead of appending.

*Verified accurate against repo:* `44` active Track A crates, `16` excluded `crates/*` packages (drifting from `11`/`12`/`14`), `PLUGIN_MANIFEST_SCHEMA_VERSION = 1`, `srx-audit.db` frozen `7` tables, `KERNEL_SCHEMA_VERSION = 10` (`67` tables), `CMD_EVENTS_SUBSCRIBE = 0x00CE`, `EXT_TAG_TRACE_CTX = 0x0001`, `MAX_DEEP_LINK_BYTES = 2048`, `DEEP_LINK_MIN_DWELL_MS = 500`, `DropPasteGuard::sanitize_text` calling `strip_html_tags`, and `cargo xtask research audit-citations`.

---

## Part C: Style Review (`egm-style`, Lines 305–359) Findings

*Clean checks:* Zero `.srx/ste-glossary.toml` banned terms, zero `TBD`/`TODO` placeholders.

* **SY9-1 [Major]** Undeclared `-ing` forms (L309–312, 314–315, 317, 323, 327–328, 339, 351–352: `accepting`, `quarantining`, `carrying`, `emitting`, `keeping`, `coupling`, `passing`, `clamping`, `stripping`, `shrinking`, `Packaging`, `signing`, `scrubbing`, `caching`).
* **SY9-2 [Major]** Overlong / multi-instruction procedural sentences (`> 20` words) across L309, 312, 316, 318, 320–321, 323, 326, 328, and all four `Verification Plan` bullets (L336–339: 27–40 tokens each).
* **SY9-3 [Major]** Undefined `"behavioral coverage"` metric and missing concrete commands for `Miri`, `-Werror`/`_Static_assert`, and five numeric targets (L337–339).
* **SY9-4 [Major]** 4-to-6-word noun clusters (L309, 316, 320–321, 323, 331–332, 339, 351–352).
* **SY9-5 [Major]** Glossary/vocabulary drift (`SafetyCapsule` vs `"Safety Capsule"`, `-sys leaves` vs `-sys crates`, `Global Hotkey` undeclared, `max`, `DTOs`, `solely`, `exclusively`, `per`, `beside`, `wire`, `1-char-step`, `Hard-disable`, `live`, `build edge`, `Author` verb).
* **SY9-6 [Major]** Mixed wave labels (`Wave 0/1`, `Wave 1/2`, `Wave 1/3`), telegraphic `hybrid ADR-0025 plus dotfiles rules` (L319), uncalibrated `compute-heavy` / `small commands` (L351).
* **SY9-7 [Nit]** Duplicate dossier entry (L332 vs L353), Item 22 out-of-scope note inside Target Files, duplicate links on L319, `"replay runner that runs"` (L324), passive `"once accepted"` (L329).
