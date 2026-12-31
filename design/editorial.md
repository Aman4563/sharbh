# Five-Site Architectural Editorial Redesign

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** 2026-12-30
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Scope:** `sharbh.dev`, `prangri.dev`, `shulni.dev`, `mandrh.dev`, `tantrh.com`

--------------------------------------------------------------------------------

## Overview

This design replaces the current boxed card, pill-button, dark-photo, and settings-cockpit visual system across all five Tantrh websites (`tantrh.com`, `sharbh.dev`, `prangri.dev`, `shulni.dev`, and `mandrh.dev`) with a single **Architectural Editorial** system modeled on restrained systems-software publications (Oxide, Anthropic, Ghostty). Every Tier-1 route (marketing, documentation, and catalogs) remains strictly `0 B JS` with `Content-Security-Policy: script-src 'none'`, and every existing WebAssembly and replay Sandbox route stays intact with zero broken URLs.

Prior `M0`–`M5` work already landed `0 B JS`, `script-src 'none'`, content-hashed immutable CSS, `Trika`/`Sharbh Vyuha` renames to `Tantrh`, and `Tantrh/tantrh/.github/workflows/parity.yml` on `origin/main` across all five repositories. This design supersedes the **visual and homepage contract** of [websites.md](./websites.md) while keeping its security, caching, and zero-JS invariants.

## The Problem

1. **Control-panel clutter instead of product clarity.** Every page currently loads a 24-palette / 6-FX / 3-density `Appearance` popover, `themes.<sha12>.css` (12 redundant community palettes), hidden radio inputs, pill-radius buttons (`999px`), hover-lift cards, and CSS radio-button tab/stepper widgets. Standardizing those pieces made all five sites uniformly heavy rather than credible.
2. **Slab-serif monospace leak across all five live sites.** All five stylesheets place `"Sharbh Mono Nerd Font"` first in `--*-font-mono`. In `tools/srx-font/src/foundry.rs`, `"Sharbh Mono Nerd Font"` patches **`Go Mono` (`BSD-3-Clause`), a slab-serif monospace font**, producing visible serifs on every eyebrow, status badge, CLI strip, code block, and tabular metric.
3. **Photo and raster-emblem clash.** Dark metallic `foundry-hero.jpg` backgrounds and opaque dark-square `icon.jpg` emblems clash harshly on neutral editorial surfaces and divert attention from actual technical proof.
4. **Internal jargon and scope creep on front doors.** Homepages currently expose internal IDs (`SEAM-04`, `G17.5`, `PN-F-*`, `inv-16e/16f`), ADR numbers, `Act-1 / Act-2`, `Track A / B`, `v0.0.1 Pre-GA` hero pills, `"4.1x unmeasured"` gauges, a 136-character uncloned `cargo build` command string (`sharbh.dev`), wave logs, and arcade game links—hurting comprehension and CTO/CISO credibility within the first 10 seconds.
5. **Broken zero-JS polarity toggle illusion.** Manual `Light | System | Dark` switches inside the header rely on `:has()` CSS radios that reset to OS polarity on every page click under `script-src 'none'`, reading as broken navigation state.
6. **Subpage divergence risk.** Updating only `/` while leaving `/docs/`, `/tools/`, `/crates/`, `/waves/`, `/gates/`, and `/brand/` on legacy pill/glass chrome splits every domain into two clashing aesthetics.

## Goals

* **Zero-JS editorial restraint:** Keep `tier1_js_bytes == 0` and `script-src 'none'` on every Tier-1 route while capping every homepage at `5–6` top-level `<section>` bands with `1px` hairline dividers, neutral Light/Dark surfaces, single calibrated pillar accent per site, and crisp `4–6px` button radii.
* **Strict zero-serif Tier-1 typography:** Replace `Go Mono` (`Sharbh Mono Nerd Font`) and `Sharbh Nerd Font` on Tier-1 marketing/docs chrome with zero-byte native sans-serif (`--font-sans`) and pure sans-serif monospace (`--font-mono`: `ui-monospace, "SF Mono", Menlo, Consolas, monospace`). Zero `OFL-1.1` webfonts, zero font binaries committed to Git, zero WOFF2/Brotli crates.
* **One global chrome across all Tier-1 routes:** Delete `COMMUNITY_THEMES` / `themes.<sha12>.css`, `#appearance-popover`, `#morph-f0..f5`, `#density-*`, `foundry-hero.jpg`, and `icon.jpg` from all Tier-1 routes on all five domains (keeping official `brand/tokens.toml` specimens isolated inside `/brand/` via route-scoped `studio.<sha12>.css`, and keeping master raster files in Git for `srx-brand` and favicon generation).
* **OS-native polarity in the header:** Use `prefers-color-scheme` (`color-scheme: light dark`) in the header with zero resetting manual toggle; keep any manual polarity preview strictly in a quiet footer note or `/brand/`.
* **Transparent vector SVG marks:** Replace opaque `icon.jpg` header/hero emblems with transparent flat vector marks (`brand/print/mark-{dark,light}.svg` or `brand/assets/mono.svg`), verified for optical legibility at `24–28px`.
* **Ten-second plain-English comprehension:** Remove internal gate IDs, ADR numbers, `Act-1/2`, `Track A/B`, wave logs, `"unmeasured"` gauges, `136-char` hero build strings, and arcade links from homepages and primary top navigation. Replace radio-tab hero stages with concrete, static domain-native proof visuals (`<pre><code>` diptych/diff, real framebuffer PNG, inline CSS-tokenized architectural SVGs).
* **Canary-first, measurable rollout:** Prove the visual system on `sharbh.dev` first via CSS variable overrides (zero `nx.css` lock churn during tuning), then land one clean editorial `nx.css` v2 cut bridged by a temporary dual-hash `[v1, v2]` allowlist in `Tantrh/tantrh/site-parity.yaml`. Enforce Tier A pure-Rust build gates and Tier B viewport gates (`1280x800`, `1024x768`, `768x1024`, `375x812`, Light & Dark).
* **Zero broken URLs or Sandbox regressions:** Preserve every existing Sandbox WASM/replay route and `! Content-Security-Policy` detach header verbatim (explicitly including `shulni.dev`'s `/learn/{effects,arena,secrets,cas,ffi,pqc}/*`, `/learn/{forge..slaghop}/*`, `/learn/studio/*`, `sharbh.dev`'s `37` Sandbox blocks, `prangri.dev`'s `/play/*`, and `mandrh.dev`'s `/play/*`).

## Non-Goals

* Adding JavaScript to Tier-1 marketing, documentation, or catalog routes.
* Relaxing the `AGENTS.md` §1 `OFL-1.1` ban to bundle `Inter`, `Geist`, `IBM Plex`, `Plus Jakarta Sans`, or `JetBrains Mono`, or adding a WOFF2/Brotli encoder crate.
* Deleting `brand/assets/icon.jpg` or `brand/assets/foundry-hero.jpg` from Git (required by `srx-brand`, `brand/manifest.yaml`, and favicon generation).
* Deleting `/brand/`, `/showcase/`, `/learn/`, `/play/`, or `/contain/replay/` routes.
* Splitting `mandrh/crates/mn-site/src/lib.rs` (5,461 lines) or rewriting historical ADRs / `design/*.md` archives inside this visual overhaul.
* Authoring ornate marketing illustrations where semantic `<pre><code>`, real framebuffer PNGs, or existing `diagrams.rs` SVGs communicate technical facts more clearly.

## Open Questions

* **Question 1 (`Tantrh/tantrh` transparent SVG mark):** `Tantrh/tantrh` is not checked out inside `/Users/sarvex/Knowledge/sharbh`. Does it already ship transparent `mark-light.svg` / `mark-dark.svg` files, or do we need to author clean flat vectors matching `PillarKind::Tantrh` during Phase 0?
* **Question 2 (Cross-repo `pn-web` Cargo dependency in `mn-site`):** Should `mandrh/crates/mn-site/Cargo.toml` keep its pinned Git dependency on `Tantrh/prangri` (`pn-web`) during the v2 rollout, or vendor `nx.css` + `nx.rs` locally to restore zero cross-repo Cargo dependencies?
* **Question 3 (`Go Mono` in `srx-font` long-term):** Should a separate follow-up PR swap `Go Mono` (`BSD-3-Clause`, slab-serif) for `Roboto Mono` (`Apache-2.0`, sans-serif) inside `tools/srx-font/src/foundry.rs` so `/fonts/` and `/brand/` specimens are also serif-free?
* **Question 4 (Canary header polarity preview):** Should the quiet footer include a `Preview Light / Dark (current page)` note on Tier-1 routes, or omit manual polarity controls everywhere outside `/brand/`?

## Critical User Journeys (CUJs)

### CUJ 1: First-Time Senior Engineer Evaluating `sharbh.dev` (10-Second Scan)

* **Given**: A visitor arrives at `https://sharbh.dev/` on a `1280x800` display in OS Light or Dark mode with zero cached assets.
* **When**: The page loads (`0 B JS`, `script-src 'none'`, zero webfont download for headings/body/code).
* **Then**: The visitor sees a transparent vector SVG mark, a crisp `56–60px` header (`Features`, `Docs`, `Tools`, `Specs`, `Learn`, `GitHub`), a left-aligned asymmetric hero (`<= 680px` tall) with a 2-line sans-serif `H1`, 1-sentence plain-English lead, 2 crisp `4–6px` buttons, and a static `<pre><code>` diptych comparing an uncontained agent against Sharbh (`DENY`, `0 B leaked`, `/undo` restored)—with zero serif glyphs, zero photo backdrop, zero internal IDs, and zero radio-pill tabs.

### CUJ 2: Moving From Homepage to `/docs/` and `/brand/` Without Visual Shock

* **Given**: A visitor reads `sharbh.dev/` and clicks `Docs`, then `Brand`.
* **When**: Both subpages load under the same OS `prefers-color-scheme`.
* **Then**: `/docs/` shares the exact same neutral editorial header, footer, `1px` hairlines, zero-serif typography, and `4–6px` controls—no polarity flash, no pill/glass regression, and no `themes.<sha12>.css` download. On `/brand/`, official `brand/tokens.toml` theme specimens render inside isolated `data-specimen-theme` frames powered by route-scoped `studio.<sha12>.css` without mutating global page chrome.

### CUJ 3: CTO Reviewing All Five Tantrh Domains for Cohesion and Independence

* **Given**: A CTO clicks through `tantrh.com`, `sharbh.dev`, `prangri.dev`, `shulni.dev`, and `mandrh.dev`.
* **When**: Each homepage loads in Light or Dark mode.
* **Then**: All five domains share the identical structural chassis (header, footer Tantrh Suite index, `4px` spacing grid, zero-serif typography, `5–6` bands, `<= 3600px` total height) while each product is distinct in under 500 ms via its calibrated pillar accent and native proof visual (Sharbh: containment diptych; Prangri: real framebuffer PNG; Shulni: `.sn` → C11 comparison; Mandrh: sealed speculative-fork SVG; Tantrh: decoupled stack boundary SVG). No domain shows `Trika`, `Vyuha`, `Act-1/2`, or arcade links on `/`.

### CUJ 4: Mobile Engineer on `375x812` Coarse-Pointer Viewport

* **Given**: A visitor opens any of the five homepages or `/docs/` at `375x812` with touch input.
* **When**: The page renders and the visitor scrolls vertically or scrolls a code block horizontally.
* **Then**: Document `scrollWidth <= 375px`, hero CTAs stack at `>= 44px` height, SVG schematics stay legible (`>= 10px` rendered labels or clean horizontal scroll), and `<pre><code>` blocks scroll horizontally without clipping page chrome.

### CUJ 5: User Launching an Existing Sandbox WASM / Replay Route

* **Given**: A visitor navigates to `/contain/replay/`, `/learn/studio/`, `/learn/play/<game>/` (`sharbh.dev`), `/learn/{effects,arena,secrets,cas,ffi,pqc}/*` (`shulni.dev`), or `/play/*` (`prangri.dev`, `mandrh.dev`).
* **When**: The Sandbox route loads over HTTPS.
* **Then**: The route returns `200 OK` framed inside the clean editorial header/footer with its isolated `! Content-Security-Policy` detach header (`script-src 'self' 'wasm-unsafe-eval'` or replay `img-src 'self' blob:`) and zero Tier-1 CSP collision.

## Technical Plan (Architecture)

### System Architecture & Tier Separation

All five static site generators emit two strictly isolated runtime tiers sharing one neutral **Architectural Editorial** chrome (`56–60px` header + 4-column hairline footer):

```mermaid
flowchart TD
  subgraph Tokens["Canonical Brand and Token Sources"]
    BT["brand/tokens.toml (Web Editorial Register)"]
    PM["brand/print/mark-dark.svg and mark-light.svg"]
    PY["Tantrh/tantrh/site-parity.yaml (dual-hash v1, v2)"]
  end

  subgraph Shared["Shared Editorial Core (pn-web v2)"]
    CORE["nx.sha12.css v2 (max 8 KiB gz, flat hairlines, 4-6px)"]
    INT["interactive.sha12.css (route-scoped docs/demos)"]
    STU["studio.sha12.css (route-scoped /brand/ specimens)"]
  end

  subgraph Tier1["Tier-1 Routes (0 B JS, script-src 'none')"]
    HOME["/ (5-6 bands, max 3600px, no themes.css)"]
    DOCS["/docs/, /tools/, /crates/, /waves/, /gates/"]
    BRAND["/brand/ (isolated data-specimen-theme frames)"]
  end

  subgraph Tier2["Tier-2 Sandbox Routes (! Content-Security-Policy)"]
    PLAY["sharbh /learn/play/*, prangri & mandrh /play/*"]
    STUDIO["/learn/studio/* and shulni /learn/drill/*"]
    REPLAY["sharbh /contain/replay/* (img-src 'self' blob:)"]
  end

  BT --> CORE
  PM --> HOME
  PM --> DOCS
  PY --> HOME
  CORE --> HOME
  CORE --> DOCS
  INT --> DOCS
  CORE --> BRAND
  STU --> BRAND
  CORE --> PLAY
  CORE --> STUDIO
  CORE --> REPLAY
```

### 1. Web Editorial Surface Register & Token Grammar

Declare a dedicated **Web Editorial Surface Register** inside `brand/tokens.toml` so neutral marketing canvases do not collide with tinted IDE/terminal product themes (`#FFF3F7`, `#E4F4FF`, `#EFFDF6`, `#F6E5F0`):

| Semantic Token | Light Mode | Dark Mode | Role |
| :--- | :--- | :--- | :--- |
| `--bg` | `#FFFFFF` | `#0A0B0D` | Primary page canvas (zero photo background) |
| `--bg-subtle` | `#F7F7F8` | `#111317` | Code frames, table headers, quiet footer band |
| `--ink` | `#0A0B0D` | `#F4F4F5` | Display headings, primary copy |
| `--ink-muted` | `#52525B` | `#A1A1AA` | Leads, captions, metadata (`>= 4.5:1` verified) |
| `--border` | `#E4E4E7` | `#27272A` | `1px` structural hairline dividers and grids |
| `--border-strong` | `#D4D4D8` | `#3F3F46` | Control outlines, focused specimen borders |
| `--r-sm` / `--r-md` | `4px` / `6px` | `4px` / `6px` | Buttons, inputs, code frames (zero `999px` pills on buttons) |
| `--shadow-*` | `none` | `none` | Flat architectural elevation |

Each site supplies **one** calibrated `--accent` / `--accent-ink` pair (verified in OKLCH lightness/chroma bands by `srx-docgen::tokens` for WCAG `>= 4.5:1` text contrast and Machado 2009 CVD separability `ΔE_OK >= 0.12`).

**Strict `4px` spacing rhythm:** `4, 8, 12, 16, 24, 32, 48, 64, 96px` (`0.25rem` increments). Section bands use `64–96px` desktop vertical padding (`44px` mobile) separated by `1px solid var(--border)` rules. Multi-column grids use collapsed hairlines (`background: var(--border); gap: 1px`) rather than floating shadowed cards.

### 2. Strict Zero-Serif Typography Stack

* **Root cause addressed:** `"Sharbh Mono Nerd Font"` patches `Go Mono` (`BSD-3-Clause`), a slab-serif monospace face. Remove both `"Sharbh Nerd Font"` and `"Sharbh Mono Nerd Font"` from Tier-1 `--*-font-sans` and `--*-font-mono`.
* **Tier-1 `--font-sans` (`0 B` transfer):** `"SF Pro Text", "SF Pro Display", "Segoe UI Variable", system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif` with display tracking `-0.025em` to `-0.03em`, display leading `1.06–1.08`, body `16px` / `1.6`, measure `62–68ch`, `font-weight: 500–600`.
* **Tier-1 `--font-mono` (`0 B` transfer, zero serifs):** `ui-monospace, "SF Mono", Menlo, Consolas, monospace` for code blocks, CLI commands, eyebrows, and `font-variant-numeric: tabular-nums` metrics.
* **Specimens & CI alignment:** Keep the existing `Apache-2.0 AND BSD-3-Clause` WOFF 1.0 pipeline (`srx-font`, `font/woff`, `font-src 'self'`) loaded only on `/fonts/` and `/brand/` so all existing `fonts-sync.yml` / `website.yml` `.woff` checks stay green without relaxing `AGENTS.md` §1's `OFL-1.1` ban. Align `--foundry-dir` and `font_engine` manifest telemetry across all five CI workflows.

### 3. Global `page_shell`, CSS Layering & Two-Step `pn-web` Decoupling

* **Remove globally across ALL Tier-1 routes (not just `/`):** `#appearance-popover`, `#morph-f0..f5`, `#density-*`, `#pal-*`, `#cvd-safe`, `COMMUNITY_THEMES` / `themes.<sha12>.css`, `foundry-hero.jpg` (CSS + `<link rel="preload">`), `icon.jpg` in header/hero, `.forge-beam`, `.gradient-text`, scroll-driven `px-*` animations, and `backdrop-filter` blur.
* **Two-step `pn-web` rollout:**
  1. **Canary (`sharbh.dev`, zero `nx.css` lock churn):** Override bridged variables in `tools/srx-site/assets/tokens.css` (`--srx-r-xs/sm: 4px; --srx-r-ctrl/md/lg/pill: 6px; --srx-shadow-*: none;`) so editorial geometry renders immediately while `nx.1104b91ba98b.css` remains unchanged during visual tuning.
  2. **Unified v2 cut (`pn-web`):** Refactor `prangri/crates/pn-web/src/components.css` into thin editorial `nx.<sha12>.css` v2 (`<= 8 KiB` gz, zero pills/morph/density/hover-lift). Move heavy demo widgets (`.nx-stepper`, `.nx-compare`, `.nx-gauges`, `.nx-bento`) into route-scoped `interactive.<sha12>.css`. Add a temporary `allowed_nx_css_sha256: [v1, v2]` list in `Tantrh/tantrh/site-parity.yaml`, roll out sibling repos atomically, then tighten strictly to `[v2]`.
* **Canonical 5-Domain Header (`56–60px`, opaque `var(--bg)`, `1px` bottom rule):**
  * *Left:* Transparent vector SVG mark (`24–28px` from `brand/print/mark-{dark,light}.svg`, simplified if `256×256` print facets alias below `32px`), preceded by quiet monospace `TANTRH /` link on the four product sites.
  * *Center (identical on desktop & mobile drawer):* `tantrh.com`: `Platform`, `Architecture`, `Research`, `Security`, `Investors`. `sharbh.dev`: `Features`, `Docs`, `Tools`, `Specs`, `Learn` (`Brand` remains in footer and Docs Hub; route-scoped `features.<sha12>.css <= 4 KiB` gz loads only on `/features/`). Other product sites: `Docs`, single-slot catalog (`Crates` / `Waves` / `Gates`), `Specs`, `Brand`, optional `Learn` (zero `Play` arcade links in primary nav).
  * *Right:* `GitHub` icon link only. Polarity follows OS `prefers-color-scheme` (`color-scheme: light dark`); no resetting manual toggle in header.
* **Canonical Footer:** 4-column `1px` hairline grid across all five domains; Column 4 always renders the **Tantrh Suite** index (`tantrh.com`, `sharbh.dev`, `prangri.dev`, `shulni.dev`, `mandrh.dev`, `/investors/`, `/security/`), plus a quiet wire-footprint colophon (`0 B JS · <N> KiB CSS · script-src 'none' · <sha7>`).

### 4. Five-to-Six Section Homepage Blueprint & Per-Site Proof Visuals

Every homepage is capped at `5–6` top-level `<section>` bands (`data-band="1"..="5|6"`), zero internal IDs (`SEAM-04`, `G17.5`, `PN-F-*`, `Act-1/2`, `Track A/B`), zero wave logs, zero `"unmeasured"` gauges, zero `136-char` build commands, and zero arcade links:

1. **Band 1 — Asymmetric Hero** (`>= 1024px`: `7fr / 5fr`, `gap: clamp(2rem, 4vw, 4rem)`, left-aligned, `<= 680px` tall; `768–1023px`: 1-col stack, visual below CTAs `max-width: 560px`; `<= 767px`: 1-col stack, full-width `>= 44px` buttons below `480px`, `overflow-x: auto` code, `max-height: 280px` SVG).
2. **Band 2 — Core Pillars / Proof Grid** (3–4 column collapsed `1px` hairline grid; plain-English value statements).
3. **Band 3 — Receipt Strip** (3–4 tabular-numeric verified invariants hyperlinked to raw signed ledgers off `/`).
4. **Band 4 — Static Architecture Diagram** (1 inline CSS-tokenized `<svg>`, `<= 8 KiB` raw, zero `style=`, `role="img"` + `aria-label`, all layer labels visible simultaneously without radio tabs).
5. **Band 5 — Built Today vs. Targets** (honest compact `1px` hairline status table; replaces vague claims and `"unmeasured"` gauges).
6. **Band 6 — Quiet Closing CTA Band** (single-row editorial close with 1–2 `4–6px` actions above footer).

| Domain | Hero Right-Column Proof Visual (Static) | Band 4 Architecture Diagram | Primary Pillar Accent Focus |
| :--- | :--- | :--- | :--- |
| **`tantrh.com`** | Inline SVG decoupled stack blueprint (`Sharbh` separated from R&D repos by dashed `Zero Required Dependency` line) | 4-pillar suite dependency & ownership diagram | Neutral brass/gold (WCAG-calibrated) |
| **`sharbh.dev`** | Semantic HTML `<pre><code>` diptych (`Uncontained Agent` vs. `Inside Sharbh`: `DENY`, `0 B leaked`, `/undo` restored) | Static `render_ipc_topology_svg()` (7-radio bar removed) | Burnt sienna / amber |
| **`prangri.dev`** | **One real build-generated framebuffer PNG** in a `1px` hairline frame showing approval capsule + `[OK]`/`[BLOCK]` | Static `render_strangler_seam_svg()` | Sapphire blue |
| **`shulni.dev`** | Static 2-pane `<pre><code>` (`.sn` with `! {Io}` effect row + arena beside emitted strict ISO C11 signature) | Static `render_compiler_pipeline_svg()` | Emerald green |
| **`mandrh.dev`** | Inline CSS-tokenized SVG of sealed speculative fork (`Base` → `2 Forks` → `1 Verified` / `1 Discarded`) | Static 4-stage pipeline (`Attestation` → `Caps` → `MicroVM Fork` → `Commit, Zero SSH`) | Deep plum / magenta |

### 5. Tier-1 / Tier-2 Sandbox Security Boundary & Asset Governance

* **Preserve all Sandbox URLs and `! Content-Security-Policy` detach blocks verbatim:**
  * `sharbh.dev`: `/contain/replay/*` (`script-src 'self'; img-src 'self' blob:`), `/learn/studio/*`, and `34` `/learn/play/*` arcade/flagship routes (`script-src 'self' 'wasm-unsafe-eval'`).
  * `shulni.dev`: `/learn/studio/*`, `/learn/{effects,arena,secrets,cas,ffi,pqc}/*`, and `/learn/{forge..slaghop}/*` (`script-src 'self' 'wasm-unsafe-eval'`).
  * `prangri.dev` & `mandrh.dev`: `/play/*` (`script-src 'self' 'wasm-unsafe-eval'`).
* **Asset retention:** Keep `brand/assets/icon.jpg` and `brand/assets/foundry-hero.jpg` in Git (for `srx-brand`, `brand/manifest.yaml`, and favicons) and on `/brand/`; relax `mn-site` hard verifier assertions that require them on `/`. All new/edited SVGs under `brand/assets/` must only use hex values registered in `brand/tokens.toml` (`srx-docgen`) and pass `srx-xtask validate::check_svg_dir` (no `<script>`, `<foreignObject>`, SMIL `<animate*>`, `data:`, or `on*=`).
* **Progressive enhancement only:** Optional `@view-transition { navigation: auto; }` and subtle `@supports (animation-timeline: view())` stroke/hairline reveals strictly inside `@media (prefers-reduced-motion: no-preference)`. Never gate content visibility on `opacity: 0`.
* **Manifest (`build-manifest.json` `schema_version: 2`, additive):** Add `design_system_version`, `webfont_mode` (`editorial-system | subset-foundry | full-foundry`), `webfont_total_bytes`, and per-route CSS list (`route -> [css_assets]`) so CI verifies Tier-1 pages never load `themes.css`, `studio.css`, or `interactive.css`.

### 6. Objective Verification Gates & 4-Phase Rollout

* **Tier A — Pure-Rust Build Gates (`<crate> check` + `parity.yml`):**
  1. `5..=6` top-level `<section>` bands on `/`.
  2. `0` occurrences on `/` of `nx-stepper`, `nx-compare`, `nx-gauges`, `appearance-popover`, `morph-opt`, `density-opt`, `pal-opt`, `foundry-hero.jpg`, `icon.jpg`, `gradient-text`, `hero-lanes`, `telemetry-rail`, or arcade cards.
  3. Zero `serif` tokens and zero `"Sharbh Mono Nerd Font"` / `"Sharbh Nerd Font"` in Tier-1 `--*-font-mono` / `--*-font-sans`.
  4. Button `border-radius` strictly `4px..=6px`; max `6` `.badge`/`.status-pill` elements on `/`; zero `backdrop-filter`, glow shadows, or `background-image: url(...)` in Tier-1 stylesheets.
  5. Inline SVGs `<= 8 KiB` raw, zero `style=`, `role="img"` + `aria-label`, paired `.svg-dark`/`.svg-light` existence + `viewBox` parity, WCAG `>= 4.5:1` / `>= 3.0:1` and Machado `ΔE_OK >= 0.12`.
  6. `tier1_js_bytes == 0`, `script-src 'none'`, zero `themes.<sha12>.css` anywhere, `site.<sha12>.css <= 20 KiB` gz, `nx.<sha12>.css <= 8 KiB` gz (v2).
* **Tier B — Rendered Viewport Gates (`1280x800`, `1024x768`, `768x1024`, `375x812`, Light & Dark):**
  * `scrollWidth <= innerWidth` at all 4 viewports; hero bottom hairline `<= 800px` at `1280x800`; total `/` height `<= 3600px`; `>= 64px` desktop section padding; `<= 3` bordered boxes per `1280x800` viewport; `>= 44×44px` coarse-pointer targets.
* **4-Phase Rollout (atomic rollback via hashed CSS):**
  * **Phase 0:** Audit `Tantrh/tantrh` transparent marks; add dual-hash `[v1, v2]` support to `site-parity.yaml` and `tn-site parity`; ensure all worktrees branch from `origin/main` (note: local primary submodule checkouts lag `origin/main`).
  * **Phase 1 (Canary):** Ship Architectural Editorial on `sharbh.dev` (`srx-site`, `Website` + `GhPages`) via token overrides (no `nx.css` churn), pass Tier A + Tier B live audits.
  * **Phase 2 (Unified v2 Cut):** Land editorial `nx.<sha12>.css` v2 (`pn-web`) + `interactive.<sha12>.css`, delete `themes.<sha12>.css` globally, and roll out `prangri.dev`, `shulni.dev`, `mandrh.dev`, and `tantrh.com` in independent atomic commits.
  * **Phase 3 (Lock Tightening):** Remove v1 hash from `site-parity.yaml` so umbrella CI enforces strictly `nx.css` v2 across all five domains.

## Alternatives Considered

### Alternative A: Keep Slab-Serif `Go Mono` (`Sharbh Mono Nerd Font`) on Tier-1 Routes

* **Pros**: Preserves existing self-hosted WOFF 1.0 font wiring without editing `--*-font-mono`.
* **Cons**: `Go Mono` (`BSD-3-Clause`) renders visible slab serifs across every eyebrow, status badge, CLI strip, code block, and tabular metric on all five sites.
* **Reason for Rejection**: Rejected by author: slab-serif glyphs make UI chrome and code blocks look dated. Tier-1 routes use zero-byte sans-serif monospace (`ui-monospace, "SF Mono", Menlo, Consolas, monospace`); `Sharbh Mono Nerd Font` stays isolated to `/fonts/` and `/brand/` specimens.

### Alternative B: Switch to SIL `OFL-1.1` Editorial Webfonts (`Inter`, `Geist`, `IBM Plex`, `JetBrains Mono`)

* **Pros**: Widely adopted sans-serif and monospace pairings matching Oxide/Linear/Vercel aesthetics.
* **Cons**: `AGENTS.md` §1, `brand/DESIGN.md`, `tools/srx-font/src/sfnt.rs`, and all four `webfont.rs` verifiers fail-closed on `OFL-1.1`. Adopting them requires changing license policy via ADR and moving away from WOFF 1.0 (`flate2`) to WOFF2 (new Brotli crate) across five CI workflows.
* **Reason for Rejection**: Rejected by policy and compiled verifiers. Native sans-serif system typography + `ui-monospace` delivers zero wire transfer, zero CLS, and full license compliance with zero policy change.

### Alternative C: Keep the `Appearance` Popover, 24 Themes, 6 FX, and 3 Densities on Homepages

* **Pros**: Showcases theme/fidelity engineering capabilities directly on `/`.
* **Cons**: Forces defensive CSS variables, heavy `1px`-bordered card clutter, ~120 lines of hidden radio DOM per page, and 432 visual state combinations that prevent disciplined art direction.
* **Reason for Rejection**: Rejected by author: control-panel chrome conflicts with the editorial design goal.

### Alternative D: Relocate `themes.<sha12>.css` (`COMMUNITY_THEMES`) and `Appearance` to `/brand/`

* **Pros**: Retains the 12 community palettes (Nord, Dracula, Catppuccin, etc.) somewhere on the site.
* **Cons**: `srx-site` already maintains route-scoped `studio.<sha12>.css` for official `brand/tokens.toml` specimens on `/brand/`. Keeping `themes.css` creates a redundant third theme system requiring dual shell templates and ongoing CSS maintenance.
* **Reason for Rejection**: Rejected by author after Goldfish audit (`egm-zoom-out`, `egm-structural`): delete `themes.<sha12>.css` globally and keep only official `brand/tokens.toml` specimens inside `/brand/`.

### Alternative E: Keep Manual `Light | System | Dark` Toggle in the Header Under `0 B JS`

* **Pros**: Allows one-click polarity testing directly in the header.
* **Cons**: Pure-CSS `:has()` radio toggles cannot persist across page loads under `script-src 'none'`. Navigating from `/` to `/docs/` snaps back to OS polarity, which reads as a broken toggle even with page-only tooltips, and forces radio-ID parity across five repos.
* **Reason for Rejection**: Rejected by author after Goldfish audit (`egm-comprehension`, `egm-design`): honor OS `prefers-color-scheme` only in the header (`color-scheme: light dark`).

### Alternative F: Big-Bang Five-Repo Rewrite Without a Canary

* **Pros**: Ships all five domains under one `nx.css` v2 hash in a single coordinated push.
* **Cons**: Breaks `nx.1104b91ba98b.css` across all five repos immediately, risks simultaneous `GhPages` regressions across ~15,000 LOC of tests, and forces repeated lockstep rebases if visual spacing needs adjustment after live inspection.
* **Reason for Rejection**: Rejected by author after Goldfish audit (`egm-zoom-out`, `egm-design`, `egm-implementation-readiness`): run a `sharbh.dev` canary via token overrides first, then one clean `nx.css` v2 cut bridged by dual-hash `[v1, v2]` in `site-parity.yaml`.

### Alternative G: Render Hero Terminal Proofs Inside Scaled `<svg>` `<text>` Elements

* **Pros**: Bundles terminal screenshots inside a single vector asset.
* **Cons**: Disables text selection/copying, scales `11px` labels down to unreadable `~4.5px` on `375px` mobile viewports, consumes raw HTML size caps, and requires 20 files if served as external Light/Dark SVGs.
* **Reason for Rejection**: Rejected during Goldfish review (`egm-design`, `egm-comprehension`): use semantic HTML `<pre><code>` for terminal/code visuals and reserve inline CSS-tokenized `<svg>` for architectural schematics.

### Alternative H: Retain `foundry-hero.jpg` (Dark Only), Faux Traffic Lights, Radio-Pill Tabs, and Long Build Strings

* **Pros**: Preserves prior visual assets and interactive-style framing.
* **Cons**: Metallic crest photography clashes with editorial surfaces and needs scrim math; faux macOS traffic lights and radio-pill tabs look dated; 136-character uncloned `cargo build` hero strings fail copy-paste ergonomics; arcade links weaken CTO/CISO credibility.
* **Reason for Rejection**: Rejected by author: drop all four from marketing homepages and Tier-1 chrome.

--------------------------------------------------------------------------------

## Non-Functional Requirements

* **Security & Privacy**: Tier-1 routes ship `0 B JS`, `script-src 'none'`, `object-src 'none'`, zero inline `style=`, zero `<form>`, and zero telemetry. Every Sandbox route preserves its isolated `! Content-Security-Policy` detach block verbatim (asserted as a single CSP header per route).
* **Performance & Caching**: `0 B` font transfer for Tier-1 headings, body, and code (`system-ui` + `ui-monospace`). `site.<sha12>.css <= 20 KiB` gz and `nx.<sha12>.css <= 8 KiB` gz (v2). HTML uses `Cache-Control: no-cache, must-revalidate`; content-hashed CSS uses `public, max-age=31536000, immutable`.
* **Accessibility**: Default Light and Dark Web Editorial palettes pass WCAG `>= 4.5:1` luminance contrast (text/muted) and `>= 3.0:1` (graphical marks) plus Machado (2009) CVD separability (`ΔE_OK >= 0.12`) verified by `srx-docgen::tokens`. Coarse-pointer targets meet `>= 44×44px` with zero horizontal scroll across `1280x800`, `1024x768`, `768x1024`, and `375x812`.
* **Rollout & Rollback**: Canary `sharbh.dev` first; dual-hash `[v1, v2]` allowlist in `Tantrh/tantrh/site-parity.yaml` decouples repository landings. Immutable `<name>.<sha12>.css` filenames make Cloudflare Pages rollback atomic.

--------------------------------------------------------------------------------

### Additional Resources

* Predecessor brief: `~/Knowledge/briefs/sharbh/five-sites-editorial-redesign-concepts-brief.md`
* Prior M0–M5 contract: [websites.md](./websites.md)
* Token & brand sources: `../brand/tokens.toml`, `../brand/DESIGN.md`, `../brand/ICONOGRAPHY.md`, `../brand/narrative.yaml`
* Font patcher provenance: `../tools/srx-font/src/foundry.rs` (`Roboto v2.138` `Apache-2.0` + `Go Mono` `BSD-3-Clause`)

### Future Improvements

* **Swap `Go Mono` for `Roboto Mono` (`Apache-2.0`):** Replace `Go Mono` inside `tools/srx-font/src/foundry.rs` so `/fonts/` and `/brand/` specimens are also serif-free.
* **Multi-site `pn-web` preview workbench:** Add a local `xtask preview` command rendering all five editorial homepages side-by-side (Light + Dark, desktop + mobile) from content manifests.
* **Split `mandrh/crates/mn-site/src/lib.rs`:** Separate PR to break up the 5,461-line generator monolith after the visual overhaul lands.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

Execute in four strict phases (`Phase 0` → `Phase 1 Canary` → `Phase 2 Unified v2 Cut` → `Phase 3 Lock Tightening`). Create every worktree detached directly from each repo's `origin/main` (do not use lagging local submodule checkouts in `/Users/sarvex/Knowledge/sharbh`). No implementation code is included below.

### Target Files to Create/Modify

#### A. Canonical Governance & Umbrella CI (`Tantrh/tantrh`)

1. `site-parity.yaml` (Modify) — **Phase 0 / Phase 3**: Replace single `nx_css_sha256` with temporary `allowed_nx_css_sha256: [v1, v2]` during rollout; add `tier1_zero_serif: true`, `tier1_themes_css_allowed: false`, `home_section_min: 5`, `home_section_max: 6`, `site_css_gzip_cap_bytes: 20480`, and `nx_css_gzip_cap_bytes: 8192` (applied in Phase 2/3). Tighten `allowed_nx_css_sha256` strictly to `[v2]` in Phase 3.
2. `crates/tn-site/src/main.rs` (Modify) — **Phase 0 / Phase 2**: Update `parse_parity_yaml` and `tn-site parity` to accept `allowed_nx_css_sha256` list, enforce Tier A editorial gates (band count `5..=6`, zero `themes.<sha12>.css`, zero `serif` / `"Sharbh Mono Nerd Font"` in Tier-1 `--*-font-*`, button radius `4–6px`, zero `foundry-hero.jpg`/`icon.jpg`/`appearance-popover` on `/`, `<= 8 KiB` inline SVGs with zero `style=`), and update `stage_fonts` to emit exact hashed CSS `immutable` headers.
3. `site/assets/mark-light.svg` & `site/assets/mark-dark.svg` (Create or Audit) — **Phase 0**: Audit `Tantrh/tantrh` for transparent vector marks matching `PillarKind::Tantrh`; author flat transparent `256×256` SVGs (no opaque squircle tile, passing `check_svg_dir` rules) if absent.
4. `site/assets/nx.css` (Modify) — **Phase 2**: Sync byte-identical editorial `nx.css` v2 from `Tantrh/prangri` `crates/pn-web/src/components.css`.
5. `site/assets/site.css` (Modify) — **Phase 2**: Implement Web Editorial Surface Register (`#FFFFFF`/`#F7F7F8` Light, `#0A0B0D`/`#111317` Dark), zero-serif `--tn-font-sans` / `--tn-font-mono`, `4px` spacing grid, collapsed `1px` hairline layout, `4–6px` buttons, delete `#appearance-popover`, `#morph-*`, `#density-*`, `foundry-hero.jpg`, and `.gradient-text`.
6. `site/index.html`, `site/about/index.html`, `site/investors/index.html`, `site/security/index.html` (Modify) — **Phase 2**: Apply `56–60px` header (`mark-{dark,light}.svg`, `Platform`/`Architecture`/`Research`/`Security`/`Investors`, `GitHub` icon, OS polarity only), 4-column hairline footer with Tantrh Suite index + wire-footprint colophon, zero `foundry-hero.jpg` preload, and 5–6 editorial homepage bands featuring the inline SVG decoupled stack blueprint (`Sharbh` separated from R&D repos by dashed `Zero Required Dependency` line).
7. `.github/workflows/parity.yml` (Modify) — **Phase 2 / Phase 3**: Enforce new Tier A editorial checks and live header checks across all five production domains (including `0` `themes.css` links on `/`).

#### B. Canary & Flagship ADE (`Tantrh/sharbh`)

8. `brand/tokens.toml` (Modify) — **Phase 1**: Declare the `[web_editorial]` register (Light/Dark neutral canvases, inks, borders, radii `4px`/`6px`, and single OKLCH-calibrated `--accent` / `--accent-ink` pair per pillar) so `srx-docgen` hex scanning validates every new editorial SVG.
9. `brand/ICONOGRAPHY.md` & `brand/DESIGN.md` (Modify) — **Phase 1**: Document the Web Editorial Surface Register, transparent `brand/print/mark-{dark,light}.svg` header/hero usage (superseding `icon.jpg` for web chrome while retaining `icon.jpg` in Git for favicons/`srx-brand`), and zero-serif Tier-1 typography rule.
10. `brand/narrative.yaml` (Modify) — **Phase 1**: Rewrite `positioning` and `cta.pre_ga` copy to plain English (zero `SEAM-04`, `G17.5`, `Act-1/2`, `Track A/B`, `10% SECONDARY SECTION`), keep `tertiary_label`/`tertiary_href` keys intact for `srx-docgen/src/narrative.rs` validation, and point CTAs to live non-deleted routes (`/contain/`, `/docs/`).
11. `tools/srx-site/assets/tokens.css` (Modify) — **Phase 1 (Canary) / Phase 2**:
    * Phase 1: Override bridged `--srx-r-xs/sm: 4px`, `--srx-r-ctrl/md/lg/pill: 6px`, `--srx-shadow-*: none` (zero `nx.css` lock churn); set zero-serif `--srx-font-sans` and `--srx-font-mono` (`ui-monospace, "SF Mono", Menlo, Consolas, monospace`); apply Web Editorial neutral tokens, `4px` spacing rhythm, `64–96px` section bands, collapsed `1px` hairline grids, and `7fr / 5fr` asymmetric hero (`>= 1024px`, `768–1023px` stack, `<= 767px` mobile with `>= 44px` hit zones). Delete `.page-backdrop`, `foundry-hero.jpg`, `.forge-beam`, `.gradient-text`, `#morph-f0..f5`, `#density-*`, `.appearance-popover`, and scroll-driven `px-*` rules.
    * Phase 2: Drop temporary bridge overrides once `nx.<sha12>.css` v2 lands.
12. `tools/srx-site/src/theme.rs` (Modify) — **Phase 1**: Delete `COMMUNITY_THEMES`, `emit_community_themes_css()`, `themes.<sha12>.css` generation, and `community_theme_appearance_block()`. Keep route-scoped `studio.<sha12>.css` strictly for `/brand/` and `/learn/studio/`. Verify `brand/print/mark-{dark,light}.svg` staging into `assets/print/` (simplifying geometry only if `24–28px` rendering aliases). Preserve `icon.jpg`/`foundry-hero.jpg` strictly if referenced on `/brand/` so `prune_unreferenced_brand_assets` keeps `/brand/` intact.
13. `tools/srx-site/src/diagrams.rs` (Modify) — **Phase 1**: Expose static variant of `render_ipc_topology_svg()` (dropping the 7-radio `.topo-controls` pill bar, keeping all 4 layer labels visible, `<= 8 KiB` raw, zero inline `style=`, CSS-tokenized colors).
14. `tools/srx-site/src/routes.rs` (Modify) — **Phase 1**: Simplify `page_shell_with_meta` globally across all Tier-1 routes (delete 25+ hidden radio inputs, `#appearance-popover`, `themes.<sha12>.css` `<link>`, `foundry-hero.jpg` `<link rel="preload">`, `icon.jpg` header/hero `<img>`, and `Play` arcade link from primary nav). Render the `56–60px` header (`TANTRH /` + `mark-{dark,light}.svg` + `Docs`, `Tools`, `Specs`, `Brand`, `Learn` + `GitHub` icon) and 4-column hairline footer (Tantrh Suite index + wire-footprint colophon). Rebuild `/` as 6 editorial bands: (1) asymmetric hero + static semantic `<pre><code>` `Uncontained Agent` vs. `Inside Sharbh` diptych (zero faux traffic lights, zero `136-char` build chain), (2) 3-col hairline proof grid, (3) receipt strip linking signed ledgers, (4) static `render_ipc_topology_svg()`, (5) honest Built Today vs. Targets table, (6) quiet closing CTA band. Relocate wave logs and arcade/parity directories off `/`. Preserve all `37` `! Content-Security-Policy` Sandbox blocks verbatim.
15. `tools/srx-site/src/manifest.rs` & `tools/srx-site/src/lib.rs` (Modify) — **Phase 1 / Phase 2**: Add optional additive `schema_version: 2` fields (`design_system_version`, `webfont_mode`, `webfont_total_bytes`, per-route CSS list); remove `themes.<sha12>.css` emission from `lib.rs`; route `interactive.<sha12>.css` only to demo/docs subpages in Phase 2.
16. `tools/srx-site/src/verify.rs` (Modify) — **Phase 1 / Phase 2**: Add Tier A pure-Rust checks (`5..=6` `<section>` bands on `/`, zero clutter widgets/photos/`icon.jpg`/`themes.css`/`serif`/`Go Mono` on Tier-1, button radius `4–6px`, `<= 6` badges, `<= 8 KiB` inline SVGs with zero `style=`, `.svg-dark`/`.svg-light` pair & `viewBox` checks, `site.<sha12>.css <= 20 KiB` gz, `nx.<sha12>.css <= 8 KiB` gz in Phase 2). Update `EXPECTED_NX_CSS_SHA256` to v2 in Phase 2.
17. `tools/srx-site/tests/integration.rs` & `tools/srx-site/tests/hardening.rs` (Modify) — **Phase 1 / Phase 2**: Replace legacy widget/popover/`themes.css`/`foundry-hero.jpg`/`136-char` CLI assertions with Tier A editorial contract assertions across both `Website` and `GhPages` targets, keeping zero-JS, CSP, Sandbox, and link-integrity tests.
18. `.github/workflows/website.yml`, `.github/workflows/pages.yml`, `.github/workflows/fonts-sync.yml` (Modify) — **Phase 1 / Phase 2**: Keep `/fonts/` + `/brand/` `.woff` checks green, assert zero `themes.css` and zero `serif` tokens on `/`, add live header assertions verifying `/docs/` and Sandbox routes, and align `--foundry-dir` telemetry across all five repositories.

#### C. Canonical Shared CSS v2 & UI Toolkit (`Tantrh/prangri`)

19. `crates/pn-web/src/components.css` & `crates/pn-web/src/components.rs` (Modify) — **Phase 2**: Refactor into thin editorial `nx.<sha12>.css` v2 (`<= 8 KiB` gz): flat `1px` hairline layout primitives, `4–6px` buttons, zero `999px` button pills, zero `-1px`/`-2px` hover lifts, zero `#morph-*`/`#density-*`/blur hooks. Extract heavy interactive demo widgets (`.nx-stepper`, `.nx-compare`, `.nx-gauges`, `.nx-bento`) into route-scoped `interactive.<sha12>.css` (`pn_web::NX_INTERACTIVE_CSS`). Update `stepper_and_css_are_clean` unit test.
20. `crates/pn-site/assets/tokens.css` (Modify) — **Phase 2**: Apply Web Editorial Surface Register + sapphire pillar accent, zero-serif font stacks, `4px` spacing grid, delete `#appearance-popover`, `#morph-*`, `#density-*`, `foundry-hero.jpg`, and decorative FX.
21. `crates/pn-site/src/prangri/theme.rs` & `crates/pn-site/src/core/edge.rs` (Modify) — **Phase 2**: Delete `COMMUNITY_THEMES` / `themes.<sha12>.css`; stage `brand/print/mark-{dark,light}.svg` into `assets/print/`; route `studio.<sha12>.css` strictly to `/brand/` and `interactive.<sha12>.css` only to demo/docs subpages; keep all `/play/*` `! Content-Security-Policy` blocks untouched.
22. `crates/pn-site/src/prangri/diagrams.rs` (Modify) — **Phase 2**: Provide static variant of `render_strangler_seam_svg()` (`<= 8 KiB` raw, zero `style=`, CSS-tokenized).
23. `crates/pn-site/src/prangri/routes.rs` (Modify) — **Phase 2**: Apply canonical `56–60px` editorial header (`TANTRH /` + `mark-{dark,light}.svg` + `Docs`, `Crates`, `Specs`, `Brand`, `Learn`, `GitHub` — remove `Play` from primary nav), 4-column footer, OS polarity only, and 6-band homepage featuring **one real build-generated framebuffer PNG** hero proof (approval capsule + `[OK]`/`[BLOCK]`) and static `render_strangler_seam_svg()`. Remove `Wave 2/3` and `PN-F-*` jargon from `/`.
24. `crates/pn-site/src/core/verify.rs` & `crates/pn-site/tests/integration.rs` (Modify) — **Phase 2**: Update `EXPECTED_NX_CSS_SHA256` to v2; remove legacy `#appearance-popover` / `themes.<sha12>.css` / `nx-stepper` homepage checks; add Tier A editorial contract checks and `interactive.<sha12>.css` route-scoping checks.
25. `.github/workflows/website.yml` (Modify) — **Phase 2**: Align `--foundry-dir` font staging (or mark `editorial-system` mode in manifest) and verify zero `themes.css` / zero serif tokens on `/`.

#### D. Systems & UI Language (`Tantrh/shulni`)

26. `crates/sn-site/Cargo.toml` & `Cargo.lock` (Modify) — **Phase 2**: Bump `pn-web` git rev to the Phase 2 `Tantrh/prangri` editorial v2 commit.
27. `crates/sn-site/assets/base.css` (Modify) — **Phase 2**: Apply Web Editorial Surface Register + emerald pillar accent, zero-serif font stacks, `4px` spacing grid, delete `#appearance-popover`, `#morph-*`, `#density-*`, `foundry-hero.jpg`, and decorative FX; preserve `main .alert` accent bar.
28. `crates/sn-site/src/theme.rs` & `crates/sn-site/src/diagrams.rs` (Modify) — **Phase 2**: Delete `COMMUNITY_THEMES` / `themes.<sha12>.css`; stage `brand/print/mark-{dark,light}.svg` into `assets/print/`; route `interactive.<sha12>.css` / `studio.<sha12>.css` cleanly; provide static `render_compiler_pipeline_svg()` (`<= 8 KiB`, zero `style=`).
29. `crates/sn-site/src/routes.rs` (Modify) — **Phase 2**: Apply canonical `56–60px` header (`TANTRH /` + `mark-{dark,light}.svg` + `Docs`, `Waves`, `Specs`, `Brand`, `Learn`, `GitHub`), 4-column footer, OS polarity only, and 6-band homepage featuring static 2-pane `<pre><code>` (`.sn` with `! {Io}` effect row + arena beside emitted strict ISO C11 signature) and static `render_compiler_pipeline_svg()`. Remove `probes/blood/main.sn`, `edit-CAS`, `SN-INV-01`, and `G15` jargon from `/`. Preserve **all** actual Sandbox routes (`/learn/studio/*`, `/learn/{effects,arena,secrets,cas,ffi,pqc}/*`, `/learn/{forge..slaghop}/*`) verbatim.
30. `crates/sn-site/src/verify.rs` & `crates/sn-site/tests/integration.rs` (Modify) — **Phase 2**: Update `EXPECTED_NX_CSS_SHA256` to v2, verify `0 B JS` / `script-src 'none'` / hashed CSS invariants, and replace legacy popover/stepper/arcade assertions with Tier A editorial contracts.
31. `.github/workflows/website.yml` (Modify) — **Phase 2**: Align `--foundry-dir` font staging telemetry and editorial smoke checks.

#### E. MicroVM OS Substrate (`Tantrh/mandrh`)

32. `crates/mn-site/Cargo.toml` & `Cargo.lock` (Modify) — **Phase 2**: Bump `pn-web` git rev to the Phase 2 `Tantrh/prangri` editorial v2 commit (or vendor `nx.css` v2 locally if Question 2 resolves to decoupling the Git Cargo dependency).
33. `crates/mn-site/assets/base.css` (Modify) — **Phase 2**: Apply Web Editorial Surface Register + plum/magenta pillar accent, zero-serif font stacks, `4px` spacing grid, delete `#appearance-popover`, `#morph-*`, `#density-*`, `.forge-beam`, `foundry-hero.jpg`, and decorative FX.
34. `crates/mn-site/src/lib.rs` (Modify — do NOT split monolith) — **Phase 2**: Delete `COMMUNITY_THEMES` / `themes.<sha12>.css` emission and `themes_css_count != 1` check; relax hard verifier checks requiring `foundry-hero.jpg` and `icon.jpg` on `/`; apply canonical `56–60px` header (`TANTRH /` + `mark-{dark,light}.svg` + `Docs`, `Gates`, `Specs`, `Brand`, `Learn`, `GitHub` — remove `Play` from primary nav), 4-column footer, OS polarity only, and 6-band homepage featuring inline CSS-tokenized sealed speculative-fork SVG (`Base` → `2 Forks` → `1 Verified` / `1 Discarded`) and static 4-stage pipeline (`Attestation` → `Caps` → `MicroVM Fork` → `Commit, Zero SSH`, zero raw opcodes). Remove `cargo xtask mn0`, `MN-ATTEST-V1`, `PCR 11`, commit-hash tables, and `3D Flagship Arcade` from `/`. Preserve all `/play/*` `! Content-Security-Policy` blocks verbatim. Update internal tests to Tier A editorial contracts.
35. `brand/assets/lockup-dark.svg` & `brand/assets/lockup-light.svg` (Modify, optional) — **Phase 2**: Remove opaque full-bleed `520×128` rectangular backdrop fills if lockups appear outside specimen frames.
36. `.github/workflows/website.yml` (Modify) — **Phase 2**: Align `--foundry-dir` font staging telemetry and editorial smoke checks.

### Verification Plan

* **Compilation & Static Analysis (all 5 repos):**
  * `cargo fmt --manifest-path <crate>/Cargo.toml --check`
  * `cargo clippy --manifest-path <crate>/Cargo.toml --all-targets -- -D warnings`
  * `cargo xtask docs check` (`sharbh` and `shulni`, validating `brand/tokens.toml` hex parity and `brand/narrative.yaml` keys)
  * `srx-xtask validate` SVG sanitization check on all new/edited SVGs
* **Unit & Integration Tests (Tier A):**
  * `cargo test --manifest-path <crate>/Cargo.toml` (`--release` for `srx-site`) across all 5 repos confirming `5..=6` `<section>` bands on `/`, `0` clutter widgets/photos/`icon.jpg`/`themes.css`/`serif`/`Go Mono` on Tier-1, `4–6px` button radii, `<= 6` badges, `<= 8 KiB` inline SVGs with zero `style=`, `.svg-dark`/`.svg-light` pair parity, `site.<sha12>.css <= 20 KiB` gz, `nx.<sha12>.css <= 8 KiB` gz (v2), `tier1_js_bytes == 0`, `script-src 'none'`, and single CSP headers on every Sandbox route.
* **Contrast & CVD Audit:**
  * Run `srx-docgen::tokens` against the `[web_editorial]` Light & Dark palettes + all 5 pillar accents confirming WCAG `>= 4.5:1` text / `>= 3.0:1` mark contrast and Machado (2009) `ΔE_OK >= 0.12`.
* **Offline Parity & Live Header Audit:**
  * `cargo run --manifest-path crates/tn-site/Cargo.toml -- check`
  * `cargo run --manifest-path crates/tn-site/Cargo.toml -- parity --spec site-parity.yaml --site tantrh:site`
  * `cargo run --manifest-path crates/tn-site/Cargo.toml -- parity --spec site-parity.yaml --live` (all 5 production domains + `/investors/` `301` + single Sandbox CSP headers + zero `themes.css` on `/`).
* **Rendered Viewport QA (Tier B — Phase 1 Canary & Phase 2 Rollout):**
  * Inspect `1280x800`, `1024x768`, `768x1024`, and `375x812` in both Light and Dark OS color schemes: `scrollWidth <= innerWidth`, hero bottom hairline `<= 800px` at `1280x800`, total `/` height `<= 3600px`, `>= 64px` desktop section padding, `<= 3` bordered boxes per `1280x800` viewport, `>= 44×44px` coarse-pointer targets, zero serif glyphs on eyebrows/badges/code, zero console errors, zero HTTP `>= 400`, zero `.js` requests on Tier-1 `/`.
* **Commit & Rollout Hygiene:**
  * SSH-signed (`Good "git" signature`), DCO (`-s`) commits as `Sarvex ☠ Jatasra <sarvex.jatasra@gmail.com>` in detached worktrees from `origin/main`; remove temporary worktrees once pushed.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| Machado, Oliveira, & Fernandes (2009), [`10.1109/tvcg.2009.113`](https://doi.org/10.1109/tvcg.2009.113) | `adopt` | [editor](../research/editor.md) | Grounds linear-RGB CVD simulation matrices used in `srx-docgen::tokens` to verify default Light/Dark Web Editorial palette separability. |
| Liu et al. (2023), [`2306.05499v3`](https://arxiv.org/abs/2306.05499v3) | `threat` | [security](../research/security.md) | Grounds least-privilege CSP minimization (`script-src 'none'`) on Tier-1 routes to prevent untrusted client-script execution. |
| Miller (1968), [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `baseline` | [editor](../research/editor.md) | Sets the `< 100 ms` interactive response threshold informing zero-JS native CSS transitions and `0 B` font transfer on Tier-1 routes. |
