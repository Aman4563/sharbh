# Ceph-CSI

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [ceph/ceph-csi](https://github.com/ceph/ceph-csi) | [ceph.github.io/ceph-csi](https://ceph.github.io/ceph-csi/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.4`, `github.com/ceph/go-ceph v0.42.1`, `github.com/ceph/ceph-nvmeof/lib/go/nvmeof`, `k8s.io/api v0.37.3`, `sigs.k8s.io/controller-runtime v0.25.3`, `google.golang.org/grpc v1.85.0`, `prometheus/client_golang v1.25.0`) Kubernetes CSI drivers for Ceph RBD, CephFS, and NVMe-oF (`api/`, `charts/`, `cmd/`, `deploy/`, `docs/`, `internal/`, `pkg/`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Ceph-CSI** (`ceph/ceph-csi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ceph/ceph-csi` | SPDX `Apache-2.0` | release `v3.18.2` | stars `1595` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | CSI driver/plugin binaries (`cmd/`), CRDs (`api/`), and deprecated Helm charts (`charts/`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Documentation hosted at `ceph.github.io/ceph-csi/`; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,595` stars, `653` forks, `100` open issues, and `62` open PRs on `ceph/ceph-csi` (`devel` branch, HEAD `5a5f09ba64` committed `2026-12-24`, pushed `2026-12-28`).
* **Verified releases:** Latest **`v3.18.2`** (`2026-11-02`), alongside `v3.17.2` (`2026-11-06`), `v3.18.1` (`2026-10-01`), and `v3.18.0` (`2026-09-22`).
* **Deployment deprecation notice (`v3.18`):** **Helm chart deployments are deprecated in `v3.18`** and no longer E2E-validated; `v3.17+` officially recommends **Ceph-CSI Operator**.
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; repository ships **`SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Multi-backend Ceph CSI drivers (`cmd/`, `internal/`, `pkg/`):** Provisions and mounts RBD block volumes, CephFS shared filesystems, and NVMe-oF storage dynamically inside Kubernetes clusters.
* **Go Ceph client bindings (`github.com/ceph/go-ceph v0.42.1`):** Communicates natively with Ceph monitor and pool APIs for volume snapshots, clones, and expansion.
* **NVMe-oF storage integration (`github.com/ceph/ceph-nvmeof/lib/go/nvmeof`):** Extends Ceph-CSI driver support to high-throughput NVMe-over-Fabrics target provisioning.
* **CSI gRPC transport (`google.golang.org/grpc v1.85.0`):** Implements standard Container Storage Interface RPC services over Unix sockets and controller endpoints.
* **Kubernetes API & controller alignment (`k8s.io/api v0.37.3`, `sigs.k8s.io/controller-runtime v0.25.3`):** Reconciles storage classes, snapshots, and volume attachments on current Go (`go 1.26.4`) and Kubernetes libraries.
* **Exported API module (`api/`):** Separates versioned `github.com/ceph/ceph-csi/api` types so operators consume schemas cleanly.
* **Prometheus metrics (`prometheus/client_golang v1.25.0`):** Exposes operational CSI RPC latency, error, and volume-state metrics for cluster monitoring.
* **Ceph-CSI Operator migration (`v3.17+` -> `v3.18.2`):** Officially designates **Ceph-CSI Operator** as the supported deployment mechanism replacing direct chart installs.
* **Deprecated Helm chart surface (`charts/`, `v3.18`):** Drops E2E test validation for Helm chart deployments in `v3.18` while retaining legacy `deploy/` and `docs/` references.
* **Security governance (`SECURITY.md`):** Publishes vulnerability reporting guidance with `0` active advisories on `ceph/ceph-csi`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `ceph-csi` strictly as an optional external Kubernetes storage **`Interop`** driver (`ADR-0008`).

```mermaid
flowchart LR
    PVC["PVC / VolumeSnapshot"] --> CSI["ceph-csi (v3.18.2)"]
    CSI -->|"go-ceph / nvmeof"| Ceph["Ceph Cluster (RBD / CephFS / NVMe-oF)"]
    Op["Ceph-CSI Operator (Recommended)"] --> CSI
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> CSI
```

---

## Release Notes and Feature Evolution

* **`v3.18.2` (`2026-11-02`, `devel` `5a5f09ba64`, pushed `2026-12-28`, `1,595` stars, `Apache-2.0`):** Explicitly deprecated Helm chart deployments in `v3.18` (no longer E2E-validated) and directed operators to migrate to **Ceph-CSI Operator**.
* **`v3.17.2` (`2026-11-06`):** Parallel maintenance patch on the `3.17` train recommending Ceph-CSI Operator (`v3.17+`).
* **`v3.18.1` (`2026-10-01`) & `v3.18.0` (`2026-09-22`):** Earlier `v3.18` minor and patch releases preceding `v3.18.2`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Ceph-CSI Operator CRs (recommended), StorageClass parameters, Secret credentials, legacy `deploy/` manifests, and deprecated `charts/` values.
* **Migration path:** Plan migrations from `charts/` to **Ceph-CSI Operator** using upstream `Migration.md` guidance before adopting `v3.18.x` widely.
* **Trust scope:** Node plugins require privileged host-mount capabilities and Ceph auth secrets; restrict StorageClass Secret access per namespace and pin `v3.18.2+`.
* **Keybindings:** None; Kubernetes CSI driver.

---

## Developer Workflow Analysis

1. **Choose supported install:** Deploy via **Ceph-CSI Operator** (avoiding deprecated unvalidated `charts/` on `v3.18+`).
2. **Configure StorageClass:** Declare RBD, CephFS, or NVMe-oF pool parameters and scoped Ceph auth Secrets.
3. **Monitor CSI metrics:** Scrape `prometheus/client_golang v1.25.0` endpoints to watch mount latency and errors.
4. **Archive migration receipt:** Record operator version, `v3.18.2+` image digests, and Helm-deprecation clearance inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,595` stars, `653` forks, `100` open issues, and `62` open PRs on `ceph/ceph-csi` (`Apache-2.0`).
* **IOPS / mount latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster CSI controller + per-node DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `ceph/ceph-csi`.
* **Deprecated Helm validation gap (`v3.18`):** Continuing to install `v3.18+` via Helm charts bypasses E2E test validation, increasing upgrade-regression risk.
* **Privileged node mount footprint:** RBD/CephFS/NVMe-oF node plugins require host mount privileges and Ceph keyring credentials.
* **Governance clarity:** Ships `SECURITY.md` with active maintenance across both `v3.17` and `v3.18` branches.

---

## Architectural Trade-offs and Limitations

* **Operator standardization vs. migration effort:** Moving from Helm charts to **Ceph-CSI Operator** improves lifecycle validation, yet burdens existing Helm-based GitOps pipelines with migration work.
* **External storage dependency:** Delivers durable distributed storage only when backed by an operated Ceph cluster.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `1,595` stars, `SECURITY.md`. | Helm charts deprecated/untested in `v3.18`. |
| RBD + CephFS + NVMe-oF + `go-ceph`. | Privileged node plugins; `100` open issues. |

| Opportunities | Threats |
| :--- | :--- |
| Cleaner lifecycle via Ceph-CSI Operator. | Legacy Helm users breaking on upgrades. |
| High-speed NVMe-oF support for AI/VMs. | Ceph keyring sprawl across namespaces. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `ceph-csi` strictly as an optional external Kubernetes storage **`Interop`** driver deployed via **Ceph-CSI Operator** (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Ceph-CSI (`v3.18.2`) | KubeVirt CDI (`v1.67.0`) | SOCI Snapshotter (`v0.16.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.4`) | Go (`go 1.26.0`) | Go (`go 1.26.8`) | Pure Rust |
| Primary role | Ceph RBD/FS/NVMe-oF CSI | KubeVirt VM disk import | Lazy SOCI image mount | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** driver license; actual cost centers on Ceph cluster hardware, storage SRE staffing, and operator migration effort.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Provisions dynamic block (RBD), shared POSIX (CephFS), and NVMe-oF persistent volumes on Kubernetes clusters.
* **SRE / operator:** Migrates fleets off deprecated `v3.18` Helm charts onto **Ceph-CSI Operator** while tracking Prometheus metrics (`v1.25.0`).
* **Developer:** Claims persistent storage declaratively through standard Kubernetes PVCs and VolumeSnapshots.
* **Switching costs and lock-in:** High — stateful Ceph volume data and CSI snapshot metadata create substantial migration friction; churn triggers include Helm deprecation pain or transitioning to managed cloud storage classes.

---

## STRIDE Threat Model

| Category | Risk in Ceph-CSI (`v3.18.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen Ceph monitor auth key | Scope keys per pool & store in secret manager |
| **Tampering** | Unvalidated `v3.18` Helm chart drift | Migrate to **Ceph-CSI Operator** & pin digests |
| **Repudiation** | Unrecorded volume/snapshot ops | Scrape metrics & log digests in `srx-verify` |
| **Information Disclosure** | Cross-namespace PVC mount secret leak | Enforce strict namespace RBAC & encryption |
| **Denial of Service** | Slow/hung mount stalls pod startup | Monitor CSI gRPC latency & alert on timeouts |
| **Elevation of Privilege** | Privileged node plugin escape | Isolate node plugin pods & track `SECURITY.md` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Deprecated Helm chart regression | Medium | High | Broken `v3.18+` upgrades | Chart deprecation check | Migrate to Ceph-CSI Operator |
| Ceph keyring leak / overuse | High | Low | Unauthorized pool read/write | Secret/RBAC audit | Rotate key & scope Ceph caps |
| Hung RBD/NVMe-oF mount | Medium | Medium | Stuck pod `ContainerCreating` | CSI latency alert | Drain/unstick node & check Ceph health |
| `v3.17`/`v3.18` branch mismatch | Medium | Low | Controller/node skew | Version matrix check | Align all components to `v3.18.2` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | On-premises, telco, and private-cloud Kubernetes operators running Ceph storage. |
| **Positioning & Messaging** | Official Kubernetes CSI driver for Ceph RBD, CephFS, and NVMe-oF. |
| **Distribution & Acquisition Channels** | Distributed via `ceph/ceph-csi` (`1,595` stars), `ceph.github.io/ceph-csi/`, and Ceph-CSI Operator. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); supported alongside enterprise Ceph offerings. |
| **Sales Motion & Adoption Loop** | Standard storage layer paired with Rook and bare-metal Kubernetes clusters. |
| **Ecosystem, Partnerships & Moats** | Deep `go-ceph v0.42.1`, NVMe-oF integration, and `653` forks. |
| **Retention, Expansion & Risks** | `v3.18` Helm deprecation forces GitOps users to adopt Ceph-CSI Operator. |

### Sharbh Counter-GTM Playbook

* **Zero storage-driver bloat:** Keep Kubernetes CSI plugins strictly outside Sharbh's pure-Rust workspace.
* **Operator-first hygiene:** Flag deprecated `v3.18` Helm installs inside `srx-verify` (`ADR-0008`).
* **Peer alignment:** Sits beside `cdi` and `external-snapshot-metadata`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Ceph-CSI Effective Today

* Mature **`Apache-2.0`** Kubernetes storage driver (`1,595` stars, `653` forks, `v3.18.2`, pushed `2026-12-28`) supporting RBD, CephFS, and NVMe-oF with `go-ceph v0.42.1`, `k8s.io v0.37.3`, `controller-runtime v0.25.3`, `SECURITY.md`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External storage `Interop`:** Keeps Go CSI plugins and privileged node mounts strictly out-of-process (`ADR-0008`).
* **Deprecation tracking:** Advises migrating off unvalidated `v3.18` Helm charts onto **Ceph-CSI Operator** in `srx-verify`.
* **Peer alignment:** Complements `cdi` and `external-snapshot-metadata`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Deploying deprecated, unvalidated Helm charts into production `v3.18+` clusters.
* Sharing overly broad Ceph admin keyrings across tenant StorageClasses.
* Embedding cluster-storage client libraries inside a local-first Rust ADE.

---

## Primary Sources

* [ceph/ceph-csi Repository (Apache-2.0)](https://github.com/ceph/ceph-csi)
* [Ceph-CSI Documentation](https://ceph.github.io/ceph-csi/)
* [Ceph-CSI `v3.18.2` Release Notes](https://github.com/ceph/ceph-csi/releases/tag/v3.18.2)
* [Ceph-CSI Operator Migration Guide](https://github.com/ceph/ceph-csi-operator/blob/main/docs/migration.md)

---

## Cross-References

* [KubeVirt CDI Dossier](../cdi/README.md)
* [External Snapshot Metadata Dossier](../external-snapshot-metadata/README.md)
* [SOCI Snapshotter Dossier](../soci-snapshotter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
