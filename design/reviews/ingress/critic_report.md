# Stage 7 Critic Review Report — `design/ingress.md`

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** `2026-12-31`
* **Version:** `0.0.1`
* **Status:** Resolved (Converged in `design/ingress.md`)
* **Standard:** ASD-STE100 Issue 9
* **Target:** [design/ingress.md](../../ingress.md)

---

## Design Critique (`egm-design`)

Verdict: **Reject as drafted** (`11` Blocker, `8` Major, `4` Nit).

### Design Blockers

1. **`OAuthTokenVault` vs `srx-proxy` custody boundary & respawn loss (`L154`, `L307`):** `srx-mcp` builds `srx-sandbox` with `default-features = false`, and `remote.rs` spawns `srx-proxy` as a child process. In-memory `OAuthTokenVault` either breaks custody in `srx-mcp` or loses tokens on `ProxyChild::drop()`.
2. **Hardcoded `OAUTH_TOKEN_ENDPOINT_ALLOWLIST`, missing RFC 8707 `resource=` on refresh, split-write crash, unlocked `lock_dir` (`L154`, `L323`, `L363`):** Only 4 providers hardcoded; `post_grant` omits `resource=`; separate `refresh_ref`/`access_ref` writes brick single-use RFC 9700 tokens on crash; no canonical `0700` `lock_dir`; raw `scope` string keys; missing `RFC 9207` `iss` and single-use `state`.
3. **`RFC 9728` metadata spoofing, `Host`/URI mismatch, missing `GET`/SSE channel, duplicate JSON keys, dummy `[0u8; 32]` Cedar (`L107-109`, `L152-155`, `L327`):** Hardcoded `127.0.0.1` mismatches `localhost`/`[::1]`; origin-only `meta.resource` allows path confusion; `precheck_oauth_json_depth` does not reject duplicate JSON keys; unauthenticated `GET` shares `MAX_CONNECTIONS = 16`; zero `srx-proxy` auth receipt on JWKS/introspection; `http.rs` returns `405` on `GET` (no SSE for reverse-RPCs); `inbound.rs:58-60` uses dummy `[0u8; 32]` Cedar engine.
4. **`bot_grant_consumption` vs `scheduled_grants` cross-DB split-brain & TOCTOU double-spend (`L45`, `L176-183`, `L229-252`):** No cross-DB atomic transaction across `srx-bots.db` and `srx-kernel.db`, no `delivery_key` dedupe in `srx-kernel.db`, missing `profile_slug`, no two-phase `reserve_micro_usd`/`settle_micro_usd`.
5. **`bot_edge_endpoints.key_ref` tampering, missing RPC auth, underspecified Ed25519 profile (`L163-174`, `L189`, `L276-278`):** Unconstrained `key_ref`; zero Cedar/biometric gate on `CMD_EDGE_ENDPOINT_UPSERT`/`DELETE`; allows `ed25519 -> hmac_sha256` downgrade; no Ed25519 domain prefix or nonce `.` ban.
6. **`ScheduledGrantV1` omits `dep_class`, lacks `issuer_pubkey` trust anchor, lacks repo/tool-schema binding, and loses precision on `i64` ns in RFC 8785 JCS (`L195-199`, `L229-252`):** IEEE-754 doubles round Unix ns timestamps (~256 ns loss); missing `schema_version`, `grant_kind`, `repo_root_hash`, `max_action_risk`, `model_allowlist`, `allowed_endpoint_ids`; missing SQL `CHECK` bounds.
7. **`max_usd_per_day_micro` unenforceable (`L198`, `L244-246`):** Zero `day_utc` bucket column or child daily-spend table in `KERNEL_V22`.
8. **`revocation_epoch` has no global monotonic floor or `BEFORE UPDATE` trigger (`L196`, `L240-241`, `L297`):** No `grant_revocation_state` table, no `CMD_GRANT_REVOKE_ALL`, no trigger blocking `revoked_ns -> NULL` or counter decrements.
9. **`allow_head_drift = 1` hijack, dirty-tree blindspot, inverted `sandbox_tier` wording (`L197-198`, `L234-235`, `L247-248`):** `Tier1MicroVm` > `Tier2OsSandbox` > `Tier3WorktreeOnly`; no `CHECK` constraints; no tighter-intersection rule with workspace/`OrgMdm`; no clean-worktree check.
10. **Cedar `inv-sched-1..5` gaps (`L200-222`):** Missing `permit` rule (default deny), zero principal restrictions, missing `MintScheduledGrant`/`RevokeScheduledGrant` (`inv-4`, `inv-8`, `inv-9`), missing `inv-3b` taint, opaque fail-open booleans, and confused-deputy trap on inner tool calls.
11. **`FF-037` supply chain (`L123-127`, `L260-264`, `L325`):** Non-existent `crlState == Good` (live enum is `Fresh | Stale | UnboundLocal`); `DEFAULT_TRINITY_TUF_ROOT_JSON` has `threshold: 1`; `updater.rs` is `ocpatch-v1` only; `--ignore-scripts` bypassed by `pip`/`uv`/`cargo`/`brew`/config files; post-install `bin-locks.toml` TOFU + check-then-exec race + wrapper-only hashing misses `node_modules`/`site-packages`.

### Design Majors

12. Missing `SocketPlane::Admin`, grant reserve/settle IPC, catalog install RPCs, and idempotent `CMD_RUN_CREATE`/`CMD_TASK_CREATE` in `drain.rs`.
13. Underspecified MCP reverse-RPC guards (`McpSampling`/`McpElicitation` Cedar actions, zero parent context, spend cap, URL-mode airgap block).
14. Replay window mismatch (`60..=86400` vs `PROVIDER_MAX_SKEW_SECS = 300` vs `14 d`), missing `max_future_skew_secs`, unscrubbed `cas/*.enc` writes.
15. Bypassable `MAX_SDLC_HOP_COUNT = 2` (caller-supplied `hop_count`, lookup by `external_id` not `origin_trace_id`) and unauthenticated `author_trust_rank`.
16. `bot_edge_endpoints` lacks routing selector and `profile_slug`/`enabled = 0` default.
17. `jiff` gate lacks DST gap/overlap disambiguation, Windows/OS `tzdb` strategy, and UTC-midnight daily-cap rule.
18. `srx_scheduled_grant_v1` missing from `audit_db.rs::normalize_ext_jcs` and `routine.rs::emit_bot_audit` allowlists.
19. FMEA misstates `srx-bots.db` backup as `rusqlite::backup::Backup` (live code uses raw `read_to_end`/`write_all`) and omits highest-RPN failures.

### Design Nits

20. `sandbox_tier >= Tier2` wording inversion. 21. `*_micro_usd` vs `*_micro` drift. 22. Minor citation drifts (`baseline.cedar:105-123` vs `106-124`, `IF NOT EXISTS`, `allows_tofu_auto_pin`, `threshold: 1`). 23. Split `LOCK_WAIT_TIMEOUT` from `HTTP_GRANT_TIMEOUT` in `oauth_refresh.rs`.

---

## Structural Validation (`egm-structural`)

Passed: standardized header (`Version: 0.0.1`), valid relative links (18/18), heading hierarchy, fenced blocks, balanced tables, Mermaid syntax, all 6 required analytical frameworks, `design/README.md` registration, clickable arXiv links.

* **🟡 Major (4):** (1) `ScheduledGrantV1` vs SQL column naming mismatch; (2) workstream structural asymmetry (WS1/WS4 lack contracts; WS4 lacks Alternative); (3) `features/catalog.yaml` registers `design/ingress.md` only under `self-hosted-bots-and-webhooks` (`maturity: built_today`); (4) incomplete Mermaid edges (`Cat` has no incoming trust/witness edge; `Proxy --> Mcp` is one-way).
* **🟢 Nit (7):** unconstrained `TEXT` columns; footer/Research Evidence Base 4-column drift vs `design/updater.md`; missing `srx:sync` markers; `[ ]` inside Mermaid label; plain-text existing file citations; glossary omissions; minor formatting nits.

---

## Technical Copy Editing — ASD-STE100 Issue 9 (`egm-style`)

Clean: zero contractions, zero forbidden filler verbs (`utilize`, `leverage`, `ensure`), valid headers/frameworks/Mermaid.

* **🔴 Blocker (7):** L119/198 vs L244-245/300 identifier drift (`*_micro_usd` vs `*_micro`); L86 (>20w, `pinning`); L257 (>20w, `seam`, `beside`); L258 (>20w, two instructions, `activating`); L268 (passive, `disjoint`); L386 (four instructions, `wire`/`gate`); L392 (>20w, `covering`).
* **🟡 Major (39):** `-ing` verb forms outside `TN`, noun clusters `> 3` words, two-instruction procedural sentences, informal phrasing (`Bump`, `Wire`, `Ship`, `zero-DB`, `raw daemon setups`), and terminology drift (`turns` vs `runs`, `edges` vs `dependencies`, `witness hold` vs `witness age-gate`).
* **🟢 Nit (27):** title `(v0.2.0)` vs `Version: 0.0.1`, numeral `0` vs `zero`, `beside`, `fires`, `clears`, `resurrects`, `Grounds`, glossary additions (`mint`, `ScheduledGrantV1`, `LoopbackHttpServer`, `ServedToolGate`, `OAuthTokenVault`, `WebhookVerifier`, `ExternalAcpExecutor`, `DNS-rebinding`).
