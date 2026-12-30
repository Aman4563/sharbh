# Sharbh Minimalistic Interface: Pure-Canvas Ephemeral Chrome Across Six Surfaces

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-29
* **Version:** `0.0.1`
* **Status:** Implemented (Phases 1–5 Complete; Cross-Surface Pure-Canvas Verified Across Six Surfaces and Prangri)
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Workbench Design](./workbench.md) | [Adaptive Fidelity](./morph.md) | [View Routing](./view.md) | [Sublime Parity](./sublime.md) | [Websites Design](./websites.md) | [Design Index](./README.md) | [Brand Design](../brand/DESIGN.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Surfaces Spec](../specs/surfaces.md) | [Protocol Spec](../specs/proto.md) | [P-14 Ergonomics](../principles/ergonomics.md) | [P-02 Confinement](../principles/confinement.md) | [P-03 Consent](../principles/consent.md)

---

## Glossary and Invariants

| Term or ID | Definition |
| :--- | :--- |
| `ChromePosture` | Orthogonal chrome policy (`Canvas`, `Quiet`, or `Pinned`). Default is `Canvas`. |
| `Canvas` | Pure-canvas resting posture that hides status bars, outer borders, and secondary pills until reveal. |
| `Quiet` | Calm resting posture that keeps compact top chrome and hides secondary panels and borders. |
| `Pinned` | Explicit user posture that keeps chrome visible inside the layout budget. |
| `EphemeralSurfaceMask` | Bitmask that records which `PartRegion` slots hide at rest and reveal on demand. |
| `Zone0PinReason` | Closed enum of safety or state conditions that pierce `Canvas` mode unconditionally. |
| `ZeroReflowOverlay` | Reveal sheet drawn on `bg_overlay` over outer margins with `0 px` content shift. |
| `ChromeBudget` | Hard cap on resting chrome pixels, terminal rows, or script bytes per surface. |
| `FocusRestoreStack` | Bounded stack (`max 8`) that restores prior focus when an ephemeral overlay closes. |
| `SafetyCapsule` | Zone-0 approval prompt bound to `payload_blake3`, `Esc`-immune, and guarded by `500 ms` dwell. |
| `Dormant0Hz` | Idle render policy that stops repainting when no stream delta or dirty frame exists. |
| `INV-SURF-02` | Blocks untrusted repo configs from altering chrome posture, egress, theme, or font rules. |
| `INV-SURF-10` | Locks `--kiosk-tv` to read-only `TvWallboardView` (`<= 2 Hz`, zero interactive gestures). |
| `INV-SURF-11` | Applies mandatory `5%` overscan safe-area inset (`SafeViewportRect`) on TV displays. |
| `VER-SURF-27` | Keeps active `SafetyCapsule` opaque, unblurred, `Esc`-immune, and dwell-protected. |
| `P-14` | Normative principle for sensible defaults, calm UX, progressive disclosure, and accessibility. |

---

## Overview

Developers switch between six Sharbh surfaces: `CLI`, `TUI`, `Desktop GUI`, `Web`, `Mobile & Tablet`, and `TV Kiosk`. Each surface wastes screen space when permanent bars, boxes, and status pills surround active code or prose.

This RFC defines one cross-surface contract: **pure-canvas, ephemeral chrome by default (`ChromePosture::Canvas`)**. At rest, each surface devotes maximum viewport area to the active conversation, code buffer, diff, or wallboard tile. Chrome appears on demand as a `ZeroReflowOverlay`, then clears automatically when focus returns to work.

Safety never hides. Any active `Zone0PinReason` pierces `Canvas` mode immediately across all six surfaces.

```mermaid
flowchart LR
  subgraph Axes["Three Orthogonal Visual Axes"]
    WM["WorkspaceMode: ThreadFirst or IdeFull"]
    FP["FidelityProfile: Plain to Optical"]
    CP["ChromePosture: Canvas, Quiet, or Pinned"]
  end

  subgraph Core["srx-kit Pure-Data Resolver"]
    RES["resolve_chrome_policy"]
    Z0["Zone0PinReason Override"]
    A11Y["Auto-HC and AccessKit Override"]
  end

  subgraph Surfaces["Six Native Surfaces"]
    CLI["srx CLI"]
    TUI["srx-tui"]
    DESK["srx-ui GPUI and Prangri"]
    WEB["srx-web (0 B JS)"]
    MOB["srx-mobile and Tablet"]
    TV["srx-kit::tv Kiosk"]
  end

  WM --> RES
  FP --> RES
  CP --> RES
  Z0 -->|"Unconditional pierce"| RES
  A11Y -->|"Restore 1 px hairlines"| RES
  RES --> CLI
  RES --> TUI
  RES --> DESK
  RES --> WEB
  RES --> MOB
  RES --> TV
```

---

## The Problem

Five verified gaps prevent a single pure-canvas contract across `main` today:

1. **Incomplete `MinimalShellState`:** `crates/srx-kit/src/density.rs` defines `MinimalShellState` with four drawer booleans and `turn_count`. It does not model `TopBar` or `StatusBar` ephemerality, `ChromePosture`, or `Zone0PinReason`.
2. **VS Code-shaped `ZenModeState`:** `crates/srx-kit/src/workbench.rs` defines `ZenModeSnapshot` with `activity_bar` and `secondary_sidebar`. Those fields do not match the six-slot `PartRegion` model in `crates/srx-kit/src/shell.rs`.
3. **Fragmented `distraction_free` booleans:** `crates/srx-ui/src/shell.rs`, `crates/srx-ui/src/gpui/state/focus.rs`, `crates/srx-tui/src/editor.rs`, and `crates/srx-tui/src/runtime.rs` track separate `distraction_free` flags. `crates/srx-ui/src/gpui/state/focus.rs` mutates three flags (`self.distraction_free`, `self.shell.distraction_free`, `self.shell.ide_mut().distraction_free`) beside `toggle_zen_mode`. `crates/srx-tui/src/render.rs` also prints a noisy `" [DF]"` badge.
4. **Split `UserSurfaceConfig` definitions:** `crates/srx-kit/src/morph.rs` defines `UserSurfaceConfig` for fidelity and density (`profile`, `level_pct`, `backdrop_mode`, `density`). `crates/srx-ui/src/state.rs` defines a second `UserSurfaceConfig` with `tabs_auto_hide: false` by default. No field stores `chrome_posture` or `status_bar_auto_hide`.
5. **No six-surface pure-canvas contract:** Recent desktop commits (`1a8906dc7`, `c981b344d`) polished quiet chrome and `AutoHide` overlays on `srx-ui`. No normative contract binds `CLI`, `TUI`, `Web`, `Mobile & Tablet`, and `TV Kiosk` to the same chrome budgets, reveal rules, and `Zone-0` pierce floor.

---

## Goals

* **Pure-canvas default:** Set `ChromePosture::Canvas` as the built-in default across all six surfaces.
* **Zero reflow:** Reveal and hide ephemeral chrome over margins with `0 px` and `0`-cell content shift.
* **Unconditional `Zone-0` pierce:** Keep `SafetyCapsule`, `PTY Raw Lock`, and active risk beacons visible in every posture.
* **One pure-data model:** Unify `MinimalShellState`, `ZenModeState`, and `distraction_free` inside `wasm32`-clean, `#![forbid(unsafe_code)]` `srx-kit`.
* **Cross-repo parity:** Export deterministic golden vectors (`minimal_chrome_vectors.yaml`) for Track B `Prangri` conformance.
* **Zero wire or schema bloat:** Add zero runtime crates, zero `srx-proto` opcodes, zero `CapFlags`, and zero SQLite schemas.
* **Calm pacing:** Keep `Dormant0Hz` active whenever a surface sits at rest with zero stream deltas.

## Non-Goals

* **No new layout file:** Keep `workbench-layout.v2.json` unchanged on disk for per-repo geometry.
* **No hidden safety state:** Never hide approvals, `BestEffort` warnings, or cloud-egress indicators inside hover strips or collapsed drawers.
* **No untrusted styling:** Never allow repository `.srx/config.toml` files to change `ChromePosture` or hide structural hairlines (`INV-SURF-02`).
* **No decorative clutter:** Exclude desktop pets, blurred `Zone-0` modals, animated mascots, or infinite zoom canvases (`P-14`).
* **No hover-only mobile controls:** Exclude desktop hover interactions from touch or remote-control surfaces.

---

## Three Orthogonal Axes and Unified `srx-kit` Model

Sharbh separates visual state into three independent axes plus `UiDensity` (`Compact`, `Normal`, `Comfortable`):

* **`WorkspaceMode` (`crates/srx-kit/src/types.rs`):** Selects task shape (`ThreadFirst` or `IdeFull`).
* **`FidelityProfile` (`srx_proto::FidelityProfile`):** Selects render effects (`Plain`, `Solid`, `Flat`, `Balanced`, `Layered`, `Optical`).
* **`ChromePosture` (new in `srx-kit::density`):** Selects resting chrome visibility (`Canvas`, `Quiet`, `Pinned`).

### Normative Rust Types (`srx-kit`)

```rust
/// Resting chrome visibility posture orthogonal to WorkspaceMode and FidelityProfile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChromePosture {
    /// Default pure-canvas mode: hide bars, outer borders, and secondary pills at rest.
    #[default]
    Canvas,
    /// Calm quiet shell: keep compact top chrome and hide secondary panels.
    Quiet,
    /// Keep user-selected chrome visible inside layout budgets.
    Pinned,
}

/// Bitmask of PartRegion slots hidden at rest and revealed as overlays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EphemeralSurfaceMask {
    pub hide_top_bar: bool,
    pub hide_workspace_rail: bool,
    pub hide_tool_drawer: bool,
    pub hide_terminal_dock: bool,
    pub hide_status_bar: bool,
    pub hide_outer_borders: bool,
}

/// Conditions that pierce Canvas mode unconditionally (Zone-0 and safety signals).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Zone0PinReason {
    SafetyCapsulePending,
    PtyRawLockActive,
    BestEffortConfinement,
    CloudEgressActive,
    OfflineError,
}

/// Input event class that reveals ephemeral chrome without layout shift.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChromeRevealTrigger {
    PointerEdgeDwell,
    TrackpadSwipe,
    KeyboardPeek,
    ScrollPullUp,
    FocusLandmark,
    AttentionAlert,
}
```

### Reconciliation of Existing Types

| Existing Symbol | Location | Disposition |
| :--- | :--- | :--- |
| `MinimalShellState` | `crates/srx-kit/src/density.rs` | Extend with `posture: ChromePosture`, `mask: EphemeralSurfaceMask`, and `pin_reasons: u8`. Keep `turn_count` starter-chip logic. |
| `ZenModeState` / `ZenModeSnapshot` | `crates/srx-kit/src/workbench.rs` | Deprecate VS Code `activity_bar` and `secondary_sidebar` fields. Delegate enter and exit to `ChromePosture::Canvas` override plus `FocusRestoreStack`. |
| `distraction_free: bool` | `srx-ui/src/shell.rs`, `srx-ui/src/gpui/state/focus.rs`, `srx-tui/src/editor.rs` | Project from active `ChromePosture::Canvas` override. Delete redundant triple-flag writes in `focus.rs`. Remove the `" [DF]"` badge in `srx-tui/src/render.rs`. |
| `UserSurfaceConfig` (fidelity) | `crates/srx-kit/src/morph.rs` | Canonical `[surface]` config struct. Add `chrome_posture`, `tabs_auto_hide`, `status_bar_auto_hide`, `send_on_enter`, and `gestures_enabled`. |
| `UserSurfaceConfig` (workbench) | `crates/srx-ui/src/state.rs` | Re-export and delegate to `srx_kit::UserSurfaceConfig`. Change `tabs_auto_hide` default to `true` and add `status_bar_auto_hide: true`. |

### Precedence and Accessibility Override (`INV-SURF-02`, `P-14`)

Resolve effective chrome policy strictly in this order (highest wins):

1. **TV Kiosk Lock (`INV-SURF-10`):** Force read-only borderless tile mode with `5%` overscan (`INV-SURF-11`) and zero reveal gestures.
2. **Zone-0 Safety Pierce (`VER-SURF-27`):** Any active `Zone0PinReason` pins its opaque, unblurred indicator immediately.
3. **Accessibility and High-Contrast Floor (`P-14`):** When `auto_hc` (`hc-dark` or `hc-light`), `reduced_motion`, or `AccessKit` screen-reader mode is active:
   * Restore `1 px` high-contrast structural hairlines (`>= 7.0:1`).
   * Keep every `PartRegion` landmark reachable by keyboard (`F6` and `FocusRegionRing`) without hover.
   * Clamp reveal and dismiss animation duration to `0 ms`.
4. **User-Global Preferences (`~/.config/srx/config.toml`):** Honor `chrome_posture`, `tabs_auto_hide`, and `status_bar_auto_hide`.
5. **Built-In Defaults:** Apply `ChromePosture::Canvas`, `tabs_auto_hide = true`, and `status_bar_auto_hide = true`.

Repository `.srx/config.toml` files sit outside this precedence chain. The parser rejects any repo-level key that changes `chrome_posture`, suppresses `Zone0PinReason`, or disables `auto_hc` borders.

---

## Six-Surface Pure-Canvas Specification

### Normative Chrome Budget and Reveal Matrix

| Surface | Resting Chrome Budget | Hidden at Rest | Reveal Triggers | Zero-Reflow Mechanism | `Zone-0` Always-Visible Floor | `auto_hc` / A11y Fallback | Boundary |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **`CLI` (`srx`)** | `0` banner lines; `1` summary line max | ASCII art, dividers, progress bars on non-TTY, redundant tips | `--verbose`, `--status`, `srx config show --defaults` | Append-only stdout; diagnostics strictly on stderr | Bracketed `[SAFETY CAPSULE]` prompt even with `--quiet` | `NO_COLOR`, `TERM=dumb`, plain ASCII markers | `crates/srx/` |
| **`TUI` (`srx-tui`)** | `0` status rows; `0` outer box borders | Status row, top tab bar, `[DF]` badge, pane borders | `SPC` leader, `:`, `Alt+S` peek, `Ctrl+B` rail, error or alert | Overlay 1-row floating HUD; reclaim `2–4` rows on `80x24` | `SafetyCapsule` modal lock; `PTY RAW` `Shift+Esc` hint | `1`-cell ASCII separators when `NO_COLOR` or `auto_hc` | `crates/srx-tui/` |
| **`Desktop GUI` (`srx-ui` + `Prangri`)** | `0 px` status bar; `28 px` top drag/traffic-light strip | Horizontal tabs, rail, drawers, bottom status bar, card borders | `8 px` edge hover (`150 ms` open, `300 ms` close), 2-finger swipe, `Cmd+B`, `Alt+S`, `Cmd+Shift+P` | Matte `bg_overlay` sheet over outer margin; `0 px` shift on `760 px` canvas | Width-isolated Approval Beacon (`pending > 0`); opaque `SafetyCapsule` | `1 px` `>= 7.0:1` hairlines; `F6` ring; `0 ms` reduced motion | `crates/srx-ui/`, `prangri/` |
| **`Web` (`srx-web`)** | `0 B` JS on Tier-1 routes; `<= 1` thin header strip | Side nav, footer links, inspector drawers, metadata pills | CSS `:hover`, `:focus-within`, native `<details>`/`<summary>` | `position: fixed` or `absolute` overlay sheet; no layout jump | `SafetyCapsule` approval form in top-level DOM flow | Full keyboard tab order; `prefers-contrast: more` hairlines | `crates/srx-web/` |
| **`Mobile & Tablet` (`srx-mobile`)** | `0 px` reading chrome on scroll down | Top bar, tab switcher, bottom nav bar | Scroll up, bottom-pill tap, pull-up gesture (`>= 24 pt` from left edge) | Overlay sheet above safe area; `>= 44 pt` iOS / `>= 48 dp` Android targets | Pinned top `SafetyCapsule` card; never collapse during approval | VoiceOver / TalkBack focus lands on pinned controls first | `crates/srx-mobile/` |
| **`TV Kiosk` (`srx-kit::tv`)** | `0` interactive bars; `0` decorative borders | Menus, tool toggles, input hints, cursors | None (read-only per `INV-SURF-10`) | Static `SafeViewportRect` (`5%` overscan); `<= 2 Hz` updates | Read-only pending-approval and `STALE` banner inside safe area | `>= 7.0:1` contrast, `64 pt` min target, `Comfortable` density | `crates/srx-kit/src/tv.rs` |

### 1. CLI (`srx`)

* Emit zero decorative banners, box-drawing frames, or marketing footers.
* Separate machine-readable data on stdout from progress and diagnostics on stderr.
* Honor `--quiet` for routine logs while printing explicit `Zone-0` `[SAFETY CAPSULE]` approval prompts and denial reasons.
* Fall back to plain ASCII text markers when `NO_COLOR` or `TERM=dumb` is set.
* Keep `srx config show --defaults` as the single inspectable source for resolved `chrome_posture`.

### 2. SSH TUI (`srx-tui`)

* Draw `0` persistent status rows and `0` outer box borders at rest in `ChromePosture::Canvas`.
* Reclaim `2–4` content rows on `80x24` terminals relative to bordered panes.
* Remove the `" [DF]"` badge from `crates/srx-tui/src/render.rs:1320`.
* Show a floating 1-row HUD on `SPC` leader, `:`, `Alt+S` peek, or active error. Dismiss the HUD automatically after action completion or `Esc`.
* Pin the `Zone-0` `SafetyCapsule` overlay and the `PTY RAW` exit hint (`Shift+Esc`) whenever active.
* Render `1`-cell ASCII dividers when `NO_COLOR`, `TERM=dumb`, or `auto_hc` is active.

### 3. Desktop GUI (`srx-ui` GPUI and Track B `Prangri`)

* Center the active conversation or buffer inside a `760 px` column on solid `bg_canvas`.
* Collapse the resting top chrome to a `28 px` `WindowControlArea::Drag` strip (`76 px` macOS windowed clearance, `12 px` fullscreen).
* Collapse the bottom status bar to `0 px` at rest. Default `tabs_auto_hide` and `status_bar_auto_hide` to `true`.
* Reveal `TopBar`, `WorkspaceRail`, or `StatusBar` as a matte `bg_overlay` sheet with `0 px` reading-column shift:
  * **Edge dwell:** `8 px` top, bottom, or left strip with `150 ms` open and `300 ms` close timers. Disable the top `8 px` zone in macOS fullscreen so it does not collide with the OS menu bar.
  * **Trackpad swipe:** Horizontal `ScrollDelta::Pixels` (`|dx| > 2 * |dy|`, `scroll_x == 0` at `TouchPhase::Started`), suppressed inside `PTY Raw Lock`.
  * **Keyboard peek:** `Cmd+B` / `Ctrl+B` toggles the rail, `Alt+S` peeks the status bar, and `Cmd+Shift+P` / `Ctrl+Shift+P` always opens the Command Palette.
* Reserve a fixed-width slot for the Approval Beacon so `pending > 0` pierces `Canvas` mode with zero tab reflow.
* Drop immediately to `Dormant0Hz` when no stream delta or dirty PTY frame exists.
* Share `minimal_chrome_vectors.yaml` with Track B `Prangri` so both toolkits pass identical geometry and `Zone-0` pierce tests.

### 4. Web (`srx-web`)

* Ship `0 B` JavaScript on Tier-1 routes (`script-src 'none'`, aligned with [websites.md](./websites.md)).
* Hide secondary navigation and inspector metadata behind CSS `:hover`, `:focus-within`, and native `<details>`/`<summary>` disclosures.
* Keep `position: fixed` or `position: absolute` overlay drawers so open states cause zero reading-column shift.
* Render `Zone-0` `SafetyCapsule` approval forms in top-level DOM flow. Never place approval buttons inside hover-only containers or closed `<details>` tags.
* Restore visible `1 px` borders automatically under `@media (prefers-contrast: more)`.

### 5. Mobile and Tablet (`srx-mobile`)

* Remove all hover dependencies. Collapse top and bottom bars to `0 px` on downward scroll.
* Reveal ephemeral navigation on upward scroll or bottom-pill tap.
* Keep every invisible reveal touch zone at least `44 pt` on iOS and `48 dp` on Android (`touch_floors` in `crates/srx-kit/src/density.rs`).
* Reserve a `24 pt` left-edge exclusion band so reveal drags never fight OS back-swipe gestures.
* Keep active `SafetyCapsule` prompts pinned at the top safe area and block scroll-collapse while approval waits.
* Preserve the frozen 8-symbol `srx_mobile.h` C-ABI. Project `ChromePosture` flags inside the existing view-state snapshot without new FFI symbols.

### 6. TV Kiosk (`srx-kit::tv` / `srx-ui --kiosk-tv`)

* Enforce `INV-SURF-10` read-only isolation with `0` interactive controls, `0` hover triggers, and `0` cursor chrome.
* Enforce `INV-SURF-11` (`5%` overscan `SafeViewportRect`) and `Comfortable` density clamp (`64 pt` minimum target).
* Render pure matte borderless status tiles at `<= 2 Hz` with `>= 7.0:1` text contrast.
* Pin read-only `Zone-0` pending-approval and `STALE` banners (`TV_STALE_THRESHOLD_SECS = 60`) inside `SafeViewportRect`.

### Ephemeral Reveal and Zone-0 Pierce State Machine

```mermaid
flowchart TD
  Rest["CanvasRest (0 Hz, 0 px status chrome)"]
  Reveal["OverlayReveal (bg_overlay, 0 px shift)"]
  Pin["Zone0Pinned (opaque, Esc-immune, 500 ms dwell)"]
  Close["AutoDismiss (300 ms grace or blur)"]

  Rest -->|"EdgeDwell 150 ms, Swipe, or Shortcut"| Reveal
  Reveal -->|"Leave edge 300 ms, Esc, or Blur"| Close
  Close -->|"Restore FocusRestoreStack"| Rest
  Rest -->|"Zone0PinReason active"| Pin
  Reveal -->|"Zone0PinReason active"| Pin
  Pin -->|"User decision or lock exit"| Rest
```

---

## Critical User Journeys (CUJs)

### CUJ 1: Desktop Pure-Canvas Coding

* **Given:** A developer opens a repository on `srx-ui` with default `~/.config/srx/config.toml`.
* **When:** The window renders the first frame.
* **Then:** Only the `760 px` centered canvas and `28 px` drag strip appear at `Dormant0Hz`. Hovering the bottom `8 px` strip for `150 ms` reveals the status bar with `0 px` reflow.

### CUJ 2: SSH TUI on an `80x24` Terminal

* **Given:** A developer connects over SSH with `srx-tui` on an `80x24` viewport.
* **When:** The editor opens a file.
* **Then:** All `24` rows show content with `0` status rows and `0` outer borders. Pressing `SPC` opens the ephemeral 1-row leader HUD.

### CUJ 3: CLI `--quiet` With Tier-3 Approval

* **Given:** A script runs `srx --quiet` and triggers a `Tier-3` `Cedar` command check.
* **When:** The policy gate requires user consent.
* **Then:** Routine logs stay suppressed, while the bracketed `[SAFETY CAPSULE]` prompt prints explicitly and blocks execution until approval or denial.

### CUJ 4: `0 B` JS Web Session Review

* **Given:** A reviewer loads a session route in `srx-web` with JavaScript disabled.
* **When:** The page renders a diff with one pending approval.
* **Then:** Secondary links sit inside collapsed `<details>` elements with `0 B` JS. The `SafetyCapsule` form stays visible in top-level DOM flow.

### CUJ 5: Mobile Scroll Collapse and Approval Tap

* **Given:** A developer reads a long thread on `srx-mobile`.
* **When:** The developer scrolls down, then receives a pending approval.
* **Then:** Top and bottom bars collapse to `0 px` while scrolling. The approval card pins immediately at the top safe area with `>= 44 pt` tap targets.

### CUJ 6: 10-Foot TV Kiosk Wallboard

* **Given:** A team launches `srx-ui --kiosk-tv` on a wall display.
* **When:** One agent disconnects for over `60 s`.
* **Then:** Zero interactive chrome appears. Borderless matte tiles stay inside the `5%` overscan `SafeViewportRect` and show the `STALE` alert at `<= 2 Hz`.

---

## Staged Implementation Plan and Verification Gates

| Phase | Scope | Verification Gate |
| :--- | :--- | :--- |
| **Phase 1** | Add `ChromePosture`, `EphemeralSurfaceMask`, `Zone0PinReason`, and `ChromeRevealTrigger` to `crates/srx-kit/src/density.rs`. Reconcile `ZenModeState` and `UserSurfaceConfig`. Emit `minimal_chrome_vectors.yaml`. | `cargo test -p srx-kit` passes golden-vector, `INV-SURF-02`, and `auto_hc` override tests on host and `wasm32`. |
| **Phase 2** | Switch `srx-ui` defaults to `ChromePosture::Canvas` (`tabs_auto_hide = true`, `status_bar_auto_hide = true`). Remove duplicate `distraction_free` writes in `focus.rs`. | `crates/srx-ui/tests/visual_capture.rs` verifies `Canvas`, `Quiet`, `Pinned`, and `Zone-0` pierce frames plus `0 px` reflow and `Dormant0Hz`. |
| **Phase 3** | Update `srx-tui` to `0` resting status rows, `0` outer borders, and remove `" [DF]"`. Audit `srx` CLI `--quiet` vs `Zone-0` output. | `cargo test -p srx-tui` asserts `80x24` cell-grid budget and `NO_COLOR`/`TERM=dumb` fallback. |
| **Phase 4** | Update `srx-web` CSS-only reveal (`0 B` JS), `srx-mobile` scroll-collapse projection (frozen C-ABI), and `srx-kit::tv` borderless tiles. | `cargo test -p srx-web -p srx-mobile` verifies `script-src 'none'`, top-level `SafetyCapsule` DOM, `>= 44 pt` zones, and unchanged `srx_mobile.h`. |
| **Phase 5** | Mirror `minimal_chrome_vectors.yaml` into `prangri/` and add `srx-drive` cross-surface checks. | Track B differential parity passes and `srx-drive` confirms `VER-SURF-27`, `INV-SURF-10`, and `INV-SURF-11`. |

### Delivery Status

All five phases and follow-up live-surface waves landed on `main` across `Tantrh/sharbh` and `Tantrh/prangri`.

* **Phase 1 (`srx-kit`):** Added `ChromePosture`, `EphemeralSurfaceMask`, `Zone0PinReason`, `ChromeRevealTrigger`, `resolve_chrome_policy`, and `minimal_chrome_vectors.yaml` (`c73bebf3b`).
* **Phase 2 (`srx-ui`):** Switched desktop defaults to `ChromePosture::Canvas`, added zero-reflow peek overlays, and removed duplicate `distraction_free` writes (`3955386a7`).
* **Phase 3 (`srx-tui` and `srx`):** Applied `0` resting status rows, `0` outer borders, `Alt+S` peek, and CLI posture output (`26b918bcb`).
* **Phase 4 (`srx-web`, `srx-mobile`, and `srx-kit::tv`):** Added CSS-only reveal (`0 B` JS), scroll-collapse projection with frozen C-ABI, and borderless TV tiles (`97a6a3d73`).
* **Phase 5 (`Tantrh/prangri` and `srx-drive`):** Mirrored `chrome.rs` and `minimal_chrome_vectors.yaml` into `Tantrh/prangri` (`0df8214`) and added `crates/srx-drive/tests/minimal_chrome.rs` (`2b19834b8`).
* **Live `srx-web` and TV HTML (`9aad329a4`):** Wired CSS-only chrome posture radios, zero-reflow reveal bars, top-level `Zone-0` banners, and borderless TV tiles.
* **Live `Tantrh/prangri` workbench (`a676237`):** Wired `ChromePosture` into `pn-shell` `PrangriWorkbench`, `srx-gui --chrome-posture`, and zero-allocation frame gates.
* **Native Apple and Android apps (`4ccb70cb9`):** Added `ChromePolicy` parity, scroll-collapse, `>= 24 pt` back-swipe exclusion, and `Zone-0` collapse lock.
* **Desktop, Track B, and TUI turn-0 hints (`433a63ed4`, `Tantrh/prangri` `c43452b`, and `b5924e934`):** Added dismissible cold-start shortcut cues with `Esc` immunity for active approvals.
* **Public `sharbh.dev` showcase (`47d276115`):** Added `0 B` JS pure-canvas `Zone-0` proof steppers and IDE comparators to `/contain/` and `/guides/minimal/`.

---

## Six Standard Analytical Frameworks

### SWOT Analysis

* **Strengths:** Pure-canvas resting UI gives maximum signal per pixel and drops idle cost to `Dormant0Hz`. One `srx-kit` contract keeps six surfaces coherent without extra crates or opcodes.
* **Weaknesses:** Ephemeral chrome hides passive telemetry until peeked. Users accustomed to persistent VS Code status bars need a discoverable `Alt+S` and `Cmd+Shift+P` cue.
* **Opportunities:** Radical visual calm separates Sharbh from cluttered Electron AI IDEs and fits tiny `80x24` SSH panes and OLED laptops alike.
* **Threats:** Over-hiding safety state causes automation complacency. Poor touch-edge geometry conflicts with macOS fullscreen menus or mobile OS back gestures.

### STRIDE Threat Model

| Threat | Vector | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Chromeless window hides origin, workspace, or cloud-egress status. | `Zone0PinReason::CloudEgressActive` and `BestEffortConfinement` pierce `Canvas` mode unconditionally. |
| **Tampering** | Untrusted repo `.srx/config.toml` attempts to set `chrome_posture` or suppress alerts. | `INV-SURF-02` rejects repo-level chrome overrides before policy resolution. |
| **Repudiation** | User claims an approval dialog was invisible under hidden chrome. | `SafetyCapsule` renders opaque in `Zone-0` with `payload_blake3` receipt and `500 ms` dwell. |
| **Information Disclosure** | Hover-reveal strips flash session titles over screen shares. | `AutoHide` reveals only on explicit `150 ms` dwell, swipe, or keyboard peek, never on passive notifications except `Zone-0`. |
| **Denial of Service** | `PTY Raw Lock` traps user inside chromeless view with no exit hint. | `Zone0PinReason::PtyRawLockActive` pins the compact `Shift+Esc` exit hint. |
| **Elevation of Privilege** | Hidden focus landmarks starve screen-reader navigation or trap focus. | `AccessKit` override restores `F6` landmark reachability and `1 px` high-contrast borders without hover. |

### Competitive Positioning and TCO

| Product | Resting Chrome | Default Minimalism | Zero-Reflow Reveal | `Zone-0` Safety Pierce | Six-Surface Parity |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Sharbh (`Canvas`)** | `0 px` status; `28 px` drag strip; `0` TUI rows | **Default on** | Matte `bg_overlay` (`0 px` shift) | Mandatory, `Esc`-immune | All `6` surfaces |
| **Zed** | Titlebar + status bar + tabs | Opt-in docks | Partial (toggled docks reflow) | N/A | Desktop only |
| **Ghostty** | Window titlebar (minimal) | Default on | Tab strip toggle | Terminal only | Desktop only |
| **OpenCode** | Quiet shell + compact bars | Quiet by default | Drawers on demand | Inline prompt | TUI / Desktop / Web |
| **Cursor / VS Code Zen** | Activity bar + sidebar + status | Opt-in Zen Mode | Manual toggle only | Mixed toast/modal | Desktop / Web |
| **Sublime Distraction-Free** | Minimal tabs + status | Opt-in `DF` mode | Manual toggle only | N/A | Desktop only |

**TCO impact:** Removing duplicate `distraction_free` flags and `ZenModeSnapshot` fields cuts UI maintenance surface. Zero added runtime crates keep binary size and idle RSS unchanged.

### Jobs-to-be-Done, Personas, and Switching Costs

* **Focus Coder (Desktop / `TUI`):** Wants uninterrupted reading and editing without sidebar noise. **Switching cost:** Low; `Pinned` posture restores classic bars with one config line.
* **Security-Conscious Reviewer (`Web` / `Desktop`):** Wants proof that hidden chrome never hides risky actions. **Switching cost:** Low; `Zone0PinReason` stays visible in every posture.
* **On-Call SRE (`Mobile` / `CLI` / `TV`):** Wants compact zero-clutter status on phones, SSH panes, and wallboards. **Switching cost:** Minimal; honors existing `NO_COLOR`, `TERM=dumb`, and OS gestures.

### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| Edge hover triggers macOS fullscreen menu bar instead of Sharbh top bar | Medium | High | Manual + macOS UI test | Disable top `8 px` hot-zone in macOS fullscreen; keep `Cmd+B` and `Cmd+Shift+P`. |
| New user cannot find hidden status bar or rail | Medium | High | Cold-start onboarding test | Show one dismissible turn-0 hint chip and keep `Cmd+Shift+P` discoverable. |
| Reveal overlay shifts `760 px` reading column | High | Medium | `visual_capture.rs` pixel diff | Draw reveal strictly on `bg_overlay` outer margin; assert `0 px` delta. |
| `SafetyCapsule` gets clipped inside `Canvas` mode | Critical | Low | `VER-SURF-27` drive gate | Run `Zone0PinReason` above posture rules in `resolve_chrome_policy`. |
| Mobile left-edge reveal fights OS back-swipe | Medium | High | Touch gesture test | Reserve `>= 24 pt` left-edge OS exclusion zone; rely on scroll-up and bottom pill. |
| `auto_hc` loses structural boundary cues without borders | High | Medium | `brand_tokens` + `AccessKit` test | Restore `1 px` `>= 7.0:1` hairlines whenever `auto_hc` or `AccessKit` activates. |

### Go-to-Market (GTM) Strategy

* **Visual wedge:** Pair cold-start `Canvas` screenshots (`srx-ui` and `srx-tui` at `0` resting bars) against cluttered Electron IDEs on `sharbh.dev`.
* **Trust proof:** Show `Zone-0` `SafetyCapsule` piercing pure `Canvas` mode in the live `/contain/` showcase without JavaScript.
* **Zero-friction ramp:** Ship `Canvas` by default with one-key toggle to `Quiet` or `Pinned` so users adopt calm defaults without lock-in.

---

## Research Evidence Base

| Paper | Venue / Year | Relation | Design Grounding |
| :--- | :--- | :--- | :--- |
| [`2611.40089v1`](https://arxiv.org/abs/2611.40089v1) | arXiv 2026 | `counterpoint` | `17` of `30` control-breakdown episodes involved invisible scope or enforcement; mandates unconditional `Zone0PinReason` pierce. |
| [`2611.24216v1`](https://arxiv.org/abs/2611.24216v1) | arXiv 2026 | `counterpoint` | LLM-generated code lowers comprehension when rationale hides; pure canvas centers diff and rationale instead of noisy chrome. |
| [`10.1518/001872097778543886`](https://doi.org/10.1518/001872097778543886) | Human Factors 1997 | `threat` | Smooth defaults cause automation complacency; pins explicit `BestEffort` and egress beacons in `Zone-0`. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | AFIPS 1968 | `adopt` | Response-time thresholds ground `150 ms` hover dwell and `< 100 ms` keyboard peek response. |
| [`10.1109/TVCG.2009.113`](https://doi.org/10.1109/TVCG.2009.113) | IEEE TVCG 2009 | `adopt` | Physiological CVD model enforces `ΔE_OK >= 0.12` tonal separation and `auto_hc` border restoration. |
| [`2612.00173v1`](https://arxiv.org/abs/2612.00173v1) | arXiv 2026 | `validate` | Spatial cues matter in two-dimensional TUIs; drives cell-grid verification of borderless `srx-tui` frames. |
| [`2608.03743v1`](https://arxiv.org/abs/2608.03743v1) | arXiv 2026 | `adopt` | Automated TUI testing guides chrome-toggle and `80x24` regression suites in `srx-tui`. |
