# Consolidated Goldfish Review Report — `design/games.md`

* **Target:** `design/games.md` (`FeatureRange`: lines `1..235`; `DetailedRange`: lines `236..336`)
* **Mode:** Uninterrupted Full Flow (Stages 5, 6, 7, 8, and 9; 10 fresh Goldfish reviewers; external `doi.org` URLs excluded)
* **Overall Verdict:** **BLOCK — RE-SCOPE TO PURE RETIREMENT, FIX 7 BLOCKERS, AND DEFER STUDIO FEATURES**
* **Stage Reports:**
  * Stage 5 (Initial Zoom Out & Inventive Catalyst): [zoom_out_report.md](./zoom_out_report.md)
  * Stage 6 (Comprehension Test): [comprehension_report.md](./comprehension_report.md)
  * Stage 7 (Critic Design, Structural, & Style): [critic_report.md](./critic_report.md)
  * Stage 8 (Intermediate Zoom Out): [intermediate_zoom_out_report.md](./intermediate_zoom_out_report.md)
  * Stage 9 (Implementation Readiness, Codebase Details, & Style): [implementation_readiness_report.md](./implementation_readiness_report.md)

---

## Executive Structural Recommendation (Stage 8)

Do **not** expand `design/games.md` to patch every studio/telemetry/CI finding inside this document. Cut `design/games.md` to **pure game-crate retirement + `302 -> 301` redirects + CSP cleanup + existing cap preservation** (~180 lines). Split out all studio feature additions into separate per-repo PRs.

| Disposition | Items | Target Owner / Action |
| :--- | :--- | :--- |
| **Do Now** | `ADR-0044` renumber, exact route/kata/repo inventory (`lode`, `rover`, `38` katas, `mandrh` out-of-scope note), Phase 0 `302 -> 301` soak, 1-hop redirects & `/contain/replay/*` CSP carve-out, `srx-island` zero-dep mirror wording, accurate `sharbh`/`shulni` file allowlists (`cli.rs`, `validate.rs`, `lib.rs`, `verify.rs`, `theme.rs`, `build_llms_txt`, workflows), 5-row `## Risks & Mitigations` table, Mermaid fix, ASD-STE100 pass after cut | `design/games.md` remediation PR |
| **Defer** | `srx-island` presets & `crates/srx-policy/tests/island_parity.rs`, `sn-island` presets/stack summary, `pn-island` GPU stress mode, `shulni` kata tombstone notes, `design/venture.md`/`design/portal.md` cleanup, `Q3` headless browser CI (`cdp.rs`) | Separate per-repo PRs; `ADR-0026`/`ADR-0028` for `cdp.rs` |
| **Drop** | Cross-Trinity 9-field Diagnostic JSON schema, WebGL2 context-loss FSM inside this doc, `Q1` (`256/512 KiB` cap hike), `boot.js` `6,144 B` cap hike, `Q2` zeroed-field retention, extra deploy-cycle crate hold, `<= 3` WASM route cap loosening, `AGENTS.md` §3 six strategic frameworks (1-line waiver) | Remove from `design/games.md` |

### Disposition of Open Questions (`Q1`–`Q3`)

* **`Q1` (`pn-island` WASM cap):** **Drop from this doc.** Keep existing enforced caps (`122,880 B` gz WASM / `4,096 B` gz `boot.js` in `sharbh` and local `prangri`; `307,200 B` gz WASM in `shulni`). Size any future `pn-island` GPU stress mode inside a dedicated `prangri` PR after measuring release bytes.
* **`Q2` (`BuildManifest` legacy fields):** **Resolved — delete immediately in the deletion commit** and bump `schema_version` (`2 -> 3` in `tools/srx-site/src/manifest.rs`) rather than keeping ambiguous `0`/`null` keys for unnamed consumers.
* **`Q3` (Headless browser CI runner):** **Defer to `ADR-0026`/`ADR-0028`.** `crates/srx-verify` has no `cdp.rs` yet, and Playwright/Node conflicts with `AGENTS.md` §1 pure-Rust tooling rules. Keep existing HTTP/CSP/SRI `curl` checks plus `cargo test` and `island.rs` static checks for retirement.

---

## Prioritized Action Items

### 🔴 Blockers (Must Fix Before Implementation)

1. **B1 — Resolve `ADR-0042` Collision:** Renumber `adr/0042-studios.md` to `adr/0044-studios.md` (or supersede `adr/0013-arcade.md` in place). `adr/0042-bootstrap.md` (`Proposed`) and `adr/0043-updater.md` (`Accepted`) already exist in `adr/README.md`.
2. **B2 — Fix Stale Route, Game, Kata, and Repo Inventory:**
   * `sharbh` serves **38 flagship** (adds `lode`, `rover`) + **6 arcade = 44 routes** (`build_llms_txt` emits all 38 flagship routes, not just `metro`/`vault`).
   * `shulni` serves **38 flagship** (`forge`..`slagrover`) + **6 arcade = 44 routes**, and `shulni/learn/katas.yaml` has **38 katas** (retire **23 katas**, `16`–`38`, ending at `38-crater-span-check`, not `16`–`37`).
   * List all 12 game crates explicitly including the 6 `*-sys` companions.
   * Explicitly declare `mandrh` (`Tantrh/mandrh`, 4th Vyuha repo) out of scope with a 1-line follow-up pointer, or add a full Section D.
   * Re-audit `Tantrh/prangri` `origin/main` directly before executing Section C (local submodule checkout is stale).
3. **B3 — Switch Phase 0 Redirects from `301` to `302` Until Crate Deletion:** Permanent HTTP `301` is cached indefinitely by browsers/crawlers, breaking `< 2 min` rollback. Emit temporary `302` (`Cache-Control: no-store` or short TTL) during Phase 0 soak, then promote to `301` once crates are deleted.
4. **B4 — Fix `srx-island` Zero-Dep / Parity Contradiction & Test Placement:** `tools/srx-island/Cargo.toml` is a standalone zero-dependency crate (`#![forbid(unsafe_code)]`). Stop claiming it executes `srx-policy` directly or placing `tests/policy_parity.rs` inside `tools/srx-island/`. Describe it accurately as a verified subset mirror, fix `CUJ 1` (`ST7-1`), and place host parity tests in `crates/srx-policy/tests/island_parity.rs` (separate PR).
5. **B5 — Fix Missing Coupling Sites & Wrong File Paths in `Detailed Implementation Plan`:**
   * Add `tools/srx-xtask/src/validate.rs` (`UNSAFE_DENY_ALLOWLIST` lists both `srx-arcade-sys` and `srx-flagship-sys`) and `tools/srx-xtask/src/lib.rs` (`pub mod arcade; pub mod flagship;`).
   * Move `--flagship-dir`/`--arcade-dir` removals to `tools/srx-site/src/cli.rs` and `shulni/crates/sn-site/src/cli.rs` (not `lib.rs`).
   * Document all omitted `tools/srx-site/src/verify.rs` and `routes.rs` couplings (`verify_website_headers_all`, `is_arcade_route`, `verify_{arcade,flagship}_script_tag`, `WalkAcc`, `verify_site_all`, `verify_corpus_propagation`, `check_redirect_source_links`, `build_gh_pages` calling `render_games_arcade`, `WEBSITE_HEADERS_BASE`, `UrlResolver`, `theme.rs` `ARCADE_CSS`/`ArcadeIntegrity`/`FlagshipAssets`, and `tools/srx-site/assets/{arcade,flagship}.css`).
6. **B6 — Eliminate 2-Hop Redirect Chains, Drill Collisions, and CSP Contradictions:** Repoint `/games` and `/games/*` (`sharbh`) and 12 `/play/*` aliases (`shulni`) directly to `/learn/` (not `/learn/play/:splat` or `/learn/<slug>/`); enumerate exact retained live slugs under `/learn/play/*`; explicitly carve out `/contain/replay/*` (`script-src 'self'; connect-src 'none'`); restore `connect-src 'none'` on retired routes.
7. **B7 — Cut Bundled Studio Features & Separate Phase 0 / 1 / 2 Allowlists:** Remove Diagnostic JSON schema, WebGL2 context-loss FSM, `pn-island` stress mode, `sn-island`/`srx-island` presets, and `Q1`–`Q3` from this doc. Partition remaining edits cleanly by Phase (with rollback steps for Phases 0, 1, and 2) and drop the extra "one clean deploy cycle" crate-hold ceremony if executing atomic pre-GA removal.

### 🟡 Majors (Fix in Remediation Pass)

8. **M1 — Add `## Risks & Mitigations` Table & Waive Strategic Frameworks:** Add a 5-row table (redirect caching/loops, live drill collisions, `verify.rs` regressions, `srx-island` parity scope, cross-repo skew) and record a 1-line waiver for `AGENTS.md` §3's six strategic frameworks linking to `design/venture.md`.
9. **M2 — Keep Existing Studio Caps Unchanged:** Do not raise `sharbh` caps (`122,880 B` gz WASM, `4,096 B` gz `boot.js`, `1 .js` + `1 .wasm`) or weaken them to `<= 3` WASM routes/repo. Note `shulni`'s current `307,200 B` (`300 KiB`) cap accurately.
10. **M3 — Fix Per-Workflow File Mappings:** `sharbh/pages.yml` has zero game refs (drop from list); `sharbh/ci.yml` checks `srx-arcade*` only (`docs.yml` checks both); `sharbh/website.yml` probes 38 flagship routes vs 32 build checks; `shulni/docs.yml` has no game jobs; `shulni/pages.yml` lists `crates/sn-arcade*` in `on.push.paths`.
11. **M4 — Fix `tdd.rs` / `bench.rs` / Stale UI Copy & `PRESETS` Bug:** Update `tdd.rs` and `crates/srx-verify/src/bench.rs` to reference `srx-arcade-sys` only (not `srx-flagship-sys`); update stale UI labels/links (`"Cookbook: Verify Docs, Citations, and Flagship Budgets"`, `"Launch 6 Arcade Labs"`, `render_home_micro_playground`, `render_games_arcade` sibling links); note pre-existing undefined `PRESETS[raw]` in `tools/srx-island/src/boot.rs` (separate fix PR).
12. **M5 — Fix Mermaid Diagram & Introduce `gh-pages` / Key Terms:** Split direct hub traffic vs `302/301` redirect traffic; make `CedarPolicyEngine` parity a dashed offline edge; include retained pure-CSS drills and katas `01`–`15`; introduce `gh-pages` before verification; define surviving terms/acronyms (`ADE`, `srxd`, `pn-sbc`, `CAS`, `CVD`, `CDP`, `kata`, `Trika` vs `Trinity`).
13. **M6 — Provide Exact Copy-Pasteable Verification Commands:** Replace placeholders with exact commands (e.g., `shulni`: `cargo xtask compiler studio-wasm --out target/island` + `sn-island-boot`), add `validate`, `version check`, `design check --strict`, `docs deferred-check`, `git ls-files '*.js'`, and `wasm32` Clippy, and clarify full vs spot-check `301` probes.
14. **M7 — Run One ASD-STE100 Copyedit Pass *After* Cutting Bloated Sections:** Fix sentence lengths (`<= 25` descriptive / `<= 20` procedural), remove `-ing` verb forms outside Technical Names, convert passive voice to active, trim `>3`-word noun clusters, remove uncalibrated claims (`in 30 seconds`, `under two minutes`, `roughly 90%`, `months`), and standardize removal verbs (`Remove`/`Delete`/`Do not emit`/`Update`).

### 🟢 Nits (Clean Up While Editing)

15. **N1** — Remove unused `Glossy BevelBox Ceiling` and `Cold Engineer Credibility Gate` terms (or align `BevelCube` naming).
16. **N2** — Use exact repo-relative path `tools/srx-site/scenarios/*.json`; note `tools/srx-xtask/src/main.rs` import and `print_usage()` cleanup; note `shulni/crates/sn-site/tests/integration.rs` `BuildOptions` struct literals; note `adr/README.md` auto-syncs via `cargo xtask docs sync`; keep `tools/srx-xtask` (do **not** change to `crates/srx-xtask`, per `Z8-9`).
17. **N3** — Unify numeral/unit style (`12`, `2`, `0`, `gzip`), replace `&` in headings with `and`, tag JSON fence `json` (if retained), link `6c4a55d84` and missing `References`/`Goals` links, and add `srx:sync` markers where tracked by `srx-docgen`.

---

## Traceability Matrix

| Action Item | Raw Stage Findings Mapped |
| :--- | :--- |
| **B1** (`ADR-0044` renumber) | `Z5-1`, `S7-1`, `R9-2`, `CD9-1`, `Z8-1` |
| **B2** (Stale counts, `lode`/`rover`, `38` katas, `mandrh`, `prangri`) | `Z5-2`, `I5-3b`, `C6-3`, `C6-10`, `D7-1`, `S7-4`, `CD9-2`, `CD9-3`, `CD9-4`, `CD9-15`, `Z8-1`, `Z8-7` |
| **B3** (`302 -> 301` rollback safety) | `I5-1`, `D7-2`, `Z8-1` |
| **B4** (`srx-island` zero-dep mirror & parity placement) | `I5-2`, `C6-1`, `D7-7`, `ST7-1`, `R9-3`, `Z5-5`, `Z8-1` |
| **B5** (Missing coupling sites & `cli.rs`/`validate.rs`) | `R9-5`, `CD9-5`, `CD9-6`, `CD9-7`, `CD9-11`, `Z5-8`, `D7-13` |
| **B6** (1-hop redirects, drill collisions, CSP carve-outs) | `I5-3a`, `I5-8b`, `C6-11`, `D7-3`, `D7-8`, `S7-7`, `Z5-10`, `CD9-8`, `CD9-12`, `Z8-1` |
| **B7** (Cut studio features, `Q1`–`Q3`, phase allowlists) | `Z5-3`, `Z5-4`, `Z5-5`, `Z5-6`, `Z5-9`, `I5-4`, `I5-5`, `I5-6`, `I5-7`, `C6-7`, `C6-8`, `D7-4`, `D7-5`, `D7-6`, `D7-9`, `D7-10`, `D7-11`, `S7-3`, `S7-8`, `R9-1`, `R9-4`, `R9-6`, `R9-7`, `Z8-2`, `Z8-3`, `Z8-4`, `Z8-5` |
| **M1** (`Risks & Mitigations` + framework waiver) | `D7-3`, `S7-2`, `Z8-6` |
| **M2** (Keep existing caps; `shulni` `300 KiB`) | `Z5-7`, `Z5-8`, `C6-6`, `D7-6`, `D7-9`, `D7-12`, `S7-5`, `R9-10`, `CD9-12`, `CD9-20`, `Z8-3` |
| **M3** (Per-workflow corrections) | `CD9-10`, `R9-5`, `C6-9` |
| **M4** (`tdd.rs`/`bench.rs`, stale copy, `PRESETS`) | `CD9-9`, `CD9-13`, `CD9-14`, `D7-13`, `R9-5`, `R9-6` |
| **M5** (Mermaid, `gh-pages`, undefined terms) | `C6-2`, `C6-4`, `C6-5`, `S7-6`, `S7-9`, `Z8-1` |
| **M6** (Exact verification commands & `xtask` gates) | `C6-9`, `R9-8`, `CD9-18`, `D7-14`, `D7-15` |
| **M7** (Post-cut ASD-STE100 pass) | `ST7-2..ST7-36`, `ST9-1..ST9-27`, `Z8-8` |
| **N1–N3** (Minor naming, paths, links, sync markers) | `C6-12`, `C6-13`, `S7-9`, `S7-10`, `R9-9`, `CD9-16`, `CD9-17`, `CD9-19`, `I5-3c`, `I5-8a`, `I5-8c`, `Z8-9` |
