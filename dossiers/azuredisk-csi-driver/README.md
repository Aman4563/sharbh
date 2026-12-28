# Azure Disk CSI Driver

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/azuredisk-csi-driver](https://github.com/kubernetes-sigs/azuredisk-csi-driver)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes CSI driver for Azure Managed Disks (`pkg/`, `charts/`, `deploy/`, `docs/`, `hack/`, `test/`, `vendor/`, `Makefile`, `OWNERS`, `RELEASE.md`, `SECURITY_CONTACTS`, `support.md`, `.golangci.yml`, `.trivyignore.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Azure Disk CSI Driver** (`kubernetes-sigs/azuredisk-csi-driver`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/azuredisk-csi-driver` | SPDX `Apache-2.0` | release `v1.36.4` | stars `169` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes CSI controller and node DaemonSet (`pkg/`); installed via `charts/` or `deploy/`. |
| **TUI** | None | Headless Azure block-storage CSI driver only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster storage driver; no bundled IDE extension. |
| **Web** | None | Docs and support matrix under `docs/` and `support.md`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `169` stars, `239` forks, and `1` open issue on `kubernetes-sigs/azuredisk-csi-driver` (`master` branch).
* **Verified releases:** Latest minor **`v1.36.4`** (`2026-12-16`), alongside `v1.34.12` (`2026-12-16`) and `v1.33.18` (`2026-12-17`); prior `v1.36.3` (`2026-11-11`) and `v1.34.11` (`2026-11-11`), pushed `2026-12-28`.
* **Build & governance files:** Ships `OWNERS`, `RELEASE.md`, `SECURITY_CONTACTS`, `support.md`, `.trivyignore.yaml`, `.golangci.yml`, `charts/`, `deploy/`, `docs/`, `hack/`, `pkg/`, `test/`, and `vendor/`.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed**; GitHub exposes `securityPolicyUrl`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Azure Managed Disk CSI plugin (`pkg/`):** Implements provisioning, attach/detach, resize, snapshot, and encryption-at-rest for Azure Managed Disks.
* **Helm chart & manifest packaging (`charts/`, `deploy/`):** Publishes deployment manifests covering Linux and Windows worker nodes.
* **Support matrix (`support.md`, `RELEASE.md`):** Documents supported Kubernetes ranges, SKU performance tiers, and snapshot rules.
* **Container scan hygiene (`.trivyignore.yaml`, `.golangci.yml`):** Tracks explicit scan exceptions and Go static-analysis checks.
* **Vendored dependency tree (`vendor/`):** Pins Go dependencies cleanly inside the repository.
* **Test & CI automation (`test/`, `hack/`, `Makefile`):** Runs automated disk attach, resize, and snapshot verification.
* **Triple-branch December `2026` cadence (`v1.36.4`, `v1.34.12`, `v1.33.18`):** Three maintained minor lines patched simultaneously in mid-December `2026`, with pushes on `2026-12-28`.
* **Near-zero open backlog (`1` open issue across `169` stars):** Exceptionally tight maintenance triage.
* **Security contact layout:** Ships `SECURITY_CONTACTS` and GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Complements `aws-ebs-csi-driver`, `external-provisioner`, `external-resizer`, `node-driver-registrar`, & `azurefile-csi-driver`:** Completes Azure block storage beside Azure Files.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Azure Disk CSI Driver` strictly as an optional external Azure block-storage **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    K8s["Kubernetes StorageClass"] --> Sidecars["CSI Sidecars (provisioner, resizer)"]
    Sidecars --> AD["azuredisk-csi-driver (v1.36.4)"]
    AD --> Disk["Azure Managed Disks"]
    Reg["node-driver-registrar"] --> AD
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> AD
```

---

## Release Notes and Feature Evolution

* **`v1.36.4` (`2026-12-16`, pushed `2026-12-28`, `169` stars, `Apache-2.0`):** Latest minor release alongside `v1.34.12` (`2026-12-16`) and `v1.33.18` (`2026-12-17`), after `v1.36.3` (`2026-11-11`) and `v1.34.11` (`2026-11-11`).
* **Tight multi-branch support:** Three concurrent release branches kept current with AKS and CAPZ.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `deploy/`, `support.md`, `StorageClass` SKU parameters, and Azure identity settings.
* **Security scope:** Use Azure Managed/Workload Identity instead of static service-principal secrets, enable disk encryption sets (CMK) in `StorageClass` specs, review `.trivyignore.yaml` regularly, pin `v1.36.4`, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes CSI driver.

---

## Developer Workflow Analysis

1. **Pin release line (`v1.36.4`):** Align driver minor version with cluster versions in `support.md`.
2. **Enable disk encryption:** Reference CMK disk-encryption sets inside production `StorageClass` YAML.
3. **Use `WaitForFirstConsumer`:** Match zonal disk topology to pod scheduling cleanly.
4. **Archive receipts:** Store `v1.36.4` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `169` stars, `239` forks, and `1` open issue on `kubernetes-sigs/azuredisk-csi-driver` (`Apache-2.0`).
* **Attach / provision latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go CSI controller and node DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/azuredisk-csi-driver`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` with GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Privileged node DaemonSet & Azure IAM:** Node pods handle block-device mounts; controller pods create, attach, and delete Managed Disks.
* **Zonal availability & detach lag:** Slow detach cycles across nodes can briefly block StatefulSet failovers.

---

## Architectural Trade-offs and Limitations

* **Out-of-tree Azure Disk CSI vs. legacy in-tree plugin:** Decouples Managed Disk updates from Kubernetes releases while requiring explicit chart/identity management (`v1.36.4`).
* **Go driver vs. pure Rust:** Official Microsoft/Kubernetes SIG driver, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cloud storage drivers out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v1.36.4`, zero advisories. | Privileged node DaemonSet & IAM scope. |
| Triple-branch patching, `1` open issue. | No root `SECURITY.md`; `.trivyignore.yaml` upkeep. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `azurefile-csi-driver` & CAPZ. | AKS add-on version lag vs. upstream. |
| Active commits pushed `2026-12-28`. | Zonal disk lock-in complicates failover. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Azure Disk CSI Driver` strictly as an optional external Azure block-storage **`Interop`** target with encryption sets and identity auth (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | azuredisk-csi (`v1.36.4`) | aws-ebs-csi (`v1.70.0`) | gcp-pd-csi (`v1.30.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI Driver) | Go (CSI Driver) | Go (CSI Driver) | Pure Rust (`srx-verify`) |
| Primary role | Azure block storage | AWS block storage | GCP block storage | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay Azure Managed Disk/snapshot bills and maintain driver versions.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Provisions encrypted, resizable Azure Managed Disks across AKS and CAPZ clusters (`v1.36.4`).
* **SRE / operator:** Monitors detach latency, zone failures, and orphan disk cleanup.
* **Developer:** Consumes stateful block volumes via standard Kubernetes PVCs.
* **Switching costs and lock-in:** Moderate — PVC API stays portable, while disks remain bound to Azure regions/zones.

---

## STRIDE Threat Model

| Category | Risk in azuredisk-csi (`v1.36.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen static service-principal secret | Prefer Azure Managed/Workload Identity |
| **Tampering** | Unauthorized disk detach or resize | Scope controller IAM roles tightly |
| **Repudiation** | Missing audit of driver patch level | Store `v1.36.4` digests inside `srx-verify` |
| **Information Disclosure** | Unencrypted disks expose snapshot data | Enforce CMK disk-encryption sets |
| **Denial of Service** | Azure API throttling stalls failovers | Tune attach concurrency & quotas |
| **Elevation of Privilege** | Privileged node mount pod escape | Pin digests & minimize host mounts |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Slow cross-node detach | Medium | Medium | Delayed StatefulSet boot | `FailedAttachVolume` | Check node health & detach timeout |
| Orphaned disk spend | Medium | Medium | Ongoing cloud bill | Azure orphan sweep | Apply `Delete` policy & tag cleanup |
| Stale `.trivyignore.yaml` | Low | Medium | Masked container CVE | CI scan review | Audit ignores every release |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` / policy URL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and SREs running stateful Kubernetes workloads on AKS and Azure. |
| **Positioning & Messaging** | Official Kubernetes SIG CSI driver managing Azure Managed Disks. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/azuredisk-csi-driver` (`169` stars), Helm charts, and AKS. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); backed by Microsoft and Kubernetes SIG Storage. |
| **Sales Motion & Adoption Loop** | Standard default block-storage driver for AKS and CAPZ clusters. |
| **Ecosystem, Partnerships & Moats** | Triple-branch patching, `1` open issue, zero advisories. |
| **Retention, Expansion & Risks** | Cloud-specific disk SKU lock-in and AKS add-on version divergence. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Azure CSI drivers external.
* **Verified storage `Interop`:** Record `v1.36.4` digests inside `srx-verify` (`ADR-0008`).
* **Encrypted & keyless baseline:** Require disk encryption sets and Managed/Workload Identity.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Azure Disk CSI Driver Effective Today

* Offers the official **`Apache-2.0`** Azure Managed Disk CSI driver (`v1.36.4`, `169` stars, `239` forks, `1` issue) with three patched minor lines, `SECURITY_CONTACTS`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps cloud CSI drivers strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v1.36.4` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `aws-ebs-csi-driver`, `external-provisioner`, `external-resizer`, `node-driver-registrar`, and `azurefile-csi-driver`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Persisting static Azure service-principal secrets inside cluster manifests.
* Leaving unreviewed `.trivyignore.yaml` exceptions across releases.
* Embedding cloud CSI drivers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/azuredisk-csi-driver Repository (Apache-2.0)](https://github.com/kubernetes-sigs/azuredisk-csi-driver)
* [azuredisk-csi-driver `v1.36.4` Release Notes](https://github.com/kubernetes-sigs/azuredisk-csi-driver/releases/tag/v1.36.4)
* [azuredisk-csi-driver `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/azuredisk-csi-driver/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [AWS EBS CSI Driver Dossier](../aws-ebs-csi-driver/README.md)
* [External Provisioner Dossier](../external-provisioner/README.md)
* [CSI External Resizer Dossier](../external-resizer/README.md)
* [Node Driver Registrar Dossier](../node-driver-registrar/README.md)
* [Azure File CSI Driver Dossier](../azurefile-csi-driver/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
