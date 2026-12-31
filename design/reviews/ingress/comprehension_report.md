# Stage 6 Comprehension Test Report — `design/ingress.md`

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** `2026-12-31`
* **Version:** `0.0.1`
* **Status:** Resolved (Converged in `design/ingress.md`)
* **Standard:** ASD-STE100 Issue 9
* **Target:** [design/ingress.md](../../ingress.md)

---

## 1. Plain-language paraphrase of what the document proposes and why (as you understand it from this file alone).

Sharbh `v0.1.0` supports safe local solo workflows, and this draft RFC defines four deferred external-automation features for `v0.2.0` without adding a 45th Track A crate, introducing Track B dependencies, modifying the frozen 7-table `srx-audit.db` (`user_version = 1`), adding SQLite to `srx-relay`, or linking HTTP, TLS, NATS, or SQL drivers into `srxd`, `srx-kernel`, `srx-store`, `srx-proto`, `srx-vcs`, or default `srx-mcp`. First, it adds OAuth 2.1 discovery (`RFC 9728`), audience binding (`RFC 8707`), `PKCE S256` refresh token rotation (`RFC 9700`), and policy-gated reverse-RPCs for HTTP MCP servers while keeping TLS and token custody inside `srx-proxy`. Second, it retires the earlier `edge-bots.db` placeholder and upgrades the existing per-profile `srx-bots.db` from schema v2 to v3 with webhook endpoint bindings (`bot_edge_endpoints`), grant spend links (`bot_grant_consumption`), and an `Ed25519` signature verifier alongside `HMAC-SHA256`. Third, it introduces human- or biometric-signed `ScheduledGrantV1` tokens and a new `ExecuteScheduledAutomation` Cedar action backed by a `NonRewindable` SQLite table (`scheduled_grants` in `KERNEL_V22`) so bounded unattended runs work without weakening existing `inv-3e` rules on `DispatchPlanTask`. Fourth, it adds an opt-in, signed catalog of 31 external CLI/ACP tools (`ManagedCliCatalog`, `FF-037`) gated by a 72-hour witness age-gate (`FF-170`), `DSSE`/`TUF` signatures, `crlState` checks, `--ignore-scripts`, `AirgapLocal` blocking, `bin-locks.toml` SHA-256 pinning, and `Tier2OsSandbox` execution. Everything is negotiated via `EXT_TAG_CAP_EXT_V2` token `EXT_CAP_EDGE_INGRESS_V1` and opcodes `0x0148..=0x014F`, allocating zero new `CapFlags` bits.

## 2. Plain-language paraphrase of the step-by-step implementation plan (as you understand it from this file alone).

The plan has four sequential phases. In Phase 0, the author adds `ADR-0046`, updates `specs/kernel.md`, `specs/proto.md`, and `specs/sandbox.md`, and audits the pure-Rust `jiff` timezone crate in `deny.toml` while measuring its stripped binary size impact. In Phase 1, five crates implement contracts, policies, and schemas: `srx-proto` adds `EXT_CAP_EDGE_INGRESS_V1` and opcodes `0x0148..=0x014F` with DTOs; `srx-kernel` adds `ScheduledGrantV1`, its signature verifier, and `ScheduledGrantReceiptExtV1`; `srx-policy` adds `ExecuteScheduledAutomation`, four `SecurityContext` fields, and `inv-sched-1..5`; `srx-store` adds `KERNEL_V22` (table 95, `NonRewindable` `scheduled_grants`) and `"srx_scheduled_grant_v1"` validation in `audit_db.rs`; and `srx-bots` migrates `srx-bots.db` v2 to v3 and adds the `Ed25519` verifier profile. In Phase 2, `srx-mcp` and `srx-sandbox` add `RFC 9728`/`RFC 8707` handling, `OAuthTokenVault` wiring into `remote.rs`, and reverse-RPC gating; `srx-agent` and `srx-sys` implement `ManagedCliCatalog` (31 targets), the 72-hour witness check, `DSSE`/`TUF`, `--ignore-scripts`, `AirgapLocal` blocking, and `bin-locks.toml` pinning; and `srxd` and `srx` wire opcode handlers and `srx grant`, `srx edge`, and `srx cli-catalog` CLI commands. In Phase 3, external test suites verify OAuth rejection paths, `Ed25519` webhook replay and `K-INV-12` scrubbing, `NonRewindable` grant persistence across `HolisticCheckpoint` rollback, `inv-sched-1..5` denials, and `WITNESS_AGE_HOLD` enforcement.

---

## Comprehension Findings

### 🔴 Blocker

1. **Missing webhook-to-grant binding and cross-DB atomicity (`L115`, `L163-183`, `L229-252`, `L297`, `L382`):** `bot_edge_endpoints` stores `rule_id`, not `grant_id`, and `bot_grant_consumption` (`srx-bots.db`) duplicates `scheduled_grants` (`srx-kernel.db`) with no reconciliation, authority rule, or reserve/settle lifecycle.
2. **Loopback `resource_metadata` URL returned to external client (`L107-109`, `L137-139`, `L152`):** Returns `http://127.0.0.1:<port>/.well-known/oauth-protected-resource` to an external client with no explanation of whether `srx-proxy` rewrites it or only local clients call `/mcp`.
3. **Contradiction between `VerifiedArtifact` and `UntrustedExternal` (`L27`, `L115`, `L190`):** Ranks 1–3 of `TrustRank` are undefined; unclear how one webhook carries both `author_trust_rank >= VerifiedArtifact` and `UntrustedExternal`.
4. **Replay window vs `14 d` `BlindMailbox` retention (`L23`, `L171`, `L189`):** Unstated whether replay window (`300 s`, max `24 h`) is checked at relay ingestion or drain time.
5. **Unenforceable daily budget, missing Cedar `permit` rule, undefined context evaluators (`L198`, `L200-223`, `L243-246`):** No day-bucket column for `max_usd_per_day_micro`; five `forbid` rules with zero `permit`; undefined formulas for `scheduledGrant*` booleans.
6. **`ScheduledGrantV1` vs SQL schema mismatches (`L195-199`, `L233-251`, `L297`):** `issuer_key_id` vs `issuer_pubkey`, `*_micro_usd` vs `*_micro`, `dep_class` omitted from signed list, undefined `revocation_epoch` counter comparison, missing TTL/`sandbox_tier` SQL checks.
7. **Core referenced concepts undefined in this file:** `inv-3e`/`DispatchPlanTask`, `inv-8`, witness/highest-assurance precedence, 3-state `crlState`, `TrustedSdlcTriggerRule`, and `ServedToolGate`.

### 🟡 Major

1. Undefined Sharbh-specific terms (`Track A/B`, `L4`/profile, `srx-proxy` vs `srx-sandbox`, `srx-sys` role, `User`/`Peer`/`TvKiosk`, `Lane::Control`/`Serial`, `ext_jcs`, `Sharbh Hub`, `Tier 1` tests, `ADR-0035` Wave 1B, `jiff` fail-paused UX, `GRANT_TIMEOUT` naming, `local_automations`, `inbox_events`, `srx-vcs`, `ADR-0006`, `Scoped Detail Blobs`).
2. Missing wire/crypto/edge specs (Ed25519 encoding/headers, `key_ref` format, `hop_count` carrier/integrity, `MAX_JSONRPC_FRAME_BYTES` value, `K-INV-12` redact vs reject, missing `FF-037` install opcode, `LIST` returning `NOT_FOUND`, `--ignore-scripts` for non-npm ecosystems, headless Linux keychain fallback, `EXT_CAP_EDGE_INGRESS_V1` negotiation fallback, `srx-mcp` -> `srx-proxy` transport).
3. Plan/policy/diagram gaps (Phase 1/2 omit `TrustedSdlcTriggerRule` and `srx-bots` runtime wiring; unintroduced symbols `ScheduledGrantReceiptExtV1`, `audit_db.rs`, `precheck_oauth_json_depth`, CLI flags; ambiguous `inv-sched-5`; incomplete Mermaid edges).

### 🟢 Nit

1. Title `(v0.2.0)` vs `Version: 0.0.1`; orphaned `TrustedRepoHead`; `HolisticCheckpoint` table count `94` vs `95`; unexplained "no `IF NOT EXISTS`"; unexpanded acronyms; skipped `0x0147`; implicit `983040` == `960 KiB`; unnamed `srx-bots.db` v2 tables; ambiguous `cargo tree` wording; unexplained `cargo xtask gui wall`; terse `rusqlite::backup::Backup`; unexplained `31` catalog count; minor context omissions.
