# ADR-0040: Sharbh Vyuha v0.1.0 Convergence Architecture

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-29`
* **Amends:** [ADR-0002](./0002-crdt.md), [ADR-0008](./0008-microvm.md), [ADR-0034](./0034-rings.md)
* **Scope:** `44`-crate `v0.1.0` convergence (`21 + 8 + 5 + 10 = 44`) over lazy `L2`–`L4` workers, zero-dependency `StateSyncAdapter` seam in `L4` `srx-cluster`, opt-in post-`v0.1.0` Windows `nvx` with accurate `probe_capabilities()`, `LocalCrdtStore` reconciliation, negotiated `Mandrh` `0x0D90..=0x0D98` RPC, pure-Rust plus linear-memory MVP `.wasm` evals, `KERNEL_V15_DDL` `ReviewUnit`, `6` SDLC providers, and `features/ledger.yaml` receipts.

## Context

`Sharbh` maintains `44` pure-Rust Track A crates across five monotonic layers (`L0`–`L4`) with `0` upward edges. Under [ADR-0034](./0034-rings.md) Decision #2, `v0.1.0` covered only the `21` crates in `L0` and `L1`.

An EGM review of [design/convergence.md](../design/convergence.md) exposed three governance questions (`OQ-1`, `OQ-2`, `OQ-3`) and concrete repository drifts:

* `crates/srx-collab/src/crdt.rs` ships clean-room `Apache-2.0` `LocalCrdtStore` with zero `loro` or `MPL-2.0` dependency, while `ADR-0002` still cites `loro`.
* `tools/srx-xtask/src/validate.rs` (`K-INV-15`) bans `tokio` and `rustls` inside `srx-cluster` under `--all-features`.
* `crates/srx-sandbox/src/provider.rs::probe_capabilities()` advertises `Tier1MicroVm` while `spawn_internal()` returns `PlatformMismatch`, and Windows `microsoft/nvx` stays `0.1.0-alpha`.
* `mandrh/crates/mn-abi/src/rpc.rs` rejects any non-zero `flags` value, and `srx-wasm` runs linear-memory MVP modules behind default-off `aot-wasmtime`.
* `design/vyuha.md` `NG1` forbids adding `vyuha-manifest.yaml` across sibling repositories.

## Decision

1. **Converged `44`-crate `v0.1.0` scope (`OQ-3`):** Amend [ADR-0034](./0034-rings.md) Decision #2 and [design/roadmap.md](../design/roadmap.md) so `v0.1.0` ships all `44` crates (`21 + 8 + 5 + 10 = 44`) through lazy `L2`–`L4` worker binaries spawned by `srxd` (`L0`, `<50 MiB` idle RSS, `<150 ms` cold start). Keep `ADR-0034` Decision #1 (`L0`–`L4` DAG, `0` upward edges) unchanged. Track software GA and `0.1.x` `Hardware-Certified` badges in `features/ledger.yaml` and `tools/srx-xtask/src/package/manifests.rs`. Do not add `vyuha-manifest.yaml` or `.srx/abi-manifest.yaml`.
2. **Zero-dependency `StateSyncAdapter` and `LocalCrdtStore` (`OQ-2`):** Keep `StateSyncAdapter` as a zero-dependency trait seam inside `L4` `srx-cluster`. Keep `K-INV-15` intact with zero PostgreSQL crates inside `sharbh` `L0`–`L4`. Keep the PostgreSQL HA client inside private `H2` `Tantrh/sharbh-enterprise`. Amend [ADR-0002](./0002-crdt.md) to record clean-room `Apache-2.0` `LocalCrdtStore` (`crates/srx-collab/src/crdt.rs`, zero `loro`) for peer sync.
3. **Opt-in post-`v0.1.0` Windows `nvx` and honest probes (`OQ-1`):** Amend [ADR-0008](./0008-microvm.md) to move Windows `microsoft/nvx` `Tier1MicroVm` to opt-in post-`v0.1.0`. Windows `v0.1.0` reports accurate `BestEffort` Job Objects plus AppContainer. Update `crates/srx-sandbox/src/provider.rs::probe_capabilities()` so it never advertises `Tier1MicroVm` or `Strict` without an executable driver. Update stale `MIT` wording for Sharbh core/installers in `adr/0008-microvm.md` to `Apache-2.0`.
4. **Extensible wire protocol and `Mandrh` Interop RPC:** Add `EXT_TAG_CAP_EXT_V2 = 0x0009`, `REVIEW_RANGE` (`0x0DD0..=0x0DDF`), and `SDLC_RANGE` (`0x0DE0..=0x0DEF`) in `srx-proto/src/version.rs`. Keep `MandrhRpcSandbox` as an optional `Interop` backend preserving one-way [ADR-0033](./0033-mandrh.md). Add capability-negotiated `HOST_RPC_FLAG_EXT_TLV = 0x0001`, `HostStatusV2` (`0x0D97`), and `WorldForkV2` (`0x0D98`). Require UDS mode `0600`, `SO_PEERCRED`, per-op timeouts, and `DEF-MN-02` gating on `ForkTier::TierA`.
5. **External `Prangri` peer client and pure-Rust plus MVP Wasm evals:** Keep `srx-ui` native on `gpui 0.3.x` (`--features gpui-native` and `gpui-headless`). Connect `Prangri` (`srx-gui`, `srx-sbc`, `pn-web`) as an external `srx-proto` peer client. Forward `FfiFaultRing` snapshots and `srx_ffi_invoke_guarded` panic counts over client telemetry IPC. Keep `srx-verify` in `L1`. Run the `EvalRunner` coordinator inside `srxd` with pure-Rust `ReplayTapeV2` plus optional linear-memory MVP `.wasm` verifiers (`srx_eval_v1`). Move full `WASI 0.3` Component Model support past `Shulni` gate `G10`.
6. **Storage, conflict guard, and SDLC safety:** Keep `srx-audit.db` frozen at `user_version = 1` with `32 B` `BLAKE3` CAS pointers (`<4 KiB` `ext_jcs`). Add `KERNEL_V15_DDL` (`80 -> 84` `STRICT` tables) with `ADR-0038` 3-step commit order and `cas_pins`. Run `Tier 0` (`git >= 2.38`, `100 ms` timeout, `file_edit_intents` fallback), `Tier 1` (non-truncated `SCIP` export hashes in `srx-index/src/scip.rs`), and `Tier 2` (`LocalRefineryQueue`). Upgrade `srx-bots.db` (`v1 -> v2` table rebuild) to support `6` SDLC providers (`github`, `linear`, `jira`, `ci`, `sentry`, `datadog`) inside `9` allowed names. Require human-authored trigger rules before `TrustRank 0` webhooks dispatch tasks and cap cycles at `hop_count <= 2`.
7. **Governance checks and `ADR-0038` status:** Extend `tools/srx-xtask/src/arch.rs` to scan `[dependencies]`, `[dev-dependencies]`, and `[build-dependencies]` and block `pn-`, `sn-`, `mn-`, `srx-sn`, `srx-sbc`, and sibling path prefixes. Run `cargo xtask validate --all` in CI so `K-INV-15` `cargo tree` checks execute. Keep [ADR-0038](./0038-frontier.md) `Status: Proposed` until its `CUJ 1` receipt exit trigger completes.

## Consequences

### Positive

* Delivers full `44`-crate convergence scope in `v0.1.0` while `srxd` stays under `50 MiB` idle RSS.
* Preserves `K-INV-15`, `ADR-0001`, `ADR-0009`, `ADR-0033`, `design/vyuha.md` `NG1`, and zero-upward-edge `L0`–`L4` layering.
* Eliminates `loro`, `probe_capabilities()`, `srx-collab-worker` `[1u8; 32]`, and `mn-abi` `N-1` compatibility defects before code lands.
* Separates software `v0.1.0` GA from physical `0.1.x` `Hardware-Certified` lab schedules.

### Negative

* `L2`–`L4` defects now affect the `v0.1.0` GA schedule instead of waiting for `v0.2.0`–`v0.4.0`.
* Teams that require always-on PostgreSQL HA sync must integrate `H2` `Tantrh/sharbh-enterprise` against `StateSyncAdapter`.
* Windows hosts without a future opt-in `nvx` release run `BestEffort` Job Objects plus AppContainer at `v0.1.0`.

## Alternatives Considered

* **Keep `21`-crate `v0.1.0` (`ADR-0034` unchanged):** Lowest GA schedule risk, but defers desktop, index, MCP, holdouts, review, and SDLC features to `v0.2.0`–`v0.4.0`.
* **Add `tokio-postgres` plus `rustls` behind `--features postgres-sync`:** Relaxes `K-INV-15` in `srx-cluster` and creates three-way state reconciliation risk before paying team deployments exist.
* **Keep Windows `nvx` mandatory in `v0.1.0`:** Couples GA to an alpha upstream CLI without a pinned SHA-256 manifest.
* **Direct 4-repo Cargo linking:** Creates `sharbh` and `mandrh/sharbh-binaries.lock` release cycles, `deny.toml` collisions, and optional C23 host toolchain requirements.

## Exit Trigger

Revisit this ADR when:

* `Shulni` `sn-emit-wasm` passes `G10` (`10,000` differential fuzz tests), unlocking optional `WASI 0.3` Component Model support in `srx-wasm`.
* `microsoft/nvx` reaches stable `1.0` with a pinned SHA-256 manifest for opt-in Windows `Tier1MicroVm`.
* Signed `CUJ 1` `ADEMark` and `cagebench` Track B receipts publish, unlocking promotion of [ADR-0038](./0038-frontier.md) from `Proposed` to `Accepted`.

## Research Evidence Base

| Paper | Relation | Domain | Relevance to This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Minimal micro-kernel isolation supports a lean `L0` `srxd` with lazy `L2`–`L4` workers. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` provides deny-wins authorization in `AgentPolicyGate` and `srx-proxy`. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` requires trusted control flow separate from `TrustRank 0` webhook payloads. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Reward hacking drives immutable `ReceiptBlobV1` proofs and scoped `srx-oracle` holdouts. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Fail-safe defaults justify the `DEF-MN-02` `TierA` block and zero ambient secrets. |
| [`10.1016/j.jpdc.2017.08.003`](https://doi.org/10.1016/j.jpdc.2017.08.003) | `adopt` | [crdt](../research/crdt.md) | Delta-state CRDTs match `LocalCrdtStore` replication of `review_units` and `review_dismissed_feedback`. |

## Cross-References

* [ADR Index](./README.md)
* [Convergence Architecture](../design/convergence.md)
* [Release Roadmap](../design/roadmap.md)
* [Five-Layer Architecture](../design/rings.md)
* [ADR-0002: CRDT Engine](./0002-crdt.md)
* [ADR-0008: Cross-Platform MicroVM Sandbox Interop](./0008-microvm.md)
* [ADR-0034: Five-Layer Monotonic Architecture](./0034-rings.md)
* [ADR-0038: Verified Execution and Context Engine](./0038-frontier.md)
