# Kubernetes Cloud Provider AWS

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes/cloud-provider-aws](https://github.com/kubernetes/cloud-provider-aws) | [cloud-provider-aws.sigs.k8s.io](https://cloud-provider-aws.sigs.k8s.io/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** (`go 1.27.0`, `aws-sdk-go-v2 v1.47.8`, `service/ec2 v1.249.0`, `service/autoscaling v1.53.3`, `feature/ec2/imds`) out-of-tree Kubernetes Cloud Controller Manager (CCM) for AWS (`cmd/`, `pkg/`, `charts/`, `docs/`, `examples/`, `tests/`, `SECURITY.md`, `SECURITY_CONTACTS`, `THIRD-PARTY-LICENSES`, `Dockerfile`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kubernetes Cloud Provider AWS** (`kubernetes/cloud-provider-aws`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes/cloud-provider-aws` | SPDX `Apache-2.0` | release `v1.37.1` | stars `469` | pushed `2026-12-21` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster out-of-tree Kubernetes Cloud Controller Manager deployed via `charts/` or `examples/`. |
| **TUI** | None | Headless Kubernetes CCM controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cloud-provider control-plane component; no bundled IDE extension. |
| **Web** | None | Docs hosted at `cloud-provider-aws.sigs.k8s.io/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `469` stars, `399` forks, `16` open issues, and `8` open PRs on `kubernetes/cloud-provider-aws` (`master` branch, HEAD `cbc2725e94` committed `2026-12-19`, pushed `2026-12-21`).
* **Verified releases:** Latest **`v1.37.1`** (`2026-12-08`), alongside synchronized maintenance releases `v1.34.4`, `v1.33.5`, and `v1.32.9` (all `2026-12-08`).
* **Security reporting note:** Ships both **`SECURITY.md`** and **`SECURITY_CONTACTS`** plus `THIRD-PARTY-LICENSES`; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Out-of-tree AWS CCM (`cmd/`, `pkg/`):** Implements Kubernetes's external cloud-provider interface for EC2 node lifecycle, availability-zone labeling, route controllers, and legacy ELB load balancers.
* **Fargate zone & address resolution (`#1499`):** Resolved Fargate node zone and addresses across `v1.37.1`, `v1.33.5`, and `v1.32.9`.
* **Scalable route-controller queries (`#1388`):** Fixed route-controller bottlenecks by fanning out `getInstancesByIDs` requests (`v1.34.4`).
* **Multi-branch security maintenance:** Backported Go `1.26.8` base image bumps (`#1487`) and `golang.org/x` CVE package upgrades (`#1469`) simultaneously across supported Kubernetes minor lines (`v1.32`–`v1.37`).
* **AWS SDK v2 baseline:** Uses `aws-sdk-go-v2 v1.47.8` with EC2 IMDS v2 support (`feature/ec2/imds`).
* **Official SIG packaging (`charts/`):** Maintained under `kubernetes` org with `.ko.yaml` image build support and Helm charts.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Kubernetes Cloud Provider AWS` strictly as an optional external AWS control-plane **`Interop`** component (`ADR-0008`).

```mermaid
flowchart LR
    API["Kubernetes API Server"] --> CCM["cloud-provider-aws (v1.37.1)"]
    CCM -->|"aws-sdk-go-v2"| EC2["AWS EC2 / IMDS / ASG"]
    CCM -->|"Routes & Node Labels"| Nodes["EC2 / Fargate Nodes"]
    Sharbh["Sharbh / srx-verify (AWS Interop)"] --> CCM
```

---

## Release Notes and Feature Evolution

* **`v1.37.1`, `v1.33.5`, & `v1.32.9` (`2026-12-08`, pushed `2026-12-21`, `469` stars, `Apache-2.0`):** Synchronized releases bumping Go base image to `1.26.8` (`#1487`) and resolving Fargate node zone and addresses (`#1499`).
* **`v1.34.4` (`2026-12-08`):** Upgraded `golang.org/x` packages to resolve CVEs (`#1469`) and fanned out `getInstancesByIDs` in the route controller (`#1388`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Helm chart values in `charts/`, kubelet/CCM flags (`--cloud-provider=external`), and AWS IAM role bindings.
* **Security scope:** CCM holds EC2/ASG/ELB mutation permissions; use IRSA/Pod Identity instead of static keys, match CCM minor version to Kubernetes minor version, pin `v1.37.1` digests, and follow `SECURITY.md` / `SECURITY_CONTACTS`.
* **Keybindings:** None; headless Kubernetes control-plane component.

---

## Developer Workflow Analysis

1. **Match Kubernetes minor version:** Pair `v1.37.x` with Kubernetes `1.37`, `v1.34.x` with `1.34`, etc.
2. **Bind least-privilege IAM:** Attach scoped node/route/LB IAM policies via Pod Identity or IRSA.
3. **Deploy via Helm:** Install `charts/` alongside AWS Load Balancer Controller for modern NLB/ALB workloads.
4. **Archive receipts:** Record `v1.37.1` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `469` stars, `399` forks, `16` open issues, and `8` open PRs on `kubernetes/cloud-provider-aws` (`Apache-2.0`).
* **Reconciliation latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go control-plane deployment).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `kubernetes/cloud-provider-aws`.
* **Multi-branch security patching:** Synchronized `2026-12-08` releases shipped Go `1.26.8` image bumps and `golang.org/x` CVE fixes, while `master` tracks `go 1.27.0`.
* **EC2 API throttling:** Large self-managed AWS clusters can hit EC2 API rate limits if route/node loops scale without batching (`#1388`).
* **Broad AWS IAM scope:** Needs EC2, AutoScaling, and routing permissions; compromise exposes cluster networking.

---

## Architectural Trade-offs and Limitations

* **Out-of-tree CCM vs. managed EKS:** Required for self-managed Kubernetes on EC2; EKS runs the control-plane CCM for users automatically.
* **Legacy ELB vs. AWS Load Balancer Controller:** Modern ALB/NLB features live in AWS Load Balancer Controller rather than CCM's legacy ELB path.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `kubernetes` org, `16` issues. | AWS-only; needs EC2/route IAM rights. |
| Multi-branch CVE patching + `SECURITY.md`. | EC2 API throttling on large clusters. |

| Opportunities | Threats |
| :--- | :--- |
| Required bridge for self-managed AWS K8s. | Managed EKS hides direct CCM demand. |
| Fargate zone resolution + SDK v2. | Minor-version skew breaks node init. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kubernetes Cloud Provider AWS` strictly as an optional external control-plane **`Interop`** target for self-managed AWS clusters (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | cloud-provider-aws (`v1.37.1`) | cloud-provider-azure (`v1.37.7`) | cloud-provider-gcp (`v37.3.17`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.0`) | Go (`go 1.27.0`) | Go (`go 1.27.4`) | Pure Rust (`srx-verify`) |
| Primary role | AWS CCM controllers | Azure CCM + node mgr | GCP CCM + auth plugin | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb control-plane ops and AWS EC2/ELB API usage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Runs out-of-tree AWS Cloud Controller Manager on self-managed EC2 Kubernetes clusters (`v1.37.1`).
* **SRE / operator:** Tracks synchronized multi-branch Go/`golang.org/x` CVE releases (`v1.32`–`v1.37`) and Fargate node labeling.
* **Developer:** Receives automatic node zone topology labels and Service load-balancer wiring without touching EC2 APIs.
* **Switching costs and lock-in:** Low — standard Kubernetes external cloud-provider contract; main churn trigger is migrating to managed EKS.

---

## STRIDE Threat Model

| Category | Risk in cloud-provider-aws (`v1.37.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen AWS keys used by CCM | Use IRSA / Pod Identity & IMDSv2 |
| **Tampering** | Unpinned CCM image on control plane | Verify `v1.37.1` digest in `srx-verify` |
| **Repudiation** | Unrecorded route/ELB mutations | Enable AWS CloudTrail on CCM role |
| **Information Disclosure** | Node labels expose VPC/instance details | Restrict cluster node read RBAC |
| **Denial of Service** | EC2 API rate-limit storm | Stay on `v1.34.4+` / `v1.37.1+` fixes |
| **Elevation of Privilege** | Over-broad EC2/IAM policy | Scope IAM strictly to CCM actions |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| EC2 API throttling | Medium | Medium | Delayed route/node updates | AWS API 5xx / throttle alert | Upgrade (`#1388` fix) & request quota |
| K8s/CCM version skew | High | Low | Broken node initialization | Upgrade pre-flight check | Align CCM minor tag to K8s minor |
| Fargate zone lookup error | Low | Low | Missing topology labels | Node label audit | Upgrade to `v1.37.1+` (`#1499`) |
| Static key leak | Critical | Low | AWS account compromise | IAM audit | Migrate to IRSA/Pod Identity & rotate |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform teams running self-managed Kubernetes on AWS EC2 (Cluster API, kops, kubeadm). |
| **Positioning & Messaging** | Official upstream out-of-tree Kubernetes cloud provider for AWS. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes/cloud-provider-aws` (`469` stars), Helm, and Cluster API AWS. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); maintained by Kubernetes SIG Cloud Provider. |
| **Sales Motion & Adoption Loop** | Installed automatically by `cluster-api-provider-aws` and self-managed AWS installers. |
| **Ecosystem, Partnerships & Moats** | Official `kubernetes` org governance and multi-branch release parity. |
| **Retention, Expansion & Risks** | Most users adopt managed EKS where AWS runs the CCM transparently. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave cloud CCMs external.
* **Verified `Interop` receipts:** Pin `v1.37.1` digests and matching Kubernetes minor tags inside `srx-verify` (`ADR-0008`).
* **Short-lived identity:** Require IRSA/Pod Identity and IMDSv2.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kubernetes Cloud Provider AWS Effective Today

* Offers the official **`Apache-2.0`** out-of-tree AWS CCM (`v1.37.1`, `469` stars, `399` forks, `16` open issues) with synchronized multi-branch Go/`golang.org/x` CVE patching, Fargate zone fixes, `aws-sdk-go-v2`, `SECURITY.md`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps cloud control-plane CCMs strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v1.37.1` digests and K8s version pairs inside `srx-verify`.
* **Peer alignment:** Completes the cloud-provider trifecta alongside `cloud-provider-azure` and `cloud-provider-gcp`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Coupling cloud-vendor EC2/IMDS SDKs into Sharbh's pure-Rust core runtime.
* Relying on static IAM keys for control-plane cloud controllers.
* Letting CCM minor tags drift behind Kubernetes minor upgrades.

---

## Primary Sources

* [kubernetes/cloud-provider-aws Repository (Apache-2.0)](https://github.com/kubernetes/cloud-provider-aws)
* [Cloud Provider AWS Documentation](https://cloud-provider-aws.sigs.k8s.io/)
* [cloud-provider-aws `v1.37.1` Release Notes](https://github.com/kubernetes/cloud-provider-aws/releases/tag/v1.37.1)
* [cloud-provider-aws `SECURITY.md`](https://github.com/kubernetes/cloud-provider-aws/blob/master/SECURITY.md)

---

## Cross-References

* [Kubernetes Cloud Provider Azure Dossier](../cloud-provider-azure/README.md)
* [Kubernetes Cloud Provider GCP Dossier](../cloud-provider-gcp/README.md)
* [eksctl Dossier](../eksctl/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
