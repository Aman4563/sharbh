# NVIDIA GPU Operator

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [NVIDIA/gpu-operator](https://github.com/NVIDIA/gpu-operator) *(`docs.nvidia.com/datacenter/cloud-native/gpu-operator/latest/index.html`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `THIRD_PARTY_NOTICES.md` verified)
* **Language / Stack:** **Go** Kubernetes operator managing GPU drivers, container toolkits, and plugins (`api/`, `assets/`, `aws-kube-ci/`, `bundle/`, `cmd/`, `config/`, `controllers/`, `deployments/`, `docker/`, `docs/`, `examples/`, `hack/`, `internal/`, `manifests/`, `scripts/`, `tests/`, `tools/`, `validator/`, `vendor/`, `go.mod`, `go.sum`, `Makefile`, `multi-arch.mk`, `native-only.mk`, `versions.mk`, `PROJECT`, `AGENTS.md`, `CODEOWNERS`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `README.md`, `RELEASE.md`, `SECURITY.md`, `THIRD_PARTY_NOTICES.md`, `.coderabbit.yaml`, `.common-ci.yml`, `.golangci.yml`, `.nvidia-ci.yml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **NVIDIA GPU Operator** (`NVIDIA/gpu-operator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `NVIDIA/gpu-operator` | SPDX `Apache-2.0` | release `v26.7.3` | stars `3,023` | pushed `2026-12-25` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as Kubernetes controllers and `validator/` pods deployed via `deployments/`, `manifests/`, `bundle/`, and `kubectl`. |
| **TUI** | None | Headless GPU-node lifecycle operator and YAML specs only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `AGENTS.md` and `.coderabbit.yaml` in root. |
| **Web** | None | Documentation hosted at `docs.nvidia.com` (`docs/`). |
| **Mobile** | None | Datacenter Kubernetes GPU lifecycle operator only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,023` stars, `614` forks, and `60` open issues on `NVIDIA/gpu-operator` (`main` branch).
* **Verified CalVer releases:** `v26.7.3` (`2026-11-17`), `v26.7.2` (`2026-10-14`), `v26.7.1` (`2026-09-23`), `v26.7.0` (`2026-08-21`), and `v26.3.3` (`2026-06-25`), pushed `2026-12-25`.
* **License & notice clarity:** Operator control plane is **`Apache-2.0`** (`LICENSE` + `THIRD_PARTY_NOTICES.md`); note downstream proprietary driver payloads carry separate vendor terms outside this repo.
* **Multi-arch build support:** Root tracks `multi-arch.mk`, `native-only.mk`, `versions.mk`, `vendor/`, and `validator/`.

---

## Core Concepts and Technical Mechanisms

* **Automated GPU stack lifecycle (`controllers/`, `cmd/`, `api/`):** Provisions and upgrades NVIDIA drivers, container runtimes, device plugins, and monitoring components across Kubernetes nodes declaratively.
* **Component version pinning (`versions.mk`, `assets/`):** Keeps driver, toolkit, and plugin compatibility aligned within each CalVer release (`v26.7.3`).
* **Self-check validation (`validator/`, `tests/`):** Verifies that driver loading, container GPU passthrough, and toolkit hooks succeed on each node after rollout.
* **Deployment & OLM packaging (`deployments/`, `manifests/`, `bundle/`, `examples/`):** Supports Helm, raw manifests, and OpenShift/OLM operator deployments.
* **Multi-arch builds (`multi-arch.mk`, `native-only.mk`, `docker/`):** Targets both `amd64` and `arm64` datacenter GPU nodes.
* **Monthly CalVer patch train (`v26.7.3`, `v26.7.2`, `v26.7.1`):** Delivers predictable monthly updates with `RELEASE.md` lifecycle tracking.
* **Clean backlog (`60` open issues, `3,023` stars):** Tight enterprise triage across `614` forks.
* **Vendored Go dependencies (`vendor/`, `go.mod`, `go.sum`):** Locks operator build inputs directly in-tree.
* **Governance & security (`GOVERNANCE.md`, `SECURITY.md`, `CODEOWNERS`, `THIRD_PARTY_NOTICES.md`):** Documents vendor ownership and disclosure channels clearly.
* **CI & review tooling (`aws-kube-ci/`, `.nvidia-ci.yml`, `.common-ci.yml`, `AGENTS.md`):** Automates hardware-backed validation pipelines.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer workstations free of privileged kernel-driver operators and treats **`Apache-2.0`** `NVIDIA GPU Operator` strictly as a remote datacenter GPU-node **`Interop`** operator (`ADR-0008`).

```mermaid
flowchart LR
    CR["ClusterPolicy & versions.mk"] --> Op["GPU Operator (v26.7.3)"]
    Op --> Val["validator/ & Node Plugins"]
    Val --> Nodes["NVIDIA GPU Worker Nodes"]
    HAMi["HAMi / KubeRay / Trainer (Peers)"] --> Nodes
    Sharbh["Sharbh / srx-verify (GPU Ops Interop)"] --> Op
```

---

## Release Notes and Feature Evolution

* **`v26.7.3` (`2026-11-17`, pushed `2026-12-25`, `3,023` stars, `Apache-2.0`):** Latest CalVer patch after `v26.7.2` (`2026-10-14`), `v26.7.1` (`2026-09-23`), and `v26.7.0` (`2026-08-21`).
* **Consistent quarterly minors + monthly patches:** Follows the `v26.3.x` -> `v26.7.x` rhythm reliably.
* **Tight issue count (`60` open issues, `614` forks):** Reflects mature NVIDIA-maintained release engineering.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deployments/`, `manifests/`, `versions.mk`, `examples/`, `bundle/`, and `go.mod`.
* **Security scope:** Review separate proprietary driver licenses when deploying driver containers, restrict privileged operator and driver DaemonSets strictly to labeled GPU nodes, keep `v26.7.3` updated with host kernel security patches, and isolate MIG/time-slicing policies per tenant tier.
* **Keybindings:** None; headless Kubernetes GPU operator and `validator/`.

---

## Developer Workflow Analysis

1. **Verify host OS & kernel matrix:** Match node kernel builds and GPU models against `versions.mk` for `v26.7.3`.
2. **Deploy onto GPU pools:** Install operator via `deployments/` with node selectors isolating privileged pods to GPU nodes only.
3. **Check `validator/` status:** Confirm every node passes GPU runtime validation before routing training or inference jobs.
4. **Archive cluster receipts:** Record pinned `v26.7.3` tags, driver versions, and partitioning mode inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,023` stars, `614` forks, and `60` open issues on `NVIDIA/gpu-operator` (`Apache-2.0`).
* **Driver rollout downtime & validator duration:** `Unmeasured` inside the Sharbh benchmark harness.
* **Operator & DaemonSet idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, NVIDIA Product Security bulletins, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Privileged kernel-module DaemonSets:** Containerized driver installs hold deep host-kernel privileges and expand compromise blast radius on GPU nodes.
* **Third-party driver licensing boundary:** While the operator repo is **`Apache-2.0`**, downloaded NVIDIA driver binaries remain proprietary vendor software.
* **Kernel-upgrade breakage risk:** Uncoordinated Linux kernel updates break driver containers if node OS and `versions.mk` drift apart.

---

## Architectural Trade-offs and Limitations

* **Turnkey NVIDIA automation vs. vendor lock-in:** Eliminates manual GPU node provisioning across clouds, while coupling cluster ops specifically to NVIDIA hardware and driver stacks.
* **Driver containers vs. pre-baked node images:** Simplifies day-1 onboarding compared to immutable OS images (`Talos`), adding runtime download/build complexity.
* **External `Interop` vs. embedded runtime:** Sharbh keeps datacenter GPU-driver operators strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official NVIDIA **`Apache-2.0`** operator (`v26.7.3`, `3,023` stars). | Proprietary runtime driver terms sit outside repo license. |
| Monthly CalVer cadence, `validator/`, `multi-arch.mk`, `60` issues. | Privileged kernel-driver pods widen node blast radius. |

| Opportunities | Threats |
| :--- | :--- |
| Standard foundation for `KubeRay`, `HAMi`, and `Trainer`. | Pre-baked cloud GPU images reduce operator necessity. |
| Hardware MIG orchestration aids secure multi-tenancy. | Single-vendor scope excludes non-NVIDIA accelerators. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `NVIDIA GPU Operator` strictly as a remote datacenter GPU-node **`Interop`** operator beside `HAMi` and `Kubeflow Trainer` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | NVIDIA GPU Op (`v26.7.3`) | HAMi (`v2.11.1`) | Kubeflow Trainer (`v2.4.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** (repo) | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (operator) | Go + C/CUDA | Go (operator) | Pure Rust (`srx-verify`) |
| Primary focus | GPU driver/plugin ops | Heterogeneous vGPU | Distributed training | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** operator license; teams fund GPU hardware/cloud spend and kernel/driver lifecycle patching.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Infrastructure engineer:** Wants automated, repeatable driver/toolkit/plugin rollouts across large GPU node pools (`v26.7.3`).
* **ML platform operator:** Wants `validator/` health checks, `multi-arch.mk` support, and clear `versions.mk` pinning.
* **Developer:** Wants GPU-enabled pods scheduled smoothly without troubleshooting missing CUDA libraries per node.
* **Switching costs and lock-in:** High — hardware MIG profiles, CUDA toolkits, and operator manifests tie infrastructure tightly to NVIDIA ecosystems.

---

## STRIDE Threat Model

| Category | Risk in GPU Operator (`v26.7.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered driver/toolkit image pulled | Pin signed image digests and private mirror |
| **Tampering** | Compromised `ClusterPolicy` breaks GPUs | Restrict CRD writes to platform admins |
| **Repudiation** | Unrecorded driver version changes | Log `versions.mk` tags inside `srx-verify` |
| **Information Disclosure** | Time-sliced GPUs share fault domain | Use hardware MIG for sensitive tenants |
| **Denial of Service** | Bad driver rollout drains all GPU nodes | Canary upgrade one node pool at a time |
| **Elevation of Privilege** | Privileged driver pod abused on node | Isolate operator pods onto GPU-only pools |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Kernel/driver mismatch | High | Medium | GPU nodes go unready | `validator/` failure | Pin OS kernel and `v26.7.3` matrix |
| Unstaged fleet driver update | High | Medium | Training jobs halted | Node drain alert | Canary one pool before rolling fleet |
| Driver CVE exposure | High | Medium | Host-level GPU exploit | NVIDIA advisory watch | Patch container toolkit/driver immediately |
| License review blind spot | Low | Low | Compliance friction | Supply-chain audit | Track proprietary driver terms separately |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Datacenter, cloud, and enterprise AI infrastructure teams running NVIDIA GPU Kubernetes clusters. |
| **Positioning & Messaging** | Markets automated GPU lifecycle management for Kubernetes (`docs.nvidia.com`). |
| **Distribution & Acquisition Channels** | Distributed via `NVIDIA/gpu-operator` (`3,023` stars), NGC/Helm, and OLM `bundle/`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** operator (`$0`); drives hardware and NVIDIA AI Enterprise adoption. |
| **Sales Motion & Adoption Loop** | Adopted immediately whenever teams stand up self-managed NVIDIA Kubernetes nodes. |
| **Ecosystem, Partnerships & Moats** | Official NVIDIA engineering, `614` forks, and tight hardware/MIG integration. |
| **Retention, Expansion & Risks** | Cloud-managed GPU pools hide driver ops; non-NVIDIA chips use separate stacks. |

### Sharbh Counter-GTM Playbook

* **Zero local driver-operator bloat:** Keep developer laptops clean of Kubernetes GPU operators.
* **Clean remote `Interop`:** Record pinned `v26.7.3` tags and driver-license boundaries in `srx-verify` (`ADR-0008`).
* **Canary discipline:** Require pool-scoped rollouts and `validator/` checks on every upgrade.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes NVIDIA GPU Operator Effective Today

* Provides the official **`Apache-2.0`** Kubernetes GPU lifecycle operator (`v26.7.3`, `3,023` stars, `60` issues) with `validator/`, `versions.mk`, `multi-arch.mk`, and `SECURITY.md`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves privileged kernel-driver operators strictly out-of-process (`ADR-0008`).
* **License & upgrade hygiene:** Tracks proprietary driver boundaries and canary `validator/` checks in `srx-verify`.
* **Peer alignment:** Sits beside `HAMi`, `Kubeflow Trainer`, and `KubeRay` dossiers in Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Conflating the **`Apache-2.0`** operator repo license with separate proprietary GPU driver terms.
* Rolling out un-canaried driver updates simultaneously across every GPU node.
* Running privileged kernel-driver DaemonSets on non-GPU cluster nodes.

---

## Primary Sources

* [NVIDIA/gpu-operator Repository (Apache-2.0)](https://github.com/NVIDIA/gpu-operator)
* [NVIDIA GPU Operator Docs](https://docs.nvidia.com/datacenter/cloud-native/gpu-operator/latest/index.html)
* [GPU Operator `v26.7.3` Release Notes](https://github.com/NVIDIA/gpu-operator/releases/tag/v26.7.3)
* [GPU Operator `LICENSE` (Apache-2.0)](https://github.com/NVIDIA/gpu-operator/blob/main/LICENSE)
* [GPU Operator `SECURITY.md`](https://github.com/NVIDIA/gpu-operator/blob/main/SECURITY.md)

---

## Cross-References

* [HAMi Dossier](../hami/README.md)
* [Kubeflow Trainer Dossier](../kubeflow-trainer/README.md)
* [KubeRay Dossier](../kuberay/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
