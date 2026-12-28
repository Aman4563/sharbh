# Sharbh Split-Tier Browser Takeover and Mandrh Viewport Protocol (`v0.4`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** `2026-12-28`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Bots Phase 0/1](./bots.md) | [Team Spaces (`v0.3`)](./spaces.md) | [Frontier Brief](./frontier.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md)

---

## Overview

This document defines the `v0.4` design for interactive browser takeover, `Mandrh` `Tier1MicroVm` viewport streaming, and the OpenAPI AOT trigger gate. It preserves Sharbh's clean-room license boundary and static zero-JS `srx-webview` default.

Three decisions anchor this RFC:

* **Split-Tier Browser Execution:** Static rasterizers remain the default in `srx-webview`. Tier A uses opt-in out-of-process Chromium `Interop` with strict CDP lockdown. Tier B escalates hostile origins to `Mandrh` `Tier1MicroVm` (`Firecracker`).
* **Disjoint Viewport Opcodes:** Keep `ADR-0033` `MANDRH_RANGE` (`0x0D90..=0x0D9F`) unchanged. Reserve disjoint `0x0DA0..=0x0DAF` (`VIEWPORT_RANGE`) under proposed `CapFlags` `1 << 46` (`BROWSER_VIEWPORT_V1`).
* **YAGNI Gates:** Defer OpenAPI AOT compilation behind a `>= 3`-workflow trigger and keep native IMAP, SMTP, and JMAP clients out of scope.

---

## Glossary and Baseline Primitives

| Term | Definition |
| :--- | :--- |
| `Tier A` | Opt-in out-of-process external Chromium `Interop` with ephemeral `0700` profile and CDP denylist. |
| `Tier B` | Hostile-origin escalation inside `Mandrh` `Tier1MicroVm` (`Firecracker` + `fork_world()`). |
| `CDP` | Chrome DevTools Protocol restricted to an explicit safe domain allowlist. |
| `WebviewApprovalReceipt` | Single-use Ed25519 receipt in `crates/srx-policy/src/gate.rs` required for submit and upload actions. |
| `VIEWPORT_RANGE` | Proposed disjoint opcode range `0x0DA0..=0x0DAF` below `DRIVE_RANGE_START = 0x0E00`. |
| `BROWSER_VIEWPORT_V1` | Proposed `CapFlags` bit `1 << 46` (after `TEAM_SPACES_V1` `1 << 45`). |
| `OpenAPI AOT` | Offline code generation from pinned SHA-256 OpenAPI 3.1 specs into typed tool schemas. |

---

## The Problem

`srx-webview` ships pure-Rust static rasterizers (`resvg`, `hayro`, `image`, `miniz_oxide`) with no HTML or JavaScript engine. Real enterprise portals sometimes require JavaScript rendering, human 2FA sign-in, or hostile-origin browsing.

Linking `MPL-2.0` engines (Gecko or Servo) or `LGPL`/`GPL` libraries into Sharbh violates `AGENTS.md` license allowlists. Passing unfiltered CDP access or host browser cookies to an agent breaks prompt-injection and credential containment.

---

## Goals

* Keep `srx-webview` static rasterizers as the zero-JS default baseline.
* Enforce clean-room license walls with zero `MPL-2.0`, `LGPL`, or `GPL` browser linkage in core crates.
* Isolate Tier A Chromium inside an ephemeral `0700` profile pinned to per-profile `srx-proxy` with zero host cookie inheritance.
* Enforce an explicit CDP denylist and a four-state human takeover handshake.
* Escalate hostile origins to Tier B `Mandrh` `Tier1MicroVm` over disjoint `0x0DA0..=0x0DAF` opcodes.
* Route all hypervisor, guest, and `UKI` viewport code into `./mandrh/` (`Tantrh/mandrh`).
* Require single-use `WebviewApprovalReceipt` checks on every post-takeover `SubmitForm` and `FileUpload`.
* Gate OpenAPI AOT behind an explicit quantitative trigger and exclude native IMAP/SMTP/JMAP clients.

---

## Non-Goals

* Embedding Chromium, Gecko, Servo, or WebKit inside Track A Sharbh crates.
* Automated solving or bypass of CAPTCHAs, anti-bot gates, or 2FA challenges.
* Inheriting host user cookies, extensions, or saved browser passwords into agent sessions.
* Modifying `ADR-0033` `MANDRH_RANGE` (`0x0D90..=0x0D9F`) or `DRIVE_RANGE` (`0x0E00..=0x0EFF`).
* Adding Track A build or runtime dependencies on `./mandrh/`.
* Native IMAP, SMTP, or HTTPS JMAP mail clients.

---

## Open Questions

None. Implementation waits for `v0.1.0` `ADEMark` receipts, `v0.2`–`v0.3` stability, and `MN-1` `Mandrh` readiness.

---

## Critical User Journeys (CUJs)

### `BRW-CUJ-1`: Tier A Opt-In Chromium With Human Takeover

* **Given:** An operator opts into Tier A for one `client-a` workflow that needs a JavaScript web portal.
* **When:** The portal presents sign-in, 2FA, or a CAPTCHA check.
* **Then:** The agent enters `HumanTakeoverRequested` and halts input. The human completes sign-in directly in the visible UI. Session cookies stay sealed inside the ephemeral `0700` profile.

### `BRW-CUJ-2`: Tier B Hostile-Origin Escalation to `Mandrh`

* **Given:** A workflow navigates to an unverified external origin classified as hostile.
* **When:** Policy routes the navigation to Tier B `Mandrh` `Tier1MicroVm`.
* **Then:** `Mandrh` boots a disposable rootfs inside `Firecracker` and streams dirty-rect SHM pixels over `0x0DA0..=0x0DAF`. Zero guest memory or DOM scripts execute on the host.

### `BRW-CUJ-3`: Receipt-Gated Post-Takeover Submit

* **Given:** The human finishes takeover and approves `AgentResumeApproved`.
* **When:** The agent prepares a `SubmitForm` or `FileUpload` action.
* **Then:** `srxd` requires a fresh single-use Ed25519 `WebviewApprovalReceipt` bound to `(session_id, webview_instance_id, origin_sha256, frame_epoch, action_digest, approval_nonce)`. Replays fail closed.

---

## Technical Plan (Architecture)

```mermaid
flowchart LR
    BOT["srx-bots (Agent Turn)"] -->|"UDS IPC + Cedar"| SRXD["srxd (Receipt & State Gate)"]
    SRXD -->|"Default Zero-JS"| WV["srx-webview (Static Rasterizers)"]
    SRXD -->|"Tier A Opt-In Interop"| CDP["External Chromium (0700 + Allowlist)"]
    CDP -->|"Pinned Proxy"| PROXY["srx-proxy (Per-Profile)"]
    SRXD -->|"Tier B 0x0DA0..=0x0DAF"| MN["Mandrh Tier1MicroVm (./mandrh)"]
    MN -->|"SHM Dirty-Rect Pixels"| UI["Host Visible UI (Human Takeover)"]
```

### 1. HTML/JS Engine Decision and Tier A CDP Lockdown

* **License wall:** Keep core Sharbh strictly `Apache-2.0` with allowlisted permissive crates. Exclude `MPL-2.0` (Gecko/Servo) and `LGPL`/`GPL` engines from core linkage.
* **Static default:** Keep `srx-webview` (`resvg`, `hayro`, `image`, `miniz_oxide`) as default for documentation previews, SVG, PNG, and PDF inspection.
* **Tier A (`Interop`) launch flags:**
  * Ephemeral `0700` `--user-data-dir` removed on session end.
  * `--disable-extensions`, zero host cookie import, and `--proxy-server` pinned to the active per-profile `srx-proxy`.
  * Strict CDP domain allowlist (`Page`, `Accessibility`, `DOM.getBoxModel`, `Input`).
  * Explicit CDP denylist: `Target.attachToBrowserTarget`, `Browser.setDownloadBehavior`, cross-origin `Storage.getCookies`, and tainted `Runtime.evaluate`.

### 2. Human Takeover Handshake State Machine

Enforce four explicit states inside `srxd`:

1. `AgentDriving`: Agent navigates and reads bounded `@eN` accessibility references inside the active `frame_epoch`.
2. `HumanTakeoverRequested`: Triggered on sign-in, 2FA, CAPTCHA, or operator request. Pause agent input and detach CDP mutation routes.
3. `HumanDriving`: Human interacts directly in the visible UI. Cookies remain sealed inside the ephemeral profile or microVM.
4. `AgentResumeApproved`: Human clicks Resume. `srxd` advances `frame_epoch`, clears stale `@eN` references, and re-enables read-only inspection. Every subsequent `SubmitForm` or `FileUpload` still requires a single-use `WebviewApprovalReceipt`.

### 3. Disjoint `Mandrh` Viewport Protocol and `./mandrh/` Boundary

* **Preserve `ADR-0033`:** Leave `MANDRH_RANGE` (`0x0D90..=0x0D9F`) unchanged.
* **Proposed disjoint range:** Allocate `0x0DA0..=0x0DAF` (`VIEWPORT_RANGE_START..=VIEWPORT_RANGE_END`, strictly below `DRIVE_RANGE_START = 0x0E00`) gated by proposed `CapFlags` bit `1 << 46` (`BROWSER_VIEWPORT_V1`).
* **Zero-copy pixel stream:** Reuse `SHM_VIEWPORT_V1` dirty-rect descriptors, bounded input events, and `frame_epoch` receipt binding. Stream pixels only to the host; keep DOM, JS, and cookies inside the guest.
* **One-way submodule wall:** Store all guest browser launchers, hypervisor glue, `fork_world()` snapshots, and `UKI` viewport server crates in `./mandrh/` (`Tantrh/mandrh`). Keep Track A `sharbh` with zero build or runtime dependency on `mandrh`.

### 4. OpenAPI AOT and JMAP Assessment (YAGNI Trigger Gate)

* **OpenAPI AOT deferred:** Do not build an OpenAPI compiler until `>= 3` target enterprise workflows lack MCP servers. When triggered, accept offline pinned SHA-256 OpenAPI 3.1 specs only, prohibit live runtime spec fetches, and require Cedar policy bindings on every generated endpoint.
* **Native mail clients excluded:** Keep IMAP, SMTP, and HTTPS JMAP clients permanently outside Sharbh core. Use optional MCP servers or `FF-104` webhook bridges as `Interop`.

---

## Alternatives Considered

### Link Servo (`MPL-2.0`) or Embedded CEF Inside `srx-webview`

* **Pros:** Native in-process HTML and JS rendering without an external browser binary.
* **Cons:** Violates Sharbh's Cargo license allowlist (`MPL-2.0`) and expands in-process memory-safety blast radius.
* **Rationale:** Keep `srx-webview` static and delegate JS portals to isolated external Tier A Chromium (`Interop`) or Tier B `Mandrh`.

### Reuse `ADR-0033` `MANDRH_RANGE` (`0x0D90..=0x0D9F`) for Viewport Frames

* **Pros:** Keeps all Mandrh opcodes inside one contiguous block.
* **Cons:** Collides with reserved host-attestation and `UKI` lifecycle opcodes (`0x0D90..=0x0D96`) and blurs control vs. pixel planes.
* **Rationale:** Allocate strictly disjoint `0x0DA0..=0x0DAF` under `BROWSER_VIEWPORT_V1` (`1 << 46`).

### Automate CAPTCHA Solving or Inherit Host Cookies

* **Pros:** Reduces manual operator steps during portal sign-in.
* **Cons:** Violates policy and safety boundaries and exposes every host session cookie to prompt injection.
* **Rationale:** Require `HumanTakeoverRequested` -> `HumanDriving` in visible UI with zero cookie inheritance.

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| Agent escapes CDP via `Target.*` | Reads host browser targets or downloads | Block `Target.attachToBrowserTarget`, `Browser.setDownloadBehavior`, and cross-origin `Storage.getCookies`. |
| Stale `@eN` ref reused after takeover | Submits form to unintended control | Advance `frame_epoch` on `AgentResumeApproved` and reject stale references. |
| Hostile origin exploits Chromium renderer | Compromises Tier A host process | Escalate unverified or hostile origins to Tier B `Mandrh` `Tier1MicroVm` disposable rootfs. |
| Replay of post-takeover submit receipt | Unauthorized duplicate mutation | Bind single-use `approval_nonce` and `action_digest` in `WebviewApprovalReceipt`. |

---

## Non-Functional Requirements

* **Default baseline:** `srx-webview` static rasterizers stay zero-JS and require zero external browser binaries.
* **Profile isolation:** Tier A profiles use `0700` ephemeral dirs deleted at teardown.
* **Wire isolation:** `VIEWPORT_RANGE` `0x0DA0..=0x0DAF` and `CapFlags` `1 << 46` stay disjoint from `0x0D90..=0x0D9F`, `0x0DC0..=0x0DCF`, and `0x0E00..=0x0EFF`.
* **License wall:** Zero `MPL-2.0`, `LGPL`, or `GPL` dependencies inside Track A crates.
* **Submodule wall:** Zero Track A dependency on `./mandrh/`.

---

## Strategic Frameworks Crosswalk

| Framework | Canonical Doc | Delta in This Design |
| :--- | :--- | :--- |
| SWOT | [sharbh.md](./sharbh.md) | Offers JS portal workflows without embedding heavy or copyleft engines. |
| STRIDE | [landscape.md](./landscape.md) | Blocks CDP escapes, cookie theft, stale-frame clicks, and receipt replays. |
| Competitive / TCO | [business.md](./business.md) | Reuses OS Chromium (`Interop`) and `Mandrh` microVMs only when needed. |
| JTBD & Switch | [sharbh.md](./sharbh.md) | Lets operators handle 2FA/CAPTCHAs cleanly while keeping agents isolated. |
| FMEA | [landscape.md](./landscape.md) | Escalates hostile origins to Tier B and clears `@eN` refs on resume. |
| GTM | [gtm.md](./gtm.md) | Defers heavy browser work until `v0.4` after `v0.1.0`–`v0.3` gates. |

---

## Detailed Implementation Plan

1. Gate start on `v0.1.0` `ADEMark`, `v0.3` [spaces.md](./spaces.md) stability, and `MN-1` `Mandrh` readiness.
2. Add the four-state takeover state machine and CDP allowlist/denylist validator in `srx-webview` (`Interop` wrapper only; zero bundled browser).
3. Reserve `CapFlags::BROWSER_VIEWPORT_V1 = 1 << 46` and `VIEWPORT_RANGE` `0x0DA0..=0x0DAF` in `crates/srx-proto/src/version.rs`.
4. Implement the `SHM_VIEWPORT_V1` guest viewport server and disposable rootfs launcher inside `./mandrh/` (`Tantrh/mandrh`).
5. Bind post-takeover `SubmitForm` and `FileUpload` actions to `WebviewApprovalReceipt` checks with `frame_epoch` invalidation.
6. Verify CDP denylist rejection, stale `@eN` rejection after takeover, Tier B receipt replay rejection, `cargo xtask arch check --strict`, and `cargo deny check licenses bans`.

---

## Research Evidence Base

| Paper | Relation | Domain | Role in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar enforces Tier A/B routing and post-takeover submit/upload gates. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL justifies blocking tainted `Runtime.evaluate` and cross-origin reads. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Scoped capabilities define single-use `WebviewApprovalReceipt` bindings. |
| [`10.1145/3381052.3381315`](https://doi.org/10.1145/3381052.3381315) | `adopt` | [security](../research/security.md) | Firecracker microVMs back Tier B `Mandrh` `Tier1MicroVm` pixel isolation. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Fail-safe defaults justify zero cookie inheritance and explicit CDP allowlists. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | Provenance rules ground pinned SHA-256 OpenAPI 3.1 specs when triggered. |
| [`2111.00169v2`](https://arxiv.org/abs/2111.00169v2) | `threat` | [editor](../research/editor.md) | Trojan Source drives BiDi and control checks on browser URLs and form previews. |

---

*Drafted with EGM*
