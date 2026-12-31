# Edge Ingress and External Automation RFC (v0.2.0)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** `2026-12-31`
* **Version:** `0.0.1`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9
* **References:** [Design Index](./README.md) | [Multica Solo Parity](./multica.md) | [Bots Design](./bots.md) | [Protocols Design](./protocols.md) | [Plugins Design](./plugins.md) | [Updater RFC](./updater.md) | [Release Roadmap](./roadmap.md) | [Feature Freeze](../features/freeze.md) | [Kernel Spec](../specs/kernel.md) | [Proto Spec](../specs/proto.md) | [Sandbox Spec](../specs/sandbox.md) | [ADR-0015](../adr/0015-plugin.md) | [ADR-0035](../adr/0035-protocols.md) | [ADR-0036](../adr/0036-spaces.md) | [ADR-0040](../adr/0040-convergence.md) | [ADR-0044](../adr/0044-multica.md) | [ADR-0045](../adr/0045-attention.md) | [Workspace Rules](../AGENTS.md)

---

## Glossary and Local Domain Vocabulary (`TN`)

This table lists shared `.srx/ste-glossary.toml` terms and RFC-local Technical Names (`TN`) for this document.

| Term (`TN`) | Symbol or File | Definition |
| :--- | :--- | :--- |
| **OAuth 2.1** | `srx-sandbox/src/oauth.rs` | Authorization standard that mandates `PKCE S256` and exact redirect matching. |
| **RFC 9728** | `srx-sandbox/src/oauth.rs` | Protected Resource Metadata JSON format served at `/.well-known/oauth-protected-resource`. |
| **RFC 8707** | `srx-sandbox/src/oauth.rs` | Resource Indicators binding each access token to one target URI audience. |
| **PKCE S256** | `PKCE_METHOD_S256` | SHA-256 Proof Key for Code Exchange challenge required on every OAuth flow. |
| **StreamableHTTP** | `srx-mcp/src/http.rs` | MCP HTTP transport over loopback `/mcp` with `Host` and `Origin` checks. |
| **BlindMailbox** | `srx-relay`, `srx-bots/src/drain.rs` | Zero-SQLite `14 d` encrypted relay slab that delivers webhooks through `peek`/`ack`. |
| **ScheduledGrant** | `scheduled_grants` (`KERNEL_V22`) | Ed25519-signed capability grant that lets one automation run without interactive dispatch. |
| **ExecuteScheduledAutomation** | `srx-policy/policies/baseline.cedar` | New `Cedar` action gated by `ScheduledGrant`, budget, expiry, and `AirgapLocal` checks. |
| **ManagedCliCatalog** | `FF-037` (`srx-agent`, `srx-sys`) | Signed catalog of `31` external BYO-subscription ACP and CLI `Interop` targets. |
| **TrustRank** | `srx-proto/src/policy.rs` | Ordered trust scale from `UntrustedExternal` (`0`) to `OperatorSigned` (`4`). |
| **AirgapLocal** | `EgressTier` | Default offline network mode that permits local loopback traffic only. |
| **TrustedRepoHead** | `srx-kernel/src/tasks.rs` | Operator-approved Git `HEAD` commit digest that bounds repo-scoped configs. |
| **HolisticCheckpoint** | `srx-store/src/partitions.rs` | Coordinated worktree and SQLite recovery point across `94` live tables (`KERNEL_V21`). |
| **NonRewindable** | `TableRewindClass::NonRewindable` | Partition class kept intact when a `HolisticCheckpoint` reverts state. |
| **K-INV-12** | `LinearSecretMatcher` (`srx-policy`) | Linear-time secret scan invariant run before storage or receipt writes. |
| **MicroUsd** | `srx_kernel::MicroUsd` | Integer currency unit where `1_000_000` equals `$1.00`. |
| **FF-037 / FF-170** | [features/freeze.md](../features/freeze.md) | Managed CLI registry (`FF-037`) and `72 h` witness age-gate (`FF-170`). |
| **EXT_TAG_CAP_EXT_V2** | `srx-proto/src/version.rs` (`0x0009`) | Length-prefixed UTF-8 capability extension tag that avoids new `CapFlags` bits. |
| **DSSE / TUF** | `srx-policy::hub`, `srx-sandbox/src/updater.rs` | Envelope signature format and root-key update framework for signed releases. |
| **Tier2OsSandbox** | `srx-sandbox`, `srx-jail` | OS-isolated subprocess sandbox for external MCP, LSP, DAP, and ACP binaries. |

---

## Overview

This document defines the `v0.2.0` Edge Ingress and External Automation RFC. It splits out the deferred edge workstreams from [multica.md](./multica.md). All designs stay inside the `44` frozen Track A crates (`Apache-2.0` only). Sharbh adds zero new Track A crates and zero Track B (`./shulni`, `./prangri`) edges.

This RFC retires the early `edge-bots.db` placeholder name in [multica.md](./multica.md). All edge webhook tables live inside existing `L4` per-profile `srx-bots.db` (`0600` `STRICT` WAL, `BOT_STATE_SCHEMA_VERSION = 2 -> 3`).

Four boundaries stay fixed across every workstream:

* `srxd`, `srx-kernel`, `srx-store`, `srx-proto`, and `srx-vcs` link zero HTTP, TLS, NATS, or SQL drivers.
* `srx-mcp` keeps `default = []` with zero TLS crates in default builds.
* `srx-relay` stays free of SQLite (`BlindMailbox` slab only).
* `srx-audit.db` stays frozen at `user_version = 1` (`7` tables, `14` triggers), and `srx-store` keeps `#![forbid(unsafe_code)]`.

---

## Baseline on `origin/main` vs `v0.2.0` Delta

Several foundational modules already exist on `origin/main` (`78656ed41`). This RFC builds on them directly instead of duplicating code.

| Area | Existing on `origin/main` | `v0.2.0` Delta in This RFC |
| :--- | :--- | :--- |
| **MCP HTTP and OAuth** | `srx-mcp/src/{http,inbound,remote}.rs`, `srx-sandbox/src/{oauth,oauth_refresh}.rs` | Serve `RFC 9728` metadata, enforce `RFC 8707` audience, wire `OAuthTokenVault` into `remote.rs`, gate reverse-RPCs. |
| **Bot Webhooks and Drain** | `srx-bots/src/{lib,webhook,drain,sdlc,routine}.rs`, `srx-bots.db` v2 (`8` tables) | Migrate `srx-bots.db` v2 to v3 (`bot_edge_endpoints`, `bot_grant_consumption`), add `Ed25519` webhook profile. |
| **Scheduled Automations** | `ADR-0044` `Draft` cron (`inbox_events`), `baseline.cedar` `inv-3e`, `KERNEL_V21` (`94` tables) | Add `ScheduledGrantV1`, `ExecuteScheduledAutomation`, `KERNEL_V22` `scheduled_grants` (`NonRewindable`), `srx_scheduled_grant_v1` receipt. |
| **External CLI Execution** | `srx-agent/src/acp_client.rs`, `srx-sandbox/src/{bin_locks,updater}.rs` | Add signed `ManagedCliCatalog` (`31` `Interop` targets), `72 h` witness age-gate, `DSSE`/`TUF`, `--ignore-scripts`. |
| **Wire Surface** | `CapFlags` bits `0..=51`, `EXT_TAG_CAP_EXT_V2` (`0x0009`), `0x0140..=0x0146` | Add `EXT_CAP_EDGE_INGRESS_V1` token and `0x0148..=0x014F` opcodes (`0` new `CapFlags` bits). |

---

## The Problem

Solo `v0.1.0` shipped safe local workflows in [multica.md](./multica.md) and [adr/0044-multica.md](../adr/0044-multica.md). Four external automation gaps remain for `v0.2.0`:

1. **No OAuth 2.1 HTTP MCP custody loop:** `LoopbackHttpServer` accepts static bearer tokens only. `remote.rs` uses static keychain secrets and lacks `OAuthTokenVault` wiring and `RFC 9728` discovery.
2. **Incomplete edge webhook registry:** `srx-bots.db` v2 stores replay keys and DLQ rows, not persisted per-endpoint `Ed25519`/`HMAC` webhook bindings or grant spend links.
3. **No bounded autonomous cron path:** `local_automations` stays clamped to `Draft` rows in `inbox_events` under `inv-3e`. Operators cannot pre-authorize time-boxed, budget-capped background runs without disabling human approval.
4. **No age-gated managed CLI catalog:** `FF-037` lacks a signed declarative registry for external BYO-subscription ACP and CLI tools, witness-anchored `72 h` release delay, and automated `bin-locks.toml` pinning.

---

## Goals

* **G-1 (OAuth 2.1 HTTP MCP):** Complete `ADR-0035` Wave 1B for inbound `RFC 9728`/`RFC 8707` enforcement and outbound `srx-proxy` `PKCE S256` token refresh. Gate MCP reverse-RPCs behind `Cedar` and `UntrustedExternal` taint tags.
* **G-2 (`srx-bots.db` v3 Edge Webhooks):** Add `bot_edge_endpoints` and `bot_grant_consumption` inside per-profile `srx-bots.db` (`v2 -> v3`). Add an `Ed25519` verifier profile beside constant-time `HMAC-SHA256`. Enforce `MAX_SDLC_HOP_COUNT = 2` and `K-INV-12` scrubs.
* **G-3 (Signed `ScheduledGrant`):** Add Ed25519-signed `ScheduledGrantV1` and `ExecuteScheduledAutomation` while keeping both `inv-3e` rules intact on `DispatchPlanTask`. Store grants in `NonRewindable` `scheduled_grants` (`KERNEL_V22`, `95` tables).
* **G-4 (`FF-037` Managed CLI Catalog):** Ship a signed, opt-in `ManagedCliCatalog` of `31` `Interop` targets with `72 h` witness age-gates, `DSSE`/`TUF` checks, `crlState` validation, `--ignore-scripts`, `AirgapLocal` block, and `bin-locks.toml` pinning.
* **G-5 (Minimal Wire Surface):** Allocate zero `CapFlags` bits. Negotiate `EXT_CAP_EDGE_INGRESS_V1 = "edge_ingress_v1"` inside `EXT_TAG_CAP_EXT_V2` (`0x0009`) and reserve `0x0148..=0x014F`.
* **G-6 (`jiff` Timezone Gate):** Document the `v0.2.0` audit for pure-Rust `jiff` (`MIT OR Unlicense`) before any named IANA zone leaves fail-paused mode.

---

## Non-Goals

* **NG-1:** Do not add a 45th Track A crate, any Track B dependency, or a separate `edge-bots.db` file.
* **NG-2:** Do not relax `inv-3e-plan-dispatch-non-human` or `inv-3e-plan-dispatch-receipt` on `DispatchPlanTask`.
* **NG-3:** Do not add TLS, HTTP, NATS, or SQL drivers to `srxd`, `srx-kernel`, `srx-store`, `srx-proto`, `srx-vcs`, or default `srx-mcp`.
* **NG-4:** Do not modify frozen 7-table `srx-audit.db` (`user_version = 1`) or add SQLite to `srx-relay`.
* **NG-5:** Do not include `v0.4.0` team coordination (`srx-cluster`, NATS KV leases, `srx-collab` CRDT) or dual-principal `Scoped Detail Blobs`.
* **NG-6:** Do not wrap external CLIs as Sharbh's primary runtime or run them outside `Tier2OsSandbox`.

---

## Critical User Journeys (CUJs)

### CUJ 1: OAuth 2.1 `StreamableHTTP` MCP Roundtrip

* **Given:** An operator enables `srx-mcp listen --http` behind loopback `srx-proxy` and registers one remote MCP server.
* **When:** An external client calls `/mcp` without a token, discovers `/.well-known/oauth-protected-resource`, and presents an `RFC 8707`-scoped token.
* **Then:** `LoopbackHttpServer` returns `401` with `resource_metadata`, validates `Host`, `Origin`, audience, and scope, and routes allowed tools through `ServedToolGate`. Outbound `remote.rs` refreshes tokens inside `srx-proxy` with `RFC 9700` rotation.

### CUJ 2: Verified `BlindMailbox` Webhook Drain

* **Given:** An operator registers an `Ed25519` or `HMAC-SHA256` endpoint in `bot_edge_endpoints` with a `TrustedSdlcTriggerRule`.
* **When:** An external forge sends a webhook through `srx-relay` `BlindMailbox` (`14 d` slab) and `srx-bots` runs `peek`/`ack` drain.
* **Then:** `WebhookVerifier` checks signatures, replay windows, and `hop_count <= 2`. `K-INV-12` scrubs payloads before DLQ or inbox writes. Payloads enter `srxd` tagged `UntrustedExternal` and either create a `Draft` item or consume one valid `ScheduledGrant`.

### CUJ 3: Human-Signed `ScheduledGrant` and Non-Rewindable Revocation

* **Given:** A developer mints a `ScheduledGrantV1` with `User` biometric approval (`inv-8`), `max_runs = 10`, and `max_usd_total_micro_usd = 2_000_000`.
* **When:** The timer fires twice, the developer revokes the grant, and then restores an earlier `HolisticCheckpoint`.
* **Then:** `ExecuteScheduledAutomation` runs the first two turns within bounds and logs `"srx_scheduled_grant_v1"` in `srx-audit.db`. Because `scheduled_grants` is `NonRewindable`, checkpoint rollback keeps the grant revoked and keeps `runs_used = 2`.

### CUJ 4: Opt-In `FF-037` Managed CLI Install and Sandboxed Spawn

* **Given:** The operator enables opt-in updates outside `AirgapLocal` and selects one tool from `ManagedCliCatalog`.
* **When:** The release clears the `72 h` witness age-gate, `DSSE`/`TUF` signature check, and `crlState == Good`.
* **Then:** Sharbh runs install with `--ignore-scripts`, writes the SHA-256 pin into `bin-locks.toml`, and spawns the binary through `ExternalAcpExecutor` inside `Tier2OsSandbox`.

---

## Technical Plan (Architecture)

All edge TLS, OAuth refresh, and remote HTTP stay inside `srx-proxy` (`srx-sandbox`). `srx-relay` stays SQLite-free. `srxd` stays strictly local and free of HTTP, TLS, NATS, and SQL drivers.

```mermaid
flowchart LR
    Ext["External Client or Forge"] -->|"TLS / OAuth 2.1"| Proxy["srx-proxy (OAuthTokenVault)"]
    Ext -->|"Encrypted Push"| Relay["srx-relay (BlindMailbox, no SQLite)"]
    Proxy -->|"Loopback HTTP"| Mcp["srx-mcp (default=[], ServedToolGate)"]
    Relay -->|"peek/ack drain"| Bots["srx-bots (srx-bots.db v3)"]
    Mcp -->|"EXT_CAP_EDGE_INGRESS_V1"| Srxd["srxd Control Plane (under 50 MiB)"]
    Bots -->|"UntrustedExternal"| Srxd
    Srxd --> Policy["srx-policy (inv-3e and inv-sched-1..5)"]
    Srxd --> Store["srx-store (KERNEL_V22: scheduled_grants)"]
    Srxd --> Audit["Frozen 7-Table srx-audit.db"]
    Srxd --> Acp["ExternalAcpExecutor (Tier2OsSandbox)"]
    Cat["ManagedCliCatalog (FF-037, 72 h)"] -->|"bin-locks.toml"| Acp
```

### Workstream 1: OAuth 2.1 HTTP MCP (`srx-mcp` + `srx-sandbox`/`srx-proxy`)

* **Inbound metadata and bearer checks:** Extend `LoopbackHttpServer` (`crates/srx-mcp/src/http.rs`) to serve `GET /.well-known/oauth-protected-resource` (`RFC 9728`) with canonical JSON bounded to `MAX_RFC9728_METADATA_BYTES` (`64 KiB`). Return HTTP `401` with `WWW-Authenticate: Bearer resource_metadata="http://127.0.0.1:<port>/.well-known/oauth-protected-resource"` on missing or invalid tokens.
* **Header order and audience check:** Keep `Host` and `Origin` DNS-rebinding checks first. Verify `RFC 8707` `aud` matches the local `/mcp` URI and map granted scopes onto a closed `ServedToolGate` allowlist. Delegate remote JWKS or introspection fetches strictly to loopback `srx-proxy`.
* **Outbound `OAuthTokenVault` wiring:** Wire `crates/srx-mcp/src/remote.rs` to `srx-sandbox::oauth::OAuthTokenVault` and `oauth_refresh.rs`. Require `PKCE_METHOD_S256` and exact redirect matching. Enforce operator-pinned authorization-server allowlists in `srx-proxy`; reject untrusted repository URLs. Apply `RFC 9700` refresh token rotation inside keychain-locked storage (`GRANT_TIMEOUT = 8 s`).
* **Reverse-RPC safety:** Route MCP `Sampling`, `Elicitation`, and `Resource Subscriptions` through bounded framing (`MAX_JSONRPC_FRAME_BYTES`) and `Cedar` policy checks. Tag every inbound remote payload as `TrustRank::UntrustedExternal` before `srx-agent` reads it.

### Workstream 2: `srx-bots` Edge Webhooks (`srx-bots.db` v3)

* **Schema upgrade (`v2 -> v3`):** Keep `srx-bots.db` inside each profile directory (`0600` `STRICT` WAL). Bump `BOT_STATE_SCHEMA_VERSION` from `2` to `3` and add two `STRICT` tables (no `IF NOT EXISTS`). Retain existing `bot_webhook_seen`, `bot_webhook_dlq`, and `bot_sdlc_cursors` tables.

```sql
-- Added in srx-bots.db v3 (transactional v2 -> v3 migration, no IF NOT EXISTS):
CREATE TABLE bot_edge_endpoints (
    endpoint_id      BLOB PRIMARY KEY CHECK (length(endpoint_id) = 16),
    provider         TEXT NOT NULL CHECK (provider IN ('srx','github','slack','stripe','linear','jira','ci','sentry','datadog')),
    auth_scheme      TEXT NOT NULL CHECK (auth_scheme IN ('hmac_sha256','ed25519')),
    key_ref          TEXT NOT NULL,
    rule_id          TEXT NOT NULL,
    enabled          INTEGER NOT NULL CHECK (enabled IN (0, 1)),
    max_body_bytes   INTEGER NOT NULL CHECK (max_body_bytes BETWEEN 1024 AND 983040),
    replay_window_s  INTEGER NOT NULL CHECK (replay_window_s BETWEEN 60 AND 86400),
    created_ns       INTEGER NOT NULL,
    updated_ns       INTEGER NOT NULL
) STRICT;

CREATE TABLE bot_grant_consumption (
    delivery_key     TEXT NOT NULL,
    provider         TEXT NOT NULL CHECK (provider IN ('srx','github','slack','stripe','linear','jira','ci','sentry','datadog')),
    grant_id         BLOB NOT NULL CHECK (length(grant_id) = 16),
    spent_micro_usd  INTEGER NOT NULL CHECK (spent_micro_usd >= 0),
    consumed_ns      INTEGER NOT NULL,
    PRIMARY KEY (provider, delivery_key)
) STRICT;

CREATE INDEX idx_bot_edge_endpoints_provider ON bot_edge_endpoints (provider, enabled);
CREATE INDEX idx_bot_grant_consumption_grant ON bot_grant_consumption (grant_id);
```

* **`Ed25519` verifier profile:** Extend `WebhookVerifier` (`crates/srx-bots/src/webhook.rs`) with an `Ed25519` signature profile over `timestamp || "." || nonce || "." || body` beside constant-time `HMAC-SHA256`. Keep `DEFAULT_REPLAY_WINDOW_SECS = 300`, `MAILBOX_REPLAY_RETENTION_SECS = 1_209_600` (`14 d`), and `MAX_DRAIN_ASSEMBLED_BYTES = 960 KiB`.
* **Trigger safety and scrub:** Require `TrustedSdlcTriggerRule` (`author_trust_rank >= TrustRank::VerifiedArtifact`, exact event and sender allowlists). Reject webhooks with `hop_count > MAX_SDLC_HOP_COUNT` (`2`). Run `LinearSecretMatcher` (`K-INV-12`) before any DLQ row, inbox event, or prompt write. Keep every payload tagged `UntrustedExternal`.

### Workstream 3: Signed `ScheduledGrant` and `ExecuteScheduledAutomation`

* **Preserve `inv-3e` unchanged:** Both `inv-3e-plan-dispatch-non-human` and `inv-3e-plan-dispatch-receipt` (`crates/srx-policy/policies/baseline.cedar:106-124`) stay exact on `DispatchPlanTask`.
* **`ScheduledGrantV1` contract (`srx-kernel`):** Define canonical RFC 8785 JCS struct `ScheduledGrantV1` signed with Ed25519 under domain `"srx.scheduled_grant.v1\0"`. Only `User` or hardware-biometric-verified non-`TvKiosk` `Peer` (`inv-8`) can mint grants. Bind:
  * Identity: `grant_id`, `automation_id`, `workspace_id`, `issuer_key_id`, `revocation_epoch`.
  * Scope pins: `repo_head_oid`, `allow_head_drift` (default `false`), `prompt_blake3`, `allowed_tools_blake3`.
  * Bounds: `max_runs`, `max_usd_per_day_micro_usd`, `max_usd_total_micro_usd`, `sandbox_tier` (`>= Tier2`), `egress_tier`.
  * Lifetime: `not_before_ns`, `expires_ns` (`<= 7 d` for `RepoScoped`, `<= 24 h` for `ExternalOnly`).
* **Cedar schema and rules (`srx-policy`):** Add action `ExecuteScheduledAutomation` and four `SecurityContext` fields (`scheduledGrantValid`, `scheduledGrantRevoked`, `scheduledGrantBudgetOk`, `scheduledGrantAirgapSafe`) in `crates/srx-policy/schema/srx.cedarschema`. Add five `forbid` rules in `baseline.cedar`:

```cedar
// Edge Ingress RFC: ExecuteScheduledAutomation invariants (inv-sched-1..5).
@id("inv-sched-1-invalid-grant")
forbid (principal, action == Srx::Action::"ExecuteScheduledAutomation", resource)
when { !context.scheduledGrantValid };

@id("inv-sched-2-revoked-grant")
forbid (principal, action == Srx::Action::"ExecuteScheduledAutomation", resource)
when { context.scheduledGrantRevoked };

@id("inv-sched-3-budget-exhausted")
forbid (principal, action == Srx::Action::"ExecuteScheduledAutomation", resource)
when { !context.scheduledGrantBudgetOk };

@id("inv-sched-4-airgap-egress")
forbid (principal, action == Srx::Action::"ExecuteScheduledAutomation", resource)
when { context.axes.egressTier == "AirgapLocal" && !context.scheduledGrantAirgapSafe };

@id("inv-sched-5-voice-only-block")
forbid (principal, action == Srx::Action::"ExecuteScheduledAutomation", resource)
when { context.voiceConfirmed && !context.hardwareBiometricVerified };
```

* **`KERNEL_V22` storage (`srx-store`):** Building on live `KERNEL_V21` (`94` tables), add one `STRICT` table `scheduled_grants` (`KERNEL_V22_TABLE_COUNT = 95`, `KERNEL_V22_USER_VERSION = 22`). Register `scheduled_grants` as `TableRewindClass::NonRewindable` in `crates/srx-store/src/partitions.rs` so `HolisticCheckpoint` rollback cannot resurrect revoked grants or reset `runs_used` or `spent_micro_usd`.

```sql
-- Added in KERNEL_V22 (no IF NOT EXISTS; classified NonRewindable in partitions.rs):
CREATE TABLE scheduled_grants (
    grant_id                BLOB PRIMARY KEY CHECK (length(grant_id) = 16),
    automation_id           BLOB NOT NULL CHECK (length(automation_id) = 16),
    workspace_id            BLOB NOT NULL CHECK (length(workspace_id) = 16),
    dep_class               TEXT NOT NULL CHECK (dep_class IN ('ExternalOnly','RepoScoped')),
    repo_head_oid           BLOB NOT NULL CHECK (length(repo_head_oid) = 20 OR length(repo_head_oid) = 32),
    allow_head_drift        INTEGER NOT NULL DEFAULT 0 CHECK (allow_head_drift IN (0, 1)),
    prompt_blake3           BLOB NOT NULL CHECK (length(prompt_blake3) = 32),
    allowed_tools_blake3    BLOB NOT NULL CHECK (length(allowed_tools_blake3) = 32),
    issuer_pubkey           BLOB NOT NULL CHECK (length(issuer_pubkey) = 32),
    signature               BLOB NOT NULL CHECK (length(signature) = 64),
    revocation_epoch        INTEGER NOT NULL DEFAULT 0 CHECK (revocation_epoch >= 0),
    revoked_ns              INTEGER NULL,
    max_runs                INTEGER NOT NULL CHECK (max_runs >= 1),
    runs_used               INTEGER NOT NULL DEFAULT 0 CHECK (runs_used >= 0),
    max_usd_per_day_micro   INTEGER NOT NULL CHECK (max_usd_per_day_micro >= 0),
    max_usd_total_micro     INTEGER NOT NULL CHECK (max_usd_total_micro >= 0),
    spent_micro_usd         INTEGER NOT NULL DEFAULT 0 CHECK (spent_micro_usd >= 0),
    sandbox_tier            TEXT NOT NULL,
    egress_tier             TEXT NOT NULL,
    not_before_ns           INTEGER NOT NULL,
    expires_ns              INTEGER NOT NULL CHECK (expires_ns > not_before_ns),
    created_ns              INTEGER NOT NULL
) STRICT;

CREATE INDEX idx_scheduled_grants_auto ON scheduled_grants (automation_id, revoked_ns);
```

* **Audit receipt seam:** Write grant mint, execution, budget exhaustion, and revocation events into frozen 7-table `srx-audit.db` (`user_version = 1`) through `ext_jcs` key `"srx_scheduled_grant_v1"` (`<= 2048` bytes sub-object) beside `"srx_finops_v1"` and `"srx_context_receipt_v1"`.
* **Companion `jiff` timezone gate:** Audit `jiff` (`MIT OR Unlicense`) under `deny.toml` and measure stripped `srx` (`< 15 MiB`) and idle `srxd` (`< 50 MiB`) deltas before activating named IANA zones. Keep the `ADR-0044` fail-paused diagnostic until that gate passes.

### Workstream 4: `FF-037` Managed 31-CLI Registry and Age-Gated Updater

* **Pure-Rust declarative catalog:** Define `ManagedCliCatalog` in `srx-agent` with `31` signed external BYO-subscription ACP and CLI `Interop` entries. Copy zero source code, prompts, or installer scripts from rival products. Keep `enabled_by_opt_in = false` by default.
* **Age-gate and verification:** Reuse `srx-policy::hub` and `srx-sandbox/src/updater.rs`. Apply `ADR-0015`/`FF-170` witness-anchored `72 h` minimum release age with highest-assurance witness precedence. Verify `DSSE`/`TUF` Ed25519 signatures and 3-state `crlState` (`Good` only).
* **Safe install and execution:** Pass `--ignore-scripts` to every package install command. Block all network downloads under `AirgapLocal`. Pin each installed binary SHA-256 into `$XDG_STATE_HOME/srx/bin-locks.toml` (`srx-sandbox/src/bin_locks.rs`). Launch every managed binary through `ExternalAcpExecutor` (`crates/srx-agent/src/acp_client.rs`) inside `Tier2OsSandbox`.

### Wire Surface (`srx-proto`)

Negotiate this RFC through `EXT_TAG_CAP_EXT_V2` (`0x0009`) token `EXT_CAP_EDGE_INGRESS_V1 = "edge_ingress_v1"`. Zero new `CapFlags` bits are required. Reserve disjoint range `EDGE_INGRESS_RANGE_START = 0x0148` through `EDGE_INGRESS_RANGE_END = 0x014F`:

| Opcode | Constant | Lane | Request / Response DTO | Error Codes |
| :--- | :--- | :--- | :--- | :--- |
| `0x0148` | `CMD_GRANT_MINT` | `Control` | `GrantMintReq` / `ScheduledGrantDto` | `BIOMETRIC_REQUIRED`, `INVALID_GRANT_BOUNDS`, `UNTRUSTED_HEAD` |
| `0x0149` | `CMD_GRANT_LIST` | `Serial` | `GrantListReq` / `Vec<ScheduledGrantDto>` | `NOT_FOUND` |
| `0x014A` | `CMD_GRANT_REVOKE` | `Control` | `GrantRevokeReq` / `EmptyOk` | `NOT_FOUND`, `ALREADY_REVOKED` |
| `0x014B` | `CMD_GRANT_EXPLAIN` | `Serial` | `GrantExplainReq` / `GrantExplainDto` | `NOT_FOUND` |
| `0x014C` | `CMD_EDGE_ENDPOINT_UPSERT` | `Serial` | `EdgeEndpointUpsertReq` / `EdgeEndpointDto` | `INVALID_AUTH_SCHEME`, `INVALID_RULE` |
| `0x014D` | `CMD_EDGE_ENDPOINT_LIST` | `Serial` | `EdgeEndpointListReq` / `Vec<EdgeEndpointDto>` | `NOT_FOUND` |
| `0x014E` | `CMD_EDGE_ENDPOINT_DELETE` | `Serial` | `EdgeEndpointDeleteReq` / `EmptyOk` | `NOT_FOUND` |
| `0x014F` | `CMD_CLI_CATALOG_STATUS` | `Serial` | `CliCatalogStatusReq` / `Vec<CliCatalogEntryDto>` | `AIRGAP_BLOCKED`, `WITNESS_AGE_HOLD` |

---

## Six Analytical Frameworks

### SWOT Analysis

* **Strengths:** Reuses `srx-proxy`, `BlindMailbox`, `srx-bots.db`, `Cedar`, `bin-locks.toml`, and `EXT_TAG_CAP_EXT_V2` with zero new crates and zero TLS in `srxd`.
* **Weaknesses:** Adds a loopback IPC hop for OAuth calls and defers named IANA zones until the `jiff` binary-size audit passes.
* **Opportunities:** Captures developer demand for bounded unattended webhooks and OAuth 2.1 MCP without PostgreSQL or SaaS OAuth brokers.
* **Threats:** Upstream MCP spec changes, compromised npm or PyPI releases, and cross-session stored prompt injection through webhook bodies.

### STRIDE Threat Model

| Threat | Category | Mitigation |
| :--- | :--- | :--- |
| Forged webhook triggers autonomous run | Spoofing | Require `Ed25519` or constant-time `HMAC-SHA256`, `14 d` replay store, and `TrustedSdlcTriggerRule`. |
| Checkpoint rollback resurrects revoked grant | Tampering | Classify `scheduled_grants` as `NonRewindable` and bind `revocation_epoch` in signature. |
| Untrusted actor mints or denies a grant | Repudiation | Require `User` or `inv-8` biometric `Peer` signature; log `"srx_scheduled_grant_v1"` in `srx-audit.db`. |
| Webhook or MCP response leaks API keys | Info Disclosure | Run `K-INV-12` before storage; isolate tokens in `srx-proxy` `OAuthTokenVault`. |
| Webhook loop drains LLM budget | Denial of Service | Enforce `MAX_SDLC_HOP_COUNT = 2`, `max_runs`, `max_usd_per_day_micro`, and `max_usd_total_micro`. |
| Poisoned MCP or CLI steals host access | Elevation of Privilege | Tag external data `UntrustedExternal`, enforce `inv-sched-1..5`, `72 h` witness hold, `--ignore-scripts`, `Tier2OsSandbox`. |

### Competitive Positioning and TCO

| Capability | Multica `v0.19.0` | Sharbh `v0.2.0` (`design/ingress.md`) |
| :--- | :--- | :--- |
| **OAuth 2.1 MCP Custody** | Daemon process holds tokens on `$HOME` | `srx-proxy` `OAuthTokenVault` with `RFC 8707` audience pin and `RFC 9700` rotation |
| **Webhook Infrastructure** | Central PostgreSQL and public server | Zero-SQLite `BlindMailbox` relay slab plus per-profile `0600` `srx-bots.db` v3 |
| **Autonomous Cron Authority** | Ambient daemon credentials | Biometric-signed `ScheduledGrantV1`, `NonRewindable` budget and revocation |
| **External CLI Lifecycle** | Unsandboxed `PATH` execution | `FF-037` `72 h` witness hold, `DSSE`/`TUF`, `--ignore-scripts`, `Tier2OsSandbox` |
| **Local Infra TCO** | Managed Postgres plus webhook host | Single local daemon (`< 50 MiB`), optional stateless relay (`$0` DB ops) |

### Jobs-to-be-Done, Personas, and Switching Costs

* **Personas:** Solo security-focused engineer, self-hosted team lead, and compliance reviewer.
* **Core Jobs:** Connect remote OAuth MCP tools safely, react to GitHub/Linear/CI webhooks without opening home ports, schedule bounded overnight runs, and test external BYO CLIs safely.
* **Switching Costs:** Low migration friction because existing `Draft` cron (`ADR-0044`), `srx-bots.db` v2 records, and `bin-locks.toml` upgrade in place without breaking `v0.1.0` configs.

### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | RPN | Detection and Fail-Closed Action |
| :--- | :--- | :--- | :--- | :--- |
| Refresh token race corrupts rotation | `4` | `2` | `8` | File-locked `srx-proxy` refresh (`GRANT_TIMEOUT = 8 s`); hold run with `EX_TEMPFAIL` (`75`). |
| Repo `HEAD` moves after grant mint | `4` | `3` | `12` | Compare `repo_head_oid` when `allow_head_drift == 0`; deny run and emit audit event. |
| Witness unreachable for `FF-037` install | `3` | `3` | `9` | Fail closed with `WITNESS_AGE_HOLD`; never fall back to zero-delay install. |
| `srx-bots.db` v2->v3 migration interrupted | `4` | `1` | `4` | Run DDL inside one SQLite transaction with `rusqlite::backup::Backup` recovery. |
| Malformed `RFC 9728` metadata DoS | `3` | `2` | `6` | Cap JSON at `64 KiB` and depth `16` via `precheck_oauth_json_depth`. |

### Go-to-Market (GTM) Strategy

* **Stage 1 (`v0.2.0-alpha`):** Ship behind `EXT_CAP_EDGE_INGRESS_V1` with `enabled_by_opt_in = false` for `FF-037` and `Draft`-only default cron.
* **Stage 2 (`v0.2.0-beta`):** Publish reproducible security benchmark proofs comparing `srx-proxy` OAuth custody, `BlindMailbox` zero-DB webhooks, and `72 h` CLI age-gating against raw daemon setups.
* **Stage 3 (`v0.2.0` GA):** Promote verified `ScheduledGrant` templates and signed `ManagedCliCatalog` entries through `Sharbh Hub` sparse index (`ADR-0014`).

---

## Alternatives Considered

### Alternative A: Separate `edge-bots.db` SQLite File

* **Pros:** Mirrors the placeholder name in [multica.md](./multica.md).
* **Cons:** Duplicates WAL locking, backup recovery, and `0600` profile isolation already provided by `srx-bots.db`.
* **Reason for Rejection:** Extend `srx-bots.db` from `v2` to `v3` inside `srx-bots` instead.

### Alternative B: Relax `inv-3e` Directly for `local_automations`

* **Pros:** Needs fewer Cedar actions and policy rules.
* **Cons:** Opens a privilege-escalation path where stale or tainted plan edits trigger autonomous execution.
* **Reason for Rejection:** Keep both `inv-3e` rules intact on `DispatchPlanTask` and isolate pre-authorized runs under `ExecuteScheduledAutomation` plus `ScheduledGrantV1`.

### Alternative C: Terminate OAuth 2.1 TLS Inside `srx-mcp` or `srxd`

* **Pros:** Removes one local loopback hop.
* **Cons:** Breaks `ADR-0006` and `ADR-0035` compile walls (`srxd` zero-TLS, `srx-mcp` `default = []`).
* **Reason for Rejection:** Keep all TLS, `PKCE S256` refresh, and token custody inside `srx-proxy`.

---

## Non-Functional Requirements

* **Memory budgets:** `srxd < 50 MiB` idle RSS, `srx-pty < 15 MiB`, `srx-tui < 30 MiB`, `srx-ui <= 180 MiB` PSS.
* **Binary and web budgets:** `srx < 15 MiB` stripped binary (re-measured after any `jiff` audit); `srx-web` keeps `0 B` browser storage and `<= 2.0 MiB` gzip.
* **Latency and size bounds:** `GRANT_TIMEOUT = 8 s`, `RFC 9728` metadata `<= 64 KiB`, `MAX_DRAIN_ASSEMBLED_BYTES = 960 KiB`, `"srx_scheduled_grant_v1"` sub-object `<= 2048` bytes.
* **Compatibility:** Keep `ProtoVersion { major: 1, minor: 0 }`, frozen `srx-audit.db` (`v1`), frozen 8-symbol `srx_mobile.h`, and `CapFlags` bits `0..=51` unchanged.

---

## Detailed Implementation Plan

### Phase 0: ADR and Normative Specs

1. Add `ADR-0046` (after `ADR-0045`) documenting `ScheduledGrantV1`, `srx-bots.db` v3, and `EXT_CAP_EDGE_INGRESS_V1`.
2. Update [specs/kernel.md](../specs/kernel.md), [specs/proto.md](../specs/proto.md), and [specs/sandbox.md](../specs/sandbox.md).
3. Audit `jiff` (`MIT OR Unlicense`) in `deny.toml` and record stripped binary delta.

### Phase 1: Contracts, Policy, and Schema

4. **`crates/srx-proto`:** Add `EXT_CAP_EDGE_INGRESS_V1` and opcodes `0x0148..=0x014F` with DTOs.
5. **`crates/srx-kernel`:** Add `ScheduledGrantV1`, signature verifier, and `ScheduledGrantReceiptExtV1` (`<= 2048` bytes).
6. **`crates/srx-policy`:** Add `ExecuteScheduledAutomation`, four `SecurityContext` fields, and `inv-sched-1..5`.
7. **`crates/srx-store`:** Add `KERNEL_V22` (`95` tables) with `NonRewindable` `scheduled_grants` and validate `"srx_scheduled_grant_v1"` in `audit_db.rs`.
8. **`crates/srx-bots`:** Migrate `srx-bots.db` `v2 -> v3` (`bot_edge_endpoints`, `bot_grant_consumption`) and add `Ed25519` verifier profile.

### Phase 2: Runtime Integration

9. **`crates/srx-mcp` and `crates/srx-sandbox`:** Serve `RFC 9728` metadata on `LoopbackHttpServer`, enforce `RFC 8707` audience, wire `OAuthTokenVault` into `remote.rs`, and gate reverse-RPCs.
10. **`crates/srx-agent` and `crates/srx-sys`:** Implement `ManagedCliCatalog` (`31` targets), `72 h` witness check, `DSSE`/`TUF`, `--ignore-scripts`, `AirgapLocal` block, and `bin-locks.toml` pinning.
11. **`crates/srxd` and `crates/srx`:** Wire `0x0148..=0x014F` handlers and CLI commands (`srx grant`, `srx edge`, `srx cli-catalog`).

### Phase 3: Tier 1 External Tests

12. Add external suites covering `RFC 9728`/`RFC 8707` rejection paths, `Ed25519` webhook replay and `K-INV-12` scrub, `NonRewindable` `scheduled_grants` across `HolisticCheckpoint` rollback, `inv-sched-1..5` denials, and `FF-037` `WITNESS_AGE_HOLD` enforcement.

---

## Verification Plan

* Run `cargo check --workspace` and `cargo clippy --workspace --all-targets -- -D warnings`.
* Run `cargo tree --no-default-features` and `--all-features` on `srxd`, `srx-kernel`, `srx-store`, `srx-proto`, `srx-vcs`, and default `srx-mcp` (zero TLS/HTTP/NATS/SQL drivers).
* Run `cargo deny --all-features check`, `cargo xtask gui wall`, `cargo xtask docs check --warnings`, and `cargo xtask design check --strict`.
* Confirm `srx-audit.db` stays at `user_version = 1` (`7` tables, `14` triggers) and `srx-relay` links zero SQLite crates.
* Verify `srxd < 50 MiB` idle RSS and `srx < 15 MiB` stripped binary before releasing `v0.2.0`.

---

## Research Evidence Base

| Paper | Relation | Domain | Application in This RFC |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds strict `Cedar` schema validation for `inv-3e` and `inv-sched-1..5`. |
| [`10.1145/3796519`](https://doi.org/10.1145/3796519) | `threat` | [security](../research/security.md) | Catalogs MCP transport, OAuth token, and reverse-RPC attack paths. |
| [`10.3390/jcp6030084`](https://doi.org/10.3390/jcp6030084) | `baseline` | [security](../research/security.md) | Models tool-poisoning and prompt-injection risks on inbound MCP payloads. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Grounds `CaMeL` provenance isolation and `UntrustedExternal` webhook taint tags. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Grounds capability-scoped `ScheduledGrantV1` tokens instead of string prompts. |
| [`2606.04425v2`](https://arxiv.org/abs/2606.04425v2) | `threat` | [security](../research/security.md) | Grounds `K-INV-12` scrubs and taint persistence against stored prompt injection. |
| [`2612.36688v1`](https://arxiv.org/abs/2612.36688v1) | `baseline` | [security](../research/security.md) | Grounds authenticated delegation and bounded just-in-time grant verification. |
