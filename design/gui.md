# Sharbh Rust GUI Framework Comparison and Architecture Audit

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-21
* **Version:** `0.0.1`
* **Status:** Active Pointer
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [Renderer Pointer](./renderer.md) | [ADR-0001](../adr/0001-ui.md) | [Master Architecture](./architecture.md) | [Design Index](./README.md) | [Workspace Rules](../AGENTS.md)

The Rust GUI framework audit moved into the **Prangri (`pn`)** toolkit submodule under `Tantrh`:

* **Full GUI audit (29 libraries):** [Tantrh/prangri `design/gui.md`](https://github.com/Tantrh/prangri/blob/main/design/gui.md).
* **Renderer architecture design:** [Tantrh/prangri `design/renderer.md`](https://github.com/Tantrh/prangri/blob/main/design/renderer.md).
* **Prangri toolkit ADR:** [Tantrh/prangri `adr/0001-toolkit.md`](https://github.com/Tantrh/prangri/blob/main/adr/0001-toolkit.md).
* **Track A UI decision:** [ADR-0001](../adr/0001-ui.md).

## Track A Boundary

* Root [Cargo.toml](../Cargo.toml) excludes `prangri`.
* Desktop `srx-ui`, `srx-kit`, `srx-web`, and `srx-drive` stay in this repository.
* Run `git submodule update --init prangri` to inspect local Prangri files inside `./prangri/`.
