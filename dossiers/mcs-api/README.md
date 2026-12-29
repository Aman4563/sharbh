# Kubernetes MCS API

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/mcs-api](https://github.com/kubernetes-sigs/mcs-api)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.24.0`, `k8s.io/api v0.34.10`, `k8s.io/client-go v0.34.10`) Multi-Cluster Service API CRDs (`ServiceExport`, `ServiceImport`), controllers, and conformance suites (`controllers/`, `conformance/`, `e2e/`, `config/`, `pkg/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kubernetes MCS API** (`kubernetes-sigs/mcs-api`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/mcs-api` | SPDX `Apache-2.0` | release `v0.5.2` | stars `264` | pushed `2026-09-14` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | CRD manifests, Go conformance runner, and E2E test suites (`conformance/`, `e2e/`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | No web dashboard. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `264` stars, `49` forks, `3` open issues, and `2` open PRs on `kubernetes-sigs/mcs-api` (`master` branch, HEAD `a3bfd21f6f` committed `2026-09-14`).
* **Verified releases:** Latest **`v0.5.2`** (`2026-07-13`), after `v0.5.1` (`2026-07-13`), `v0.5.0` (`2026-05-05`), and `v0.4.1` (`2026-04-01`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; repository ships **`SECURITY.md`** and `SECURITY_CONTACTS`.
* **Dependency lag note:** `go.mod` tracks `go 1.24.0` and `k8s.io/api` / `k8s.io/client-go` `v0.34.10`, lagging newer Kubernetes minors.

---

## Core Concepts and Technical Mechanisms

* **Multi-Cluster Service CRDs (`ServiceExport`, `ServiceImport`):** Standardizes Kubernetes custom resource contracts for exporting services from one cluster and importing them into peer clusters.
* **Shared API packages (`pkg/`):** Provides generated Go API types, clientsets, and helper utilities consumed by external multi-cluster networking implementations.
* **Reference controllers (`controllers/`):** Houses controller reconciliation code demonstrating MCS API lifecycle semantics across exported and imported resources.
* **CRD deployment manifests (`config/`):** Packages installable CRD YAML manifests and RBAC configuration templates for multi-cluster controllers.
* **Conformance test suite (`conformance/`):** Verifies whether third-party CNI or mesh implementations satisfy the MCS API specification consistently.
* **End-to-end validation (`e2e/`):** Exercises real multi-cluster service discovery and routing flows beyond unit-level API checks.
* **EndpointSlice object handling (`endpointSliceObjects`, `#155`):** Adds explicit `endpointSliceObjects` handling to align conformance verification with modern Kubernetes EndpointSlice routing.
* **Pod startup timeout controls (`#154`):** Configures pod startup timeout handling to prevent flaky or stalled conformance test executions.
* **IPv6 and dual-stack conformance (`#143`):** Extends test coverage for IPv6-only and dual-stack multi-cluster service topologies.
* **YAML conformance reporting (`#145`):** Produces machine-readable YAML conformance reports for automated CI comparison and compliance evidence.
* **Security governance (`SECURITY.md`, `SECURITY_CONTACTS`):** Documents Kubernetes SIG Multicluster disclosure procedures and maintainer contacts.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `mcs-api` strictly as an external Kubernetes multi-cluster API/conformance **`Interop`** dependency (`ADR-0008`).

```mermaid
flowchart LR
    Export["ServiceExport (Cluster A)"] --> Impl["CNI / Mesh Controller"]
    Impl --> Import["ServiceImport (Cluster B)"]
    Suite["conformance/ + e2e/ (v0.5.2)"] --> Impl
    Suite --> Report["YAML Conformance Report (#145)"]
    Sharbh["Sharbh / srx-verify (K8s Interop)"] --> Report
```

---

## Release Notes and Feature Evolution

* **`v0.5.2` (`2026-07-13`, `master` `a3bfd21f6f`, pushed `2026-09-14`, `264` stars, `Apache-2.0`):** Current patch release following same-day `v0.5.1` (`2026-07-13`).
* **`v0.5.0` (`2026-05-05`):** Minor feature milestone along the `v0.5` track adding conformance updates including `endpointSliceObjects` (`#155`), pod startup timeouts (`#154`), IPv6/dual-stack coverage (`#143`), and YAML reports (`#145`).
* **`v0.4.1` (`2026-04-01`):** Prior patch baseline before the `v0.5` release cycle.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CRD manifests under `config/`, `ServiceExport` / `ServiceImport` YAML objects, and conformance test flags (`conformance/`, `e2e/`).
* **Report format:** Structured YAML conformance reports (`#145`) suitable for CI artifact archiving.
* **Trust scope:** Standardizes API specs only; actual cross-cluster traffic encryption, identity, and DNS depend on the underlying CNI or service mesh implementation.
* **Keybindings:** None; Kubernetes CRDs and Go test suites.

---

## Developer Workflow Analysis

1. **Install CRDs:** Apply `config/` manifests defining `ServiceExport` and `ServiceImport` across participating clusters.
2. **Deploy implementation:** Run a compatible CNI or multi-cluster controller that reconciles MCS resources.
3. **Run conformance suite:** Execute `conformance/` and `e2e/` tests including IPv6/dual-stack cases (`#143`) with pod startup timeouts (`#154`).
4. **Archive YAML report:** Store generated YAML conformance reports (`#145`) inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `264` stars, `49` forks, `3` open issues, and `2` open PRs on `kubernetes-sigs/mcs-api` (`Apache-2.0`).
* **Cross-cluster latency:** `Unmeasured` (spec/CRD repo; depends on underlying CNI/mesh).
* **Idle RSS:** `Unmeasured` (API definitions and conformance suite).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `kubernetes-sigs/mcs-api`.
* **Toolchain lag:** `go.mod` pins `go 1.24.0` and `k8s.io/api` / `k8s.io/client-go` `v0.34.10`, trailing newer Kubernetes `v0.37` dependencies seen in peer controllers.
* **Governance clarity:** Ships both `SECURITY.md` and `SECURITY_CONTACTS` under Kubernetes SIG ownership with minimal issue backlog (`3` open issues).
* **External data-plane security:** MCS API defines CRDs only; mTLS and network isolation must be enforced by the implementing CNI or mesh.

---

## Architectural Trade-offs and Limitations

* **Spec-only repository:** Decoupling `ServiceExport` / `ServiceImport` CRDs from specific CNI data planes promotes portability, but leaves encryption, DNS, and failover quality to external vendors.
* **Conservative dependency baseline:** Keeping `k8s.io/api v0.34.10` preserves broad compatibility while delaying newer upstream API/Go runtime updates.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, SIG-backed, `SECURITY.md`. | `go 1.24.0` / `k8s.io v0.34.10` lag. |
| Dual-stack (`#143`) + YAML report (`#145`). | Spec only; relies on external CNI/mesh. |

| Opportunities | Threats |
| :--- | :--- |
| Portable multi-cluster service contracts. | Divergent CNI extensions breaking parity. |
| Automated CI conformance gates. | Slow dependency refreshes vs. K8s core. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `mcs-api` strictly as an optional external multi-cluster specification and conformance **`Interop`** reference (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | MCS API (`v0.5.2`) | FRR-K8s (`v0.0.27`) | Sonobuoy (`v0.57.6`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** (FRR `GPL-2.0+`) | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.24.0`) | Go (`go 1.26.0`) | Go (`go 1.26.11`) | Pure Rust |
| Primary role | Multi-cluster Service CRDs | Shared FRR BGP DaemonSet | K8s conformance runner | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** specification license; actual TCO depends entirely on the chosen CNI/mesh controller and multi-cluster networking infrastructure.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes cross-cluster service discovery contracts across heterogeneous clouds using `ServiceExport` and `ServiceImport`.
* **SRE / operator:** Validates dual-stack (`#143`) and EndpointSlice (`#155`) behavior via YAML conformance reports (`#145`).
* **Developer:** Consumes multi-cluster services through uniform Kubernetes DNS/Service conventions without mesh-specific YAML.
* **Switching costs and lock-in:** Low — open SIG CRDs reduce vendor lock-in compared to proprietary multi-cluster APIs; migration friction arises from CNI-specific annotations, and churn triggers include slow `k8s.io` dependency updates or missing native traffic policies.

---

## STRIDE Threat Model

| Category | Risk in MCS API (`v0.5.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthorized `ServiceExport` hijacking | Restrict export RBAC per namespace & verify mesh mTLS |
| **Tampering** | Mutated `ServiceImport` endpoints | Audit CRD mutations & run `conformance/` checks |
| **Repudiation** | Unrecorded cross-cluster test runs | Archive YAML conformance reports (`#145`) in `srx-verify` |
| **Information Disclosure** | Unencrypted cross-cluster service traffic | Mandate mTLS/IPsec at CNI or mesh layer |
| **Denial of Service** | Stalled conformance pods | Enforce pod startup timeout (`#154`) |
| **Elevation of Privilege** | Outdated `go 1.24.0` test runner deps | Isolate conformance runner & track upstream bumps |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unencrypted cross-cluster traffic | High | Medium | Exposed inter-cluster payloads | CNI/mesh policy audit | Enable WireGuard/mTLS in data plane |
| Stalled conformance pod | Low | Medium | Hung CI validation pipeline | Pod startup timeout (`#154`) | Inspect cluster DNS/CNI logs and rerun |
| Dual-stack parity failure | Medium | Medium | Broken IPv6 service routing | Conformance suite (`#143`) | Remediate CNI controller & re-verify |
| Dependency lag (`go 1.24.0`) | Low | Medium | Missing Go/K8s patch updates | `go.mod` dependency audit | Track upstream `k8s.io` bumps |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | CNI vendors, service mesh teams, and multi-cluster Kubernetes platform architects. |
| **Positioning & Messaging** | Vendor-neutral Kubernetes SIG API specification for multi-cluster Services. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/mcs-api` (`264` stars) and Kubernetes SIG Multicluster. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-governed specification. |
| **Sales Motion & Adoption Loop** | Adopted indirectly by operators via CNIs and meshes claiming MCS conformance. |
| **Ecosystem, Partnerships & Moats** | Official `kubernetes-sigs` governance, `SECURITY_CONTACTS`, and YAML conformance suite. |
| **Retention, Expansion & Risks** | Dependency lag (`go 1.24.0`, `v0.34.10`) requires monitoring alongside faster K8s minors. |

### Sharbh Counter-GTM Playbook

* **Zero CNI runtime coupling:** Keep Sharbh core pure Rust and leave multi-cluster CRDs external.
* **Evidence-backed validation:** Archive YAML conformance reports (`#145`) inside `srx-verify` (`ADR-0008`).
* **Flag runtime lag:** Surface `go 1.24.0` / `k8s.io v0.34.10` lag during supply-chain audits.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kubernetes MCS API Effective Today

* Clean **`Apache-2.0`** SIG specification (`264` stars, `49` forks, `v0.5.2`) standardizing `ServiceExport`/`ServiceImport`, `endpointSliceObjects` (`#155`), pod startup timeouts (`#154`), IPv6/dual-stack conformance (`#143`), YAML reports (`#145`), `SECURITY.md`, and `SECURITY_CONTACTS`.

### 2. How Sharbh Outperforms or Uses It

* **External specification `Interop`:** Tracks CRDs and conformance outputs without embedding Go controllers (`ADR-0008`).
* **CI evidence capture:** Stores YAML conformance reports (`#145`) in `srx-verify`.
* **Peer alignment:** Complements `k8gb` and `sonobuoy` across multi-cluster networking and conformance workflows.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Assuming API CRD specifications automatically enforce cross-cluster transport encryption.
* Letting conformance runner dependencies lag silently behind active Kubernetes minors.
* Coupling local-first developer tooling to specific CNI multi-cluster extensions.

---

## Primary Sources

* [kubernetes-sigs/mcs-api Repository (Apache-2.0)](https://github.com/kubernetes-sigs/mcs-api)
* [MCS API `v0.5.2` Release Notes](https://github.com/kubernetes-sigs/mcs-api/releases/tag/v0.5.2)
* [MCS API Security Contacts](https://github.com/kubernetes-sigs/mcs-api/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [k8gb Dossier](../k8gb/README.md)
* [Sonobuoy Dossier](../sonobuoy/README.md)
* [FRR-K8s Dossier](../frr-k8s/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
