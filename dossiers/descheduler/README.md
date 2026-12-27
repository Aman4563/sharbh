# Descheduler

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/descheduler](https://github.com/kubernetes-sigs/descheduler) *(`sigs.k8s.io/descheduler`, alias `kubernetes-incubator/descheduler`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes pod-eviction and rebalancing controller (`cmd/`, `pkg/`, `charts/`, `kubernetes/`, `metrics/`, `keps/`, `examples/`, `docs/`, `assets/`, `hack/`, `test/`, `vendor/`, `cloudbuild.yaml`, `Dockerfile`, `Dockerfile.dev`, `OWNERS`, `SECURITY_CONTACTS`, `.copilotignore`, `.golangci.yml`, `CONTRIBUTING-descheduler.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Descheduler** (`kubernetes-sigs/descheduler`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/descheduler` | SPDX `Apache-2.0` | release `v0.37.0` | stars `5,605` | pushed `2026-12-11` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Runs as a Kubernetes Job, CronJob, or Deployment binary (`cmd/`) with policy YAML files. |
| **TUI** | None | Headless cluster controller and declarative policy workflow only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `.copilotignore`, `.golangci.yml`, and `CONTRIBUTING-descheduler.md` contributor files. |
| **Web** | None | Documentation hosted at `sigs.k8s.io/descheduler` (`docs/`). |
| **Mobile** | None | Cluster pod-rebalancing controller only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `5,605` stars, `827` forks, and `33` open issues on `kubernetes-sigs/descheduler` (`master` branch).
* **Verified paired releases:** `v0.37.0` (`2026-10-04`, chart `descheduler-helm-chart-0.37.0`) and `v0.36.0` (`2026-05-20`, chart `descheduler-helm-chart-0.36.0`), pushed `2026-12-11`.
* **Tiny open-issue backlog:** Only `33` open issues across `5,605` stars signals very steady SIG-Scheduling maintenance.
* **Governance & build hygiene:** Root tracks `OWNERS`, `SECURITY_CONTACTS`, `keps/`, `metrics/`, `cloudbuild.yaml`, `Dockerfile`, `Dockerfile.dev`, and `vendor/`.

---

## Core Concepts and Technical Mechanisms

* **Policy-driven pod eviction (`cmd/`, `pkg/`):** Evaluates active cluster pods against configured strategies and evicts candidates so `kube-scheduler` places them better.
* **Strategy plugin architecture (`strategies_diagram.png`, `pkg/`):** Organizes rebalancing rules into modular eviction and balancing profiles driven by YAML configuration.
* **SIG-Scheduling enhancement process (`keps/`):** Tracks new eviction strategies, policy API versions, and framework changes through public design documents.
* **Dual deployment manifests (`charts/`, `kubernetes/`):** Ships Helm chart `descheduler-helm-chart-0.37.0` alongside raw Kubernetes manifests for CronJob and Deployment modes.
* **Built-in Prometheus metrics (`metrics/`):** Exposes eviction counters and runtime telemetry directly for cluster-operator alerting.
* **Reference policy examples (`examples/`):** Documents starter configurations so operators can dry-run and inspect strategies safely before enabling evictions.
* **Vendored reproducible builds (`vendor/`):** Pins Go dependency trees directly inside the repository for deterministic compilation.
* **Cloud build and container images (`cloudbuild.yaml`, `Dockerfile`, `Dockerfile.dev`):** Separates production container builds cleanly from local development images.
* **Code quality and AI hygiene (`.golangci.yml`, `.copilotignore`):** Enforces Go lint rules and documents assistant context boundaries transparently.
* **Official security ownership (`OWNERS`, `SECURITY_CONTACTS`):** Identifies Kubernetes SIG maintainers and responsible-disclosure contacts clearly.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer workstations free of cluster eviction controllers, and treats **`Apache-2.0`** `Descheduler` strictly as an optional remote Kubernetes **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Policy["examples/ & charts/ (Eviction Policy)"] --> Desch["Descheduler (v0.37.0)"]
    Desch --> API["Kubernetes Eviction API"]
    API --> K8s["kube-scheduler & Cluster Nodes"]
    K8s --> Karp["Karpenter / Node Consolidation"]
    Sharbh["Sharbh / srx-verify (Remote Cluster Interop)"] --> Desch
```

---

## Release Notes and Feature Evolution

* **`v0.37.0` (`2026-10-04`, pushed `2026-12-11`, `5,605` stars, `Apache-2.0`):** Paired with `descheduler-helm-chart-0.37.0` following `v0.36.0` and `descheduler-helm-chart-0.36.0` (`2026-05-20`).
* **Exceptionally calm maintenance (`33` open issues, `827` forks):** Mature Kubernetes SIG project aligned closely with cluster minor release cycles.
* **Former incubator lineage:** Legacy `kubernetes-incubator/descheduler` redirects cleanly to `kubernetes-sigs/descheduler`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/` Helm values (`descheduler-helm-chart-0.37.0`), `kubernetes/` manifests, `examples/` policy YAML, and `metrics/` scraping config.
* **Security scope:** Restrict eviction RBAC strictly to approved namespaces and respect `PodDisruptionBudget` guardrails, test new policies in dry-run mode first, keep `Dockerfile.dev` out of production clusters, and store cluster credentials outside workspace files.
* **Keybindings:** None; headless Kubernetes controller and CronJob binary.

---

## Developer Workflow Analysis

1. **Align release version:** Match `v0.37.0` and `descheduler-helm-chart-0.37.0` to the target cluster Kubernetes version.
2. **Author policy in Git:** Adapt `examples/` configurations into version-controlled `charts/` values with explicit namespace exclusions.
3. **Monitor eviction rates:** Watch `metrics/` dashboards for churn loops or unexpected restarts before tightening thresholds.
4. **Archive cluster receipts:** Record approved policy revisions and release tags inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,605` stars, `827` forks, and `33` open issues on `kubernetes-sigs/descheduler` (`Apache-2.0`).
* **Cluster bin-packing savings & eviction latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `SECURITY_CONTACTS`, and NVD for current CVEs (no CVEs invented).
* **Self-inflicted churn risk:** Aggressive eviction rules can repeatedly move stateful or slow-starting pods if `PodDisruptionBudget` settings or thresholds are loose.
* **Cluster-wide eviction RBAC:** The controller needs permission to evict pods across nodes, requiring careful RBAC scoping and namespace exclusions.
* **Pre-1.0 minor pacing:** `v0.36.0` to `v0.37.0` tracks Kubernetes API shifts, so operators must validate policy compatibility during upgrades.

---

## Architectural Trade-offs and Limitations

* **Post-placement rebalancing vs. admission queueing:** Evicts already-running pods to fix drift, whereas `Kueue` and `Volcano` control initial batch admission and queueing.
* **Pod-level hygiene vs. node autoscaling:** Works cleanly alongside `Karpenter` and `Goldilocks`, though it does not provision cloud nodes directly.
* **External `Interop` vs. embedded daemon:** Sharbh keeps cluster lifecycle controllers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official `kubernetes-sigs` **`Apache-2.0`** project (`5,605` stars, `33` open issues). | Poorly tuned policies can cause pod eviction churn. |
| Paired app/chart releases (`v0.37.0`) and `metrics/` telemetry. | Does not provision nodes or schedule initial placement. |

| Opportunities | Threats |
| :--- | :--- |
| Complements `Karpenter` and `Goldilocks` for cluster efficiency. | Cloud autoscalers add overlapping bin-packing features. |
| Simple CronJob mode lowers continuous memory overhead. | Over-eager eviction rules frustrate stateful app owners. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Descheduler` as a low-noise remote Kubernetes rebalancing **`Interop`** tool (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Descheduler (`v0.37.0`) | Karpenter (`Interop`) | Goldilocks (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (K8s controller) | Go (node provisioner) | Go (VPA advisor) | Pure Rust (`srx-verify`) |
| Primary focus | Pod rebalancing | Node autoscaling | Right-sizing recs | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams gain lower node waste in exchange for modest policy tuning and CronJob compute.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants automated rebalancing across long-running Kubernetes nodes so utilization drift does not inflate cloud bills.
* **SRE / operator:** Wants quiet maintenance (`33` open issues), paired Helm chart tags (`descheduler-helm-chart-0.37.0`), and `metrics/` alerts for eviction safety.
* **Developer:** Wants workloads to stay protected by `PodDisruptionBudget` rules without manual pod restarts after node upgrades.
* **Switching costs and lock-in:** Very low — removing the CronJob or Deployment leaves standard Kubernetes workloads untouched.

---

## STRIDE Threat Model

| Category | Risk in Descheduler (`v0.37.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthorized pod mimics controller service account | Lock RBAC to dedicated namespace service account |
| **Tampering** | Modified policy YAML adds destructive evictions | Track `charts/` policy values via signed Git PRs |
| **Repudiation** | Unexplained pod eviction spikes during incidents | Scrape `metrics/` and keep Kubernetes audit logs |
| **Information Disclosure** | Over-broad list permissions expose pod metadata | Restrict read scopes to target namespaces |
| **Denial of Service** | Eviction loop drops available service replicas | Enforce `PodDisruptionBudget` and eviction caps |
| **Elevation of Privilege** | Compromised controller evicts system components | Exclude `kube-system` and critical namespaces |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Eviction loop on slow pods | High | Medium | Service degradation | `metrics/` eviction spike | Pause CronJob and tighten policy thresholds |
| Critical namespace eviction | High | Low | Control-plane disruption | Pod restart alert | Add explicit namespace exclusion in Git |
| Policy API skew on upgrade | Medium | Low | Job exit failure | CronJob failure alert | Align policy config with `v0.37.0` schema |
| Missing PDB allows full drop | High | Medium | Brief endpoint outage | Readiness probe alert | Restore replicas and add `PodDisruptionBudget` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | FinOps and Kubernetes platform teams optimizing multi-node cluster utilization. |
| **Positioning & Messaging** | Markets the official Kubernetes SIG pod-rebalancing controller (`sigs.k8s.io/descheduler`). |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/descheduler` (`5,605` stars), Helm chart, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); bundled frequently into managed cluster runbooks. |
| **Sales Motion & Adoption Loop** | Low-risk dry-run and CronJob modes win quick adoption on crowded clusters. |
| **Ecosystem, Partnerships & Moats** | Official SIG-Scheduling governance, `827` forks, and `33` open issues. |
| **Retention, Expansion & Risks** | Node autoscalers (`Karpenter`) reduce need for standalone rebalancing on some fleets. |

### Sharbh Counter-GTM Playbook

* **Zero local cluster bloat:** Keep developer laptops free of Kubernetes eviction controllers.
* **Clean remote `Interop`:** Record policy versions and release tags inside `srx-verify` (`ADR-0008`).
* **Safety-first guidance:** Highlight dry-run validation and `PodDisruptionBudget` guardrails.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Descheduler Effective Today

* Offers official `kubernetes-sigs` **`Apache-2.0`** pod rebalancing (`5,605` stars, `33` open issues) with paired chart releases (`v0.37.0`, `descheduler-helm-chart-0.37.0`) and `metrics/`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Runs `Descheduler` strictly on remote Kubernetes clusters without embedding Go controllers in `srxd` (`ADR-0008`).
* **Evidence hygiene:** Tracks approved policy revisions and release tags inside `srx-verify`.
* **Complementary layering:** Pairs beside `Kueue`, `Volcano`, `Karpenter`, and `Goldilocks` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Enabling destructive pod evictions without dry-run validation and `PodDisruptionBudget` limits.
* Running cluster rebalancing controllers inside local developer environments.
* Leaving critical system namespaces unprotected from automated eviction rules.

---

## Primary Sources

* [kubernetes-sigs/descheduler Repository (Apache-2.0)](https://github.com/kubernetes-sigs/descheduler)
* [Descheduler Official Documentation](https://sigs.k8s.io/descheduler)
* [Descheduler `v0.37.0` Release Notes](https://github.com/kubernetes-sigs/descheduler/releases/tag/v0.37.0)
* [Descheduler `LICENSE` (Apache-2.0)](https://github.com/kubernetes-sigs/descheduler/blob/master/LICENSE)
* [Descheduler `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/descheduler/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [Kueue Dossier](../kueue/README.md)
* [Volcano Dossier](../volcano/README.md)
* [Karpenter Dossier](../karpenter/README.md)
* [Goldilocks Dossier](../goldilocks/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
