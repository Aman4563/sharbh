# OLM v1 (operator-controller)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [operator-framework/operator-controller](https://github.com/operator-framework/operator-controller) | [operator-framework.github.io/operator-controller](https://operator-framework.github.io/operator-controller/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.5`, `cert-manager v1.21.3`, `containerd v1.7.36`, `blang/semver/v4`, `Masterminds/semver/v3 v3.5.0`, `cucumber/godog v0.16.0`) central component of **Operator Lifecycle Manager (OLM) v1** (`cmd/`, `api/`, `internal/`, `helm/`, `manifests/`, `config/`, `Dockerfile.operator-controller`, `Dockerfile.catalogd`, `Dockerfile.object-controller`, `crd-diff-config.yaml`, `DCO`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OLM v1 (operator-controller)** (`operator-framework/operator-controller`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `operator-framework/operator-controller` | SPDX `Apache-2.0` | release `v1.12.0` | stars `222` | pushed `2026-12-24` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes extension manager installed via `helm/` or `install.sh`. |
| **TUI** | None | Headless Kubernetes controller suite only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster extension controller; no bundled IDE extension. |
| **Web** | None | Docs hosted at `operator-framework.github.io/operator-controller/` (`docs/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `222` stars, `94` forks, `18` open issues, and `27` open PRs on `operator-framework/operator-controller` (`main` branch, HEAD `de8fa67e9d` committed `2026-12-22`, pushed `2026-12-24`).
* **Verified releases:** Latest **`v1.12.0`** (`2026-09-24`), after `v1.11.0` (`2026-07-23`), `v1.10.0` (`2026-06-11`), and `v1.9.0` (`2026-06-08`).
* **Active successor to OLM v0:** Directly replaces maintenance-mode `operator-framework/operator-lifecycle-manager` (OLM v0) with modular `operator-controller`, `catalogd`, and `object-controller` binaries.
* **Security reporting note:** **No root `SECURITY.md` observed**; ships `DCO`, `crd-diff-config.yaml`, and `cert-manager` TLS plumbing; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Modular OLM v1 architecture:** Splits extension packaging and lifecycle cleanly into `operator-controller`, `catalogd`, and `object-controller` (`Dockerfile.operator-controller`, `Dockerfile.catalogd`, `Dockerfile.object-controller`).
* **Extension installation API (`api/`, `internal/`):** Provides declarative Kubernetes APIs for packaging, discovering, installing, and upgrading cluster extensions without OLM v0's opaque `Subscription`/`InstallPlan` complexity.
* **TLS & certificate management (`cert-manager v1.21.3`):** Pairs with `cert-manager` for secure in-cluster webhook/catalog transport.
* **CRD compatibility gating (`crd-diff-config.yaml`):** Tracks schema diffs across releases to catch breaking API changes early.
* **Helm & scripted installation (`helm/`, `install.sh`):** Supports both Helm chart deployment and single-command release installers.
* **Active release cadence:** Ships frequent minor releases (`v1.9.0` -> `v1.12.0`) alongside continuous dependency updates (`prometheus/common v0.70.0`).
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `OLM v1 (operator-controller)` strictly as an optional external Kubernetes extension-lifecycle **`Interop`** controller (`ADR-0008`).

```mermaid
flowchart LR
    Cat["catalogd (Catalog API)"] --> OC["operator-controller (v1.12.0)"]
    OC --> Obj["object-controller (Manifests)"]
    Obj --> K8s["Cluster Extensions / CRDs"]
    Cert["cert-manager"] -->|"TLS Certs"| OC
    Sharbh["Sharbh / srx-verify (Lifecycle Interop)"] --> OC
```

---

## Release Notes and Feature Evolution

* **`v1.12.0` (`2026-09-24`, pushed `2026-12-24`, `222` stars, `Apache-2.0`):** Routine release bumping `prometheus/common` (`0.69.0 -> 0.70.0`) and dependencies.
* **`v1.11.0` (`2026-07-23`), `v1.10.0` (`2026-06-11`), & `v1.9.0` (`2026-06-08`):** Added network policy for `prometheus-operator` in E2E tests, improved error handling, and updated dependencies.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Helm charts (`helm/`), `manifests/`, `config/`, and `install.sh` release bundles.
* **Dependencies:** Requires `cert-manager` for TLS certificate provisioning (`cert-manager v1.21.3`).
* **Security scope:** Restrict allowed catalogs in `catalogd`, scope RBAC granted to installed extensions carefully, pin `v1.12.0` digests, and note **no root `SECURITY.md` observed**.
* **Keybindings:** None; headless Kubernetes controller suite.

---

## Developer Workflow Analysis

1. **Choose v1 over v0:** Prefer `operator-controller` (`OLM v1`) over maintenance-mode `OLM v0` for greenfield operator-lifecycle deployments.
2. **Install with `cert-manager`:** Deploy `helm/` manifests and verify `catalogd` / `operator-controller` TLS readiness.
3. **Restrict catalogs:** Allowlist only trusted internal or signed catalog registries.
4. **Archive receipts:** Record `v1.12.0` digests and extension manifests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `222` stars, `94` forks, `18` open issues, and `27` open PRs on `operator-framework/operator-controller` (`Apache-2.0`).
* **Install reconciliation latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (three external Go controller pods).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `operator-framework/operator-controller`.
* **No root `SECURITY.md`:** Lacks a repo-local vulnerability disclosure file; relies on Operator Framework org processes.
* **Privileged extension supply chain:** Controls installation of CRDs and ClusterRoles from catalog images — untrusted catalogs compromise the cluster.
* **Smaller adoption base vs. Helm/OLM v0:** At `222` stars (`94` forks), community adoption still trails mature Helm and GitOps tools.

---

## Architectural Trade-offs and Limitations

* **OLM v1 vs. OLM v0 vs. Helm:** Fixes OLM v0's monolithic complexity via modular `catalogd` + `operator-controller` + `object-controller`, while adding `cert-manager` dependency and remaining heavier than plain Helm charts for simple apps.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, active OLM v1 successor. | Small star base (`222`); no `SECURITY.md`. |
| Clean modular `catalogd` + `crd-diff` split. | Requires `cert-manager` + broad RBAC. |

| Opportunities | Threats |
| :--- | :--- |
| Official migration target off OLM v0. | Dominance of Helm, Argo CD, and Flux. |
| Better UX over v0 SAT/InstallPlan graphs. | Untrusted catalog supply-chain risk. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `OLM v1 (operator-controller)` strictly as an optional external Kubernetes extension-lifecycle **`Interop`** target preferred over maintenance-mode OLM v0 (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | OLM v1 (`v1.12.0`) | OLM v0 (`v0.46.0`) | Helm | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** (maint mode) | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.5`) | Go (`go 1.26.5`) | Go CLI | Pure Rust (`srx-verify`) |
| Primary role | Active operator lifecycle | Legacy operator lifecycle | Chart packaging | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb `cert-manager` upkeep, three-controller memory overhead, and catalog registry governance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Replaces maintenance-mode OLM v0 clusters with modular OLM v1 (`operator-controller`, `catalogd`, `object-controller`).
* **SRE / operator:** Tracks CRD compatibility via `crd-diff-config.yaml` and manages catalog TLS cleanly via `cert-manager`.
* **Developer:** Installs Kubernetes extensions declaratively from curated internal catalogs without hand-editing raw RBAC bundles.
* **Switching costs and lock-in:** Moderate — migrating off OLM v0 requires translating `Subscription`/`CatalogSource` specs to OLM v1 APIs; main churn trigger is choosing plain Helm/GitOps instead.

---

## STRIDE Threat Model

| Category | Risk in OLM v1 (`v1.12.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue catalog impersonates official source | Enforce `cert-manager` TLS & registry allowlists |
| **Tampering** | Compromised extension image or bundle | Verify image digests & pin `v1.12.0` |
| **Repudiation** | Unrecorded extension upgrade | Track extension CRs & versions in `srx-verify` |
| **Information Disclosure** | Extension reads unauthorized Secrets | Scope ServiceAccount RBAC tightly |
| **Denial of Service** | Oversized catalog exhausts `catalogd` | Apply pod memory limits & curated catalogs |
| **Elevation of Privilege** | Extension installer holds cluster-admin | Restrict who can create cluster-scoped CRs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `cert-manager` cert expiry | High | Low | Broken `catalogd` / webhooks | Cert expiry metric | Renew cert & restart controller |
| Malicious catalog entry | Critical | Low | Cluster-wide compromise | Registry/RBAC policy | Revoke catalog & audit CRDs |
| Breaking CRD upgrade | Medium | Medium | Broken operator consumers | `crd-diff-config.yaml` CI | Pin previous extension version |
| Missing root `SECURITY.md` | Low | Low | Advisory lookup friction | Policy audit | Monitor Operator Framework org |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes and OpenShift platform teams migrating off OLM v0 to declarative extension lifecycle APIs. |
| **Positioning & Messaging** | New and improved OLM v1 successor to maintenance-mode OLM v0. |
| **Distribution & Acquisition Channels** | Distributed via `operator-framework/operator-controller` (`222` stars), Helm, and OpenShift/OperatorHub roadmap. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Operator Framework community project. |
| **Sales Motion & Adoption Loop** | Driven by OLM v0 maintenance-mode notice pointing directly to this repo. |
| **Ecosystem, Partnerships & Moats** | Official Operator Framework succession and modular `catalogd` design. |
| **Retention, Expansion & Risks** | Smaller standalone adoption vs. Helm, Argo CD, and Flux. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave operator lifecycle suites external.
* **Verified `Interop` receipts:** Pin `v1.12.0` digests and prefer OLM v1 over v0 inside `srx-verify` (`ADR-0008`).
* **Curated catalogs only:** Never bind untrusted public registries directly to privileged installers.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OLM v1 (operator-controller) Effective Today

* Offers the active **`Apache-2.0`** successor to maintenance-mode OLM v0 (`v1.12.0`, `222` stars, `94` forks) with clean modular separation (`operator-controller`, `catalogd`, `object-controller`), `crd-diff-config.yaml`, `cert-manager` TLS, `DCO`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps extension-lifecycle controllers strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v1.12.0` digests and OLM v0 -> v1 preference inside `srx-verify`.
* **Peer alignment:** Sits beside `operator-lifecycle-manager`, `helm`, and `kustomize`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring `cert-manager` and three separate controllers when a lightweight package suffices.
* Missing root `SECURITY.md` disclosure policy.
* Trusting uncurated external catalog images with cluster-admin RBAC.

---

## Primary Sources

* [operator-framework/operator-controller Repository (Apache-2.0)](https://github.com/operator-framework/operator-controller)
* [OLM v1 Documentation](https://operator-framework.github.io/operator-controller/)
* [operator-controller `v1.12.0` Release Notes](https://github.com/operator-framework/operator-controller/releases/tag/v1.12.0)
* [Predecessor OLM v0 Dossier](../operator-lifecycle-manager/README.md)

---

## Cross-References

* [Operator Lifecycle Manager (OLM v0) Dossier](../operator-lifecycle-manager/README.md)
* [Helm Dossier](../helm/README.md)
* [Kustomize Dossier](../kustomize/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
