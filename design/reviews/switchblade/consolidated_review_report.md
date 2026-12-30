# Consolidated Goldfish Review Report — `design/switchblade.md`

* **Target:** `design/switchblade.md` (`FeatureRange`: lines 1..304; `DetailedRange`: lines 305..359)
* **Mode:** Uninterrupted Full Flow (Stages 5, 6, 7, 8, and 9; 10 fresh Goldfish reviewers; external URLs excluded)
* **Overall Verdict:** **BLOCK — SPLIT, SIMPLIFY, AND DROP RECOMMENDED**
* **Stage Reports:**
  * Stage 5 (Initial Zoom Out & Inventive Catalyst): [zoom_out_report.md](./zoom_out_report.md)
  * Stage 6 (Comprehension Test): [comprehension_report.md](./comprehension_report.md)
  * Stage 7 (Critic Design, Structural, & Style): [critic_report.md](./critic_report.md)
  * Stage 8 (Intermediate Zoom Out): [intermediate_zoom_out_report.md](./intermediate_zoom_out_report.md)
  * Stage 9 (Implementation Readiness, Codebase Details, & Style): [implementation_readiness_report.md](./implementation_readiness_report.md)

---

## Executive Structural Recommendation (Stage 8)

Patching every Stage 5–7 finding inside `design/switchblade.md` triggers a six-way complexity explosion (~800–1,000 lines colliding with six authoritative specs). Apply this structural cut first:

| Disposition | Items | Target Owner / Action |
| :--- | :--- | :--- |
| **DROP** | `srx ask` (live at `crates/srx/src/main.rs:634`); `DropPasteGuard`, `BackendDriver`, provider headers (`design/workbench.md`); C `-Werror` on pure-Rust `srx-pqc-sys`/`srx-mobile`; `[ext.commands]` confined `argv` runner; 3-OS Global Hotkey FFI; parallel dotfiles CAS; orphan `srx-site /llms.txt`. | Remove from this RFC. |
| **FOLD** | `validate_canonical_plugin_id` in **`srx-proto`** + `WasmHostDispatcher` scope -> `design/plugins.md`; optional `AuthHeaderSpec` -> `design/workbench.md`; `sync_scope` column -> `design/settings.md`; `srx-kit` `proptest` enum tests -> `design/testing.md`; excluded-crate count sync -> `cargo xtask docs sync` PR. | Land as surgical PRs in each owning spec. |
| **KEEP** | **Focused `v0.1.0` Deep-Link Ingress & Fast Palette Summon RFC**: 4-mode fail-closed `DeepLinkGuard` parsed server-side in `srxd` + `Cedar` `InvokeDeepLink` + OS cold-start handoff + `srx palette` IPC (`<= 2–3` free opcodes off `0x00D9`, `CapFlags` bit `>= 33`) + inline `Risks/STRIDE/FMEA`. | ~120 lines, one security boundary, zero authority collisions. |
| **SPLIT** | (1) `v0.2.0+` Updater & Signed Release Rollback RFC; (2) post-`G0`/`G2`/`G14` `ADR-0009` desktop-launcher addendum (specs in `SharbhDev/prangri` and `SharbhDev/shulni`); (3) `dossiers/switchblade/README.md` (six mandatory frameworks). | Separate lifecycles and gates. |

---

## Consolidated Action Items

### Blockers (`ACT-01`–`ACT-11`)

* **`ACT-01` — Split monolithic 8-workstream RFC:** Apply the Stage 8 `DROP` / `FOLD` / `KEEP` / `SPLIT` cut so `design/switchblade.md` owns one cohesive `v0.1.0` security/summon boundary instead of duplicating six authoritative specs.
* **`ACT-02` — Resolve `CapFlags` and `0x00D9` collisions with `design/workbench.md`:** Move `LAUNCHER_DISPATCH_V1` off `1 << 32` (`CHAT_STREAM_V1`) to `>= 1 << 33` (or negotiate via `EXT_CAP_TLV_V1`), remove lint-banned `0x00D9`, and stop duplicating `BackendDriver`, `DropPasteGuard`, and provider headers.
* **`ACT-03` — Fix updater fragmentation and non-rewindable DB rollback (in split `v0.2.0+` RFC):** Reconcile `srx self-update`, `srx update` (`crates/srx/src/update.rs`, `SSHSIG`), `srx upgrade` (`ocpatch-v1`), and `kernel_db.rs` (`MIGRATION_BACKUP_HOLD_NS = 10 s`). Stop whole-DB `VACUUM INTO` rewinds of `plugin_revocations`, `plugin_taps`, and `org_policy_state`; specify `ocpatch-v2` bundle format, two-phase `BOOT_STARTED` survivor watchdog, `-wal`/`-shm` cleanup, and APFS/reflink CoW clones.
* **`ACT-04` — Fix `plugin_id` validator placement and `verify_plugin_manifest`:** Place `validate_canonical_plugin_id(id, allow_builtin)` in **`srx-proto`** (zero `0C->0G` `srx-mcp -> srx-wit` edge, avoids pulling `ed25519-dalek` into `srx-mcp`). Preserve `[a-z0-9_-]`, leading alphanumeric, `allow_builtin` (`srx/*`), and Windows reserved names. Update `srx_wit::verify_plugin_manifest` and existing single-segment test fixtures.
* **`ACT-05` — Harden `DeepLinkGuard` security contract:** Re-parse raw bounded URI (`<= 2048 B`) server-side in `srxd` (do not trust client-parsed `LinkActionMode`), define the concrete URI grammar and mapping of the five existing verbs, add bare Cedar action UID `InvokeDeepLink` + `SecurityContext` attribute in `srx.cedarschema`/`baseline.cedar`, separate inter-arrival rate limit + single-flight lock from `500 ms` `SafetyCapsule` dwell, and specify OS cold-start handoff (`--` arg safety) plus `Osc8LinkGuard` boundaries.
* **`ACT-06` — Harden `srx-proxy` `AuthHeaderSpec` (if kept in `workbench.md`):** Dynamically strip client-supplied `auth_header_spec.header_name` (case-insensitive), widen `injected_auth` beyond `&'static str`, validate `value_prefix` + forbidden header denylist (`host`, `content-length`, `cookie`, `x-srx-*`, `x-forwarded-*`), bind `(plugin_id, credential_slot, target_host)` in `X-Srx-Declassification-Receipt`, and scrub formatted secrets.
* **`ACT-07` — Specify `WasmHostDispatcher` ABI, lock release, and `K-INV-15` transport:** Clarify `WasmHostDispatcher` trait vs. concrete struct name, define `i32` linear-memory marshaling for `sharbh:core@1.0.0` strings/bytes, clone/Arc `ParsedWasmModule` to release `self.loaded.lock()` before network I/O (preventing `30 s` mutex DoS), enforce `LoadedPlugin.caps`, and define the `K-INV-15`-clean IPC hop to `srx-proxy`.
* **`ACT-08` — Fix live CLI, crate-cycle, `unsafe_code`, and pure-Rust `-sys` defects:** Drop duplicate `srx ask` (`crates/srx/src/main.rs:635`); remove cyclic `DropPasteGuard` from `srx-kit/src/sim.rs`, gate `sim.rs` on `#[cfg(feature = "editor")]`, and honor `check_kit_clock_hygiene`; drop OS Global Hotkey FFI from `unsafe_code = "forbid"` `srx-ui`/`srx-sys` (or specify an allowlisted `-sys` leaf); target existing `crates/srx-xtask/src/pqc.rs:753-783` (`verify_linked_c_harness`) instead of pure-Rust `srx-pqc-sys`/`srx-mobile` `Cargo.toml`/`ffi.rs`, and keep `Miri` out of stable-Rust `.githooks/pre-commit`.
* **`ACT-09` — Add mandatory `Risks, STRIDE, and FMEA` section and fix `SRX_GUI_BACKEND=gpui`:** Add inline `Risks, STRIDE, and FMEA` inside FeatureRange (`feature-spec-standard.md`). Remove `SRX_GUI_BACKEND=gpui` as the rollback for an out-of-process Track B peer launcher.
* **`ACT-10` — Complete Target Files allowlist and define wire DTOs:** Add missing files for every retained change (`srx.cedarschema`, `baseline.cedar`, `crates/srxd/src/lib.rs`, `crates/srx-kernel/src/config.rs`, `crates/srx-store`, `crates/srx-sandbox/src/types.rs` `DoctorReport`, `crates/srx-xtask/src/pqc.rs`, `crates/srx-xtask/src/package/`, `.github/workflows/*`). Specify DTO fields, wire codec, `N-1` rules, and `srxd::rpc_lanes::Lane` variants.
* **`ACT-11` — Remediate ASD-STE100 Issue 9 Blockers:** Split all `> 25`-word descriptive and `> 20`-word procedural sentences (and chained multi-instruction bullets) and replace all `> 30` undeclared `-ing` verb forms outside declared `TN`s.

### Majors (`ACT-12`–`ACT-20`)

* **`ACT-12` — Drop or harden `[ext.commands]`:** Add strict `#[serde(deny_unknown_fields)]` schema, closed internal action allowlist, interpreter denylist, provenance-aware binary pinning (plus Declarative HTTP subtype via `srx-proxy` if kept), `required_features = ["commands_v1"]` for command-only plugins, and repo-trust clamping.
* **`ACT-13` — Simplify `TraceV1` to native `proptest` enum + differential oracle:** Reuse `proptest = "1"` enum strategies and `proptest-regressions/` (or canonical `v1:<ops>` replay string + `VirtualClock`), and optionally add `UiSemanticSnapshot` differential checks across `srx-kit`, `srx-ui`, and `Prangri`.
* **`ACT-14` — Simplify portable config to `sync_scope` + `ADR-0025`:** Keep frozen `#[repr(u8)] ConfigLayer` unchanged (`local.toml > config.toml` inside `UserGlobal`), keep all security-policy keys `LocalOnly` in `v0.2.0` (`ADR-0025`), specify single write authority (`vault_epoch` / `sync.authority`), and enforce `O_NOFOLLOW`/`O_NONBLOCK`/`0600`/size-cap guards.
* **`ACT-15` — Collapse launcher index paths and ground budgets/signing:** Prefer one immutable snapshot + `CMD_EVENTS_SUBSCRIBE` (`0x00CE`) topic over `0x00D7`/`0x00DA`/`0x00DB` (or paginate `0x00DA` `<= 48 KiB` + `256`-event ring + `SnapshotReset`), clarify warm IPC RTT vs. cold start, measure baseline `srx` CLI size, and specify CI signing secret custody + unsigned reproducible builds.
* **`ACT-16` — Gate `ADR-0009` desktop addendum and define Track B terms:** Gate behind passing `G0`/`G2`/`G14`, limit initial proof-point to 1 host OS with OS trigger plumbing in Track A, and define `G0`–`G16`, `Palette32`, `pn-shell`, `pn-seam`, `StranglerSeam`, `0G`, `bwasm`, `Dormant0Hz`, `SandboxTier 2`, `AirgapLocal`, `O(1) Cedar`, `Wallboard`, `IdLog`, and `quarantine tuples` inline or via links.
* **`ACT-17` — Lift FeatureRange weeds, remove unlinked `"Rejected by author:"`, and drop orphan claims:** Move Rust identifiers, bit offsets, flags, and syscalls out of lines 1..304; replace bare `"Rejected by author:"` prefixes with direct technical rationales; delete orphan `srx-site /llms.txt` claim.
* **`ACT-18` — Fix Verification Plan commands and wave boundaries:** Add `--features gpui-headless` for `srx-ui`, `--features proxy` for `srx-sandbox`, `cargo xtask track check`, concrete coverage tool/metric, concrete latency/rollback commands, and split mixed wave tags (`Wave 0/1`, `Wave 1/2`, `Wave 1/3`) into sequential exit-gated waves.
* **`ACT-19` — Complete ASD-STE100 Major fixes:** Register retained `TN`s in `.srx/ste-glossary.toml`, normalize `Safety Capsule`, break 4–7-word noun clusters, convert passive voice to active, and calibrate subjective adjectives (`verified`, `Broken`, `cleanly`, `heavy`, `compute-heavy`).
* **`ACT-20` — Reconcile excluded-crate counts via `srx-docgen`:** Use `<!-- srx:sync:start:... -->` markers in a standalone housekeeping PR rather than manual edits to `16` across `adr/0009-shulini.md`, `design/roadmap.md`, and `design/testing.md`.

### Nits (`ACT-21`–`ACT-24`)

* **`ACT-21` — Audit enum, hotkey status name, and `--safe-mode` scope:** Specify `AuditCategory` variants for `srx-audit.db`, rename non-fatal hotkey denial (`HotkeyStatus::AvailabilityHold` vs. exit code `75`), and clarify read-only `Open`/`Stage` behavior under `srx --safe-mode`.
* **`ACT-22` — Minor live-code cleanups:** Cover `shell.rs:695,714` `detect_host_probes()`, `crates/srx-ui/src/gpui/input.rs:568` test, canonical `VaultId::AppearanceWallboard` / `VaultId::Workspace`, and place nightly fuzz workload in a new module rather than 7,667-line `crates/srx-drive/src/workloads.rs`.
* **`ACT-23` — Link, header, and prose polish:** Fix Header References (`ADR-0025`, `business.md`, `gtm.md`, `specs/proto.md`; drop orphaned `Blood`/`Zed` or contextualize), remove duplicate Item 22 / Future Improvements dossier entry, replace abbreviations/Latinisms/arrows (`specs`, `auth`, `repo`, `distro`, `max`, `vs.`, `via`, `->`), fix `Zone-0` -> `Zone 0` and `Pre-filled` -> `Prefilled`.
* **`ACT-24` — Minor doc/protocol hygiene:** Classify `srx-flagship` and `srx-flagship-sys` in `design/testing.md` closed tier allowlist, clarify `0x00D5` reservation status, and drop `audit-citations` if zero academic citations remain.

---

## Traceability Matrix

| Consolidated Item | Priority | Raw Finding IDs |
| :--- | :--- | :--- |
| `ACT-01` | Blocker | `Z5-1`, `Z8-1` |
| `ACT-02` | Blocker | `Z5-2`, `IC5-1`, `D7-1`, `D7-12`, `Z8-2`, `CD9-5` |
| `ACT-03` | Blocker | `Z5-3`, `IC5-2`, `C6-6`, `D7-3`, `Z8-2`, `Z8-3`, `IR9-5`, `CD9-11` |
| `ACT-04` | Blocker | `D7-5`, `Z8-3`, `IR9-2`, `CD9-1` |
| `ACT-05` | Blocker | `C6-1`, `D7-6`, `Z8-3`, `IR9-11` |
| `ACT-06` | Blocker | `D7-4`, `IR9-10`, `CD9-8`, `D7-15` |
| `ACT-07` | Blocker | `D7-5`, `IR9-3`, `CD9-7` |
| `ACT-08` | Blocker | `Z5-3`, `Z5-6`, `D7-11`, `D7-12`, `Z8-2`, `Z8-5`, `IR9-5`, `IR9-6`, `IR9-7`, `IR9-8`, `CD9-2`, `CD9-4`, `CD9-6`, `CD9-10` |
| `ACT-09` | Blocker | `C6-2`, `D7-2`, `ST7-1`, `Z8-6` |
| `ACT-10` | Blocker | `C6-4`, `IR9-1`, `IR9-4`, `IR9-12`, `IR9-13`, `CD9-3`, `CD9-6`, `CD9-9` |
| `ACT-11` | Blocker | `ST7-3`, `SY7-1`, `SY7-2`, `SY9-1`, `SY9-2` |
| `ACT-12` | Major | `Z5-5`, `IC5-4`, `D7-8`, `Z8-4`, `IR9-9` |
| `ACT-13` | Major | `Z5-7`, `IC5-5`, `D7-12`, `Z8-5`, `IR9-12` |
| `ACT-14` | Major | `Z5-8`, `IC5-6`, `D7-10`, `Z8-4`, `IR9-13` |
| `ACT-15` | Major | `IC5-3`, `IC5-8`, `D7-11` |
| `ACT-16` | Major | `Z5-4`, `IC5-7`, `C6-3`, `C6-7`, `D7-9`, `Z8-4`, `Z8-6` |
| `ACT-17` | Major | `Z5-9`, `C6-5`, `D7-7`, `ST7-2`, `ST7-7`, `Z8-6` |
| `ACT-18` | Major | `C6-8`, `IR9-14`, `CD9-12`, `CD9-13`, `SY9-3`, `SY9-6` |
| `ACT-19` | Major | `ST7-5`, `SY7-3`, `SY7-4`, `SY7-5`, `SY7-6`, `SY9-4`, `SY9-5` |
| `ACT-20` | Major | `Z5-10`, `ST7-4`, `Z8-7` |
| `ACT-21` | Nit | `D7-13`, `D7-14`, `D7-15` |
| `ACT-22` | Nit | `CD9-10`, `CD9-14`, `CD9-15`, `CD9-16` |
| `ACT-23` | Nit | `C6-9`, `ST7-6`, `SY7-7`, `SY7-8`, `SY7-9`, `SY9-7` |
| `ACT-24` | Nit | `C6-9`, `IR9-15`, `IR9-16` |

---

## Re-Audit Convergence Note (1-Audit Cap)

Following the Stage 8 rewrite of `design/switchblade.md` into a focused `v0.1.0` Deep-Link Ingress and Fast Palette Summon RFC, a verification re-audit ran across `egm-design`, `egm-codebase-details`, and `egm-style`. All residual findings were applied directly to `design/switchblade.md`:

* **Cedar strict schema and fail-closed forbids:** Added `source: String` to `entity DeepLink`, added `InvokeDeepLink` to `inv-4-voice-only-mutation`, replaced the redundant `permit` with strict `forbid` rules (`!(resource.mode in ["open", "stage", "confirm"])`, `TerminalOsc8` allowed on `open` only), and re-exported `DeepLink` from `crates/srx-policy/src/lib.rs`.
* **`VER-SURF-27` and two-phase settlement:** Removed `Esc` cancellation (`Safety Capsule` is strictly `Esc`-immune with `Alt+A` minimize only), added `approval_id` + `60 s` TTL pending approval state in `srxd`, and routed `Allow` / `Deny` + `challenge_blake3` back through `CMD_APPROVAL_DECIDE` (`0x0051`).
* **Lane isolation, cold-start `"ui"` topic, and allowlist completeness:** Added dedicated `srxd::rpc_lanes::Lane::UiIngress` (`4` permits), specified `CMD_EVENTS_SUBSCRIBE` (`0x00CE`) topic `"ui"` with a single `15 s`-TTL cold-start buffer, defined `DeepLinkTarget`, `PaletteEntry`, and `#[serde(rename_all = "kebab-case")]` encoding, added `STRIDE: Repudiation`, completed the Target Files allowlist (`gpui_app.rs`, `gpui/palette.rs`, `gpui/capsule.rs`, `srx-ui/src/lib.rs`, `srx/src/client.rs`, `cmd_doctor`), fixed `cargo llvm-cov` flags, and removed remaining ASD-STE100 `-ing`, passive, and noun-cluster issues.
