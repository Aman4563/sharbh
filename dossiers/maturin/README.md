# maturin

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [PyO3/maturin](https://github.com/PyO3/maturin) ([maturin Docs](https://maturin.rs))
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`license-apache`) and **`MIT`** (`license-mit`)
* **Language / Stack:** **Rust** (`edition = "2024"`, `rust-version = "1.89"`) build tool for `pyo3`, `cffi`, `uniffi`, and binary Python wheels
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **maturin** (`PyO3/maturin`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `PyO3/maturin` | SPDX `Apache-2.0` | release `v1.17.3` | stars `5995` | pushed `2026-12-30` | verified `2026-12-31` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `maturin` binary handles `develop`, `build`, `publish`, `sdist`, and `init`. |
| **TUI** | None | Non-interactive build CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No first-party IDE extension. |
| **Web** | None | Documentation site only (`maturin.rs`). |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `5,995` stars, `475` forks, `64` open issues, and `34` open PRs on `PyO3/maturin` (`main` branch, HEAD `322b748a52` committed `2026-12-30`).
* **Verified releases:** Latest **`v1.17.3`** (`2026-12-29`), after `v1.17.2` (`2026-12-28`), `v1.17.1` (`2026-12-25`), and `v1.17.0` (`2026-12-22`).
* **Live Security Advisories (`0`, verified `2026-12-31`):** Zero active GitHub Security Advisories; ships `deny.toml`, `cliff.toml`, `AGENTS.md`, and `maturin.schema.json`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Multi-binding wheel builder (`pyo3`, `cffi`, `uniffi`, binary wheels):** Compiles Rust crates into PEP-compliant Python wheels and source distributions with zero `setuptools` boilerplate.
* **Cross-compilation repair (`PYO3_CROSS_LIB_DIR`, `#3451`, `#3464`):** Fixes cross-target library resolution inside `v1.17.3` when targeting non-host Python ABIs.
* **Cargo workspace inspection (`cargo-config2 0.1.24`, `cargo-lock 11.1.0`):** Reads layered Cargo configurations and lockfiles deterministically during wheel packaging.
* **Rust 2024 baseline (`edition = "2024"`, `rust-version = "1.89"`):** Aligns toolchain expectations closely with modern Rust workspaces.
* **Schema-backed configuration (`maturin.schema.json`):** Publishes a formal JSON Schema for `[tool.maturin]` settings inside `pyproject.toml`.
* **Containerized manylinux workflow (`Dockerfile`):** Ships official build image definitions for portable Linux wheel distribution.
* **Packaging utility crates (`glob 0.3.0`, `base64 0.23.0`, `anyhow 1.0.80`):** Resolves asset globs, encodes wheel metadata records, and propagates contextual errors.
* **Release and hygiene config (`deny.toml`, `cliff.toml`, `AGENTS.md`):** Automates license auditing, changelog generation, and coding-agent repository instructions.
* **Very fast release velocity (`v1.17.0` to `v1.17.3` in 7 days):** Fixes edge-case regressions rapidly across cross builds and packaging targets.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `PyO3/maturin`.
* **Why Sharbh uses it as Interop:** Sharbh keeps core ADE crates pure Rust; **`maturin`** serves strictly as an optional external **`Interop`** target when teams package Python bindings.

```mermaid
flowchart LR
    Crate["Rust Crate + pyproject.toml"] --> Maturin["maturin CLI (v1.17.3)"]
    Maturin --> Cross["PYO3_CROSS_LIB_DIR / manylinux"]
    Cross --> Wheel["PEP Wheel / sdist (pyo3 / cffi / uniffi)"]
    Wheel --> PyPI["Local venv / PyPI Registry"]
    Sharbh["Sharbh / srx-build (Optional Binding Interop)"] --> Maturin
```

---

## Release Notes and Feature Evolution

* **`v1.17.3` (`2026-12-29`, `main` `322b748a52`, `5,995` stars, `Apache-2.0` / `MIT`):** Fixed cross-compilation builds that set `PYO3_CROSS_LIB_DIR` (`#3451`, `#3464`).
* **Rapid December 2026 cadence:** Followed `v1.17.2` (`2026-12-28`), `v1.17.1` (`2026-12-25`), and `v1.17.0` (`2026-12-22`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `[tool.maturin]` inside `pyproject.toml`, validated against `maturin.schema.json`, plus CLI flags and `PYO3_CROSS_LIB_DIR`.
* **Trust scope:** Executes Cargo `build.rs` scripts, optional linker wrappers (`zig`), and PyPI uploads when invoked with `maturin publish`.
* **Keybindings:** None; non-interactive CLI build backend.

---

## Developer Workflow Analysis

1. **Declare backend:** Set `build-backend = "maturin"` inside external Python-binding projects.
2. **Develop locally:** Run `maturin develop` inside an isolated virtual environment.
3. **Cross-build wheels:** Pin `PYO3_CROSS_LIB_DIR` on `v1.17.3+` inside reproducible container builders.
4. **Gate publish step:** Require signed CI attestation before running `maturin publish`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,995` stars, `475` forks, `64` open issues, and `34` open PRs on `PyO3/maturin` (`Apache-2.0` and `MIT`).
* **Wheel build wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-31`):** Zero active advisories reported on `PyO3/maturin`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Credential exposure on publish:** Ambient PyPI tokens passed to `maturin publish` risk leakage inside unisolated CI runners.
* **Cross-build fragility:** Platform ABI mismatches (`PYO3_CROSS_LIB_DIR`, glibc floors) still drive frequent patch releases.

---

## Architectural Trade-offs and Limitations

* **PEP-517 convenience vs. non-Rust runtime dependency:** Bridges Rust into Python cleanly, yet introduces Python ABI maintenance outside pure-Rust crates.
* **External `Interop` vs. core ADE dependency:** Sharbh does not depend on Python interpreters or `maturin` at runtime.
* **Rapid patch cadence vs. pinning overhead:** Four releases in one week require explicit CI version pinning for reproducible builds.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `5,995` stars, `0` GHSAs. | High cross-build ABI complexity across targets. |
| Supports `pyo3`, `cffi`, `uniffi`, binary wheels. | Missing root `SECURITY.md` file. |

| Opportunities | Threats |
| :--- | :--- |
| `maturin.schema.json` aids editor validation. | Ambient PyPI token risk during `publish`. |
| First-class `AGENTS.md` and `deny.toml` hygiene. | Frequent patch churn (`v1.17.0`–`v1.17.3`). |

* **Strategic takeaway:** Keep **`maturin`** strictly as an optional external **`Interop`** tool for downstream users that expose Rust crates to Python.

---

## Competitive Positioning and TCO

| Dimension | maturin (`v1.17.3`) | cargo-zigbuild (`v0.25.1`) | cargo-dist (`v0.33.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`MIT`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Rust | Pure Rust |
| Primary role | Rust-to-Python wheel builder | Zig cross-linker wrapper | Release archive generator | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; eliminates Python `setuptools` extension maintenance costs.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Ships cross-platform manylinux and macOS wheels from shared Rust libraries with predictable CI recipes.
* **SRE / operator:** Avoids fragile C-toolchain drift when packaging native Python extensions inside containers.
* **Developer:** Tests Rust functions directly from Python notebooks via one `maturin develop` command.
* **Switching costs and lock-in:** Low — uses standard `pyproject.toml` PEP-517 tables; migration friction stays minor, and churn triggers include cross-compile ABI breakage or moving off Python bindings toward pure Rust or WebAssembly.

---

## STRIDE Threat Model

| Category | Risk in maturin (`v1.17.3`) | Mitigation in Sharbh (`srx` / External Lane) |
| :--- | :--- | :--- |
| **Spoofing** | Forged wheel uploaded via stolen PyPI token | Use OIDC trusted publishing only |
| **Tampering** | Compromised `build.rs` or base `Dockerfile` | Pin container digests and `Cargo.lock` |
| **Repudiation** | Unattested wheel artifact published | Sign release artifacts with Sigstore/SLSA |
| **Information Disclosure** | Ambient tokens read by `build.rs` scripts | Isolate build jobs from publish credentials |
| **Denial of Service** | Unbounded multi-arch wheel matrix jobs | Cap parallel targets and cache `target/` |
| **Elevation of Privilege** | Untrusted `pyproject.toml` triggers arbitrary build code | Run builds inside sandboxed CI containers |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Cross build fails on `PYO3_CROSS_LIB_DIR` | Medium | Medium | Broken release matrix | CI target check | Pin **`v1.17.3+`** (`#3451`/`#3464`) |
| PyPI token leaks in build logs | High | Low | Registry takeover | Secret scanner | Use OIDC; rotate token immediately |
| Unpinned `maturin` version breaks CI | Low | Medium | Non-reproducible wheel | Version lock check | Pin exact tag in CI workflow |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vulnerability triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust library teams distributing Python extensions, ML pipelines, and CLI wrappers via PyPI. |
| **Positioning & Messaging** | Zero-boilerplate Rust-to-Python wheel builder supporting `pyo3`, `cffi`, and `uniffi`. |
| **Distribution & Acquisition Channels** | Distributed via `PyO3/maturin` (`5,995` stars), PyPI, crates.io, and GitHub Releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); backed by the PyO3 ecosystem. |
| **Sales Motion & Adoption Loop** | Dramatic simplification over `setuptools-rust` drives immediate team adoption. |
| **Ecosystem, Partnerships & Moats** | Deep `PyO3` integration, `manylinux` containers, and `maturin.schema.json`. |
| **Retention, Expansion & Risks** | High stickiness inside Python/Rust shops; exposed to cross-platform ABI churn. |

### Sharbh Counter-GTM Playbook

* **Pure-Rust core first:** Keep Sharbh ADE crates free of Python runtime bindings (`maturin` stays optional **`Interop`**).
* **Isolated publish lane:** Separate untrusted `build.rs` compilation from OIDC registry publishing.
* **Peer alignment:** Sits beside `cargo-zigbuild` and `cargo-dist` inside external packaging workflows.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes maturin Effective Today

* Proven **`Apache-2.0`** and **`MIT`** Rust-to-Python wheel builder (`5,995` stars, `475` forks, `v1.17.3`) on Edition 2024 (`rust-version = "1.89"`), supporting `pyo3`, `cffi`, `uniffi`, binary wheels, `maturin.schema.json`, `deny.toml`, `PYO3_CROSS_LIB_DIR` fixes (`#3451`/`#3464`), and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External binding `Interop`:** Available strictly for external user workspaces that export Rust crates to Python.
* **Zero Python tax in core:** Keeps Sharbh's own binaries pure Rust with no interpreter dependency.
* **Hardened CI posture:** Recommends pinned `v1.17.3+` tags and OIDC trusted publishing rather than ambient tokens.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Coupling core ADE build flows to Python ABI cross-compilation matrices.
* Mixing untrusted `build.rs` compilation with registry publish credentials.
* Missing root `SECURITY.md` disclosure policy in high-reach supply-chain tools.

---

## Primary Sources

* [PyO3/maturin Repository (Apache-2.0 / MIT)](https://github.com/PyO3/maturin)
* [maturin `v1.17.3` Release Notes](https://github.com/PyO3/maturin/releases/tag/v1.17.3)

---

## Cross-References

* [cargo-zigbuild Dossier](../cargo-zigbuild/README.md)
* [cargo-dist Dossier](../cargo-dist/README.md)
* [cargo-chef Dossier](../cargo-chef/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
