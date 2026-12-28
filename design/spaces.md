# Sharbh Multi-Principal Team Spaces, Cross-Device Supervision, and BlindMailbox (`v0.3`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Implemented (v0.3 Track A Complete)
* **Date:** `2026-12-28`
* **Standard:** ASD-STE100 Issue 9
* **References:** [Design Index](./README.md) | [Bots Phase 0/1](./bots.md) | [Identity Core](./identity.md) | [Frontier Brief](./frontier.md) | [Protocols](./protocols.md) | [ADR-0025](../adr/0025-identity.md) | [ADR-0031](../adr/0031-federation.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0036](../adr/0036-spaces.md)

---

## Overview

This document defines the `v0.3` design for cross-device supervision, `14 d` `BlindMailbox` webhook storage, and multi-principal team Spaces. It builds on the implemented Phase 0 and Phase 1 designs in [bots.md](./bots.md). Note that `Version: 0.0.1` is the repository version, while `v0.1.0` through `v0.4` are milestone labels.

This RFC defines three sequenced tracks:

* **Track 1 — Cross-Device Supervision:** Risk-split approval preview, `"Edit Before Approve"`, and receipt verification across `srx-mobile` and `0 B JS` `srx-web`.
* **Track 2 — `14 d` `BlindMailbox` Webhook Buffer:** Zero-SQLite, time-rotated `0600` segment files in `srx-relay` with capability-gated ingress and chunk split support.
* **Track 3 — Multi-Principal Team Spaces ([ADR-0036](../adr/0036-spaces.md)):** `SpaceMembershipDag` in `srx-kernel` (`L0`), re-exported by `srx-collab` (`L2`), with atomic epoch rotation on member removal.

Each track ships independently after its own gate passes. Track 1 does not depend on Track 2 or Track 3.

---

## Glossary and Baseline Primitives

| Term | Definition |
| :--- | :--- |
| `SRX_MOBILE_ABI_VERSION` | Frozen integer (`1`) returned by `srx_abi_version()` in `crates/srx-mobile/src/types.rs`. |
| `MobileApprovalCard` | Frozen `postcard` struct in `crates/srx-mobile/src/types.rs` for approval scope and risk summaries. |
| `ApprovalReceipt` | Signed single-use approval record in `crates/srx-proto/src/surfaces.rs` and `crates/srx-mobile/src/security.rs`. |
| `ExtTlvEntry` | Length-prefixed extension TLV record (`EXT_TLV_MUST_UNDERSTAND`) in `crates/srx-mobile/src/security.rs`. |
| `BlindMailbox` | Opaque ciphertext queue in `crates/srx-relay/src/push.rs` with zero plaintext inspection on disk. |
| `MAX_MAILBOX_TTL_DAYS` | Relay configuration retention cap (`14 d`) in `crates/srx-relay/src/config.rs`. |
| `MAX_MAILBOX_TTL_SECS` | HTTP deposit TTL cap (`1_209_600 s`, `14 d`) in `crates/srx-relay/src/gateway.rs`. |
| `MAILBOX_PAD_SMALL_BYTES` | Canonical `4 KiB` padded mailbox bucket in `crates/srx-relay/src/push.rs`. |
| `MAILBOX_PAD_LARGE_BYTES` | Canonical `64 KiB` padded mailbox bucket (`4 B` LE prefix + `65,532 B` slot) in `crates/srx-relay/src/push.rs`. |
| `Space` | Shared team container that holds scoped routines, approval queues, wrapped DEKs, and DAG membership history. |
| `IdLog` | Single-user causal device DAG defined by [ADR-0025](../adr/0025-identity.md) (uses one `SRX-RK1-` recovery kit). |
| `SpaceMembershipDag` | Multi-principal membership DAG in `crates/srx-kernel/src/collab/spaces.rs`, separate from `IdLog`. |
| `PeerRole` | Existing role enum (`Operator`, `Collaborator`, `Observer`, `KioskViewer`, `ClusterNode`) in `crates/srx-proto/src/surfaces.rs`. |
| `LinearSecretMatcher` | Linear-time secret pattern scanner in `srx-policy` that blocks known token prefixes before egress or preview. |
| `X-Wing` | Hybrid post-quantum KEM (`ML-KEM` + `X25519`) gated behind opt-in `identity-pqc` per [ADR-0031](../adr/0031-federation.md). |
| `CapFlags::TEAM_SPACES_V1` | Allocated `CapFlags` bit `1 << 46` (leaves `1 << 41..=44` open for [frontier.md](./frontier.md) and preserves `1 << 45` for `PTY_CURSOR_V1`). |
| `TEAM_SPACES_RANGE` | Proposed candidate RPC range `0x0DC0..=0x0DCF` (disjoint from `MANDRH_RANGE` and `DRIVE_RANGE`). |
| `MANDRH_RANGE` | Reserved host substrate RPC range `0x0D90..=0x0D9F` defined by [ADR-0033](../adr/0033-mandrh.md). |
| `DRIVE_RANGE` | Reserved RPC range `0x0E00..=0x0EFF` in `crates/srx-proto/src/version.rs`. |
| `ADEMark` | Signed release benchmark receipt gate required before `v0.1.0` exits freeze. |
| `TvKiosk` | Read-only display surface denied mutations and sensitive reads under `Cedar` invariants. |
| `srx-bots.db` | Per-profile `0600` `STRICT` WAL SQLite database owned by `srx-bots` (`L4`). |
| `srx-spaces.db` | Proposed per-Space `0600` `STRICT` WAL SQLite database guarded by `O_NOFOLLOW` and `DbCustodyLock`. |
| `manifest_sha256` | SHA-256 digest of a chunked webhook manifest (reuses `sha2` in `crates/srx-relay/Cargo.toml`). |
| `edited_patch_sha256` | Canonical SHA-256 digest of operator-edited approval parameters before confirmation. |

---

## The Problem

Phase 1 in [bots.md](./bots.md) isolates solo profiles on one host and suspends paused routines to `0 B` incremental worker RSS. Three gaps block `v0.3` team workflows:

* Operators cannot preview, edit, and approve gated bot actions from `srx-mobile` or `0 B JS` `srx-web` with tamper-evident digest binding.
* `srx-relay` stores `BlindMailbox` envelopes in RAM only, caps HTTP deposits at `86_400 s` in `gateway.rs`, and accepts only `64 KiB` single packets.
* `IdLog` models one user and that user's devices only. It cannot manage multi-principal membership or revocation without mixing custody and authority.

---

## Goals

* Keep `SRX_MOBILE_ABI_VERSION = 1`, `MobileApprovalCard`, and `BiometricAssertion` unchanged.
* Support risk-split `"Edit Before Approve"` in `0 B JS` `srx-web` and `srx-mobile` with canonical `edited_patch_sha256` binding.
* Store `BlindMailbox` webhook envelopes for up to `14 d` in zero-SQLite, time-rotated `0600` segment files inside `srx-relay`.
* Require a per-recipient ingress capability token before `srx-relay` consumes quota or writes any segment.
* Replace destructive `fetch_and_drain` with two-phase `peek(cursor)` and `ack(envelope_ids)` after `srx-bots.db` commit.
* Split payloads above `60 KiB` net into at most `16` chunks (`960 KiB` net maximum) bound by `manifest_sha256`.
* Define `SpaceMembershipDag` in `crates/srx-kernel/src/collab/spaces.rs` (`L0`), re-exported by `crates/srx-collab/src/spaces.rs` (`L2`).
* Fuse member removal and fresh DEK generation into one indivisible `RemoveMemberAndRotate` node.
* Document allocated wire identifiers `CapFlags::TEAM_SPACES_V1` (`1 << 46`) and `TEAM_SPACES_RANGE` (`0x0DC0..=0x0DCF`).

---

## Non-Goals

* Changes to `SRX_MOBILE_ABI_VERSION = 1`, `MobileApprovalCard` fields, or `BiometricAssertion` fields.
* Client-side JavaScript or WebAssembly cryptography inside `srx-web`.
* Any `rusqlite` or SQLite dependency inside `srx-relay`.
* Storing team members inside single-user `IdLog` (`ADR-0025`).
* Schema migrations to `srx-identity.db` (`v3`), `srx-kernel.db` (`v13`), or frozen `srx-audit.db` (`v1`).
* Any `L0 -> L2` Cargo edge from `srxd` to `srx-collab`.
* Split-tier browser takeover or `Mandrh` viewport frames (scoped to [browser.md](./browser.md)).
* Code edits before `v0.1.0` `ADEMark` receipts and `ADR-0036` acceptance.

---

## Open Questions

Three external gates remain open before implementation starts:

1. **Formal `ADR-0036` acceptance:** Approve `SpaceMembershipDag`, `srx-spaces.db` DDL, candidate opcodes in `TEAM_SPACES_RANGE`, and `CapFlags::TEAM_SPACES_V1`.
2. **Release gate and version alignment:** Confirm `v0.1.0` signed `ADEMark` receipts and reconcile `v0.3` milestone scheduling with Sensitive Vaults ([ADR-0027](../adr/0027-vaults.md)) and [frontier.md](./frontier.md).
3. **Ordered Delivery Service for `N > 64` seats:** `ADR-0025` rejected `RFC 9420` MLS over unordered `14 d` mailboxes. Define an ordered Delivery Service RFC before raising the `64`-seat limit.

---

## Critical User Journeys (CUJs)

### `SPC-CUJ-1`: Risk-Split Cross-Device `"Edit Before Approve"`

* **Given:** A `client-a` routine pauses on `ActionRisk::ExternalMutation` (or a low-risk reversible edit) and emits an approval request.
* **When:** On `0 B JS` `srx-web`, the browser posts proposed edits with a CSRF token and single-use nonce to `step=preview`. The server scans with `LinearSecretMatcher`, checks `srx-proto::unicode` rules, computes `edited_patch_sha256`, and returns an escaped preview page. On `srx-mobile`, the operator edits parameters and approves on-device.
* **Then:** For low-risk reversible edits, `srx-web` `step=confirm` accepts CSRF plus nonce and resumes the routine with the edited payload and audit digest. For `ActionRisk::ExternalMutation`, `srxd` requires an out-of-band signed `ApprovalReceipt` (from `srx-mobile` or local `srx` CLI) with domain-separated `b"srx.assert.edit.v1"` digest binding.

### `SPC-CUJ-2`: Offline `14 d` `BlindMailbox` Webhook Burst

* **Given:** An operator host sleeps for `5 d` while `GitHub`, `Slack`, and `Stripe` send webhooks to `srx-relay` using per-recipient ingress capability tokens.
* **When:** `srx-relay` receives each event, it validates the capability token and checks tenant quota. It seals the raw body and provider headers verbatim under the recipient public key and writes the ciphertext to a `0600` segment file. If the payload exceeds `60 KiB`, it splits the payload into at most `16` chunks bound by `manifest_sha256`.
* **Then:** On reconnect, the host calls `peek(cursor)`, verifies chunk digests and provider HMACs locally, and commits `(provider, delivery_key)` to `srx-bots.db`. It then calls `ack(envelope_ids)` so `srx-relay` marks records drained with zero loss on crash.

### `SPC-CUJ-3`: Multi-Principal Team Space Revocation

* **Given:** A team Space holds a DEK wrapped at `epoch = 4` for three principals mapped to `PeerRole` (`Operator`, `Collaborator`, `Observer`).
* **When:** The Space `Operator` (admin) appends a signed `RemoveMemberAndRotate` node to `SpaceMembershipDag`.
* **Then:** `srxd` creates a fresh DEK for `epoch = 5`, wraps it to active member keys only, and rejects later writes under `epoch = 4`. Pre-removal records remain readable only under historical `epoch = 4` archives.

---

## Technical Plan (Architecture)

`srx-kernel` (`L0`) owns core DAG and merge types; `srx-collab` (`L2`) re-exports them to keep zero `L0 -> L2` edges.

```mermaid
flowchart LR
    WEB["srx-web (0 B JS HTML Form)"] -->|"POST step=preview|confirm"| SRXD["srxd (L0 Control Plane)"]
    SRXD -->|"Escaped Preview + Digest"| WEB
    SRXD -->|"ApprovalCard (TLV)"| RELAY["srx-relay (Zero SQLite)"]
    RELAY -->|"ApprovalCard (TLV)"| MOB["srx-mobile (ABI v1)"]
    MOB -->|"ApprovalReceipt (srx.assert.edit.v1)"| RELAY
    RELAY -->|"Receipt Forward"| SRXD
    HOOK["External Webhook + Cap Token"] -->|"TLS Ingress"| RELAY
    RELAY -->|"0600 Time-Rotated Segments (14 d)"| SEG[("Encrypted Segments")]
    SRXD -->|"Two-Phase peek / ack"| RELAY
    SRXD -->|"IPC Commit Dedupe"| BOTS[("srx-bots.db (L4)")]
    SRXD -->|"L0 DAG Core"| KSP[("srx-kernel + srx-spaces.db")]
    KSP -.->|"L2 Re-Export"| COLLAB["srx-collab (L2)"]
```

### 1. Cross-Device Supervision (`srx-mobile` and `0 B JS` `srx-web`)

* **Frozen Mobile ABI:** Keep `SRX_MOBILE_ABI_VERSION = 1`, `MobileApprovalCard`, and `BiometricAssertion` (`#[serde(deny_unknown_fields)]` positional `postcard` structs) unchanged. Carry optional edit and Space metadata inside `ExtTlvEntry` (`EXT_TLV_MUST_UNDERSTAND`), or via capability-gated tail variants on `MobileRequest`, `MobileResponse`, and `MobileEvent`.
* **Authoritative receipt verification:** `srxd` verifies `ApprovalReceipt` authoritatively with atomic, persistent nonce consumption (`srx-spaces.db` or `srx-bots.db`). `crates/srx-mobile/src/security.rs` performs client-side pre-checks only. Fold `(action_digest, edited_patch_sha256, approval_nonce)` into the single `action_digest: [u8; 32]` under domain tag `b"srx.assert.edit.v1"`. Unedited actions use domain tag `b"srx.assert.v1"`.
* **Two-step `0 B JS` web flow:** Extend `POST /workspace/daemon/approval` in `crates/srx-web/src/server.rs` (`step=preview|confirm`, `MAX_BODY_BYTES = 65_536`).
  1. In step 1 (`step=preview`), the browser submits proposed edits with a CSRF token and single-use nonce. The server runs `LinearSecretMatcher` (returning `HTTP 422` with zero secret echo on match), validates `srx-proto::unicode` rules, stores the edit in a bounded pending slot (`<= 120 s` TTL, max `64` slots pinned to `session_id`, `request_id`, `action_digest`, `edited_patch_sha256`), and returns an HTML-escaped preview page.
  2. In step 2 (`step=confirm`), the operator submits the confirmed `edited_patch_sha256`. `srxd` applies atomic single-use CAS on `request_id` (first surface wins across web and mobile).
* **CSP and risk-tier split:** Add `form-action 'self'` to `DOCUMENT_CSP` in `crates/srx-web/src/csp.rs` while keeping `script-src 'none'` and `0 B JS`. Low-risk reversible edits confirm in step 2 via CSRF and nonce. High-risk `ActionRisk::ExternalMutation` edits require out-of-band signed `ApprovalReceipt` step-up via QR/digest challenge.

### 2. `14 d` `BlindMailbox` Webhook Buffer in `srx-relay`

* **Time-rotated `0600` segments:** Replace RAM-only queues in `crates/srx-relay/src/push.rs` with append-only, time-rotated `0600` segment files (zero `rusqlite`, `O_NOFOLLOW` open checks, per-record CRC/AEAD tag, crash-safe tail truncation). Retention aligns with `MAX_MAILBOX_TTL_DAYS = 14` (`1_209_600 s`). Update `MAX_MAILBOX_TTL_SECS` in `crates/srx-relay/src/gateway.rs` from `86_400` to `1_209_600`. Expired segments delete via `O(1)` unlink.
* **Exact bucket and chunk math:** `pad_mailbox_ciphertext` reserves a `4 B` LE length prefix inside `MAILBOX_PAD_LARGE_BYTES` (`65,536 B`), yielding `65,532 B` per bucket. Cap each chunk at `60 KiB` net payload (`4 KiB` headroom for header, `chunk_index`, `chunk_count`, AEAD tag, and length prefix). Up to `16` chunks carry `960 KiB` net webhook payload, bound by `manifest_sha256` (reuses `sha2`; zero new `blake3` dependency). Reject non-canonical sizes and non-zero padding bytes on recipient decrypt.
* **Two-level quotas and HTTP `429`:** Set `MAX_MAILBOX_PER_RECIPIENT = 256` `64 KiB` buckets (`<= 16 MiB` exact per recipient) and a `512 MiB` global disk cap across the relay. Evict incomplete chunk sets after `300 s` assembly TTL (`<= 2` active sets per recipient). When a tenant token bucket empties or a recipient/global quota fills, return `HTTP 429` with `Retry-After` (never silent overwrite).
* **Ingress capability and honest trust model:** Require an unguessable per-recipient ingress capability token before `srx-relay` checks quotas or allocates segment bytes. State explicitly that `srx-relay` is trusted for arrival time and untrusted for storage confidentiality: it holds transient plaintext during TLS termination and seals the raw webhook body plus provider signature headers verbatim using ephemeral `X25519` + `HKDF-SHA256` + `ChaCha20-Poly1305` (or `X-Wing` under `identity-pqc`) under the recipient public key. `srx-relay` never writes plaintext to disk. On drain, `srx-bots` verifies provider HMACs locally (`GitHub` carries no timestamp header and deduplicates solely by `X-GitHub-Delivery`).
* **Two-phase `peek`/`ack` and replay ledger:** Replace destructive `fetch_and_drain` with `peek(cursor)` (ordered by monotonic relay sequence), durable commit of `(provider, delivery_key)` to `srx-bots.db`, and `ack(envelope_ids)`. Partition seen-ID caches per recipient as a bounded DoS filter; `srx-bots.db` is the authoritative `14 d` replay ledger across restarts.

### 3. Multi-Principal Team Spaces (`ADR-0036` Proposal)

* **`L0`/`L2` boundary and storage:** Put `SpaceMembershipDag`, signing domain tags, and merge rules in `crates/srx-kernel/src/collab/spaces.rs` (`L0`), re-exported by `crates/srx-collab/src/spaces.rs` (`L2`, matching `crates/srx-collab/src/identity.rs`). Persist DAG nodes and detached wrapped epoch headers in per-Space `0600` `STRICT` WAL `srx-spaces.db` guarded by `O_NOFOLLOW` and `DbCustodyLock`. Emit audit rows via `AuditStore::append_event_with_ext` into frozen `srx-audit.db` (`v1`) using `ext_jcs` keys `srx_space_v1` (`PolicyDecision`) and `srx_edit_approval_v1` (`TaskLifecycle`).
* **Existing `PeerRole` mapping:** Reuse `PeerRole` (`Operator` = Space admin, `Collaborator` = routine operator, `Observer` = read-only). Add `Cedar` invariants `inv-18a` (role enforcement) and `inv-18b` (deny `KioskViewer` / `TvKiosk` both membership writes and sensitive Space reads).
* **Atomic revocation and merge lattice:** Allowed signed DAG ops are `AddMember`, `GrantRole`, `RotateEpoch`, and indivisible `RemoveMemberAndRotate`. Every `RemoveMemberAndRotate` generates a fresh Space DEK and increments the epoch. Apply deterministic causal merge rules:
  * Revocation dominates concurrent writes by the removed principal.
  * Concurrent forks by retained admins merge via `max(parent_epochs) + 1` re-wrap; mutual concurrent admin removals halt with `KeyEquivocationDetected`.
  * Removal of the sole remaining admin fails closed with `LastAdminProtected`.
  * Pre-removal archives remain bound to their old epoch; new writes under obsolete epochs fail closed.
* **Two-level `X-Wing` wrap and detached headers:** Wrap the Space DEK once per principal's member key (`O(N)` independent of device count) rather than per device. Store stanza lists in a detached CAS object referenced by `epoch_header_sha256` (avoiding the `64 KiB` single-packet limit since `64` `X-Wing` stanzas total `~77 KiB`). Gate `X-Wing` behind opt-in `identity-pqc` (`SRX_PQC_SYS_LIB_DIR`), failing closed with no silent downgrade. Raise the Space member-wrap cap separately from `MAX_RECIPIENT_STANZAS = 17` (`srx-identity.db`). Adding seat `65` fails closed with `SpaceSeatLimitExceeded` until an ordered Delivery Service supports `RFC 9420` MLS.
* **Candidate wire table (`TEAM_SPACES_RANGE`, proposed — zero code edits pre-acceptance):**

| Opcode | Name | `SocketPlane` | Purpose |
| :--- | :--- | :--- | :--- |
| `0x0DC0` | `CMD_SPACE_CREATE` | `Client \| Admin` | Create isolated `srx-spaces.db` and genesis DAG node. |
| `0x0DC1` | `CMD_SPACE_LIST` | `Client \| Admin` | List active Spaces, roles, and current epochs. |
| `0x0DC2` | `CMD_SPACE_DAG_APPEND` | `Client \| Admin` | Append signed `AddMember`, `GrantRole`, or `RotateEpoch`. |
| `0x0DC3` | `CMD_SPACE_DAG_SYNC` | `Client \| Admin` | Exchange missing DAG nodes and detached epoch headers. |
| `0x0DC4` | `CMD_SPACE_ROTATE_EPOCH` | `Client \| Admin` | Force fresh Space DEK rotation and wrap. |
| `0x0DC5` | `CMD_SPACE_ROLE_GRANT` | `Client \| Admin` | Update a member's `PeerRole` rung. |
| `0x0DC6` | `CMD_SPACE_MEMBER_REMOVE` | `Client \| Admin` | Append indivisible `RemoveMemberAndRotate`. |
| `0x0DC7` | `CMD_SPACE_APPROVAL_EDIT_CONFIRM` | `Client \| Admin` | Submit `edited_patch_sha256` and receipt for CAS resume. |

`CapFlags::TEAM_SPACES_V1` (`1 << 46`) negotiates this range (leaving `1 << 41..=44` open for [frontier.md](./frontier.md), preserving `1 << 45` for `PTY_CURSOR_V1`, and avoiding `MANDRH_RANGE` and `DRIVE_RANGE`).

---

## Alternatives Considered

### Track 1: Increase `SRX_MOBILE_ABI_VERSION` to `2` or Mutate `BiometricAssertion`

* **Pros:** Allows direct fields on `MobileApprovalCard` and `BiometricAssertion`.
* **Cons:** Breaks positional `postcard` decoding on installed `v1` mobile host shims.
* **Rationale:** Keep `v1` structs frozen; fold digests into `action_digest` on `ApprovalReceipt` and carry metadata via `ExtTlvEntry`.

### Track 1: Stateless HMAC-Signed Hidden Form Input on `srx-web`

* **Pros:** Eliminates pending-edit server memory between step 1 and step 2.
* **Cons:** Leaks encrypted/encoded edit size and complicates atomic single-use nonce invalidation across tabs.
* **Rationale:** Use bounded server-side pending-edit slots (`<= 64`, `<= 120 s` TTL) with atomic `request_id` CAS.

### Track 2: Add SQLite to `srx-relay` for `14 d` Buffering

* **Pros:** Provides built-in WAL crash recovery and SQL TTL indexing.
* **Cons:** Violates the zero-SQLite boundary in `srx-relay` and risks exceeding the `< 40 MiB` RSS target.
* **Rationale:** Use append-only, time-rotated `0600` segment files with `O(1)` unlink and CRC/AEAD tail recovery.

### Track 2: Single Fixed-Size Ring Slab in `srx-relay`

* **Pros:** Caps disk footprint strictly with one file.
* **Cons:** Ring overwrite silently drops unacknowledged `14 d` webhooks and contradicts `HTTP 429`.
* **Rationale:** Use time-rotated segments with explicit `512 MiB` global cap and `HTTP 429` + `Retry-After`.

### Track 3: Extend Single-User `IdLog` for Team Members

* **Pros:** Reuses one DAG type across personal devices and teams.
* **Cons:** Mixes single-user `SRX-RK1-` recovery custody with multi-principal revocation.
* **Rationale:** Keep `IdLog` strictly single-user and place `SpaceMembershipDag` in `srx-kernel::collab::spaces`.

### Track 3: Day-One `RFC 9420` MLS Over Unordered `BlindMailbox`

* **Pros:** Logarithmic `O(log N)` updates for very large teams.
* **Cons:** Unordered `14 d` mailboxes split-brain MLS commit ordering (as noted in [ADR-0025](../adr/0025-identity.md)).
* **Rationale:** Use two-level `X-Wing` wrap (`N <= 64`) in detached CAS headers until an ordered Delivery Service exists.

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| Unauthenticated webhook flood fills relay disk | Blocks valid events | Require per-recipient ingress capability token before quota/write; enforce `512 MiB` cap and `HTTP 429` + `Retry-After`. |
| Relay crashes mid-write or receives partial chunks | Corrupt tail or pinned quota | Per-record AEAD/CRC with tail truncation on boot; evict incomplete chunk sets after `300 s` (`<= 2` active sets/recipient). |
| Destructive drain drops webhooks on host crash | Silent event loss | Two-phase `peek(cursor)` -> durable `srx-bots.db` commit -> `ack(envelope_ids)`. |
| Relay tampers with `received_ns` | Weakens arrival-time checks | Document relay as trusted-for-arrival-time; verify provider HMACs locally (`GitHub` dedupes via `X-GitHub-Delivery`). |
| Edited approval injects secrets or BiDi spoofing | Leaks secret or tricks reviewer | `LinearSecretMatcher` (`HTTP 422`, zero echo), `srx-proto::unicode` checks, HTML escaping, and `ExternalMutation` step-up. |
| Web and mobile race to approve different edits | Double or wrong mutation | Enforce atomic single-use CAS on `request_id` inside `srxd`. |
| Mutual concurrent admin removal or sole-admin delete | Split-brain or lockout | Halt mutual removals with `KeyEquivocationDetected`; reject sole-admin removal with `LastAdminProtected`. |
| Removed member retains old DEK | Reads future Space secrets | Atomic `RemoveMemberAndRotate` generates a fresh DEK; obsolete epochs fail closed on new writes. |

---

## Non-Functional Requirements

* **Relay footprint target:** `srx-relay` must stay below `40 MiB` RSS with zero `rusqlite` dependency.
* **Segment quotas:** `<= 14 d` TTL, `512 MiB` global cap, `256` buckets (`16 MiB` exact) per recipient, `<= 16` × `60 KiB` net chunks (`960 KiB` maximum), `300 s` incomplete-chunk TTL.
* **Mobile ABI:** `SRX_MOBILE_ABI_VERSION` stays `1`; `MobileApprovalCard` and `BiometricAssertion` stay frozen.
* **Web surface:** `srx-web` keeps `0 B JS`, `script-src 'none'`, `form-action 'self'`, `<= 64` pending slots, and `<= 120 s` TTL.
* **Wire isolation:** `CapFlags::TEAM_SPACES_V1` (`1 << 46`) and `TEAM_SPACES_RANGE` (`0x0DC0..=0x0DCF`) do not overlap `1 << 41..=44`, `1 << 45`, `MANDRH_RANGE`, or `DRIVE_RANGE`.
* **Seat scale:** Two-level `X-Wing` wrap (`identity-pqc`) for `N <= 64`; seat `65` fails closed (`SpaceSeatLimitExceeded`).

---

## Strategic Frameworks Crosswalk

| Framework | Canonical Doc | Delta in This Design |
| :--- | :--- | :--- |
| SWOT | [sharbh.md](./sharbh.md) | Adds multi-device team approvals without hosted SaaS custody. |
| STRIDE | [landscape.md](./landscape.md) | Covers ingress DoS, crash loss, edit spoofing, `ExternalMutation` step-up, and DAG forks. |
| Competitive / TCO | [business.md](./business.md) | Targets one `< 40 MiB` zero-SQLite relay instead of hosted webhook queues. |
| JTBD & Switch | [sharbh.md](./sharbh.md) | Supports mobile approval review and shared client Spaces without Postgres. |
| FMEA | [landscape.md](./landscape.md) | Adds `HTTP 429`, `300 s` chunk expiry, `peek`/`ack`, `KeyEquivocationDetected`, and `LastAdminProtected`. |
| GTM | [gtm.md](./gtm.md) | Sequences `v0.3` tracks after `v0.1.0` `ADEMark` and `v0.2` solo bots. |

---

## Detailed Implementation Plan

### Target Files (`Create` / `Modify`)

1. **`adr/0036-spaces.md`** ([ADR-0036](../adr/0036-spaces.md)) and **`adr/README.md`** (`Modify`): Accept `ADR-0036` and reconcile [frontier.md](./frontier.md) ADR numbering before code edits.
2. **`crates/srx-proto/src/version.rs`** (`Modify`): Add `CapFlags::TEAM_SPACES_V1` (`1 << 46`) and `TEAM_SPACES_RANGE` (`0x0DC0..=0x0DCF`).
3. **`crates/srx-mobile/src/types.rs`** and **`crates/srx-mobile/src/security.rs`** (`Modify`): Add `ExtTlvEntry` metadata helpers and `b"srx.assert.edit.v1"` digest folding; keep `MobileApprovalCard` and `BiometricAssertion` frozen.
4. **`crates/srx-web/src/server.rs`**, **`crates/srx-web/src/csp.rs`**, and **`crates/srx-web/src/security.rs`** (`Modify`): Add two-step HTML `<form>` preview and confirmation flow, pending-edit slot cap (`64`, `120 s`), `LinearSecretMatcher` `HTTP 422`, and `form-action 'self'`.
5. **`crates/srx-relay/src/push.rs`**, **`gateway.rs`**, **`config.rs`**, **`main.rs`**, and **`lib.rs`** (`Modify`): Add time-rotated `0600` segments, ingress capability check, `60 KiB` chunks with `manifest_sha256`, `MAX_MAILBOX_TTL_SECS = 1_209_600`, `peek`/`ack`, and `HTTP 429` + `Retry-After`.
6. **`crates/srx-bots/src/webhook.rs`** (`Modify`): Perform local HMAC verification and authoritative `14 d` `(provider, delivery_key)` dedupe after `peek`, then issue `ack`.
7. **`crates/srx-kernel/src/collab/spaces.rs`** (`Create`), **`crates/srx-collab/src/spaces.rs`** (`Create`), and **`crates/srx-policy/policies/baseline.cedar`** (`Modify`): Implement `SpaceMembershipDag`, `srx-spaces.db` (`DbCustodyLock`), atomic `RemoveMemberAndRotate`, detached `epoch_header_sha256` (`identity-pqc`), and `Cedar` `inv-18a`/`inv-18b`.
8. **`tools/srx-xtask/src/arch.rs`** (`Modify`): Add an explicit zero-SQLite ban scoped to `srx-relay` (existing `arch check` does not ban `rusqlite` in `L3`).
9. **Verify workspace (run each command separately):**
   * Run `cargo tree -p srx-relay` and confirm zero `rusqlite` or `libsqlite3-sys` edges.
   * Run `cargo xtask arch check --strict`.
   * Run `cargo test -p srx-mobile -p srx-web -p srx-relay -p srx-bots -p srx-kernel -p srx-collab`.
   * Run `cargo xtask docs sync`.
   * Run `cargo xtask docs check`.

### Verification Gate Table

| Track | Required Test Assertions |
| :--- | :--- |
| Track 1 (`srx-mobile`, `srx-web`) | Frozen `SRX_MOBILE_ABI_VERSION = 1` round-trip; `b"srx.assert.edit.v1"` mismatch rejected; `HTTP 422` zero-echo secret block; `form-action 'self'` + `0 B JS`; atomic `request_id` CAS. |
| Track 2 (`srx-relay`, `srx-bots`) | `0600` segment persistence across restart; `O_NOFOLLOW` symlink rejection; `60 KiB` chunk / `manifest_sha256` verify; `300 s` incomplete-chunk expiry; `peek`/crash/retry/`ack` zero loss; `HTTP 429` + `Retry-After`; zero `rusqlite` in `cargo tree -p srx-relay`. |
| Track 3 (`srx-kernel`, `srx-collab`, `srx-policy`) | `RemoveMemberAndRotate` generates fresh DEK; obsolete epoch denied; `KeyEquivocationDetected` halt; `LastAdminProtected`; `inv-18a`/`inv-18b` `TvKiosk` denial; `SpaceSeatLimitExceeded` at seat `65`; `srx-audit.db` `v1` `ext_jcs` reads cleanly. |

---

## Track A Implementation Ledger

All `v0.3` Track A deliverables landed on `origin/main` with zero new root crates and zero SQLite in `srx-relay`:

| Commit | Scope | Key Modules and Tests |
| :--- | :--- | :--- |
| `e09fc0f95` | Track 1 (`srx-mobile`, `srx-web`) | Frozen `ABI v1`, `srx.assert.edit.v1`, `ExtTlvEntry`, `PendingEditStore`, `form-action 'self'`, `0 B JS`. |
| `aaa099164` | Track 2 (`srx-relay`) | `14 d` `0600` `SegmentedMailboxStore`, `60 KiB` chunks, `HTTP 429` + `Retry-After`, `peek`/`ack`, zero SQLite. |
| `a95cc2f05` | Track 3 (`srx-proto`, `srx-policy`, `srx-kernel`, `srx-collab`, `srx-store`) | `TEAM_SPACES_V1` (`1 << 46`), `0x0DC0..=0x0DCF`, `inv-18a`/`inv-18b`, `SpaceMembershipDag`, `SpacesStore`. |
| `a0599ac0a` | Live daemon and CLI (`srxd`, `srx`) | Live Space RPCs (`0x0DC0..=0x0DC7`), `srx space` CLI, `spaces_daemon_e2e`. |
| `0a62499e0` | Two-phase drain core (`srx-bots`) | `RelayWebhookDrainer` (`peek`/`ack`, `14 d` replay) and `relay_peek_ack_e2e`. |
| `bf37c53d1` | Persistent relay HTTP (`srx-relay`) | `GatewayMailboxBackend` (`14 d` `SegmentedMailboxStore` across restarts) and `gateway_mailbox_persist_e2e`. |
| `1ba2706e1` | Live HTTP drain (`srx-bots`, `srxd`) | Pure-Rust HTTP `peek`/`ack` drain loop, `srx-bots webhook drain` CLI, `srxd` routine dispatch, `relay_http_drain_e2e`. |
| `71b893f90` | Web supervision (`srx-web`) | `0 B JS` `GET /spaces` and `POST /spaces/*` routes, two-step `"Edit Before Approve"`, `spaces_web_e2e`. |

The `SRXMBX2` offset-indexed `SegmentedMailboxStore` refactor (`postcard` `0600` segments, `SRXMBX1` JSON read compatibility) passed the [ADR-0036](../adr/0036-spaces.md) burst benchmark (`crates/srx-relay/tests/segment_rss_bench.rs`) in release mode. For `1,024 × 64 KiB` (`64.00 MiB` ciphertext across `4` recipients), it measured `64.13 MiB` on disk, `72 ms` cold reload, `388 ms` batched drain, and `5.62 MiB` peak RSS (`< 40 MiB` target).

---

## Research Evidence Base

| Paper | Relation | Domain | Role in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar defines `inv-18a` and `inv-18b` role and `TvKiosk` authorization rules. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL supports taint isolation on edited approvals and relayed webhook payloads. |
| [`2612.10400v1`](https://arxiv.org/abs/2612.10400v1) | `baseline` | [transport](../research/transport.md) | PQC migration defines hybrid `X-Wing` parameters for `<= 64`-seat Spaces. |
| [`10.1109/milcom67113.2026.11820137`](https://doi.org/10.1109/milcom67113.2026.11820137) | `threat` | [transport](../research/transport.md) | Key transparency guides untrusted-relay threat analysis and arrival-time limits. |
| [`10.1145/3359591.3359737`](https://doi.org/10.1145/3359591.3359737) | `adopt` | [crdt](../research/crdt.md) | Local-first principles guide offline `14 d` drain and zero-account Spaces. |
| [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) | `adopt` | [crdt](../research/crdt.md) | Eg-walker defines the causal DAG merge model for `SpaceMembershipDag`. |
| [`RFC9420`](https://www.rfc-editor.org/rfc/rfc9420) | `baseline` | [transport](../research/transport.md) | MLS defines the future group key-agreement path after an ordered Delivery Service lands. |
