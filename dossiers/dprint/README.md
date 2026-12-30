# dprint

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [dprint/dprint](https://github.com/dprint/dprint) | [dprint.dev](https://dprint.dev) (alias `dsherret/dprint`)
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Rust** (`resolver = "2"`, `crates/core`, `crates/development`, `crates/dprint`, `crates/test-process-plugin`) pluggable Wasm-sandboxed code formatter (`dprint.json`, `rust-toolchain.toml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **dprint** (`dprint/dprint`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dprint/dprint` | SPDX `MIT` | release `0.67.2` | stars `4,178` | pushed `2026-12-29` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `dprint` CLI (`crates/dprint`) running `fmt`, `check`, and Wasm/process plugin commands. |
| **TUI** | None | Non-interactive CLI output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Editor/LSP integration via separate extensions and `dprint lsp` workflows. |
| **Web** | None | Documentation site `dprint.dev` (`website/`) only. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `4,178` stars, `126` forks, `28` open issues, and `11` open PRs on `dprint/dprint` (`main` branch, HEAD `f195ce4915` committed `2026-12-27`, pushed `2026-12-29`).
* **Verified redirect alias:** `dsherret/dprint` redirects cleanly to `dprint/dprint` (verified `2026-12-30`).
* **Verified releases:** Latest **`0.67.2`** (`2026-12-21`), after `0.67.1` (`2026-12-12`), `0.67.0` (`2026-12-12`), and `0.66.3` (`2026-12-08`).
* **Live Security Advisories (`0`, verified `2026-12-30`):** Zero active GitHub Security Advisories; **lacks a root `SECURITY.md` file**.

---

## Core Concepts and Technical Mechanisms

* **Modular formatter workspace (`crates/core`, `crates/development`, `crates/dprint`):** Separates formatting IR primitives, plugin test harnesses, and the main CLI runtime.
* **Wasm plugin sandbox (`crates/test-plugin` excluded from default workspace):** Compiles language formatters to WebAssembly modules executed without arbitrary host shell access.
* **Process plugin boundary (`crates/test-process-plugin`):** Supports optional out-of-process formatters alongside isolated Wasm plugins for native tools.
* **Invalid UTF-8 error resilience (`#1626`, `0.67.2`):** Stops formatting runs from aborting abruptly when a Wasm plugin emits non-UTF-8 error bytes.
* **Signed macOS releases (`#1635`, `0.67.2`):** Signs and notarizes macOS release binaries to resolve Intel macOS antivirus false positives seen in `0.67.1`.
* **GitHub build provenance attestations:** Publishes SLSA-compatible artifact provenance verifiable with `gh attestation verify`.
* **Deterministic JSON config (`dprint.json`, `serde_json` `preserve_order`, `indexmap 2.9.0`):** Preserves plugin configuration key ordering for clean diffs across repositories.
* **Async plugin runtime (`tokio 1.37.0`, `rt-multi-thread`):** Schedules parallel formatting tasks and timeouts across monorepo source trees.
* **Test and diff utilities (`similar 2.7.0`, `thiserror 2.0.18`, `sys_traits =0.1.28`):** Powers deterministic filesystem abstraction and readable formatting diffs.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `dprint/dprint`.
* **Why Sharbh uses it as Interop:** Sharbh keeps formatting pluggable inside external tooling and treats **`MIT`** `dprint` strictly as an optional external multi-language formatter **`Interop`** (`ADR-0008`).

```mermaid
flowchart LR
    Config["dprint.json + Source Files"] --> Host["dprint Host CLI (0.67.2 / tokio)"]
    Host --> Wasm["Wasm Plugins (Sandboxed)"]
    Host --> Proc["Process Plugins (Optional)"]
    Wasm --> Diff["Formatted Output / check Gate"]
    Sharbh["Sharbh / srx-verify (Formatter Interop)"] --> Diff
```

---

## Release Notes and Feature Evolution

* **`0.67.2` (`2026-12-21`, `main` `f195ce4915`, `4,178` stars, `MIT`):** Fixed formatting stops when a Wasm plugin returns non-UTF-8 error messages (`#1626`), signed and notarized macOS release binaries (`#1635`), and published GitHub build provenance attestations.
* **Rapid `0.67.x` cadence (`2026-12-12` to `2026-12-21`):** Quickly resolved `0.67.1` Intel macOS false-positive scanner issues following `0.67.0` (`2026-12-12`) and `0.66.3` (`2026-12-08`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `dprint.json` specifying plugin URLs (pinned with SHA256 hashes), `includes`/`excludes`, and per-language options.
* **Trust scope:** Pin every remote Wasm plugin URL with an explicit integrity checksum; avoid untrusted native process plugins inside untrusted repositories, and run **`0.67.2+`** for notarized macOS binaries and `#1626` UTF-8 resilience.
* **Keybindings:** None; non-interactive CLI.

---

## Developer Workflow Analysis

1. **Pin plugins in `dprint.json`:** Reference Wasm formatter URLs with explicit checksum hashes.
2. **Format locally:** Run `dprint fmt` or `dprint check` (**`0.67.2+`**) before committing code.
3. **Verify downloads:** Check release provenance with GitHub artifact attestations before installing CI binaries.
4. **Integrate in CI:** Record `dprint check` pass status inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `4,178` stars, `126` forks, `28` open issues, and `11` open PRs on `dprint/dprint` (`MIT`).
* **Format wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-30`):** Zero active advisories reported on `dprint/dprint`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Process-plugin trust risk:** Unlike Wasm plugins, process plugins execute with host user privileges outside sandbox boundaries.
* **macOS antivirus friction (fixed `0.67.2`):** Unsigned `0.67.1` Intel macOS binaries triggered false-positive virus alerts until notarization landed (`#1635`).

---

## Architectural Trade-offs and Limitations

* **Wasm plugin isolation vs. native tool reuse:** Wasm plugins keep formatting safe and fast, while process plugins sacrifice sandboxing for compatibility with existing CLI formatters.
* **Multi-language host vs. language-specific formatters:** Unifies JSON, Markdown, TOML, TS, and Dockerfile formatting behind one config, yet teams still pair it with `rustfmt` for Rust.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, `4,178` stars, `0` GHSAs, low open issues (`28`). | Missing root `SECURITY.md` file. |
| Fast Wasm-sandboxed plugins + provenance. | Process plugins bypass Wasm isolation. |

| Opportunities | Threats |
| :--- | :--- |
| Single formatter for Markdown/JSON/TOML/TS. | Unpinned remote plugin URLs risk drift. |
| Signed/notarized macOS builds (`0.67.2`). | Overlap with Biome, Prettier, and Ruff. |

* **Strategic takeaway:** Keep **`MIT`** `dprint` strictly as an optional external formatter **`Interop`** tool (`ADR-0008`), pinned at **`>= 0.67.2`** with checksum-locked Wasm plugins.

---

## Competitive Positioning and TCO

| Dimension | dprint (`0.67.2`) | zizmor (`v1.34.0`) | cargo-machete (`v0.10.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`MIT`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`resolver = "2"`) | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Pure Rust |
| Primary role | Wasm pluggable formatter | GitHub Actions audit | Unused dep scanner | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** license; cuts formatting CI wall time sharply relative to Node-based Prettier runners.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes fast polyglot formatting checks across monorepos using checksum-pinned Wasm plugins.
* **SRE / operator:** Verifies release build provenance and distributes notarized **`0.67.2+`** binaries across developer macOS/Linux fleets.
* **Developer:** Formats Markdown, JSON, TOML, and TS files instantaneously without maintaining Node runtime toolchains.
* **Switching costs and lock-in:** Low — formatting rules live in declarative `dprint.json`; migration friction involves translating plugin options back to Prettier/Biome, and churn triggers include unsigned OS binary flags or plugin compatibility gaps.

---

## STRIDE Threat Model

| Category | Risk in dprint (`0.67.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Tampered remote CLI or plugin download | Verify GitHub attestation + plugin SHA256 |
| **Tampering** | Untrusted PR injects process plugin | Disallow untrusted process plugins in CI |
| **Repudiation** | Unrecorded formatting override | Archive `dprint check` status in `srx-verify` |
| **Information Disclosure** | Host file exposure via process plugin | Restrict default config to Wasm plugins |
| **Denial of Service** | Non-UTF-8 plugin error crash (`< 0.67.2`) | Pin **`>= 0.67.2`** (`#1626` fix) |
| **Elevation of Privilege** | Arbitrary code via process plugin | Sandbox host CLI inside `srx-sandbox` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unverified process plugin execution | High | Low | Host code execution | `dprint.json` diff review | Restrict to Wasm plugins only |
| Non-UTF-8 Wasm error abort | Low | Low | Aborted format run | CLI exit code | Upgrade **`>= 0.67.2`** (`#1626`) |
| macOS AV quarantine (`0.67.1`) | Medium | Low | Blocked dev workstation | Codesign verify | Upgrade **`>= 0.67.2`** (`#1635`) |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vuln triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Polyglot monorepo and Rust/TypeScript teams seeking faster alternatives to Prettier. |
| **Positioning & Messaging** | Pluggable, configurable, Wasm-powered code formatting platform written in Rust. |
| **Distribution & Acquisition Channels** | Distributed via `dprint/dprint` (`4,178` stars), `dprint.dev`, crates.io, npm, and Homebrew. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); community-maintained open-source project. |
| **Sales Motion & Adoption Loop** | Drop-in speed win over Node formatters via single `dprint.json` configuration. |
| **Ecosystem, Partnerships & Moats** | Clean Wasm plugin architecture, signed macOS binaries, and GitHub artifact provenance. |
| **Retention, Expansion & Risks** | Competes with Biome and oxfmt for JS/TS ecosystems; relies on community plugin health. |

### Sharbh Counter-GTM Playbook

* **Reuse Wasm sandboxing lessons:** Sharbh's own plugin model mirrors `dprint`'s checksum-pinned Wasm isolation (`ADR-0008`).
* **Pin `>= 0.67.2` externally:** Verify GitHub attestations and restrict CI runs to Wasm plugins only.
* **Peer alignment:** Sits beside `zizmor`, `cargo-machete`, and `cargo-deny`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes dprint Effective Today

* Mature **`MIT`** pure-Rust formatter platform (`4,178` stars, `126` forks, `28` open issues, `0.67.2`, alias `dsherret/dprint`) with Wasm-sandboxed plugins, `preserve_order` JSON configs, `#1626` UTF-8 resilience, `#1635` signed/notarized macOS binaries, GitHub artifact provenance, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External formatter `Interop`:** Calls `dprint check` / `dprint fmt` out-of-process with checksum-pinned Wasm plugins (`ADR-0008`).
* **Unified ADE ergonomics:** Integrates formatter checks cleanly into `srx-verify` without embedding plugin hosts inside `srxd`.
* **Peer alignment:** Sits beside `zizmor`, `cargo-machete`, and `cargo-llvm-cov`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing unsandboxed host process plugins into default configuration schemas without explicit capability gates.
* Aborting formatting batches on malformed UTF-8 error strings emitted by plugins (`#1626`).
* Shipping unsigned desktop CLI binaries that trigger OS security quarantine (`#1635`).

---

## Primary Sources

* [dprint/dprint Repository (MIT)](https://github.com/dprint/dprint)
* [dprint Documentation](https://dprint.dev)
* [dprint `0.67.2` Release Notes](https://github.com/dprint/dprint/releases/tag/0.67.2)

---

## Cross-References

* [zizmor Dossier](../zizmor/README.md)
* [cargo-machete Dossier](../cargo-machete/README.md)
* [cargo-llvm-cov Dossier](../cargo-llvm-cov/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
