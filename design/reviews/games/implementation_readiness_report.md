# Stage 9 — Implementation Readiness, Codebase Details & Style Report (`design/games.md`, DetailedRange `236..336`)

* **Target:** `design/games.md` (`DetailedRange`: lines `236..336`; context: `1..235`)
* **Standard:** `implementation-readiness-standard.md` + `AGENTS.md` §4 (ASD-STE100 Issue 9)
* **Reviewers:** `egm-implementation-readiness` (`R9-*`), `egm-codebase-details` (`CD9-*`), `egm-style` (`ST9-*`)
* **Verdict:** **FAIL — Not Implementation-Ready** (cannot execute Phases 0–2 across all three repositories without resolving `ADR-0042` collision, `Q1`–`Q3`, inventory drift, and omitted/inaccurate file paths).

---

## A. Implementation Readiness Findings (`egm-implementation-readiness`)

* **R9-1 | Blocker | Lines 242–244, 257–259, 269–271, 293–295, 305–307, 311–313, 321** — Unresolved `Q1`, `Q2`, `Q3` and open `boot.js` cap (`4,096 B` vs `6,144 B`) block Phase 2 implementation and CI authoring. Lock single values and exact schema/workflow deltas before execution.
* **R9-2 | Blocker | Lines 242–244, 247, 250** — `adr/0042-studios.md` collides with existing `adr/0042-bootstrap.md` (and `adr/0043-updater.md`). Renumber to `adr/0044-studios.md`.
* **R9-3 | Blocker | Lines 260–262, 319** — `tools/srx-island/tests/policy_parity.rs` has an unspecified dependency boundary (`tools/srx-island` is a standalone zero-dep workspace; `srx-policy` lives in root workspace). Place parity test under `crates/srx-policy/tests/island_parity.rs` (keeping `srx-island` zero-dep), specify scalar-to-Cedar mapping matrix, `release-gate-0f-autonomy` handling, and verdict vs rule-ID assertion mode.
* **R9-4 | Blocker | Lines 240–313** — Phase boundaries, cross-repo ordering, Phase 0 `--arcade-dir`/`--flagship-dir` compatibility, "one clean deploy cycle" exit criterion, and Phase 1 / Phase 2 rollback procedures are missing or mixed inside single bullet items.
* **R9-5 | Major | Lines 251–271** — `sharbh` allowlist inaccuracies: omits `tools/srx-site/src/cli.rs` (flag definitions), `tools/srx-xtask/src/lib.rs` (`pub mod arcade; pub mod flagship;`), `ARCADE_CSS`/`ArcadeIntegrity`/`FlagshipAssets` in `theme.rs`, `tools/srx-site/assets/{arcade,flagship}.css`, `validate.rs` (`UNSAFE_DENY_ALLOWLIST`), `non_arcade_*` in `manifest.rs`, `/learn/play/` redirect rule, and exact `docs.yml`/`website.yml` jobs. Erroneously lists `pages.yml` (zero game refs) and `srx-flagship-sys` in `tdd.rs`/`bench.rs` (only `srx-arcade-sys` is there).
* **R9-6 | Major | Lines 260–262, 284–286, 302–304** — Diagnostic JSON lacks `build_sha`/`wasm_sha256_prefix` source, `"none"` backend for CPU-only studios, idle `frame_ms` value, DOM IDs/HTML/CSS wiring, and fix for undefined `PRESETS` in `tools/srx-island/src/boot.rs`.
* **R9-7 | Major | Lines 273–313** — `shulni`/`prangri` submodules are unverified in the review worktree; plan omits exact legacy redirect slug lists, `sn-island` preset/byte-summary format, and `pn-island` stress workloads/context-loss transition table.
* **R9-8 | Major | Lines 315–321** — Verification Plan uses placeholder commands (`repo-equivalent studio check`), omits exact `sn-xtask`/`pn-xtask` commands, omits SLOC counting rules, conflicts on full 125 vs spot-check `301` probes, and omits `validate`, `version check`, `design check --strict`, `docs deferred-check`, `git ls-files '*.js'`, and `wasm32` Clippy.
* **R9-9 | Nit | Lines 245–256** — `adr/README.md` is auto-synced via `cargo xtask docs sync`; locate `verify_corpus_propagation`; specify exact replacement `PERSONA_TRACKS` entries in `learn.rs`.
* **R9-10 | Nit | Lines 260–262, 302–304** — Reconcile `island.rs` banned `requestAnimationFrame`/`setInterval` check with `pn-island` stress-mode animation loop.

---

## B. Codebase Details Audit (`egm-codebase-details`)

* **CD9-1 | Blocker | Lines 242, 246, 249** — `adr/0042-studios.md` collides with `adr/0042-bootstrap.md` and `adr/0043-updater.md`. Renumber to `adr/0044-studios.md`.
* **CD9-2 | Blocker | Line 252** — `tools/srx-site/src/routes.rs` (`build_llms_txt`) emits **all 38** flagship routes (`/learn/play/metro/`..`/learn/play/rover/`), not only `metro` and `vault`.
* **CD9-3 | Blocker | Lines 274, 286** — `shulni` has `6` arcade + **`38` flagship = `44` routes** (`forge`..`slagrover`), not `42`. `sharbh` also has `6` arcade + **`38` flagship = `44` routes**, not `42`.
* **CD9-4 | Blocker | Line 278** — `shulni/learn/katas.yaml` contains **38 katas** ending with `38-crater-span-check` (retire **23 katas**, `16`–`38`, not `22` / `16`–`37`).
* **CD9-5 | Blocker | Lines 264–267** — Section A omits `tools/srx-xtask/src/validate.rs` (`UNSAFE_DENY_ALLOWLIST` with both `srx-arcade-sys` and `srx-flagship-sys`) and `tools/srx-xtask/src/lib.rs` (`pub mod arcade; pub mod flagship;`).
* **CD9-6 | Blocker | Lines 258, 274** — `--flagship-dir` and `--arcade-dir` CLI flags/structs live in `tools/srx-site/src/cli.rs` (and `shulni/crates/sn-site/src/cli.rs`), not `lib.rs`.
* **CD9-7 | Blocker | Lines 252, 255, 258** — Omitted verifier/`gh-pages` couplings in `tools/srx-site/src/`: `verify_website_headers_all`, `is_arcade_route`, `verify_{arcade,flagship}_script_tag`, `WalkAcc`, `verify_site_all`, `verify_corpus_propagation` (requires `scenarios/*.json` to emit `learn/play/{slug}/` and `games/{slug}/`), `check_redirect_source_links` (rejects `<a href>` to `301` sources), and `build_gh_pages` calling `render_games_arcade`.
* **CD9-8 | Major | Line 252** — `WEBSITE_REDIRECTS` only has `/games` and `/games/* -> /learn/play/:splat 301` (no per-slug `/learn/play/<slug>/*` entries exist). Must repoint `/games*` directly to `/learn/ 301`, add `/learn/play/` redirects, strip `/assets/{flagship/*,arcade.*,flagship.*}` from `WEBSITE_HEADERS_BASE`, and update `website_headers_mark_hashed_css_stems_immutable`.
* **CD9-9 | Major | Line 264** — `tdd.rs` (`TIER2_CRATES`) and `crates/srx-verify/src/bench.rs` (`ALLOWED_UNSAFE_LEAF_CRATES`) list **`srx-arcade-sys` only**, not `srx-flagship-sys` (also update `tdd.rs` `10`-crate comment to `9`).
* **CD9-10 | Major | Lines 269, 286** — Per-workflow mismatches: `sharbh/pages.yml` has zero game refs; `sharbh/ci.yml` checks `srx-arcade*` only (`docs.yml` has both); `sharbh/website.yml` probes 38 flagship routes while build check lists 32; `shulni/docs.yml` has no game jobs; `shulni/pages.yml` lists `crates/sn-arcade*` in `on.push.paths`.
* **CD9-11 | Major | Line 255** — Omitted symbols in `theme.rs` (`ARCADE_CSS`, `ArcadeIntegrity`, `FlagshipAssets`, `write_theme_and_assets`) and `routes.rs` (`UrlResolver` fields/builders, `arcade_game_id`, `flagship_game_id`, `render_website_headers`).
* **CD9-12 | Major | Lines 274, 282** — `shulni` `WEBSITE_REDIRECTS` has 12 `/play/* -> /learn/<slug>/` entries (2-hop hazard); `sn-site/src/lib.rs` embeds `FLAGSHIP_CSS`; `sn-site/src/verify.rs` sets **`ISLAND_WASM_GZIP_HARD_CAP = 307_200` (`300 KiB`)**, vs `122_880` (`120 KiB`) in `sharbh` and local `prangri`.
* **CD9-13 | Major | Lines 252, 255** — Stale UI copy/links: `"Cookbook: Verify Docs, Citations, and Flagship Budgets"` (`routes.rs`), `"Launch 6 Arcade Labs"` (`render_policy_studio_page`), `render_home_micro_playground` links to `/learn/play/{cedar,tokens,undo}/`, and `render_games_arcade` sibling arcade links (`shulni.dev`, `prangri.dev`, `mandrh.dev`).
* **CD9-14 | Major | Line 261** — Pre-existing bug in `tools/srx-island/src/boot.rs`: `STUDIO_BOOT_JS` references undefined `PRESETS[raw]`.
* **CD9-15 | Major | Lines 290–303** — Local `prangri/` checkout is stale (lacks `pn-flagship*` and `pn-island/src/paint.rs`); re-audit `Tantrh/prangri` `origin/main` directly before executing Section C.
* **CD9-16 | Nit | Line 255** — Use `tools/srx-site/scenarios/*.json`, not `scenarios/*.json`.
* **CD9-17 | Nit | Line 264** — Include `use srx_xtask::{..., arcade, flagship, ...}` and `print_usage()` cleanup in `tools/srx-xtask/src/main.rs`.
* **CD9-18 | Nit | Line 325** — `shulni/crates/sn-xtask/src/main.rs` has no `island` subcommand; `website.yml` runs `cargo xtask compiler studio-wasm --out target/island` + `sn-island-boot`.
* **CD9-19 | Nit | Lines 274–276** — Update `BuildOptions` struct literals (`arcade_dir`, `flagship_dir`) in `shulni/crates/sn-site/tests/integration.rs`.
* **CD9-20 | Nit | Line 230** — Current `boot.js` caps in code are `4_096 B` (`ISLAND`, `ARCADE`) and `12_288 B` (`FLAGSHIP`); `6_144 B` does not exist in code.

---

## C. Style & ASD-STE100 Audit (`egm-style`, DetailedRange `236..336`)

Total: **27 findings (0 Blocker, 24 Major, 3 Nit)**. Zero hits on glossary `banned_terms`.

* **ST9-1..ST9-25 | Major (24 findings)** — Procedural sentences exceed 20 words and pack 3–5 instructions across lines `244, 247, 253, 256, 259, 262, 265, 271, 276, 285, 288, 294, 299, 302, 305, 311, 316, 317, 319`; `-ing` verb forms outside Technical Names (`hardening`, `numbering`, `rendering`, `staging`, `asserting`, `emitting`, `keeping`, `preserving`, `handling`, `Grounding`, `removing`, `restoring`, `pacing`); 4-word noun clusters (`headless CI runner decision`, `host-side parity verification`, `interactive WASM route cap`, `studio SLOC/route cap check`, `stack-frame byte summary output`); vague phrases (`one clean deploy cycle`, `repo-equivalent studio check`, `stress mode bounds`, `non-blank render`); unresolved `Q1`–`Q3` placeholders.
* **ST9-4, ST9-17, ST9-26, ST9-27 | Nit (3–4 items)** — Split multi-instruction edits, replace `&` in headings with `and`, standardize removal/edit verbs (`Remove` / `Delete` / `Do not emit` / `Update`), fix `SRI integrity` redundancy and `pixel-diff` abbreviation.
