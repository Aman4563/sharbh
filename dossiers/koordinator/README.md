# Koordinator

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [koordinator-sh/koordinator](https://github.com/koordinator-sh/koordinator) *(`koordinator.sh`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** QoS-based Kubernetes scheduling and colocation system (`apis/`, `cmd/`, `pkg/`, `config/`, `dashboards/`, `docker/`, `docs/`, `examples/`, `hack/`, `test/`, `go.mod`, `go.sum`, `Makefile`, `PROJECT`, `ADOPTERS.md`, `AGENTS.md`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `OWNERS`, `OWNERS_ALIASES`, `SECURITY.md`, `embargo-policy.md`, `.snyk`, `.goreleaser.yaml`, `.golangci.yml`, `.license`, `.licenseignore`, `codecov.yml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Koordinator** (`koordinator-sh/koordinator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `koordinator-sh/koordinator` | SPDX `Apache-2.0` | release `v1.9.0` | stars `1,800` | pushed `2026-12-23` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as Kubernetes scheduler plugins and node agents (`cmd/`, `config/`, `kubectl`). |
| **TUI** | None | Headless QoS scheduling controllers, node agents, and YAML CRDs only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `AGENTS.md` contributor guidance in root. |
| **Web** | Partial | Ships monitoring `dashboards/`; docs hosted at `koordinator.sh`. |
| **Mobile** | None | Cluster QoS-based workload colocation only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,800` stars, `509` forks, and `129` open issues on `koordinator-sh/koordinator` (`main` branch).
* **Verified releases:** `v1.9.0` (`2026-12-21`), `v1.8.0` (`2026-04-16`), `v1.7.0` (`2025-10-23`), `v1.6.1` (`2025-08-07`), and `v1.6.0` (`2025-02-21`), pushed `2026-12-23`.
* **Security governance:** Root tracks `SECURITY.md`, `embargo-policy.md`, `.snyk`, `.license`, and `.licenseignore`.
* **Bilingual docs:** Ships `README.md` and `README-zh_CN.md` alongside `ADOPTERS.md` and `dashboards/`.

---

## Core Concepts and Technical Mechanisms

* **QoS-based scheduling (`apis/`, `cmd/`, `pkg/`):** Extends Kubernetes scheduling to colocate latency-sensitive microservices alongside batch, big-data, and AI jobs safely.
* **Node resource orchestration (`config/`, `docker/`):** Pairs cluster-wide scheduling policies with node-level enforcement agents and container builds.
* **Fresh `v1.9.0` release (`2026-12-21`):** Ships active feature releases with recent `main` pushes (`2026-12-23`).
* **Observability views (`dashboards/`):** Bundles ready-to-import monitoring dashboards tracking colocation utilization and contention.
* **Formal embargo & vulnerability policy (`SECURITY.md`, `embargo-policy.md`, `.snyk`):** Documents responsible disclosure timelines and automated security scanning clearly.
* **Adopter & community governance (`ADOPTERS.md`, `OWNERS`, `OWNERS_ALIASES`, `PROJECT`):** Records CNCF-aligned stewardship and production colocation deployments.
* **License gate hygiene (`LICENSE`, `.license`, `.licenseignore`):** Automates **`Apache-2.0`** header checks across contributions.
* **Agent-aware docs (`AGENTS.md`, `examples/`, `docs/`):** Gives human and coding-agent contributors concise architecture context and sample specs.
* **Release & lint automation (`.goreleaser.yaml`, `.golangci.yml`, `codecov.yml`, `test/`):** Checks Go builds, tests, and packaged artifacts continuously.
* **Moderate open backlog (`129` open issues, `509` forks):** Healthy engagement across microservices and AI colocation users.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of custom Kubernetes schedulers and node-QoS agents, and classifies **`Apache-2.0`** `Koordinator` strictly as an optional remote cluster-scheduling **`Interop`** platform (`ADR-0008`).

```mermaid
flowchart LR
    Workloads["Web + Big-Data + AI Jobs"] --> Coord["Koordinator Scheduler (v1.9.0)"]
    Coord --> Agents["Node QoS Agents (config/)"]
    Agents --> Dash["dashboards/ Utilization Views"]
    Peers["HAMi / Kueue / Volcano (Peers)"] --> Coord
    Sharbh["Sharbh / srx-verify (Scheduling Interop)"] --> Coord
```

---

## Release Notes and Feature Evolution

* **`v1.9.0` (`2026-12-21`, pushed `2026-12-23`, `1,800` stars, `Apache-2.0`):** Latest minor release after `v1.8.0` (`2026-04-16`), `v1.7.0` (`2025-10-23`), and `v1.6.1` (`2025-08-07`).
* **Steady ~6-to-8-month minor cadence:** Regular upgrades with zero stalled-repo signs.
* **Balanced backlog (`129` open issues, `509` forks):** Active community forks relative to `1,800` stars.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/`, `examples/`, `dashboards/`, `PROJECT`, `.snyk`, and `go.mod`.
* **Security scope:** Protect scheduler and node-agent RBAC strictly to scheduling and cgroup controls, test colocation contention limits in staging before mixing latency-sensitive services with AI/batch workloads, and follow `SECURITY.md` plus `embargo-policy.md` for disclosures.
* **Keybindings:** None; headless Kubernetes scheduler, node agents, and `dashboards/`.

---

## Developer Workflow Analysis

1. **Validate kernel & cgroup support:** Confirm node OS compatibility before rolling out `config/` agents for `v1.9.0`.
2. **Stage mixed workloads:** Test QoS isolation between synthetic web and batch jobs using `examples/` manifests.
3. **Monitor `dashboards/`:** Watch tail latency and throttling metrics closely during initial colocation rollouts.
4. **Archive tuning receipts:** Record pinned `v1.9.0` tags, QoS tiers, and SLO results inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,800` stars, `509` forks, and `129` open issues on `koordinator-sh/koordinator` (`Apache-2.0`).
* **Colocation utilization gain & tail-latency impact:** `Unmeasured` inside the Sharbh benchmark harness.
* **Scheduler & node-agent idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, `embargo-policy.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Privileged node QoS agents:** Node-level resource enforcement touches cgroups and host metrics, requiring tight DaemonSet isolation.
* **Noisy-neighbor tail latency:** Aggressive colocation of batch/AI jobs alongside web traffic can trigger latency spikes if QoS thresholds drift.
* **Scheduler plugin complexity:** Custom scheduling plugins must track upstream Kubernetes version upgrades carefully.

---

## Architectural Trade-offs and Limitations

* **QoS colocation vs. dedicated pools:** Improves cluster utilization by mixing workload classes on shared nodes, trading off strict physical-node isolation.
* **Broad colocation vs. GPU-only sharing:** Complements specialized GPU slicers like `HAMi` and queue managers like `Kueue`/`Volcano`.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cluster scheduling daemons strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Fresh **`Apache-2.0`** QoS scheduler (`v1.9.0`, `1,800` stars). | Privileged node agents touch host cgroup controls. |
| `SECURITY.md`, `embargo-policy.md`, `.snyk`, `dashboards/`. | ~6–8 month spacing between minor release tags. |

| Opportunities | Threats |
| :--- | :--- |
| Cuts compute waste by colocating AI/batch with web pods. | `Kueue`, `Volcano`, and `HAMi` overlap in AI clusters. |
| `509` forks and `ADOPTERS.md` show real production interest. | Dedicated node pools stay simpler for small teams. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Koordinator` as an optional remote QoS-colocation **`Interop`** target beside `HAMi`, `Kueue`, and `KWOK` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Koordinator (`v1.9.0`) | HAMi (`v2.11.1`) | KWOK (`v0.8.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (scheduler/agent) | Go + C/CUDA | Go (sim CLI/ctrl) | Pure Rust (`srx-verify`) |
| Primary focus | QoS colocation | Heterogeneous vGPU | Fake-node scale sim | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams lower wasted cluster compute while funding QoS tuning and SLO monitoring.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants higher node utilization by safely colocating latency-sensitive services with batch/AI workloads (`v1.9.0`).
* **SRE / operator:** Wants bundled `dashboards/`, `SECURITY.md`, `embargo-policy.md`, and `.snyk` security automation.
* **Developer:** Wants batch and AI jobs scheduled reliably using standard Kubernetes annotations.
* **Switching costs and lock-in:** Moderate — workloads remain standard Kubernetes pods, while QoS annotation schemas and custom scheduler profiles need translation if removed.

---

## STRIDE Threat Model

| Category | Risk in Koordinator (`v1.9.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue pod claims high-priority QoS tier | Enforce admission policies per namespace |
| **Tampering** | Compromised agent skews cgroup limits | Isolate node agents and pin signed digests |
| **Repudiation** | Missing trace of preemption/eviction | Export scheduler audit events externally |
| **Information Disclosure** | Shared node leaks cache timing noise | Isolate regulated tenants on dedicated pools |
| **Denial of Service** | Batch spike degrades colocated web SLO | Tune QoS thresholds and monitor `dashboards/` |
| **Elevation of Privilege** | Privileged node agent abused on host | Restrict DaemonSet RBAC to required cgroups |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Latency regression on colocation | High | Medium | Shared node web pods | `dashboards/` p99 alert | Evict low-priority batch tier first |
| Privileged agent crash | Medium | Low | Stalled QoS updates | DaemonSet alert | Restart agent and verify cgroup state |
| Scheduler/K8s skew | High | Low | Pending pod backlog | Scheduler error logs | Pin matched `v1.9.0` plugin release |
| Unscoped QoS spoofing | Medium | Medium | Priority inversion | Admission policy check | Gate priority labels by namespace |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | High-scale cloud-native engineering teams colocating web, big-data, and AI workloads on Kubernetes. |
| **Positioning & Messaging** | Markets QoS-based scheduling for optimal workload layout (`koordinator.sh`). |
| **Distribution & Acquisition Channels** | Distributed via `koordinator-sh/koordinator` (`1,800` stars), `config/`, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); enterprise platforms offer managed colocation options. |
| **Sales Motion & Adoption Loop** | Adopted when large clusters seek higher utilization without sacrificing web SLOs. |
| **Ecosystem, Partnerships & Moats** | `509` forks, `ADOPTERS.md`, `embargo-policy.md`, and fresh `v1.9.0` momentum. |
| **Retention, Expansion & Risks** | Faces overlap from `Kueue`, `Volcano`, `HAMi`, and separate dedicated node pools. |

### Sharbh Counter-GTM Playbook

* **Zero local scheduler bloat:** Keep developer laptops clean of cluster QoS agents and custom schedulers.
* **Clean remote `Interop`:** Record pinned `v1.9.0` configs and SLO gates inside `srx-verify` (`ADR-0008`).
* **Tenant separation:** Reserve aggressive colocation for non-regulated or compatible trust tiers.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Koordinator Effective Today

* Offers active **`Apache-2.0`** QoS-based colocation scheduling (`v1.9.0`, `1,800` stars, `509` forks) with `dashboards/`, `SECURITY.md`, `embargo-policy.md`, and `.snyk`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves custom schedulers and node agents strictly out-of-process (`ADR-0008`).
* **Verification receipts:** Tracks QoS policies, pinned releases, and SLO metrics inside `srx-verify`.
* **Peer alignment:** Sits beside `HAMi`, `KWOK`, and `Kubeflow Trainer` dossiers in Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing untrusted multi-tenant workloads on shared nodes without admission gates.
* Running unguarded custom scheduler plugins without latency rollback thresholds.
* Coupling local ADE tasks to cluster-only cgroup colocation agents.

---

## Primary Sources

* [koordinator-sh/koordinator Repository (Apache-2.0)](https://github.com/koordinator-sh/koordinator)
* [Koordinator Official Site](https://koordinator.sh)
* [Koordinator `v1.9.0` Release Notes](https://github.com/koordinator-sh/koordinator/releases/tag/v1.9.0)
* [Koordinator `LICENSE` (Apache-2.0)](https://github.com/koordinator-sh/koordinator/blob/main/LICENSE)
* [Koordinator `SECURITY.md`](https://github.com/koordinator-sh/koordinator/blob/main/SECURITY.md)

---

## Cross-References

* [HAMi Dossier](../hami/README.md)
* [KWOK Dossier](../kwok/README.md)
* [Kubernetes Autoscaler Dossier](../autoscaler/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
