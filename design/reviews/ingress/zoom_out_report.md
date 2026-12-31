# Stage 5 Zoom Out and TRIZ Review Report — `design/ingress.md`

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** `2026-12-31`
* **Version:** `0.0.1`
* **Status:** Resolved (Converged in `design/ingress.md`)
* **Standard:** ASD-STE100 Issue 9
* **Target:** [design/ingress.md](../../ingress.md)

---

## Zoom Out Summary (`egm-zoom-out`)

Verdict: **Do not implement as drafted.** The RFC bundles four unrelated workstreams plus a `jiff` audit, violates its own `srx-proxy` token-custody wall and `ADR-0034` `L0`–`L4` crate wall, duplicates existing `srx-bots` and `srx-agent` primitives, and carries ungrounded scope (`31`-CLI registry, loopback JWKS/introspection).

### Zoom Out Blockers

1. **Workstream 1 violates `srx-proxy` token custody and over-engineers loopback `srx-mcp listen`:**
   * `srx-mcp/Cargo.toml:26` builds `srx-sandbox` with `default-features = false`, so `oauth_refresh` (`#[cfg(feature = "proxy")]`) is not compiled into `srx-mcp`.
   * `OAuthTokenVault` (`crates/srx-sandbox/src/oauth.rs:584`) stores plaintext `Zeroizing<String>` tokens in memory; putting it in `remote.rs` breaks the `srx-proxy` custody wall. `srx-proxy` already exposes `--oauth-refresh-stdin` (`crates/srx-sandbox/src/bin/srx_proxy.rs:120`).
   * `LoopbackHttpServer` (`crates/srx-mcp/src/http.rs`) is loopback-only plain HTTP already protected by `Host`/`Origin` checks, a `0600` 256-bit bearer token, constant-time SHA-256 compare, and `ServedToolGate`. `oauth.rs` explicitly rejects loopback HTTPS and `AirgapLocal`.
   * Diagram depicts `srx-proxy` as an inbound TLS reverse proxy; `proxy_server.rs` is an outbound `ScopedReverseProxy`.
2. **`srxd` (`L0`) cannot host `CMD_EDGE_ENDPOINT_*` (`0x014C..=0x014E`) or `CMD_CLI_CATALOG_STATUS` (`0x014F`) under `ADR-0034`:**
   * `crates/srxd/Cargo.toml` has zero dependency on `srx-bots` (`L4`), `srx-mcp`, or `srx-agent`. `L0` must not depend upward on `L4`.
   * `srx-bots.db` is owned solely by `srx-bots` (`L4`, `design/bots.md`). Extend `srx bots` instead of routing `srx-bots.db` through `srxd`.
3. **Workstream 3 splits spend/precondition state across two SQLite databases and omits daily-cap storage:**
   * `srx-bots.db` v2 already has `bot_gate_preconditions` and `bot_profile_spend`.
   * Creating both `bot_grant_consumption` (`srx-bots.db` v3) and `scheduled_grants` (`srx-kernel.db` `KERNEL_V22`) introduces dual ledgers with zero 2PC.
   * `scheduled_grants` declares `max_usd_per_day_micro` with zero `day_utc` bucket or daily-spend table.
   * `inv-sched-1..5` omits principal restrictions and `inv-8` minting rules.
4. **Workstream 4 (`FF-037` 31-CLI registry) reinvents existing code and silently weakens the release cooldown:**
   * `crates/srx-agent/src/providers.rs:13, 169-282` already defines `CliUpdatePolicy`, `CliReleaseCandidate`, `CliUpdateVerdict`, and `evaluate_cli_update` with `DEFAULT_MIN_RELEASE_AGE_SECS = 7 * 86_400` (`7 d`, not `72 h`).
   * `crates/srx-agent/src/acp_worker.rs:30-40` defines `AcpCliKind` (4 targets: `Claude`, `Codex`, `Gemini`, `OpenCode`).
   * `crates/srx-sandbox/src/bin_locks.rs` implements `BinLockStore` (`bin-locks.toml`, `O_NOFOLLOW`, SHA-256).
   * `DEFAULT_TRINITY_TUF_ROOT_JSON` (`crates/srx-policy/src/hub.rs:42-47`) does not cover CLI catalogs.

### Zoom Out Majors

5. **Bundling 4 unrelated workstreams (+ `jiff`) repeats the anti-pattern `design/multica.md` decomposed.** Consider narrowing `design/ingress.md` to WS2 + WS3 (with WS1 folded into `design/protocols.md` Wave 1B, WS4 into `design/updater.md`/standalone `FF-037`, and `jiff` into a standalone audit PR).
6. **`bot_edge_endpoints` has dangling `rule_id` and skips `srx_policy::parse_broker_secret_ref`.**
7. **Audit `ext_jcs` target table (`audit_events` vs `compute_receipts`) and `merge_namespaced_ext_jcs` are unspecified.**
8. **Stale baseline citations:** HEAD is `8bff8f1b2` (not `78656ed41`); `ProtoVersion::CURRENT` is `{ major: 1, minor: 1 }` (not `{ 1, 0 }`); `srxd`/`srx-store` link embedded `rusqlite` (say zero remote SQL drivers); `srx-mcp/Cargo.toml` has no `[features]` section.

### Zoom Out Nits

9. Premature DDL/Cedar in `FeatureRange` while DTO definitions are absent in `DetailedRange`.
10. Field-name drift (`*_micro_usd` vs `*_micro`) and install-time errors on read-only `CMD_CLI_CATALOG_STATUS`.

---

## TRIZ Contradictions and Eliminations (`egm-inventive-catalyst`)

1. **🔴 Blocker — Zero-TLS `srx-mcp`/`srxd` vs. OAuth 2.1 Discovery & JWKS/Introspection:**
   * *Elimination:* For inbound `/mcp`, use locally verified offline **Ed25519 capability tokens** (`aud`, `scope`, `exp`, `jti`) under `AirgapLocal` with zero network hop (and optional background `srx-proxy --oauth-jwks-sync` snapshot for external IdPs). For outbound `remote.rs`, keep `OAuthTokenVault` and `oauth_refresh.rs` strictly inside `srx-proxy` with dynamic operator-pinned issuer allowlists and RFC 8707 `resource=`. Split `check_origin_and_auth` into `check_host_and_origin` + `check_bearer_auth` (skip bearer only on exact `GET /.well-known/oauth-protected-resource`).
2. **🔴 Blocker — Zero-SQLite `srx-relay` (`BlindMailbox`) vs. Webhook Routing, Arrival Timing, and `14 d` Replay:**
   * *Elimination:* Route via capability URL `POST /webhook/v1/<recipient_b32>/<endpoint_id_b32>/<cap_token>` backed by an immutable `0600` ingress manifest on `srx-relay` (zero SQLite). Seal `(raw_headers, raw_body, relay_arrival_utc_ns)` so `srx-bots` checks provider skew against `relay_arrival_utc_ns` (not wake-up `now_secs`) while keeping `bot_webhook_seen` for `14 d`. Unify `drain.rs` dispatch through `bot_edge_endpoints` + `SdlcIngestEngine`.
3. **🔴 Blocker — Preserved `inv-3e` Human Dispatch vs. Autonomous `ScheduledGrantV1` Execution:**
   * *Elimination:* Add `MintScheduledGrant` guarded by `inv-3e`/`inv-4`/`inv-8` (forbid `Agent`, `Worker`, `Plugin`, `TvKiosk`, voice-only). Model `ScheduledGrantV1` as a pre-signed bounded grant attached to a dedicated `Srx::Worker` principal, include `ExecuteScheduledAutomation` in `inv-3b`, `inv-5a`, and `inv-9`, quarantine webhook payloads as read-only tainted CAS inputs (`CaMeL`), and replace binary `allow_head_drift` with `GateDepClass` path-scoped hashes.
4. **🔴 Blocker — `HolisticCheckpoint` & Downgrade Rollback vs. `NonRewindable` `scheduled_grants` and Dual-SQLite Split-Brain:**
   * *Elimination:* Make `srx-kernel.db` (`srxd`, single-writer) the sole authoritative ledger (`scheduled_grants`, `scheduled_grant_reservations`, `scheduled_grant_daily_spend` — all `NonRewindable`). Drop duplicate `spent_micro_usd` from `srx-bots.db::bot_grant_consumption`. Reserve before dispatch in `BEGIN IMMEDIATE` and settle afterward. Add `BEFORE UPDATE` monotonicity triggers and include all 3 tables in `design/updater.md` downgrade replay.
5. **🟡 Major — `FF-037` `72 h` Witness Age-Gate vs. Urgent Security Hotfixes and Offline/Airgap UX:**
   * *Elimination:* Align with `crates/srx-kernel/src/plugin/manifest.rs:124-133` (`WitnessAgeGateInput`). Use dual-track signed advisory policy (routine hold vs expedited multi-signer CVE fix), immediate CRL quarantine (`<= 1 s`), audited `--bypass-age-gate`, and offline `--from-dir` parity.
6. **🟡 Major — Codebase & Spec Contradictions:**
   * Single-binary `bin-locks.toml` vs multi-file npm/PyPI CLIs (use `compute_bundle_merkle_blake3` + `pin_explicit`).
   * Dummy `[0u8; 32]` `CedarPolicyEngine` in `inbound.rs`/`serve.rs` and `inv-5a` deadlock on loopback `CallMcp`.
   * `srx-bots` lacks `srx-sandbox`/`keychain` dependency to resolve `hmac_sha256` `key_ref`.
   * `srx-bots.db` v1->v2 uses raw file copy (`create_pre_v2_backup`), not `rusqlite::backup::Backup`, and uses `IF NOT EXISTS`.
   * `AuditCategory` has no `ScheduledGrant` variant; `normalize_ext_jcs` needs explicit registration.
   * Keep `jiff` out of `srx` CLI (use dynamic OS zoneinfo in `srxd` / optional Windows tzdata pack); keep daily caps fixed to UTC day.
7. **🟢 Nit:** `srx-mcp/Cargo.toml` has no `[features]` section; opcode `0x0147` is skipped without note; keep `#![no_std]` + `alloc` DTOs free of `serde_json::Value`.
