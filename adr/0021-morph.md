# ADR-0021: Adaptive Fidelity and Morphing UI Architecture

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-24`
* **Amends:** [ADR-0001](./0001-ui.md)
* **Scope:** Canonical `F0`–`F5` adaptive fidelity profiles (`FF-213`–`FF-216`), uncapped display-native VRR pacing, dual `UiCore` and `UiEffects` resource leases, Three-Zone Optical Render Graph, `INV-SURF-02` `[surface]` lockdown, desktop/TUI/web Morph Sliders, and Stage-2 `Prangri` reuse.

## Context

Sharbh runs on constrained SSH terminals, embedded boards, integrated-GPU laptops, and high-refresh desktop monitors above `120 Hz`. A single fixed visual budget either slows down low-resource devices or wastes available headroom on high-refresh systems.

At the same time, visual effects must never lower security contrast, starve active LLM inference leases, or allow untrusted repository configs to change global presentation rules. This record proposes a deterministic, pure-data policy layer inside Track A (`srx-kit::morph`) that scales fidelity safely and prepares clean reuse by `Tantrh/prangri` in Stage 2.

## Decision

1. **Pure-data `F0`–`F4` taxonomy (`FF-213`):** Keep canonical fidelity policy in `crates/srx-kit/src/morph.rs` with integer basis-point arithmetic (`u16`), zero `#[repr(C)]`, zero GPU crate dependencies, and zero ADE-domain imports. Re-export `srx_proto::FidelityProfile` (`Terminal`, `Embedded`, `Flat`, `Balanced`, `Full`) alongside `TierRange`, `BackdropMode`, `ProbeHealth`, `HostCapabilitySnapshot`, `MorphSliderState`, `EffectIntent`, and `MorphPolicyEngine`. `MorphPolicyEngine` (`56fb7b39`) uses an allocation-free `64 B` `32`-bin `TumblingHistogram`, fixed `[u64; 4]` backoff timestamps, and an inline `10`-entry transition ring.
2. **Uncapped display-native VRR pacing (`FF-214`):** Replace fixed `120 Hz` pacing ceilings with `PacingTier::InteractiveNative { refresh_mhz }`, defaulting `0 mHz` to `60_000 mHz`. Pace macOS frames through `CADisplayLink` `CAFrameRateRange` and pause at `Dormant0Hz` when idle. Keep `AccessKit` streaming throttled to `10–15 Hz` with immediate flush on focus and typing.
3. **Dual UI resource leases and push IPC (`FF-215`):** Split UI resource leases into `UiCore` (`Interactive = 3`) and preemptible `UiEffects` (`Batch = 1`, exempt from `30 s` batch promotion, with `single_gpu_cap = 0`). Negotiate `CapFlags::MORPH_FIDELITY_V1` (`1 << 23`) during daemon handshake. Stream advisory pressure updates over `CMD_UI_PRESSURE_SUBSCRIBE` (`0x0329`) and `CMD_UI_PRESSURE_PUSH` (`0x032A`) with local-probe fallback when offline.
4. **Three-Zone Optical Render Graph and `INV-SURF-02` (`FF-216`):** Draw Zone 0 safety overlays (`SafetyCapsule`, approval beacons, `UndoToast`) last with opaque foregrounds (`alpha == 255`), zero blur, and zero shader readback. Compute Zone-1 scrim floors in linear-light sRGB (`>= 0.92` snaps to `1.0`). Latch `BackdropMode::{Auto, Vibrancy, Opaque}` at window creation only. Reject repository `.srx/config.toml` `[surface]` and `[ui]` overrides with `ConfigWeakenDenied`.
5. **User controls and persistence across surfaces:** Expose stepped Morph Sliders (`Auto`, `F0`–`F5`) in desktop `srx-ui` (`OverlayKind::MorphPopover`, `Cmd+K`, and `Settings`), `srx-tui`, `srx` CLI flags (`--fidelity-profile`, `--backdrop-mode`), Apple `SrxMobileUI`, Android Compose, and the `sharbh.dev`, `shulni.dev`, `prangri.dev`, and `mandrh.dev` Layer A FX popovers. Every surface defaults to `Auto`. Public websites persist `morph`, `theme`, `density`, and `cvd` in `localStorage` via a tiny SRI-pinned `assets/prefs.js` helper (`<= 1,024 B` gzip, `script-src 'self'`, zero network or cookies). App surfaces persist via server-side session plus shared `~/.config/sharbh/config.toml` (`srx-web`, `srx-ui`, `srx-tui`, `srx`) or native `UserDefaults`/`SharedPreferences` plus `SrxMobileBridge` (`app/apple`, `app/android`).
   * **GPUI desktop and kiosk parity:** All `srx-ui` GPUI workbench panes, overlays (`palette`, `settings`, `morph` popover), and TV kiosk tiles scale corner radii across `F0`–`F4`. Zone-0 `cedar_capsule` and `tv_capsule` surfaces stay opaque.
   * **Terminal border parity:** `srx-tui` scales pane and outliner border glyphs between `Plain` (`F0`–`F2`) and `Rounded` (`F3`–`F4`). ASCII `NoColor` mode clamps borders to `Plain`.
   * **Apple SwiftUI parity:** `SrxMorphSurfaceModifier` applies corner radius, border stroke, and shadow on `TerminalScreen`, `DiffScreen`, and the Settings preview card. `TvWallboardView` shows a read-only `FX` badge.
   * **Live `srxd` web parity:** `srx-web` renders a zero-JS CSS active tier readout, tier captions, dashed `F0` wireframe, and specular `F4` glass across cards and the 7-tool CSS drawer (`.ws-kbd-pop`). Zone-0 badges stay solid and unblurred.
   * **Android Compose parity:** `app/android` defines `SrxMorphPolicy` in `Morph.kt`, reads refresh rate, battery saver, thermal status, and reduce-motion in `MainActivity.kt`, adds a Settings slider, and locks TV wallboards read-only.
6. **Phase-B foundations (`0x032B`):** `srx-proto` defines `CMD_UI_EFFECTS_YIELD` (`0x032B`), `UiEffectsYieldRequest`, and `UiEffectsYieldAck`. `srxd` validates `Client` or `Admin` planes and records monotonic `seq` acknowledgements. `srx-ui` wires `report_ui_effects_yield`, non-blocking GPUI critical pressure reclaim, and `MorphPopover` Phase-B diagnostics. `srx doctor --json` emits all seven `ProbeHealthMap` signals without GPU initialization.
7. **Stage-2 `Prangri` boundary:** Keep zero Cargo dependency on `./prangri/` per [ADR-0009](./0009-shulini.md). `Prangri` `ADR-0009` (`fe7f419`) ported `18`-vector parity, `PacingMode::InteractiveNative`, `UiIntent::SetMorphLevel`, and `#[repr(C)]` pods. `Tantrh/prangri` [`ADR-0011`](https://github.com/Tantrh/prangri/blob/main/adr/0011-adaptive-fidelity-unification.md) (`PN-F-037`, `c0d0b465`) owns allocation-free `TumblingHistogram`, `28` vectors, `SealedSafety`, and the `22`-theme APCA scrim LUT. It also owns `FidelityControlWidget`, `G17`/`G18`, Wave 3 `.sn` parity, and `pn-site` proofs. `srx-kit::morph` aligns with zero-`VecDeque` `TumblingHistogram` and the `28`-vector fixture.

## Amendment (`2026-12-26`): Six-Tier Pure-Visual Redistribution (`F0`–`F5`)

This amendment records the Stage 0 contract that expands `FidelityProfile` from five tiers (`F0`–`F4`) to six pure-visual tiers (`F0`–`F5`) while `VERSION` stays `0.0.1`:

1. **Pure-visual ladder:** Replace host-binary labels inside `FidelityProfile` with `Plain` (`0`), `Solid` (`1`), `Flat` (`2`), `Balanced` (`3`), `Layered` (`4`), and `Optical` (`5`). `SurfaceKind` owns binary selection. `Flat` (`2`) and `Balanced` (`3`) keep their current discriminants.
2. **Exact detents and bounds:** Space default slider values across `0`, `20`, `40`, `60`, `80`, and `100` (`2_000 bps` per step). Split `SurfaceFidelityBounds` into `renderable` and `auto_range`. Keep `UserGlobal` `preferred_profile` editable across `0..=5` on every surface.
3. **Phase-A and Phase-B split:** Bind verified native OS vibrancy to `F4` (`Layered`). Bind closed multi-pass shaders (`DualKawaseModalBlurQuarterRes`, `APCA Lc >= 75`, 1-strike breaker) and tearing VRR (`>= 120 Hz`) to `F5` (`Optical`).
4. **Orthogonal `DisplayColorSpace`:** Decouple `Srgb`, `DisplayP3`, and `HdrEdr` from RAM and VRAM tiers. This lets `16 GiB` Display-P3 laptops keep wide-gamut colors.
5. **Memory, refresh, and Zone-0 guards:** Latch HDR swapchain format at window creation. Use baked zero-FBO specular LUTs plus transient purgeable `F5` modal blur targets. Purge those targets on `Dormant0Hz` entry to free VRAM for local LLMs. Keep root swapchains opaque above `144 Hz` with scissor-clipped modal blur. Read VRAM headroom from `srxd` `ResourceLeaseBroker`. Forbid `D3cold`-waking GPU probes. Enforce APCA `Lc >= 75` without CPU readback. Render Zone 0 in a final `BlendState::Opaque` pass without backdrop texture bindings.
6. **Two-row popover (website):** Put the `Auto` toggle and live provenance caption on Row 1. Put the symmetrical six-cell `F0`–`F5` rail on Row 2 (`>= 44 px` touch targets). Use progressive disclosure on compact hosts. Hoist radio inputs to `<body>` and persist selection via SRI-pinned `assets/prefs.js` (`<= 1,024 B` gzip, `script-src 'self'`).
7. **Provenance and rollout:** Extend `srx doctor --json` and `SrxCapRing` with `effective_profile`, `clamp_reason`, `shader_pass`, `shader_breaker_tripped`, and `offscreen_targets_allocated`. Stages 0–5 are complete across `Tantrh/sharbh`, `Tantrh/prangri` (`aa9dd9d`, pinned at `abf1250`), and `Tantrh/shulni` (`1e25630`). `srx-xtask` enforces non-Cargo byte parity across the `20` YAML and `30` curated vector fixtures.

## Phase-B and Phase-0 Evidence (`2026-12-27`)

Pure-Rust Phase-B `F5 Optical` pipeline code and local macOS verification baselines are now on `main`:

* **Software pipeline (`prangri` `d5b67345`, `dccf3df3`; `sharbh` `b45b98e5`, `320f94f6`):** Both repositories implement static WGSL audits (`<= 4 KiB`), two-level quarter-res Dual Kawase blur, and `16 MiB` scratch caps. They enforce `SealedSafety` and Zone-0 exclusion, one-strike `ShaderFaultBreaker` fallback, and `Dormant0Hz` buffer purge. `pn-shell` verifies these invariants in `G18-optical-safety`. `srx-ui` exposes a GPUI toggle and wires `VER-SURF-76`.
* **`wasm32-unknown-unknown` target checks:** `cargo check --target wasm32-unknown-unknown` passes on `pn-core`, `pn-render`, `pn-web`, `pn-widgets`, `srx-kit`, and `srx-web`.
* **macOS `aarch64` headless benchmark (`120` frames per tier):** `cargo xtask morph bench --frames 120 --json` reports `p50 = 6 us`, `p95 = 6–10 us`, `p99 = 6–19 us`, RSS `4.0–4.1 MiB`, and `0` WebViews.
* **Four-site Vyuha web parity (`sharbh.dev` `2cce570b`, `prangri.dev` `3c0f0936`, `shulni.dev` `6186f1b5`, `mandrh.dev` `4eab257e` pinned at `39e9cbc0`):** All four portals ship unified `FX` and `Density` popovers, SRI-pinned `assets/prefs.js`, and full-width `/showcase/` graphs with opaque `.zone-0-demo`. Live browser tests verified `44 px` mobile targets at `390×844`.
* **macOS Apple M2 Max Metal benchmark (`120` frames per tier, `vendor/gpui_platform_apple` `22/22` passed):** `cargo xtask morph bench --native` measured `gpui-metal` at `120 Hz` ProMotion (`scale_factor = 2.0`, `32 GiB` unified RAM). Live `srx-sys` probes cleared `unverified_compositor`: `layered` (`F4`) and `optical` (`F5`) engaged with `blur_enabled = true` (`clamp_reason = null` for `optical`). The `1920×1080` request clamped to the display width (`3456×2160` and `3020×2160` backing pixels).

| Tier | Backing Pixels | Background | `p50` (`us`) | `p95` (`us`) | `p99` (`us`) | RSS (`MiB`) | Delta vs `balanced` |
| :--- | :--- | :--- | :---: | :---: | :---: | :---: | :---: |
| `flat` | `2560×1440` | `opaque` | `8333` | `8394` | `19451` | `81.0` | `+3.1 MiB` |
| `balanced` | `2560×1440` | `opaque` | `8333` | `14487` | `18982` | `77.9` | `0.0 MiB` |
| `layered` (`F4`) | `2560×1440` | `blurred` | `8334` | `32085` | `34841` | `79.7` | `+1.9 MiB` |
| `optical` (`F5`) | `2560×1440` | `blurred` | `8333` | `16094` | `16945` | `77.7` | `-0.2 MiB` |
| `flat` | `3456×2160` | `opaque` | `8332` | `8787` | `28760` | `79.0` | `+6.3 MiB` |
| `balanced` | `3020×2160` | `opaque` | `8333` | `8487` | `16113` | `72.8` | `0.0 MiB` |
| `layered` (`F4`) | `3020×2160` | `blurred` | `8332` | `13541` | `20846` | `73.5` | `+0.8 MiB` |
| `optical` (`F5`) | `3020×2160` | `blurred` | `8334` | `13368` | `22088` | `79.5` | `+6.7 MiB` |

* **Three-OS CI headless benchmark (`morph-bench.yml`, run `52131557241`, `60` frames per tier, `webviews = 0`):** All three GitHub Actions runners passed with commit `c46a20f30`. Each runner passed `srx-sys` hardware probe unit tests and uploaded JSON benchmark artifacts.

| Runner | Duration | `effective_profile` (`clamp_reason`) | `p50` (`us`) | `p95` (`us`) | `p99` (`us`) | RSS (`MiB`) | `vram_budget_bytes` |
| :--- | :---: | :--- | :---: | :---: | :---: | :---: | :---: |
| `ubuntu-latest` | `1m56s` | `flat` (`remote_session`) | `3` | `3` | `3` | `6.1–6.2` | `null` |
| `windows-latest` | `6m58s` | `balanced` (`reduced_motion`) | `42–44` | `45–49` | `56–72` | `5.6–6.1` | `null` |
| `macos-latest` | `6m38s` | `balanced` (`reduced_motion`) | `6–20` | `9–22` | `10–41` | `3.8` | `5010795178` (`4.67 GiB`) |

* **Non-`D3cold` pure-Rust VRAM probes (`srx-sys`, `srx-ui`, `srx doctor --json`):** Linux reads DRM `device/mem_info_vram_total` and `device/mem_info_vram_used`. macOS computes Apple Silicon unified memory budget from `iogpu.wired_limit_mb` and `hw.memsize` (`25769803776` bytes on local `32 GiB` M2 Max; `5010795178` bytes on CI `7.0 GiB` runner). Windows reads `HardwareInformation.qwMemorySize` or `HardwareInformation.MemorySize` from the display-class registry key. Cloud runners without dedicated physical VRAM report `null`.
* **Live `VRAM_PRESSURE` clamp (`5f9837479`, `5843a65`):** `srx-sys` runs subprocess-free `detect_host_vram_fast()` and `srxd` forwards optional VRAM fields in `UiPressurePush`. `srx-kit::morph` and `Tantrh/prangri` `pn-core` cap elevated pressure (`<= 1 GiB` free or `>= 80%` used) to `<= F3`. Critical pressure (`<= 512 MiB` free or `>= 90%` used) caps to `<= F1`.
* **Unified four-site `#morph-popover` (`50b640481`, `6ea6461f8`, `b39a1b89a`, `ca2f08a1f`):** All four Vyuha portals combine `FX` and `Spacing` inside `#morph-popover` with zero standalone `.density-trigger`. Mobile headers expose `44 px` touch targets on `sharbh.dev`, `prangri.dev`, `shulni.dev`, and `mandrh.dev`.
* **Status:** `Status` stays `Proposed` until physical Linux Vulkan and Windows DX11 `1440p`/`4K` native RSS and VRAM deltas finish. Windows 11 `Mica` latency at `144 Hz` versus `240 Hz` also stays open.

## Consequences

* **Positive:** Low-resource systems stay responsive with zero effect overhead. High-refresh systems scale smoothly above `120 Hz` without hard ceilings. Safety chrome remains opaque and legible across all 22 themes.
* **Trade-off:** Unprobed OS APIs report `ProbeHealth::Unsupported` and fail closed to `<= Balanced`. `BackdropMode` changes take effect on the next window creation instead of flipping mid-session.
* **Deferred:** Runtime GPU execution of `DualKawaseModalBlurQuarterRes`, OS tearing swapchains (`DXGI` and Wayland), and physical multi-OS benchmarks wait for Phase-0 hardware measurements.

## Alternatives Rejected

* **Fixed `60 Hz` or `120 Hz` cap:** Rejected because gaming and workstation monitors run at `144 Hz` to `540 Hz`.
* **Runtime `wgpu` probing in `srx-sys` or `srxd`:** Rejected because it violates `K-INV-15` compile-time isolation and adds GPU driver failure risk.
* **Mid-session `setOpaque()` backdrop toggling:** Rejected because dynamic window-opacity switches break Direct-to-Display fast paths and cause frame glitches.
* **Third-party or inline website scripts:** Rejected because standard site routes enforce `script-src 'self'` with only the SRI-pinned `assets/prefs.js` helper (`<= 1,024 B` gzip).
* **Repository-level shader or fidelity overrides:** Rejected because untrusted repositories must not weaken `INV-SURF-02` safety contrast or power posture.

## Exit Trigger

Promote this record from `Proposed` to `Accepted` and update `P-07`, `P-12`, `P-13`, and `P-14` only after Phase-0 measurements finish on macOS Metal, Linux Vulkan, and Windows DX11:

* `VER-SURF-72` through `VER-SURF-77`, `wasm32-unknown-unknown` target checks, 3-OS `cargo xtask morph bench` with bounded timeouts and Linux/macOS/Windows RSS probes, and headless GPUI tests run in CI.
* `VER-SURF-76` runs `morph_tokens_scale_radii_and_preserve_opaque_safety_floors` under `srx-ui --features gpui-headless`.
* Stock-`gpui` `Balanced` versus `Full` RSS and VRAM deltas measured on macOS Metal, Linux Vulkan, and Windows DX11 hardware at `1440p` and `4K`.
* Windows 11 `Mica` frame latency measured at `144 Hz` versus `240 Hz`.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `adopt` | [editor](../research/editor.md) | Response-time thresholds ground sub-10 ms interaction budgets and pacing tiers. |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `baseline` | [editor](../research/editor.md) | Loop-Blinn curve rendering supports crisp GPU glyphs and vector chrome. |
| [`10.1145/344949.344959`](https://doi.org/10.1145/344949.344959) | `counterpoint` | [editor](../research/editor.md) | UI toolkit survey grounds domain-free `srx-kit::morph` and staged shaders. |
| [`10.1109/TVCG.2009.113`](https://doi.org/10.1109/TVCG.2009.113) | `adopt` | [editor](../research/editor.md) | Machado CVD simulation validates contrast margins across scrim-locked themes. |
| [`10.1518/001872097778543886`](https://doi.org/10.1518/001872097778543886) | `threat` | [agents](../research/agents.md) | Automation complacency justifies static, opaque Zone 0 `SafetyCapsule` gates. |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Microkernel minimality justifies keeping `srxd` small and `UiEffects` preemptible. |

## Cross-References

* [ADR Index](./README.md)
* [ADR-0001: GPU UI Framework](./0001-ui.md)
* [ADR-0009: Two-Track Architecture](./0009-shulini.md)
* [ADR-0013: Procedural 3D Developer Arcade](./0013-arcade.md)
* [Adaptive Fidelity Design](../design/morph.md)
* [Prangri ADR-0011: Adaptive Fidelity Unification](https://github.com/Tantrh/prangri/blob/main/adr/0011-adaptive-fidelity-unification.md)
* [Prangri Morph Specification](https://github.com/Tantrh/prangri/blob/main/specs/morph.md)
* [Surfaces Specification](../specs/surfaces.md)
* [Kernel Specification](../specs/kernel.md)
* [Feature Freeze Ledger](../features/freeze.md)
