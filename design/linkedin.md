# SharbhDev LinkedIn Presence (`Sharbh Vyuha`)

* **Author:** Sarvex Jatasra
* **Date:** 2026-12-27
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **References:** [Verbal Identity Kit Spec](./voice.md) | [Narrative Playbook](./narrative.md) | [Venture Readiness](./venture.md) | [Pitch Deck](./pitch.md) | [Business Model](./business.md) | [Sovereignty](./sovereignty.md) | [Brand System](../brand/DESIGN.md) | [Brand Voice](../brand/VOICE.md) | [Social Kit](../brand/social/README.md) | [Trademark Policy](../TRADEMARKS.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0019](../adr/0019-licensing.md) | [Workspace Rules](../AGENTS.md)

## Overview

This design defines the `SharbhDev` LinkedIn presence across all four `Sharbh Vyuha` components: `Sharbh`, `Prangri`, `Mandrh`, and `Shulni`.

The topology uses `8` LinkedIn entities across `4` active feeds:

* `1` Parent `SharbhDev` Company Page (`linkedin.com/company/sharbhdev`), which serves as the primary Act-1 `Sharbh` feed.
* `3` Labs Showcase Pages (`Prangri`, `Mandrh`, and `Shulni`).
* `4` LinkedIn Product Pages under the Parent `Products` tab (`Sharbh` submitted first; Labs pages staged after runnable milestones).

Public copy uses `Sharbh Vyuha` (`SHAHRB VYOO-hah`, `/ʃɑːrb ˈvjuːhɑː/`) with a first-mention plain-English gloss (`the four-project Apache-2.0 stack`). Framing preserves the `90/10` hierarchy: `Sharbh` leads as the Act-1 core runtime, while `Prangri`, `Mandrh`, and `Shulni` remain decoupled Labs and operating system research repositories.

Tooling and asset generation stay strictly federated per repository. `sharbh` owns the `SharbhDev` umbrella and `Sharbh` assets. `prangri`, `mandrh`, and `shulni` each own their own `brand/VOICE.md`, Register A SVG masters, `brand/manifest.yaml`, local gitignored `dist/linkedin/` export, `live_synced_sha256` drift ledger, and local `xtask` validators. No repository writes into or scans another repository.

At `v0.0.1` (`M0`, pre-GA, pre-incorporation, pre-revenue), all feeds stay strictly technical. Zero `sharbh.dev/investors/` links appear on LinkedIn until legal counsel reviews [design/pitch.md](./pitch.md). Zero Lead Gen `POST` forms activate. All first-party core code uses sole `Apache-2.0`; the Shulni standard library adds `LLVM-exception` without an LLVM backend.

**Document ownership:** This document owns LinkedIn topology, banner safe zones, cadence, archival rules, and the human provisioning runbook. It delegates verbal rules to [design/voice.md](./voice.md), the `90/10` arc and Flight Rules to [design/narrative.md](./narrative.md), `M0` proof gates to [design/venture.md](./venture.md), and commercial boundaries to [design/business.md](./business.md). The six strategic frameworks stay in their single-source owner documents.

## The Problem

Six verified baseline defects block a coherent `SharbhDev` LinkedIn presence at `v0.0.1`:

1. **Incomplete umbrella coverage:** Existing design docs and `brand/VOICE.md` tables stop at three-pillar `Trika` copy and omit `Mandrh` and the `SharbhDev` umbrella.
2. **LinkedIn field and banner mismatches:** LinkedIn caps Showcase descriptions at `200` chars, while current `bio_linkedin_about` texts span `409` to `546` chars. Product descriptions cap at `500` chars, while `mandrh` uses `546` chars (and its `og_description` uses `158` chars over a `155`-char cap). `srx-brand` checks only `1584x396` personal banners rather than `1512x256` (`5.9:1`, `<= 3 MB`) Company and Showcase banners.
3. **Pre-existing cross-repo brand drift:** Legacy `Register B` mythic LinkedIn rasters remain listed in `sharbh`, `prangri`, and `shulni`. `mandrh/brand/social/README.md` lacks an asset table. `mandrh/brand/DESIGN.md` colors drift from `brand/themes/mandrh.toml`. Public brand docs still carry non-ASCII author strings and stale `"three coined names"` trademark counts.
4. **Zone-1 policy and clarity conflicts:** `mandrh/brand/VOICE.md` locks `Sharbh Vyuha` in Zone-2 and describes `Mandrh` in present tense `"beneath Sharbh"`, which implies a hard OS dependency. `prangri` prints bare `.sn`, `shulni` leaks `sn-base`, and `sharbh` prints ambiguous `"hidden test checks"` and unexplained `"TV"`.
5. **Validator blind spots:** `check_pitch_solicitation` skips `brand/VOICE.md` and `design/linkedin.md`. `mn-xtask` skips `brand/`. `srx-docgen` lacks `VOICE.md` slot-cap checks. `srx-xtask` pre-commit skips `brand check`.
6. **Solo-maintainer load and live-UI drift:** Four active feeds risk stale posts or focus loss from `Checkpoint 0C` without artifact-harvested drafts and SHA-256 live-sync tracking.

## Goals

* **Eight-entity topology:** Launch `1` Parent `SharbhDev` Company Page, `3` Labs Showcase Pages (`Prangri`, `Mandrh`, `Shulni`), and `4` staged Product Pages with zero duplicate `Sharbh` Showcase Page.
* **LinkedIn-safe copy slots:** Expand all four `brand/VOICE.md` files with validated `120`, `200`, `500`, and `2,000`-char slots plus `SharbhDev` umbrella fields in `sharbh`.
* **Federated pure-Rust Register A pipeline:** Emit deterministic `1512x256` (`<= 3 MB`), `512x512`, and `1200x627` assets from geometric SVG masters via `resvg >= 0.45` and `usvg >= 0.45` into each repo's gitignored `dist/linkedin/`.
* **Zone-1 umbrella clarity:** Reclassify `Sharbh Vyuha` (`SHAHRB VYOO-hah`) to Zone-1 with a first-mention plain-English gloss while classical deity and gemstone terms remain in Zone-2.
* **Sustainable four-week cadence:** Rotate `1` post per week (`SharbhDev -> Prangri -> Shulni -> Mandrh`) plus a Parent repost, driven by local `social draft` extraction from merged ADRs, dossiers, papers, drills, and quarterly `m4-track-b.yml` receipts.
* **Zero-drift local governance:** Add local zero-dependency `VOICE.md` slot-cap, prefix, `ASD-STE100`, and `M0` policy checks plus a per-repo `live_synced_sha256` drift ledger and human provisioning runbook.
* **Phase-0 cleanup:** Fix `Mandrh` palette parity, replace `Register B` LinkedIn entries, enforce plain ASCII `Sarvex Jatasra` in brand docs, fix `TRADEMARKS.md` counts, update `.srx/ste-glossary.toml` (`mnx`, `Sharbh Vyuha`, `Vyuha`), update `contain_og.rs` to four-pillar copy, and add `update = merge` to `mandrh` in `.gitmodules`.

## Non-Goals

* Do not create a redundant fourth `Sharbh` Showcase Page (`SharbhDev` Parent serves as the primary Act-1 `Sharbh` feed).
* Do not place `sharbh.dev/investors/` links on LinkedIn before legal counsel signs off per [design/pitch.md](./pitch.md).
* Do not commit generated LinkedIn raster binaries into Git (keep only SVG masters and manifest hashes tracked).
* Do not automate browser creation or scrape LinkedIn pages (a human executes login, creation, and verification).
* Do not enable Lead Gen `POST` forms, paid ads, or `M0` promotional campaigns.
* Do not link staged pre-GA web or merchandise origins while `maturity.stage` equals `pre_ga`.
* Do not duplicate sibling `brand/VOICE.md` bios inside `sharbh`.
* Do not add Python, Node, shell, or ImageMagick asset-generation scripts.
* Do not perform cross-repo writes, centralized `srx-brand` submodule mutations, or cross-repo Cargo or filesystem scans.
* Do not submit the LinkedIn Company Verification Badge before `Pilot #1 LOI` incorporation.

## Open Questions

* **OQ-L1 (Custom domain email alias):** Confirm an active `@sharbh.dev` alias on the maintainer's personal LinkedIn account before domain verification, because LinkedIn blocks `@gmail.com`.
* **OQ-L2 (Showcase slug availability):** Confirm at provisioning time whether `/showcase/prangri`, `/showcase/mandrh`, and `/showcase/shulni` are unclaimed; otherwise use `sharbhdev-prangri`, `sharbhdev-mandrh`, and `sharbhdev-shulni`.
* **OQ-L3 (`resvg >= 0.45` license audit):** Confirm `cargo deny check` output and `NOTICE` attributions (`Unicode-3.0`, `Zlib`) in each standalone exporter when adding `resvg >= 0.45` and `usvg >= 0.45`.
* **OQ-L4 (Product Page manual review at `v0.0.1`):** Confirm LinkedIn approves the `Sharbh` Product Page with a `Learn More` CTA to `https://sharbh.dev/`; if rejected before binary release, re-submit at `M1` (`Checkpoint 0C`).

## Critical User Journeys (CUJs)

### CUJ 1: Enterprise CISO or Staff Engineer Audits `SharbhDev`

* **Given:** A CISO or Staff Engineer searches for `Sharbh` or `SharbhDev` on LinkedIn during `M0` (`v0.0.1`).
* **When:** The visitor opens the `SharbhDev` Company Page and inspects the banner, `About` section, pinned post, and `Products` tab.
* **Then:** The visitor sees Register A geometric marks, the `90/10` Sharbh-first headline, plain-English `v0.0.1` pre-GA status, zero mythic terms, zero promotional finance language, and the `Sharbh` Product link to `https://sharbh.dev/contain/`.

### CUJ 2: Systems, UI, or OS Developer Explores a Labs Showcase Page

* **Given:** A developer navigates from `SharbhDev` Affiliated Pages or search to `Prangri`, `Mandrh`, or `Shulni`.
* **When:** The developer reads the cover banner, `About` summary, and pinned `"Start Here"` router post.
* **Then:** Within `5` seconds, the developer sees the `SHARBH VYUHA LABS · ACT-2 R&D · 0 CORE DEPS` banner badge, `Apache-2.0` terms, independent non-blocking status relative to `Sharbh`, and a direct link to that repository and site.

### CUJ 3: Solo Maintainer Executes Monthly Pulse and Version Sync

* **Given:** A new ADR, dossier, paper, drill, or version bump lands inside one or more federated repositories.
* **When:** The maintainer runs each repository's local `xtask` check and `dist/linkedin/` export inside its own dedicated worktree.
* **Then:** Each tool checks copy limits and policies locally with zero cross-repo writes, exports `<= 3 MB` Register A rasters, reports exact fields whose `repo_sha256` diverges from `live_synced_sha256`, and produces draft text for the `4`-week batch.

### CUJ 4: Maintainer Executes Track B Stop-Loss Archival (`ADR-0009`)

* **Given:** A Track B stop-loss gate (`G0`, `G2`, `G14`, or `M4`) triggers archival for `Prangri`, `Mandrh`, or `Shulni`.
* **When:** The maintainer runs the archival procedure in the affected repository only.
* **Then:** `Slot B` and the banner badge change to `ARCHIVED RESEARCH`, one final receipt post links the tagged archive, and the Showcase Page remains intact so the slug is not permanently burned.

## Technical Plan (Architecture)

### 1. Eight-Entity LinkedIn Topology and Tier Contract

The LinkedIn presence uses three LinkedIn tiers with non-overlapping roles. One Parent Company Page acts as the primary front door and Act-1 feed. Four Product entries act as zero-feed specification sheets. Three Labs Showcase Pages act as monthly research logs.

```mermaid
flowchart TD
    Parent["SharbhDev Company Page (Act-1 Sharbh Feed)"]
    P1["Sharbh Product (M0 Submit First)"]
    P2["Prangri Product (Staged)"]
    P3["Mandrh Product (Staged)"]
    P4["Shulni Product (Staged)"]
    S1["Prangri Showcase (Act-2 UI Log)"]
    S2["Mandrh Showcase (OS Research Log)"]
    S3["Shulni Showcase (Act-2 Lang Log)"]

    Parent --> P1
    Parent --> P2
    Parent --> P3
    Parent --> P4
    Parent --> S1
    Parent --> S2
    Parent --> S3
```

| Entity | LinkedIn Type | Primary Slug (Fallback) | Owner Repo | Feed Role | CTA and Stage |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `SharbhDev` | Company Page | `/company/sharbhdev` | `sharbh` | Primary Act-1 `Sharbh` feed plus Labs reposts | `Visit Website` (`https://sharbh.dev/`), `M0` |
| `Sharbh` | Product Page | Parent `Products` tab | `sharbh` | Static spec sheet (zero feed) | `Learn More` (`https://sharbh.dev/`), `M0` submit first |
| `Prangri` | Showcase Page | `/showcase/prangri` (`sharbhdev-prangri`) | `prangri` | Monthly Labs engineering log | `Visit Website` (`https://prangri.dev/`), `M0` |
| `Mandrh` | Showcase Page | `/showcase/mandrh` (`sharbhdev-mandrh`) | `mandrh` | Monthly OS research log | `Visit Website` (`https://mandrh.dev/`), `M0` |
| `Shulni` | Showcase Page | `/showcase/shulni` (`sharbhdev-shulni`) | `shulni` | Monthly Labs language log | `Visit Website` (`https://shulni.dev/`), `M0` |
| `Prangri` | Product Page | Parent `Products` tab | `prangri` | Static spec sheet (zero feed) | `Learn More` (`https://prangri.dev/`), staged post-milestone |
| `Mandrh` | Product Page | Parent `Products` tab | `mandrh` | Static spec sheet (zero feed) | `Learn More` (`https://mandrh.dev/`), staged post-milestone |
| `Shulni` | Product Page | Parent `Products` tab | `shulni` | Static spec sheet (zero feed) | `Learn More` (`https://shulni.dev/`), staged post-milestone |

Founder `Experience` attaches solely to the `SharbhDev` Company Page.

### 2. Zone-1 Umbrella Rule and Four-Pillar `VOICE.md` Schema

This design updates the Zone-1 boundary across `mandrh/brand/VOICE.md`, `design/voice.md`, `design/narrative.md`, `TRADEMARKS.md`, and `.srx/ste-glossary.toml`. It moves `Sharbh Vyuha` (`SHAHRB VYOO-hah`, `/ʃɑːrb ˈvjuːhɑː/`) to Zone-1 as the secular four-project umbrella. Every LinkedIn `About` slot adds a first-mention plain-English gloss (`the four-project Apache-2.0 stack`). Classical deity and gemstone terms (`Padmaraga`, `Sphatika`, `Manikya`, `Sharabheshwara`, `Pratyangira`, and `Shulini`) stay locked in Zone-2 per `OQ-S3(b)`.

Every repository updates `brand/VOICE.md` to a symmetric `9`-row `Active Surface Copy` table:

| Slot Key | Limit | Unit | Rule |
| :--- | :--- | :--- | :--- |
| `og_title` | `60` | Unicode scalars | Measure after HTML entity escape. `Register A`. |
| `slogan_readme` | `60` | Unicode scalars | Short active tagline without version tags. |
| `og_description` | `155` | Unicode scalars | Reserve headroom for prerelease tags. `Register A`. |
| `bio_x` | `160` | Weighted chars | Reserve headroom for URL and prerelease tag. |
| `bio_linkedin_co` | `120` | Unicode scalars | Evergreen Showcase tagline without version tags. |
| `bio_linkedin_showcase` | `200` | Unicode scalars | LinkedIn Showcase Page description cap. |
| `bio_linkedin_product` | `500` | Unicode scalars | LinkedIn Product Page description cap. |
| `bio_linkedin_about` | `2,000` | Unicode scalars | `<= 250` words. Split into `Slot A` (evergreen) and `Slot B` (status). |
| `bio_github` | `350` | Unicode scalars | Single plain-text line without Markdown. |

`sharbh/brand/VOICE.md` adds a `## SharbhDev Umbrella Copy` section with three fields:

* `org_linkedin_tagline` (`<= 120` chars): evergreen `SharbhDev` Company Page tagline.
* `org_linkedin_about` (`<= 2,000` chars): `90/10` Sharbh-first overview, phonetics for all four pillars, and pre-incorporation `v0.0.1` open-source status.
* `org_linkedin_specialties` (`<= 20` tags): plain-English technical categories for LinkedIn search.

Each repository applies these mandatory copy fixes:

* **`sharbh`:** Replace `"hidden test checks"` with `"isolated tests the agent cannot inspect or edit"`. Qualify `TV` as `"status wallboard"`.
* **`prangri`:** Gloss `.sn` as `"Shulni (.sn)"`. State that `v0.0.1` runs on Rust bootstrap test crates before native `.sn` ports.
* **`shulni`:** Replace `sn-base` with `"the Shulni standard library"` in brand slots. State `Apache-2.0.` on short slots, and add the `LLVM-exception` (non-LLVM backend) note on full slots.
* **`mandrh`:** Reduce `og_description` from `158` to `<= 155` chars. Use `"designed to"` and `"targets"` verbs. State that `Mandrh` is an independent, optional OS research substrate with zero requirement to run `Sharbh` on macOS, Linux, or Windows. State that external Linux kernels and firmware remain outside core archives.

### 3. Register A Visual Kit and `1512x256` Safe-Zone Geometry

Each repository exports four Register A raster files into its own gitignored `dist/linkedin/` folder. Only geometric SVG masters and manifest hashes stay tracked in Git.

| Asset File | Dimensions | Ratio | Format and Cap | Usage |
| :--- | :--- | :--- | :--- | :--- |
| `linkedin-avatar-512.png` | `512x512` | `1:1` | PNG, `<= 3 MB` | Page logo (`SharbhDev` mark differs from `Sharbh` product mark). |
| `linkedin-banner-1512x256.jpg` | `1512x256` | `5.9:1` | JPG, `<= 3 MB` | Company Page and Showcase Page cover banner. |
| `linkedin-post-1200x627.jpg` | `1200x627` | `1.91:1` | JPG, `<= 3 MB` | Feed post and link preview card. |
| `linkedin-product-1200x627.jpg` | `1200x627` | `1.91:1` | JPG, `<= 3 MB` | Product Page media slot card. |

Every `1512x256` banner SVG obeys three strict geometry zones:

* **Bottom-left logo occlusion zone (`x = 0..340`, `y = 128..256`):** Place background gradient only. Place zero text, marks, or badges here.
* **Outer mobile crop margins (`x = 0..180` and `x = 1332..1512`):** Place background only.
* **Center-right content band (`x = 360..1300`, `y = 32..224`):** Place wordmark, tagline, and hierarchy status pill.

Visual hierarchy badges encode the `90/10` split directly on cover banners:

* `SharbhDev` and `Sharbh` display `ACT-1 CORE RUNTIME · APACHE-2.0` from `sharbh-dark` tokens in `brand/themes/sharbh.toml`.
* `Prangri`, `Mandrh`, and `Shulni` display `SHARBH VYUHA LABS · ACT-2 R&D · 0 CORE DEPS` from each pillar's canonical theme file in `brand/themes/`.
* `mandrh/brand/DESIGN.md` and `mandrh/brand/ICONOGRAPHY.md` align to canonical `brand/themes/mandrh.toml` values (zero raw hex literals inside this design doc).

### 4. Federated Per-Repo Pure-Rust Tooling and Drift Ledger

Each repository runs an independent pure-Rust toolchain with zero cross-repo writes, reads, or Cargo edges.

```mermaid
flowchart LR
    subgraph Sharbh["sharbh (Act-1 Umbrella + Sharbh)"]
        SRX["srx-xtask + srx-docgen (zero deps)"]
        SRB["srx-brand (resvg 0.45+)"]
        SRD["dist/linkedin/ (gitignored)"]
        SRX --> SRB --> SRD
    end
    subgraph Prangri["prangri (Independent Repo)"]
        PNX["pn-xtask (zero deps)"]
        PNB["pn-brand (resvg 0.45+)"]
        PND["dist/linkedin/ (gitignored)"]
        PNX --> PNB --> PND
    end
    subgraph Shulni["shulni (Independent Repo)"]
        SNX["sn-xtask (zero deps)"]
        SNB["sn-brand (resvg 0.45+)"]
        SND["dist/linkedin/ (gitignored)"]
        SNX --> SNB --> SND
    end
    subgraph Mandrh["mandrh (Independent Repo)"]
        MNX["mn-xtask (zero deps)"]
        MNB["mn-brand (resvg 0.45+)"]
        MND["dist/linkedin/ (gitignored)"]
        MNX --> MNB --> MND
    end
```

Each sibling repository adds one excluded standalone `[workspace]` crate (`crates/pn-brand`, `crates/sn-brand`, `crates/mn-brand`) to mirror `crates/srx-brand`. This pattern keeps `srx-xtask`, `pn-xtask`, `sn-xtask`, and `mn-xtask` at zero external dependencies. It also keeps `resvg`, `usvg`, and `image` outside every runtime workspace. All four `deny.toml` files ban `resvg:<0.45.0` and `usvg:<0.45.0` (`MPL-2.0`) and allow `>= 0.45` (`Apache-2.0`/`MIT`) subject to `OQ-L3`.

Each repository supports three local CLI commands:

* **`cargo xtask docs check`:** Validates the `9`-row `brand/VOICE.md` table caps (`120`, `200`, `500`, `2,000`), `VERSION` parity, `Register A` labels, prefix bans (permitting glossed `.sn`), plain ASCII `Sarvex Jatasra`, and the `M0` `PITCH_SOLICITATION_TERM` firewall. In `sharbh`, `brand/VOICE.md` and `design/linkedin.md` join `is_investor_surface()` and `STYLE_STRICT_DOCS` inside `crates/srx-docgen/src/check.rs`. In `mandrh`, `brand/` joins `check_docs()` inside `mn-xtask`.
* **`cargo xtask brand sync` | `check` | `linkedin-pack`:** Dispatches to the local standalone `*-brand` crate to rasterize SVG masters into `dist/linkedin/`, verify pixel dimensions and `<= 3 MB`, check tracked SVG SHA-256 digests, write paste-ready `dist/linkedin/copy.txt`, and flag every field where `repo_sha256` differs from `live_synced_sha256`.
* **`cargo xtask social draft`:** Zero-dependency harvester that reads recent merged ADRs, dossiers, papers, drills, or quarterly `m4-track-b.yml` receipts in the owning repository and writes an `ASD-STE100` `Problem -> Mechanism -> Evidence/Status` post draft skeleton.

Each repository tracks `brand/manifest.yaml` with backward-compatible `schema_version: 2`:

```yaml
schema_version: 2
pillar: sharbh
svg_masters:
  - path: brand/social/svg/linkedin-banner-1512x256.svg
    sha256: "<64-hex>"
linkedin_sync:
  - entity: sharbhdev
    slug: /company/sharbhdev
    slot: org_linkedin_about
    repo_sha256: "<64-hex>"
    live_synced_sha256: "<64-hex>"
    last_synced_date: "2026-12-27"
```

### 5. Staggered Four-Week Artifact Pulse and `M0` Guardrails

One monthly `20`-minute batch keeps the Parent feed weekly and every Labs Showcase under `30` days old:

| Week | Primary Feed | Source Artifact | Parent Action |
| :--- | :--- | :--- | :--- |
| Week `1` | `SharbhDev` (`Sharbh` Act-1) | Merged ADR, dossier batch, drill, or `0C` checkpoint | Native post |
| Week `2` | `Prangri` Showcase | UI gate receipt, probe capture, or `.sn` package note | 1-click Repost |
| Week `3` | `Shulni` Showcase | Compiler spec, `C11`/`WASI 0.3` note, or `G2` receipt | 1-click Repost |
| Week `4` | `Mandrh` Showcase | ABI spec, `mn-sim` conformance note, or `UKI` check | 1-click Repost |

Two context rules protect cold readers:

* Pin one `"Start Here / v0.0.1 Architecture Map"` post atop all four active feeds.
* Append one fixed footer line to every Showcase post: `SharbhDev · [Role] · Apache-2.0 · Pre-GA v0.0.1`.

Under the `M0` firewall, all feeds contain `100%` technical proof, zero `sharbh.dev/investors/` links, zero Lead Gen `POST` forms, and explicit `Target Budget (Unmeasured)` labels on unshipped numbers.

### 6. Human Provisioning Runbook and `ADR-0009` Stop-Loss Archival

A human operator performs LinkedIn creation in five ordered steps:

1. **Pre-flight:** Verify the `@sharbh.dev` email alias on the personal LinkedIn profile (`OQ-L1`). Verify HTTP `200` on `sharbh.dev`, `prangri.dev`, `mandrh.dev`, and `shulni.dev`. Run `cargo xtask docs check` and `cargo xtask brand linkedin-pack` inside each repo's dedicated worktree.
2. **Parent page:** Create `SharbhDev` at `/company/sharbhdev` (`Software Development`). Upload `dist/linkedin/linkedin-avatar-512.png` and `linkedin-banner-1512x256.jpg`. Paste `org_linkedin_tagline`, `org_linkedin_about`, and `org_linkedin_specialties` from `dist/linkedin/copy.txt`. Attach founder `Experience` to `SharbhDev`.
3. **Labs Showcases:** Create `Prangri`, `Mandrh`, and `Shulni` Showcase Pages under `SharbhDev`. Use fallback slugs (`sharbhdev-prangri`, `sharbhdev-mandrh`, `sharbhdev-shulni`) if a short slug is claimed (`OQ-L2`). Upload each repo's local `dist/linkedin/` assets and paste `bio_linkedin_co` and `bio_linkedin_showcase`. Pin the `"Start Here"` router post on all four feeds.
4. **Product Pages (staged):** Submit `Sharbh` Product Page first using `Learn More` CTA to `https://sharbh.dev/` and `bio_linkedin_product` (`OQ-L4`). Stage `Prangri`, `Mandrh`, and `Shulni` Product Page submissions after runnable milestones pass.
5. **Ledger attestation:** Record each pasted slot's `live_synced_sha256` and `last_synced_date` in the owning repo's `brand/manifest.yaml`. Run `cargo xtask brand check` to confirm zero drift.

**`ADR-0009` Stop-Loss Archival:** If `G0`, `G2`, `G14`, or `M4` archives `Prangri`, `Mandrh`, or `Shulni`, update only the affected repo:

1. Set `Slot B` status text and banner SVG badge to `ARCHIVED RESEARCH`.
2. Re-export `dist/linkedin/` and upload the updated banner and `About` copy.
3. Publish one final archival receipt post with a link to the tagged Git archive.
4. Record `live_synced_sha256`. Leave the Showcase Page live; do not delete it, because deletion permanently burns the slug.

## Alternatives Considered

### Alternative A: Full Nine-Entity Topology (`SharbhDev` Parent Plus Four Showcases Plus Four Products)

* **Pros:** Gives `Sharbh` a dedicated Showcase slug alongside the three Labs Showcases.
* **Cons:** Creates triple-`Sharbh` search overlap (`SharbhDev` Company, `Sharbh` Showcase, and `Sharbh` Product), sends Act-1 followers to a zero-follower Showcase Page, and adds a fifth active feed.
* **Reason for Rejection:** Rejected by author: The `8`-entity topology uses `SharbhDev` as the primary Act-1 `Sharbh` feed and eliminates triple-`Sharbh` follower and search fragmentation.

### Alternative B: Minimal Phased Topology (Parent Only at `M0`, Labs Only Post-`M4`)

* **Pros:** Zero multi-feed overhead and zero Showcase slug-burn risk during `M0`.
* **Cons:** Leaves `Prangri`, `Mandrh`, and `Shulni` with no LinkedIn showcase home or slug claim during early public work.
* **Reason for Rejection:** Rejected by author: `SharbhDev` requires LinkedIn representation for all four `Sharbh Vyuha` components at `v0.0.1`.

### Alternative C: Single Company Page with Featured Links Only

* **Pros:** Simplest setup with one profile and one feed.
* **Cons:** Provides no structured `Products` tab cards and no dedicated research log pages for `Prangri`, `Mandrh`, or `Shulni`.
* **Reason for Rejection:** Rejected by author: Dedicated Product Pages and three Labs Showcase Pages give each pillar clear technical discoverability.

### Alternative D: Immediate Submission of All Four Product Pages at `v0.0.1`

* **Pros:** Populates the `Products` tab with all four pillars on day one.
* **Cons:** High LinkedIn manual-review rejection risk for pre-binary Labs repositories (`Prangri`, `Mandrh`, and `Shulni`).
* **Reason for Rejection:** Rejected by author: Authoring all four kits in-repo while submitting `Sharbh` first validates LinkedIn review before Labs submissions.

### Alternative E: External Scripts or Manual Design Tools for Register A Rasters

* **Pros:** Fast one-off banner export without Rust rasterizer integration.
* **Cons:** Violates pure-Rust automation rules in `AGENTS.md`, breaks deterministic CI checks, and creates drift between SVG masters and uploads.
* **Reason for Rejection:** Rejected by author: Standalone pure-Rust `*-brand` crates with `resvg >= 0.45` and `usvg >= 0.45` keep builds reproducible and license-compliant.

### Alternative F: Committing Generated LinkedIn Raster Binaries into `brand/social/`

* **Pros:** Ready to upload directly from a fresh Git clone without a build command.
* **Cons:** Bloats four Git repositories with binary diffs on every copy, version, or safe-zone update.
* **Reason for Rejection:** Rejected by author: Tracking only SVG masters and SHA-256 manifests while exporting rasters into gitignored `dist/linkedin/` keeps repositories lean.

### Alternative G: Passive `sharbh.dev/investors/` Link Inside `SharbhDev` `About` During `M0`

* **Pros:** Gives interested readers a direct path from LinkedIn to the informational thesis deck.
* **Cons:** Increases general-solicitation exposure prior to legal counsel review per [design/pitch.md](./pitch.md).
* **Reason for Rejection:** Rejected by author: Holding all `sharbh.dev/investors/` links off LinkedIn until counsel review eliminates `M0` compliance risk.

### Alternative H: Minimal `M0` Governance (Deferring `VOICE.md` Table Parser and Drift Ledger)

* **Pros:** Less initial code in `v0.0.1`.
* **Cons:** Leaves `200`-char Showcase caps, `500`-char Product caps, prefix leaks, and live-UI drift unchecked across four repositories.
* **Reason for Rejection:** Rejected by author: Full zero-dependency local `VOICE.md` checks and per-repo `live_synced_sha256` ledgers prevent silent drift from day one.

### Alternative I: Centralized Multi-Repo Tooling (`srx-brand` Generating All Four Pillars Plus `--check-vyuha` Submodule Scans)

* **Pros:** One codebase builds assets and checks copy across all four repositories.
* **Cons:** Couples `sharbh` to sibling directory layouts, violates strict per-repo autonomy, and risks cross-repo writes into Track B submodules.
* **Reason for Rejection:** Rejected by author: Federated per-repo tooling keeps `sharbh`, `prangri`, `mandrh`, and `shulni` autonomous with zero cross-repo writes or scans.

## Non-Functional Requirements

* **Security, Privacy, and `M0` Firewall:** `srx-docgen` rejects any `PITCH_SOLICITATION_TERM` match in `brand/VOICE.md` or `design/linkedin.md`. Zero `sharbh.dev/investors/` links appear on LinkedIn during `M0`. Zero Lead Gen `POST` forms, cookies, API tokens, or scraping credentials live in Git.
* **License and Clean-Room Boundary:** All first-party code and SVG masters stay sole `Apache-2.0`; the Shulni standard library adds `LLVM-exception` without an LLVM backend. All four `deny.toml` files ban `resvg:<0.45.0` and `usvg:<0.45.0` (`MPL-2.0`) and allow `>= 0.45` (`Apache-2.0`/`MIT`) inside excluded standalone `*-brand` crates only. Each standalone crate records `NOTICE` attribution for any transitive data-table crate (`OQ-L3`).
* **Determinism and Repository Footprint:** All four `*-xtask` crates remain zero-dependency. Every exported image matches exact dimensions (`512x512`, `1512x256`, `1200x627`) and stays at or under `3 MB` inside gitignored `dist/linkedin/`. Zero generated LinkedIn rasters commit to Git.
* **Accessibility and Brand Safety:** Banner text and status pills maintain at least `4.5:1` contrast against canonical `brand/themes/*.toml` dark canvases. Banner layouts keep the bottom-left logo occlusion zone (`x = 0..340`, `y = 128..256`) empty. Public brand docs use plain ASCII `Sarvex Jatasra`.
* **Rollout, Isolation, and Stop-Loss Safety:** Each repository ships independently in its own dedicated worktree (`~/Knowledge/worktrees/<repo>-<slug>`). Track B stop-loss archival modifies only the affected repository and keeps the Showcase Page live to preserve its slug.

## Future Improvements

* **Staged Labs Product Pages (`M1`/`M4`):** Submit `Prangri`, `Mandrh`, and `Shulni` LinkedIn Product Pages once each repository passes its runnable milestone proof gate.
* **Company Verification Badge (`Pilot #1 LOI`):** Submit corporate verification documents to LinkedIn after formal entity incorporation.
* **Post-Counsel Link Review:** Re-evaluate a passive informational link to `sharbh.dev/investors/` only after legal counsel signs off per [design/pitch.md](./pitch.md).
* **Packaged Installer CTAs (`v0.1.0` GA):** Update `Slot B` status text and Product Page media after signed multi-OS desktop and CLI installers publish at `v0.1.0`.

## Detailed Implementation Plan

Each repository executes as one independent workstream inside its own dedicated worktree (`~/Knowledge/worktrees/<repo>-linkedin`). No workstream writes into or scans another repository. All four repositories already ignore `/dist/` in `.gitignore`, so no `.gitignore` edits are necessary.

### Target Files to Create and Modify

#### Workstream 1: `prangri` (`SharbhDev/prangri`)

* **`Cargo.toml` (Modify — Workspace Config):** Add `crates/pn-brand` to `workspace.exclude` so runtime crates stay free of image and SVG crates.
* **`deny.toml` and `NOTICE` (Modify — Supply-Chain Policy):** Ban `resvg:<0.45.0` and `usvg:<0.45.0` (`MPL-2.0`). Audit `>= 0.45` transitive licenses and add any required `NOTICE` attribution (`OQ-L3`).
* **`crates/pn-brand/Cargo.toml`, `crates/pn-brand/src/lib.rs`, `crates/pn-brand/src/main.rs` (Create — Standalone Exporter):** Mirror `srx-brand` as an excluded `[workspace]` crate with `image`, `resvg >= 0.45`, and `usvg >= 0.45`. Rasterize SVG masters into gitignored `dist/linkedin/`, enforce exact dimensions and `<= 3 MB`, write `dist/linkedin/copy.txt`, and verify `brand/manifest.yaml` SHA-256 digests.
* **`crates/pn-xtask/src/main.rs`, `crates/pn-xtask/src/docs.rs`, `crates/pn-xtask/src/hook.rs`, `crates/pn-xtask/src/social.rs` (Modify / Create — Zero-Dep Automation):** Keep `[dependencies]` empty. Dispatch `brand` subcommands to `crates/pn-brand`. Add zero-dependency `VOICE.md` `9`-row slot-cap, prefix, `Register A`, ASCII author, and `M0` policy checks in `docs.rs`. Run `brand check` on `brand/` edits in `hook.rs`. Add `social draft` in `social.rs`.
* **`brand/VOICE.md` (Modify — Verbal Canon):** Expand to the symmetric `9`-row table (`bio_linkedin_co <= 120`, `bio_linkedin_showcase <= 200`, `bio_linkedin_product <= 500`, `bio_linkedin_about <= 2,000`). Gloss `Shulni (.sn)`, tag `Register A`, and enforce plain ASCII `Sarvex Jatasra`.
* **`brand/social/svg/linkedin-avatar-512.svg`, `brand/social/svg/linkedin-banner-1512x256.svg`, `brand/social/svg/linkedin-post-1200x627.svg`, `brand/social/svg/linkedin-product-1200x627.svg` (Create — Register A SVG Masters):** Author geometric vector masters with canonical `prangri-dark` tokens, `1512x256` safe zones, and the `SHARBH VYUHA LABS · ACT-2 R&D · 0 CORE DEPS` pill.
* **`brand/manifest.yaml` (Create — Asset and Sync Ledger):** Add a `schema_version: 2` manifest with `svg_masters:` and `linkedin_sync:` SHA-256 entries.
* **`brand/social/README.md`, `brand/DESIGN.md`, `brand/ICONOGRAPHY.md`, `TRADEMARKS.md` (Modify — Phase-0 Cleanup):** Replace `Register B` LinkedIn rows with the Register A table. Replace non-ASCII author strings with `Sarvex Jatasra`. Add `Mandrh`, `mn`, and `mnx` to `TRADEMARKS.md`.

#### Workstream 2: `shulni` (`SharbhDev/shulni`)

* **`Cargo.toml` (Modify — Workspace Config):** Add `crates/sn-brand` to `workspace.exclude`.
* **`deny.toml` and `NOTICE` (Modify — Supply-Chain Policy):** Ban `resvg:<0.45.0` and `usvg:<0.45.0` (`MPL-2.0`). Audit transitive licenses and add any required `NOTICE` attribution (`OQ-L3`).
* **`crates/sn-brand/Cargo.toml`, `crates/sn-brand/src/lib.rs`, `crates/sn-brand/src/main.rs` (Create — Standalone Exporter):** Add an excluded `[workspace]` crate with `image`, `resvg >= 0.45`, and `usvg >= 0.45` for `sync`, `check`, and `linkedin-pack` into gitignored `dist/linkedin/`.
* **`crates/sn-xtask/src/main.rs`, `crates/sn-xtask/src/docs.rs`, `crates/sn-xtask/src/hook.rs`, `crates/sn-xtask/src/social.rs` (Modify / Create — Zero-Dep Automation):** Keep `[dependencies]` empty. Dispatch `brand` subcommands. Add zero-dependency `VOICE.md` `9`-row, prefix, `Register A`, and `M0` checks, four-pillar `MessagingConfig`, and plain ASCII `license_footer` in `docs.rs`. Run `brand check` on `brand/` pre-commit in `hook.rs`. Add `social draft` in `social.rs`.
* **`brand/VOICE.md`, `brand/messaging.yaml` (Modify — Verbal Canon):** Expand `VOICE.md` to `9` rows. Replace `sn-base` with `"the Shulni standard library"` in brand slots. Keep `Apache-2.0.` on short slots and add the `LLVM-exception` (non-LLVM backend) note on full slots. Tag `Register A` and add `mandrh` to `messaging.yaml`.
* **`brand/social/svg/linkedin-avatar-512.svg`, `brand/social/svg/linkedin-banner-1512x256.svg`, `brand/social/svg/linkedin-post-1200x627.svg`, `brand/social/svg/linkedin-product-1200x627.svg` (Create — Register A SVG Masters):** Author geometric vector masters with canonical `shulni-dark` tokens, `1512x256` safe zones, and the Labs status pill.
* **`brand/manifest.yaml` (Create — Asset and Sync Ledger):** Add a `schema_version: 2` manifest with `svg_masters:` and `linkedin_sync:` SHA-256 entries.
* **`brand/social/README.md`, `brand/DESIGN.md`, `brand/ICONOGRAPHY.md`, `TRADEMARKS.md` (Modify — Phase-0 Cleanup):** Replace `Register B` LinkedIn rows with the Register A table. Enforce plain ASCII `Sarvex Jatasra`. Add `Mandrh`, `mn`, and `mnx` to `TRADEMARKS.md`.

#### Workstream 3: `mandrh` (`SharbhDev/mandrh`)

* **`Cargo.toml` (Modify — Workspace Config):** Add `crates/mn-brand` to `workspace.exclude`.
* **`deny.toml` and `NOTICE` (Modify — Supply-Chain Policy):** Ban `resvg:<0.45.0` and `usvg:<0.45.0` (`MPL-2.0`). Audit transitive licenses and add any required `NOTICE` attribution (`OQ-L3`).
* **`crates/mn-brand/Cargo.toml`, `crates/mn-brand/src/lib.rs`, `crates/mn-brand/src/main.rs` (Create — Standalone Exporter):** Add an excluded `[workspace]` crate with `image`, `resvg >= 0.45`, and `usvg >= 0.45` for `sync`, `check`, and `linkedin-pack` into gitignored `dist/linkedin/`.
* **`crates/mn-xtask/src/main.rs`, `crates/mn-xtask/src/social.rs` (Modify / Create — Zero-Dep Automation):** Keep `[dependencies]` empty. Add `"brand"` to `check_docs()`. Add zero-dependency `VOICE.md` `9`-row, prefix, ASCII author, and `M0` policy checks. Dispatch `brand` subcommands to `crates/mn-brand`. Add `social draft` in `social.rs`.
* **`brand/VOICE.md` (Modify — Verbal Canon):** Expand to `9` rows. Move secular `Sharbh Vyuha` to Zone-1 with a first-mention plain-English gloss while deity and gemstone terms stay in Zone-2. Reduce `og_description` from `158` to `<= 155` chars. Use `"designed to"` and `"targets"` verbs that clarify optional, zero-dependency OS research status.
* **`brand/DESIGN.md`, `brand/ICONOGRAPHY.md` (Modify — Phase-0 Palette Parity):** Align dark and light canvas tokens to canonical `brand/themes/mandrh.toml` values.
* **`brand/social/svg/linkedin-avatar-512.svg`, `brand/social/svg/linkedin-banner-1512x256.svg`, `brand/social/svg/linkedin-post-1200x627.svg`, `brand/social/svg/linkedin-product-1200x627.svg` (Create — Register A SVG Masters):** Author geometric vector masters with canonical `mandrh-dark` tokens, `1512x256` safe zones, and the Labs status pill.
* **`brand/manifest.yaml` (Create — Asset and Sync Ledger):** Add a `schema_version: 2` manifest with `svg_masters:` and `linkedin_sync:` SHA-256 entries.
* **`brand/social/README.md` (Modify — Social Index):** Replace the `8`-line stub with the symmetric `6`-column Register A LinkedIn asset table.

#### Workstream 4: `sharbh` (`SharbhDev/sharbh`)

* **`crates/srx-brand/Cargo.toml`, `crates/srx-brand/src/lib.rs`, `crates/srx-brand/src/main.rs` (Modify — Standalone Exporter):** Limit scope strictly to the `SharbhDev` umbrella and `Sharbh`. Add `resvg >= 0.45` and `usvg >= 0.45`. Export `1512x256`, `512x512`, and `1200x627` rasters from SVG masters into gitignored `dist/linkedin/`. Add `linkedin-pack` (`copy.txt`) and `schema_version: 2` `svg_masters:` and `linkedin_sync:` verification.
* **`NOTICE` (Modify — Attribution):** Add any required transitive license attribution verified under `OQ-L3`.
* **`crates/srx-docgen/src/check.rs` (Modify — Zero-Dep Doc Validator):** Add `brand/VOICE.md` and `design/linkedin.md` to `is_investor_surface()` and `STYLE_STRICT_DOCS`. Add zero-dependency `VOICE.md` `9`-row and `SharbhDev Umbrella Copy` slot-cap, `VERSION` parity, prefix-ban, `Register A`, and ASCII author checks.
* **`crates/srx-docgen/src/narrative.rs` (Modify — Narrative Parser):** Add optional `mandrh` scalar key support to `TrinityConfig` alongside four-wing `Vyuha` headings without breaking existing keys.
* **`crates/srx-xtask/src/main.rs`, `crates/srx-xtask/src/hook.rs`, `crates/srx-xtask/src/validate.rs`, `crates/srx-xtask/src/social.rs` (Modify / Create — Zero-Dep Automation):** Run `brand check` on `brand/` edits in `hook.rs`. Add `brand/social/` to `check_brand_svgs` scoped strictly to `sharbh`. Add `social draft` in `main.rs` and `social.rs`.
* **`crates/srx-site/src/contain_og.rs` (Modify — Site OG Renderer):** Replace hardcoded `"Sharbh Trika Investor Brief"` and `"04 TRIKA"` strings with four-pillar `Sharbh Vyuha` text.
* **`design/linkedin.md` (Create — Canonical Spec):** Publish this finalized operational specification. Link sibling `brand/VOICE.md` files by HTTPS URL only.
* **`design/README.md`, `design/voice.md`, `design/narrative.md` (Modify — Design Indexes and Shared Rules):** Register `design/linkedin.md` in `design/README.md` and ownership tables. Extend `design/voice.md` to four-pillar `Sharbh Vyuha` (`VYOO-hah`), `9`-row limits, and `v0.0.1` `VOICE.md` validation (amending the Phase-2 Non-Goal and stale `TRADEMARKS.md` anchor). Update `design/narrative.md` with the Zone-1 secular `Sharbh Vyuha` rule.
* **`brand/VOICE.md`, `brand/narrative.yaml`, `brand/manifest.yaml`, `brand/social/README.md` (Modify — Umbrella and Sharbh Assets):** Add `bio_linkedin_showcase`, `bio_linkedin_product`, and `## SharbhDev Umbrella Copy`. Fix `"hidden test checks"` and `TV` `"status wallboard"` phrasing. Add the `mandrh:` scalar to `brand/narrative.yaml`. Upgrade `brand/manifest.yaml` to `schema_version: 2`. Replace `Register B` LinkedIn entries in `brand/social/README.md`.
* **`brand/social/svg/linkedin-org-avatar-512.svg`, `brand/social/svg/linkedin-org-banner-1512x256.svg`, `brand/social/svg/linkedin-avatar-512.svg`, `brand/social/svg/linkedin-post-1200x627.svg`, `brand/social/svg/linkedin-product-1200x627.svg` (Create — Register A SVG Masters):** Author distinct `SharbhDev` Parent mark and banner separate from `Sharbh` Product mark and cards, with canonical `sharbh-dark` tokens and the `ACT-1 CORE RUNTIME · APACHE-2.0` pill.
* **`TRADEMARKS.md`, `.srx/ste-glossary.toml`, `.gitmodules` (Modify — Phase-0 Hygiene):** Change `"three coined names"` to `"four coined names"` in `TRADEMARKS.md`. Add `mnx` to `banned_terms` and `Sharbh Vyuha` plus `Vyuha` to `technical_names` in `.srx/ste-glossary.toml`. Add `update = merge` to `mandrh` in `.gitmodules`.

### Verification Plan

* **Compilation and Unit Tests (run inside each repo):**
  * `cargo test --manifest-path crates/<prefix>-xtask/Cargo.toml`
  * `cargo test --manifest-path crates/<prefix>-brand/Cargo.toml`
  * In `sharbh`, also run `cargo test --manifest-path crates/srx-docgen/Cargo.toml` and `cargo test --manifest-path crates/srx-site/Cargo.toml`.
* **Supply-Chain and License Audit (each repo):**
  * Run `cargo deny check` in each standalone `crates/<prefix>-brand` crate and root workspace to confirm `resvg >= 0.45`, `usvg >= 0.45`, zero `MPL-2.0`, and zero disallowed licenses.
* **Docs, Voice, Solicitation, and Brand Gates (each repo):**
  * Run `cargo xtask docs check` to verify `9`-row `VOICE.md` limits, `VERSION` parity, plain ASCII author, prefix bans, `ASD-STE100`, and `PITCH_SOLICITATION_TERM`.
  * Run `cargo xtask brand sync && cargo xtask brand check && cargo xtask brand linkedin-pack` to verify SVG rasterization into `dist/linkedin/`, exact pixel dimensions (`512x512`, `1512x256`, `1200x627`), `<= 3 MB`, SVG SHA-256 parity, and zero tracked rasters via `git status --short`.
  * Run `cargo xtask social draft` to verify `ASD-STE100` draft output and zero solicitation terms.
* **Site Corpus Propagation (`sharbh`):**
  * Run `cargo xtask site verify` to confirm `design/linkedin.md` propagates to `/docs/guides/linkedin/index.html` with zero `ZONE1_BANNED` or `PRE_GA_BLOCKED_ORIGINS` failures.
* **Manual Visual and Provisioning Verification:**
  * Inspect each exported `dist/linkedin/linkedin-banner-1512x256.jpg` for bottom-left occlusion clearance (`x = 0..340`, `y = 128..256`) and `>= 4.5:1` contrast.
  * Execute the five-step human runbook and run `cargo xtask brand check` to confirm zero `repo_sha256 != live_synced_sha256` deltas.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| Saltzer and Schroeder, *The Protection of Information in Computer Systems* (IEEE 1975), [`10.1109/PROC.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `adopt` | [security](../research/security.md) | Fail-safe defaults and separation of privilege ground the `M0` firewall and federated per-repo tooling boundaries. |
| Cutler et al., *Cedar: A New Language for Expressive, Fast, Safe, and Analyzable Authorization* (OOPSLA 2024), [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds plain-English `"deny-by-default permissions"` wording in `Sharbh` and `SharbhDev` LinkedIn copy slots. |
| Machado et al., *A Physiologically-based Model for Simulation of Color Vision Deficiency* (IEEE TVCG 2009), [`10.1109/tvcg.2009.113`](https://doi.org/10.1109/tvcg.2009.113) | `adopt` | [editor](../research/editor.md) | Grounds contrast and accessible color choices for `1512x256` Register A LinkedIn banners across all four theme files. |
| Cassano et al., *MultiPL-E: A Scalable and Polyglot Approach to Benchmarking Neural Code Generation* (IEEE TSE 2023), [`10.1109/TSE.2023.3267446`](https://doi.org/10.1109/tse.2023.3267446) | `counterpoint` | [agents](../research/agents.md) | Motivates `90/10` Sharbh-first hierarchy and non-destructive `ADR-0009` stop-loss archival for Track B Labs Showcases. |

---

*Drafted with EGM*
