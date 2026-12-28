# ADR-0036: Multi-Principal Team Spaces, Cross-Device Supervision, and Zero-SQLite BlindMailbox

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-28`
* **Amends:** [ADR-0025](./0025-identity.md), [ADR-0031](./0031-federation.md), [ADR-0034](./0034-rings.md)
* **Scope:** Separate multi-principal `SpaceMembershipDag` (`srx-kernel` `L0` re-exported by `srx-collab` `L2`), per-Space `0600` `srx-spaces.db` with `DbCustodyLock`, atomic `RemoveMemberAndRotate` with fresh DEK, two-level `O(N)` `X-Wing` wrap (`identity-pqc`), `PeerRole` mapping with `Cedar` `inv-18a`/`inv-18b`, frozen `SRX_MOBILE_ABI_VERSION = 1` via `ApprovalReceipt` digest folding and `ExtTlvEntry`, `0 B JS` `srx-web` risk-split edit-confirm with `form-action 'self'`, zero-SQLite time-rotated `0600` `srx-relay` `14 d` segments with `peek`/`ack`, `CapFlags::TEAM_SPACES_V1` (`1 << 46`), and `TEAM_SPACES_RANGE` (`0x0DC0..=0x0DCF`).

## Context

Phase 0 and Phase 1 designs in [design/bots.md](../design/bots.md) isolate solo profiles on one host and suspend paused routines to `0 B` incremental worker RSS. Multi-principal team workflows for `v0.3` ([design/spaces.md](../design/spaces.md)) expose three structural gaps:

* Single-user `IdLog` ([ADR-0025](./0025-identity.md)) tracks one user's devices and cannot handle multi-principal revocation without mixing recovery custody and team authority.
* `srx-relay` holds `BlindMailbox` queues in RAM only, enforces `MAX_MAILBOX_TTL_SECS = 86_400` in `gateway.rs`, uses destructive `fetch_and_drain`, and lacks chunked `> 60 KiB` webhook storage.
* `MobileApprovalCard` and `BiometricAssertion` are frozen `#[serde(deny_unknown_fields)]` positional `postcard` structs under `SRX_MOBILE_ABI_VERSION = 1`, while `0 B JS` `srx-web` cannot perform client-side cryptography.

Seven EGM Goldfish reviewers audited `design/spaces.md` and flagged `L0 -> L2` layering conflicts, `ADR-0036` numbering collision with `design/frontier.md`, slab/chunk math contradictions, and unrotated-removal flaws. This ADR records the reconciled contract.

## Decision

1. **Preserve `L0`–`L4` layering and per-Space custody (`ADR-0034`):** Place `SpaceMembershipDag`, signing domain tags, and deterministic merge rules in `crates/srx-kernel/src/collab/spaces.rs` (`L0`). Re-export them from `crates/srx-collab/src/spaces.rs` (`L2`, matching `crates/srx-collab/src/identity.rs`) so `srxd` (`L0`) has zero `L0 -> L2` Cargo edge. Persist DAG nodes and detached epoch headers in per-Space `0600` `STRICT` WAL `srx-spaces.db` guarded by `O_NOFOLLOW` and `DbCustodyLock`. Keep `srx-identity.db` at `v3`, `srx-kernel.db` at `v13`, and `srx-audit.db` at `v1` using `AuditStore::append_event_with_ext` (`srx_space_v1` / `PolicyDecision`, `srx_edit_approval_v1` / `TaskLifecycle`).
2. **Atomic revocation, fresh DEK, and merge lattice:** Permit `AddMember`, `GrantRole`, `RotateEpoch`, and indivisible `RemoveMemberAndRotate` DAG operations. Require `RemoveMemberAndRotate` to generate a fresh Space DEK and increment the epoch so obsolete epochs fail closed on new writes. Apply deterministic merge rules: revocation dominates concurrent writes by the removed principal; mutual concurrent admin removals halt with `KeyEquivocationDetected`; sole-admin removal fails closed with `LastAdminProtected`.
3. **Two-level `X-Wing` wrap and `identity-pqc` gate:** Wrap the Space DEK once per principal's member key (`O(N)` independent of device count) inside a detached CAS object referenced by `epoch_header_sha256` (avoiding the `64 KiB` packet cap since `64` `X-Wing` stanzas total `~77 KiB`). Gate `X-Wing` behind opt-in `identity-pqc` (`SRX_PQC_SYS_LIB_DIR`), failing closed with no silent downgrade. Enforce a separate `64`-seat member-wrap limit (`SpaceSeatLimitExceeded` at seat `65`) distinct from `MAX_RECIPIENT_STANZAS = 17`.
4. **Reuse `PeerRole` and `Cedar` `inv-18a`/`inv-18b`:** Map Space roles onto existing `PeerRole` (`Operator` = Space admin, `Collaborator` = routine operator, `Observer` = read-only). Add `Cedar` invariants `inv-18a` (role enforcement) and `inv-18b` (deny `KioskViewer`/`TvKiosk` both membership writes and sensitive Space reads).
5. **Freeze `SRX_MOBILE_ABI_VERSION = 1` and risk-split `srx-web`:** Keep `MobileApprovalCard` and `BiometricAssertion` unchanged. Fold `(action_digest, edited_patch_sha256, approval_nonce)` into `action_digest` under `b"srx.assert.edit.v1"` (`b"srx.assert.v1"` when unedited) on existing `ApprovalReceipt`, verified authoritatively by `srxd` with persistent atomic nonce consumption. Carry optional metadata in `ExtTlvEntry` (`EXT_TLV_MUST_UNDERSTAND`). On `0 B JS` `srx-web`, expose `GET /spaces` and `POST /spaces/edit/{preview,confirm}` backed by `PendingEditStore` and `CMD_SPACE_APPROVAL_EDIT_CONFIRM` (`0x0DC7`), with `MAX_BODY_BYTES = 65_536`, `<= 64` pending slots, `<= 120 s` TTL, `LinearSecretMatcher` `HTTP 422` zero-echo, `srx-proto::unicode` checks, `form-action 'self'`, and atomic `request_id` CAS. Confirm low-risk reversible edits via CSRF and nonce; require out-of-band signed `ApprovalReceipt` step-up for `ActionRisk::ExternalMutation`.
6. **Zero-SQLite `14 d` `srx-relay` segments and `peek`/`ack`:** Replace RAM-only `BlindMailbox` queues with append-only, time-rotated `0600` encrypted segment files via `GatewayMailboxBackend` (`O(1)` unlink, `O_NOFOLLOW`, CRC/AEAD tail recovery, zero `rusqlite`, `512 MiB` global cap, `HTTP 429` + `Retry-After`). Raise `MAX_MAILBOX_TTL_SECS` in `gateway.rs` from `86_400` to `1_209_600`. Cap chunks at `60 KiB` net payload inside `MAILBOX_PAD_LARGE_BYTES` (`65,536 B`, `4 B` LE prefix), yielding `960 KiB` max over `<= 16` chunks bound by `manifest_sha256` (reusing `sha2`). Set `MAX_MAILBOX_PER_RECIPIENT = 256` buckets (`16 MiB` exact) and `300 s` incomplete-chunk TTL (`<= 2` active sets). Require per-recipient ingress capability tokens before quota checks. Document `srx-relay` as trusted-for-arrival-time and untrusted-for-storage-confidentiality, sealing raw payloads and provider headers verbatim under recipient public keys for local HMAC verification in `srx-bots` (`GitHub` dedupes solely via `X-GitHub-Delivery`). Replace destructive `fetch_and_drain` with two-phase `peek(cursor)` and `ack(envelope_ids)` after `srx-bots.db` commit, exposed through `srx-bots webhook drain` with `srxd` routine dispatch. Add an explicit zero-SQLite ban scoped to `srx-relay` in `tools/srx-xtask/src/arch.rs`.
7. **Wire reservations and ADR sequencing:** Allocate `CapFlags::TEAM_SPACES_V1 = 1 << 46` (leaving `1 << 41..=44` open for `design/frontier.md` and preserving `1 << 45` for `CapFlags::PTY_CURSOR_V1`) and disjoint `TEAM_SPACES_RANGE = 0x0DC0..=0x0DCF` (`0x0DC0..=0x0DC7`, `SocketPlane::Client | Admin`). Advance `design/frontier.md` draft ADR staging from `ADR-0036..ADR-0039` to `ADR-0037..ADR-0040`.

## Consequences

### Positive

* Keeps `srxd` free of `L0 -> L2` edges, `srx-relay` free of SQLite, `SRX_MOBILE_ABI_VERSION = 1` intact, and `srx-web` at `0 B JS`.
* Eliminates unrotated removal states, destructive webhook loss on crash, global LRU replay collapse, and chunk-size arithmetic bugs.
* Resolves the `ADR-0036` numbering collision with `design/frontier.md`.

### Negative

* High-risk `ActionRisk::ExternalMutation` edits from `srx-web` require one out-of-band confirmation step on a paired device or CLI.
* `X-Wing` team Space wraps require opt-in `identity-pqc` and the excluded `srx-pqc-sys` archive.
* Teams above `64` seats fail closed (`SpaceSeatLimitExceeded`) until an ordered Delivery Service RFC enables `RFC 9420` MLS.

## Alternatives Considered

* **Bump `SRX_MOBILE_ABI_VERSION` to `2` or mutate `BiometricAssertion`:** Rejected because positional `postcard` decoding breaks installed `v1` mobile host shims.
* **Add SQLite or a ring-evicting fixed slab to `srx-relay`:** Rejected because SQLite breaks the zero-SQLite boundary and ring overwrite silently drops unacknowledged `14 d` webhooks.
* **Extend single-user `IdLog` for teams:** Rejected because it mixes `SRX-RK1-` personal recovery custody with multi-principal revocation.
* **Deploy `RFC 9420` MLS over unordered `BlindMailbox`:** Rejected because unordered `14 d` mailboxes split-brain MLS commit ordering ([ADR-0025](./0025-identity.md)).

## Exit Trigger

Revisit this ADR when:

* An ordered Delivery Service RFC lands to unlock `RFC 9420` MLS beyond `64` seats.
* Future `srx-relay` workloads exceed the `< 40 MiB` RSS target. The `SRXMBX2` burst benchmark (`crates/srx-relay/tests/segment_rss_bench.rs`, `1,024 × 64 KiB = 64 MiB` across `4` recipients) measured `5.62 MiB` peak RSS and `64.13 MiB` disk size in release mode.

## Implementation Status

Track A is complete on `origin/main` across eight commits: `e09fc0f95` (Track 1 `srx-mobile`/`srx-web`), `aaa099164` (Track 2 `srx-relay`), `a95cc2f05` (Track 3 `srx-proto`/`srx-policy`/`srx-kernel`/`srx-collab`/`srx-store`), `a0599ac0a` (live `srxd` RPCs and `srx space` CLI), `0a62499e0` (`RelayWebhookDrainer`), `bf37c53d1` (persistent `GatewayMailboxBackend`), `1ba2706e1` (`srx-bots webhook drain` and `srxd` routine dispatch), and `71b893f90` (`0 B JS` `GET /spaces` and `POST /spaces/*`). `SegmentedMailboxStore` now streams offset-indexed `SRXMBX2` (`postcard`) `0600` segments while keeping `SRXMBX1` JSON reads compatible (`5.62 MiB` peak RSS, `72 ms` cold reload, `388 ms` drain for `64 MiB` queued on disk in `segment_rss_bench`).

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar defines `inv-18a` and `inv-18b` role and `TvKiosk` authorization rules. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL supports taint isolation on edited approvals and relayed webhook payloads. |
| [`2612.10400v1`](https://arxiv.org/abs/2612.10400v1) | `baseline` | [transport](../research/transport.md) | PQC migration defines hybrid `X-Wing` parameters for `<= 64`-seat Spaces. |
| [`10.1109/milcom67113.2026.11820137`](https://doi.org/10.1109/milcom67113.2026.11820137) | `threat` | [transport](../research/transport.md) | Key transparency guides untrusted-relay threat analysis and arrival-time limits. |
| [`10.1145/3359591.3359737`](https://doi.org/10.1145/3359591.3359737) | `adopt` | [crdt](../research/crdt.md) | Local-first principles guide offline `14 d` drain and zero-account Spaces. |
| [`2409.14252v1`](https://arxiv.org/abs/2409.14252v1) | `adopt` | [crdt](../research/crdt.md) | Eg-walker defines the causal DAG merge model for `SpaceMembershipDag`. |
| [`RFC9420`](https://www.rfc-editor.org/rfc/rfc9420) | `baseline` | [transport](../research/transport.md) | MLS defines the future group key-agreement path after an ordered Delivery Service lands. |

## Cross-References

* [Team Spaces Design (`v0.3`)](../design/spaces.md)
* [Bots Phase 0/1 Design](../design/bots.md)
* [Frontier Brief](../design/frontier.md)
* [ADR Index](./README.md)
* [ADR-0025](./0025-identity.md) | [ADR-0031](./0031-federation.md) | [ADR-0034](./0034-rings.md)
