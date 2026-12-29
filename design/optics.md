# Flagship Cinema Optics Overhaul (TRON: Legacy and TRON: Ares)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-29
* **Version:** `0.0.1`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9
* **Amends:** [Flagship Arcade](./flagship.md) (optical pipeline, GLSL byte cap, SLOC cap, and non-goal on floor reflections)
* **References:** [Flagship Arcade](./flagship.md) | [Arcade Design](./arcade.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This brainstorm brief evaluates a visual architecture overhaul for the shared pure-Rust WebGL2 flagship game engine (`tools/srx-flagship/src/core/`). The goal moves the arcade aesthetic from 1982 TRON vector lines to modern TRON: Legacy (2010) and TRON: Ares (2025) cinema optics.

The overhaul spans all three standalone Trinity repositories: `Tantrh/sharbh` (`tools/srx-flagship`), `Tantrh/shulni` (`crates/sn-flagship`), and `Tantrh/prangri` (`crates/pn-flagship`). Note one live baseline gap discovered during audit: `sharbh` and `shulni` `origin/main` already contain **28 genres** (`GAME_ID_METRO = 1` through `GAME_ID_JOUST = 28`), whereas `prangri` `origin/main` contains **27 genres** (`1..=27`, missing `joust`).

The brief keeps zero external Cargo crates, zero binary media, pure-Rust WebGL2, `wasm_gzip <= 512,000 B` (500 KB decimal), `boot_gzip <= 12,288 B` (12 KiB), `<= 40` total draw calls per frame, and `p90 <= 16.6 ms`. It tests raising `FLAGSHIP_GLSL_MAX_BYTES` (`24,576 B -> 49,152 B`) and `FLAGSHIP_MAX_SLOC` (`28,000 -> 36,000`). It targets six showcase genres first: `cycle` (Light-Cycles), `drift` (vector racer), `metro` (rail runner), `vortex` (tube shooter), `cross` (lane hopper), and `vanguard` (`GAME_ID_STAR`, rail flight shooter).

Note on live status: PBR v13 (`2f6f6eaad` on `sharbh`, `e8c645b0` on `shulni`, `91dc6caa` on `prangri`) is pushed to `origin/main`, but Cloudflare Pages has not deployed it yet due to concurrent `website.yml` cancellations.

### Key Terms

| Term | Definition |
| :--- | :--- |
| **Wet Obsidian Floor** | Dark volcanic-glass ground plane (`L <= 0.18`) with puddle roughness variation, procedural ripples, and Fresnel reflection response. |
| **Under-Floor Mirror** | Zero-FBO reflection technique that draws major hero and wall buckets flipped across `y = 0` beneath a translucent wet floor. |
| **Light Deposit Field** | Tiny `128x128` top-down camera-centered HDR FBO that accumulates additive ribbon emissions for `O(1)` floor bounce lighting. |
| **Refractive Glass Wall** | Translucent light-wall routed through Pass 3 (`VS_GEM`/`FS_GEM`) with bounded UV refraction and internal circuit scanlines. |
| **WorldOptics** | Declarative struct returned by `WorldPack::optics(self, cvd_safe)` so Trinity palettes stay outside `src/core/`. |
| **RenderProfile** | Per-genre optical preset (`ArenaMirror`, `CrystalBoard`, `GridArcade`) that gates reflections, rain, and streaks. |
| **Thermal Quality Ladder** | Four-rung hysteresis controller (`Ultra`, `High`, `Mobile Default`, `Thermal Safe`) that sheds GPU passes under sustained load. |
| **Linear Pre-Scale Fallback** | Non-float `RGBA8` HDR strategy that stores `rgb * 0.25` so hardware blending and linear filtering stay valid. |
| **ABI v2** | Proposed command-buffer protocol with TLV length-prefixed opcodes, count-prefixed shader upload, and shared payload constants. |
| **Trinity Parity** | Exact SHA-256 byte identity of `src/core/` across `sharbh`, `shulni`, and `prangri`. |
| **`boot_gzip` / `wasm_gzip`** | Gzipped transfer size limits for the generated WebGL2 bootstrap script (`12,288 B`) and WASM engine (`512,000 B`). |

---

## Analysis

Seven parallel Goldfish reviewers audited the hypothesis against current `origin/main` code, GPU bandwidth limits, player readability, repository structure, and TRIZ contradictions. Below is the deduplicated synthesis.

### A. Visual Pipeline Architecture and TRIZ Contradiction Resolutions

```mermaid
flowchart LR
  S["Light Deposit Field (128x128)"] --> P["Main Opaque PBR (R11F_G11F_B10F)"]
  M["Under-Floor Mirror (y below 0, max 6 buckets)"] --> F["Wet Obsidian Floor Blend"]
  F --> P
  P --> C["Half-Res SceneCopy"]
  C --> G["Refractive Glass Walls (Pass 3)"]
  P --> V["GPU Rain and Soft God Rays"]
  G --> V
  V --> B["Quarter-Res Anamorphic Kawase Bloom"]
  B --> O["ACES Tonemap, Grade, HUD"]
```

1. **Pillar 1 — Wet Obsidian Mirror Floor (No SSR, No Full-Scene Planar FBO):**
   * *Why naive options fail:* WebGL2 forbids sampling `depSc` while bound to `fboSc`, so raymarched SSR forces a `+44 MB` full-resolution copy at `2560x1440` `RGBA16F`, stalls mobile GPUs (`15-25 ms`), and leaves black holes for off-screen towers. Full-scene planar FBOs nearly double draw calls past `<= 40` and lack core `gl_ClipDistance` (`discard` breaks Early-Z culling).
   * *Recommended resolution:* Use **Under-Floor Mirrored Rendering** for flat `y = 0` arenas (`<= 6` major hero and light-wall buckets drawn with `Y`-flipped view matrix and reversed winding before the translucent floor blend). Cost: `0` extra FBOs, `0` `discard` stalls, `+4-6` draw calls. An optional half-resolution emissive-only FBO with 1 Kawase blur remains an alternative for roughness-blurred reflections on Desktop Ultra.
2. **Pillar 2 — Refractive Glass Light Walls and Dynamic Floor Light Cast:**
   * *Reuse Pass 3:* The engine already ships `VS_GEM`/`FS_GEM` with half-resolution `uSceneCopy`, 3-tap RGB dispersion, Fresnel rim, and Beer-Lambert absorption. Route light-wall panels through Pass 3 with procedural internal circuit scanlines and bounded UV offset (`<= 4 px`) so hitboxes stay accurate. Note that `RefractiveGemDraw` (80 B) currently lacks material roughness/emissive fields and runs with `gl.disable(BLEND)`; overlapping translucent walls require alpha blending or a packed glass mode flag.
   * *Break the 4-point-light cap:* `uPtPos[4]` cannot light dozens of moving light-walls. Two viable resolutions exist: (a) a **`128x128` 2D Light Deposit Field** (1 instanced additive splat draw + 2 Kawase blurs, `O(1)` cost for 100+ ribbons, snapped to world texels to prevent shimmer), or (b) **capped analytic ribbon segments** (`K <= 8` nearest merged segments in `vec4[16]`, `0` extra FBOs).
3. **Pillar 3 — Sculpted Multi-Part Hero and Monolith Geometry:**
   * *Prevent draw-call explosion:* Splitting each vehicle or suit into 4-5 `MeshId`s multiplies draw calls by `2x-3x` across Shadow, Mirror, and PBR passes. Pack a 2-bit `mat_id`, `emissive_mask`, and vertex `ao_cavity` into one `u32` vertex attribute so one `MeshId` renders glossy obsidian, recessed emissive conduits, matte carbon, and brushed metal in 1 instanced draw call.
   * *Prevent `CMD_INIT_CAP` overflow:* `mesh.rs` currently emits unshared flat vertices (`32 B/vert`) and asserts `buf.len() < 450,000 B`. Add indexed smooth-normal parametric builders (`push_lathe`, `push_loft`, `push_bevel_extrude`) and consider genre-scoped mesh uploads so only active arena assets upload on boot.
4. **Pillar 4 — Volumetric Atmosphere and Anamorphic Streaks:**
   * *Zero-CPU weather:* Render 256-512 stretched 3D rain quads in 1 instanced draw call from `gl_InstanceID` hashes wrapped modulo a camera box (zero CPU buffers, ceiling-clipped in indoor arenas like `metro`).
   * *Soft god rays and height mist:* Replace raymarching with analytic exponential height mist in `FS_PBR` plus 1 instanced draw of depth-softened light-shaft cones (`depSc` is already a readable `DEPTH_COMPONENT24` texture).
   * *Anamorphic streaks:* Fold wide horizontal Kawase taps into the existing quarter-resolution `FS_BLOOM` pyramid (`0` extra FBOs). Enforce a depth-clamped central clarity window so fast incoming hazards never vanish behind mist or streaks.
5. **Pillar 5 — Ares Real-World Contrast and Trinity Palette Split:**
   * *Critical YAGNI objection:* Zero-asset procedural "real-world" urban props (cars, signs, foliage, grime) look like bare grey boxes next to crisp neon Grid lines and reduce figure-ground clarity. Use stylized wet basalt and volcanic-glass monoliths instead of realistic street clutter.
   * *Trinity split via data only:* Express **Sharbh** (Legacy glacial cyan), **Shulni** (Ares crimson-forge), and **Prangri** (ISO prism-silver) exclusively via `WorldPack::optics(self, cvd_safe: bool) -> WorldOptics`. Zero repo-specific GLSL or `boot.js` forks may enter `src/core/`. Currently `FS_BAKE`, `FS_SKY`, and `FS_COMPOSITE` hardcode Legacy cyan/blue values and bypass `WorldPack`.

### B. GPU Bandwidth, WebGL2 Portability, and Thermal Safety

* **Halve HDR bandwidth:** Switch render targets from `RGBA16F` (`8 B/px`) to **`R11F_G11F_B10F` (`4 B/px`)** when `EXT_color_buffer_float` is present. Core WebGL2 supports linear filtering natively on `R11F_G11F_B10F` and `HALF_FLOAT`; fix `boot.rs` so it stops gating them on `OES_texture_float_linear`.
* **Fix broken `RGBM` blending:** Blending translucent glass or additive rain onto an `RGBM`-encoded `RGBA8` buffer corrupts the exponent channel into color artifacts. Keep `RGBM` strictly for static baked `texE`. On non-float devices, use **Linear Pre-Scale Fallback** (`rgb * 0.25` in `RGBA8`, range `[0..4]`, multiplied by `4.0` before tonemap).
* **Fix resize shader-recompile leak:** In `encoder.rs`, `resize()` currently sets `self.dirty_gpu = true`, which triggers full GLSL recompilation, texture re-baking, and mesh re-upload on every resize or DPR step-down while `boot.rs` leaks prior GL handles. Decouple `resize()` from `dirty_gpu` and trigger rebuild strictly on `webglcontextrestored` after deleting/clearing old handles.
* **Eliminate per-draw JS overhead:** Replace per-draw `mem.buffer.slice`, `gl.bufferData`, and `gl.getUniformLocation` calls in `boot.rs` with one `bufferSubData` upload per frame and link-time cached uniform locations.
* **Add error visibility:** `mkProg()` and `boot.js` currently ignore `LINK_STATUS`/`COMPILE_STATUS` failures on canvas, `checkFramebufferStatus`, and `RC_OVERFLOW`. Latch structured error codes onto `#fs-status` and `root.dataset.glError`, and halt `raf` cleanly on fatal errors.
* **Thermal Quality Ladder:** Replace the single `dprCap` step-down (`17.5 ms`) with a 4-rung hysteresis ladder communicated to WASM via `input_buf` option bits:
  * **Rung 0 (Ultra):** `dpr <= 2.0`, Under-Floor Mirror on, Pass 3 refraction blit on, full rain and god rays, `shSz = 1024`.
  * **Rung 1 (High):** `dpr <= 1.5`, `shSz = 512`, mirror and refraction on.
  * **Rung 2 (Mobile Default / Coarse Pointer):** `dpr <= 1.25`, skip `SceneCopy` blit (Fresnel glass fallback), half rain density, `shSz = 512`.
  * **Rung 3 (Thermal Safe):** `dpr = 1.0`, skip Under-Floor Mirror and far-chunk shadows (analytic IBL + ribbon glow only).
  * Trigger step-down after 2 consecutive 60-frame windows with `p90 > 16.2 ms`; ignore resume spikes for 500 ms after `visibilitychange`; step up after 5 windows with `p90 < 12.0 ms`.

### C. Gameplay Readability, Genre Profiles, and Accessibility Contract

* **Three `RenderProfile` presets:** Replace blanket cinema FX with per-genre presets:
  * `ArenaMirror`: 6 showcase genres + flat 3D arenas (wet mirror, light-walls, capped rain/streaks).
  * `CrystalBoard`: `match3` (`vault`) and tabletop games (`bowl`, `golf`, `pool`) — zero rain, zero wide horizontal streak bleed across tiles, high-clarity refraction.
  * `GridArcade`: top-down and 2D-plane genres — analytic floor grid glow, `0` extra mirror draws.
* **Semantic Luminance and Silhouette Contract:** Clamp obsidian floor luminance (`L <= 0.18`), cap reflection gain (`<= 0.42`), render a bright grounded contact seam (`y = 0..0.12`), and add a 2-bit `gameplay_role` rim (`L >= 0.65`) with geometric patterns (solid = ally, dashed/chevron = hazard, double-ring = pickup).
* **Ares Crimson and ISO Silver Guardrails:** Pure crimson (`Y ~ 0.21`) collapses under ACES and Protanopia against dark obsidian. Shulni crimson constructs must carry a hot amber-white incandescent core (`L >= 0.70`) so Protanopia and Deuteranopia simulations retain `delta_e_ok >= 0.12` and `>= 4.5:1` contrast. Clamp Prangri ISO silver specular/bloom to prevent white-out over projectiles and HUD labels.
* **Reduced-Motion Contract:** Drive kinetic FX from one `u_motion_scale` uniform. Under `prefers-reduced-motion` (`OPT_REDUCED_MOTION`), set `u_motion_scale = 0.0` to convert falling rain, sweeping god rays, ripple waves, and bloom pulses into static cinema lighting (steady cones, crisp frozen puddles, zero flashes `> 3 Hz`).

### D. Codebase Constraints, ABI v2, Multi-Repo Sync, and CI Governance

* **Exact caps verified on `origin/main`:**
  * `FLAGSHIP_WASM_GZIP_HARD_CAP = 512_000 B` (500 KB decimal, NOT 512 KiB `524_288 B`).
  * `FLAGSHIP_BOOT_JS_GZIP_HARD_CAP = 12_288 B` (raw `< 24_576 B` in `lib.rs` test).
  * `FLAGSHIP_SYS_MAX_SLOC = 200` (currently `69`).
  * `FLAGSHIP_GLSL_MAX_BYTES = 24_576 B` (currently ~`23,063 B` post-PBR v13) and `FLAGSHIP_MAX_SLOC = 28_000` (currently `27,158`).
  * `measure_glsl_bytes()` in `tools/srx-xtask/src/flagship.rs` scans only the single file `core/webgl2/shaders.rs` for `"#;` delimiters. Splitting GLSL across modules silently under-reports bytes unless `xtask` walks all `.rs` files under `core/webgl2/shaders/` and asserts match against `total_glsl_bytes()`.
* **Modularization before expansion:** Split `shaders.rs` into `shaders/{mod,common,bake,sky,pbr,reflect,glass,volumetric,post}.rs`, split `mesh.rs` into `mesh/{mod,primitives,heroes,architecture}.rs`, and split `encoder.rs` into `dispatch.rs` + `passes.rs`. Replace duplicated hardcoded budget constants across `xtask`, `lib.rs`, and `shaders.rs` with shared constants in `core/protocol.rs`.
* **ABI v2:** Bump `FLAGSHIP_ABI_VERSION` once (`1 -> 2`) with TLV length-prefixed opcodes, count-prefixed shader upload (`shader_count`), shared Rust payload-size constants interpolated into `boot.rs`, and `input_profile_flags` in `FlagshipHeader` to remove hardcoded `gid===...` chains from `boot.js`. Content-hash `boot.<hash>.js` and `flagship.<hash>.wasm` together. Deduplicate instance uploads across Shadow/Mirror/PBR so `CMD_FRAME_CAP` (`262_144 B`) never overflows.
* **Cross-repo sync & CI QA decoupling:** Reconcile `GAME_ID_JOUST = 28` onto `prangri` first. Make `flagship sync --check --strict` fail on missing siblings, add `--apply`, and store `core-manifest.sha256`. Add `tools/srx-flagship/**` to deploy path triggers and run deterministic local headless WebGL2 QA (`?qa=1&seed=20812&frame=120`) plus a 28-genre 300-tick stress test (`total_gpu_draw_calls <= 40`, zero `NaN`, `cmd_bytes <= CMD_FRAME_CAP`, Protan+Deutan CVD checks) directly inside PR CI so deploy queue cancellations never block QA.
* **Reconcile `design/flagship.md`:** `design/flagship.md` currently prohibits floor reflection passes (Alternative D) and lists stale 2-genre/21-genre figures. Update `design/flagship.md` when drafting this RFC into a formal design.

---

## Goals vs. Non-Goals

* **In-Scope Goals:**
  * Deliver cinema-grade wet obsidian reflections, glass light-walls with floor light-cast, sculpted single-mesh hero silhouettes, stateless GPU rain/mist/god rays, and horizontal anamorphic bloom inside pure-Rust zero-binary-media WebGL2.
  * Separate Sharbh (Legacy cyan), Shulni (Ares crimson-forge), and Prangri (ISO prism-silver) exclusively through `WorldPack::optics`.
  * Fix `resize()` GPU leaks, `RGBM` blend corruption, silent shader/overflow failures, and single-file GLSL byte scanning.
  * Keep `wasm_gzip <= 512,000 B`, `boot_gzip <= 12,288 B`, `total_gpu_draw_calls <= 40`, `p90 <= 16.6 ms`, zero external crates, Protan+Deutan `delta_e_ok >= 0.12`, and `u_motion_scale = 0.0` reduced-motion parity.
* **Out-of-Scope Non-Goals:**
  * WebGPU-only backend or external binary textures/glTF models.
  * Raymarched WebGL2 SSR or full-scene double-pass planar reflection FBOs.
  * Zero-asset procedural realistic city street clutter (signs, trees, pedestrians, grime).
  * Forcing heavy reflections, rain, or wide anamorphic streaks onto `CrystalBoard` or `GridArcade` genres.
  * Uncapped per-game shader forks across `sharbh`, `shulni`, and `prangri`.

---

## Alternatives Weighed

| Alternative | Decision | Technical Reason |
| :--- | :--- | :--- |
| **WebGL2 raymarched SSR** | Rejected | Feedback loop forces full-res copy (`+44 MB` VRAM at `2560x1440`), stalls mobile (`15-25 ms`), and leaves black holes on off-screen towers. |
| **Full-scene planar reflection FBO** | Rejected | Doubles opaque draw calls past `<= 40`, lacks core WebGL2 `gl_ClipDistance`, and `discard` stalls Early-Z culling. |
| **`RGBM` `RGBA8` for blended HDR passes** | Rejected | Hardware alpha/additive blending and linear filtering corrupt the exponent channel. Replaced with linear pre-scale (`rgb * 0.25`). |
| **Multi-`MeshId` split hero sub-parts** | Rejected | Multiplies draw calls `2x-3x` per hero part across Shadow, Mirror, and PBR passes. Replaced with vertex-packed material IDs. |
| **Procedural real-world street clutter** | Rejected (flagged for review) | Zero-asset urban props read as bare grey boxes next to neon Grid lines and harm fast figure-ground readability. |
| **Blanket 3D volumetrics across all 28 genres** | Rejected | Rain and wide horizontal streaks obscure tiles and lane boundaries in puzzle/board/top-down games. |
| **Progressive WebGPU rewrite** | Rejected | Excluded by author choice to keep single pure-Rust WebGL2 engine across desktop and mobile browsers. |
| **Compressed binary texture/glTF packs** | Rejected | Violates zero-binary-media repository invariant. |

---

## Key Decisions & Staging for Next Steps

### Phased Rollout Plan

1. **Wave 0 — Plumbing, Parity, and ABI v2:** Reconcile `GAME_ID_JOUST = 28` on `prangri`. Fix `resize()`/`dirty_gpu` leak, `R11F_G11F_B10F` + linear pre-scale fallback, `mkProg()`/`RC_OVERFLOW` error latching, modular `shaders/` + `mesh/` + `encoder/`, `measure_glsl_bytes()` directory scan, ABI v2 TLV stream, `flagship sync --strict`, and local headless CI QA + 28-genre 300-tick stress test.
2. **Wave 1 — Vertical Slice (`cycle` + `metro` in `sharbh`):** Ship `WorldOptics`, `RenderProfile`, Under-Floor Mirror (or selected reflection option), and 4-rung Thermal Quality Ladder on `cycle` and `metro`. Prove `p90 <= 16.6 ms`, `<= 40` total draws, and visual leap before scaling out.
3. **Wave 2 — Glass Light-Walls, Floor Light-Cast, and GPU Atmosphere:** Upgrade Pass 3 for translucent circuit-etched light-walls, add floor light-cast (Light Deposit Field or analytic ribbons), GPU-procedural rain, depth-softened god rays, and anamorphic bloom.
4. **Wave 3 — Sculpted Multi-Part Hero and Monolith Meshes:** Ship vertex-packed parametric hero/monolith silhouettes in two batches (`cycle`/`drift`/`metro`, then `vortex`/`cross`/`vanguard`) with genre-scoped mesh uploads.
5. **Wave 4 — Full 28-Genre x 3-World Matrix Cutover:** Tune `WorldOptics` and `RenderProfile` across all 28 genres and sync `sharbh`, `shulni`, and `prangri` with verified SHA-256 parity and Protan+Deutan CVD gates.

### Open Goldfish Tensions for Step 3 Alignment

1. **Budget Cap & Vertical-Slice Scope:** Keep the full `48 KB GLSL / 36,000 SLOC` envelope across 6 showcase genres upfront, or follow `egm-zoom-out`'s lean path (`<= 32 KB GLSL / <= 30,000 SLOC`, reusing Pass 3 glass walls + Under-Floor Mirror + 2D/GPU rain) and prove `cycle` + `metro` first?
2. **Reflection & Floor Light-Cast Mechanism:** Choose **Under-Floor Mirror** (`0` extra FBOs, sharp mirror) vs. **Half-Res Emissive Reflection FBO** (`+1` Kawase roughness blur, `+1-2 MB` VRAM); and choose **`128x128` 2D Light Deposit Field** (`O(1)` for 100+ ribbons, `3` draws) vs. **Capped Analytic Ribbon Segments** (`K <= 8`, `0` extra FBOs).
3. **Pillar 5 (*Ares* Real-World Contrast) & Crimson Readability:** Confirm replacing realistic street clutter with stylized wet volcanic basalt/glass monoliths, and pairing Shulni's Ares crimson with hot amber-white incandescent cores for Protanopia/Deuteranopia contrast.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `adopt` | [editor](../research/editor.md) | Miller response-time thresholds ground the `p90 <= 16.6 ms` frame budget and 4-rung Thermal Quality Ladder. |
| [`10.1109/tvcg.2009.113`](https://doi.org/10.1109/tvcg.2009.113) | `adopt` | [editor](../research/editor.md) | Machado CVD matrices ground Protanopia and Deuteranopia `delta_e_ok >= 0.12` checks across Legacy, Ares, and ISO palettes. |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `adopt` | [editor](../research/editor.md) | Loop and Blinn shader-based analytic curve evaluation grounds crisp zero-texture procedural circuit scanlines and rain ripples. |
