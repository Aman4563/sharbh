# Stage 9 Implementation Readiness and Codebase Details Report — `design/ingress.md`

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** `2026-12-31`
* **Version:** `0.0.1`
* **Status:** Resolved (Converged in `design/ingress.md`)
* **Standard:** ASD-STE100 Issue 9
* **Target:** [design/ingress.md](../../ingress.md)

---

## Implementation Readiness (`egm-implementation-readiness`)

Verdict: **Not ready to implement Phases 0–3 without independent design decisions.**

### Readiness Blockers

1. **Missing DTO definitions, wire encoding, error codes, and `SocketPlane`/lane rules for `0x0148..=0x014F`:** Zero field types/bounds; unspecified `postcard` vs `serde_json` body (`#![no_std]` + `alloc`); unspecified `EXT_CAP_EDGE_INGRESS_V1` negotiation rejection; no `SocketPlane::Admin` restriction; `Lane::Control` (`CONTROL_LANE_PERMITS = 4`) permits mint/revoke races; `srxd` cannot depend on `srx-bots` or `srx-agent`.
2. **Ambiguous `ScheduledGrantV1` canonical signing bytes, schema mismatches, and missing `issuer_key_id` trust root:** No Rust struct, no exact signature preimage, `*_micro_usd` vs `*_micro`, `dep_class` missing from signed fields, `issuer_key_id` vs `issuer_pubkey` with no key-resolution store, undefined `revocation_epoch` scope, missing TTL SQL checks.
3. **Missing daily spend bucket and atomic reservation/refund semantics:** No `day_utc` / `spent_today_micro_usd` column or child table; no reserve/settle/refund state machine.
4. **Incomplete `srx-bots.db` v2 -> v3 migration and unworkable cross-DB `bot_grant_consumption` reconciliation:** Missing `v0` fresh-init DDL, `v1->v2->v3` chaining, `.pre-v3.bak` rules, cross-DB crash recovery, `key_ref` schemes, trigger-rule storage table, and endpoint routing key.
5. **Unspecified `LoopbackHttpServer` endpoints, token validation mode, error statuses, and `remote.rs` refresh handshake:** `http.rs` runs auth before path routing and allows only `POST, DELETE`; `oauth.rs` rejects `AirgapLocal` and `localhost`/`127.0.0.1`; unchosen offline JWT vs RFC 7662 introspection; missing `401`/`403` `WWW-Authenticate` matrix; missing `srx-mcp` <-> `srx-proxy` OAuth refresh IPC and `lock_dir`.
6. **Missing `ManagedCliCatalog` schema, TUF role key, witness config, `crlState` contradiction, per-ecosystem install flags, and CLI syntax:** No catalog schema or `31`-entry list; `srx-policy::hub` lacks `cli_catalog` role; no witness quorum/endpoint config; `crlState == Good` contradicts `Fresh | Stale | UnboundLocal`; missing non-npm flags; missing `srx grant`/`srx edge`/`srx cli-catalog` flags; missing install/pin opcode.
7. **Missing Tier 1 test file paths, crate targets, and pass/fail assertions.**

### Readiness Majors

* **M-1:** No Cedar `permit` rule for `ExecuteScheduledAutomation`, missing `appliesTo`, missing `Mint`/`Revoke` actions, inconsistent `inv-sched-5` vs `inv-4`.
* **M-2:** Missing `srx-audit.db` target table (`audit_events` vs `compute_receipts`), `AuditCategory` variant, and `ScheduledGrantReceiptExtV1` struct.
* **M-3:** Missing `Ed25519` webhook HTTP header names, encoding, key rotation, and timestamp units.
* **M-4:** Missing `jiff` target crate, feature flags, and size delta threshold.
* **M-5:** `ProtoVersion { major: 1, minor: 0 }` contradicts live `PROTO_MINOR = 1`.

### Readiness Nits

* **N-1:** `crates/srx-sys` has no scoped work in Phase 2 item 10.
* **N-2:** Unexplained gap at opcode `0x0147`.
* **N-3:** Missing explicit edits for `adr/0046-<slug>.md`, `adr/README.md`, `ddl.rs`, `partitions.rs`, `rpc_lanes.rs`, and `srx-proxy` flags.

---

## Codebase Details Audit (`egm-codebase-details`, HEAD `8bff8f1b2`)

### Verified Clean
* Opcodes `0x0148..=0x014F` disjoint (`0x0140..=0x0146` Multica, `0x0147` free).
* `EXT_TAG_CAP_EXT_V2 = 0x0009` and `"edge_ingress_v1"` disjoint; `CapFlags` bits `0..=51` confirmed.
* `BOT_STATE_SCHEMA_VERSION = 2`, 9-provider `ALLOWED_WEBHOOK_PROVIDERS`, 8 tables in `BOT_STATE_DDL`, `DEFAULT_REPLAY_WINDOW_SECS = 300`, `MAILBOX_REPLAY_RETENTION_SECS = 1_209_600`, `MAX_DRAIN_ASSEMBLED_BYTES = 960 * 1024`, `MAX_SDLC_HOP_COUNT = 2`.
* `KERNEL_V21_USER_VERSION = 21`, `KERNEL_V21_TABLE_COUNT = 94`, `KERNEL_TABLE_PARTITIONS` = 94 tables, `srx-audit.db` frozen at `user_version = 1` (`7` tables, `14` triggers), `#![forbid(unsafe_code)]` in `srx-store/src/lib.rs:1`.
* `srx-kernel::MicroUsd(pub u64)`, `ADR-0045` latest (`ADR-0046` free), `jiff` absent from workspace `Cargo.toml` and `deny.toml`.

### Codebase Blockers

1. **`ProtoVersion::CURRENT` mismatch:** `ingress.md` says `{ major: 1, minor: 0 }`; live `crates/srx-proto/src/version.rs:9-12` is `PROTO_MAJOR = 1; PROTO_MINOR = 1`.
2. **`TrustedRepoHead` misattributed:** Lives as `ConfigLayer::TrustedRepoHead = 2` in `crates/srx-proto/src/policy.rs`, not in `crates/srx-kernel/src/tasks.rs`.

### Codebase Majors

3. **Stale baseline (`78656ed41` vs `8bff8f1b2`), omitted `srx-mcp/src/dial.rs` (`srx-mcp remote`), and existing reverse-RPC gate:** `srx-kernel/src/mcp_wire.rs` already implements `McpServerReverseMethod` (`ElicitationCreate`, `SamplingCreateMessage`, `RootsList`), `McpReverseRpcPolicy`, and `evaluate_server_reverse_rpc`. Missing pieces are `resources/subscribe` and runtime wiring. `listen.rs` binds directly with `--token-file` (no `srx-proxy` wrapper).
4. **`ext_jcs` target table & `append_idempotent` mismatch:** `srx_finops_v1`/`srx_context_receipt_v1` live on `compute_receipts.ext_jcs`; `audit_events.ext_jcs` precedent is `"srx_havo_v1"` (`2048 B`). Must specify table, `append_idempotent`, and `AuditCategory`.
5. **`OAuthTokenVault` storage claim & feature wall:** `srx-mcp` links `srx-sandbox` with `default-features = false` (no `oauth_refresh`). `OAuthTokenVault` is in-memory `BTreeMap`; `GRANT_TIMEOUT` is private in `oauth_refresh.rs:33`; `OAUTH_TOKEN_ENDPOINT_ALLOWLIST` is hardcoded to 4 URLs; `srx-proxy --oauth-refresh-stdin` already exists.
6. **Misattributed `72 h` witness age-gate, `crlState`, and `srx-sys` boundary:** `DEFAULT_AGE_GATE_SECS = 72 * 3600`, `WitnessAgeGateInput`, and `evaluate_witness_age_gate` live in `crates/srx-kernel/src/plugin/manifest.rs` (not `srx-policy::hub` or `updater.rs`). `updater.rs` is `ocpatch-v1` only. `PluginCrlState` is in `srx-proto`. `srx-sys` is minimal `L0` with zero `srx-policy`/`srx-sandbox` deps.
7. **`inv-8` does not cover grant minting & sidecar `PolicyContext` pattern omitted:** `inv-8-peer-biometric-required` matches 11 closed actions only. Recent policy additions use sidecar structs (`TaskEnvPolicyContext`, `UpdateReleasePolicyContext`, `HavoPolicyContext`).
8. **`record_webhook_dlq` never stores payload bytes & `precheck_oauth_json_depth` is private:** `record_webhook_dlq` stores only `SHA-256(payload)` and redacts `reason`. `precheck_oauth_json_depth` is private inside `oauth.rs:29`.

### Codebase Nits

9. `srx-mcp/Cargo.toml` has no `[features]` table. 10. `srxd`/`srx-store` link embedded `rusqlite` (say zero remote SQL drivers). 11. `create_pre_v2_backup` uses raw file copy, not `rusqlite::backup::Backup`. 12. `PROVIDER_MAX_SKEW_SECS = 300` clamps non-`Srx` profiles. 13. `LoopbackHttpServer::respond` runs auth before path routing (`http.rs:336-350`). 14. `local_automations` already has `timezone`, `last_scheduled_utc_ns`, `max_usd_per_day_micro_usd` (`KERNEL_V20_DDL`). 15. Transitive `Cargo.lock` check for `jiff` not runnable in read-only subagent without grep.
