# Pkl

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [apple/pkl](https://github.com/apple/pkl) *(`pkl-lang.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE.txt`, `NOTICE.txt`, and `THIRD-PARTY-NOTICES.txt` verified)
* **Language / Stack:** **Java / Kotlin / C** configuration-as-code language with validation, formatting, profiling, and multi-language bindings (`pkl-cli/`, `pkl-core/`, `pkl-parser/`, `pkl-server/`, `pkl-formatter/`, `pkl-doc/`, `pkl-executor/`, `pkl-profiler/`, `pkl-codegen-java/`, `pkl-codegen-kotlin/`, `pkl-config-java/`, `pkl-config-kotlin/`, `pkl-gradle/`, `pkl-tools/`, `libpkl/`, `stdlib/`, `bench/`, `docs/`, `build-logic/`, `build.gradle.kts`, `settings.gradle.kts`, `settings-gradle.lockfile`, `CMakeLists.txt`, `LICENSE.txt`, `NOTICE.txt`, `THIRD-PARTY-NOTICES.txt`, `SECURITY.md`, `MAINTAINERS.adoc`, `CONTRIBUTING.adoc`, `DEVELOPMENT.adoc`, `README.adoc`, `.editorconfig`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Pkl** (`apple/pkl`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apple/pkl` | SPDX `Apache-2.0` | release `0.33.2` | stars `11,615` | pushed `2026-12-21` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `pkl` CLI (`pkl-cli/`) alongside formatter (`pkl-formatter/`), doc generator (`pkl-doc/`), and profiler (`pkl-profiler/`). |
| **TUI** | None | Headless configuration language compiler and CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships server mode (`pkl-server/`) supporting external IDE plugins outside this repo. |
| **Web** | None | Docs hosted at `pkl-lang.org` (`docs/`); no web console. |
| **Mobile** | None | Configuration language toolchain only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `11,615` stars, `443` forks, and `183` open issues on `apple/pkl` (`main` branch).
* **Verified releases:** `0.33.2` (`2026-12-17`), `0.33.1` (`2026-11-18`), `0.33.0` (`2026-11-05`), `0.32.2` (`2026-10-21`), and `0.32.1` (`2026-07-23`), pushed `2026-12-21`.
* **Build & attribution hygiene:** Tracks `settings-gradle.lockfile`, `CMakeLists.txt`, `LICENSE.txt`, `NOTICE.txt`, `THIRD-PARTY-NOTICES.txt`, `SECURITY.md`, and `MAINTAINERS.adoc`.
* **Multi-module structure:** Separates parser (`pkl-parser/`), core evaluator (`pkl-core/`), native library (`libpkl/`), and language codegen modules.

---

## Core Concepts and Technical Mechanisms

* **Programmable config language (`pkl-core/`, `pkl-parser/`, `stdlib/`):** Evaluates typed, validated configuration modules and emits static formats such as YAML or JSON.
* **Dedicated CLI and tooling (`pkl-cli/`, `pkl-formatter/`, `pkl-doc/`, `pkl-profiler/`):** Bundles formatting, API documentation generation, and evaluation profiling in one repo.
* **Embedded server & executor (`pkl-server/`, `pkl-executor/`):** Supports out-of-process evaluation for IDE integrations and sandboxed evaluation workflows.
* **Java and Kotlin codegen (`pkl-codegen-java/`, `pkl-codegen-kotlin/`, `pkl-config-java/`, `pkl-config-kotlin/`):** Generates strongly typed bindings directly from schemas.
* **Native C API (`libpkl/`, `CMakeLists.txt`):** Exposes embedding hooks for non-JVM hosts and tooling.
* **Gradle build integration (`pkl-gradle/`, `build.gradle.kts`, `settings-gradle.lockfile`):** Locks dependencies reproducibly across the JVM build graph.
* **Dedicated benchmark suite (`bench/`):** Tracks evaluation performance changes across language releases.
* **Strong adoption (`11,615` stars, `443` forks):** Widely evaluated alternative to raw YAML templates and sprawling Helm charts.
* **Consistent pre-1.0 cadence (`0.33.2`, `0.33.1`, `0.33.0`, `0.32.2`, `0.32.1`):** Five releases shipped across five months through December `2026`.
* **Complete attribution (`LICENSE.txt`, `NOTICE.txt`, `THIRD-PARTY-NOTICES.txt`, `SECURITY.md`):** Documents permissive **`Apache-2.0`** licensing and security reporting clearly.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust with zero JVM dependency and classifies **`Apache-2.0`** `Pkl` strictly as an optional external configuration-generation **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Src["Pkl Modules & stdlib/"] --> Parser["pkl-parser/ & pkl-core/"]
    Parser --> CLI["pkl-cli/ & pkl-formatter/"]
    Parser --> Server["pkl-server/ & pkl-executor/"]
    CLI --> Out["Static YAML / JSON / Typed Bindings"]
    Sharbh["Sharbh / srx-verify (Config Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`0.33.2` (`2026-12-17`, pushed `2026-12-21`, `11,615` stars, `Apache-2.0`):** Latest patch after `0.33.1` (`2026-11-18`), `0.33.0` (`2026-11-05`), `0.32.2` (`2026-10-21`), and `0.32.1` (`2026-07-23`).
* **Rapid pre-1.0 maturation:** Monthly patch and minor velocity with `183` open issues across `11,615` stars.
* **Active December 2026 commits:** Fresh patches show steady production hardening ahead of `1.0`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `build.gradle.kts`, `settings-gradle.lockfile`, `CMakeLists.txt`, `stdlib/`, and `pkl-cli/`.
* **Security scope:** Restrict module read and HTTP import allowlists when evaluating untrusted repository `.pkl` files, isolate untrusted evaluations inside `pkl-executor/` sandboxes, pin `0.33.2` binary digests, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None in core repo; IDE integrations live outside this repository.

---

## Developer Workflow Analysis

1. **Pin `0.33.2` CLI release:** Verify binary checksums before running in CI pipelines.
2. **Validate config schemas locally:** Run `pkl-cli/` with strict module-read allowlists against repository configs.
3. **Render deterministic outputs:** Emit static YAML manifests for Kubernetes or deployment tools.
4. **Archive receipts:** Record pinned `0.33.2` tags, module allowlists, and generated config hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `11,615` stars, `443` forks, and `183` open issues on `apple/pkl` (`Apache-2.0`).
* **Evaluation latency & native RSS:** `Unmeasured` inside the Sharbh benchmark harness (`bench/` exists upstream).
* **Idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Untrusted module evaluation:** Arbitrary `.pkl` files can read local files or fetch network modules unless allowlists fail closed.
* **Pre-1.0 language churn:** Rapid `0.32` to `0.33` minors demand version pinning across teams and CI runners.
* **Non-Rust build footprint:** Core implementation uses JVM/Kotlin/Gradle rather than pure Rust.

---

## Architectural Trade-offs and Limitations

* **Typed config language vs. `ytt` / `Helmfile`:** Stronger static validation and codegen than YAML overlay tools (`ytt`), with a heavier toolchain and new language learning curve.
* **Pre-1.0 `0.33.x` vs. mature JSON/YAML:** Cleaner large-scale authoring while adding an external build step before deployment.
* **External `Interop` vs. embedded runtime:** Sharbh keeps JVM/external config compilers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Strong **`Apache-2.0`** config language (`11,615` stars). | Pre-`1.0` (`0.33.2`) syntax and runtime churn. |
| Rich tooling (`pkl-formatter/`, `pkl-doc/`, `SECURITY.md`). | Untrusted evals need strict import/read limits. |

| Opportunities | Threats |
| :--- | :--- |
| Replaces brittle YAML templates in large fleets. | `CUE`, `ytt`, and `OpenTofu` compete directly. |
| `libpkl/` enables embedding in non-JVM hosts. | Teams resist learning a new config language. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Pkl` as an optional external config-authoring **`Interop`** target beside `ytt`, `Helmfile`, and `Terragrunt` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Pkl (`0.33.2`) | ytt | Terragrunt (`v1.2.4`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Java/Kotlin/C | Go (YAML overlays) | Go (IaC wrapper) | Pure Rust (`srx-verify`) |
| Primary focus | Typed config-as-code | K8s YAML templating | IaC stack orchestration | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb language onboarding, IDE plugin setup, and CI compiler pinning.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants schema-validated config generation replacing fragile string-templated YAML (`0.33.2`).
* **SRE / operator:** Wants deterministic builds (`settings-gradle.lockfile`) and complete third-party notices (`NOTICE.txt`).
* **Developer:** Wants IDE autocomplete (`pkl-server/`), formatting (`pkl-formatter/`), and fast feedback on bad fields.
* **Switching costs and lock-in:** Low for output (emits standard YAML/JSON), moderate for authoring (team modules written in `.pkl`).

---

## STRIDE Threat Model

| Category | Risk in Pkl (`0.33.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Poisoned remote module alters output | Pin module digests and restrict HTTPS hosts |
| **Tampering** | Untrusted PR edits shared `.pkl` templates | Require GitOps review and diff emitted YAML |
| **Repudiation** | Missing record of compiler version used | Log pinned `0.33.2` hash in `srx-verify` |
| **Information Disclosure** | Unrestricted `read` accesses local secrets | Run evaluator with fail-closed read allowlist |
| **Denial of Service** | Recursive module exhausts CPU/memory | Enforce evaluation timeout and memory caps |
| **Elevation of Privilege** | External reader plugin executes shell code | Disable untrusted external readers in CI |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Untrusted `.pkl` reads host secret | High | Medium | Credential exposure | Policy allowlist failure | Fail closed and run inside sandbox |
| Pre-1.0 compiler mismatch | Medium | Medium | Diff drift across CI/dev | Version check error | Pin `0.33.2` across local and CI |
| Runaway evaluation loop | Medium | Low | CI timeout | Watchdog kill | Set explicit evaluator timeout |
| Broken external module fetch | Medium | Low | Blocked build pipeline | Fetch failure log | Vendor or mirror immutable packages |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform, backend, and Kubernetes teams outgrowing untyped YAML and Helm templates. |
| **Positioning & Messaging** | Markets a configuration-as-code language with rich validation and tooling (`pkl-lang.org`). |
| **Distribution & Acquisition Channels** | Distributed via `apple/pkl` (`11,615` stars), native binaries, Gradle, and package managers. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no hosted SaaS tier in repository metadata. |
| **Sales Motion & Adoption Loop** | Adopted organically for schema-heavy config repos and JVM/Kubernetes codebases. |
| **Ecosystem, Partnerships & Moats** | `11,615` stars, Apple stewardship, `pkl-doc/`, `libpkl/`, `SECURITY.md`. |
| **Retention, Expansion & Risks** | Competes with `CUE`, `Jsonnet`, `ytt`, and standard YAML tooling. |

### Sharbh Counter-GTM Playbook

* **Zero JVM runtime in core:** Keep Sharbh core pure Rust with zero embedded Pkl/JVM dependency.
* **Clean optional `Interop`:** Record pinned `0.33.2` hashes, allowlists, and emitted YAML diffs inside `srx-verify` (`ADR-0008`).
* **Fail-closed evals:** Restrict file reads and network module imports by default for untrusted repos.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Pkl Effective Today

* Ships an **`Apache-2.0`** configuration language (`0.33.2`, `11,615` stars, `443` forks, `183` issues) with `pkl-cli/`, `pkl-formatter/`, `pkl-doc/`, `pkl-server/`, `libpkl/`, `NOTICE.txt`, `THIRD-PARTY-NOTICES.txt`, and `SECURITY.md`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Runs `pkl` only as an optional out-of-process generator (`ADR-0008`).
* **Evaluation receipts:** Tracks pinned `0.33.2` tags, import allowlists, and rendered YAML hashes inside `srx-verify`.
* **Peer alignment:** Sits beside `ytt`, `Helmfile`, and `Terragrunt` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Evaluating untrusted repository configuration scripts with unrestricted host filesystem reads.
* Bundling JVM-based compilers into local developer ADE core binaries.
* Deploying unpinned pre-1.0 generated configs without diff review.

---

## Primary Sources

* [apple/pkl Repository (Apache-2.0)](https://github.com/apple/pkl)
* [Pkl Official Site](https://pkl-lang.org)
* [Pkl `0.33.2` Release Notes](https://github.com/apple/pkl/releases/tag/0.33.2)
* [Pkl `LICENSE.txt` (Apache-2.0)](https://github.com/apple/pkl/blob/main/LICENSE.txt)
* [Pkl `SECURITY.md`](https://github.com/apple/pkl/blob/main/SECURITY.md)

---

## Cross-References

* [Terragrunt Dossier](../terragrunt/README.md)
* [Helmfile Dossier](../helmfile/README.md)
* [ytt Dossier](../ytt/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
