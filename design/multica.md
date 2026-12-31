# Multica v0.19.0 Clean-Room Parity Design (Solo v0.1.0 Core)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-31
* **Version:** `0.0.1`
* **Status:** Implemented
* **Standard:** ASD-STE100 Issue 9
* **References:** [Design Index](./README.md) | [Sharbh Concept Brief](./sharbh.md) | [Master Architecture](./architecture.md) | [Release Roadmap](./roadmap.md) | [Swarm Design](./swarm.md) | [Workflows](./workflows.md) | [Outliner Design](./outliner.md) | [Workbench RFC](./workbench.md) | [Code Mode Design](./codemode.md) | [Hardening Design](./hardening.md) | [Settings](./settings.md) | [Multica Dossier](../dossiers/multica/README.md) | [Feature Freeze](../features/freeze.md) | [Kernel Spec](../specs/kernel.md) | [Proto Spec](../specs/proto.md) | [Sandbox Spec](../specs/sandbox.md) | [Compute Spec](../specs/compute.md) | [ADR Index](../adr/README.md) | [Workspace Rules](../AGENTS.md)

---

## Glossary and Local Domain Vocabulary (`TN`)

This table lists shared `.srx/ste-glossary.toml` terms and draft-local Technical Names (`TN`) for this document.

| Term (`TN`) | Symbol or File | Definition |
| :--- | :--- | :--- |
| **Multica** | [dossiers/multica/README.md](../dossiers/multica/README.md) | External Go, Next.js, Electron, and Expo workspace (`v0.19.0`, `SPDX NOASSERTION`). Verdict: `Supersede` under `Apache-2.0`. |
| **Task** | `dag_nodes`, `task_leases`, `plan_exec_links` | Single work item in Sharbh UI and CLI. `Issue` stays an external tracker alias only. |
| **Step Fence** | `plan_exec_links`, `WorkflowStepMoved` | Single-node `(step_seq, expected_step, state_blake3)` guard that stops stale run mutations. |
| **Silent Check** | `wakeup_rules` (`predicate_jcs`) | Pure in-process zero-token Rust predicate (`file_digest` or `task_state`) before any LLM wake. |
| **Loop Breaker** | `wakeup_rules`, `wakeup_windows`, `BreakerEvent` | Guard that pauses a rule after 3 consecutive autonomous runs or at 20 fires per fixed UTC hour per workspace. |
| **Context Receipt** | `compute_receipts.ext_jcs` (`srx-audit.db`) | Scrubbed `<= 2 KiB` BLAKE3 sub-object under `"srx_context_receipt_v1"` beside `"srx_finops_v1"` (`FinOpsExtV1`). |
| **HolisticCheckpoint** | `holistic_checkpoints` | Recorded worktree and SQLite recovery point for task rollback. |
| **AirgapLocal** | `EgressTier` | Default offline network mode that permits local loopback traffic only. |
| **TrustedRepoHead** | `WorkspaceTrustStore` (`tasks.rs`) | Committed repository state that the user approves with an **Environment Trust Card** digest before task commands run. |
| **Track A / Track B** | `Cargo.toml`, `./shulni`, `./prangri` | Track A holds `44` pure-Rust Sharbh crates (`38` `v0.1.0` + `3` `v0.2.0` + `0` `v0.3.0` + `3` `v0.4.0`). Track B holds excluded submodules (`Shulni` language, `Prangri` GUI). |
| **inv-3e** | `crates/srx-policy/policies/baseline.cedar:105-123` | Two `forbid` rules on `DispatchPlanTask`: `inv-3e-plan-dispatch-non-human` bans `Agent`, `Worker`, and `Plugin` always; `inv-3e-plan-dispatch-receipt` bans all principals when `!context.declassified`. |
| **K-INV-12** | `LinearSecretMatcher` (`srx-policy`) | Linear-time invariant for secret scans that Sharbh runs before receipts or documents store text. |
| **MicroUsd** | `srx_kernel::MicroUsd` | Currency unit (`1_000_000 = $1.00`). |
| **TN / JCS** | `.srx/ste-glossary.toml` / RFC 8785 | Technical Name exempt from noun-cluster rules / JSON Canonicalization Scheme. |
| **FF / ADR** | [features/freeze.md](../features/freeze.md), [adr/README.md](../adr/README.md) | Feature-freeze ID / ID for an Architecture Decision Record. |
| **Tier 1 external test** | `crates/*/tests/*.rs` | Integration test that compiles outside the crate unit module against public APIs. |

---

## Scope Split and Disposition Matrix

This revision limits `design/multica.md` to the solo `v0.1.0` Minimum Viable Architecture (MVA). It separates unrelated hygiene debt, duplicate subsystems, and `v0.2.0+` multi-user systems. Strategic market frameworks (`SWOT`, `TCO`, `JTBD`, `GTM`) live in [dossiers/multica/README.md](../dossiers/multica/README.md).

| Disposition | Workstreams | Target Destination |
| :--- | :--- | :--- |
| **Keep in `design/multica.md`** *(Solo `v0.1.0` Core)* | 1. Single-node **Step Fence** (`BLOB(16)` `task_id`, unique active index, `WorkflowStepMoved`).<br>2. **Zero-Token `Silent Check` Task Wakeups** (`file_digest`, `task_state`), **Loop Breaker**, and `Draft` cron merge into `inbox_events`.<br>3. **`.srx/tasks.toml` Per-Task Environments**, dynamic `ports = 1..=10` (`20000..=29999`), raw TCP/HTTP loopback probe, and `scrub_child_env_allowlist`.<br>4. **Controlled `< 150 ms` `srxd` Reload**, queued-run switches, and `"srx_context_receipt_v1"` (`<= 2 KiB`). | Solo `v0.1.0` RFC: `2` small `STRICT` tables, `0` unsafe FFI, `0` freeze breaches, `0` new crates. |
| **Extract to Housekeeping PR** *(Landed on `origin/main`)* | 1. Sync [specs/kernel.md](../specs/kernel.md) to `KERNEL_V19` (`89` tables) (`74da50d17`).<br>2. Reconcile `CapFlags 1 << 31..=50` in `crates/srx-proto/src/version.rs` (`SUMMON_DISPATCH_V1 = 1 << 50`).<br>3. Restore migration backups via safe-Rust `rusqlite::backup::Backup` (`1c3e9456f`).<br>4. Export the typed rewind-partition registry (`89` tables) in `crates/srx-store/src/partitions.rs` (`d24577cb3`).<br>5. Backfill postcard golden discriminant vectors in `crates/srx-mobile/tests/abi_parity.rs` (`fd5d794a9`). | Landed on `origin/main` before Multica feature work. |
| **Drop or Fold into Owners** *(No Duplication)* | 1. Keep `FF-129` (Kanban/List board) in `v0.2.0` per [features/freeze.md](../features/freeze.md) and [workbench.md](./workbench.md).<br>2. Drop `doc_visibility_index`; [outliner.md](./outliner.md) owns `0700` vaults and `graph_pages`.<br>3. Drop unsafe TCP socket scans across 3 OSes, fixed 10-port `20000..=32000` blocks, Win32 `ReplaceFileW` callback, and `srxd.jsonl`.<br>4. Fold 4-CLI `ACP v2`, `ByoOAuthEscrow` refresh safety, and `Swarm Presets` into [workbench.md](./workbench.md), `srx-proxy`, and `plugin.toml`.<br>5. Drop custom `Quick Actions` RPCs; store saved entries in `srx-kit::palette`. | Removed from this RFC. Small deltas land in owner specifications. |
| **Split to `v0.2.0+` / `v0.4.0` RFCs** *(Team and Edge)* | 1. **Team Coordination and Cluster Fence RFC (`v0.4.0`):** `srx-cluster`, NATS KV TTL lease on one backend, Ed25519 `LeaseAttestation`, `CobOp` fork-choice replay, `sync_queue` conflicts, and `srx-collab` CRDT.<br>2. **Multi-User Confidentiality RFC (`v0.2.0+`):** Dual-principal `Cedar`, owner-AEAD `Scoped Detail Blobs`, `confidential_tool_taint`, and `TrustRing` pools.<br>3. **[Edge Ingress and External Automation RFC](./ingress.md) (`v0.2.0`):** OAuth 2.1 HTTP MCP in `srx-mcp`, `srx-bots.db` v3 webhooks (retiring `edge-bots.db`), signed `ScheduledGrant` for `ExecuteScheduledAutomation`, and `FF-037` 31-CLI manifest. | Dedicated security boundary, storage owner, `deny.toml` audit, and milestone per RFC. |

---

## Overview

This document defines clean-room `Apache-2.0` solo `v0.1.0` workflow parity with Multica `v0.19.0`. All changes stay inside the `44` frozen Track A crates (`38` `v0.1.0` + `3` `v0.2.0` + `0` `v0.3.0` + `3` `v0.4.0`) with zero Track B dependencies. Sharbh copies zero code, prompts, templates, or schemas from Multica (`NOASSERTION`).

Multica `v0.19.0` offers step-fenced runs, silent-check wakeups, per-task port environments, and digest receipts. It also runs an unsandboxed daemon process as the user on raw `$HOME` and requires central PostgreSQL. This design builds those solo controls with current Sharbh primitives, `AirgapLocal` defaults, `Cedar`, and `srx-audit.db`.

### Delivery Status

All four phases of the solo `v0.1.0` core are implemented and verified on `origin/main`:

* **Phase 0 (`5b27d31bd`):** Landed `ADR-0044` and updated [specs/kernel.md](../specs/kernel.md), [specs/proto.md](../specs/proto.md), [specs/sandbox.md](../specs/sandbox.md), and [design/settings.md](./settings.md).
* **Phase 1 (`fde974ed0`, `4e8d980a6`, `5c071fdea`, `baf7cf63d`, `4a3251db6`):** Landed `CapFlags::WORKFLOW_PARITY_V1` (`1 << 51`), opcodes `0x0140..=0x0146`, `StartTaskEnvironment` Cedar rules, `scrub_child_env_allowlist`, `TasksManifest` `[env.*]`, `ContextReceiptExtV1`, and `KERNEL_V20` store tables and methods.
* **Phase 2 (`bb0c8d0fc`):** Landed `srx-agent` `K-INV-12` context receipts, `srxd` `workflow_parity` handlers and reload drain, and `srx` CLI commands.
* **Phase 3 (`e63a5fd85`, `5fdb73c09`):** Landed Tier 1 external tests (`env_allowlist.rs` `1/1`, `step_fence_wakeup.rs` `3/3`, `multica_mva_schema.rs` `2/2`, `reload_and_receipts.rs` `4/4`, `context_receipt.rs` `1/1`) and hardened `SilentCheckPredicate`, `TaskEnvConfig`, `scrub_child_env_allowlist`, and `validate_wakeup_predicate`.

---

## The Problem

Four solo workflow gaps remain inside Sharbh `v0.0.1`:

1. **Unfenced task step changes:** `task_leases` tracks worker ownership, not the expected task step or state digest. Stale runs can mutate a task after a user moves it.
2. **No zero-token Task Wakeups or cron timezone state:** `local_automations` (`crates/srx-store/src/ddl.rs:1717-1727`) lacks `timezone`, `last_scheduled_utc_ns`, and `max_usd_per_day_micro_usd`. Closed 5-value `breaker_events.kind` cannot store wakeup loop-breaker trips.
3. **Incomplete per-task environments and allowlist scrub:** `worktree_ports` allows `1024..=65535` (`ddl.rs:1778`) and `PortLeaseRegistry::allocate_port` scans `4100..=65535` (`kernel_db.rs:3951`). Sharbh lacks `.srx/tasks.toml` `[env.*]` blocks and multi-port leases. `scrub_child_env` (`crates/srx-sandbox-sys/src/env.rs`) lacks the `SRX_TOKEN_` prefix block and an allowlist helper.
4. **Slow reload path and absent Context Receipt namespace:** `srxd` lacks a `< 150 ms` drain-and-restart path with `reload_gen` and exit checks for non-PTY workers. `compute_receipts.ext_jcs` lacks a `<= 2 KiB` input digest sub-object beside `"srx_finops_v1"`.

---

## Goals

* **G-1 (Step Fence):** Add monotonic `(step_seq, expected_step, state_blake3)` checks on `plan_exec_links` with one active row per `task_id`. Reject stale mutations on `CMD_TASK_UPDATE` and `CMD_WORKER_DONE` with `WorkflowStepMoved`.
* **G-2 (Task Wakeups and `Draft` Cron):** Add `wakeup_rules` and `wakeup_windows` (`<= 64` active rules per workspace, `<= 20` fires per fixed UTC hour per workspace, 3-pass breaker that Sharbh logs as `BreakerEvent`). Add additive columns on `local_automations`. Keep `v0.1.0` cron `Draft` only via `inbox_events` (`source = 'LocalTimer'`, `disposition = 'AwaitingApproval'`).
* **G-3 (Task Environments and Safe Ports):** Parse `[env.*]` blocks in `crates/srx-kernel/src/tasks.rs` from `TrustedRepoHead`. Lease `1..=10` distinct ports in `20000..=29999` through `PortLeaseRegistry`. Lock `SRX_HOST=127.0.0.1`. Probe loopback ports in safe Rust. Enforce `scrub_child_env_allowlist` and `SRX_TOKEN_`.
* **G-4 (Reload and Context Receipts):** Add `< 150 ms` `srxd` drain-and-restart with `daemon_instance_id`, `reload_gen`, and exit checks for non-PTY workers. Reuse `session_inbox` and `CMD_THREAD_QUEUE_*` for queued-run switches. Write `<= 2 KiB` `"srx_context_receipt_v1"` sub-objects into `compute_receipts.ext_jcs` through `srxd`.
* **G-5 (Minimal Wire Surface):** Request `1` `CapFlags` bit (`WORKFLOW_PARITY_V1`, before central [specs/proto.md](../specs/proto.md) assignment). Register `7` named RPC opcodes (`CMD_DAEMON_DRAIN_RELOAD`, `CMD_WAKEUP_*`, `CMD_AUTOPILOT_EXPLAIN`, `CMD_ENV_CONTROL`).
* **G-6 (Dossier Sync):** Keep [dossiers/multica/README.md](../dossiers/multica/README.md) aligned at `v0.19.0` under `Apache-2.0` only.

---

## Non-Goals

* **NG-1:** Do not add a 45th Track A crate or any dependency on Track B (`./shulni`, `./prangri`).
* **NG-2:** Do not change frozen 7-table `srx-audit.db` (`user_version = 1`), `breaker_events.kind`, or `srx-store` `#![forbid(unsafe_code)]`.
* **NG-3:** Do not link `rustls`, `hyper`, `async-nats`, or SQL drivers into `srxd`, `srx-kernel`, `srx-store`, `srx-proto`, or `srx-vcs`.
* **NG-4:** Do not promote `FF-129` to `v0.1.0`, add `doc_visibility_index`, or restore out-of-process `srx-webview` Gantt charts ([features/freeze.md](../features/freeze.md)).
* **NG-5:** Do not add unsafe TCP socket scanners across 3 OSes, Win32 `ReplaceFileW` callbacks, `execve` that preserves PID, or custom `srxd.jsonl`.
* **NG-6:** Do not include `srx-cluster`, `srx-collab`, `srx-bots` webhooks, OAuth 2.1 HTTP MCP in `srx-relay`, `Scoped Detail Blobs`, `ExecuteScheduledAutomation`, or `FF-037` 31-CLI catalogs.
* **NG-7:** Do not run external CLIs unsandboxed on raw `$HOME`. Do not promote skills outside `TrustRank`, `VerifyLane::Lane0` (deterministic offline verification lane), and `srx-dream` (skill promotion curator).

---

## Open Questions

None. The Phase 0 Housekeeping PR prerequisites landed on `origin/main` (`74da50d17`, `1c3e9456f`, `d24577cb3`, `fd5d794a9`). Candidate assignments on top of `origin/main`:

* Assign `CapFlags::WORKFLOW_PARITY_V1` (candidate `1 << 51`, after live `1 << 50` `SUMMON_DISPATCH_V1` in `crates/srx-proto/src/version.rs:231`) in [specs/proto.md](../specs/proto.md).
* Order the additive Multica migration as candidate `KERNEL_V20` (`91` tables) after live `KERNEL_V19` (`89` tables) documented in [specs/kernel.md](../specs/kernel.md).

---

## Critical User Journeys (CUJs)

### CUJ 1: Single-Node Step Fence (`v0.1.0`)

* **Given:** A developer runs a `Task` with an active `plan_exec_links` record and a `HolisticCheckpoint`.
* **When:** The developer moves the task step while an older worker run stays active.
* **Then:** Sharbh increments `step_seq` and updates `expected_step` and `state_blake3`. The stale run calls `CMD_TASK_UPDATE` or `CMD_WORKER_DONE`, receives `WorkflowStepMoved`, and writes no status update.

### CUJ 2: Zero-Token Task Wakeups, Loop Breaker, and `Draft` Cron (`v0.1.0`)

* **Given:** A developer configures a `Silent Check` rule in `wakeup_rules` and a cron schedule in `local_automations`.
* **When:** No-op events repeat, 3 autonomous runs occur without human input, or the laptop wakes after sleep.
* **Then:** No-op checks spend zero LLM tokens and store skip counts in memory. The 3-pass breaker pauses the rule and logs `audit_events` (`category = 'BreakerEvent'`). Missed cron ticks merge into one `Draft` `inbox_events` row (`source = 'LocalTimer'`, `disposition = 'AwaitingApproval'`).

### CUJ 3: `.srx/tasks.toml` Per-Task Environments and Dynamic Ports (`v0.1.0`)

* **Given:** A repository commits `[env.*]` blocks inside `.srx/tasks.toml` under `TrustedRepoHead`.
* **When:** The developer runs `srx env approve <name>` (Environment Trust Card) and `srx env start <name>`.
* **Then:** Sharbh checks `StartTaskEnvironment` in Cedar, leases `1..=10` distinct ports in `20000..=29999`, pins `SRX_HOST=127.0.0.1`, applies `scrub_child_env_allowlist`, probes loopback readiness, and stops the process tree at TTL.

### CUJ 4: `< 150 ms` `srxd` Reload, Queued-Run Switch, and Context Receipts (`v0.1.0`)

* **Given:** An operator upgrades `srxd` while `srx-agent` turns run and queued prompts wait in `session_inbox`.
* **When:** The operator runs `srx daemon reload --dry-run` and then `srx daemon reload` (with `--force` if active PTYs remain).
* **Then:** `srxd` drains requests up to `150 ms`. It stops non-PTY worker groups and confirms exit. It marks timed-out leases `EndedResumable`, saves incremented `reload_gen`, restarts with a new `daemon_instance_id`, and delivers `<= 2 KiB` `"srx_context_receipt_v1"` records on completed turns. Queued prompts stay in `session_inbox` until `SteerHandle` hands off via `CMD_THREAD_HANDOFF` without duplicate workers.

---

## Technical Plan (Architecture)

All retained components run inside Track A solo crates with `AirgapLocal` as the default network mode. `srxd` keeps its zero-TLS, zero-HTTP, zero-NATS, and zero-SQL-driver boundary.

```mermaid
flowchart LR
    Cli["srx CLI and Clients"] -->|"WORKFLOW_PARITY_V1 (7 opcodes)"| Srxd["srxd Control Plane (under 50 MiB)"]
    Srxd --> Store["srx-store (srx-kernel.db: +2 tables, +columns)"]
    Srxd --> Policy["srx-policy (Cedar inv-3e, StartTaskEnvironment, K-INV-12)"]
    Srxd --> Tasks["srx-kernel tasks.rs (.srx/tasks.toml)"]
    Tasks --> Ports["PortLeaseRegistry (20000..=29999)"]
    Srxd --> Env["srx-sandbox-sys (allowlist and SRX_TOKEN_)"]
    Agent["srx-agent (blake3 digests)"] -->|"worker IPC"| Srxd
    Srxd --> Audit["Frozen 7-Table srx-audit.db (Context Receipt)"]
```

### 1. Storage Delta and Rollback Class

* **Two small `STRICT` tables (`wakeup_rules` and `wakeup_windows`):** `wakeup_rules` holds rule definitions and triage counters (`workspace_id BLOB(16)`, `task_id BLOB(16)` with `ON DELETE CASCADE`). `wakeup_windows` keys fixed UTC hour counters by `(workspace_id, hour_bucket_utc)` where `hour_bucket_utc = now_ns / 3_600_000_000_000`. Checking `wakeup_windows.fire_count < 20` inside `BEGIN IMMEDIATE` removes window skew and blocks `DELETE` + `UPSERT` counter resets.
* **Pure in-process `Silent Check` triggers:** Solo `v0.1.0` supports only `'file_digest'` and `'task_state'` triggers. Defer `'command_exit'` (`CommandExitCode`) to `v0.2.0` so `wakeup_rules` cannot execute arbitrary subprocesses. `srxd` calls `evaluate_wakeup_rules(event: WakeupTriggerEvent)` on file-digest updates and `dag_nodes.state` changes (`0 Hz` idle polling).
* **Step Fence uniqueness and enforcement:** Add `step_seq`, `expected_step`, and `state_blake3` to `plan_exec_links` (`ddl.rs:1849-1865`). Add `UNIQUE INDEX uq_plan_exec_active_task ON plan_exec_links (task_id) WHERE link_state = 'Active'` so one `task_id` has at most one active fence row. Enforce fence fields on `CMD_TASK_UPDATE` (`0x0033`) and `CMD_WORKER_DONE` (`0x0036`); keep `PLAN_MUTATE` (`0x0132`) for `plan_item_id` Markdown edits.
* **Cron `Draft` target and budget clamp:** Add `timezone`, `last_scheduled_utc_ns`, and `max_usd_per_day_micro_usd` to `local_automations` (`ddl.rs:1717-1727`). `dag_nodes.state` (`ddl.rs:1351`) has no `'Draft'` state. `tick_due_schedules` writes a `Draft` row to existing `inbox_events` (`ddl.rs:1454-1466`) with `source = 'LocalTimer'`, `disposition = 'AwaitingApproval'`, `tainted_external = 0`, and `idempotency_key = BLAKE3("srx_cron_v1" || automation_id || scheduled_utc_ns)[..16]`. It ignores `autonomy_mode` and `egress_tier` in `v0.1.0` (clamped to `Draft` only). When sleep causes multiple missed ticks, it collapses them into one `Draft` row for the latest due `scheduled_utc_ns` and updates `last_scheduled_utc_ns` in the same `BEGIN IMMEDIATE` transaction. `max_usd_per_day_micro_usd` applies only once a human approves execution; `Draft` rows cost `0`.
* **Breaker rules and reset authority:** `max_fires = 0` disables rule firing. A "pass" in the 3-pass breaker means one autonomous agent run triggered by the rule without human input. `pass_count` resets to `0` on explicit human input for that `task_id` or audited operator reset (`BreakerEvent`). Deleting a breaker-paused rule logs `BreakerEvent`; re-enabling requires explicit human confirmation. Fire attempt 21 inside one UTC hour returns `RULE_CAP_EXCEEDED`, pauses the firing rule, and blocks workspace wakeup fires until the next UTC hour.
* **No `BEFORE DELETE` triggers and `HolisticCheckpoint` watermark merge:** Keep `wakeup_rules` and `local_automations` deletable. Rewind partition classes use the landed typed registry in `crates/srx-store/src/partitions.rs` (`89` tables). On `HolisticCheckpoint` restore, `srx-store` reads live `MAX(step_seq)`, `local_automations.last_scheduled_utc_ns`, and `wakeup_windows` rows before snapshot swap. After swap, one `BEGIN IMMEDIATE` transaction restores `MAX(live, restored)` watermarks and sets `step_seq = max + 1` before workers resume.
* **Frozen `srx-audit.db` and receipt seam:** `srx-agent` has no `srx-store` dependency. It computes digests with `blake3` (declared in root `Cargo.toml`) and sends `ContextReceiptExtV1` over existing worker IPC to `srxd`. `srxd` calls `AuditStore::append_compute_receipt`, which validates `"srx_context_receipt_v1"` (`<= 2048` bytes for that sub-object only) beside `"srx_finops_v1"` inside the `64 KiB` `MAX_AUDIT_EXT_JCS_BYTES` limit (`audit_db.rs:29`). On a `LinearSecretMatcher` (`K-INV-12`) match, `srxd` omits the optional matched field and increments `redacted_fields`; it never drops the FinOps `compute_receipts` row. Log loop-breaker trips as `audit_events` (`category = 'BreakerEvent'`). Do not modify `breaker_events.kind`.
* **Backup hold citation:** Keep `MIGRATION_BACKUP_HOLD_NS = 24 h` in `crates/srx-store/src/kernel_db.rs:58` (`rusqlite::backup::Backup` restore landed in `1c3e9456f`).

### 2. Per-Task Environments and Safe Port Discovery

* **Reuse `tasks.rs` and digest-bound Trust Card:** Parse `[env.*]` blocks in `crates/srx-kernel/src/tasks.rs` (`TasksManifest`, `FF-152`, `toml`, `#[serde(deny_unknown_fields)]`). Load only from `TrustedRepoHead`. Extend `WorkspaceTrustStore` (`tasks.rs:1341`) with `env_approvals` keyed by `(workspace_id, env_name, manifest_blake3)`. Any edit to `.srx/tasks.toml` invalidates prior approval.
* **Dynamic ports:** Replace single-port random selection with `1..=10` distinct free ports (default `1`) in `20000..=29999`. Avoid Kubernetes NodePorts (`30000..=32767`). Keep `<= 100` leased ports host-wide. Namespace `env_var` values per service (`SRX_<SERVICE>_PORT_0..{n-1}`) so two `[env.*]` services on one worktree do not collide on `UNIQUE (worktree_id, env_var) WHERE released_ns IS NULL`. Run a safe-Rust TCP bind check on `127.0.0.1:<port>` (and `[::1]:<port>` when IPv6 loopback exists) before lease commit. Add `owner_pid` and `ttl_secs` columns (via `ALTER TABLE worktree_ports`) and reap stale leases on daemon startup and tick.
* **Safe-Rust readiness probe:** Leave Linux-only `LoopbackPortScanner` (`crates/srx-sys/src/platform.rs`) untouched. When `ready_path` is `None`, verify TCP connect on `127.0.0.1:<port>`. When `ready_path` is `Some(path)`, validate that `path` starts with `/` and contains no CRLF or `..`. Send a safe-Rust raw `std::net::TcpStream` HTTP/1.0 `GET` (no redirects, `<= 1 s` timeout, `<= 4 KiB` response cap). Treat HTTP `200..=299` as ready. This keeps `srxd` free of HTTP crates.
* **Allowlist and `SRX_TOKEN_`:** Add `scrub_child_env_allowlist` in `crates/srx-sandbox-sys/src/env.rs` and re-export it from `crates/srx-sandbox-sys/src/lib.rs` (and `srx-sandbox` if `srxd` imports through it). Reject any key matched by `is_blocked_env_key`, `FORBIDDEN_TASK_ENV_KEYS` (`tasks.rs:42-92`), `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_TARGET_*_RUNNER`, `HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`, or `SSL_CERT_FILE`. Remove ambient `SRX_PORT*` from the inherited allowlist; inject leased ports through `pinned` only. Point `HOME`, `TMPDIR`, and `TEMP` at the task sandbox directory (document host fallback only when unsandboxed). Validate `extra_allowlist` at parse time: `<= 16` exact ASCII keys (`[A-Z0-9_]`), `<= 64` bytes each, no wildcards, case-insensitive block check on Windows. Add `"SRX_TOKEN_"` to `BLOCKED_PREFIXES` (`_TOKEN` already blocks bare `SRX_TOKEN`).
* **Process cleanup:** Use Linux cgroup v2 and Windows Job Objects. Mark macOS `setpgid` and `NOTE_TRACK` cleanup as `BestEffort`. Emit a `proc_listpids` fallback warning on `NOTE_TRACKERR` because `setsid()` children can escape.

### 3. Daemon Reload, Timezones, and Observability

* **Safe reload (`< 150 ms` target):** Register `CMD_DAEMON_DRAIN_RELOAD` inside `Lane::Control` (`CONTROL_LANE_PERMITS = 4`) with a single-flight guard. Validate the replacement `srxd` binary before drain (`--version` check). Bound `DrainReloadReq.deadline_ms` to `50..=5000` (default `150`). `dry_run: true` leaves `reload_gen` unchanged. Override `SHUTDOWN_DRAIN_BUDGET = 5 s` only for `CMD_DAEMON_DRAIN_RELOAD`. Stop every non-PTY worker group. Confirm group exit before `srxd` sets leases to `EndedResumable`. If any non-PTY worker misses the deadline, abort reload, resume service, and return `DRAIN_DEADLINE_EXCEEDED`. Flush `schema_meta` (`key = 'srxd.reload_gen'`) and batched wakeup skip state (`consecutive_skips`, `last_eval_ns`, `last_decision_code`) before releasing `DbCustodyLock` (wait for abandoned `rt.shutdown_background()` handlers at `srxd/src/main.rs:40` to drop store locks). Release `srxd.lock` and listener socket, then let the `srx` CLI spawn the replacement binary with backoff (`<= 500 ms` total) so Windows `first_pipe_instance(true)` clears cleanly.
* **PTY handover status:** Live `crates/srxd/src/pty_mgr.rs` (`LivePtyManager`) holds PTY sessions in-process. `srx-pty/src/lib.rs` does not export `ReconnectSecret`. Until PTY shims run out-of-process, `srx daemon reload --dry-run` warns when active in-process PTYs will close, and `dry_run: false` requires `--force` (or interactive confirmation) when `active_ptys > 0`.
* **Timezones in solo `v0.1.0`:** Windows lacks `/usr/share/zoneinfo`, and `jiff` is not in `Cargo.toml` or `deny.toml`. Solo `v0.1.0` accepts `UTC` and fixed numeric offsets (`±HH:MM`) with zero new dependency. If a stored `local_automations.timezone` holds an unresolvable named IANA zone, `tick_due_schedules` pauses that schedule with an operator diagnostic rather than running at `UTC` time. Defer full IANA DST evaluation (`jiff`) to `v0.2.0` after `deny.toml` review.
* **Telemetry reuse:** Emit events through `.srxcap` (capture stream) and `TelemetrySink` (no custom `srxd.jsonl`). Propagate `EXT_TAG_TRACE_CTX` (`0x0001`), `EXT_TAG_CAMPAIGN_ID` (`0x0012`), and `EXT_TAG_RUN_ID` (`0x0013`) in envelopes and `audit_events.ext_jcs`. Extend `SWARM_TRACE_KNOWN_TAGS` (`codec.rs:415`) and `extract_req_id` (`server.rs:3626`) to include `0x0001`. Do not duplicate `trace_id` in `0x0010`.

---

## Risks, STRIDE, and FMEA

| Risk / Threat | STRIDE / Severity × Likelihood (RPN) | Mitigation |
| :--- | :--- | :--- |
| Stale worker overwrites moved task | Tampering / `4 × 3 (12)` | `plan_exec_links` enforces `uq_plan_exec_active_task` plus `(step_seq, expected_step, state_blake3)` inside `BEGIN IMMEDIATE` on `CMD_TASK_UPDATE` and `CMD_WORKER_DONE`; returns `WorkflowStepMoved`. |
| Worktree corruption or dead daemon on reload | Tampering / `5 × 2 (10)` | Pre-validate binary, confirm non-PTY exit, abort with `DRAIN_DEADLINE_EXCEEDED` on timeout, require `--force` if `active_ptys > 0`, flush before releasing `DbCustodyLock`. |
| Wakeup loop drains LLM budget or resets counters | DoS / `4 × 3 (12)` | `wakeup_windows` fixed UTC hour cap (`<= 20` fires per hour per workspace), `<= 64` active rules, `cooldown_secs >= 15`, 3-pass breaker, in-memory skip batches (up to `5 min` loss on `SIGKILL`). |
| Actor denies firing or deleting a breaker-paused rule | Repudiation / `3 × 2 (6)` | Log every breaker pause, reset, and paused-rule delete in append-only `audit_events` (`category = 'BreakerEvent'`). |
| Untrusted `.srx/tasks.toml` edit (TOCTOU) or secret leak | Spoofing, Info Disclosure / `5 × 2 (10)` | Bind Trust Card to `(workspace_id, env_name, manifest_blake3)`, pin `SRX_HOST=127.0.0.1`, check `FORBIDDEN_TASK_ENV_KEYS` + proxy/linker vars, block `SRX_TOKEN_`, drop `command_exit`. |
| `local_automations` violates `inv-3e` human dispatch | Elevation of Privilege / `5 × 2 (10)` | Clamp `local_automations` to `Draft` rows in `inbox_events` (`AwaitingApproval`); defer `ExecuteScheduledAutomation` to `v0.2.0` RFC. |
| `Context Receipt` collides with `FinOpsExtV1` or leaks secrets | Info Disclosure / `4 × 2 (8)` | Cap `"srx_context_receipt_v1"` sub-object at `2048` bytes only; redact optional matched fields via `K-INV-12` without dropping FinOps rows. |
| Non-UTC cron fires at wrong hour on Windows | Availability / `3 × 3 (9)` | Support `UTC` and `±HH:MM` only in `v0.1.0`; pause named IANA zones with a diagnostic instead of running in `UTC`. |
| macOS grandchild escapes process group | DoS / `2 × 3 (6)` | Mark macOS cleanup `BestEffort`, run `proc_listpids` fallback on `NOTE_TRACKERR`, reap stale `worktree_ports` via `owner_pid`/`ttl_secs`. |

---

## Alternatives Considered

### Alternative A: Keep 12 Workstreams Across `v0.1.0`–`v0.4.0` in One RFC

* **Pros:** Tracks all Multica `v0.19.0` ideas in a single file.
* **Cons:** Security patches compound into one large RFC across 19 crates that blocks incremental review, pulls `srx-cluster` forward from `v0.4.0`, collides with [codemode.md](./codemode.md), [workbench.md](./workbench.md), and [hardening.md](./hardening.md), and breaches `v0.1.0` freeze.
* **Reason for Rejection:** The author rejected this combined RFC to stay within the `v0.1.0` schedule. Separate `v0.2.0+` and `v0.4.0` RFCs isolate multi-user security boundaries.

### Alternative B: Unsafe TCP Socket-Table Discovery Across 3 OSes and 10-Port Blocks

* **Pros:** Finds development servers that ignore `SRX_PORT*` environment variables.
* **Cons:** Adds unsafe FFI across 3 OSes, misses IPv6 listeners and `setsid()` escapes, overlaps Kubernetes NodePorts (`30000..=32767`), and caps workstations at 10 tasks.
* **Reason for Rejection:** The author rejected unsafe port discovery because Sharbh injects leased `SRX_PORT*` values and probes loopback ports in safe Rust.

### Alternative C: Win32 `ReplaceFileW` Callback in `srx-sandbox-sys`

* **Pros:** Performs an O(1) NTFS metadata swap on Windows.
* **Cons:** Ignores SQLite `-wal`/`-shm` sidecars, fails with `ERROR_FILE_NOT_FOUND` on absent targets, couples storage restore to `srx-sandbox-sys`, and creates dual durability paths.
* **Reason for Rejection:** The author rejected the callback and chose transactional SQLite DDL in safe Rust with `rusqlite::backup::Backup` inside the Housekeeping PR.

### Alternative D: Separate `wakeup_triage` and `doc_visibility_index` Tables

* **Pros:** Mirrors the database layout of Multica.
* **Cons:** `doc_visibility_index` duplicates the `0700` vault and `graph_pages` in [outliner.md](./outliner.md). Separate `wakeup_rules` and `wakeup_triage` tables add a 1:1 join and omit `workspace_id`.
* **Reason for Rejection:** The author rejected both extra tables. One `wakeup_rules` table holds rule state and triage; tiny `wakeup_windows` enforces atomic workspace-wide UTC hour caps against delete-reset bypasses.

### Alternative E: Custom `srxd.jsonl` Log File and Standalone RPCs for Quick Actions

* **Pros:** Uses dedicated file names and RPC endpoints for Multica workflows.
* **Cons:** Duplicates `.srxcap`, `TelemetrySink`, and `srx-kit::palette`.
* **Reason for Rejection:** The author rejected duplicate subsystems and reused current Sharbh telemetry and palette modules.

### Alternative F: Bundle `jiff` IANA Timezone Database in `v0.1.0`

* **Pros:** Evaluates named IANA zones with DST transitions on Windows in `v0.1.0`.
* **Cons:** Adds a new external crate not yet in `Cargo.toml` or `deny.toml` and increases `srxd` resident size and `srx` binary size before benchmarking.
* **Reason for Rejection:** The author rejected adding `jiff` in `v0.1.0` and chose `UTC` plus fixed `±HH:MM` offsets with fail-paused diagnostics for named zones until `v0.2.0`.

---

## Non-Functional Requirements

### Security and Privacy

* Keep clean-room `Apache-2.0` isolation from Multica (`NOASSERTION`). Copy zero code, prompts, templates, or schemas.
* Preserve `#![forbid(unsafe_code)]` in `crates/srx-store` and zero HTTP, TLS, NATS, or SQL crates in `srxd`, `srx-kernel`, `srx-store`, `srx-proto`, and `srx-vcs`.
* Enforce `baseline.cedar` `inv-3e` (both `forbid` rules) and `StartTaskEnvironment` (`inv-3b`, `inv-4`, `inv-8`, `AirgapLocal` loopback only).
* Keep `TrustRank`, `VerifyLane::Lane0`, and `srx-dream` as the sole skill-promotion path.
* Run `LinearSecretMatcher` (`K-INV-12`) on `"srx_context_receipt_v1"` (redact optional fields) and `.srx/tasks.toml` inputs (fail closed).
* Enforce `scrub_child_env_allowlist`, non-overridable `SRX_HOST=127.0.0.1`, and `"SRX_TOKEN_"` prefix blocking.

### Memory Budgets

* `srxd`: `< 50 MiB` idle RSS.
* `srx-pty`: `< 15 MiB` base RSS (aligned to [roadmap.md](./roadmap.md) `15 MB` ceiling).
* `srx-tui`: `< 30 MiB` RSS at `80×24`.
* `srx-ui` (Desktop): `<= 180 MiB` PSS.

### Binary and Bundle Budgets

* `srx` CLI: `< 15 MiB` stripped binary (`15_728_640` bytes ceiling).
* `srx-web`: `0 B` browser storage and `<= 2.0 MiB` gzip.

### Latency and Rate Bounds

* `srxd` reload drain: `150 ms` default deadline (`50..=5000 ms` range; client reconnect backoff `<= 500 ms`).
* `srx-ui` Desktop Frame 0: `< 100 ms`.
* Wakeup caps: `<= 64` active rules per workspace, `cooldown_secs >= 15`, `<= 20` fires per hour per workspace, `0 Hz` idle probe activity.
* Task environment ports: `0` leased idle, `1..=10` per task inside `20000..=29999`, `<= 100` host-wide.
* `Context Receipt`: `<= 2 KiB` (`MAX_CONTEXT_RECEIPT_EXT_JCS_BYTES = 2048` on the sub-object only).

### Compatibility and Rollback

* Keep `ProtoVersion { major: 1, minor: 0 }`, `ScheduleRecord`, `DiagBundleDto`, and frozen 8-symbol `srx_mobile.h` unchanged.
* Gate new RPCs behind `CapFlags::WORKFLOW_PARITY_V1` (before central assignment in [specs/proto.md](../specs/proto.md); candidate `1 << 51`).
* Keep `srx-audit.db` frozen at `user_version = 1` (`7` tables, `14` triggers).
* Add schema changes as `KERNEL_V20` (`91` tables) on top of live `KERNEL_V19` (`89` tables).

---

## Detailed Implementation Plan

All items target solo `v0.1.0` inside Phases 0–3 (zero `srx-cluster`, `srx-collab`, `srx-relay`, `srx-mobile`, or Win32 `ReplaceFileW` changes).

### Phase 0: Preconditions and Normative Specifications

1. **Housekeeping PR prerequisites (landed on `origin/main`):**
   * Sync [specs/kernel.md](../specs/kernel.md) to `KERNEL_V19` (`89` tables) (`74da50d17`).
   * Reconcile `CapFlags 1 << 31..=50` in `crates/srx-proto/src/version.rs`.
   * Replace Windows `.pre-vN.bak` restore with safe-Rust `rusqlite::backup::Backup` (`1c3e9456f`).
   * Export the typed rewind registry (`89` tables) in `crates/srx-store/src/partitions.rs` (`d24577cb3`).
   * Backfill postcard golden vectors in `crates/srx-mobile/tests/abi_parity.rs` (`fd5d794a9`).
2. **ADR and specifications:** Create `adr/0044-multica.md` (run `cargo xtask docs sync` for [adr/README.md](../adr/README.md)). Update [specs/kernel.md](../specs/kernel.md), [specs/proto.md](../specs/proto.md), and [specs/sandbox.md](../specs/sandbox.md). Add a Multica `v0.19.0` row in [design/settings.md](./settings.md).

### Phase 1: Schema, Wire Protocol, Policy, and Core Contracts

3. **`crates/srx-store/src/{ddl,kernel_db,audit_db,partitions,lib}.rs`:** Add `STRICT` tables `wakeup_rules` and `wakeup_windows` (no `IF NOT EXISTS`) as `KERNEL_V20` (`91` tables). Register both tables in `crates/srx-store/src/partitions.rs`. Add additive columns on `plan_exec_links`, `local_automations`, and `worktree_ports`. Update `LocalAutomationRecord` (`kernel_db.rs:154-164`) and its compile-fix import/parameter in `crates/srx-bots/src/connector.rs:11,322` (no `v0.2.0` bot feature). Keep `ScheduleRecord` unchanged. Enforce `MAX_CONTEXT_RECEIPT_EXT_JCS_BYTES = 2048` on the `"srx_context_receipt_v1"` sub-object only inside `normalize_ext_jcs` (`audit_db.rs:2848`).

```sql
-- Additive columns and task uniqueness on plan_exec_links (ddl.rs:1849-1865):
ALTER TABLE plan_exec_links ADD COLUMN step_seq INTEGER NOT NULL DEFAULT 0 CHECK (step_seq >= 0);
ALTER TABLE plan_exec_links ADD COLUMN expected_step TEXT NULL;
ALTER TABLE plan_exec_links ADD COLUMN state_blake3 BLOB NULL CHECK (state_blake3 IS NULL OR length(state_blake3) = 32);
CREATE UNIQUE INDEX uq_plan_exec_active_task ON plan_exec_links (task_id) WHERE link_state = 'Active';

-- Additive columns on local_automations (ddl.rs:1717-1727):
ALTER TABLE local_automations ADD COLUMN timezone TEXT NULL;
ALTER TABLE local_automations ADD COLUMN last_scheduled_utc_ns INTEGER NULL;
ALTER TABLE local_automations ADD COLUMN max_usd_per_day_micro_usd INTEGER NULL
    CHECK (max_usd_per_day_micro_usd IS NULL OR max_usd_per_day_micro_usd >= 0);

-- Additive leak-reaper columns on worktree_ports (ddl.rs:1775-1783):
ALTER TABLE worktree_ports ADD COLUMN owner_pid INTEGER NULL CHECK (owner_pid IS NULL OR owner_pid > 0);
ALTER TABLE worktree_ports ADD COLUMN ttl_secs INTEGER NULL CHECK (ttl_secs IS NULL OR ttl_secs > 0);

-- Two new STRICT tables (candidate KERNEL_V20, 91 tables total):
CREATE TABLE wakeup_rules (
    wakeup_id          BLOB PRIMARY KEY CHECK (length(wakeup_id) = 16),
    workspace_id       BLOB NOT NULL CHECK (length(workspace_id) = 16), -- logical ID, no parent FK table
    task_id            BLOB NOT NULL CHECK (length(task_id) = 16) REFERENCES dag_nodes(task_id) ON DELETE CASCADE,
    trigger_kind       TEXT NOT NULL CHECK (trigger_kind IN ('file_digest','task_state')),
    predicate_jcs      TEXT NOT NULL,
    max_fires          INTEGER NOT NULL CHECK (max_fires >= 0), -- 0 = disabled
    cooldown_secs      INTEGER NOT NULL CHECK (cooldown_secs >= 15),
    deadline_ns        INTEGER NULL,
    enabled            INTEGER NOT NULL CHECK (enabled IN (0, 1)),
    breaker_paused     INTEGER NOT NULL DEFAULT 0 CHECK (breaker_paused IN (0, 1)),
    last_eval_ns       INTEGER NOT NULL DEFAULT 0,
    last_decision_code TEXT NOT NULL DEFAULT 'NeverRun'
        CHECK (last_decision_code IN ('NeverRun','Disabled','Cooldown','NoMatch','Fired','CapExceeded','BreakerPaused','DeadlinePassed')),
    consecutive_skips  INTEGER NOT NULL DEFAULT 0 CHECK (consecutive_skips >= 0),
    pass_count         INTEGER NOT NULL DEFAULT 0 CHECK (pass_count >= 0),
    next_fire_ns       INTEGER NULL,
    created_ns         INTEGER NOT NULL
) STRICT;

CREATE TABLE wakeup_windows (
    workspace_id    BLOB NOT NULL CHECK (length(workspace_id) = 16),
    hour_bucket_utc INTEGER NOT NULL CHECK (hour_bucket_utc >= 0),
    fire_count      INTEGER NOT NULL CHECK (fire_count BETWEEN 0 AND 20),
    updated_ns      INTEGER NOT NULL,
    PRIMARY KEY (workspace_id, hour_bucket_utc)
) STRICT;

CREATE INDEX idx_wakeup_rules_task_enabled ON wakeup_rules (task_id, enabled);
CREATE INDEX idx_wakeup_rules_next_fire ON wakeup_rules (next_fire_ns) WHERE enabled = 1;
```

4. **`crates/srx-proto/src/{version,daemon_rpc,lib}.rs`:** Register `CapFlags::WORKFLOW_PARITY_V1` (candidate `1 << 51` after central assignment). Re-export all new DTOs (including new `EmptyOk`) in `lib.rs`. Register `7` named opcodes (candidate block `0x0140..=0x0146`, `postcard` `RpcEnvelope` wrapping `serde_json` `body_bytes`, `Lane::Control` for reload and `Lane::Serial` for queries/CRUD):

| Opcode (Candidate) | Constant | Request / Response DTO | Error Codes |
| :--- | :--- | :--- | :--- |
| `0x0140` | `CMD_DAEMON_DRAIN_RELOAD` | `DrainReloadReq { dry_run: bool, deadline_ms: u32 }` / `DrainReloadResp { instance_id: String, reload_gen: u64, active_ptys: u32, resumable_leases: u32, force_required: bool }` | `DRAIN_DEADLINE_EXCEEDED`, `RELOAD_IN_PROGRESS`, `ACTIVE_PTYS_REQUIRE_FORCE` |
| `0x0141` | `CMD_WAKEUP_UPSERT` | `WakeupUpsertReq { wakeup_id: Option<String>, workspace_id: String, task_id: String, trigger_kind: String, predicate_jcs: String, max_fires: u32, cooldown_secs: u32, deadline_ns: Option<i64>, enabled: bool, human_confirmed_reset: bool }` / `WakeupRuleDto` | `RULE_CAP_EXCEEDED`, `INVALID_PREDICATE`, `BREAKER_RESET_REQUIRED` |
| `0x0142` | `CMD_WAKEUP_LIST` | `WakeupListReq { workspace_id: String }` / `Vec<WakeupRuleDto>` | `NOT_FOUND` |
| `0x0143` | `CMD_WAKEUP_DELETE` | `WakeupDeleteReq { wakeup_id: String }` / `EmptyOk` (new DTO) | `NOT_FOUND` |
| `0x0144` | `CMD_WAKEUP_EXPLAIN` | `WakeupExplainReq { wakeup_id: String }` / `WakeupExplainDto { last_decision_code: String, pass_count: u32, workspace_hour_fires: u32, breaker_paused: bool }` | `NOT_FOUND` |
| `0x0145` | `CMD_AUTOPILOT_EXPLAIN` | `AutopilotExplainReq { automation_id: String }` / `AutopilotExplainDto { timezone: Option<String>, last_scheduled_utc_ns: Option<i64>, max_usd_per_day_micro_usd: Option<u64>, draft_only: bool, paused_reason: Option<String> }` | `NOT_FOUND` |
| `0x0146` | `CMD_ENV_CONTROL` | `EnvControlReq { action: EnvAction, workspace_id: String, env_name: Option<String>, manifest_blake3_hex: Option<String> }` / `EnvControlResp` (`EnvAction::{Approve, Start, Stop, List}`) | `UNTRUSTED_MANIFEST`, `PORT_POOL_EXHAUSTED`, `READY_PROBE_FAILED` |

Extend `TaskUpdateReq` (`daemon_rpc.rs:507`) and `WorkerDoneReq` (`daemon_rpc.rs:566`) with optional `#[serde(default)]` fence fields: `expected_step_seq: Option<u64>`, `expected_step: Option<String>`, and `expected_state_blake3: Option<String>`. Return `StepFenceError::WorkflowStepMoved` (`{ task_id, current_step_seq, current_step, current_state_blake3_hex }`) on mismatch. Reuse `CMD_THREAD_QUEUE_*` (`0x00A3..=0x00A4`) and `CMD_THREAD_HANDOFF` (`0x00A5`) for queued-run switches. Propagate `EXT_TAG_TRACE_CTX` (`0x0001`), `EXT_TAG_CAMPAIGN_ID` (`0x0012`), and `EXT_TAG_RUN_ID` (`0x0013`) and do not duplicate `0x0010`. Extend `SWARM_TRACE_KNOWN_TAGS` in `crates/srx-proto/src/codec.rs:415` to include `EXT_TAG_TRACE_CTX` (`0x0001`).

5. **`crates/srx-sandbox-sys/src/{env,lib}.rs`:** Add `"SRX_TOKEN_"` to `BLOCKED_PREFIXES`. Add and re-export `scrub_child_env_allowlist` in `lib.rs` (and `srx-sandbox` if `srxd` imports through it):
   ```rust
   pub fn scrub_child_env_allowlist(
       inherited: &[(String, String)],
       extra_allowlist: &[&str],
       pinned: &[(&str, &str)],
   ) -> Vec<(String, String)>
   ```
   Base 3-OS allowlist: `PATH`, `LANG`, `LC_*`, `TERM`, `TZ`, `NO_COLOR`, `HOME`, `TMPDIR`, Windows `SYSTEMROOT`, `WINDIR`, `TEMP`, and `SRX_HOST` (no ambient `SRX_PORT*`). Reject keys matched by `is_blocked_env_key`, `FORBIDDEN_TASK_ENV_KEYS`, `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_TARGET_*_RUNNER`, `HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`, or `SSL_CERT_FILE` (case-insensitive on Windows). Apply `pinned` (`SRX_HOST=127.0.0.1` and leased `SRX_<SERVICE>_PORT_*`) last.

6. **`crates/srx-kernel/src/{lib,audit,lease,tasks,plan}.rs`:** Re-export new types in `lib.rs`.
   * **`audit.rs`:** Add `ContextReceiptExtV1` (`#[serde(deny_unknown_fields)]`, `schema_ver: 1`, `system_prompt_blake3`, `context_bundle_blake3`, `tool_schema_blake3`, `input_bytes: u64`, `redacted_fields: u32`) and `extract_from_ext_jcs` mirroring `FinOpsExtV1`.
   * **`lease.rs`:** Extend `PortLeaseRegistry` with `allocate_block(worktree_id: &str, service: &str, count: u8, owner_pid: u32, ttl_secs: u64, now_ns: i64)`. Enforce `count` in `1..=10`, range `20000..=29999`, `SRX_<SERVICE>_PORT_0..{n-1}`, TCP bind check, and `<= 100` host-wide.
   * **`plan.rs`:** Add `StepFenceState { step_seq: u64, expected_step: Option<String>, state_blake3: Option<[u8; 32]> }`, canonical `state_blake3` input (`BLAKE3(task_id || step_seq || expected_step || task_status)`), and `KernelError::WorkflowStepMoved`.
   * **`tasks.rs`:** Define `SilentCheckPredicate` AST:
     * `FileDigestEquals { path_rel: String, blake3_hex: String }` (`"kind": "file_digest"`)
     * `TaskStateIn { task_id_hex: String, states: Vec<String> }` (`"kind": "task_state"`)
     Extend `TasksManifest` with `#[serde(default)]` `[env.<name>]`: `command: String`, `args: Vec<String>`, `port_count: u8` (default `1`), `ready_path: Option<String>`, `ttl_secs: u64`, `env_allowlist: Vec<String>` (`<= 16` exact ASCII keys, `<= 64` bytes, no wildcards). Extend `WorkspaceTrustStore` with `env_approvals` keyed by `(workspace_id, env_name, manifest_blake3)`.

7. **`crates/srx-policy/schema/srx.cedarschema`, `crates/srx-policy/policies/baseline.cedar`, and `crates/srx-policy/src/{lib,engine,gate}.rs`:** Add `StartTaskEnvironment` to `srx.cedarschema` alongside `ExecCommand`. Add `baseline.cedar` rules for `StartTaskEnvironment` covering `inv-3b` (taint block), `inv-4` (voice-only block), `inv-8` (peer biometric check), and `AirgapLocal` loopback-only enforcement. Keep both `inv-3e` rules intact for `Draft` cron.

### Phase 2: Runtime Integration (`srx-agent`, `srxd`, `srx`)

8. **`crates/srx-agent/src/{lib,loop_exec}.rs` and `crates/srx-agent/Cargo.toml`:** Add `blake3.workspace = true` to `crates/srx-agent/Cargo.toml` (declared in root `Cargo.toml:148`). In `loop_exec.rs`, compute `ContextReceiptExtV1` digests and pass them over worker IPC to `srxd` (do not depend on `srx-store`). Reuse `SteerHandle` and `session_inbox` for queued-run switches.

9. **`crates/srxd/src/{lib,server,rpc_lanes,pty_mgr}.rs`:**
   * Register `Lane::Control` (with single-flight guard) for `CMD_DAEMON_DRAIN_RELOAD` and `Lane::Serial` for the other `6` opcodes in `rpc_lanes.rs`.
   * Extend `extract_req_id` (`server.rs:3626`) to include `EXT_TAG_TRACE_CTX` (`0x0001`).
   * Add `evaluate_wakeup_rules(event: WakeupTriggerEvent)` for event-driven `'file_digest'` and `'task_state'` checks (`0 Hz` idle).
   * Batch wakeup `consecutive_skips`, `last_eval_ns`, and `last_decision_code` in memory. Flush to SQLite on fire, state change, every `5 min`, or shutdown (note `SIGKILL` can lose up to `5 min` of skip counters).
   * Implement `tick_due_schedules` for `UTC` and `±HH:MM` offsets only; pause unresolvable named IANA zones with a diagnostic.
   * Implement `CMD_DAEMON_DRAIN_RELOAD`: pre-validate replacement binary; override `SHUTDOWN_DRAIN_BUDGET` only for reload; stop non-PTY worker groups; confirm exit before setting leases to `EndedResumable`; return `DRAIN_DEADLINE_EXCEEDED` without releasing locks if timeout expires; flush `schema_meta` (`'srxd.reload_gen'`) and skip state before releasing `DbCustodyLock`; release `srxd.lock` and socket for `srx` CLI relaunch. Warn via `pty_mgr.rs` when in-process PTYs remain open and require `--force` when `dry_run == false`.

10. **`crates/srx/src/{main,client}.rs`:** Add daemon RPC wrappers in `client.rs` and subcommands in `main.rs`:
    * `srx daemon reload [--dry-run] [--force] [--json]` prints `{ instance_id, reload_gen, active_ptys, resumable_leases, force_required }`.
    * `srx wakeup upsert|list|delete|explain <id> [--json]` prints `WakeupRuleDto` or `WakeupExplainDto`.
    * `srx autopilot explain <id> [--json]` prints `AutopilotExplainDto`.
    * `srx dag fence-status <task-id> [--json]` prints `{ task_id, step_seq, expected_step, state_blake3_hex }`.
    * `srx env approve|start|stop|list [name] [--json]` prints `EnvControlResp`.

### Phase 3: Tier 1 External Tests

11. **Add Tier 1 external test suites** (`crates/srx-store/tests/multica_mva_schema.rs`, `crates/srx-sandbox-sys/tests/env_allowlist.rs`, `crates/srx-kernel/tests/step_fence_wakeup.rs`, `crates/srxd/tests/reload_and_receipts.rs`):
    * `wakeup_rules` `BLOB(16)` `ON DELETE CASCADE` foreign keys, `max_fires = 0`, `cooldown_secs >= 15`, and `max_usd_per_day_micro_usd` check.
    * `wakeup_windows` fixed UTC hour `<= 20` fires per hour per workspace cap surviving `DELETE` + `UPSERT`.
    * `SRX_TOKEN_` block, `FORBIDDEN_TASK_ENV_KEYS` / proxy / linker blocks, non-overridable `SRX_HOST=127.0.0.1`, ambient `SRX_PORT*` rejection, and `extra_allowlist` validation.
    * `allocate_block` `20000..=29999` range, multi-service env namespacing, bind-check rejection, and `<= 100` cap.
    * `uq_plan_exec_active_task` uniqueness and `WorkflowStepMoved` on `CMD_TASK_UPDATE` and `CMD_WORKER_DONE`.
    * 3-pass `BreakerEvent`, human reset, `inbox_events` `Draft` cron merge, and named-zone pause diagnostic.
    * `srxd` reload drain, `reload_gen`, `DRAIN_DEADLINE_EXCEEDED` rollback, live-PTY `--force` gate, `srx-agent` receipt IPC, K-INV-12 field redaction, and `"srx_context_receipt_v1"` coexistence with `"srx_finops_v1"`.
    * `srx` CLI JSON output for `daemon reload`, `wakeup`, `autopilot explain`, `dag fence-status`, and `env`.

### Verification Plan

* **Workspace build and compile walls:** Run `cargo check --workspace`. Run `cargo tree --no-default-features -p srxd -p srx-kernel -p srx-store -p srx-proto -p srx-vcs`. Run `cargo tree --all-features -p srxd -p srx-kernel -p srx-store -p srx-proto -p srx-vcs`. Confirm zero `rustls`, `hyper`, `async-nats`, or SQL drivers.
* **License, GUI wall, and validation gates:** Run `cargo deny check --all-features`. Run `cargo xtask gui wall` (verifies zero forbidden GUI deps) and `cargo xtask validate` (workspace invariant checks).
* **Unit and Tier 1 external tests:** Run `cargo test -p srx-sandbox-sys -p srx-store -p srx-proto -p srx-kernel -p srx-policy -p srx-agent -p srx-bots -p srxd -p srx`. Check `>= 80%` line coverage on new modules with `cargo llvm-cov --summary-only`.
* **Static analysis and document checks:** Run `cargo clippy --workspace --all-targets -- -D warnings`. Run `cargo xtask docs check --warnings` (ASD-STE100 and link check) and `cargo xtask design check --strict` (dossier framework gate).
* **Performance checks:** Run workspace release benchmarks on Linux, macOS, and Windows. Confirm `srxd < 50 MiB` idle RSS, `< 150 ms` reload drain, `0 Hz` idle probe activity, and `<= 2 KiB` `Context Receipts`.

---

## Additional Resources

* [multica-ai/multica GitHub Repository](https://github.com/multica-ai/multica)
* [Multica Security Model Documentation](https://github.com/multica-ai/multica/blob/main/apps/docs/content/docs/security-model.mdx)
* [Multica Architecture Documentation](https://github.com/multica-ai/multica/blob/main/apps/docs/content/docs/developers/architecture.mdx)
* [Multica CLI and Daemon Guide](https://github.com/multica-ai/multica/blob/main/CLI_AND_DAEMON.md)
* [Multica Dossier (`v0.19.0`)](../dossiers/multica/README.md)

---

## Future Improvements

* **Team Coordination and Cluster Fence RFC (`v0.4.0`):** Single-backend NATS KV TTL lease, Ed25519 `LeaseAttestation`, `CobOp` fork-choice replay, `sync_queue` conflict partition, and `srx-collab` CRDT documents.
* **Multi-User Confidentiality RFC (`v0.2.0+`):** Dual-principal `Cedar`, owner-AEAD `Scoped Detail Blobs`, `confidential_tool_taint`, and `TrustRing` quota pools.
* **[Edge Ingress and External Automation RFC](./ingress.md) (`v0.2.0`):** OAuth 2.1 HTTP MCP in `srx-mcp`, `srx-bots.db` v3 webhooks (retiring `edge-bots.db`), signed `ScheduledGrant` for `ExecuteScheduledAutomation`, and `FF-037` 31-CLI manifest.
* **Full IANA Timezone Support (`v0.2.0`):** Audit and add pure-Rust `jiff` with DST gap/overlap policy and measured Windows TZDB binary delta.
* **Out-of-process PTY handover:** Move `LivePtyManager` sessions out of `srxd` into `srx-pty` helper processes so live PTYs survive `srxd` reload across all three OSes.

---

## Research Evidence Base

| Paper | Relation | Domain | Application in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds strict `Cedar` schema validation and fail-closed `inv-3e` and `StartTaskEnvironment` rules. |
| [`10.1145/2465351.2465386`](https://doi.org/10.1145/2465351.2465386) | `adopt` | [orchestration](../research/orchestration.md) | Grounds optimistic `Step Fence` guards (`step_seq`, `expected_step`, `state_blake3`) inside single-writer transactions. |
| [`2612.09306v1`](https://arxiv.org/abs/2612.09306v1) | `counterpoint` | [orchestration](../research/orchestration.md) | Bounds automated wakeup retries with the 3-pass `Loop Breaker` and fixed UTC hour caps in `wakeup_windows`. |
| [`2612.18011v1`](https://arxiv.org/abs/2612.18011v1) | `threat` | [orchestration](../research/orchestration.md) | Grounds atomic `BEGIN IMMEDIATE` updates and safe-Rust `rusqlite::backup::Backup` recovery across daemon reloads. |
