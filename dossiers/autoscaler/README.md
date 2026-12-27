# Kubernetes Autoscaler

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes/autoscaler](https://github.com/kubernetes/autoscaler)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes node and pod autoscaling suite (`cluster-autoscaler/`, `vertical-pod-autoscaler/`, `multidimensional-pod-autoscaler/`, `addon-resizer/`, `balancer/`, `builder/`, `hack/`, `CONTRIBUTING.md`, `OWNERS`, `OWNERS_ALIASES`, `README.md`, `SECURITY_CONTACTS`, `code-of-conduct.md`, `.devcontainer/`, `.coderabbit.yaml`, `.pre-commit-config.yaml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kubernetes Autoscaler** (`kubernetes/autoscaler`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes/autoscaler` | SPDX `Apache-2.0` | release `vertical-pod-autoscaler-chart-0.18.0` | stars `9,034` | pushed `2026-12-25` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as cluster controllers (`cluster-autoscaler/`, `vertical-pod-autoscaler/`) deployed via Helm charts and `kubectl`. |
| **TUI** | None | Headless Kubernetes autoscaling controllers and YAML specs only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `.devcontainer/` and `.coderabbit.yaml` contributor tooling. |
| **Web** | None | Documentation lives in component Markdown trees inside the repo. |
| **Mobile** | None | Cloud/cluster autoscaling infrastructure only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `9,034` stars, `4,548` forks, and `167` open issues on `kubernetes/autoscaler` (`master` branch).
* **Verified multi-component releases:** `vertical-pod-autoscaler-chart-0.18.0` (`2026-12-06`), `addon-resizer-1.9.0` (`2026-12-04`), `cluster-autoscaler-chart-9.61.0` (`2026-11-30`), and `cluster-autoscaler-chart-9.60.1` (`2026-11-25`), pushed `2026-12-25`.
* **Security contact convention:** Root ships `SECURITY_CONTACTS` (no root `SECURITY.md` observed in top-level tree).
* **Multi-tool monorepo:** Consolidates `cluster-autoscaler/`, `vertical-pod-autoscaler/`, `multidimensional-pod-autoscaler/`, `addon-resizer/`, `balancer/`, and `builder/`.

---

## Core Concepts and Technical Mechanisms

* **Node-pool scaling (`cluster-autoscaler/`):** Adjusts cloud node groups automatically when pending pods lack capacity or nodes stay underused.
* **Pod right-sizing (`vertical-pod-autoscaler/`):** Recommends or updates CPU and memory requests from observed workload utilization history.
* **Multi-dimensional scaling (`multidimensional-pod-autoscaler/`):** Coordinates vertical and horizontal scaling concepts under one component tree.
* **Control-plane sizing (`addon-resizer/`):** Scales lightweight cluster addon resource requests proportionally to cluster node count (`addon-resizer-1.9.0`).
* **Balancer and builder tooling (`balancer/`, `builder/`, `hack/`):** Supports cross-component balancing utilities and container image builds.
* **Independent chart releases (`cluster-autoscaler-chart-9.61.0`, `vertical-pod-autoscaler-chart-0.18.0`):** Ships component-scoped version streams matching Kubernetes release matrices.
* **SIG-Autoscaling governance (`OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`, `code-of-conduct.md`):** Follows official upstream Kubernetes community review processes.
* **Active high-fork ecosystem (`4,548` forks, `9,034` stars):** Broad cloud-provider plugin contributions across AWS, GCP, Azure, and bare-metal adapters.
* **Focused issue ratio (`167` open issues):** Relatively tidy backlog given the monorepo's multi-component breadth.
* **Modern contributor checks (`.devcontainer/`, `.pre-commit-config.yaml`, `.coderabbit.yaml`):** Standardizes onboarding and automated review checks.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of cloud-API scaling controllers and treats **`Apache-2.0`** `Kubernetes Autoscaler` strictly as a remote cluster **`Interop`** suite (`ADR-0008`).

```mermaid
flowchart LR
    Pods["Pending / Over-provisioned Pods"] --> VPA["vertical-pod-autoscaler/ (chart 0.18.0)"]
    Pods --> CA["cluster-autoscaler/ (chart 9.61.0)"]
    CA --> Cloud["Cloud Node Groups / CAPI"]
    Addons["addon-resizer/ (1.9.0)"] --> Pods
    Peers["Descheduler & Goldilocks (Peers)"] --> VPA
    Sharbh["Sharbh / srx-verify (Autoscaling Interop)"] --> CA
```

---

## Release Notes and Feature Evolution

* **`vertical-pod-autoscaler-chart-0.18.0` (`2026-12-06`), `addon-resizer-1.9.0` (`2026-12-04`), & `cluster-autoscaler-chart-9.61.0` (`2026-11-30`):** Active December `2026` releases across all three primary sub-projects (`pushed 2026-12-25`).
* **Frequent patch cadence:** `cluster-autoscaler-chart-9.60.1` (`2026-11-25`) and `vertical-pod-autoscaler-chart-0.17.0` (`2026-11-17`) confirm bi-weekly chart momentum.
* **Upstream stability:** `9,034` stars, `4,548` forks, and `167` open issues under `kubernetes/` org governance.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `cluster-autoscaler/`, `vertical-pod-autoscaler/`, `addon-resizer/`, component Helm charts, `OWNERS`, and `SECURITY_CONTACTS`.
* **Security scope:** Scope cloud IAM permissions strictly to managed node groups, configure hard max-node ceilings to prevent runaway billing, protect `vertical-pod-autoscaler/` admission webhooks with TLS and RBAC, and route disclosures via `SECURITY_CONTACTS` (no root `SECURITY.md` observed).
* **Keybindings:** None; headless Kubernetes controllers and Helm charts.

---

## Developer Workflow Analysis

1. **Match cluster minor version:** Pin `cluster-autoscaler-chart-9.61.0` and `vertical-pod-autoscaler-chart-0.18.0` to the target Kubernetes release.
2. **Start VPA in recommend mode:** Review `vertical-pod-autoscaler/` sizing hints (or pair with `Goldilocks`) before enabling automatic pod evictions.
3. **Cap node-group ceilings:** Enforce strict min/max node bounds and PodDisruptionBudgets inside `cluster-autoscaler/`.
4. **Archive scaling receipts:** Record pinned chart versions, IAM policy scopes, and max-node ceilings inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `9,034` stars, `4,548` forks, and `167` open issues on `kubernetes/autoscaler` (`Apache-2.0`).
* **Scale-up latency & eviction impact:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect `SECURITY_CONTACTS`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented). Also note no root `SECURITY.md` appeared alongside `SECURITY_CONTACTS`.
* **Cloud IAM blast radius:** `cluster-autoscaler/` modifies cloud ASGs/node pools; over-broad IAM policies create costly or destructive scale-down risks.
* **Eviction disruption risk:** Enabling `vertical-pod-autoscaler/` auto-update without PDBs can restart stateful or latency-sensitive workloads unexpectedly.
* **Runaway cost hazard:** Missing max-node caps under traffic spikes or crash-looping pending pods drive unbounded cloud spend.

---

## Architectural Trade-offs and Limitations

* **Upstream SIG standard vs. Karpenter speed:** `cluster-autoscaler/` supports broad clouds and Cluster API out-of-the-box, while specialized node provisioners may react faster on AWS.
* **Independent sub-project cadence vs. unified versioning:** Monorepo houses four distinct release streams (`cluster-autoscaler`, `vertical-pod-autoscaler`, `addon-resizer`, `multidimensional-pod-autoscaler`).
* **External `Interop` vs. embedded runtime:** Sharbh keeps cloud autoscaling controllers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official SIG **`Apache-2.0`** suite (`9,034` stars, `4,548` forks). | No root `SECURITY.md` (uses `SECURITY_CONTACTS`). |
| Active chart cadence across CA, VPA, and `addon-resizer`. | Cloud IAM and eviction misconfigs risk cost/outage spikes. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `Descheduler`, `Goldilocks`, and `Cluster API`. | Cloud-native node provisioners overlap on single clouds. |
| Broad cloud-provider support avoids vendor lock-in. | Multi-component monorepo versioning needs pinning rigor. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kubernetes Autoscaler` as the standard remote cluster-scaling **`Interop`** suite beside `Descheduler` and `Goldilocks` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Kubernetes Autoscaler (`0.18.0`/`9.61.0`) | Descheduler (`v0.37.0`) | Goldilocks (Peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (controllers) | Go (controller) | Go (VPA wrapper) | Pure Rust (`srx-verify`) |
| Primary focus | Node/pod autoscaling | Pod rebalancing | VPA UI/recs | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage cloud compute bills directly, making strict max-node caps critical.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants vendor-neutral node scaling (`cluster-autoscaler/`) and right-sizing (`vertical-pod-autoscaler/`) aligned to Kubernetes minor versions.
* **SRE / operator:** Wants bi-weekly chart releases, PDB-safe scale-down, and `SECURITY_CONTACTS` escalation paths.
* **Developer:** Wants right-sized CPU/memory recommendations without manually tuning YAML every sprint.
* **Switching costs and lock-in:** Low — standard Kubernetes node groups, PDBs, and resource requests remain fully portable.

---

## STRIDE Threat Model

| Category | Risk in Kubernetes Autoscaler | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue webhook replaces VPA mutator | Require valid TLS certs and strict webhook RBAC |
| **Tampering** | Altered Helm values disable max caps | Review `cluster-autoscaler` caps in GitOps PRs |
| **Repudiation** | Missing record of scale-down eviction | Log controller events into central audit sink |
| **Information Disclosure** | Broad cloud IAM exposes unrelated APIs | Scope IAM strictly to target node groups |
| **Denial of Service** | VPA restarts critical pods without PDB | Stage recommend mode and enforce PDBs |
| **Elevation of Privilege** | Compromised scaler alters cluster nodes | Isolate controller namespace and minimize RBAC |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unbounded scale-up billing | High | Medium | Large cloud spend spike | Billing/node alert | Enforce hard max-node cap and drain |
| VPA eviction outage | High | Medium | Service restart loop | Availability alert | Revert VPA to recommend-only mode |
| Over-broad cloud IAM | High | Low | Cross-group cloud changes | IAM audit scan | Restrict policy to tagged node pools |
| K8s version skew | Medium | Medium | API errors on scale | Controller log alert | Pin matching chart and image version |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform and SRE teams operating elastic Kubernetes clusters across any cloud or CAPI backend. |
| **Positioning & Messaging** | Markets official upstream Kubernetes SIG-Autoscaling reference controllers. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes/autoscaler` (`9,034` stars), official Helm charts, and cloud distros. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); clouds bundle managed autoscaling options. |
| **Sales Motion & Adoption Loop** | Adopted by default when clusters require dynamic node capacity and request tuning. |
| **Ecosystem, Partnerships & Moats** | Official `kubernetes/` org, `4,548` forks, and universal multi-cloud support. |
| **Retention, Expansion & Risks** | Newer cloud-specific provisioners compete on fast node launch latency. |

### Sharbh Counter-GTM Playbook

* **Zero local controller bloat:** Keep developer laptops clean of cloud-API scaling daemons.
* **Clean remote `Interop`:** Record pinned chart versions, IAM scopes, and max-node ceilings in `srx-verify` (`ADR-0008`).
* **Cost-safety defaults:** Highlight recommend-first VPA and hard node caps on every rollout.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kubernetes Autoscaler Effective Today

* Delivers the official **`Apache-2.0`** upstream scaling suite (`9,034` stars, `4,548` forks) covering `cluster-autoscaler/`, `vertical-pod-autoscaler/`, and `addon-resizer/` with active December `2026` releases.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps autoscaling controllers and cloud IAM strictly out-of-process (`ADR-0008`).
* **Safety receipts:** Tracks max-node ceilings, PDB gates, and pinned chart releases in `srx-verify`.
* **Peer alignment:** Pairs beside `Descheduler`, `Goldilocks`, and `Cluster API` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Deploying node autoscalers without strict cloud IAM scoping and max-node caps.
* Enabling automatic VPA pod mutations without PodDisruptionBudgets.
* Treating multiple independent monorepo release streams as one version tag.

---

## Primary Sources

* [kubernetes/autoscaler Repository (Apache-2.0)](https://github.com/kubernetes/autoscaler)
* [Kubernetes Autoscaler `cluster-autoscaler-chart-9.61.0`](https://github.com/kubernetes/autoscaler/releases/tag/cluster-autoscaler-chart-9.61.0)
* [Kubernetes Autoscaler `vertical-pod-autoscaler-chart-0.18.0`](https://github.com/kubernetes/autoscaler/releases/tag/vertical-pod-autoscaler-chart-0.18.0)
* [Kubernetes Autoscaler `LICENSE` (Apache-2.0)](https://github.com/kubernetes/autoscaler/blob/master/LICENSE)
* [Kubernetes Autoscaler `SECURITY_CONTACTS`](https://github.com/kubernetes/autoscaler/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [Descheduler Dossier](../descheduler/README.md)
* [Goldilocks Dossier](../goldilocks/README.md)
* [Cluster API Dossier](../cluster-api/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
