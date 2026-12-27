# Vyuha Labs LinkedIn Presence

* **Author:** Sarvex Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-27
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **References:** [Verbal Identity Kit Spec](./voice.md) | [Narrative Playbook](./narrative.md) | [Venture Readiness](./venture.md) | [Pitch Deck](./pitch.md) | [Business Model](./business.md) | [Sovereignty](./sovereignty.md) | [Brand System](../brand/DESIGN.md) | [Brand Voice](../brand/VOICE.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Social Kit](../brand/social/README.md) | [Trademark Policy](../TRADEMARKS.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0019](../adr/0019-licensing.md) | [ADR-0033](../adr/0033-mandrh.md) | [Workspace Rules](../AGENTS.md)

## Overview

This document defines the lean `M0` (`v0.0.1`) LinkedIn presence for `Vyuha Labs` (umbrella Company Page for `SharbhDev` repositories). At `M0` (pre-GA, pre-incorporation, pre-revenue), `Vyuha Labs` launches one Company Page (`/company/vyuhalabs`) and one staged `Sharbh` Product Page (`https://sharbh.dev/`).

The `Vyuha Labs` `About` text and one pinned post describe all four ecosystem repositories in a `90/10` Sharbh-first ratio. `Sharbh` leads as the main Act-1 product. `Prangri`, `Mandrh`, and `Shulni` appear as separate, optional research repositories. Dedicated Showcase Pages and Product Pages for those three repositories wait until each repository passes its stop-loss gate.

The maintainer selected `Vyuha Labs` (`/company/vyuhalabs`) as the parent Company Page name (using the architectural word `Vyuha`, with zero deity terms). Per accepted [ADR-0033](../adr/0033-mandrh.md) Decision #4, the collective term `Sharbh Vyuha` stays in Zone-2 taxonomy, and LinkedIn body copy uses the plain-English term `"Sharbh ecosystem"` in Zone-1. Classical deity and gemstone terms stay in Zone-2 per [Iconography](../brand/ICONOGRAPHY.md) §1 while `OQ-S3(b)` stays open.

At `M0`, all LinkedIn posts contain technical content only. Operators do not place `sharbh.dev/investors/` links on LinkedIn until securities counsel finishes review of [design/pitch.md](./pitch.md). No operator enables Lead Gen forms. All first-party core code uses `Apache-2.0`; the Shulni standard library adds `LLVM-exception` as a link exception per [ADR-0019](../adr/0019-licensing.md), without an LLVM backend.

### Context and Terms

* **Ecosystem repositories:** `Sharbh`, `Prangri`, `Mandrh`, and `Shulni` are independent repositories mounted as excluded submodules in `sharbh`.
* **`Act-1` and `Act-2` (`90/10`):** `Act-1` (`90%`) is the permanent Rust `Sharbh` product. `Act-2` (`10%`) covers optional Labs work per [design/venture.md](./venture.md).
* **`Zone-1` and `Zone-2`:** `Zone-1` front doors use plain English. `Zone-2` keeps taxonomy and archive terms per [design/narrative.md](./narrative.md) §1.
* **`Register A` and `Register B`:** `Register A` uses neutral geometric marks. `Register B` holds framed oil art per [design/narrative.md](./narrative.md) §5.
* **Milestones and gates:** `M0` is `v0.0.1`. `Checkpoint 0C` targets the `M1` CLI release. `G0`, `G2`, and `G14` govern `Shulni`/`Prangri` per [ADR-0009](../adr/0009-shulini.md). [ADR-0033](../adr/0033-mandrh.md) governs `Mandrh`.

### Strategic Framework Delegation

| Framework | Owner Document | Scope |
| :--- | :--- | :--- |
| SWOT Analysis | [sharbh.md](./sharbh.md) | Product and ecosystem positioning. |
| STRIDE Threat Model | [sovereignty.md](./sovereignty.md) | Brand custody, hijacks, and clean-room threats. |
| Competitive Positioning and TCO | [business.md](./business.md) | Pricing hypotheses and commercial boundary. |
| Jobs-to-be-Done and Personas | [gtm.md](./gtm.md) | Target buyers, staff engineers, and security leads. |
| Failure-Mode and Effects Analysis | [sharbh.md](./sharbh.md) | Product and operational failure modes. |
| Go-to-Market Strategy | [gtm.md](./gtm.md) | Acquisition channels and `M0` pre-launch posture. |

## The Problem

Four verified `M0` gaps affect the `Vyuha Labs` LinkedIn setup:

1. **Missing umbrella copy slots:** [brand/VOICE.md](../brand/VOICE.md) defines `bio_linkedin_co` and `bio_linkedin_about` for `Sharbh`, but omits a dedicated `bio_linkedin_product` slot and `Vyuha Labs` Company overview text.
2. **Unverified cover dimensions:** [brand/social/README.md](../brand/social/README.md) lists `linkedin-banner-company.jpg` as `1128x191` (`Register B`), while [crates/srx-brand/src/lib.rs](../crates/srx-brand/src/lib.rs) checks `1584x396` personal banners only.
3. **Policy check coverage:** In [crates/srx-docgen/src/check.rs](../crates/srx-docgen/src/check.rs), `"brand/VOICE.md"` is already in `STYLE_STRICT_DOCS`, but `is_investor_surface()` omits `brand/VOICE.md` and `design/linkedin.md`.
4. **Cross-document wording drift:** `brand/VOICE.md` uses the unclear phrase `"hidden test checks"`. [design/pitch.md](./pitch.md) states a blanket ban on `resvg` and `usvg`, whereas [deny.toml](../deny.toml) bans only versions below `0.45.0`.

## Goals

* Launch one `Vyuha Labs` Company Page (`/company/vyuhalabs`) and one staged `Sharbh` Product Page at `M0`.
* Keep `Sharbh Vyuha` in Zone-2 and write LinkedIn body copy in plain English per [ADR-0033](../adr/0033-mandrh.md).
* Reuse existing `Register A` assets from [crates/srx-brand](../crates/srx-brand/src/lib.rs) (`image` `0.25.10`) without new dependencies.
* Add `brand/VOICE.md` and `design/linkedin.md` to `is_investor_surface()` in [crates/srx-docgen/src/check.rs](../crates/srx-docgen/src/check.rs).
* Provide a clear human setup checklist and account-continuity steps for one maintainer.
* Gate post-`M0` Showcase Pages and Product Pages behind `ADR-0009` and `ADR-0033` stop-loss checks.

## Non-Goals

* Do not create `Prangri`, `Mandrh`, or `Shulni` Showcase Pages or Product Pages at `M0`.
* Do not place `Sharbh Vyuha` in Zone-1 LinkedIn copy before `OQ-S3(b)` counsel review completes.
* Do not add `resvg` or `usvg` (deferred to Wave 3 per [deny.toml](../deny.toml)), nor new sibling `*-brand` crates.
* Do not build post-draft harvesters (`social draft`) or store `live_synced_sha256` inside generated `brand/manifest.yaml`.
* Do not build a `VOICE.md` table parser before `v0.1.0-alpha.1` or the first copy-drift incident ([design/voice.md](./voice.md) Alternative B).
* Do not place `sharbh.dev/investors/` links on LinkedIn until securities counsel reviews [design/pitch.md](./pitch.md).
* Do not add `rel="me"` back-links in Phase 1 ([design/voice.md](./voice.md) Non-Goals).
* Do not link pre-GA web or shop origins (`https://app.*`, `https://sharbh.shop`).
* Do not enable Lead Gen forms, paid advertisements, browser automation, or Company verification badges before `Pilot #1 LOI` incorporation.

**Separate housekeeping (out of scope):** Track these small fixes in independent commits: `TRADEMARKS.md` (`"three coined names"` to `"four coined names"`), `.gitmodules` (`update = merge` on `mandrh`), `crates/srx-site/src/contain_og.rs` (four-pillar strings), `ADR-0019` and `design/sovereignty.md` (five to six submodules), and `validate_narrative` (`ledger.trinity.mandrh` check in `crates/srx-docgen/src/narrative.rs`).

## Open Questions

* **OQ-L1 (Domain email and MX):** Confirm an active `@sharbh.dev` email alias with working inbound MX on the maintainer profile for LinkedIn OTP verification.
* **OQ-L2 (Live banner size):** LinkedIn's creation form recommends `300 x 300px` logos (`JPG`, `JPEG`, `PNG`) and omits cover uploads until after page creation. Confirm in the created Company Page editor whether cover images require `1128x191` or `1512x256` before you lock the export.
* **OQ-L3 (`Sharbh` Product review at `v0.0.1`):** Confirm LinkedIn approves the `Sharbh` Product Page with CTA `Learn More` to `https://sharbh.dev/`. If LinkedIn rejects it before binary release, submit again at `M1` (`Checkpoint 0C`).

## Critical User Journeys (CUJs)

### CUJ 1: CISO or Staff Engineer Audits `Vyuha Labs`

* **Given:** A CISO or Staff Engineer opens `Vyuha Labs` on LinkedIn during `M0` (`v0.0.1`).
* **When:** The visitor reads the cover, `About` section, pinned post, and `Products` tab.
* **Then:** The visitor sees a `Register A` geometric mark, `90/10` Sharbh-first copy, `v0.0.1` pre-GA status, and zero finance terms. The `Sharbh` Product button opens `https://sharbh.dev/`.

### CUJ 2: Systems or OS Developer Reads Ecosystem Scope

* **Given:** A developer checks the `Vyuha Labs` Company Page for sibling projects.
* **When:** The developer reads the ecosystem paragraph in `About` or the pinned post.
* **Then:** The developer sees `Sharbh`, `Prangri`, `Mandrh`, and `Shulni` with `Apache-2.0` terms and links to each repository. The text states clearly that `Mandrh` is an optional OS research substrate and `Sharbh` runs on macOS, Linux, and Windows without `Mandrh`.

### CUJ 3: Maintainer Updates Copy on Release or Stop-Loss

* **Given:** A release bump or stop-loss event changes `Sharbh`, `Shulni`, `Prangri`, or `Mandrh` status.
* **When:** The maintainer updates `brand/VOICE.md` and follows the release checklist in [design/voice.md](./voice.md) §5.
* **Then:** Git hooks pass with zero manual-hash deadlock. If `Shulni` pauses under `ADR-0009`, the update also notes `Prangri` coupling under `ADR-0003`.

## Technical Plan (Architecture)

### 1. Lean `M0` Topology and Post-`M0` Expansion Gate

At `M0`, `Vyuha Labs` runs one Company Page and one staged Product Page. Expansion pages unlock only after their repository gates pass.

```mermaid
flowchart TD
    Parent["Vyuha Labs Company Page (M0 Live)"]
    P1["Sharbh Product Page (M0 Submit First)"]
    G1["Prangri Showcase and Product (After G14)"]
    G2["Shulni Showcase and Product (After G0 and G2)"]
    G3["Mandrh Showcase and Product (After ADR-0033 Gate)"]

    Parent --> P1
    Parent -. "gated" .-> G1
    Parent -. "gated" .-> G2
    Parent -. "gated" .-> G3
```

| Entity | LinkedIn Type | Slug or Tab | Primary URL | Stage |
| :--- | :--- | :--- | :--- | :--- |
| `Vyuha Labs` | Company Page | `/company/vyuhalabs` | `https://sharbh.dev/` | `M0` |
| `Sharbh` | Product Page | `Products` tab | `https://sharbh.dev/` | `M0` (re-submit at `M1` if rejected) |
| `Prangri` | Showcase and Product | Deferred | `https://prangri.dev/` | After `G14` |
| `Shulni` | Showcase and Product | Deferred | `https://shulni.dev/` | After `G0` and `G2` |
| `Mandrh` | Showcase and Product | Deferred | `https://mandrh.dev/` | After `ADR-0033` gate |

Attach founder `Experience` to the `Vyuha Labs` Company Page. You may add `https://sharbh.dev/contain/` (interactive containment proof page) as a featured post link.

### 2. Copy Slots, Zone-1 Plain English, and `M0` Policy Check

Keep `bio_linkedin_co` (`<= 120` chars, Company tagline) and `bio_linkedin_about` (`<= 2,000` chars, `<= 250` words) per [design/voice.md](./voice.md) §3. Add `bio_linkedin_product` (`<= 500` chars) and up to `20` LinkedIn specialty tags in [brand/VOICE.md](../brand/VOICE.md). Keep `Prangri`'s locked `43`-char headline in [design/voice.md](./voice.md) §2 unchanged; gloss `.sn` as `"Shulni (.sn)"` in body copy only.

Apply these wording rules:

* **`Sharbh` copy:** Replace `"hidden test checks"` with `"isolated tests that agents cannot inspect or edit"`.
* **`Mandrh` mention:** State that `Mandrh` is an optional OS research substrate and `Sharbh` runs on macOS, Linux, and Windows without `Mandrh`.
* **License wording:** Follow [design/voice.md](./voice.md) §4 and [ADR-0019](../adr/0019-licensing.md). Explain `LLVM-exception` as a link exception for `sn-base` in long descriptions only.
* **Author string:** Use plain ASCII `Sarvex Jatasra` in brand copy ([design/voice.md](./voice.md) §4). Note `check_public_ascii_author` covers `PUBLIC_DOCS`, `brand/*`, and `TRADEMARKS.md`, not `design/linkedin.md`.

In [crates/srx-docgen/src/check.rs](../crates/srx-docgen/src/check.rs), `check_pitch_solicitation` scans raw Markdown lines without code-fence stripping. Keep prohibited terms out of `brand/VOICE.md` and `design/linkedin.md` prose and code blocks.

### 3. `Register A` Assets and `srx-brand` Reuse

Reuse existing `crates/srx-brand` (`image` `0.25.10`, `bg_recessed` dark canvas) and existing `Register A` exports (`brand/social/avatar-mark-512.png`, `brand/social/og-foundry-1200x630.jpg`). Keep `brand/manifest.yaml` at `schema_version: 1` as a pure generated file. Keep `linkedin-banner-personal.jpg` (`1584x396`) separate from the Company Page cover (`OQ-L2`). Do not add `resvg` or `usvg` before Wave 3 per [deny.toml](../deny.toml).

### 4. Account Continuity and Five-Step Human Provisioning Runbook

Before page creation, enable hardware FIDO2 2FA on the maintainer LinkedIn account. Record recovery steps offline. Add a second Super Admin once a second maintainer joins. Confirm `@sharbh.dev` inbound MX receives LinkedIn OTP mail (`OQ-L1`).

Execute these five steps manually:

1. Check the live Company Page cover dimensions in the created page editor (`OQ-L2`; the creation form covers logo upload only).
2. Create the `Vyuha Labs` Company Page at `/company/vyuhalabs` under `Software Development` (both `vyuhalabs` and `vyuha-labs` passed validation).
3. Upload `brand/social/avatar-mark-512.png` and the verified `Register A` Company cover image.
4. Paste `bio_linkedin_co`, `bio_linkedin_about`, and specialties from `brand/VOICE.md`, then pin the ecosystem overview post.
5. Submit the `Sharbh` Product Page with `Learn More` CTA to `https://sharbh.dev/` and `bio_linkedin_product` (`OQ-L3`).

On a stop-loss event, update `Slot B` status text in `brand/VOICE.md` and LinkedIn. For `Shulni` or `Prangri`, cite [ADR-0009](../adr/0009-shulini.md) and note `Prangri` `ADR-0003` coupling when `Shulni` pauses. For `Mandrh`, cite [ADR-0033](../adr/0033-mandrh.md).

## Alternatives Considered

### Alternative A: Eight-Entity `M0` Topology with Four Active Feeds

* **Pros:** Reserves Showcase slugs for `Prangri`, `Mandrh`, and `Shulni` during `M0`.
* **Cons:** A four-week rotation gives `10%` Act-2 Labs `3/4` of primary weekly posts. Deleting a Showcase Page can make the slug unavailable.
* **Trade-off Decision:** Defer Labs Showcase Pages until stop-loss gates pass so `M0` reflects the `90/10` priority rule in [design/venture.md](./venture.md).

### Alternative B: Promote `Sharbh Vyuha` to Zone-1 Body Copy on LinkedIn

* **Pros:** Names the four-project group with one umbrella term.
* **Cons:** Contradicts accepted [ADR-0033](../adr/0033-mandrh.md) Decision #4 before `OQ-S3(b)` counsel review completes.
* **Trade-off Decision:** Use `Vyuha Labs` (`/company/vyuhalabs`) strictly as the umbrella Company Page name (architectural term, zero deity terms), keep `Sharbh Vyuha` in Zone-2, and write `"Sharbh ecosystem"` in LinkedIn body copy.

### Alternative C: Four Duplicated `*-brand` Crates (`resvg`), `social draft`, and `live_synced_sha256`

* **Pros:** Automates SVG rasterization, post templates, and manual-paste hash tracking per repository.
* **Cons:** Pulls Wave-3 `resvg` early, duplicates code four times, and causes `hook.rs` pre-commit deadlocks on manual uploads.
* **Trade-off Decision:** Reuse `crates/srx-brand` (`image` `0.25.10`) and follow the manual release checklist in [design/voice.md](./voice.md) §5.

### Alternative D: Shared `SharbhDev/.github` Reusable Workflow for `VOICE.md` Validation

* **Pros:** Avoids four duplicated validator implementations with zero cross-repository writes.
* **Cons:** Adds CI workflow upkeep before any copy-drift incident occurs.
* **Trade-off Decision:** Keep `VOICE.md` validation docs-only until `v0.1.0-alpha.1` or first drift per [design/voice.md](./voice.md) Alternative B.

### Alternative E: Passive `sharbh.dev/investors/` Link Inside `Vyuha Labs` `About` at `M0`

* **Pros:** Gives readers one direct link to the deck from LinkedIn.
* **Cons:** Increases exposure on LinkedIn before securities counsel completes review.
* **Trade-off Decision:** Removing `sharbh.dev/investors/` links from LinkedIn avoids general-solicitation exposure on LinkedIn until counsel reviews [design/pitch.md](./pitch.md).

## Risks and Mitigations

| Risk | Severity | Mitigation |
| :--- | :--- | :--- |
| LinkedIn rejects `Sharbh` Product Page at `v0.0.1`. | Medium | Keep Company Page live; submit again at `M1` (`Checkpoint 0C`). |
| Single maintainer account lockout. | High | Enable FIDO2 2FA; store offline recovery steps; add backup Super Admin later. |
| Live LinkedIn copy drifts from `brand/VOICE.md`. | Medium | Keep versions in `Slot B`; follow [design/voice.md](./voice.md) §5; revisit `SharbhDev/.github` checks after first drift. |
| Live Company banner size differs from `1128x191`. | Low | Verify dimensions in the LinkedIn uploader (`OQ-L2`) before export. |
| Prohibited finance phrase enters brand copy. | High | Add `brand/VOICE.md` and `design/linkedin.md` to `is_investor_surface()` in `crates/srx-docgen/src/check.rs`. |

## Non-Functional Requirements

* **Legal and `M0` boundary:** `srx-docgen` rejects `PITCH_SOLICITATION_TERM` matches in `brand/VOICE.md` and `design/linkedin.md`. Store zero Lead Gen forms, cookies, or LinkedIn tokens in Git.
* **License and dependencies:** Keep all first-party code under `Apache-2.0` ([ADR-0019](../adr/0019-licensing.md)). Add zero new Cargo dependencies to `srx-xtask` or `srx-brand` at `M0`.
* **Accessibility and brand identity:** Use plain ASCII `Sarvex Jatasra` in public brand copy. Use `Register A` geometric marks on default LinkedIn assets.

## Detailed Implementation Plan

### Target Files to Modify

* **`crates/srx-docgen/src/check.rs` (Modify):** Add `"design/linkedin.md"` to `STYLE_STRICT_DOCS` (`"brand/VOICE.md"` is already listed). Add `"brand/VOICE.md"` and `"design/linkedin.md"` to `is_investor_surface()`. Add positive and negative unit tests for both paths.
* **`brand/VOICE.md` (Modify):** Add `bio_linkedin_product` (`<= 500` chars) and `Vyuha Labs` Company overview text (`90/10` Sharbh-first, with the exact `Mandrh` sentence). Replace `"hidden test checks"` with `"isolated tests that agents cannot inspect or edit"`.
* **`brand/social/README.md` (Modify):** Record verified Company banner dimensions (`OQ-L2`). Separate `linkedin-banner-personal.jpg` (`1584x396`). Mark superseded `Register B` LinkedIn rows clearly.
* **`crates/srx-brand/src/lib.rs` (Modify only if `OQ-L2` requires a new cover size):** Add the verified `Register A` Company cover target with existing `image` `0.25.10` (`bg_recessed`). Keep `brand/manifest.yaml` at `schema_version: 1`.
* **`design/narrative.md` (Modify):** Add `design/linkedin.md` to `### Strategic Document Ownership`.
* **`design/pitch.md` (Modify):** Align the blanket `resvg`/`usvg` ban wording to [deny.toml](../deny.toml) (`<0.45.0`).

### Verification Plan

* Run `cargo test --manifest-path crates/srx-docgen/Cargo.toml`.
* Run `cargo xtask docs check`.
* Run `cargo xtask validate`.
* Run `cargo xtask site check`.
* Complete the five-step manual provisioning checklist in Section 4.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| Saltzer and Schroeder, *The Protection of Information in Computer Systems* (IEEE 1975), [`10.1109/PROC.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `adopt` | [security](../research/security.md) | Fail-safe defaults and separation of privilege ground the `M0` non-solicitation boundary and minimal-privilege public page setup. |
