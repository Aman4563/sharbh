# AWS EFS CSI Driver

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/aws-efs-csi-driver](https://github.com/kubernetes-sigs/aws-efs-csi-driver)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes CSI driver for Amazon EFS (`cmd/`, `pkg/`, `charts/`, `deploy/`, `docs/`, `examples/`, `hack/`, `test/`, `troubleshooting/`, `Dockerfile`, `Makefile`, `OWNERS`, `SECURITY_CONTACTS`, `THIRD-PARTY`, `CHANGELOG-4.x.md`, `DEVELOPMENT.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **AWS EFS CSI Driver** (`kubernetes-sigs/aws-efs-csi-driver`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/aws-efs-csi-driver` | SPDX `Apache-2.0` | release `v4.0.1` | stars `807` | pushed `2026-12-21` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes CSI controller and node DaemonSet (`cmd/`, `pkg/`); installed via `charts/` or `deploy/`. |
| **TUI** | None | Headless shared-filesystem CSI driver only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster storage driver; no bundled IDE extension. |
| **Web** | None | Docs and guides hosted under `docs/` and `troubleshooting/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `807` stars, `622` forks, and `8` open issues on `kubernetes-sigs/aws-efs-csi-driver` (`master` branch).
* **Verified releases:** Driver **`v4.0.1`** (`2026-12-16`) alongside chart `helm-chart-aws-efs-csi-driver-5.0.1` (`2026-12-16`); prior driver `v4.0.0` (`2026-11-30`), chart `5.0.0` (`2026-11-30`), and chart `4.6.0` (`2026-11-13`), pushed `2026-12-21`.
* **Build & governance files:** Ships `OWNERS`, `SECURITY_CONTACTS`, `THIRD-PARTY`, `CHANGELOG-4.x.md`, `DEVELOPMENT.md`, `charts/`, `cmd/`, `deploy/`, `docs/`, `examples/`, `hack/`, `pkg/`, `test/`, and `troubleshooting/`.
* **Live Security Advisories (`3`, verified `2026-12-28` HTTP 200):** **`GHSA-pv26-6q9q-5773`** (`CVE-2026-103505`, `medium`, `2026-10-02`), **`GHSA-5mrv-3w42-4fhg`** (`CVE-2026-85781`, `high`, `2026-09-04`), and **`GHSA-mph4-q2vm-w2pw`** (`CVE-2026-6437`, `medium`, `2026-04-17`).

---

## Core Concepts and Technical Mechanisms

* **EFS CSI controller & node DaemonSet (`cmd/`, `pkg/`):** Manages Amazon EFS access points, NFSv4 mounts, TLS encryption-in-transit via `efs-utils`/stunnel, and dynamic `ReadWriteMany` provisioning.
* **Independent Helm chart packaging (`charts/`, `deploy/`):** Releases driver `v4.0.1` alongside chart `helm-chart-aws-efs-csi-driver-5.0.1`.
* **Changelog history (`CHANGELOG-4.x.md`, `CHANGELOG-3.x.md`, `DEVELOPMENT.md`):** Tracks major driver changes across four major series.
* **Operational runbooks (`troubleshooting/`, `examples/`, `docs/`):** Documents mount-target, IAM, access-point, and NFS debugging workflows.
* **Integration test suite (`test/`, `hack/`):** Covers dynamic provisioning, encryption-in-transit, and multi-pod mount scenarios.
* **Third-party notice tracking (`THIRD-PARTY`, `OWNERS`, `SECURITY_CONTACTS`):** Records dependency attributions and Kubernetes SIG Storage contacts.
* **2026 security hardening wave:** Three published advisories in `2026` targeted mount-option injection (`CVE-2026-103505`, `CVE-2026-6437`) and access-point ownership validation (`CVE-2026-85781`).
* **Very low open backlog (`8` open issues across `807` stars):** Rapid triage on active `v4.x` releases.
* **Security contact layout:** Ships `SECURITY_CONTACTS` and GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Complements `aws-ebs-csi-driver`, `external-provisioner`, & `node-driver-registrar`:** Adds `ReadWriteMany` shared storage beside AWS EBS block volumes.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `AWS EFS CSI Driver` strictly as an optional external AWS storage **`Interop`** target pinned to patched `v4.0.1+` (`ADR-0008`).

```mermaid
flowchart LR
    PVC["RWX PVC Spec"] --> EFS["aws-efs-csi-driver (v4.0.1)"]
    EFS --> AP["EFS Access Point (Ownership Checked)"]
    AP --> Mount["Encrypted EFS Mount Target"]
    Reg["node-driver-registrar"] --> EFS
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> EFS
```

---

## Release Notes and Feature Evolution

* **`v4.0.1` (`2026-12-16`, pushed `2026-12-21`, `807` stars, `Apache-2.0`):** Latest patch release published with chart `5.0.1` after `v4.0.0` (`2026-11-30`), chart `5.0.0` (`2026-11-30`), and chart `4.6.0` (`2026-11-13`).
* **Major-version hardening:** Follows three `2026` advisories (`CVE-2026-6437`, `CVE-2026-85781`, `CVE-2026-103505`) fixed across recent release lines.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `deploy/`, `examples/`, `StorageClass` parameters, and controller/node flags in `cmd/`.
* **Security scope:** Upgrade past affected versions for **`CVE-2026-103505`**, **`CVE-2026-85781`**, and **`CVE-2026-6437`**, validate `volumeHandle`/`mounttargetipmap` inputs via admission policy, enforce encryption in transit (`tls`), restrict IAM access-point policies, pin `v4.0.1` / chart `5.0.1`, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes CSI driver.

---

## Developer Workflow Analysis

1. **Verify advisory fixes (`v4.0.1`):** Confirm patched driver and chart `5.0.1` cover all three `2026` CVEs.
2. **Restrict PV/StorageClass creation:** Gate untrusted `volumeHandle` and `mounttargetipmap` attributes with policy checks.
3. **Enable TLS & access-point IAM:** Enforce encryption in transit and ownership tags on EFS access points.
4. **Archive receipts:** Store `v4.0.1` digests and advisory checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `807` stars, `622` forks, and `8` open issues on `kubernetes-sigs/aws-efs-csi-driver` (`Apache-2.0`).
* **Mount latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go CSI controller and node DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`3`, verified `2026-12-28` HTTP 200):**
  * **[GHSA-pv26-6q9q-5773](https://github.com/kubernetes-sigs/aws-efs-csi-driver/security/advisories/GHSA-pv26-6q9q-5773)** (`CVE-2026-103505`, `medium`, `2026-10-02`): AWS EFS CSI Driver Mount Option Injection via `mounttargetipmap`.
  * **[GHSA-5mrv-3w42-4fhg](https://github.com/kubernetes-sigs/aws-efs-csi-driver/security/advisories/GHSA-5mrv-3w42-4fhg)** (`CVE-2026-85781`, `high`, `2026-09-04`): Unverified access point ownership in Amazon EFS CSI Driver.
  * **[GHSA-mph4-q2vm-w2pw](https://github.com/kubernetes-sigs/aws-efs-csi-driver/security/advisories/GHSA-mph4-q2vm-w2pw)** (`CVE-2026-6437`, `medium`, `2026-04-17`): Mount option injection via unsanitized `volumeHandle` and `mounttargetip` fields in Amazon EFS CSI Driver.
* **Security contact layout:** Ships `SECURITY_CONTACTS` with GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Mount-option & ownership surface:** Multiple `2026` CVEs show input validation and multi-tenant access-point isolation remain critical risks in shared clusters.

---

## Architectural Trade-offs and Limitations

* **EFS `ReadWriteMany` vs. EBS block storage:** Enables multi-pod shared POSIX storage across AZs, trading higher NFS latency, throughput tuning, and mount-option attack surface (`v4.0.1`).
* **Go driver vs. pure Rust:** Official AWS/Kubernetes SIG driver, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cloud storage drivers out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v4.0.1`, `8` open issues. | **Three `2026` CVEs** (`1` high, `2` medium). |
| Multi-AZ `ReadWriteMany`, `SECURITY_CONTACTS`. | Privileged node mount surface; no root `SECURITY.md`. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `aws-ebs-csi-driver` on EKS. | Repeated mount-option injection bugs. |
| Major `v4.x` hardening through `2026-12-16`. | EKS add-on lag behind upstream patches. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `AWS EFS CSI Driver` strictly as an optional external shared-storage **`Interop`** target pinned at patched `v4.0.1+` with all three `2026` advisories tracked (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | aws-efs-csi-driver (`v4.0.1`) | aws-ebs-csi-driver (`v1.70.0`) | external-provisioner | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI Driver) | Go (CSI Driver) | Go (Sidecar) | Pure Rust (`srx-verify`) |
| Primary role | AWS EFS RWX | AWS EBS block | Volume provisioning | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay AWS EFS storage/throughput costs and track urgent CVE upgrades.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Provisions encrypted multi-AZ `ReadWriteMany` volumes on AWS EKS (`v4.0.1`).
* **SRE / operator:** Patches mount-option and ownership CVEs rapidly across node DaemonSets.
* **Developer:** Shares POSIX filesystems across replica pods via standard Kubernetes PVCs.
* **Switching costs and lock-in:** Moderate — PVC API stays standard, while EFS performance and IAM models bind to AWS.

---

## STRIDE Threat Model

| Category | Risk in aws-efs-csi-driver (`v4.0.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Cross-tenant access-point hijack (`CVE-2026-85781`) | Pin `v4.0.1+` & enforce IAM ownership tags |
| **Tampering** | Mount option injection (`CVE-2026-103505`, `6437`) | Sanitize inputs & gate PV creation via policy |
| **Repudiation** | Missing audit of driver patch level | Log `v4.0.1` & CVE checks in `srx-verify` |
| **Information Disclosure** | Unencrypted NFS traffic inside VPC | Enforce TLS encryption in transit |
| **Denial of Service** | Burst credits exhausted under load | Monitor EFS throughput mode & alerts |
| **Elevation of Privilege** | Unsafe injected mount flags on node | Pin patched `v4.0.1` & isolate storage ns |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Mount option injection | High | Medium | Host mount compromise | Advisory / policy scan | Upgrade to `v4.0.1+` & restrict PVs |
| Unverified access point | Critical | Low | Cross-tenant data access | IAM/advisory audit | Upgrade to `v4.0.1+` & tag APs |
| TLS helper crash | Medium | Low | Hung pod mounts | Mount error events | Restart node DaemonSet pod |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` / policy URL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and SREs running shared `ReadWriteMany` Kubernetes workloads on AWS. |
| **Positioning & Messaging** | Official Kubernetes SIG CSI driver integrating Amazon EFS with Kubernetes clusters. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/aws-efs-csi-driver` (`807` stars), Helm charts, and EKS add-ons. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); backed by AWS and Kubernetes SIG Storage. |
| **Sales Motion & Adoption Loop** | Adopted alongside `aws-ebs-csi-driver` on EKS for shared-storage workloads. |
| **Ecosystem, Partnerships & Moats** | `8` open issues, `622` forks, active `v4.x` releases. |
| **Retention, Expansion & Risks** | Three `2026` CVEs highlight ongoing mount-parameter hardening risk. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave cloud CSI drivers external.
* **Advisory-aware `Interop`:** Track **`CVE-2026-103505`**, **`CVE-2026-85781`**, and **`CVE-2026-6437`** inside `srx-verify` (`ADR-0008`).
* **Fail-closed PV policies:** Restrict direct user creation of static `volumeHandle` objects.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes AWS EFS CSI Driver Effective Today

* Provides the official **`Apache-2.0`** Amazon EFS CSI driver (`v4.0.1`, `807` stars, `622` forks, `8` issues) with `SECURITY_CONTACTS`, paired Helm chart `5.0.1`, and active patching of three `2026` advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps cloud CSI drivers strictly out-of-process (`ADR-0008`).
* **Advisory receipts:** Tracks `v4.0.1` pins and all three `2026` CVEs inside `srx-verify`.
* **Peer alignment:** Sits beside `aws-ebs-csi-driver`, `external-provisioner`, and `node-driver-registrar`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Passing unsanitized user-controlled fields directly into privileged host mount invocations.
* Allowing multi-tenant pods to attach unverified external storage access points.
* Embedding cloud CSI drivers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/aws-efs-csi-driver Repository (Apache-2.0)](https://github.com/kubernetes-sigs/aws-efs-csi-driver)
* [aws-efs-csi-driver `v4.0.1` Release Notes](https://github.com/kubernetes-sigs/aws-efs-csi-driver/releases/tag/v4.0.1)
* [GHSA-pv26-6q9q-5773 (`CVE-2026-103505`)](https://github.com/kubernetes-sigs/aws-efs-csi-driver/security/advisories/GHSA-pv26-6q9q-5773)
* [GHSA-5mrv-3w42-4fhg (`CVE-2026-85781`)](https://github.com/kubernetes-sigs/aws-efs-csi-driver/security/advisories/GHSA-5mrv-3w42-4fhg)
* [GHSA-mph4-q2vm-w2pw (`CVE-2026-6437`)](https://github.com/kubernetes-sigs/aws-efs-csi-driver/security/advisories/GHSA-mph4-q2vm-w2pw)

---

## Cross-References

* [AWS EBS CSI Driver Dossier](../aws-ebs-csi-driver/README.md)
* [External Provisioner Dossier](../external-provisioner/README.md)
* [Node Driver Registrar Dossier](../node-driver-registrar/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
