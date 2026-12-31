# ADR-0047: Retire WebGL2 Game Crates and Retain Pure-Rust Island Studios

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** `2026-12-31`
* **Scope:** `Trika` web portals (`sharbh`, `shulni`, `prangri`), `tools/srx-site`, `tools/srx-island`, `crates/sn-island`, `crates/pn-island`, and Phase `0`–`2` retirement of `*-flagship*` and `*-arcade*` crates (supersedes `adr/0013-arcade.md`, `design/flagship.md`, `design/arcade.md`, and `design/optics.md`)

## Context

On `origin/main`, `12` excluded WebAssembly game crates serve browser game routes across `sharbh` (`39` flagship routes plus `6` arcade wrappers), `shulni` (`38` flagship plus `6` arcade), and `prangri` (`38` flagship plus `6` arcade).
None of those crates execute `srxd`, `srx-policy`, `srx-sn`, or `pn-sbc`.
They widen `'wasm-unsafe-eval'` CSP rules across more than `130` URLs and add heavy CI probe cost at `VERSION = 0.0.1`.

`adr/0042-bootstrap.md`, `adr/0043-updater.md`, `adr/0044-multica.md`, `adr/0045-attention.md`, and `adr/0046-ingress.md` already occupy numbers `0042` through `0046`.
This decision therefore takes `ADR-0047`.

See [design/games.md](../design/games.md) for the full retirement plan, inventory, and Phase `0`–`2` allowlists.

## Decision

1. **Retire all `*-flagship*` and `*-arcade*` crates:** Remove all `12` excluded WebAssembly game crates across `sharbh`, `shulni`, and `prangri` after Phase `0` redirect soak and Phase `1` cleanup.
2. **Keep one pure-Rust `*-island` studio per repository:** Keep `/learn/studio/` (`tools/srx-island` in `sharbh`, `crates/sn-island` in `shulni`) and `/play/studio/` (`crates/pn-island` in `prangri`) at `0 Hz` idle. Do not loosen existing byte caps (`122,880 B` gzip WASM and `4,096 B` gzip `boot.js` in `sharbh` and `prangri`; `307,200 B` gzip WASM and `4,096 B` gzip `boot.js` in `shulni`).
3. **Preserve real educational assets:** Keep `sharbh` pure-CSS drills (`/learn/play/{cedar,editor,lattice,outliner,swarm,tokens,undo,voice}/`) live at `0 B` JS (`script-src 'none'`), keep `/contain/replay/*` (`script-src 'self'; connect-src 'none'`), and keep `shulni` and `prangri` katas `01` through `15`.
4. **Use `1`-hop `302` redirects in Phase `0`:** Redirect `sharbh` `/games`, `/games/*`, and all `39` flagship routes (`metro` through `heli`) directly to `/learn/` with HTTP `302`. Promote redirects to HTTP `301` in Phase `1` after link and verifier cleanup.
5. **Restore strict CSP defaults:** Remove `'wasm-unsafe-eval'` from `/learn/play/:game/*` and retired game paths. Keep `'wasm-unsafe-eval'` only on `/learn/studio/*` (`sharbh`, `shulni`) and `/play/studio/*` (`prangri`).
6. **Keep `srx-island` mirror wording accurate:** `tools/srx-island` is a standalone zero-dependency crate (`#![forbid(unsafe_code)]`) with a subset mirror of `baseline.cedar`. Add host parity tests in `crates/srx-policy/tests/island_parity.rs` in a separate PR.
7. **Keep `Tantrh/mandrh` separate:** Retire `Tantrh/mandrh` game crates in a separate follow-up PR in that repository.

## Consequences

* Phase `0` keeps game crates and CLI flags compilable so rollback requires only one `git revert` with zero browser `301` cache lock-in.
* Retired routes return `script-src 'none'; connect-src 'none'` and zero `404` responses.
* Core `v0.1.0` work avoids game-crate shader, asset, and CI probe drag.
* `ADR-0013` and the three game design docs remain on disk and change to `Status: Superseded` in Phase `2`.

## Verification

* `cargo xtask docs sync && cargo xtask docs check && cargo xtask research check`.
* `cargo test --manifest-path tools/srx-site/Cargo.toml` and `cargo clippy --manifest-path tools/srx-site/Cargo.toml --all-targets -- -D warnings`.
* `cargo xtask island check` and `cargo xtask site build --target website --mode slim --repo . --out target/phase0-site --origin https://sharbh.dev --base-path / --enable-replay`.
* Post-deploy `website.yml` checks HTTP `302` and `Location: /learn/` on `/games/` and all `39` flagship routes, HTTP `200` with `script-src 'none'` on the `6` drill routes, and HTTP `200` with `script-src 'self' 'wasm-unsafe-eval'` on `/learn/studio/`.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Decision |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` policy semantics ground `srx-island` subset rules and the deferred host parity test. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder least privilege supports removal of `12` unused game crates and `script-src 'none'`. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `adopt` | [editor](../research/editor.md) | Miller response-time bounds ground fast studio feedback and `0 Hz` idle pacing. |
| [`10.1109/tvcg.2009.113`](https://doi.org/10.1109/tvcg.2009.113) | `adopt` | [editor](../research/editor.md) | Machado CVD matrices ground color-vision-deficiency checks inside `pn-island`. |
