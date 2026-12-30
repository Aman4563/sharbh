# cargo-zigbuild

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [rust-cross/cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild)
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Rust** (`edition = "2024"`, `rust-version = "1.88"`) Cargo subcommand wrapping `zig cc` as cross-linker with glibc version pinning (`goblin 0.10.5`, `target-lexicon 0.13.0`, `dist-workspace.toml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cargo-zigbuild** (`rust-cross/cargo-zigbuild`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rust-cross/cargo-zigbuild` | SPDX `MIT` | release `v0.25.1` | stars `2,768` | pushed `2026-12-20` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `cargo zigbuild` subcommand driving cross-compilation via `zig cc` and glibc targeting. |
| **TUI** | None | Non-interactive CLI output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Docs inside `docs/` only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,768` stars, `108` forks, `11` open issues, and `3` open PRs on `rust-cross/cargo-zigbuild` (`main` branch, HEAD `2d7628f79c` committed and pushed `2026-12-20`).
* **Verified releases:** Latest **`v0.25.1`** (`2026-12-19`), after `v0.25.0` (`2026-12-13`), `v0.24.1` (`2026-11-04`), and `v0.24.0` (`2026-10-21`).
* **Live Security Advisories (`0`, verified `2026-12-30`):** Zero active GitHub Security Advisories; ships `AGENTS.md`, `CLAUDE.md`, `dist-workspace.toml`, and `wix/`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Zig cross-linker wrapper (`zig cc`):** Replaces heavy Docker sysroots by pointing Cargo's linker and C/C++ build scripts at Zig's bundled cross-compilation toolchains.
* **Glibc version pinning (`x86_64-unknown-linux-gnu.2.17`):** Targets older Linux glibc symbols directly from modern developer laptops or CI runners.
* **Rust 2024 baseline (`edition = "2024"`, `rust-version = "1.88"`):** Keeps a reasonable MSRV with crisp modern crate dependencies.
* **Binary format inspection (`goblin 0.10.5`, `scroll 0.13`, `fat-macho 0.5.0`):** Parses Mach-O binaries (`mach32`/`mach64`) and builds universal macOS fat binaries cleanly.
* **Cargo and target parsing (`cargo-config2 0.1.24`, `cargo-options 0.8.1`, `cargo_metadata 0.23.1`, `target-lexicon 0.13.0`):** Preserves Cargo flags and target triples accurately across workspaces.
* **Toolchain and flag helpers (`rustc_version 0.4.0`, `rustflags 0.1.6`, `which 8.0.0`, `shell-words 1.1.1`):** Discovers local `zig`/`rustc` binaries and composes cross-compiler arguments cleanly.
* **Cross-OS packaging (`dist-workspace.toml`, `Dockerfile`, `wix/`):** Ships prebuilt archives for macOS Apple Silicon, Linux, and Windows via `cargo-dist`.
* **Minimal issue backlog (`11` open issues, `3` open PRs):** Demonstrates tight maintenance scope under `rust-cross`.
* **Platform dependencies (`libc 0.2.189` on macOS, `dirs 7.0.0`, `fs-err 3.0.0`):** Handles host paths and diagnostics cleanly across developer platforms.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `rust-cross/cargo-zigbuild`.
* **Why Sharbh uses it as Interop:** Sharbh uses **`MIT`** `cargo-zigbuild` strictly as an optional external cross-compilation **`Interop`** tool (`ADR-0008`), keeping Zig completely outside core runtime builds.

```mermaid
flowchart LR
    Cargo["Cargo Workspace + Target (.2.17)"] --> Zigbuild["cargo-zigbuild (v0.25.1)"]
    Zigbuild --> Zig["zig cc Cross-Linker / Stubs"]
    Zig --> Bin["Portable Linux / macOS / Windows Binary"]
    Sharbh["Sharbh / srx-verify (Cross-Build Interop)"] --> Bin
```

---

## Release Notes and Feature Evolution

* **`v0.25.1` (`2026-12-19`, `main` `2d7628f79c`, `2,768` stars, `MIT`):** Published multi-platform prebuilt archives (macOS Apple Silicon, Linux, Windows) via `cargo-dist` (`dist-workspace.toml`) following `v0.25.0` (`2026-12-13`).
* **Fast release cadence:** Shipped four releases in two months (`v0.24.0` on `2026-10-21` through `v0.25.1` on `2026-12-19`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Cargo CLI flags (`--target <triple>.<glibc>`, `--universal2`), `ZIGBUILD_*` env overrides, and standard `.cargo/config.toml` settings (`cargo-config2`).
* **Trust scope:** Requires a pinned `zig` toolchain installed locally; verify release binary checksums rather than executing unverified curl-pipe scripts.
* **Keybindings:** None; non-interactive Cargo subcommand.

---

## Developer Workflow Analysis

1. **Install pinned Zig:** Provide a verified Zig version compatible with `cargo-zigbuild` **`v0.25.1+`**.
2. **Cross-compile target:** Run `cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.17` from Linux or macOS.
3. **Verify artifacts:** Smoke-test produced binaries in target containers and check linked glibc symbols.
4. **Archive release proofs:** Record build target checksums inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,768` stars, `108` forks, `11` open issues, and `3` open PRs on `rust-cross/cargo-zigbuild` (`MIT`).
* **Cross-build wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-30`):** Zero active advisories reported on `rust-cross/cargo-zigbuild`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **External Zig toolchain coupling:** Zig version upgrades occasionally alter linker flags or C header behavior across minor releases.
* **Curl-pipe release docs:** Release notes promote shell/PowerShell installer scripts alongside raw archives.

---

## Architectural Trade-offs and Limitations

* **Zero-Docker cross builds vs. native OS SDKs:** Far lighter than Docker-based `cross-rs`, yet macOS/Windows system frameworks or strict reproducible builds still benefit from native runners.
* **C/C++ wrapper edge cases:** Complex `build.rs` crates invoking bespoke host tools can fail under `zig cc` shims.
* **External `Interop` vs. embedded crate:** Kept strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, `2,768` stars, `0` GHSAs, `11` issues. | Coupled to external Zig linker releases. |
| Glibc version targeting + `fat-macho` support. | Missing root `SECURITY.md` file. |

| Opportunities | Threats |
| :--- | :--- |
| Replaces heavy Docker cross-build images. | Complex `build.rs` C++ incompatibility. |
| Edition 2024 + rapid `v0.25.x` maintenance. | Unpinned curl-pipe install recommendations. |

* **Strategic takeaway:** Keep **`cargo-zigbuild`** strictly as an optional external cross-compile **`Interop`** tool (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | cargo-zigbuild (`v0.25.1`) | cargo-chef (`v0.1.79`) | cargo-hack (`v0.6.48`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Pure Rust |
| Primary role | Zig cross-linker for Cargo | Docker dep-layer cache | Feature/MSRV matrix tool | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** license; avoids spinning up multi-gigabyte cross-compilation containers on developer machines.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Ships portable Linux glibc-2.17+ and universal macOS binaries from single CI runners without bulky Docker sysroots.
* **SRE / operator:** Cuts cross-architecture build times for agent and daemon release pipelines.
* **Developer:** Tests Linux/ARM64 release builds directly from macOS laptops in seconds.
* **Switching costs and lock-in:** Low — standard Cargo commands work identically with `cross` or native CI runners; migration friction is minimal, and churn triggers include Zig compiler upgrades breaking `build.rs` C/C++ crates.

---

## STRIDE Threat Model

| Category | Risk in cargo-zigbuild (`v0.25.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Tampered Zig or CLI download | Pin release SHA256 checksums in CI |
| **Tampering** | Untrusted `build.rs` swaps linker flags | Review `.cargo/config.toml` & run sandboxed |
| **Repudiation** | Unrecorded cross-compiler versions | Log `rustc`, `zig`, & target hash in `srx-verify` |
| **Information Disclosure** | Ambient tokens read by `build.rs` | Run inside secret-free build sandbox |
| **Denial of Service** | Zig cache bloat on CI runners | Bound cache dir size and prune weekly |
| **Elevation of Privilege** | Curl-pipe installer compromise | Verify raw archive checksums instead |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Zig version skew breaks C link | Medium | Medium | Failed release build | CI matrix smoke test | Pin matching Zig + `cargo-zigbuild` |
| Missing glibc runtime symbol | Medium | Low | Binary crash on old Linux | Target container test | Tighten `.2.17` target suffix |
| Complex C++ `build.rs` failure | Low | Medium | Blocked target triple | Compiler diagnostic | Fall back to native runner for target |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vuln triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust CLI and infrastructure teams shipping cross-platform binaries with minimal CI overhead. |
| **Positioning & Messaging** | Compile Cargo projects across Linux glibc versions and macOS using Zig as a drop-in linker. |
| **Distribution & Acquisition Channels** | Distributed via `rust-cross/cargo-zigbuild` (`2,768` stars), crates.io, PyPI, and GitHub Releases. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); stewarded under `rust-cross`. |
| **Sales Motion & Adoption Loop** | Zero-Docker cross-compilation wins developers over from slow `cross` setups immediately. |
| **Ecosystem, Partnerships & Moats** | Tight `maturin`/PyO3 ecosystem adoption, `11` open issues, and `fat-macho` support. |
| **Retention, Expansion & Risks** | Relies on upstream Zig toolchain stability across minor releases. |

### Sharbh Counter-GTM Playbook

* **Optional build `Interop`:** Invoke `cargo-zigbuild` **`v0.25.1+`** only in external cross-build CI jobs (`ADR-0008`).
* **Keep Zig outside core:** Sharbh's Track A workspace remains pure Rust with zero Zig build requirement.
* **Peer alignment:** Sits beside `cargo-chef`, `cargo-dist`, and `cargo-hack`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cargo-zigbuild Effective Today

* Crisp **`MIT`** Cargo cross-linker (`2,768` stars, `108` forks, `11` open issues, `v0.25.1`) on Edition 2024 (`rust-version = "1.88"`), offering glibc version targeting, `goblin`/`fat-macho` universal binaries, `dist-workspace.toml` packaging, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External cross-compile `Interop`:** Enables portable Linux/macOS binary builds without forcing Zig into default Track A development (`ADR-0008`).
* **Verified artifact chains:** Pairs cross-compiled outputs with `sigstore-rs` provenance and target container tests.
* **Peer alignment:** Sits beside `cargo-chef`, `cargo-dist`, and `cargo-hack`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring unpinned external C/Zig compiler toolchains inside core developer builds.
* Encouraging curl-pipe-shell release installs over checksum/Sigstore-verified binaries.
* Missing root `SECURITY.md` disclosure policy in release-engineering tooling.

---

## Primary Sources

* [rust-cross/cargo-zigbuild Repository (MIT)](https://github.com/rust-cross/cargo-zigbuild)
* [cargo-zigbuild `v0.25.1` Release Notes](https://github.com/rust-cross/cargo-zigbuild/releases/tag/v0.25.1)

---

## Cross-References

* [cargo-chef Dossier](../cargo-chef/README.md)
* [cargo-dist Dossier](../cargo-dist/README.md)
* [cargo-hack Dossier](../cargo-hack/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
