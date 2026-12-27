# Sharbh-to-Prangri Toolkit Parity and Post-G14 Trigger

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-27`
* **References:** [Design Index](./README.md) | [UI Reliability](./reliability.md) | [GUI Audit Pointer](./gui.md) | [P-12](../principles/toolkit.md) | [ADR-0001](../adr/0001-ui.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0020](../adr/0020-commercial.md) | [ADR-0021](../adr/0021-morph.md) | [ADR-0026](../adr/0026-tdd.md) | [ADR-0028](../adr/0028-testing.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This design keeps Act-1 UI work inside `sharbh` with zero Track A Cargo edges into `./prangri/`. It executes the reliability fixes in [UI Reliability](./reliability.md) inside `srx-kit`, `srx-icons`, and `srx-ui`. It enforces pure-math parity with `./prangri/` through canonical YAML golden vectors and seeded differential tests in `prangri` CI.

Goldfish review rejected an immediate five-crate live Cargo migration into `./prangri/`. That plan fails `prangri/deny.toml` (`serde` derive pulls `Unicode-3.0`), breaks `srx-mobile` isolation, and breaks `srx-font` `#[path]` includes. It also collides with `srx-docgen`, pulls Track B `SrxDisplayList` painters into Track A, and breaches the `G14` stop-loss in [ADR-0009](../adr/0009-shulini.md) and [ADR-0020](../adr/0020-commercial.md).

Any future live Cargo edge waits for four explicit post-`G14` exit gates. If all four gates pass, extraction is limited to at most two pure-math crates (`pn-math` and optional `pn-vector-ir`). Both crates remain free of `serde`, brand data, ADE types, and `SrxDisplayList`.

---

## Definitions and Terms

| Term | Meaning |
| :--- | :--- |
| **ADE** | Agentic Development Environment built by Sharbh. |
| **Track A** | Stable pure-Rust `sharbh` runtime (`srx-*` crates). |
| **Track B** | Excluded `./shulni/` and `./prangri/` research track under [ADR-0009](../adr/0009-shulini.md). |
| **Trika** | Three-pillar suite: Sharbh (`srx`), Prangri (`pn`), and Shulni (`sn`). |
| **Shulni (`.sn`)** | Track B language and compiler inside `./shulni/`. |
| **SBC** | Single-board computer target (`512 MiB` Raspberry Pi Zero 2 W). |
| **`G4` / `G14`** | Track B SBC proof gates (`<= 32 MiB` idle `VmRSS`, `<= 5%` CPU); [ADR-0020](../adr/0020-commercial.md) ties paid Prangri SKUs to `G14`. |
| **`CiTier 1`** | Fast pull-request CI under `5 min` with zero `.ppm` image diffs. |
| **SafetyCapsule / Zone 0** | Opaque (`alpha == 255`) non-dismissible approval overlay. |
| **`StranglerSeam`** | Headless semantic `ViewModel` and `UiIntent` boundary defined in [P-12](../principles/toolkit.md). |
| **Refinery** | Parallel worktree merge pipeline for `sharbh`. |
| **`20/20` Gates** | Automated Prangri verification suite inside `pn-shell`. |
| **CVD** | Color Vision Deficiency palette safety mode. |
| **APCA `Lc`** | Accessible Perceptual Contrast Algorithm lightness contrast metric. |
| **iOS NSE** | Apple Notification Service Extension (`<= 12 MiB` RAM cap). |
| **`0.25 px` IR** | Compact quarter-pixel vector bytecode format for icons. |

---

## The Problem

Three facts define the cross-repository UI boundary today:

1. **Surface defects live in `sharbh`:** Visual defects [`#1282` through `#1292`](./reliability.md) occur in `srx-ui`, `srx-tui`, and `srx-web`. [UI Reliability](./reliability.md) solves them inside `sharbh` without any `./prangri/` Cargo edge.
2. **Pure UI math can drift across Trika:** Dock bounds, cell widths, UTF-16 offsets, overflow bars, morph policy, and contrast math appear in `sharbh`, `prangri` Rust oracles, and `.sn` modules. Without automated parity tests, these rules diverge silently.
3. **Live five-crate migration fails today:** Codebase inspection found six concrete blockers in an immediate `sharbh` to `./prangri/` Cargo cutover:
   * Optional `serde` derive pulls `unicode-ident` (`Unicode-3.0`), which fails `prangri/deny.toml` (`all-features = true`).
   * `crates/srx-mobile/Cargo.toml` depends on `srx-kit` and `srx-icons`, so `K-INV-15a` cannot forbid `pn-*` in `srx-mobile`.
   * `crates/srx-font/src/lib.rs` compiles `srx-icons` vector files through `#[path]`, so Stage 2C deletion breaks `srx-font`.
   * `brand/generated/tokens.rs` (from `srx-docgen`) redefines `Rgba8`, `ThemeSpec`, `SafetyCapsuleStyle`, and `OutputCapability`; `ColorToken` holds Sharbh hex values.
   * `pn-widgets` paints directly into `SrxDisplayList`, and `pn-seam` embeds `pn-sbc` framebuffer types under [`prangri/adr/0007`](https://github.com/SharbhDev/prangri/blob/main/adr/0007-airgap-proximity.md).
   * Premature coupling breaks the `G14` stop-loss escape hatch in [ADR-0009](../adr/0009-shulini.md) and [ADR-0020](../adr/0020-commercial.md).

---

## Goals

* Complete Act-1 UI fixes and reusable widgets inside `sharbh` ([UI Reliability](./reliability.md)) with zero Track A Cargo edges into `./prangri/` or `./shulni/`.
* Verify bit-exact parity for shared pure math between `sharbh` and `prangri` through canonical YAML golden vectors (`layout_golden_vectors.yaml` and `morph_golden_vectors.yaml`).
* Add zero-dependency `SplitMix64` differential tests (`1,000+` boundary inputs) in `prangri` CI to test Rust versus `.sn` equality beyond static vectors.
* Keep zero external `crates.io` packages in `prangri/Cargo.lock`, keep `prangri/deny.toml` (`all-features = true`) intact, and pass all `20/20` Prangri gates.
* Preserve `srx-mobile` (`<= 12 MiB` iOS NSE), `srx-web` (`<= 2.0 MiB` gzip WASM, `0 B` JS on core routes), and zero-dependency `srx-font` builds.
* Consolidate `K-INV-15` enforcement into pure-Rust `crates/srx-xtask` ([ADR-0028](../adr/0028-testing.md) Decision #4) and lock four post-`G14` exit triggers.

---

## Non-Goals

* Do not add Track A Cargo path dependencies into `./prangri/` or `./shulni/` before `v0.1.0` GA and a `Measured` `G14` pass.
* Do not add `serde` or `Unicode-3.0` exceptions to `prangri/Cargo.toml` or `prangri/deny.toml`.
* Do not move `gpui`, `vendor/` patches, `ratatui`, `srx-web` HTML, `srx-mobile` C-ABI, or `srx-docgen` into `./prangri/`.
* Do not move Sharbh brand packs (`10` Trika families with `22` themes, `20` MIT community themes, and `55` `TrinityIcon` glyphs) into `./prangri/`.
* Do not expose Track B `SrxDisplayList` painters (`pn-widgets`) or `pn-seam` to Track A.
* Do not duplicate per-issue checklists from [UI Reliability](./reliability.md).

---

## Open Questions

None for Act-1 golden-vector parity. If all four post-`G14` exit triggers pass, open a new ADR to pick crate names (`pn-math` and optional `pn-vector-ir`) and offline tarball rules.

---

## Critical User Journeys (CUJs)

### CUJ 1: Update Pure Layout or Text Rules With Cross-Repo Parity

* **Given:** Canonical YAML golden vectors exist in both repositories, and `CiTier 1` plus `prangri` differential tests run in CI.
* **When:** A maintainer updates `clamp_dock_widths`, `display_cell_width`, or `pack_overflow_bar` in `srx-kit` and updates `layout_golden_vectors.yaml`.
* **Then:** All six Sharbh surfaces (CLI, TUI, Desktop GUI, Web, Mobile/Tablet, and TV Kiosk) pass `CiTier 1`, and `prangri` verifies vector and `SplitMix64` parity.

### CUJ 2: Build Track A Sharbh Without Submodule Initialization

* **Given:** A contributor clones `SharbhDev/sharbh` with `./prangri`, `./shulni`, `./gateway`, `./hub`, and `./catalog` uninitialized.
* **When:** The contributor runs `cargo test --workspace`, `cargo deny check`, `cargo xtask validate`, and `cargo xtask gui wall`.
* **Then:** Every Track A workspace crate builds and passes tests with zero `./prangri/` or `./shulni/` edges and zero Refinery gitlink conflicts.

### CUJ 3: Verify Standalone Prangri Hygiene and Parity

* **Given:** A contributor clones `SharbhDev/prangri` alone without `sharbh`, `gpui`, or `vendor/` patches.
* **When:** The contributor runs `cargo test --workspace`, `cargo deny check`, `cargo run -p pn-shell --bin srx-gui -- gates --json`, and `pn-xtask sbom --check`.
* **Then:** `prangri/Cargo.lock` lists zero external `crates.io` packages, `prangri/deny.toml` passes, and all `20/20` gates plus seeded differential tests pass.

---

## Technical Plan (Architecture)

### 1. Act-1 Isolated Architecture and Golden-Vector Contract

Solid arrows represent Cargo dependencies (consumer to dependency). Dashed arrows represent codegen flow, direct `#[path]` file inclusion, or YAML golden-vector checks. Zero solid Cargo edges cross from `sharbh` into `./prangri/`.

```mermaid
flowchart TD
    subgraph SharbhCore["sharbh: Daemon, Protocol, and Mobile"]
        Proto["srx-proto (wire enums)"]
        Daemon["srxd, srx-kernel, srx-sandbox, srx-policy, srx-pty"]
        Mobile["srx-mobile (8-symbol C-ABI)"]
    end

    subgraph SharbhBrand["sharbh: Brand Data and Font Tool"]
        Tokens["brand/tokens.toml and themes"]
        Docgen["srx-docgen"]
        Font["srx-font (zero dependencies)"]
    end

    subgraph SharbhUi["sharbh: Shared Models and Surface Shells"]
        Kit["srx-kit (pure solvers and ADE models)"]
        Icons["srx-icons (vector IR, themes, TrinityIcon)"]
        Ui["srx-ui (gpui + vendor patches)"]
        Tui["srx-tui (ratatui)"]
        Web["srx-web (0 B JS HTML + WASM island)"]
    end

    subgraph Prangri["prangri: Isolated Track B Workspace"]
        PnCore["pn-core, pn-layout, pn-sbc"]
        PnVerify["pn-shell (20 gates + SplitMix64 harness)"]
        Sn["wave2 + wave3 .sn modules"]
    end

    Daemon --> Proto
    Mobile --> Proto
    Mobile --> Kit
    Mobile --> Icons
    Kit --> Proto
    Kit --> Icons
    Ui --> Kit
    Ui --> Icons
    Tui --> Kit
    Tui --> Icons
    Web --> Kit
    Web --> Icons
    Tokens -. "input" .-> Docgen
    Docgen -. "emits tokens.rs" .-> Icons
    Font -. "#[path]" .-> Icons
    Kit -. "YAML golden vectors" .-> PnVerify
    PnVerify --> PnCore
    Sn -. "bit-exact parity" .-> PnVerify
```

Note on `srx-web`: Core server-rendered HTML/CSS routes ship `0 B` JavaScript. An optional WebAssembly editor island handles local text edits under a `<= 2.0 MiB` gzip cap.

### 2. Golden-Vector Schema and Seeded Differential Verification

`crates/srx-kit/tests/fixtures/layout_golden_vectors.yaml` defines one canonical schema shared with `prangri/crates/pn-shell/tests/golden_parity.rs`:

```yaml
schema_version: 1
display_cell_width:
  - input: "a\u4E2D\u200D"
    expected_cols: 3
utf16_offsets:
  - input: "a\U0001F600b"
    byte_idx: 5
    utf16_idx: 3
clamp_dock_widths:
  - viewport_w: 880
    rail_open: true
    rail_px: 420
    inspector_open: true
    inspector_px: 520
    sash_px: 1
    min_center_px: 320
    expected_rail_px: 318
    expected_inspector_px: 240
    expected_rail_collapsed: false
    expected_inspector_collapsed: false
pack_overflow_bar:
  - budget_px: 180
    gap_px: 4
    items:
      - { id: "primary", priority: 0, min_width_px: 110 }
      - { id: "secondary", priority: 2, min_width_px: 90 }
    expected_visible_indices: [0]
    expected_overflow_indices: [1]
    expected_used_width_px: 110
```

Static vectors alone miss boundary regressions. Therefore, `prangri/crates/pn-shell/tests/golden_parity.rs` also executes a deterministic, zero-dependency `SplitMix64` sweep (`1,000+` inputs for each pure function). It compares Rust `pn-*` outputs bit-for-bit against `.sn` C11 outputs inside `prangri` CI.

### 3. Single-Source Pure-Rust `K-INV-15` Consolidation

Per [ADR-0028](../adr/0028-testing.md) Decision #4, `.github/workflows/ci.yml` already calls `cargo xtask validate --k-inv-15` and `cargo xtask gui wall`. Enforce both rules exclusively in pure Rust:

* **`K-INV-15a` (`crates/srx-xtask/src/validate.rs`):** Forbid Track A Cargo edges into `./shulni/`, `srx-sn`, `sn-base`, `sn-sys`, and all twelve `./prangri/` crates (`pn-core`, `pn-diff`, `pn-ffi`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, `pn-seam`, `pn-shell`, `pn-web`, `pn-widgets`, `pn-xtask`).
* **`K-INV-15b` (`crates/srx-xtask/src/gui.rs`):** Verify `srx-ui --features gpui-native` excludes `test-support`, `postage`, and `futures-concurrency`.

### 4. Four-Gate Post-`G14` Extraction Trigger (Future Path 2)

Do not open a live Track A to `./prangri/` Cargo-dependency ADR until all four conditions hold:

1. **Act-1 closure:** Sharbh `v0.1.0` GA ships and [UI Reliability](./reliability.md) (`#1282`–`#1292`, `CiTier 1`, and `gpui_app.rs` `< 1,500` LOC) closes on `main`.
2. **Track B proof:** `prangri` records a `Measured` `G14` pass (`512 MiB` Pi Zero 2 W, `<= 32 MiB` idle `VmRSS`, `<= 5%` CPU) under [ADR-0009](../adr/0009-shulini.md) and [ADR-0020](../adr/0020-commercial.md).
3. **Measured justification:** A second external Rust consumer or measured golden-vector drift cost justifies submodule maintenance across CI and Refinery.
4. **Two-crate ceiling:** Any future extraction uses at most two zero-`serde`, zero-brand, zero-ADE, zero-`SrxDisplayList` crates:
   * `pn-math`: stateless layout, cell-width, UTF-16, overflow-bar, contrast, CVD, and morph step math (`Copy` POD structs only).
   * `pn-vector-ir` *(optional)*: `ir.rs` bytecode validator, SVG/AVD emitter, and tessellator only. Exclude the `679` icon tables, `ColorToken`, `ThemeSpec`, `srx-docgen`, `pn-widgets`, and `pn-seam`.

---

## Alternatives Considered

### Alternative A: Full Adapter Migration into `./prangri/` (`pn-gpui`, `pn-tui`, `pn-web-dom`, `pn-mobile-abi`)

* **Pros:** Places all UI adapters in one repository.
* **Cons:** Breaks `prangri/deny.toml` (`all-features = true`, zero `Unicode-3.0`, `Zlib`, or `cbindgen` exceptions). Duplicates `vendor/gpui_platform_apple` and `vendor/zed-font-kit`. Violates [`prangri/adr/0007`](https://github.com/SharbhDev/prangri/blob/main/adr/0007-airgap-proximity.md) on `srx-mobile`, adds indirection to `0 B` JS `srx-web`, and delays `#1282`–`#1292`.
* **Reason for Rejection:** Full adapter migration destroys standalone `prangri` zero-dependency invariants for a single consumer.

### Alternative B: Immediate Five-Crate Rust Host SDK (`pn-core`, `pn-theme`, `pn-vector`, `pn-layout`, `pn-widgets`)

* **Pros:** Aims to remove pure-code duplication across `sharbh` and `prangri` immediately.
* **Cons:** Fails six codebase checks: `serde` derive breaks `prangri/deny.toml` (`Unicode-3.0`); `srx-mobile` already imports `srx-kit` and `srx-icons`; `srx-font` compiles `srx-icons` via `#[path]`; `srx-docgen` redefines `Rgba8` and `ThemeSpec` while `ColorToken` leaks Sharbh colors; `pn-widgets` and `pn-seam` carry `SrxDisplayList` and `pn-sbc` coupling; and eight ADR rewrites breach the `G14` stop-loss before Track B proves viability.
* **Reason for Rejection:** Complexity and breakage across both repositories exceed the duplication cost it attempts to remove.

### Alternative C: Immediate Narrowed Two-Crate Core Before `G14` Passes

* **Pros:** Avoids `serde`, `srx-docgen`, `ColorToken`, and `SrxDisplayList` conflicts.
* **Cons:** Still forces targeted `./prangri` checkout in all six root jobs of `.github/workflows/ci.yml` plus `.github/workflows/release.yml`, adds offline tarball rules, forces `srx-mobile`/`srx-font` graph updates, and weakens the `G14` stop-loss before `G14` records a `Measured` pass.
* **Reason for Rejection:** Premature prior to `v0.1.0` GA and `G14`; retained as the conditional post-`G14` trigger in Section 4.

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| **Golden-vector drift between `sharbh` and `prangri`** | Medium | Run `golden_parity.rs` and `SplitMix64` (`1,000+` inputs) in `prangri` CI on every pull request. |
| **Small pure-math duplication during Act-1** | Low | Limit overlap to pure functions (`text`, `dock`, `morph`) locked by shared YAML vectors. Keep ADE models only in `srx-kit`. |
| **`pn-xtask sbom --check` ignores `Cargo.lock`** | Medium | Add explicit `Cargo.lock` zero-external-crate validation in `prangri/crates/pn-xtask/src/abi.rs`. |
| **Accidental Track A to Track B Cargo edge** | High | Enforce single-source pure-Rust `K-INV-15a/b` in `crates/srx-xtask/src/validate.rs` and `gui.rs`. |
| **Scope creep if `G14` passes** | Medium | Lock the four exit triggers and two-crate zero-`serde`, zero-brand, zero-`SrxDisplayList` ceiling in Section 4. |

---

## Non-Functional Requirements

* **Security and Isolation:** Keep `#![forbid(unsafe_code)]`, `K-INV-15a/b`, and opaque non-dismissible Zone 0 `SafetyCapsule` overlays across all surfaces.
* **License and Zero-Dependency Hygiene:** Keep `0` external `crates.io` packages in `prangri/Cargo.lock`, keep `prangri/deny.toml` unchanged, and keep `sharbh/REUSE.toml` intact.
* **Performance and Size Budgets:** Keep `CiTier 1` suites under `2 s` each (`< 5 min` total CI), `srx-web` WASM `<= 2.0 MiB` gzip (`w5_bundle`), `srx-mobile` iOS NSE `<= 12 MiB`, and SBC idle `VmRSS <= 32 MiB`.
* **Rollout and Rollback:** Every Act-1 edit stays inside one repository at a time. Reverting any change uses a single atomic commit with zero submodule or data migration.

---

## Additional Resources

* **Sharbh designs:** [UI Reliability](./reliability.md), [GUI Audit Pointer](./gui.md), [Brand Design System](../brand/DESIGN.md).
* **Sharbh principles and ADRs:** [P-12](../principles/toolkit.md), [ADR-0001](../adr/0001-ui.md), [ADR-0009](../adr/0009-shulini.md), [ADR-0020](../adr/0020-commercial.md), [ADR-0021](../adr/0021-morph.md), [ADR-0026](../adr/0026-tdd.md), [ADR-0028](../adr/0028-testing.md).
* **Prangri ADRs:** [`0001-toolkit`](https://github.com/SharbhDev/prangri/blob/main/adr/0001-toolkit.md), [`0002-sbc-architecture`](https://github.com/SharbhDev/prangri/blob/main/adr/0002-sbc-architecture.md), [`0003-shulni-exclusive`](https://github.com/SharbhDev/prangri/blob/main/adr/0003-shulni-exclusive.md), [`0004-shulni-evolution`](https://github.com/SharbhDev/prangri/blob/main/adr/0004-shulni-evolution.md), [`0005-namespace-and-governance`](https://github.com/SharbhDev/prangri/blob/main/adr/0005-namespace-and-governance.md), [`0006-os-leaf-ime-dpi-a11y`](https://github.com/SharbhDev/prangri/blob/main/adr/0006-os-leaf-ime-dpi-a11y.md), [`0007-airgap-proximity`](https://github.com/SharbhDev/prangri/blob/main/adr/0007-airgap-proximity.md).
* **Tracked Act-1 issues:** [`#1282` through `#1292`](./reliability.md) on [`SharbhDev/sharbh`](https://github.com/SharbhDev/sharbh/issues).

---

## Future Improvements

* **Post-`G14` two-crate extraction:** Open a dedicated ADR if all four triggers in Section 4 pass.
* **Desktop renderer graduation:** Evaluate `pn-render` behind `StranglerSeam` only after `P-12` Hard Fail triggers and [`prangri/adr/0006-os-leaf-ime-dpi-a11y`](https://github.com/SharbhDev/prangri/blob/main/adr/0006-os-leaf-ime-dpi-a11y.md) gates pass.
* **Optional adapter sub-workspace:** Create `prangri/adapters/` only if a second external `gpui` or `ratatui` consumer appears.

---

## Detailed Implementation Plan

### Target Files to Create or Modify

`crates/srx-kit/src/text.rs`, `crates/srx-kit/src/widgets.rs`, `crates/srx-kit/src/workspace_layout.rs` (`clamp_dock_widths`), and the `.github/workflows/ci.yml` call to `cargo xtask validate --k-inv-15` already exist on `main`. The remaining Path 1 work touches these files:

* `crates/srx-kit/src/text.rs` (`Modify`): Add `canonical_layout_golden_vectors_yaml` with zero external YAML crate dependencies.
* `crates/srx-kit/src/lib.rs` (`Modify`): Export `canonical_layout_golden_vectors_yaml`.
* `crates/srx-kit/tests/fixtures/layout_golden_vectors.yaml` (`Create`): Add canonical YAML vectors matching the schema in Section 2.
* `crates/srx-kit/tests/kit.rs` (`Modify`): Add `layout_golden_vectors_match_sharbh_solvers` to assert every YAML case.
* `crates/srx-xtask/src/validate.rs` (`Modify`): Ban all twelve `pn-*` crates plus `srx-sn`, `sn-base`, and `sn-sys` in `K_INV_15_GLOBAL_BANNED`, add `Cargo.toml` path-edge checks, and add `k_inv_15a_rejects_prangri_and_shulni_edges`.
* `prangri/crates/pn-shell/tests/golden_parity.rs` (`Create`): Verify synced YAML vectors (`layout_golden_vectors.yaml`, `morph_golden_vectors.yaml`) and run `SplitMix64` (`1,000+` inputs) Rust-versus-`.sn` differential tests.
* `prangri/crates/pn-xtask/src/abi.rs` (`Modify`): Extend `sbom --check` to verify `prangri/Cargo.lock` contains zero external `crates.io` packages.
* `design/README.md` (`Modify`): Already updated in this commit to match this Act-1 parity and post-`G14` trigger scope.

### Mandatory Test Cases

1. **`layout_golden_vectors_match_sharbh_solvers` (`crates/srx-kit/tests/kit.rs`):** Assert CJK wide chars, emoji/ZWJ clusters, combining marks, `\t` expansion, narrow collapse (`< 640 px`, `< 880 px`), and `pack_overflow_bar` priority drop.
2. **`k_inv_15a_rejects_prangri_and_shulni_edges` (`crates/srx-xtask/src/validate.rs`):** Verify synthetic `Cargo.toml` fixtures for `pn-core`, `pn-sbc`, `pn-seam`, `pn-widgets`, and `srx-sn` fail validation.
3. **`prangri_golden_and_seeded_differential_parity` (`prangri/crates/pn-shell/tests/golden_parity.rs`):** Assert exact YAML vector matches and bit-exact `SplitMix64` (`1,000+` boundary cases) equality between Rust `pn-*` and `.sn` outputs.
4. **`prangri_lockfile_has_zero_external_crates` (`prangri/crates/pn-xtask/src/abi.rs`):** Verify a synthetic `crates.io` package entry in `Cargo.lock` triggers `sbom --check` failure.

### Verification Plan

Run commands inside dedicated worktrees. Do not pass `--no-verify` or `--no-gpg-sign`.

* `cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings`
* `cargo deny check && cargo xtask validate && cargo xtask gui wall`
* `cargo check --no-default-features -p srx-kit -p srx-icons`
* `cargo test -p srx-kit -p srx-icons -p srx-web -p srx-tui -p srx-ui`
* `cargo test -p srx-web --test w5_bundle` (confirms `<= 2.0 MiB` gzip WASM cap)
* `cargo test -p srx-ui --features gpui-headless` (confirms `< 2 s` `gpui_headless_e2e` and zero `.ppm` artifacts)
* `cargo xtask docs sync && cargo xtask docs check && cargo xtask flow agents check`
* `cargo xtask tdd verify-range --base origin/main` ([ADR-0028](../adr/0028-testing.md) staging gate)
* `cd prangri && cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo deny check && cargo run -p pn-shell --bin srx-gui -- gates --json && cargo run --manifest-path crates/pn-xtask/Cargo.toml -- sbom --check`

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/344949.344959`](https://doi.org/10.1145/344949.344959) | `counterpoint` | [editor](../research/editor.md) | Documents maintenance cost in custom UI toolkits and supports the Act-1 parity hold. |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `baseline` | [editor](../research/editor.md) | Grounds resolution-independent vector IR for `pn-vector-ir` under the post-`G14` trigger. |
| [`10.1145/361598.361623`](https://doi.org/10.1145/361598.361623) | `adopt` | [orchestration](../research/orchestration.md) | Grounds strict module hiding behind `StranglerSeam` and golden-vector contracts. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds automated `K-INV-15a/b` boundary checks between Track A and Track B. |

---

*Drafted with EGM*
