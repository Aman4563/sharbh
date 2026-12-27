# Volcano

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [volcano-sh/volcano](https://github.com/volcano-sh/volcano) *(`volcano.sh`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `licenses/` verified)
* **Language / Stack:** **Go** Kubernetes batch-scheduling system (`cmd/`, `pkg/`, `config/`, `defs/`, `installer/`, `staging/`, `benchmark/`, `example/`, `docs/`, `hack/`, `test/`, `licenses/`, `third_party/`, `SECURITY.md`, `SECURITY-INSIGHTS.yml`, `GOVERNANCE.md`, `MAINTAINERS.md`, `CITATION.cff`, `AGENTS.md`, `OWNERS`, `CHANGELOG.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Volcano** (`volcano-sh/volcano`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `volcano-sh/volcano` | SPDX `Apache-2.0` | release `v1.16.1` | stars `6,186` | pushed `2026-12-26` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships batch operator commands under `cmd/` alongside Kubernetes CRD manifests (`config/`, `installer/`). |
| **TUI** | None | Headless Kubernetes scheduler daemon and CLI workflow only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `AGENTS.md` contributor guidance and `staging/` Go API packages. |
| **Web** | None | Documentation hosted at `volcano.sh` (`docs/`). |
| **Mobile** | None | Cluster batch-scheduling system only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `6,186` stars, `1,722` forks, and `618` open issues on `volcano-sh/volcano` (`master` branch).
* **Verified triple-track releases:** `v1.16.1` (`2026-11-26`), `v1.15.4` (`2026-11-12`), `v1.14.7` (`2026-11-12`), and `v1.16.0` (`2026-10-14`), pushed `2026-12-26`.
* **Governance & attribution:** Root tracks `GOVERNANCE.md`, `MAINTAINERS.md`, `OWNERS`, `CITATION.cff`, `SECURITY.md`, `SECURITY-INSIGHTS.yml`, `licenses/`, and `third_party/`.
* **Benchmark & example suites:** Includes in-tree `benchmark/`, `example/`, and `defs/` alongside `installer/` deployment artifacts.

---

## Core Concepts and Technical Mechanisms

* **Dedicated scheduler runtime (`cmd/`, `pkg/`):** Runs Volcano scheduling, admission, and controller binaries to coordinate batch workloads on Kubernetes.
* **Staged Go APIs (`staging/`):** Separates reusable API types and client libraries cleanly from internal controller implementations.
* **Triple-branch maintenance (`v1.16.x`, `v1.15.x`, `v1.14.x`):** Sustains patch updates simultaneously across three minor release lines (`v1.16.1`, `v1.15.4`, `v1.14.7`).
* **Deployment packaging (`installer/`, `config/`, `defs/`):** Distributes Helm charts, manifests, and definition files for cluster-wide rollout.
* **In-tree benchmarks (`benchmark/`):** Tracks reproducible workload-scheduling test harnesses inside the main repository.
* **Reference examples (`example/`):** Supplies starter manifests for AI, HPC, and batch-job scenarios without external setup repos.
* **Academic citation support (`CITATION.cff`):** Exposes structured citation metadata for HPC and distributed-systems research teams.
* **Security governance (`SECURITY.md`, `SECURITY-INSIGHTS.yml`):** Publishes disclosure procedures and repository security metadata openly.
* **Third-party license ledger (`licenses/`, `third_party/`):** Tracks bundled dependency terms alongside the root **`Apache-2.0`** `LICENSE`.
* **Test and automation scripts (`test/`, `hack/`):** Runs unit, integration, and end-to-end cluster suites across supported Kubernetes versions.
* **Why Sharbh uses it as Interop:** Sharbh keeps local workspaces free of full Kubernetes batch schedulers, and treats **`Apache-2.0`** `Volcano` strictly as an optional remote cluster **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Workload["AI / HPC Batch Workload"] --> Volcano["Volcano Scheduler (v1.16.1)"]
    Config["installer/ & config/ (Queue Policy)"] --> Volcano
    Volcano --> Nodes["Kubernetes Compute & GPU Nodes"]
    Kueue["Kueue (Alternative Queue Layer)"] --> Nodes
    Sharbh["Sharbh / srx-verify (Remote Cluster Interop)"] --> Volcano
```

---

## Release Notes and Feature Evolution

* **`v1.16.1` (`2026-11-26`, pushed `2026-12-26`, `6,186` stars, `Apache-2.0`):** Latest patch release after `v1.16.0` (`2026-10-14`).
* **Parallel maintenance tracks:** `v1.15.4` and `v1.14.7` shipped on `2026-11-12` for enterprise stability.
* **Mature CNCF footprint (`1,722` forks, `618` open issues):** Long-running batch-scheduling community with `GOVERNANCE.md`, `MAINTAINERS.md`, and `CITATION.cff`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `installer/` packages, `config/` manifests, `defs/` definitions, and `CHANGELOG.md` release notes.
* **Security scope:** Restrict scheduler-policy and queue-config writes to cluster administrators, run controllers with scoped RBAC, audit `third_party/` upgrades, and keep cluster kubeconfigs outside workspace repositories.
* **Keybindings:** None; headless Kubernetes scheduler and CLI workflow.

---

## Developer Workflow Analysis

1. **Select release branch:** Pin `v1.16.x` for latest features or `v1.15.x`/`v1.14.x` for longer enterprise soak.
2. **Deploy via `installer/`:** Review Helm/manifest values and RBAC scopes in Git before applying to the cluster.
3. **Run `example/` smoke tests:** Verify batch admission and pod scheduling before onboarding shared AI or HPC jobs.
4. **Capture remote receipts:** Record job identifiers, exit states, and artifact digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,186` stars, `1,722` forks, and `618` open issues on `volcano-sh/volcano` (`Apache-2.0`).
* **Gang-scheduling throughput & p99 latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Scheduler daemon idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `SECURITY.md`, `SECURITY-INSIGHTS.yml`, and NVD for current CVEs (no CVEs invented).
* **Open issue backlog (`618` open issues):** Large active backlog mirrors broad HPC/AI production surface and integration complexity.
* **Dual-scheduler operational risk:** Running Volcano alongside custom `kube-scheduler` setups increases debugging complexity when pods stay pending.
* **Privileged admission surface:** Scheduler and webhook controllers hold broad cluster read/write permissions that demand tight RBAC scoping.

---

## Architectural Trade-offs and Limitations

* **Full batch scheduler vs. lightweight queue:** Delivers deeper batch-scheduling control than `Kueue`, at higher operational and upgrade complexity.
* **Three-branch support vs. single release line:** Helps enterprises stay stable, though maintainers split effort across `v1.14.x`, `v1.15.x`, and `v1.16.x`.
* **External `Interop` vs. embedded scheduler:** Sharbh keeps remote HPC schedulers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`Apache-2.0`** batch scheduler (`6,186` stars, `1,722` forks). | Heavier footprint and upgrade surface than `Kueue`. |
| Triple-branch patches (`v1.16.1`, `v1.15.4`, `v1.14.7`). | Large `618`-issue backlog complicates triage. |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for multi-node AI training and HPC labs. | `Kueue` gains traction for keeping upstream `kube-scheduler`. |
| `CITATION.cff` and `benchmark/` aid reproducible research. | Cloud-managed GPU schedulers reduce DIY demand. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Volcano` as an optional remote HPC/AI batch **`Interop`** target beside `Kueue` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Volcano (`v1.16.1`) | Kueue (`v0.21.2`) | Ray (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | Permissive OSS | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (K8s scheduler) | Go (K8s controller) | Python / C++ runtime | Pure Rust (`srx-verify`) |
| Primary focus | Batch/AI scheduling | K8s job queueing | Distributed compute | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; organizations fund Kubernetes cluster hardware, GPU nodes, and SRE maintenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants mature gang and batch scheduling semantics across shared AI and HPC Kubernetes clusters.
* **SRE / operator:** Wants triple-branch patch support (`v1.16.1`, `v1.15.4`, `v1.14.7`) and clear `GOVERNANCE.md` oversight.
* **Developer:** Wants distributed training jobs scheduled atomically onto remote GPU nodes without manual node pinning.
* **Switching costs and lock-in:** Moderate — Volcano job CRDs and scheduler plugins tie workflows to its API compared with plain Kubernetes Jobs.

---

## STRIDE Threat Model

| Category | Risk in Volcano (`v1.16.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged job submits to reserved cluster queue | Require cluster OIDC auth and namespace RBAC |
| **Tampering** | Unauthorized edit to scheduler or queue config | Store `config/` and `installer/` in signed Git repos |
| **Repudiation** | Missing record of evicted or preempted jobs | Export Kubernetes audit events append-only |
| **Information Disclosure** | Job templates leak tokens or dataset paths | Inject credentials via external secret managers |
| **Denial of Service** | Unbounded job submission stalls scheduler queue | Enforce namespace quotas and webhook limits |
| **Elevation of Privilege** | Over-scoped scheduler or webhook RBAC | Restrict controller permissions per `SECURITY.md` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Scheduler webhook outage | High | Low | Job submission blocked | Admission timeout alert | Restore prior healthy `v1.16.x`/`v1.15.x` pod |
| Dual-scheduler conflict | Medium | Medium | Pending pods across NS | Scheduler event audit | Pin explicit scheduler name in job spec |
| Unpatched `third_party/` bug | High | Low | Control-plane exposure | Advisory scan | Upgrade to latest supported patch branch |
| Misconfigured queue quota | Medium | Medium | Starved batch tenants | Queue wait-time alert | Roll back queue manifest via Git |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise AI infrastructure, HPC, and scientific-computing teams on Kubernetes. |
| **Positioning & Messaging** | Markets cloud-native batch scheduling (`volcano.sh`) with CNCF governance. |
| **Distribution & Acquisition Channels** | Distributed via `volcano-sh/volcano` (`6,186` stars), `installer/`, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); cloud vendors integrate it into enterprise AI suites. |
| **Sales Motion & Adoption Loop** | Adopted where teams need mature batch scheduling and multi-version stability. |
| **Ecosystem, Partnerships & Moats** | `1,722` forks, triple-track releases, `benchmark/`, `CITATION.cff`, and `GOVERNANCE.md`. |
| **Retention, Expansion & Risks** | Faces lighter alternatives like `Kueue` for teams avoiding custom schedulers. |

### Sharbh Counter-GTM Playbook

* **Zero local scheduler daemons:** Keep everyday developer workstations lightweight.
* **Remote batch `Interop`:** Invoke `Volcano` clusters strictly out-of-process (`ADR-0008`).
* **Objective peer comparison:** Document `Volcano` cleanly beside `Kueue` so teams pick minimal complexity.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Volcano Effective Today

* Delivers widely adopted **`Apache-2.0`** Kubernetes batch scheduling (`6,186` stars, `1,722` forks) backed by triple-branch patches (`v1.16.1`, `v1.15.4`, `v1.14.7`), `GOVERNANCE.md`, and `CITATION.cff`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Targets `Volcano` only on remote AI/HPC clusters without embedding Go schedulers in `srxd` (`ADR-0008`).
* **Receipt-backed tracking:** Records remote job states and manifest digests inside `srx-verify`.
* **Complementary layering:** Pairs beside `Kueue`, `Karpenter`, and `Ray` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring full custom cluster schedulers on developer laptops.
* Running unreviewed privileged admission webhooks across tenant namespaces.
* Leaving dual-scheduler routing ambiguous in deployment manifests.

---

## Primary Sources

* [volcano-sh/volcano Repository (Apache-2.0)](https://github.com/volcano-sh/volcano)
* [Volcano Official Site](https://volcano.sh)
* [Volcano `v1.16.1` Release Notes](https://github.com/volcano-sh/volcano/releases/tag/v1.16.1)
* [Volcano `LICENSE` (Apache-2.0)](https://github.com/volcano-sh/volcano/blob/master/LICENSE)
* [Volcano `SECURITY.md`](https://github.com/volcano-sh/volcano/blob/master/SECURITY.md)

---

## Cross-References

* [Kueue Dossier](../kueue/README.md)
* [Karpenter Dossier](../karpenter/README.md)
* [Ray Dossier](../ray/README.md)
* [Argo Workflows Dossier](../argo-workflows/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
