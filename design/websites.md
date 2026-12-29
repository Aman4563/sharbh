# Five-Website Polish, Parity, and Zero-JS Architecture Overhaul

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** 2026-12-29
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Scope:** `sharbh.dev`, `prangri.dev`, `shulni.dev`, `mandrh.dev`, `tantrh.com`

---

## Overview

This document defines the architecture and rollout plan to polish and align all five Tantrh websites (`sharbh.dev`, `prangri.dev`, `shulni.dev`, `mandrh.dev`, and `tantrh.com`). Each site builds from its own standalone pure-Rust static generator (`srx-site`, `pn-site`, `sn-site`, `mn-site`, and `tn-site`) with zero cross-repo Cargo dependencies.

The overhaul addresses five concrete defects across the five sites: above-the-fold hero bloat, oversized and inconsistent widget padding, synchronous JavaScript on Tier-1 routes that claim zero JavaScript, Light-mode contrast failures over `foundry-hero.jpg`, and multi-repo parity and cache-skew drift.

## The Problem

Five distinct failures degrade visual consistency, accessibility, security posture, and maintainability across the five sites:

1. **Above-the-fold hero bloat.** All four product generators render three CTAs above the interactive stage. On `sharbh.dev`, the primary CTA (`Attack vs. Contain`) duplicates the first stage tab directly beneath it. Two-sentence leads and `.hero-lanes` (which clips off the left edge on narrow viewports) push the interactive stage off the `1280x800` fold.
2. **Oversized widget padding and cross-site widget drift.** Hardcoded padding (`0.85rem`–`1.25rem`) bypasses spacing tokens in `.rail-cell`, `.code-frame pre`, `[popover]`, `.proof-receipt`, `.alert`, and `.stack-slab`. Nested shells, panes, and cards stack inner padding. Each repo maintains forked widget CSS with divergent classes (`.btn-primary` vs. `.btn--primary`, `.ade-stage` vs. `.stage-frame`), radii (`.pop-close`: `6px`, `7px`, `var(--sn-r-xs)`), hover lifts, and `.nx-*` overrides (present only in `mn-site`).
3. **Zero-JS contract violation.** Every Tier-1 page loads synchronous `prefs.js` before `<header>` and `<main>`, yet templates and telemetry rails claim `"0 B JS"`. The four Rust crates disagree on raw vs. gzip size caps and deterministic compression, and `mn-site` lacks the forbidden-token scanner.
4. **Light-mode contrast failure and dense subpage clutter.** Current `58%` radial plus `42%` linear Light-mode scrims let `24.36%` of `foundry-hero.jpg` bleed through at `(50%, 34%)`. Over black pixels, white `--bg` drops to `#C1C1C1`, which fails WCAG `4.5:1` for muted inks across default and community light themes. The same photo also renders behind dense `/docs/` and `/tools/` tables. `mn-site/assets/base.css` omits `#morph-f0/f1/f2`, `prefers-reduced-transparency`, `prefers-contrast`, and `forced-colors` backdrop-hide rules.
5. **Cache skew and multi-repo parity drift.** Mutable `?v=` query strings allow stale cached CSS to pair with fresh HTML, creating mismatched visual states (for example, old `Pre-GA` copy and dark marks on a white canvas). Standalone repos also drift in `Referrer-Policy`, `Cache-Control`, `build-manifest.json` schemas, stale `nx.css`/`nx.rs` headers, and missing `mn-site check` verification because no declarative parity contract exists.

## Goals

* **Strict `1280x800` hero fold discipline.** Render only the `64px` dual mark, status badge, 2-line `H1`, 1-sentence lead, max 2 CTAs (primary CTA label distinct from the first stage tab), and the interactive stage above `800px` at `Normal` density. Dock one compact `user-select: all` CLI command inside `.ade-topbar` / `.stage-bar` on developer-tool sites at `0 px` added hero height. Move `.hero-lanes` and secondary links below `800px` with safe wrapping.
* **Tightened, identical cross-site widgets.** Ship one byte-identical, SHA-256-locked `widgets.css` layer across all five sites (`~45%` tighter widget padding, zero nested double-padding, unified pill buttons and tabs). Enforce an automated ban on hardcoded widget `padding >= 0.75rem` outside outer page gutters.
* **Literal `0 B` JS on all Tier-1 routes.** Remove `prefs.js` and drop `enhance.js` on all Tier-1 routes. Enforce `script-src 'none'` on Tier-1 routes (keep isolated WASM islands strictly on dedicated sandbox routes). Rely on OS `prefers-color-scheme` for automatic cross-page polarity, pure-CSS `:has()` for per-page overrides, `user-select: all` for command copying, and pure-CSS radio chips plus A–Z anchors for filtering. Align all copy to truthful `"0 B JS · 0 B telemetry · 0 B third-party JS"`.
* **Bounded CSS and immutable asset hashing.** Keep `site.css <= 32 KiB` gzipped across all five sites with `nx.css` SHA-256 locked (`2c81960d82fc14570a9366a1c097c73f2d50f389b4747112780ca5e4c9abb047`). Port `strip_css_comments_and_blank_lines` to `pn`/`sn`/`mn`, eject `ARCADE_CSS`, split only heavy archetype `<head>` stylesheets, scan all `assets/*.css` dynamically in verifiers and asset pruners, and serve CSS with immutable SHA-256 filenames.
* **Mathematical Light-mode contrast and clean subpages.** Parameterize hero scrims with `color-mix(in srgb, var(--bg) 86–92%, transparent)` so every built-in, community (12 themes), and CVD theme passes WCAG `>= 4.5:1` composited contrast. Remove `foundry-hero.jpg` from dense reading subpages. Port `#morph-f0/f1/f2` and a11y backdrop-hide rules to `mn-site`.
* **Mobile touch ergonomics and clean headers.** Consolidate desktop header utility controls into `Light | System | Dark`, one plain-language `Appearance` popover, and the GitHub icon. Enforce `>= 44x44px` coarse-pointer hit targets across `.az-link`, `.carousel-btn`, `.carousel-dot`, `.pop-close`, `.pause-btn`, `.ms-check-btn`, `.h-anchor`, `.doc-nav-list a`, `.doc-toc a`, `.footer-col a`, and `.nx-*` buttons.
* **Zero-Cargo-edge multi-repo parity and route ownership.** Maintain the authoritative `site-parity.yaml` in `Tantrh/tantrh`, vendored read-only into each sibling repo for offline `cargo test` plus an umbrella CI check. Keep `/investors/` strictly `tantrh.com`-owned with fail-closed 301 redirects from the four product sites. Keep `/about/` and `/security/` product-scoped on each site.

## Non-Goals

* Any client-side JavaScript on Tier-1 routes, including `prefs.js`, `enhance.js`, and `localStorage` persistence.
* Cross-repo Cargo workspace or path dependencies.
* Client-side routers, frameworks, network search fetches, analytics/telemetry, inline `style=`, inline scripts, or `<form>` elements.
* Hero spectacle or photographic backdrops behind dense reference tables (`/docs/`, `/tools/`, `/reference/`).
* Duplicating `tantrh.com`-owned `/investors/` as local HTML on product repos.
* Forcing CLI strips onto `tantrh.com` or identical route slugs where product taxonomies differ (`/tools/` vs. `/crates/` vs. `/waves/` vs. `/gates/`).

## Open Questions

* **Question 1 (`Tantrh/tantrh` baseline measurements):** Exact `site.css` gzip size, `prefs.js` test assertions, and `_headers` lines on `Tantrh/tantrh` `origin/main` require direct capture before Milestone M1 edits begin.

*(Resolved: `widgets.css` ships as a separate immutable `<link>` asset `assets/widgets.<sha12>.css` loaded immediately after `site.<sha12>.css` and `themes.<sha12>.css`.)*

## Critical User Journeys (CUJs)

### CUJ 1: First-Time Evaluator 5-Second Hero and Command Copy (`1280x800`)

* **Given:** A technical evaluator opens `sharbh.dev`, `prangri.dev`, `shulni.dev`, or `mandrh.dev` on a `1280x800` desktop viewport at `Normal` density with JavaScript disabled.
* **When:** The initial HTML and CSS paint.
* **Then:** The `64px` dual mark, status badge, 2-line `H1`, 1-sentence lead, max 2 CTAs (with a primary CTA label distinct from the first stage tab), and the interactive stage chrome are all visible above `800px`. Zero horizontal clipping occurs. One compact `user-select: all` CLI command sits inside the stage chrome for single-click selection. `.hero-lanes` and secondary links sit cleanly below `800px`.

### CUJ 2: Cross-Site Widget and Padding Parity Across All Five Domains

* **Given:** A user navigates between `sharbh.dev`, `prangri.dev`, `shulni.dev`, `mandrh.dev`, and `tantrh.com` at `Normal` density.
* **When:** The user inspects cards, buttons, pills/badges, hero stage chrome, telemetry rails, code frames, proof receipts, popovers, and alerts.
* **Then:** All five sites share the same byte-identical, SHA-256-locked `widgets.css` rules, pill button and tab geometry, hover transitions, and tightened padding (`~45%` tighter on previously bloated widgets, zero nested double-padding). Toggling `Compact` or `Comfortable` scales spacing uniformly across every widget on each site.

### CUJ 3: Strict Zero-JS Theme, Density, and Directory Filtering (`script-src 'none'`)

* **Given:** A privacy-focused visitor loads any Tier-1 route with OS dark mode enabled and inspects network requests and HTTP response headers.
* **When:** The visitor navigates across pages, switches manual theme/palette/density/FX/CVD toggles inside the `Appearance` popover, and filters a directory using radio chips or A–Z anchors.
* **Then:** Zero `<script>` tags exist on Tier-1 routes, `tier1_js_bytes` equals `0`, and `Content-Security-Policy` enforces `script-src 'none'`. OS `prefers-color-scheme` persists across every page automatically. Per-page manual `:has()` toggles, radio filters, and A–Z jumps operate with zero JavaScript and zero `<form>` elements. Reloading resets manual overrides cleanly to OS `System` polarity.

### CUJ 4: Mobile Touch Ergonomics and Light-Mode Contrast Across Community Themes (`375x812`)

* **Given:** A mobile user loads any of the five sites at `375x812` with coarse pointer input and Light polarity enabled across default or community light themes (and checks CVD-safe mode).
* **When:** The user reads hero text, dense `/docs/` or `/tools/` tables, and taps navigation, carousel, popover, or index controls.
* **Then:** All composited hero and subpage text meets WCAG `>= 4.5:1` contrast. Dense subpages omit `foundry-hero.jpg`. Every interactive target on coarse pointers measures `>= 44x44px`. No horizontal overflow or clipped text occurs.

### CUJ 5: Standalone Repo Verification, Parity Gate, and Cache-Safe Rollout

* **Given:** A maintainer updates CSS, routes, or widgets in one of the five standalone repositories.
* **When:** The repo runs its offline verifier and `cargo test`, followed by the umbrella `site-parity.yaml` check and canary deploy.
* **Then:** The repo builds and tests offline with zero cross-repo Cargo dependencies. Deterministic gzip, dynamic `assets/*.css` scans, immutable SHA-256 filenames, `nx_css_sha256`, `widgets_css_sha256`, `tier1_js_bytes == 0`, and banned hardcoded widget padding (`>= 0.75rem`) all pass. Immutable filenames prevent stale cached CSS from mixing with newly deployed HTML, and rollback restores the prior deployment cleanly.

## Technical Plan (Architecture)

### 1. Standalone Multi-Repo Parity Topology

Each of the five repositories builds independently with zero cross-repo Cargo dependencies. `Tantrh/tantrh` holds the authoritative parity contract (`site-parity.yaml`) and the two byte-identical shared stylesheets (`nx.css`, `widgets.css`). Each sibling repo vendors read-only copies for offline `cargo test` verification. An umbrella CI workflow compares all five emitted `build-manifest.json` files against `site-parity.yaml`.

```mermaid
flowchart TD
    T["Tantrh/tantrh (Canonical Source)"] --> P["site-parity.yaml"]
    T --> N["nx.css (SHA-256 locked)"]
    T --> W["widgets.css (SHA-256 locked)"]
    P -. "read-only vendor" .-> R1["srx-site (sharbh.dev)"]
    P -. "read-only vendor" .-> R2["pn-site (prangri.dev)"]
    P -. "read-only vendor" .-> R3["sn-site (shulni.dev)"]
    P -. "read-only vendor" .-> R4["mn-site (mandrh.dev)"]
    P -. "read-only vendor" .-> R5["tn-site (tantrh.com)"]
    R1 --> M["build-manifest.json + immutable CSS + 0 B JS HTML"]
    R2 --> M
    R3 --> M
    R4 --> M
    R5 --> M
    M --> CI["Umbrella CI Parity Gate"]
```

### 2. CSS Cascade, Immutable Filenames, and Delivery Order

All five generators emit stylesheets with a deterministic 12-character lowercase SHA-256 hex content hash in the filename (`<name>.<sha12>.css`), replacing mutable `?v=` query strings (including FNV-1a in `srx-site`).

Every Tier-1 `<head>` loads stylesheets synchronously in this fixed, unlayered order (respecting the CSS cascade because existing `nx.css` is unlayered):

1. `assets/site.<sha12>.css` — stripped webfonts, site palette tokens, layout rules, and embedded `nx.css` (`2c81960d82fc14570a9366a1c097c73f2d50f389b4747112780ca5e4c9abb047`). Hard cap: `<= 32 KiB` gzipped (`Compression::best()`, `mtime(0)`, `os(0)`).
2. `assets/themes.<sha12>.css` — the 12 community themes and polarity token overrides.
3. `assets/widgets.<sha12>.css` — byte-identical, SHA-256-locked shared widget layer across all five sites, isolated from the `32 KiB` `site.css` cap and directly hash-verifiable as an emitted file.
4. Optional route-archetype CSS (emitted only on routes that use the archetype, loaded last in `<head>`): `arcade.<sha12>.css`, `flagship.<sha12>.css`, `studio.<sha12>.css`, `pitch.<sha12>.css`, and at most one shared `docs.<sha12>.css`.

HTTP caching rules in `_headers` enforce atomic HTML/CSS swaps:

* `/assets/*.css`, `/assets/fonts/*`, `/assets/islands/*`, `/assets/flagship/*`: `Cache-Control: public, max-age=31536000, immutable`.
* `/*.html` and `/build-manifest.json`: `Cache-Control: no-cache, must-revalidate`.
* All four product sites emit `Referrer-Policy: strict-origin-when-cross-origin` (matching `sharbh.dev`; updates `mn-site` from `no-referrer`).

CSS minification (`strip_css_comments_and_blank_lines`) ports from `srx-site/src/theme.rs` into `pn-site`, `sn-site`, and `mn-site`. `ARCADE_CSS` ejects out of `site.css` in `pn-site`, `sn-site`, and `mn-site` so every site keeps `site.css` well under `32 KiB` gzipped.

### 3. Canonical `widgets.css` Contract and Tightened Padding Scale

`widgets.css` references only `--nx-*` CSS custom properties and owns every shared component across all five sites. Site-local stylesheets (`site.css`, `base.css`, `tokens.css`) must not redefine canonical widget selectors, corner radii, or hover lifts.

| Widget Selector | `Compact` | `Normal` (Default) | `Comfortable` | Notes |
| --- | --- | --- | --- | --- |
| `.card`, `.card-link`, `.nx-bento-card` | `0.24rem 0.40rem` | `0.38rem 0.58rem` | `0.62rem 0.90rem` | Unified `-2px` hover lift + border shift |
| `[popover]` | `0.42rem 0.52rem` | `0.60rem 0.72rem` | `0.80rem 0.96rem` | `.pop-head` `padding-bottom: 0.35rem; margin-bottom: 0.40rem` |
| `.pop-close` | `0.14rem 0.42rem` | `0.20rem 0.50rem` | `0.26rem 0.58rem` | Unified `--nx-r-pill` radius |
| `.rail-cell` | `0.24rem 0.36rem` | `0.36rem 0.50rem` | `0.54rem 0.72rem` | Replaces hardcoded `1rem 0.85rem` |
| `.code-frame pre` | `0.32rem 0.44rem` | `0.45rem 0.60rem` | `0.64rem 0.82rem` | Replaces hardcoded `0.95rem 1.05rem` |
| `.proof-receipt > summary` | `0.26rem 0.44rem` | `0.38rem 0.60rem` | `0.52rem 0.76rem` | Replaces `0.62rem 0.90rem` |
| `.proof-receipt-body` | `0.28rem 0.44rem` | `0.42rem 0.60rem` | `0.58rem 0.76rem` | Zero nested double-padding |
| `.alert` | `0.32rem 0.48rem` | `0.45rem 0.65rem` | `0.64rem 0.86rem` | Replaces `0.85rem 1rem` |
| `.stage-shell` | `0.24rem 0.32rem` | `0.35rem 0.45rem` | `0.52rem 0.66rem` | `.stage-topbar` `pb: 0.32rem; mb: 0.35rem`; `.stage-panes` `padding: 0` |
| `.btn` | `0.18rem 0.48rem` | `0.26rem 0.62rem` | `0.36rem 0.78rem` | Unified `--nx-r-pill`, `-1px` hover lift + shadow |
| `.btn` (hero) | `0.24rem 0.60rem` | `0.32rem 0.76rem` | `0.42rem 0.92rem` | Unified `--nx-r-pill` |
| `.btn-sm` | `0.14rem 0.38rem` | `0.18rem 0.48rem` | `0.24rem 0.60rem` | Unified `--nx-r-pill` |
| `.btn-row` | `gap: 0.32rem` | `gap: 0.42rem` | `gap: 0.56rem` | Single shared margin rhythm |
| `.status-pill`, `.badge-pill`, `.filter-pill` | `0.14rem 0.42rem` | `0.18rem 0.55rem` | `0.24rem 0.68rem` | Unified `--nx-r-pill` |
| `.stage-tab` | `0.18rem 0.52rem` | `0.24rem 0.66rem` | `0.32rem 0.80rem` | Unified `--nx-r-pill` |

Shared `.nx-*` spacing normalizers (currently present only in `mn-site/assets/base.css` lines 945–949) move into `widgets.css` so all five sites render identical accordion, stepper, comparison, and island padding. Class names normalize to `.btn-primary` (replacing `mn-site`'s `.btn--primary`), `.stage-shell` / `.stage-topbar` / `.stage-tab` / `.stage-panes` (replacing `.ade-stage` and `.stage-frame`), `.cli-strip-label`, and `<main id="content">` (replacing `mn-site`'s `id="main"`).

Each site verifier enforces a raw hardcoded widget padding lint: any `padding*` declaration inside a widget rule with a literal value `>= 0.75rem` (or `>= 12px`) fails CI outside explicit outer container gutters (`.header-inner`, `.container`, `.footer-inner`).

### 4. Literal `0 B` JS Architecture and Tier-1 CSP

All five generators stop emitting `assets/prefs.js` and remove all `<script>` tags from every Tier-1 route.

* **Tier-1 CSP (`/*`):** `Content-Security-Policy: default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; font-src 'self'; media-src 'none'; connect-src 'none'; form-action 'none'; worker-src 'none'; base-uri 'none'; frame-ancestors 'none'; object-src 'none'`.
* **Isolated WASM Sandbox Routes:** Route-scoped CSP overrides remain strictly on `/learn/play/*` (`srx-site`) and `/play/*` (`pn-site`, `sn-site`, `mn-site`) with `script-src 'self' 'wasm-unsafe-eval'`.
* **Cross-page polarity:** OS `prefers-color-scheme` drives the default `System` theme on every route automatically with `0 B` JS.
* **Per-page interactive controls:** Pure-CSS `:has()` handles manual Light/Dark, 12 community palettes, `Compact`/`Normal`/`Comfortable` density, FX levels, and CVD-safe mode on the active page. Controls reset cleanly to `System` on reload or navigation.
* **Copy and filtering:** Docked CLI commands use CSS `user-select: all`. Directory indexes use pure-CSS radio chips and A–Z anchor links (zero `<form>`, zero JS). Transitions reuse existing CSS `@view-transition { navigation: auto; }`, `@starting-style`, `interpolate-size: allow-keywords`, `popover="auto"`, `linear(...)` springs, and scroll-driven `animation-timeline`.
* **Copy truthfulness:** Replace bare legacy claims and contradictory notes with `"0 B JS · 0 B telemetry · 0 B third-party JS"`, verified against `tier1_js_bytes == 0`.

### 5. Hero Fold Contract and Header Consolidation (`1280x800`)

The homepage hero enforces a strict vertical order inside the `736px` usable viewport below the `64px` sticky header at `Normal` density:

1. Dual brand mark (`64x64`, `--dark` / `--light` SVG swap).
2. Status badge pill.
3. Two-line max `H1` (clamp max tightened so `1024–1280px` viewports never wrap to 3 lines).
4. One-sentence lead copy (`<= 22` words).
5. Primary `.btn-row` with max 2 CTAs (primary CTA label must differ from the first `.stage-tab` label).
6. `.stage-shell` visible above `800px`. On developer-tool sites (`sharbh.dev`, `prangri.dev`, `shulni.dev`, `mandrh.dev`), one compact `user-select: all` CLI command docks in the left slot of `.stage-topbar` (`0 px` added hero height). `tantrh.com` omits the CLI command.

`.hero-lanes`, `.hero-sublink`, `.telemetry-rail`, and `.proof-receipt` relocate strictly below `800px` with `flex-wrap: wrap` and `overflow-wrap: anywhere` so horizontal clipping cannot occur.

The desktop sticky header consolidates utility controls into three items: `Light | System | Dark` segmented switch, one plain-language `Appearance` popover (containing palette, density, FX, and CVD toggles without insider codes like `F4` or `SEAM-04`), and the GitHub icon link.

### 6. Light-Mode Contrast, Subpage Backdrops, and Mobile `44px` Targets

* **Parameterized scrims:** Replace hardcoded `58%` radial + `42%` linear Light-mode scrims with `color-mix(in srgb, var(--bg) 86%, transparent)` at the top edge blending to `color-mix(in srgb, var(--bg) 92%, transparent)` behind text lanes. Because every scrim derives from `var(--bg)`, all 12 community themes tint automatically with zero per-theme scrim overrides.
* **Subpage backdrop isolation:** Emit `foundry-hero.jpg` on `.page-backdrop` only on hero/flagship landing routes. Dense reading routes (`/docs/`, `/tools/`, `/crates/`, `/waves/`, `/gates/`, `/reference/`, `/matrix/`) render clean `var(--bg)` or subtle `hero-grid-*.svg`.
* **Mandrh accessibility parity:** Port `#morph-f0/f1/f2`, `@media (prefers-reduced-transparency: reduce)`, `@media (prefers-contrast: more)`, and `@media (forced-colors: active)` backdrop-hide rules into `mn-site/assets/base.css`.
* **Automated contrast check:** Each repo verifies worst-case composited WCAG contrast (`>= 4.5:1` for normal text and muted inks over worst-case black/white background pixels through the active scrim) across built-in, 12 community, and CVD themes in both Light and Dark polarities.
* **Coarse-pointer hit targets:** Add a shared `@media (pointer: coarse)` rule in `widgets.css` setting `min-height: 44px; min-width: 44px` on `.az-link`, `.carousel-btn`, `.carousel-dot`, `.pop-close`, `.pause-btn`, `.ms-check-btn`, `.h-anchor`, `.doc-nav-list a`, `.doc-toc a`, `.footer-col a`, `.btn`, `.filter-pill`, `.stage-tab`, and `.nx-*` buttons.

### 7. Verifiers, `build-manifest.json` Schema, and `site-parity.yaml`

All five site verifiers replace hardcoded CSS filename lists with dynamic scans across all emitted `assets/*.css` files:

* Verify per-file gzip caps (`site.*.css <= 32 KiB` gzipped; `widgets.*.css <= 8 KiB` gzipped; archetype CSS capped per file).
* Scan all emitted `assets/*.css` files for `url(...)` references before `prune_unreferenced_brand_assets` runs in `srx-site`, preventing pruned-asset `404`s.
* Verify combined `@keyframes` name uniqueness across all loaded stylesheets.
* Verify `tier1_js_bytes == 0`, zero `<script>` tags on Tier-1 routes, and `script-src 'none'` inside `_headers`.
* Add `mn-site check` subcommand and split `mn-site/src/lib.rs` (currently 4,984 lines) into focused modules (`assets`, `headers`, `manifest`, `verify`, `routes`).

Aligned `build-manifest.json` fields added across all five sites (keeping existing fields backward-compatible):

```json
{
  "schema_version": 2,
  "nx_css_sha256": "2c81960d82fc14570a9366a1c097c73f2d50f389b4747112780ca5e4c9abb047",
  "widgets_css_sha256": "<sha256>",
  "tier1_js_bytes": 0,
  "tier1_csp_script_src": "'none'",
  "css_assets": [
    { "path": "assets/site.<sha12>.css", "raw_bytes": 0, "gzip_bytes": 0, "sha256": "<sha256>" }
  ],
  "hero_contract_pass": true,
  "widget_padding_lint_pass": true
}
```

Canonical `site-parity.yaml` schema (stored in `Tantrh/tantrh`, vendored read-only per sibling repo):

```yaml
schema_version: 1
nx_css_sha256: "2c81960d82fc14570a9366a1c097c73f2d50f389b4747112780ca5e4c9abb047"
widgets_css_sha256: "<locked-after-m2>"
site_css_gzip_cap_bytes: 32768
widgets_css_gzip_cap_bytes: 8192
tier1_js_bytes: 0
tier1_csp_script_src: "'none'"
referrer_policy: "strict-origin-when-cross-origin"
max_widget_raw_padding_rem: 0.74
max_hero_ctas: 2
coarse_pointer_min_px: 44
banned_copy_patterns:
  - "\\bZero-JS\\b.*\\bprefs\\.js\\b"
  - "\\blocalStorage\\b"
route_ownership:
  investors:
    owner: "tantrh.com"
    product_redirect: 301
  about:
    owner: "per-site"
  security:
    owner: "per-site"
```

## Alternatives Considered

### Alternative A: Grow Synchronous `prefs.js` to `<= 4 KiB` (or Split `prefs.js <= 1 KiB` + `defer` `enhance.js <= 3 KiB`)

* **Pros:** Persists manual theme, palette, and density toggles across page loads via `localStorage` and enables JS-driven click-to-copy and live substring filtering.
* **Cons:** Breaks the zero-JS contract on Tier-1 routes, keeps parser-blocking `<script>` loads or SRI deploy skew, requires `localStorage` migration logic, leaves raw/gzip cap-unit drift across crates, and contradicts `"0 B JS"` copy on every page.
* **Reason for Rejection:** Rejected by author: strict literal `0 B` JS on all Tier-1 routes (`script-src 'none'`, `prefs.js` removed, zero `enhance.js`).

### Alternative B: Move `.cli-strip` Entirely Below `800px` (or Keep Standalone `.cli-strip` Above `800px`)

* **Pros:** Moving `.cli-strip` below `800px` gives maximum vertical room above the fold. Keeping a standalone `.cli-strip` above `800px` preserves an explicit command bar.
* **Cons:** Moving it below `800px` slows technical evaluators who want an immediate copy command. Keeping a standalone bar above `800px` pushes the interactive stage closer to or past the `800px` fold.
* **Reason for Rejection:** Rejected by author: docking one compact `user-select: all` command inside the empty left slot of `.stage-topbar` delivers immediate command access at `0 px` added hero height.

### Alternative C: Concatenate `widgets.css` Inside `site.<sha12>.css` (or Emit Both `nx.<sha12>.css` and `widgets.<sha12>.css` Separately)

* **Pros:** Concatenating inside `site.<sha12>.css` avoids one HTTP request. Splitting both `nx.css` and `widgets.css` makes both shared layers independently hash-verified on disk.
* **Cons:** Concatenating `widgets.css` pushes `srx-site` (whose raw `tokens.css` is already `29,617 B` gzipped before comment stripping) past the `32 KiB` `site.css` cap and forces parity checks to hash an internal slice. Splitting `nx.css` out too adds a second parallel `<head>` request and widens `build_site` assembly changes across repos when `nx.css` is already SHA-256 verified as embedded.
* **Reason for Rejection:** Rejected by author: separate immutable `assets/widgets.<sha12>.css` keeps `widgets.css` directly SHA-256 verifiable and isolated from the `32 KiB` `site.css` cap with minimal churn.

### Alternative D: Keep Per-Repo Widget CSS and Enforce Spacing via Lint Only (or Use `10px` Rounded-Rectangle Buttons)

* **Pros:** Per-repo CSS avoids creating a new shared stylesheet file. `10px` rounded-rectangle buttons align more closely with older `srx-site` control corners.
* **Cons:** Lint-only parity still allows drift across selector names (`.btn-primary` vs. `.btn--primary`), hover transforms, radii, and nested double-padding.
* **Reason for Rejection:** Rejected by author: a byte-identical, SHA-256-locked `widgets.css` with unified pill buttons/tabs (`--nx-r-pill`) and `~45%` tighter padding enforces identical widget rendering across all five sites.

### Alternative E: Split Subpages into ~7 Route-Scoped CSS Files Without Minifying First

* **Pros:** Minimizes CSS downloaded per individual subpage route.
* **Cons:** Duplicates rules across small files, risks cold round-trip stalls during View Transitions, bypasses hardcoded single-file verifier and asset-pruner scans (causing pruned-asset `404`s), and ignores low-hanging byte savings from comment stripping and `ARCADE_CSS` ejection.
* **Reason for Rejection:** Rejected by author: minify (`strip_css_comments_and_blank_lines`) and eject `ARCADE_CSS` first, then split only heavy archetypes (`arcade`, `flagship`, `studio`, `pitch`, and at most one `docs.css`) with dynamic `assets/*.css` scans.

### Alternative F: Retune `foundry-hero.jpg` Per Theme (12×2 Matrix)

* **Pros:** Could preserve slightly higher photographic contrast around specific theme hues.
* **Cons:** Multiplies binary assets and maintenance cost across 12 community themes and 2 polarities while still risking contrast regressions behind dense reading tables.
* **Reason for Rejection:** Rejected by author: parameterized `color-mix(in srgb, var(--bg) 86–92%, transparent)` scrims tint automatically across every theme with zero extra images, and removing the photo from dense subpages eliminates table noise.

### Alternative G: Store `site-parity.yaml` in `sharbh` or Centralize `/about/` and `/security/` on `tantrh.com`

* **Pros:** Keeping `site-parity.yaml` in `sharbh` co-locates it with the largest generator (`srx-site`). Centralizing `/about/` and `/security/` removes per-repo pages.
* **Cons:** Placing the cross-brand contract inside one product repo couples corporate governance to `sharbh`. Centralizing `/about/` and `/security/` blurs product-specific security disclosures and threat models across distinct runtimes.
* **Reason for Rejection:** Rejected by author: `Tantrh/tantrh` owns the canonical `site-parity.yaml` (vendored read-only per repo), `/investors/` stays `tantrh.com`-only with 301s, and `/about/` plus `/security/` stay product-scoped.

---

## Non-Functional Requirements

* **Security & Privacy:** Literal `0 B` JS on all Tier-1 routes with `Content-Security-Policy: default-src 'none'; script-src 'none'; ...`. Zero inline `style=`, zero inline scripts, zero `<form>`, zero telemetry, zero third-party requests. Isolated WASM routes keep strict route-scoped `script-src 'self' 'wasm-unsafe-eval'`.
* **Performance & Determinism:** `site.<sha12>.css <= 32 KiB` gzipped and `widgets.<sha12>.css <= 8 KiB` gzipped using deterministic gzip (`mtime(0)`, `os(0)`, `Compression::best()`). Immutable `max-age=31536000, immutable` caching for hashed CSS and `no-cache, must-revalidate` for HTML and `build-manifest.json`.
* **Accessibility:** Worst-case composited WCAG `>= 4.5:1` contrast across built-in, 12 community, and CVD themes in Light and Dark modes. Coarse-pointer targets measure `>= 44x44px`. `mn-site` matches `#morph-f0/f1/f2`, `prefers-reduced-transparency`, `prefers-contrast`, and `forced-colors` backdrop-hide rules.
* **Rollout & Rollback:** Execute Milestones M1–M5 sequentially. Canary-deploy one preview site first and verify `_headers`, `script-src 'none'`, `0 B` JS, immutable CSS filenames, Light/Dark themes, and zero console or HTTP `>= 400` errors before promoting the other four sites. Because HTML references immutable hashed CSS filenames, rolling back to a prior deployment restores matching HTML and CSS atomically without cache skew.

---

## Detailed Implementation Plan

Execute changes across Milestones M0–M5 with zero cross-repo Cargo dependencies. Verify exact paths inside `Tantrh/tantrh` during Milestone M0 before modifying that repository.

### Target Files to Create/Modify

#### A. Canonical Repository (`Tantrh/tantrh`)

1. **`site-parity.yaml` (Create)**
   * **Scope:** Declarative cross-site parity contract (YAML).
   * **Proposed Changes:** Record `nx_css_sha256`, `widgets_css_sha256` (locked after M2), `site_css_gzip_cap_bytes: 32768`, `widgets_css_gzip_cap_bytes: 8192`, `tier1_js_bytes: 0`, `tier1_csp_script_src: "'none'"`, `referrer_policy`, `max_widget_raw_padding_rem: 0.74`, `max_hero_ctas: 2`, `coarse_pointer_min_px: 44`, `banned_copy_patterns`, and `route_ownership`.
2. **`crates/tn-site/assets/widgets.css` (Create)**
   * **Scope:** Byte-identical shared widget stylesheet (CSS).
   * **Proposed Changes:** Own `.card`, `.card-link`, `.nx-bento-card`, `[popover]`, `.pop-head`, `.pop-close`, `.rail-cell`, `.code-frame`, `.code-head`, `.code-frame pre`, `.proof-receipt`, `.proof-receipt-body`, `.alert`, `.table-scroll`, `.stage-shell`, `.stage-topbar`, `.stage-tab`, `.stage-panes`, `.btn`, `.btn-primary`, `.btn-sm`, `.btn-row`, `.status-pill`, `.badge-pill`, `.filter-pill`, `.hero-badge`, `.nx-*` spacing normalizers, and the `@media (pointer: coarse)` `44x44px` hit-target rule using `--nx-*` tokens only.
3. **`crates/tn-site/assets/nx.css` & `crates/tn-site/src/nx.rs` (Modify — header comment only)**
   * **Scope:** Shared layout stylesheet/header metadata.
   * **Proposed Changes:** Update header comment lists to name all five domains (`sharbh.dev`, `prangri.dev`, `shulni.dev`, `mandrh.dev`, `tantrh.com`). Keep `nx.css` bytes otherwise locked (`2c81960d82fc14570a9366a1c097c73f2d50f389b4747112780ca5e4c9abb047`) if header change is deferred until next coordinated lock bump.
4. **`crates/tn-site/` generator, assets, verifier, `_headers`, manifest, and tests (Modify — exact files confirmed in M0)**
   * **Scope:** Static generator for `tantrh.com`.
   * **Proposed Changes:** Vendor `site-parity.yaml`, remove `prefs.js` emission and `<script>` tags on Tier-1 routes, enforce `script-src 'none'`, emit immutable `<name>.<sha12>.css` files (including `widgets.<sha12>.css`), apply parameterized Light-mode hero scrims, omit `foundry-hero.jpg` on dense subpages, remove forked widget rules, keep `tantrh.com` free of forced CLI strips, update `build-manifest.json` (`schema_version: 2`), and migrate tests to assert `js=0` and raw widget padding `< 0.75rem`.
5. **`.github/workflows/` parity gate (Create)**
   * **Scope:** Umbrella CI workflow.
   * **Proposed Changes:** Compare all five emitted `build-manifest.json` files against `site-parity.yaml` (checking `nx_css_sha256`, `widgets_css_sha256`, `tier1_js_bytes == 0`, `tier1_csp_script_src`, `css_assets[]` caps, `hero_contract_pass`, and `widget_padding_lint_pass`).

#### B. Sharbh (`Tantrh/sharbh`, `tools/srx-site/`)

6. **`tools/srx-site/site-parity.yaml` (Create)** — Read-only vendored copy of `Tantrh/tantrh`'s `site-parity.yaml` for offline `cargo test`.
7. **`tools/srx-site/assets/widgets.css` (Create)** — Read-only byte-identical copy of `Tantrh/tantrh`'s `widgets.css`.
8. **`tools/srx-site/assets/tokens.css` (Modify)**
   * **Proposed Changes:** Remove forked widget rules moved to `widgets.css` (`.btn`, `.btn-primary`, `.btn-sm`, `.btn-row`, `.card`, `.card-link`, `.pop-close`, `[popover]`, `.rail-cell`, `.code-frame`, `.proof-receipt`, `.status-pill`, `.badge-pill`, `.filter-pill`, `.ade-stage`/`.ade-topbar`/`.ade-tab`). Tighten `H1` clamp max to prevent 3-line wrap at `1024–1280px`. Replace Light-mode `58%`/`42%` scrim stops with `color-mix(in srgb, var(--bg) 86–92%, transparent)`. Restrict `foundry-hero.jpg` off dense subpage `.page-backdrop` rules. Add safe wrapping to `.hero-lanes`.
9. **`tools/srx-site/src/theme.rs` (Modify)**
   * **Proposed Changes:** Remove `PREFS_JS_REL`, `PREFS_JS`, `prefs_js_sri`, and `prefs.js` file write. Emit `site.<sha12>.css`, `themes.<sha12>.css`, `widgets.<sha12>.css`, and route CSS (`arcade`, `flagship`, `studio`, `pitch`) with deterministic 12-char SHA-256 filenames (replacing FNV-1a `?v=` hashes). Update `prune_unreferenced_brand_assets` to scan all emitted `assets/*.css` files dynamically for `url(...)` references.
10. **`tools/srx-site/src/routes.rs` (Modify)**
    * **Proposed Changes:** Update `WEBSITE_HEADERS_BASE` and `WEBSITE_HEADERS_ARCADE` to `script-src 'none'` on Tier-1 routes (preserving `'wasm-unsafe-eval'` strictly on `/learn/play/*`) and set `Cache-Control: public, max-age=31536000, immutable` on `/assets/*.css` plus `no-cache, must-revalidate` on HTML. Remove `<script>` tags referencing `prefs.js`. Switch `<link>` tags to immutable SHA-256 CSS filenames (`site`, `themes`, `widgets`, plus route CSS). Update hero markup: cut CTAs `3 -> 2` with primary CTA label distinct from first tab, rename `.ade-stage`/`.ade-topbar`/`.ade-tab` to `.stage-shell`/`.stage-topbar`/`.stage-tab`, dock one `user-select: all` CLI command inside `.stage-topbar`, move `.hero-lanes` below `800px`, consolidate header utilities to `Light | System | Dark` + `Appearance` popover + GitHub icon, and align copy to `"0 B JS · 0 B telemetry · 0 B third-party JS"`.
11. **`brand/narrative.yaml` (Modify)**
    * **Proposed Changes:** Shorten hero `subhead` from 2 sentences (31 words) to 1 sentence (`<= 22` words). Ensure primary CTA label differs from the first `.stage-tab` label (`Attack vs. Contain`).
12. **`tools/srx-site/src/manifest.rs` (Modify)**
    * **Proposed Changes:** Bump `schema_version` to `2` and add `nx_css_sha256`, `widgets_css_sha256`, `tier1_js_bytes`, `tier1_csp_script_src`, `css_assets[]`, `hero_contract_pass`, and `widget_padding_lint_pass`.
13. **`tools/srx-site/src/verify.rs` (Modify)**
    * **Proposed Changes:** Replace hardcoded CSS filename lists with dynamic scans across all emitted `assets/*.css` files (gzip caps, `url(...)`, combined `@keyframes` uniqueness). Enforce `tier1_js_bytes == 0`, zero `<script>` tags on Tier-1 routes, and `script-src 'none'` in `_headers`. Add raw widget padding lint (`>= 0.75rem` banned outside outer gutters), banned-copy regex check, hero CTA/order check, worst-case WCAG `>= 4.5:1` composited contrast check across default/community/CVD themes, and `site-parity.yaml` verification.
14. **`tools/srx-site/src/lib.rs` (Modify)** — Pass immutable stylesheet names and new manifest fields from `build_site` into `BuildManifest`.
15. **`tools/srx-site/tests/hardening.rs` & `tools/srx-site/tests/integration.rs` (Modify)** — Migrate `prefs.js` / `PREFS_JS` assertions to enforce `js=0`, `script-src 'none'`, immutable CSS `<link>` order, `widgets.css` SHA-256 lock, hero cut (`<= 2` CTAs, distinct label, `.hero-lanes` below fold), WCAG contrast, and `>= 44px` coarse-pointer targets.

#### C. Prangri (`Tantrh/prangri`, `crates/pn-site/`)

16. **`crates/pn-site/site-parity.yaml` (Create)** — Read-only vendored copy of `site-parity.yaml`.
17. **`crates/pn-site/assets/widgets.css` (Create)** — Byte-identical copy of `widgets.css`.
18. **`crates/pn-site/assets/tokens.css` (Modify)** — Remove forked widget rules and hardcoded widget padding (`.rail-cell`, `.code-frame pre`, `.term-cinema`, `.stack-slab`, `[popover]`, `.pop-close`, `.btn`, `.btn-row`). Parameterize Light-mode scrims with `color-mix(in srgb, var(--bg) 86–92%, transparent)`, omit `foundry-hero.jpg` on dense subpages, and tighten `H1` clamp max.
19. **`crates/pn-site/src/prangri/theme.rs` (Modify)** — Port `strip_css_comments_and_blank_lines` from `srx-site`, eject `ARCADE_CSS` from `site.css`, remove `prefs.js` emission, emit immutable `<name>.<sha12>.css` files (`site`, `themes`, `widgets`, `arcade`, `flagship`), and scan all emitted `assets/*.css` in `prune_unreferenced_brand_assets`.
20. **`crates/pn-site/src/core/edge.rs` (Modify)** — Enforce `script-src 'none'` on Tier-1 routes (preserving `/play/*` WASM override), add `Cache-Control: public, max-age=31536000, immutable` for `/assets/*.css`, and extend `BuildManifest` to `schema_version: 2`.
21. **`crates/pn-site/src/prangri/routes.rs` (Modify)** — Remove `prefs.js` `<script>` tags, emit ordered immutable CSS `<link>` tags, cut CTAs `3 -> 2`, trim lead to 1 sentence, rename stage chrome to `.stage-shell`/`.stage-topbar`/`.stage-tab`, dock `user-select: all` CLI in `.stage-topbar`, consolidate header utilities, and update copy to `"0 B JS · 0 B telemetry · 0 B third-party JS"`.
22. **`crates/pn-site/src/core/verify.rs` (Modify)** — Use deterministic gzip (`mtime(0)`, `os(0)`, `Compression::best()`), dynamic `assets/*.css` scans, combined `@keyframes` uniqueness, `js=0` / `script-src 'none'` checks, raw widget padding lint, WCAG `4.5:1` check, hero contract check, and `site-parity.yaml` check.
23. **`crates/pn-site/src/lib.rs` (Modify)** — Wire new manifest fields and immutable asset paths.
24. **`crates/pn-site/tests/integration.rs` (Modify)** — Migrate `prefs.js` tests to `js=0` and add parity, hero, contrast, and widget lint assertions.

#### D. Shulni (`Tantrh/shulni`, `crates/sn-site/`)

25. **`crates/sn-site/site-parity.yaml` (Create)** — Read-only vendored copy of `site-parity.yaml`.
26. **`crates/sn-site/assets/widgets.css` (Create)** — Byte-identical copy of `widgets.css`.
27. **`crates/sn-site/assets/base.css` (Modify)** — Remove forked widget rules and hardcoded padding (`.rail-cell`, `.code-frame pre`, `.alert`, `.proof-receipt`, `[popover]`, `.pop-close`, `.btn`, `.btn-row`). Parameterize Light-mode scrims with `color-mix(in srgb, var(--bg) 86–92%, transparent)`, omit `foundry-hero.jpg` on dense subpages, and tighten `H1` clamp max.
28. **`crates/sn-site/src/theme.rs` (Modify)** — Port `strip_css_comments_and_blank_lines`, eject `ARCADE_CSS` from `site.css`, remove `prefs.js` emission, emit immutable `<name>.<sha12>.css` files, and scan all emitted `assets/*.css` in `prune_unreferenced_brand_assets`.
29. **`crates/sn-site/src/routes.rs` (Modify)** — Remove `prefs.js` `<script>` tags, emit ordered immutable CSS `<link>` tags, enforce `script-src 'none'` on Tier-1 `_headers`, cut CTAs `3 -> 2`, trim lead to 1 sentence, unify `.stage-shell` + docked `user-select: all` CLI, consolidate header utilities, and remove same-page `"0 B JS"` contradictions.
30. **`crates/sn-site/src/manifest.rs` (Modify)** — Add `schema_version: 2` parity fields.
31. **`crates/sn-site/src/verify.rs` (Modify)** — Standardize deterministic gzip, dynamic `assets/*.css` scans, `@keyframes` uniqueness, `js=0` / `script-src 'none'`, raw widget padding lint, WCAG `4.5:1` check, hero contract check, and `site-parity.yaml` check (keep global `<form` ban).
32. **`crates/sn-site/src/lib.rs` (Modify)** — Wire new manifest fields and immutable asset paths.
33. **`crates/sn-site/tests/integration.rs` (Modify)** — Migrate `prefs.js` tests to `js=0` and add parity, hero, contrast, and widget lint assertions.

#### E. Mandrh (`Tantrh/mandrh`, `crates/mn-site/`)

34. **`crates/mn-site/site-parity.yaml` (Create)** — Read-only vendored copy of `site-parity.yaml`.
35. **`crates/mn-site/assets/widgets.css` (Create)** — Byte-identical copy of `widgets.css`.
36. **`crates/mn-site/assets/base.css` (Modify)** — Remove forked widget rules (`.btn--primary`, `.container .nx-*` overrides lines 945–949, `.stack-slab`, `[popover]`, `.rail-cell`, `.proof-receipt`). Port `#morph-f0/f1/f2`, `prefers-reduced-transparency`, `prefers-contrast`, and `forced-colors` backdrop-hide rules. Parameterize Light-mode scrims and omit `foundry-hero.jpg` on dense subpages.
37. **`crates/mn-site/src/lib.rs`, `src/assets.rs`, `src/headers.rs`, `src/manifest.rs`, `src/verify.rs`, `src/routes.rs`, `src/main.rs` (Modify / Create split modules)**
    * **Proposed Changes:** Split the 4,984-line `src/lib.rs` into focused modules (`assets`, `headers`, `manifest`, `verify`, `routes`). Add `mn-site check` CLI subcommand in `src/main.rs`. Port `strip_css_comments_and_blank_lines`, switch `flate2::Compression::default()` to deterministic `Compression::best()` with `mtime(0)` / `os(0)`, remove `PREFS_JS` / `prefs.js`, switch Tier-1 CSP to `script-src 'none'` (preserving `/play/*` WASM override), align `Referrer-Policy` to `strict-origin-when-cross-origin`, add `Cache-Control: public, max-age=31536000, immutable` for `/assets/*.css`, normalize `.btn-primary`, `.cli-strip-label`, `<main id="content">`, and `.stage-shell`, cut CTAs `3 -> 2`, relocate `.hero-lanes` below `800px`, dock `user-select: all` CLI in `.stage-topbar`, add forbidden-token/banned-copy/padding/WCAG/hero/parity checks in `src/verify.rs`, and update `BuildManifest` to `schema_version: 2`.

#### F. Umbrella Header Sync (Optional Coordinated Lock Bump)

38. **`nx.css` & `nx.rs` across all five repos (Modify only on coordinated lock bump)** — Update stale header comments listing only three domains to list all five domains, and update `nx_css_sha256` atomically in `site-parity.yaml` across all five repos.

### Verification Plan

* **Compilation & Standalone Builds:** Run `cargo test --manifest-path <crate>/Cargo.toml` independently in all five repositories (`srx-site`, `pn-site`, `sn-site`, `mn-site`, `tn-site`) with zero cross-repo Cargo dependencies.
* **Offline Verifier Gates:** Run each site's `check` subcommand (including new `mn-site check`) confirming:
  * `site.<sha12>.css <= 32 KiB` gzipped and `widgets.<sha12>.css <= 8 KiB` gzipped (deterministic `mtime(0)`, `os(0)`, `Compression::best()`).
  * `nx_css_sha256` and `widgets_css_sha256` match `site-parity.yaml` identically across all five manifests.
  * `tier1_js_bytes == 0`, zero `<script>` tags on Tier-1 routes, and `script-src 'none'` in `_headers`.
  * Zero raw hardcoded widget `padding >= 0.75rem` outside outer page gutters.
  * Combined `@keyframes` uniqueness across emitted `assets/*.css` and zero pruned-asset `404`s.
  * Worst-case composited WCAG `>= 4.5:1` contrast across default, 12 community, and CVD themes in Light and Dark modes.
  * Hero contract (`<= 2` CTAs, primary CTA distinct from first tab, 1-sentence lead, `.hero-lanes` below `800px`) and banned-copy regexes pass.
* **Sharbh Doc & Hook Checks:** Inside a detached `~/Knowledge/worktrees/sharbh-<slug>` worktree, run `cargo xtask docs check` and commit with SSH-signed DCO (`-s`).
* **Canary Deploy & Live Browser Audit:** Deploy one preview site first, then inspect all five sites at `1280x800` (Light, System, Dark, plus `#pal-nord` and `#pal-dracula`) and `375x812` coarse-pointer mobile. Confirm zero console errors, zero HTTP `>= 400`, zero horizontal clipping, stage + docked CLI visible above `800px`, `>= 44x44px` touch targets, `0 B` JS network transfers on Tier-1 routes, and immutable `Cache-Control` headers.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1109/tvcg.2009.113`](https://doi.org/10.1109/tvcg.2009.113) | `adopt` | [editor](../research/editor.md) | Machado (2009) grounds linear-RGB CVD simulation matrices and automated WCAG `>= 4.5:1` composited contrast verification across default, community, and CVD themes. |
| [`2306.05499v3`](https://arxiv.org/abs/2306.05499v3) | `threat` | [security](../research/security.md) | Prompt-injection and client-script threat classes motivate literal `0 B` JS Tier-1 routes and strict `script-src 'none'` CSP headers. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `baseline` | [editor](../research/editor.md) | Human response-time thresholds bound the `32 KiB` `site.css` and `8 KiB` `widgets.css` gzip caps, immutable caching, and instant pure-CSS `:has()` interactions. |

---

*Drafted with EGM*
