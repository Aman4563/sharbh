# KubeRay

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kuberay-project/kuberay](https://github.com/kuberay-project/kuberay) *(`kuberay-project.github.io/kuberay/`, alias `ray-project/kuberay`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes operator, API server, and CLI plugin for Ray (`ray-operator/`, `apiserver/`, `apiserversdk/`, `clients/`, `dashboard/`, `historyserver/`, `helm-chart/`, `install/`, `kubectl-plugin/`, `podpool/`, `proto/`, `benchmark/`, `config/`, `docs/`, `scripts/`, `third_party/`, `GOVERNANCE.md`, `SECURITY.md`, `.krew.yaml`, `.agents/`, `.claude/`, `.gemini/`, `kuberay.code-workspace`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **KubeRay** (`kuberay-project/kuberay`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kuberay-project/kuberay` | SPDX `Apache-2.0` | release `v1.8.0` | stars `2,807` | pushed `2026-12-26` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `kubectl-plugin/` distributed via `.krew.yaml` alongside `helm-chart/` and `apiserver/` workflows. |
| **TUI** | None | Headless Kubernetes operator, CLI plugin, and web dashboards only. |
| **Desktop GUI** | None | No bundled desktop app. |
| **IDE** | Partial | Ships `.agents/`, `.claude/`, `.gemini/`, and `kuberay.code-workspace`. |
| **Web** | Partial | Ships `dashboard/` and `historyserver/` UIs; docs live at `kuberay-project.github.io/kuberay/`. |
| **Mobile** | None | Cluster Ray-orchestration operator only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,807` stars, `949` forks, and `547` open issues on `kuberay-project/kuberay` (`master` branch).
* **Verified dual-track releases:** `v1.8.0` (`2026-11-26`), `v1.7.3` (`2026-11-23`), `v1.7.2` (`2026-11-06`), and pre-release `v1.8.0-rc.0` (`2026-11-05`), pushed `2026-12-26`.
* **Neutral org transfer:** Former `ray-project/kuberay` redirects cleanly to `kuberay-project/kuberay`.
* **Rich modular stack:** Root contains `ray-operator/`, `apiserver/`, `apiserversdk/`, `clients/`, `dashboard/`, `historyserver/`, `helm-chart/`, `podpool/`, and `proto/`.

---

## Core Concepts and Technical Mechanisms

* **Core Kubernetes operator (`ray-operator/`):** Reconciles Ray clusters, batch jobs, and model-serving services natively inside Kubernetes.
* **Typed API server & SDK (`apiserver/`, `apiserversdk/`, `clients/`, `proto/`):** Exposes protobuf/gRPC and HTTP management APIs plus generated client libraries.
* **Observability surfaces (`dashboard/`, `historyserver/`):** Provides live cluster inspection alongside post-run history retention for finished jobs.
* **Pre-warmed scheduling (`podpool/`):** Houses pod-pooling primitives aimed at trimming startup latency for bursty AI workloads.
* **Operator CLI (`kubectl-plugin/`, `.krew.yaml`):** Simplifies log retrieval, cluster inspection, and job management from standard `kubectl`.
* **Packaging & configs (`helm-chart/`, `install/`, `config/`):** Ships Helm charts, CRDs, and Kustomize bases for multi-namespace cluster installs.
* **In-tree benchmarks (`benchmark/`):** Tracks reproducible operator scaling and scheduling test suites inside the monorepo.
* **Dual-branch maintenance (`v1.8.0` & `v1.7.3`):** Releases synchronized security and stability patches across concurrent minor lines (`2026-11-23` / `2026-11-26`).
* **Neutral governance & security (`GOVERNANCE.md`, `SECURITY.md`):** Documents open project stewardship and vulnerability disclosure paths transparently.
* **AI contributor configs (`.agents/`, `.claude/`, `.gemini/`, `kuberay.code-workspace`):** Standardizes contributor rules across multiple coding agents.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of Kubernetes AI-cluster operators, and treats **`Apache-2.0`** `KubeRay` strictly as an optional remote GPU/Ray **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Job["Ray Job / Service CRD"] --> KR["KubeRay Operator (v1.8.0)"]
    Queue["Kueue / Volcano (Admission Peers)"] --> KR
    KR --> Pods["Ray Head & GPU Worker Pods"]
    Pods --> Serve["KServe / Inference Endpoints"]
    Sharbh["Sharbh / srx-verify (Remote Ray Interop)"] --> KR
```

---

## Release Notes and Feature Evolution

* **`v1.8.0` & `v1.7.3` (`2026-11-26` / `2026-11-23`, pushed `2026-12-26`, `2,807` stars, `Apache-2.0`):** Active dual-track releases following `v1.7.2` (`2026-11-06`) and `v1.8.0-rc.0` (`2026-11-05`).
* **High issue activity (`547` open issues, `949` forks):** Rapid AI-infrastructure adoption brings steady feature and integration backlog.
* **Project-level org move:** Transferred from `ray-project/kuberay` to dedicated `kuberay-project/kuberay`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `helm-chart/` values, `config/` CRDs, `install/` manifests, `.krew.yaml`, and `proto/` API specs.
* **Security scope:** Never expose `dashboard/`, `historyserver/`, or `apiserver/` endpoints without SSO/TLS authentication, isolate tenant Ray clusters in separate namespaces with network policies, pair with `Kueue` or `Volcano` admission quotas, and pin `v1.8.0`/`v1.7.3` versions explicitly.
* **Keybindings:** None; headless Kubernetes operator, `.krew.yaml` CLI plugin, and web UIs.

---

## Developer Workflow Analysis

1. **Align operator and Ray tags:** Match `v1.8.0` or `v1.7.3` `helm-chart/` versions with the target Ray worker container images.
2. **Gate GPU demand:** Place `KubeRay` jobs behind `Kueue` or `Volcano` queues so parallel runs cannot starve shared GPUs.
3. **Lock down dashboards:** Route `dashboard/` and `historyserver/` strictly behind internal authenticated proxies.
4. **Archive job receipts:** Log remote job IDs, Ray versions, and artifact digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,807` stars, `949` forks, and `547` open issues on `kuberay-project/kuberay` (`Apache-2.0`).
* **Pod-startup latency (`podpool/`) & operator scale:** `Unmeasured` inside the Sharbh benchmark harness (`benchmark/` exists upstream).
* **Operator + `apiserver/` idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **Exposed Ray dashboard/API risk:** Unauthenticated `dashboard/`, `historyserver/`, or `apiserver/` endpoints turn remote compute clusters into arbitrary code-execution targets.
* **Large open backlog (`547` open issues):** Heavy AI-platform integration surface leads to ongoing edge cases across serving, autoscaling, and multi-tenancy.
* **Multi-component footprint:** Running `ray-operator/`, `apiserver/`, `dashboard/`, and `historyserver/` expands operational surface beyond minimal job controllers.

---

## Architectural Trade-offs and Limitations

* **Ray-on-K8s operator vs. model serving:** Manages full Ray clusters and distributed training jobs, whereas `KServe` specializes in model-serving inference routing.
* **Kubernetes-native vs. local desktop:** Excels on multi-node remote GPU clusters, not laptop-scale agent or edit-test loops.
* **External `Interop` vs. embedded operator:** Sharbh keeps remote AI operators strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Dedicated **`Apache-2.0`** operator (`2,807` stars, `949` forks). | Large `547`-issue backlog and wide multi-service surface. |
| Dual releases (`v1.8.0`/`v1.7.3`), `podpool/`, and `.krew.yaml`. | Unauthenticated Ray dashboards create severe RCE risk. |

| Opportunities | Threats |
| :--- | :--- |
| Complements `Kueue`, `Volcano`, and `KServe` in AI clusters. | Cloud-managed Ray platforms reduce self-hosted demand. |
| Neutral `kuberay-project` org boosts multi-vendor trust. | Competing K8s AI operators fragment contributor focus. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `KubeRay` as an optional remote AI-cluster **`Interop`** operator beside `Ray`, `Kueue`, `Volcano`, and `KServe` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | KubeRay (`v1.8.0`) | Ray (`Interop`) | KServe (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | Permissive OSS | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (K8s operator) | Python / C++ runtime | Go / Python | Pure Rust (`srx-verify`) |
| Primary focus | Ray on Kubernetes | Distributed compute | Model serving | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund GPU cluster capacity, operator/API hosting, and Ray dashboard security controls.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants declarative Kubernetes orchestration for Ray jobs, clusters, and services with `helm-chart/` and `apiserver/`.
* **SRE / operator:** Wants dual-track patches (`v1.8.0`, `v1.7.3`), `historyserver/` debugging, and `.krew.yaml` CLI visibility.
* **Developer:** Wants remote GPU Ray jobs launched cleanly through Git-reviewed CRDs instead of SSH-ing onto shared boxes.
* **Switching costs and lock-in:** Moderate — Ray job code stays portable Python, though Kubernetes CRDs and `podpool/` configs tie orchestration to KubeRay.

---

## STRIDE Threat Model

| Category | Risk in KubeRay (`v1.8.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue client submits job via open `apiserver/` | Require SSO/OIDC and strict internal ingress |
| **Tampering** | Modified CRD swaps untrusted worker image | Pin image digests and review specs in Git |
| **Repudiation** | Missing record of deleted Ray job/cluster | Archive `historyserver/` and K8s audits externally |
| **Information Disclosure** | Exposed `dashboard/` leaks env/keys | Restrict dashboards to private VPN/auth proxy |
| **Denial of Service** | Unbounded worker autoscaling exhausts GPUs | Enforce `Kueue`/`Volcano` quotas and max caps |
| **Elevation of Privilege** | Open Ray dashboard enables arbitrary exec | Default-deny external ingress with network policies |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Exposed Ray dashboard/API | High | Medium | Remote code execution | Ingress policy scan | Block public route and rotate cluster creds |
| GPU queue starvation | Medium | Medium | Delayed training runs | `Kueue`/pod pending alert | Enforce quota caps and rebalance pools |
| Ray vs. operator version skew | Medium | Medium | Failed worker joins | Readiness probe alert | Align `v1.8.0`/`v1.7.3` chart and Ray images |
| `historyserver/` storage bloat | Low | Medium | High disk usage | Disk pressure alert | Set retention policy and prune old logs |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML platform and Kubernetes infrastructure teams scaling distributed Ray workloads. |
| **Positioning & Messaging** | Markets the Kubernetes operator for Ray (`kuberay-project.github.io/kuberay/`). |
| **Distribution & Acquisition Channels** | Distributed via `kuberay-project/kuberay` (`2,807` stars), `helm-chart/`, and `.krew.yaml`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Anyscale and cloud vendors sell managed Ray tiers. |
| **Sales Motion & Adoption Loop** | Adopted naturally once Python/Ray teams move onto shared enterprise Kubernetes. |
| **Ecosystem, Partnerships & Moats** | Neutral `kuberay-project` org, `949` forks, `GOVERNANCE.md`, and `Kueue` integration. |
| **Retention, Expansion & Risks** | Heavy `547`-issue backlog and managed Ray services shape build-vs-buy decisions. |

### Sharbh Counter-GTM Playbook

* **Zero local GPU-operator bloat:** Keep everyday developer laptops free of Kubernetes Ray controllers.
* **Clean remote `Interop`:** Record remote job IDs and image digests inside `srx-verify` (`ADR-0008`).
* **Auth-by-default warning:** Flag unauthenticated `dashboard/` and `apiserver/` exposure explicitly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes KubeRay Effective Today

* Leads **`Apache-2.0`** Ray-on-Kubernetes orchestration (`2,807` stars, `949` forks) with dual releases (`v1.8.0`, `v1.7.3`), `podpool/`, `historyserver/`, and `.krew.yaml`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves Ray operators and API servers strictly out-of-process (`ADR-0008`).
* **Receipt tracking:** Archives remote cluster tags, job IDs, and ingress audits inside `srx-verify`.
* **Complementary layering:** Pairs beside `Ray`, `Kueue`, `Volcano`, and `KServe` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing unauthenticated Ray dashboards or job-submission APIs outside private auth boundaries.
* Running multi-service GPU-cluster operators on developer workstations.
* Launching unquoted distributed Ray jobs without admission caps.

---

## Primary Sources

* [kuberay-project/kuberay Repository (Apache-2.0)](https://github.com/kuberay-project/kuberay)
* [KubeRay Official Documentation](https://kuberay-project.github.io/kuberay/)
* [KubeRay `v1.8.0` Release Notes](https://github.com/kuberay-project/kuberay/releases/tag/v1.8.0)
* [KubeRay `LICENSE` (Apache-2.0)](https://github.com/kuberay-project/kuberay/blob/master/LICENSE)
* [KubeRay `SECURITY.md`](https://github.com/kuberay-project/kuberay/blob/master/SECURITY.md)

---

## Cross-References

* [Ray Dossier](../ray/README.md)
* [Kueue Dossier](../kueue/README.md)
* [Volcano Dossier](../volcano/README.md)
* [KServe Dossier](../kserve/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
