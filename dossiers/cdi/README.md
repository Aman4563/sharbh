# KubeVirt Containerized Data Importer (CDI)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubevirt/containerized-data-importer](https://github.com/kubevirt/containerized-data-importer)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `k8s.io/api v0.31.5`, `sigs.k8s.io/controller-runtime v0.19.5`, `opencontainers/image-spec v1.1.0`, `go-digest v1.0.0`, `prometheus/client_golang v1.19.1`, `kubevirt.io/controller-lifecycle-operator-sdk v0.2.7`, `kubevirt.io/qe-tools v0.1.8`) declarative VM disk importer and `DataVolume` controller for KubeVirt (`api/`, `cmd/`, `pkg/`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **KubeVirt Containerized Data Importer (CDI)** (`kubevirt/containerized-data-importer`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubevirt/containerized-data-importer` | SPDX `Apache-2.0` | release `v1.67.0` | stars `545` | pushed `2026-12-22` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Operator/controller binaries (`cmd/`), `DataVolume` CRDs (`api/`), and Quay.io container images. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | No bundled web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `545` stars, `371` forks, `31` open issues, and `36` open PRs on `kubevirt/containerized-data-importer` (`main` branch, HEAD `391f33bde4` committed and pushed `2026-12-22`).
* **Verified releases:** Latest **`v1.67.0`** (`2026-12-03`, `48` changes by `25` contributors; Quay.io `cdi-controller` images), after `v1.67.0-rc.0` (`2026-11-25`), `v1.66.1` (`2026-09-06`), and `v1.66.0` (`2026-08-05`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; repository ships **`SECURITY.md`**.
* **Dependency lag note:** `go.mod` tracks `k8s.io/api v0.31.5`, `controller-runtime v0.19.5`, and `prometheus/client_golang v1.19.1`, trailing newer `v0.37` / `v0.25` / `v1.25` baselines.

---

## Core Concepts and Technical Mechanisms

* **Declarative `DataVolume` API (`api/`):** Extends Kubernetes PVCs with automated VM disk import, clone, upload, and population workflows tailored for KubeVirt.
* **Controller & importer workers (`cmd/`, `pkg/`):** Orchestrates short-lived importer pods, upload proxy servers, and cloning pods behind `cdi-controller` (published on Quay.io).
* **Lifecycle operator scaffolding (`kubevirt.io/controller-lifecycle-operator-sdk v0.2.7`):** Manages upgrades, CRDs, and component rollout states aligned with [kubevirt](../kubevirt/README.md).
* **Containerdisk / OCI import (`opencontainers/image-spec v1.1.0`, `go-digest v1.0.0`):** Pulls VM disk images from HTTP, S3, or OCI registries with digest verification.
* **Kubernetes & controller baseline (`k8s.io/api v0.31.5`, `sigs.k8s.io/controller-runtime v0.19.5`):** Tracks older `v0.31.5` Kubernetes libraries alongside `go 1.26.0`.
* **Operational metrics (`prometheus/client_golang v1.19.1`):** Exports import progress and controller reconciliation metrics (note older `v1.19.1` client dependency).
* **QE testing utilities (`kubevirt.io/qe-tools v0.1.8`):** Integrates KubeVirt quality-engineering test harness helpers.
* **Upload proxy security boundary:** Terminates client disk image uploads over authenticated TLS endpoints backed by short-lived upload tokens.
* **Active contributor cadence (`v1.67.0`):** Shipped `48` changes across `25` contributors (`1,700` files changed) following `v1.66.1`.
* **Security governance (`SECURITY.md`):** Publishes KubeVirt disclosure guidance with `0` active advisories on `kubevirt/containerized-data-importer`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `cdi` strictly as an optional external KubeVirt VM storage **`Interop`** controller (`ADR-0008`).

```mermaid
flowchart LR
    DV["DataVolume CR (api/)"] --> Ctrl["cdi-controller (v1.67.0)"]
    Src["HTTP / S3 / OCI Disk Image"] --> Imp["Importer Pod (go-digest)"]
    Ctrl --> Imp
    Imp --> PVC["Populated PVC (KubeVirt VM)"]
    Sharbh["Sharbh / srx-verify (VM Interop)"] --> DV
```

---

## Release Notes and Feature Evolution

* **`v1.67.0` (`2026-12-03`, `main` `391f33bde4`, pushed `2026-12-22`, `545` stars, `Apache-2.0`):** `48` changes by `25` contributors (`1,700` files changed); prebuilt `cdi-controller` images distributed on Quay.io.
* **`v1.67.0-rc.0` (`2026-11-25`):** Release candidate preceding `v1.67.0`.
* **`v1.66.1` (`2026-09-06`) & `v1.66.0` (`2026-08-05`):** Earlier `v1.66` minor and patch releases.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `DataVolume` CRDs (`api/`), `CDI` operator CR, StorageClass profiles, and Quay.io image pins (`v1.67.0`).
* **Dependency audit note:** Track `k8s.io/api v0.31.5` and `controller-runtime v0.19.5` lag against target cluster Kubernetes versions during upgrade planning.
* **Trust scope:** Importer pods fetch external URLs and unpack disk images into PVCs; enforce egress allowlists (prevent SSRF), disk size quotas, and TLS verification on upload endpoints.
* **Keybindings:** None; Kubernetes operator and CRD controller.

---

## Developer Workflow Analysis

1. **Install CDI:** Deploy **`v1.67.0`** operator/controller images (pinned Quay.io digests) alongside `kubevirt`.
2. **Declare `DataVolume`:** Reference an approved HTTP, S3, or digest-pinned OCI disk source inside `DataVolume` YAML.
3. **Monitor import:** Watch importer pod events and `prometheus/client_golang` progress metrics until PVC binding completes.
4. **Archive receipts:** Log `v1.67.0` digest, source image SHA256, and `k8s.io v0.31.5` compatibility checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `545` stars, `371` forks, `31` open issues, and `36` open PRs on `kubevirt/containerized-data-importer` (`Apache-2.0`).
* **Disk import throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go operator, controller, and upload proxy pods).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `kubevirt/containerized-data-importer`.
* **Dependency lag (`go.mod`):** `k8s.io/api v0.31.5`, `controller-runtime v0.19.5`, and `prometheus/client_golang v1.19.1` lag behind newer `v0.37` / `v0.25` / `v1.25` ecosystem norms.
* **SSRF & image-unpack surface:** Fetching remote HTTP/S3 disk URLs inside importer pods requires strict egress firewalling and disk-size caps against sparse/decompression bombs.
* **Governance:** Ships `SECURITY.md` under active KubeVirt org stewardship (`25` contributors in `v1.67.0`).

---

## Architectural Trade-offs and Limitations

* **Declarative VM disk automation vs. import latency:** Automating VM disk imports via `DataVolume` CRs simplifies GitOps virtualization, yet adds pod scheduling and format-conversion latency.
* **Dependency conservatism:** Lagging `k8s.io/api v0.31.5` protects older clusters while increasing transitive CVE exposure monitoring work.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `545` stars, `SECURITY.md`. | `k8s.io v0.31.5` / `v0.19.5` dep lag. |
| `25` contributors in `v1.67.0` + `0` GHSAs. | Remote fetch SSRF/decompression surface. |

| Opportunities | Threats |
| :--- | :--- |
| Seamless GitOps VM provisioning. | Unbounded external disk image fetches. |
| Tight `kubevirt` + `ceph-csi` synergy. | Older transitive Go deps in scans. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `cdi` strictly as an optional external KubeVirt VM storage **`Interop`** controller paired with `kubevirt` and `ceph-csi` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | KubeVirt CDI (`v1.67.0`) | Ceph-CSI (`v3.18.2`) | SOCI Snapshotter (`v0.16.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.0`) | Go (`go 1.26.4`) | Go (`go 1.26.8`) | Pure Rust |
| Primary role | KubeVirt VM disk import | Ceph RBD/FS/NVMe-oF CSI | Lazy SOCI image mount | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; operational cost centers on backing storage (e.g., Ceph/block CSI) and network bandwidth during disk imports.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Automates repeatable VM disk imports, clones, and uploads declaratively on Kubernetes clusters running KubeVirt.
* **SRE / operator:** Enforces `v1.67.0` digest pins, egress allowlists on importer pods, and tracks `k8s.io v0.31.5` dependency lag.
* **Developer:** Provisions dev/test VM disks directly via `DataVolume` YAML referencing HTTP, S3, or OCI sources.
* **Switching costs and lock-in:** Moderate — resulting PVCs hold standard VM disk images, yet `DataVolume` CRDs couple GitOps pipelines to KubeVirt CDI; churn triggers include slow `k8s.io` dependency refreshes or moving workloads to containers/cloud VMs.

---

## STRIDE Threat Model

| Category | Risk in KubeVirt CDI (`v1.67.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged disk upload client | Enforce short-lived upload tokens & TLS |
| **Tampering** | Malicious HTTP/OCI disk image | Pin immutable SHA256 digests (`go-digest`) |
| **Repudiation** | Unrecorded VM disk import origin | Log source URI & digest in `srx-verify` |
| **Information Disclosure** | SSRF via arbitrary `DataVolume` URL | Apply strict egress network policies |
| **Denial of Service** | Sparse disk image fills PVC/node | Cap `DataVolume` storage quotas & scratch |
| **Elevation of Privilege** | Outdated `k8s.io v0.31.5` transitive flaw | Monitor CVE scans & restrict pod caps |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| SSRF via untrusted HTTP URL | High | Medium | Internal metadata probe | Egress policy log | Block non-allowlisted hosts in importer |
| Decompression/disk-fill bomb | Medium | Low | Exhausted PVC/node scratch | Storage quota alert | Terminate worker & enforce hard caps |
| Stale `k8s.io v0.31.5` CVE | Medium | Medium | Transitive controller vulnerability | Container CVE scan | Rebuild / track KubeVirt CDI bumps |
| Upload TLS cert mismatch | Low | Low | Blocked developer disk upload | Upload proxy error | Rotate cert & update `CDI` CR |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise virtualization teams migrating VMs onto Kubernetes with KubeVirt. |
| **Positioning & Messaging** | Declarative persistent-volume disk import, cloning, and upload companion for KubeVirt. |
| **Distribution & Acquisition Channels** | Distributed via `kubevirt/containerized-data-importer` (`545` stars) and Quay.io. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); core component of the CNCF KubeVirt ecosystem. |
| **Sales Motion & Adoption Loop** | Installed almost universally wherever KubeVirt runs production VMs. |
| **Ecosystem, Partnerships & Moats** | `371` forks, `25` contributors in `v1.67.0`, and `controller-lifecycle-operator-sdk`. |
| **Retention, Expansion & Risks** | Older `go.mod` pins (`k8s.io v0.31.5`) warrant ongoing CVE monitoring. |

### Sharbh Counter-GTM Playbook

* **Zero virtualization-controller bloat:** Keep KubeVirt disk importers strictly out of Sharbh's pure-Rust core.
* **Egress & digest checks:** Flag unpinned `DataVolume` URLs and `k8s.io v0.31.5` lag inside `srx-verify` (`ADR-0008`).
* **Peer alignment:** Sits directly beside `kubevirt` and `ceph-csi`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes KubeVirt CDI Effective Today

* Active **`Apache-2.0`** KubeVirt storage controller (`545` stars, `371` forks, `v1.67.0` with `48` changes by `25` contributors) delivering declarative `DataVolume` import/clone/upload workflows, `SECURITY.md`, Quay.io images, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External virtualization `Interop`:** Keeps Go disk-import controllers strictly out-of-process (`ADR-0008`).
* **Dependency & SSRF hygiene:** Tracks `k8s.io v0.31.5` lag and enforces egress allowlists inside `srx-verify`.
* **Peer alignment:** Complements `kubevirt` and `ceph-csi`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Fetching arbitrary un-allowlisted remote URLs from privileged storage workers.
* Carrying lagging `k8s.io` / `controller-runtime` dependencies without explicit scan tracking.
* Coupling local developer tooling to heavyweight cluster VM-import controllers.

---

## Primary Sources

* [kubevirt/containerized-data-importer Repository (Apache-2.0)](https://github.com/kubevirt/containerized-data-importer)
* [KubeVirt CDI `v1.67.0` Release Notes](https://github.com/kubevirt/containerized-data-importer/releases/tag/v1.67.0)
* [KubeVirt CDI `SECURITY.md`](https://github.com/kubevirt/containerized-data-importer/blob/main/SECURITY.md)

---

## Cross-References

* [KubeVirt Dossier](../kubevirt/README.md)
* [Ceph-CSI Dossier](../ceph-csi/README.md)
* [External Snapshot Metadata Dossier](../external-snapshot-metadata/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
