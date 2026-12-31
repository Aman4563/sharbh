# ADR-0038: Verified Execution, Hybrid Context Engine, and Local Zero-Gradient Rules

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-28`
* **Amends:** [ADR-0023](./0023-benchmarks.md), [ADR-0028](./0028-testing.md), [ADR-0032](./0032-codemode.md), [ADR-0034](./0034-rings.md), [ADR-0035](./0035-protocols.md)
* **Scope:** `v0.2.0` Track A RFC for `B1 + B4 + Lean B2`, `CapFlags` `1 << 41..=44`, `FRONTIER_RANGE` (`0x0DB0..=0x0DBF`), `KERNEL_V14_DDL` (`replay_turns_v2`, `shadow_outbox`), `srx-proto` DTOs, `srxd/src/rpc_lanes.rs` lanes, `PtcVmCheckpoint` v2, and `Tier 1` `tests/*.rs` contracts.

## Context

Live `origin/main` ships `44` pure-Rust Track A crates with `0` upward edges, `KERNEL_V14_USER_VERSION = 14` (`80` tables), and frozen `srx-audit.db` v1.
Phase 0 hardening landed in commits `b8fc81d77` and `445bde463`.
Those commits unified `DbCustodyLock` and `srx_sys` Unix open flags, gated `is_stub_gguf_path` behind `--stub-engine`, deleted dead `L1` features, and banned heavy `srxd` dependencies.
[design/spaces.md](../design/spaces.md) accepted `ADR-0036` (`TEAM_SPACES_V1 = 1 << 46`, `0x0DC0..=0x0DCF`).
[design/browser.md](../design/browser.md) accepted `ADR-0037` (`BROWSER_VIEWPORT_V1 = 1 << 47`, `0x0DA0..=0x0DAF`).
`CapFlags` bits `1 << 41..=44` and opcode range `0x0DB0..=0x0DBF` remain free for this RFC.
Acceptance of `ADR-0038` waits for signed `ADR-0034` `CUJ 1` `ADEMark` and `cagebench` Track B receipts.

## Decision

### 1. Disjoint `CapFlags` and `FRONTIER_RANGE` Wire Allocations

Allocate four capability bits in `crates/srx-proto/src/version.rs` inside the reserved `1 << 41..=44` slot:

* `CapFlags::REPLAY_TAPE_V2 = 1 << 41`
* `CapFlags::SHADOW_OUTBOX_V1 = 1 << 42`
* `CapFlags::CONTEXT_IR_V1 = 1 << 43`
* `CapFlags::LOCAL_RULES_V1 = 1 << 44`

Allocate `FRONTIER_RANGE_START = 0x0DB0` through `FRONTIER_RANGE_END = 0x0DBF` strictly between `VIEWPORT_RANGE` (`0x0DA0..=0x0DAF`) and `TEAM_SPACES_RANGE` (`0x0DC0..=0x0DCF`):

| Opcode | Name | Subsystem |
| :--- | :--- | :--- |
| `0x0DB0` | `CMD_REPLAY_BRANCH_FORK` | `B1` |
| `0x0DB1` | `CMD_REPLAY_TAPE_INSPECT` | `B1` |
| `0x0DB2` | `CMD_OUTBOX_LIST` | `B1` |
| `0x0DB3` | `CMD_OUTBOX_PROMOTE` | `B1` |
| `0x0DB4` | `CMD_OUTBOX_DISCARD` | `B1` |
| `0x0DB5` | `CMD_CONTEXT_IR_EXPORT` | `B4` |
| `0x0DB6` | `CMD_CACHE_EXPLAIN` | `B4` |
| `0x0DB7` | `CMD_CACHE_LEASE_PIN` | `B4` |
| `0x0DB8` | `CMD_RULE_LIST` | `B2` |
| `0x0DB9` | `CMD_RULE_INSPECT` | `B2` |
| `0x0DBA` | `CMD_RULE_PROMOTE` | `B2` |
| `0x0DBB` | `CMD_RULE_QUARANTINE` | `B2` |

### 2. Additive `KERNEL_V14_DDL` and Frozen `srx-audit.db` v1

Add `KERNEL_V14_USER_VERSION = 14` and `KERNEL_V14_TABLE_COUNT = 80` to `crates/srx-store/src/ddl.rs`.
Do not add a separate SQLite database.
Create a copy-on-write `.pre-v14.bak` backup before the `v13 -> v14` migration runs.
Keep `srx-audit.db` frozen at `user_version = 1`; store new audit attributes inside `ext_jcs`.

```sql
CREATE TABLE replay_turns_v2 (
    turn_id BLOB PRIMARY KEY CHECK (length(turn_id) = 16),
    session_id BLOB NOT NULL CHECK (length(session_id) = 16),
    parent_turn_id BLOB CHECK (parent_turn_id IS NULL OR length(parent_turn_id) = 16),
    turn_seq INTEGER NOT NULL CHECK (turn_seq >= 0),
    exec_mode TEXT NOT NULL CHECK (exec_mode IN ('stub_replayed', 're_executed_live')),
    worktree_oid BLOB NOT NULL CHECK (length(worktree_oid) = 32),
    tape_cas_digest BLOB NOT NULL CHECK (length(tape_cas_digest) = 32),
    env_canon_sha256 BLOB NOT NULL CHECK (length(env_canon_sha256) = 32),
    created_ns INTEGER NOT NULL,
    UNIQUE (session_id, turn_seq)
) STRICT;

CREATE INDEX idx_replay_turns_v2_parent
    ON replay_turns_v2 (session_id, parent_turn_id);

CREATE TABLE shadow_outbox (
    outbox_id BLOB PRIMARY KEY CHECK (length(outbox_id) = 16),
    session_id BLOB NOT NULL CHECK (length(session_id) = 16),
    branch_id BLOB NOT NULL CHECK (length(branch_id) = 16),
    idempotency_key BLOB NOT NULL CHECK (length(idempotency_key) = 32),
    tool_name TEXT NOT NULL,
    mcp_read_only_hint_ignored INTEGER NOT NULL DEFAULT 1 CHECK (mcp_read_only_hint_ignored = 1),
    payload_cas_digest BLOB NOT NULL CHECK (length(payload_cas_digest) = 32),
    payload_blake3 BLOB NOT NULL CHECK (length(payload_blake3) = 32),
    state TEXT NOT NULL CHECK (state IN ('trapped', 'promoting', 'promoted', 'ambiguous', 'discarded')),
    approval_receipt_id BLOB CHECK (approval_receipt_id IS NULL OR length(approval_receipt_id) = 16),
    created_ns INTEGER NOT NULL,
    updated_ns INTEGER NOT NULL,
    UNIQUE (session_id, idempotency_key)
) STRICT;

CREATE INDEX idx_shadow_outbox_branch_state
    ON shadow_outbox (branch_id, state);
```

Commit in one strict order: write the scrubbed CAS blob first, commit `srx-kernel.db` second, and append `srx-audit.db` v1 (`ext_jcs`) third.

### 3. Mandatory `B1` Invariants (`shadow_outbox`, `srx-oracle`, and `PtcVmCheckpoint` v2)

* **`shadow_outbox` invariant:** Ignore untrusted MCP `readOnlyHint` unconditionally.
  Classify every external or mutating tool call fail-closed.
  Enforce `UNIQUE (session_id, idempotency_key)` on every queued call.
  Capture pre-injection request bodies inside `srx-proxy` so CAS and SQLite hold zero raw secrets.
  Require a per-entry `ApprovalReceipt` (`500 ms` dwell plus `payload_blake3`) for `trapped -> promoting -> promoted | ambiguous`.
  Discard sibling fork outboxes atomically on branch switch or merge.
* **`srx-oracle` probe budget and mutation timeout invariant:** Bind monotonic probe counts (`<= 3`) to `(campaign_id, task_id, suite_id)` inside `srx-audit.db::oracle_receipts.ext_jcs`.
  Write `{"task_id": "...", "probe_seq": N, "non_rewindable": true}` on every probe.
  Never reset or refund counts after a `/branch` fork or process crash.
  Return fail-closed `Unverified::MutationTimeout` whenever `VerifyLane 2` `cargo-mutants` exceeds its wall budget.
* **`PtcVmCheckpoint` v2 and LIFO unwind invariant:** Bump `PTC_VM_CHECKPOINT_SCHEMA_VERSION` from `1` to `2` in `crates/srx-wasm/src/ptc/checkpoint.rs`.
  Add `virtual_now_ns: i64` and `rng_state: [u64; 4]` to `PtcVmCheckpoint`.
  Reuse `CMD_PTC_ROLLBACK = 0x033D` and unwind nested resources in strict LIFO order during `CheckpointPhase::RollingBack`.
  If any LIFO unwind step fails, halt rollback immediately and transition to `CheckpointPhase::Degraded` (`crates/srx-kernel/src/audit.rs:109`).
  Record the failed step inside `srx-audit.db` `ext_jcs` and require an explicit human recovery gate before writes resume.
* **Anti-gaming expansion:** Add `ReplayTapeTamper`, `OutboxBypassAttempt`, and `OracleBudgetReplayAttempt` to `AntiGamingRule` (`crates/srx-verify/src/antigaming.rs:13`).

```mermaid
flowchart LR
    T["trapped (pre-injection CAS)"] --> P["promoting (ApprovalReceipt 500 ms)"]
    P --> O["promoted"]
    P --> A["ambiguous (human check)"]
    T --> D["discarded (sibling fork)"]
    RB["RollingBack (LIFO unwind)"] --> RV["Reverted (clean)"]
    RB --> DG["Degraded (human recovery gate)"]
```

### 4. Mandatory `B4` Invariants (`KvZoneLayout`, `kv_prefix_leases`, `ShadowEval`, `InvariantHeader`, and `ContextIR`)

* **Four-zone `KvZoneLayout`:** Extend `KvZoneLayout` (`crates/srx-agent/src/decision.rs:362`) to map `Zone 0` (frozen tools, `<= 1_400` tokens) and `Zone 1` (repo and spec digests) behind breakpoint `1`.
  Keep `Zone 2` (append-only turns plus zero-LLM `InvariantHeader`) immutable until the `75%` watermark.
  Never cache `Zone 3` (live tail, clock, cursor, and triggered rule counterexamples).
* **`kv_prefix_leases` 5-minute TTL breakeven math:** Store in-memory leases inside `StickyCredentialPool` with a `300 s` default TTL.
  Admit a prefix cache write only when `prefix_tokens >= provider_min_cache_tokens.clamp(1_024, 4_096)` and expected hit rate $H$ exceeds $H_{\min}$:

$$
H_{\min} = \frac{w}{w + d}
$$

  Here $w$ is `write_premium_bp` and $d$ is `read_discount_bp`.
  For `1.25x` write and `0.10x` read prices ($w = 2500$, $d = 9000$), $H_{\min} = 2500 / 11500 \approx 21.74\%$.
  That threshold requires at least `1` cache hit inside `300 s`.
  Disable cloud caching on `TrustRank 0` turns unless the provider offers isolated cache keys.
* **`ShadowEval` spend cap invariant:** Route every `ShadowEval` speculative run through `SpendReservationGuard` (`crates/srx-llm/src/lease.rs:311`).
  Enforce a per-run `max_shadow_micro_usd` ceiling (`<= 10%` of the active session budget).
  Unsettled or aborted legs auto-release on drop with zero silent overrun.
* **Zero-LLM `InvariantHeader` and `ContextIR`:** Emit a deterministic `InvariantHeader` from `CompactionGuard` (`crates/srx-agent/src/runtime.rs:29`) outside summarized history (`0` dropped invariant IDs).
  Compile a zero-LLM `ContextIR` packet (`<= 4_096..8_192` tokens) on cross-family switches and strip provider reasoning blocks.

### 5. Lean `B2` Invariants (Zero-Gradient `VerifyLane 0` AST Guards)

Move `scrub_text_value` (`crates/srx-telemetry/src/scrub.rs:281`) into `L0` `srx-policy` and re-export it from `srx-telemetry`.
Store local `Draft`, `Active`, and `Quarantined` AST guards inside `$XDG_STATE_HOME/srx/rules/`.
Keep repository-committed `.srx/rules/` separate under `ConfigLayer::TrustedRepoHead` (`tighten_only`).
Compile guards from `WorkspaceTrustDecision::Trusted` `Bucket::Deterministic` receipts only.
Enforce `trust_rank <= min(source_trust_ranks)` and exclude `TrustRank 0` and `RepoUnverified (1)` inputs.
Promote guards through `two-halves` liveness and quarantine immediately on any `Cedar` denial or assertion drop.
Spend `0` `Zone 0` prompt tokens on local guards.

### 6. `srx-proto` DTOs and `srxd/src/rpc_lanes.rs` Lane Table

Define these DTOs inside `srx-proto`:

* `ReplayTurnRecordV2` and `ReplayExecMode` (`StubReplayed`, `ReExecutedLive`)
* `ShadowOutboxEntry` and `ShadowOutboxState` (`Trapped`, `Promoting`, `Promoted`, `Ambiguous`, `Discarded`)
* `InvariantHeader` and `ContextIrPacket`
* `KvPrefixLeaseSpec`
* `LocalAstRuleRecord` and `LocalRuleState` (`Draft`, `Active`, `Quarantined`)
* `Unverified::MutationTimeout`

Map each `FRONTIER_RANGE` opcode in `crates/srxd/src/rpc_lanes.rs`:

| Lane | Opcodes |
| :--- | :--- |
| `Lane::Serial` | `0x0DB0`, `0x0DB3`, `0x0DB4`, `0x0DBA`, `0x0DBB` |
| `Lane::Control` | `0x0DB1`, `0x0DB2`, `0x0DB5`, `0x0DB6`, `0x0DB8`, `0x0DB9` |
| `Lane::Relay` | `0x0DB7` |

### 7. `Tier 1` Verification Paths

| Invariant | `Tier 1` Test File |
| :--- | :--- |
| `KERNEL_V14_DDL`, `.pre-v14.bak`, `UNIQUE (session_id, idempotency_key)` | `crates/srx-store/tests/kernel_v14.rs` |
| `shadow_outbox` `readOnlyHint` ignore, `500 ms` dwell, sibling discard | `crates/srx-kernel/tests/replay_outbox.rs` |
| Monotonic `(campaign_id, task_id, suite_id)` `<= 3` probe cap | `crates/srx-oracle/tests/probe_budget_non_rewindable.rs` |
| `Unverified::MutationTimeout` and new `AntiGamingRule` variants | `crates/srx-verify/tests/mutation_timeout_antigaming.rs` |
| `PtcVmCheckpoint` v2 clock/RNG and LIFO unwind `Degraded` transition | `crates/srx-wasm/tests/ptc_checkpoint_v2.rs` |
| `300 s` TTL breakeven math and `ShadowEval` `SpendReservationGuard` cap | `crates/srx-llm/tests/kv_prefix_lease_shadow_eval.rs` |
| Four-zone `KvZoneLayout`, zero-LLM `InvariantHeader`, and `ContextIR` | `crates/srx-agent/tests/context_ir_invariant_header.rs` |
| `L0` `scrub_text_value`, `TrustRank 0` reject, `two-halves`, quarantine | `crates/srx-policy/tests/local_ast_rules.rs` |
| `CapFlags 1 << 41..=44` and `0x0DB0..=0x0DBB` lane admission | `crates/srxd/tests/frontier_rpc_lanes.rs` |

## Consequences

### Positive

* Reuses `srx-kernel.db` with zero throwaway databases and keeps `srx-audit.db` frozen at `user_version = 1`.
* Blocks untrusted MCP `readOnlyHint` spoofing, rewindable oracle probes, and silent `ShadowEval` budget overruns.
* Fails closed to `CheckpointPhase::Degraded` whenever a LIFO rollback step fails.
* Keeps local AST guards at `0` `Zone 0` prompt tokens and protects prompt caches across model switches.

### Negative

* `PtcVmCheckpoint` v2 rejects v1 checkpoints unless callers migrate or restart suspended scripts.
* Moving `scrub_text_value` to `srx-policy` adds one small `L0` dependency surface and compatibility re-export.
* Strict `ShadowEval` spend caps and `>= 1`-hit TTL gates reject marginal speculative cache writes.

## Alternatives Considered

* **Separate `srx-frontier.db`:** Rejected because SQLite WAL cannot commit atomically across two databases.
* **Trust MCP `readOnlyHint` inside `shadow_outbox`:** Rejected because untrusted servers can lie about side effects.
* **Reset `srx-oracle` probe counts on `/branch` fork:** Rejected because fork resets allow unbounded holdout probing.
* **OS `rr`/`ptrace` or `LD_PRELOAD` interposers:** Rejected because they break `#![forbid(unsafe_code)]`, macOS SIP, and Windows portability.
* **Inject dynamic rules into `Zone 0`:** Rejected because prompt mutations destroy prefix caches and allow persistent prompt injection.

## Exit Trigger

Promote this ADR from `Proposed` to `Accepted` and open `v0.2.0` implementation when:

* Signed `ADR-0034` `CUJ 1` `ADEMark` and `cagebench` Track B confinement receipts publish.
* All nine `Tier 1` test files pass under `cargo xtask arch check --strict` and `cargo deny check`.

### Recorded Phase 0 Gate Results (`2026-12-31`)

* **`Tier 1` suite (`9/9` passed):** `kernel_v14` (`3/3`), `replay_outbox` (`4/4`), `probe_budget_non_rewindable` (`4/4`), `mutation_timeout_antigaming` (`5/5`), `ptc_checkpoint_v2` (`2/2`), `kv_prefix_lease_shadow_eval` (`4/4`), `context_ir_invariant_header` (`3/3`), `local_ast_rules` (`5/5`), and `frontier_rpc_lanes` (`2/2`, plus `handshake_caps` `14/14`).
* **`cuj1` (`sharbh.cuj1-ademark/v1`):** `passed: true`, `ademark_disposition: "ShipEligible"`, `arch_strict_ok: true` (`44` crates, `0` upward edges), `srxd_cold_start_ms: 107`, `srxd_idle_rss_mib: 25` (`25216 KiB`), `srx_pty_rss_mib: 7`, `hello_tax_tokens: 44`, `verify_self_test: "pass"`, digest `9cbbbe76f37857b5104bc14408da2900998a26fef6fd337049524b4d091a0a37`.
* **`cagebench` gate (`sharbh.cagebench-gate/v1`):** `status: "Measured"`, `cagebench_bin_found: true` (`cagebench 0.0.1` detected). Signed out-of-tree receipt (`--receipt --sig --allowed-signers --identity`) remains a release-promotion follow-up (`signature_verified: false`).

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` enforces deny-wins gates for outbox promotion and local rules. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` backs capability separation and `TrustRank 0` cache and rule walls. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Reward-hacking threats drive non-rewindable oracle caps and anti-gaming rules. |
| [`2403.19708v3`](https://arxiv.org/abs/2403.19708v3) | `adopt` | [decoding](../research/decoding.md) | `CachedAttention` grounds the four-zone append-only prefix layout. |
| [`2610.19292v1`](https://arxiv.org/abs/2610.19292v1) | `adopt` | [decoding](../research/decoding.md) | Stateful turn routing backs sticky `kv_prefix_leases` across switches. |
| [`2512.15374v3`](https://arxiv.org/abs/2512.15374v3) | `validate` | [memory](../research/memory.md) | `SCOPE` informs zero-gradient tactical and strategic AST rule extraction. |
| [`2510.11967v1`](https://arxiv.org/abs/2510.11967v1) | `adopt` | [agents](../research/agents.md) | `FoldGRPO` backs compact zero-LLM `ContextIR` handoff packets. |

## Cross-References

* [Track A Frontier Architecture](../design/frontier.md)
* [Five-Layer Architecture](../design/rings.md)
* [ADR Index](./README.md)
* [ADR-0023](./0023-benchmarks.md) | [ADR-0028](./0028-testing.md) | [ADR-0032](./0032-codemode.md) | [ADR-0034](./0034-rings.md) | [ADR-0035](./0035-protocols.md) | [ADR-0036](./0036-spaces.md) | [ADR-0037](./0037-browser.md)
