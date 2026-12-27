# ADR-0033: Mandrh Agentic Operating System Substrate and Sharbh Vyuha Boundary

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-27`
* **Amends:** [ADR-0009](./0009-shulini.md), [ADR-0019](./0019-licensing.md), [ADR-0020](./0020-commercial.md)
* **Amended by:** [ADR-0034](./0034-rings.md)
* **Scope:** One-way `mandrh -> sharbh` consumption, `./mandrh` submodule isolation, Two-Ring ABI, two-tier `fork_world()`, hardened zero-SSH Linux `UKI`, `Sharbh Vyuha` Zone-2 taxonomy, `Padmaraga` + `Sphatika` (`345°`) brand anchor, and reserved `srx-proto` wire hooks (`MN-0`–`MN-3`).

> **Amendment Notice (`2026-12-27`):** [ADR-0034](./0034-rings.md) reslices the `v0.1.0` core target from `38` crates (`0A`–`0J`) to `18` `L0`–`L1` crates (`CUJ 1`). The historical record body below remains unchanged.

## Context

Sharbh needs an optional, capability-isolated operating system substrate beneath autonomous coding agents without expanding the frozen `44`-crate workspace (`38` crates in `v0.1.0` Checkpoints `0A`–`0J`) or weakening Track A pure-Rust boundaries.

Keeping Agentic OS hypervisor, `UKI` boot, attestation, and bare-metal kernel experiments inside `sharbh` would mix `GPL-2.0` external guest-kernel build recipes with `Apache-2.0` ADE code and destabilize `srx-audit.db` (`user_version = 1`).

## Decision

1. **Dedicated Submodule and One-Way Consumption:** Mount [SharbhDev/mandrh](https://github.com/SharbhDev/mandrh) as excluded submodule `./mandrh` (`Cargo.toml` `exclude`, `srx-docgen` `SKIP_DIRS`, `srx-xtask` `ALLOWED_SUBMODULES` and `ZERO_ENTITLEMENT_SUBMODULES`). Enforce one-way `mandrh -> sharbh` consumption via `mandrh/sharbh-binaries.lock`. Keep Track A with zero build or runtime dependency on `mandrh`. Keep `sharbh` frozen at `44` workspace crates and `srx-audit.db` frozen at `user_version = 1`.
2. **Two-Ring ABI and `fork_world()` Membrane:** Separate the transport-free `12`-operation micro-core (`mn-abi-v1`, verified on `#![no_std]` `mn-sim`) from higher OS services (`mandrh:abi@0.1.0-preview`). Split `fork_world()` into Tier A (`Linux KVM` + `Firecracker >= 1.19.0`, quiesced `userfaultfd`, `VMGenID` + `PRNG` reseed barrier) and Tier B (storage + capability `CoW`). Keep unmerged branches sealed at `AirgapLocal` and emit declarative `IntentPatch` proposals. Defer FreeBSD `bhyve` behind a measured parity gate.
3. **Hardened Zero-SSH Linux `UKI` and Two-Stage Legal Posture:** Lock `TPM PCR 11` unconditionally before mounting mutable state, bind `dm-crypt` + `dm-integrity` to a `TPM` NV monotonic counter, restrict break-glass to interactive `id-MLDSA65-Ed25519-SHA512`, and apply atomic A/B `VACUUM INTO` database rollback. Ship user-side pure-Rust `mn-xtask` `UKI` recipes on Day 1 with zero `GPL-2.0` kernel sources, proprietary firmware, `.uki`/`.erofs` images, or Python scripts in `Apache-2.0` repos. Stage optional segregated prebuilt `UKI` builds and `GPL-2.0` `CCS` mirrors after `MN-1`. Track B bare-metal `Substrate-K` stays `#![no_std]` stable Rust (preserving [ADR-0009](./0009-shulini.md) Decision #1).
4. **Zone-2 Four-Pillar Taxonomy (`Sharbh Vyuha`):** Name the four-pillar ecosystem `Sharbh Vyuha` in Zone-2 taxonomy and internal docs while keeping plain English in Zone-1 front doors. Pair `Mandrh` (`mn`, `MAHN-dr`, `345°` Alpenglow Rose, `Padmaraga` + `Sphatika`) beside `Sharbh` (`Manikya`), `Shulni` (`Marakata`), and `Prangri` (`Indranila`). `brand/themes/mandrh.toml` promotes `mandrh-dark` and `mandrh-light` into `crates/srx-docgen/src/tokens.rs` (`FAMILY_COUNT` `10 -> 11`, `THEME_COUNT` `22 -> 24`).
5. **Reserved Wire Hooks (`MN-0`–`MN-3`):** Reserve `CapFlags::MANDRH_HOST_V1 = 1 << 37`, `EXT_TAG_MANDRH_ATTEST = 0x0007`, and `rpc_kind` `0x0D90..=0x0D9F` (`CMD_MN_HOST_STATUS`..`CMD_MN_UKI_BLESS`) in `crates/srx-proto/src/version.rs`.

## Consequences

### Positive

* Track A Sharbh stays frozen at `44` workspace crates and sole `Apache-2.0` with zero guest-kernel or `UKI` build coupling.
* `srx-xtask validate` extends zero-entitlement checks, self-validator guards, and `nx.css`/`nx.rs` parity across `mandrh`.
* Reserved wire constants prevent opcode collisions when `MN-1` host integration lands.

### Negative

* Operators need `git submodule update --init mandrh` to inspect or build Mandrh artifacts locally.
* `brand/themes/mandrh.toml` is validated across WCAG, APCA-W3, CVD, and G13 RGB565 quantization (`THEME_COUNT = 24`).
* Prebuilt Linux `UKI` images wait until post-`MN-1` legal segregation and `CCS` mirror readiness.

## Alternatives Considered

* **Add Mandrh crates directly to `sharbh`'s root Cargo workspace:** Rejected because it violates the frozen `44`-crate boundary and mixes OS-substrate release cycles with ADE GA (`v0.1.0`).
* **Bundle prebuilt Linux kernels or `ukify`/`mkosi` Python scripts in `Apache-2.0` repos:** Rejected under `P-01` clean-room licensing and pure-Rust automation rules.
* **Use C11 for bare-metal `Substrate-K`:** Rejected to keep Ring-0 kernel experiments inside `#![no_std]` stable Rust and preserve [ADR-0009](./0009-shulini.md) Decision #1.

## Exit Trigger

Revisit this ADR when:

* `MN-1` exits and the optional segregated prebuilt Linux `UKI` lane plus `GPL-2.0` `CCS` mirror are prepared.
* FreeBSD `bhyve` passes the measured Tier A snapshot and reseed parity gate.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/3381052.3381315`](https://doi.org/10.1145/3381052.3381315) | `adopt` | [security](../research/security.md) | Firecracker microVMs ground Tier A `fork_world()` hardware isolation and low memory overhead. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | CaMeL capability isolation grounds the `mn-abi-v1` boundary and `AirgapLocal` `IntentPatch` replay. |
| [`10.1109/proc.1975.9939`](https://doi.org/10.1109/proc.1975.9939) | `baseline` | [security](../research/security.md) | Saltzer and Schroeder fail-safe defaults ground unconditional `TPM PCR 11` locking and zero-SSH boot. |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | `in-toto` provenance grounds `sharbh-binaries.lock` and attested `MN-ATTEST-V1` host verification. |
