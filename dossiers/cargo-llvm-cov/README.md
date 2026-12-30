# cargo-llvm-cov

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [taiki-e/cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`edition = "2024"`, `rust-version = "1.87"`) Cargo subcommand wrapping LLVM source-based coverage (`-C instrument-coverage`, `lcov2cobertura 1.0.1`, `cargo-config2 0.1.49`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cargo-llvm-cov** (`taiki-e/cargo-llvm-cov`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `taiki-e/cargo-llvm-cov` | SPDX `Apache-2.0` | release `v0.9.4` | stars `1,523` | pushed `2026-12-30` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `cargo llvm-cov` subcommand wrapping test, nextest, report, and clean workflows. |
| **TUI** | None | Non-interactive terminal summary tables and report exporters only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Exports LCOV/JSON/Cobertura consumed by editor coverage plugins. |
| **Web** | None | Emits static HTML coverage reports locally; no hosted console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,523` stars, `118` forks, `46` open issues, and `8` open PRs on `taiki-e/cargo-llvm-cov` (`main` branch, HEAD `5e72cd41e6` committed and pushed `2026-12-30`).
* **Verified releases:** Latest **`v0.9.4`** (`2026-12-06`), after `v0.9.3` (`2026-12-03`), `v0.9.2` (`2026-11-20`), and `v0.9.1` (`2026-09-06`).
* **Live Security Advisories (`0`, verified `2026-12-30`):** Zero active GitHub Security Advisories; **lacks a root `SECURITY.md` file**.

---

## Core Concepts and Technical Mechanisms

* **LLVM instrumentation wrapper (`-C instrument-coverage`):** Automates compiler flags, `profraw` collection, `llvm-profdata` merging, and `llvm-cov` reporting with minimal boilerplate.
* **Continuous-mode capture (`--continuous-mode`, `#549`, `v0.9.4`):** Collects coverage data even from killed or crashed test processes without losing profile files.
* **Rust 2024 baseline (`edition = "2024"`, `rust-version = "1.87"`):** Keeps a modest MSRV (`ruzstd 0.9`) while adopting modern Rust tooling.
* **Multiple report formats (`lcov2cobertura 1.0.1`, `serde_json 1`):** Exports LCOV, Cobertura XML, JSON, HTML, and terminal summary outputs directly.
* **Cargo config inspection (`cargo-config2 0.1.49`, `camino 1.0.5`):** Reads layered `.cargo/config.toml` settings accurately across workspaces and cross targets.
* **Lightweight CLI parsing (`lexopt 0.3`):** Minimizes compile time and binary dependencies compared to heavy argument-parser trees.
* **Symbol demangling (`rustc-demangle 0.1.23`):** Restores readable Rust function names across raw LLVM coverage output.
* **Warning-display fix (`v0.9.4`):** Fixed missing display of `llvm-cov` warnings in selected report-related subcommand options.
* **Self-checked hygiene (`.deny.toml`, `.cspell.json`, `.taplo.toml`, `.clippy.toml`):** Enforces dependency licenses, spelling, TOML formatting, and lints across repository CI.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `taiki-e/cargo-llvm-cov`.
* **Why Sharbh uses it as Interop:** Sharbh invokes **`Apache-2.0`**/`MIT` `cargo-llvm-cov` strictly as an optional external CI coverage **`Interop`** tool (`ADR-0008`), paired with `cargo-nextest`.

```mermaid
flowchart LR
    Tests["cargo test / cargo nextest"] --> Instr["-C instrument-coverage (profraw)"]
    Instr --> Merge["cargo-llvm-cov (v0.9.4 / llvm-profdata)"]
    Merge --> Out["LCOV / Cobertura / JSON / HTML"]
    Sharbh["Sharbh / srx-verify (Coverage Interop)"] --> Out
```

---

## Release Notes and Feature Evolution

* **`v0.9.4` (`2026-12-06`, `main` `5e72cd41e6`, `1,523` stars, `Apache-2.0` / `MIT`):** Added `--continuous-mode` (`#549`) to capture coverage from killed or crashed processes and fixed hidden `llvm-cov` warnings in report-related options.
* **Rapid late-2026 cadence:** Followed `v0.9.3` (`2026-12-03`), `v0.9.2` (`2026-11-20`), and `v0.9.1` (`2026-09-06`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags (`--lcov`, `--cobertura`, `--json`, `--continuous-mode`, `--workspace`), `.cargo/config.toml` settings, and `RUSTFLAGS` managed internally.
* **Trust scope:** Requires `llvm-tools` rustup component; executes workspace tests and build scripts, so isolate untrusted PR runs inside `srx-sandbox`.
* **Keybindings:** None; non-interactive Cargo subcommand.

---

## Developer Workflow Analysis

1. **Install LLVM component:** Confirm `llvm-tools-preview` is available in the active Rust toolchain.
2. **Collect coverage:** Run `cargo llvm-cov nextest` (**`v0.9.4+`**, optionally `--continuous-mode`) inside CI or local verification lanes.
3. **Export machine reports:** Emit LCOV, JSON, or Cobertura XML for code-review gates.
4. **Archive verification:** Store summary metrics inside `srx-verify` alongside test pass counts.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,523` stars, `118` forks, `46` open issues, and `8` open PRs on `taiki-e/cargo-llvm-cov` (`Apache-2.0` and `MIT`).
* **Coverage overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-30`):** Zero active advisories reported on `taiki-e/cargo-llvm-cov`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Artifact disk growth:** Instrumented builds under `target/llvm-cov-target` duplicate compiled artifacts and expand CI disk usage.
* **Component mismatch friction:** Mismatched `rustc` and `llvm-tools` versions can break `profraw` decoding after toolchain upgrades.

---

## Architectural Trade-offs and Limitations

* **True LLVM source coverage vs. build-time cost:** Delivers accurate line/branch coverage across stable Rust, yet requires separate instrumented builds.
* **External `Interop` vs. embedded crate:** Invoked strictly from test/CI lanes without entering runtime ADE crates (`ADR-0008`).
* **Single-language focus:** Targets Rust/LLVM exclusively; polyglot workspaces pair it with language-native coverage tools.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `1,523` stars, `0` GHSAs. | Duplicates `target/` space for instrumented builds. |
| `--continuous-mode` (`#549`) + `nextest` support. | Missing root `SECURITY.md` file. |

| Opportunities | Threats |
| :--- | :--- |
| Standard CI gate enforcing 80%+ coverage. | Toolchain upgrades breaking `profraw` format. |
| Clean LCOV/Cobertura/JSON interoperability. | Heavy parallel worktree disk pressure. |

* **Strategic takeaway:** Keep **`cargo-llvm-cov`** strictly as an external CI coverage **`Interop`** tool (`ADR-0008`) paired with `cargo-nextest`.

---

## Competitive Positioning and TCO

| Dimension | cargo-llvm-cov (`v0.9.4`) | cargo-semver-checks (`v0.52.0`) | cargo-machete (`v0.10.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Pure Rust |
| Primary role | LLVM test coverage | SemVer API linter | Unused dep scanner | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; modest CI compute/disk overhead offset by reliable regression visibility.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Enforces workspace coverage thresholds in CI using LCOV, JSON, or Cobertura exports.
* **SRE / operator:** Uses `--continuous-mode` (`#549`) to diagnose coverage inside crashing or timed-out integration tests.
* **Developer:** Runs `cargo llvm-cov nextest` locally to verify newly added tests cover edge branches.
* **Switching costs and lock-in:** Low — standard LLVM `profraw` and LCOV outputs remain portable; migration friction involves updating CI report paths, and churn triggers include disk bloat across parallel worktrees.

---

## STRIDE Threat Model

| Category | Risk in cargo-llvm-cov (`v0.9.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered downloaded CLI archive | Verify release SHA256 before CI install |
| **Tampering** | Untrusted PR disables coverage flags | Protect CI coverage workflow via CODEOWNERS |
| **Repudiation** | Missing coverage artifact on merge | Archive JSON/LCOV summaries in `srx-verify` |
| **Information Disclosure** | Secrets read by instrumented test code | Isolate PR runs inside secret-free `srx-sandbox` |
| **Denial of Service** | `profraw` / target dir fills disk | Bound cache retention & clean temp files |
| **Elevation of Privilege** | Malicious test/build script in PR | Sandbox test execution with minimal rights |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Disk exhaustion from `llvm-cov-target` | Medium | Medium | Failed CI runner job | Disk space alert | Run `cargo llvm-cov clean` / prune |
| `llvm-tools` version skew | Medium | Low | Unreadable `profraw` files | Tool exit status | Align rustup toolchain & `llvm-tools` |
| Missing crash coverage (`< v0.9.4`) | Low | Low | Incomplete failure data | Report diff check | Upgrade **`>= v0.9.4`** (`--continuous-mode`) |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vuln triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust engineering and QA teams measuring source-based test coverage in CI. |
| **Positioning & Messaging** | Zero-fuss Cargo wrapper turning LLVM `-C instrument-coverage` into standard reports. |
| **Distribution & Acquisition Channels** | Distributed via `taiki-e/cargo-llvm-cov` (`1,523` stars), crates.io, and GitHub Releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); actively maintained by `taiki-e`. |
| **Sales Motion & Adoption Loop** | Instant CI adoption via `cargo llvm-cov nextest` replacing slower `tarpaulin` runs. |
| **Ecosystem, Partnerships & Moats** | Low dependency footprint (`lexopt`), fast releases, and broad CI action support. |
| **Retention, Expansion & Risks** | Inherently tied to Rust/LLVM instrumentation disk and compile overhead. |

### Sharbh Counter-GTM Playbook

* **External CI `Interop`:** Invoke `cargo-llvm-cov` **`v0.9.4+`** alongside `cargo-nextest` inside `srx-verify` (`ADR-0008`).
* **Keep `target/` lean:** Avoid running instrumented builds inside default developer loops unnecessarily.
* **Peer alignment:** Sits beside `cargo-nextest`, `cargo-semver-checks`, and `cargo-machete`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cargo-llvm-cov Effective Today

* Trusted **`Apache-2.0`** and **`MIT`** Rust coverage tool (`1,523` stars, `118` forks, `v0.9.4`) on Edition 2024 (`rust-version = "1.87"`), wrapping `-C instrument-coverage` cleanly with `--continuous-mode` (`#549`), `lcov2cobertura`, `lexopt`, `.deny.toml`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External coverage `Interop`:** Integrates LCOV/JSON summaries into `srx-verify` verification lanes (`ADR-0008`).
* **Clean core boundary:** Never embeds LLVM report parsing inside `srxd`.
* **Peer alignment:** Sits beside `cargo-nextest`, `cargo-semver-checks`, and `cargo-machete`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Silently suppressing upstream diagnostic warnings during report generation (`v0.9.4` fix).
* Duplicating multi-gigabyte build trees without explicit cache-cleanup workflows.
* Missing root `SECURITY.md` disclosure policy in core CI tooling.

---

## Primary Sources

* [taiki-e/cargo-llvm-cov Repository (Apache-2.0 / MIT)](https://github.com/taiki-e/cargo-llvm-cov)
* [cargo-llvm-cov `v0.9.4` Release Notes](https://github.com/taiki-e/cargo-llvm-cov/releases/tag/v0.9.4)

---

## Cross-References

* [cargo-nextest Dossier](../cargo-nextest/README.md)
* [cargo-semver-checks Dossier](../cargo-semver-checks/README.md)
* [cargo-machete Dossier](../cargo-machete/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
