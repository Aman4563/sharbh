# ADR-0044: Multica v0.19.0 Solo v0.1.0 Workflow Parity

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** `2026-12-31`
* **Scope:** Single-node Step Fence, zero-token `Silent Check` Task Wakeups, `Draft` cron merge, `.srx/tasks.toml` environments, `scrub_child_env_allowlist`, `< 150 ms` `srxd` reload, and `"srx_context_receipt_v1"` (`srx-proto`, `srx-sandbox-sys`, `srx-sandbox`, `srx-kernel`, `srx-policy`, `srx-store`, `srx-bots`, `srx-agent`, `srxd`, `srx`)

## Context

Multica `v0.19.0` (`SPDX NOASSERTION`) provides step-fenced runs, silent-check wakeups, per-task port environments, and digest receipts. It also runs unsandboxed processes on raw `$HOME` and requires PostgreSQL.

Sharbh needs those solo workflow controls inside its `44` frozen Track A crates (`Apache-2.0` only, zero Track B dependencies). It must preserve `srx-audit.db` frozen at `user_version = 1` (`7` tables, `14` triggers) and zero HTTP/TLS/NATS/SQL drivers in `srxd`.

See [design/multica.md](../design/multica.md) for the full design, threat model, and phased plan.

## Decision

1. **Single-Node Step Fence (`KERNEL_V20`):** Add `step_seq`, `expected_step`, and `state_blake3` to `plan_exec_links` with `UNIQUE INDEX uq_plan_exec_active_task ON plan_exec_links (task_id) WHERE link_state = 'Active'`. Enforce optional fence fields on `CMD_TASK_UPDATE` (`0x0033`) and `CMD_WORKER_DONE` (`0x0036`), returning `WorkflowStepMoved` on mismatch.
2. **Zero-Token Wakeups and Fixed UTC Hour Caps:** Add `STRICT` tables `wakeup_rules` (`WatermarkMerge`) and `wakeup_windows` (`NonRewindable`), bringing `srx-kernel.db` to `91` tables (`KERNEL_V20_USER_VERSION = 20`). Restrict `v0.1.0` triggers to pure in-process `'file_digest'` and `'task_state'`. Enforce `<= 20` fires per fixed UTC hour per workspace and a 3-pass Loop Breaker logged as `BreakerEvent`.
3. **`Draft`-Only Cron Merge:** Add `timezone`, `last_scheduled_utc_ns`, and `max_usd_per_day_micro_usd` to `local_automations`. Support `UTC` and fixed `±HH:MM` offsets only in `v0.1.0` (pause named IANA zones). Collapse missed ticks into one `Draft` row inside `inbox_events` (`source = 'LocalTimer'`, `disposition = 'AwaitingApproval'`) per `inv-3e`.
4. **Per-Task Environments and Env Allowlist:** Parse `[env.*]` blocks in `srx-kernel::tasks` from `TrustedRepoHead` with digest-bound Trust Card approvals. Lease `1..=10` distinct ports in `20000..=29999` (`<= 100` host-wide) with safe-Rust TCP bind checks and `owner_pid`/`ttl_secs` leak columns on `worktree_ports`. Add `scrub_child_env_allowlist` and `"SRX_TOKEN_"` prefix blocking in `srx-sandbox-sys`. Add `StartTaskEnvironment` to `srx.cedarschema` and `baseline.cedar`.
5. **Wire Surface (`CapFlags::WORKFLOW_PARITY_V1 = 1 << 51`):** Register `7` opcodes (`0x0140..=0x0146`) on `Lane::Control` (`CMD_DAEMON_DRAIN_RELOAD`) and `Lane::Serial` (the other `6`). Add `EXT_TAG_TRACE_CTX` (`0x0001`) to `SWARM_TRACE_KNOWN_TAGS` and `extract_req_id`.
6. **Reload and Context Receipts:** Add single-flight `< 150 ms` default `srxd` drain-and-restart with `reload_gen` in `schema_meta` and `--force` gate for live in-process PTYs. Define `ContextReceiptExtV1` (`"srx_context_receipt_v1"`, `<= 2048` bytes sub-object cap) in `srx-kernel`, redacted via `K-INV-12` without dropping FinOps rows.

## Consequences

* Stale worker mutations fail closed with `WorkflowStepMoved` inside `BEGIN IMMEDIATE` transactions.
* Delete-and-upsert cycles cannot bypass workspace hourly wakeup caps.
* Unsanboxed `command_exit` triggers, team cluster fencing (`v0.4.0`), confidentiality blobs (`v0.2.0+`), and OAuth 2.1 edge ingress (`v0.2.0`) stay outside solo `v0.1.0`.
* `srx-audit.db` stays frozen at `user_version = 1`, and `srxd` keeps zero HTTP/TLS/NATS/SQL dependencies.

## Research Evidence Base

| Paper | Relation | Domain | Application |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds strict `Cedar` schema checks and `inv-3e` and `StartTaskEnvironment` rules. |
| [`10.1145/2465351.2465386`](https://doi.org/10.1145/2465351.2465386) | `adopt` | [orchestration](../research/orchestration.md) | Grounds optimistic `Step Fence` guards inside single-writer transactions. |
| [`2612.09306v1`](https://arxiv.org/abs/2612.09306v1) | `counterpoint` | [orchestration](../research/orchestration.md) | Bounds wakeup retries with the 3-pass Loop Breaker and fixed UTC hour caps. |
| [`2612.18011v1`](https://arxiv.org/abs/2612.18011v1) | `threat` | [orchestration](../research/orchestration.md) | Grounds atomic `BEGIN IMMEDIATE` updates and `rusqlite::backup::Backup` recovery. |
