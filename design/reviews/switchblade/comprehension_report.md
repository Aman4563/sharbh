## Paraphrase of Feature Specification (Lines 1..304)

**What this proposes:** This design adopts select engineering patterns from Anomaly Switchblade (`v0.1.0`, `MIT`) across Sharbh's deep-link security, plugin/Wasm pipeline, UI testing, config sync, signed distribution, and excluded Track B launcher validation while keeping Track A frozen at `44` active pure-Rust crates with zero Track A -> Track B build or runtime dependencies. It allocates `CapFlags::LAUNCHER_DISPATCH_V1 = 1 << 32` and six `srx-proto` opcodes (`0x00D6..=0x00DB`), adds fast `srx palette` and `srx ask` IPC CLI commands plus standard OS Global Hotkeys (rejecting low-level key capture), and extends `DeepLinkGuard` to four fail-closed Link Action Modes (`open`, `stage`, `confirm` with a `500 ms` `SafetyCapsule` dwell and `Cedar` policy, and `deny`). It fixes a `plugin_id` `/` validation mismatch between `srx-mcp` and `srx-wasm`, replaces `NullHostDispatcher` with a capability-checked `WasmHostDispatcher` that tunnels plugin HTTP through `srx-proxy`, adds shell-free `[ext.commands]` (`Declarative Command` and `Confined Argv Command`) inside `plugin.toml` (`schema_version = 1`), and generalizes per-rule auth headers (`AuthHeaderSpec`) on `srx-proxy` `PinnedAllowRule` while keeping plaintext secrets out of Wasm memory. It further extracts a swappable UI host seam (`UiHostServices` / `BackendDriver`), adds a headless `TraceV1` 1-char-step shrinking simulation suite in `srx-kit` with GPUI `gpui-headless` replay, enforces stricter FFI `-Werror` and ABI layout checks, pairs `ADR-0025` encrypted two-vault config sync with explicit portable TOML dotfiles export/import, wires OS code-signing into `cargo xtask release`, hardens opt-in `ocpatch-v1` updates with whole-`.app`/Windows staged swaps plus `10 s` boot-gate binary and `VACUUM INTO` DB rollback, and adds an `ADR-0009` Decision 1 addendum authorizing excluded Track B (`Prangri` and `Shulni`) desktop peer launchers over `srxd` `SocketPlane::Client` IPC.

**How the existing system works, per this document:** Track A Sharbh is a frozen `44`-crate pure-Rust workspace containing `srx` (CLI), `srxd` (daemon), `srx-ui` (GPUI desktop app with `DesktopShell` and `DeepLinkGuard`), `srx-kit`, `srx-mcp`, `srx-wasm`, `srx-policy` (`Cedar`), `srx-sandbox` (`srx-proxy` and `ocpatch-v1` updater), `srx-kernel.db` (forward-only `KERNEL_SCHEMA_VERSION = 10`, `67` tables), and `srx-audit.db` (frozen `7` tables), while excluded Track B submodules (`Prangri` GUI toolkit and `Shulni` compiler) are currently restricted by `ADR-0009` to SBC and MCU workloads. Today, `DeepLinkGuard` hardcodes five `sharbh://v1/` and `srx://thread/` verbs; `srx-mcp` mandates `<ns>/<name>` plugin IDs while `srx-wasm` rejects `/` and hardcodes `NullHostDispatcher`; `srx-proxy` only injects `x-api-key` and `Authorization: Bearer`; `DesktopShell` calls concrete `DesktopDaemonClient` and `srx_sys::detect_host_probes_fast()` directly; `gpui_headless_e2e.rs` runs `proptest` only on UTF-16 helpers; `ocpatch-v1` lacks whole-`.app`/Windows staged swaps, boot-gate rollback, and DB snapshots; `CapFlags` bits `0..=31` are full; and excluded-crate counts drift across `Cargo.toml` (`16`), `testing.md` (`14`), `roadmap.md` (`12`), and `ADR-0009` (`11`).

## Paraphrase of Detailed Implementation Plan (Lines 305..359)

**What this proposes:** The implementation plan sequences changes across 22 file groups tagged `Wave 0` through `Wave 3`. Wave 0 updates `adr/0009-shulini.md`, reconciles excluded-crate counts to `16` in `design/roadmap.md` and `design/testing.md`, and introduces `srx_wit::validate_canonical_plugin_id`. Waves 0–2 wire canonical plugin IDs and `[ext.commands]` into `srx-mcp`, replace `NullHostDispatcher` in `srx-wasm`, add `CapFlags::LAUNCHER_DISPATCH_V1` and opcodes `0x00D6..=0x00DB` in `srx-proto`/`srxd`, add `Cedar` actions in `srx-policy`, add `AuthHeaderSpec` in `srx-sandbox`, extend `DeepLinkGuard` and fix `DropPasteGuard` `<...>` stripping in `srx-ui`, add CLI/doctor/safe-mode commands in `srx`, extract `UiHostServices`/`BackendDriver`, add `TraceV1` simulation and GPUI replay tests, harden C/Rust `-sys` FFI checks, and create four external Tier 1 test files. Wave 3 (`v0.2.0+`) hardens `ocpatch-v1` rollback (`srx update rollback`) and adds macOS/Windows code-signing plus `< 15 MB` stripped-binary gates in `srx-xtask`, while Track B peer launcher crates remain in external repos (`SharbhDev/prangri`, `SharbhDev/shulni`) and a Switchblade dossier is deferred. Verification requires workspace compilation and crate-wall checks, targeted crate tests (>= `80%` behavioral coverage), Clippy/Miri/FFI/doc/citation gates, and latency/rollback/size checks; future work defers `v0.4.0` `wasmtime` AOT promotion, a `sharbh:core@2.0.0` `http-egress` WIT interface, and the Switchblade dossier.

**How the existing system works, per this document:** The root `sharbh` workspace already contains all target Track A crates (`srx-wit`, `srx-mcp`, `srx-wasm`, `srx-proto`, `srx-policy`, `srx-sandbox`, `srx-ui`, `srxd`, `srx`, `srx-kit`, `srx-drive`, `srx-pqc-sys`, `srx-mobile`, `srx-xtask`), specification docs, and `cargo xtask` checks (`gui wall`, `validate`, `docs check`, `research audit-citations`). Most items edit existing files, creating only a handful of new source and integration test files (`palette.rs`, `sim.rs`, `trace_sim.rs`, and four external test suites) while keeping all Track B crates outside the root repository.

---

## Comprehension Findings (`egm-comprehension`, Stage 6)

### C6-1 [Blocker] — Contradictory Deep-Link Contract and Missing Cold-Start Handoff
* **Scope:** `Glossary` (`Link Action Mode`), `The Problem` (#1), `CUJ 1`, `Technical Plan §1–§2`, `Detailed Implementation Plan` (#9, #10)
* **Rationale:**
  * The Glossary and `CUJ 1` describe `open`/`stage`/`confirm`/`deny` as `srx://` ingress verbs, whereas Problem #1 lists five existing verbs (`sharbh://v1/{open-workspace,open-session,review-diff,show-plan}` and `srx://thread/<id>?relay=<url>`) and Section 2 says to *classify* every link into a `LinkActionMode`. The concrete URI grammar and mapping of existing verbs are absent.
  * Problem #1 cites missing "cold-start OS handoff for external triggers", yet neither the Technical Plan nor Items 1–22 design OS URL-scheme registration or cold-start handoff. Also, the flowchart routes `Open`/`Stage` inside `srx-ui`, whereas §1 forwards `LinkActionMode` to `srxd` (`0x00D8`).
  * `Zone-0`, `SafetyCapsule`, and `Esc`-immunity are undefined (unclear whether `Esc` is ignored during `500 ms` dwell, permanently, or acts as `Deny`).

### C6-2 [Blocker] — `SRX_GUI_BACKEND=gpui` Rollback Contradiction for External Track B Peer Launcher
* **Scope:** `Goals` (`G-8`), `CUJ 5`, `Technical Plan §6`, `NFRs`, `Detailed Implementation Plan` (#1–#22)
* **Rationale:** The document specifies one-restart rollback via `SRX_GUI_BACKEND=gpui` in four places while prohibiting any Track A -> Track B runtime dependency and defining Track B as an external peer client over `srxd` IPC. No section explains which process reads `SRX_GUI_BACKEND`, how rollback works without a Track A -> Track B edge, or which implementation item implements it.

### C6-3 [Major] — Undefined Track B Gate IDs and Architecture Names
* **Scope:** `Document Scope Split`, `The Problem` (#5), `Goals` (`G-5`, `G-8`), `CUJ 5`, `Technical Plan §4 & §6`, `Alternative B`, `Detailed Implementation Plan` (#1, #22)
* **Rationale:** Seven gate IDs (`G0`, `G2`, `G4`, `G6`, `G9`, `G14`, `G16`) and four Track B component names (`Palette32`, `pn-shell`, `pn-seam`, `StranglerSeam`) are used without inline definitions or anchor links (only `G4` lists inline metrics).

### C6-4 [Major] — Undefined `srx ask` Command and `SocketPlane::Client` Lanes
* **Scope:** `Goals` (`G-4`), `Technical Plan §1`, `Alternative A`, `NFRs`, `Detailed Implementation Plan` (#6, #12)
* **Rationale:** `srx ask` appears five times without defining its behavior, arguments, output format, difference from `srx palette`, or opcode. Section 1 assigns `Lane 0 or 1`, `Lane 1`, `Lane 2`, and `Push` without explaining lane meanings or why `0x00D8` uses either Lane 0 or Lane 1.

### C6-5 [Major] — Scope Mismatches: Orphan `srx-site /llms.txt` and Unmotivated `DropPasteGuard` Edit
* **Scope:** `Overview` and `Detailed Implementation Plan` (#9)
* **Rationale:** `Overview` claims this design extends `srx-site` `/llms.txt`, yet neither appears again anywhere in the document. Conversely, Item 9 fixes `DropPasteGuard` plain-text `<...>` stripping with zero mention or motivation in lines 1..304.

### C6-6 [Major] — Updater CLI Name Drift and Missing Boot-Gate Watchdog Process
* **Scope:** `CUJ 4`, `Technical Plan` (Mermaid & §5), `NFRs`, `Detailed Implementation Plan` (#12, #18)
* **Rationale:** `CUJ 4` invokes `srx self-update`, while NFRs and Item 18 invoke `srx update rollback`, and Item 12 lists neither. The design also omits which process survives macOS whole-`.app` or Windows `.new`/`.old` swap to supervise the `10 s` boot gate and trigger rollback on immediate crash.

### C6-7 [Major] — Undefined Internal Terms, Unlinked IDs, and Unenumerated Anti-Spoof Headers
* **Scope:** `Glossary`, `Goals`, `Non-Goals`, `CUJs`, `Technical Plan §1–§6`, `Alternatives Considered`
* **Rationale:** `0G`, `bwasm`, `Dormant0Hz`, `AvailabilityHold` (and exit path), `SafetyCapsule subset renewal`, `UiSlotTree`, `SandboxTier 2`, `Tier-3 Cedar`, `EgressTier`, `AirgapLocal`, `O(1) Cedar rules`, `Wallboard`, `IdLog`, `BestEffort acknowledgments`, and `quarantine tuples` lack inline definitions. `ADR-0025`, `K-INV-12`, `INV-SURF-02`, and `P-03` lack direct links. The `anti-spoof` header denylist is not enumerated.

### C6-8 [Major] — Undefined Wave Boundaries and Release Mapping
* **Scope:** `Technical Plan §3`, `Detailed Implementation Plan` (#1–#21)
* **Rationale:** Mixed tags (`Wave 0/1`, `Wave 1/2`, `Wave 1/3`) never define wave exit criteria, dependency ordering, or which waves ship in `v0.1.0` versus `v0.2.0+`.

### C6-9 [Nit] — Minor Self-Containment and Phrasing Gaps
* **Scope:** `Header References`, `Glossary`, `Goals` (`G-2`), `Non-Goals` (`NG-4`), `Technical Plan §4`, `Alternative B`, `Verification Plan`, `Additional Resources`
* **Rationale:** Unexplained acronyms/jargon (`TN`, `ADE`, `CiTier 1`/`2`, `[T1:SIM]`, `seven-lens Goldfish brainstorm brief`, `EGM`, `Stage-1 ISO C11 toolchains`, `fifth manifest file`); uncontextualized `Blood Dossier` link; ambiguous `1-char-step` phrasing; and `cargo xtask research audit-citations` listed in Verification Plan despite zero academic citations in the doc.
