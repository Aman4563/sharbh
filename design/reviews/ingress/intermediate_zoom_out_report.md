# Stage 8 Intermediate Zoom Out Report — `design/ingress.md`

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** `2026-12-31`
* **Version:** `0.0.1`
* **Status:** Resolved (Converged in `design/ingress.md`)
* **Standard:** ASD-STE100 Issue 9
* **Target:** [design/ingress.md](../../ingress.md)

---

## Altitude Check (Post-Wave 1, Option B Decision)

The operator chose **Option B**: keep all four workstreams inside [design/ingress.md](../../ingress.md) and converge every blocker and major in place. Stage 8 verified the planned Option B mitigations against the live worktree (`8bff8f1b2`) and imposed the guardrails below so convergence removes bloat and contradictions instead of adding them.

### 🔴 Blockers Caught and Guardrails Applied

1. **Cedar rule interactions (`inv-5a`, `inv-3b`, `inv-8`, `inv-9`):**
   * Do not add `ExecuteScheduledAutomation` unconditionally to `inv-5a` (breaks offline `AirgapLocal` local cron); enforce `AirgapLocal` safety in `inv-sched-4` only.
   * Do not add `ExecuteScheduledAutomation` blindly to `inv-3b` (breaks webhook-triggered grants); isolate webhook payloads as read-only tainted CAS inputs (`CaMeL`).
   * Execute scheduled runs explicitly as `Srx::Worker` (`workerKind == "ScheduledGrantRunner"`), so `inv-9` (`Srx::Agent` only) stays clear and covers `MintScheduledGrant` / `RevokeScheduledGrant` on `Agent`.
   * Keep `inv-8` hardware biometric requirement on `MintScheduledGrant` only; keep `RevokeScheduledGrant` frictionless for authenticated `User` or verified non-`TvKiosk` `Peer`.
   * Use sidecar `ScheduledGrantPolicyContext` (matching `TaskEnvPolicyContext` and `HavoPolicyContext`) instead of inflating global `SecurityContext`.
2. **Duplicate reservation table and `L4` opcode leakage:**
   * `srx-kernel.db` already has `NonRewindable` `spend_reservations` (`ddl.rs:1917-1932`) and `schema_meta` (`ddl.rs:1471-1474`). Reuse `spend_reservations` (`reservation_kind = 'grant'`, additive `grant_id`, unique index) and `schema_meta` (`'srx.grant_revocation_epoch'`) instead of adding two redundant tables. Result: `KERNEL_V22` adds only `2` new `NonRewindable` tables (`94 -> 96`).
   * Remove `0x014C..=0x014F` upward `L4` references from `srxd`; keep `0x0148..=0x014D` strictly `L0` `ScheduledGrant` RPCs (folding revoke-all into `GrantRevokeReq` on `0x014A`).
3. **`FF-037` dual cooldowns, bundle limits, and TUF root mismatch:**
   * Use **one** cooldown clock: `DEFAULT_MIN_RELEASE_AGE_SECS = 7 * 86_400` (`7 d`) passed into `WitnessAgeGateInput.min_age_secs` using `selected_witness_ns`.
   * Reuse `DEFAULT_RELEASE_TUF_ROOT_JSON` (`root.threshold: 2` of 3, `targets.cli_catalog` at `threshold: 1` matching `os_release`).
   * Define a CLI-specific bundle cap (`MAX_CLI_BUNDLE_FILES = 16_384`, `MAX_CLI_BUNDLE_BYTES = 512 MiB`) instead of plugin `MAX_BUNDLE_FILES = 1_024`.
   * Increment `BIN_LOCKS_SCHEMA_VERSION` (`1 -> 2`) for optional tree digests and use staging swaps before deleting `0500` prior trees.

### 🟡 Majors Caught and Guardrails Applied

4. **Drop duplicate inbound/outbound OAuth paths:** Keep `OAuthTokenVault` and `oauth_refresh.rs` strictly inside `srx-proxy` (`--oauth-refresh-stdin`). Do not add `srx-proxy --oauth-jwks-sync` in `v0.2.0`. Make inbound `/mcp` bearer-token default with explicit opt-in offline Ed25519 capability tokens.
5. **Keep `srx-bots` free of `srx-sandbox`:** Delegate `hmac_sha256` `key_ref` lookup to `srx-proxy` (or narrow env/file secret ref validated with `srx_policy::parse_broker_secret_ref`).
6. **Single canonical binary signing format for `ScheduledGrantV1`:** Zero dual JCS + binary signer. Restrict RFC 8785 JCS strictly to `audit_events.ext_jcs` (`"srx_scheduled_grant_v1"`, `<= 2048 B`).
7. **Stage `FF-037` catalog honestly:** Implement schema and install pipeline against the `4` live `AcpCliKind` targets first; keep the remaining `27` entries as declarative catalog slots. Keep `srx-sys` minimal `L0`.
8. **Defer `jiff` out of `srx` CLI:** Keep `ADR-0044` fail-paused diagnostic for named IANA zones in `v0.2.0` and keep daily spend caps strictly on UTC days (`now_ns / 86_400_000_000_000`).

### 🟢 Nits Caught

9. Extend existing `srx-kernel/src/mcp_wire.rs` `McpServerReverseMethod` + `evaluate_server_reverse_rpc` instead of specifying a second gate.
10. Align all baseline citations (`8bff8f1b2`, `ProtoVersion::CURRENT = { major: 1, minor: 1 }`, `ConfigLayer::TrustedRepoHead`, `create_pre_v2_backup` raw copy, `PluginCrlState::{Fresh, Stale, UnboundLocal}`, embedded `rusqlite`).
11. Fold `revoke-all` into `GrantRevokeReq` on `0x014A`.
12. Drop `bot_grant_consumption` completely from `srx-bots.db` v3 so `srx-kernel.db` stays the sole financial ledger.
