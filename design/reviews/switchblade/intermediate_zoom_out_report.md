# Stage 8 — Intermediate Zoom Out Report

* **Target:** `design/switchblade.md` (full file, lines 1..359)
* **Standard:** `zoom-out-standard.md`
* **Context:** Stages 5–7 findings and local repository files inside `/Users/sarvex/Knowledge/sharbh` (external URLs excluded)
* **Executive Verdict:** **DO NOT PATCH IN PLACE — SPLIT, SIMPLIFY, AND DROP**

---

## Six-Way Complexity Explosion Analysis

Patching every Stage 5–7 finding inside `design/switchblade.md` turns a 359-line draft into an unmaintainable ~800–1,000-line monolith that still collides with six authoritative specifications and ships zero clean `v0.1.0` vertical slice:

1. **Updater/Rollback Explosion:** Non-rewindable security tables (`plugin_revocations`, `plugin_taps`, `org_policy_state`), live 2,133-line `crates/srx/src/update.rs` (`SSHSIG` + `InstallOrigin`), `ocpatch-v1` (`128 MiB` single buffer), `kernel_db.rs` `MIGRATION_BACKUP_HOLD_NS = 10 s`, 3-OS survivor watchdog, macOS `.app` swap, Windows trampoline, and signing/notarization belong in a standalone `v0.2.0` Release & Updater RFC.
2. **Plugin/Wasm/Proxy Security Explosion:** `WasmHostDispatcher` `i32` ABI + lock-held-across-I/O fix, `[ext.commands]` interpreter-bypass and `BLAKE3` TOCTOU, and receipt-bound `AuthHeaderSpec` anti-smuggling build a second plugin-execution/egress spec overlapping `design/plugins.md` and `design/workbench.md`.
3. **Wire/OS-Ingress/FFI Explosion:** Reallocating `CapFlags` past `1 << 32`, retiring `0x00D9`, moving URI parsing into `srxd`, extending `srx.cedarschema`, and specifying 3-OS cold-start URL handoff plus 3-OS Global Hotkey FFI against `unsafe_code = "forbid"` multiplies platform surface inside one doc.
4. **Testing/Host-Seam Explosion:** Reconciling `BackendDriver` and `DropPasteGuard` with `design/workbench.md`, fixing broken `SRX_SIM_REPLAY=<seed:steps>`, and fixing pure-Rust `-sys` C-flag errors duplicates `design/testing.md`.
5. **Config Sync Explosion:** Adding a parallel monotonic-CAS dotfiles exporter/importer beside `ADR-0025` (`Vault0`/`Vault1`) and `design/settings.md` doubles serialization and conflict surfaces.
6. **Track B Governance Explosion:** Defining `G0/G2/G4/G6/G9/G14/G16/Palette32/pn-seam/StranglerSeam`, untangling `SRX_GUI_BACKEND=gpui` for an out-of-process client, and pre-amending `adr/0009-shulini.md` before Wave 0 stop-loss gates pass pulls Track B governance into a Track A ergonomics draft.

---

## Recommended High-Altitude Structural Cut

| Disposition | Items from `design/switchblade.md` | Target Owner / Action |
| :--- | :--- | :--- |
| **DROP** | `srx ask` (live at `crates/srx/src/main.rs:634`); `DropPasteGuard`, `BackendDriver`, and provider header table (owned by `design/workbench.md`); C `-Werror` on pure-Rust `srx-pqc-sys`/`srx-mobile`; `[ext.commands]` confined `argv` runner; 3-OS Global Hotkey FFI; parallel dotfiles CAS exporter/importer; orphan `srx-site /llms.txt`. | Delete outright. Revisit hotkeys and `[ext.commands]` only after `v0.1.0` proves demand. |
| **FOLD** | Canonical `plugin_id` validator placed in **`srx-proto`** + `WasmHostDispatcher` scope -> `design/plugins.md`; optional `AuthHeaderSpec` (only if needed beyond 4 providers) -> `design/workbench.md`; `sync_scope` column -> `design/settings.md`; headless `srx-kit` `proptest` enum tests + regression files -> `design/testing.md`; excluded-crate count sync -> `cargo xtask docs sync` PR. | Land as surgical PRs against the single owning spec for each subsystem. |
| **KEEP** | **Deep-Link Ingress & Fast Palette Summon** (`design/switchblade.md` or renamed `design/summon.md`): 4-mode fail-closed `DeepLinkGuard` parsed server-side in `srxd` + `Cedar` `InvokeDeepLink` + OS cold-start handoff + `srx palette` IPC (`<= 2–3` free opcodes outside `0x00D9`, `CapFlags` bit `>= 33`) + mandatory `Risks/STRIDE/FMEA` table. | ~120 lines, one security boundary, zero authority collisions, shippable in `v0.1.0`. |
| **SPLIT** | (1) **Updater & Signed Release Rollback (`v0.2.0+`):** standalone RFC reconciling `srx update`, `ocpatch-v1`, non-rewindable security tables, survivor watchdog, and signing. (2) **Track B Desktop Launcher:** standalone `adr/0009-shulini.md` addendum **only after** `G0`/`G2`/`G14` pass, with specs in `SharbhDev/prangri` and `SharbhDev/shulni`. (3) **Competitive Analysis:** `dossiers/switchblade/README.md`. | Separate lifecycle, separate review gates, zero coupling to `v0.1.0` Track A. |

---

## Stage 8 Findings

* **Z8-1 [Blocker]** Monolithic scope bundling 8 loosely coupled initiatives across 3 release horizons (14 crates, 7 normative specs, 2 external submodules).
* **Z8-2 [Blocker]** Single-authority collisions and duplication of live shipped infrastructure (`1 << 32`, banned `0x00D9`, `BackendDriver`, `DropPasteGuard`, provider headers, live `srx ask`, live `crates/srx/src/update.rs`, live `kernel_db.rs` `MIGRATION_BACKUP_HOLD_NS = 10 s`).
* **Z8-3 [Blocker]** Wrong-layer placements creating dependency cycles and security regressions (`srx-wit` `0C->0G` edge instead of `srx-proto`; whole-DB `VACUUM INTO` rewinding non-rewindable security tables; client-parsed `CMD_DEEP_LINK_DISPATCH` spoofing).
* **Z8-4 [Major]** YAGNI / speculative features with high security and FFI cost (`[ext.commands]` `Confined Argv Command`, 3-OS Global Hotkey FFI, parallel dotfiles CAS, premature `ADR-0009` desktop addendum with incoherent `SRX_GUI_BACKEND=gpui` rollback).
* **Z8-5 [Major]** Reinventing `proptest` with custom `TraceV1` / broken `<seed:steps>` and misclassifying pure-Rust `srx-pqc-sys` / `srx-mobile` as C builds.
* **Z8-6 [Major]** Altitude drops (weeds in FeatureRange), missing context/glossary definitions, unlinked `"Rejected by author:"` prefixes, and missing `Risks, STRIDE, and FMEA` section.
* **Z8-7 [Nit]** Mechanical excluded-crate count reconciliation (`16` vs `14`/`12`/`11`) belongs in a standalone `cargo xtask docs sync` housekeeping commit.
