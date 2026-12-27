# Kueue

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/kueue](https://github.com/kubernetes-sigs/kueue) *(`kueue.sigs.k8s.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes-native job-queueing controller (`apis/`, `cmd/`, `pkg/`, `internal/`, `client-go/`, `charts/`, `config/`, `keps/`, `docs/`, `site/`, `test/`, `vendor/`, `release-timelines/`, `.openvex/`, `.krew.yaml`, `SECURITY.md`, `SECURITY-INSIGHTS.yaml`, `SECURITY_CONTACTS`, `DEPENDENCY_LIFECYCLE.md`, `ENVIRONMENT_DEPENDENCIES_POLICY.md`, `AGENTS.md`, `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kueue** (`kubernetes-sigs/kueue`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/kueue` | SPDX `Apache-2.0` | release `v0.21.2` | stars `3,302` | pushed `2026-12-27` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships `.krew.yaml` plugin metadata alongside `kubectl` CRD workflows (`config/`, `client-go/`). |
| **TUI** | None | Headless Kubernetes controller and declarative YAML workflow only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `AGENTS.md` contributor guidance and `apis/` Go client schemas. |
| **Web** | None | Documentation hosted at `kueue.sigs.k8s.io` (`site/`). |
| **Mobile** | None | Cluster batch-queueing controller only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,302` stars, `1,011` forks, and `598` open issues on `kubernetes-sigs/kueue` (`main` branch).
* **Verified dual-track releases:** `v0.21.2` (`2026-12-17`), `v0.20.11` (`2026-12-17`), `v0.21.1` (`2026-12-10`), and `v0.20.10` (`2026-12-10`), pushed `2026-12-27`.
* **Supply-chain & lifecycle docs:** Root includes `.openvex/`, `SECURITY.md`, `SECURITY-INSIGHTS.yaml`, `SECURITY_CONTACTS`, `DEPENDENCY_LIFECYCLE.md`, and `ENVIRONMENT_DEPENDENCIES_POLICY.md`.
* **Kubernetes SIG governance:** Maintains `OWNERS`, `OWNERS_ALIASES`, `keps/`, `release-timelines/`, and `RELEASE.md`.

---

## Core Concepts and Technical Mechanisms

* **API-first queueing model (`apis/`):** Defines Kubernetes-native job-queueing resources without replacing the core `kube-scheduler` binary.
* **Controller runtime (`cmd/`, `pkg/`, `internal/`):** Reconciles queued workloads, quota admission decisions, and suspension gates via Go controllers.
* **Typed Go client (`client-go/`):** Exports generated clientsets, informers, and listers for external batch frameworks and operators.
* **KEP-driven design (`keps/`):** Tracks scheduling features, admission semantics, and multi-cluster queueing proposals through public enhancement documents.
* **Dual-branch patch cadence (`v0.21.x` & `v0.20.x`):** Publishes synchronized maintenance releases (`v0.21.2`, `v0.20.11`) with tracked `release-timelines/`.
* **Helm and Kustomize packaging (`charts/`, `config/`):** Ships standard manifests and charts for cluster-admin deployment across namespaces.
* **OpenVEX advisories (`.openvex/`):** Publishes machine-readable vulnerability exploitability statements alongside `SECURITY-INSIGHTS.yaml`.
* **Dependency lifecycle policy (`DEPENDENCY_LIFECYCLE.md`, `ENVIRONMENT_DEPENDENCIES_POLICY.md`):** Documents supported Kubernetes versions and upstream dependency upgrade rules.
* **Krew plugin distribution (`.krew.yaml`):** Exposes operator CLI workflows through the standard `kubectl` plugin ecosystem.
* **Vendored reproducible builds (`vendor/`, `test/`):** Pins Go dependencies in-tree and runs automated integration and conformance suites.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer workspaces free of cluster batch controllers, and targets **`Apache-2.0`** `Kueue` strictly as an optional remote Kubernetes **`Interop`** queue (`ADR-0008`).

```mermaid
flowchart LR
    Job["Batch / AI Job Manifest"] --> Kueue["Kueue Controller (v0.21.2)"]
    Quota["apis/ & config/ (Queue Policy)"] --> Kueue
    Kueue --> K8s["kube-scheduler & Cluster Nodes"]
    K8s --> Autoscaler["Karpenter / Node Provisioner"]
    Sharbh["Sharbh / srx-verify (Remote Cluster Interop)"] --> Kueue
```

---

## Release Notes and Feature Evolution

* **`v0.21.2` & `v0.20.11` (`2026-12-17`, pushed `2026-12-27`, `3,302` stars, `Apache-2.0`):** Synchronized patch releases following `v0.21.1` and `v0.20.10` (`2026-12-10`).
* **Strong SIG adoption (`1,011` forks, `598` open issues):** Active community development with `keps/`, `release-timelines/`, and `OWNERS` governance.
* **Pre-1.0 minor velocity:** `v0.20.x` and `v0.21.x` iterate rapidly on AI and batch queueing semantics; pin minor versions explicitly.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/` Helm values, `config/` Kustomize overlays, `.krew.yaml`, and declarative YAML resources defined under `apis/`.
* **Security scope:** Restrict queue-administration RBAC to platform operators, separate tenant namespaces cleanly, verify `.openvex/` statements on upgrades, and keep cluster credentials outside local workspace files.
* **Keybindings:** None; headless Kubernetes controller and `kubectl` workflow.

---

## Developer Workflow Analysis

1. **Inspect supported versions:** Check `release-timelines/` and `ENVIRONMENT_DEPENDENCIES_POLICY.md` before upgrading a cluster.
2. **Author queue policy:** Commit `config/` overlays or `charts/` values under Git review before applying changes.
3. **Submit batch workloads:** Dispatch remote training or CI jobs into managed queues rather than bypassing admission gates.
4. **Verify remote receipts:** Record admitted job status and image digests inside `srx-verify` after remote completion.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,302` stars, `1,011` forks, and `598` open issues on `kubernetes-sigs/kueue` (`Apache-2.0`).
* **Admission throughput & queue latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `.openvex/`, `SECURITY.md`, `SECURITY-INSIGHTS.yaml`, and NVD for current CVEs (no CVEs invented).
* **Open issue volume (`598` open issues):** High issue backlog reflects rapid multi-framework batch adoption and ongoing API edge cases.
* **Multi-tenant fairness risk:** Misconfigured queue or RBAC policies let one tenant starve or preempt shared GPU capacity.
* **Pre-1.0 upgrade churn:** Rapid `v0.20.x` to `v0.21.x` evolution requires checking `release-timelines/` and CRD migration steps carefully.

---

## Architectural Trade-offs and Limitations

* **Drop-in queueing vs. custom scheduler:** Preserves upstream `kube-scheduler` compatibility, whereas `Volcano` adds a full scheduling daemon and plugin suite.
* **Kubernetes-only scope vs. local ADE runtime:** Solves multi-node GPU and batch queueing in clusters, not local laptop edit-test loops.
* **External `Interop` vs. embedded daemon:** Sharbh keeps cluster schedulers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official `kubernetes-sigs` **`Apache-2.0`** project (`3,302` stars, `1,011` forks). | Pre-1.0 minor churn (`v0.20.x`/`v0.21.x`) and `598` open issues. |
| Strong supply-chain hygiene (`.openvex/`, `SECURITY-INSIGHTS.yaml`). | Requires Kubernetes cluster ops and RBAC discipline. |

| Opportunities | Threats |
| :--- | :--- |
| Complements `Karpenter` and `Ray` for elastic AI clusters. | Competes with `Volcano` and cloud-managed AI schedulers. |
| `.krew.yaml` lowers CLI inspection friction for operators. | Custom scheduler extensions add overlap across CNCF. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kueue` as an optional remote batch-queue **`Interop`** target while Sharbh handles local ADE execution (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Kueue (`v0.21.2`) | Volcano (`v1.16.1`) | Ray (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | Permissive OSS | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (K8s controller) | Go (K8s scheduler) | Python / C++ runtime | Pure Rust (`srx-verify`) |
| Primary focus | K8s job queueing | Batch/AI scheduling | Distributed compute | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay for Kubernetes compute nodes, GPU capacity, and platform engineering time.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants fair quota sharing and predictable batch admission across shared Kubernetes GPU clusters without replacing `kube-scheduler`.
* **SRE / operator:** Wants synchronized patch branches (`v0.21.2`, `v0.20.11`), `.openvex/` advisories, and clear `DEPENDENCY_LIFECYCLE.md` rules.
* **Developer:** Wants submitted training or batch jobs to queue safely until capacity opens instead of thrashing cluster nodes.
* **Switching costs and lock-in:** Low-to-moderate — declarative `apis/` manifests stay Kubernetes-native, though queue hierarchies take tuning.

---

## STRIDE Threat Model

| Category | Risk in Kueue (`v0.21.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthorized client submits to protected queue | Enforce cluster RBAC and short-lived OIDC tokens |
| **Tampering** | Modified queue policy alters tenant quotas | Manage `charts/` and `config/` via signed Git PRs |
| **Repudiation** | Unclear who admitted or evicted a batch job | Archive cluster audit logs externally |
| **Information Disclosure** | Job spec exposes secrets or internal URIs | Keep credentials in external secret stores |
| **Denial of Service** | Flood of queued jobs stalls shared capacity | Apply namespace quotas and admission rate limits |
| **Elevation of Privilege** | Over-broad controller RBAC in cluster | Run least-privilege service accounts per `SECURITY.md` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Pre-1.0 CRD upgrade mismatch | High | Medium | Queue stall across namespaces | Rollout readiness alert | Roll back using `release-timelines/` notes |
| Starved tenant queue | Medium | Medium | Delayed AI/batch jobs | Queue wait-time alert | Rebalance shared quota policy in Git |
| Controller crash loop | High | Low | New jobs stay pending | Pod restart alert | Restore prior `v0.21.x`/`v0.20.x` image |
| Misconfigured RBAC bypass | High | Low | Uncontrolled node spend | Audit-log policy check | Revoke direct job-create grants on target NS |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform teams running shared Kubernetes AI training, HPC, and batch CI workloads. |
| **Positioning & Messaging** | Markets Kubernetes-native job queueing (`kueue.sigs.k8s.io`) under `kubernetes-sigs`. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/kueue` (`3,302` stars), `charts/`, `config/`, and `.krew.yaml`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); cloud providers bundle it into managed K8s AI stacks. |
| **Sales Motion & Adoption Loop** | Low friction because teams keep upstream `kube-scheduler` intact. |
| **Ecosystem, Partnerships & Moats** | Official SIG governance, `1,011` forks, `keps/`, `.openvex/`, and `SECURITY-INSIGHTS.yaml`. |
| **Retention, Expansion & Risks** | Rapid pre-1.0 iteration and overlap with `Volcano` require careful version pinning. |

### Sharbh Counter-GTM Playbook

* **Zero local cluster bloat:** Keep developer laptops free of heavy batch-queue daemons.
* **Clean remote `Interop`:** Dispatch batch manifests remotely through `srx-verify` (`ADR-0008`).
* **Upgrade-safe tracking:** Verify `release-timelines/` and `.openvex/` during dependency audits.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kueue Effective Today

* Provides official `kubernetes-sigs` **`Apache-2.0`** job queueing (`3,302` stars, `1,011` forks) with synchronized patches (`v0.21.2`, `v0.20.11`) and strong supply-chain artifacts (`.openvex/`, `SECURITY-INSIGHTS.yaml`).

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Targets `Kueue` strictly on remote Kubernetes clusters without bundling Go controllers into `srxd` (`ADR-0008`).
* **Receipt-backed submission:** Logs remote job status and manifest digests inside `srx-verify`.
* **Complementary layering:** Pairs beside `Volcano`, `Karpenter`, and `Ray` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring local Kubernetes control planes for everyday agent or build tasks.
* Accepting unpinned pre-1.0 CRD upgrades without rollback verification.
* Allowing tenant workloads to bypass admission quota policies silently.

---

## Primary Sources

* [kubernetes-sigs/kueue Repository (Apache-2.0)](https://github.com/kubernetes-sigs/kueue)
* [Kueue Official Documentation](https://kueue.sigs.k8s.io)
* [Kueue `v0.21.2` Release Notes](https://github.com/kubernetes-sigs/kueue/releases/tag/v0.21.2)
* [Kueue `LICENSE` (Apache-2.0)](https://github.com/kubernetes-sigs/kueue/blob/main/LICENSE)
* [Kueue `SECURITY.md`](https://github.com/kubernetes-sigs/kueue/blob/main/SECURITY.md)

---

## Cross-References

* [Volcano Dossier](../volcano/README.md)
* [Karpenter Dossier](../karpenter/README.md)
* [Ray Dossier](../ray/README.md)
* [KEDA Dossier](../keda/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
