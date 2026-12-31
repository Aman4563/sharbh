# Games Rationalization and Real-Engine Proof Architecture

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-30
* **Version:** `0.0.1`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9
* **Supersedes (Proposed):** [Flagship Arcade](./flagship.md), [Arcade Design](./arcade.md), and [Cinema Optics Overhaul](./optics.md) (proposed `adr/0042-studios.md`)
* **Ingested Brief:** `design/games.md` brainstorm snapshot (`6c4a55d84`)
* **References:** [Flagship Arcade](./flagship.md) | [Arcade Design](./arcade.md) | [Cinema Optics Overhaul](./optics.md) | [Venture Strategy](./venture.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This design document defines how the Sharbh Trinity retires all 125 WebGL2 arcade and flagship game routes across `sharbh`, `shulni`, and `prangri`. It replaces them with three real-engine interactive studios built on the existing `*-island` seam, pure-CSS scenario drills, and zero-404 `301` redirects to each repository's `/learn/` (or `/play/`) hub.

On `origin/main`, twelve excluded WebAssembly game crates serve 125 browser game routes:

* `sharbh`: `tools/srx-flagship` (36 titles up to `GAME_ID_RAID = 36`) and `tools/srx-arcade` (6 corridor titles).
* `shulni`: `crates/sn-flagship` (36 titles up to `GAME_ID_RAID = 36`) and `crates/sn-arcade` (6 corridor titles).
* `prangri`: `crates/pn-flagship` (35 titles up to `GAME_ID_VIAL = 35`) and `crates/pn-arcade` (6 corridor titles).

Three additional pure-Rust WASM crates (`tools/srx-island`, `crates/sn-island`, and `crates/pn-island`) already run real product engines at `0 Hz` idle. This design promotes those three studios as the sole interactive proof surface in each repository.

### Key Terms

| Term | Definition |
| :--- | :--- |
| **Domain Proof Gate** | Review rule that rejects any interactive web route that does not execute or inspect a real crate from that repository. |
| **Islands** | The three existing pure-Rust WASM studios (`srx-island`, `sn-island`, `pn-island`) that run real product logic at `0 Hz` idle. |
| **Glossy BevelBox Ceiling** | Visual limit of 20 shared procedural meshes under strict zero-asset and command-buffer caps. |
| **2-Wave Stop-Loss Cap** | Rule that stops feature work after two waves unless a new ADR proves a verified gap. |
| **Cold Engineer Credibility Gate** | Pre-deploy visual check that asks whether unedited captures look like real tools or primitive boxes. |
| **`Dormant0Hz`** | Idle power mode where interactive pages stop GPU animation loops when input pauses. |

---

## The Problem

A skeptical systems engineer evaluates pre-GA (`VERSION = 0.0.1`) developer tools in 30 seconds. Hosting 125 retro arcade clones across a security-focused ADE (`sharbh`), a systems compiler (`shulni`), and a GUI toolkit (`prangri`) damages trust for four core reasons:

* **Programmer-art ceiling:** Eighteen shader waves did not fix silhouette quality. All 36 flagship titles share 20 primitive shapes (`BevelCube`, `Orb`, `Ring`, `Rail`, `Slab`, `Turret`, `CapsuleLimb`), a 7-bit input mask, and 14 synth tones.
* **Zero proof of the real products:** None of the game crates execute `srxd`, `srx-policy`, `srx-sn`, or `pn-sbc`. Visitors cannot test containment, compilation, or deterministic framebuffers inside a game clone.
* **Pre-GA maintenance drag:** Over 100,000 mirrored lines of excluded game code, 100+ `WorldPack` trait methods, forced game-mechanic katas (`16`–`37` in `shulni`), and over 100 sequential `curl` deploy checks compete directly with core `v0.1.0` delivery.
* **Buried and under-verified real demos:** The existing `*-island` studios already run real product crates at `0 Hz` idle, yet sit hidden behind game catalogs. They also lack headless browser CI checks, local zero-egress Diagnostic JSON export, and host-side `CedarPolicyEngine` parity tests for `srx-island`.

Without a clean retirement and governance gate, future polish waves continue to spend effort on primitive boxes instead of proving the actual engines.

---

## Goals

* **Retire all 125 game routes with zero 404s:** Remove all `*-flagship*` and `*-arcade*` game crates and routes across `sharbh`, `shulni`, and `prangri`, with `301` redirects to each repository's `/learn/` (or `/play/`) hub.
* **Promote three real-engine studios at `0 Hz` idle:** Elevate `srx-island`, `sn-island`, and `pn-island` (including a built-in GPU layout and glyph stress mode in `prangri`) as the sole interactive proof surfaces.
* **Preserve real educational assets:** Keep 100% of pure-CSS scenario drills (`scenarios/*.json`, `drills/*.yaml`), Shulni real compiler katas `01`–`15`, and historical docs/ADRs (`design/flagship.md`, `design/arcade.md`, `design/optics.md`, `adr/0013-arcade.md`) marked `Status: Superseded`.
* **Close studio verification gaps:** Add host-side `srx-island` vs `CedarPolicyEngine` parity tests, headless browser smoke checks in CI (zero console errors, non-blank render), and local zero-egress Diagnostic JSON export in every retained studio.
* **Enforce hard governance caps in `xtask`:** Cap every repository at `1` interactive WASM studio crate pair, `<= 3` interactive WASM routes, `0` lines of cross-repo copied engine code, `<= 4,000` non-test SLOC per studio crate (`-sys <= 200`), and a `2`-wave stop-loss cap.

---

## Non-Goals

* Do not rebuild 1 to 3 higher-asset 3D arcade games or add glTF, KTX2, or binary audio asset pipelines.
* Do not execute Wave 19+ shader, mesh, or polish work on `*-flagship` or `*-arcade` crates.
* Do not delete pure-CSS scenario drills, Shulni compiler katas `01`–`15`, or historical design documents and ADRs.
* Do not introduce external analytics, crash-reporting endpoints, or telemetry egress (`connect-src 'self'` remains mandatory).

---

## Open Questions

* **Q1 (`pn-island` GPU stress payload cap):** Does the built-in GPU layout and glyph stress mode inside `pn-island` fit within `256 KiB` gzip WASM, or does `prangri` need a `512 KiB` studio cap in proposed `adr/0042-studios.md`?
* **Q2 (`BuildManifest` schema deprecation window):** Should `arcade_*` and `flagship_*` JSON fields stay zeroed for one release tag or be deleted in Phase 2?
* **Q3 (Headless browser CI runner):** Which deterministic headless browser check best fits Linux CI runners (`srx-verify` CDP harness or a Playwright smoke step in `website.yml`)?

---

## Critical User Journeys (CUJs)

### CUJ 1: Systems Engineer Evaluates Containment on `sharbh.dev`

* **Given:** A first-time visitor opens `https://sharbh.dev/learn/` on a desktop or mobile browser.
* **When:** The visitor opens `/learn/studio/` (`srx-island`), triggers a preset policy violation (such as SSH key access or hostile repo config), and toggles an `OrgMdmV2` clamp.
* **Then:** The pure-Rust WASM studio returns the exact `baseline.cedar` verdict (verified identical to `CedarPolicyEngine` in host tests), updates the receipt view in under `100 ms`, stays at `0 Hz` idle after interaction, and shows zero arcade game cards.

### CUJ 2: Compiler Engineer Verifies Live `.sn` to Strict ISO C11 on `shulni.dev`

* **Given:** A compiler engineer opens `https://shulni.dev/learn/` and navigates to `/learn/studio/` (`sn-island`).
* **When:** The visitor edits a `.sn` snippet or selects one preset (`Effect Leak`, `Arena Escape`, or `Strict C11`) and triggers compile.
* **Then:** The real `srx-sn` WASM compiler emits strict ISO C11 (`.c`), ABI headers (`.h`), `edit-CAS` YAML, and exact diagnostics in-browser with zero server round-trip, zero game-mechanic katas (`16`–`37`), and intact compiler katas `01`–`15`.

### CUJ 3: UI Engineer Tests Framebuffer and GPU Layout Stress on `prangri.dev`

* **Given:** A graphics or UI engineer opens `https://prangri.dev/play/` and enters `/play/studio/` (`pn-island`).
* **When:** The visitor switches `C8-PLTE` vs `RGB565`, toggles CVD-safe pixel-diff heatmap, and runs the built-in GPU layout and glyph stress mode.
* **Then:** The real `pn-sbc` renderer draws valid output with live quantized contrast checks, displays a local Diagnostic JSON copy action on any GPU error or degraded mode, and drops back to `0 Hz` idle when input stops.

### CUJ 4: Returning Visitor Opens a Bookmarked Legacy Game URL

* **Given:** A visitor or crawler requests a retired URL such as `/learn/play/metro/`, `/learn/play/cedar/`, `/learn/slagslide/`, or `/play/capsule/`.
* **When:** Cloudflare Pages serves the request.
* **Then:** The edge returns HTTP `301` with a `Location` header pointing to that repository's `/learn/` (or `/play/`) hub, where the studio and pure-CSS drills appear clearly, with `0` HTTP `404` responses and `script-src 'none'` on non-WASM routes.

---

## Technical Plan (Architecture)

Each Trinity repository drops all game-engine crates and keeps one decoupled, pure-Rust WASM studio backed by its own workspace logic. Zero engine source files are mirrored across repositories.

```mermaid
flowchart LR
    Edge["Cloudflare Pages Edge"] --> Redir["301 Redirect Table"]
    Redir --> SLearn["sharbh.dev/learn/ (Pure HTML)"]
    Redir --> NLearn["shulni.dev/learn/ (Pure HTML)"]
    Redir --> PPlay["prangri.dev/play/ (Pure HTML)"]

    SLearn --> SStudio["/learn/studio/ (srx-island WASM)"]
    NLearn --> NStudio["/learn/studio/ (sn-island WASM)"]
    PPlay --> PStudio["/play/studio/ (pn-island WASM)"]

    SStudio --> SCore["srx-policy Parity Test"]
    NStudio --> NCore["srx-sn Compiler (ISO C11)"]
    PStudio --> PCore["pn-sbc + Layout/Glyph Stress"]
```

### 1. Per-Repository Studio Boundaries

* **`sharbh` (`tools/srx-island`):** Keeps `#![forbid(unsafe_code)]` and zero Cargo dependencies. Reuses existing exports (`evaluate`, `evaluate_with_org`, `optical_encode`, `optical_decode`, `evaluate_vault`). Adds curated one-click containment scenarios and a host-side parity test that compares `srx-island` verdicts against `CedarPolicyEngine`. Keeps pure-CSS drills (`scenarios/*.json`), `/contain/`, `/contain/replay/`, and `/showcase/` unchanged.
* **`shulni` (`crates/sn-island`):** Keeps the live in-browser `srx-sn` WASM compiler emitting strict ISO C11 (`.c`), ABI headers (`.h`), `edit-CAS` YAML, and mechanical fix plans. Adds curated preset tabs (`Effect Leak`, `Arena Escape`, `Strict C11`) and a compact stack-frame byte summary without inline DOM styles. Keeps compiler katas `01`–`15` intact.
* **`prangri` (`crates/pn-island`):** Keeps the live `pn-sbc` framebuffer renderer across themes, `C8-PLTE` vs `RGB565`, CVD-safe pixel-diff heatmaps, and quantized contrast checks. Adds a toggleable GPU layout and glyph stress mode inside the same crate and stops GPU work immediately (`Dormant0Hz`) when input pauses.

### 2. Zero-Egress Diagnostics and Context-Loss Handling

All three studios stay strictly under `connect-src 'self'` with zero outbound telemetry. To prevent opaque failures during triage, each studio exposes a local **Copy Diagnostic JSON** action (visible on error or behind one toggle) with explicit clipboard confirmation:

```text
{
  "build_sha": "<git-short-sha>",
  "wasm_sha256_prefix": "<12-hex>",
  "studio_id": "srx-island | sn-island | pn-island",
  "schema_version": 1,
  "gpu_caps": { "backend": "canvas2d | webgl2", "max_texture_size": 0, "color_buffer_float": false },
  "degraded_flags": ["rgbm_fallback", "dpr_cap"],
  "last_error_code": "none | compile_err | overflow | context_lost",
  "log_excerpt": "<truncated <= 512 bytes, zero PII>",
  "frame_ms": { "p50": 0.0, "p90": 0.0, "p99": 0.0 }
}
```

Any WebGL2 path in `pn-island` treats GPU context loss as an explicit state machine (`Ready -> Lost -> Rebuilding -> Ready`). Restore rebuilds GPU resources without silent blank frames or silent resets of user controls.

### 3. Declarative Routing, CSP Airlock, and Redirects

Each `*-site` crate replaces hardcoded per-game route lists and duplicated CSP blocks with one declarative studio and redirect table driving HTML output, `_headers`, `_redirects`, `sitemap.xml`, `llms.txt`, and `verify.rs`:

* **CSP tightening:** Remove `'wasm-unsafe-eval'` from `/learn/play/:game/*` and every retired game path. Restore `script-src 'none'` on all hubs and legacy paths. Permit `'wasm-unsafe-eval'` strictly on `/learn/studio/*` (`sharbh`, `shulni`) and `/play/studio/*` (`prangri`).
* **Single-hop `301` redirects:** Emit zero HTML files for retired slugs so `check_no_redirect_shadowing` passes cleanly:
  * `sharbh.dev`: `/games`, `/games/*`, and all retired `/learn/play/<slug>/*` map to `/learn/ 301` (one hop, no chain).
  * `shulni.dev`: all retired `/learn/<slug>/*` flagship and arcade routes map to `/learn/ 301`.
  * `prangri.dev`: all retired `/play/<slug>/*` flagship and arcade routes map to `/play/ 301`.
* **Manifest hygiene:** Keep `build-manifest.json` deterministic and remove duplicate cache-control entries for `/assets/flagship/*` and `/assets/arcade/*` once assets are removed.

### 4. Uniform `xtask` Governance and CI Checks

Replace `flagship.rs` and `arcade.rs` subcommands (and cross-repo `flagship sync`) with one shared studio check contract enforced in `srx-xtask`, `sn-xtask`, and `pn-xtask`:

| Control | Enforced Value | Checked By |
| :--- | :--- | :--- |
| Interactive WASM crate pairs | `1` per repo (`*-island` + `*-island-sys`) | `xtask validate` |
| Interactive WASM routes | `<= 3` per repo (`<= 9` across Trinity) | `*-site verify` |
| Cross-repo copied engine code | `0` lines | `xtask validate` (rejects `*-flagship*` and `*-arcade*`) |
| Studio crate size | `<= 4,000` non-test SLOC (`-sys <= 200`) | `xtask` studio check |
| `boot.js` gzip cap | `<= 4,096 B` (`<= 6,144 B` if diagnostics add UI) | `*-site verify` |
| CI post-deploy probes | `<= 3` WASM route probes per repo + `301` spot-check | `website.yml` |
| Stop-loss rule | `2` waves maximum; Domain Proof Gate | ADR review before Wave 3+ |

### 5. Three-Phase Migration and Rollback Sequence

1. **Phase 0 (De-index and Redirect):** Stop emitting HTML for all 125 game routes, add single-hop `301` rules to `_redirects`, strip game CSP blocks, update `sitemap.xml` / `llms.txt` / `PERSONA_TRACKS`, and flip `website.yml` probes to assert HTTP `301` plus `Location`. Rollback takes under two minutes via Cloudflare Pages or `git revert` because game crates remain on disk.
2. **Phase 1 (Shulni Kata Quarantine):** Remove game-mechanic katas `16`–`37` from `shulni/learn/katas.yaml` and `shulni/learn/katas/16-*..37-*`. Keep compiler katas `01`–`15` green under `cargo xtask learn check --all` without modifying `learn_core.rs` SHA-256 parity.
3. **Phase 2 (Crate Removal and Studio Hardening):** After one clean deploy cycle, delete all 12 game crates (`*-flagship*`, `*-arcade*`), remove them from `[workspace].exclude`, `UNSAFE_DENY_ALLOWLIST`, and `ALLOWED_UNSAFE_LEAF_CRATES`, mark `design/flagship.md`, `design/arcade.md`, `design/optics.md`, and `adr/0013-arcade.md` as `Status: Superseded`, and land `srx-island` parity tests, Diagnostic JSON export, and headless CI smoke checks.

### 6. Unresolved Architectural Trade-Offs (Decisions Required Before Finalization)

* **Q1 — `pn-island` WASM gzip cap:**
  * *Option A (`256 KiB` uniform cap):* Keeps all three studios small and fast on mobile. Fails if software+GPU stress mode and font tables exceed `256 KiB` gz.
  * *Option B (`512 KiB` `prangri`-only cap in `adr/0042-studios.md`):* Gives `pn-island` headroom for GPU layout/glyph stress shaders. Fails consistency if future studios request similar creep.
* **Q2 — `BuildManifest` legacy fields (`arcade_*`, `flagship_*`):**
  * *Option A (Zeroed for one release cycle):* Preserves external scripts parsing `build-manifest.json`. Adds one cycle of dead JSON fields.
  * *Option B (Delete immediately in Phase 2):* Clean schema right away. Breaks any external consumer expecting those keys.
* **Q3 — Headless browser CI smoke runner:**
  * *Option A (Pure-Rust `srx-verify` CDP harness):* Matches repository pure-Rust tooling rules. Fails if runner images lack compatible Chrome/Chromium binary versions.
  * *Option B (Playwright step isolated in `website.yml`):* Mature cross-browser screenshot and console-error checks. Adds Node/Playwright runtime dependency to CI only.

---

## Alternatives Considered

These alternatives were evaluated during the `/egm-brainstorm` review (`6c4a55d84`) and rejected in favor of retiring all game crates and elevating the three real-engine `*-island` studios.

### Alternative A: Keep and Polish All 107 Flagship Games (Wave 19+)

* **Pros:** Preserves existing game code, routes, and smoke tests without redirect work or kata cleanup.
* **Cons:** Hits the hard 20-primitive silhouette ceiling (`MESH_COUNT = 20`, `< 450,000 B` upload budget), keeps over 100,000 duplicated lines across three repositories, maintains a 100+ method `WorldPack` god-trait and brittle `gid` bitmask input chains, and leaves zero core product code exercised in the browser.
* **Reason for Rejection:** Rejected by author: additional shader waves cannot fix primitive geometry or prove `srxd`, `srx-policy`, `srx-sn`, or `pn-sbc` while core products stay at `VERSION = 0.0.1`.

### Alternative B: Cut Down to 1–3 Existing Primitive Flagship Games

* **Pros:** Drops most route sprawl and reduces `website.yml` `curl` probes while keeping a small showcase subset.
* **Cons:** Retains roughly 90% of the operational tax (`wasm32` build jobs, `*-flagship-sys` unsafe FFI allowlists, CSP `'wasm-unsafe-eval'` airlocks, `flagship.rs` budget checks, and cross-repo drift) to serve games that still look like programmer art and test zero core engine invariants.
* **Reason for Rejection:** Rejected by author: keeps the full engine maintenance burden without solving either visual credibility or domain authenticity.

### Alternative C: Rebuild 1–3 Asset-Backed 3D Games (glTF, KTX2, WebGPU)

* **Pros:** Lifts the 20-primitive visual ceiling so a small number of games can achieve authored 3D silhouettes, animations, and audio.
* **Cons:** Breaks static-site transfer caps (`512 KiB` gz WASM, `12 MiB` / `32 MiB` site caps) and zero-binary-media rules, introduces an external asset/CDN pipeline and third-party license audits, and requires months of 3D art production during pre-GA (`0.0.1`) while still proving zero ADE or compiler capability.
* **Reason for Rejection:** Rejected by author: diverts pre-GA engineering into a game-art pipeline that competes with core runtime milestones and invites comparisons against dedicated game studios.

### Alternative D: Retire `*-flagship` Only and Keep Stage-8 `*-arcade` Corridor Shooters

* **Pros:** Deletes the largest crate (`*-flagship`) while keeping 6 shorter themed games per repository wired to `PERSONA_TRACKS`.
* **Cons:** `*-arcade` ships reskinned 3-lane WebGL2 shooters over 8 primitive meshes with zero link to `srx-policy`, `srx-sn`, or `pn-sbc` (even carrying bug-fix drift across the three copies). Keeping it forces each site to carry a second excluded WASM engine stack alongside `*-island`, while pure-CSS drills (`scenarios/*.json`, `drills/*.yaml`) already cover the interactive concept quiz track at `0 B` JS.
* **Reason for Rejection:** Rejected by author: retains duplicate WebGL2 shooter bloat and credibility drag when pure-CSS drills and `*-island` studios already serve both learning and proof roles.

---

## Non-Functional Requirements

* **Security & Privacy:** Retain `script-src 'none'` on all documentation pages, hubs, and retired paths. Scope `'wasm-unsafe-eval'` strictly to `/learn/studio/*` (`sharbh`, `shulni`) and `/play/studio/*` (`prangri`), keep `connect-src 'self'` and `worker-src 'none'`, keep SHA-256 SRI pins on every WASM/JS file, and emit zero PII in local Diagnostic JSON exports.
* **Performance & Latency:** Return interactive studio feedback in under `100 ms` per action, keep `boot.js` within `<= 4,096 B`–`6,144 B` gzip, and drop CPU/GPU loops immediately to `0 Hz` idle (`Dormant0Hz`) when input pauses.
* **Rollout & Rollback:** Execute Phase 0 (de-index + `301` redirects + flipped `website.yml` checks) before deleting any crate so Cloudflare Pages rollback or `git revert` restores prior behavior in under two minutes with zero HTTP `404` responses.

---

## Detailed Implementation Plan

### Target Files to Create, Modify, or Delete

#### A. `Tantrh/sharbh` (Phase 0 De-index, Phase 2 Removal & Studio Hardening)

1. **`adr/0042-studios.md` (Create)**
   * **Type / Scope:** Architecture Decision Record.
   * **Proposed Changes:** Record the accepted retirement of `*-flagship*` and `*-arcade*` across the Trinity, the `xtask` governance caps, the `pn-island` cap decision (`Q1`), the `BuildManifest` deprecation window (`Q2`), and the headless CI runner decision (`Q3`).
2. **`adr/0013-arcade.md`, `design/arcade.md`, `design/flagship.md`, `design/optics.md` (Modify)**
   * **Type / Scope:** Superseded governance and design records.
   * **Proposed Changes:** Change header `Status:` to `Superseded` and add a top pointer to `./games.md` and `../adr/0042-studios.md`. Keep files on disk so ADR numbering and `verify_corpus_propagation` remain valid.
3. **`design/README.md` and `adr/README.md` (Modify)**
   * **Type / Scope:** Documentation indexes.
   * **Proposed Changes:** Update the `games.md`, `arcade.md`, `flagship.md`, and `optics.md` descriptions in `design/README.md`, and register `adr/0042-studios.md` in `adr/README.md`.
4. **`tools/srx-site/src/routes.rs` (Modify)**
   * **Type / Scope:** Route table, redirects, CSP headers, and `llms.txt`.
   * **Proposed Changes:** Remove `WEBSITE_HEADERS_PLAY_GAME_BLOCK` (`'wasm-unsafe-eval'` on `/learn/play/:game/*`), remove flagship/arcade route emitters and script-tag injection, replace `/games` and `/learn/play/<slug>/*` entries in `WEBSITE_REDIRECTS` with single-hop `301` rules to `/learn/`, and remove `/learn/play/metro/` and `/learn/play/vault/` from `build_llms_txt`.
5. **`tools/srx-site/src/learn.rs` and `tools/srx-site/src/theme.rs` (Modify)**
   * **Type / Scope:** Hub rendering, persona tracks, and CSS staging.
   * **Proposed Changes:** Promote `/learn/studio/` (`srx-island`) and pure-CSS drills (`scenarios/*.json`) on `/learn/`; re-point `PERSONA_TRACKS` from WebGL2 game slugs to studio presets and pure-CSS drills; remove `render_flagship_page`, `render_games_arcade`, `FLAGSHIP_CSS`, and `stage_flagship_assets`.
6. **`tools/srx-site/src/lib.rs`, `tools/srx-site/src/manifest.rs`, and `tools/srx-site/src/verify.rs` (Modify)**
   * **Type / Scope:** Site builder CLI, manifest schema, and static verification gates.
   * **Proposed Changes:** Drop `--flagship-dir` and `--arcade-dir` flags after Phase 2; apply the `Q2` decision to `arcade_*`/`flagship_*` `BuildManifest` fields; remove `ARCADE_*` and `FLAGSHIP_*` size-cap assertions from `verify.rs`; add the `<= 3` interactive WASM route cap and studio `boot.js` cap checks.
7. **`tools/srx-island/src/lib.rs`, `tools/srx-island/src/boot.rs`, and `tools/srx-island/tests/policy_parity.rs` (Modify / Create)**
   * **Type / Scope:** Real-engine studio hardening and host-side parity verification.
   * **Proposed Changes:** Add preset containment scenarios (SSH key access, hostile repo config, tainted MCP prompt) in `srx-island`, add the local zero-egress **Copy Diagnostic JSON** control with clipboard confirmation in `boot.rs`, and add `tests/policy_parity.rs` asserting `srx-island` verdicts match `CedarPolicyEngine` identically.
8. **`Cargo.toml`, `tools/srx-xtask/src/main.rs`, `tools/srx-xtask/src/island.rs`, `tools/srx-xtask/src/tdd.rs`, and `crates/srx-verify/src/bench.rs` (Modify)**
   * **Type / Scope:** Workspace exclusion list, `xtask` CLI, and unsafe crate allowlists.
   * **Proposed Changes:** Remove `tools/srx-arcade*` and `tools/srx-flagship*` from `Cargo.toml` `exclude`, remove `arcade` and `flagship` dispatch arms from `tools/srx-xtask/src/main.rs`, extend `island.rs` with the uniform studio SLOC/route cap check, and remove `srx-arcade-sys` / `srx-flagship-sys` from `tdd.rs` and `crates/srx-verify/src/bench.rs`.
9. **`tools/srx-xtask/src/arcade.rs`, `tools/srx-xtask/src/flagship.rs`, `tools/srx-arcade/`, `tools/srx-arcade-sys/`, `tools/srx-flagship/`, and `tools/srx-flagship-sys/` (Delete in Phase 2)**
   * **Type / Scope:** Retired game crates and build/sync automation.
   * **Proposed Changes:** Delete after Phase 0 completes one clean deploy cycle.
10. **`.github/workflows/website.yml`, `.github/workflows/ci.yml`, `.github/workflows/docs.yml`, and `.github/workflows/pages.yml` (Modify)**
    * **Type / Scope:** Build, deploy, and post-deploy verification workflows.
    * **Proposed Changes:** In Phase 0, flip retired game route probes to assert HTTP `301` plus `Location: /learn/`. In Phase 2, delete `arcade`/`flagship` build and check jobs, and add the headless browser smoke check chosen in `Q3` against `/learn/studio/`.

#### B. `Tantrh/shulni` (Phase 0 De-index, Phase 1 Kata Quarantine, Phase 2 Removal)

1. **`crates/sn-site/src/routes.rs`, `crates/sn-site/src/verify.rs`, `crates/sn-site/src/lib.rs`, and `crates/sn-site/src/manifest.rs` (Modify)**
   * **Type / Scope:** Route table, redirects, CSP headers, and verifier.
   * **Proposed Changes:** Stop emitting all 42 game routes (`sn-flagship` + `sn-arcade`), strip duplicate game CSP header blocks, remove dead cross-site quartet links, add single-hop `301` rules to `/learn/` in `_redirects`, and replace `FLAGSHIP_ROUTES`/`ARCADE_ROUTES` assertions with the studio route cap check.
2. **`crates/sn-site/tests/integration.rs` (Modify)**
   * **Type / Scope:** Site integration tests.
   * **Proposed Changes:** Replace game-route SRI/HTML assertions with `301` redirect assertions, `/learn/studio/` SRI checks, and `01-effect-leak` kata coverage.
3. **`learn/katas.yaml` and `learn/katas/16-*` through `learn/katas/37-*` (Modify / Delete in Phase 1)**
   * **Type / Scope:** Developer kata catalog.
   * **Proposed Changes:** Retire the 22 arcade-mechanic katas (`16`–`37`) while keeping compiler katas `01`–`15` untouched and preserving `crates/sn-xtask/src/learn_core.rs` SHA-256 parity. Record removal in `CHANGELOG.md` and `learn/README.md`.
4. **`crates/sn-island/src/lib.rs` and `crates/sn-island/src/boot.rs` (Modify)**
   * **Type / Scope:** Real-engine `.sn` to strict ISO C11 studio hardening.
   * **Proposed Changes:** Add curated preset tabs (`Effect Leak`, `Arena Escape`, `Strict C11`), compact stack-frame byte summary output, and local zero-egress **Copy Diagnostic JSON** export with clipboard confirmation.
5. **`Cargo.toml`, `crates/sn-xtask/src/studio_wasm.rs`, and `crates/sn-xtask/src/gates.rs` (Modify)**
   * **Type / Scope:** Workspace exclusion list and `xtask` governance checks.
   * **Proposed Changes:** Remove `crates/sn-arcade*` and `crates/sn-flagship*` from `Cargo.toml` `exclude` in Phase 2, and enforce uniform studio SLOC, route, and `0`-game-crate checks inside `sn-xtask`.
6. **`crates/sn-arcade/`, `crates/sn-arcade-sys/`, `crates/sn-flagship/`, and `crates/sn-flagship-sys/` (Delete in Phase 2)**
   * **Type / Scope:** Retired game crates.
   * **Proposed Changes:** Delete after Phase 0 completes one clean deploy cycle.
7. **`.github/workflows/website.yml`, `.github/workflows/ci.yml`, `.github/workflows/docs.yml`, and `.github/workflows/pages.yml` (Modify)**
   * **Type / Scope:** CI and deploy workflows.
   * **Proposed Changes:** Replace 42 HTTP `200`/CSP game probes with `301` redirect assertions in Phase 0; remove `sn-arcade*`/`sn-flagship*` `fmt`, `clippy`, `test`, and `wasm32` build jobs in Phase 2; add the `Q3` headless smoke check against `/learn/studio/`.

#### C. `Tantrh/prangri` (Phase 0 De-index & Phase 2 Removal & Studio Upgrade)

1. **`crates/pn-site/src/prangri/routes.rs`, `crates/pn-site/src/core/verify.rs`, `crates/pn-site/src/core/edge.rs`, and `crates/pn-site/src/lib.rs` (Modify)**
   * **Type / Scope:** Route table, redirects, CSP headers, and verifier.
   * **Proposed Changes:** Stop emitting all 41 game routes (`35` `pn-flagship` + `6` `pn-arcade`), remove game CSP blocks, add single-hop `301` rules to `/play/` in `_redirects`, and enforce the `<= 3` interactive WASM route cap.
2. **`crates/pn-island/src/lib.rs`, `crates/pn-island/src/paint.rs`, and `crates/pn-island/src/boot.rs` (Modify)**
   * **Type / Scope:** Real-engine `pn-sbc` framebuffer studio plus GPU layout/glyph stress mode.
   * **Proposed Changes:** Add toggleable GPU layout and glyph stress mode inside `pn-island`, implement explicit WebGL2 context-loss state handling (`Ready -> Lost -> Rebuilding -> Ready`), drop immediately to `Dormant0Hz` when input stops, and add local zero-egress **Copy Diagnostic JSON** export.
3. **`Cargo.toml`, `crates/pn-xtask/src/gates.rs`, and `crates/pn-xtask/src/site.rs` (Modify)**
   * **Type / Scope:** Workspace exclusion list and `xtask` governance checks.
   * **Proposed Changes:** Remove `crates/pn-arcade*` and `crates/pn-flagship*` from `Cargo.toml` `exclude` in Phase 2, and enforce uniform studio SLOC, route, and payload caps (`Q1`).
4. **`crates/pn-arcade/`, `crates/pn-arcade-sys/`, `crates/pn-flagship/`, and `crates/pn-flagship-sys/` (Delete in Phase 2)**
   * **Type / Scope:** Retired game crates.
   * **Proposed Changes:** Delete after Phase 0 completes one clean deploy cycle.
5. **`.github/workflows/website.yml`, `.github/workflows/ci.yml`, `.github/workflows/docs.yml`, and `.github/workflows/pages.yml` (Modify)**
   * **Type / Scope:** CI and deploy workflows.
   * **Proposed Changes:** Flip game route probes to assert HTTP `301` plus `Location: /play/` in Phase 0; remove `pn-arcade*`/`pn-flagship*` `cargo-deny`, `fmt`, `clippy`, and `test` steps in Phase 2; add the `Q3` headless smoke check against `/play/studio/`.

### Verification Plan

* **Documentation and Citations (`sharbh`):** `cargo xtask docs sync`, `cargo xtask docs check`, and `cargo xtask research check` exit `0`.
* **Build and Studio Checks (All 3 Repos):** `cargo xtask island build`, `cargo xtask island check` (or repo-equivalent studio check), and `*-site build` / `*-site check` pass with `0` warnings and confirm `<= 1` WASM crate pair, `<= 3` WASM routes, and `0 B` JS/WASM on `gh-pages`.
* **Unit and Parity Tests:** `srx-island` `tests/policy_parity.rs` matches `CedarPolicyEngine` identically; `sn-island` tests cover all three preset tabs and strict C11 output; `pn-island` tests cover `C8-PLTE`/`RGB565`, CVD heatmap, and stress mode bounds; `shulni` `cargo xtask learn check --all` passes katas `01`–`15`.
* **Static Analysis:** `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` pass on every modified studio, site, and `xtask` crate.
* **E2E / Integration:** Post-deploy `website.yml` verifies HTTP `301` and `Location` on retired game URLs (`0` HTTP `404`s), `script-src 'none'` on non-studio routes, SRI integrity on studio assets, and the `Q3` headless browser smoke check (zero console errors, non-blank render, `Dormant0Hz` idle after interaction).

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` policy semantics ground the `srx-island` Policy Studio and the host-parity test requirement. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder economy of mechanism and least privilege support removing 12 unused game crates and restoring `script-src 'none'` on retired routes. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `adopt` | [editor](../research/editor.md) | Miller response-time thresholds ground immediate interactive feedback and `0 Hz` idle pacing for the three `*-island` studios. |
| [`10.1109/tvcg.2009.113`](https://doi.org/10.1109/tvcg.2009.113) | `adopt` | [editor](../research/editor.md) | Machado CVD matrices ground the live color-vision-deficiency pixel-diff checks inside `pn-island` (`prangri`). |

---

*Drafted with EGM*
