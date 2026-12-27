# Mandrh Agentic Operating System Substrate (`./mandrh`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** `2026-12-27`
* **Version:** `0.0.1`
* **Status:** Active Pointer
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Master Architecture](./architecture.md) | [Roadmap](./roadmap.md) | [Two-Track Pointer](./shulini.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0009](../adr/0009-shulini.md) | [Workspace Rules](../AGENTS.md)

The authoritative Mandrh Agentic OS design documents live in the dedicated Git submodule under `SharbhDev`:

* **Mandrh repository (`./mandrh`):**
  * Master design brief: [SharbhDev/mandrh `design/mandrh.md`](https://github.com/SharbhDev/mandrh/blob/main/design/mandrh.md).
  * Two-Ring capability ABI spec: [SharbhDev/mandrh `specs/abi.md`](https://github.com/SharbhDev/mandrh/blob/main/specs/abi.md).
  * Hardened zero-SSH Linux `UKI` spec: [SharbhDev/mandrh `specs/uki.md`](https://github.com/SharbhDev/mandrh/blob/main/specs/uki.md).
  * Attested fleet mesh spec: [SharbhDev/mandrh `specs/mesh.md`](https://github.com/SharbhDev/mandrh/blob/main/specs/mesh.md).
  * Hypervisor and `fork_world()` spec: [SharbhDev/mandrh `specs/hypervisor.md`](https://github.com/SharbhDev/mandrh/blob/main/specs/hypervisor.md).
  * Mandrh ADR index: [SharbhDev/mandrh `adr/README.md`](https://github.com/SharbhDev/mandrh/blob/main/adr/README.md).
  * Website and mirror: `https://mandrh.dev/` (`https://sharbhdev.github.io/mandrh/`).

## Track A Isolation Rules

* Root [Cargo.toml](../Cargo.toml) excludes `mandrh`.
* Track A keeps zero build or runtime dependency on `mandrh`.
* Consumption stays strictly one-way (`mandrh -> sharbh`) via `mandrh/sharbh-binaries.lock`.
* Reserved wire hooks (`CapFlags::MANDRH_HOST_V1`, `EXT_TAG_MANDRH_ATTEST`, `0x0D90..=0x0D9F`) live in `crates/srx-proto/src/version.rs` per [ADR-0033](../adr/0033-mandrh.md).
* Run `git submodule update --init mandrh` before running local Mandrh checks or builds.
