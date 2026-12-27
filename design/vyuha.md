# 8-Repo Sharbh Vyuha Design, Code, Brand, and Website Consolidation

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-27
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **References:** [Design Index](./README.md) | [Master Architecture](./architecture.md) | [Release Roadmap](./roadmap.md) | [Five-Layer Rings](./rings.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [Brand Design System](../brand/DESIGN.md) | [Workspace Rules](../AGENTS.md)

--------------------------------------------------------------------------------

## Overview

`SharbhDev` maintains eight active public repositories: four pillar repositories (`sharbh`, `shulni`, `prangri`, `mandrh`) and four platform or organization repositories (`hub`, `catalog`, `gateway`, `.github`). Each pillar repository builds and deploys standalone, owns its own domain crates and static portal (`sharbh.dev`, `shulni.dev`, `prangri.dev`, `mandrh.dev`), and enforces pure-Rust automation under `Apache-2.0`.

Recent architectural milestones—specifically `ADR-0033` (4-pillar `Sharbh Vyuha`, `11` theme families / `24` built-in themes / `48` base plus CVD-safe states, lean `M0` voice) and `ADR-0034` (`5`-layer monotonic crate topology and lean `18`-crate `L0–L1` `v0.1.0` reslice)—landed faster than cross-repo validators, living design documents, brand assets, GitHub metadata, and static websites could absorb them.

This design establishes a minimal-machinery consolidation and drift-prevention system across all eight repositories. It fixes concrete codegen and validator defects inside `sharbh`, reconciles intra-repo contradictions inside `sharbh`, `shulni`, `prangri`, and `mandrh`, deletes duplicated `sharbh` internals from sibling repos, extends existing `srx-xtask validate` parity checks, updates the four static portals and organization metadata, and deploys a read-only GraphQL organization audit without adding new manifest formats or breaking standalone builds.

## The Problem

Code, design documents, brand tokens, GitHub repository metadata, and live websites across the eight `SharbhDev` repositories currently contradict each other in five measurable ways:

1. **Intra-`sharbh` release and topology contradictions:** `ADR-0034` and `design/rings.md` narrow `v0.1.0` to `18` crates (`L0` + `L1`, `CUJ 1` only) inside a `44`-member workspace (`+ 17` excluded crates). Meanwhile, `design/roadmap.md` still cites `29` ADRs (now `34`), `12` excluded crates, `scripts/mobile.sh`, and `38` crates (`0A–0J`); `design/architecture.md` simultaneously cites the banned `30`-crate four-release partition, `38` crates, and `25` crates; `brand/narrative.yaml` still promises Desktop and Mobile installers plus `srx-oracle` at `v0.1.0`; and `srx-docgen/src/scan.rs` plus `srx-xtask/src/release.rs` still enforce the superseded `38`-crate roadmap partition.
2. **Mathematical color and theme-count drift in code and brand files:** `crates/srx-docgen/src/tokens.rs` compiles `FAMILY_COUNT = 11` and `THEME_COUNT = 24` (`48` states), yet hardcodes `[[u8; 2]; 22]` in `STATIC_TABLE_BYTES` (undercounting by `4` bytes) and emits `/// ... all 22 themes` comments. Across repositories, `mandrh-dark` and `mandrh-light` hold three conflicting palettes: `sharbh/brand/themes/mandrh.toml` (`#181021` / `#F6E5F0`) passes both sRGB8 and `G13` `RGB565` canvas separation, while `mandrh/brand/themes/mandrh.toml` (`#18101E` / `#FAF0F5`) and `mandrh/brand/DESIGN.md` (`#12141E` / `#FDF7FA`) both fail `G13` (`#FAF0F5` collapses to an exact `0.0000` collision with `sharbh-light` `#FFF3F7`). All four `narrative.yaml` files and multiple specs still cite `22` themes and `44` states.
3. **Intra-repo drift inside `shulni`, `prangri`, and `mandrh`:** Sibling repositories hardcode volatile `sharbh` counts and checkpoints (the superseded `38`-crate roadmap partition in `prangri/design/renderer.md`; `0B–0J` in `mandrh/design/roadmap.md`), preserve 3-pillar Trinity authority clauses in `adr/0005`, duplicate `palette:` hexes under a divergent `vyuha:` key in `mandrh/brand/narrative.yaml` (contradicting `mandrh/adr/0005`), mix `"v0.2.0 done"` inside `VERSION = 0.0.1` (`shulni`), list retired `"nalanda"` in `prangri/brand/tokens.toml`, and diverge on Cargo lints (`rust_2018_idioms = "warn"` in `prangri` vs `"deny"` in `shulni` and `mandrh`).
4. **Silent validator blind spots and parser degradation:** `crates/srx-site/src/ingest.rs` swallows `parse_narrative_yaml` errors silently and degrades site maturity to `pre_ga` without failing builds. `crates/srx-xtask/src/validate.rs` silently skips uninitialized submodules with zero output, omits theme TOML parity, and omits `mandrh` from clippy, shop, and `srx-brand` checks. `crates/srx-docgen/src/check.rs` scans only four files for stale narrative claims and does not run `G13` (`sbc-check`).
5. **Organization, legal, and portal drift:** `SharbhDev/hub` and `SharbhDev/gateway` GitHub descriptions still state `Pure-Rust MIT` despite `Apache-2.0` licensing (`ADR-0019`). `SharbhDev/prangri` GitHub description contains banned term `unspoofable`. `SharbhDev/.github/profile/README.md` still presents the 3-pillar Trinity (`Dakshinacara`/`Vamacara`, zero `Mandrh`, and describes Prangri as a pure-Rust GPU GUI toolkit). `SharbhDev/hub/.github/workflows/pages.yml` runs an inline `python3` key-unpacker and smoke-checks `"Sharbh Trinity"`. Live `sharbh` `main` submodule pointers trail upstream `main` in five of six submodules.

Without fixing the single-owner truth boundaries and validator blind spots, manual doc and site edits across eight repositories will drift again after the next ADR or theme update.

## Goals

* **G1 — Single canonical truth in `sharbh`:** Align code generators, validators, release gates, ADRs, living design docs, brand files, and `srx-site` around `ADR-0033` (`4`-pillar `Sharbh Vyuha`, `11` families / `24` themes / `48` states, amended for `"Vyuha Labs"` in Zone-1 public bios) and `ADR-0034` (`18`-crate `L0–L1` lean `v0.1.0`, `44` workspace members, `17` excluded crates).
* **G2 — Mathematically verified cross-repo brand parity:** Propagate canonical `sharbh/brand/themes/mandrh.toml` (`#181021` / `#F6E5F0`) one-way into `mandrh`, keep `shulni.toml`, `prangri.toml`, and `mandrh.toml` byte-identical across repos, remove duplicate `palette:` hexes, fix `tokens.rs` (`THEME_COUNT` in `STATIC_TABLE_BYTES` and docstrings), and enforce `G13` (`sbc-check`) in CI.
* **G3 — Clean intra-repo state in `shulni`, `prangri`, and `mandrh`:** Delete hardcoded volatile `sharbh` crate counts and `0B–0J` checkpoints from sibling docs, align `mandrh/brand/narrative.yaml` to the frozen internal `trinity:` wire key (`schema_version: 1`), update `44-state` to `48-state` across all four narratives, fix `shulni` `"v0.2.0 done"` maturity wording, align `prangri` Cargo lints and `tokens.toml`, and apply immutable-body reciprocal ADR amendment headers.
* **G4 — Legal, policy, and org-profile accuracy across platform repos:** Fix `Apache-2.0` GitHub descriptions on `hub` and `gateway`, remove `unspoofable` from `prangri`'s GitHub description, update `.github/profile/README.md` to 4-pillar `Sharbh Vyuha`, remove `hub`'s inline `python3` key-unpacker, and dual-match `Sharbh (Trinity|Vyuha)` in `hub` smoke checks.
* **G5 — Fail-closed drift prevention without new manifest formats:** Fix `srx-site` silent narrative parse swallowing, widen `srx-docgen` stale-claim scanning across `design/` and `specs/`, extend existing `crates/srx-xtask/src/validate.rs` for theme TOML parity plus explicit `Skipped_UninitializedSubmodule` / `--strict` reporting, and extend `SharbhDev/.github/org-parity-audit.yml` with read-only batched GraphQL (at most `2` queries) emitting actionable per-repo fix commands.
* **G6 — Verified websites and synchronized submodules:** Build and verify all four pillar portals (`srx-site`, `sn-site`, `pn-site`, `mn-site`) locally, push SSH-signed DCO commits from dedicated `~/Knowledge/worktrees/`, verify CI deployments, and advance all six `sharbh` submodule pointers cleanly onto pushed `origin/main` commits.

## Non-Goals

* **NG1 — No new cross-repo manifest format:** Do not introduce `vyuha-manifest.yaml` or mirror a fifth YAML truth file across sibling repositories.
* **NG2 — No `narrative.yaml` v2 schema rewrite:** Do not migrate `brand/narrative.yaml` from `schema_version: 1` or rename the internal `trinity:` YAML wire key across four zero-dependency parsers.
* **NG3 — No premature live `mandrh` Hub/Catalog cutover:** Do not publish live `mandrh` taps or bump TUF `snapshot_version` (`v5` to `v6`) in `hub`/`catalog` before `MN-1` ships an installable artifact and Cloudflare Pages projects plus signing keys are provisioned.
* **NG4 — No reverse dependencies or new platform `xtask` crates:** Do not add Cargo path dependencies from `shulni`, `prangri`, or `mandrh` into `sharbh`, and do not add Rust `xtask` crates to `hub`, `catalog`, `gateway`, or `.github`.
* **NG5 — No write PATs in public Actions:** Do not run automated commit or repo-mutation bots inside public `SharbhDev/.github/org-parity-audit.yml`. All Git commits remain human-triggered, SSH-signed, and DCO-certified.
* **NG6 — No historical ADR rewrites or broken external URLs:** Do not edit accepted historical ADR bodies in place; do not hard-delete legacy external paths (`adr/0009-shulini.md`, `design/shulini.md`) or published `themes/nalanda` listings.

## Open Questions

None. All architectural, schema, palette, and rollout boundary decisions were resolved during 7-lens Goldfish brainstorming prior to drafting this specification.

## Critical User Journeys (CUJs)

### CUJ 1: Maintainer Updates a Brand Theme or Core Architectural Invariant in `sharbh`

* **Given:** A clean dedicated worktree (`~/Knowledge/worktrees/sharbh-<slug>`) with all six submodules initialized and `VERSION = 0.0.1`.
* **When:** The maintainer edits a canonical theme in `brand/themes/<pillar>.toml` or updates a core invariant in `design/roadmap.md`, `brand/narrative.yaml`, or `crates/srx-xtask/src/arch.rs`, then runs `cargo xtask docs sync`, `cargo xtask docs check`, `cargo xtask sbc-check`, `cargo xtask arch check`, and `cargo xtask validate --strict`.
* **Then:** `srx-docgen` regenerates `brand/generated/tokens.rs` with accurate `THEME_COUNT` (`24`) and `STATIC_TABLE_BYTES`, verifies `G13` `RGB565` canvas separation across all `24` themes (`48` states), catches any stale claim (`38` crates, the banned `30`-crate four-release partition, `44-state`, `22` themes) across `design/` and `specs/`, fails closed if `srx-site` cannot parse `brand/narrative.yaml`, and reports any byte mismatch against initialized submodule themes (`shulni.toml`, `prangri.toml`, `mandrh.toml`).

### CUJ 2: Standalone Contributor Builds and Verifies `shulni`, `prangri`, or `mandrh` Offline

* **Given:** A contributor clones only `SharbhDev/shulni`, `SharbhDev/prangri`, or `SharbhDev/mandrh` with zero access to a local `sharbh` checkout and no network access.
* **When:** The contributor edits code, documentation, or site templates and runs that repository's local `cargo test`, `cargo xtask` checks, and local `*-site` build verification.
* **Then:** All builds, tests, lints, and static site checks pass strictly against repo-local files with zero reverse Cargo edges into `sharbh` and zero failure on unrelated cross-repo lag.

### CUJ 3: External Evaluator Audits `SharbhDev` Across GitHub and All Four Portals

* **Given:** An external engineer opens `github.com/SharbhDev`, inspects the eight repositories, and visits `sharbh.dev`, `shulni.dev`, `prangri.dev`, `mandrh.dev`, and `hub.sharbh.dev`.
* **When:** The evaluator compares stated licenses, release maturity (`0.0.1` shipped vs. `v0.1.0` `18`-crate target vs. deferred scope), pillar roles, and visual palettes across GitHub descriptions, READMEs, ADRs, and websites.
* **Then:** Every repository states accurate `Apache-2.0` licensing, zero banned hype terms appear in public descriptions or front doors, all four Vyuha pillars and their domains cross-link accurately, `mandrh` renders consistent `#181021` / `#F6E5F0` tokens everywhere, and every live portal aligns with `ADR-0033` and `ADR-0034`.

### CUJ 4: Nightly Organization Parity Audit Detects Cross-Repo Drift

* **Given:** `SharbhDev/.github/org-parity-audit.yml` runs on its daily `04:17 UTC` schedule (or manual `workflow_dispatch`) using a read-only `GITHUB_TOKEN`.
* **When:** One repository drifts in license metadata, GitHub description, sovereignty files, or mirrored theme TOML SHA-256 hash relative to `SharbhDev/sharbh` `main`.
* **Then:** The workflow completes all checks across all eight repositories in at most `2` GraphQL queries without short-circuiting, classifies network errors separately from `DRIFT`, applies a bounded `7`-day `N/N-1` warning window for non-security sync lag, and writes a structured `parity-report.json` artifact plus `$GITHUB_STEP_SUMMARY` row containing the exact repository, file or field, expected vs. actual value, and a single copy-pasteable local remediation command.

## Technical Plan (Architecture)

The architecture removes duplicated cross-repo state rather than layering a new manifest distribution service on top of it. Each fact keeps exactly one human-authored owner, existing pure-Rust validators in `sharbh` close their silent blind spots, and `SharbhDev/.github/org-parity-audit.yml` audits all eight repositories read-only via batched GraphQL.

### 1. System Topology and Single-Owner Data Flow

The eight repositories divide into two explicit archetypes so platform repositories never carry empty pillar stubs:

* **Pillar Archetype (`sharbh`, `shulni`, `prangri`, `mandrh`):** Owns domain crates, `brand/`, `design/`, `adr/`, `specs/`, standalone `*-xtask`, and static portal crate (`srx-site`, `sn-site`, `pn-site`, `mn-site`).
* **Platform and Org-Meta Archetype (`hub`, `catalog`, `gateway`, `.github`):** Owns distribution, routing, or org-wide governance files only. Carries zero new `xtask` crates and zero empty pillar directories.

```mermaid
flowchart LR
    subgraph Sharbh["SharbhDev/sharbh (Canonical Act-1 Root)"]
        Tokens["brand/tokens.toml + brand/themes/*.toml"]
        Arch["VERSION + Cargo.toml + arch.rs (L0-L4)"]
        Docgen["srx-docgen (tokens, scan, render, check, G13)"]
        Val["srx-xtask validate (--strict submodule parity)"]
        SrxSite["srx-site (fail-closed narrative) to sharbh.dev"]
        Tokens --> Docgen
        Arch --> Docgen
        Tokens --> Val
        Docgen --> SrxSite
    end

    subgraph Pillars["Standalone Act-2 Pillar Repos (Zero Cargo Edge to sharbh)"]
        Shulni["SharbhDev/shulni (sn-site to shulni.dev)"]
        Prangri["SharbhDev/prangri (pn-site to prangri.dev)"]
        Mandrh["SharbhDev/mandrh (mn-site to mandrh.dev)"]
    end

    subgraph Platform["Platform and Org-Meta Repos"]
        Hub["SharbhDev/hub (hub.sharbh.dev)"]
        Cat["SharbhDev/catalog (Apache-2.0 source)"]
        Gw["SharbhDev/gateway (srx-gateway)"]
        Org[".github/org-parity-audit.yml (Read-Only GraphQL)"]
    end

    Tokens -- "One-way theme TOML mirror (#181021 / #F6E5F0)" --> Mandrh
    Tokens -- "One-way theme TOML parity" --> Shulni
    Tokens -- "One-way theme TOML parity" --> Prangri
    Val -. "Initialized submodule checks" .-> Pillars
    Val -. "Zero-entitlement checks" .-> Platform
    Org -. "At most 2 GraphQL queries (read-only)" .-> Sharbh
    Org -. "At most 2 GraphQL queries (read-only)" .-> Pillars
    Org -. "At most 2 GraphQL queries (read-only)" .-> Platform
```

#### Single-Owner Field Partition

| Data Domain | Single Human-Authored Owner | Derived or Mirrored Consumers | Forbidden Duplicates |
| :--- | :--- | :--- | :--- |
| **Visual Tokens and Themes** (`11` families, `24` themes, `48` states) | `sharbh/brand/tokens.toml` + `sharbh/brand/themes/*.toml` | Byte-identical `<pillar>.toml` mirrors in `shulni`, `prangri`, `mandrh`; `brand/generated/tokens.rs`; `brand/DESIGN.md` frontmatter | `palette:` hexes in `mandrh/brand/narrative.yaml`; `shared_trinity_families` in `prangri/brand/tokens.toml`; hand-typed theme counts in `brand/DESIGN.md` |
| **Pillar Hardware Quantization** (`RGB565`, `C8`, SBC fonts) | `<pillar>/brand/tokens.toml` (`schema_version = 2`) | Local `*-site` and `*-xtask` verification | Restating theme hexes or re-listing Sharbh's `11` families |
| **Repo-Local Narrative and Zone-1 Copy** | `<pillar>/brand/narrative.yaml` (`schema_version: 1`, frozen `trinity:` key) | Site HTML, OG cards, `llms.txt` | Duplicate pillar blurbs inside one file; stale `44-state` or `v0.1.0` Desktop/Mobile promises |
| **Version and Crate Topology** (`0.0.1`, `L0–L4`, `18`-crate `v0.1.0`, `44` members, `17` excluded) | `sharbh/VERSION` + `sharbh/Cargo.toml` + `crates/srx-xtask/src/arch.rs` | `<!-- srx:sync -->` blocks inside `sharbh` live docs | Hardcoded `sharbh` crate counts or `0B–0J` checkpoints inside `shulni`, `prangri`, or `mandrh` |
| **Org Sovereignty and Parity Audit** | `SharbhDev/.github/org-parity-audit.yml` + `sharbh/crates/srx-xtask/src/validate.rs` | Nightly `parity-report.json` + `$GITHUB_STEP_SUMMARY` with copy-paste remediation commands | Write PATs in public workflows; new `xtask` crates in `hub`, `catalog`, `gateway`, or `.github` |

### 2. Core Architectural Subsystems

#### A. `sharbh` Codegen, Roadmap, and Validator Unification

1. **Token codegen and `G13` closure (`crates/srx-docgen/src/tokens.rs`, `lib.rs`):**
   * Replace hardcoded `[[u8; 2]; 22]` at `tokens.rs:5020` with `[[u8; 2]; THEME_COUNT]` so `STATIC_TABLE_BYTES` matches `THEMES: [[u8; 2]; THEME_COUNT]` (`24` themes, `48` states).
   * Interpolate `FAMILY_COUNT`, `THEME_COUNT`, and `THEME_COUNT * 2` into all generated doc comments in `brand/generated/tokens.rs` and frontmatter/prose sync blocks in `brand/DESIGN.md`.
   * Expand `audit_diff_washout` and `audit_accent_warn_collision` to audit all `24` themes rather than only `sharbh-dark` and `sharbh-light`.
   * Expose `sbc-check` (`G13` `audit_sbc_quantized_tokens`) inside `cargo xtask docs check` and CI so `RGB565` canvas collisions fail before merge.
2. **`ADR-0034` roadmap, renderer, and release-gate alignment (`srx-docgen`, `srx-xtask`):**
   * Update `design/roadmap.md` Section 3 (`## 3.`) to the `ADR-0034` `18`-crate `L0–L1` `v0.1.0` cut (`44` workspace members + `17` excluded crates, `34` ADRs, zero `.sh` script references), which feeds `crates/srx-docgen/src/scan.rs` (`parse_roadmap`) and `check_roadmap_partition_drift`.
   * Update `crates/srx-docgen/src/render.rs` to remove stale hardcoded `9 CLI / 16 desktop` counts and `"Sharbh Trika"` / `"Prangri and Shulni"` pitch summaries; add `mn-cli` to `crates/srx-docgen/src/refcheck.rs` (`TRIKA_BINARIES` expanded to the four-pillar binary list).
   * Update `crates/srx-xtask/src/release.rs` (`USABLE_ADE_CORE_CRATES` and `USABLE_ADE_GA_EXTRA_CRATES`) so `0.1.0` readiness matches `ADR-0034` (`18` `L0–L1` crates) rather than demanding `L2–L4` crates.
   * Widen `STALE_TARGETS` in `crates/srx-docgen/src/check.rs` from `4` files to all live Markdown in `design/`, `specs/`, `brand/`, `README.md`, and `AGENTS.md` (explicitly exempting immutable historical ADR bodies), and add a bidirectional `Amends:` / `Amended by:` ADR header check.
3. **Fail-closed narrative ingestion (`crates/srx-site/src/ingest.rs`):**
   * Remove silent `if let Ok(...)` error swallowing in `load_trinity_messaging` and `lib.rs` / `routes.rs`. A malformed `brand/narrative.yaml` must return a hard error during `srx-site build` and `srx-site verify` rather than silently falling back to `maturity = "pre_ga"`.
4. **Submodule parity closure (`crates/srx-xtask/src/validate.rs`, `crates/srx-brand/src/lib.rs`):**
   * Add `check_vyuha_theme_parity` in `validate.rs` comparing `brand/themes/{shulni,prangri,mandrh}.toml` byte-for-byte against each initialized submodule's `brand/themes/<pillar>.toml`.
   * Replace silent `continue` skips on empty submodule directories with explicit `NOTE: Skipped_UninitializedSubmodule(<name>)` output in default mode, and add `--strict` (or `--require-submodules`) that fails closed if any of the `6` submodules is uninitialized, missing an expected mirrored file, or pinned to an unpushed commit.
   * Complete `Mandrh` coverage in `check_clippy_profiles`, `check_shop_catalog` (`gated_m4` + `mn`/`mnx` prefix guard), `dispatch.rs` (`TOOL_CRATES` including `srx-brand`), and `crates/srx-brand/src/lib.rs` (`PillarKind::Mandrh`).

#### B. Canonical `mandrh` Palette Propagation (`#181021` / `#F6E5F0`)

`crates/srx-docgen/src/tokens.rs` proves mathematically that only `sharbh/brand/themes/mandrh.toml` passes both sRGB8 and `G13` `RGB565` pairwise OKLab canvas separation (`>= 0.020`):

| Candidate Source | `mandrh-dark` Canvas | `mandrh-light` Canvas | `G13` `RGB565` Result | Action |
| :--- | :---: | :---: | :--- | :--- |
| `sharbh/brand/themes/mandrh.toml` | `#181021` | `#F6E5F0` | **PASS** (`delta_e_ok = 0.0341` vs `#180C10`) | **Canonical SSOT** |
| `mandrh/brand/themes/mandrh.toml` | `#18101E` | `#FAF0F5` | **FAIL** (dark `0.0182`; light `0.0000` collision with `#FFF3F7`) | Overwrite from `sharbh` |
| `mandrh/brand/DESIGN.md` + `tokens.toml` + `narrative.yaml` | `#12141E` | `#FDF7FA` | **FAIL** (dark `0.018` vs `loha-dark`; light collides with `sharbh-light`) | Update docs/tokens; strip `palette:` from `narrative.yaml` |

#### C. Frozen `trinity:` Wire Key, Naming Contract, and Zone-1/Zone-2 Airlock

* **Frozen internal YAML key:** All four pillar repositories retain `brand/narrative.yaml` at `schema_version: 1` using the `trinity:` top-level key (`mandrh/brand/narrative.yaml` reverts `vyuha:` to `trinity:` per `mandrh/adr/0005-vyuha-governance.md` and removes duplicate `palette:`). Zero changes to hand-rolled parser schemas across `srx-docgen`, `sn-site`, `pn-site`, and `mn-site`.
* **Human-facing naming contract:** All public surfaces use `SharbhDev` (GitHub org), `Vyuha Labs` (publisher brand in Zone-1 social/LinkedIn bios via formal amendment to `ADR-0033` Decision #4 and `mandrh/adr/0005`), and `Sharbh Vyuha` (Zone-2 four-pillar suite name). Retire `Trika` and `Trinity` from active prose and replace `44-state` with `48-state` across all four `narrative.yaml` files.
* **Three-Bucket Reality Separation:** Every README, narrative, and site homepage separates `Shipped Today` (`VERSION = 0.0.1`, derived from live Cargo/CI), `Next Release Target` (`v0.1.0`, `18` `L0–L1` crates for `sharbh`), and `Planned / Deferred` (`L2–L4` / Act-2). Progress leads with two axes (`Layer L0–L4` + `SemVer`); legacy checkpoint/gate alphabets (`0A–0J`, `G0–G17`, `MN-0..MN-3`) move out of top-level front doors into internal specs.

#### D. Immutable-Body ADR Amendments and Sibling Intra-Repo Hygiene

* **ADR amendment protocol:** Never rewrite accepted historical ADR bodies. Add reciprocal `Amends:` / `Amended by:` headers plus a 2-line `Amendment Notice:` directly below the metadata block:
  * `sharbh/adr/0034-rings.md` amends `adr/0033-mandrh.md` (`38` to `18` `v0.1.0` crate count); `adr/0033-mandrh.md` records `Amended by: ADR-0034` plus the Zone-1 `"Vyuha Labs"` publisher clarification.
  * Sibling amendment ADRs (`shulni/adr/0008-vyuha-alignment.md`, `prangri/adr/0008-vyuha-alignment.md`, `mandrh/adr/0006-vyuha-alignment.md`) amend each repo's `adr/0005` for 4-pillar Vyuha, `11`/`24`/`48` themes, and `"Vyuha Labs"` bios with reciprocal headers on `adr/0005`.
* **Delete duplicated `sharbh` internals from siblings:** Remove hardcoded references to the superseded `38`-crate roadmap partition (`prangri/design/renderer.md`), `22` themes / `44` states (`prangri/specs/sbc.md`, `brand/DESIGN.md`), and `0B–0J` checkpoints (`mandrh/design/roadmap.md`), replacing them with one-sentence plain-English rules plus HTTPS links to `SharbhDev/sharbh`.
* **Sibling code/doc hygiene:** Align `prangri/Cargo.toml` (`rust_2018_idioms = "deny"`) and `prangri/brand/tokens.toml` (remove retired `"nalanda"`, align `schema_version = 2`); rename `shulni/design/roadmap.md`'s `"v0.2.0 done"` labels so internal milestone completions never contradict `VERSION = 0.0.1`; normalize `.gitmodules` formatting across all six submodules in `sharbh`.

#### E. Platform Hygiene (`hub`, `gateway`, `catalog`) and Read-Only GraphQL Org Audit (`.github`)

* **`hub` and `gateway` hygiene (no live `v5` to `v6` Mandrh cutover):**
  * Replace the inline `python3` key-unpacker in `hub/.github/workflows/pages.yml` with a pure-Rust `srx-hub` subcommand (closing the pure-Rust `.github/` policy violation).
  * Update `hub/.github/workflows/pages.yml` smoke test from `"Sharbh Trinity"` to dual-match `Sharbh (Trinity|Vyuha)` so future Vyuha `llms.txt` updates never break live smoke checks during CDN propagation.
  * Keep live `mandrh` catalog tap and TUF `snapshot_version` bump (`v5` to `v6`) deferred until `MN-1` (protecting against irreversible TUF rollback ratchets and unprovisioned `mandrh-{hub,market,app}` Cloudflare Pages projects). Document `themes/nalanda` `yanked`-only policy in `catalog`.
* **GitHub metadata and `.github` org profile:**
  * Update live GitHub repository descriptions via human-run `gh repo edit`: `hub` and `gateway` (`MIT` to `Apache-2.0`), `prangri` (remove banned term `unspoofable` and sync to `prangri/brand/narrative.yaml`).
  * Rewrite `SharbhDev/.github/profile/README.md` to 4-pillar `Sharbh Vyuha` (adding `Mandrh`, removing `Dakshinacara`/`Vamacara`, correcting Prangri's description to Shulni `.sn`).
* **Read-only batched GraphQL `org-parity-audit.yml`:**
  * Retain `permissions: contents: read` with `GITHUB_TOKEN` only (zero write PATs).
  * Replace per-file REST fan-out with at most `2` batched GraphQL queries fetching all eight repositories' `licenseInfo`, `description`, `homepageUrl`, and `object(expression: "main:<path>") { oid }` for the `10` sovereignty files plus `brand/themes/{shulni,prangri,mandrh}.toml`.
  * Evaluate all eight repositories without short-circuiting, retry transient `429`/`5xx` with bounded backoff, classify `PASS | WARN_N_MINUS_1 | DRIFT | INFRA_ERR` separately, enforce a `7`-day `N/N-1` warning window on non-security theme sync lag (immediate `DRIFT` on license/security/description violations), and emit `parity-report.json` + `$GITHUB_STEP_SUMMARY` with exact expected vs. actual values and copy-paste local fix commands.

### 3. Five-Wave Zero-Deadlock Rollout Sequence

Updating `sharbh` submodule pointers before sibling commits land on `origin/main` creates circular parity deadlocks. Rollout runs in six strictly ordered waves (Wave 0 through Wave 5) using dedicated `~/Knowledge/worktrees/<repo>-vyuha` checkouts and SSH-signed DCO commits:

```mermaid
flowchart TD
    W0["Wave 0: Local Hygiene (Prune Clean Worktrees, Verify SSH/DCO Across 8 Clones)"]
    W1["Wave 1: sharbh Code, Tokens, Docs, Validate, srx-site (No Gitlink Bump)"]
    W2["Wave 2: shulni, prangri, mandrh in Parallel Worktrees (Standalone Verify + Push)"]
    W3["Wave 3: gateway, hub, catalog Hygiene (Pure-Rust Key Unpack, No v5 to v6 Tap)"]
    W4["Wave 4: sharbh Submodule Convergence (Init All 6 + validate --strict + Push)"]
    W5["Wave 5: GitHub Repo Metadata + .github Profile and Read-Only GraphQL Audit"]

    W0 --> W1
    W1 --> W2
    W1 --> W3
    W2 --> W4
    W3 --> W4
    W4 --> W5
```

Every wave before Wave 4 is independently revertible via standard `git revert` with zero broken CI windows on any repository.

## Alternatives Considered

### Alternative A: Canonical `vyuha-manifest.yaml` Lockfile Mirrored Across Seven Sibling Repositories

* **Pros:** Provides one self-contained org-wide YAML contract inside every cloned sibling repository and allows offline cross-repo digest assertions without a local `sharbh` checkout.
* **Cons:** Creates a fifth overlapping truth file alongside `Cargo.toml`, `brand/tokens.toml`, `brand/narrative.yaml`, and `brand/manifest.yaml`. Causes circular submodule and CI deadlocks whenever `sharbh` updates the manifest while mounting six submodules, and requires maintaining hand-rolled zero-dependency manifest parsers across four `*-xtask` crates.
* **Reason for Rejection:** Rejected by author: sibling repositories drifted primarily because they hardcoded volatile `sharbh` counts (`38` crates, `0B–0J`) rather than lacking a distributed manifest. Deleting duplicated `sharbh` internals from siblings, extending existing `crates/srx-xtask/src/validate.rs` for theme TOMLs with `--strict`, and running read-only batched GraphQL in `SharbhDev/.github/org-parity-audit.yml` solves drift with minimal machinery.

### Alternative B: Unified `brand/narrative.yaml` v2 Schema (`vyuha:` Key) with Expand-Migrate-Contract Dual-Read

* **Pros:** Aligns internal YAML top-level keys (`vyuha:`) with the external four-pillar `Sharbh Vyuha` taxonomy and merges four slightly divergent v1 schemas into one uniform structure.
* **Cons:** Requires modifying four independent zero-dependency YAML parsers (`srx-docgen/src/narrative.rs`, `srx-site/src/ingest.rs`, `sn-site` / `sn-xtask`, and `pn-site` / `mn-site`), adds a dual-read migration wave and contract cleanup wave, and contradicts `mandrh/adr/0005-vyuha-governance.md`, which explicitly keeps internal `trinity` YAML keys frozen.
* **Reason for Rejection:** Rejected by author: rewriting four hand-rolled parsers solely to rename an internal wire key introduces avoidable churn at `VERSION = 0.0.1`. Freezing `trinity:` as the internal v1 wire key across all four pillar repositories while presenting `Sharbh Vyuha` strictly in human-facing copy achieves clean UX with zero parser sprawl.

### Alternative C: Bundling Live `hub` / `catalog` `mandrh` Tap and TUF `v5` to `v6` Cutover into This Wave

* **Pros:** Brings `hub.sharbh.dev` and `SharbhDev/catalog` to four-brand visual parity immediately alongside `sharbh.dev`, `shulni.dev`, `prangri.dev`, and `mandrh.dev`.
* **Cons:** `mandrh` currently has `packaged_release: false` and `prebuilt_uki: false` at `0.0.1`, so the tap would carry speculative placeholder entries. TUF `TufClientState` enforces monotonic `snapshot_version` (`v5` to `v6` cannot be rolled back via `git revert`; recovery requires rolling forward to `v7`). Moreover, `hub/.github/workflows/pages.yml` deploys sequentially under `set -eu` and aborts mid-flight if `mandrh-{hub,market,app}` Cloudflare Pages projects and DNS are not yet provisioned.
* **Reason for Rejection:** Rejected by author: irreversible TUF ratchets and unprovisioned Cloudflare Pages projects create unacceptable blast radius for an empty Act-2 tap. Defer live `mandrh` catalog publishing and `v5` to `v6` until `MN-1`, fixing only `Apache-2.0` metadata, pure-Rust key unpacking, and `Sharbh (Trinity|Vyuha)` smoke regex now.

### Alternative D: Auto-Mutating GitHub API Reconciler Inside Public `SharbhDev/.github/org-parity-audit.yml`

* **Pros:** Automatically updates drifted GitHub repository descriptions and opens cross-repo sync pull requests whenever `sharbh` `main` updates.
* **Cons:** Requires storing an organization-wide write Personal Access Token (PAT) or write-scoped GitHub App key inside a public workflow repository, expanding supply-chain blast radius. Automated commits also bypass human SSH-signed `commit.gpgsign = true` and DCO `Signed-off-by:` verification.
* **Reason for Rejection:** Rejected by author: keeping `org-parity-audit.yml` strictly read-only (`permissions: contents: read`, default `GITHUB_TOKEN`) and executing mutations via human-run local `cargo xtask` and `gh repo edit` preserves SSH signing, DCO compliance, and zero-trust CI hygiene.

### Alternative E: Propagating `mandrh`'s `#18101E` / `#FAF0F5` or `#12141E` / `#FDF7FA` Palette into `sharbh`

* **Pros:** Matches the hex values currently documented in `mandrh/brand/DESIGN.md` and `mandrh/brand/themes/mandrh.toml` without editing `mandrh`'s brand prose.
* **Cons:** Mathematical verification against `crates/srx-docgen/src/tokens.rs` proves both candidates fail `G13` `RGB565` canvas separation (`delta_e_ok >= 0.020`): `#12141E` collides with `loha-dark` (`0.018`), `#18101E` quantizes to `#181018` (`0.0182` vs `sharbh-dark`), and `#FAF0F5` quantizes to `#FFF3F7` (an exact `0.0000` collision with `sharbh-light`).
* **Reason for Rejection:** Rejected by technical proof: `sharbh/brand/themes/mandrh.toml` (`#181021` / `#F6E5F0`) is the only verified palette that passes sRGB8, `G13` `RGB565`, WCAG, APCA-W3, and CVD audits. Propagation must run strictly one-way from `sharbh` to `mandrh`.

### Alternative F: Restricting `"Vyuha Labs"` Strictly to Zone-2 and Removing It from Zone-1 Bios

* **Pros:** Preserves the original literal wording of `ADR-0033` Decision #4 without requiring an amendment header.
* **Cons:** Conflicts with the already-live LinkedIn Company Page (`/company/vyuhalabs`) and `brand/VOICE.md` copy across all four pillar repositories.
* **Reason for Rejection:** Rejected by author: `"Vyuha Labs"` serves as the public publisher brand in Zone-1 social bios while technical surfaces keep plain English. Amending `ADR-0033` Decision #4 and `mandrh/adr/0005` cleanly via immutable-body amendment notices resolves the conflict without reverting live social branding.

--------------------------------------------------------------------------------

## Non-Functional Requirements

* **Security and Supply-Chain Integrity:**
  * Zero write PATs or cross-repo secrets inside `SharbhDev/.github/org-parity-audit.yml` (`permissions: contents: read` with `GITHUB_TOKEN` only).
  * Every Git commit across all eight repositories remains human-triggered, SSH-signed (`commit.gpgsign = true`, `gpg.format = ssh`), and DCO 1.1 certified (`Signed-off-by:`), created in dedicated `~/Knowledge/worktrees/<repo>-vyuha` worktrees.
  * Replace inline `python3` in `hub/.github/workflows/pages.yml` with pure-Rust `srx-hub` key unpacking so zero dynamic script runners remain in `.github/` workflows.
  * Fail closed on narrative parse errors in `srx-site/src/ingest.rs` and on uninitialized/unpushed submodules under `cargo xtask validate --strict`.
* **Performance, CI Quota, and Standalone Offline Reliability:**
  * `SharbhDev/.github/org-parity-audit.yml` executes in at most `2` batched GraphQL queries (down from ~140 per-file REST calls), zero cold Rust builds in `.github`, and bounded retry backoff on HTTP `429` / `5xx`.
  * Each sibling pillar (`shulni`, `prangri`, `mandrh`) builds, tests, and verifies its static portal 100% offline with zero network calls and zero Cargo dependency on `sharbh`.
  * `G13` (`sbc-check`) and `tokens.rs` audits keep zero-relocation `.rodata` static tables accurate (`24` themes, `48` states, exact `STATIC_TABLE_BYTES`).
* **Rollout Safety and Rollback:**
  * Waves 0 through 3 touch independent repositories with zero submodule gitlink updates in `sharbh`, so any commit reverts cleanly via `git revert`.
  * Wave 4 bumps `sharbh` submodule pointers only after Waves 1–3 pass CI on `origin/main`; reverting Wave 4 restores prior gitlinks cleanly.
  * Deferring `hub`/`catalog` TUF `v5` to `v6` guarantees zero irreversible snapshot-version transitions during this consolidation wave.

--------------------------------------------------------------------------------

### Additional Resources

* [ADR-0033: Mandrh Agentic OS Substrate and Sharbh Vyuha Boundary](../adr/0033-mandrh.md)
* [ADR-0034: Five-Layer Monotonic Architecture and Lean v0.1.0 Reslice](../adr/0034-rings.md)
* [Workspace Rules (`AGENTS.md`)](../AGENTS.md)
* [Shulni ADR-0005](https://github.com/SharbhDev/shulni/blob/main/adr/0005-trinity-authority.md) | [Prangri ADR-0005](https://github.com/SharbhDev/prangri/blob/main/adr/0005-namespace-and-governance.md) | [Mandrh ADR-0005](https://github.com/SharbhDev/mandrh/blob/main/adr/0005-vyuha-governance.md)

### Future Improvements

* **Post-`MN-1` Live Mandrh Hub/Catalog Cutover:** Once `mandrh` ships a verified `MN-1` artifact and `mandrh-{hub,market,app}` Cloudflare Pages projects plus signing keys are provisioned, execute the two-phase `catalog` (`themes/mandrh.toml`, `themes/loha.toml`, `mandrh.json`, `themes/nalanda` marked `yanked`) and `hub` (`v5` to `v6`, with documented `v7` roll-forward runbook) cutover.
* **Legacy `shulini` Path Sunset (`v0.2.0`):** Track external referrals to `adr/0009-shulini.md` and `design/shulini.md` and retire redirect pointers once external links migrate.
* **Automated `srx-docgen` STE-100 Prose Linting:** Extend `srx-docgen/src/check.rs` beyond banned terms to check descriptive/procedural sentence lengths and active voice across `design/*.md` and `specs/*.md`.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

All changes execute across six ordered waves (Wave 0 through Wave 5). Every repository edit runs inside a dedicated worktree (`~/Knowledge/worktrees/<repo>-vyuha`), never inside nested `sharbh/<submodule>` directories, with SSH-signed commits (`commit.gpgsign = true`) and DCO `Signed-off-by:` trailers.

### Unified Target Files to Create or Modify

#### Wave 0: Local Worktree Hygiene and Signing Pre-Flight (All 8 Clones)

1. **Workspace Git Worktrees (`sharbh`, `shulni`, `prangri`, `mandrh`, `gateway`, `hub`, `catalog`, `.github`) (`Verify / Prune`)**
   * **Type / Scope:** Local Git operational hygiene.
   * **Proposed Changes:** Run `git worktree list --porcelain` across all clones, confirm zero unpushed commits exist on prunable branches, run `git worktree prune`, verify `git config user.name` (`Sarvex ☠ Jatasra`), `user.email` (`sarvex.jatasra@gmail.com`), `commit.gpgsign = true`, and `gpg.format = ssh`, and create clean Wave worktrees under `~/Knowledge/worktrees/<repo>-vyuha`.

#### Wave 1: `SharbhDev/sharbh` — Code, Validators, Brand, ADRs, Docs, and `srx-site` (No Submodule Gitlink Bump)

2. **`crates/srx-docgen/src/tokens.rs` (`Modify`)**
   * **Type / Scope:** Pure-Rust token codegen and contrast/quantization auditor.
   * **Proposed Changes:** Replace hardcoded `[[u8; 2]; 22]` at `STATIC_TABLE_BYTES` emission with `[[u8; 2]; THEME_COUNT]`. Interpolate `FAMILY_COUNT` (`11`), `THEME_COUNT` (`24`), and `THEME_COUNT * 2` (`48`) into all generated Rust doc comments and Markdown sync blocks. Expand `audit_diff_washout` and `audit_accent_warn_collision` from `[sharbh-dark, sharbh-light]` to all `24` built-in themes.
3. **`crates/srx-docgen/src/lib.rs`, `crates/srx-docgen/src/main.rs`, and `crates/srx-xtask/src/main.rs` (`Modify`)**
   * **Type / Scope:** Documentation check pipeline and `xtask` CLI surface.
   * **Proposed Changes:** Invoke `audit_sbc_quantized_tokens` (`G13` `RGB565` check) inside `check_all` (`docs check`) and document `sbc-check` in `cargo xtask docs` help output so `G13` failures block CI automatically.
4. **`crates/srx-docgen/src/scan.rs` and `crates/srx-docgen/src/render.rs` (`Modify`)**
   * **Type / Scope:** Roadmap scanner and `<!-- srx:sync -->` Markdown renderer.
   * **Proposed Changes:** Align `parse_roadmap` and `render.rs` blocks (`readme_status`, `readme_roadmap_summary`, `readme_pitch`, `pitch_readme_media`) to `ADR-0034` (`18` `L0–L1` crates in `v0.1.0`, `44` workspace members, `17` excluded crates), removing hardcoded `9 CLI / 16 desktop` counts and `"Sharbh Trika"` / `"Prangri and Shulni"` pitch labels.
5. **`crates/srx-docgen/src/check.rs` and `crates/srx-docgen/src/refcheck.rs` (`Modify`)**
   * **Type / Scope:** Documentation drift and reference validator.
   * **Proposed Changes:** Widen `STALE_TARGETS` from `4` files to all live Markdown under `design/`, `specs/`, `brand/`, `README.md`, and `AGENTS.md` (explicitly skipping immutable historical ADR bodies). Add a bidirectional `Amends:` / `Amended by:` header validator across `adr/*.md`. Add `mn-cli` to the pillar binary catalog in `refcheck.rs`.
6. **`crates/srx-xtask/src/release.rs` (`Modify`)**
   * **Type / Scope:** Release readiness gate (`0.1.0-alpha.1` / `0.1.0`).
   * **Proposed Changes:** Update `USABLE_ADE_CORE_CRATES` and `USABLE_ADE_GA_EXTRA_CRATES` to enforce the `ADR-0034` `18`-crate `L0–L1` (`CUJ 1`) boundary instead of requiring deferred `L2–L4` crates (`srx-ui`, `srx-collab`, `srx-remote`, `srx-wasm`, `srx-web`, `srx-voice`).
7. **`crates/srx-xtask/src/validate.rs` and `crates/srx-xtask/src/dispatch.rs` (`Modify`)**
   * **Type / Scope:** Workspace and cross-submodule validator plus tool crate registry.
   * **Proposed Changes:** Add `check_vyuha_theme_parity` verifying byte-identical `brand/themes/{shulni,prangri,mandrh}.toml` against initialized submodules. Replace silent skips on empty submodule directories with explicit `NOTE: Skipped_UninitializedSubmodule(<name>)` notices in default mode, and add `--strict` (`--require-submodules`) that fails closed on uninitialized submodules, missing mirrored files, or unpushed gitlink commits. Add `mandrh` to `check_clippy_profiles` and `check_shop_catalog` (`gated_m4` + `mn`/`mnx` prefix guards). Add `srx-brand` to `TOOL_CRATES` in `dispatch.rs`.
8. **`crates/srx-brand/src/lib.rs` (`Modify`)**
   * **Type / Scope:** First-party brand asset library.
   * **Proposed Changes:** Add `PillarKind::Mandrh` alongside `Sharbh`, `Prangri`, and `Shulni` with unit test coverage.
9. **`crates/srx-site/src/ingest.rs`, `crates/srx-site/src/lib.rs`, and `crates/srx-site/src/routes.rs` (`Modify`)**
   * **Type / Scope:** `sharbh.dev` static portal builder.
   * **Proposed Changes:** Remove silent `if let Ok(...)` swallowing around `parse_narrative_yaml` so malformed `brand/narrative.yaml` fails `srx-site build` and `srx-site verify` instead of silently forcing `maturity = "pre_ga"`. Verify `48`-state theme studio and four-pillar Vyuha links.
10. **`crates/srx-drive/src/protocol.rs` (`Modify`)**
    * **Type / Scope:** Headless visual driver protocol doc comments.
    * **Proposed Changes:** Update stale `22` Trinity theme doc comments to `24` built-in themes (`48` base + CVD states).
11. **`brand/generated/tokens.rs`, `brand/DESIGN.md`, `brand/ICONOGRAPHY.md`, and `brand/narrative.yaml` (`Modify`)**
    * **Type / Scope:** Canonical brand source, generated `.rodata` tables, and `sharbh` v1 narrative.
    * **Proposed Changes:** Regenerate `brand/generated/tokens.rs` via `cargo xtask docs sync` (`THEME_COUNT = 24`, fixed `STATIC_TABLE_BYTES`). Update `brand/DESIGN.md` prose to match frontmatter (`11` families, `24` themes, `48` states, 4 pillars) and remove legacy 3-pillar Trinity/banned-term body text. Update `brand/ICONOGRAPHY.md` to include `Mandrh` alongside `Sharbh`, `Shulni`, and `Prangri`. Update `brand/narrative.yaml` (`schema_version: 1`, frozen `trinity:` key) to replace `44-state` with `48-state`, align `next_milestone_summary` and `proof_pillars` with `ADR-0034` (`18`-crate `L0–L1` `v0.1.0`, removing `v0.1.0` Desktop/Mobile/`srx-oracle` claims), and add stale-claim guards (`"38 crates"`, `"44-state"`, `"22 themes"`, `"10 families"`, `"4-repo HTTPS allowlist"`).
12. **`adr/0033-mandrh.md`, `adr/0034-rings.md`, and `adr/README.md` (`Modify`)**
    * **Type / Scope:** Architecture Decision Records (immutable historical bodies).
    * **Proposed Changes:** Add `adr/0033-mandrh.md` to `Amends:` in `adr/0034-rings.md`. Add `Amended by: ADR-0034` plus a 2-line Amendment Notice (covering `38` to `18` `v0.1.0` crates and `"Vyuha Labs"` Zone-1 publisher bios) to `adr/0033-mandrh.md` header without altering historical decision prose. Remove redundant stale hand-maintained summary tables below `<!-- srx:sync -->` in `adr/README.md`.
13. **`design/roadmap.md`, `design/architecture.md`, `design/sharbh.md`, `design/gtm.md`, `design/morph.md`, `design/pillars.md`, `design/portal.md`, `specs/surfaces.md`, `README.md`, and `AGENTS.md` (`Modify`)**
    * **Type / Scope:** Living design docs, normative surface spec, README, and workspace rules.
    * **Proposed Changes:** Align `design/roadmap.md` Section 3 and prose to `ADR-0034` (`18` `L0–L1` crates in `v0.1.0`, `44` workspace + `17` excluded, `34` ADRs, remove forbidden `scripts/mobile.sh` / `scripts/relay.sh`). Remove contradictory banned `30`-crate partition, `38`-crate, and `25`-crate claims from `design/architecture.md`. Refresh `design/sharbh.md`, `design/gtm.md`, `design/morph.md`, `design/pillars.md`, `design/portal.md`, `specs/surfaces.md`, `README.md`, and `AGENTS.md` to `11`/`24`/`48` themes, `ADR-0034` `18`-crate `v0.1.0`, Three-Bucket Reality, and the 1-page Naming Contract. Keep `adr/0009-shulini.md` and `design/shulini.md` intact as external redirect stubs.
14. **`.gitmodules` (`Modify`)**
    * **Type / Scope:** Submodule manifest formatting.
    * **Proposed Changes:** Normalize 2-space indentation and `update = merge` across all six submodule entries (`shulni`, `prangri`, `gateway`, `hub`, `catalog`, `mandrh`).
15. **`crates/srx-docgen/tests/brand_tokens.rs`, `crates/srx-xtask` unit tests, and `crates/srx-site` unit tests (`Modify`)**
    * **Type / Scope:** Automated regression tests.
    * **Proposed Changes:** Assert exact `STATIC_TABLE_BYTES` for `24` themes, verify `G13` passes `#181021`/`#F6E5F0` and rejects `#18101E`/`#FAF0F5`, test fail-closed `srx-site` narrative parsing, test bidirectional ADR amendment link enforcement, and test `validate --strict` failure on uninitialized submodules.

#### Wave 2: `SharbhDev/shulni`, `SharbhDev/prangri`, and `SharbhDev/mandrh` (Parallel Dedicated Worktrees)

16. **`shulni/adr/0008-vyuha-alignment.md` (`Create`), `shulni/adr/0005-trinity-authority.md` (`Modify`), and `shulni/adr/README.md` (`Modify`)**
    * **Type / Scope:** Shulni ADR amendment and index.
    * **Proposed Changes:** Record 4-pillar `Sharbh Vyuha`, `11`/`24`/`48` theme parity, `"Vyuha Labs"` bios, and frozen internal `trinity:` YAML key; add reciprocal `Amended by: ADR-0008` header notice to `adr/0005-trinity-authority.md` without rewriting historical body.
17. **`shulni/brand/narrative.yaml`, `shulni/brand/DESIGN.md`, `shulni/brand/ICONOGRAPHY.md`, and `shulni/brand/tokens.toml` (`Modify`)**
    * **Type / Scope:** Shulni brand contract and narrative.
    * **Proposed Changes:** Update `brand/narrative.yaml` (`44-state` to `48-state`, keep `schema_version: 1` and frozen `trinity:` key), align `brand/DESIGN.md` and `brand/tokens.toml` to `schema_version = 2` (removing `wing = "right-dakshinacara"`), and confine mythology notes strictly to Zone-2 in `brand/ICONOGRAPHY.md`.
18. **`shulni/design/roadmap.md`, `shulni/design/shulni.md`, `shulni/README.md`, `shulni/AGENTS.md`, and `shulni/crates/sn-site` (`Modify / Verify`)**
    * **Type / Scope:** Shulni living docs and `shulni.dev` portal.
    * **Proposed Changes:** Enforce Three-Bucket Reality (`Shipped Today` at `0.0.1` vs. `Target` vs. `Deferred`), replace `"v0.2.0 done"` labels under `VERSION = 0.0.1` with unambiguous internal milestone tags, delete any volatile `sharbh` crate/checkpoint counts, and verify `sn-site` builds cleanly with updated `48`-state Vyuha copy.
19. **`prangri/Cargo.toml` (`Modify`)**
    * **Type / Scope:** Prangri workspace lint parity.
    * **Proposed Changes:** Promote `rust_2018_idioms` from `"warn"` to `"deny"` matching `shulni` and `mandrh` (fixing any resulting compiler warnings).
20. **`prangri/adr/0008-vyuha-alignment.md` (`Create`), `prangri/adr/0005-namespace-and-governance.md` (`Modify`), and `prangri/adr/README.md` (`Modify`)**
    * **Type / Scope:** Prangri ADR amendment and index.
    * **Proposed Changes:** Amend `adr/0005` for 4-pillar `Sharbh Vyuha`, `11`/`24`/`48` theme family split (`10` other families in `sharbh`), `"Vyuha Labs"` bios, and existence of `pn-xtask`; add reciprocal `Amended by: ADR-0008` header notice.
21. **`prangri/brand/tokens.toml`, `prangri/brand/narrative.yaml`, `prangri/brand/DESIGN.md`, and `prangri/brand/ICONOGRAPHY.md` (`Modify`)**
    * **Type / Scope:** Prangri brand tokens and narrative.
    * **Proposed Changes:** Remove retired `"nalanda"` and duplicated `shared_trinity_families` list from `brand/tokens.toml`, update `brand/narrative.yaml` (`44-state` to `48-state`, keep `schema_version: 1` and frozen `trinity:` key), and update `brand/DESIGN.md` / `ICONOGRAPHY.md` from `22` themes / `44` states / 3-pillar Trinity to `24` themes / `48` states / 4-pillar Vyuha.
22. **`prangri/design/prangri.md`, `prangri/design/renderer.md`, `prangri/design/sbc.md`, `prangri/design/portal.md`, `prangri/design/roadmap.md`, `prangri/specs/sbc.md`, `prangri/README.md`, `prangri/AGENTS.md`, and `prangri/crates/pn-site` (`Modify / Verify`)**
    * **Type / Scope:** Prangri living docs, SBC spec, and `prangri.dev` portal.
    * **Proposed Changes:** Delete hardcoded `sharbh` crate partitions (the superseded `38`-crate roadmap partition) and `22`-theme/`44`-state prose, replacing them with plain-English links to `SharbhDev/sharbh` (`ADR-0034`) and `24`-theme/`48`-state `G13` counts; verify `pn-site` builds cleanly offline.
23. **`mandrh/brand/themes/mandrh.toml`, `mandrh/brand/tokens.toml`, `mandrh/brand/DESIGN.md`, and `mandrh/brand/narrative.yaml` (`Modify`)**
    * **Type / Scope:** Mandrh canonical `G13`-verified palette and frozen v1 narrative.
    * **Proposed Changes:** Overwrite `mandrh/brand/themes/mandrh.toml` byte-identically from `sharbh/brand/themes/mandrh.toml` (`#181021` dark, `#F6E5F0` light, plus coupled chrome/ANSI/syntax tokens). Update `mandrh/brand/tokens.toml` (`schema_version = 2`) and `mandrh/brand/DESIGN.md` to `#181021` / `#F6E5F0`. Revert `mandrh/brand/narrative.yaml` top-level `vyuha:` to frozen `trinity:` key (per `mandrh/adr/0005`), strip duplicate `palette:` block, and update `44-state` to `48-state`.
24. **`mandrh/adr/0006-vyuha-alignment.md` (`Create`), `mandrh/adr/0005-vyuha-governance.md` (`Modify`), and `mandrh/adr/README.md` (`Modify`)**
    * **Type / Scope:** Mandrh ADR amendment and standardized 4-column index.
    * **Proposed Changes:** Document `ADR-0034` (`18`-crate `L0–L1` `v0.1.0`), `#181021`/`#F6E5F0` `G13` hex lock, and `"Vyuha Labs"` Zone-1 bios; add reciprocal `Amended by: ADR-0006` header to `adr/0005-vyuha-governance.md`; standardize `mandrh/adr/README.md` to the 4-column `ID | Title | Status | Scope` table.
25. **`mandrh/design/mandrh.md`, `mandrh/design/roadmap.md`, `mandrh/README.md`, `mandrh/AGENTS.md`, and `mandrh/crates/mn-site` (`Modify / Verify`)**
    * **Type / Scope:** Mandrh living docs and `mandrh.dev` portal.
    * **Proposed Changes:** Update hex references (`#12141E` / `#FDF7FA` to `#181021` / `#F6E5F0`), replace `Sharbh` `0B–0J` checkpoint references in `design/roadmap.md` with plain-English `ADR-0034` links, ensure `mn-site` reads `trinity:` key and renders `#181021` / `#F6E5F0` accurately, and verify standalone build/site checks.

#### Wave 3: `SharbhDev/gateway`, `SharbhDev/hub`, and `SharbhDev/catalog` (Hygiene Only — No Live `v5` to `v6` Tap)

26. **`gateway/README.md` (`Modify`)**
    * **Type / Scope:** Platform gateway documentation.
    * **Proposed Changes:** Align 4-pillar `Sharbh Vyuha` links and post-`v0.1.0` (`ADR-0034`) hosted-gate wording while confirming sole `Apache-2.0` licensing.
27. **`hub/src/main.rs`, `hub/.github/workflows/pages.yml`, and `hub/README.md` (`Modify`)**
    * **Type / Scope:** Hub pure-Rust CI compliance and resilient smoke test.
    * **Proposed Changes:** Add a pure-Rust key-unpacking subcommand to `srx-hub` (`src/main.rs`) and replace the inline `python3` snippet in `pages.yml` with it. Update the live `llms.txt` smoke regex in `pages.yml` from `"Sharbh Trinity"` to `Sharbh (Trinity|Vyuha)`. Confirm `Apache-2.0` and four-pillar cross-links in `README.md`. Do NOT enable live `mandrh` Cloudflare Pages deployment in this wave.
28. **`catalog/README.md` (`Modify`)**
    * **Type / Scope:** Catalog staging documentation.
    * **Proposed Changes:** Document the `themes/nalanda` `yanked`-only deprecation policy and defer `mandrh.json` + TUF `v5` to `v6` snapshot increment until post-`MN-1` provisioning. Do NOT modify `snapshot_version` (`v5`).

#### Wave 4: `SharbhDev/sharbh` — Submodule Convergence and Strict Parity Lock

29. **`sharbh` Submodule Gitlinks (`shulni`, `prangri`, `mandrh`, `gateway`, `hub`, `catalog`) (`Modify`)**
    * **Type / Scope:** Submodule pointer synchronization in `SharbhDev/sharbh`.
    * **Proposed Changes:** After Waves 1–3 pass CI on `origin/main`, run `git submodule update --init --remote --checkout` in a clean Wave 4 `sharbh` worktree so all six gitlinks point to verified, SSH-signed `origin/main` commits. Run full `--strict` parity, `docs check`, `sbc-check`, `arch check`, and local `srx-site` verification; push signed `main`.

#### Wave 5: `SharbhDev/.github` and GitHub Repository Metadata

30. **GitHub Repository Settings (`SharbhDev/hub`, `SharbhDev/gateway`, `SharbhDev/prangri`) (`Modify via gh CLI`)**
    * **Type / Scope:** Live GitHub repository metadata.
    * **Proposed Changes:** Update `hub` and `gateway` descriptions from `Pure-Rust MIT` to `Apache-2.0` matching each repo's `README.md`. Update `prangri` description to remove banned term `unspoofable` and match `prangri/brand/narrative.yaml` `github_description`.
31. **`.github/profile/README.md` (`Modify`)**
    * **Type / Scope:** Organization front door (`github.com/SharbhDev`).
    * **Proposed Changes:** Replace `"The Sharbh Trinity"` table with the 4-pillar `Sharbh Vyuha` plus 3 platform repos (adding `Mandrh`, removing `Dakshinacara`/`Vamacara`, correcting `Prangri` description to Shulni `.sn` UI toolkit, and adding `mandrh.dev` links).
32. **`.github/.github/workflows/org-parity-audit.yml` (`Modify`)**
    * **Type / Scope:** Daily read-only org parity workflow (`04:17 UTC` + `workflow_dispatch`).
    * **Proposed Changes:** Keep `permissions: contents: read` with `GITHUB_TOKEN` only. Query all eight public repos in at most `2` batched GraphQL queries (`licenseInfo`, `description`, `homepageUrl`, and `main:<path>` Git blob OIDs for the `10` sovereignty files plus `brand/themes/{shulni,prangri,mandrh}.toml`). Audit all repos without short-circuiting, retry transient `429`/`5xx`, classify `PASS | WARN_N_MINUS_1 | DRIFT | INFRA_ERR` (applying a `7`-day `N/N-1` warning window for non-security theme lag), verify zero banned terms (`Pure-Rust MIT`, `unspoofable`) in descriptions, and write `parity-report.json` + `$GITHUB_STEP_SUMMARY` with copy-paste local remediation commands.

### Verification Plan

* **Wave 1 (`sharbh`, local worktree):**
  * `cargo xtask docs sync && cargo xtask docs check && cargo xtask sbc-check` passes with zero errors, `G13` passes all `24` themes (`48` states), and zero stale-claim or ADR bidirectional-link errors appear.
  * `cargo test --manifest-path crates/srx-docgen/Cargo.toml`, `cargo test --manifest-path crates/srx-xtask/Cargo.toml`, and `cargo test --manifest-path crates/srx-site/Cargo.toml` pass completely (including `STATIC_TABLE_BYTES`, `#181021`/`#F6E5F0` `G13` proof, and fail-closed `srx-site` narrative test).
  * `cargo xtask arch check` and `cargo xtask validate` pass (reporting explicit `Skipped_UninitializedSubmodule` for uninitialized paths before Wave 4).
  * `cargo xtask site build && cargo xtask site verify` passes zero-JS/CSP/link checks on `sharbh.dev`.
* **Wave 2 (`shulni`, `prangri`, `mandrh`, each in standalone offline worktree):**
  * `shulni`: `cargo test --workspace`, `cargo xtask docs check`, `sn-site` build and verify pass offline.
  * `prangri`: `cargo test --workspace` (with `rust_2018_idioms = "deny"`), `cargo xtask docs check`, `pn-site` build and verify pass offline.
  * `mandrh`: `cargo test --workspace`, `cargo xtask` checks, `mn-site` build and verify pass offline; `shasum -a 256` of `mandrh/brand/themes/mandrh.toml` equals `sharbh/brand/themes/mandrh.toml`.
* **Wave 3 (`gateway`, `hub`, `catalog`):**
  * `gateway`: `cargo test --workspace` passes.
  * `hub`: `cargo test`, pure-Rust key-unpacker unit test, zero `python3` invocations in `.github/workflows/pages.yml`, and `hub.sharbh.dev` smoke check passes on push.
  * `catalog`: `snapshot_version` remains `5` and existing CI checks pass.
* **Wave 4 (`sharbh` with all 6 submodules initialized):**
  * `git submodule status` shows zero `-` (uninitialized) or `+` (dirty) entries and every gitlink SHA exists on `origin/main`.
  * `cargo xtask validate --strict && cargo xtask docs check && cargo xtask sbc-check && cargo xtask arch check && cargo xtask site verify` passes with zero skipped submodules and zero theme or `nx`/icon/OG/HTTP byte drift.
* **Wave 5 (`.github` + GitHub metadata):**
  * `gh repo list SharbhDev` shows `Apache-2.0` on `hub`/`gateway` and zero banned terms on `prangri`.
  * `gh workflow run org-parity-audit.yml --repo SharbhDev/.github` passes across all `8` repositories in `parity-report.json` and `$GITHUB_STEP_SUMMARY` using at most `2` GraphQL calls.

--------------------------------------------------------------------------------

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Fail-safe defaults ground fail-closed `srx-site` narrative parsing, `validate --strict`, and read-only GraphQL `org-parity-audit.yml` permissions. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | Supply-chain provenance (`in-toto`) grounds byte-identical theme TOML verification and human SSH-signed DCO commits across all eight repositories. |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Minimal core isolation grounds aligning `scan.rs`, `render.rs`, `release.rs`, and `design/roadmap.md` to the `18`-crate `L0–L1` `v0.1.0` reslice. |

--------------------------------------------------------------------------------

*Drafted with EGM*
