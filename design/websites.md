# Five-Website Polish, Parity, and Zero-JS Architecture

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** 2026-12-29
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Scope:** `sharbh.dev`, `prangri.dev`, `shulni.dev`, `mandrh.dev`, `tantrh.com`

## Overview

This document specifies the overhaul for five standalone static websites: `sharbh.dev`, `prangri.dev`, `shulni.dev`, `mandrh.dev`, and `tantrh.com`. Each site uses an independent pure-Rust generator (`srx-site`, `pn-site`, `sn-site`, `mn-site`, and `tn-site`) with zero cross-repository Cargo dependencies.

The design fixes five verified defects: tall hero stacks, divergent widget padding and selectors, JavaScript on Tier-1 routes, poor Light-mode contrast, and cache skew across repositories.

## The Problem

1. **Tall hero stacks.** All four product sites show three CTAs above the interactive stage. On `sharbh.dev`, the primary CTA (`Attack vs. Contain`) duplicates the first stage tab directly below it. Two-sentence leads and `.hero-lanes` push the stage below `800px` at `1280x800`. On narrow viewports (`< 760px`), `.hero-lanes` clips horizontally.
2. **Widget drift and dead padding literals.** Each repository maintains forked widget CSS (`.btn-primary` vs. `.btn--primary`, `.ade-stage` vs. `.stage-frame`, `.cli-strip-label` vs. `.cli-label`, `<main id="content">` vs. `<main id="main">`). Corner radii and hover lifts differ across sites. Several base rules retain dead padding literals (`0.85rem`–`1.25rem`) overridden later in the same file (`srx-site/assets/tokens.css`, `pn-site/assets/tokens.css`, `sn-site/assets/base.css`, `mn-site/assets/base.css`). Shared `.container .nx-*` normalizers sit duplicated across all four checked repositories.
3. **JavaScript on Tier-1 routes.** Tier-1 routes load synchronous `prefs.js` (`~560 B`) before `<header>`, yet site copy claims `0 B JS`. The four checked crates differ on size caps, compression determinism (`mn-site` uses `Compression::default()`), and forbidden-token checks.
4. **Light-mode contrast and dense subpages.** Current stacked `58%` radial and `42%` linear Light-mode scrims allow `24.36%` of `foundry-hero.jpg` to show at `(50%, 34%)`. Over `#000000` pixels, `#FFFFFF` drops to `#C1C1C1`, which fails WCAG `4.5:1` for muted inks. The photo also sits behind dense reference tables (`/docs/`, `/tools/`, `/reference/`).
5. **Cache skew, missing governance, and UX gaps.** Mutable `?v=` query strings allow cached CSS to pair with fresh HTML. Desktop headers hold seven utility controls with internal IDs (`F4`, `SEAM-04`). Compact mobile controls fall below `44x44px`. No shared parity contract exists, `mn-site` lacks a `check` subcommand, and `/investors/` redirect checks are undocumented.

## Goals

* **Hero fold (`1280x800`).** Place the dual Light/Dark brand mark (`64x64px`), status badge, two-line `H1`, one-sentence lead (`<= 22` words), and max two CTAs above the stage. Give the primary CTA a label different from the first `.stage-tab`. Dock one `user-select: all` CLI command inside `.stage-topbar` on developer-tool sites at `0px` added height. Place `.hero-lanes` below `800px` with `flex-wrap: wrap` and `overflow-wrap: anywhere`.
* **One shared locked stylesheet.** Merge shared widget rules into `nx.css` and extract it as `assets/nx.<sha12>.css` across all five sites. Use `--nx-*` spacing tokens, pill buttons and tabs (`--nx-r-pill`), and uniform hover transitions. Delete dead overridden padding literals in site-local CSS.
* **Zero JS on Tier-1 routes.** Remove `prefs.js` and enforce `script-src 'none'` on all Tier-1 routes. Keep `enhance.js` unshipped (it does not exist today). Preserve explicit Sandbox route exceptions with `! Content-Security-Policy` detach syntax. Bake CVD separability into default palettes, use OS media queries for persistence, and label remaining `:has()` controls `This page only`.
* **Bounded, immutable CSS.** Cap `site.<sha12>.css` at `<= 32 KiB` gzipped and `nx.<sha12>.css` at `<= 12 KiB` gzipped using deterministic gzip (`mtime(0)`, `os(0)`, `Compression::best()`). Serve `Cache-Control: no-cache, must-revalidate` on `/*` and `immutable` strictly on `<name>.<sha12>.css` paths.
* **Contrast without scrim solvers.** Omit `foundry-hero.jpg` in Light mode and on dense reading subpages. Keep solid `var(--bg)` behind hero text lanes. Reuse `tools/srx-docgen/src/tokens.rs` for WCAG and CVD checks in Sharbh.
* **Touch targets and compact headers.** Keep three header utility items: `Light | System | Dark` switch, `Appearance` popover, and GitHub link. Reserve `min-height: 44px` for block links and pills. Expand hit zones on compact inline controls via `::after` so `375x812` layouts do not wrap excessively.
* **Minimal cross-repo parity.** Store authoritative `site-parity.yaml` and `nx.css` in `Tantrh/tantrh` and vendor read-only copies into sibling repositories. Inspect emitted artifacts directly in umbrella CI. Keep `/investors/` on `tantrh.com` with `301` redirects from the four product sites. Keep `/about/` and `/security/` product-scoped.

## Non-Goals

* Client-side JavaScript on Tier-1 routes (`prefs.js`, `enhance.js`, `localStorage`).
* Cross-repository Cargo workspace or path dependencies.
* SPA routers, telemetry, inline `style=`, inline scripts, or `<form>` elements on Tier-1 routes.
* Photographic backdrops behind dense reference tables (`/docs/`, `/tools/`, `/crates/`, `/waves/`, `/gates/`, `/reference/`, `/matrix/`).
* Local `/investors/` HTML on product repositories, or CLI strips on `tantrh.com`.
* Refactoring `mandrh/crates/mn-site/src/lib.rs` (4,986 lines) inside this overhaul. Track that split as a separate prerequisite PR.
* Automated multi-repository wave-rollout CLI tooling or CSS collision scanners beyond `@keyframes` uniqueness.

## Open Questions

None. Milestone `M0` captured the `Tantrh/tantrh` baseline and all five post-strip CSS gzip baselines (see table below).

## Critical User Journeys (CUJs)

### CUJ 1: Evaluator Hero Inspection and Command Selection (`1280x800`)

* **Given:** A developer opens `sharbh.dev`, `prangri.dev`, `shulni.dev`, or `mandrh.dev` at `1280x800` and `Normal` density with JavaScript disabled.
* **When:** The initial HTML and CSS render.
* **Then:** The mark, badge, two-line `H1`, one-sentence lead, max two CTAs, and `.stage-shell` with a docked `user-select: all` CLI command all fit above `800px`. Zero horizontal clipping occurs. Single-click selection highlights the CLI command for clipboard copy. `.hero-lanes` sits below `800px`.

### CUJ 2: Cross-Site Widget Parity

* **Given:** A visitor navigates across `sharbh.dev`, `prangri.dev`, `shulni.dev`, `mandrh.dev`, and `tantrh.com`.
* **When:** The visitor inspects cards, buttons, pills, tabs, popovers, rails, code frames, proof receipts, and alerts.
* **Then:** All five sites load the same byte-identical `assets/nx.<sha12>.css`. Pill geometry, padding ratios, and hover transitions match across sites. `Compact` and `Comfortable` toggles scale spacing consistently on the active page.

### CUJ 3: Zero-JS Tier-1 Isolation and Sandbox Preservation

* **Given:** A visitor loads any Tier-1 route with OS dark mode active, then opens `/contain/replay/`, `/learn/studio/`, `/learn/play/cedar/`, or `/play/`.
* **When:** The browser checks response headers and executes navigation.
* **Then:** Tier-1 routes return zero `<script>` tags, `tier1_js_bytes == 0`, and `Content-Security-Policy` with `script-src 'none'`. OS `prefers-color-scheme` persists across pages. Page-local `:has()` controls carry a `This page only` label. Sandbox routes emit exactly one detached `Content-Security-Policy` header and load normally.

### CUJ 4: Mobile Touch Targets and Light-Mode Contrast (`375x812`)

* **Given:** A mobile visitor opens any site at `375x812` with coarse pointer input and Light polarity.
* **When:** The visitor reads hero copy, dense subpages, and uses index or carousel controls.
* **Then:** Hero and subpages omit `foundry-hero.jpg` in Light mode. Text over `var(--bg)` meets WCAG `>= 4.5:1` contrast (default palettes meet Machado 2009 CVD separation with non-color cues). Block rows and pills have `min-height: 44px`. Compact inline controls use expanded `::after` hit zones without wrapping `.az-link` into four rows.

### CUJ 5: Parity Verification, Redirects, and Atomic Rollback

* **Given:** A maintainer edits CSS or routes in one repository.
* **When:** Standalone `cargo test`, the site `check` command, and umbrella CI run.
* **Then:** The repository builds offline with zero cross-repo Cargo dependencies. Umbrella CI inspects emitted `_headers`, `_redirects`, `assets/*.css`, and `build-manifest.json` directly against `site-parity.yaml`. Product sites redirect `/investors` and `/investors/*` with `301` to `https://tantrh.com/investors/`, while `tantrh.com` serves `200`. Immutable hashed filenames keep rollback atomic.

## Milestones (M0–M5)

| Milestone | Scope | Exit Gate |
| :--- | :--- | :--- |
| **M0 — Baseline** | Clone `Tantrh/tantrh` `origin/main`; record exact `tn-site` file paths, post-strip gzip sizes across all five sites, and current `nx.css` SHA-256 (`2c81960d...`). | Baseline table committed; archetype split deferred or justified by measured bytes. |
| **M1 — Tooling & Hashing** | Port `strip_css_comments_and_blank_lines` to `pn`/`sn`/`mn`; fix deterministic gzip in `mn-site`; switch FNV-1a `?v=` hashes (`srx-site/src/lib.rs`, `pn-site/src/core/url.rs`) to `<name>.<sha12>.css`; fix `srx-site` `prune_unreferenced_brand_assets` dynamic scan; add `mn-site check`; update `build-manifest.json` schema. | Zero visual change; standalone `cargo test` and `check` pass on all five repositories. |
| **M2 — Unified `nx.<sha12>.css`** | Merge canonical widget rules and 5-domain header comments into `nx.css`; extract `assets/nx.<sha12>.css` from `site.<sha12>.css`; remove duplicate widget rules and `.container .nx-*` overrides from all five site-local stylesheets; eject `ARCADE_CSS` where needed to stay `<= 32 KiB`; lock new `nx_css_sha256` in `site-parity.yaml`. | Single `nx_css_sha256` locked; zero site-local redefinitions of canonical widget selectors. |
| **M3 — Zero-JS & CSP** | Remove `prefs.js` emission and `<script>` tags on Tier-1 routes; update `_headers` (`/*` `script-src 'none'`, `no-cache`), `! Content-Security-Policy` Sandbox blocks, and `GH_PAGES_CSP`; migrate `prefs.js` verifier checks and tests to `js=0`; label `:has()` controls `This page only`. | `tier1_js_bytes == 0`; zero `<script>` tags on Tier-1 routes; Sandbox routes serve one CSP header. |
| **M4 — Hero, Contrast & Mobile** | Reduce CTAs from 3 to 2 with distinct primary label; shorten lead to `<= 22` words; dock `user-select: all` CLI in `.stage-topbar`; move `.hero-lanes` below `800px`; consolidate header utilities; omit `foundry-hero.jpg` in Light mode and dense subpages; apply `44px` coarse-pointer rules (`::after` on inline controls); update copy to `0 B JS · 0 B telemetry · 0 B third-party JS`. | Hero, contrast (`srx-docgen::tokens`), dangling-selector, and `375x812` layout checks pass. |
| **M5 — Parity Gate & Canary** | Enable umbrella CI workflow in `Tantrh/tantrh`; deploy canary preview (`sharbh.dev`); verify live headers, CSP counts, Light/Dark themes, and redirects; promote remaining four sites. | Zero drift across all five emitted artifact sets; atomic rollback confirmed. |

### M0 Baseline Measurements (Captured on `origin/main`)

| Site | Commit | `nx.css` SHA-256 | `site.css` (Raw / Gz) | `themes.css` (Raw / Gz) | `prefs.js` (Raw / Gz) | JSON-LD `<script>` | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `sharbh.dev` | `ce1727e28` | `2c81960d82fc...` (embedded) | `178,413 B` / `30,350 B` | `23,530 B` / `3,950 B` | `632 B` / `364 B` | Yes (`<head>`) | Also emits `pitch.css` (`4,174 B` gz), `studio.css` (`8,962 B` gz). |
| `prangri.dev` | `c6f179a` | `d9f08b1b47aa...` (embedded) | `149,262 B` / `26,503 B` | `22,750 B` / `3,893 B` | `568 B` / `339 B` | Yes (`<head>`) | Source is `crates/pn-web/src/components.css`; 1-line comment drift vs. `nx.css`. |
| `shulni.dev` | `de170ff` | `2c81960d82fc...` (embedded) | `157,830 B` / `27,378 B` | `22,846 B` / `3,893 B` | `563 B` / `336 B` | Yes (`<head>`) | Embedded `nx.css`; extraction frees `~5.1 KiB` gz. |
| `mandrh.dev` | `7908ccb` | `2c81960d82fc...` (embedded) | `100,062 B` / `17,480 B` | `22,816 B` / `3,872 B` | `561 B` / `326 B` | Yes (`<head>`) | Embedded `nx.css`; extraction frees `~5.1 KiB` gz. |
| `tantrh.com` | `c9ab5e7` | `2c81960d82fc...` (separate) | `60,240 B` / `11,210 B` | None | `555 B` / `318 B` | Yes (`<head>`) | Static `site/` + zero-dep Rust verifier `crates/tn-site/src/main.rs`; no `build-manifest.json` yet. |

Key M0 findings:
* Every site stays well under `32 KiB` gzipped for `site.<sha12>.css` after extracting `nx.<sha12>.css` (`5,166 B` gz); no additional archetype CSS split is required.
* All five sites embed inert `<script type="application/ld+json">` inside `<head>`; Tier-1 verifiers must exempt strictly `<head>` JSON-LD blocks.
* `srx-docgen/src/narrative.rs` requires `tertiary_label` and `tertiary_href` in `brand/narrative.yaml`; keep those keys and stop rendering the third CTA in `srx-site/src/routes.rs`.
* `prangri/crates/pn-web/src/components.css` differs from `nx.css` solely on line 1 (comment header).
* `Tantrh/tantrh` already ships `crates/tn-site/src/main.rs` (`check` and `stage-fonts` subcommands) and `.github/workflows/deploy.yml` (Cloudflare Pages `tantrh-web`).

## Technical Plan (Architecture)

### 1. Standalone Multi-Repo Parity Topology

Each repository builds independently with zero cross-repo Cargo dependencies. `Tantrh/tantrh` owns `site-parity.yaml` and `nx.css`. Sibling repositories vendor read-only copies for offline checks. Umbrella CI downloads or fetches each site's built artifacts and validates them directly against `site-parity.yaml`.

```mermaid
flowchart TD
    T["Tantrh/tantrh (Canonical)"] --> P["site-parity.yaml"]
    T --> N["nx.css (Single SHA-256 Lock)"]
    N -. "read-only vendor" .-> R1["srx-site (sharbh.dev)"]
    N -. "read-only vendor" .-> R2["pn-site (prangri.dev)"]
    N -. "read-only vendor" .-> R3["sn-site (shulni.dev)"]
    N -. "read-only vendor" .-> R4["mn-site (mandrh.dev)"]
    N -. "read-only vendor" .-> R5["tn-site (tantrh.com)"]
    R1 --> A1["sharbh.dev artifacts"]
    R2 --> A2["prangri.dev artifacts"]
    R3 --> A3["shulni.dev artifacts"]
    R4 --> A4["mandrh.dev artifacts"]
    R5 --> A5["tantrh.com artifacts"]
    P --> CI["Umbrella CI Artifact Gate"]
    A1 --> CI
    A2 --> CI
    A3 --> CI
    A4 --> CI
    A5 --> CI
```

`nx` denotes the shared cross-site UI layer (`nx.css` stylesheet, `nx.rs` Rust helper, `--nx-*` CSS custom properties). Product taxonomy slugs map as: `/tools/` (`sharbh.dev`), `/crates/` (`prangri.dev`), `/waves/` (`shulni.dev`), and `/gates/` (`mandrh.dev`).

### 2. CSS Cascade, Extracted `nx.<sha12>.css`, and Immutable Caching

Every generator emits stylesheets with a deterministic 12-character lowercase SHA-256 hex filename hash (`<name>.<sha12>.css`). This replaces FNV-1a `?v=` strings in `srx-site/src/lib.rs` and `pn-site/src/core/url.rs` (`sn-site` already uses SHA-256).

Tier-1 `<head>` loads stylesheets synchronously in unlayered order:

1. `assets/site.<sha12>.css` — comment-stripped `@font-face` rules, palette tokens, and site layout (`<= 32 KiB` gzipped).
2. `assets/themes.<sha12>.css` — 12 community themes (custom properties only, zero selector overrides on `nx.css`).
3. `assets/nx.<sha12>.css` — single extracted, byte-identical, SHA-256-locked shared widget and layout stylesheet (`<= 12 KiB` gzipped).
4. Optional route-archetype CSS (only split beyond `ARCADE_CSS` if `M0` post-strip measurements exceed `32 KiB`): `arcade.<sha12>.css` (interactive 3D demos), `flagship.<sha12>.css` (3D flagship games), `studio.<sha12>.css` (theme studio), `pitch.<sha12>.css` (investor deck), and `docs.<sha12>.css` (documentation).

`_headers` uses Cloudflare Pages syntax:

* `/*`: `Cache-Control: no-cache, must-revalidate` (covers clean URLs `/`, `/docs/`, and `/build-manifest.json`).
* `/assets/*.css` (all `<name>.<sha12>.css`): `! Cache-Control` then `Cache-Control: public, max-age=31536000, immutable`.
* `/install.sh` and `/install.ps1` (`srx-site`): keep explicit `Cache-Control: no-cache, must-revalidate`.
* All five sites emit `Referrer-Policy: strict-origin-when-cross-origin`, `X-Frame-Options: DENY`, `X-Content-Type-Options: nosniff`, `Cross-Origin-Opener-Policy: same-origin`, `Strict-Transport-Security: max-age=31536000`, and `Permissions-Policy`. (Aligning `mn-site` from `no-referrer` keeps outbound link referrers consistent across Tantrh domains.)

Unhashed directories (`/assets/fonts/*`, `/assets/islands/*`, `/assets/flagship/*`) keep existing rules only if filenames are immutable; otherwise remove `immutable` in `M3`.

### 3. Single Shared `nx.css` Widget Contract

`nx.css` owns canonical styles for: `.card`, `.card-link`, `.nx-bento-card`, `[popover]`, `.pop-head`, `.pop-close`, `.rail-cell`, `.code-frame`, `.code-head`, `.code-frame pre`, `.proof-receipt`, `.proof-receipt-body`, `.alert`, `.table-scroll`, `.stage-shell`, `.stage-topbar`, `.stage-tab`, `.stage-panes`, `.btn`, `.btn-primary`, `.btn-sm`, `.btn-row`, `.status-pill`, `.badge-pill`, `.filter-pill`, `.hero-badge`, `.stack-slab`, `.term-cinema`, and `.container .nx-*` normalizers.

Spacing runs strictly through `--nx-*` density tokens (no hardcoded literals in site-local CSS):

| Widget Selector | `Compact` Token | `Normal` Default | `Comfortable` Token | Note |
| :--- | :--- | :--- | :--- | :--- |
| `.card`, `.card-link`, `.nx-bento-card` | `0.24rem 0.40rem` | `0.38rem 0.58rem` | `0.62rem 0.90rem` | `-2px` hover lift, border shift |
| `[popover]` | `0.42rem 0.52rem` | `0.60rem 0.72rem` | `0.80rem 0.96rem` | `.pop-head` `padding-bottom: 0.35rem` |
| `.pop-close` | `0.14rem 0.42rem` | `0.20rem 0.50rem` | `0.26rem 0.58rem` | `--nx-r-pill` |
| `.rail-cell` | `0.24rem 0.36rem` | `0.36rem 0.50rem` | `0.54rem 0.72rem` | `33%–64%` tighter vs. old `1rem` rules |
| `.code-frame pre`, `.term-cinema` | `0.32rem 0.44rem` | `0.45rem 0.60rem` | `0.64rem 0.82rem` | Single inner pad |
| `.proof-receipt > summary` | `0.26rem 0.44rem` | `0.38rem 0.60rem` | `0.52rem 0.76rem` | Single row pad |
| `.proof-receipt-body` | `0.28rem 0.44rem` | `0.42rem 0.60rem` | `0.58rem 0.76rem` | Zero nested double-padding |
| `.alert`, `.stack-slab` | `0.32rem 0.48rem` | `0.45rem 0.65rem` | `0.64rem 0.86rem` | Shared card border |
| `.stage-shell` | `0.24rem 0.32rem` | `0.35rem 0.45rem` | `0.52rem 0.66rem` | `.stage-panes` `padding: 0` |
| `.btn` | `0.18rem 0.48rem` | `0.26rem 0.62rem` | `0.36rem 0.78rem` | `--nx-r-pill`, `-1px` hover lift |
| `.apple-hero .btn`, `.hero-actions .btn` | `0.24rem 0.60rem` | `0.32rem 0.76rem` | `0.42rem 0.92rem` | `--nx-r-pill` |
| `.btn-sm` | `0.14rem 0.38rem` | `0.18rem 0.48rem` | `0.24rem 0.60rem` | `--nx-r-pill` |
| `.btn-row` | `gap: 0.32rem` | `gap: 0.42rem` | `gap: 0.56rem` | Single margin rhythm |
| `.status-pill`, `.badge-pill`, `.filter-pill` | `0.14rem 0.42rem` | `0.18rem 0.55rem` | `0.24rem 0.68rem` | `--nx-r-pill` |
| `.stage-tab` | `0.18rem 0.52rem` | `0.24rem 0.66rem` | `0.32rem 0.80rem` | `--nx-r-pill` |

Ownership enforcement replaces the brittle `>= 0.75rem` padding lint: site-local stylesheets (`site.css`, `tokens.css`, `base.css`) must not redefine canonical widget selectors, corner radii, or hover transforms. Umbrella CI verifies `nx.<sha12>.css` SHA-256 directly on emitted bytes.

Normalize selector names across all five repositories: `.btn-primary` (from `.btn--primary`), `.stage-shell` / `.stage-topbar` / `.stage-tab` / `.stage-panes` (from `.ade-stage` / `.ade-topbar` / `.ade-tab` / `.stage-frame`), `.cli-strip-label` (from `.cli-strip-lbl` / `.cli-label`), and `<main id="content">` (from `<main id="main">`).

### 4. Route Tiers, Zero-JS Tier-1 CSP, and Sandbox Exceptions

`Tier-1` denotes static marketing, documentation, catalog, and reference routes (`/*` minus Sandbox exceptions). `Sandbox` denotes isolated client-side verification or WebAssembly playground routes.

| Route Pattern | Repo(s) | Tier | CSP (`script-src`) | Header Mechanism |
| :--- | :--- | :--- | :--- | :--- |
| `/*` (plus `GH_PAGES_CSP` meta) | All 5 | Tier-1 | `script-src 'none'` (`object-src 'none'`) | Base `_headers` + meta tag |
| `/learn/play/*` (6 drills + 24 flagship games) | `srx-site` | Sandbox | `script-src 'self' 'wasm-unsafe-eval'` | `! Content-Security-Policy` |
| `/learn/studio/*` (`WEBSITE_HEADERS_ISLAND_BLOCK`) | `srx-site` | Sandbox | `script-src 'self' 'wasm-unsafe-eval'` | `! Content-Security-Policy` |
| `/contain/replay/*` (`WEBSITE_HEADERS_REPLAY_BLOCK`) | `srx-site` | Sandbox | `script-src 'self'; img-src 'self' blob:` | `! Content-Security-Policy` |
| `/play/*` | `pn-site`, `sn-site`, `mn-site` | Sandbox | `script-src 'self' 'wasm-unsafe-eval'` | `! Content-Security-Policy` |

All five generators remove `assets/prefs.js` and emit zero `<script>` tags on Tier-1 routes (JSON-LD `<script type="application/ld+json">` stays exempt only as inert data if used; confirm per site in `M0`). Every Sandbox path requires `! Content-Security-Policy` so browsers receive exactly one CSP header rather than intersecting `'none'`.

Cross-page polarity uses OS `prefers-color-scheme`. Default Light and Dark palettes embed Machado (2009) CVD separability and non-color glyph cues so accessibility never resets on navigation. Manual Light/Dark, 12 palettes (`#pal-nord`, `#pal-dracula`, etc. via hidden radio inputs and `:has(:checked)` — not URL `:target`), density, visual-effects (`FX`), and CVD overrides apply to the active page and show a `This page only` label. Add `@media (prefers-reduced-motion: reduce)` guards on `@view-transition`, `linear(...)` easing functions, and scroll-driven animations. Add `@supports` fallbacks for `interpolate-size: allow-keywords` and `@view-transition`.

Copy updates to `0 B JS · 0 B telemetry · 0 B third-party JS` on Tier-1 routes.

### 5. Hero Fold Contract and Header Consolidation (`1280x800`)

The homepage hero fits inside `736px` below the `64px` sticky header at `Normal` density:

1. Dual Light/Dark SVG brand mark (`64x64px`, swapped via `:has()` and `prefers-color-scheme`).
2. Status badge pill.
3. Two-line max `H1` (exact `clamp()` tuned per headline length in `M4`).
4. One-sentence lead (`<= 22` words).
5. Primary `.btn-row` with max two CTAs (primary CTA label differs from the first `.stage-tab`).
6. `.stage-shell` visible above `800px` with its tab bar and opening pane header visible. On the four developer-tool sites, one compact `user-select: all` CLI command sits inside the left slot of `.stage-topbar` (`white-space: nowrap; overflow-x: auto`, stacks cleanly below `760px`). `tantrh.com` omits the CLI command.

Move `.hero-lanes`, `.hero-sublink`, `.telemetry-rail`, and `.proof-receipt` below `800px`. Consolidate header utilities to three controls: `Light | System | Dark` switch, `Appearance` popover (no internal IDs such as `F4` or `SEAM-04`), and GitHub icon link.

### 6. Light-Mode Contrast and Mobile `44px` Touch Targets

* **Light-mode hero:** Omit `foundry-hero.jpg` in Light mode and behind dense subpages (`/docs/`, `/tools/`, `/crates/`, `/waves/`, `/gates/`, `/reference/`, `/matrix/`). Render solid `var(--bg)` behind hero text lanes in Light mode. That eliminates composited scrim math and five-repo contrast solvers. Reuse `tools/srx-docgen/src/tokens.rs` inside Sharbh for base token and CVD contrast checks.
* **`mn-site` backdrop rules:** `mandrh/crates/mn-site/assets/base.css` already hides `.page-backdrop, .hero-bg` for `#morph-f0/f1/f2` (visual-fidelity radio toggles), `prefers-contrast: more`, `prefers-reduced-transparency: reduce`, and `forced-colors: active`. Verify retention in `M4`; no port is required.
* **Coarse-pointer targets (`@media (pointer: coarse)`):** Apply `min-height: 44px` to block links and pills (`.doc-nav-list a`, `.doc-toc a`, `.footer-col a`, `.btn`, `.filter-pill`, `.stage-tab`, `.pop-close`, `.pause-btn`, `.ms-check-btn`, `.nx-studio-btn`). Expand hit zones on compact inline controls (`.az-link`, `.carousel-btn`, `.carousel-dot`, `.h-anchor`) using `position: relative` and `::after` (or horizontal scroll for `.az-link`).

### 7. Minimal `site-parity.yaml` and Direct Artifact Gate

Keep `site-parity.yaml` small (cross-site invariants only, zero self-attested booleans). No YAML parser crate exists in the four checked `Cargo.toml` files; umbrella CI reads `site-parity.yaml` with a dedicated pure-Rust check in `Tantrh/tantrh` (zero ad-hoc Python/Node scripts). Local `cargo test` verifies embedded constants and `nx.css` SHA-256 directly.

```yaml
schema_version: 1
nx_css_sha256: "<locked-in-m2>"
site_css_gzip_cap_bytes: 32768
nx_css_gzip_cap_bytes: 12288
tier1_js_bytes: 0
tier1_csp_script_src: "'none'"
referrer_policy: "strict-origin-when-cross-origin"
route_ownership:
  investors:
    owner: "tantrh.com"
    product_redirect: 301
  about:
    owner: "per-site"
  security:
    owner: "per-site"
```

Umbrella CI inspects emitted artifacts directly (`build-manifest.json`, `_headers`, `_redirects`, `assets/*.css`, HTML):

* `nx.<sha12>.css` SHA-256 matches `nx_css_sha256`.
* `site.<sha12>.css` `<= 32 KiB` gzipped and `nx.<sha12>.css` `<= 12 KiB` gzipped (deterministic `mtime(0)`, `os(0)`, `Compression::best()`).
* Tier-1 HTML contains zero `<script>` tags (except inert `application/ld+json` if approved), zero inline `style=`, zero `<form>`, and zero `"Zero-JS ... prefs.js"` contradictions (narrowed regex avoids flagging `"zero localStorage"`).
* `_headers` enforces `script-src 'none'` on `/*`, `! Content-Security-Policy` on Sandbox paths, `no-cache, must-revalidate` on `/*`, and `immutable` strictly on `<name>.<sha12>.css`.
* `_redirects` maps `/investors` and `/investors/*` to `https://tantrh.com/investors/` (`301`) on all four product sites; `tantrh.com` emits `/investors/index.html`.
* Combined `@keyframes` names are unique across loaded stylesheets, and zero `url(data:...)` URIs appear under `img-src 'self'`.

`build-manifest.json` bumps to `schema_version: 2` (adds `nx_css_sha256`, `tier1_js_bytes`, `css_assets[]` sorted lexicographically by `path`, removes self-attested booleans and legacy `prefs_*` fields).

## Alternatives Considered

### Alternative A: Keep `prefs.js` (`<= 1 KiB`) or Add `enhance.js` (`<= 3 KiB`)

* **Pros:** Persists manual theme, palette, density, and CVD choices across page loads.
* **Cons:** Breaks zero-JS on Tier-1 routes, retains parser-blocking script loads and SRI skew, leaves `"0 B JS"` copy contradictory.
* **Decision:** Rejected for Tier-1 routes. Strict `0 B JS` keeps Tier-1 attack surface minimal and aligns copy with network bytes. Default CVD-safe palettes offset the lack of `localStorage` persistence.

### Alternative B: Dual Locked Shared Files (`nx.css` + `widgets.css`)

* **Pros:** Leaves `nx.css` hash untouched initially.
* **Cons:** Adds dual SHA-256 lock choreography, an extra `<link>` request, and leaves `nx.css` header comments stale.
* **Decision:** Rejected. Merging shared widget rules into one extracted `assets/nx.<sha12>.css` uses one lock hash, frees `site.css` headroom, and updates header comments in one pass.

### Alternative C: Parameterized `86–92%` Light-Mode Scrims and Five-Repo Compositing Solvers

* **Pros:** Keeps `foundry-hero.jpg` faintly visible (`8–14%`) behind Light-mode text.
* **Cons:** `#FFFFFF` at `86%` over `#000000` composites to `#DBDBDB`, dropping `#767676` muted ink from `4.54:1` to `3.28:1` (`3.81:1` at `92%`). Requires five duplicated worst-case compositing solvers.
* **Decision:** Rejected. Omitting `foundry-hero.jpg` in Light mode and behind dense subpages guarantees `var(--bg)` contrast directly with zero solver duplication.

### Alternative D: Literal `padding* >= 0.75rem` Regex Linter Across Five Repositories

* **Pros:** Flags large raw literals automatically.
* **Cons:** Contradicts `Comfortable` padding values (`0.80rem`–`0.96rem`), trips on valid `var(--nx-pad-card, 1.25rem)` fallbacks, misses `em`/`calc()` bypasses, and duplicates parser logic five times.
* **Decision:** Rejected. Enforce ownership structurally via `--nx-*` tokens inside single locked `nx.<sha12>.css` and ban site-local redefinitions of canonical widget selectors.

### Alternative E: Split `mn-site/src/lib.rs` (4,986 Lines) Inside This Overhaul

* **Pros:** Cleans up a large monolith early.
* **Cons:** Widens blast radius and mixes structural refactoring with cross-site CSS/CSP changes.
* **Decision:** Deferred to a separate prerequisite PR. Keep only `mn-site check` in scope here.

---

## Non-Functional Requirements

* **Security & Privacy:** Tier-1 routes ship `0 B JS`, `script-src 'none'`, `object-src 'none'`, zero inline `style=`, zero `<form>`, zero telemetry. Sandbox routes keep isolated `! Content-Security-Policy` headers.
* **Performance & Determinism:** `site.<sha12>.css <= 32 KiB` gzipped, `nx.<sha12>.css <= 12 KiB` gzipped (`mtime(0)`, `os(0)`, `Compression::best()`). Clean URLs use `no-cache, must-revalidate`; hashed CSS uses `max-age=31536000, immutable`.
* **Accessibility:** Base palettes meet WCAG `>= 4.5:1` contrast (normal text and muted inks) and Machado (2009) CVD separability with non-color cues. Coarse-pointer controls meet `44x44px` hit areas without mobile wrapping blow-out.
* **Rollout & Rollback:** Execute Milestones `M0`–`M5` sequentially. Canary `sharbh.dev` first before promoting the remaining four sites. Immutable `<name>.<sha12>.css` filenames make rollback atomic.

## Risks & Mitigations

| Risk | Mitigation | Gate / Owner |
| :--- | :--- | :--- |
| Overlapping CSP headers disable WASM/replay routes | Emit `! Content-Security-Policy` on every Sandbox block; assert exactly one CSP header per route. | `M3` / `M5` canary check |
| `#cvd-safe` or theme resets on every link click | Bake CVD separability and non-color cues into default palettes; drive persistence from OS media queries; label `:has()` `This page only`. | `M3` / `M4` |
| In-flight requests hit `404` on old `<sha12>.css` mid-deploy | Atomic CDN deploy swap on Cloudflare Pages; canary-verify old-to-new transition. | `M5` |
| Unhashed directories poisoned by `immutable` header | Apply `immutable` strictly to `<name>.<sha12>.css` (and content-hashed asset dirs only). | `M3` `_headers` audit |
| Vendored `site-parity.yaml` / `nx.css` drifts silently | Umbrella CI checks emitted `nx.<sha12>.css` SHA-256 and `site-parity.yaml` against `Tantrh/tantrh` directly. | `M5` umbrella CI |
| Permanent `301` cache on `/investors/` redirects | Verify destination `https://tantrh.com/investors/` returns `200` before `M5` promotion. | `M5` |

---

## Detailed Implementation Plan

Execute Milestones `M0`–`M5` in order. Confirm exact `Tantrh/tantrh` paths in `M0` before editing `tn-site`.

### Target Files to Create/Modify

#### A. Canonical Repository (`Tantrh/tantrh`)

1. `site-parity.yaml` (Create) — Minimal canonical parity contract (Section 7 schema).
2. `site/assets/nx.css` (Modify in `M2`) — Merge canonical widget rules and `--nx-*` tokens; update header comments to list all five domains.
3. `site/assets/site.css`, `site/assets/prefs.js` (Delete), `site/_headers`, `site/_redirects`, `site/*.html` & `site/*/index.html`, and `crates/tn-site/src/main.rs` (Modify) — Remove `prefs.js` and its `<script>` tags, switch `site/_headers` to `script-src 'none'` and `no-cache, must-revalidate` on `/*` (`immutable` on `<name>.<sha12>.css`), emit `<name>.<sha12>.css` (incl. `nx.<sha12>.css` hash rename in `stage-fonts`), emit `build-manifest.json` (`schema_version: 2`), omit `foundry-hero.jpg` in Light mode and dense subpages, remove forked widget rules, keep `tantrh.com` free of CLI commands, keep `/investors/index.html`, and update `tn-site` `check` (`strip_allowed_scripts`) to forbid `prefs.js` while keeping `<head>` `application/ld+json`.
4. `.github/workflows/parity.yml` (Create in `M5`) — Pure-Rust umbrella parity gate inspecting emitted artifacts from all five sites.

#### B. Sharbh (`Tantrh/sharbh`)

5. `tools/srx-site/assets/nx.css` & `tools/srx-site/src/nx.rs` (Modify in `M2`) — Vendored copy matching `Tantrh/tantrh` `nx.css` and 5-domain header comment.
6. `tools/srx-site/assets/tokens.css` (Modify) — Delete forked widget rules, `.container .nx-*` overrides (lines 2184–2189), and dead overridden literals (`[popover]` line 517). Omit `foundry-hero.jpg` in Light mode and dense subpages. Tune `H1` `clamp()`. Wrap `.hero-lanes`. Add `::after` hit-zone expansion for inline coarse-pointer controls.
7. `tools/srx-site/src/lib.rs` (Modify) — Replace FNV-1a `?v=` hashes (lines 572–610) with deterministic SHA-256 `<name>.<sha12>.css` filenames. Pass manifest fields inside `build_site_with_replay` (lines 400, 527–570).
8. `tools/srx-site/src/theme.rs` (Modify) — Remove `PREFS_JS` / `prefs.js` writes. Extract `nx.<sha12>.css` out of `site.<sha12>.css`. Hash `studio.css` and `pitch.css` (lines 732, 735). Replace the 6-file list in `prune_unreferenced_brand_assets` (lines 935–947) with a dynamic `assets/*.css` scan. Update unit test at line 1743.
9. `tools/srx-site/src/routes.rs` (Modify) — Update `GH_PAGES_CSP` (line 22), `WEBSITE_HEADERS_BASE` (line 23), and `WEBSITE_HEADERS_ARCADE` (line 24) to `script-src 'none'` on `/*`, `no-cache, must-revalidate` on `/*`, and `immutable` on `/assets/*.css`. Preserve `/install.sh`, `/install.ps1`, `WEBSITE_HEADERS_REPLAY_BLOCK` (`/contain/replay/*`), `WEBSITE_HEADERS_ISLAND_BLOCK` (`/learn/studio/*`), and `WEBSITE_HEADERS_FLAGSHIP_BLOCK` (24 flagship routes) with `! Content-Security-Policy`. Preserve `/investors` `301` in `WEBSITE_REDIRECTS` (line 25). Remove `prefs.js` `<script>` tags. Update `<link>` order, rename `.ade-stage` to `.stage-shell`, cut CTAs from 3 to 2, dock CLI in `.stage-topbar`, move `.hero-lanes` below `800px`, consolidate header utilities, and label `:has()` controls `This page only`.
10. `brand/narrative.yaml` (Modify) — Shorten `positioning.subhead` (30 words) to `<= 22` words. Set `pre_ga.primary_label` distinct from `Attack vs. Contain`. Keep `tertiary_label`/`tertiary_href` because `tools/srx-docgen/src/narrative.rs` validates them; omit rendering the third CTA in `srx-site/src/routes.rs`.
11. `tools/srx-site/src/manifest.rs` (Modify) — Bump `schema_version` to `2`; add `nx_css_sha256`, `tier1_js_bytes`, `css_assets[]`.
12. `tools/srx-site/src/verify.rs` (Modify) — Remove `if prefs_js != 1` and `PREFS_JS_GZIP_HARD_CAP` (lines 160–170). Enforce `js=0`, `script-src 'none'`, dynamic `assets/*.css` caps, `@keyframes` uniqueness, zero `url(data:...)`, hero contract, and dangling-selector sweep.
13. `tools/srx-site/tests/hardening.rs` & `tools/srx-site/tests/integration.rs` (Modify) — Assert `js=0`, `script-src 'none'`, Sandbox single-header CSP, `/investors/` `301`, immutable `<link>` order, `nx.css` SHA-256, and `>= 44px` hit zones.

#### C. Prangri (`Tantrh/prangri`)

14. `crates/pn-web/src/components.css` & `crates/pn-site/src/core/nx.rs` (Modify in `M2`) — Sync canonical `nx.css` bytes (`pn-site` imports `pn_web::NX_COMPONENTS_CSS`) and 5-domain header comment, eliminating the line-1 comment drift (`d9f08b1b...`).
15. `crates/pn-site/assets/tokens.css` (Modify) — Delete forked widget rules, `.container .nx-*` overrides (lines 1467–1473), and dead literals (lines 758, 847, 858, 922). Omit `foundry-hero.jpg` in Light mode and dense subpages.
16. `crates/pn-site/src/core/url.rs` (Modify) — Replace `fnv1a64` `?v=` hashes (lines 174–182) with deterministic SHA-256 `<name>.<sha12>.css`.
17. `crates/pn-site/src/prangri/theme.rs` (Modify) — Port `strip_css_comments_and_blank_lines`; eject `ARCADE_CSS`; extract `nx.<sha12>.css`; remove `prefs.js`. (`prune_unreferenced_brand_assets` lines 466–481 already scans dynamically.)
18. `crates/pn-site/src/core/edge.rs` (Modify) — Update `/*` to `script-src 'none'` and `no-cache, must-revalidate`, `/assets/*.css` to `immutable`, preserve `/play/*` `! Content-Security-Policy`, preserve existing `Referrer-Policy`/fonts/manifest rules, bump `BuildManifest` to `schema_version: 2`.
19. `crates/pn-site/src/prangri/routes.rs` (Modify) — Remove `prefs.js`, reorder `<link>` tags, reduce CTAs from 3 to 2, trim lead to `<= 22` words, rename to `.stage-shell`, dock CLI in `.stage-topbar`, consolidate header utilities, add `This page only` label.
20. `crates/pn-site/src/core/verify.rs` & `crates/pn-site/src/lib.rs` (Modify) — Deterministic gzip, dynamic `assets/*.css` checks, `@keyframes` uniqueness, `js=0`, `script-src 'none'`, `/investors/` `301` check, wire new manifest fields.
21. `crates/pn-site/tests/integration.rs` (Modify) — Flip line 62 `js_file_count == 1` to `0`; add CSP, header, redirect, hero, and `nx.css` lock tests.

#### D. Shulni (`Tantrh/shulni`)

22. `crates/sn-site/assets/nx.css` & `crates/sn-site/src/nx.rs` (Modify in `M2`) — Vendored copy matching `Tantrh/tantrh`.
23. `crates/sn-site/assets/base.css` (Modify) — Delete forked widget rules, `.container .nx-*` overrides (lines 1411–1417), and dead literals (line 759). Omit `foundry-hero.jpg` in Light mode and dense subpages.
24. `crates/sn-site/src/theme.rs` (Modify) — Port `strip_css_comments_and_blank_lines`; eject `ARCADE_CSS`; extract `nx.<sha12>.css`; remove `prefs.js`. (`prune_unreferenced_brand_assets` lines 656–672 already scans dynamically.)
25. `crates/sn-site/src/routes.rs` (Modify) — Update `GH_PAGES_CSP` (line 13) and `_headers` to `script-src 'none'` on `/*`, `no-cache` on `/*`, `immutable` on `/assets/*.css`, preserve `/play/*` `! Content-Security-Policy` override. Remove `prefs.js`, reduce CTAs from 3 to 2, trim lead to `<= 22` words, unify `.stage-shell` + docked CLI, fix same-page `0 B JS` copy to `0 B JS · 0 B telemetry · 0 B third-party JS`.
26. `crates/sn-site/src/manifest.rs`, `src/verify.rs`, & `src/lib.rs` (Modify) — Bump manifest to `schema_version: 2`, deterministic gzip, dynamic `assets/*.css` checks, keep global `<form` ban, add `/investors/` `301` check.
27. `crates/sn-site/tests/integration.rs` (Modify) — Flip line 44 `js_file_count == 1` to `0`; add CSP, header, redirect, hero, and `nx.css` lock tests.

#### E. Mandrh (`Tantrh/mandrh`)

28. `crates/mn-site/assets/nx.css` & `crates/mn-site/src/nx.rs` (Modify in `M2`) — Vendored copy matching `Tantrh/tantrh`.
29. `crates/mn-site/assets/base.css` (Modify) — Delete forked widget rules (`.btn--primary`, `.stack-slab`, `[popover]`, `.proof-receipt`) and `.container .nx-*` overrides (lines 943–949). Keep existing `#morph-f0/f1/f2` and a11y backdrop-hide rules (lines 2033–2089). Omit `foundry-hero.jpg` in Light mode and dense subpages.
30. `crates/mn-site/src/lib.rs` & `crates/mn-site/src/main.rs` (Modify — keep monolith split in separate PR) — Add `mn-site check` subcommand in `main.rs`. Port `strip_css_comments_and_blank_lines`. Switch `flate2::Compression::default()` to `Compression::best()` with `mtime(0)` / `os(0)`. Remove `PREFS_JS`. Add `object-src 'none'` and `script-src 'none'` on `CF_HEADERS` (line 562), preserve `/play/*` `! Content-Security-Policy` (line 3008, add `object-src 'none'`), align `Referrer-Policy` to `strict-origin-when-cross-origin`, add `no-cache` on `/*`, `immutable` on `/assets/*.css`, and `/build-manifest.json` rules. Normalize `.btn-primary` (line 1286), `.cli-label` → `.cli-strip-label` (line 1291), `<main id="content">`, and `.stage-shell`. Update `build-manifest.json` (lines 2973–2997) to `schema_version: 2`. Update `verify_output_with_bundles` (lines 3909–3910) to scan hashed `assets/*.css`. Migrate internal tests (lines 4267, 4273–4279, 4543) to `js=0` and `script-src 'none'`.

### Verification Plan

* **Build & Unit Tests:** Run `cargo test --manifest-path <crate>/Cargo.toml` independently in all five repositories.
* **Offline Checks:** Run each site's `check` subcommand (including `mn-site check`). Confirm `nx_css_sha256`, `site.<sha12>.css <= 32 KiB` gzipped, `nx.<sha12>.css <= 12 KiB` gzipped, `tier1_js_bytes == 0`, zero `<script>` tags on Tier-1 routes, zero inline `style=`, zero `<form>`, zero `url(data:...)`, unique `@keyframes`, zero dangling legacy selectors (`.ade-stage`, `.stage-frame`, `.btn--primary`, `#main`), and `/investors/` `301` (`200` on `tantrh.com`).
* **Contrast & Doc Checks:** Reuse `cargo xtask docs check` and `srx-docgen::tokens` in a detached `sharbh` worktree; create an SSH-signed commit with DCO `Signed-off-by:` trailer (`-s`).
* **Canary Deploy & Live Audit (`M5`):** Deploy `sharbh.dev` first. Inspect HTTP response headers (`curl -I` / browser) confirming single CSP header on Tier-1 (`script-src 'none'`) and Sandbox routes (`/contain/replay/`, `/learn/studio/`, `/learn/play/cedar/`), `no-cache` on `/`, `immutable` on hashed CSS, and `301` on `/investors/`. Inspect all five sites at `1280x800` (Light, System, Dark) and `375x812` coarse pointer for zero console errors, zero HTTP status codes `>= 400`, zero clipping, and `>= 44px` hit zones.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| Machado, Oliveira, & Fernandes (2009), [`10.1109/tvcg.2009.113`](https://doi.org/10.1109/tvcg.2009.113) | `adopt` | [editor](../research/editor.md) | Grounds linear-RGB CVD simulation matrices used in `srx-docgen::tokens` to verify default Light/Dark palette separability (WCAG 2.x supplies the separate `4.5:1` luminance ratio). |
| Liu et al. (2023), [`2306.05499v3`](https://arxiv.org/abs/2306.05499v3) | `threat` | [security](../research/security.md) | Illustrates indirect untrusted-content threat classes in AI ecosystems; Tier-1 `script-src 'none'` applies least-privilege CSP minimization to prevent client-script execution independently. |
| Miller (1968), [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `baseline` | [editor](../research/editor.md) | Sets the `< 100 ms` interactive response threshold informing pure-CSS `:has()` transitions (the `32 KiB` and `12 KiB` gzip caps are cold-load byte budgets). |
