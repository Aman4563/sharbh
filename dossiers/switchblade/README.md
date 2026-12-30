# Switchblade (`anomalyco/switchblade`)

* **Category:** Track 1 — Native Terminals, Launchers & Command Palettes
* **Source / Distribution:** [anomalyco/switchblade](https://github.com/anomalyco/switchblade) | [anoma.ly/switchblade](https://anoma.ly/switchblade/)
* **Access & License:** Open-source, **MIT**
* **Language / Stack:** Blood systems language with `3.8 MB` C and `1.7 MB` Objective-C host bindings; Metal (macOS), `wgpu`/Vulkan (Linux), and D3D12 (Windows); vendored zero-JIT pure-Blood WebAssembly interpreter (`bwasm 0.4.0`).
* **Sharbh Verdict:** **Supersede** (native pure-Rust Command Palette, daemon-verified deep-link ingress, and IPC summon inside `srx-proto`, `srx-policy`, `srxd`, `srx-ui`, and `srx` replace Switchblade without adopting Blood or native hotkey FFI)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anomalyco/switchblade` | SPDX `MIT` | release `v0.1.0` | stars `165` | pushed `2026-12-28` | verified `2026-12-29` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Launches the desktop app and processes `switchblade://` URI handoffs; full headless command reference is `Undisclosed`. |
| **TUI** | None | Ships no terminal user interface. |
| **Desktop GUI** | Native | Primary product surface on macOS (Metal), Linux (`wgpu`/Vulkan), and Windows (D3D12). |
| **IDE** | None | Runs as a standalone OS launcher outside editor workspaces. |
| **Web** | Docs Only | Publishes static docs, `llms.txt`, and `llms-full.txt`; ships no browser app runtime. |
| **Mobile** | None | No iOS or Android client ships in `v0.1.0`. |
| **Tablet** | None | No iPadOS or Android tablet layout ships in `v0.1.0`. |
| **TV** | None | No 10-foot wallboard display ships in `v0.1.0`. |

### Hidden Flags, Environment Variables, and Wrappers

* **Deterministic simulation replay:** `SB_SIM_REPLAY` replays shrinking simulation seeds for launcher state verification.
* **URI scheme modes:** `switchblade://` routes external links across four explicit modes: `open`, `run`, `stage`, and `deny`.
* **Sync scope table:** `overrides.tsv` classifies local-only values against synced launcher settings across machines.
* **Host security suite:** `host_sec_*_tests.m` verifies Objective-C macOS host boundaries and link-handling guards.
* **Agent-readable documentation:** [llms.txt](https://anoma.ly/switchblade/llms.txt) and [llms-full.txt](https://anoma.ly/switchblade/llms-full.txt) publish structured summaries for automated readers.

---

## Core Concepts and Technical Mechanisms

* **Blood core plus native host glue:** Application logic lives in the Blood systems language. Thin platform adapters use `3.8 MB` of C and `1.7 MB` of Objective-C host bindings.
* **Fast summon path:** Switchblade targets instant keyboard wake with a reported `51 us` summon p50 latency on native GPU backends.
* **Three-OS GPU rendering:** macOS renders through Metal. Linux renders through `wgpu`/Vulkan. Windows renders through D3D12.
* **Zero-JIT extension interpreter:** A vendored pure-Blood WebAssembly interpreter (`bwasm 0.4.0`) runs extensions without runtime JIT compilation or writable-executable memory pages.
* **Four-mode deep-link router:** The `switchblade://` handler splits external URIs into `open`, `run`, `stage`, and `deny`. `stage` prefills input without immediate execution. `run` executes a target action directly.
* **Explicit sync taxonomy:** `overrides.tsv` tracks which launcher preferences stay local to one host and which settings sync across machines.
* **Deterministic shrinking harness:** `SB_SIM_REPLAY` reproduces failing state sequences from minimized simulation traces.
* **Native security test harness:** `host_sec_*_tests.m` exercises platform host calls directly on macOS.
* **Structured agent docs:** Static `llms.txt` and `llms-full.txt` expose launcher architecture and API surface summaries without requiring browser rendering.
* **Small release packaging:** The `v0.1.0` macOS `arm64` build packs into an `8.9 MiB` (`9,371,454 B`) binary, a `7.9 MB` DMG, and a `12 MB` installed bundle.

```mermaid
flowchart LR
    Hotkey["Global Hotkey or URI"] --> Host["Native Host Glue (C and ObjC)"]
    Host --> Router["switchblade:// Router (open, run, stage, deny)"]
    Router --> Core["Blood Core (51 us p50 Summon Path)"]
    Core --> Gpu["GPU Renderer (Metal, wgpu-Vulkan, D3D12)"]
    Core --> Wasm["bwasm 0.4.0 (Zero-JIT Interpreter)"]
    Core --> Sync["overrides.tsv Sync Taxonomy"]
```

---

## Release Notes and Feature Evolution

* **`v0.1.0` (`2026-12-28`, `defaultBranchRef: dev`):** Initial public MIT release from Anomaly (`165` stars as of `2026-12-29`). Ships a `8.9 MiB` (`9,371,454 B`) macOS arm64 binary, a `7.9 MB` DMG installer, and a `12 MB` installed bundle. Includes Metal, `wgpu`/Vulkan, and D3D12 backends, `bwasm 0.4.0`, `switchblade://` four-mode dispatch, `overrides.tsv`, `SB_SIM_REPLAY`, and `host_sec_*_tests.m`.
* **Earlier releases:** No prior public tagged releases exist before `v0.1.0`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Global hotkey registration:** Binds a system-wide shortcut through native OS hotkey APIs. Default chord customization schema is `Undisclosed` outside the app UI and docs.
* **Sync override taxonomy (`overrides.tsv`):** Separates host-specific preferences from portable launcher configuration. Full file location across all three OSes is `Undisclosed`.
* **Protocol handler registration:** Registers `switchblade://` with the OS launcher service and routes links through `open`, `run`, `stage`, and `deny`.
* **Extension sandbox settings:** Runs extensions inside `bwasm 0.4.0` without JIT code generation. Fine-grained per-extension network or filesystem policy schema is `Undisclosed`.

---

## Developer Workflow Analysis

1. **Hotkey summon:** The developer presses the global OS shortcut. Native host code wakes the Blood core and paints the launcher (`51 us` p50 reported summon).
2. **Fuzzy command search:** The developer types a query string. The GPU renderer updates results locally across Metal, `wgpu`/Vulkan, or D3D12.
3. **Deep-link staging:** An external app opens a `switchblade://stage` URI. Switchblade prefills the query box so the developer reviews the input before submit.
4. **Extension execution:** The launcher runs a packaged extension inside `bwasm 0.4.0` without allocating JIT memory pages.
5. **Deterministic defect replay:** A contributor sets `SB_SIM_REPLAY` to replay a shrunk trace and isolate state-machine regressions.

---

## Empirical Metrics and Benchmarks

* **Repository stars:** `165` (`anomalyco/switchblade`, verified `2026-12-29`).
* **Release version and date:** `v0.1.0`, published `2026-12-28` (`defaultBranchRef: dev`).
* **Summon latency (reported):** `51 us` p50. Independent Sharbh CI verification is `Unmeasured`.
* **macOS arm64 binary size:** `8.9 MiB` (`9,371,454 B`).
* **macOS distribution size:** `7.9 MB` DMG; `12 MB` installed bundle.
* **Native host source footprint:** `3.8 MB` C plus `1.7 MB` Objective-C bindings.
* **Idle RSS vs. `srxd` and `srx-ui`:** `Unmeasured` inside Sharbh's CI harness.
* **Linux and Windows binary sizes:** `Unmeasured`.

---

## Security Posture, CVEs, and User Pain Points

* **Zero-JIT extension boundary:** `bwasm 0.4.0` avoids runtime JIT emission and reduces writable-executable attack surfaces for launcher extensions.
* **Host security test suite:** `host_sec_*_tests.m` verifies Objective-C macOS host integration logic directly.
* **Auto-execute URI risk (`switchblade://run`):** An external `run` verb creates a higher risk of unintended execution than read-only `open` or prefill-only `stage` modes.
* **Native FFI memory-safety surface:** `3.8 MB` of C and `1.7 MB` of Objective-C code expand the unsafe memory surface beyond pure safe systems code.
* **Global hotkey OS friction:** OS-level shortcut hooks trigger permission prompts on macOS and face compositor limits on Wayland.
* **CVEs and advisories:** Zero NVD CVEs disclosed for `anomalyco/switchblade` as of `2026-12-29`.

---

## Architectural Trade-offs and Limitations

1. **Early systems language risk:** Depending on Blood limits third-party crate reuse, contributor onboarding, and static analysis tooling compared with stable Rust.
2. **Large C and Objective-C binding layer:** `3.8 MB` of C and `1.7 MB` of Objective-C require manual memory audits and platform-specific tests.
3. **Desktop-only surface scope:** Switchblade ships no TUI, IDE extension, web runtime, mobile client, tablet layout, or TV wallboard.
4. **No formal policy engine:** `switchblade://` dispatch relies on hardcoded router modes instead of a formally verified `Cedar` policy model or hash-chained audit database.
5. **Direct `run` mode hazard:** Supporting silent execution from external URIs widens the blast radius of browser-to-desktop phishing links.
6. **Native hotkey coupling:** In-process hotkey registration requires platform FFI and degrades across Wayland compositors and restricted macOS sessions.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | Permissive `MIT` license; tiny `8.9 MiB` macOS arm64 binary (`7.9 MB` DMG, `12 MB` installed); `51 us` reported summon p50; zero-JIT `bwasm 0.4.0` interpreter; deterministic `SB_SIM_REPLAY` simulation; explicit `overrides.tsv` sync split; `host_sec_*_tests.m` security checks. |
| **Weaknesses** | Young `v0.1.0` codebase (`165` stars); depends on Blood plus `3.8 MB` C and `1.7 MB` ObjC host code; desktop-only with zero TUI, Web, Mobile, or TV parity; `switchblade://run` introduces auto-execute URI risk; undisclosed config schema paths. |
| **Opportunities** | Strong reference design for clean-room `open`/`stage`/`confirm`/`deny` deep-link hygiene, shrinking state-machine replay, and local-versus-synced preference classification across ADEs. |
| **Threats** | Wayland and macOS shortcut restrictions block universal hotkey UX; small Blood ecosystem increases maintainer bus factor; fast Rust and Electron launcher rivals compete for desktop habit share. |

### Strategic Takeaways

* **SO:** Adapt the `stage` prefill mode, `overrides.tsv` local-vs-synced split, and shrinking replay patterns inside pure-Rust Sharbh crates.
* **WO:** Eliminate `3.8 MB` C and `1.7 MB` ObjC host glue by building zero-FFI IPC summon (`srx palette`) and safe Rust state machines.
* **ST:** Close the `switchblade://run` attack vector with `srxd` server-side re-parse, strict `Cedar` `forbid` rules, and `VER-SURF-27` `Esc`-immune `Safety Capsule` dwells.
* **WT:** Avoid adopting Blood or global hotkey FFI; ship one multi-surface `Apache-2.0` Rust workspace across CLI, TUI, Desktop, Web, Mobile, and TV.

---

## Competitive Positioning and TCO

| Dimension | Switchblade (`anomalyco/switchblade`) | Raycast / Alfred | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Free `MIT` core | Proprietary freemium / paid sync tiers | Free `Apache-2.0` core; zero SaaS fee |
| **Idle Footprint** | `Unmeasured` (`8.9 MiB` arm64 binary) | `Unmeasured` (proprietary native/Electron mix) | `<50 MB` `srxd` daemon target |
| **Offline / Air-Gap** | Local-first launcher; `overrides.tsv` split | Cloud sync and store features vary | `AirgapLocal` default; zero silent egress |
| **Extensibility** | Zero-JIT `bwasm 0.4.0` extensions | Proprietary JS/script extensions | `plugin.toml`, `MCP`, `ACP`, `WASI 0.3` |
| **Governance / License** | `MIT` (Blood + C + ObjC) | Proprietary | `Apache-2.0` pure Rust (`#unsafe_code = forbid`) |

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Keyboard-First Engineer** | Open commands or prefill queries in microseconds from any app. | Wayland and macOS hotkey permissions break global shortcut reliability. | Habitual hotkey chords and launcher workflows. | Zero-FFI `srx palette` bound to native OS shortcuts with `< 5 ms` warm IPC. |
| **Security-Conscious Lead** | Accept external deep links without browser-to-host RCE. | `switchblade://run` permits direct execution; `3.8 MB` C + `1.7 MB` ObjC surface. | Custom URI scripts and launcher integrations. | `srxd` re-parse, `Open`/`Stage`/`Confirm`/`Deny`, `Cedar` policy, and `srx-audit.db`. |
| **Multi-Surface ADE User** | Keep one command palette and preference model across desktop, TUI, and CLI. | Switchblade targets Desktop GUI only with zero TUI, Web, or Mobile app. | Separate launcher config and `overrides.tsv` rules. | Unified `srx-ui`, `srx-tui`, `srx` CLI, and `VaultId` sync scopes. |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | External app impersonates trusted caller through `switchblade://`. | Four-mode URI router (`open`, `run`, `stage`, `deny`). | Caller origin proof is `Undisclosed` in public docs. |
| **Tampering** | Crafted URI injects shell flags or alters extension bytecode. | Zero-JIT `bwasm 0.4.0` interpreter; `host_sec_*_tests.m`. | `switchblade://run` and `3.8 MB` C/`1.7 MB` ObjC code widen tamper risk. |
| **Repudiation** | Disputed deep-link execution leaves no tamper-evident trail. | Deterministic replay (`SB_SIM_REPLAY`) aids bug reproduction only. | No hash-chained audit database documented in `v0.1.0`. |
| **Information Disclosure** | Host-local secrets sync through shared launcher config. | `overrides.tsv` separates local-only values from synced values. | Enforcement tests for accidental secret sync are `Undisclosed`. |
| **Denial of Service** | Repeated external URIs spam launcher windows or steal focus. | Single desktop launcher process. | Inter-arrival rate limits and burst backoff are `Undisclosed`. |
| **Elevation of Privilege** | Malicious link invokes `switchblade://run` or exploits host C/ObjC code. | Zero-JIT `bwasm 0.4.0` confines extensions. | Direct `run` URI verb lacks `Cedar` and two-phase approval receipts. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Unintended `switchblade://run` launch** | High | Medium | Host desktop command | Manual user notice | Remove handler or switch links to `stage`. |
| **Global hotkey conflict on Wayland/macOS** | Medium | High | Launcher wake path | Shortcut fails to fire | Rebind chord in OS settings. |
| **C/ObjC memory defect in host binding** | High | Low | Launcher process | Crash or `host_sec_*_tests.m` | Restart app and patch native adapter. |
| **Local override leaks across synced hosts** | Medium | Medium | Cross-machine config | Diff `overrides.tsv` | Move key back to local-only class. |
| **Extension trap inside `bwasm 0.4.0`** | Low | Medium | Single extension action | Interpreter trap error | Isolate failing extension and restart action. |
| **Blood toolchain break on OS update** | Medium | Medium | Release builds | CI build failure | Pin toolchain version and patch Blood compiler. |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Keyboard-first developers and Anomaly OpenCode users who want a small, fast, open-source desktop launcher. |
| **Positioning & Messaging** | Markets a `12 MB` installed, `51 us` summon launcher across macOS, Linux, and Windows under `MIT` with zero-JIT WASM extensions. |
| **Distribution & Acquisition Channels** | Direct download (`7.9 MB` macOS DMG), GitHub releases (`anomalyco/switchblade`, `165` stars), `anoma.ly/switchblade/`, and `llms.txt` docs. |
| **Pricing, Packaging & Monetization** | Free open-source `MIT` core in `v0.1.0`; commercial pricing or hosted sync plans are `Undisclosed`. |
| **Sales Motion & Adoption Loop** | Bottom-up solo install via DMG or repo release, followed by custom global hotkeys, `switchblade://` scripts, and `bwasm` extensions. |
| **Ecosystem, Partnerships & Moats** | Shares the Anomaly org brand with [OpenCode](../opencode/README.md) and showcases the Blood language plus zero-JIT `bwasm 0.4.0`. |
| **Retention, Expansion & Risks** | Muscle-memory shortcuts drive retention; Blood ecosystem maturity, C/ObjC host maintenance, and Wayland hotkey limits constrain expansion. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & trigger:** Reach developers who want fast command summon and safe deep links inside an ADE without installing a second launcher or granting keylogger permissions.
* **Migration & proof-of-value:** Ship `srx palette` (`< 5 ms` warm IPC), `srx open-link -- <uri>`, and `srxd` four-mode deep-link policy inside the frozen `44`-crate Track A workspace (`../../design/switchblade.md`).
* **Counter-messaging:** Credit Switchblade's `stage` prefill, shrinking replay, and sync-scope clarity, while Sharbh eliminates `switchblade://run`, unsafe C/ObjC host glue, and Blood lock-in under `Apache-2.0`.

---

## How Sharbh Surpasses or Uses This

### What Makes Switchblade Effective Today

* Tiny distribution (`8.9 MiB` / `9,371,454 B` macOS arm64 binary, `7.9 MB` DMG, `12 MB` installed) and fast reported summon (`51 us` p50).
* Clean separation of external links into `open`, `stage`, and `deny` alongside a zero-JIT `bwasm 0.4.0` interpreter.
* Explicit `overrides.tsv` sync-scope taxonomy and deterministic `SB_SIM_REPLAY` shrinking simulation tests.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Daemon-verified deep-link ingress (`srx-proto`, `srx-policy`, `srxd`, `srx-ui`):** Allocates `CapFlags::SUMMON_DISPATCH_V1 = 1 << 50` and opcodes `0x00F4..=0x00F6` on bounded `Lane::UiIngress`. `srxd` re-parses every raw URI under `TrustRank::UntrustedExternal`, enforces strict `Cedar` `forbid` rules for `InvokeDeepLink`, writes `AuditCategory::PolicyDecision` receipts, and replaces `run` with two-phase `Confirm` approvals (`CMD_APPROVAL_DECIDE`, `0x0051`).
* **Rate-limited, `Esc`-immune Safety Capsule (`VER-SURF-27`):** Separates the `500 ms` inter-arrival guard and burst backoff from the `500 ms` post-paint dwell lock. Restricts `Osc8LinkGuard` to read-only `Open` links.
* **Zero-FFI palette summon and flag-safe cold start (`srx` CLI):** Ships `srx palette [--query <text>] [--json]` (`< 5 ms` warm IPC target) and `srx open-link -- <raw-uri>` so OS shortcuts and protocol handlers work across all three OSes with zero `unsafe` hotkey FFI.
* **Clean-room `Apache-2.0` parity and broader scope:** Keeps core Sharbh code strictly `Apache-2.0` across all six surfaces (`CLI`, `TUI`, `Desktop GUI`, `Web`, `Mobile`, `TV`) with zero Track A to Track B coupling ([ADR-0009](../../adr/0009-shulini.md)). Folds `sync_scope` into [settings.md](../../design/settings.md), canonical `plugin_id` checks into [plugins.md](../../design/plugins.md), and headless `proptest` state-machine tests into [testing.md](../../design/testing.md). See [design/switchblade.md](../../design/switchblade.md).

### Structural Weaknesses Sharbh Refuses to Inherit

* Auto-execute `switchblade://run` URI verb (blocked under `P-03` human authority).
* `3.8 MB` C and `1.7 MB` Objective-C native host bindings inside the core runtime.
* In-process native global hotkey FFI (`RegisterEventHotKey`, `RegisterHotKey`, Wayland D-Bus) and key-capture permissions.
* Blood language toolchain lock-in and desktop-only product scope without `Cedar` policy or audit chains.

---

## Primary Sources

* [anomalyco/switchblade GitHub repository](https://github.com/anomalyco/switchblade) (`MIT`, `v0.1.0`, `2026-12-28`, `165` stars)
* [Anomaly Switchblade product site](https://anoma.ly/switchblade/)
* [Switchblade `llms.txt`](https://anoma.ly/switchblade/llms.txt)
* [Switchblade `llms-full.txt`](https://anoma.ly/switchblade/llms-full.txt)
* [Sharbh Deep-Link Ingress and Fast Palette Summon RFC](../../design/switchblade.md)

---

## Cross-References

* [OpenCode (`anomalyco/opencode`)](../opencode/README.md)
* [Sharbh Deep-Link Ingress and Fast Palette Summon RFC](../../design/switchblade.md)
* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Concept Brief](../../design/sharbh.md)
* [Dossier Catalog](../README.md)
