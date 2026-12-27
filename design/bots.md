# Sharbh Persistent Teammates, Spaces, and Supervised Automations (v0.2–v0.4)

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Draft
* **Date:** `2026-12-28`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Identity Core](./identity.md) | [Code Mode](./codemode.md) | [Mandrh Pointer](./mandrh.md) | [Five-Layer Rings](./rings.md) | [Protocols](./protocols.md) | [Cloud Sandboxes Dossier](../dossiers/cloud-sandboxes/README.md) | [ADR-0031](../adr/0031-federation.md) | [ADR-0032](../adr/0032-codemode.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0035](../adr/0035-protocols.md)

--------------------------------------------------------------------------------

## Overview

This document defines the `v0.2–v0.4` design to extend Sharbh with persistent AI teammates, isolated Spaces, durable approval-pausing automations, and cross-device supervision. It addresses the four capability gaps in `elie222/rakazo` (`Apache-2.0`) through surgical composition over existing Sharbh primitives (`ADR-0031`, `ADR-0032`, `ADR-0033`, `ADR-0034`, `FF-033`, `FF-034`, `FF-099..104`).

The target users are solo developers, homelab operators, and regulated teams. These users run autonomous bot workflows across separate personal, work, and client boundaries. They do not want PostgreSQL, Docker, or third-party SaaS OAuth aggregators.

This design follows the finalized **Option B + Option C** pivot:

* **Option B (Architecture):** Compose new capabilities inside existing Sharbh layers and schemas with zero new root crates and zero `L0` bloat.
* **Option C (Execution Gate):** Freeze new feature implementation until the `v0.1.0` `21`-crate `L0+L1` `CUJ 1` core ships signed `ADEMark` receipts.
* **Independent `L4` Hardening Wave:** Fix six live pre-existing bugs in `srx-bots`, `srx-webview`, and `srx-relay` before `v0.2` feature work starts.

## The Problem

Developers and operators need four capabilities that `elie222/rakazo` provides as a standalone product:

1. Isolated bot computers with live human browser takeover and handback for SSO, 2FA, and CAPTCHA steps.
2. Hard tenant boundaries (`Spaces`) that separate bot memory, files, rooms, and credentials on one host.
3. Durable multi-step automations that pause for human approval, survive crashes and laptop sleep, and call arbitrary REST APIs.
4. Cross-device supervision to inspect runs, approve gates, and take over auth prompts from web and mobile clients.

Reusing or mirroring Rakazo directly breaks Sharbh invariants in three ways:

* **Heavy server stack:** Rakazo requires PostgreSQL, Prisma, Graphile Worker, Docker, and Electron. Sharbh keeps local execution on SQLite WAL and native OS sandboxes with zero Docker daemon overhead.
* **Sovereignty risk:** Rakazo routes app OAuth tokens through third-party SaaS aggregators such as Composio and Pipedream Connect. Sharbh keeps secrets local inside `srx-proxy` and OS keychains.
* **Post-takeover taint leak:** Handback after human login lets prompt injection in page DOM abuse authenticated sessions unless origin pinning, epoch invalidation, and trust-rank clamping apply.

The Goldfish audit also found concrete codebase gaps and six live `L4` defects that block a naive build:

1. `srx-webview` contains static rasterizers (`resvg`, `hayro`, `image`, `miniz_oxide`) and an in-memory simulator, with zero HTML or JavaScript engine.
2. `srx-proxy` has no `--broker` flag; it only reads static startup JSON (`--broker-stdin-json`, `64 KiB` cap).
3. `srx-bots::BrokerTokenRef` requires `keychain:<id>`, while `srx-sandbox::parse_broker_secret_ref` requires `keychain://<service>/<account>` and rejects single-colon values.
4. `WebviewAction::SubmitForm` and `FileUpload` accept a plain forgeable `user_approved: bool` without an `ApprovalReceipt`.
5. `srx-bots::run_look_around` creates a zero-key `CedarPolicyEngine::new([0u8; 32])` with dummy session metadata.
6. `srx-bots::run_memory_upkeep` sorts by `updated_ns DESC` instead of `trust_rank DESC`, so untrusted entries evict `OperatorSigned` memory.
7. `GroupRoom::post_signed_message` trusts caller-supplied `msg.source_rank` instead of daemon-tracked rank.
8. `WebhookVerifier` supports only `HMAC(timestamp.nonce.body)` and holds replay nonces in RAM only; `srx-relay` `bot_queue` and `AutomationTriggerGate` buckets are also RAM-only.

This design solves those gaps without duplicating existing containers (`ADR-0031` profiles, `FF-241` `roam_places`, `Vault 0..=4`) or checkpoint engines (`ADR-0032` `ptc_checkpoints`, `FF-033` `decision_gates`, `FF-034` `local_automations`).

## Goals

### 1. Independent `L4` Hardening Wave

* Unify `srx-bots::BrokerTokenRef` with `srx-sandbox::BrokerSecretRef` (`keychain://<service>/<account>`, `aws://`, `op://`) and reject malformed references.
* Replace forgeable `user_approved: bool` in `WebviewAction::SubmitForm` and `FileUpload` with verified `ApprovalReceipt` checks.
* Wire `run_look_around` to the real host `CedarPolicyEngine`, active `SessionId`, and effective `EgressTier`.
* Fix `run_memory_upkeep` so retention protects higher `TrustRank` entries from eviction by lower-trust bursts.
* Enforce daemon-tracked `sender_effective_session_rank` in `GroupRoom::post_signed_message` and ignore caller-claimed rank raises.
* Add provider HMAC profiles (`GitHub`, `Slack`, `Stripe`, `Srx`) and durable SQLite replay state for webhooks and bridge queues, with regression tests for all six fixes.

### 2. `v0.2` Goals (Post-`v0.1.0` GA)

* Unify tenant isolation over `ADR-0031` `<state_dir>/profiles/<slug>` `0700` directories, `FF-241` `roam_places`, and additive `space_dek_wraps` while keeping `Vault 0..=4` intact.
* Add fail-closed `inv-17a-space-isolation` Cedar `forbid` rules so new Space actions cannot fall through `base-permit-safe-defaults`.
* Stratify shared Space memory into separate quota-bounded `TrustRank` lanes (`Verified`, `Tool`, `External`) with a caller `min_trust_rank` read-floor and a zero-tool human-verified promotion funnel.
* Compose approval-pausing automations strictly over `ADR-0032` `ptc_checkpoints`, `FF-033` `decision_gates`, and `FF-034` `local_automations`.
* Enforce two-phase step intent (`Pending -> Dispatching -> AmbiguousInFlight | Committed`) so crashes on `NonIdempotent` actions halt for human reconciliation.
* Bind every resume `ApprovalReceipt` to a `GatePreconditionSnapshot` (`head_oid`, `policy_epoch`, `step_input_digest`, `<= 24 h` TTL) and execute resumes off `Lane::Serial`.
* Ship an optional, feature-gated JSON-only OpenAPI `3.0`/`3.1` AOT catalog (`<= 2 MiB`, `<= 16` `$ref` depth, zero external `$ref`, pinned SHA-256 allowlist) served lazily through `CMD_MCP_SEARCH` (`<= 5` stubs, `< 1,500` tokens) and a dynamic `srx-proxy` `BrokerRouteManifest`.

### 3. `v0.3` Goals

* Extend `srx-web` (`0 B JS`, `INV-SURF-06`) and frozen `SRX_MOBILE_ABI_VERSION = 1` `srx-mobile` with domain-typed approval cards (Email, API Mutation, Cross-Space Transfer), batch review, and local canonical payload hashing before biometric signature.
* Deliver `< 2 KiB` scrubbed semantic form and OTP prompts on mobile/web for remote login handoff, plus WebAuthn hybrid/caBLE QR forwarding.
* Add durable `srx-relay` `BlindMailbox` webhook buffering (`14 d` TTL) and optional HTTPS JMAP (`RFC 8620`) triggers routed through `srx-proxy`.

### 4. `v0.4` Goals

* Reserve substrate-agnostic `RemoteViewportStream` control-plane opcodes inside `0x0D97..=0x0D9F` for `Mandrh` `Tier1MicroVm` and `QOI/Zstd` tile compartments kept strictly inside `./mandrh` (`MN-1`).
* Enforce an out-of-band signed `TakeoverLease` that mutes `WebviewIpcServer` during login, pins post-login `VaultOrigin`, increments `frame_epoch`, and clamps resumed bot context to `TrustRank = 0`.
* Enforce biometric step-up (`FF-091`) and `<= 120 s` idle veil expiry on remote takeover sessions.

### 5. Standing Invariants

* Zero `v0.1.0` (`21`-crate `L0+L1` `CUJ 1`) changes or schedule impact.
* Preserve the `44`-crate root workspace wall, `ADR-0034` Zero-Tax `L0`, `K-INV-15` (zero TLS/HTTP/`iroh` in `srxd`), and strict one-way `mandrh -> sharbh` isolation (`ADR-0033`).
* Keep `srx-audit.db` frozen at `user_version = 1` and reuse existing `v0.1` `AuditCategory` variants; store new audit records inside `ext_jcs` keys (`srx_space_v1`, `srx_routine_v1`, `srx_takeover_v1`, `srx_trigger_v1`).
* Pass `cargo xtask arch check --strict` and keep `srx-bots` free of direct Cargo dependencies on `srx-webview`.

## Non-Goals

* Pre-`v0.1.0` implementation of new Rakazo-parity features.
* New root workspace crates beyond `44`.
* Mandatory PostgreSQL, Prisma, Graphile Worker, or Docker runtime dependencies.
* Third-party SaaS OAuth aggregators (Composio, Pipedream Connect) or hosted Sharbh token proxies.
* Native IMAP/SMTP trigger or send workers in `v0.2` (use `Interop` bridges to `FF-104` webhooks, or HTTPS JMAP in `v0.3`).
* Raw pixel-streamed browser takeover on `srx-web` (`INV-SURF-06`) or `srx-mobile` (`SRX_MOBILE_ABI_VERSION = 1`) in `v0.2–v0.3`.
* Any DDL or `AuditCategory` enum change to frozen `srx-audit.db` (`user_version = 1`).
* Any `Firecracker` or `QOI/Zstd` tile codec linkage inside Track A Sharbh crates.
* A fourth standalone routine checkpoint engine or duplicate `L0` bot tables inside `srxd` or `srx-kernel.db`.
* Breaking changes to the 8-symbol `srx_mobile.h` ABI.

## Open Questions

None. `OQ-1` (`ProfileSpace` over `ADR-0031` `0700` directories plus unified `SrxId` `space_dek_wraps`) and `OQ-2` (Track A `v0.4` out-of-process `Interop` Chromium/CDP inside `Tier2OsSandbox` plus `Mandrh` `Tier1MicroVm` escalation) are resolved in the Technical Plan below.

## Critical User Journeys (CUJs)

### CUJ 1: Hardened Bot Room and Brokered Connector Execution (L4 Hardening)

* **Given**: An operator configures a bot connector with a `BrokerSecretRef` (`keychain://github/bot-token`), a `GroupRoom` with two bots, and a `srx-webview` action policy.
* **When**: A webhook-tainted bot posts a room message claiming `TrustRank::OperatorSigned`, or requests `WebviewAction::SubmitForm` with `user_approved: true` and no signed `ApprovalReceipt`.
* **Then**: `GroupRoom` overrides the claimed rank with the daemon-tracked `sender_effective_session_rank`, `srx-webview` rejects the form action for missing `ApprovalReceipt`, `srx-bots` accepts only canonical `keychain://` references, and `run_look_around` checks the real host `CedarPolicyEngine`.

### CUJ 2: Multi-Tenant Space Isolation and Shared Memory Promotion (`v0.2`)

* **Given**: One `srxd` host stores a `Personal` Space and a `ClientA` Space in isolated `0700` directories with separate `space_dek_wraps` and Cedar `SpaceId` policies. A webhook triage bot and a coding bot share `ClientA`.
* **When**: The triage bot receives `128` untrusted external webhook events and writes summaries to `ClientA` shared memory. Next, the coding bot runs a task in `ClientA`, and the operator reviews excluded notes.
* **Then**: All `128` entries land in the `External` lane and evict zero `OperatorSigned` entries. The coding bot reads only entries at or above its `min_trust_rank` floor and displays the excluded-note count. The coding bot cannot read `Personal` data. Only a human-signed promotion receipt moves a verified distilled note into the `Verified` lane.

### CUJ 3: Durable Approval-Pausing Automation Across Laptop Sleep (`v0.2–v0.3`)

* **Given**: A laptop sleeps while a self-hosted `srx-relay` buffers an incoming GitHub webhook in `BlindMailbox`. An automation triggers a multi-step workflow whose final step is `ActionRisk::ExternalMutation`.
* **When**: The laptop wakes, runs the automation through `ptc_checkpoints` and `decision_gates`, pauses for approval, and reaps the worker to `0 B` RSS. Later, the operator opens the domain-typed approval card on `srx-mobile` or `0 B JS` `srx-web`, verifies the canonical payload hash, and approves with biometric step-up.
* **Then**: Before the final step dispatches, `srxd` checks `GatePreconditionSnapshot` (`head_oid`, `policy_epoch`, `step_input_digest`, `<= 24 h` TTL) off `Lane::Serial`. A crash after external dispatch marks the step `AmbiguousInFlight` and halts for human reconciliation instead of sending a duplicate request.

### CUJ 4: Origin-Locked Human Browser Takeover and Handback (`v0.4`)

* **Given**: A bot running inside a `Mandrh` `Tier1MicroVm` (or selected Track A `Interop` browser backend) hits an SSO login, 2FA OTP prompt, or CAPTCHA.
* **When**: The operator starts takeover from desktop, or receives a `< 2 KiB` semantic form prompt / hybrid Passkey QR on `srx-mobile`, completes login, and hands control back.
* **Then**: A signed `TakeoverLease` mutes `WebviewIpcServer` during login so zero OTPs, passwords, or cookies reach model context. On handback, Sharbh pins the post-login `VaultOrigin` allowlist, increments `frame_epoch` to invalidate stale `@eN` refs, clamps resumed bot context to `TrustRank = 0`, and records the event under `ext_jcs` key `srx_takeover_v1` in frozen `srx-audit.db v1`.

## Technical Plan (Architecture)

This plan stays inside the `44`-crate workspace wall, preserves `ADR-0034` Zero-Tax `L0` boundaries, and enforces strict one-way `mandrh -> sharbh` isolation (`ADR-0033`). Zero direct Cargo edge links `srx-bots` to `srx-webview`; all bot-to-browser calls cross UDS IPC and `srxd` Cedar checks.

```mermaid
flowchart LR
    WEB["srx-web (0 B JS, INV-SURF-06)"] --> RLY["srx-relay (BlindMailbox 14 d)"]
    MOB["srx-mobile (ABI v1, ext_bytes TLV)"] --> RLY
    RLY --> SRXD["srxd (L0 IPC, Cedar, Lease Gate)"]
    SRXD --> STORE["srx-store (SQLite WAL, CAS Pointers)"]
    SRXD --> IDDB["srx-identity.db v4 (space_dek_wraps)"]
    SRXD --> PROXY["srx-proxy (BrokerRouteManifest, Egress)"]
    SRXD --> BOTS["srx-bots (L4, 3-Lane Memory, Rooms)"]
    SRXD --> WV["srx-webview (BrowserTakeoverBackend)"]
    WV --> CHROME["Tier2OsSandbox (Interop Chromium, max 2)"]
    MN["Mandrh mn-vmm (Tier1MicroVm, QOI/Zstd)"] -. "0x0D97..=0x0D9B one-way" .-> SRXD
```

### 1. Independent `L4` Hardening Wave (Six Live Fixes)

These six fixes ship in `srx-bots`, `srx-webview`, `srx-sandbox`, and `srx-relay` before `v0.2` feature work starts:

* **Canonical broker secret references:** Replace `srx-bots::BrokerTokenRef` single-colon syntax (`keychain:<id>`) with `srx-sandbox::BrokerSecretRef` (`keychain://<service>/<account>`, `aws://`, `op://`). Require a valid `ProfileSpace` ID prefix on every lookup.
* **Signed browser action approval:** Remove `user_approved: bool` from `WebviewAction::SubmitForm` and `FileUpload`. Require a signed `ApprovalReceipt` bound to the canonical action digest and active `frame_epoch`.
* **Live policy checks in `run_look_around`:** Pass the active host `CedarPolicyEngine`, real `SessionId`, and effective `EgressTier` into `srx-bots::run_look_around`. Remove `CedarPolicyEngine::new([0u8; 32])` and dummy session constants.
* **Trust-safe memory eviction:** Update `srx-bots::run_memory_upkeep` to sort by `(trust_rank DESC, updated_ns DESC)` with separate per-lane caps. Lower-trust bursts cannot evict `OperatorSigned` entries.
* **Daemon-tracked room sender rank:** Compute `sender_effective_session_rank` inside daemon and room state for `GroupRoom::post_signed_message`. Clamp `msg.source_rank = msg.source_rank.min(sender_effective_session_rank)`.
* **Multi-provider webhook HMAC and durable replay:** Add `WebhookProviderProfile` (`GitHub`, `Slack`, `Stripe`, `Srx`). Persist `WebhookVerifier.seen`, `AutomationTriggerGate.hourly_buckets`, and `srx-relay` `bot_queue` plus `bot_seen_set` in SQLite tables with dead-letter queue (`DLQ`) rows.

### 2. `ProfileSpace` Isolation and Trust-Stratified Memory (`v0.2`, `OQ-1`)

* **Physical directory isolation:** Map each `ProfileSpace` 1:1 to a `0700` `ADR-0031` directory (`<state_dir>/profiles/<slug>`). Each directory holds its own bot database, webhook replay tables, and `FF-241` `roam_places`.
* **Orthogonal key hierarchy:** Keep `Vault 0..=4` and `DeviceCert.vault_mask` (`u8`) unchanged. Add `space_dek_wraps` in `srx-identity.db v4` after a mandatory pre-DDL `VACUUM INTO` backup. Derive personal `ProfileSpace` DEKs under the single `SrxId` and `SRX-RK1-` recovery root. Wrap shared team `ProfileSpace` DEKs to active member `DeviceCert`s (`N <= 32`) via `IdLog` epoch rotation.
* **Fail-closed Cedar rules:** Add `inv-17a-space-isolation` `forbid` rules before `base-permit-safe-defaults` in `crates/srx-policy/policies/baseline.cedar:675`. Keep `space_id` optional and defaulted to `SpaceId::DEFAULT` in `PolicyContext` for `v0.1.0` compatibility.
* **Per-`ProfileSpace` quotas:** Partition global singleton limits (`MAX_WEBVIEW_PROFILES`, `MAX_VAULT_ENTRIES`, `MAX_AUTOMATION_BUCKETS`, `MAX_SANDBOX_HANDLES`, `MAX_PROXY_SESSIONS`) by `ProfileSpace` ID to block noisy-neighbor exhaustion.
* **Three-lane shared memory:** Split shared `ProfileSpace` memory into quota-bounded `Verified`, `Tool`, and `External` lanes. Default coding bots to a `min_trust_rank` read-floor and show the excluded count (`N unverified notes excluded`). Run explicit tainted reads inside a quarantined read-only sub-turn. Use zero-tool `run_memory_upkeep` to emit human-signed promotion diffs. Route cross-`ProfileSpace` copies through one airlock (`LinearSecretMatcher`, `ApprovalReceipt`, and `DeclassificationReceipt`).
* **Glossary registration:** Register single-word Technical Names `ProfileSpace`, `TakeoverLease`, and `RoutineGate` in `.srx/ste-glossary.toml`. Zone-1 UI labels stay in plain English (`"Profile"`, `"Automation"`, `"Pause"`, `"Resume"`).

### 3. Durable Approval-Pausing Automations and Brokered OpenAPI Catalog (`v0.2`)

* **Reuse existing engines:** Compose automations directly over `ADR-0032` `ptc_checkpoints` (`srx-ptc-ckpt-v1`), `FF-033` `decision_gates` plus `orchestration_runs`, and `FF-034` `local_automations`. Add zero fourth checkpoint engines and zero `L4` bot tables inside `srx-kernel.db`.
* **Two-phase step intent:** Record each external step in `tool_exec_journal` with a deterministic `idempotency_key` and state transitions `Pending -> Dispatching -> AmbiguousInFlight | Committed`. A crash during `Dispatching` on a `NonIdempotent` step enters `AmbiguousInFlight` and halts for human reconciliation before any retry.
* **CAS-backed WAL efficiency:** Write large routine payloads and checkpoints as encrypted CAS blobs with `32 B` BLAKE3 references in SQLite. Keep `PRAGMA synchronous = FULL` flushes restricted to state transitions.
* **Zero-RSS sleep and safe resume:** On `RequireApproval`, release all active leases, persist `GatePreconditionSnapshot` (`head_oid`, `policy_epoch`, `step_input_digest`, `<= 24 h` TTL), send a `<= 2,600 B` `EncryptedPushBox`, and stop the worker to `0 B` RSS. On approval, check preconditions and execute resume work off `Lane::Serial`. Apply `MissedSchedulePolicy::CoalesceToOne` by default after laptop sleep.
* **Optional JSON-only OpenAPI AOT catalog (`--features openapi-aot`):** Compile pinned JSON OpenAPI `3.0`/`3.1` specs (`<= 2 MiB`, `<= 16` `$ref` depth, zero external `$ref`, zero `servers[].url` host templates, human SHA-256 `(METHOD, path)` allowlist) into CAS once. Inject zero tool schemas into `Zone 0`; serve `<= 5` stubs (`< 1,500` tokens) lazily via `CMD_MCP_SEARCH`. Add dynamic `BrokerRouteManifest` reload and single-flight OAuth2 refresh in `srx-proxy` (`srx-sandbox`). Map `POST`, `PUT`, `PATCH`, and `DELETE` operations to `ActionRisk::ExternalMutation` (`RequireApproval`).

### 4. Cross-Device Supervision and Edge Buffering (`v0.3`)

* **Surface and ABI walls:** Keep `srx-web` strictly `0 B JS` (`INV-SURF-06`). Keep `SRX_MOBILE_ABI_VERSION = 1` and the `8`-symbol `srx_mobile.h` ABI frozen. Carry `ProfileSpace` metadata inside `EXT_TAG_PROFILE_SPACE = 0x0008` TLV bytes.
* **Domain-typed approval cards:** Extend `MobileApprovalCard` and `srx-web` Operator forms with typed views for Email, API Mutation, and Cross-Space Transfer, plus batch review and `"Edit Before Approve"`. Clients pull the `<= 64 KiB` scrubbed payload over E2EE `iroh`/`srx-relay` and hash it locally before signing `BiometricAssertion` (`FF-091`).
* **Semantic login prompts:** Project login forms as `< 2 KiB` scrubbed semantic schemas (`email`, `password`, `one-time-code`) for native mobile autofill. Forward WebAuthn hybrid/caBLE QR URIs for native phone Passkeys.
* **Edge buffering and mail triggers:** Buffer webhooks on self-hosted `srx-relay` `BlindMailbox` (`14 d` TTL) for sleeping laptops. Add optional HTTPS JMAP (`RFC 8620`) triggers routed through `srx-proxy`. Omit native IMAP and SMTP workers from `v0.2`.

### 5. Split-Tier Bot Computers and Origin-Locked Takeover (`v0.4`, `OQ-2`)

* **Backend trait boundary:** Add `BrowserTakeoverBackend` inside `srx-webview`. Route all bot commands through `srxd` UDS IPC and Cedar checks.
* **Track A laptop tier:** Launch an opt-in user-installed Chromium binary (`Interop`) per `(ProfileSpace, Bot)` inside `Tier2OsSandbox` (`Seatbelt`, `Landlock`, `seccomp`) with a `0700` profile directory. Enforce a hard cap of `<= 2` active browsers on `<= 16 GiB` RAM with LRU hibernation.
* **Mandrh host tier (`MN-1`):** Run `Tier1MicroVm` and `QOI/Zstd` 2D tile streaming strictly inside `./mandrh` (`ADR-0033` one-way `mandrh -> sharbh`). Negotiate control state over substrate-agnostic `srx-proto` opcodes `0x0D97..=0x0D9B`.
* **Out-of-band `TakeoverLease` and handback barrier:** A signed `TakeoverLease` hard-mutes `WebviewIpcServer` during login (zero DOM, console, or network events reach model context) and suspends the `WebviewSupervisor` `60 s` idle reap. Remote takeover requires biometric step-up (`FF-091`), applies a `<= 120 s` idle veil, and binds every input event to `(lease_id, frame_epoch, origin_sha256)`. On handback, Sharbh pins the post-login `VaultOrigin` allowlist, increments `frame_epoch` to invalidate pre-takeover `@eN` refs, and clamps resumed bot context to `TrustRank = 0`.

### 6. Protocol Allocations, Frozen Audit Contract, and Diagnostics

| Surface / Contract | Allocation / Rule | Compatibility Note |
| :--- | :--- | :--- |
| `CapFlags` (`srx-proto/src/version.rs`) | `PROFILE_SPACE_V1 = 1 << 41`, `REMOTE_VIEWPORT_V1 = 1 << 42` | Disjoint from `ADR-0035` (`1 << 39..=40`). |
| Extension TLV (`srx-proto/src/version.rs`) | `EXT_TAG_PROFILE_SPACE = 0x0008` | Non-critical TLV; preserves `SRX_MOBILE_ABI_VERSION = 1`. |
| `rpc_kind` (`0x0D97..=0x0D9B`) | `CMD_VIEWPORT_OPEN` (`0x0D97`), `CMD_VIEWPORT_TAKEOVER_START` (`0x0D98`), `CMD_VIEWPORT_TAKEOVER_HANDBACK` (`0x0D99`), `CMD_VIEWPORT_INPUT` (`0x0D9A`), `CMD_VIEWPORT_CLOSE` (`0x0D9B`) | Substrate-agnostic control-plane opcodes inside reserved `MANDRH_RANGE`. |
| Frozen `srx-audit.db v1` | Reuse `v0.1` `AuditCategory` variants strictly | Store structured fields under `ext_jcs` keys `srx_space_v1`, `srx_routine_v1`, `srx_takeover_v1`, and `srx_trigger_v1`. |
| Diagnostics CLI | `srx diag <routine|space|triggers|takeover>`, `srx doctor --bots` | Surfaces stuck `AmbiguousInFlight` steps, DLQ depth, quota usage, and active leases. |

## Alternatives Considered

### Alternative A: Full 1:1 Rakazo-Parity Scope (Option A)

* **Pros**: Matches every headline feature in `elie222/rakazo`, including native IMAP/SMTP and live mobile pixel streaming.
* **Cons**: Breaches `ADR-0034` Zero-Tax `L0` boundaries, duplicates `ADR-0031`, `ADR-0032`, and `FF-241`, breaks `INV-SURF-06` (`0 B JS` `srx-web`) and frozen `SRX_MOBILE_ABI_VERSION = 1`, adds `2.5–6 GiB` laptop RAM load, and conflicts with `ADR-0035` and `ADR-0027` on native IMAP/SMTP OAuth refresh tokens.
* **Reason for Rejection**: Rejected by author: violates `ADR-0034`, `INV-SURF-06`, and frozen `v0.1.0` boundaries while adding high maintenance risk before `v0.1.0` ships (blockers `B-1` through `B-8` in `concepts_brief.md`).

### Alternative B: Logical `space_id` Partitions in One Shared Bot DB (`OQ-1`)

* **Pros**: Simplifies fast single-daemon switching between Spaces and enables unified queries across rows.
* **Cons**: Adds a fifth container tier beside `Profile`, `Place`, `Workspace`, and `Vault`, and allows one missing `WHERE space_id = ?` predicate or backup leak to expose Personal and Client data together.
* **Reason for Rejection**: Rejected by author: `ADR-0031` already chose physical directory isolation to prevent single-database cross-tenant exposure.

### Alternative C: Pure `ADR-0031` Independent Profiles With Separate `SrxId` Per Space (`OQ-1`)

* **Pros**: Needs zero `srx-identity.db v4` schema change and gives each tenant a separate identity root.
* **Cons**: Forces operators with 4 or more client spaces on one laptop and phone to store, sync, and re-enroll separate identity roots and `SRX-RK1-` recovery kits.
* **Reason for Rejection**: Rejected by author: excessive key-custody friction degrades recovery hygiene compared to `space_dek_wraps` derived under one `SrxId` root.

### Alternative D: Embedded Track A MicroVM Runner or Multi-Daemon `srxd` Per Space

* **Pros**: Gives laptop bots hardware-level guest isolation or strict process-level daemon separation.
* **Cons**: Duplicates `mn-vmm` inside `./mandrh` (`ADR-0033`), multiplies idle daemon RAM on laptops, and violates Sharbh's zero-Docker-default posture.
* **Reason for Rejection**: Rejected by author: `Mandrh` already owns `Tier1MicroVm` guests, and `ADR-0033` keeps Track A free of `mandrh` runtime dependencies.

### Alternative E: Third-Party SaaS OAuth Aggregators (Composio and Pipedream Connect)

* **Pros**: Supplies quick pre-built OAuth integrations for dozens of hosted SaaS apps.
* **Cons**: Exports OAuth refresh tokens and user payloads to third-party clouds, breaking local-first sovereignty (`P-01`–`P-03`) and `srx-proxy` secret custody.
* **Reason for Rejection**: Rejected by author: Sharbh keeps credential injection local inside `srx-proxy` and OS keychains with zero SaaS token brokers.

### Alternative F: Mandrh-Only Takeover or Platform Webviews (`WKWebView` / `WebView2` Only) on Track A (`OQ-2`)

* **Pros**: Mandrh-only leaves zero browser RAM tax on laptops. Platform webviews avoid external Chromium binaries on macOS and Windows.
* **Cons**: Mandrh-only blocks laptop users without a `Mandrh` appliance from local portal logins. `WKWebView` and `WebView2` drop Linux desktop parity (`deny.toml` bans `LGPL` `webkit2gtk-sys` and `gtk4-sys`) and double OS proxy maintenance.
* **Reason for Rejection**: Rejected by author: out-of-process `Interop` Chromium/CDP inside `Tier2OsSandbox` (`<= 2` active on `<= 16 GiB` RAM) preserves three-OS laptop parity without bundling `LGPL` crates.

--------------------------------------------------------------------------------

## Non-Functional Requirements

### Security and Privacy

* **Fail-closed authorization:** Place `inv-17a-space-isolation` `forbid` rules before `base-permit-safe-defaults` in `baseline.cedar:675`.
* **Cryptographic boundaries:** Keep per-`ProfileSpace` directories at mode `0700` with `space_dek_wraps` (`N <= 32` member `DeviceCert`s) and zero plaintext secrets in guest or model context. All outbound tokens stay behind `srx-proxy` `BrokerSecretRef`.
* **Takeover safety:** `TakeoverLease` hard-mutes `WebviewIpcServer`, requires biometric step-up (`FF-091`) on remote sessions, applies a `<= 120 s` idle veil, pins post-login `VaultOrigin`, bumps `frame_epoch`, and clamps resumed bot context to `TrustRank = 0`.
* **Payload integrity:** Remote approvals pull `<= 64 KiB` scrubbed payloads over E2EE `iroh`/`srx-relay` and hash canonical bytes locally before signing `BiometricAssertion`.
* **Frozen audit log:** Keep `srx-audit.db` at `user_version = 1` and reuse existing `v0.1` `AuditCategory` variants. Write new records under `ext_jcs` keys (`srx_space_v1`, `srx_routine_v1`, `srx_takeover_v1`, `srx_trigger_v1`).

### Performance, RAM, and Token Budgets

* **Daemon idle memory:** Keep `srxd` below `50 MiB` idle RSS and `srx-relay` below `40 MiB` idle RSS.
* **Paused routine memory:** Keep worker RSS at `0 B` while paused at `RequireApproval`.
* **Laptop browser cap:** Limit Track A `Interop` Chromium/CDP instances to `<= 2` active browsers on `<= 16 GiB` RAM hosts, with LRU hibernation.
* **OpenAPI token budget:** Keep lazy `CMD_MCP_SEARCH` discovery at `<= 5` stubs (`< 1,500` tokens), versus `25k–120k` tokens for raw specs.
* **Wire and WAL budgets:** Keep `EncryptedPushBox <= 2,600 B`, inline RPC payloads `<= 64 KiB`, and mobile semantic form projections `< 2 KiB`. Store large routine payloads as encrypted CAS blobs with `32 B` BLAKE3 pointers so `PRAGMA synchronous = FULL` flushes only on state transitions.

### Rollout, Backward Compatibility, and Rollback

* **Release gate (Option C):** Freeze `v0.2–v0.4` feature implementation until `v0.1.0` (`21`-crate `L0+L1` `CUJ 1`) ships signed `ADEMark` receipts. Ship the `6`-bug `L4` hardening wave independently.
* **Opt-in feature flags:** Keep `--features openapi-aot` and `--features mail-jmap` disabled by default.
* **Wire and policy compatibility:** Default `PolicyContext.space_id` to `SpaceId::DEFAULT` for `v0.1.0` callers. Keep `SRX_MOBILE_ABI_VERSION = 1` frozen via non-critical `EXT_TAG_PROFILE_SPACE = 0x0008` TLV.
* **Atomic DB rollback:** Run a mandatory pre-DDL `VACUUM INTO` backup before migrating `srx-identity.db` to `user_version = 4` so operators can roll back cleanly on failure.

--------------------------------------------------------------------------------

### Additional Resources

* `concepts_brief.md` (`rakazo-capabilities-concepts-brief.md`) — Goldfish brainstorm synthesis (`8/8` reviewers) and Option B + Option C pivot record.
* [ADR-0031](../adr/0031-federation.md), [ADR-0032](../adr/0032-codemode.md), [ADR-0033](../adr/0033-mandrh.md), [ADR-0034](../adr/0034-rings.md), [ADR-0035](../adr/0035-protocols.md).
* [Cloud Sandboxes Dossier](../dossiers/cloud-sandboxes/README.md), [Identity Core](./identity.md), and [Mandrh Design](https://github.com/Tantrh/mandrh/blob/main/design/mandrh.md).

### Future Improvements

* **Durable polyglot plugins (`FF-172`):** Revisit routine sandboxing when `v0.4.0` enables `wasmtime >= 48.0.12` LTS AOT durable modules.
* **Opt-in `rustls` IMAP/SMTP worker (`--features mail-imap`):** Re-evaluate only if operator demand justifies `deny.toml`, OAuth2 refresh, and `RFC 3834` loop-prevention maintenance beyond HTTPS JMAP (`RFC 8620`).
* **Mobile ABI v2 (`SRX_MOBILE_ABI_VERSION = 2`):** Add native `X-Wing` multi-profile switching when mobile shell requirements justify an ABI bump.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

**Execution gate (Option C):** Phase 0 (`L4` Hardening Wave, items 1–8) may execute independently before `v0.1.0`. Phases 1–3 and docs/specs (items 9–28) stay frozen until `v0.1.0` (`21`-crate `L0+L1` `CUJ 1`) ships signed `ADEMark` receipts.

### Target Files to Create/Modify

#### Phase 0: Independent `L4` Hardening Wave

1. **`crates/srx-bots/src/connector.rs`** (Modify)
   * **Type / Scope**: Rust library module (`L4`, `srx-bots`).
   * **Proposed Changes**: Replace `BrokerTokenRef` single-colon validation (`keychain:<id>`) with `srx-sandbox::parse_broker_secret_ref` (`keychain://<service>/<account>`, `aws://`, `op://`) plus mandatory `ProfileSpace` ID prefix checks. Persist `AutomationTriggerGate` hourly buckets in per-profile SQLite storage instead of RAM-only maps.

2. **`crates/srx-bots/src/memory.rs`** (Modify)
   * **Type / Scope**: Rust library module (`L4`, `srx-bots`).
   * **Proposed Changes**: Inject the live host `CedarPolicyEngine`, active `SessionId`, and effective `EgressTier` into `run_look_around`; remove `CedarPolicyEngine::new([0u8; 32])` and dummy session constants. Sort `run_memory_upkeep` eviction by `(trust_rank DESC, updated_ns DESC)` with per-lane caps so untrusted bursts cannot evict `OperatorSigned` entries.

3. **`crates/srx-bots/src/room.rs`** (Modify)
   * **Type / Scope**: Rust library module (`L4`, `srx-bots`).
   * **Proposed Changes**: Compute `sender_effective_session_rank` inside daemon and room state for `GroupRoom::post_signed_message`. Clamp `msg.source_rank` to the minimum of the claimed rank and `sender_effective_session_rank`.

4. **`crates/srx-bots/src/webhook.rs`** (Modify)
   * **Type / Scope**: Rust library module (`L4`, `srx-bots`).
   * **Proposed Changes**: Add `WebhookProviderProfile` (`GitHub`, `Slack`, `Stripe`, `Srx`) HMAC verification profiles. Persist `WebhookVerifier.seen` replay nonces and dead-letter queue (`DLQ`) rows in per-profile SQLite storage.

5. **`crates/srx-bots/src/lib.rs`** (Modify)
   * **Type / Scope**: Rust crate root (`L4`, `srx-bots`).
   * **Proposed Changes**: Remove local `UNIX_O_NOFOLLOW` and `UNIX_O_NONBLOCK` helpers in favor of `srx-sys`. Export `ProfileSpace` quota error variants and re-export new modules behind feature flags when added in Phase 1.

6. **`crates/srx-webview/src/types.rs` and `crates/srx-webview/src/profile.rs`** (Modify)
   * **Type / Scope**: Rust library modules (`L4`, `srx-webview`).
   * **Proposed Changes**: Replace forgeable `user_approved: bool` in `WebviewAction::SubmitForm` and `FileUpload` with verified `ApprovalReceipt` bound to the canonical action digest and `frame_epoch`. Connect `ProfileStorageLayout::ensure` `0700` directories to persistent profile state.

7. **`crates/srx-webview/src/lib.rs`** (Modify)
   * **Type / Scope**: Rust crate root (`L4`, `srx-webview`).
   * **Proposed Changes**: Remove local `is_bidi_override` and `is_invisible_format` helpers and use `srx-proto::unicode` (closing the `\u{FFF9}..=\u{FFFB}` gap).

8. **`crates/srx-relay/src/bridge.rs` and `crates/srx-relay/src/lib.rs`** (Modify)
   * **Type / Scope**: Rust library modules (`L3`, `srx-relay`).
   * **Proposed Changes**: Persist `bot_queue` and `bot_seen_set` in bounded SQLite WAL tables with `DLQ` rows. Remove local `UNIX_O_NOFOLLOW` helpers in favor of `srx-sys`.

#### Phase 1: `v0.2` — `ProfileSpace`, Stratified Memory, Durable Automations, and OpenAPI AOT

9. **`crates/srx-proto/src/version.rs`** (Modify)
   * **Type / Scope**: Wire protocol constants (`L0`, `srx-proto`).
   * **Proposed Changes**: Allocate `CapFlags::PROFILE_SPACE_V1 = 1 << 41` and `CapFlags::REMOTE_VIEWPORT_V1 = 1 << 42` (disjoint from `ADR-0035` `1 << 39..=40`). Add `EXT_TAG_PROFILE_SPACE = 0x0008` and substrate-agnostic `rpc_kind` values `CMD_VIEWPORT_OPEN` (`0x0D97`), `CMD_VIEWPORT_TAKEOVER_START` (`0x0D98`), `CMD_VIEWPORT_TAKEOVER_HANDBACK` (`0x0D99`), `CMD_VIEWPORT_INPUT` (`0x0D9A`), and `CMD_VIEWPORT_CLOSE` (`0x0D9B`).

10. **`crates/srx-store/src/identity_db.rs`** (Modify)
    * **Type / Scope**: SQLite storage schema (`L0`, `srx-store`).
    * **Proposed Changes**: Run mandatory pre-DDL `VACUUM INTO` backup before migrating `srx-identity.db` to `user_version = 4`. Add `STRICT` table `space_dek_wraps` (`space_id`, `epoch`, `recipient_node_id`, `wrapped_dek`). Keep `Vault 0..=4` and `vault_epochs` unchanged.

11. **`crates/srx-policy/policies/baseline.cedar` and `crates/srx-policy/src/engine.rs`** (Modify)
    * **Type / Scope**: Cedar authorization policy and context (`L0`, `srx-policy`).
    * **Proposed Changes**: Add fail-closed `inv-17a-space-isolation` `forbid` rules before `base-permit-safe-defaults` (`baseline.cedar:675`). Add defaulted `space_id: SpaceId` (`SpaceId::DEFAULT`) to `PolicyContext` for `v0.1.0` compatibility.

12. **`crates/srx-kernel/src/audit.rs`** (Modify)
    * **Type / Scope**: Audit serialization helpers (`L0`, `srx-kernel`).
    * **Proposed Changes**: Add typed `ext_jcs` builders for keys `srx_space_v1`, `srx_routine_v1`, `srx_takeover_v1`, and `srx_trigger_v1`. Reuse existing `v0.1` `AuditCategory` variants strictly; keep `crates/srx-store/src/audit_db.rs` frozen at `user_version = 1`.

13. **`crates/srx-bots/src/space.rs`** (Create)
    * **Type / Scope**: Rust library module (`L4`, `srx-bots`).
    * **Proposed Changes**: Manage `0700` `ADR-0031` directories (`<state_dir>/profiles/<slug>`), per-`ProfileSpace` resource quotas, three-lane memory partitioning (`Verified`, `Tool`, `External`), default `min_trust_rank` read-floors with excluded-note counts, and the cross-`ProfileSpace` transfer airlock (`LinearSecretMatcher`, `ApprovalReceipt`, `DeclassificationReceipt`).

14. **`crates/srx-bots/src/routine.rs`** (Create)
    * **Type / Scope**: Rust library module (`L4`, `srx-bots`).
    * **Proposed Changes**: Compose approval-pausing automations over `ADR-0032` `ptc_checkpoints`, `FF-033` `decision_gates`, and `FF-034` `local_automations`. Track two-phase step intent in `tool_exec_journal` (`Pending -> Dispatching -> AmbiguousInFlight | Committed`) with `idempotency_key`, verify `GatePreconditionSnapshot` (`head_oid`, `policy_epoch`, `step_input_digest`, `<= 24 h` TTL), store large payloads as encrypted CAS blobs (`32 B` BLAKE3 refs), and apply `MissedSchedulePolicy::CoalesceToOne`.

15. **`crates/srx-bots/src/openapi.rs` (Create, `--features openapi-aot`) and `crates/srx-bots/Cargo.toml` (Modify)**
    * **Type / Scope**: Optional feature-gated module and manifest (`L4`, `srx-bots`).
    * **Proposed Changes**: Compile pinned JSON-only OpenAPI `3.0`/`3.1` specs (`<= 2 MiB`, `<= 16` `$ref` depth, zero external `$ref`, zero host templates, human SHA-256 `(METHOD, path)` allowlist) into CAS once for lazy `CMD_MCP_SEARCH` discovery (`<= 5` stubs, `< 1,500` tokens). Map write verbs to `ActionRisk::ExternalMutation`. Keep zero Cargo dependency on `srx-webview`.

16. **`crates/srx-sandbox/src/broker.rs`, `crates/srx-sandbox/src/bin/srx_proxy.rs`, and `crates/srx-sandbox/src/proxy_server.rs`** (Modify)
    * **Type / Scope**: Egress broker runtime (`L0`, `srx-sandbox`).
    * **Proposed Changes**: Add dynamic `BrokerRouteManifest` reload over the control socket (superseding static `--broker-stdin-json`), per-`ProfileSpace` session quotas, RFC 3986 path-parameter sanitization, and single-flight OAuth2 token refresh inside `srx-proxy`.

17. **`crates/srxd/src/server.rs` and `crates/srxd/src/lib.rs`** (Modify)
    * **Type / Scope**: Local headless daemon (`L0`, `srxd`).
    * **Proposed Changes**: Dispatch routine resumes off `Lane::Serial`, stop paused workers to `0 B` RSS on `RequireApproval`, mediate bot-to-webview UDS IPC with Cedar checks, and keep `K-INV-15` (zero TLS, HTTP, or `iroh` inside `srxd`).

18. **`crates/srx/src/main.rs`** (Modify)
    * **Type / Scope**: CLI entrypoint (`srx`).
    * **Proposed Changes**: Add unified subcommands `srx space ...`, `srx bot <automation|connector|takeover|memory> ...`, `srx diag <routine|space|triggers|takeover>`, and `srx doctor --bots`.

#### Phase 2: `v0.3` — Cross-Device Supervision and Edge Buffering

19. **`crates/srx-web/src/lib.rs`** (Modify)
    * **Type / Scope**: Zero-JS Web surface (`L3`, `srx-web`).
    * **Proposed Changes**: Add zero-JS (`INV-SURF-06`) domain-typed Operator approval forms (Email, API Mutation, Cross-Space Transfer), batch review, `"Edit Before Approve"`, and `< 2 KiB` semantic login form views.

20. **`crates/srx-mobile/src/types.rs` and `crates/srx-mobile/src/lib.rs`** (Modify)
    * **Type / Scope**: Mobile ABI library (`L3`, `srx-mobile`).
    * **Proposed Changes**: Extend `MobileApprovalCard` with domain-typed fields via `EXT_TAG_PROFILE_SPACE = 0x0008` TLV while keeping `SRX_MOBILE_ABI_VERSION = 1` and the `8`-symbol `srx_mobile.h` ABI frozen. Add local canonical hashing of pulled `<= 64 KiB` scrubbed payloads before `BiometricAssertion` (`FF-091`), `< 2 KiB` semantic login prompts, and WebAuthn hybrid/caBLE QR forwarding.

21. **`crates/srx-relay/src/push.rs`** (Modify)
    * **Type / Scope**: Relay buffering and push module (`L3`, `srx-relay`).
    * **Proposed Changes**: Wire `BlindMailbox` (`14 d` TTL) webhook buffering for sleeping laptops and `<= 2,600 B` `EncryptedPushBox` claim-check notifications for paused routines.

22. **`crates/srx-bots/src/jmap.rs`** (Create, `--features mail-jmap`)
    * **Type / Scope**: Optional mail trigger module (`L4`, `srx-bots`).
    * **Proposed Changes**: Implement opt-in HTTPS JMAP (`RFC 8620`) pull triggers routed strictly through `srx-proxy` (`ADR-0035`) with persisted state cursors, sender allowlists, `<= 256 KiB` plain-text ingestion (`TrustRank = 0`), and daily spend caps.

#### Phase 3: `v0.4` — Split-Tier Bot Computers and Origin-Locked Takeover

23. **`crates/srx-webview/src/takeover.rs` (Create) and `crates/srx-webview/src/ipc.rs` (Modify)**
    * **Type / Scope**: Browser takeover boundary (`L4`, `srx-webview`).
    * **Proposed Changes**: Define `BrowserTakeoverBackend`, out-of-band signed `TakeoverLease` (muting `WebviewIpcServer` during login), handback barrier (`VaultOrigin` pin, `frame_epoch` bump, `TrustRank = 0` clamp), and `(lease_id, frame_epoch, origin_sha256)` input binding.

24. **`crates/srx-webview/src/chromium_interop.rs`** (Create)
    * **Type / Scope**: Track A `Interop` backend (`L4`, `srx-webview`).
    * **Proposed Changes**: Launch user-installed Chromium/CDP per `(ProfileSpace, Bot)` inside `Tier2OsSandbox` with a `0700` user-data directory, hard cap `<= 2` active browsers on `<= 16 GiB` RAM, and LRU hibernation.

25. **`crates/srxd/src/antigravity.rs`** (Modify)
    * **Type / Scope**: Daemon webview supervisor (`L0`, `srxd`).
    * **Proposed Changes**: Suspend the `60 s` idle reap during an active `TakeoverLease`, enforce `<= 120 s` remote takeover idle veil expiry, and route `0x0D97..=0x0D9B` negotiation opcodes without linking `Firecracker` or `QOI/Zstd` in Track A (`ADR-0033`).

#### Docs, Glossary, and Normative Specs

26. **`.srx/ste-glossary.toml`** (Modify)
    * **Type / Scope**: ASD-STE100 glossary config.
    * **Proposed Changes**: Register single-word Technical Names `ProfileSpace`, `TakeoverLease`, and `RoutineGate` under `technical_names`.

27. **`specs/proto.md`, `specs/agent.md`, `specs/sandbox.md`, `specs/surfaces.md`, and `features/freeze.md`** (Modify)
    * **Type / Scope**: Normative specs and feature ledger.
    * **Proposed Changes**: Document `CapFlags` `1 << 41..=42`, `EXT_TAG_PROFILE_SPACE = 0x0008`, `0x0D97..=0x0D9B`, `inv-17a-space-isolation`, `TakeoverLease`, and `srx-audit.db v1` `ext_jcs` keys. Update stale `features/freeze.md` crate and table counts to live `ADR-0034` values (`21`-crate `v0.1.0`, `44` workspace crates, `78` tables at `v13`).

28. **`mandrh/specs/abi.md` and `mandrh/specs/hypervisor.md`** (Sibling repo pointer only — Track B `MN-1`)
    * **Type / Scope**: External Mandrh substrate specs (`./mandrh`).
    * **Proposed Changes**: Map `mn-vmm` `Tier1MicroVm` and `QOI/Zstd` 2D tile streaming to `0x0D97..=0x0D9B` strictly inside `./mandrh` (`ADR-0033` one-way `mandrh -> sharbh`).

### Verification Plan

* **Architecture and License Walls:** Run `cargo xtask arch check --strict` (zero `L3 -> L4`, zero `L0` bloat, zero `srx-bots -> srx-webview` Cargo edge), `cargo xtask version check`, and `cargo deny check licenses bans` (zero `LGPL`, `openssl-sys`, or `native-tls`).
* **Unit and Regression Tests:** Run `cargo test -p srx-bots -p srx-webview -p srx-sandbox -p srx-policy -p srx-store -p srx-proto -p srx-relay -p srx-web -p srx-mobile -p srxd`. Cover all six `L4` hardening regressions, `srx-identity.db v3 -> v4` pre-DDL `VACUUM INTO` rollback, `srx-audit.db v1` `v0.1` reader compatibility, `inv-17a-space-isolation` fail-closed denial, two-phase `AmbiguousInFlight` crash recovery, stale `GatePreconditionSnapshot` rejection, `<= 2` active Chromium LRU cap, and `TakeoverLease` IPC mute plus `frame_epoch` invalidation.
* **Surface, ABI, and Memory Gates:** Confirm `0 B` JavaScript output from `srx-web` (`INV-SURF-06`), confirm `srx_mobile.h` exports strictly `8` symbols (`SRX_MOBILE_ABI_VERSION = 1`), and verify `srxd` `< 50 MiB` idle RSS, `srx-relay` `< 40 MiB` idle RSS, and `0 B` paused routine worker RSS.
* **Docs and Agent Sync Gates:** Run `cargo xtask docs sync && cargo xtask docs check` and `cargo xtask flow agents check`.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar enforces fail-closed `inv-17a-space-isolation` and `RequireApproval` rules. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL grounds taint separation across three-lane memory and post-handback `TrustRank = 0` clamping. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Scoped capabilities back single-use `ApprovalReceipt`, `TakeoverLease`, and `BrokerSecretRef`. |
| [`10.1145/3381052.3381315`](https://doi.org/10.1145/3381052.3381315) | `adopt` | [security](../research/security.md) | Firecracker motivates escalating untrusted browser and desktop bots to `Mandrh` `Tier1MicroVm`. |
| [`2612.10400v1`](https://arxiv.org/abs/2612.10400v1) | `baseline` | [transport](../research/transport.md) | PQC migration frames `ADR-0031` hybrid envelopes beneath `space_dek_wraps`. |
| [`10.1109/milcom67113.2026.11820137`](https://doi.org/10.1109/milcom67113.2026.11820137) | `threat` | [transport](../research/transport.md) | Federated key transparency motivates treating relays and external triggers as untrusted. |

--------------------------------------------------------------------------------

<!-- Provenance: Indicates initial structural drafting via EGM. -->

*Drafted with EGM*
