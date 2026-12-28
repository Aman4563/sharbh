# GCP Compute Persistent Disk CSI Driver

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/gcp-compute-persistent-disk-csi-driver](https://github.com/kubernetes-sigs/gcp-compute-persistent-disk-csi-driver)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes CSI driver for Google Compute Engine Persistent Disks (`cmd/`, `pkg/`, `creds/`, `deploy/`, `docs/`, `examples/`, `hack/`, `release-tools/`, `test/`, `vendor/`, `Dockerfile`, `Dockerfile.Windows`, `Dockerfile.debug`, `Dockerfile.node-labeler`, `cloudbuild.yaml`, `OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`, `CHANGELOG.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **GCP Compute Persistent Disk CSI Driver** (`kubernetes-sigs/gcp-compute-persistent-disk-csi-driver`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/gcp-compute-persistent-disk-csi-driver` | SPDX `Apache-2.0` | release `v1.30.1` | stars `185` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes CSI controller and node DaemonSet (`cmd/`, `pkg/`); installed via `deploy/`. |
| **TUI** | None | Headless GCP block-storage CSI driver only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster storage driver; no bundled IDE extension. |
| **Web** | None | Docs hosted under `docs/` and `examples/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `185` stars, `214` forks, and `66` open issues on `kubernetes-sigs/gcp-compute-persistent-disk-csi-driver` (`master` branch).
* **Verified releases:** Latest minor **`v1.30.1`** (`2026-12-22`), alongside parallel maintenance branches `v1.26.15` (`2026-12-22`), `v1.20.12` (`2026-12-22`), `v1.20.11` (`2026-12-22`), and `v1.17.21` (`2026-12-22`), pushed `2026-12-28`.
* **Build & container targets:** Ships `Dockerfile`, `Dockerfile.Windows`, `Dockerfile.debug`, `Dockerfile.node-labeler`, `cloudbuild.yaml`, `cmd/`, `creds/`, `deploy/`, `docs/`, `examples/`, `hack/`, `pkg/`, `release-tools/`, `test/`, `vendor/`, `OWNERS`, `OWNERS_ALIASES`, and `SECURITY_CONTACTS`.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed**; GitHub exposes `securityPolicyUrl`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **GCE Persistent Disk CSI plugin (`cmd/`, `pkg/`):** Manages provisioning, attaching, mounting, snapshotting, and resizing zonal and regional Google Persistent Disks.
* **Cross-OS & helper containers (`Dockerfile`, `Dockerfile.Windows`, `Dockerfile.debug`, `Dockerfile.node-labeler`):** Supports Linux and Windows workers plus topology node labeling.
* **Credential helpers (`creds/`):** Encapsulates GCP authentication flows including Workload Identity and scoped service accounts.
* **Deployment & examples (`deploy/`, `examples/`, `docs/`):** Ships Kustomize manifests, `StorageClass` profiles, and snapshot/encryption guides.
* **Vendored dependency tree (`vendor/`, `release-tools/`):** Pins Go dependencies cleanly and reuses shared Kubernetes CSI release tooling.
* **Test & CI automation (`test/`, `hack/`, `cloudbuild.yaml`):** Executes automated volume lifecycle verification on Cloud Build.
* **Parallel LTS-style maintenance (`v1.30.1`, `v1.26.15`, `v1.20.12`, `v1.17.21`):** Four release lines patched simultaneously on `2026-12-22`, with pushes on `2026-12-28`.
* **SIG Storage ownership (`OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`):** Ships `SECURITY_CONTACTS` and GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Moderate open backlog (`66` open issues across `185` stars):** Tracks GCE Hyperdisk, Windows node, and GKE parity requests.
* **Complements `aws-ebs-csi-driver`, `external-provisioner`, `external-resizer`, `node-driver-registrar`, & `cluster-api-provider-gcp`:** Completes GCP block storage inside multi-cloud CSI.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `GCP Compute Persistent Disk CSI Driver` strictly as an optional external GCP storage **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    K8s["Kubernetes StorageClass"] --> Sidecars["CSI Sidecars (provisioner, resizer)"]
    Sidecars --> PD["gcp-compute-pd-csi-driver (v1.30.1)"]
    PD --> GCE["GCE Persistent Disks"]
    Reg["node-driver-registrar"] --> PD
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> PD
```

---

## Release Notes and Feature Evolution

* **`v1.30.1` (`2026-12-22`, pushed `2026-12-28`, `185` stars, `Apache-2.0`):** Latest minor release published beside `v1.26.15`, `v1.20.12`, `v1.20.11`, and `v1.17.21` (`2026-12-22`).
* **Strong multi-line maintenance:** Four parallel release lines kept patched in lockstep with GKE and self-managed GCP Kubernetes.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/`, `examples/`, `creds/`, `StorageClass` parameters, and CLI flags under `cmd/`.
* **Security scope:** Prefer Workload Identity over static JSON keys in `creds/`, enforce CMEK/Google-managed disk encryption in `StorageClass` specs, restrict `Dockerfile.debug` strictly to isolated troubleshooting, pin `v1.30.1`, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes CSI driver.

---

## Developer Workflow Analysis

1. **Pin release line (`v1.30.1`):** Align driver minor version with target GKE/CAPG cluster versions.
2. **Bind Workload Identity:** Grant minimal Compute Engine disk/snapshot IAM roles.
3. **Select regional or zonal profile:** Configure `WaitForFirstConsumer` binding for zonal disks.
4. **Archive receipts:** Store `v1.30.1` digests and `StorageClass` specs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `185` stars, `214` forks, and `66` open issues on `kubernetes-sigs/gcp-compute-persistent-disk-csi-driver` (`Apache-2.0`).
* **Attach / provision latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go CSI controller and node DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/gcp-compute-persistent-disk-csi-driver`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` with GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Privileged node DaemonSet & IAM:** Node pods handle host mounts and devices; controller pods manage persistent disk lifecycle across GCP projects.
* **Debug image caution:** Keep `Dockerfile.debug` images out of production DaemonSets.

---

## Architectural Trade-offs and Limitations

* **Out-of-tree PD CSI driver vs. legacy in-tree plugin:** Decouples GCP disk features from Kubernetes minor releases while requiring IAM/Workload Identity setup (`v1.30.1`).
* **Go driver vs. pure Rust:** Official Google/Kubernetes SIG driver, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cloud storage drivers out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, four patched lines, zero advisories. | Privileged node DaemonSet & IAM surface. |
| Linux & Windows targets, `SECURITY_CONTACTS`. | `66` open issues; no root `SECURITY.md`. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `cluster-api-provider-gcp`. | GKE-managed driver lags or diverges. |
| Simultaneous December `2026` releases. | Zonal disk lock-in complicates failover. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `GCP Compute Persistent Disk CSI Driver` strictly as an optional external GCP storage **`Interop`** target using Workload Identity (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | gcp-pd-csi (`v1.30.1`) | aws-ebs-csi (`v1.70.0`) | azuredisk-csi (`v1.36.4`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI Driver) | Go (CSI Driver) | Go (CSI Driver) | Pure Rust (`srx-verify`) |
| Primary role | GCP block storage | AWS block storage | Azure block storage | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay GCP Persistent Disk/snapshot bills and manage driver upgrades.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Provisions encrypted, resizable Persistent Disks for GCP Kubernetes workloads (`v1.30.1`).
* **SRE / operator:** Monitors zonal/regional attach times and snapshot policies across clusters.
* **Developer:** Requests stateful block volumes through standard Kubernetes PVCs.
* **Switching costs and lock-in:** Moderate — PVC API stays portable, while disks remain inside GCP projects/zones.

---

## STRIDE Threat Model

| Category | Risk in gcp-pd-csi (`v1.30.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen static GCP service-account key | Prefer Workload Identity over JSON keys |
| **Tampering** | Unauthorized disk detach or snapshot | Scope controller IAM roles tightly |
| **Repudiation** | Missing audit of driver patch level | Store `v1.30.1` digests inside `srx-verify` |
| **Information Disclosure** | Unencrypted disk leaks snapshot data | Require encryption in `StorageClass` |
| **Denial of Service** | Compute API quota hit stalls mounts | Tune sidecar QPS & monitor quotas |
| **Elevation of Privilege** | Debug image deployed in production | Use minimal runtime images; block debug |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Zonal schedule mismatch | High | Medium | Stateful pod pending | `FailedAttachVolume` | Use `WaitForFirstConsumer` |
| Static key leak | Critical | Low | Disk/snapshot exposure | Cloud Audit Logs | Revoke key & enable Workload Identity |
| Driver/GKE skew | Medium | Low | Failed CSI RPC | Controller error log | Align release with GKE minor |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` / policy URL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and SREs running stateful Kubernetes workloads on Google Cloud / GKE. |
| **Positioning & Messaging** | Official Kubernetes SIG CSI driver managing Google Compute Engine Persistent Disks. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/gcp-compute-persistent-disk-csi-driver` (`185` stars) and GKE. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); backed by Google Cloud and Kubernetes SIG Storage. |
| **Sales Motion & Adoption Loop** | Standard default storage layer for GKE and `cluster-api-provider-gcp` clusters. |
| **Ecosystem, Partnerships & Moats** | Four parallel patch lines, Windows support, zero advisories. |
| **Retention, Expansion & Risks** | Moderate `66`-issue backlog and cloud-specific Hyperdisk migrations. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave GCP CSI drivers external.
* **Verified storage `Interop`:** Record `v1.30.1` digests inside `srx-verify` (`ADR-0008`).
* **Keyless & minimal images:** Enforce Workload Identity and exclude `Dockerfile.debug` from production.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes GCP Compute Persistent Disk CSI Driver Effective Today

* Offers the official **`Apache-2.0`** GCE Persistent Disk CSI driver (`v1.30.1`, `185` stars, `214` forks, `66` issues) with four parallel patched branches, Windows support, `SECURITY_CONTACTS`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps cloud CSI drivers strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v1.30.1` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `aws-ebs-csi-driver`, `external-provisioner`, `external-resizer`, `node-driver-registrar`, and `cluster-api-provider-gcp`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Deploying static JSON credential files instead of short-lived Workload Identity.
* Shipping debug container variants into privileged production node DaemonSets.
* Embedding cloud CSI drivers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/gcp-compute-persistent-disk-csi-driver Repository (Apache-2.0)](https://github.com/kubernetes-sigs/gcp-compute-persistent-disk-csi-driver)
* [gcp-compute-persistent-disk-csi-driver `v1.30.1` Release Notes](https://github.com/kubernetes-sigs/gcp-compute-persistent-disk-csi-driver/releases/tag/v1.30.1)
* [gcp-compute-persistent-disk-csi-driver `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/gcp-compute-persistent-disk-csi-driver/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [AWS EBS CSI Driver Dossier](../aws-ebs-csi-driver/README.md)
* [External Provisioner Dossier](../external-provisioner/README.md)
* [CSI External Resizer Dossier](../external-resizer/README.md)
* [Node Driver Registrar Dossier](../node-driver-registrar/README.md)
* [Cluster API Provider GCP Dossier](../cluster-api-provider-gcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
