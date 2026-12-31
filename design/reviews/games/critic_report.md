# Stage 7 — Critic Review Report (`design/games.md`, FeatureRange `1..235`)

* **Target:** `design/games.md` (`FeatureRange`: lines `1..235`)
* **Standard:** `feature-spec-standard.md` + `AGENTS.md` §4 (ASD-STE100 Issue 9)
* **Reviewers:** `egm-design` (`D7-*`), `egm-structural` (`S7-*`), `egm-style` (`ST7-*`)
* **GoldfishContext:** `design/flagship.md`, `design/arcade.md`, `design/optics.md`, `design/venture.md`, `AGENTS.md`, `research/security.md`, `research/editor.md` (external `doi.org` URLs excluded)

---

## A. Design Critic Findings (`egm-design`)

* **D7-1 | Blocker | Lines 16–22, 45, 151–159** — Live `sharbh` defines `GAME_ID_LODE = 37` and `GAME_ID_ROVER = 38` (`38` flagship + `6` arcade = `44` routes, verified in `verify.rs:602-639` and `website.yml:514`). Also omits the 4th Vyuha repo (`mandrh`, `mn-flagship`/`mn-arcade` on `mandrh.dev/play/`). Generate retired slugs from `protocol.rs`/`routes.rs` and explicitly scope or exclude `mandrh`.
* **D7-2 | Blocker | Lines 155–159, 173, 228** — Phase 0 uses permanent HTTP `301`, breaking `<2 min` rollback because browsers/crawlers cache `301` indefinitely. Use temporary `302` (`Cache-Control: no-store` or short TTL) during Phase 0 soak; promote to `301` in Phase 2.
* **D7-3 | Blocker | Lines 151–159, 173–174, 224–228** — Missing `Risks & Mitigations` section (`feature-spec-standard.md`). Incomplete redirect spec: existing `/games/* -> /learn/play/:splat 301` chains to 2 hops unless replaced; `/learn/play/`, trailing-slash variants, Cloudflare `_redirects` caps, `outliner` in `PERSONA_TRACKS`, and deleted Shulni kata URLs are unaddressed.
* **D7-4 | Major | Line 149** — WebGL2 context-loss FSM (`Ready -> Lost -> Rebuilding -> Ready`) omits `Init`, `Degraded(Canvas2D)`, `Fatal`, `event.preventDefault()`, stale handle disposal, and retry bound (can loop infinitely).
* **D7-5 | Major | Lines 133–147** — Diagnostic JSON `log_excerpt` (`<= 512 B`) lacks PII/secret redaction, UTF-8-safe truncation, JSON escaping, closed failure-code enums, `null` for N/A `max_texture_size`/`frame_ms`, and `<textarea readonly>` clipboard fallback.
* **D7-6 | Major | Lines 145, 166–167** — Raising uniform `boot.js` cap to `6,144 B` weakens `srx-island`/`sn-island`'s existing `4,096 B` cap (`island.rs:17`, `verify.rs:24`), and `island.rs` bans `requestAnimationFrame`/`setInterval` (blocking `pn-island` `frame_ms` sampling).
* **D7-7 | Major | Lines 93, 128, 243** — `srx-island` hand-mirrors a subset of `baseline.cedar` (6 principals, 10 actions, 7 flags + `release-gate-0f-autonomy`). Claiming "exact `baseline.cedar` verdict" overstates parity, and putting `tests/policy_parity.rs` inside `tools/srx-island` drags `srx-policy`/`cedar-policy` into a zero-dependency crate.
* **D7-8 | Major | Lines 116, 153, 226** — `/contain/replay/*` intentionally uses `script-src 'self'; connect-src 'none'` (`routes.rs:26`). Blanket `script-src 'none'` claims for all non-WASM routes contradict `verify.rs`. Document the `/contain/replay/*` carve-out and SRI compensating control for `connect-src 'self'`.
* **D7-9 | Major | Lines 71, 180–182** — `Q1` ignores `sharbh`'s existing `ISLAND_WASM_GZIP_HARD_CAP = 122,880 B` (`120 KiB`), omits measured baselines, and misses a lazy-load stress-chunk option.
* **D7-10 | Major | Lines 72, 183–185** — `Q2` conflates `null` (`Option<usize>` `flagship_*` fields) with `0` (`usize` `arcade_*` fields) and omits `schema_version: 2 -> 3` bump in `manifest.rs`.
* **D7-11 | Major | Lines 73, 186–188** — `Q3` Option B (Playwright/Node) requires an `AGENTS.md` §1 exception; both options use SwiftShader on Linux runners (does not prove mobile GPU `context_lost` or `RGBM` fallback).
* **D7-12 | Major | Lines 163–169** — Crate-name denylist (`*-flagship*`, `*-arcade*`) does not prevent code copying under a new crate name; `<= 3` routes/repo conflicts with the 1-studio goal without rationale.
* **D7-13 | Nit | Lines 155, 252** — Verify `check_no_redirect_shadowing` vs `check_redirect_source_links` (`verify.rs:662`); `bench.rs` lists `srx-arcade-sys` only, not `srx-flagship-sys`.
* **D7-14 | Nit | Lines 33, 107, 169** — Missing quantitative thresholds in `CUJ 3` (contrast `>= 4.5:1`, `ΔE_OK >= 0.12`, stress counts) and undefined "wave" unit in `2-Wave Stop-Loss Cap`.
* **D7-15 | Nit | Lines 45, 196–219** — Clarify "over 100 sequential `curl` deploy checks" as Trinity-wide; link rejection rationales to ADR/discussion where applicable.

---

## B. Structural Review Findings (`egm-structural`)

Passing checks: sequential headings (`H1 -> H2 -> H3 -> H4`), required Sharbh doc header fields present, Mermaid `flowchart LR` valid syntax (quoted labels, no HTML/angle brackets), well-formed Markdown tables.

* **S7-1 | Blocker | Lines 8, 73, 186 (ref: 240, 244, 248)** — `ADR-0042` collision (`adr/0042-bootstrap.md` and `adr/0043-updater.md` already exist). Renumber to `adr/0044-studios.md`.
* **S7-2 | Major | Lines 1–235** — Missing required `## Risks & Mitigations` H2 section (`feature-spec-standard.md`). Also note absence of `AGENTS.md` §3 six analytical frameworks (add or record explicit waiver).
* **S7-3 | Major | Lines 71–75 vs 182–192** — Duplicated `Open Questions` vs `### 6. Unresolved Architectural Trade-Offs` with wording drift (`Q1` software+GPU/font tables, `Q2` tag vs cycle, `Q3` Linux runners). Consolidate into one section.
* **S7-4 | Major | Lines 18–24, 127, 166 (ref: 261, 265, 290, 307)** — Crate count lists 6 names for "12 game crates" (omits `-sys` crates); `*-island-sys` pairing unexplained for `#![forbid(unsafe_code)]` `srx-island`; `tools/srx-xtask` vs `crates/srx-xtask` path mismatch vs `AGENTS.md`.
* **S7-5 | Major | Lines 55, 58, 166–172, 192, 229** — Governance cap drift across `Goals`, `### 4.`, and `NFR` (`boot.js` conditional range, `<= 3` routes unjustified, `Q3` Option B `AGENTS.md` §1 conflict).
* **S7-6 | Major | Lines 111–123** — Mermaid topology routes all requests through `301 Redirect Table` and shows `SStudio --> SCore["srx-policy Parity Test"]` as a runtime edge. Split direct vs redirect edges, make parity dashed offline, and include retained pure-CSS drills / katas `01`–`15`.
* **S7-7 | Major | Lines 155–159, 178–180, 228 (ref: 250–311)** — Cross-repo CSP/routing asymmetry: only `sharbh`'s `/learn/play/:game/*` pattern listed; `/games*` aliases unclassified; `connect-src 'self'`/`worker-src 'none'` missing from `CUJ 4` and `### 3.`; `shulni`/`prangri` omit `llms.txt`/`PERSONA_TRACKS`/allowlist disposition.
* **S7-8 | Major | Lines 135–149** — Diagnostic JSON fence tagged `text` instead of `json`; `gpu_caps.backend` lacks `"none"`/`null` for non-GPU studios; `degraded_flags` lacks empty-array note; FSM lacks retry bound and `Failed` state.
* **S7-9 | Nit | Lines 27–36** — `Glossy BevelBox Ceiling` and `Cold Engineer Credibility Gate` unused in body; core acronyms undefined; `Trinity` vs `Trika` (`AGENTS.md` §3) vs `Vyuha`.
* **S7-10 | Nit | Lines 8–10, 54, 198, 204–222, 234** — Self-referential unlinked `6c4a55d84` snapshot; missing links in `References` and `Goals`; repeated `Cons` in `Reason for Rejection`; missing `srx:sync` markers for derived counts; orphaned `## Detailed Implementation Plan` heading at boundary line 234.

---

## C. Style & ASD-STE100 Findings (`egm-style`, FeatureRange `1..235`)

Total: **36 findings (1 Blocker, 30 Major, 5 Nit)**. Zero hits on banned filler verbs (`utilize`, `leverage`, `ensure`).

* **ST7-1 | Blocker | Line 85 (vs. line 46)** — Self-contradiction: CUJ 1 asserts `srx-island` verdict is `(verified identical to CedarPolicyEngine in host tests)`, while line 46 states those parity tests do not exist yet. Qualify as post-Phase-2 verification target and shorten from 37 words.
* **ST7-2..ST7-31 | Major (30 findings)** — Recurring ASD-STE100 Issue 9 violations across lines `16–232`:
  * **Sentence length (>25 descriptive / >20 procedural):** Lines `16, 41, 45, 54–58, 73, 85, 91, 97, 103, 135, 155, 180, 182, 200, 205, 211, 217, 223, 230–232` (up to 44 words and 5 chained instructions per sentence).
  * **`-ing` verb forms outside declared Technical Names:** `existing` (L16, 46, 129, 204), `Hosting` (L41), `proving` (L48, 217), `including` (L55), `pointing` (L103), `emitting` (L130, 180), `driving` (L155), `modifying` (L181), `Hardening` (L182), `parsing`/`expecting` (L190–191), `retiring`/`elevating` (L200), `keeping`/`solving`/`carrying`/`deleting` (L210–212, 222–223, 232).
  * **Passive voice:** Lines `74, 109, 162, 200, 206, 212, 218, 224`.
  * **Noun clusters (>3 words):** e.g., `sequential curl deploy checks` (L45), `headless browser CI checks`, `local zero-egress Diagnostic JSON export`, `host-side CedarPolicyEngine parity tests` (L46, 57), `built-in GPU layout and glyph stress mode` (L55), `interactive WASM studio crate pair` (L58), `hardcoded per-game route lists` (L155), `shared studio check contract` (L166).
  * **Controlled vocabulary drift & informal terms:** `Trinity` vs `Trika` (L16, 109, 168); `Promote` vs `Elevate` (L55, 200); `Quarantine` vs `Remove` (L181); `Programmer-art`, `Stop-Loss`, `maintenance drag`, `god-trait`, `reskinned`, `strip`, `flip`, `green`, `land`, `dead`, `headroom`, `creep`, `bloat`, `synth`, `docs`, `repo`, `vs`.
  * **Uncalibrated claims:** `in 30 seconds` (L41), `exact` (L91), `under two minutes` (L180, 232), `roughly 90%` (L211), `months of 3D art production` (L217), `small and fast` / `Mature` (L187, 194).
  * **Duplicated `Q1`–`Q3` prose:** Lines `71–75` vs `184–194`.
* **ST7-32..ST7-36 | Nit (5 findings)** — Mixed numeral/unit styles (`twelve`/`12`, `two`/`2`, `gzip`/`gz`, `zero`/`0`); `-ing` subheadings (`Handling`, `Routing`, `tightening`); metaphor `Airlock`; informal `repo` (L84); `where` for non-physical mode (L35); `sole` -> `only` (L24).
