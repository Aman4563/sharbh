# Games Retirement Plan

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-31
* **Version:** `0.0.1`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9
* **Supersedes (Proposed):** [Flagship Arcade](./flagship.md), [Arcade Design](./arcade.md), [Cinema Optics Overhaul](./optics.md), and `adr/0013-arcade.md` via proposed `adr/0047-studios.md`
* **Ingested Brief:** [Brainstorm snapshot `6c4a55d84`](https://github.com/Tantrh/sharbh/commit/6c4a55d84)
* **References:** [Flagship Arcade](./flagship.md) | [Arcade Design](./arcade.md) | [Cinema Optics Overhaul](./optics.md) | [Sharbh Concept](./sharbh.md) | [Venture Strategy](./venture.md) | [Workspace Rules](../AGENTS.md) | [Consolidated Review](./reviews/games/consolidated_review_report.md)

---

## Overview

This document defines the retirement plan for `133` WebGL2 game surfaces across the `Trika` repositories: `sharbh`, `shulni`, and `prangri`.
Each repository removes its excluded WebAssembly game crates and keeps one pure-Rust `*-island` studio route at `0 Hz` idle.
Each repository also keeps its pure-CSS drills and core katas, and redirects `127` retired game URLs to `/learn/` or `/play/` with zero `404` responses.

On `origin/main`, `12` excluded WebAssembly game crates serve `133` WebGL2 game surfaces (`127` redirected routes plus `6` `sharbh` drill routes stripped of WebGL2):

* **`sharbh` (`39` flagship routes + `6` arcade wrappers):** `tools/srx-flagship`, `tools/srx-flagship-sys` (`39` titles, `metro` through `heli`, with `lode`, `rover`, and `heli`), `tools/srx-arcade`, and `tools/srx-arcade-sys` (`6` titles: `cedar`, `undo`, `tokens`, `lattice`, `swarm`, `voice`). All `6` arcade slugs remain live as `0 B` JS pure-CSS scenario drills under `/learn/play/<slug>/` once `srx-arcade` WebGL2 injection stops; all `39` flagship routes redirect `1` hop to `/learn/`.
* **`shulni` (`44` routes, `23` katas):** `crates/sn-flagship`, `crates/sn-flagship-sys` (`38` titles, `forge` through `slagrover`), `crates/sn-arcade`, and `crates/sn-arcade-sys` (`6` titles). `learn/katas.yaml` holds `38` katas; this plan retires katas `16` through `38` (`38-crater-span-check`) and keeps katas `01` through `15`.
* **`prangri` (`44` routes, `23` katas):** `crates/pn-flagship`, `crates/pn-flagship-sys` (`38` titles, `GAME_ID_METRO = 1` through `GAME_ID_ROVER = 38`, `/play/skyrail/` through `/play/prismrover/`), `crates/pn-arcade`, and `crates/pn-arcade-sys` (`6` titles: `/play/{capsule,tile,contrast,seam,text,input}/`). `learn/katas/` holds `38` katas; this plan retires katas `16-blink-row-clamp` through `38-twin-cannon-hit` and keeps katas `01` through `15`.

`Tantrh/mandrh` (`mn-flagship*` and `mn-arcade*`, fourth Vyuha repository) is out of scope for this document.
Retire `Tantrh/mandrh` games in a separate follow-up pull request in that repository.

### Key Terms

| Term | Definition |
| :--- | :--- |
| **Domain Proof Gate** | Review rule that rejects interactive web routes without a real repository engine. |
| **Islands** | Three pure-Rust WASM studios: `srx-island`, `sn-island`, and `pn-island`. |
| **2-Wave Stop-Loss Cap** | Rule that halts visual work after `2` waves unless an ADR approves more work. |
| **`Dormant0Hz`** | Idle mode where studio pages stop frame loops when user input stops. |
| **Trika** | The three core repositories: `sharbh`, `shulni`, and `prangri`. |
| **ADE** | Agentic Development Environment (`sharbh` core product). |
| **`srxd`** | Core `sharbh` daemon that runs sessions and policy checks. |
| **`pn-sbc`** | `prangri` framebuffer renderer crate. |
| **CAS** | Content-addressed store for `shulni` compiler outputs. |
| **CVD** | Color vision deficiency simulation matrices (Machado model). |
| **kata** | Small standalone developer exercise under `learn/katas/`. |
| **`gh-pages`** | Static GitHub Pages documentation build target with zero game bundles. |

---

## The Problem

At `VERSION = 0.0.1`, `133` arcade clones weaken trust in an ADE (`sharbh`), a systems compiler (`shulni`), and a GUI toolkit (`prangri`).

* **No product proof:** None of the game crates call `srxd`, `srx-policy`, `srx-sn`, or `pn-sbc`.
* **Maintenance load:** Twelve excluded crates, duplicated route tables, `46` game-mechanic katas, and over `100` sequential `curl` probes slow `v0.1.0` delivery.
* **Security surface:** Game routes widen `'wasm-unsafe-eval'` CSP rules across `133` URLs.

---

## Goals, Non-Goals, and Scope Cuts

### Goals

* Retire all `133` WebGL2 game surfaces (`127` redirected routes plus `6` `sharbh` drill routes stripped of WebGL2), `12` excluded game crates, and `46` game-mechanic katas across `sharbh`, `shulni`, and `prangri`.
* Keep one `*-island` studio route per repository (`/learn/studio/` in `sharbh` and `shulni`; `/play/studio/` in `prangri`) at `0 Hz` idle.
* Keep `tools/srx-site/scenarios/*.json` pure-CSS drills, `shulni` katas `01`–`15`, `prangri` katas `01`–`15`, and historical docs marked `Superseded`.
* Restore `script-src 'none'; connect-src 'none'` on retired routes and keep current studio WASM and `boot.js` byte caps unchanged.

### Non-Goals

* Do not add Wave `19`+ shader, mesh, or polish changes to `*-flagship*` or `*-arcade*`.
* Do not add glTF, KTX2, binary audio, external analytics, or telemetry egress.
* Do not claim that `tools/srx-island` executes `srx-policy` directly; it is a standalone zero-dependency crate (`#![forbid(unsafe_code)]`) with a subset mirror of `baseline.cedar`.

### Dropped and Deferred Items

* **Dropped from this document:** Cross-repo `9`-field Diagnostic JSON schema, WebGL2 context-loss state machine, `Q1` (`256/512 KiB` WASM cap hike), `boot.js` `6,144 B` cap hike, `Q2` zeroed `BuildManifest` keys, `<= 3` WASM route cap change, and an extra deploy-cycle crate hold.
* **Deferred to separate PRs or ADRs:** `srx-island` presets, host parity test (`crates/srx-policy/tests/island_parity.rs`), `PRESETS[raw]` fix in `tools/srx-island/src/boot.rs`, `sn-island` presets and stack summary, `pn-island` GPU stress mode, `shulni` kata tombstones, `design/venture.md` and `design/portal.md` cleanup, `Tantrh/mandrh` retirement, and headless browser CI (`Q3`, `cdp.rs` under `ADR-0026`/`ADR-0028`).

---

## Critical User Journeys

* **CUJ 1 (`sharbh.dev` studio):** A visitor opens `/learn/studio/`, evaluates a policy input in `srx-island` (subset mirror of `baseline.cedar`), and reads the deterministic decision at `0 Hz` idle.
* **CUJ 2 (`shulni.dev` studio):** A visitor opens `/learn/studio/`, compiles `.sn` code in `sn-island`, and inspects strict ISO C11 (`.c`), headers (`.h`), and CAS YAML output.
* **CUJ 3 (`prangri.dev` studio):** A visitor opens `/play/studio/`, inspects `pn-sbc` framebuffer output and Machado CVD transforms, and stays at `0 Hz` idle when input stops.
* **CUJ 4 (Retired URL):** A visitor opens `/learn/play/metro/`, `/games/vault/`, or `/play/prismrover/`. The edge returns a `1`-hop redirect (`302` in Phase `0`, `301` in Phase `1`) to `/learn/` or `/play/` with `script-src 'none'; connect-src 'none'`.

---

## Technical Architecture

```mermaid
flowchart LR
    Visitor["Visitor Request"] --> Hub["Hub: /learn/ or /play/"]
    Visitor --> Old["Retired Game URL (127 routes)"]
    Old -->|"302 Phase 0 / 301 Phase 1 (1 hop)"| Hub

    Hub --> Drills["Pure-CSS Drills and Katas 01-15"]
    Hub --> SStudio["sharbh /learn/studio/ (srx-island)"]
    Hub --> NStudio["shulni /learn/studio/ (sn-island)"]
    Hub --> PStudio["prangri /play/studio/ (pn-island)"]

    SStudio -.->|"Offline parity PR (deferred)"| Policy["crates/srx-policy"]
    NStudio --> SNCore["srx-sn (ISO C11)"]
    PStudio --> PNCore["pn-sbc (Framebuffer)"]
```

### Redirect Rules and Retained Drills

* **Phase `0` soak:** Emit temporary HTTP `302` (`Cache-Control: no-store` or `max-age=300` where supported) so a revert restores game URLs without browser `301` cache lock-in.
* **Phase `1` promotion:** Promote all redirects to permanent HTTP `301` after link and verifier cleanup passes.
* **Strict `1`-hop redirects:**
  * **`sharbh`:** Repoint `/games` and `/games/*` directly to `/learn/` (not `/learn/play/:splat`). Redirect all `39` retired flagship `/learn/play/<slug>/*` routes (`metro` through `heli`) directly to `/learn/`. Keep all `8` pure-CSS drills from `tools/srx-site/scenarios/*.json` (`cedar`, `editor`, `lattice`, `outliner`, `swarm`, `tokens`, `undo`, `voice`) and `/learn/studio/` unshadowed at `0 B` JS.
  * **`shulni`:** Repoint all `12` `/play/*` aliases directly to `/learn/` (not `/learn/<slug>/`). Redirect all `44` retired game routes directly to `/learn/`.
  * **`prangri`:** Redirect all `44` retired routes (`/play/{capsule,tile,contrast,seam,text,input}/*` and `/play/skyrail/` through `/play/prismrover/`) directly to `/play/`. Keep `/play/studio/*` live.

### CSP Matrix and Preserved Hard Caps

| Surface | CSP Policy | Enforced Studio Caps |
| :--- | :--- | :--- |
| Default pages and retired routes | `default-src 'none'; script-src 'none'; connect-src 'none'` | `0` JS, `0` WASM |
| `sharbh` `/learn/studio/*` | `script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; worker-src 'none'` | `122,880 B` gz WASM, `4,096 B` gz `boot.js`, `1 .js` + `1 .wasm` |
| `shulni` `/learn/studio/*` | `script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; worker-src 'none'` | `307,200 B` gz WASM, `4,096 B` gz `boot.js`, `1 .js` + `1 .wasm` |
| `prangri` `/play/studio/*` | `script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; worker-src 'none'` | `122,880 B` gz WASM, `4,096 B` gz `boot.js`, `1 .js` + `1 .wasm` |
| `sharbh` `/contain/replay/*` | `script-src 'self'; img-src 'self' blob:; connect-src 'none'; worker-src 'none'` | Retained trace replay carve-out |

### `BuildManifest` Schema Update

Remove `arcade_*`, `flagship_*`, and `non_arcade_*` fields from `tools/srx-site/src/manifest.rs` in Phase `1`.
Increase `schema_version` from `2` to `3` in the same commit.

---

## Risks and Mitigations

| Risk | Mitigation |
| :--- | :--- |
| Permanent `301` cache blocks fast rollback | Emit `302` during Phase `0` soak; promote to `301` in Phase `1`. |
| Prefix redirect shadows retained drills or studio | List explicit retired slugs and check live routes in `verify.rs`. |
| Verifier or `gh-pages` build breaks on deleted modules | Update `verify.rs`, `routes.rs`, `theme.rs`, and `build_gh_pages` together in Phase `1`. |
| `srx-island` mirror drifts from `baseline.cedar` | Label it as a subset mirror now; add `crates/srx-policy/tests/island_parity.rs` in a separate PR. |
| Cross-repo drift across `Trika` | Execute Phases `0`, `1`, and `2` in independent per-repo PRs with CI gates. |

*Strategic framework waiver:* This document retires obsolete browser games instead of a new product launch. It waives `AGENTS.md` §3 six strategic frameworks and links to [Sharbh Concept](./sharbh.md) and [Venture Strategy](./venture.md).

---

## Alternatives Considered

* **Continue WebGL2 polish (Wave `19`+):** Keeps game routes, but keeps `12` excluded crates and proves zero core engine behavior. Rejected.
* **Keep `*-arcade` and retire only `*-flagship`:** Shrinks code size, but keeps duplicate WebGL2 stacks next to `*-island` and pure-CSS drills. Rejected.
* **Rebuild `1`–`3` asset-backed 3D games:** Improves silhouettes, but breaks static-site byte caps and zero-binary-media rules. Rejected.

---

## Detailed Implementation Plan

### Phase 0: De-Index and `302` Redirect Soak (All `3` Repos)

1. Create `adr/0047-studios.md` (`Status: Proposed`). Run `cargo xtask docs sync` to update `adr/README.md`.
2. Add `1`-hop HTTP `302` redirects for all `127` retired game routes, `/games*` (`sharbh`), and `12` `/play/*` aliases (`shulni`).
3. Remove inbound `<a href>` links to redirect sources across nav, home, hubs, `PERSONA_TRACKS`, `build_llms_txt` (all `38` flagship routes), `render_home_micro_playground`, `"Cookbook: Verify Docs, Citations, and Flagship Budgets"`, `"Launch 6 Arcade Labs"`, and `render_games_arcade` sibling links (`shulni.dev`, `prangri.dev`, `mandrh.dev`).
4. Keep CLI flags and game crates compilable during Phase `0`. Rollback is one `git revert`.

### Phase 1: Site, Verifier, Kata, and Workflow Cleanup plus `302` to `301` Promotion

#### Section A: `Tantrh/sharbh`

* `tools/srx-site/src/cli.rs`: Remove `--flagship-dir` and `--arcade-dir` flags and fields.
* `tools/srx-site/src/routes.rs`: Remove `arcade_game_id`, `flagship_game_id`, `render_games_arcade`, `WEBSITE_HEADERS_PLAY_GAME_BLOCK`, `/assets/{flagship/*,arcade.*,flagship.*}` from `WEBSITE_HEADERS_BASE`, and the `build_gh_pages` call to `render_games_arcade`. Update `UrlResolver`, `render_website_headers`, and `build_llms_txt`. Promote `WEBSITE_REDIRECTS` to `301`. Keep `/contain/replay/*` and `/learn/studio/*`.
* `tools/srx-site/src/theme.rs` and assets: Remove `ARCADE_CSS`, `ArcadeIntegrity`, and `FlagshipAssets`; update `write_theme_and_assets`; delete `tools/srx-site/assets/arcade.css` and `tools/srx-site/assets/flagship.css`.
* `tools/srx-site/src/manifest.rs`: Delete `arcade_*`, `flagship_*`, and `non_arcade_*`; set `schema_version` to `3`.
* `tools/srx-site/src/verify.rs`: Update `verify_website_headers_all`, `is_arcade_route`, `verify_arcade_script_tag`, `verify_flagship_script_tag`, `WalkAcc`, `verify_site_all`, `verify_corpus_propagation`, `check_redirect_source_links`, and `website_headers_mark_hashed_css_stems_immutable`.
* `tools/srx-site/src/learn.rs`: Update `PERSONA_TRACKS` to target `/learn/studio/` and pure-CSS drills.
* Workflows: Update `.github/workflows/ci.yml` (`srx-arcade*`), `.github/workflows/docs.yml` (`srx-arcade*` and `srx-flagship*`), and `.github/workflows/website.yml` (`39` flagship and `6` arcade jobs). Leave `.github/workflows/pages.yml` unchanged (zero game references).

#### Section B: `Tantrh/shulni`

* `crates/sn-site/src/cli.rs`: Remove `--flagship-dir` and `--arcade-dir`.
* `crates/sn-site/src/{lib,routes,verify}.rs` and `tests/integration.rs`: Remove embedded `FLAGSHIP_CSS`, `44` game routes, game CSP blocks, and `BuildOptions` `arcade_dir`/`flagship_dir` fields. Promote `12` `/play/*` aliases and `44` game redirects to `/learn/` (`301`). Keep `ISLAND_WASM_GZIP_HARD_CAP = 307_200`.
* `learn/katas.yaml` and `learn/katas/16..38`: Delete `23` game-mechanic katas (`16` through `38-crater-span-check`); keep `01`–`15`.
* Workflows: Update `.github/workflows/ci.yml`, `.github/workflows/website.yml`, and `.github/workflows/pages.yml` (remove `crates/sn-arcade*` paths). Leave `.github/workflows/docs.yml` unchanged (no game jobs).

#### Section C: `Tantrh/prangri`

* `crates/pn-site/src/prangri/cli.rs`: Remove `--flagship-dir` and `--arcade-dir`.
* `crates/pn-site/src/prangri/routes/{arcade,flagship,flagship_copy,games}.rs`, `routes.rs`, `theme.rs`, and `assets/{arcade,flagship}.css`: Delete `44` game routes and CSS assets; keep `/play/studio/*`.
* `crates/pn-site/src/core/edge/cloudflare.rs`: Remove `44` game CSP blocks and `/assets/flagship*` headers; add `1`-hop `301` redirects to `/play/`.
* `crates/pn-site/src/core/verify.rs` and `core/verify/{assets,site}.rs`: Remove game checks; keep `ISLAND_WASM_GZIP_HARD_CAP = 122_880` and `ISLAND_BOOT_JS_GZIP_HARD_CAP = 4_096`.
* `learn/katas/16..38`: Delete `23` game-mechanic katas (`16-blink-row-clamp` through `38-twin-cannon-hit`); keep `01`–`15`.
* Workflows: Update `.github/workflows/ci.yml` (`pn-arcade*`, `pn-flagship*`), `.github/workflows/website.yml`, and `.github/workflows/pages.yml` (`crates/pn-arcade*` paths). Leave `.github/workflows/docs.yml` unchanged (no game jobs).

*Phase `1` rollback:* Revert the Phase `1` PR to restore routes and `302` redirects before crate deletion.

### Phase 2: Atomic Crate Deletion and Governance Lock (All `3` Repos)

1. Delete all `12` crate directories: `tools/srx-{flagship,arcade}{,-sys}`, `crates/sn-{flagship,arcade}{,-sys}`, and `crates/pn-{flagship,arcade}{,-sys}`. Remove their entries from `[workspace].exclude` in each root `Cargo.toml`.
2. In `sharbh` (`tools/srx-xtask`):
   * Delete `tools/srx-xtask/src/arcade.rs` and `tools/srx-xtask/src/flagship.rs`.
   * Remove `pub mod arcade;` and `pub mod flagship;` from `tools/srx-xtask/src/lib.rs`.
   * Remove `arcade`/`flagship` imports and `print_usage()` entries from `tools/srx-xtask/src/main.rs`.
   * Remove `srx-arcade-sys` and `srx-flagship-sys` from `UNSAFE_DENY_ALLOWLIST` in `tools/srx-xtask/src/validate.rs`.
   * Remove `srx-arcade-sys` only from `TIER2_CRATES` in `tools/srx-xtask/src/tdd.rs` (update `10` to `9`) and `ALLOWED_UNSAFE_LEAF_CRATES` in `crates/srx-verify/src/bench.rs`.
3. Mark `design/flagship.md`, `design/arcade.md`, `design/optics.md`, and `adr/0013-arcade.md` as `Superseded by adr/0047-studios.md`. Set `adr/0047-studios.md` to `Status: Accepted` and run `cargo xtask docs sync`.

*Phase `2` rollback:* Revert the Phase `2` commit to restore the deleted crates.

---

## Verification Plan

* **`sharbh`:**
  * `cargo test --manifest-path tools/srx-island/Cargo.toml`
  * `cargo clippy --manifest-path tools/srx-island/Cargo.toml --target wasm32-unknown-unknown -- -D warnings`
  * `cargo xtask island check`
  * `cargo xtask site build --target website --out target/site && cargo xtask site verify --target website --out target/site`
  * `cargo xtask validate && cargo xtask version check && cargo xtask design check --strict && cargo xtask docs check && cargo xtask docs deferred-check && cargo xtask research check`
  * `git ls-files '*.js'` (must return empty)
* **`shulni`:**
  * `cargo xtask compiler studio-wasm --out target/island && cargo run --release --manifest-path crates/sn-island/Cargo.toml --bin sn-island-boot -- --out target/island/boot.js`
  * `cargo test --manifest-path crates/sn-island/Cargo.toml && cargo test --manifest-path crates/sn-site/Cargo.toml`
  * `cargo clippy --manifest-path crates/sn-island/Cargo.toml --target wasm32-unknown-unknown -- -D warnings`
  * `git ls-files '*.js'` (must return empty)
* **`prangri`:**
  * `cargo test --manifest-path crates/pn-island/Cargo.toml && cargo test --manifest-path crates/pn-island-sys/Cargo.toml`
  * `cargo clippy --manifest-path crates/pn-island/Cargo.toml --target wasm32-unknown-unknown -- -D warnings`
  * `cargo test --manifest-path crates/pn-site/Cargo.toml`
  * `git ls-files '*.js'` (must return empty)
* **Live HTTP probes:** Probe all `127` retired game routes (`39` in `sharbh`, `44` in `shulni`, `44` in `prangri`). Confirm HTTP `302` in Phase `0` and HTTP `301` in Phase `1` with a `1`-hop `Location` to `/learn/` or `/play/`. Confirm HTTP `200` with `script-src 'none'` on `sharbh`'s `6` live drill routes (`/learn/play/{cedar,undo,tokens,lattice,swarm,voice}/`) and exact CSP headers on `/learn/studio/`, `/play/studio/`, and `/contain/replay/`.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` policy semantics ground `srx-island` subset rules and the deferred host parity test. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder least privilege supports removal of `12` unused game crates and `script-src 'none'`. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `adopt` | [editor](../research/editor.md) | Miller response-time bounds ground fast studio feedback and `0 Hz` idle pacing. |
| [`10.1109/tvcg.2009.113`](https://doi.org/10.1109/tvcg.2009.113) | `adopt` | [editor](../research/editor.md) | Machado CVD matrices ground color-vision-deficiency checks inside `pn-island`. |

---

*Remediated from consolidated EGM review (`8e09bae4d`).*
