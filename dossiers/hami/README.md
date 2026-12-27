# HAMi

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [Project-HAMi/HAMi](https://github.com/Project-HAMi/HAMi) *(`project-hami.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE.txt` verified)
* **Language / Stack:** **Go / C / CUDA** heterogeneous GPU-sharing middleware for Kubernetes (`cmd/`, `pkg/`, `lib/`, `libvgpu/`, `charts/`, `benchmarks/`, `docker/`, `examples/`, `hack/`, `imgs/`, `skill/`, `test/`, `go.mod`, `go.sum`, `Makefile`, `Makefile.defs`, `version.mk`, `AGENTS.md`, `AUTHORS.md`, `CHANGELOG.md`, `CLAUDE.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `DEPENDENCY.md`, `MAINTAINERS.md`, `NOTICE.txt`, `OWNERS`, `SECURITY-INSIGHTS.yml`, `SECURITY.md`, `VERSION`, `.golangci.yaml`, `.trivyignore`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **HAMi** (`Project-HAMi/HAMi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Project-HAMi/HAMi` | SPDX `Apache-2.0` | release `v2.11.1` | stars `5,629` | pushed `2026-12-27` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Deployed via Helm `charts/`, scheduler extender (`cmd/`), and GPU device-plugin pods (`kubectl`). |
| **TUI** | None | Headless Kubernetes vGPU scheduler/middleware and YAML specs only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `AGENTS.md`, `CLAUDE.md`, and `skill/` contributor guidance in root. |
| **Web** | None | Documentation hosted at `project-hami.io`. |
| **Mobile** | None | Cluster heterogeneous GPU-sharing infrastructure only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `5,629` stars, `967` forks, and `39` open issues on `Project-HAMi/HAMi` (`master` branch).
* **Verified releases:** `v2.11.1` (`2026-12-01`), `v2.11.0` (`2026-11-04`), `v2.10.0` (`2026-08-21`), `v2.9.0` (`2026-05-19`), and `v2.8.3` (`2026-05-19`), pushed `2026-12-27`.
* **Security & attribution hygiene:** Root ships `SECURITY.md`, `SECURITY-INSIGHTS.yml`, `DEPENDENCY.md`, `NOTICE.txt`, and `.trivyignore`.
* **Native GPU library tree:** Pairs Go scheduling control plane (`cmd/`, `pkg/`) with native `lib/` and `libvgpu/` virtualization libraries.

---

## Core Concepts and Technical Mechanisms

* **Heterogeneous vGPU sharing (`cmd/`, `pkg/`):** Slices GPU compute and memory across multiple Kubernetes pods through scheduler extension and device plugins.
* **Native virtualization library (`lib/`, `libvgpu/`):** Intercepts GPU allocation boundaries inside containerized workloads to enforce per-pod memory and core quotas.
* **Helm deployment (`charts/`, `examples/`):** Ships installable charts and workload manifests for rapid GPU-cluster onboarding.
* **In-tree benchmarks (`benchmarks/`):** Tracks scheduling and sharing measurements directly alongside runtime code.
* **Ultra-clean backlog (`39` open issues, `5,629` stars):** Exceptionally crisp issue hygiene for an active GPU-infrastructure project.
* **Rapid 2026 release cadence (`v2.11.1`, `v2.11.0`, `v2.10.0`):** Ships monthly minor/patch updates through December `2026`.
* **Security insights metadata (`SECURITY.md`, `SECURITY-INSIGHTS.yml`, `DEPENDENCY.md`):** Publishes machine-readable OpenSSF security posture and dependency docs.
* **Multilingual adoption docs (`README.md`, `README_cn.md`, `README_ja.md`):** Reaches global, Chinese, and Japanese AI-cluster operators.
* **Agent-ready repo context (`AGENTS.md`, `CLAUDE.md`, `skill/`):** Documents architecture conventions for human and agent contributors.
* **Attribution and lint checks (`NOTICE.txt`, `LICENSE`, `.golangci.yaml`, `.trivyignore`, `test/`):** Tracks Go static checks, scan suppressions, and third-party notices.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer workstations free of GPU virtualization hooks and Kubernetes device plugins, and classifies **`Apache-2.0`** `HAMi` strictly as an optional remote GPU-cluster **`Interop`** middleware (`ADR-0008`).

```mermaid
flowchart LR
    Pods["AI Training / Inference Pods"] --> Sched["HAMi Scheduler & Plugin (v2.11.1)"]
    Sched --> Lib["libvgpu/ & lib/ Quotas"]
    Lib --> GPUs["Heterogeneous Cluster GPUs"]
    Ray["KubeRay / Koordinator (Peers)"] --> Sched
    Sharbh["Sharbh / srx-verify (GPU Interop)"] --> Sched
```

---

## Release Notes and Feature Evolution

* **`v2.11.1` (`2026-12-01`, pushed `2026-12-27`, `5,629` stars, `Apache-2.0`):** Latest patch after `v2.11.0` (`2026-11-04`), `v2.10.0` (`2026-08-21`), and `v2.9.0` (`2026-05-19`).
* **Strong momentum:** Active same-day `master` push (`2026-12-27`) with `5,629` stars, `967` forks, and only `39` open issues.
* **Broad localization:** Ships English, Chinese, and Japanese documentation alongside OpenSSF `SECURITY-INSIGHTS.yml`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `examples/`, `VERSION`, `version.mk`, `SECURITY-INSIGHTS.yml`, `.trivyignore`, and `go.mod`.
* **Security scope:** Isolate multi-tenant workloads carefully because soft `libvgpu/` sharing shares physical GPU hardware and driver stacks, restrict privileged device-plugin pods to GPU nodes, audit `.trivyignore` suppressions periodically, and keep driver versions aligned with `v2.11.1`.
* **Keybindings:** None; headless Kubernetes scheduler extender, device plugin, and Helm charts.

---

## Developer Workflow Analysis

1. **Validate GPU matrix:** Match host GPU drivers and runtime stack against `v2.11.1` compatibility notes.
2. **Deploy via `charts/`:** Roll out HAMi scheduler extender and device plugins strictly onto labeled GPU node pools.
3. **Request fractional quotas:** Annotate pods using `examples/` templates to share GPU memory and compute safely across staging/inference jobs.
4. **Archive cluster receipts:** Record pinned `v2.11.1` tags, `libvgpu/` build provenance, and tenant-isolation checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,629` stars, `967` forks, and `39` open issues on `Project-HAMi/HAMi` (`Apache-2.0`).
* **vGPU isolation overhead & tail latency:** `Unmeasured` inside the Sharbh benchmark harness (`benchmarks/` exists upstream).
* **Scheduler & device-plugin idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, `SECURITY-INSIGHTS.yml`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Shared physical GPU risk:** Soft vGPU multiplexing inside `libvgpu/` shares GPU driver and hardware fault domains compared to dedicated hardware slices.
* **Privileged node device plugins:** Device-plugin pods hold elevated GPU device permissions and require strict node-pool isolation.
* **Driver/runtime coupling:** Upgrading host GPU drivers or container toolkits can break `libvgpu/` interception if uncoordinated.

---

## Architectural Trade-offs and Limitations

* **Software vGPU sharing vs. hardware MIG:** Increases bin-packing density across heterogeneous accelerators where hardware partitioning is absent, trading off strict hardware fault isolation.
* **Active CNCF-style GPU middleware vs. general QoS scheduler:** Focuses specifically on GPU virtualization (`libvgpu/`), complementing broader colocation schedulers like `Koordinator` and `Kueue`.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cluster GPU virtualization strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Fast **`Apache-2.0`** vGPU stack (`v2.11.1`, `5,629` stars). | Soft `libvgpu/` shares hardware fault domains. |
| Only `39` open issues; `SECURITY-INSIGHTS.yml` & `DEPENDENCY.md`. | Tight coupling to host GPU driver stacks. |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for cost-sensitive multi-model inference pools. | Hardware MIG/SR-IOV reduce need on newest GPUs. |
| Multilingual docs (`en`/`cn`/`ja`) expand global adoption. | `Koordinator` and `Volcano` overlap on AI scheduling. |

* **Strategic takeaway:** Classify **`Apache-2.0`** `HAMi` as an optional remote GPU-cluster **`Interop`** target beside `KubeRay`, `Koordinator`, and `Kubeflow Trainer` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | HAMi (`v2.11.1`) | Koordinator (`v1.9.0`) | KubeRay (`v1.8.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go + C/CUDA (`libvgpu/`) | Go (scheduler/agent) | Go (operator/CLI) | Pure Rust (`srx-verify`) |
| Primary focus | Heterogeneous vGPU | QoS colocation | Ray on K8s | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams lower idle GPU waste while funding driver-matrix testing and isolation governance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML infrastructure engineer:** Wants higher GPU utilization across inference and dev notebooks through fractional vGPU quotas.
* **Platform operator:** Wants monthly `v2.11.x` updates, `39`-issue responsiveness, and `SECURITY-INSIGHTS.yml` transparency.
* **Developer:** Wants smaller fractional GPU slices scheduled automatically via standard Kubernetes resource annotations.
* **Switching costs and lock-in:** Low-to-moderate — pod YAML uses annotated requests, while `libvgpu/` driver tuning and device-plugin configs are HAMi-specific.

---

## STRIDE Threat Model

| Category | Risk in HAMi (`v2.11.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue pod claims reserved GPU slice | Enforce namespace quotas and admission policy |
| **Tampering** | Compromised container bypasses `libvgpu/` | Pin signed images and isolate untrusted tenants |
| **Repudiation** | Shared GPU crash lacks tenant trace | Export per-pod GPU metrics and audit logs |
| **Information Disclosure** | Shared VRAM leaks across tenants | Avoid soft sharing for sensitive multi-tenant data |
| **Denial of Service** | Noisy neighbor saturates GPU SM/VRAM | Prefer dedicated GPUs or hardware MIG for prod |
| **Elevation of Privilege** | Device-plugin pod abused on GPU node | Restrict plugins to dedicated GPU node pools |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| GPU driver mismatch | High | Medium | Node vGPU pods fail | Init/plugin health alert | Pin matched driver and `v2.11.1` chart |
| VRAM noisy-neighbor fault | Medium | Medium | Co-located inference drop | GPU error telemetry | Drain node and isolate heavy model |
| `.trivyignore` blind spot | Medium | Low | Missed image CVE | Periodic scan audit | Review and prune stale suppressions |
| Cross-tenant side channel | High | Low | Sensitive model exposure | Security architecture gate | Dedicated GPUs for regulated tenants |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI platform and GPU-cloud teams maximizing utilization across heterogeneous accelerator fleets. |
| **Positioning & Messaging** | Markets heterogeneous GPU sharing on Kubernetes (`project-hami.io`). |
| **Distribution & Acquisition Channels** | Distributed via `Project-HAMi/HAMi` (`5,629` stars), Helm `charts/`, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); GPU platform vendors sell commercial enterprise distributions. |
| **Sales Motion & Adoption Loop** | Adopted rapidly when GPU idle bills spike across dev, eval, and small-model inference fleets. |
| **Ecosystem, Partnerships & Moats** | `5,629` stars, `967` forks, `39` open issues, and broad heterogeneous accelerator coverage. |
| **Retention, Expansion & Risks** | Hardware partitioning (MIG) handles high-end GPUs natively without `libvgpu/` interception. |

### Sharbh Counter-GTM Playbook

* **Zero local GPU-hook bloat:** Keep developer laptops clean of Kubernetes device plugins and CUDA shims.
* **Clean remote `Interop`:** Track pinned `v2.11.1` tags, driver matrices, and tenant boundaries in `srx-verify` (`ADR-0008`).
* **Tenant honesty:** Reserve soft vGPU sharing for trusted or non-regulated workloads.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes HAMi Effective Today

* Ships an exceptionally active **`Apache-2.0`** heterogeneous vGPU stack (`v2.11.1`, `5,629` stars, `39` open issues) with `libvgpu/`, `charts/`, `SECURITY-INSIGHTS.yml`, and `NOTICE.txt`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps GPU virtualization hooks and device plugins strictly out-of-process (`ADR-0008`).
* **Provenance receipts:** Tracks driver compatibility, `.trivyignore` reviews, and pinned versions inside `srx-verify`.
* **Peer alignment:** Sits beside `Koordinator`, `KubeRay`, and `Kubeflow Trainer` dossiers in Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing untrusted multi-tenant inference onto soft-shared physical GPU memory without disclosure.
* Running unpinned `libvgpu/` hooks against rolling host GPU driver upgrades.
* Coupling local ADE execution to vendor-specific GPU kernel modules.

---

## Primary Sources

* [Project-HAMi/HAMi Repository (Apache-2.0)](https://github.com/Project-HAMi/HAMi)
* [HAMi Official Site](https://project-hami.io)
* [HAMi `v2.11.1` Release Notes](https://github.com/Project-HAMi/HAMi/releases/tag/v2.11.1)
* [HAMi `LICENSE` (Apache-2.0)](https://github.com/Project-HAMi/HAMi/blob/master/LICENSE)
* [HAMi `SECURITY.md`](https://github.com/Project-HAMi/HAMi/blob/master/SECURITY.md)

---

## Cross-References

* [Koordinator Dossier](../koordinator/README.md)
* [KubeRay Dossier](../kuberay/README.md)
* [Kubeflow Trainer Dossier](../kubeflow-trainer/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
