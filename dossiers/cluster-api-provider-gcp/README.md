# Cluster API Provider GCP

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/cluster-api-provider-gcp](https://github.com/kubernetes-sigs/cluster-api-provider-gcp) | [CAPG Docs](https://cluster-api-gcp.sigs.k8s.io/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Cluster API infrastructure provider for Google Cloud (`api/`, `cloud/`, `config/`, `controllers/`, `docs/`, `exp/`, `feature/`, `pkg/`, `templates/`, `test/`, `webhooks/`, `main.go`, `Dockerfile`, `Makefile`, `PROJECT`, `Tiltfile`, `OWNERS`, `OWNERS_ALIASES`, `AGENTS.md`, `AI_POLICY.md`, `SECURITY_CONTACTS`, `metadata.yaml`, `cloudbuild.yaml`, `tilt-provider.json`, `netlify.toml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cluster API Provider GCP** (`kubernetes-sigs/cluster-api-provider-gcp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/cluster-api-provider-gcp` | SPDX `Apache-2.0` | release `v1.14.0` | stars `234` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Go Cluster API provider (`main.go`, `controllers/`, `api/`); managed via `clusterctl` and `templates/`. |
| **TUI** | None | Headless Google Cloud lifecycle operator only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Infrastructure provider; no bundled IDE extension. |
| **Web** | None | Documentation hosted at `cluster-api-gcp.sigs.k8s.io` (`docs/`, `netlify.toml`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `234` stars, `243` forks, and `43` open issues on `kubernetes-sigs/cluster-api-provider-gcp` (`main` branch).
* **Verified releases:** **`v1.14.0`** (`2026-12-23`), `v1.13.1` (`2026-08-11`), `v1.13.0` (`2026-07-29`), `v1.12.0` (`2026-05-18`), and `v1.10.1` (`2026-05-06`), pushed `2026-12-28`.
* **Build & governance files:** Ships `OWNERS`, `OWNERS_ALIASES`, `AGENTS.md`, `AI_POLICY.md`, `SECURITY_CONTACTS`, `PROJECT`, `Tiltfile`, `metadata.yaml`, `cloudbuild.yaml`, `tilt-provider.json`, `netlify.toml`, `api/`, `cloud/`, `config/`, `controllers/`, `docs/`, `exp/`, `feature/`, `pkg/`, `templates/`, `test/`, and `webhooks/`.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed**; GitHub exposes `securityPolicyUrl`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **GCP infrastructure controllers (`controllers/`, `api/`, `cloud/`, `pkg/`):** Reconciles `GCPCluster`, `GCPMachine`, VPC networks, subnets, load balancers, and GKE resources declaratively.
* **Admission & conversion webhooks (`webhooks/`):** Validates GCP specs and converts between Cluster API API versions cleanly.
* **Experimental & feature gates (`exp/`, `feature/`):** Isolates preview Google Cloud capabilities behind explicit toggles.
* **Templates & metadata (`templates/`, `config/`, `metadata.yaml`, `clusterctl-settings.json`):** Drives `clusterctl` deployments across GCE and GKE topologies.
* **Local dev & CI (`Tiltfile`, `tilt-provider.json`, `cloudbuild.yaml`, `cloudbuild-nightly.yaml`):** Supports reproducible Tilt loops and nightly Cloud Build verification.
* **AI contribution policy (`AGENTS.md`, `AI_POLICY.md`):** Documents explicit repository expectations for agent-assisted contributions.
* **SIG Cluster Lifecycle ownership (`OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`):** Maintained under official Kubernetes SIG governance.
* **Steady `2026` cadence (`v1.14.0`, `v1.13.1`, `v1.13.0`, `v1.12.0`, `v1.10.1`):** Five releases shipped across eight months through December `2026`, with pushes on `2026-12-28`.
* **Low open backlog (`43` open issues across `234` stars):** Focused Google Cloud provider scope.
* **Complements `cluster-api`, `cluster-api-operator`, `cluster-api-provider-aws`, `image-builder`, & `gcp-compute-persistent-disk-csi-driver`:** Completes Google Cloud coverage inside Cluster API.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Cluster API Provider GCP` strictly as an optional external GCP fleet **`Interop`** provider (`ADR-0008`).

```mermaid
flowchart LR
    CAPI["cluster-api Core Controllers"] --> CAPG["CAPG Provider (v1.14.0)"]
    Img["image-builder GCE Images"] --> CAPG
    CAPG --> GCP["Google Cloud Compute and GKE APIs"]
    CSI["gcp-compute-pd-csi-driver Peer"] --> GCP
    Sharbh["Sharbh / srx-verify (Infra Interop)"] --> CAPG
```

---

## Release Notes and Feature Evolution

* **`v1.14.0` (`2026-12-23`, pushed `2026-12-28`, `234` stars, `Apache-2.0`):** Latest minor release after `v1.13.1` (`2026-08-11`), `v1.13.0` (`2026-07-29`), `v1.12.0` (`2026-05-18`), and `v1.10.1` (`2026-05-06`).
* **Active December `2026` release:** Recent minor bump aligned with Cluster API, with pushes on `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/`, `templates/`, `metadata.yaml`, `feature/` gates, and GCP Workload Identity / service-account configuration.
* **Security scope:** Use GCP Workload Identity instead of long-lived JSON service-account keys, scope IAM roles per project, disable unused `exp/` feature gates, pin `v1.14.0`, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes provider controller.

---

## Developer Workflow Analysis

1. **Configure Workload Identity:** Bind least-privilege GCP IAM roles scoped to target projects.
2. **Pin provider release (`v1.14.0`):** Match `cluster-api` compatibility in `metadata.yaml`.
3. **Pair with `image-builder` images:** Reference hardened GCE node images in `templates/`.
4. **Archive receipts:** Store `v1.14.0` digests and image IDs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `234` stars, `243` forks, and `43` open issues on `kubernetes-sigs/cluster-api-provider-gcp` (`Apache-2.0`).
* **Cluster reconcile time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go Cluster API provider).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/cluster-api-provider-gcp`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` with GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **GCP IAM blast radius:** Management-cluster controllers hold permissions to manage VPCs, Compute VMs, and GKE clusters across target projects.
* **Smaller community than AWS/Azure:** Fewer maintainers (`234` stars) handle GCE/GKE API parity alongside upstream `cluster-api` churn.

---

## Architectural Trade-offs and Limitations

* **CAPG vs. Terraform/Config Connector:** Brings continuous Kubernetes-native self-healing fleets, adding a standing management cluster and IAM surface (`v1.14.0`).
* **Go provider vs. pure Rust:** Official SIG Cluster Lifecycle provider, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cloud fleet providers out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v1.14.0`, zero advisories. | Smaller `234`-star maintainer pool. |
| `AI_POLICY.md`, `SECURITY_CONTACTS`, `43` issues. | Broad GCP IAM blast radius if un-scoped. |

| Opportunities | Threats |
| :--- | :--- |
| Completes AWS/Azure/GCP `cluster-api` triad. | Terraform & Config Connector dominate GCP IaC. |
| Active commits pushed `2026-12-28`. | Version skew across `cluster-api` upgrades. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Cluster API Provider GCP` strictly as an optional external GCP fleet **`Interop`** provider with Workload Identity (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | CAPG (`v1.14.0`) | CAPA (`v2.13.1`) | CAPZ (`v1.29.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Provider) | Go (Provider) | Go (Provider) | Pure Rust (`srx-verify`) |
| Primary role | GCP K8s infra | AWS K8s infra | Azure K8s infra | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay GCP compute/GKE bills and maintain management clusters.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Manages multi-project GCE and GKE Kubernetes fleets declaratively (`v1.14.0`).
* **SRE / operator:** Rolls immutable GCE node upgrades consistently with `image-builder`.
* **Developer:** Requests isolated GCP test clusters through versioned `templates/`.
* **Switching costs and lock-in:** Moderate — moving off CAPG onto Terraform requires state import.

---

## STRIDE Threat Model

| Category | Risk in CAPG (`v1.14.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen JSON service-account key | Prefer short-lived Workload Identity |
| **Tampering** | Unauthorized CR modifies VPC/firewall | Gate CRs behind signed GitOps PR review |
| **Repudiation** | Missing record of fleet changes | Store `v1.14.0` & template hashes in `srx-verify` |
| **Information Disclosure** | Management kubeconfig exposes projects | Lock down management-cluster RBAC |
| **Denial of Service** | GCP API quota limits stall scaling | Tune reconcile concurrency & quotas |
| **Elevation of Privilege** | Project Owner IAM granted to pod | Scope custom IAM roles narrowly |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| GCP quota exhaustion | High | Medium | Stalled node scaling | Reconcile error alert | Request quota bump & backoff |
| Service-account key leak | Critical | Low | Project-wide compromise | Cloud Audit Logs | Revoke key & move to Workload Identity |
| `cluster-api` skew | High | Medium | Webhook conversion fail | Upgrade dry-run | Match `metadata.yaml` matrix |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` / policy URL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and SREs managing Kubernetes fleets on Google Cloud. |
| **Positioning & Messaging** | Official Kubernetes SIG Cluster API provider managing GCE and GKE clusters. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/cluster-api-provider-gcp` (`234` stars) and `clusterctl`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Kubernetes SIG Cluster Lifecycle project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from multi-cloud `cluster-api` platform teams. |
| **Ecosystem, Partnerships & Moats** | `AI_POLICY.md`, `SECURITY_CONTACTS`, zero advisories. |
| **Retention, Expansion & Risks** | Small community (`234` stars) vs. Terraform and Google Config Connector. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave GCP providers external.
* **Verified infra `Interop`:** Record `v1.14.0` digests and image IDs inside `srx-verify` (`ADR-0008`).
* **Keyless auth baseline:** Require Workload Identity over static JSON service-account keys.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Cluster API Provider GCP Effective Today

* Provides the official **`Apache-2.0`** Kubernetes SIG GCP provider (`v1.14.0`, `234` stars, `243` forks, `43` issues) with `AI_POLICY.md`, `SECURITY_CONTACTS`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go GCP operators strictly out-of-process (`ADR-0008`).
* **Fleet receipts:** Tracks `v1.14.0` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `cluster-api`, `cluster-api-operator`, `cluster-api-provider-aws`, `image-builder`, and `gcp-compute-persistent-disk-csi-driver`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mounting long-lived JSON service-account keys inside cluster controllers.
* Granting project-owner IAM roles when scoped compute roles suffice.
* Embedding Go infrastructure providers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/cluster-api-provider-gcp Repository (Apache-2.0)](https://github.com/kubernetes-sigs/cluster-api-provider-gcp)
* [cluster-api-provider-gcp `v1.14.0` Release Notes](https://github.com/kubernetes-sigs/cluster-api-provider-gcp/releases/tag/v1.14.0)
* [cluster-api-provider-gcp `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/cluster-api-provider-gcp/blob/main/SECURITY_CONTACTS)
* [CAPG Documentation](https://cluster-api-gcp.sigs.k8s.io/)

---

## Cross-References

* [Cluster API Dossier](../cluster-api/README.md)
* [Cluster API Operator Dossier](../cluster-api-operator/README.md)
* [Cluster API Provider AWS Dossier](../cluster-api-provider-aws/README.md)
* [Kubernetes Image Builder Dossier](../image-builder/README.md)
* [GCP Compute Persistent Disk CSI Driver Dossier](../gcp-compute-persistent-disk-csi-driver/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
