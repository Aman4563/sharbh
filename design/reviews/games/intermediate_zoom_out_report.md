# Stage 8 — Intermediate Zoom Out Review Report (`design/games.md`)

* **Target:** `design/games.md` (full file, lines `1..336`)
* **Standard:** `zoom-out-standard.md`
* **Reviewer:** `egm-zoom-out` (`Z8-*`)
* **Inputs:** `design/games.md`, `zoom_out_report.md`, `comprehension_report.md`, `critic_report.md`, and `GoldfishContext`

---

## Summary Verdict

Do **not** fix all Stage 5–7 findings inside `design/games.md`. Doing so expands a game-crate deletion RFC into a multi-repo studio feature roadmap, a custom diagnostics/telemetry spec, a WebGL2 recovery FSM, and a new CI browser harness.

Cut `design/games.md` down to **pure retirement + redirects + CSP cleanup + existing cap preservation** (~180 lines). Fix the genuine structural blockers now, defer real studio/CI follow-ups to their owning repos/specs, and drop everything that only exists to support cut bloat.

---

## Executive Structural Recommendation

| Finding Cluster (Stage 5–7 IDs) | Disposition | Target Owner / Action |
| :--- | :--- | :--- |
| `ADR-0042` collision (`Z5-1`, `S7-1`) | **Do Now** | `design/games.md`: Renumber to `adr/0044-studios.md` or supersede `adr/0013-arcade.md` in place (`adr/0042-bootstrap.md` and `adr/0043-updater.md` already exist). |
| Stale game/route/repo counts & `-sys` omissions (`Z5-2`, `D7-1`, `C6-3`, `S7-4` partial, `C6-10`, `I5-3b`) | **Do Now** | `design/games.md`: Fix `sharbh` to 38 flagship + 6 arcade = 44 routes (`lode`, `rover`); list all `-sys` crates; explicitly exclude `mandrh` (with 1-line follow-up pointer) or add a separate repo section. |
| Permanent `301` vs `< 2 min` rollback (`I5-1`, `D7-2`) | **Do Now** | `design/games.md`: Emit temporary `302` (`Cache-Control: no-store` or short TTL) during de-index soak; promote to `301` only after crate deletion. |
| Redirect chaining/collisions & CSP carve-outs (`I5-3a`, `D7-3`, `D7-8`, `Z5-10`, `C6-11`, `S7-7`) | **Do Now** | `design/games.md`: Replace `/games/* -> /learn/play/:splat 301` so redirects stay 1 hop; enumerate retained live slugs under `/learn/play/*`; document `/contain/replay/*` (`script-src 'self'`) and `connect-src 'none'` on retired routes. |
| `srx-island` zero-dep / parity overclaim (`I5-2`, `C6-1`, `D7-7`, `ST7-1`) | **Do Now** | `design/games.md`: Describe `srx-island` accurately as a zero-dependency mirror and move parity tests to `crates/srx-policy/tests/` (separate PR). |
| Missing `Risks & Mitigations`, Mermaid fixes, `gh-pages`/term definitions (`D7-3`, `S7-2` partial, `S7-6`, `C6-2`, `C6-4`, `C6-5`, `C6-9` partial, `C6-12`, `S7-9`, `D7-13`, `D7-15`, `S7-10`) | **Do Now** | `design/games.md`: Add a compact 5-row `## Risks & Mitigations` table; fix Mermaid direct-vs-redirect and dashed offline-parity edges; introduce `gh-pages`; remove unused `Key Terms`; verify `verify.rs` names (`check_redirect_source_links`, `bench.rs`). |
| `BuildManifest` legacy fields / `Q2` & extra deploy-cycle wait (`Z5-6`, `D7-10`, `C6-7`, `I5-8` partial) | **Do Now (Simplify)** | `design/games.md`: Delete `Q2`, drop `arcade_*`/`flagship_*` keys directly in deletion commit (`schema_version` bump), and drop "one clean deploy cycle" crate retention. |
| `AGENTS.md` §3 baseline cleanup & `design/venture.md` / `design/portal.md` refs (`I5-8` partial) | **Defer** | Follow-up PR / `sharbh` Phase 2 deletion commit: update refs and run `cargo xtask docs sync`. |
| Studio feature upgrades: `srx-island` presets, `sn-island` presets/stack summary, `pn-island` GPU stress mode (`Z5-5`, `C6-8`, `D7-14`) | **Defer** | Separate per-repo designs/PRs in `sharbh`, `shulni`, and `prangri`. Remove from `design/games.md`. |
| Headless browser CI runner / `Q3` (`Z5-3`, `I5-5`, `D7-11`) | **Defer** | `ADR-0026` / `ADR-0028` (`cdp.rs` is deferred in `adr/README.md`). Remove `Q3`; keep HTTP/CSP/SRI `curl` checks and `cargo test`. |
| `shulni` katas `16`–`38` tombstones/redirects & test plans (`I5-3c`, `C6-9` partial) | **Defer** | `Tantrh/shulni` Phase 1 PR: add `301 -> /learn/` or tombstone notes and define `learn_core.rs` parity check command. |
| Diagnostic JSON schema, redaction, UTF-8 truncation, URL-fragment reproducer, WebGL2 context-loss FSM (`Z5-4`, `D7-4`, `D7-5`, `I5-4`, `S7-8`) | **Drop (from this doc)** | Not needed to retire game crates. Handle `pn-island` context loss locally inside `prangri` if/when WebGL2 stress mode is built. |
| `Q1` (`256 KiB -> 512 KiB` WASM), `boot.js` (`4,096 B -> 6,144 B`), lazy-loaded stress chunk, `<= 3` WASM routes/repo, `StudioMode` SLOC sub-budgets (`Z5-7`, `Z5-8`, `D7-6`, `D7-9`, `D7-12`, `I5-6`, `I5-7`, `C6-6`, `S7-5`) | **Drop** | Keep existing enforced caps (`122,880 B` WASM gz / `4,096 B` `boot.js` gz in `sharbh`; `307,200 B` in `shulni`); delete `Q1` and conditional range wording. |
| Six `AGENTS.md` §3 strategic frameworks (`S7-2` partial) | **Drop (Waive)** | Record 1-line waiver pointing to `design/venture.md` and `design/sharbh.md`. |
| Duplicate `Q1`–`Q3` prose (`Z5-9`, `S7-3`) | **Drop (Eliminated)** | Deleting `Q1`–`Q3` resolves duplication automatically. |
| Line-by-line ASD-STE100 rewrite (`ST7-2..ST7-36`, `C6-13`) | **Defer (Until After Cut)** | Cut out-of-scope sections first (~40% of document), then run one ASD-STE100 pass over surviving text. |

---

## Stage 8 Findings

* **Z8-1 | Blocker | Lines 8, 16–24, 93, 116, 129, 155–161, 180, 226–233** — Fix only the five genuine structural blockers now (`ADR-0042` collision, live route inventory + `mandrh` scope, `/games/*` 2-hop redirect + `/contain/replay/*` CSP carve-out, Phase 0 `302` rollback safety, `srx-island` zero-dependency mirror accuracy).
* **Z8-2 | Blocker | Lines 46–48, 55–57, 87–97, 128–151, 253–254, 271–272, 292–293, 300–304** — Cut bundled studio feature work (`Diagnostic JSON`, context-loss FSM, `pn-island` stress mode, `sn-island`/`srx-island` presets) into separate per-repo PRs.
* **Z8-3 | Major | Lines 56, 58, 73, 164–177, 186–188, 249, 257** — Do not loosen existing WASM/`boot.js`/route caps (`122,880 B` / `4,096 B` in `sharbh`) to fit cut features; delete `Q1`.
* **Z8-4 | Major | Lines 58, 75, 192–194, 260, 281, 305, 319** — Defer headless browser CI (`Q3`) to `ADR-0026`/`ADR-0028`.
* **Z8-5 | Major | Lines 57, 152–158, 167–171, 189–191, 248, 281** — Cut pre-GA migration ceremony (`Q2` and extra deploy-cycle wait); delete unused `BuildManifest` keys directly in the deletion commit.
* **Z8-6 | Major | Whole document (`S7-2`)** — Waive `AGENTS.md` §3 six strategic frameworks for this retirement doc; add a 5-row `## Risks & Mitigations` table instead.
* **Z8-7 | Major | Lines 8, 16–22, 180–182, 245–313** — Keep scope strictly to retiring `sharbh`, `shulni`, and `prangri` games; explicitly exclude `mandrh` (with follow-up pointer).
* **Z8-8 | Major | Lines 1–336** — Cut bloated sections first (~40%), then run one ASD-STE100 pass over surviving text (fix `ST7-1` immediately).
* **Z8-9 | Nit | Tool-path note (`S7-4` correction)** — Keep `tools/srx-xtask` (`Cargo.toml:61` and `AGENTS.md:13` both use `tools/srx-xtask`, not `crates/srx-xtask`).
