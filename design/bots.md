# Sharbh Multi-Profile Bots and Approval-Gated Automations (Phase 0 and v0.2)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Implemented (Phase 0 and Phase 1)
* **Date:** `2026-12-28`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Design Index](./README.md) | [Identity Core](./identity.md) | [Code Mode](./codemode.md) | [Five-Layer Rings](./rings.md) | [Protocols](./protocols.md) | [Cloud Sandboxes Dossier](../dossiers/cloud-sandboxes/README.md) | [ADR-0031](../adr/0031-federation.md) | [ADR-0032](../adr/0032-codemode.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0035](../adr/0035-protocols.md)

---

## Overview

This document defines the Phase 0 and `v0.2` design for multi-profile bots and durable automations in Sharbh. It closes Sharbh's persistent-teammate gaps relative to [elie222/rakazo](https://github.com/elie222/rakazo) (`Apache-2.0`). It composes new behavior over current Sharbh primitives without PostgreSQL, Docker, or SaaS OAuth brokers.

Two scoped tracks define this document:

* **Phase 0 (Independent `L4` Security Fixes):** Six defect fixes in `srx-bots`, `srx-webview`, `srx-policy`, and `srx-sandbox`. Phase 0 has no `v0.2` profile dependency and can land before `v0.1.0`. `srx-relay` stays free of SQLite.
* **Phase 1 (Lean `v0.2` Multi-Profile Bots and Automations):** Solo multi-profile isolation, three-lane memory, and approval-gated automations. Phase 1 stays frozen until the `v0.1.0` `21`-crate `L0+L1` core ships signed `ADEMark` receipts.

Phase 1 adds zero `L0` database migrations and zero new `srx-proto` allocations. `srx-kernel.db` stays at `user_version = 13`. `srx-identity.db` stays at `user_version = 3`. `srx-audit.db` stays frozen at `user_version = 1`.

---

## Glossary and Baseline Primitives

| Term | Definition |
| :--- | :--- |
| `L0`–`L4` | Five crate layers from [ADR-0034](../adr/0034-rings.md): `L0` (core daemon, store, policy, protocol, sandbox), `L1` (CLI and shared models), `L2` (desktop and TUI), `L3` (web, mobile, relay), and `L4` (bots, webview, computer). |
| `TrustRank` | Ordered enum in `crates/srx-proto/src/policy.rs`: `UntrustedExternal` (`0`) < `RepoUnverified` (`1`) < `ToolOutput` (`2`) < `VerifiedArtifact` (`3`) < `OperatorSigned` (`4`). |
| `FF-033` | Orchestration runs, task leases, and `decision_gates` in `srx-kernel.db`. |
| `FF-034` | `local_automations` cron and event triggers in `srx-kernel.db`. |
| `FF-099`–`FF-104` | `srx-bots` rooms, memory, connectors, and HMAC webhooks. |
| `FF-228` | `ADR-0031` physical profile directories under `<state_dir>/profiles/<slug>` (`0700`). |
| `FF-241` | `roam_places` scoped project records inside host-level `srx-kernel.db`. |
| `ADEMark` | Signed release benchmark receipt gate for `v0.1.0`. |
| `Vault 0..=4` | Five data-class encrypted vaults inside `srx-identity.db`. |
| `Lane::Serial` | Single-permit serial RPC lane in `crates/srxd/src/rpc_lanes.rs`. |
| `ext_jcs` | Optional JSON Canonicalization Scheme column in frozen `srx-audit.db` (`v1`). |
| `srx-bots.db` | New per-profile `STRICT` SQLite WAL file (`0600`) owned solely by `srx-bots` (`L4`). |

---

## The Problem

Sharbh lacks persistent multi-profile teammates, trust-stratified shared memory, and durable approval-gated automations relative to `elie222/rakazo`. A direct copy of Rakazo violates Sharbh boundaries: Rakazo requires PostgreSQL, Prisma, Graphile Worker, Docker, Electron, and third-party SaaS OAuth aggregators.

Two architectural limits exist in the current repository:

* `srx-webview` contains static rasterizers (`resvg`, `hayro`, `image`, `miniz_oxide`) and a simulator, with no HTML or JavaScript engine.
* `srx-proxy` accepts only static startup JSON (`--broker-stdin-json`, `64 KiB` cap) and has no `--broker` flag.

Six live `L4` defects also exist and require Phase 0 remediation:

1. `srx-bots::BrokerTokenRef` accepts `keychain:<id>`, while `srx-sandbox::parse_broker_secret_ref` requires `keychain://<service>/<account>`, `aws://`, or `op://`.
2. `WebviewAction::SubmitForm` and `WebviewAction::FileUpload` accept a forgeable `user_approved: bool` with no signed `ApprovalReceipt`.
3. `srx-bots::run_look_around` builds `CedarPolicyEngine::new([0u8; 32])` with dummy session metadata.
4. `srx-bots::run_memory_upkeep` sorts by `updated_ns DESC` only, so untrusted entries evict `OperatorSigned` memory.
5. `GroupRoom::post_signed_message` trusts caller-supplied `msg.source_rank` instead of daemon-tracked sender rank.
6. `WebhookVerifier` supports only `HMAC(timestamp.nonce.body)` and holds replay nonces in RAM only; `AutomationTriggerGate` hourly buckets are also RAM-only.

---

## Goals

### Phase 0 Goals (Independent `L4` Security Fixes)

* Move `BrokerSecretRef` and `parse_broker_secret_ref` into `srx-policy` so `srx-bots` reuses them with zero new Cargo edge to `srx-sandbox`.
* Hoist `ApprovalReceipt` verification into `srx-policy` and require receipts on `WebviewAction::SubmitForm` and `WebviewAction::FileUpload`.
* Pass the active host `CedarPolicyEngine`, `SessionId`, and `EgressTier` into `srx-bots::run_look_around`.
* Sort `run_memory_upkeep` by `(trust_rank DESC, updated_ns DESC)` with per-lane and per-source caps.
* Keep `msg.source_rank` unchanged for Ed25519 verification in `GroupRoom::post_signed_message` and store clamped `effective_rank` separately.
* Add `WebhookProviderProfile` (`Srx`, `GitHub`, `Slack`, `Stripe`) and persist replay nonces, DLQ rows, and hourly buckets inside per-profile `srx-bots.db`.

### Phase 1 Goals (Lean `v0.2`, Post-`v0.1.0`)

* Reuse `ADR-0031` `<state_dir>/profiles/<slug>` `0700` directories for solo multi-profile isolation; keep `srx-identity.db` at `user_version = 3`.
* Derive optional personal per-slug subkeys with HKDF from the `32 B` `SRX-RK1-` seed to avoid multiple printed recovery kits.
* Add fail-closed Cedar `inv-17a-profile-isolation` `forbid` rules through a sidecar `Default` context struct; leave `PolicyContext` unchanged.
* Split shared profile memory into `External` (`0..=1`), `Tool` (`2`), and `Verified` (`3..=4`) lanes with default read-floor `ToolOutput` (`2`).
* Run `run_memory_upkeep` with zero tool permissions to emit human-signed promotion diffs.
* Compose approval-gated automations over `ptc_checkpoints` (`srx:ptc:ckpt:v1`), `decision_gates`, `local_automations`, and `inbox_events`.
* Store two-phase step-intent rows and dependency-scoped precondition snapshots in per-profile `srx-bots.db` with zero `srx-kernel.db` migrations.
* Add `Lane::Routine` (`2` permits) in `crates/srxd/src/rpc_lanes.rs` and exit paused workers to `0 B` RSS on `RequireApproval`.
* Spawn one idle-reaped `srx-proxy` process per active profile with `--broker-stdin-json`; delegate OAuth 2.1 refresh to [ADR-0035](../adr/0035-protocols.md) Wave 1B.
* Enforce two-level quotas, a `GroupRoom` `@mention` hop cap (`<= 6`), and a daily per-profile micro-USD spend limit.
* Record audit events through `AuditStore::append_event_with_ext` with `ext_jcs` keys `srx_profile_v1`, `srx_routine_v1`, and `srx_trigger_v1` in frozen `srx-audit.db` (`v1`).

---

## Non-Goals

* Pre-`v0.1.0` execution of Phase 1 (`v0.2`) features.
* Cross-device web or mobile supervision, `14 d` `BlindMailbox` webhook buffers, or multi-principal team Spaces (deferred to `v0.3`).
* Browser takeover, Track A Chromium interop, `Mandrh` viewport frames, or OpenAPI AOT compilation (deferred to `v0.4`).
* Native IMAP, SMTP, or HTTPS JMAP mail clients.
* SQLite dependencies inside `srx-relay`.
* Any schema migration to `srx-identity.db` (`v3`), `srx-kernel.db` (`v13`), or frozen `srx-audit.db` (`v1`).
* Any mutation to `PolicyContext` struct fields or new `srx-proto` `CapFlags`, `EXT_TAG`, or `MANDRH_RANGE` opcodes.
* New root workspace crates beyond `44`.
* PostgreSQL, Prisma, Graphile Worker, Docker, or SaaS OAuth aggregators (Composio, Pipedream Connect).

---

## Open Questions

None. All Phase 0 and Lean `v0.2` decisions are specified below. Future `v0.3` and `v0.4` questions live in their own follow-on design documents.

---

## Critical User Journeys (CUJs)

### `BOT-CUJ-1`: Hardened Bot Room and Brokered Secret Execution (`Phase 0`)

* **Given:** An operator sets a `BrokerSecretRef` (`keychain://github/bot-token`), a two-bot `GroupRoom`, and a `srx-webview` policy.
* **When:** A tainted bot posts a signed message that claims `TrustRank::OperatorSigned`, or sends `WebviewAction::SubmitForm` with no `ApprovalReceipt`.
* **Then:** `GroupRoom` keeps `msg.source_rank` for signature check and clamps `effective_rank` to daemon-tracked sender rank. `srx-webview` rejects the form action. `srx-bots` accepts only canonical `BrokerSecretRef` URIs. `run_look_around` evaluates the active host `CedarPolicyEngine`.

### `BOT-CUJ-2`: Solo Multi-Profile Isolation and Three-Lane Memory (`v0.2`)

* **Given:** One host holds `personal` and `client-a` profiles in separate `0700` `ADR-0031` directories. A triage bot and a build bot share `client-a`.
* **When:** The triage bot writes `128` untrusted webhook summaries to `client-a`. The build bot then runs a task in `client-a`.
* **Then:** All `128` entries stay in the `External` lane and evict zero `OperatorSigned` entries. The build bot reads entries at `ToolOutput` (`2`) or above and reports the excluded count. The build bot cannot read `personal` files. Only a human-signed receipt promotes a note to `Verified`.

### `BOT-CUJ-3`: Approval-Gated Automation Across Restart and Sleep (`v0.2`)

* **Given:** A `client-a` automation reaches a step marked `ActionRisk::ExternalMutation`.
* **When:** The automation saves its checkpoint, pauses at a `decision_gates` record, and exits its worker to `0 B` RSS. The operator restarts `srxd`, inspects the gate on desktop, TUI, or CLI, and approves it.
* **Then:** `srxd` checks the dependency-scoped precondition snapshot and dispatches the resume step on `Lane::Routine`. If a crash occurs mid-dispatch on a non-idempotent call, `bot_step_intents` marks `AmbiguousInFlight` and halts for human reconciliation.

---

## Technical Plan (Architecture)

All bot-to-daemon calls cross local IPC. `srx-bots` (`L4`) holds zero Cargo edge to `srx-webview` (`L4`) or `srx-sandbox` (`L0`). `srxd` (`L0`) keeps `K-INV-15` (zero TLS, HTTP, or `iroh` inside `srxd`).

```mermaid
flowchart LR
    CLI["srx bots (L1 Delegate)"] -->|"env_clear IPC"| BOTS["srx-bots (L4 Rooms, Memory, Routines)"]
    CLI -->|"UDS RPC"| SRXD["srxd (L0 IPC, Cedar, Lane::Routine)"]
    SRXD -->|"SQLite WAL"| KDB[("srx-kernel.db v13")]
    BOTS -->|"SQLite WAL"| BDB[("srx-bots.db (Per-Profile 0600)")]
    BOTS -->|"UDS IPC"| SRXD
    SRXD -->|"Spawn --broker-stdin-json"| PROXY["srx-proxy (Lazy Per-Profile)"]
    SRXD -->|"UDS IPC + Cedar"| WV["srx-webview (L4 Receipt Guard)"]
```

### 1. Phase 0: Six Independent `L4` Security Fixes

* **Shared `BrokerSecretRef` parser:** Move `BrokerSecretRef` and `parse_broker_secret_ref` from `srx-sandbox` into `crates/srx-policy/src/secrets.rs`. Re-export them from `srx-sandbox::broker`. Update `srx-bots::connector` to call the `srx-policy` helper directly with zero new Cargo edge.
* **Hoisted `ApprovalReceipt` verification:** Add a pure-Rust `ApprovalReceipt` verifier in `crates/srx-policy/src/gate.rs` (Ed25519 via `ed25519-dalek`, matching `srx-policy`'s dependency tree). Bind each receipt to `(session_id, webview_instance_id, origin_sha256, frame_epoch, action_digest, approval_nonce)`. Track consumed `approval_nonce` values in memory and reject replays across webview restarts. Replace `user_approved: bool` in `WebviewAction::SubmitForm` and `WebviewAction::FileUpload`.
* **Active Cedar engine in `run_look_around`:** Pass the active host `CedarPolicyEngine`, `SessionId`, and `EgressTier` as explicit parameters to `srx-bots::run_look_around`. Remove `CedarPolicyEngine::new([0u8; 32])` and dummy session constants.
* **Trust-ordered memory retention:** Change `run_memory_upkeep` to sort by `(trust_rank DESC, updated_ns DESC)`. Apply per-lane caps and per-source caps inside the `External` lane so one noisy source cannot evict peer notes.
* **Signature-safe room rank enforcement:** Keep `msg.source_rank` intact inside `GroupRoom::post_signed_message` so Ed25519 verification over `canonical_room_bytes` stays valid. Store `effective_rank = msg.source_rank.min(sender_effective_session_rank)` on `RecordedRoomMessage` and propagate taint from `effective_rank`.
* **Provider webhook HMAC profiles and durable replay:** Add `WebhookProviderProfile`:
  * `Srx`: current `HMAC(timestamp.nonce.body)` with `replay_window_secs`.
  * `GitHub`: `X-Hub-Signature-256: sha256=<hex>` over raw body; dedupe by `X-GitHub-Delivery` UUID (no timestamp header).
  * `Slack`: `X-Slack-Signature: v0=<hex>` over `v0:<ts>:<body>` with `X-Slack-Request-Timestamp` (`<= 300 s` skew).
  * `Stripe`: `Stripe-Signature: t=<ts>,v1=<hex>` over `<ts>.<body>` (`<= 300 s` skew).
  * Persist replay keys, `AutomationTriggerGate` hourly buckets, and dead-letter queue (`DLQ`) rows inside per-profile `srx-bots.db`. Keep `srx-relay` free of SQLite.

### 2. Lean `v0.2`: Solo Multi-Profile Isolation and Three-Lane Memory

* **Physical profile layout:** Reuse `srx_store::validate_profile_slug` and `srx_store::resolve_profile_state_dir` for `<state_dir>/profiles/<slug>` (`0700`). Each profile stores its own `srx-bots.db` alongside its `ADR-0031` files. Host-level `roam_places` stay in `srx-kernel.db` and never copy into profile directories.
* **Single-kit personal key derivation:** Keep `srx-identity.db` at `user_version = 3`. Optionally derive personal per-slug subkeys with `HKDF-SHA256(srx_rk1_seed, "srx:profile-subkey:v1", slug)`. Operators back up one `SRX-RK1-` recovery kit.
* **Sidecar Cedar isolation:** Add `BotProfilePolicyContext` (`#[derive(Default)]`) alongside `PolicyContext`, as in `MeshPolicyContext` and `IdentityPolicyContext`. Update `crates/srx-policy/schema/srx.cedarschema` and add `inv-17a-profile-isolation` `forbid` rules relative to `@id("base-permit-safe-defaults")` in `crates/srx-policy/policies/baseline.cedar`. Textual order does not change Cedar evaluation because `forbid` always overrides `permit`; place rules beside `inv-16*` for review clarity.
* **Three-lane shared memory:**
  * `External` (`TrustRank` `0..=1`): max `256` entries per profile, max `32` entries per sender source.
  * `Tool` (`TrustRank` `2`): max `512` entries per profile.
  * `Verified` (`TrustRank` `3..=4`): max `512` entries per profile.
  * Build bots default to `min_trust_rank = ToolOutput` (`2`) and print excluded counts (`N unverified notes excluded`). `run_memory_upkeep` runs with zero tool permissions so untrusted text cannot invoke actions; operators promote distilled notes with a signed `ApprovalReceipt`.
  * Cross-profile file copies pass through one explicit transfer command that runs `LinearSecretMatcher`, requires `ApprovalReceipt`, and records a `DeclassificationReceipt`.
* **Two-level quotas and loop bounds:** Cap active profiles at `16` per host, automation buckets at `64` per profile (`512` host total), proxy sessions at `16` per profile (`128` host total), and `GroupRoom` `@mention` chain depth at `6` hops. Apply a configurable daily micro-USD spend limit per profile.

### 3. Lean `v0.2`: Approval-Gated Automations and Lazy Per-Profile `srx-proxy`

* **Compose over current tables:** Reuse `ptc_checkpoints` (`srx:ptc:ckpt:v1` salt and `srx:ptc:ckpt:aad:v1` AAD in `crates/srxd/src/ptc_crypto.rs`), `decision_gates`, `local_automations`, and `inbox_events` (`source = 'Webhook'`) inside `srx-kernel.db` (`v13`). Reference their IDs from `srx-bots.db` with zero `srx-kernel.db` DDL changes.
* **Two-phase step intent in `srx-bots.db`:** Track `Pending -> Dispatching -> AmbiguousInFlight | Committed` in `bot_step_intents`. A crash while in `Dispatching` on a non-idempotent step enters `AmbiguousInFlight` and halts for human reconciliation. Store payloads larger than `16 KiB` as encrypted CAS blobs referenced by `32 B` BLAKE3 digests.
* **Dependency-scoped preconditions:** Record `bot_gate_preconditions` in `srx-bots.db`. External-only steps bind to `(step_input_digest, route_digest, profile_policy_epoch)` with `<= 24 h` TTL so unrelated Git commits do not invalidate approvals. Repository steps bind to declared blob digests, with fail-closed fallback to full `head_oid`.
* **Bounded `Lane::Routine`:** Add `Lane::Routine` (`ROUTINE_LANE_PERMITS = 2`) in `crates/srxd/src/rpc_lanes.rs` so resume work does not stall `Lane::Serial` or starve interactive turns. Exit paused workers to `0 B` RSS on `RequireApproval`. Apply `MissedSchedulePolicy::CoalesceToOne` after host sleep.
* **Lazy per-profile `srx-proxy`:** Spawn one idle-reaped `srx-proxy` process per active profile with current `--broker-stdin-json` (`0 B` RSS when idle). Rely on [ADR-0035](../adr/0035-protocols.md) Wave 1B for OAuth 2.1 custody and refresh.
* **Frozen `srx-audit.db` (`v1`) path:** Call `AuditStore::append_event_with_ext` (not `AuditOutboxEntry`, which lacks `ext_jcs`) with current `v0.1` `AuditCategory` variants: `PolicyDecision` (`srx_profile_v1`), `TaskLifecycle` (`srx_routine_v1`), and `InboxEvent` (`srx_trigger_v1`).

### 4. Normative CLI Contract (`srx bots`)

Extend the plural `srx bots` delegate (`crates/srx/src/bots.rs`, `env_clear()` spawn of `srx-bots`) to preserve `L1`/`L4` separation:

| Subcommand | Purpose |
| :--- | :--- |
| `srx bots profile list` | List valid `ADR-0031` profile slugs and active quotas. |
| `srx bots profile create <slug>` | Create a `0700` profile directory and `srx-bots.db`. |
| `srx bots profile transfer <from> <to> <path>` | Copy one file after secret scan and `ApprovalReceipt` check. |
| `srx bots memory list <profile>` | Show entries by trust lane and excluded count. |
| `srx bots memory promote <profile> <entry-id>` | Promote one distilled entry to `Verified` with signed receipt. |
| `srx bots routine status <profile>` | Show paused gates and `AmbiguousInFlight` steps. |
| `srx bots routine resume <profile> <run-id>` | Check preconditions and resume on `Lane::Routine`. |
| `srx bots routine reconcile <profile> <intent-id>` | Mark an `AmbiguousInFlight` step `Committed` or `Aborted`. |
| `srx bots webhook list <profile>` | Show configured `WebhookProviderProfile` entries. |
| `srx bots webhook dlq <profile>` | Inspect failed webhook deliveries stored in `srx-bots.db`. |
| `srx diag bots` | Print active profile count, DLQ depth, and hop/spend counters. |
| `srx doctor --bots` | Verify `0700` modes, `BrokerSecretRef` URIs, and proxy readiness. |

---

## Deferred Blueprint (`v0.3–v0.4`)

These items stay outside Phase 0 and Lean `v0.2`. Each requires its own follow-on design document after `v0.1.0` ships.

| Target | Capability | Why Deferred |
| :--- | :--- | :--- |
| `v0.3` | Cross-device supervision (`srx-web` and `srx-mobile`) | `MobileApprovalCard` is frozen under `SRX_MOBILE_ABI_VERSION = 1`; `0 B JS` `srx-web` cannot run client-side crypto. Specified in [spaces.md](./spaces.md). |
| `v0.3` | `srx-relay` `14 d` `BlindMailbox` webhook buffers | Requires an ingress-sealed arrival receipt design, `> 64 KiB` chunks, and flood-DoS bounds with zero SQLite in `srx-relay`. Specified in [spaces.md](./spaces.md). |
| `v0.3` | Multi-principal team Spaces and org vaults | `IdLog` tracks one user's devices only. Shared team keys need a dedicated multi-principal membership DAG ADR. Specified in [spaces.md](./spaces.md). |
| `v0.4` | Split-tier browser takeover, `Mandrh` viewport, and OpenAPI AOT | Needs a separate HTML/JS engine decision, CDP lockdown, and disjoint opcodes outside `ADR-0033` `MANDRH_RANGE`. OpenAPI AOT and JMAP wait for MCP/webhook demand. Specified in [browser.md](./browser.md). |

---

## Alternatives Considered

### Full Four-Release Umbrella RFC (`v0.2–v0.4` Combined)

* **Pros:** Captures every future teammate concept in one document.
* **Cons:** Forces speculative wire bits (`CapFlags`, `MANDRH_RANGE`), team key designs, and frozen-ABI mobile changes before `v0.1.0` ships.
* **Rationale:** Move `v0.3` and `v0.4` into a Deferred Blueprint to remove cross-phase coupling and keep `v0.2` free of `L0` churn.

### Shared Single-DB `space_id` or Centralized `srx-identity.db` (`v4`)

* **Pros:** Fast single-query switch across tenants and one SQLite file for keys.
* **Cons:** Contradicts `ADR-0031` Decision #3, reintroduces single-DB backup/query leak blast radius, and misuses single-user `IdLog` for teams.
* **Rationale:** Reuse `ADR-0031` `<state_dir>/profiles/<slug>` `0700` directories plus HKDF subkeys from `SRX-RK1-` to keep physical isolation with zero `v4` migration.

### SQLite Inside `srx-relay` and `KERNEL_V14_DDL` in `srx-kernel.db`

* **Pros:** Keeps queue and step-intent state inside current daemon crates.
* **Cons:** Adds `rusqlite` to lean `srx-relay` (`< 40 MiB` RSS), contradicts `tool_exec_journal` `CHECK` constraints, and inflates `L0` `srx-kernel.db`.
* **Rationale:** Store webhook replay, DLQ, and two-phase step intent inside per-profile `srx-bots.db` (`L4`) so `srx-relay` and `srx-kernel.db` stay unchanged.

### Dynamic `srx-proxy` Control Socket, Custom OpenAPI Compiler, and JMAP Client

* **Pros:** Hot-reloads routes and ingests arbitrary REST or JMAP APIs without MCP servers.
* **Cons:** Adds a new `L0` API-gateway control plane, duplicates `ADR-0035` Wave 1B OAuth 2.1, and expands parser attack surface with zero CUJ demand.
* **Rationale:** Lazy per-profile `srx-proxy` processes with `--broker-stdin-json` give OS-process credential isolation at `0 B` idle RSS. MCP and `FF-104` webhooks cover current workflows.

### Third-Party SaaS OAuth Aggregators (Composio, Pipedream Connect)

* **Pros:** Pre-built OAuth connectors for hosted SaaS apps.
* **Cons:** Sends refresh tokens and payloads to external clouds and breaks local-first custody (`P-01`–`P-03`).
* **Rationale:** Sharbh keeps credential injection local inside `srx-proxy` and OS keychains.

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| `AmbiguousInFlight` step stalls an automation | Operator sees halted run until manual check. | Surface stuck intents in `srx bots routine status` and `srx diag bots`; require explicit `reconcile`. |
| OS keychain locked after headless wake | OAuth token read fails during resume. | Return `AvailabilityHold` (`HOLD_EXIT_CODE = 75`) and keep checkpoint sealed until unlock. |
| Single webhook source floods `External` lane | Evicts peer external notes. | Enforce per-source cap (`<= 32` entries) and lane cap (`<= 256`) inside `run_memory_upkeep`. |
| `GroupRoom` `@mention` loop burns tokens | Unbounded LLM cost. | Enforce `<= 6` hop depth and daily per-profile micro-USD spend circuit breaker. |
| SQLite WAL write stall on large step payloads | Slows `srx-bots.db` commits under `synchronous = FULL`. | Store payloads `> 16 KiB` as encrypted CAS blobs with `32 B` BLAKE3 references in SQLite. |
| `ApprovalReceipt` replay after webview restart | Re-authorizes form submission. | Bind `(session_id, webview_instance_id, origin_sha256, frame_epoch, action_digest, approval_nonce)`. |

---

## Non-Functional Requirements

* **Idle memory:** `srxd` `< 50 MiB` RSS; `srx-relay` `< 40 MiB` RSS; paused routine workers `0 B` RSS; idle per-profile `srx-proxy` `0 B` RSS.
* **Quotas:** Max `16` active profiles/host; max `64` trigger buckets/profile (`512` host); max `16` proxy sessions/profile (`128` host); max `6` `@mention` hops.
* **Memory lanes:** `External` `<= 256` entries (`<= 32`/source); `Tool` `<= 512`; `Verified` `<= 512`.
* **WAL threshold:** Payloads `> 16 KiB` move to encrypted CAS blobs (`32 B` BLAKE3 pointers).
* **Schema freeze:** `srx-kernel.db` = `v13`, `srx-identity.db` = `v3`, `srx-audit.db` = `v1`.
* **Compatibility:** `PolicyContext` unchanged; zero `srx-proto` `CapFlags`/`EXT_TAG`/`rpc_kind` changes; `srx-relay` zero SQLite deps.
* **Feature gate:** Phase 1 stays inactive until `v0.1.0` ships signed `ADEMark` receipts.

---

## Strategic Frameworks Crosswalk

Per `AGENTS.md` §3, this table links canonical Sharbh strategic docs and notes only the delta from this design.

| Framework | Canonical Doc | Delta in This Design |
| :--- | :--- | :--- |
| SWOT | [sharbh.md](./sharbh.md) | Closes persistent-bot gap without Docker/PostgreSQL overhead. |
| STRIDE | [landscape.md](./landscape.md) | Fixes 6 live `L4` trust/replay defects and isolates per-profile credentials. |
| Competitive / TCO | [business.md](./business.md) | Matches solo Rakazo workflows at `0 B` idle worker/proxy RSS. |
| JTBD & Switch | [sharbh.md](./sharbh.md) | Lets operators separate personal and client bots with one `SRX-RK1-` kit. |
| FMEA | [landscape.md](./landscape.md) | Adds `AmbiguousInFlight`, `AvailabilityHold`, and per-source caps (see Risks). |
| GTM | [gtm.md](./gtm.md) | Protects `v0.1.0` focus while Phase 0 security fixes ship early. |

---

## Detailed Implementation Plan

**Execution gate:** Phase 0 (items `1`–`9`) can execute before `v0.1.0`. Phase 1 (`v0.2`, items `10`–`19`) stays frozen until `v0.1.0` ships signed `ADEMark` receipts. Items touch zero `srx-relay` SQLite code, zero `srx-identity.db`/`srx-kernel.db` DDL, zero `srx-proto` wire allocations, and zero `mandrh/` files.

### Target Files to Create/Modify

#### Phase 0: Independent `L4` Security Fixes

1. **`crates/srx-policy/src/secrets.rs`** (Modify)
   * **Scope:** `L0`, `srx-policy`.
   * **Changes:** Move `BrokerSecretRef`, `parse_broker_secret_ref`, and unit tests from `crates/srx-sandbox/src/broker.rs`. Export them from `crates/srx-policy/src/lib.rs`.
2. **`crates/srx-sandbox/src/broker.rs`** (Modify)
   * **Scope:** `L0`, `srx-sandbox`.
   * **Changes:** Re-export `BrokerSecretRef` and `parse_broker_secret_ref` from `srx_policy::secrets` to keep current callers intact.
3. **`crates/srx-policy/src/gate.rs`** (Modify)
   * **Scope:** `L0`, `srx-policy`.
   * **Changes:** Add pure-Rust Ed25519 `ApprovalReceipt` verification for browser actions (`session_id`, `webview_instance_id`, `origin_sha256`, `frame_epoch`, `action_digest`, single-use `approval_nonce`). Use `ed25519-dalek` already in `srx-policy`.
4. **`crates/srx-bots/Cargo.toml`** (Modify)
   * **Scope:** `L4`, `srx-bots` manifest.
   * **Changes:** Add workspace `rusqlite` dependency for per-profile `srx-bots.db`. Add zero edge to `srx-sandbox` or `srx-webview`.
5. **`crates/srx-bots/src/connector.rs`** (Modify)
   * **Scope:** `L4`, `srx-bots`.
   * **Changes:** Replace `BrokerTokenRef` single-colon checks with `srx_policy::parse_broker_secret_ref`. Persist `AutomationTriggerGate` hourly buckets in `srx-bots.db` (`bot_trigger_buckets`). Update stale `--broker` doc comments to `--broker-stdin-json`.
6. **`crates/srx-bots/src/memory.rs`** (Modify)
   * **Scope:** `L4`, `srx-bots`.
   * **Changes:** Pass active host `CedarPolicyEngine`, `SessionId`, and `EgressTier` into `run_look_around`; remove `[0u8; 32]` key and dummy session. Sort `run_memory_upkeep` by `(trust_rank DESC, updated_ns DESC)` with per-lane and per-source caps.
7. **`crates/srx-bots/src/room.rs`** (Modify)
   * **Scope:** `L4`, `srx-bots`.
   * **Changes:** Keep `msg.source_rank` unchanged for Ed25519 signature verification over `canonical_room_bytes`. Record `effective_rank = msg.source_rank.min(sender_effective_session_rank)` on `RecordedRoomMessage` and propagate taint from `effective_rank`.
8. **`crates/srx-bots/src/webhook.rs` and `crates/srx-bots/src/lib.rs`** (Modify)
   * **Scope:** `L4`, `srx-bots`.
   * **Changes:** Add `WebhookProviderProfile` (`Srx`, `GitHub`, `Slack`, `Stripe`). Persist replay keys (`bot_webhook_seen`) and failures (`bot_webhook_dlq`) in `srx-bots.db`. Update stale `--broker` comment in `lib.rs`.
9. **`crates/srx-webview/src/types.rs` and `crates/srx-webview/src/profile.rs`** (Modify)
   * **Scope:** `L4`, `srx-webview`.
   * **Changes:** Replace `user_approved: bool` in `WebviewAction::SubmitForm` and `FileUpload` with verified `ApprovalReceipt`. Inject trusted verify key and nonce set into `IsolatedWebviewEngine` via constructor.

#### Phase 1: Lean `v0.2` Multi-Profile Bots and Approval-Gated Automations

10. **`crates/srx-policy/schema/srx.cedarschema`, `crates/srx-policy/policies/baseline.cedar`, and `crates/srx-policy/src/engine.rs`** (Modify)
    * **Scope:** `L0`, `srx-policy`.
    * **Changes:** Add sidecar `BotProfilePolicyContext` (`#[derive(Default)]`) and leave `PolicyContext` unchanged. Update `srx.cedarschema` under `ValidationMode::Strict`. Add `inv-17a-profile-isolation` `forbid` rules next to `inv-16*` against `@id("base-permit-safe-defaults")`.
11. **`crates/srx-bots/src/profile_space.rs`** (Create)
    * **Scope:** `L4`, `srx-bots`.
    * **Changes:** Reuse `srx_store::validate_profile_slug` and `resolve_profile_state_dir`. Initialize `0600` `srx-bots.db` (`STRICT` WAL schema below). Implement optional HKDF subkey derivation from `SRX-RK1-`, three-lane memory caps, default `ToolOutput` (`2`) read-floor, excluded-count view, two-level quotas, and receipt-gated cross-profile transfer (`LinearSecretMatcher`, `ApprovalReceipt`, `DeclassificationReceipt`).
12. **`crates/srx-bots/src/routine.rs`** (Create)
    * **Scope:** `L4`, `srx-bots`.
    * **Changes:** Compose automations over `ptc_checkpoints` (`srx:ptc:ckpt:v1`), `decision_gates`, `local_automations`, and `inbox_events`. Persist `bot_step_intents` and dependency-scoped `bot_gate_preconditions` in `srx-bots.db`. Move payloads `> 16 KiB` to encrypted CAS blobs (`32 B` BLAKE3 refs). Apply `MissedSchedulePolicy::CoalesceToOne`, `@mention` hop cap (`<= 6`), and daily micro-USD spend limit.
13. **`crates/srx-bots/src/main.rs` and `crates/srx-bots/src/lib.rs`** (Modify)
    * **Scope:** `L4`, `srx-bots` binary.
    * **Changes:** Export `profile_space` and `routine` modules. Handle `profile`, `memory`, `routine`, and `webhook` subcommands invoked by `srx bots` via `env_clear()`. Emit audit events via `AuditStore::append_event_with_ext` with `ext_jcs` keys `srx_profile_v1`, `srx_routine_v1`, and `srx_trigger_v1`.
14. **`crates/srxd/src/rpc_lanes.rs`** (Modify)
    * **Scope:** `L0`, `srxd`.
    * **Changes:** Add `ROUTINE_LANE_PERMITS = 2` and `Lane::Routine`. Route routine resume RPCs to `Lane::Routine` instead of `Lane::Serial`.
15. **`crates/srxd/src/server.rs` and `crates/srxd/src/lib.rs`** (Modify)
    * **Scope:** `L0`, `srxd`.
    * **Changes:** Manage lazy per-profile `srx-proxy` handles (`--broker-stdin-json`, idle reap to `0 B` RSS). Stop paused routine workers to `0 B` RSS on `RequireApproval`. Mediate bot-to-webview UDS IPC with Cedar checks. Keep `K-INV-15` (zero TLS, HTTP, or `iroh` inside `srxd`).
16. **`crates/srx/src/bots.rs`, `crates/srx/src/diag.rs`, and `crates/srx/src/doctor.rs`** (Modify)
    * **Scope:** `L1`, `srx` CLI.
    * **Changes:** Add `srx bots {profile,memory,routine,webhook}` delegation, `srx diag bots`, and `srx doctor --bots` per the Normative CLI Contract.
17. **`specs/agent.md` and `specs/sandbox.md`** (Modify)
    * **Scope:** Normative specifications.
    * **Changes:** Document `srx-bots.db`, `WebhookProviderProfile`, `inv-17a-profile-isolation`, three-lane memory, `Lane::Routine`, and frozen `srx-audit.db` (`v1`) `ext_jcs` keys.
18. **`features/freeze.md` and `features/ledger.yaml`** (Modify)
    * **Scope:** Feature ledger (`FF-034`, `FF-099`–`FF-104`, `FF-228`).
    * **Changes:** Record Phase 0 security scope and Lean `v0.2` composition boundaries; run `cargo xtask docs sync` for derived counts.

*Note (separate hygiene track, outside this design):* `ADR-0034` already tracks moves of duplicate `UNIX_O_NOFOLLOW` helpers in `crates/srx-bots/src/main.rs`, `crates/srx-relay/src/config.rs`, `crates/srx-relay/src/gateway.rs` (Linux `aarch64` `0o400000` fix), and `crates/srxd/src/antigravity.rs` onto `srx-sys`, plus duplicate Unicode helpers in `crates/srx-relay/src/lib.rs` and `crates/srx-webview/src/lib.rs` onto `srx-proto::unicode`.

### `srx-bots.db` `STRICT` DDL (`user_version = 1`, Per-Profile `0600` WAL)

```sql
CREATE TABLE IF NOT EXISTS bot_webhook_seen (
    provider TEXT NOT NULL CHECK (provider IN ('srx','github','slack','stripe')),
    delivery_key TEXT NOT NULL,
    expires_ns INTEGER NOT NULL,
    seen_ns INTEGER NOT NULL,
    PRIMARY KEY (provider, delivery_key)
) STRICT;

CREATE TABLE IF NOT EXISTS bot_webhook_dlq (
    dlq_id BLOB PRIMARY KEY CHECK (length(dlq_id) = 16),
    provider TEXT NOT NULL CHECK (provider IN ('srx','github','slack','stripe')),
    reason TEXT NOT NULL,
    payload_sha256 BLOB NOT NULL CHECK (length(payload_sha256) = 32),
    received_ns INTEGER NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS bot_trigger_buckets (
    trigger_id TEXT NOT NULL,
    window_start_sec INTEGER NOT NULL,
    fire_count INTEGER NOT NULL CHECK (fire_count >= 0),
    PRIMARY KEY (trigger_id, window_start_sec)
) STRICT;

CREATE TABLE IF NOT EXISTS bot_step_intents (
    intent_id BLOB PRIMARY KEY CHECK (length(intent_id) = 16),
    run_id BLOB NOT NULL CHECK (length(run_id) = 16),
    idempotency_key BLOB NOT NULL UNIQUE CHECK (length(idempotency_key) = 32),
    phase TEXT NOT NULL CHECK (phase IN ('Pending','Dispatching','AmbiguousInFlight','Committed','Aborted')),
    non_idempotent INTEGER NOT NULL CHECK (non_idempotent IN (0, 1)),
    payload_ref BLOB NOT NULL CHECK (length(payload_ref) = 32),
    updated_ns INTEGER NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS bot_gate_preconditions (
    gate_id BLOB PRIMARY KEY CHECK (length(gate_id) = 16),
    dep_class TEXT NOT NULL CHECK (dep_class IN ('ExternalOnly','RepoScoped')),
    step_input_digest BLOB NOT NULL CHECK (length(step_input_digest) = 32),
    route_digest BLOB NULL CHECK (route_digest IS NULL OR length(route_digest) = 32),
    profile_policy_epoch INTEGER NOT NULL CHECK (profile_policy_epoch >= 0),
    head_oid BLOB NULL CHECK (head_oid IS NULL OR length(head_oid) = 20 OR length(head_oid) = 32),
    expires_ns INTEGER NOT NULL
) STRICT;
```

### Verification Gate Table

| Phase | Exact Command | Required Assertions |
| :--- | :--- | :--- |
| Phase 0 | `cargo xtask arch check --strict` | Zero `L3 -> L4` edges; zero `srx-bots -> srx-sandbox` or `srx-webview` edges; zero SQLite in `srx-relay`. |
| Phase 0 | `cargo deny check licenses bans` | Allowlisted licenses only; zero `LGPL`, `openssl-sys`, or `native-tls`. |
| Phase 0 | `cargo test -p srx-policy -p srx-sandbox --features proxy` | `BrokerSecretRef` parity; `ApprovalReceipt` replay rejection across restart; invalid Ed25519 rejected. |
| Phase 0 | `cargo test -p srx-bots -p srx-webview` | `run_look_around` denies with host Cedar; `run_memory_upkeep` keeps `OperatorSigned` under `128` untrusted inserts; `GroupRoom` signature intact + clamped `effective_rank`; `GitHub`/`Slack`/`Stripe`/`Srx` HMAC bad-sig, skew, and restart dedupe; `SubmitForm`/`FileUpload` reject absent receipt. |
| Phase 1 | `cargo test -p srx-bots -p srx-policy -p srxd -p srx` | `inv-17a-profile-isolation` denies cross-profile access; `PolicyContext` struct literals unchanged; `External` per-source cap (`<= 32`); `bot_step_intents` crash sets `AmbiguousInFlight`; `ExternalOnly` gate survives unrelated commit; `Lane::Routine` does not block `Lane::Serial`; paused worker and idle proxy reach `0 B` RSS; `srx-audit.db` `v1` reader reads `ext_jcs` rows. |
| All | `cargo xtask docs sync` | Exit code `0`; derived counts match. |
| All | `cargo xtask docs check` | Exit code `0`; zero errors. |
| All | `cargo xtask flow agents check` | Exit code `0`; zero drift. |

---

## Research Evidence Base

| Paper | Relation | Domain | Role in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Cedar defines fail-closed `inv-17a-profile-isolation` and `RequireApproval` rules. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL supports taint isolation across three-lane memory and zero-tool promotion. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Scoped capabilities support single-use `ApprovalReceipt` and `BrokerSecretRef`. |
| [`10.1145/3381052.3381315`](https://doi.org/10.1145/3381052.3381315) | `adopt` | [security](../research/security.md) | Firecracker justifies future `v0.4` escalation to `Mandrh` `Tier1MicroVm`. |
| [`2612.10400v1`](https://arxiv.org/abs/2612.10400v1) | `baseline` | [transport](../research/transport.md) | PQC migration defines `ADR-0031` hybrid envelope parameters under `SRX-RK1-`. |
| [`10.1109/milcom67113.2026.11820137`](https://doi.org/10.1109/milcom67113.2026.11820137) | `threat` | [transport](../research/transport.md) | Federated key transparency supports untrusted-relay and webhook threat models. |

---

*Drafted with EGM*
