# ADR-0046: Edge Ingress, ScheduledGrantV1, and Managed CLI Catalog

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** `2026-12-31`
* **Scope:** `KERNEL_V22_DDL` (`95` tables), `EXT_CAP_EDGE_INGRESS_V1`, `EDGE_INGRESS_RANGE` (`0x0148..=0x014F`), `srx_scheduled_grant_v1` audit `ext_jcs`, `inv-sched-1..5`, `srx-bots.db` v3, `RFC 9728`/`RFC 8707` custody boundary, `FF-037` `ManagedCliCatalog`, and `jiff` timezone gate (`srx-proto`, `srx-kernel`, `srx-policy`, `srx-store`, `srx-bots`, `srx-mcp`, `srx-sandbox`, `srx-agent`, `srx-sys`, `srxd`, `srx`)

## Context

Solo `v0.1.0` shipped local workflow parity under [ADR-0044](./0044-multica.md) and HAVO attention metrics under [ADR-0045](./0045-attention.md). Four external automation gaps remained for `v0.2.0`:

* `LoopbackHttpServer` accepted static bearer tokens only, and `remote.rs` lacked `OAuthTokenVault` wiring.
* `srx-bots.db` v2 lacked persisted per-endpoint `Ed25519` or `HMAC-SHA256` webhook bindings and grant spend records.
* `local_automations` stayed limited to `Draft` rows because `inv-3e` blocks non-human `DispatchPlanTask`.
* `FF-037` lacked a signed catalog of external BYO-subscription CLI targets with a `72 h` witness age-gate.

All changes must stay inside the `44` frozen Track A crates (`Apache-2.0` only). Sharbh adds zero new Track A crates, zero Track B edges, zero TLS in `srxd`, zero SQLite in `srx-relay`, and zero changes to frozen `srx-audit.db` (`user_version = 1`, `7` tables, `14` triggers).

See [design/ingress.md](../design/ingress.md) for the full design, threat model, and rollout plan.

## Decision

1. **Scheduled Grants (`ScheduledGrantV1`, `inv-sched-1..5`):** Add Ed25519-signed `ScheduledGrantV1` under domain `"srx.scheduled_grant.v1\0"` in `srx-kernel`. Keep both `inv-3e` rules intact on `DispatchPlanTask`. Add Cedar action `ExecuteScheduledAutomation`, four `SecurityContext` booleans (`scheduledGrantValid`, `scheduledGrantRevoked`, `scheduledGrantBudgetOk`, `scheduledGrantAirgapSafe`), and five forbid rules (`inv-sched-1..5`) in `srx-policy`.
2. **Storage (`KERNEL_V22_DDL`, `95` tables):** Add one `STRICT` `NonRewindable` table `scheduled_grants` (`KERNEL_V22_USER_VERSION = 22`, `KERNEL_V22_TABLE_COUNT = 95`). A `HolisticCheckpoint` rollback keeps revoked grants, `runs_used`, and `spent_micro_usd` intact. Store audit entries under `"srx_scheduled_grant_v1"` (`<= 2048` bytes) inside frozen 7-table `srx-audit.db` (`user_version = 1`).
3. **Bot Webhooks (`srx-bots.db` v3):** Retire the early `edge-bots.db` placeholder name. Migrate per-profile `srx-bots.db` from `v2` to `v3` (`BOT_STATE_SCHEMA_VERSION = 3`) in one transaction. Add `bot_edge_endpoints` and `bot_grant_consumption` beside existing replay and DLQ tables. Add an `Ed25519` verifier profile over `timestamp || "." || nonce || "." || body` with `14 d` durable replay retention and `K-INV-12` DLQ scrubs.
4. **Wire Surface (`EXT_CAP_EDGE_INGRESS_V1`):** Negotiate `"edge_ingress_v1"` inside `EXT_TAG_CAP_EXT_V2` (`0x0009`) with zero new `CapFlags` bits. Bits `52..=63` stay free. Reserve disjoint range `0x0148..=0x014F` (`EDGE_INGRESS_RANGE_START..=EDGE_INGRESS_RANGE_END`).
5. **OAuth 2.1 HTTP MCP Custody:** Keep TLS, `PKCE S256` refresh, and token custody inside `srx-proxy` (`srx-sandbox`). Keep `srx-mcp` at `default = []` with zero TLS crates. Serve `RFC 9728` metadata (`<= 64 KiB`) and check `RFC 8707` audience on loopback `/mcp`.
6. **Managed CLI Catalog (`FF-037`):** Define a pure-Rust opt-in catalog (`enabled_by_opt_in = false`) of `31` external BYO-subscription `Interop` targets. Enforce a `72 h` witness age-gate (`FF-170`), `DSSE`/`TUF` verification, `crlState == Good`, `--ignore-scripts`, `AirgapLocal` download blocks, and `bin-locks.toml` SHA-256 pinning inside `Tier2OsSandbox`.
7. **Timezone Gate (`jiff`):** Audit pure-Rust `jiff` (`MIT OR Unlicense`, allowed by `deny.toml`) and measure stripped `srx` and idle `srxd` deltas before enabling named IANA cron zones. Keep the fail-paused diagnostic until that gate passes.

## Consequences

* Pre-authorized background runs execute under time-boxed, budget-capped, revocation-safe grants without weakening `inv-3e`.
* `srx-store` keeps `#![forbid(unsafe_code)]` and zero dependency on `srx-policy`.
* `srxd`, `srx-kernel`, `srx-store`, `srx-proto`, `srx-vcs`, and default `srx-mcp` link zero TLS, HTTP, NATS, or SQL drivers.
* `srx-relay` stays free of SQLite (`BlindMailbox` slab only).
* Track A stays at `44` crates with `ProtoVersion { major: 1, minor: 0 }` and frozen `srx_mobile.h`.

## Verification

* `cargo test -p srx-proto -p srx-kernel -p srx-policy -p srx-store -p srx-bots`
* `cargo clippy -p srx-proto -p srx-kernel -p srx-policy -p srx-store -p srx-bots --all-targets --no-deps -- -D warnings`
* `cargo tree --no-default-features -p srxd -p srx-kernel -p srx-store -p srx-proto -p srx-vcs`

## Research Evidence Base

| Paper | Relation | Domain | Application in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds strict `Cedar` schema validation for `inv-3e` and `inv-sched-1..5`. |
| [`10.1145/3796519`](https://doi.org/10.1145/3796519) | `threat` | [security](../research/security.md) | Catalogs MCP transport, OAuth token, and reverse-RPC attack paths. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Grounds `CaMeL` provenance isolation and `UntrustedExternal` webhook taint tags. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Grounds capability-scoped `ScheduledGrantV1` tokens instead of string prompts. |
| [`2606.04425v2`](https://arxiv.org/abs/2606.04425v2) | `threat` | [security](../research/security.md) | Grounds `K-INV-12` scrubs and taint persistence against stored prompt injection. |
