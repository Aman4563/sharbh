# Consolidated EGM Goldfish Review Report — `design/ingress.md`

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** `2026-12-31`
* **Version:** `0.0.1`
* **Status:** Accepted Review Record (Zero Open Blockers)
* **Standard:** ASD-STE100 Issue 9
* **Target:** [design/ingress.md](../../ingress.md)

---

## Stage Reports

* **Stage 5 (Initial Zoom Out and TRIZ Catalyst):** [zoom_out_report.md](./zoom_out_report.md)
* **Stage 6 (Comprehension Test):** [comprehension_report.md](./comprehension_report.md)
* **Stage 7 (Critic Review — Design, Structural, Style):** [critic_report.md](./critic_report.md)
* **Stage 8 (Intermediate Zoom Out, Option B Guardrails):** [intermediate_zoom_out_report.md](./intermediate_zoom_out_report.md)
* **Stage 9 (Implementation Readiness and Codebase Details):** [implementation_readiness_report.md](./implementation_readiness_report.md)

---

## Traceability Matrix and Resolution Summary

The operator selected **Option B**: retain all four workstreams inside [design/ingress.md](../../ingress.md) and converge every blocker and major finding in place against live `origin/main` (`8bff8f1b2`).

| Priority | Theme | Source Stages | Resolution in `design/ingress.md` |
| :--- | :--- | :--- | :--- |
| 🔴 Blocker | `OAuthTokenVault` custody wall, `oauth_refresh.rs` hardcoded 4 URLs, missing `resource=`, split-write crash, unlocked `lock_dir`, `srx_kernel` dep mismatch | Stage 5, 6, 7, 9, Re-audit | Kept `OAuthTokenVault` strictly inside `srx-proxy` (`--oauth-refresh-stdin`). Extended `OAuthRefreshRequest`/`RefreshRecord` with `resource_uri`, canonical `0700` `lock_dir`, atomic single keychain write, `LOCK_WAIT_TIMEOUT = 5 s` (`EX_TEMPFAIL` `75`), and `<state_dir>/oauth-issuers.json`. Used `srx_policy::parse_json_no_duplicate_keys`. |
| 🔴 Blocker | `LoopbackHttpServer` auth-before-routing, `405` on `GET`, dummy `[0u8; 32]` Cedar, `McpServerReverseMethod` mismatch | Stage 5, 6, 7, 9, Re-audit | Split `fn check_origin_and_auth` (`http.rs:386`, call `:336`) into `check_host_and_origin` + `check_bearer_auth` (`MAX_METADATA_CONNECTIONS = 4`). Added opt-in offline Ed25519 capability tokens, live Cedar snapshot, `allow_resource_subscriptions` on `McpReverseRpcPolicy`, and `McpSampling`/`McpElicitation` actions. |
| 🔴 Blocker | `L0`/`L4` wall on `srxd`, `srx-bots.db` `bot_grant_consumption` split-brain, `BlindMailbox` routing/arrival skew, `srx-proxy` HMAC secret custody | Stage 5, 6, 7, 8, 9, Re-audit | Kept `srx-bots.db` v3 strictly `L4` (`srx bots endpoint`), retained `bot_profile_spend`, dropped `bot_grant_consumption`. Added `bot_trigger_rules` (`spend_cap_micro_usd >= 1`) + `bot_edge_endpoints`, capability-URL `edge-ingress.json` manifest + arrival attestation (`relay_arrival_utc_ns`), `srx-proxy --hmac-verify-stdin`, `Ed25519` domain prefix, and `MAX(hop_count)` on `find_sdlc_cursor_by_origin_trace`. |
| 🔴 Blocker | `ScheduledGrantV1` JCS `i64` drift, missing DDL fields, `PublicAllowlist` enum bug, unenforceable daily cap, `now_ns` spoofing, Cedar `base-permit-safe-defaults` fail-open | Stage 5, 6, 7, 8, 9, Re-audit | Switched to canonical little-endian binary signing (`u16_le` sorted/deduped slices). Persisted `grant_bytes`, `allowed_endpoint_ids_json`, `model_allowlist_json`, and `max_action_risk`. Fixed `EgressTier` to `'InternetRelay'`. Reused `spend_reservations` (`'grant'`, host `now_ns`) and `schema_meta` (`'srx.grant_revocation_epoch'`), added `scheduled_grant_daily_spend` (`KERNEL_V22`, `96` tables), `trg_scheduled_grants_monotonic`, `ScheduledGrantPolicyContext`, `inv-sched-1..5`, `MintScheduledGrant`, `RevokeScheduledGrant`, and `ScheduledGrantReceiptExtV1` in `audit_events.ext_jcs`. |
| 🔴 Blocker | `FF-037` dual cooldowns, non-existent `crlState == Good`, `updater.rs` confusion, TUF `v1` mutation, `bin-locks.toml` wrapper-only bypass, `srx-sys` creep | Stage 5, 7, 8, 9, Re-audit | Reused `evaluate_cli_update` with one `7 d` clock (`i64::try_from`) via `WitnessAgeGateInput`, `PluginCrlState::Fresh`, TUF root `version: 2` rotation (`targets.cli_catalog` + `verify_cli_catalog_bundle`), dual-track CVE advisories, ecosystem script bans, `MAX_CLI_BUNDLE_FILES = 16_384`, `bin-locks.toml` `v2` (`0500` Merkle tree), and `fexecve` in `srx-sandbox-sys`. |
| 🟡 Major | Stale citations (`78656ed41`, `ProtoVersion { 1, 0 }`, `TrustedRepoHead` path, `create_pre_v2_backup`, embedded `rusqlite`, `srx-mcp` `[features]`) | Stage 5, 7, 8, 9 | Corrected all citations against HEAD `8bff8f1b2` (`ProtoVersion::CURRENT = { 1, 1 }`, `ConfigLayer::TrustedRepoHead`, raw copy replaced by `rusqlite::backup::Backup`, embedded `rusqlite`, zero TLS in `srx-mcp` `[dependencies]`). |
| 🟡 Major | Missing DTO fields, CLI flags, Tier 1 test files, `jiff` bloat, structural asymmetry, and ASD-STE100 issues | Stage 6, 7, 8, 9 | Added `ScheduledGrantDto`, full `srx grant` / `srx bots endpoint` / `srx cli-catalog` flags, `6` Tier 1 test paths with assertions, deferred `jiff` out of `srx` CLI, added Alternative D, `Open Questions`, `Additional Resources`, `Future Improvements`, 5-column `Research Evidence Base`, and standardized `*_micro_usd` names and ASD-STE100 prose. |
| 🟢 Nit | `0x0147` note, `0x0148..=0x014D` `L0` cleanup, glossary additions, Mermaid edges | Stage 6, 7, 8, 9 | Noted `0x0147` reserved; folded revoke-all into `0x014A`; kept `0x0148..=0x014D` strictly `L0`; expanded acronyms and glossary; updated Mermaid topology. |

---

## Re-Audit Closure

One bounded re-audit pass (`egm-design`, `egm-codebase-details`, `egm-implementation-readiness`) ran on the Option B converged draft and surfaced 13 concrete micro-gaps (`'PublicAllowlist'` vs `'InternetRelay'`, `inv-sched-5` fail-open under `base-permit-safe-defaults`, worker `now_ns`, `grant_bytes`/endpoints/models/risk DDL columns, `srx_policy::parse_json_no_duplicate_keys`, `oauth-issuers.json`, `srx-proxy --hmac-verify-stdin`, `bot_profile_spend` retention, `spend_reservations` table-swap DDL, `McpControlMethod` vs `McpServerReverseMethod`, `RefreshRecord` v1->v2 schema, `edge-ingress.json` manifest, TUF root `v2` rotation, `fexecve` in `srx-sandbox-sys`, `find_sdlc_cursor_by_origin_trace` `MAX(hop_count)`, `http.rs:386`, and `i64::try_from`). Every item was applied cleanly in the final convergence edit pass on [design/ingress.md](../../ingress.md). Zero open blockers remain.
