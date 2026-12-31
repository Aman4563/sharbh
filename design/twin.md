# RFC-C2: Stateful Runtime Twins via Mandrh fork_world() and Scrubbed OTLP Ingestion

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Implemented (Waves 1–4A: `6e1a97608`, `e29b2ccd4`, `536a77e69`, `8a15c886a`, [ADR-0048](../adr/0048-twin.md))
* **Date:** `2026-12-31`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Predecessor Brief:** [Closed-Loop Reality-to-Proof ADE](./reality.md)
* **References:** [Design Index](./README.md) | [Review Units (RFC-A)](./review.md) | [Contracts (RFC-B)](./contracts.md) | [Reproducers (RFC-C1)](./repro.md) | [Mandrh Active Pointer](./mandrh.md) | [Convergence](./convergence.md) | [Air-Gap](./airgap.md) | [Five-Layer Architecture](./rings.md) | [ADR-0008](../adr/0008-microvm.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0017](../adr/0017-airgap.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0038](../adr/0038-frontier.md) | [ADR-0040](../adr/0040-convergence.md) | [ADR-0041](../adr/0041-schema.md) | [Workspace Rules](../AGENTS.md)

---

## Executive Summary

This specification defines **`RFC-C2` (`v0.4.0+` Phase 3 Twin)**, the fourth slice of [design/reality.md](./reality.md). It adds optional stateful runtime twins on top of the offline reproducer path shipped in [design/repro.md](./repro.md).

`RFC-C1` handles deterministic `ReplayTapeV2` stubs inside `AirgapLocal` `srx-oracle`. Some bugs depend on live kernel timing, file-system ordering, or database-engine state that stubs cannot reproduce. `RFC-C2` delegates those runs to `Mandrh` `fork_world()` snapshots or to an optional `Tier1MicroVm` `Interop` fallback behind a first-party `RuntimeTwinProvider` trait.

Upstream `OTLP` spans pass through [srx-telemetry](../crates/srx-telemetry/src/lib.rs) before a twin accepts them. The scrubber drops secrets, raw bodies, and sensitive headers before storage. Every twin stays sealed inside `AirgapLocal`, reseeds `VMGenID` and `PRNG` state after fork, and tears down cleanly on exit or `SIGKILL`.

This design adds `0` new Track A crates (`44` unchanged) and `0` upward `L0`–`L4` edges. It allocates `4` opcodes in the free tail of `MANDRH_RANGE` (`0x0D99..=0x0D9C`) and leaves `0x0D9D..=0x0D9F` free. It negotiates `EXT_CAP_TWIN_V1 = "twin_v1"` in `EXT_TAG_CAP_EXT_V2 = 0x0009` and leaves `CapFlags` bits `52..=63` free. It adds `0` new `srx-kernel.db` tables by reusing `CAS`, `cas_pins` (`owner_kind = "runtime_twin"`), and `worktree_leases`. It keeps `srx-audit.db` frozen at `user_version = 1` with existing `ext_jcs` key `"srx_twin_v1"`.

### Key Terms and Acronyms

| Term | Definition |
| :--- | :--- |
| `AirgapLocal` | Egress policy that blocks all outbound network access during replay. |
| `CAS` | Content-Addressed Storage keyed by `BLAKE3` digest (`2 GiB` LRU quota). |
| `CoW` | Copy-on-Write disk and memory snapshot mechanism used by `fork_world()`. |
| `CSRF` | Cross-Site Request Forgery token bound to a browser session cookie. |
| `DSSE` | Dead Simple Signing Envelope for cryptographic receipt verification. |
| `EXT_TAG_CAP_EXT_V2` | Handshake TLV extension tag `0x0009` carrying UTF-8 capability tokens. |
| `JCS` | RFC 8785 JSON Canonicalization Scheme stored in `audit_events.ext_jcs`. |
| `LRU` | Least-Recently-Used eviction policy for cached twin snapshots. |
| `Mandrh` | Separate Agentic OS substrate repository (`ADR-0033`) providing `fork_world()`. |
| `OTLP` | OpenTelemetry Protocol trace and span format handled by `srx-telemetry`. |
| `PRNG` | Pseudorandom Number Generator reseeded after every VM snapshot fork. |
| `RuntimeTwinProvider` | First-party Sharbh trait wrapping `Mandrh` and `Tier1MicroVm` backends. |
| `TwinInfraDiverged` | Classification when host or hypervisor limits abort a twin run. |
| `VMGenID` | Virtual Machine Generation Identifier updated on every fork event. |
| `Web 0 B JS` | Server-rendered HTML surface with `script-src 'none'` CSP enforcement. |

---

## Goals, Non-Goals, and Entry Gate Prerequisites

### Goals

* Ingest scrubbed `OTLP` error skeletons through `srx-telemetry::scrub_span_event` and `otlp::map_span_to_otlp_json`.
* Delegate stateful runtime twin forks to `Mandrh` `fork_world()` with `VMGenID` and `PRNG` reseed barriers.
* Provide an optional `Tier1MicroVm` `Interop` fallback behind `RuntimeTwinProvider` when `Mandrh` is absent.
* Seal every runtime twin under `AirgapLocal` egress policy with zero outbound host sockets.
* Diff base and candidate twin snapshots into `EvidenceRef::counterfactual_diff_digest` and emit `ProofDecayed` tombstones.
* Guarantee clean twin teardown and `worktree_leases` release on exit, timeout, or `SIGKILL`.
* Keep `44` Track A crates, `0` new `srx-kernel.db` tables, frozen `srx-audit.db` v1, and `srxd` under `50 MiB` RSS.

### Non-Goals

* Do not ingest raw production heap dumps, core dumps, or unredacted database snapshots onto laptops.
* Do not open live remote `OTLP` collector sockets from `srxd` (`L0`).
* Do not add new `srx-kernel.db` tables, new `AuditCategory` variants, or new `CapFlags` bits.
* Do not run more than one active VM twin simultaneously on a `16 GiB` laptop.
* Do not couple `shulni` or `prangri` to `RFC-C2` runtime twin protocols (`ADR-0009`, `ADR-0033`).
* Do not replace `RFC-C1` offline `ReplayTapeV2` reproduction; keep `RFC-C1` as the default fast path.

### Entry Gate Prerequisites

1. **`RFC-A`, `RFC-B`, and `RFC-C1` Complete:** All three landed (`cf203a90d..a487c9980`, `3c2184f1d`, `7583cadf2..3d52d4bd7`, `929f48c08..cf9599d30`).
2. **`srx-telemetry` v0.4.0 Export Contract:** Confirm `scrub_span_event`, `otlp::map_span_to_otlp_json`, `export_otlp_batch`, and `send_otlp_batch_http` pass corpus redaction tests.
3. **`ADR-0033` `Mandrh` Substrate:** Verify live `fork_world()` support (`CMD_MN_WORLD_FORK_V2 = 0x0D98`) and `VMGenID` + `PRNG` reseed proofs.
4. **`ADR-0008` `Tier1MicroVm` `Interop`:** Verify `crates/srx-sandbox/src/tier1.rs` capability probes match live executable drivers on the target host.
5. **`ADR-0017` `AirgapLocal` Gate:** Confirm zero egress leaks under `cagebench` (`24/24` probes, `0` canary leaks).
6. **`WASI 0.3` Component Gate (`ADR-0007`):** Confirm sandboxed guest adapters run with zero ambient host permissions.

---

## Critical User Journeys (CUJs)

### C2-CUJ-1: Scrubbed OTLP Error Skeleton Intake

* **Given:** A developer supplies an exported `OTLP` JSON error batch or runs a local receiver in `srx dev`.
* **When:** `srx twin ingest` passes spans through `srx-telemetry::scrub_span_event` and `scrub_text_value`.
* **Then:** The scrubber removes secrets, raw payloads, and unapproved headers. It stores only the distilled skeleton (`<= 4 KiB`) in `CAS` with `cas_pins.owner_kind = "runtime_twin"`.

### C2-CUJ-2: Mandrh `fork_world()` Stateful Twin Spawn

* **Given:** A `Mandrh`-capable Linux host with `EXT_CAP_TWIN_V1` negotiated and `AirgapLocal` enforced.
* **When:** A developer runs `srx twin spawn --repro <id> --backend mandrh`.
* **Then:** `srxd` dispatches `CMD_MN_TWIN_SPAWN` (`0x0D99`) on `Lane::Sandbox`. `Mandrh` forks the snapshot, updates `VMGenID`, reseeds the guest `PRNG`, and returns a sealed twin handle.

### C2-CUJ-3: `Tier1MicroVm` `Interop` Fallback

* **Given:** A host without `Mandrh` that has an executable `Tier1MicroVm` driver probed by `tier1.rs`.
* **When:** A developer runs `srx twin spawn --repro <id> --backend auto`.
* **Then:** `RuntimeTwinProvider` selects `Tier1MicroVm` `Interop`, rejects untrusted fallback to `Tier2OsSandbox`, and runs the reproducer step inside the isolated microVM.

### C2-CUJ-4: Snapshot Diff, Proof Decay, and `SIGKILL` Teardown

* **Given:** Two twin runs execute against `base_oid` and `head_oid` for the same scrubbed `OTLP` skeleton.
* **When:** `srx twin diff` calls `CMD_MN_TWIN_SNAPSHOT_DIFF` (`0x0D9B`) on `Lane::Review`.
* **Then:** Sharbh computes `counterfactual_diff_digest`, appends `ProofDecayed` via `srx-audit.db` `ext_jcs` (`"srx_twin_v1"`) on drift, and sends `CMD_MN_TWIN_TEARDOWN` (`0x0D9C`) on `Lane::Control`. A `SIGKILL` crash triggers `worktree_leases` reclamation on daemon restart.

---

## Technical Plan

### 1. Component Topology (`0` New Crates)

Track A stays at `44` pure-Rust crates (`L0`–`L4`, zero upward Cargo edges). Arrows below represent runtime IPC or trait calls.

| Layer | Crate | `RFC-C2` Responsibility |
| :--- | :--- | :--- |
| `L0` | `srx-proto` | Define `EXT_CAP_TWIN_V1 = "twin_v1"`, opcodes `0x0D99..=0x0D9C`, and `twin.rs` DTOs. |
| `L0` | `srx-policy` | Enforce `@id("inv-twin-*")` Cedar rules for `AirgapLocal`, backend selection, and `Admin` teardown. |
| `L0` | `srx-kernel` | Reuse `TwinExtV1` (`"srx_twin_v1"`) with additive `TwinLifecycle` variants inside `ext_jcs`. |
| `L0` | `srx-store` | Reuse `CAS`, `cas_pins` (`owner_kind = "runtime_twin"`), and `worktree_leases`. Add `0` tables. |
| `L0` | `srxd` | Route `0x0D99..=0x0D9C` across `Lane::Sandbox`, `Lane::Review`, and `Lane::Control`. |
| `L1` | `srx-sandbox` | Define `RuntimeTwinProvider` trait and wire `Tier1MicroVm` `Interop` fallback in `tier1.rs`. |
| `L1` | `srx-verify` | Compute snapshot diff digests and classify `TwinInfraDiverged` versus `ReproducedRed` or `FixedGreen`. |
| `L1` | `srx` | Provide `srx twin ingest|spawn|step|diff|stop` CLI commands with Developer Vocabulary. |
| `L3` | `srx-telemetry` | Scrub incoming `OTLP` spans via `scrub_span_event` and map skeletons with `otlp::map_span_to_otlp_json`. |
| `L3` | `srx-web` | Render `0 B JS` read-only twin status and `POST` stop actions under `DOCUMENT_CSP`. |

```mermaid
flowchart LR
    OTLP["Scrubbed OTLP Batch"] -->|"scrub_span_event"| TEL["srx-telemetry (L3)"]
    TEL -->|"4 KiB skeleton"| CAS["CAS + cas_pins (runtime_twin)"]
    CLI["srx / srx-web (L1/L3)"] -->|"0x0D99..=0x0D9C (twin_v1)"| DAEMON["srxd (L0)"]
    DAEMON --> POLICY["srx-policy (inv-twin-*)"]
    DAEMON --> STORE["srx-kernel.db (0 new tables)"]
    DAEMON --> AUDIT["srx-audit.db v1 (srx_twin_v1)"]
    DAEMON --> PROVIDER["RuntimeTwinProvider (L1 trait)"]
    PROVIDER -->|"Primary"| MANDRH["Mandrh fork_world()"]
    PROVIDER -->|"Interop fallback"| MICROVM["Tier1MicroVm (tier1.rs)"]
    MANDRH -->|"VMGenID + PRNG reseed"| DIFF["Snapshot Diff (srx-verify)"]
    MICROVM --> DIFF
```

### 2. Wire Contract (`MANDRH_RANGE` `0x0D99..=0x0D9C`)

`crates/srx-proto/src/version.rs` defines `MANDRH_RANGE_START = 0x0D90` and `MANDRH_RANGE_END = 0x0D9F`. Opcodes `0x0D90..=0x0D98` are assigned (`CMD_MN_HOST_STATUS` through `CMD_MN_WORLD_FORK_V2`). `RFC-C2` allocates `0x0D99..=0x0D9C` and leaves `0x0D9D..=0x0D9F` free.

Peers negotiate one UTF-8 token inside `EXT_TAG_CAP_EXT_V2 = 0x0009`:

* `EXT_CAP_TWIN_V1 = "twin_v1"` — gates `0x0D99..=0x0D9C`. Primary `CapFlags` bits `51..=63` stay untouched.

| Opcode | Constant | Admission Lane | Allowed `SocketPlane` | Purpose |
| :--- | :--- | :--- | :--- | :--- |
| `0x0D99` | `CMD_MN_TWIN_SPAWN` | `Lane::Sandbox` | `Client \| Admin` | Fork a sealed `AirgapLocal` twin from a scrubbed `CAS` skeleton. |
| `0x0D9A` | `CMD_MN_TWIN_REPLAY_STEP` | `Lane::Sandbox` | `Client \| Admin` | Execute one bounded replay step inside the live twin. |
| `0x0D9B` | `CMD_MN_TWIN_SNAPSHOT_DIFF` | `Lane::Review` | `Client \| Admin` | Compare base and candidate twin snapshots and return digest. |
| `0x0D9C` | `CMD_MN_TWIN_TEARDOWN` | `Lane::Control` | `Client \| Admin` | Destroy twin state, scrub ephemeral disk, and release lease. |

All four opcodes deny `SocketPlane::Worker`. Read-only `TvKiosk`, `KioskViewer`, and `Observer` peers cannot invoke `0x0D99`, `0x0D9A`, or `0x0D9C`. Wire DTOs live in `crates/srx-proto/src/twin.rs` (`no_std` + `alloc`, `#[serde(deny_unknown_fields)]`, no `skip_serializing_if` on positional `postcard` frames).

### 3. Storage and Audit Contract (`0` New `srx-kernel.db` Tables)

`RFC-C2` keeps `srx-kernel.db` schema unchanged (`0` new tables) and keeps `srx-audit.db` frozen at `user_version = 1` (`7` tables, `14` triggers).

* **`CAS` and `cas_pins`:** Store scrubbed `OTLP` skeletons and snapshot diff artifacts inside the shared `2 GiB` `CAS` LRU quota. Pin active rows with `cas_pins.owner_kind = "runtime_twin"` and `owner_id = <twin_id>`.
* **`worktree_leases`:** Track each active twin's working directory and owning `pid` in existing `worktree_leases`. On startup, the reaper reclaims stale twin leases after `SIGKILL` or host reboot.
* **`srx-audit.db` v1 `ext_jcs`:** Reuse existing key `"srx_twin_v1"` (`TwinExtV1` shipped by `RFC-C1`). Record spawn, diff, `ProofDecayed`, and teardown receipts without adding `AuditCategory` variants.

### 4. Cedar Policy Invariants (`@id("inv-twin-*")`)

Add four Cedar invariants in `crates/srx-policy/policies/baseline.cedar`:

1. **`@id("inv-twin-airgap")`:** Forbid `SpawnRuntimeTwin` and `StepRuntimeTwin` unless `context.egressPolicy == "AirgapLocal"`.
2. **`@id("inv-twin-no-downgrade")`:** Forbid silent fallback from `Mandrh` or `Tier1MicroVm` to `Tier2OsSandbox` or local host execution.
3. **`@id("inv-twin-worker-deny")`:** Forbid `SocketPlane::Worker` and read-only peers from spawning, stepping, or tearing down twins.
4. **`@id("inv-twin-single-vm")`:** Forbid spawning a second concurrent VM twin when active twin count is `>= 1` on `16 GiB` profiles.

### 5. `16 GiB` Laptop Resource Ceilings

| Resource | Hard Ceiling | Enforcement Point |
| :--- | :--- | :--- |
| Concurrent VM twins | `<= 1` active VM twin | `inv-twin-single-vm` + `Lane::Sandbox` permit |
| Twin memory reservation | `<= 1.5 GiB` total | `RuntimeTwinProvider::spawn` pre-check |
| `srxd` idle RSS | `< 50 MiB` (`> 45 MiB` freeze) | Zero hypervisor or `OTLP` deps in `srxd` |
| Distilled `OTLP` skeleton | `<= 4 KiB` pre-LLM summary | `srx-telemetry::scrub` size cap |
| `CAS` twin quota | Shared `<= 2 GiB` LRU (`7 d` TTL) | `cas_pins` reaper |
| Teardown timeout | `5 s` graceful, then `SIGKILL` | `CMD_MN_TWIN_TEARDOWN` on `Lane::Control` |

### 6. Two-Vocabulary Six-Surface UX

| Surface | Default Developer Term | `RFC-C2` Scope |
| :--- | :--- | :--- |
| `CLI` | **live incident twin** | `srx twin ingest|spawn|step|diff|stop` with `--json` engine terms. |
| `TUI` | **live incident twin** | Read-only twin status badge, elapsed memory, and stop shortcut. |
| `Desktop` | **live incident twin** | Palette commands for spawn, snapshot diff, and immediate teardown. |
| `Web 0 B JS` | **live incident twin** | Read-only status under `DOCUMENT_CSP` plus CSRF-protected `POST` stop. |
| `Mobile` | **live incident twin** | Frozen `SRX_MOBILE_ABI_VERSION = 1`; read-only summary frames only. |
| `TV` | **live incident twin** | Read-only wallboard counter; zero mutation actions allowed. |

---

## Non-Functional Requirements

* **Security and privacy:** Scrub every `OTLP` payload through `srx-telemetry::scrub_span_event` before disk write. Enforce `VMGenID` updates and `PRNG` reseeds before the guest resumes after fork. Seal egress to `AirgapLocal`.
* **Reliability:** Treat hypervisor crash, OOM kill, or missing driver as `TwinInfraDiverged`, never `FixedGreen`. Release `worktree_leases` and `cas_pins` on startup after `SIGKILL`.
* **Determinism:** Pin snapshot base digests with `BLAKE3` and `OTLP` skeleton bytes before diffing. Record `counterfactual_diff_digest` identically across repeated runs of the same state.
* **Performance:** Keep `srxd` idle RSS under `50 MiB` and cold start under `150 ms`. Keep `Lane::Control` teardown responsive even when `Lane::Sandbox` blocks on a stuck twin.
* **Compatibility:** Keep `EXT_CAP_TWIN_V1` optional. Peers that do not advertise `"twin_v1"` keep using `RFC-C1` offline `ReplayTapeV2` reproduction unchanged.

---

## Analytical Frameworks

### SWOT Analysis

* **Strengths:** Reuses `Mandrh` `fork_world()`, `srx-telemetry` scrubbing, `cas_pins`, `worktree_leases`, and `srx_twin_v1` with `0` new crates or tables.
* **Weaknesses:** Requires `Linux KVM` or an external `Tier1MicroVm` binary; laptops cannot run multiple concurrent VM twins.
* **Opportunities:** Closes the fidelity gap where stubbed `ReplayTapeV2` traces miss real kernel or database-engine timing bugs.
* **Threats:** Stale `VMGenID` or `PRNG` state after fork can duplicate cryptographic nonces; misconfigured `OTLP` exporters can leak secrets if scrubbing bypasses exist.

### STRIDE Threat Model

| Threat | Vector | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Rogue worker invokes `0x0D99..=0x0D9C` | Deny `SocketPlane::Worker` and bind `inv-twin-worker-deny`. |
| **Tampering** | Modified `OTLP` skeleton alters twin diff | Verify `BLAKE3` `CAS` digest before `fork_world()` launch. |
| **Repudiation** | Unlogged twin run or silent teardown | Append signed `srx_twin_v1` receipt to frozen `srx-audit.db` v1. |
| **Information Disclosure** | Secret leaks via `OTLP` spans or shared `PRNG` | Scrub with `srx-telemetry` upstream; enforce `VMGenID` + `PRNG` reseed. |
| **Denial of Service** | Stuck twin or parallel VMs exhaust `16 GiB` RAM | Enforce `inv-twin-single-vm`, `1.5 GiB` cap, and `Lane::Control` `SIGKILL`. |
| **Elevation of Privilege** | Guest escapes into host network or `Tier2OsSandbox` | Enforce `AirgapLocal` and `inv-twin-no-downgrade`. |

### Competitive Positioning and TCO

Cloud staging replicas cost continuous compute spend and risk production PII transfer. `RFC-C2` runs ephemeral twins locally with zero always-on cloud cost and zero raw production dump custody. `RFC-C1` handles most bugs offline for `< 50 MiB` RSS; `RFC-C2` triggers only for stateful timing failures, keeping total developer hardware cost on a standard `16 GiB` laptop.

### Jobs-to-be-Done, Personas, and Switching Costs

* **On-call SRE:** Needs to reproduce a kernel-level or database-state bug without copying production data onto a laptop.
* **Platform Engineer:** Needs a strict `AirgapLocal` and `Cedar` policy boundary before approving stateful debugging tools.
* **Switching cost:** Zero mandatory setup. Teams keep `RFC-C1` offline replay as the default and opt in to `EXT_CAP_TWIN_V1` only on hosts with `Mandrh` or `Tier1MicroVm`.

### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| Host lacks `Mandrh` and `Tier1MicroVm` | Cannot launch VM twin | Medium | `tier1.rs` driver probe | Return explicit `TwinInfraDiverged`; suggest `RFC-C1` replay. |
| Unscrubbed secret in `OTLP` input | PII or key stored in `CAS` | Critical | `scrub_span_event` + redaction audit | Fail closed; drop span and block `CAS` pin write. |
| `PRNG` not reseeded after fork | Reused nonce inside guest | High | `VMGenID` barrier check | Abort twin spawn before guest execution resumes. |
| Daemon `SIGKILL` leaves orphan VM | Leaked RAM and disk | High | Startup `worktree_leases` scan | Reap stale `pid` lease, kill orphan VM, prune `CAS` pin. |
| Twin exceeds `1.5 GiB` RAM | Host thrash on `16 GiB` laptop | High | Provider memory watchdog | Send `SIGKILL` and report `TwinInfraDiverged`. |

### Go-to-Market (GTM) Strategy

Ship `RFC-C2` in `v0.4.0+` as an opt-in power feature after `RFC-C1` adoption proves offline replay value. Publish reproducible `cagebench` and `VMGenID` reseed receipts alongside `Mandrh` integration guides. Keep enterprise adoption zero-friction by matching existing `Cedar` and `AirgapLocal` policy packs without extra cloud infrastructure.

---

## Alternatives Considered

### Alternative A: Run Live Production `OTLP` Collectors Inside `srxd`

* **Cons:** Breaks the `< 50 MiB` `srxd` RSS cap, adds network listeners to `L0`, and risks raw secret ingestion.
* **Decision:** Reject. Route all `OTLP` intake through `srx-telemetry` (`L3`) before `CAS` storage.

### Alternative B: Add New `srx-kernel.db` Tables for Twin Metadata

* **Cons:** Adds migration surface for ephemeral runtime state that dies on reboot.
* **Decision:** Reject. Reuse `CAS`, `cas_pins` (`owner_kind = "runtime_twin"`), `worktree_leases`, and `srx-audit.db` `ext_jcs` (`"srx_twin_v1"`).

### Alternative C: Allow Multiple Concurrent VM Twins on Laptops

* **Cons:** Exceeds `16 GiB` laptop RAM alongside builds, OS, and `srx-ui`.
* **Decision:** Reject. Enforce `<= 1` active VM twin via `inv-twin-single-vm` and defer fleet scale to `srx-cluster`.

### Alternative D: Allocate Primary `CapFlags` Bits for `twin_v1`

* **Cons:** Consumes scarce primary handshake bits (`51..=63` free).
* **Decision:** Reject. Negotiate `EXT_CAP_TWIN_V1 = "twin_v1"` inside `EXT_TAG_CAP_EXT_V2 = 0x0009`.

---

## Research Evidence Base

*Relation labels:* `adopt` = use the published mechanism directly; `threat` = mitigate the documented failure mode; `validate` = align thresholds with published evidence.

| Paper | Relation | Domain | Application in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` deny-wins policy enforces `inv-twin-airgap`, `inv-twin-no-downgrade`, and `inv-twin-single-vm`. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | Capability isolation separates untrusted `OTLP` payloads from privileged twin launch calls. |
| [`2505.06177v2`](https://arxiv.org/abs/2505.06177v2) | `threat` | [fuzzing](../research/fuzzing.md) | Harness degradation motivates classifying host faults as `TwinInfraDiverged`, never `FixedGreen`. |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | `threat` | [agents](../research/agents.md) | Test overfitting drives counterfactual snapshot diffs against blind historical skeletons. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Metric-gaming risks require fail-closed `AirgapLocal` and `Cedar` gates outside agent control. |
| [`2512.15374v3`](https://arxiv.org/abs/2512.15374v3) | `validate` | [memory](../research/memory.md) | Structured feedback loops validate turning `ProofDecayed` receipts into targeted holdouts. |

---

## Detailed Implementation Plan

1. **`crates/srx-proto` (`L0`):** Add `EXT_CAP_TWIN_V1 = "twin_v1"`, `CMD_MN_TWIN_SPAWN = 0x0D99`, `CMD_MN_TWIN_REPLAY_STEP = 0x0D9A`, `CMD_MN_TWIN_SNAPSHOT_DIFF = 0x0D9B`, `CMD_MN_TWIN_TEARDOWN = 0x0D9C`, and `crates/srx-proto/src/twin.rs`. Keep `0x0D9D..=0x0D9F` free.
2. **`crates/srx-policy` (`L0`):** Add `TwinPolicyContext`, `evaluate_with_twin_attrs`, and `@id("inv-twin-*")` rules in `baseline.cedar` and `srx.cedarschema`.
3. **`crates/srx-kernel` and `crates/srx-store` (`L0`):** Reuse `TwinExtV1` (`"srx_twin_v1"`), `cas_pins` (`owner_kind = "runtime_twin"`), and `worktree_leases`. Add `0` tables and `0` migrations.
4. **`crates/srx-sandbox` (`L1`):** Define `RuntimeTwinProvider` trait and connect `Mandrh` IPC adapter plus `Tier1MicroVm` `Interop` fallback in `crates/srx-sandbox/src/tier1.rs`.
5. **`crates/srx-telemetry` (`L3`):** Add skeleton intake helper that invokes `scrub_span_event`, enforces the `4 KiB` ceiling, and exports scrubbed `OTLP` JSON via `otlp::map_span_to_otlp_json`.
6. **`crates/srx-verify` (`L1`):** Add twin snapshot diff builder producing `EvidenceRef::counterfactual_diff_digest` and explicit `TwinInfraDiverged` errors.
7. **`crates/srxd` (`L0`):** Route `0x0D99 | 0x0D9A => Lane::Sandbox`, `0x0D9B => Lane::Review`, and `0x0D9C => Lane::Control` in `rpc_lanes.rs`. Advertise `EXT_CAP_TWIN_V1` in `EXT_TAG_CAP_EXT_V2`.
8. **`crates/srx`, `crates/srx-tui`, `crates/srx-ui`, and `crates/srx-web`:** Add `srx twin` subcommands, read-only TUI/Desktop status entries, and `0 B JS` `/twin*` web views under `DOCUMENT_CSP` with CSRF-protected `POST` stop.

## Verification Plan

1. **Wire and policy tests:** Run `cargo test -p srx-proto --test twin_wire` and `cargo test -p srx-policy --test twin_policy`. Confirm `0x0D99..=0x0D9C` bounds, `CapFlags` bits `51..=63` free, and all `inv-twin-*` denials.
2. **Scrub and redaction tests:** Run `cargo test -p srx-telemetry --test twin_scrub`. Confirm secrets, raw bodies, and payloads over `4 KiB` fail closed.
3. **Isolation and lifecycle tests:** Confirm `VMGenID` updates, `PRNG` reseed barrier, `AirgapLocal` `cagebench` (`24/24` probes, `0` canary leaks), `Lane::Control` teardown under stuck `Lane::Sandbox`, and `SIGKILL` lease reclamation.
4. **Architecture and docs checks:** Run `cargo xtask arch check --strict`, `cargo xtask docs sync`, `cargo xtask docs check`, and `cargo xtask research check`. Confirm `44` crates, `0` upward edges, and `srxd` idle RSS `< 50 MiB`.

## Implementation Status

* **Wave 1 (`6e1a97608`):** `srx-proto` (`EXT_CAP_TWIN_V1`, `0x0D99..=0x0D9C`, `twin.rs`, `twin_wire.rs`), `srx-policy` (`TwinPolicyContext`, `inv-twin-*`, `twin_policy.rs`), `srx-kernel` (`TwinExtV1` actions), and `srx-store` (`CAS_OWNER_RUNTIME_TWIN`, `pin/unpin_runtime_twin_cas`, `reap_stale_runtime_twin_leases`).
* **Wave 2 (`e29b2ccd4`):** `srx-sandbox` (`RuntimeTwinProvider`, `twin_provider.rs`), `srx-telemetry` (`blake3`, `ingest_otlp_error_skeleton`, `twin_scrub.rs`), and `srx-verify` (`build_twin_snapshot_diff`, `twin_diff.rs`).
* **Wave 3 (`536a77e69`):** `srxd` (`rpc_lanes.rs`, `mandrh_rpc.rs`, `twin.rs`, `lib.rs`, `twin_rpc_e2e.rs`) and `RUNTIME_TWIN_LEASE_PREFIX = "/runtime-twin/"`.
* **Wave 4A (`8a15c886a`):** `srx` (`TwinAction`), `srx-tui` (`TwinStatusBadgeState`), `srx-ui` (palette commands), and `srx-web` (`0 B JS` `/twin`, CSRF `POST /twin/<id>/stop`, `twin_web_e2e.rs`).
