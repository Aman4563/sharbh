# AWS EBS CSI Driver

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/aws-ebs-csi-driver](https://github.com/kubernetes-sigs/aws-ebs-csi-driver)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes CSI driver for Amazon EBS (`cmd/`, `pkg/`, `charts/`, `deploy/`, `docs/`, `examples/`, `hack/`, `tests/`, `Dockerfile`, `Makefile`, `cloudbuild.yaml`, `.golangci.yml`, `renovate.json`, `OWNERS`, `NOTICE`, `THIRD-PARTY`, `SECURITY_CONTACTS`, `ecr-public-images.pub`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **AWS EBS CSI Driver** (`kubernetes-sigs/aws-ebs-csi-driver`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/aws-ebs-csi-driver` | SPDX `Apache-2.0` | release `v1.70.0` | stars `1139` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes CSI controller and node DaemonSet (`cmd/`, `pkg/`); installed via `charts/` or `deploy/`. |
| **TUI** | None | Headless storage plugin daemons only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster storage driver; no bundled IDE extension. |
| **Web** | None | Docs hosted under `docs/` and `examples/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,139` stars, `870` forks, and `22` open issues on `kubernetes-sigs/aws-ebs-csi-driver` (`master` branch).
* **Verified releases:** Driver **`v1.70.0`** (`2026-12-12`) alongside chart release `helm-chart-aws-ebs-csi-driver-2.70.0` (`2026-12-12`); prior driver `v1.69.1` (`2026-12-12`) and charts `2.69.1` (`2026-12-12`) / `2.69.0` (`2026-12-01`), pushed `2026-12-28`.
* **Build, signing & governance files:** Ships `OWNERS`, `NOTICE`, `THIRD-PARTY`, `SECURITY_CONTACTS`, `ecr-public-images.pub`, `charts/`, `cmd/`, `deploy/`, `docs/`, `examples/`, `hack/`, `pkg/`, `tests/`, `cloudbuild.yaml`, `Dockerfile`, `.golangci.yml`, and `renovate.json`.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed**; GitHub exposes `securityPolicyUrl`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **CSI driver controller & node plugin (`cmd/`, `pkg/`):** Implements the Container Storage Interface for provisioning, attaching, mounting, snapshotting, and resizing Amazon EBS volumes.
* **Helm chart & manifest packaging (`charts/`, `deploy/`):** Publishes independent versioned chart releases (`helm-chart-aws-ebs-csi-driver-2.70.0`) paired with driver image releases (`v1.70.0`).
* **Public registry verification (`ecr-public-images.pub`):** Ships the public verification key for validating ECR Public container image provenance.
* **Third-party attribution (`NOTICE`, `THIRD-PARTY`):** Tracks bundled OSS dependency notices explicitly inside the repository root.
* **Verification & examples (`tests/`, `examples/`, `hack/`):** Covers EBS volume lifecycle, encryption, snapshots, and dynamic expansion recipes.
* **CI & build tooling (`cloudbuild.yaml`, `Dockerfile`, `Makefile`, `.golangci.yml`, `renovate.json`):** Runs automated lint, container build, and dependency refresh pipelines.
* **SIG Storage governance (`OWNERS`, `SECURITY_CONTACTS`):** Maintained under official Kubernetes SIG ownership alongside core CSI sidecars.
* **Active December `2026` cadence (`v1.70.0`, `v1.69.1`):** Dual driver and Helm chart releases shipped in December `2026` with commits pushed `2026-12-28`.
* **Low open backlog (`22` open issues across `1,139` stars):** Mature production driver with strong triage velocity.
* **Complements `external-provisioner`, `external-attacher`, `external-snapshotter`, `node-driver-registrar`, & `external-resizer`:** Orchestrates standard `kubernetes-csi` sidecars against AWS EBS APIs.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `AWS EBS CSI Driver` strictly as an optional external cloud storage **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    K8s["Kubernetes StorageClass"] --> Sidecars["CSI Sidecars (provisioner, resizer)"]
    Sidecars --> Drv["aws-ebs-csi-driver (v1.70.0)"]
    Drv --> EBS["Amazon EBS Volumes"]
    Reg["node-driver-registrar"] --> Kubelet["kubelet Node Plugin"]
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> Drv
```

---

## Release Notes and Feature Evolution

* **`v1.70.0` (`2026-12-12`, pushed `2026-12-28`, `1,139` stars, `Apache-2.0`):** Latest driver release published with `helm-chart-aws-ebs-csi-driver-2.70.0` after `v1.69.1` (`2026-12-12`), chart `2.69.1` (`2026-12-12`), and chart `2.69.0` (`2026-12-01`).
* **Synchronized dual tagging:** Driver and Helm chart versions move independently yet ship together cleanly.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `deploy/`, `examples/`, `StorageClass` parameters, and controller/node CLI flags under `cmd/`.
* **Security scope:** Verify ECR Public images using `ecr-public-images.pub`, bind controller pods with least-privilege IRSA/IAM roles scoped to tagged EBS volumes, enable KMS encryption in `StorageClass` manifests, pin `v1.70.0` / chart `2.70.0`, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes CSI driver.

---

## Developer Workflow Analysis

1. **Verify image provenance (`v1.70.0`):** Check container signatures with `ecr-public-images.pub` and pin digests.
2. **Scope IAM role:** Grant controller pods minimal EC2/EBS permissions via IRSA or Pod Identity.
3. **Install matching chart (`2.70.0`):** Enable KMS volume encryption and default volume expansion parameters.
4. **Archive receipts:** Store `v1.70.0` digests, chart hashes, and IAM policies inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,139` stars, `870` forks, and `22` open issues on `kubernetes-sigs/aws-ebs-csi-driver` (`Apache-2.0`).
* **Attach / provision latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go CSI controller and node DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/aws-ebs-csi-driver`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` with GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Privileged node DaemonSet & IAM scope:** Node pods mount host paths and devices; controller pods hold EC2 volume-create/delete IAM privileges.
* **Orphaned volume cost:** Misconfigured `reclaimPolicy` settings or failed pod cleanups leave billable unattached EBS volumes behind.

---

## Architectural Trade-offs and Limitations

* **Out-of-tree CSI driver vs. legacy in-tree AWS plugin:** Decouples cloud storage updates from Kubernetes releases, requiring IAM setup and paired CSI sidecar maintenance (`v1.70.0`).
* **Go driver vs. pure Rust:** Official AWS/Kubernetes SIG driver, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cloud storage drivers out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v1.70.0`, zero advisories. | Privileged node DaemonSet & IAM blast radius. |
| `ecr-public-images.pub`, `22` open issues. | No root `SECURITY.md` (`SECURITY_CONTACTS`). |

| Opportunities | Threats |
| :--- | :--- |
| Completes `kubernetes-csi` AWS storage stack. | AWS EKS add-on drift vs. upstream Helm chart. |
| Active dual releases on `2026-12-12`. | EBS AZ lock-in constrains pod scheduling. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `AWS EBS CSI Driver` strictly as an optional external AWS storage **`Interop`** target with verified digests and IRSA scoping (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | aws-ebs-csi-driver (`v1.70.0`) | external-provisioner | external-resizer (`v2.3.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI Driver) | Go (Sidecar) | Go (Sidecar) | Pure Rust (`srx-verify`) |
| Primary role | AWS EBS storage | Volume provisioning | Volume expansion | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay AWS EBS storage/IOPS bills and manage IAM/chart upgrades.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Provisions encrypted, resizable Amazon EBS PersistentVolumes declaratively (`v1.70.0`).
* **SRE / operator:** Tracks volume attach timeouts, AZ mismatches, and orphaned EBS cleanup.
* **Developer:** Requests persistent block storage via standard Kubernetes PVCs without AWS API code.
* **Switching costs and lock-in:** Moderate — Kubernetes PVCs stay portable, while EBS volumes stay AZ-bound to AWS.

---

## STRIDE Threat Model

| Category | Risk in aws-ebs-csi-driver (`v1.70.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Tampered container image mimics driver | Verify signatures via `ecr-public-images.pub` |
| **Tampering** | Unauthorized volume detach or resize | Restrict controller IAM role via IRSA tags |
| **Repudiation** | Missing audit of EBS driver release | Log `v1.70.0` & chart `2.70.0` in `srx-verify` |
| **Information Disclosure** | Unencrypted volumes leak data at rest | Require KMS encryption in `StorageClass` |
| **Denial of Service** | AWS API throttling stalls pod mounts | Tune sidecar QPS & monitor EC2 limits |
| **Elevation of Privilege** | Privileged node pod escapes to host | Pin digests & isolate storage namespaces |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Multi-AZ pod schedule stall | High | Medium | Stateful pod pending | `FailedAttachVolume` | Use `WaitForFirstConsumer` binding |
| Orphaned EBS volume leak | Medium | Medium | Ongoing cloud spend | AWS orphan audit | Apply `Delete` policy & tag sweeps |
| Broad IAM key compromise | Critical | Low | Account volume deletion | CloudTrail alert | Revoke IRSA role & restrict tags |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` / policy URL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and SREs running stateful Kubernetes workloads on AWS and EKS. |
| **Positioning & Messaging** | Official Kubernetes SIG CSI driver managing Amazon EBS block storage. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/aws-ebs-csi-driver` (`1,139` stars), Helm charts, and EKS add-ons. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); backed by AWS and Kubernetes SIG Storage. |
| **Sales Motion & Adoption Loop** | Standard default storage layer for EKS and self-managed AWS Kubernetes clusters. |
| **Ecosystem, Partnerships & Moats** | `ecr-public-images.pub`, `870` forks, `22` issues, zero advisories. |
| **Retention, Expansion & Risks** | Version skew between EKS-managed add-on and upstream Helm chart releases. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave cloud CSI drivers external.
* **Provenance-verified `Interop`:** Record `v1.70.0` digests and `ecr-public-images.pub` checks in `srx-verify` (`ADR-0008`).
* **Encrypted defaults:** Require KMS encryption and scoped IRSA roles on every EBS `StorageClass`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes AWS EBS CSI Driver Effective Today

* Provides the official **`Apache-2.0`** Kubernetes AWS EBS CSI driver (`v1.70.0`, `1,139` stars, `870` forks, `22` issues) with `ecr-public-images.pub`, `SECURITY_CONTACTS`, dual Helm chart releases, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps cloud CSI drivers strictly out-of-process (`ADR-0008`).
* **Provenance receipts:** Tracks `v1.70.0` and chart `2.70.0` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `external-provisioner`, `external-attacher`, `external-snapshotter`, `node-driver-registrar`, and `external-resizer`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Deploying unencrypted EBS volumes or wildcard EC2 IAM policies.
* Leaving unverified container images inside privileged node DaemonSets.
* Embedding cloud CSI drivers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/aws-ebs-csi-driver Repository (Apache-2.0)](https://github.com/kubernetes-sigs/aws-ebs-csi-driver)
* [aws-ebs-csi-driver `v1.70.0` Release Notes](https://github.com/kubernetes-sigs/aws-ebs-csi-driver/releases/tag/v1.70.0)
* [aws-ebs-csi-driver `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/aws-ebs-csi-driver/blob/master/SECURITY_CONTACTS)
* [aws-ebs-csi-driver `ecr-public-images.pub`](https://github.com/kubernetes-sigs/aws-ebs-csi-driver/blob/master/ecr-public-images.pub)

---

## Cross-References

* [External Provisioner Dossier](../external-provisioner/README.md)
* [External Attacher Dossier](../external-attacher/README.md)
* [External Snapshotter Dossier](../external-snapshotter/README.md)
* [Node Driver Registrar Dossier](../node-driver-registrar/README.md)
* [CSI External Resizer Dossier](../external-resizer/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
