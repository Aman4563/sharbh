# Sharbh Two-Track Architecture: Track A Baseline and Track B (`Prangri` + `Shulni`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-21
* **Version:** `0.0.1`
* **Status:** Active Pointer
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Master Architecture](./architecture.md) | [Roadmap](./roadmap.md) | [GUI & Web Renderer](./renderer.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0010](../adr/0010-pqc.md) | [Shulni Spec Pointer](../specs/sn.md) | [Workspace Rules](../AGENTS.md)

The authoritative Track B design documents moved into dedicated Git submodules under `Tantrh`:

* **Shulni programming language (`./shulni`):**
  * Compiler crate and Wave 0, 1, 3, and 4 artifacts live in `shulni/crates/srx-sn`.
  * Full design brief: [Tantrh/shulni `design/shulni.md`](https://github.com/Tantrh/shulni/blob/main/design/shulni.md).
  * Compiler specification: [Tantrh/shulni `specs/sn.md`](https://github.com/Tantrh/shulni/blob/main/specs/sn.md).
  * Stage 1 ISO C11 ADR: [Tantrh/shulni `adr/0001-stage1-c11.md`](https://github.com/Tantrh/shulni/blob/main/adr/0001-stage1-c11.md).
* **Prangri GUI toolkit (`./prangri`):**
  * Wave 0 SBC probe lives in `prangri/probes/sbc`.
  * Wave 2 `srx-sbc` core and tracked ABI header live in `prangri/wave2/sbc`.
  * SBC design brief: [Tantrh/prangri `design/sbc.md`](https://github.com/Tantrh/prangri/blob/main/design/sbc.md).
  * SBC specification: [Tantrh/prangri `specs/sbc.md`](https://github.com/Tantrh/prangri/blob/main/specs/sbc.md).
  * SBC architecture ADR: [Tantrh/prangri `adr/0002-sbc-architecture.md`](https://github.com/Tantrh/prangri/blob/main/adr/0002-sbc-architecture.md).

## Track A Isolation Rules

* Root [Cargo.toml](../Cargo.toml) excludes `shulni` and `prangri`.
* Track A keeps zero build or runtime dependency on Track B.
* Track A PQC trust-plane crates (`crates/srx-pqc-sys`) stay in this repository per [ADR-0010](../adr/0010-pqc.md).
* Run `git submodule update --init shulni prangri` before invoking `cargo xtask sn` verification commands.
