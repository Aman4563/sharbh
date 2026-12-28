# Cluster API Provider AWS

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/cluster-api-provider-aws](https://github.com/kubernetes-sigs/cluster-api-provider-aws) | [CAPA Docs](http://cluster-api-aws.sigs.k8s.io/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Cluster API infrastructure provider for AWS (`api/`, `bootstrap/`, `cmd/`, `config/`, `controllers/`, `controlplane/`, `exp/`, `feature/`, `iam/`, `pkg/`, `templates/`, `test/`, `util/`, `version/`, `webhooks/`, `docs/`, `examples/`, `hack/`, `scripts/`, `main.go`, `Dockerfile`, `Makefile`, `PROJECT`, `OWNERS`, `OWNERS_ALIASES`, `AGENTS.md`, `AI_POLICY.md`, `CLAUDE.md`, `SECURITY_CONTACTS`, `cloudbuild.yaml`, `.goreleaser.yaml`, `.golangci.yml`, `.golangci-kal.yml`, `devbox.json`, `tilt-provider.json`, `metadata.yaml`, `netlify.toml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cluster API Provider AWS** (`kubernetes-sigs/cluster-api-provider-aws`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/cluster-api-provider-aws` | SPDX `Apache-2.0` | release `v2.13.1` | stars `735` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | In-cluster Go provider (`cmd/`, `controllers/`, `main.go`) plus `clusterawsadm` IAM bootstrap CLI (`iam/`). |
| **TUI** | None | Headless Kubernetes Cluster API provider only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Infrastructure provider; no bundled IDE extension. |
| **Web** | None | Docs hosted via `docs/` and `netlify.toml` (`cluster-api-aws.sigs.k8s.io`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `735` stars, `742` forks, and **`177` open issues** on `kubernetes-sigs/cluster-api-provider-aws` (`main` branch).
* **Verified releases:** **`v2.13.1`** (`2026-09-30`), alongside maintenance releases `v2.12.2` (`2026-09-30`) and `v2.11.3` (`2026-09-30`); prior `v2.13.0` (`2026-07-29`) and `v2.12.1` (`2026-07-09`), pushed `2026-12-28`.
* **Governance & policy files:** Ships `OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`, `AGENTS.md`, `AI_POLICY.md`, `CLAUDE.md`, `PROJECT`, `metadata.yaml`, `devbox.json`, `tilt-provider.json`, `.goreleaser.yaml`, `.golangci.yml`, `.golangci-kal.yml`, and `cloudbuild.yaml`.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed**; GitHub exposes `securityPolicyUrl`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **AWS infrastructure controllers (`controllers/`, `api/`, `pkg/`):** Reconciles `AWSCluster`, `AWSMachine`, VPC, subnets, NAT gateways, load balancers, and EKS resources declaratively.
* **EKS bootstrap & control plane (`bootstrap/`, `controlplane/`):** Manages AWS EKS control-plane and node-group lifecycles alongside self-managed EC2 clusters.
* **Admission & conversion webhooks (`webhooks/`):** Validates AWS resource specs and converts between Cluster API API versions cleanly.
* **IAM bootstrap & policies (`iam/`):** Encodes CloudFormation templates and IAM policy specs for `clusterawsadm` provisioning.
* **Experimental & feature gates (`exp/`, `feature/`):** Isolates preview AWS capabilities behind explicit runtime feature flags.
* **Cluster templates & examples (`templates/`, `examples/`, `config/`):** Provides `clusterctl` templates for EC2 and EKS cluster topologies.
* **Developer workflow tooling (`devbox.json`, `tilt-provider.json`, `cloudbuild.yaml`, `.goreleaser.yaml`):** Streamlines reproducible local Tilt loops and multi-arch release builds.
* **AI contribution policy (`AGENTS.md`, `AI_POLICY.md`, `CLAUDE.md`):** Sets explicit repository rules for agent-assisted contributions and reviews.
* **High fork ratio & backlog (`742` forks, `177` open issues):** Broad enterprise adoption accompanied by substantial AWS surface complexity.
* **Multi-branch release cadence (`v2.13.1`, `v2.12.2`, `v2.11.3`):** Parallel patch lines shipped simultaneously on `2026-09-30`, with pushes on `2026-12-28`.
* **Complements `cluster-api`, `cluster-api-operator`, `image-builder`, & `controller-runtime`:** Implements AWS infrastructure on top of Cluster API and `controller-runtime`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Cluster API Provider AWS` strictly as an optional external AWS lifecycle **`Interop`** provider (`ADR-0008`).

```mermaid
flowchart LR
    CAPI["cluster-api Core Controllers"] --> CAPA["CAPA Provider (v2.13.1)"]
    Img["image-builder Node AMIs"] --> CAPA
    IAM["iam Policies (clusterawsadm)"] --> CAPA
    CAPA --> AWS["AWS EC2, VPC, and EKS APIs"]
    Sharbh["Sharbh / srx-verify (Infra Interop)"] --> CAPA
```

---

## Release Notes and Feature Evolution

* **`v2.13.1` (`2026-09-30`, pushed `2026-12-28`, `735` stars, `Apache-2.0`):** Latest release shipped alongside maintenance patches `v2.12.2` (`2026-09-30`) and `v2.11.3` (`2026-09-30`), after `v2.13.0` (`2026-07-29`) and `v2.12.1` (`2026-07-09`).
* **Active multi-branch maintenance:** Three concurrent `v2.x` patch lines maintained under SIG Cluster Lifecycle with pushes on `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/`, `templates/`, `metadata.yaml`, `clusterctl-settings.json`, `envfile.example`, and `feature/` gates.
* **Security scope:** Scope controller IAM roles tightly per account using `iam/` templates, disable unused `exp/` feature flags, protect management-cluster kubeconfig and webhook TLS certs, pin `v2.13.1`, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes provider controller.

---

## Developer Workflow Analysis

1. **Bootstrap scoped IAM (`iam/`):** Review generated CloudFormation policies before provisioning AWS accounts.
2. **Pin provider release (`v2.13.1`):** Align CAPA with `cluster-api` compatibility entries in `metadata.yaml`.
3. **Pair with `image-builder` AMIs:** Reference hardened immutable node images in `templates/`.
4. **Archive receipts:** Store `v2.13.1` digests, AMI IDs, and IAM hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `735` stars, `742` forks, and **`177` open issues** on `kubernetes-sigs/cluster-api-provider-aws` (`Apache-2.0`).
* **Cluster reconcile time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go Cluster API provider).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/cluster-api-provider-aws`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` with GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Broad AWS IAM blast radius:** Management-cluster controllers provision VPCs, IAM roles, EC2 nodes, and EKS clusters across target accounts.
* **Large backlog (`177` open issues):** Reflects intricate AWS edge cases, API rate-limiting, and multi-version upgrade friction.

---

## Architectural Trade-offs and Limitations

* **CAPA vs. Terraform/IaC:** Delivers continuous declarative Kubernetes reconciliation and self-healing machines, adding a standing privileged management cluster (`v2.13.1`).
* **Go provider vs. pure Rust:** Official SIG Cluster Lifecycle implementation, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cloud fleet providers out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, SIG-owned, zero advisories. | **`177` open issues**; wide AWS IAM blast radius. |
| Three maintained `v2.x` lines, `AI_POLICY.md`. | No root `SECURITY.md` (`SECURITY_CONTACTS`). |

| Opportunities | Threats |
| :--- | :--- |
| Unifies EC2 & EKS under `cluster-api`. | Terraform/Crossplane compete on AWS fleets. |
| Active commits pushed `2026-12-28`. | Heavy upgrade matrix across `cluster-api` & AMI. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Cluster API Provider AWS` strictly as an optional external AWS lifecycle **`Interop`** provider with scoped IAM and pinned `v2.13.1` releases (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | CAPA (`v2.13.1`) | cluster-api | image-builder (`v0.1.55`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Provider) | Go (Operators) | Packer / Ansible | Pure Rust (`srx-verify`) |
| Primary role | AWS cluster infra | Fleet lifecycle | Node OS images | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund management clusters, AWS infrastructure bills, and `v2.x` upgrade testing.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Manages multi-account EC2 and EKS Kubernetes fleets declaratively via GitOps (`v2.13.1`).
* **SRE / operator:** Automates immutable node rollouts paired with `image-builder` AMIs.
* **Developer:** Requests isolated dev or staging AWS clusters through versioned `templates/`.
* **Switching costs and lock-in:** Moderate-to-high — moving off CAPA onto Terraform/Crossplane requires state-import planning.

---

## STRIDE Threat Model

| Category | Risk in CAPA (`v2.13.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue AWS account assumption | Enforce scoped IRSA / STS trust policies |
| **Tampering** | Unauthorized cluster CR alters VPC/SG | Gate cluster CRs behind signed GitOps PRs |
| **Repudiation** | Missing audit of AWS fleet mutations | Record `v2.13.1` & template hashes in `srx-verify` |
| **Information Disclosure** | Management kubeconfig exposes accounts | Lock down management cluster RBAC strictly |
| **Denial of Service** | AWS EC2/API rate limits stall upgrades | Tune reconcile concurrency & quotas |
| **Elevation of Privilege** | Over-broad `clusterawsadm` IAM role | Prune generated IAM policies per account |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| AWS API throttling | High | Medium | Stalled node scaling | Reconcile error alert | Adjust backoff & request quota bump |
| IAM role compromise | Critical | Low | Multi-account cluster loss | CloudTrail alert | Revoke role & rotate trust policy |
| `cluster-api` version skew | High | Medium | Conversion webhook failure | Upgrade dry-run | Match `metadata.yaml` matrix |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` / policy URL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and SREs managing multi-cluster Kubernetes fleets on AWS. |
| **Positioning & Messaging** | Official Kubernetes SIG Cluster API provider managing AWS EC2 and EKS clusters. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/cluster-api-provider-aws` (`735` stars, `742` forks) and `clusterctl`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Kubernetes SIG Cluster Lifecycle project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from teams standardizing on `cluster-api` and `image-builder`. |
| **Ecosystem, Partnerships & Moats** | Three parallel `v2.x` patch lines, `AI_POLICY.md`, zero advisories. |
| **Retention, Expansion & Risks** | `177` open issues and competition from Terraform, Crossplane, and direct EKS APIs. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave cloud providers external.
* **Verified infra `Interop`:** Record `v2.13.1` digests and AMI IDs inside `srx-verify` (`ADR-0008`).
* **Least-privilege IAM:** Require trimmed per-account roles instead of broad bootstrap policies.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Cluster API Provider AWS Effective Today

* Offers the official **`Apache-2.0`** Kubernetes SIG AWS provider (`v2.13.1`, `735` stars, `742` forks) with three concurrent patch branches, `SECURITY_CONTACTS`, `AI_POLICY.md`, and zero published advisories, while carrying `177` open issues.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go cloud lifecycle operators strictly out-of-process (`ADR-0008`).
* **Fleet receipts:** Tracks `v2.13.1` digests and cluster template hashes inside `srx-verify`.
* **Peer alignment:** Sits beside `cluster-api`, `cluster-api-operator`, `image-builder`, and `controller-runtime`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Granting overly broad cross-account AWS IAM roles to long-lived cluster controllers.
* Allowing unpinned `cluster-api` / CAPA minor combinations to drift across upgrades.
* Embedding Go infrastructure providers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/cluster-api-provider-aws Repository (Apache-2.0)](https://github.com/kubernetes-sigs/cluster-api-provider-aws)
* [cluster-api-provider-aws `v2.13.1` Release Notes](https://github.com/kubernetes-sigs/cluster-api-provider-aws/releases/tag/v2.13.1)
* [cluster-api-provider-aws `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/cluster-api-provider-aws/blob/main/SECURITY_CONTACTS)
* [CAPA Documentation](http://cluster-api-aws.sigs.k8s.io/)

---

## Cross-References

* [Cluster API Dossier](../cluster-api/README.md)
* [Cluster API Operator Dossier](../cluster-api-operator/README.md)
* [Kubernetes Image Builder Dossier](../image-builder/README.md)
* [Controller Runtime Dossier](../controller-runtime/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
