# eksctl

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [eksctl-io/eksctl](https://github.com/eksctl-io/eksctl) | [eksctl.io](https://eksctl.io)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` adds `Copyright 2018 Weaveworks` / `Copyright 2023 The eksctl Authors` above standard Apache 2.0 text so GitHub API reports `NOASSERTION`; Go module path remains `github.com/weaveworks/eksctl`)
* **Language / Stack:** **Go** (`go 1.27.3`, `aws-sdk-go-v2 v1.49.0`, `aws/amazon-ec2-instance-selector/v3 v3.1.3`, `Masterminds/semver/v3 v3.5.0`) official Amazon EKS CLI backed by AWS CloudFormation (`cmd/`, `pkg/`, `examples/`, `integration/`, `userdocs/`, `docs/`, `DCO`, `SECURITY.md`, `ATTRIBUTIONS.md`, `Dockerfile`, `Makefile`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **eksctl** (`eksctl-io/eksctl`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `eksctl-io/eksctl` | SPDX `Apache-2.0` | release `v0.234.0` | stars `5221` | pushed `2026-12-24` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `eksctl` binary (`cmd/`, `pkg/`) for provisioning and managing Amazon EKS clusters. |
| **TUI** | None | Streaming CLI logs only; no interactive terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cloud cluster CLI; no bundled IDE extension. |
| **Web** | None | Docs hosted at `eksctl.io` (`userdocs/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `5,221` stars, `1,510` forks, `81` open issues, and `15` open PRs on `eksctl-io/eksctl` (`main` branch, HEAD `add4629cfa` committed `2026-12-21`, pushed `2026-12-24`).
* **Verified releases:** Latest **`v0.234.0`** (`2026-12-09`), after `v0.234.0-rc.0` (`2026-12-09`), `v0.233.0` (`2026-12-03`), and `v0.233.0-rc.0` (`2026-12-03`).
* **Legacy redirect alias:** `weaveworks/eksctl` redirects cleanly to `eksctl-io/eksctl` (verified `2026-12-29`). `v0.233.0` stopped publishing to `weaveworks/homebrew-tap` in favor of the AWS Homebrew tap.
* **Security reporting note:** Ships **`SECURITY.md`** and `DCO`; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Declarative CloudFormation cluster provisioning (`eksctl create cluster`):** Translates CLI flags or YAML `ClusterConfig` specs into AWS CloudFormation stacks managing VPCs, subnets, control planes, IAM roles, and nodegroups.
* **EKS Auto Mode (`v0.195.0+`):** Supports managed automation for compute, storage, and networking inside Amazon EKS clusters (`userdocs/src/usage/auto-mode.md`).
* **EKS Hybrid Nodes:** Extends EKS cluster management onto on-premises and edge infrastructure using customer-managed hardware.
* **Well-known IAM & Pod Identity policies (`v0.233.0`–`v0.234.0`):** Automates IAM Workload Identity pod identity associations (`#8938`), AWS Load Balancer Controller quota policy permissions (`ec2:ValidateSecurityGroupQuotasForInterface`, `#8929`), and EFS CSI driver permissions.
* **OS image currency (`v0.233.0`):** Added support for AmazonLinux2027 (`#8920`) alongside EC2 instance selector integration (`amazon-ec2-instance-selector/v3 v3.1.3`).
* **Fast Go toolchain cadence:** Tracks `go 1.27.3` and `aws-sdk-go-v2 v1.49.0` with frequent minor releases.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `eksctl` strictly as an optional external AWS EKS provisioning **`Interop`** CLI (`ADR-0008`).

```mermaid
flowchart LR
    CLI["eksctl (v0.234.0)"] -->|"CloudFormation"| CFN["AWS CloudFormation Stacks"]
    CFN --> EKS["Amazon EKS Control Plane"]
    CFN --> Nodes["Managed / Auto / Hybrid Nodes"]
    CFN --> IAM["Pod Identity / Addon IAM Policies"]
    Sharbh["Sharbh / srx-verify (AWS Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v0.234.0` (`2026-12-09`, pushed `2026-12-24`, `5,221` stars, `Apache-2.0`):** Added `ec2:ValidateSecurityGroupQuotasForInterface` to the AWS Load Balancer Controller policy (`#8929`) and missing EFS CSI driver permissions (S3 Files, `DescribeMountTargets`) to `efsCSIController`.
* **`v0.233.0` (`2026-12-03`):** Added IAM Workload Identity support for pod identity associations (`#8938`), added AmazonLinux2027 support (`#8920`), and stopped publishing to `weaveworks/homebrew-tap` in favor of the AWS tap.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `ClusterConfig` YAML files passed to `eksctl` commands, standard AWS SDK credentials/profiles (`aws-sdk-go-v2`), and kubeconfig output.
* **Key settings:** EKS Auto Mode flags, Hybrid Nodes configuration, managed nodegroups, pod identity associations, and well-known addon IAM policies.
* **Security scope:** Requires high-privilege AWS IAM permissions to create CloudFormation stacks and IAM roles; scope IAM roles per cluster, migrate off deprecated `weaveworks/homebrew-tap`, pin `v0.234.0` digests, and follow `SECURITY.md`.
* **Keybindings:** None; non-interactive CLI.

---

## Developer Workflow Analysis

1. **Install from official tap:** Install `eksctl` from the AWS Homebrew tap or verified GitHub release binary (`v0.234.0`).
2. **Author `ClusterConfig`:** Declare VPC, EKS Auto Mode or nodegroups, and Pod Identity associations in versioned YAML.
3. **Provision or update:** Run `eksctl create cluster -f cluster.yaml` and monitor CloudFormation stack events.
4. **Archive receipts:** Record `v0.234.0` digests and stack ARNs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,221` stars, `1,510` forks, `81` open issues, and `15` open PRs on `eksctl-io/eksctl` (`Apache-2.0`).
* **Cluster creation wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Go CLI process).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `eksctl-io/eksctl`.
* **Active maintenance:** Tracks `go 1.27.3`, ships `SECURITY.md`, requires DCO (`DCO`), and updates well-known IAM policies promptly (`v0.234.0`).
* **Broad AWS IAM blast radius:** Provisioning CloudFormation stacks and IAM roles requires elevated AWS credentials, magnifying risk if shared developer profiles hold admin rights.
* **Legacy `weaveworks` references:** `go.mod` still declares `module github.com/weaveworks/eksctl`, and GitHub reports `NOASSERTION` on `LICENSE` due to copyright headers above standard Apache 2.0 text.

---

## Architectural Trade-offs and Limitations

* **CloudFormation wrapper vs. Terraform/OpenTofu:** `eksctl` accelerates EKS bootstrapping with strong AWS-maintained defaults, while Terraform/OpenTofu handle multi-cloud state and cross-service dependency graphs better.
* **AWS EKS lock-in:** Targets Amazon EKS exclusively; cannot manage GKE, AKS, or bare-metal clusters.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `5,221` stars, `go 1.27.3`. | AWS EKS-only CloudFormation coupling. |
| Auto Mode, Hybrid Nodes, Pod Identity. | Broad IAM permissions needed to run. |

| Opportunities | Threats |
| :--- | :--- |
| Fast EKS bootstrapping + addon policies. | Competition from Terraform/OpenTofu modules. |
| Clean transfer off `weaveworks` tap. | CloudFormation drift vs. manual edits. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `eksctl` strictly as an optional external AWS EKS provisioning **`Interop`** CLI backed by scoped IAM roles (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | eksctl (`v0.234.0`) | eks-node-viewer (`v0.7.4`) | cloud-provider-aws | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | External K8s CCM | Core platform |
| Implementation lang | Go (`go 1.27.3`) | Go (`go 1.26.10`) | Go (`go 1.27.0`) | Pure Rust (`srx-verify`) |
| Primary role | EKS cluster provisioning | Node capacity/cost TUI | AWS CCM controllers | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay underlying AWS EKS/EC2/NAT/CloudFormation bills and IAM governance overhead.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Provisions standardized Amazon EKS clusters with Auto Mode, Hybrid Nodes, and well-known addon IAM policies (`v0.234.0`).
* **SRE / operator:** Updates nodegroups, AmazonLinux2027 AMIs, and Pod Identity associations without hand-authoring CloudFormation JSON.
* **Developer:** Spins up short-lived dev/test EKS clusters with `eksctl create cluster` and tears them down cleanly via stack deletion.
* **Switching costs and lock-in:** Moderate — CloudFormation stacks created by `eksctl` encode naming and tagging conventions that require import/migration steps when moving to Terraform or OpenTofu.

---

## STRIDE Threat Model

| Category | Risk in eksctl (`v0.234.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen long-lived AWS access keys | Require short-lived AWS SSO / STS credentials |
| **Tampering** | Deprecated tap or unpinned binary | Install from AWS tap & pin `v0.234.0` digest |
| **Repudiation** | Ad-hoc CLI flags skip Git history | Require `ClusterConfig` YAML in GitOps |
| **Information Disclosure** | Outputs leak account IDs & ARNs | Redact AWS account metadata in `srx-verify` |
| **Denial of Service** | CloudFormation stack deletion stalls | Audit orphaned ENIs/LBs before teardown |
| **Elevation of Privilege** | Over-broad addon IAM policies | Review well-known IAM policy diffs on upgrade |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| CloudFormation drift | High | Medium | Failed cluster upgrade | Drift detection scan | Reconcile stack or migrate to IaC |
| Missing addon IAM perm | Medium | Medium | Broken LB/EFS controller | Controller IAM errors | Upgrade to `v0.234.0+` policy set |
| Stale `weaveworks` tap | Low | Medium | Outdated binary missing fixes | Version check | Switch to official AWS Homebrew tap |
| Stuck stack rollback | Medium | Low | Blocked cluster change | CFN event log | Clean blocking SG/ENI & retry rollback |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AWS platform engineers and DevOps teams adopting Amazon EKS. |
| **Positioning & Messaging** | Official CLI for creating and managing Amazon EKS clusters in minutes. |
| **Distribution & Acquisition Channels** | Distributed via `eksctl-io/eksctl` (`5,221` stars), AWS Homebrew tap, and AWS docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); drives AWS EKS cloud consumption. |
| **Sales Motion & Adoption Loop** | Referenced directly in official AWS EKS getting-started guides. |
| **Ecosystem, Partnerships & Moats** | Deep day-zero support for EKS Auto Mode, Hybrid Nodes, and addon IAM policies. |
| **Retention, Expansion & Risks** | Enterprise standardization on Terraform/OpenTofu for full AWS estates. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave cloud provisioning CLIs external.
* **Verified `Interop` receipts:** Pin `v0.234.0` digests and legacy alias `weaveworks/eksctl` inside `srx-verify` (`ADR-0008`).
* **Least-privilege credentials:** Enforce short-lived STS profiles and versioned `ClusterConfig` YAML.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes eksctl Effective Today

* Offers the official **`Apache-2.0`** Amazon EKS CLI (`v0.234.0`, `5,221` stars, `1,510` forks) on `go 1.27.3` with EKS Auto Mode, Hybrid Nodes, Pod Identity associations, AmazonLinux2027 support, `SECURITY.md`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps AWS provisioning CLIs strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.234.0` digests and legacy redirect `weaveworks/eksctl` inside `srx-verify`.
* **Peer alignment:** Sits beside `eks-node-viewer`, `karpenter`, and `aws-fsx-csi-driver`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring permanent broad admin IAM keys on developer workstations.
* Coupling cloud-provider CloudFormation logic inside Sharbh's pure-Rust core runtime.
* Carrying stale tap references (`weaveworks/homebrew-tap`) past upstream deprecation.

---

## Primary Sources

* [eksctl-io/eksctl Repository (Apache-2.0)](https://github.com/eksctl-io/eksctl)
* [eksctl Documentation (`eksctl.io`)](https://eksctl.io)
* [eksctl `v0.234.0` Release Notes](https://github.com/eksctl-io/eksctl/releases/tag/v0.234.0)
* [eksctl `SECURITY.md`](https://github.com/eksctl-io/eksctl/blob/main/SECURITY.md)

---

## Cross-References

* [EKS Node Viewer Dossier](../eks-node-viewer/README.md)
* [Karpenter Dossier](../karpenter/README.md)
* [AWS FSx CSI Driver Dossier](../aws-fsx-csi-driver/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
