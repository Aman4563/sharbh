# Sharbh Multi-Principal Team Spaces, Cross-Device Supervision, and BlindMailbox (`v0.3`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** `2026-12-28`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Bots Phase 0/1](./bots.md) | [Identity Core](./identity.md) | [Frontier Brief](./frontier.md) | [Protocols](./protocols.md) | [ADR-0025](../adr/0025-identity.md) | [ADR-0031](../adr/0031-federation.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md)

---

## Overview

This document defines the `v0.3` design for cross-device bot supervision, `14 d` `BlindMailbox` webhook buffers, and multi-principal team Spaces. It builds on shipped Phase 0 and Phase 1 capabilities in [design/bots.md](./bots.md). It preserves zero SQLite in `srx-relay`, frozen `SRX_MOBILE_ABI_VERSION = 1`, and `0 B JS` in `srx-web`.

Three tracks make up this RFC:

* **Cross-Device Supervision:** Approval preview, `"Edit Before Approve"`, and biometric confirmation across `srx-mobile` and `0 B JS` `srx-web`.
* **`14 d` `BlindMailbox` Webhook Buffer:** Bounded, file-backed encrypted slab in `srx-relay` with ingress-sealed arrival receipts and deterministic chunking.
* **Multi-Principal Team Spaces (`ADR-0036` proposal):** Separate `SpaceMembershipDag` with `Admin`, `Operator`, and `Observer` roles, hybrid `X-Wing` wrapping, and mandatory epoch rotation on removal.

---

## Glossary and Baseline Primitives

| Term | Definition |
| :--- | :--- |
| `SRX_MOBILE_ABI_VERSION` | Frozen integer (`1`) returned by `srx_abi_version()` in `crates/srx-mobile/src/types.rs`. |
| `MobileApprovalCard` | Blast-radius approval struct in `crates/srx-mobile/src/types.rs`. |
| `BlindMailbox` | Opaque ciphertext queue in `crates/srx-relay/src/push.rs` with zero plaintext inspection. |
| `MAX_MAILBOX_TTL_DAYS` | Existing relay retention cap (`14` days) in `crates/srx-relay/src/config.rs`. |
| `IdLog` | Single-user causal device DAG defined by [ADR-0025](../adr/0025-identity.md). |
| `SpaceMembershipDag` | Proposed multi-principal membership DAG separate from `IdLog` (`ADR-0036`). |
| `CAP_TEAM_SPACES_V1` | Proposed `CapFlags` bit `1 << 45` (leaves `1 << 41..=44` for [frontier.md](./frontier.md)). |
| `TEAM_SPACES_RANGE` | Proposed disjoint RPC range `0x0DC0..=0x0DCF` (above `MANDRH_RANGE` `0x0D90..=0x0D9F`). |

---

## The Problem

Phase 1 in [bots.md](./bots.md) isolates solo profiles on one host and parks paused routines to `0 B` RSS. Three limits block `v0.3` team workflows:

* Operators cannot review, edit, and approve gated bot actions from `srx-mobile` or `0 B JS` `srx-web` with cryptographic tamper binding.
* `srx-relay` keeps `BlindMailbox` envelopes in memory only with a `24 h` HTTP deposit ceiling (`MAX_MAILBOX_TTL_SECS = 86_400`) and single-packet `64 KiB` limit.
* `IdLog` models one user and that user's devices only. It cannot safely represent shared multi-principal team Spaces or member revocation.

---

## Goals

* Keep `SRX_MOBILE_ABI_VERSION = 1` and all existing `MobileApprovalCard` fields unchanged.
* Support server-verified `"Edit Before Approve"` in `0 B JS` `srx-web` through standard HTML forms.
* Bind `BiometricAssertion` to `(action_digest, edited_patch_sha256, approval_nonce)`.
* Persist `BlindMailbox` webhook bursts for up to `14` days inside `srx-relay` with zero SQLite dependency (`< 40 MiB` RSS).
* Issue an ingress-sealed Ed25519 arrival receipt on every buffered webhook envelope.
* Split payloads above `64 KiB` into deterministic `<= 16` chunks (`1 MiB` total) bound by `manifest_blake3`.
* Define a separate `SpaceMembershipDag` (`ADR-0036`) with fail-closed revocation and mandatory epoch rotation.
* Reserve `CapFlags` `1 << 45` and `rpc_kind` `0x0DC0..=0x0DCF` without collision with `MANDRH_RANGE` or `DRIVE_RANGE`.

---

## Non-Goals

* Breaking changes to `SRX_MOBILE_ABI_VERSION = 1` or removal of existing `MobileApprovalCard` fields.
* Client-side JavaScript or WebAssembly crypto inside `srx-web`.
* Any `rusqlite` or SQLite dependency inside `srx-relay`.
* Mutation of single-user `IdLog` (`ADR-0025`) to hold team members.
* Split-tier browser takeover or `Mandrh` viewport frames (scoped to [browser.md](./browser.md)).
* Immediate implementation before `v0.1.0` `ADEMark` receipts and `ADR-0036` approval.

---

## Open Questions

None. Exit criteria for `N > 64` team seats and `ADR-0036` acceptance are explicit below.

---

## Critical User Journeys (CUJs)

### `SPC-CUJ-1`: Cross-Device `"Edit Before Approve"`

* **Given:** A `client-a` routine pauses on `ActionRisk::ExternalMutation` and emits a pending approval request.
* **When:** An operator opens the approval on `0 B JS` `srx-web` or `srx-mobile`, edits one parameter, confirms the diff preview, and submits.
* **Then:** The server runs `LinearSecretMatcher`, computes `edited_patch_sha256`, verifies CSRF and nonce (or `BiometricAssertion`), and resumes the routine with the edited payload digest.

### `SPC-CUJ-2`: Offline `14 d` `BlindMailbox` Webhook Burst

* **Given:** An operator host sleeps for `5` days while `GitHub`, `Slack`, and `Stripe` send webhook events to `srx-relay`.
* **When:** `srx-relay` receives each event, it checks tenant quota, seals an arrival receipt and AEAD payload into its `0600` slab, and stores deterministic chunks if above `64 KiB`.
* **Then:** When the host reconnects, it drains envelopes in order, verifies each ingress receipt and `manifest_blake3`, and rejects duplicates via `srx-bots.db`.

### `SPC-CUJ-3`: Multi-Principal Team Space Revocation

* **Given:** A team Space holds three principals (`Admin`, `Operator`, `Observer`) wrapped at `epoch = 4`.
* **When:** The `Admin` appends a signed `RemoveMember` node to `SpaceMembershipDag`.
* **Then:** `srxd` advances the Space to `epoch = 5`, re-wraps the DEK to remaining seats only, and rejects further RPCs from the removed principal.

---

## Technical Plan (Architecture)

```mermaid
flowchart LR
    WEB["srx-web (0 B JS HTML Form)"] -->|"POST + CSRF + Nonce"| SRXD["srxd (Control Plane)"]
    MOB["srx-mobile (ABI v1 Tail)"] -->|"BiometricAssertion"| RELAY["srx-relay (Zero SQLite)"]
    HOOK["External Webhook"] -->|"TLS Ingress"| RELAY
    RELAY -->|"Encrypted 0600 Slab (14 d)"| SLAB[("Relay Slab (No SQLite)")]
    RELAY -->|"Receipt + Chunks"| SRXD
    SRXD -->|"SpaceMembershipDag"| SPACE[("Team Space Vault (ADR-0036)")]
```

### 1. Cross-Device Supervision (`srx-mobile` and `0 B JS` `srx-web`)

* **Frozen Mobile ABI:** Keep `SRX_MOBILE_ABI_VERSION = 1` and every existing field of `MobileApprovalCard` (`request_id`, `scope_summary`, `impacted_files`, `impacted_symbols`, `prompt_options`, `risk_badge`, `reversible`). Add additive `postcard` tail enum variants only for `"Edit Before Approve"` and team Space metadata.
* **Biometric digest binding:** Extend `BiometricAssertion` verification in `crates/srx-mobile/src/security.rs` to check `(action_digest, edited_patch_sha256, approval_nonce)`. Reject assertions that omit `edited_patch_sha256` on an edited action.
* **Zero-JS web round-trip:** Extend `POST /workspace/daemon/approval` in `crates/srx-web/src/server.rs` with a two-step HTML `<form>` flow:
  1. Step 1 submits the proposed edit with a CSRF token and single-use nonce. The server runs `LinearSecretMatcher`, computes `edited_patch_sha256`, and returns a read-only preview page.
  2. Step 2 confirms `edited_patch_sha256` and dispatches the approval to `srxd`. Keep `0 B` JavaScript and strict `Content-Security-Policy` intact.

### 2. `14 d` `BlindMailbox` Webhook Buffer in `srx-relay`

* **Zero-SQLite slab storage:** Replace volatile RAM-only mailbox queues in `crates/srx-relay/src/push.rs` with a fixed-size, `0600` file-backed encrypted slab (no `rusqlite`). Align retention with `MAX_MAILBOX_TTL_DAYS = 14` (`crates/srx-relay/src/config.rs`).
* **Size-blind padding:** Keep `MAILBOX_PAD_SMALL_BYTES` (`4 KiB`) and `MAILBOX_PAD_LARGE_BYTES` (`64 KiB`) canonical buckets. Reject non-zero padding bytes and non-canonical bucket sizes.
* **Ingress-sealed arrival receipt:** On webhook arrival, `srx-relay` signs `(provider, delivery_key, payload_sha256, received_ns)` with its Ed25519 ingress key and immediately seals the payload under the recipient public key via AEAD. `srx-relay` never persists plaintext.
* **Deterministic chunking:** Split payloads above `64 KiB` into `<= 16` ordered `64 KiB` chunks (`1 MiB` max payload). Bind every chunk to `manifest_blake3` and `chunk_index`. Discard incomplete chunk sets after TTL expiry.
* **Flood and DoS bounds:** Apply per-tenant token buckets, `MAX_MAILBOX_PER_RECIPIENT = 128` envelopes (up to `16 MiB` per recipient), and a bounded seen-ID LRU (`MAX_MAILBOX_SEEN_IDS = 16_384`). Return HTTP `429` with `Retry-After` when full.

### 3. Multi-Principal Team Spaces (`ADR-0036` Proposal)

* **Separate membership DAG:** Define `SpaceMembershipDag` in `srx-collab` as a causal DAG distinct from single-user `IdLog` (`ADR-0025`, `ADR-0031`). Allowed signed DAG operations are `AddMember`, `RemoveMember`, `RotateEpoch`, and `GrantRole`.
* **Role rungs:** Enforce three roles: `Admin` (membership and epoch rotation), `Operator` (approve and run routines), and `Observer` (read-only status and audit). Deny `TvKiosk` sessions from mutating membership.
* **Key wrapping and scale path:** Use `O(N)` hybrid `X-Wing` DEK wrapping for `N <= 64` seats per Space. Document `RFC9420` MLS tree migration as the exit trigger for Spaces with `N > 64` seats.
* **Fail-closed revocation:** Every `RemoveMember` node mandates an immediate `RotateEpoch` increment before subsequent writes. Any request signed under an obsolete epoch fails closed.
* **Wire reservation (future `ADR-0036`):** Reserve `CapFlags` bit `1 << 45` (`TEAM_SPACES_V1`), leaving bits `1 << 41..=44` free for [frontier.md](./frontier.md). Reserve disjoint RPC opcodes `0x0DC0..=0x0DCF` (above `MANDRH_RANGE` `0x0D90..=0x0D9F` and below `DRIVE_RANGE` `0x0E00..=0x0EFF`).

---

## Alternatives Considered

### Add SQLite to `srx-relay` for `14 d` Buffering

* **Pros:** Standard transactions and SQL queries for TTL cleanup and replay tracking.
* **Cons:** Violates the zero-SQLite boundary in `srx-relay` and risks exceeding `< 40 MiB` RSS.
* **Rationale:** Use a bounded `0600` file-backed encrypted slab with explicit per-recipient quotas and ring-eviction indices.

### Extend Single-User `IdLog` for Team Members

* **Pros:** Reuses one DAG type across personal devices and teams.
* **Cons:** Blurs single-user recovery custody (`SRX-RK1-`) with multi-principal revocation and breaks `ADR-0031` assumptions.
* **Rationale:** Keep `IdLog` strictly single-user and introduce `SpaceMembershipDag` under `ADR-0036`.

### Bump `SRX_MOBILE_ABI_VERSION` to `2`

* **Pros:** Allows breaking changes to `MobileApprovalCard` fields.
* **Cons:** Breaks installed mobile host shims and violates ABI stability commitments.
* **Rationale:** Append additive `postcard` tail variants under frozen `SRX_MOBILE_ABI_VERSION = 1`.

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| Webhook flood exhausts relay slab | Drops legitimate events during burst | Enforce per-tenant token buckets, `16 MiB` recipient cap, and HTTP `429` with `Retry-After`. |
| Relay tampers with webhook timestamp | Bypass of replay window | Bind `received_ns` inside the relay Ed25519 arrival receipt and cross-check provider timestamps in `srx-bots`. |
| Edited approval injects secret | Secret leaks into external API | Run `LinearSecretMatcher` server-side before preview and confirm `edited_patch_sha256`. |
| Stale member retains old DEK | Reads future Space secrets | Mandate `RotateEpoch` on every `RemoveMember` node and fail closed on obsolete epochs. |

---

## Non-Functional Requirements

* **Relay footprint:** `srx-relay` stays `< 40 MiB` RSS with zero `rusqlite` dependency.
* **Slab quotas:** `<= 14 d` TTL, `128` envelopes / `16 MiB` per recipient, `<= 16` × `64 KiB` chunks (`1 MiB` max webhook).
* **Mobile ABI:** `SRX_MOBILE_ABI_VERSION` stays `1`.
* **Web surface:** `srx-web` keeps `0 B` JavaScript and strict CSP.
* **Wire isolation:** `CapFlags` `1 << 45` and `0x0DC0..=0x0DCF` avoid `1 << 41..=44`, `MANDRH_RANGE`, and `DRIVE_RANGE`.
* **Seat scale:** `O(N)` `X-Wing` wrap for `N <= 64`; `RFC9420` MLS trigger at `N > 64`.

---

## Strategic Frameworks Crosswalk

| Framework | Canonical Doc | Delta in This Design |
| :--- | :--- | :--- |
| SWOT | [sharbh.md](./sharbh.md) | Adds multi-device team approvals without SaaS cloud custody. |
| STRIDE | [landscape.md](./landscape.md) | Covers relay DoS, receipt spoofing, edit tampering, and revocation races. |
| Competitive / TCO | [business.md](./business.md) | Replaces hosted webhook queues with one `< 40 MiB` zero-SQLite relay. |
| JTBD & Switch | [sharbh.md](./sharbh.md) | Enables mobile triage and shared client Spaces without Postgres servers. |
| FMEA | [landscape.md](./landscape.md) | Defines HTTP `429`, incomplete-chunk TTL discard, and obsolete-epoch fail-close. |
| GTM | [gtm.md](./gtm.md) | Sequences `v0.3` team expansion after `v0.1.0` core and `v0.2` solo bots. |

---

## Detailed Implementation Plan

1. Accept `ADR-0036` defining `SpaceMembershipDag`, `CapFlags` `1 << 45`, and `0x0DC0..=0x0DCF`.
2. Add additive `postcard` tail variants in `crates/srx-mobile/src/types.rs` and bind `edited_patch_sha256` in `crates/srx-mobile/src/security.rs`.
3. Add two-step HTML `<form>` preview/confirm flow to `POST /workspace/daemon/approval` in `crates/srx-web/src/server.rs`.
4. Replace RAM-only `BlindMailbox` storage in `crates/srx-relay/src/push.rs` with the `0600` file-backed encrypted slab, arrival receipts, chunking, and HTTP `429` limits.
5. Implement `SpaceMembershipDag` in `crates/srx-collab` with `Admin`/`Operator`/`Observer` checks and mandatory `RotateEpoch` on `RemoveMember`.
6. Verify with `cargo xtask arch check --strict` (zero SQLite in `srx-relay`), `cargo test -p srx-mobile -p srx-web -p srx-relay -p srx-collab`, and `cargo xtask docs check`.

---

## Research Evidence Base

| Paper | Relation | Domain | Role in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar enforces Space role authorization and revocation fail-close rules. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL backs taint isolation on edited approvals and relayed webhook inputs. |
| [`2612.10400v1`](https://arxiv.org/abs/2612.10400v1) | `baseline` | [transport](../research/transport.md) | PQC migration defines hybrid `X-Wing` parameters for `<= 64`-seat Spaces. |
| [`10.1109/milcom67113.2026.11820137`](https://doi.org/10.1109/milcom67113.2026.11820137) | `threat` | [transport](../research/transport.md) | Key transparency grounds untrusted-relay arrival receipt threat modeling. |
| [`10.1145/3359591.3359737`](https://doi.org/10.1145/3359591.3359737) | `adopt` | [crdt](../research/crdt.md) | Local-first principles anchor offline `14 d` drain and zero-account Spaces. |
| [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) | `adopt` | [crdt](../research/crdt.md) | Eg-walker informs causal DAG convergence for `SpaceMembershipDag`. |
| [`RFC9420`](https://www.rfc-editor.org/rfc/rfc9420) | `baseline` | [transport](../research/transport.md) | MLS defines the future group key-agreement path when Space seats exceed `64`. |

---

*Drafted with EGM*
