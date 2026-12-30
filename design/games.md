# Games Rationalization and Real-Engine Proof Strategy

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-30
* **Version:** `0.0.1`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9
* **Amends / Proposes to Supersede:** [Flagship Arcade](./flagship.md), [Arcade Design](./arcade.md), and [Cinema Optics Overhaul](./optics.md)
* **References:** [Flagship Arcade](./flagship.md) | [Arcade Design](./arcade.md) | [Cinema Optics Overhaul](./optics.md) | [Venture Strategy](./venture.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This brainstorm brief evaluates the 125 WebGL2 arcade game routes across the Sharbh Trinity repositories on `origin/main`. It responds directly to product feedback that the current games do not meet systems-grade quality or credibility standards.

Eighteen excluded WebAssembly crates carry three separate browser stacks across `sharbh`, `shulni`, and `prangri`:

* `sharbh` (`tools/srx-flagship` with 36 titles up to `GAME_ID_RAID = 36`, plus `tools/srx-arcade` with 6 corridor titles, and `tools/srx-island`).
* `shulni` (`crates/sn-flagship` with 36 titles up to `GAME_ID_RAID = 36`, plus `crates/sn-arcade` with 6 corridor titles, and `crates/sn-island`).
* `prangri` (`crates/pn-flagship` with 35 titles up to `GAME_ID_VIAL = 35`, plus `crates/pn-arcade` with 6 corridor titles, and `crates/pn-island`).

Eighteen shader waves did not fix the root defect. Every flagship title shares 20 primitive shapes (`BevelCube`, `Orb`, `Ring`, `Rail`, `Slab`, `Turret`, `CapsuleLimb`). Each title shares a 7-bit input mask and 14 synth tones. Zero game code executes `srxd`, `srx-policy`, `srx-sn`, or `pn-sbc`.

This brief proposes that the Trinity retire all `*-flagship*` and `*-arcade*` game crates. Instead, each repository keeps one real-engine interactive studio built on its existing `*-island` seam.

### Key Terms

| Term | Definition |
| :--- | :--- |
| **Domain Proof Gate** | Review rule that rejects any interactive web route that does not execute or inspect a real crate from that repository. |
| **Islands** | The three existing pure-Rust WASM studios (`srx-island`, `sn-island`, `pn-island`) that run real product logic at `0 Hz` idle. |
| **Glossy BevelBox Ceiling** | Visual limit of 20 shared procedural meshes under strict zero-asset and command-buffer caps. |
| **2-Wave Stop-Loss Cap** | Rule that stops feature work after two waves unless a new ADR proves a verified gap. |
| **Cold Engineer Credibility Gate** | Pre-deploy visual check that asks whether unedited captures look like real tools or primitive boxes. |
| **`Dormant0Hz`** | Idle power mode where interactive pages stop GPU animation loops when input pauses. |

```mermaid
flowchart LR
    A["125 Arcade Routes (3 Repos)"] --> B["12 Excluded Game Crates"]
    B --> C["Zero Core Engine Proof"]
    C --> D["Phase 0: 301 Redirects"]
    D --> E["Phase 1: Retire Game Katas"]
    E --> F["Phase 2: Delete Game Crates"]
    F --> G["3 Real-Engine Studios (1 per Repo)"]
```

---

## Analysis

Seven parallel Goldfish reviewers audited `sharbh`, `shulni`, and `prangri` across architecture, codebase reality, UX, structure, migration, observability, and contradiction analysis. Note that local submodules can trail `origin/main`, so route counts above reflect live `origin/main` fetches while architectural findings cite audited source patterns.

### A. Contradiction Elimination (TRIZ and Ideal Final Result)

The project faces a false binary choice:

* Dry static documentation pages feel quiet to first-time visitors.
* Procedural 3D arcade clones create programmer-art backlash and dilute brand trust.

The Ideal Final Result removes the game-engine detour completely. Every interactive pixel on `sharbh.dev`, `shulni.dev`, and `prangri.dev` runs real workspace code inside a precision 2D/GPU instrument. Zero binary media rules and `0 Hz` idle become strengths instead of art liabilities.

### B. Visual, UX, and Credibility Root Causes

A skeptical systems engineer evaluates pre-GA (`VERSION = 0.0.1`) developer tools in 30 seconds. Current arcade routes fail that check for five concrete reasons:

* **Silhouette collapse:** All 36 flagship genres share 20 primitive meshes (`MESH_COUNT = 20`, `< 450,000 B` upload budget). A turret represents a boss, boxes represent players, and sticks represent ladders.
* **Bloom clutter:** Layering Cook-Torrance shaders, shadows, and mirror floors onto identical boxes produces uniform dark-box visuals across unrelated genres.
* **Fragile input multiplexing:** `boot.rs` routes all genres through 7 legacy runner/match-3 bits via long `gid` chains. Pointer focus clicks immediately fire shots, rolls, or jumps for `gid >= 8`.
* **Dead black-box load and weak feedback:** `<canvas id="fs-canvas">` loads as an empty dark rectangle. Because `boot.js` bans inline styles and WebGL draws no text, pages lack power meters, scorecards, cooldown bars, and clipboard confirmation.
* **Shallow clones and forced pedagogy:** Hardcoded 3-stage layouts cannot match decades of muscle memory for classic genres. Coupling retro clones to compiler katas (`29-barrel-jump-bonus`, `34-diamond-line-check`) makes genuine product documentation look contrived.

### C. Real-Engine Proof Surfaces Already Built

The Trinity already ships domain-authentic interactive demos that do not rely on arcade games:

* **`sharbh` (`tools/srx-island`, `/learn/studio/`):** Pure-Rust WASM `PolicyStudio` evaluates `baseline.cedar` invariants, `OrgMdmV2` tighten-only clamps, Base45/QR waterlines, and Sensitive Vault rules (`inv-16a..16f`). Static zero-JS pages already cover `/contain/` (build-verified Cedar traces), `/contain/replay/` (offline Ed25519 DSSE verifier), `/showcase/` (`F0`–`F4` Morph), and pure-CSS drills in `scenarios/*.json`.
* **`shulni` (`crates/sn-island`, `/learn/studio/`):** Pure-Rust WASM `CompilerStudio` wraps the real `srx-sn` compiler. Visitors edit `.sn` code and emit strict ISO C11 (`.c`), ABI headers (`.h`), `edit-CAS` YAML, and mechanical fix plans. Real compiler katas `01`–`15` remain intact.
* **`prangri` (`crates/pn-island`, `/play/studio/`):** Pure-Rust WASM wraps the real `pn-sbc` framebuffer renderer across themes, `C8-PLTE` vs `RGB565`, CVD-safe pixel-diff heatmaps, and quantized contrast checks. Static `/proofs/` pages publish deterministic framebuffer captures.

### D. Structural Debt and Maintenance Cost

Maintaining procedural WebGL2 arcade clones imposes heavy pre-GA tax:

* **Duplicated code mass:** Each flagship core spans roughly 30,000+ lines of game code. Mirroring across three repositories creates over 100,000 duplicated lines of throwaway game code.
* **God-trait bloat:** `WorldPack` grew from 14 methods to over 100 methods across three implementations and test stubs.
* **High per-game edit cost:** Each new `gid` requires manual edits across roughly 12 files per repository (about 36 sites across the Trinity).
* **Shadow-zone governance drift:** Excluded crates bypass root workspace checks. Test caps doubled from `24,576 B` to `49,152 B` while comments stayed stale, and `*-flagship-sys` ABI tests stopped at `GAME_ID_STACK = 12`.
* **Cross-repo skew and CI overhead:** `cargo xtask flagship sync` is not enforced in CI, so repositories drift silently. Deploy workflows run over 100 sequential `curl` probes against game routes.

### E. Observability and Migration Risks

Five technical risks govern retirement and replacement:

* **Zero browser verification in CI:** `ci.yml` and `website.yml` run host Rust tests and `curl` header checks only. No headless browser compiles GLSL or confirms non-blank frames.
* **Opaque client errors:** Under zero-egress CSP (`connect-src 'self'`), fatal errors collapse to short text strings without shader logs, GPU flags, build SHA, or frame percentiles.
* **Context-loss bugs:** `webglcontextrestored` either resizes without resource re-upload or re-initializes and wipes user state.
* **Redirect shadowing and manifest churn:** Static site verifiers fail if `_redirects` overlaps emitted HTML files (`check_no_redirect_shadowing`). Workflows hardcode HTTP 200 and CSP header checks for every game slug.
* **Doc and kata preservation:** `verify_corpus_propagation` expects rendered pages for every Markdown doc. Keep `design/flagship.md`, `design/arcade.md`, `design/optics.md`, and `adr/0013-arcade.md` marked `Status: Superseded` rather than delete them.

---

## Goals vs. Non-Goals

### In-Scope Goals

* Retire all 125 `*-flagship*` and `*-arcade*` game routes across `sharbh`, `shulni`, and `prangri` via a zero-404 `301` redirect plan.
* Elevate the three existing `*-island` studios into visual, immediate, domain-authentic workbenches backed by real core crates.
* Add a host-side parity test so `srx-island` matches `CedarPolicyEngine` verdicts identically.
* Add a headless browser smoke test in CI plus a local zero-egress Diagnostic JSON copy button for every retained WASM studio.
* Enforce hard SLOC, route, payload, and cross-repo governance caps in `srx-xtask`, `sn-xtask`, and `pn-xtask`.

### Out-of-Scope Non-Goals

* Do not build 1 to 3 higher-asset 3D arcade games or introduce glTF/KTX2/audio binary media pipelines.
* Do not run further shader polish waves on existing `*-flagship` or `*-arcade` games.
* Do not delete pure-CSS scenario drills (`scenarios/*.json`, `drills/*.yaml`) or Shulni compiler katas `01`–`15`.
* Do not delete historical design docs (`design/flagship.md`, `design/arcade.md`, `design/optics.md`) or `adr/0013-arcade.md`.

---

## Alternatives Weighed

* **Option 1: Keep and polish all 107 flagship games (Wave 19+).** Rejected: hits the hard 20-primitive silhouette ceiling, consumes pre-GA bandwidth, and damages engineering credibility.
* **Option 2: Keep 1 to 3 existing primitive games.** Rejected: keeps roughly 90% of WebGL2, CSP, WASM, `-sys` unsafe allowlist, and parity cost while still delivering programmer-art visuals and zero core-engine proof.
* **Option 3: Rebuild 1 to 3 asset-backed 3D games (glTF, KTX2, WebGPU).** Rejected: breaches static-site bundle caps and zero-binary-media rules, adds months of art and license-audit work at `VERSION = 0.0.1`, and proves zero ADE or compiler capability.
* **Option 4 (Selected Proposal): Retire all game crates and elevate the three real-engine `*-island` studios.** Accepted for draft review: deletes over 100,000 lines of throwaway game code, removes `gid` bitmask debt, preserves real drills and compiler katas, and proves real product crates in the browser.

---

## Key Decisions & Staging for Next Steps

### Proposed Hard Governance Caps

| Axis | Hard Cap | Enforcement |
| :--- | :--- | :--- |
| **Interactive WASM Crate Pairs / Repo** | `1` (`*-island` + `*-island-sys`) | `xtask validate` rejects `*-arcade*` and `*-flagship*` after retirement. |
| **Interactive WASM Routes / Repo** | `<= 3` (`<= 9` across Trinity) | Single route table in `*-site`; `verify.rs` fails above cap. |
| **Cross-Repo Copied Engine Code** | `0` lines | Retire `flagship sync`; each studio wraps its own core crate only. |
| **Studio Crate SLOC** | `<= 4,000` non-test SLOC (`-sys <= 200`) | Enforced in `srx-xtask`, `sn-xtask`, and `pn-xtask`. |
| **Per-Route Payload** | `<= 256 KiB` gz WASM, `<= 6 KiB` gz `boot.js` | Enforced by `*-site verify` (no multi-genre monoliths). |
| **Input and Header Generation** | `0` `gid` JS tables; `0` duplicate CSP blocks | Generate `_headers`, hub cards, and CI checks from one table. |
| **Feature Stop-Loss** | `2` waves maximum; Domain Proof Gate | Require new ADR for any Wave 3+ polish or new interactive route. |

### Phased Migration Plan (Zero 404s)

1. **Phase 0 (De-index and Redirect):** Stop emitting retired game HTML, strip their CSP `_headers` blocks, add `301` redirects to `/learn/studio/` (or `/play/studio/` in `prangri`), update `sitemap.xml` and `llms.txt`, and flip `website.yml` checks to assert `301` responses. Roll back in minutes via Cloudflare Pages if needed.
2. **Phase 1 (Kata Quarantine in `shulni`):** Remove arcade-mechanic katas `16`–`34` from `learn/katas.yaml` while keeping compiler katas `01`–`15` green under `cargo xtask learn check --all`.
3. **Phase 2 (Crate and CI Removal):** After one clean deploy cycle, delete `*-flagship*` and `*-arcade*` crates, remove obsolete `xtask` subcommands and unsafe allowlist entries, mark superseded docs `Status: Superseded`, and add headless browser smoke checks plus local Diagnostic JSON export to the three `*-island` studios.

### Open Questions for Review

1. Should `*-arcade` (the 18 Stage-8 corridor shooters) retire in the same Phase 0 wave as `*-flagship`, leaving pure-CSS scenario drills only?
2. Should `prangri` keep `pn-island` (`pn-sbc` framebuffer studio) as its sole interactive showcase, or reserve one dedicated GPU layout-and-glyph stress workbench route inside `prangri`?
3. Should legacy `/learn/play/<slug>/` routes redirect to each repo's `/learn/studio/` (single destination) or to a compact `/learn/` hub that links to the studio and pure-CSS drills?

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

