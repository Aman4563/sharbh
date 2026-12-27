# NVIDIA k8s-device-plugin

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [NVIDIA/k8s-device-plugin](https://github.com/NVIDIA/k8s-device-plugin)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `THIRD_PARTY_NOTICES.md` verified)
* **Language / Stack:** **Go** Kubernetes device plugin exposing NVIDIA GPUs to cluster schedulers (`api/`, `cmd/`, `internal/`, `deployments/`, `demo/`, `docs/`, `hack/`, `testdata/`, `tests/`, `vendor/`, `go.mod`, `go.sum`, `Makefile`, `versions.mk`, `AGENTS.md`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `LICENSE`, `README.md`, `RELEASE.md`, `SECURITY.md`, `THIRD_PARTY_NOTICES.md`, `.dockerignore`, `.golangci.yml`, `.nspect-allowlist.toml`, `.nvidia-ci.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **NVIDIA k8s-device-plugin** (`NVIDIA/k8s-device-plugin`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `NVIDIA/k8s-device-plugin` | SPDX `Apache-2.0` | release `v0.20.2` | stars `3,951` | pushed `2026-12-24` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes DaemonSet binary (`cmd/`) deployed via manifests under `deployments/` and tracked by `versions.mk`. |
| **TUI** | None | Headless Kubernetes GPU device plugin only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Node-level GPU plugin; no bundled IDE extension. |
| **Web** | None | No web console; docs live under `docs/` and `README.md`. |
| **Mobile** | None | Cluster GPU node plugin only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,951` stars, `895` forks, and `37` open issues on `NVIDIA/k8s-device-plugin` (`main` branch).
* **Verified releases:** `v0.20.2` (`2026-11-17`), `v0.20.1` (`2026-09-22`), `v0.20.0` (`2026-08-19`), `v0.19.3` (`2026-06-22`), and `v0.19.2` (`2026-05-27`), pushed `2026-12-24`.
* **Third-party & governance hygiene:** Root includes `SECURITY.md`, `THIRD_PARTY_NOTICES.md`, `GOVERNANCE.md`, `RELEASE.md`, `CHANGELOG.md`, `AGENTS.md`, and `.nspect-allowlist.toml`.
* **Vendored Go dependencies:** Commits `vendor/` alongside `go.mod` and `go.sum` for deterministic offline builds.

---

## Core Concepts and Technical Mechanisms

* **Kubernetes Device Plugin API (`api/`, `cmd/`, `internal/`):** Registers NVIDIA GPU resources with kubelet on Linux worker nodes so pods can request GPUs.
* **Vendored build tree (`vendor/`, `go.mod`, `go.sum`, `versions.mk`):** Pins Go dependencies and component versions inside the repository.
* **Deployment manifests (`deployments/`, `demo/`):** Provides ready-to-apply DaemonSet definitions and sample GPU workload specs.
* **Low open-issue ratio (`37` open issues across `3,951` stars):** Indicates tight scope and focused maintainer triage.
* **Regular minor and patch cadence (`v0.20.2`, `v0.20.1`, `v0.20.0`):** Ships updates roughly every four to six weeks through November `2026`.
* **Third-party attribution (`THIRD_PARTY_NOTICES.md`, `LICENSE`):** Documents **`Apache-2.0`** core licensing plus bundled dependency notices.
* **Automated security scanning config (`.nspect-allowlist.toml`, `.nvidia-ci.yml`):** Tracks license and vulnerability scan policy in CI.
* **Governance and release docs (`GOVERNANCE.md`, `RELEASE.md`, `CONTRIBUTING.md`, `CHANGELOG.md`):** Formalizes maintainer workflows and changelog tracking.
* **Repo agent instructions (`AGENTS.md`):** Includes repository-level guidance for automated contributors.
* **Distinct from full GPU Operator:** Supplies the focused node plugin alone, whereas `gpu-operator` manages drivers, container toolkits, and plugins together.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of Kubernetes GPU DaemonSets and classifies **`Apache-2.0`** `NVIDIA k8s-device-plugin` strictly as a remote GPU-node **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Kubelet["Node kubelet Device Plugin API"] --> Plugin["k8s-device-plugin (v0.20.2)"]
    Plugin --> NV["NVIDIA GPU Devices on Host"]
    Deploy["deployments/ & versions.mk"] --> Plugin
    GPUOp["NVIDIA GPU Operator"] --> Plugin
    Sharbh["Sharbh / srx-verify (GPU Interop)"] --> Plugin
```

---

## Release Notes and Feature Evolution

* **`v0.20.2` (`2026-11-17`, pushed `2026-12-24`, `3,951` stars, `Apache-2.0`):** Latest patch after `v0.20.1` (`2026-09-22`) and `v0.20.0` (`2026-08-19`).
* **Consistent quarterly progression:** Five releases from `v0.19.2` (`2026-05-27`) through `v0.20.2` (`2026-11-17`).
* **Tight backlog (`37` open issues):** Focused single-purpose codebase keeps issue volume small relative to `3,951` stars.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deployments/`, `versions.mk`, `demo/`, `.golangci.yml`, `.nspect-allowlist.toml`, and `go.mod`.
* **Security scope:** Restrict DaemonSet service account permissions to least privilege, pin `v0.20.2` image digests, keep host driver/toolkit versions aligned with `versions.mk`, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless Kubernetes DaemonSet plugin.

---

## Developer Workflow Analysis

1. **Confirm host prerequisites:** Verify NVIDIA drivers and container runtime support on target GPU nodes.
2. **Deploy `v0.20.2` DaemonSet:** Apply manifests from `deployments/` (or delegate lifecycle to `NVIDIA GPU Operator`).
3. **Run smoke tests:** Execute a sample pod from `demo/` to confirm GPU scheduling and isolation.
4. **Archive verification receipts:** Store pinned `v0.20.2` tags and `THIRD_PARTY_NOTICES.md` checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,951` stars, `895` forks, and `37` open issues on `NVIDIA/k8s-device-plugin` (`Apache-2.0`).
* **Allocation latency & node RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **DaemonSet idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Privileged node exposure:** Host GPU device plugins require elevated container mounts; misconfigured node RBAC expands blast radius.
* **Driver version skew:** Running mismatched host drivers against `v0.20.2` breaks GPU pod startup across nodes.
* **Pre-`1.0` API evolution:** Minor bumps (`v0.19` to `v0.20`) require reviewing `CHANGELOG.md` before cluster-wide upgrades.

---

## Architectural Trade-offs and Limitations

* **Focused plugin vs. full `NVIDIA GPU Operator`:** Smaller footprint and fewer moving parts when host drivers are pre-baked, while lacking automated driver upgrades.
* **Hardware vendor tie-in vs. generic scheduler:** Targets NVIDIA GPUs specifically; multi-vendor clusters need separate device plugins.
* **External `Interop` vs. embedded runtime:** Sharbh keeps GPU DaemonSets strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Standard **`Apache-2.0`** NVIDIA GPU plugin (`3,951` stars). | Pre-`1.0` versioning; host driver skew breaks pods. |
| Tiny `37`-issue backlog, `SECURITY.md`, `vendor/`. | Privileged host mounts raise node blast radius. |

| Opportunities | Threats |
| :--- | :--- |
| Lightweight option for immutable pre-baked GPU images. | Full `gpu-operator` supersedes manual DaemonSet installs. |
| Deterministic `vendor/` aids air-gapped cluster builds. | Alternative accelerators erode single-vendor focus. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `NVIDIA k8s-device-plugin` as a minimal remote GPU-node **`Interop`** target alongside `NVIDIA GPU Operator` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | k8s-device-plugin (`v0.20.2`) | NVIDIA GPU Operator | Prometheus Op (`v0.96.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (DaemonSet) | Go (operator) | Go (operator) | Pure Rust (`srx-verify`) |
| Primary focus | GPU resource exposure | Full GPU node stack | Monitoring lifecycle | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund GPU node hardware, driver compatibility testing, and DaemonSet upgrades.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants minimal **`Apache-2.0`** GPU scheduling support on pre-provisioned Kubernetes worker nodes (`v0.20.2`).
* **SRE / operator:** Wants deterministic `vendor/` builds, `THIRD_PARTY_NOTICES.md`, and low issue churn (`37` issues).
* **Developer:** Wants GPU-backed training or inference pods to request accelerators cleanly in YAML specs.
* **Switching costs and lock-in:** Low inside Kubernetes manifests (standard extended resource requests), high at the underlying CUDA hardware layer.

---

## STRIDE Threat Model

| Category | Risk in k8s-device-plugin (`v0.20.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue DaemonSet fakes GPU availability | Restrict DaemonSet deployment RBAC to admins |
| **Tampering** | Unsigned plugin image alters device mounts | Pin `v0.20.2` image digests in GitOps |
| **Repudiation** | Missing record of GPU allocation failures | Forward kubelet and plugin logs externally |
| **Information Disclosure** | Shared GPU memory leaks across pods | Isolate multi-tenant workloads to dedicated nodes |
| **Denial of Service** | Driver mismatch leaves GPU pods pending | Check host driver matrix before upgrades |
| **Elevation of Privilege** | Privileged host mount escapes container | Harden seccomp, drop unneeded capabilities |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Host driver/plugin skew | High | Medium | GPU pods stuck pending | Node allocatable alert | Align driver and `v0.20.2` tags |
| Unpinned DaemonSet image | High | Low | Supply-chain risk | Admission digest policy | Pin immutable SHA256 digest |
| Multi-tenant GPU contention | Medium | Medium | Inference latency spikes | Pod OOM / timeout alert | Enforce strict GPU isolation per tenant |
| Overbroad node RBAC | High | Low | Cluster privilege risk | RBAC audit check | Apply least-privilege service account |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI/ML platform, HPC, and Kubernetes infrastructure teams running NVIDIA GPU nodes. |
| **Positioning & Messaging** | Markets the official NVIDIA device plugin for Kubernetes (`NVIDIA/k8s-device-plugin`). |
| **Distribution & Acquisition Channels** | Distributed via `NVIDIA/k8s-device-plugin` (`3,951` stars), `deployments/`, and `NVIDIA GPU Operator`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`) driving adoption of NVIDIA GPU hardware and cloud instances. |
| **Sales Motion & Adoption Loop** | Installed automatically by GPU-enabled Kubernetes distros and operator stacks. |
| **Ecosystem, Partnerships & Moats** | `3,951` stars, `895` forks, vendor-maintained `vendor/` and `versions.mk` discipline. |
| **Retention, Expansion & Risks** | Many users adopt `NVIDIA GPU Operator` directly for automated driver management. |

### Sharbh Counter-GTM Playbook

* **Zero local GPU DaemonSet bloat:** Keep developer laptops free of cluster GPU plugins.
* **Clean remote `Interop`:** Track pinned `v0.20.2` tags, driver alignment, and digest gates in `srx-verify` (`ADR-0008`).
* **Least-privilege posture:** Separate standalone plugin clusters from full operator-managed fleets explicitly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes NVIDIA k8s-device-plugin Effective Today

* Delivers a focused **`Apache-2.0`** Kubernetes GPU device plugin (`v0.20.2`, `3,951` stars, `895` forks, `37` issues) with `SECURITY.md`, `THIRD_PARTY_NOTICES.md`, `GOVERNANCE.md`, and vendored Go builds.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves node-level GPU device plugins strictly out-of-process (`ADR-0008`).
* **Compatibility receipts:** Records pinned `v0.20.2` digests and driver checks inside `srx-verify`.
* **Peer alignment:** Sits directly beside the `NVIDIA GPU Operator` dossier for lean vs. full-stack GPU clusters.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Deploying privileged node DaemonSets without pinned digests or least-privilege RBAC.
* Allowing host driver drift to silently break cluster scheduling.
* Coupling local developer ADE binaries to vendor-specific GPU cluster plugins.

---

## Primary Sources

* [NVIDIA/k8s-device-plugin Repository (Apache-2.0)](https://github.com/NVIDIA/k8s-device-plugin)
* [NVIDIA k8s-device-plugin `v0.20.2` Release Notes](https://github.com/NVIDIA/k8s-device-plugin/releases/tag/v0.20.2)
* [NVIDIA k8s-device-plugin `LICENSE` (Apache-2.0)](https://github.com/NVIDIA/k8s-device-plugin/blob/main/LICENSE)
* [NVIDIA k8s-device-plugin `SECURITY.md`](https://github.com/NVIDIA/k8s-device-plugin/blob/main/SECURITY.md)
* [NVIDIA k8s-device-plugin `THIRD_PARTY_NOTICES.md`](https://github.com/NVIDIA/k8s-device-plugin/blob/main/THIRD_PARTY_NOTICES.md)

---

## Cross-References

* [NVIDIA GPU Operator Dossier](../gpu-operator/README.md)
* [Kured Dossier](../kured/README.md)
* [Prometheus Operator Dossier](../prometheus-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
