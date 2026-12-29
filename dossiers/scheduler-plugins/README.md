# Kubernetes Scheduler Plugins

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/scheduler-plugins](https://github.com/kubernetes-sigs/scheduler-plugins)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `k8s.io/api v0.37.4`, `k8s.io/client-go v0.37.4`, `sigs.k8s.io/controller-runtime v0.25.3`) out-of-tree Kubernetes Scheduling Framework plugins (`apis/`, `cmd/`, `config/`, `pkg/`, `SECURITY_CONTACTS`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kubernetes Scheduler Plugins** (`kubernetes-sigs/scheduler-plugins`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/scheduler-plugins` | SPDX `Apache-2.0` | release `v0.36.8` | stars `1334` | pushed `2026-12-24` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Custom scheduler & controller binaries (`cmd/`) configured via KubeSchedulerConfiguration and Helm charts. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | No web UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,334` stars, `625` forks, `10` open issues, and `15` open PRs on `kubernetes-sigs/scheduler-plugins` (`master` branch, HEAD `5753fba64f` committed `2026-12-21`, pushed `2026-12-24`).
* **Verified releases:** Latest **`v0.36.8`** (`2026-12-18`), after `v0.35.7` (`2026-09-08`), `v0.34.7` (`2026-04-20`), and `v0.33.5` (`2025-10-27`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; ships `SECURITY_CONTACTS`, with **no root `SECURITY.md`**.
* **Multi-version release discipline:** Publishes distinct plugin releases aligned tightly with Kubernetes minor versions (`v0.33`–`v0.36`).

---

## Core Concepts and Technical Mechanisms

* **Out-of-tree Scheduling Framework plugins (`pkg/`):** Extends `kube-scheduler` with coscheduling, capacity scheduling, load-aware, and NodeResourceTopology (`nrt`) plugins without forking Kubernetes core.
* **Custom scheduling APIs (`apis/`):** Defines Kubernetes CRDs backing plugin policies such as `PodGroup` and topology constraints.
* **Scheduler & controller entrypoints (`cmd/`):** Packages the extended scheduler binary alongside companion reconciliation controllers.
* **Deployment manifests & Helm configs (`config/`):** Supplies installable manifests, RBAC, and Helm chart defaults (`#1009`, `#1010`).
* **Kubernetes API alignment (`k8s.io/api v0.37.4`, `k8s.io/client-go v0.37.4`):** Tracks fresh Kubernetes client and API libraries on `master` alongside `go 1.26.0`.
* **Controller runtime foundation (`sigs.k8s.io/controller-runtime v0.25.3`):** Reconciles scheduling CRDs using standard `controller-runtime v0.25.3` loops.
* **Kubernetes `v1.36` release alignment (`v0.36.8`, `#1011`):** Upgraded `v0.36.8` dependencies to Kubernetes `v1.36` so scheduler extensions match target control planes.
* **Stale chart default fix (`#1010`, `#1009`):** Fixed stale controller image defaults in the chart config table (`#1010`) and updated the Helm chart index (`#1009`).
* **NodeResourceTopology init-container preemption (`nrt`, `v0.36.8`):** Updated `nrt` preemption logic to account accurately for init-container resource requests.
* **SIG governance (`SECURITY_CONTACTS`):** Maintains official `kubernetes-sigs` ownership with `10` open issues and `625` forks.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `scheduler-plugins` strictly as an optional external Kubernetes scheduling **`Interop`** extension (`ADR-0008`).

```mermaid
flowchart LR
    Pod["Pod / PodGroup CR (apis/)"] --> Sched["scheduler-plugins (v0.36.8)"]
    Sched --> NRT["nrt Preemption (Init Containers)"]
    Sched --> K8s["kube-scheduler Framework (k8s v1.36)"]
    Sharbh["Sharbh / srx-verify (Scheduling Interop)"] --> Sched
```

---

## Release Notes and Feature Evolution

* **`v0.36.8` (`2026-12-18`, `master` `5753fba64f`, pushed `2026-12-24`, `1,334` stars, `Apache-2.0`):** Upgraded Kubernetes deps to `v1.36` (`#1011`), fixed stale controller image default in chart config table (`#1010`), updated Helm chart index to include `0.35.7` (`#1009`), and updated `nrt` preemption for init containers.
* **`v0.35.7` (`2026-09-08`) & `v0.34.7` (`2026-04-20`):** Maintained minor-matched plugin releases for Kubernetes `1.35` and `1.34`.
* **`v0.33.5` (`2025-10-27`):** Prior minor release supporting Kubernetes `1.33`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `KubeSchedulerConfiguration` profiles, CRD YAML (`apis/`), and Helm chart configs (`config/`, updated in `#1009`/`#1010`).
* **Version matching rule:** Match the `scheduler-plugins` minor (`v0.36.x`) to the target Kubernetes minor (`v1.36.x`).
* **Trust scope:** Custom schedulers bind Pods to Nodes cluster-wide; pin chart/image digests (`#1010` highlights stale-default risk) and scope RBAC tightly.
* **Keybindings:** None; Kubernetes control-plane component.

---

## Developer Workflow Analysis

1. **Match K8s minor:** Select `v0.36.8` for Kubernetes `v1.36` clusters (or aligned `v0.35.7` / `v0.34.7` branch).
2. **Audit chart defaults:** Verify controller and scheduler image tags explicitly instead of trusting defaults (remediating `#1010` class errors).
3. **Enable needed plugins:** Turn on strictly required framework plugins (such as `nrt` or coscheduling) in `KubeSchedulerConfiguration`.
4. **Record receipts:** Archive active plugin profiles and `v0.36.8+` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,334` stars, `625` forks, `10` open issues, and `15` open PRs on `kubernetes-sigs/scheduler-plugins` (`Apache-2.0`).
* **Scheduling throughput (pods/sec):** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go scheduler and controller pods).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `kubernetes-sigs/scheduler-plugins`.
* **Stale chart default lesson (`#1010`):** Outdated controller image defaults inside Helm docs/configs can silently deploy mismatched versions unless explicitly pinned.
* **Missing root `SECURITY.md`:** Provides `SECURITY_CONTACTS` under `kubernetes-sigs` without a root `SECURITY.md`.
* **Minor-skew sensitivity:** Running `scheduler-plugins` mismatched to cluster `kube-apiserver` minors causes scheduling failures or API incompatibilities.

---

## Architectural Trade-offs and Limitations

* **Out-of-tree plugin flexibility vs. upgrade coupling:** Avoids forking `kube-scheduler` yet requires upgrading plugins alongside every Kubernetes minor.
* **High scheduling blast radius:** A buggy custom plugin or `nrt` preemption defect can stall cluster-wide pod placement.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `1,334` stars, `SECURITY_CONTACTS`. | Tight Kubernetes minor version coupling. |
| Active `v0.36.8` + `nrt` init-container fix. | No root `SECURITY.md`; stale default risk (`#1010`). |

| Opportunities | Threats |
| :--- | :--- |
| Batch/AI gang scheduling & topology. | Misconfigured plugins stalling all pods. |
| Clean `controller-runtime v0.25.3` stack. | Chart skew between controller & scheduler. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `scheduler-plugins` strictly as an optional external Kubernetes scheduling **`Interop`** target matched to cluster minor versions (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Scheduler Plugins (`v0.36.8`) | llm-d (`v1.1.0`) | Security Profiles Operator (`v1.1.3`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.0`) | Python + Go | Go + C/eBPF (`go 1.27.0`) | Pure Rust |
| Primary role | Custom K8s scheduler plugins | Distributed LLM inference | Seccomp/SELinux/AppArmor | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; low infrastructure cost offset by disciplined minor-version upgrades during every Kubernetes cluster upgrade.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Adds gang scheduling and topology-aware placement (`nrt`) to Kubernetes clusters without forking core `kube-scheduler`.
* **SRE / operator:** Matches `scheduler-plugins` minor releases (`v0.36.8` for K8s `v1.36`) and pins chart image tags explicitly (`#1010`).
* **Developer:** Submits batch/AI jobs referencing `apis/` CRDs and accurate init-container resource specs.
* **Switching costs and lock-in:** Moderate — standard `kube-scheduler` profiles ease rollback, yet custom `apis/` CRDs create migration friction; churn triggers include Kubernetes upgrade drag or replacing plugins with native scheduler enhancements.

---

## STRIDE Threat Model

| Category | Risk in Scheduler Plugins (`v0.36.8`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue secondary scheduler binds Pods | Restrict binding RBAC to authorized SA |
| **Tampering** | Stale or unpinned chart image (`#1010`) | Pin SHA256 digests explicitly in GitOps |
| **Repudiation** | Unrecorded preemption decisions | Retain scheduler events & digests in `srx-verify` |
| **Information Disclosure** | Topology CRDs expose node hardware map | Limit `nrt` read RBAC to scheduling actors |
| **Denial of Service** | Preemption bug starves cluster workloads | Run canary profile before default scheduler swap |
| **Elevation of Privilege** | Over-scoped controller ClusterRole | Minimize `config/` RBAC verbs per enabled plugin |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| K8s minor mismatch on upgrade | High | Medium | Pods stuck `Pending` | Pre-upgrade version gate | Upgrade plugins to matching minor |
| Stale default controller image | Medium | Medium | Skewed scheduler/controller behavior | Chart diff check (`#1010`) | Pin matching image tags explicitly |
| Init-container preemption miscalc | Medium | Low | Evicted or blocked topology pods | Pod preemption alert | Upgrade `v0.36.8+` (`nrt` fix) |
| Missing root `SECURITY.md` | Low | Low | Slower disclosure routing | Repo hygiene check | Use `SECURITY_CONTACTS` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform teams running batch, HPC, or topology-sensitive AI workloads. |
| **Positioning & Messaging** | Official `kubernetes-sigs` out-of-tree plugins for the Kubernetes Scheduling Framework. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/scheduler-plugins` (`1,334` stars), GitHub Releases, and Helm. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-governed SIG Scheduling subproject. |
| **Sales Motion & Adoption Loop** | Adopted incrementally as a secondary scheduler profile alongside default `kube-scheduler`. |
| **Ecosystem, Partnerships & Moats** | Official SIG ownership, `625` forks, and tight alignment to Kubernetes `v1.33`–`v1.36`. |
| **Retention, Expansion & Risks** | Requires lockstep upgrades with Kubernetes minor versions. |

### Sharbh Counter-GTM Playbook

* **Zero scheduler runtime coupling:** Keep Kubernetes scheduling plugins outside Sharbh's pure-Rust workspace.
* **Digest-pinned upgrades:** Explicitly pin controller/scheduler tags and match cluster minors inside `srx-verify` (`ADR-0008`).
* **Peer alignment:** Complements `llm-d` and `descheduler`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kubernetes Scheduler Plugins Effective Today

* Active **`Apache-2.0`** SIG Scheduling suite (`1,334` stars, `625` forks, `10` open issues, `v0.36.8`) aligned with Kubernetes `v1.36` (`#1011`), `k8s.io v0.37.4` on `master`, `controller-runtime v0.25.3`, chart fixes (`#1009`, `#1010`), `nrt` init-container preemption fixes, `SECURITY_CONTACTS`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External scheduling `Interop`:** Keeps custom Go scheduler binaries strictly out-of-process (`ADR-0008`).
* **Version-parity tracking:** Checks cluster minor alignment and explicit image pinning in `srx-verify`.
* **Peer alignment:** Sits beside `descheduler` and `llm-d`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on stale Helm chart defaults instead of pinned digests (`#1010`).
* Upgrading cluster control planes without matching scheduler-plugin minors.
* Embedding Kubernetes scheduling loops inside a lightweight local-first ADE.

---

## Primary Sources

* [kubernetes-sigs/scheduler-plugins Repository (Apache-2.0)](https://github.com/kubernetes-sigs/scheduler-plugins)
* [Scheduler Plugins `v0.36.8` Release Notes](https://github.com/kubernetes-sigs/scheduler-plugins/releases/tag/v0.36.8)
* [Scheduler Plugins Security Contacts](https://github.com/kubernetes-sigs/scheduler-plugins/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [llm-d Dossier](../llm-d/README.md)
* [Descheduler Dossier](../descheduler/README.md)
* [Knative Eventing Dossier](../knative-eventing/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
