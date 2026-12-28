# Eight-Repository Sharbh Vyuha Consolidation

* **Author:** Sarvex Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-27
* **Version:** `0.0.1`
* **Status:** Implemented
* **Standard:** ASD-STE100 Issue 9
* **References:** [Design Index](./README.md) | [Master Architecture](./architecture.md) | [Release Roadmap](./roadmap.md) | [Five-Layer Rings](./rings.md) | [LinkedIn Presence](./linkedin.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [Brand Design System](../brand/DESIGN.md) | [Workspace Rules](../AGENTS.md)

--------------------------------------------------------------------------------

## Overview

`Tantrh` maintains eight active public repositories: four pillar repositories (`sharbh`, `shulni`, `prangri`, `mandrh`) and four platform or org repositories (`hub`, `catalog`, `gateway`, `.github`). Each pillar repository builds standalone, owns its domain crates, and deploys its static portal (`sharbh.dev`, `shulni.dev`, `prangri.dev`, `mandrh.dev`). All eight repositories use `Apache-2.0` and pure-Rust automation where code exists.

Recent architecture records moved faster than validators, brand tokens, GitHub descriptions, and websites. Specifically, [ADR-0033](../adr/0033-mandrh.md) defines the four-pillar `Sharbh Vyuha`, `11` theme families, `24` built-in themes, and `48` base plus colorblind-safe states. [ADR-0034](../adr/0034-rings.md) defines five monotonic layers (`L0`–`L4`) and the lean `21`-crate `v0.1.0` core.

This design fixes concrete codegen and validator defects in `sharbh`. It removes duplicate `sharbh` internals from sibling repositories, updates the four static portals and org metadata, and deploys one read-only GraphQL parity audit. It adds zero new manifest formats and delegates `ADR-0034` internal roadmap reslice work to [design/rings.md](./rings.md) Track H.

### Repository Roles

| Repository | Archetype | Role | Portal / Output |
| :--- | :--- | :--- | :--- |
| `sharbh` | Pillar (`Act-1`) | Canonical runtime, tokens, ADRs, and cross-repo validator | `sharbh.dev` |
| `shulni` | Pillar (`Act-2`) | Explicit-effect language with strict ISO C11 and WASI 0.3 output | `shulni.dev` |
| `prangri` | Pillar (`Act-2`) | Security-hardened UI toolkit for Shulni (`.sn`) | `prangri.dev` |
| `mandrh` | Pillar (`Act-2`) | Capability-isolated Agentic OS substrate (`ADR-0033`) | `mandrh.dev` |
| `hub` | Platform | Signed plugin and release hub (`Apache-2.0`) | `hub.sharbh.dev` |
| `catalog` | Platform | Signed catalog metadata (`snapshot_version: 5`) | Static JSON |
| `gateway` | Platform | Hosted API gateway (`Apache-2.0`) | `srx-gateway` |
| `.github` | Org Meta | Org profile README and daily parity audit workflow | `github.com/Tantrh` |

### Terms and Acronyms

* **`Zone-1` / `Zone-2`:** `Zone-1` front doors use plain English (`Tantrh` at `/company/tantrh` per [design/linkedin.md](./linkedin.md)). `Zone-2` holds taxonomy terms (`Sharbh Vyuha` per `ADR-0033`).
* **`Act-1` / `Act-2`:** `Act-1` (`90%`) is the main `sharbh` product. `Act-2` (`10%`) covers optional Labs repositories (`shulni`, `prangri`, `mandrh`).
* **`M0` / `MN-1`:** `M0` is pre-GA `VERSION = 0.0.1`. `MN-1` is the first packaged `mandrh` release gate.
* **`G13` / `SBC` / `C8`:** `G13` checks quantized `RGB565` and `C8` (256-color) palette separation for single-board computer (`SBC`) displays.
* **`CVD` / `nx` / `gated_m4`:** `CVD` means color-vision-deficiency-safe mode. `nx` is the shared site design module. `gated_m4` blocks Act-2 shop SKUs before Milestone 4.

### Strategic Framework Delegation

| Framework | Owner Document | Scope |
| :--- | :--- | :--- |
| SWOT Analysis | [sharbh.md](./sharbh.md) | Product and ecosystem position |
| STRIDE Threat Model | [sovereignty.md](./sovereignty.md) | Custody, supply chain, and clean-room threats |
| Competitive Positioning and TCO | [business.md](./business.md) | Cost and commercial boundary |
| Jobs-to-be-Done and Personas | [gtm.md](./gtm.md) | Target engineers and security leads |
| FMEA | [architecture.md](./architecture.md) | Runtime and validator failure modes |
| Go-to-Market Strategy | [gtm.md](./gtm.md) | Launch sequence and channels |

## The Problem

Code, design documents, brand tokens, GitHub metadata, and websites across the eight repositories contradict each other in five ways:

1. **Theme-count and color drift:** `crates/srx-docgen/src/tokens.rs` builds `11` families and `24` themes (`48` states), yet hardcodes `[[u8; 2]; 22]` in `STATIC_TABLE_BYTES`. Across repositories, `mandrh` holds three palettes. Only `sharbh/brand/themes/mandrh.toml` (`#181021` dark, `#F6E5F0` light) passes `G13` `RGB565` separation. Both `mandrh/brand/themes/mandrh.toml` (`#18101E` / `#FAF0F5`) and `mandrh/brand/DESIGN.md` (`#12141E` / `#FDF7FA`) fail `G13`.
2. **Sibling intra-repo drift:** `shulni`, `prangri`, and `mandrh` hardcode volatile `sharbh` crate counts and checkpoints (`0B–0J`). `prangri/crates/pn-sbc/src/theme.rs` hardcodes `THEME_COUNT = 22` and retired `Nalanda` themes. `mandrh/crates/mn-site` hardcodes `#18101E`/`#FAF0F5` and `#12141E`. `mandrh/brand/narrative.yaml` duplicates `palette:` hexes. `shulni/design/roadmap.md` mixes `"v0.2.0 done"` under `VERSION = 0.0.1`.
3. **Silent validator blind spots:** `crates/srx-site` swallows `brand/narrative.yaml` parse errors across `ingest.rs` and `verify.rs`, and omits the `"vyuha"` eyebrow route arm. `crates/srx-xtask/src/validate.rs` skips uninitialized submodules silently, lacks theme TOML parity, and omits `mandrh` from clippy and shop guards. `crates/srx-docgen` does not run `G13` inside `docs check`.
4. **Organization, legal, and portal drift:** GitHub descriptions on `hub` and `gateway` still state `Pure-Rust MIT` instead of `Apache-2.0`. The `prangri` GitHub description contains banned term `unspoofable`. `.github/profile/README.md` shows the old 3-pillar Trinity without `Mandrh`. `hub/.github/workflows/pages.yml` runs inline `python3` and greps `"Sharbh Trinity"`. `hub/README.md` lists `six` origins instead of `8`.
5. **Tracked Track H prerequisite:** `ADR-0034` internal `sharbh` roadmap, docgen, release-gate, and `crates/`-to-`tools/` moves belong to [design/rings.md](./rings.md) Track H. This design treats Track H as a prerequisite instead of duplicating ownership.

## Goals

* **G1 — Canonical `sharbh` truth and `Tantrh` Zone-1 alignment:** Align code validators, brand assets, `srx-site`, and non-Track-H docs to `ADR-0033` and `ADR-0034`. Keep `Tantrh` (`/company/tantrh`) in Zone-1 and `Sharbh Vyuha` in Zone-2.
* **G2 — Numerically verified brand parity:** Propagate `sharbh/brand/themes/mandrh.toml` (`#181021` / `#F6E5F0`) one-way into `mandrh`. Fix `STATIC_TABLE_BYTES` (`THEME_COUNT`) and stale docstrings. Wire `G13` `Severity::Error` checks into `docs check`.
* **G3 — Clean sibling repositories:** Branch Wave 2 from fetched `origin/main` in `shulni`, `prangri`, and `mandrh`. Remove duplicate `sharbh` internals, fix `pn-sbc` and `mn-site`, strip duplicate `palette:` hexes from `mandrh/brand/narrative.yaml` while preserving its `vyuha:` key, and regenerate `AGENTS.md` from `.agents/rules/*.md`.
* **G4 — Accurate platform and org metadata:** Fix `Apache-2.0` descriptions on `hub` and `gateway`, remove `unspoofable` from `prangri`, update `.github/profile/README.md`, replace `hub`'s inline `python3` helper with pure Rust, and keep `catalog` at `snapshot_version: 5`.
* **G5 — Fail-closed local and org checks:** Fail closed on malformed `brand/narrative.yaml` in `srx-site`. Consolidate `validate.rs` into one table-driven `check_submodule_file_parity` helper gated on `--strict` until Wave 4. Upgrade `.github/workflows/org-parity-audit.yml` to one read-only batched GraphQL query with three states (`PASS | DRIFT | INFRA_ERR`).
* **G6 — Verified portals and synced submodules:** Verify `srx-site`, `sn-site`, `pn-site`, and `mn-site` locally. Push SSH-signed DCO commits from dedicated worktrees and advance all six `sharbh` submodule pointers in Wave 4.

## Non-Goals

* **NG1 — No new cross-repo manifest format:** Do not add `vyuha-manifest.yaml` across sibling repositories.
* **NG2 — No `narrative.yaml` schema rewrite:** Keep `schema_version: 1` across all four pillar repositories. Preserve `trinity:` in `sharbh`, `shulni`, and `prangri`, and preserve `vyuha:` in `mandrh`.
* **NG3 — No premature live `mandrh` Hub/Catalog cutover:** Do not bump `catalog` `snapshot_version` (`5`) or deploy `mandrh-{hub,market,app}` Pages projects before `MN-1`.
* **NG4 — No Track H duplication:** Do not edit `design/roadmap.md`, `design/architecture.md`, `design/sharbh.md`, `design/gtm.md`, `design/business.md`, `scan.rs`, `render.rs`, `release.rs`, or move `crates/` to `tools/`. [design/rings.md](./rings.md) Track H owns those files.
* **NG5 — No ceremony ADRs or over-broad linters:** Do not add three sibling ceremony ADRs, a bidirectional ADR header linter, or full-tree `STALE_TARGETS` widening. Do not expand `audit_diff_washout` or `audit_accent_warn_collision` to all `24` themes yet.
* **NG6 — No write PATs or remote checks in `validate.rs`:** Do not place write tokens in `.github/workflows/org-parity-audit.yml`. Keep `validate.rs` pure local filesystem Rust.

## Open Questions

None. All scope, palette, schema, and rollout boundaries are locked.

## Critical User Journeys (CUJs)

*Note:* `ADR-0034 CUJ 1` names the `L0`–`L1` local agent workflow in [design/rings.md](./rings.md). The journeys below define cross-repository consolidation workflows.

### CUJ 1: Maintainer Updates a Brand Theme or Core Rule in `sharbh`

* **Given:** A dedicated worktree under `~/Knowledge/worktrees/sharbh-<slug>` with all six submodules initialized and `VERSION = 0.0.1`.
* **When:** The maintainer edits a canonical theme or doc and runs `cargo xtask docs sync`, `cargo xtask docs check`, `cargo xtask docs sbc-check`, `cargo xtask arch check`, and `cargo xtask validate --strict`.
* **Then:** `srx-docgen` regenerates `brand/generated/tokens.rs` for `24` themes (`48` states), enforces `G13` `RGB565` separation, and fails on malformed `brand/narrative.yaml` or submodule byte drift.

### CUJ 2: Standalone Contributor Builds a Pillar Offline

* **Given:** A contributor clones only `shulni`, `prangri`, or `mandrh` with no `sharbh` checkout and no network.
* **When:** The contributor runs `cargo test --workspace`, local `*-xtask` checks, and `sn-site check`, `pn-site check`, or `mn-site build`.
* **Then:** All builds and checks pass strictly against local files with zero reverse Cargo edges into `sharbh`.

### CUJ 3: External Evaluator Audits `Tantrh`

* **Given:** An engineer opens `github.com/Tantrh` and visits `sharbh.dev`, `shulni.dev`, `prangri.dev`, `mandrh.dev`, and `hub.sharbh.dev`.
* **When:** The engineer compares license text, `0.0.1` maturity, Zone-1 `Tantrh` copy, Zone-2 `Sharbh Vyuha` links, and `mandrh` colors.
* **Then:** Every repository states `Apache-2.0`, zero banned hype terms appear, all four pillars cross-link accurately, and `mandrh` uses `#181021` / `#F6E5F0` everywhere.

### CUJ 4: Daily Org Parity Audit Detects Drift

* **Given:** `.github/workflows/org-parity-audit.yml` runs on its daily `04:17 UTC` schedule or manual dispatch with read-only `GITHUB_TOKEN`.
* **When:** Any repository drifts in license metadata, description, sovereignty files, or mirrored theme Git blob OID against `Tantrh/sharbh` `main`.
* **Then:** One batched GraphQL query checks all eight repositories, reports `PASS`, `DRIFT`, or `INFRA_ERR`, and writes `parity-report.json` plus `$GITHUB_STEP_SUMMARY`.

## Technical Plan (Architecture)

The design removes duplicated state rather than adding a new manifest layer. Each fact keeps one human-authored owner. Existing validators close blind spots locally, and one read-only GraphQL query audits all eight repositories daily.

### 1. System Topology and Single-Owner Data Flow

```mermaid
flowchart LR
    subgraph Sharbh["Tantrh/sharbh (Canonical Act-1 Root)"]
        Tokens["brand/tokens.toml + brand/themes/*.toml"]
        Docgen["srx-docgen (tokens, G13, check)"]
        Val["srx-xtask validate (table-driven parity)"]
        SrxSite["srx-site (fail-closed narrative)"]
        Tokens --> Docgen
        Tokens --> Val
        Docgen --> SrxSite
    end

    subgraph Pillars["Standalone Act-2 Pillar Repos"]
        Shulni["Tantrh/shulni (sn-site)"]
        Prangri["Tantrh/prangri (pn-site)"]
        Mandrh["Tantrh/mandrh (mn-site)"]
    end

    subgraph Platform["Platform Repos"]
        Hub["Tantrh/hub (hub.sharbh.dev)"]
        Cat["Tantrh/catalog (snapshot_version: 1)"]
        Gw["Tantrh/gateway (srx-gateway)"]
    end

    Org[".github/workflows/org-parity-audit.yml"]

    Tokens -- "One-way theme mirror (#181021 / #F6E5F0)" --> Mandrh
    Tokens -- "One-way theme parity" --> Shulni
    Tokens -- "One-way theme parity" --> Prangri
    Val -. "Local submodule checks" .-> Pillars
    Val -. "Zero-entitlement checks" .-> Platform
    Org -. "1 read-only GraphQL query" .-> Sharbh
    Org -. "1 read-only GraphQL query" .-> Pillars
    Org -. "1 read-only GraphQL query" .-> Platform
```

#### Single-Owner Field Partition

| Data Domain | Single Authoritative Owner | Derived or Mirrored Consumers | Forbidden Duplicates |
| :--- | :--- | :--- | :--- |
| Visual tokens (`11` families, `24` themes, `48` states) | `sharbh/brand/tokens.toml` + `sharbh/brand/themes/*.toml` | Byte-identical `<pillar>.toml` in `shulni`, `prangri`, `mandrh`; `brand/generated/tokens.rs` | `palette:` hexes in `mandrh/brand/narrative.yaml`; `shared_trinity_families` in `prangri/brand/tokens.toml` |
| Pillar quantization (`RGB565`, `C8`, SBC fonts) | `<pillar>/brand/tokens.toml` | Local `*-site` and `*-xtask` checks | Restating `sharbh` theme hexes |
| Repo-local copy and Zone-1/2 framing | `<pillar>/brand/narrative.yaml` (`schema_version: 1`) | Static portal HTML, OG cards, `llms.txt` | Stale `44-state` or `v0.1.0` Desktop/Mobile promises |
| Version and topology (`0.0.1`, `L0`–`L4`, `21`-crate `v0.1.0`) | `sharbh/VERSION`, `sharbh/Cargo.toml`, `arch.rs` (Track H) | `<!-- srx:sync -->` blocks in `sharbh` | Hardcoded `sharbh` crate counts or `0B–0J` in siblings |
| Agent rules (`AGENTS.md`, `GEMINI.md`) | `<pillar>/.agents/rules/*.md` | Rendered by `agents render` | Hand-edited `AGENTS.md` |
| Org sovereignty and theme parity | `.github/workflows/org-parity-audit.yml` + `validate.rs` | `parity-report.json` + `$GITHUB_STEP_SUMMARY` | Write PATs in public workflows |

### 2. Core Architectural Subsystems

#### A. `sharbh` Codegen, Validator, Brand, and Site Hardening

* **`srx-docgen`:** Fix `STATIC_TABLE_BYTES` to use `THEME_COUNT`, interpolate theme counts in generated docstrings, add `mn-cli` to `refcheck.rs`, and wire `G13` `Severity::Error` diagnostics into `docs check`.
* **`srx-xtask`:** Consolidate the four duplicated parity helpers plus theme TOMLs into one table-driven `check_submodule_file_parity` function. Gate theme parity on `--strict` during Wave 1 so initialized pre-Wave-2 checkouts stay green until Wave 4 promotes it. Keep `validate.rs` pure local filesystem Rust. Add `mandrh` to clippy and shop guards, and register `srx-brand` in `TOOL_CRATES`.
* **`srx-brand`:** Add `PillarKind::Mandrh` (`slug: "mandrh"`, `canvas: (11, 13, 20)`, `rim: (244, 114, 182)`, `has_trinity_header: false`) and update CLI usage.
* **`srx-site`:** Add `routes::guide_eyebrow("vyuha")`, fail closed on malformed `brand/narrative.yaml` across `ingest.rs` and `verify.rs` (keeping `messaging.yaml` fallback only when `narrative.yaml` is absent), and update stale theme literals in `routes.rs` and `theme.rs`.

#### B. Canonical `mandrh` Palette Propagation (`#181021` / `#F6E5F0`)

`crates/srx-docgen/src/tokens.rs` verifies numerically that only `sharbh/brand/themes/mandrh.toml` passes sRGB8 and `G13` `RGB565` OKLab canvas separation (`>= 0.020`):

| Candidate Source | `mandrh-dark` | `mandrh-light` | `G13` `RGB565` Result | Action |
| :--- | :---: | :---: | :--- | :--- |
| `sharbh/brand/themes/mandrh.toml` | `#181021` | `#F6E5F0` | **PASS** (`0.0341` vs `#180C10`) | Canonical SSOT |
| `mandrh/brand/themes/mandrh.toml` | `#18101E` | `#FAF0F5` | **FAIL** (dark `0.0182`; light `0.0000` collision) | Overwrite from `sharbh` |
| `mandrh/brand/DESIGN.md` + `tokens.toml` | `#12141E` | `#FDF7FA` | **FAIL** (dark `0.018` vs `loha-dark`) | Update to `#181021` / `#F6E5F0` |

#### C. Naming Contract and Immutable ADR Rule

* **Zone-1 / Zone-2 split:** Keep **`Tantrh`** (`/company/tantrh`, per `brand/VOICE.md` and `design/linkedin.md`) as the Zone-1 umbrella publisher brand. Keep `Sharbh Vyuha` strictly in Zone-2 per `ADR-0033` Decision #4.
* **Frozen v1 narrative schemas:** Keep `schema_version: 1` across all four pillar repositories. Preserve `trinity:` in `sharbh`, `shulni`, and `prangri`. Preserve `vyuha:` in `mandrh` and strip only its duplicate `palette:` block.
* **Immutable ADR bodies:** Do not rewrite accepted ADR body prose. In `sharbh`, link `ADR-0034` and `ADR-0033` via header fields only. In sibling `adr/0005` files, add a one-line link to `Tantrh/sharbh` `ADR-0033` where text diverges.

#### D. Sibling and Platform Hygiene

* **Sibling portals and rules:** Branch Wave 2 worktrees from fetched `origin/main` of each sibling repository. Update `prangri/crates/pn-sbc/src/theme.rs` (`24` themes, replace `Nalanda` with `Loha` and `Mandrh`) and `mandrh/crates/mn-site` hardcoded colors. Edit `.agents/rules/*.md` and run `agents render` plus `agents check` across all four pillar repositories.
* **`hub`, `gateway`, `catalog`:** Keep `catalog` at `snapshot_version: 1`. Add a pure-Rust key unpacker in `hub` (`src/ops.rs` + `src/main.rs`) that reads `SRX_HUB_KEYS_JSON` from env or stdin, writes `0o600` files atomically, and logs zero secret values. Update `hub` smoke check to `grep -qE "Sharbh (Trinity|Vyuha)"` and fix `hub/README.md` origin count to `8`.

#### E. One-Query Read-Only GraphQL Org Parity Audit

`.github/workflows/org-parity-audit.yml` runs daily (`04:17 UTC`) and on `workflow_dispatch` with `permissions: contents: read` and `GITHUB_TOKEN` only. It uses `bash`, `gh api graphql`, and `jq` to run **one batched GraphQL query** over all eight repositories:

* Fetches `licenseInfo`, `description`, `homepageUrl`, and `object(expression: "main:<path>") { oid }` (Git SHA-1 blob OIDs).
* Checks existence for per-repository sovereignty files (`NOTICE`, `REUSE.toml`, `CODEOWNERS`, and the remaining files listed in [design/sovereignty.md](./sovereignty.md) and `validate.rs:REQUIRED_LOCKS`).
* Checks exact Git blob OID parity for `brand/themes/{shulni,prangri,mandrh}.toml` against `Tantrh/sharbh` `main`.
* Checks descriptions for banned terms (`Pure-Rust MIT`, `unspoofable`).
* Classifies each result as `PASS`, `DRIFT`, or `INFRA_ERR`. Exits `0` only when all eight repositories report `PASS`; exits `1` on `DRIFT`; exits `2` on `INFRA_ERR`. Writes `parity-report.json` and `$GITHUB_STEP_SUMMARY`.

### 3. Six-Wave Zero-Deadlock Rollout Sequence

Six ordered waves (Wave 0 through Wave 5) prevent circular submodule deadlocks:

```mermaid
flowchart TD
    W0["Wave 0: Local Hygiene (Worktrees, SSH Signing, 8-Repo Status)"]
    W1["Wave 1: sharbh Code, Tokens, Validate, srx-site (No Gitlink Bump)"]
    W2["Wave 2: shulni, prangri, mandrh From Fetched origin/main"]
    W3["Wave 3: gateway, hub, catalog Hygiene (snapshot_version: 1)"]
    W4["Wave 4: sharbh Submodule Convergence (Init 6 + validate --strict)"]
    W5["Wave 5: GitHub Descriptions + .github Profile and GraphQL Audit"]

    W0 --> W1
    W1 --> W2
    W1 --> W3
    W2 --> W4
    W3 --> W4
    W4 --> W5
```

Every wave before Wave 4 reverts independently via `git revert` with zero broken CI windows.

## Alternatives Considered

### Alternative A: Canonical `vyuha-manifest.yaml` Mirrored Across Seven Repositories

* **Pros:** Gives each sibling clone a single local YAML digest file.
* **Cons:** Adds a fifth overlapping truth file, causes circular submodule deadlocks, and requires four new zero-dependency parsers.
* **Trade-off:** Sibling drift came from hardcoded volatile `sharbh` counts. Deleting duplicates, consolidating `validate.rs`, and running one GraphQL audit resolves drift with less code.

### Alternative B: Unified `brand/narrative.yaml` v2 Schema (`vyuha:` Key)

* **Pros:** Matches internal YAML keys to the external four-pillar name.
* **Cons:** Forces synchronized changes across four zero-dependency parsers and a dual-read migration wave at `VERSION = 0.0.1`.
* **Trade-off:** Keeping `schema_version: 1` (`trinity:` in three repos, `vyuha:` in `mandrh`) achieves clean public copy with zero parser churn.

### Alternative C: Live `hub` / `catalog` `mandrh` Tap Cutover Now

* **Pros:** Displays four brands on `hub.sharbh.dev` immediately.
* **Cons:** `mandrh` has zero packaged `MN-1` artifacts at `0.0.1`, Cloudflare Pages projects are unprovisioned, and TUF `snapshot_version` bumps cannot revert cleanly.
* **Trade-off:** Defer live `mandrh` catalog publication until `MN-1` ships and Pages projects exist.

### Alternative D: Auto-Mutating Write Bot in `.github/workflows/org-parity-audit.yml`

* **Pros:** Opens pull requests or mutates GitHub descriptions automatically.
* **Cons:** Requires an org-wide write PAT inside a public workflow repository and bypasses human SSH-signed DCO commits.
* **Trade-off:** Read-only audit plus human-run local commands preserves zero-trust CI hygiene and SSH signing.

### Alternative E: Propagating `mandrh`'s `#18101E` / `#FAF0F5` or `#12141E` / `#FDF7FA` Palette

* **Pros:** Avoids editing `mandrh` brand prose.
* **Cons:** Both palettes fail `G13` `RGB565` canvas separation (`#FAF0F5` collides at `0.0000` with `sharbh-light`).
* **Trade-off:** Propagate `sharbh/brand/themes/mandrh.toml` (`#181021` / `#F6E5F0`) strictly one-way into `mandrh`.

--------------------------------------------------------------------------------

## Risks & Limits

| Risk / Limit | Impact | Mitigation |
| :--- | :--- | :--- |
| Pre-Wave-2 `mandrh` submodule fails Wave 1 parity | Blocks default `cargo xtask validate` on initialized checkouts | Gate theme TOML parity on `--strict` until Wave 4 promotes it |
| `audit_diff_washout` / `audit_accent_warn_collision` fail live themes | Breaks `brand_tokens.rs` (`loha-light`, `cedar_border`) | Defer 24-theme expansion until `tokens.toml` accent/diff colors update |
| GraphQL rate limit or network outage in daily audit | False `DRIFT` alerts during outage | Separate `INFRA_ERR` (exit `2`) from `DRIFT` (exit `1`) with bounded retries |
| Stale local `shulni`/`prangri` submodules use `messaging.yaml` | Wave 2 edits miss live `narrative.yaml` on GitHub | Always branch Wave 2 worktrees from freshly fetched `origin/main` |
| Track H files move `crates/` to `tools/` concurrently | Merge conflicts on `roadmap.md`, `scan.rs`, `release.rs` | Keep all Track H files out of this plan as a separate prerequisite |
| `srx-site` `messaging.yaml` fallback regression | Breaks existing unit test in `ingest.rs` | Fall back to `messaging.yaml` only when `narrative.yaml` does not exist |

## Non-Functional Requirements

* **Security:** Keep `permissions: contents: read` in `.github/workflows/org-parity-audit.yml` with zero write PATs. Sign all commits with SSH and DCO `Signed-off-by:`. Replace inline `python3` in `hub` with pure-Rust `0o600` atomic key unpacking. Fail closed on malformed `brand/narrative.yaml` in `srx-site`.
* **CI Quota and Offline Use:** Run the daily org audit in one GraphQL query with zero cold Rust builds in `.github`. Keep `shulni`, `prangri`, and `mandrh` building and checking 100% offline.
* **Rollback:** Revert Waves 0–3 cleanly with `git revert`. Revert Wave 4 submodule gitlinks without affecting upstream pillar repositories. Keep `catalog` `snapshot_version` at `1`.

--------------------------------------------------------------------------------

## Additional Resources

* [ADR-0033: Mandrh Agentic Operating System Substrate and Sharbh Vyuha Boundary](../adr/0033-mandrh.md)
* [ADR-0034: Five-Layer Monotonic Architecture and Lean v0.1.0 Reslice](../adr/0034-rings.md)
* [Five-Layer Rings (Track H Prerequisite)](./rings.md)
* [Tantrh LinkedIn Presence](./linkedin.md)
* [Sovereignty Design](./sovereignty.md)
* [Workspace Rules (`AGENTS.md`)](../AGENTS.md)
* [Shulni ADR-0005](https://github.com/Tantrh/shulni/blob/main/adr/0005-trinity-authority.md)
* [Prangri ADR-0005](https://github.com/Tantrh/prangri/blob/main/adr/0005-namespace-and-governance.md)
* [Mandrh ADR-0005](https://github.com/Tantrh/mandrh/blob/main/adr/0005-vyuha-governance.md)

## Future Improvements

* **24-theme `diff_washout` and `accent_warn_collision` audit:** Update `brand/tokens.toml` (`cedar_border`) and `loha-light`/`prangri`/`mandrh`/`shulni`/`patra` tokens, then expand both audits past `sharbh-dark` and `sharbh-light`.
* **Post-`MN-1` live `mandrh` Hub/Catalog cutover:** Publish `mandrh.json`, `themes/mandrh.toml`, and `yanked` `themes/nalanda` after `MN-1` ships and Cloudflare Pages projects exist.
* **Legacy `shulini` path sunset:** Keep `adr/0009-shulini.md` and `design/shulini.md` redirect stubs until external links migrate.
* **Automated STE-100 prose checks:** Extend `srx-docgen/src/check.rs` to check sentence length and active voice in `design/` and `specs/`.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

All edits run in dedicated worktrees under `~/Knowledge/worktrees/<repo>-vyuha` with SSH-signed DCO commits (`git commit -s`). Prefix `git` and `cargo` with `PATH="/opt/homebrew/opt/rustup/bin:$PATH"`.

### Wave 0: Local Worktree Hygiene and Signing Pre-Flight

1. **All eight clones (`sharbh`, `shulni`, `prangri`, `mandrh`, `gateway`, `hub`, `catalog`, `.github`):** Check presence under `~/Knowledge/`. Run `git worktree list --porcelain` and `git status -s`. Prune only verified-clean prunable metadata. Verify `user.name`, `user.email`, `gpg.format=ssh`, and `commit.gpgsign=true`.

### Wave 1: `Tantrh/sharbh` (No Submodule Gitlink Bump; Excludes Track H)

2. **`crates/srx-docgen/src/tokens.rs` (`Modify`):** Replace `[[u8; 2]; 22]` at line `5017` with `[[u8; 2]; THEME_COUNT]`. Interpolate `FAMILY_COUNT`, `THEME_COUNT`, and `THEME_COUNT * 2` in docstrings at lines `2991`, `4476`, `5343`, `5401`, `5511`, `5559`, and `5613`. Do not expand `audit_diff_washout` or `audit_accent_warn_collision`.
3. **`crates/srx-docgen/src/check.rs` (`Modify`):** In `check_brand_tokens`, run `audit_sbc_quantized_tokens(tokens)` and emit only `Severity::Error` diagnostics from `rgb565_diagnostics` and `c8_diagnostics`.
4. **`crates/srx-docgen/src/refcheck.rs` (`Modify`):** Add `"mn-cli"` to `TRIKA_BINARIES`.
5. **`crates/srx-xtask/src/dispatch.rs` and `crates/srx-xtask/src/main.rs` (`Modify`):** Add `("srx-brand", "crates/srx-brand")` to `TOOL_CRATES`. Document `docs sbc-check` and `validate --strict` in `print_usage`.
6. **`crates/srx-xtask/src/validate.rs` (`Modify`):** Add `run_with_options(repo_root, strict)` and multi-flag `run_cli`. Consolidate `nx`, `icon_ir`, `og_card`, and `http` parity plus `brand/themes/{shulni,prangri,mandrh}.toml` into `check_submodule_file_parity`. Gate theme parity on `--strict` until Wave 4. Print `NOTE: Skipped_UninitializedSubmodule(<name>)` in default mode and fail on `--strict`. Keep local FS only. Add `"mandrh"` to `check_clippy_profiles` and `validate_shop_sku` (`gated_m4`), and add `"mn"`/`"mnx"` to `contains_forbidden_shop_prefix`.
7. **`crates/srx-brand/src/lib.rs` and `crates/srx-brand/src/main.rs` (`Modify`):** Add `PillarKind::Mandrh` (`slug: "mandrh"`, `canvas: (11, 13, 20)`, `rim: (244, 114, 182)`, `has_trinity_header: false`). Update CLI usage to `sharbh|prangri|shulni|mandrh`.
8. **`crates/srx-site/src/{ingest.rs,verify.rs,routes.rs,theme.rs}` (`Modify`):** Keep `routes::guide_eyebrow("vyuha")` in place. Fail closed on malformed `brand/narrative.yaml` in `SiteData::load`, `load_trinity_messaging` (fall back to `messaging.yaml` only when `narrative.yaml` is absent), and `verify.rs`. Fix stale literals at `routes.rs:3207,3738,5386,7000,7046` and `theme.rs:260`.
9. **`crates/srx-drive/src/{protocol.rs,pixeldiff.rs}` and `crates/srx-icons/src/theme.rs` (`Modify`):** Update stale `22`-theme doc comments to `24` built-in themes (`48` states).
10. **`brand/{generated/tokens.rs,DESIGN.md,ICONOGRAPHY.md,narrative.yaml}` (`Modify`):** Regenerate `brand/generated/tokens.rs` with `cargo xtask docs sync`. Align `DESIGN.md` prose and `ICONOGRAPHY.md` to `11` families, `24` themes, `48` states, and four pillars. Update `narrative.yaml` (`44-state` to `48-state`; align `next_milestone_summary` and `proof_pillars` to `ADR-0034`). Keep `schema_version: 1` and `trinity:`.
11. **`adr/0033-mandrh.md`, `adr/0034-rings.md`, and `adr/README.md` (`Modify`):** Add `Amends: ADR-0033` to `adr/0034-rings.md` and `Amended by: ADR-0034` plus a 2-line notice to `adr/0033-mandrh.md` (zero `"Vyuha Labs"`). Keep `## Trade-offs and Future Enhancements Matrix` in `adr/README.md`.
12. **`design/{morph.md,pillars.md,portal.md}`, `specs/surfaces.md`, and `.gitmodules` (`Modify`):** Update stale `22`-theme / `44`-state references. Normalize `.gitmodules` indentation across all six submodules.
13. **Tests (`Modify`):** Add tests in `crates/srx-xtask/src/validate.rs` (`--strict`, `"mn"`/`"mnx"`, `mandrh` `gated_m4`), `crates/srx-brand/src/lib.rs` (`PillarKind::Mandrh`), and `crates/srx-site/src/ingest.rs` (malformed `narrative.yaml` fails closed).

### Wave 2: `shulni`, `prangri`, and `mandrh` (Parallel Worktrees From Fetched `origin/main`)

14. **`shulni` (`Modify`):** Update `brand/narrative.yaml` (`44-state` to `48-state`, keep `trinity:`), `brand/{DESIGN.md,ICONOGRAPHY.md,tokens.toml}`, `design/{roadmap.md,shulni.md}` (reconcile `"v0.2.0 done"` under `VERSION = 0.0.1`), and `.agents/rules/*.md`. Add a 1-line link to `Tantrh/sharbh` `ADR-0033` in `adr/0005-trinity-authority.md`. Run `agents render` and `agents check`. Verify `brand/themes/shulni.toml` matches `sharbh`.
15. **`prangri` (`Modify`):** Update `crates/pn-sbc/src/theme.rs` (`THEME_COUNT = 24`, replace `Nalanda` with `Loha` and `Mandrh`), `brand/{tokens.toml,narrative.yaml,DESIGN.md,ICONOGRAPHY.md}` (remove `nalanda` and `shared_trinity_families`), `design/{prangri.md,renderer.md,sbc.md,portal.md,roadmap.md}` (delete volatile `sharbh` counts), `specs/sbc.md`, and `.agents/rules/*.md`. Add a 1-line link to `Tantrh/sharbh` `ADR-0033` in `adr/0005-namespace-and-governance.md`. Run `agents render` and `agents check`. Verify `brand/themes/prangri.toml` matches `sharbh`.
16. **`mandrh` (`Modify`):** Copy `sharbh/brand/themes/mandrh.toml` (`#181021` / `#F6E5F0`) byte-for-byte. Update `brand/{tokens.toml,DESIGN.md}`, `brand/narrative.yaml` (keep `vyuha:`, strip duplicate `palette:`, update `44-state` to `48-state`), `crates/mn-site/{assets/base.css,src/og.rs,src/wallpaper.rs,src/ingest.rs}`, `design/{mandrh.md,roadmap.md}` (remove `0B–0J`), `adr/README.md`, and `.agents/rules/*.md`. Add a 1-line link to `Tantrh/sharbh` `ADR-0033` in `adr/0005-vyuha-governance.md`. Run `agents render` and `agents check`.

### Wave 3: `gateway`, `hub`, and `catalog` (Hygiene Only)

17. **`gateway/README.md` (`Modify`):** Align `Apache-2.0` and four-pillar links.
18. **`hub/src/{ops.rs,main.rs}`, `hub/.github/workflows/pages.yml`, and `hub/README.md` (`Modify`):** Add pure-Rust key unpacker reading `SRX_HUB_KEYS_JSON` from env or stdin, writing `0o600` atomically with zero secret logging, and unit tests. Replace inline `python3` in `pages.yml`. Update `pages.yml:340` to `grep -qE "Sharbh (Trinity|Vyuha)"`. Update `hub/README.md` origin count to `8`.
19. **`catalog/README.md` (`Modify`):** Document `themes/nalanda` `yanked`-only policy and post-`MN-1` `mandrh.json` staging. Keep `snapshot_version: 5`.

### Wave 4: `sharbh` Submodule Convergence

20. **`sharbh` gitlinks and `validate.rs` (`Modify`):** After Waves 1–3 push to `origin/main`, update all six submodules (`git submodule update --init --remote --checkout`) in a clean Wave 4 worktree. Promote theme TOML parity to default-blocking in `validate.rs`.

### Wave 5: GitHub Metadata and `.github` Org Audit

21. **GitHub descriptions (`gh repo edit`):**
    * `gh repo edit Tantrh/hub --description "Pure-Rust signed release and plugin hub for the Sharbh ecosystem (Apache-2.0)"`
    * `gh repo edit Tantrh/gateway --description "Pure-Rust hosted API gateway for the Sharbh ecosystem (Apache-2.0)"`
    * `gh repo edit Tantrh/prangri --description "Security-hardened Apache-2.0 UI toolkit for Shulni (.sn) with adaptive fidelity across desktop, web, mobile, tablet, TV, and SBC"`
22. **`.github/profile/README.md` (`Modify`):** Present the four-pillar `Sharbh Vyuha` plus platform repositories. Remove `Dakshinacara`/`Vamacara`, note Prangri uses Shulni (`.sn`), and link `mandrh.dev`.
23. **`.github/.github/workflows/org-parity-audit.yml` (`Modify`):** Run one read-only batched GraphQL query (`bash`, `gh api graphql`, `jq`, `GITHUB_TOKEN` only) checking license, banned description terms, 10 sovereignty files, and theme Git blob OIDs. Emit `PASS | DRIFT | INFRA_ERR`, `parity-report.json`, and `$GITHUB_STEP_SUMMARY`.

### Verification Plan

* **Wave 1 (`sharbh`):** `cargo test` on `srx-docgen`, `srx-xtask`, `srx-brand`, `srx-site`; `cargo xtask docs check && cargo xtask docs sbc-check && cargo xtask arch check && cargo xtask validate && cargo xtask site check`.
* **Wave 2 (`shulni`, `prangri`, `mandrh`):** `cargo test --workspace`, `*-xtask` checks, `agents check`, and `sn-site check` / `pn-site check` / `mn-site build`. Verify SHA-256 parity of `brand/themes/<pillar>.toml` against `sharbh`.
* **Wave 3 (`gateway`, `hub`, `catalog`):** `cargo test --workspace` on `gateway`, `cargo test` and zero `python3` in `pages.yml` on `hub`, and `snapshot_version: 5` preserved in `catalog`.
* **Wave 4 (`sharbh`):** `git submodule status` shows zero `-` or `+` entries; `cargo xtask validate --strict && cargo xtask docs check && cargo xtask docs sbc-check && cargo xtask arch check && cargo xtask site check`.
* **Wave 5 (`.github`):** `gh repo list Tantrh` confirms descriptions; `gh workflow run org-parity-audit.yml --repo Tantrh/.github` exits `0` across all eight repositories.

--------------------------------------------------------------------------------

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Fail-safe defaults ground fail-closed `srx-site` narrative checks, `validate --strict`, and read-only GraphQL audit permissions. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | Supply-chain provenance grounds byte-identical theme TOML verification and human SSH-signed DCO commits. |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Minimal core isolation grounds delegating `ADR-0034` `21`-crate `L0`–`L1` reslice work to Track H. |

--------------------------------------------------------------------------------

## Completion Record

All waves completed on 2026-12-27 with SSH-signed DCO commits across the `Tantrh` organization:

* **Org parity expanded to 12 first-party repositories:** `Tantrh/.github` commit `99682d6` checks `sharbh`, `shulni`, `prangri`, `mandrh`, `hub`, `catalog`, `gateway`, `.github`, `tantrh`, `cagebench`, `homebrew-tap`, and `scoop-bucket`. Workflow run `52146696260` passed all 12 repositories with zero drift.
* **Submodules converged:** `Tantrh/sharbh` commit `1dfd228e9` converged all six submodules (`catalog`, `gateway`, `hub`, `mandrh`, `prangri`, `shulni`) with `Tantrh` URLs and synced `774f2eba4` theme tokens. `cargo xtask validate --strict` passed with zero drift.
* **Sovereignty and metadata closed:** `Tantrh/tantrh` commit `1d0757a` added `LICENSES/Apache-2.0.txt`, `.github/CODEOWNERS`, and `.github/dependabot.yml`. `Tantrh/hub` and `Tantrh/gateway` descriptions state `Apache-2.0`.
* **Platform and benchmark repositories migrated:** `Tantrh/gateway` (`87fc548`, `61ce198`), `Tantrh/hub` (`bac1299`, `b1e6e81`, `1067d97`), `Tantrh/catalog` (`00f4b1b`, `cf0415b`), and `Tantrh/cagebench` use `Tantrh` URLs and workflows.
* **Pillar repositories aligned:** `Tantrh/shulni` (`81bcf24`, `4faf3ec`), `Tantrh/prangri` (`7d8fa38`, `c573cdf`, `105e2e7`, `2e8189a`, `18cded2`), and `Tantrh/mandrh` (`055ff3f`, `e700e26`, `1d3f238`) match the 24-theme, 48-state baseline.
