# ADR-0034: Five-Layer Monotonic Architecture and Lean v0.1.0 Reslice

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-27`
* **Amends:** [ADR-0002](./0002-crdt.md), [ADR-0019](./0019-licensing.md), [ADR-0029](./0029-ptc.md), [ADR-0033](./0033-mandrh.md)
* **Amended by:** [ADR-0040](./0040-convergence.md)
* **Scope:** Five-layer monotonic crate topology (`L0`–`L4`), lean `v0.1.0` `21`-crate core (`CUJ 1`), `#![no_std]` Unicode guard unification in `srx-proto`, `srx-sys` Unix flag exports, `cargo xtask arch check` ratchet, and global `deny.toml` bans for `biscuit-auth`, `difftastic`, and `aya-ebpf`.

> **Amendment Notice (`2026-12-29`):** [ADR-0040](./0040-convergence.md) amends Decision #2 so `v0.1.0` ships all `44` workspace crates (`21 + 8 + 5 + 10 = 44`) through lazy `L2`–`L4` workers (`srxd <50 MiB` idle RSS). Decision #1 (`L0`–`L4` DAG, `0` upward edges) and `CUJ 1` `ADEMark` receipts stay intact. The historical record body below remains unchanged.

## Context

At `origin/main`, the workspace contains `44` member crates across `design/roadmap.md`, `17` excluded `crates/srx-*` crates, and `0` published `ADEMark` receipts at `VERSION = 0.0.1`. Upward dependencies couple `L0` (`srxd`) and `L1` (`srx`, `srx-tui`) to `L2`–`L4` crates, duplicate Unicode bidi and invisible-format checks diverge across `12` runtime crates, and `ADR-0033` is already assigned to [ADR-0033](./0033-mandrh.md).

## Decision

1. **Five-layer monotonic topology (`L0`–`L4`):** Assign all `44` workspace members to one exact layer (`L0` = `11`, `L1` = `10`, `L2` = `8`, `L3` = `5`, `L4` = `10`) per [design/rings.md](../design/rings.md). Wave 6 moves `srx-design` (`L2` to `L4`) and `srx-drive` (`L3` to `L4`) after `srx-ui` migrates to `srx-kernel::design`. Keep Track B (`./shulni`, `./prangri`) and excluded `tools/` crates outside Track A per [ADR-0009](./0009-shulini.md).
2. **Lean `v0.1.0` reslice (`CUJ 1` only):** Narrow `v0.1.0` to the `21` crates in `L0` and `L1`. Wave 5 places pure headless `srx-editor`, `srx-icons`, and `srx-kit` in `L1` because they carry zero `L2+` or forbidden dependencies. This choice keeps `50k+` lines out of `L0` and avoids IPC latency on interactive TUI frames. Defer `CUJ 2` (`srx-dream`, `srx-oracle`, `pass@k`, `ATIF+`), `CUJ 3` (`srx-room`, `srx-collab`), and `CUJ 4` (`WASI 0.3` extensions) until `v0.1.0` publishes signed receipts.
3. **Unified `#![no_std]` Unicode guards and `srx-sys` flags:** Place canonical `is_bidi_override`, `is_invisible_format`, and `is_invisible_or_control` in `#![no_std]` `srx-proto::unicode` and migrate all `12` duplicate runtime crates. Export `UNIX_O_NOFOLLOW` and `UNIX_O_NONBLOCK` from `srx-sys` without coupling `srx-sys` to `srx-proto`.
4. **Strict `cargo xtask arch check` gate:** Enforce `L_i -> L_j` (`j <= i`) over `[dependencies]` and `[target.*.dependencies]` in zero-dependency `crates/srx-xtask/src/arch.rs`. Reject any upward edge, stale ratchet entry, unmapped member, or `L0`/`L1` dependency on `ort`, `aya`, `aya-ebpf`, `biscuit-auth`, `difftastic`, or `librqbit`. Wave 6 replaces the `srx-webview -> srx-font` dependency with an inline pure-Rust ASCII SFNT fallback. `LEGACY_UPWARD_RATCHET` is now empty, and `cargo xtask arch check --strict` passes with `0` upward edges.
5. **Global license and link bans:** Add `biscuit-auth`, `difftastic`, and `aya-ebpf` to `deny.toml` alongside `librqbit`. Keep `ort` out of global `deny.toml` bans because `L4` `srx-onnx` uses it; `arch.rs` blocks `ort` from `L0` and `L1`.

## Consequences

### Positive

* Every `L0`/`L1` crate compiles against one canonical `#![no_std]` Unicode security table.
* CI blocks new upward layer edges and unapproved `L0`/`L1` dependencies immediately with zero external tooling.
* Wave 6 clears all `21` baseline upward edges, so `cargo xtask arch check --strict` passes in CI.
* Phase 1 runtime work proceeds without waiting on parallel Track H dossier, research, or `tools/` relocation churn.

### Negative

* `srx-webview` embeds a compact ASCII-only SFNT fallback font until `srx-font` moves into `tools/`.
* `srx-dream`, `srx-oracle`, `srx-room`, and `WASI 0.3` UI Cards wait for `CUJ 1` benchmark receipts before `v0.1.0` exit.

## Alternatives Considered

* **Enforce `--strict` immediately in Phase 0A:** Rejected because severing `21` edges across `srxd`, `srx`, `srx-tui`, `srx-index`, `srx-design`, `srx-drive`, and `srx-webview` mixes Phase 1 refactoring into Phase 0A.
* **Place Unicode guards in `srx-sys`:** Rejected because `srx-sys` requires `std`/`rustix` and would break `#![no_std]` callers such as `srx-proto`.
* **Ban `ort` globally in `deny.toml`:** Rejected because `L4` `srx-onnx` depends on `ort`; layer-scoped exclusion in `arch.rs` preserves `L0`/`L1` purity.

## Exit Trigger

Revisit this ADR when:

* Signed `CUJ 1` `ADEMark`, secret-leak, and anti-gaming receipts publish and unlock `v0.2.0` (`L2`–`L4`).
* Track H moves the `17` excluded `crates/srx-*` crates into `tools/`.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Grounds minimal `L0` (`srxd`) with zero upward compile-time edges. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` supplies deny-wins authorization, replacing `biscuit-auth`. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` grounds capability separation across `L0`–`L4` boundaries. |
| [`2111.00169v2`](https://arxiv.org/abs/2111.00169v2) | `threat` | [editor](../research/editor.md) | Drives unified `srx-proto::unicode` bidi and invisible-format rejection. |
| [`2403.19708v3`](https://arxiv.org/abs/2403.19708v3) | `adopt` | [decoding](../research/decoding.md) | `CachedAttention` grounds the append-only KV layout in `L1`. |
| [`2606.11817v3`](https://arxiv.org/abs/2606.11817v3) | `threat` | [decoding](../research/decoding.md) | Grammar constraints guide syntax only, never `Cedar` policy checks. |
