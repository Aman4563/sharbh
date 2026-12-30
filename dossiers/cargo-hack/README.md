# cargo-hack

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [taiki-e/cargo-hack](https://github.com/taiki-e/cargo-hack)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`edition = "2024"`, `rust-version = "1.85"`) Cargo subcommand sweeping feature powersets, MSRV ranges, and `--no-dev-deps` (`cargo-config2 0.1.13`, `lexopt 0.3`, `toml_edit 0.25`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cargo-hack** (`taiki-e/cargo-hack`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `taiki-e/cargo-hack` | SPDX `Apache-2.0` | release `v0.6.48` | stars `894` | pushed `2026-12-22` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `cargo hack` subcommand driving feature-powerset, MSRV, and `--no-dev-deps` checks. |
| **TUI** | None | Non-interactive CLI output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | README docs only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `894` stars, `51` forks, `53` open issues, and `14` open PRs on `taiki-e/cargo-hack` (`main` branch, HEAD `ea3760c7b3` committed and pushed `2026-12-22`).
* **Verified releases:** Latest **`v0.6.48`** (`2026-12-09`), after `v0.6.47` (`2026-12-03`), `v0.6.46` (`2026-11-01`), and `v0.6.45` (`2026-05-30`).
* **Live Security Advisories (`0`, verified `2026-12-30`):** Zero active GitHub Security Advisories; ships `.deny.toml`, `.cspell.json`, and `.taplo.toml`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Feature powerset testing (`--feature-powerset`, `--each-feature`):** Compiles and tests feature flag combinations catching missing conditional imports or non-additive features automatically.
* **MSRV matrix sweeping (`--version-range`):** Checks crate builds across historical Rust compiler versions without hand-written CI loops.
* **Toolchain cleanup flag (`--clean-toolchain-per-version`, `#326`, `v0.6.48`):** Deletes superseded Rust toolchains between matrix steps to prevent runner disk exhaustion.
* **Dev-dependency stripping (`--no-dev-deps`):** Temporarily strips `[dev-dependencies]` via `toml_edit 0.25` to verify library feature isolation without leaving dirty lockfiles.
* **Signal-safe manifest restore (`ctrlc 3.4.4`, `same-file 1.0.1`):** Restores edited `Cargo.toml` manifests cleanly on interruption (`Ctrl-C`).
* **Minimal dependency footprint (`lexopt 0.3`, `termcolor 1`, `serde_json 1`, `anyhow 1.0.47`):** Compiles rapidly with zero bloated argument-parser trees.
* **Layered Cargo config awareness (`cargo-config2 0.1.13`):** Honors workspace `.cargo/config.toml` aliases and target flags cleanly.
* **Rust 2024 with low MSRV (`edition = "2024"`, `rust-version = "1.85"`):** Accessible across older CI images and modern developer toolchains.
* **Self-checked hygiene (`.deny.toml`, `.cspell.json`, `.taplo.toml`, `.clippy.toml`):** Enforces dependency licenses, spelling, TOML formatting, and clippy lints across upstream CI.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `taiki-e/cargo-hack`.
* **Why Sharbh uses it as Interop:** Sharbh executes **`Apache-2.0`**/`MIT` `cargo-hack` strictly as an optional external CI feature-matrix **`Interop`** verifier (`ADR-0008`).

```mermaid
flowchart LR
    Crate["Cargo Workspace & Features"] --> Hack["cargo-hack CLI (v0.6.48)"]
    Hack --> Sweep["--each-feature / --feature-powerset / --version-range"]
    Sweep --> Clean["--clean-toolchain-per-version (#326)"]
    Clean --> Gate["CI Pass/Fail Matrix"]
    Sharbh["Sharbh / srx-verify (Matrix Interop)"] --> Gate
```

---

## Release Notes and Feature Evolution

* **`v0.6.48` (`2026-12-09`, `main` `ea3760c7b3`, `894` stars, `Apache-2.0` / `MIT`):** Added the `--clean-toolchain-per-version` flag (`#326`) to reclaim CI runner disk space during multi-version MSRV sweeps.
* **Consistent late-2026 cadence:** Followed `v0.6.47` (`2026-12-03`), `v0.6.46` (`2026-11-01`), and `v0.6.45` (`2026-05-30`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags (`--each-feature`, `--feature-powerset`, `--no-dev-deps`, `--version-range`, `--clean-toolchain-per-version`, `--exclude-features`, `--depth`).
* **Trust scope:** Temporarily mutates `Cargo.toml` during `--no-dev-deps` runs and installs rustup toolchains during `--version-range`; run strictly on dedicated CI/sandboxed worktrees rather than dirty primary trees.
* **Keybindings:** None; non-interactive Cargo subcommand.

---

## Developer Workflow Analysis

1. **Check single features:** Run `cargo hack check --each-feature --no-dev-deps` (**`v0.6.48+`**) on isolated library crates.
2. **Bound powerset depth:** Use `--depth 2` or `--group-features` to keep CI runtimes predictable.
3. **Sweep MSRV cleanly:** Add `--clean-toolchain-per-version` (`#326`) inside `--version-range` jobs to avoid disk exhaustion.
4. **Archive verification:** Record matrix pass results inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `894` stars, `51` forks, `53` open issues, and `14` open PRs on `taiki-e/cargo-hack` (`Apache-2.0` and `MIT`).
* **Matrix wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-30`):** Zero active advisories reported on `taiki-e/cargo-hack`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Temporary manifest mutation:** Hard kills (`SIGKILL`) during `--no-dev-deps` can leave `Cargo.toml` modified if not executed inside an ephemeral worktree.
* **Combinatorial explosion:** Unbounded `--feature-powerset` on crates with 15+ features explodes CI runtime rapidly.

---

## Architectural Trade-offs and Limitations

* **Exhaustive feature testing vs. CI compute:** Catches subtle `#[cfg(feature = "...")]` bugs missed by `--all-features`, yet scales exponentially unless bounded with `--depth`.
* **External `Interop` vs. embedded crate:** Invoked strictly from CI/verification lanes (`ADR-0008`).
* **Temporary file rewrite vs. virtual manifests:** Rewrites `Cargo.toml` in place because Cargo lacks native `--no-dev-deps` resolution flags.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `894` stars, `0` GHSAs. | Unbounded powersets explode CI time. |
| `--clean-toolchain-per-version` (`#326`), `1.85` MSRV. | Missing root `SECURITY.md` file. |

| Opportunities | Threats |
| :--- | :--- |
| Catches `no_std`/feature-gate breaks early. | `SIGKILL` leaves mutated `Cargo.toml`. |
| Low-dep `lexopt` CLI built by `taiki-e`. | Overlap with native Cargo resolver updates. |

* **Strategic takeaway:** Keep **`cargo-hack`** strictly as an external CI feature-matrix **`Interop`** verifier (`ADR-0008`), always executed inside disposable worktrees.

---

## Competitive Positioning and TCO

| Dimension | cargo-hack (`v0.6.48`) | cargo-mutants (`v27.1.0`) | cargo-llvm-cov (`v0.9.4`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`MIT`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Pure Rust |
| Primary role | Feature/MSRV matrix tool | AST mutation testing | LLVM test coverage | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; saves runner disk and prevents broken feature/MSRV releases.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Verifies crate feature flags and MSRV floors across CI matrices without exhausting runner disks (`#326`).
* **SRE / operator:** Prevents broken `default-features = false` builds for downstream air-gapped or minimal consumers.
* **Developer:** Tests feature combinations locally via `--each-feature` before merging feature-gated refactors.
* **Switching costs and lock-in:** Low — uses standard Cargo flags and zero checked-in config files; migration friction is zero, and churn triggers include slow matrix sweeps or Cargo gaining native `--no-dev-deps` flags.

---

## STRIDE Threat Model

| Category | Risk in cargo-hack (`v0.6.48`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered toolchain downloaded via rustup | Pin exact Rust versions inside CI |
| **Tampering** | Dirty `Cargo.toml` left after `SIGKILL` | Run inside disposable CoW worktrees |
| **Repudiation** | Missing matrix result on release | Archive `--each-feature` logs in `srx-verify` |
| **Information Disclosure** | Ambient tokens read by `build.rs` | Run inside secret-free `srx-sandbox` |
| **Denial of Service** | Disk full during `--version-range` | Pass `--clean-toolchain-per-version` (`#326`) |
| **Elevation of Privilege** | Untrusted `build.rs` in PR branch | Sandbox runner with minimal rights |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Runner disk full on MSRV sweep | Medium | High | Failed CI matrix job | Disk alert | Pass **`--clean-toolchain-per-version`** (`#326`) |
| `SIGKILL` leaves edited `Cargo.toml` | Low | Low | Dirty workspace tree | `git status` check | Run inside disposable worktree / restore |
| Powerset CI timeout | Low | Medium | Delayed merge queue | Job duration cap | Bound with `--depth 2` or `--each-feature` |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vuln triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust crate and SDK maintainers supporting `no_std`, optional features, and rolling MSRVs. |
| **Positioning & Messaging** | Essential Cargo CI helper verifying feature powersets and MSRV ranges effortlessly. |
| **Distribution & Acquisition Channels** | Distributed via `taiki-e/cargo-hack` (`894` stars), crates.io, and GitHub Releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); actively maintained by `taiki-e`. |
| **Sales Motion & Adoption Loop** | Zero-config drop-in catching broken `default-features = false` builds instantly. |
| **Ecosystem, Partnerships & Moats** | Trusted `taiki-e` lineage, tiny `lexopt` dep tree, and `1.85` MSRV compatibility. |
| **Retention, Expansion & Risks** | Niche focus stays valuable until Cargo natively absorbs every flag. |

### Sharbh Counter-GTM Playbook

* **Disposable worktree rule:** Run `cargo-hack` **`v0.6.48+`** only inside isolated CoW worktrees (`ADR-0008`).
* **Guard `default-features = false`:** Crucial for Sharbh crates like `sigstore-rs` that drop `native-tls`.
* **Peer alignment:** Sits beside `cargo-mutants`, `cargo-llvm-cov`, and `cargo-zigbuild`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cargo-hack Effective Today

* Focused **`Apache-2.0`** and **`MIT`** Cargo testing helper (`894` stars, `51` forks, `v0.6.48`) on Edition 2024 (`rust-version = "1.85"`), supporting `--feature-powerset`, `--each-feature`, `--no-dev-deps`, `--clean-toolchain-per-version` (`#326`), `.deny.toml`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External matrix `Interop`:** Validates `default-features = false` and rolling MSRV `1.92.0+` inside isolated `srx-verify` worktrees (`ADR-0008`).
* **Zero manifest corruption:** Protects primary trees from `SIGKILL`-interrupted `--no-dev-deps` rewrites.
* **Peer alignment:** Sits beside `cargo-mutants`, `cargo-llvm-cov`, and `cargo-semver-checks`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mutating checked-in manifest files in place without CoW worktree isolation.
* Running unbounded multi-version toolchain sweeps without automated disk reclamation (`#326`).
* Missing root `SECURITY.md` disclosure policy in core CI tooling.

---

## Primary Sources

* [taiki-e/cargo-hack Repository (Apache-2.0 / MIT)](https://github.com/taiki-e/cargo-hack)
* [cargo-hack `v0.6.48` Release Notes](https://github.com/taiki-e/cargo-hack/releases/tag/v0.6.48)

---

## Cross-References

* [cargo-mutants Dossier](../cargo-mutants/README.md)
* [cargo-llvm-cov Dossier](../cargo-llvm-cov/README.md)
* [cargo-zigbuild Dossier](../cargo-zigbuild/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
