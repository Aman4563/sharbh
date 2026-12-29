# Jib

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [GoogleContainerTools/jib](https://github.com/GoogleContainerTools/jib)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Java** (`jib-core`, `jib-cli`, `jib-maven-plugin`, `jib-gradle-plugin`, `jib-build-plan`, `jib-plugins-common`, `jib-maven-plugin-extension-api`, `jib-gradle-plugin-extension-api`) daemonless OCI and Docker image builder for Java applications
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Jib** (`GoogleContainerTools/jib`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `GoogleContainerTools/jib` | SPDX `Apache-2.0` | release `v0.14.0-cli` | stars `14462` | pushed `2026-12-16` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `jib-cli` (`v0.14.0-cli`) builds container images from JARs, WARs, or build plans without a Docker daemon. |
| **TUI** | None | Non-interactive build CLI and build-tool plugins; no terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Indirect | Runs inside Maven and Gradle toolchains invoked by Java IDEs; no standalone bundled IDE extension. |
| **Web** | None | Repository docs and GitHub pages only; no web console. |
| **Mobile** | None | No mobile application. |
| **Tablet** | None | No tablet interface. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `14,462` stars, `1,478` forks, `189` open issues, and `74` open PRs on `GoogleContainerTools/jib` (`master` branch, HEAD `56f029707e` committed `2026-12-16`).
* **Verified releases:** Latest CLI release **`v0.14.0-cli`** (`2026-12-16`); aligned library and plugin releases `v3.5.4-maven`, `v3.5.6-gradle`, and `v0.28.4-core` (`2026-12-12`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories on `GoogleContainerTools/jib`; repository ships **`SECURITY.md`** and displays an SLSA Level 2 badge.
* **Multi-module wrapper surface:** Ships Maven (`jib-maven-plugin`), Gradle (`jib-gradle-plugin`), standalone CLI (`jib-cli`), and plugin extension APIs (`jib-maven-plugin-extension-api`, `jib-gradle-plugin-extension-api`).

---

## Core Concepts and Technical Mechanisms

* **Daemonless OCI and Docker image builder (`jib-core`):** Constructs layered container images directly from Java build outputs and pushes them to registries without a local Docker daemon.
* **Separated application layers (`jib-build-plan`):** Splits dependencies, snapshot dependencies, resources, and classes into distinct layers so incremental code edits avoid pushing unchanged dependency blobs.
* **Build-tool plugin modules (`jib-maven-plugin`, `jib-gradle-plugin`):** Integrates container packaging directly into standard Maven and Gradle lifecycles without maintaining separate `Dockerfile` scripts.
* **Shared orchestration module (`jib-plugins-common`):** Centralizes image configuration resolution, authentication hooks, and base-image handling across both Maven and Gradle plugins.
* **Standalone CLI packaging (`jib-cli`):** Packages arbitrary files, JARs, and build plans outside Maven or Gradle build graphs (`v0.14.0-cli`).
* **Extension API contracts (`jib-maven-plugin-extension-api`, `jib-gradle-plugin-extension-api`):** Exposes typed hooks so teams customize `ContainerBuildPlan` metadata, labels, and layers during builds.
* **Java 25 default base image (`eclipse-temurin:25-jre`, `#4436`):** Moves the default base runtime image to `eclipse-temurin:25-jre` to align builds with current Java releases.
* **Java 25 main-method discovery (`#4432`):** Supports discovering modern Java 25 entry-point main methods when constructing container entrypoints automatically.
* **Hardened user-private cache (`v0.28.4-core`, `#4556`):** Moves the default application-layer cache out of shared `java.io.tmpdir` into a user-private subdirectory under `DEFAULT_BASE_CACHE_DIRECTORY` with owner-only POSIX permissions.
* **Supply-chain posture (`SECURITY.md`, SLSA 2):** Publishes security reporting instructions via `SECURITY.md` and ships an SLSA 2 badge on repository metadata.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `Jib` strictly as an optional external Java container-build **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Src["Java Project (Maven / Gradle / JAR)"] --> Jib["jib-core / jib-cli (v0.14.0-cli)"]
    Jib --> Plan["jib-build-plan (Layered OCI)"]
    Plan --> Cache["DEFAULT_BASE_CACHE_DIRECTORY (Owner-Only)"]
    Plan --> Reg["Container Registry (Daemonless Push)"]
    Sharbh["Sharbh / srx-verify (Java Interop)"] --> Jib
```

---

## Release Notes and Feature Evolution

* **`v0.14.0-cli` (`2026-12-16`, `master` `56f029707e`, `14,462` stars, `Apache-2.0`):** Current standalone CLI release aligned with the updated `jib-core` and Java 25 baseline.
* **`v0.28.4-core` (`2026-12-12`, `#4556`):** Moved the default application-layer cache from shared `java.io.tmpdir` to a user-private subdirectory under `DEFAULT_BASE_CACHE_DIRECTORY` with owner-only POSIX permissions.
* **`v3.5.4-maven` / `v3.5.6-gradle` (`2026-12-12`):** Synchronized Maven and Gradle plugins with `v0.28.4-core`, `eclipse-temurin:25-jre` defaults (`#4436`), and Java 25 main-method handling (`#4432`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Maven plugin XML (`pom.xml`), Gradle DSL (`build.gradle` / `build.gradle.kts`), `jib-cli` YAML build plans, and `jib-core` Java APIs.
* **Cache directory override:** Uses a user-private subdirectory under `DEFAULT_BASE_CACHE_DIRECTORY` (`#4556`) instead of shared `java.io.tmpdir`.
* **Trust scope:** Build plugins execute inside the project build graph; pin plugin versions (`v3.5.4-maven`, `v3.5.6-gradle`, `v0.28.4-core`) and verify base image digests such as `eclipse-temurin:25-jre`.
* **Keybindings:** None; non-interactive CLI and build plugins.

---

## Developer Workflow Analysis

1. **Configure plugin or plan:** Declare target image coordinates, base image digest, and entrypoint settings inside `pom.xml`, `build.gradle`, or a `jib-cli` build plan.
2. **Build without daemon:** Invoke Maven, Gradle, or `jib-cli` to assemble separate dependency and class layers inside `jib-core`.
3. **Push directly:** Authenticate through registry credential helpers and upload only modified layers directly to the OCI registry.
4. **Verify provenance:** Record resulting image digests and SBOM outputs inside `srx-verify` before deployment.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `14,462` stars, `1,478` forks, `189` open issues, and `74` open PRs on `GoogleContainerTools/jib` (`Apache-2.0`).
* **Build wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (build-time JVM invocation; no resident daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `GoogleContainerTools/jib`.
* **Shared temp cache remediation (`#4556`):** `v0.28.4-core` closed shared-`/tmp` cache exposure risks by moving default application-layer caches into owner-only user-private subdirectories under `DEFAULT_BASE_CACHE_DIRECTORY`.
* **Governance & provenance:** Ships `SECURITY.md` and an SLSA Level 2 badge; older pinned Maven/Gradle plugins before `v0.28.4-core` miss the cache-isolation hardening and Java 25 defaults.
* **Base-image churn:** Moving defaults to `eclipse-temurin:25-jre` (`#4436`) requires explicit base-image digest pinning for teams staying on older LTS JDKs.

---

## Architectural Trade-offs and Limitations

* **JVM-only specialization:** `jib-core` excels at layered Java artifacts, but cannot replace general-purpose multi-language OCI builders.
* **No Docker daemon required:** Eliminates privileged Docker-in-Docker CI runners while tying teams to Maven, Gradle, or `jib-cli` plugin schemas.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `14,462` stars, SLSA 2 badge. | Narrow Java-focused build scope. |
| Daemonless OCI push + owner-only cache (`#4556`). | `189` open issues and `74` open PRs backlog. |

| Opportunities | Threats |
| :--- | :--- |
| Java 25 defaults (`eclipse-temurin:25-jre`). | Unpinned base tags causing drift. |
| Reproducible layered CI without DinD. | Multi-language BuildKit/OCI convergence. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Jib` strictly as an optional external Java container-packaging **`Interop`** target pinned at `v0.28.4-core+` / `v0.14.0-cli+` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Jib (`v0.14.0-cli`) | Witness (`v0.12.0`) | Sonobuoy (`v0.57.6`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Java (`jib-core`) | Go (`go 1.26.5`) | Go (`go 1.26.11`) | Pure Rust |
| Primary role | Daemonless Java OCI build | Supply-chain attestation | K8s conformance runner | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; eliminates Docker-in-Docker runner overhead for Java fleets while requiring JDK maintenance and plugin version pinning.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Eliminates privileged Docker-in-Docker build nodes for Java microservices using daemonless registry pushes.
* **SRE / operator:** Tracks smaller incremental layer uploads and hardened user-private cache directories (`#4556`) across shared CI hosts.
* **Developer:** Packages Java 25 services from Maven or Gradle without writing or debugging `Dockerfile` layers.
* **Switching costs and lock-in:** Low-to-moderate — outputs standard OCI images compatible with every registry; migration friction centers on custom `jib-maven-plugin` or `jib-gradle-plugin` extension hooks, while churn triggers include polyglot monorepo standardization on BuildKit.

---

## STRIDE Threat Model

| Category | Risk in Jib (`v0.14.0-cli`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Floating `eclipse-temurin:25-jre` base tag | Pin immutable base-image SHA256 digests |
| **Tampering** | Poisoned shared `java.io.tmpdir` layer cache | Require `v0.28.4-core+` (`#4556` owner-only cache) |
| **Repudiation** | Missing build-time image provenance | Record output digest & SLSA attestations in `srx-verify` |
| **Information Disclosure** | Over-scoped registry push creds in CI | Use short-lived repo-scoped registry tokens |
| **Denial of Service** | Unbounded local layer cache growth | Configure cache quotas and periodic CI cleanup |
| **Elevation of Privilege** | Untrusted plugin extension code execution | Review extension API deps and pin plugin versions |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Shared temp cache race (`< v0.28.4-core`) | Medium | Medium | Corrupted or tampered CI layer | Version audit check | Upgrade to `v0.28.4-core+` |
| JDK version mismatch on `25-jre` default | Medium | Medium | Runtime `UnsupportedClassVersionError` | Smoke test on startup | Pin matching LTS JDK base digest |
| Registry credential helper failure | Low | Medium | Failed daemonless image push | Build exit status | Rotate or re-auth registry token |
| Plugin drift across multi-module repo | Low | Medium | Inconsistent OCI metadata/layers | Dependency lockfile audit | Pin aligned Maven/Gradle/CLI versions |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise Java platform teams and JVM-heavy engineering organizations running Kubernetes. |
| **Positioning & Messaging** | Build optimized Docker and OCI images for Java applications without a Docker daemon. |
| **Distribution & Acquisition Channels** | Distributed via Maven Central, Gradle Plugin Portal, and `GoogleContainerTools/jib` (`14,462` stars). |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); backed by Google open-source maintainers. |
| **Sales Motion & Adoption Loop** | Zero-friction drop-in inside existing `pom.xml` and `build.gradle` pipelines. |
| **Ecosystem, Partnerships & Moats** | Deep Maven/Gradle plugin maturity, SLSA 2 badge, and large JVM adoption base. |
| **Retention, Expansion & Risks** | Java-only scope faces competition from unified multi-language BuildKit workflows. |

### Sharbh Counter-GTM Playbook

* **Keep Sharbh core pure Rust:** Do not embed JVM container builders inside `srxd`.
* **Digest-pinned `Interop`:** Invoke `jib-cli` or Maven/Gradle plugins externally with `v0.28.4-core+` cache isolation and digest pinning (`ADR-0008`).
* **Unified verification:** Archive built OCI digests and scan receipts uniformly inside `srx-verify`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Jib Effective Today

* Mature **`Apache-2.0`** daemonless Java image builder (`14,462` stars, `1,478` forks) shipping `jib-core`, `jib-cli` (`v0.14.0-cli`), Maven/Gradle plugins (`v3.5.4-maven`, `v3.5.6-gradle`), Java 25 defaults (`#4436`, `#4432`), SLSA 2 badge, `SECURITY.md`, and owner-only cache isolation (`#4556`).

### 2. How Sharbh Outperforms or Uses It

* **External JVM `Interop`:** Keeps JVM packaging strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).
* **Hardened version policy:** Expects `v0.28.4-core+` (`#4556`) and immutable base-image digests inside `srx-verify` checks.
* **Peer alignment:** Sits beside `buildkit`, `ko`, and `copacetic` for language-specific OCI packaging and patching.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Placing default container layer caches inside world-writable `java.io.tmpdir`.
* Shipping unpinned floating base-image tags inside reproducible CI pipelines.
* Embedding JVM runtime dependencies inside a local-first Rust ADE.

---

## Primary Sources

* [GoogleContainerTools/jib Repository (Apache-2.0)](https://github.com/GoogleContainerTools/jib)
* [Jib `v0.14.0-cli` Release Notes](https://github.com/GoogleContainerTools/jib/releases/tag/v0.14.0-cli)
* [Jib `v0.28.4-core` Release Notes](https://github.com/GoogleContainerTools/jib/releases/tag/v0.28.4-core)
* [Jib Security Policy (`SECURITY.md`)](https://github.com/GoogleContainerTools/jib/blob/master/SECURITY.md)

---

## Cross-References

* [Copacetic Dossier](../copacetic/README.md)
* [Witness Dossier](../witness/README.md)
* [Sonobuoy Dossier](../sonobuoy/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
