# Azure File CSI Driver

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/azurefile-csi-driver](https://github.com/kubernetes-sigs/azurefile-csi-driver)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes CSI driver for Azure Files (`pkg/`, `charts/`, `deploy/`, `docs/`, `hack/`, `test/`, `vendor/`, `Makefile`, `OWNERS`, `LICENSES`, `RELEASE.md`, `SECURITY_CONTACTS`, `support.md`, `.golangci.yml`, `.trivyignore`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Azure File CSI Driver** (`kubernetes-sigs/azurefile-csi-driver`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/azurefile-csi-driver` | SPDX `Apache-2.0` | release `v1.35.11` | stars `179` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes CSI controller and node DaemonSet (`pkg/`); installed via `charts/` or `deploy/`. |
| **TUI** | None | Headless shared-file CSI driver only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster storage driver; no bundled IDE extension. |
| **Web** | None | Docs and support matrix under `docs/` and `support.md`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `179` stars, `192` forks, and `3` open issues on `kubernetes-sigs/azurefile-csi-driver` (`master` branch).
* **Verified releases:** Latest minor **`v1.35.11`** (`2026-10-14`), alongside `v1.34.11` (`2026-10-14`); prior `v1.35.10` (`2026-09-21`), `v1.34.10` (`2026-09-21`), and `v1.35.9` (`2026-09-11`), pushed `2026-12-28`.
* **Build & governance files:** Ships `OWNERS`, `LICENSES`, `RELEASE.md`, `SECURITY_CONTACTS`, `support.md`, `.trivyignore`, `.golangci.yml`, `charts/`, `deploy/`, `docs/`, `hack/`, `pkg/`, `test/`, and `vendor/`.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed**; GitHub exposes `securityPolicyUrl`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Azure Files CSI plugin (`pkg/`):** Provisions and mounts Azure File shares over SMB and NFSv4.1 protocols for `ReadWriteMany` Kubernetes workloads.
* **Helm chart & manifest packaging (`charts/`, `deploy/`):** Ships versioned Helm charts and raw deployment templates across Linux and Windows nodes.
* **Support matrix & license notices (`support.md`, `LICENSES`, `RELEASE.md`):** Documents supported Kubernetes versions, feature limits, and attribution files.
* **Container scan exceptions (`.trivyignore`, `.golangci.yml`):** Tracks explicit vulnerability scan suppressions and Go lint rules.
* **Vendored dependency tree (`vendor/`):** Pins Go dependency sources inside the repository.
* **Test & CI automation (`test/`, `hack/`, `Makefile`):** Runs automated SMB/NFS provisioning and mount verification.
* **Parallel maintenance cadence (`v1.35.11`, `v1.34.11`, `v1.35.10`, `v1.34.10`, `v1.35.9`):** Active patches across concurrent minor lines, pushed `2026-12-28`.
* **Extremely low open backlog (`3` open issues across `179` stars):** Mature, narrowly scoped production driver.
* **Security contact layout:** Ships `SECURITY_CONTACTS` and GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Complements `aws-efs-csi-driver`, `external-provisioner`, `node-driver-registrar`, & `azuredisk-csi-driver`:** Completes Azure `ReadWriteMany` storage beside Managed Disks.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Azure File CSI Driver` strictly as an optional external Azure shared-storage **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    PVC["RWX PVC (SMB or NFS)"] --> AF["azurefile-csi-driver (v1.35.11)"]
    AF --> Share["Azure File Share"]
    Reg["node-driver-registrar"] --> AF
    AD["azuredisk-csi-driver Peer"] --> K8s["AKS or CAPZ Cluster"]
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> AF
```

---

## Release Notes and Feature Evolution

* **`v1.35.11` (`2026-10-14`, pushed `2026-12-28`, `179` stars, `Apache-2.0`):** Latest minor release published alongside `v1.34.11` (`2026-10-14`), after `v1.35.10` (`2026-09-21`), `v1.34.10` (`2026-09-21`), and `v1.35.9` (`2026-09-11`).
* **Predictable dual-branch patching:** Regular monthly maintenance with only `3` open issues and pushes on `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `deploy/`, `support.md`, `StorageClass` parameters (`protocol: nfs` / SMB), and Azure auth Secrets.
* **Security scope:** Prefer Azure Managed Identity / private endpoints over shared storage account keys, enforce encrypted SMB 3.x or private-VNet NFS, review `.trivyignore` entries regularly, pin `v1.35.11`, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes CSI driver.

---

## Developer Workflow Analysis

1. **Pin release line (`v1.35.11`):** Match driver version to cluster support ranges in `support.md`.
2. **Choose SMB or private NFS:** Enforce encrypted transport or private VNet endpoints per workload.
3. **Avoid raw storage keys:** Prefer Workload/Managed Identity where supported.
4. **Archive receipts:** Store `v1.35.11` digests and `StorageClass` specs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `179` stars, `192` forks, and `3` open issues on `kubernetes-sigs/azurefile-csi-driver` (`Apache-2.0`).
* **Mount latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go CSI controller and node DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/azurefile-csi-driver`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` with GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Shared-key secret risk:** Legacy SMB setups generate Kubernetes Secrets holding storage account keys with broad access to the account.
* **Scan suppression hygiene:** Periodically review `.trivyignore` so ignored container CVEs stay current.

---

## Architectural Trade-offs and Limitations

* **Azure Files RWX vs. Managed Disks:** Enables multi-pod shared filesystems over SMB/NFS, trading lower random IOPS and network protocol complexity (`v1.35.11`).
* **Go driver vs. pure Rust:** Official Microsoft/Kubernetes SIG driver, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cloud storage drivers out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v1.35.11`, zero advisories. | Storage-account key Secret sprawl on SMB. |
| SMB & NFSv4.1, `3` open issues. | No root `SECURITY.md`; `.trivyignore` upkeep. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `azuredisk-csi-driver` on AKS/CAPZ. | AKS-managed add-on diverges from upstream. |
| Active commits pushed `2026-12-28`. | NFS lacks app-layer auth without private VNet. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Azure File CSI Driver` strictly as an optional external Azure shared-storage **`Interop`** target using private endpoints and identity auth (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | azurefile-csi (`v1.35.11`) | aws-efs-csi (`v4.0.1`) | azuredisk-csi (`v1.36.4`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI Driver) | Go (CSI Driver) | Go (CSI Driver) | Pure Rust (`srx-verify`) |
| Primary role | Azure Files RWX | AWS EFS RWX | Azure Disk block | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay Azure Storage bills and manage driver/endpoint hardening.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Provisions shared `ReadWriteMany` SMB/NFS shares across AKS and CAPZ clusters (`v1.35.11`).
* **SRE / operator:** Isolates storage account secrets and monitors mount health across Linux/Windows nodes.
* **Developer:** Mounts shared filesystems declaratively via standard Kubernetes PVCs.
* **Switching costs and lock-in:** Moderate — PVC API is portable, while SMB/NFS tuning and identity bind to Azure.

---

## STRIDE Threat Model

| Category | Risk in azurefile-csi (`v1.35.11`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue mount reaches shared NFS endpoint | Enforce private endpoints & VNet rules |
| **Tampering** | Unauthorized share option edit | Lock `StorageClass` creation to admins |
| **Repudiation** | Missing audit of driver patch level | Store `v1.35.11` digests inside `srx-verify` |
| **Information Disclosure** | Storage account key Secret leaked | Restrict Secret RBAC & prefer identity auth |
| **Denial of Service** | Share IOPS cap stalls workloads | Monitor Azure Files throttling metrics |
| **Elevation of Privilege** | Privileged node mount pod escape | Pin digests & minimize host capabilities |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Storage key leak | Critical | Low | Full storage account read/write | Secret audit | Rotate key & switch to Managed Identity |
| Stale `.trivyignore` entry | Medium | Medium | Masked container CVE | CI scan review | Clear resolved ignores per release |
| NFS firewall block | Medium | Medium | Stuck pod mounts | `FailedMount` event | Allow private-endpoint subnet rules |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` / policy URL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and SREs running shared `ReadWriteMany` workloads on AKS and Azure. |
| **Positioning & Messaging** | Official Kubernetes SIG CSI driver integrating Azure Files (SMB/NFS) with Kubernetes. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/azurefile-csi-driver` (`179` stars), Helm charts, and AKS. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); backed by Microsoft and Kubernetes SIG Storage. |
| **Sales Motion & Adoption Loop** | Bundled as the standard shared-storage driver on AKS alongside `azuredisk-csi-driver`. |
| **Ecosystem, Partnerships & Moats** | `3` open issues, SMB + NFSv4.1, zero advisories. |
| **Retention, Expansion & Risks** | Storage-key Secret hygiene and cloud lock-in to Azure Storage APIs. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Azure CSI drivers external.
* **Verified storage `Interop`:** Record `v1.35.11` digests inside `srx-verify` (`ADR-0008`).
* **Identity over shared keys:** Avoid raw storage-account keys inside Kubernetes Secrets.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Azure File CSI Driver Effective Today

* Offers the official **`Apache-2.0`** Azure Files CSI driver (`v1.35.11`, `179` stars, `192` forks, `3` issues) with SMB/NFSv4.1 support, `SECURITY_CONTACTS`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps cloud CSI drivers strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v1.35.11` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `aws-efs-csi-driver`, `external-provisioner`, `node-driver-registrar`, and `azuredisk-csi-driver`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Persisting broad shared storage-account keys inside ordinary namespace Secrets.
* Leaving unreviewed `.trivyignore` entries across release cycles.
* Embedding cloud CSI drivers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/azurefile-csi-driver Repository (Apache-2.0)](https://github.com/kubernetes-sigs/azurefile-csi-driver)
* [azurefile-csi-driver `v1.35.11` Release Notes](https://github.com/kubernetes-sigs/azurefile-csi-driver/releases/tag/v1.35.11)
* [azurefile-csi-driver `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/azurefile-csi-driver/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [AWS EFS CSI Driver Dossier](../aws-efs-csi-driver/README.md)
* [External Provisioner Dossier](../external-provisioner/README.md)
* [Node Driver Registrar Dossier](../node-driver-registrar/README.md)
* [Azure Disk CSI Driver Dossier](../azuredisk-csi-driver/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
