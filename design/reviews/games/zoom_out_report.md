# Stage 5 — Initial Zoom Out & Inventive Catalyst Report (`design/games.md`)

* **Target:** `design/games.md` (full file, lines `1..336`)
* **Standard:** `zoom-out-standard.md`
* **Reviewers:** `egm-zoom-out` (`Z5-*`), `egm-inventive-catalyst` (`I5-*`)
* **GoldfishContext:** `design/flagship.md`, `design/arcade.md`, `design/optics.md`, `design/venture.md`, `AGENTS.md`, `research/security.md`, `research/editor.md` (external `doi.org` URLs excluded)

---

## Summary Verdict

The core direction (retire the WebGL2 arcade/flagship crates and keep the `*-island` real-engine studios) is sound. The document is **not ready** due to an `ADR-0042` number collision, stale cross-repo route/game counts (omitting `lode`, `rover`, and the 4th Vyuha repo `mandrh`), permanent `301` redirects conflicting with fast rollback, and substantial scope creep bundled onto a code-deletion change.

---

## A. Initial Zoom Out Findings (`egm-zoom-out`)

* **Z5-1 | Blocker | Lines 8, 56, 167, 227, 231, 235** — `ADR-0042` collision: `adr/0042-bootstrap.md` (`Proposed`) and `adr/0043-updater.md` (`Accepted`) already occupy `0042` and `0043`. Either supersede `adr/0013-arcade.md` in place or renumber to `adr/0044-studios.md`.
* **Z5-2 | Blocker | Lines 16–24, 42, 180–185, 210–217, 265–305** — Stale inventory: `sharbh` serves **38** flagship titles (adds `lode`, `rover` beyond `raid`) + 6 arcade = **44** routes (not `42`). Also omits `mandrh` (`Tantrh/mandrh`, `mn-flagship`/`mn-arcade` on `mandrh.dev/play/`), documented in `design/flagship.md` and `AGENTS.md`. Re-audit exact live counts per repo and explicitly include or exclude `mandrh`.
* **Z5-3 | Major | Lines 58, 172–177, 260, 281, 305, 319** — `Q3` Option A proposes a nonexistent `srx-verify` CDP harness (`cdp.rs` is deferred in `adr/README.md`), while Option B (Playwright/Node) conflicts with `AGENTS.md` pure-Rust automation. Defer browser smoke checks to `ADR-0026`/`ADR-0028` and keep HTTP/CSP/SRI `curl` checks plus `cargo test` and existing `island.rs` static checks.
* **Z5-4 | Major | Lines 46, 56, 99–121, 146, 253, 271, 292, 300, 302** — YAGNI telemetry: a 9-field Diagnostic JSON schema and WebGL2 context-loss state machine are applied across non-GPU studios (`srx-island` has no WebGL2 or frame loop and already has `#studio-copy`/`#studio-status`), then used to justify raising `boot.js` from `4,096 B` to `6,144 B`. Keep `4,096 B` on non-GPU studios and handle `pn-island` context loss locally in `prangri`.
* **Z5-5 | Major | Lines 39–40, 47, 56, 67, 87–88, 95–96, 136–148, 253, 271, 292, 300** — Scope creep: bundles five unrelated studio feature additions onto game deletion and puts `tools/srx-island/tests/policy_parity.rs` inside a standalone zero-dependency crate (dragging `srx-policy`/`cedar-policy` in). Split into (a) pure deletion + redirects, and (b) separate per-repo studio PRs with parity tests under `crates/srx-policy/tests/`.
* **Z5-6 | Major | Lines 57, 152–158, 167–171, 248, 281, 305** — Excess pre-GA migration ceremony: at `VERSION = 0.0.1`, holding dead game crates for "one clean deploy cycle" and keeping zeroed `BuildManifest` keys for unnamed consumers is unnecessary. Use one atomic retirement commit per repo and drop `arcade_*`/`flagship_*` keys unless a real consumer is named.
* **Z5-7 | Major | Lines 29–30, 47, 138–149, 248, 292** — `tools/srx-site/src/verify.rs` already enforces `1 .js` and `1 .wasm` under `assets/islands/` plus `122,880 B` WASM / `4,096 B` `boot.js` caps. Proposing `<= 3` WASM routes/repo loosens the current gate. Also omits `/contain/replay/` (JS-only route) and mixes non-automatable human rules into the `xtask` table.
* **Z5-8 | Major | Lines 56, 164, 249, 257** — Baseline drift: `Q1` assumes a `256 KiB` studio cap, whereas `sharbh` enforces `122,880 B` (`120 KiB`) in `island.rs` and `verify.rs`. Also asks to add already-existing `boot.js` checks and cites `tdd.rs` instead of `validate.rs` for `UNSAFE_DENY_ALLOWLIST`.
* **Z5-9 | Nit | Lines 54–58, 162–177** — `Q1`–`Q3` are duplicated in `Open Questions` and `Technical Plan §6`. Keep one section.
* **Z5-10 | Nit | Lines 128–132, 241, 268, 297** — Use prefix wildcard redirects where the path segment contains only retired games; keep explicit per-slug entries only where live drills share the prefix.

---

## B. Inventive Catalyst Findings (`egm-inventive-catalyst`)

* **I5-1 | Blocker | Lines 158–161, 180, 233** — Contradiction: Phase 0 emits permanent HTTP `301` while claiming `<2 min` rollback. Once browsers cache `301`, server rollback cannot restore game URLs. Resolution: emit temporary HTTP `302` (`Cache-Control: no-store` or `max-age=300`) during Phase 0; promote to `301` in Phase 2 after soak and crate deletion.
* **I5-2 | Blocker | Lines 30, 57, 129, 257** — Contradiction: Domain Proof Gate requires executing a real repository crate, yet `srx-island` has zero Cargo dependencies (a hand-mirrored subset of `baseline.cedar`). Resolution: either extract a `no_std`/zero-dep decision kernel from `srx-policy` or label `srx-island` as a verified subset mirror generated from `baseline.cedar` via `xtask` with differential property tests.
* **I5-3 | Major | Lines 8, 18–22, 129, 158–161, 181, 245, 273** — Coupled conflicts: (a) `/learn/play/<slug>/* -> /learn/ 301` collides with retained pure-CSS drills at `/learn/play/{cedar,undo,tokens,lattice}/`; (b) omits `mandrh` while superseding `design/flagship.md`; (c) deletes Shulni katas without deep-link tombstones/redirects. Resolution: drive live and retired routes from one YAML manifest proving zero collisions, explicitly scope or exclude `mandrh`, and emit `301 -> /learn/` or tombstone notes for deleted katas.
* **I5-4 | Major | Lines 67, 135–148, 231** — Contradiction: manual Copy Diagnostic JSON fails when `boot.js` throws before UI init or clipboard API is denied, and free-form `log_excerpt` (`<= 512 B`) can truncate UTF-8 or leak user `.sn` snippets/paths. Resolution: pre-render a static error container with top-level error trap and `<textarea readonly>` fallback; replace `log_excerpt` with typed enum/integer fields plus a stateless URL-fragment reproducer.
* **I5-5 | Major | Lines 75, 175, 192–194, 263, 321** — Contradiction: `Q3` forces a false choice between unpinned runner Chrome vs Node/Playwright CI, and runs post-deploy. Resolution: split into (1) deterministic host-side offscreen checks in PR CI (zero browser/Node), and (2) optional minimal pure-Rust CDP/WebDriver against digest-pinned Chromium+SwiftShader pre-deploy against local `dist/`.
* **I5-6 | Major | Lines 73, 131, 151, 173–174, 186–188** — Contradiction: bundling `pn-island` GPU stress mode into initial `.wasm` penalizes cold loads and pressures `256 KiB -> 512 KiB`, while diagnostic UI pressures `boot.js` (`4,096 B -> 6,144 B`). Resolution: measure release bytes first, keep `120–256 KiB` initial `.wasm`, generate stress glyphs procedurally or lazy-load stress `.wasm` on click, and keep diagnostic formatting inside WASM/static HTML.
* **I5-7 | Major | Lines 58, 129–131, 170–176** — Contradiction: single `1`-crate-pair cap encourages monolith accumulation inside `*-island` (`optical_encode`/`optical_decode`, `evaluate_vault`, GPU stress). Resolution: enforce internal `StudioMode` module SLOC sub-budgets (`core <= 2,000`, optional mode `<= 1,000`, `-sys <= 200`) and verify every mode links to a real crate.
* **I5-8 | Nit | Lines 74, 157, 189–191, 231, 245–263** — Pre-GA dead JSON fields (`Q2`) should be deleted with `schema_version` bump (`2 -> 3`); explicitly restore `connect-src 'none'` on non-studio/retired routes; add `design/venture.md` and `design/portal.md` cleanup to Section A.
