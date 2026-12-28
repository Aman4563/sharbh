# idpbuilder

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [cnoe-io/idpbuilder](https://github.com/cnoe-io/idpbuilder)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CLI bootstrapping local Internal Developer Platform stacks on `kind` (`api/`, `docs/`, `globals/`, `hack/`, `main.go`, `pkg/`, `tests/`, `.devcontainer/`, `.goreleaser.yaml`, `.pre-commit-config.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **idpbuilder** (`cnoe-io/idpbuilder`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cnoe-io/idpbuilder` | SPDX `Apache-2.0` | release `v0.10.2` | stars `335` | pushed `2026-12-27` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `idpbuilder` Go CLI (`main.go`, `pkg/`) spinning up local `kind`-based IDP stacks. |
| **TUI** | None | Headless CLI bootstrapper only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Dev-platform CLI; includes `.devcontainer/` for contributor setups. |
| **Web** | None | Launches external web UIs (`argocd`, `backstage`) inside `kind`; no standalone web UI. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `335` stars, `99` forks, and `88` open issues on `cnoe-io/idpbuilder` (`main` branch).
* **Verified releases:** Stable `v0.10.2` (`2026-04-13`), `v0.10.1` (`2025-08-30`), `v0.10.0` (`2025-08-26`), and `v0.9.1` (`2025-08-04`), plus prerelease `v0.11.0-nightly.20261227` (`2026-12-27`), pushed `2026-12-27` (**~8.5-month stable release gap since `v0.10.2`**).
* **Tooling & repo hygiene:** Ships `.goreleaser.yaml`, `.pre-commit-config.yaml`, `.devcontainer/`, `api/`, `docs/`, `globals/`, `hack/`, and `tests/`.
* **Security reporting note:** **No root `SECURITY.md` observed and `securityPolicyUrl: null`**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Single-command IDP bootstrap (`main.go`, `pkg/`, `globals/`):** Creates local `kind` clusters preloaded with GitOps and portal components such as `argocd` and `backstage`.
* **Declarative package API (`api/`, `docs/`):** Models composable platform add-on packages for reproducible internal developer environments.
* **Nightly vs. stable release gap (`v0.10.2`, `v0.11.0-nightly.20261227`):** Active commits ship nightly builds (`2026-12-27`), while ~8.5 months elapsed since stable `v0.10.2` (`2026-04-13`).
* **Local container dev loop (`.devcontainer/`, `tests/`, `hack/`):** Standardizes contributor environments and integration testing.
* **Release & hook tooling (`.goreleaser.yaml`, `.pre-commit-config.yaml`):** Automates static Go binaries and repo lint gates.
* **Moderate open backlog (`88` open issues across `335` stars):** Reflects multi-component package compatibility churn across local container runtimes.
* **Missing security pointer:** No root `SECURITY.md` observed and `securityPolicyUrl: null`.
* **Local loopback/ingress trust boundary:** Exposes bundled `argocd` / `backstage` portals locally; binding outside loopback exposes default dev credentials.
* **Complements `kind`, `argocd`, & `backstage`:** Orchestrates those three peers into one disposable local sandbox cluster.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `idpbuilder` strictly as an optional external local-IDP **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Dev["Developer Workstation"] --> CLI["idpbuilder CLI (v0.10.2)"]
    CLI --> Kind["Local kind Cluster"]
    Kind --> Argo["argocd"]
    Kind --> BS["backstage Portal"]
    Sharbh["Sharbh / srx-verify (Local IDP Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v0.10.2` (`2026-04-13`, pushed `2026-12-27`, `335` stars, `Apache-2.0`):** Latest stable release after `v0.10.1` (`2025-08-30`), `v0.10.0` (`2025-08-26`), and `v0.9.1` (`2025-08-04`).
* **`v0.11.0-nightly.20261227` (`2026-12-27` prerelease):** Confirms active development despite ~8.5-month stable tag gap.
* **Pre-1.0 bootstrapper:** Strictly intended for local dev/evaluation rather than production clusters.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `api/`, `docs/`, `globals/`, `.devcontainer/`, and `.goreleaser.yaml`.
* **Security scope:** Keep bootstrapped `kind` clusters and portals bound strictly to loopback, never reuse local dev credentials or manifests in production, pin `v0.10.2` checksums (avoid unreviewed nightlies in CI), and note **no root `SECURITY.md` and `securityPolicyUrl: null`**.
* **Keybindings:** None; headless CLI bootstrapper.

---

## Developer Workflow Analysis

1. **Pin stable binary (`v0.10.2`):** Verify release SHA256 checksums before bootstrapping local clusters.
2. **Launch isolated sandbox:** Spin up a disposable `kind` cluster bound strictly to localhost.
3. **Evaluate platform packages:** Test `argocd` and `backstage` package definitions cleanly before promoting to real staging.
4. **Archive receipts:** Store `v0.10.2` pins and package digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `335` stars, `99` forks, and `88` open issues on `cnoe-io/idpbuilder` (`Apache-2.0`).
* **Bootstrap time & peak RAM:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI launching external containers).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `cnoe-io/idpbuilder`.
* **No root `SECURITY.md` and `securityPolicyUrl: null`:** Missing repo-level disclosure pointer.
* **Stable-release lag (`~8.5` months):** Users wanting recent fixes face choosing between older `v0.10.2` and moving `nightly` prereleases.
* **Dev-credential & host-Docker risk:** Requires local container runtime access and generates dev-only portal access settings unsafe outside loopback.

---

## Architectural Trade-offs and Limitations

* **`idpbuilder` vs. raw `kind` + GitOps scripts:** Lowers onboarding friction for local platform engineering demos, at the cost of extra RAM/CPU and abstraction over `kind` + `argocd`.
* **Go CLI vs. pure Rust:** Standard cloud-native dev tool, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps local-IDP bootstrappers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, zero CVEs, active nightly builds. | ~8.5-month stable gap (`v0.10.2`). |
| One-command `kind` + `argocd` + `backstage` stack. | No root `SECURITY.md` & `securityPolicyUrl: null`. |

| Opportunities | Threats |
| :--- | :--- |
| Accelerates local platform-engineering labs. | Heavy local RAM footprint limits laptops. |
| Standardized CNOE package demos. | Teams script `kind` + Helm/Argo directly. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `idpbuilder` strictly as an optional external local-IDP **`Interop`** target beside `kind`, `argocd`, and `backstage` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | idpbuilder (`v0.10.2`) | kind | backstage | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI) | Go (CLI) | TypeScript/Node | Pure Rust (`srx-verify`) |
| Primary role | Local IDP stack | Local K8s cluster | Developer portal | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund local workstation RAM/CPU and dev-stack upkeep.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants a repeatable local `kind` + `argocd` + `backstage` lab for testing platform templates (`v0.10.2`).
* **SRE / operator:** Wants disposable sandbox clusters isolated from real cloud accounts and credentials.
* **Developer:** Wants a single local command to preview internal developer portal integrations.
* **Switching costs and lock-in:** Low — wraps standard `kind`, `argocd`, and Kubernetes YAML assets.

---

## STRIDE Threat Model

| Category | Risk in idpbuilder (`v0.10.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Dev portal exposed on LAN | Bind local cluster ports strictly to loopback |
| **Tampering** | Unreviewed nightly alters behavior | Pin stable `v0.10.2` SHA256 checksums |
| **Repudiation** | Missing record of tested package | Archive `v0.10.2` pins in `srx-verify` |
| **Information Disclosure** | Real cloud creds pasted in dev cluster | Ban production secrets inside local labs |
| **Denial of Service** | Heavy stack exhausts laptop RAM | Stop disposable `kind` clusters when idle |
| **Elevation of Privilege** | Docker socket exposure in dev cluster | Isolate inside ephemeral dev VM if needed |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Dev creds copied to prod | High | Low | Weakened prod access | GitOps policy review | Rotate creds & enforce prod auth |
| Nightly breakages | Medium | Medium | Broken local lab | CLI exit code | Stay pinned on stable `v0.10.2` |
| Laptop resource exhaustion | Low | High | Slow workstation | Host RAM monitor | Delete disposable `kind` cluster |
| Missing `SECURITY.md` | Low | Medium | Delayed vuln contact | Policy audit | Track CNOE repo issues |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and CNOE adopters building local Kubernetes IDP sandboxes. |
| **Positioning & Messaging** | CLI bootstrapping a complete Internal Developer Platform locally on `kind` (`cnoe-io`). |
| **Distribution & Acquisition Channels** | Distributed via `cnoe-io/idpbuilder` (`335` stars), `.goreleaser.yaml`, and CNOE community. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNOE open-source initiative. |
| **Sales Motion & Adoption Loop** | Adopted via conference demos, tutorials, and platform-engineering starter kits. |
| **Ecosystem, Partnerships & Moats** | Bundles `kind`, `argocd`, and `backstage` into one composable workflow. |
| **Retention, Expansion & Risks** | ~8.5-month stable lag, `88` issues, and missing `SECURITY.md` limit CI use. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust (`<= 180 MiB` PSS) and leave container labs external.
* **Sandbox-only `Interop`:** Record `v0.10.2` pins inside `srx-verify` (`ADR-0008`).
* **Loopback-only posture:** Keep all local evaluation portals isolated from LAN interfaces.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes idpbuilder Effective Today

* Provides an **`Apache-2.0`** local IDP bootstrapper (`v0.10.2`, `335` stars, `99` forks, `88` issues) uniting `kind`, `argocd`, and `backstage` with active nightly builds and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps container-stack bootstrappers strictly out-of-process (`ADR-0008`).
* **Sandbox receipts:** Tracks `v0.10.2` pins and package definitions inside `srx-verify`.
* **Peer alignment:** Sits beside `kind`, `argocd`, and `backstage` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Leaving an ~8.5-month gap between stable releases while relying on moving nightlies.
* Omitting a root `SECURITY.md` or `securityPolicyUrl` on developer bootstrap tools.
* Embedding multi-container IDP launchers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [cnoe-io/idpbuilder Repository (Apache-2.0)](https://github.com/cnoe-io/idpbuilder)
* [idpbuilder `v0.10.2` Release Notes](https://github.com/cnoe-io/idpbuilder/releases/tag/v0.10.2)
* [idpbuilder `v0.11.0-nightly.20261227` Prerelease](https://github.com/cnoe-io/idpbuilder/releases/tag/v0.11.0-nightly.20261227)
* [idpbuilder `LICENSE` (Apache-2.0)](https://github.com/cnoe-io/idpbuilder/blob/main/LICENSE)

---

## Cross-References

* [kind Dossier](../kind/README.md)
* [Argo CD Dossier](../argocd/README.md)
* [Backstage Dossier](../backstage/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
