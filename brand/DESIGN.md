---
# GENERATED FROM brand/tokens.toml + brand/themes/*.toml
schema_version: 2
version: "0.0.1"
tokens_schema_sha256: "2fb17b1d0c195e21149080030887c483f3bb1b84a5575ff42f7360630ba03833"
default_family: "sharbh"
default_theme: "sharbh-dark"
family_count: 11
theme_count: 24
system_resolver: "system"
cvd_preset_alias: "cvd-safe"
brand_register_mode: "dual-register"
families:
  - "sharbh"
  - "patra"
  - "sandhya"
  - "shunya"
  - "sutra"
  - "aranya"
  - "loha"
  - "yantra"
  - "shulni"
  - "prangri"
  - "mandrh"
hc_baselines:
  - "hc-dark"
  - "hc-light"
deprecated_aliases:
  "bhairav": "shulni"
  "bhairav-dark": "shulni-dark"
  "bhairav-light": "shulni-light"
  "high-contrast-dark": "hc-dark"
  "high-contrast-light": "hc-light"
  "nalanda": "patra"
  "nalanda-dark": "patra-dark"
  "nalanda-light": "patra-light"
min_delta_e_ok: 0.12
font_profiles:
  - "sharbh-go"
  - "sharbh-nf"
  - "sharbh-nf-mono"
  - "system-native"
spacing_unit_px: 4
reduced_motion_ms: 0
max_flash_hz: 3
---
# Sharbh Visual Design System (`./brand/`)

* **Author:** Sarvex Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-21
* **Version:** `0.0.1`
* **Status:** Active Specification
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Verbal Identity Kit](./VOICE.md) | [Iconography](./ICONOGRAPHY.md) | [Font Guide](./fonts/README.md) | [Print Pack](./print/README.md) | [Wallpapers](./wallpapers/README.md) | [Social Kit](./social/README.md) | [Font Spec](../design/font.md) | [Design Spec](../design/brand.md) | [Surfaces Spec](../specs/surfaces.md) | [Sensible Defaults](../features/defaults.md) | [Workspace Rules](../AGENTS.md)

This document defines the visual grammar, semantic colors, typography rules, and security contracts for all six Sharbh surfaces: `srx` CLI, `srx-tui`, `srx-ui`, `srx-web`, `srx-mobile`, and `srx-kit::tv`.

Sharbh uses a multi-file `schema_version = 2` source layout. `brand/tokens.toml` stores manifest metadata, families, anchors, ramps, 4 sealed `Safety Capsule` palettes, defaults, typography, spacing, radii, and motion. Twelve files under `brand/themes/*.toml` define 11 symmetric families and `contrast.toml`. Zero-dependency `tools/srx-docgen` checks all files and updates the YAML front matter above. It also updates [ICONOGRAPHY.md](./ICONOGRAPHY.md) Section 2 and generates `.rodata` tables in `brand/generated/tokens.rs`.

Responsive breakpoints, TV safe areas, `AccessKit` cadence, and `OverlayDispatcher` rules stay in [surfaces.md](../specs/surfaces.md).

---

## 1. Token Layers and Grammar

Sharbh uses three Technical Names for token layers:

* **`Primitive`:** Raw `OKLCH` ramps and anchor colors (`obsidian-slate`, `forged-rust`, `molten-amber`, `luminous-gold`, `crimson-fury`, `crimson-fill`, `storm-cobalt`, `emerald-seal`, `silver-crescent`, `muted-ash`, and 8 SVG tones).
* **`Semantic`:** Theme roles bound to elevation surfaces (`bg_canvas`, `bg_recessed`, `bg_elevated`, `bg_overlay`), borders, interactive states, status signals, and `MermaidThemeTokens`.
* **`Component`:** Four hoisted sealed `Safety Capsule` styles (`SealedDark`, `SealedLight`, `SealedHcDark`, `SealedHcLight`), diff and hunk tints, `ANSI-16` terminal palettes, and 20 Tree-sitter syntax roles (`SyntaxTokens`).

Do not use `Tier-1` or `Tier-2` for token layers. `Tier 1-3` names Sandbox Isolation Tiers in [ICONOGRAPHY.md](./ICONOGRAPHY.md).

---

## 2. Sharbh Vyuha (`Sharbh -> Prangri -> Shulni -> Mandrh`) and Path Alignment

The brand system unites four pillars across independent `Tantrh` repositories (`ADR-0009`, `ADR-0033`):

| Pillar | Source & Path | CLI / Extension | Palette & Syntax Strategy | Architecture Boundary |
| :--- | :--- | :--- | :--- | :--- |
| **`Sharbh`** (Center) | `Manikya` (ruby) obsidian and gold | `sharbh` / `sr` (`srx`) | Manikya ruby (`#180C10` / `#FFF3F7`), molten amber accent, balanced hexadic 6-hue spectrum. | Immutable `srxd` kernel and 6 native surfaces. |
| **`Prangri`** (Wing) | `Indranila` sapphire and flame-gold | `prangri` / `pn` | `Indranila` midnight-sapphire (`237°`), flame-gold (`L <= 0.76`), crimson; component chiaroscuro. | Standalone `Apache-2.0` UI toolkit in Shulni (`.sn`) behind `StranglerSeam`. |
| **`Shulni`** (Wing) | `Marakata` emerald obsidian | `shulni` / `sn` (`.sn`) | Emerald obsidian (`166°`), bright emerald, jade-teal; 4-anchor algebraic editorial. | External `Interop` language over frozen 20-role `SyntaxTokens`. |
| **`Mandrh`** (Substrate) | `Padmaraga` + `Sphatika` alpenglow rose | `mandrh` / `mn` | Himalayan Alpenglow Rose (`345°`, `#181021` / `#F6E5F0`); alpenglow contrast. | Optional capability-isolated Agentic OS substrate (`ADR-0033`). |

* **`Prangri` toolkit contract:** Consume `brand/tokens.toml` and `brand/themes/*.toml` via `From<Rgba8>`. Enforce the 4 sealed `Safety Capsule` palettes, align to the `4 px` grid, and obey motion caps (`120/200 ms`, `<= 3 Hz`, `0 ms` reduced). Keep `pn` types out of `srx-kit`, `srx-tui`, `srx-mobile`, and `srx-web`.
* **`Shulni` (`.sn`) syntax contract:** Bind future permissive `tree-sitter-shulini` captures strictly onto the 20 canonical `SyntaxTokens` roles. These roles are `keyword`, `keyword_control`, `type`, `type_builtin`, `function`, `function_builtin`, `string`, `string_escape`, `number`, `constant`, `comment`, `comment_doc`, `operator`, `punctuation`, `variable`, `variable_parameter`, `property`, `attribute`, `macro`, and `tag`.
* **Aliases:** `sr*` maps to `sharbh*`; `shulini*` and `sn*` map to `shulni*`; `pratyangira*` and `pn*` map to `prangri*`. `bhairav*` stays in `[meta.deprecated_aliases]` and resolves to `shulni*`.

---

## 3. Theme Families, Polarity Themes, and `CVD` Mode

Sharbh ships **11 symmetric light/dark Indic-Scholarly families (`22` themes)** plus **2 separate high-contrast baselines (`hc-dark`, `hc-light`)** = **`24` built-in themes** and **`48` materialized `cvd_safe` states**. All 48 states reside in pure zero-relocation `.rodata` (`< 20 KiB` cap; exact byte count emitted by `STATIC_TABLE_BYTES` in `brand/generated/tokens.rs`).

<!-- srx:sync:start:brand_families_table -->
| Family | Dark Theme | Light Theme | Syntax Strategy | Role |
| :--- | :--- | :--- | :--- | :--- |
| `sharbh` | `sharbh-dark` | `sharbh-light` | `balanced-hexadic` | Sharbh (sr) — Manikya (ruby) obsidian & molten gold |
| `patra` | `patra-dark` | `patra-light` | `rubrication` | Archival Folio — specs, ADRs, prose review |
| `sandhya` | `sandhya-dark` | `sandhya-light` | `nocturnal` | Astral Twilight — night synthesis, DAG plans |
| `shunya` | `shunya-dark` | `shunya-light` | `hairline-minimal` | Zero Emission — OLED darkroom, matte e-ink |
| `sutra` | `sutra-dark` | `sutra-light` | `three-channel-proof` | Monastic Olive-Stone — formal proofs, unsafe audit |
| `aranya` | `aranya-dark` | `aranya-light` | `soft-botanical` | Botanical Canopy — long refactors, SRE calm |
| `loha` | `loha-dark` | `loha-light` | `balanced-hexadic` | Loha — Obsidian Slate & Forged Rust fallback |
| `yantra` | `yantra-dark` | `yantra-light` | `triadic-cyanotype` | Verdigris Blueprint — clusters, CodeGraph, diffs |
| `shulni` | `shulni-dark` | `shulni-light` | `algebraic-editorial` | Shulni (sn) — emerald obsidian & mint-emerald |
| `prangri` | `prangri-dark` | `prangri-light` | `component-chiaroscuro` | Prangri (pn) — Indranila sapphire & flame-gold |
| `mandrh` | `mandrh-dark` | `mandrh-light` | `alpenglow-contrast` | Mandrh (mn) — Alpenglow Rose, capability-isolated Agentic OS |
<!-- srx:sync:end:brand_families_table -->

<!-- srx:sync:start:brand_themes_table -->
| Theme Slug | Polarity | Family | Text Floor | `bg_canvas` | `fg_primary` | `accent_primary` | Capsule |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `sharbh-dark` | `dark` | `sharbh` | `>= 4.5:1` | `#180C10` | `#F8FAFC` | `#DC820A` | `dark` |
| `sharbh-light` | `light` | `sharbh` | `>= 4.5:1` | `#FFF3F7` | `#140B0E` | `#8C4B00` | `light` |
| `patra-dark` | `dark` | `patra` | `>= 4.5:1` | `#1E1810` | `#F7F1E9` | `#D97706` | `dark` |
| `patra-light` | `light` | `patra` | `>= 4.5:1` | `#F7F1E3` | `#1A160C` | `#9A3412` | `light` |
| `sandhya-dark` | `dark` | `sandhya` | `>= 4.5:1` | `#1A1B2E` | `#F0F1FA` | `#FB923C` | `dark` |
| `sandhya-light` | `light` | `sandhya` | `>= 4.5:1` | `#E6E8FD` | `#14151F` | `#9A3412` | `light` |
| `shunya-dark` | `dark` | `shunya` | `>= 4.5:1` | `#000000` | `#CBD5E1` | `#EA580C` | `dark` |
| `shunya-light` | `light` | `shunya` | `>= 4.5:1` | `#E9E9E9` | `#161616` | `#C2410C` | `light` |
| `sutra-dark` | `dark` | `sutra` | `>= 4.5:1` | `#161C0B` | `#F0F3EB` | `#CA8A04` | `dark` |
| `sutra-light` | `light` | `sutra` | `>= 4.5:1` | `#E5EDDB` | `#14180E` | `#713F12` | `light` |
| `aranya-dark` | `dark` | `aranya` | `>= 4.5:1` | `#06170F` | `#EBF4EF` | `#D97706` | `dark` |
| `aranya-light` | `light` | `aranya` | `>= 4.5:1` | `#E4F7EC` | `#0E1913` | `#9A3412` | `light` |
| `loha-dark` | `dark` | `loha` | `>= 4.5:1` | `#0D1117` | `#F8FAFC` | `#EA580C` | `dark` |
| `loha-light` | `light` | `loha` | `>= 4.5:1` | `#FFFFFF` | `#0F172A` | `#C2410C` | `light` |
| `yantra-dark` | `dark` | `yantra` | `>= 4.5:1` | `#061D1E` | `#E9F4F5` | `#EAB308` | `dark` |
| `yantra-light` | `light` | `yantra` | `>= 4.5:1` | `#D7F0F0` | `#0A1919` | `#78350F` | `light` |
| `shulni-dark` | `dark` | `shulni` | `>= 4.5:1` | `#08241A` | `#ECFDF5` | `#10B981` | `dark` |
| `shulni-light` | `light` | `shulni` | `>= 4.5:1` | `#EFFDF6` | `#062016` | `#065F46` | `light` |
| `prangri-dark` | `dark` | `prangri` | `>= 4.5:1` | `#051925` | `#EBF3F9` | `#ED9C0A` | `dark` |
| `prangri-light` | `light` | `prangri` | `>= 4.5:1` | `#E4F4FF` | `#0D171E` | `#7F5600` | `light` |
| `mandrh-dark` | `dark` | `mandrh` | `>= 4.5:1` | `#181021` | `#F8FAFC` | `#F472B6` | `dark` |
| `mandrh-light` | `light` | `mandrh` | `>= 4.5:1` | `#F6E5F0` | `#1E1320` | `#AE195B` | `light` |
| `hc-dark` | `dark` | `baseline-hc` | `>= 7.0:1` | `#000000` | `#FFFFFF` | `#FB923C` | `hc-dark` |
| `hc-light` | `light` | `baseline-hc` | `>= 7.0:1` | `#FFFFFF` | `#000000` | `#7C2D12` | `hc-light` |
<!-- srx:sync:end:brand_themes_table -->

* **Family-scoped auto-switch:** A bare family selector (`<family>`) shifts strictly between `<family>-dark` and `<family>-light` on OS day/night changes. Pinned selectors (`<family>-dark`, `<family>-light`, and legacy aliases `dark`, `light`, `parchment`, `twilight`, `oled`, `eink`) never flip polarity at sunrise.
* **Physical-medium duality:** `shunya-dark` sets `true_black_canvas = true` (`#000000`) and `ink_max_l = 0.92` (`1 px` hairlines, zero drop shadows). Its daylight twin `shunya-light` uses matte zero-chroma `#E9E9E9` e-ink. `patra` pairs sunlit rag paper (`#F7F1E3`) with lampblack inkwell (`#1E1810`).
* **OLED modal security-over-halation note:** Ephemeral `Cedar` modal sheets supersede `shunya-dark` `ink_max_l <= 0.92` to keep security halos legible; persistent badges stay capped.
* **High-contrast baselines:** `hc-dark` and `hc-light` require `>= 7.0:1` for text, syntax, `ANSI 0..=15`, Mermaid, and focus rings, and `>= 4.5:1` for borders, icons, and disabled text. `high-contrast-dark` and `high-contrast-light` stay as deprecated aliases.
* **Standard themes and airlock floors:** Standard themes require `>= 4.5:1` for text, syntax, `ANSI 0..=15`, and Mermaid, and `>= 3.0:1` for borders, icons, focus rings, and disabled text. `srx-docgen` checks `outer_halo` and `focus_ring_fg` across all 4 elevation surfaces, enforces `ΔE_OK >= 0.020` pairwise canvas separation, `ΔE_OK >= 0.08` anti-camouflage separation from `cedar_border`, and zero semantic `ANSI-256` role collisions.
* **`CVD` mode:** `cvd_safe = true` enforces Machado (2009) `ΔE_OK >= 0.12` across protanopia, deuteranopia, and tritanopia on status and diff pairs (including gutters and backgrounds). The `cvd-safe` preset alias resolves to `system` with `cvd_safe = true`.

---

## 4. Typography Profiles and Motion

All six surfaces default to native OS font stacks (`0 B` bundled font binaries in `srx-icons`, `srx`, `srx-tui`, `srx-mobile`, and `srx-web`).

The official Sharbh brand typography uses four first-party `Apache-2.0` font families: `Sharbh Nerd Font`, `Sharbh Mono Nerd Font`, `Sharbh Mono Nerd Font Mono`, and `Sharbh Symbols Nerd Font`.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./assets/typography-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="./assets/typography-light.svg" />
  <img alt="Sharbh clean-room Apache-2.0 Nerd Font specimen with Normal UI sans, Mono coding ligatures, and Symbols fallback" src="./assets/typography-dark.svg" width="100%" />
</picture>

<!-- srx:sync:start:brand_fonts_table -->
| Profile Slug | Source | SPDX | UI Family | Monospace Family |
| :--- | :--- | :--- | :--- | :--- |
| `sharbh-go` | `desktop-sidecar` | `BSD-3-Clause` | `Go` | `Go Mono` |
| `sharbh-nf` | `first-party-sidecar` | `Apache-2.0` | `Sharbh Nerd Font` | `Sharbh Mono Nerd Font` |
| `sharbh-nf-mono` | `first-party-sidecar` | `Apache-2.0` | `Sharbh Nerd Font` | `Sharbh Mono Nerd Font Mono` |
| `system-native` | `os` | `Host OS` | `system-ui` | `ui-monospace` |
<!-- srx:sync:end:brand_fonts_table -->

* Use monospace for numeric telemetry, diff line counts, timers, and RSS meters so tabular numerals align across Linux hosts.
* Scale logical text sizes with OS Dynamic Type up to `200%`.
* Under `reduced_motion`, set animation duration to `0 ms` (`reduced_motion_ms = 0`).
* Keep standard transitions inside `120 ms` (fast) and `200 ms` (normal). Limit flash rates to `<= 3 Hz` (`WCAG` 2.3.1).
* Do not bundle `OFL-1.1`, `Bitstream-Vera`, or unverified-provenance fonts. Do not download fonts at runtime.
* Stage `Go` and `Go Mono` (`BSD-3-Clause`) as desktop `srx-ui` sidecars at Checkpoint `0D` under `brand/fonts/go/`.
* Build the first-party `Apache-2.0` Nerd Font suite (`sharbh-nf` and `sharbh-nf-mono`) with `cargo xtask font build`.
* Generate both `Normal` proportional UI fonts and `Mono` coding fonts into gitignored `dist/fonts/` with zero tracked font binaries.
* Audit generated and patched `.ttf` files with `cargo xtask font check` against `brand/fonts/sharbh/MANIFEST.toml`.
* Stage all 14 `Apache-2.0` `.ttf` sidecar files in desktop installers only (`Contents/Resources/Fonts/`, `usr/share/fonts/sharbh/`, and WiX `SharbhFontFiles`); `srx-ui` checks them with `VER-SURF-64` before load.
* Emit 21 deterministic SFNT web subsets with `cargo xtask font web-subset`, including interpolated Medium `500` slices. Encode content-hashed WOFF 1.0 assets in `srx-site` under `font-src 'self'`, while Git and `srx-web` keep `0 B`.

---

## 5. Security Boundary and Workspace Isolation

* Repo-local `.srx/config.toml` files must not set `theme`, `fonts`, `theme.*`, `fonts.*`, `icons.theme`, `reduced_motion` relaxations, or `nerd-font` opt-ins (`INV-SURF-02`).
* `<workspace>/DESIGN.md` stays isolated inside `v0.2.0` `srx-design` preview audits. It has zero conversion path into `ThemeSpec` (`VER-SURF-57`).
* Four hoisted `SafetyCapsuleSet` statics (`SealedDark`, `SealedLight`, `SealedHcDark`, `SealedHcLight`) seal private chromatic fields (`bg`, `fg`, `border`, `outer_halo`, `outer_halo_px`, `scrim_min_alpha`). Build checks reject per-theme `safety_capsule` overrides.
* CLI `--cvd-safe=false` cannot disable `OrgMdm` locked `cvd-safe`. Explicit `hc-light` / `hc-dark` polarity stays active under `os_high_contrast && auto_hc`.
* In terminals, bracketed text markers (`[NON-REVERSIBLE]`, `[TAINTED]`), glyph silhouettes ([ICONOGRAPHY.md](./ICONOGRAPHY.md)), and bold or reverse attributes form the primary fail-closed guarantee.
* Terminal output follows Axis 3: `NO_COLOR` or `TERM=dumb` > `TrueColor` > `ANSI-256` > `ANSI-16`. Zero SGR color codes emit under `NO_COLOR`.
* `UiTelemetryEvent` and `srx doctor --json` record only built-in slugs and enums (`theme_family`, `theme_source`, `polarity`, `auto_polarity`, `capsule_variant`, `alias_resolved_from`) and never log raw OS font names or unknown strings.
