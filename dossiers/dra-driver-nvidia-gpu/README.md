# DRA Driver for NVIDIA GPUs

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/dra-driver-nvidia-gpu](https://github.com/kubernetes-sigs/dra-driver-nvidia-gpu) | [dra-driver-nvidia-gpu.sigs.k8s.io](https://dra-driver-nvidia-gpu.sigs.k8s.io)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `NVIDIA/go-nvml v0.13.5-0`, `NVIDIA/go-nvlib v0.13.0`, `NVIDIA/go-nvfm v0.1.0`, `NVIDIA/nvidia-container-toolkit v1.20.3`, `onsi/ginkgo/v2 v2.35.0`) Kubernetes 1.32+ Dynamic Resource Allocation (DRA) driver (`cmd/gpu-kubelet-plugin`, `cmd/compute-domain-kubelet-plugin`, `cmd/compute-domain-controller`, `cmd/compute-domain-daemon`, `cmd/webhook`, `api/`, `pkg/`, `internal/`, `deployments/`, `demo/`, `vendor/`, `SECURITY_CONTACTS`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **DRA Driver for NVIDIA GPUs** (`kubernetes-sigs/dra-driver-nvidia-gpu`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/dra-driver-nvidia-gpu` | SPDX `Apache-2.0` | release `v0.5.1` | stars `743` | pushed `2026-12-22` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Five in-cluster Kubernetes controllers, kubelet plugins, daemon, and webhook under `cmd/`. |
| **TUI** | None | Headless Kubernetes DRA driver only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | GPU scheduling driver; no bundled IDE extension. |
| **Web** | None | Docs site hosted at `dra-driver-nvidia-gpu.sigs.k8s.io` (`site/`, `netlify.toml`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `743` stars, `243` forks, `119` open issues, and `77` open PRs on `kubernetes-sigs/dra-driver-nvidia-gpu` (`main` branch, HEAD `a624b6ac73` committed `2026-12-18`, pushed `2026-12-22`).
* **Verified releases:** Latest **`v0.5.1`** (`2026-10-12`), after `v0.5.0` (`2026-08-19`), `v0.4.1` (`2026-06-30`), and `v0.4.1-rc.1` (`2026-06-12`).
* **Legacy redirect aliases:** Both `NVIDIA/k8s-dra-driver-gpu` and `NVIDIA/k8s-dra-driver` redirect cleanly to `kubernetes-sigs/dra-driver-nvidia-gpu` (verified `2026-12-29`).
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Two independently toggleable DRA resources:** Manages **GPUs** (`cmd/gpu-kubelet-plugin`) and **ComputeDomains** (`cmd/compute-domain-kubelet-plugin`) for Kubernetes 1.32+ clusters with Dynamic Resource Allocation enabled.
* **Multi-Node NVLink (MNNVL) isolation (`ComputeDomain`):** Guarantees MNNVL reachability between pods inside the same `ComputeDomain` and isolates them from pods outside it via `compute-domain-controller` and `compute-domain-daemon`.
* **Host-managed IMEX (`v0.5.0`):** Supports host-managed Internode Memory Exchange (IMEX) alongside GPU Operator `v26.7.0` deployment.
* **Admission webhook (`cmd/webhook`):** Validates DRA resource claim and ComputeDomain specifications before persistence.
* **NVIDIA runtime bindings:** Uses `go-nvml v0.13.5-0`, `go-nvlib v0.13.0`, `go-nvfm v0.1.0`, and `nvidia-container-toolkit v1.20.3` with vendored Go dependencies (`vendor/`).
* **Race fix in `v0.5.1`:** Fixed a race in the `ComputeDomain` controller that could remove live nodes from a `ComputeDomain`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `DRA Driver for NVIDIA GPUs` strictly as an optional external Kubernetes GPU scheduling **`Interop`** driver (`ADR-0008`).

```mermaid
flowchart LR
    K8s["Kubernetes 1.32+ DRA API"] --> WH["webhook"]
    K8s --> Ctrl["compute-domain-controller"]
    K8s --> GPU["gpu-kubelet-plugin"]
    K8s --> CD["compute-domain-kubelet-plugin"]
    CD --> Daemon["compute-domain-daemon (MNNVL / IMEX)"]
    Sharbh["Sharbh / srx-verify (GPU Interop)"] --> K8s
```

---

## Release Notes and Feature Evolution

* **`v0.5.1` (`2026-10-12`, pushed `2026-12-22`, `743` stars, `Apache-2.0`):** Fixed a race condition in the `ComputeDomain` controller that could incorrectly remove live nodes from a `ComputeDomain`, plus kubelet plugin reliability fixes.
* **`v0.5.0` (`2026-08-19`):** Added support for NVIDIA GPU Operator `v26.7.0` and host-managed IMEX for `ComputeDomain`s.
* **`v0.4.1` (`2026-06-30`):** Added Red Hat OpenShift Container Platform `4.22` support and bumped `nvidia-container-toolkit`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deployments/` manifests (with independent toggles for GPU plugin vs. ComputeDomain plugin), CRD specs in `api/`, and kubelet plugin flags under `cmd/`.
* **Key settings:** Kubernetes `1.32+` DRA feature gate/API enablement, `consumableShares`, `additionalXidsToIgnore`, `healthcheckPort`, `imagePullSecretNames`, and IMEX mode.
* **Security scope:** Requires privileged host GPU/NVLink access and admission webhook TLS certificates; isolate `ComputeDomain` memberships tightly, pin `v0.5.1` digests, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes DRA driver.

---

## Developer Workflow Analysis

1. **Confirm cluster prerequisite:** Verify Kubernetes `1.32+` has Dynamic Resource Allocation enabled.
2. **Enable required plugins:** Install `gpu-kubelet-plugin`, `compute-domain-*`, or both via `deployments/` or GPU Operator `v26.7.0+`.
3. **Validate multi-node NVLink:** Verify `ComputeDomain` reachability and isolation across training pods (`v0.5.1` race fix).
4. **Archive receipts:** Record `v0.5.1` digests and `nvidia-container-toolkit` version pairs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `743` stars, `243` forks, `119` open issues, and `77` open PRs on `kubernetes-sigs/dra-driver-nvidia-gpu` (`Apache-2.0`).
* **Allocation latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (five external Go controller/plugin binaries).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `kubernetes-sigs/dra-driver-nvidia-gpu`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` without a root `SECURITY.md`.
* **Pre-1.0 churn and backlog:** Version `v0.5.1` carries `119` open issues, `77` open PRs, and active controller fixes such as the `ComputeDomain` live-node-removal race.
* **Multi-node isolation risk:** `ComputeDomain` governs direct MNNVL memory reachability across pods, so controller bugs or loose RBAC can break isolation between multi-tenant AI jobs.

---

## Architectural Trade-offs and Limitations

* **DRA driver vs. `k8s-device-plugin`:** Replaces static extended-resource counters with flexible DRA claims, dynamic reconfiguration, and `ComputeDomain` isolation, but requires Kubernetes `1.32+` and absorbs pre-1.0 evolution.
* **Hardware vendor scope:** Targets NVIDIA GPUs and MNNVL/IMEX stacks exclusively.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `kubernetes-sigs` governance. | Pre-1.0 (`v0.5.1`); `119` issues / `77` PRs. |
| Dynamic GPU claims + MNNVL `ComputeDomain`s. | No root `SECURITY.md`; K8s `1.32+` floor. |

| Opportunities | Threats |
| :--- | :--- |
| Succeeds `k8s-device-plugin` on modern K8s. | Controller races impact multi-node training. |
| GPU Operator `v26.7.0+` & OpenShift `4.22`. | Tight coupling to NVIDIA driver/toolkit versions. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `DRA Driver for NVIDIA GPUs` strictly as an optional external Kubernetes `1.32+` GPU **`Interop`** target alongside `k8s-device-plugin` and `dcgm-exporter` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | dra-driver-nvidia-gpu (`v0.5.1`) | k8s-device-plugin | dcgm-exporter (`4.10.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.0`) | Go plugin | Go (`go 1.27.4`) + DCGM | Pure Rust (`srx-verify`) |
| Primary role | DRA GPU & ComputeDomain | Legacy GPU allocation | GPU hardware telemetry | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb Kubernetes `1.32+` upgrade effort, five-binary operational footprint, and pre-1.0 driver/toolkit alignment.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Replaces rigid device-plugin limits with flexible DRA GPU claims and dynamic reconfiguration on Kubernetes `1.32+`.
* **SRE / operator:** Isolates multi-node NVLink training jobs via `ComputeDomain`s and host-managed IMEX (`v0.5.0`).
* **Developer:** Requests structured GPU slices and multi-node fabric topologies declaratively in pod specs.
* **Switching costs and lock-in:** Moderate to high — migrating from `k8s-device-plugin` requires workload manifest changes to DRA `ResourceClaim`s; main churn triggers are pre-1.0 controller bugs and driver/toolkit matrix drift.

---

## STRIDE Threat Model

| Category | Risk in dra-driver-nvidia-gpu (`v0.5.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged webhook or kubelet plugin calls | Enforce mTLS certs & node-scoped RBAC |
| **Tampering** | Mutated `ComputeDomain` membership | Gate CRD mutations via RBAC & `webhook` |
| **Repudiation** | Unrecorded driver/toolkit mismatch | Pin `v0.5.1` digests & versions in `srx-verify` |
| **Information Disclosure** | Cross-tenant MNNVL memory reachability | Separate `ComputeDomain` per tenant job |
| **Denial of Service** | Race drops live node from `ComputeDomain` | Upgrade to `v0.5.1+` race fix |
| **Elevation of Privilege** | Privileged plugin container escape | Isolate host mounts & keep minimal caps |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Live node dropped from CD | High | Low | Failed multi-node NVLink job | Controller logs & job errors | Run `v0.5.1+` race fix |
| Toolkit/driver mismatch | High | Medium | Pods fail container start | Kubelet plugin error events | Align `nvidia-container-toolkit` version |
| K8s `< 1.32` incompatibility | Medium | Low | Driver fails registration | Pre-flight API version check | Keep `k8s-device-plugin` until upgraded |
| Missing root `SECURITY.md` | Low | Low | Advisory lookup friction | Policy audit | Use `SECURITY_CONTACTS` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI/HPC platform teams running Kubernetes `1.32+` multi-node NVIDIA GPU fabrics. |
| **Positioning & Messaging** | Official `kubernetes-sigs` DRA driver for flexible GPU allocation and secure MNNVL `ComputeDomain`s. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/dra-driver-nvidia-gpu` (`743` stars) and GPU Operator `v26.7.0+`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); co-maintained under `kubernetes-sigs`. |
| **Sales Motion & Adoption Loop** | Adopted naturally during Kubernetes `1.32+` upgrades and NVLink/IMEX deployments. |
| **Ecosystem, Partnerships & Moats** | Upstream SIG ownership, OpenShift `4.22` support, and NVIDIA toolkit integration. |
| **Retention, Expansion & Risks** | Pre-1.0 churn (`119` issues, `77` PRs) and fast-evolving Kubernetes DRA APIs. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave five-binary GPU DRA drivers external.
* **Verified `Interop` configs:** Pin `v0.5.1` digests and legacy alias redirects inside `srx-verify` (`ADR-0008`).
* **Tenant isolation checks:** Confirm one `ComputeDomain` per tenant job on shared MNNVL fabrics.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes DRA Driver for NVIDIA GPUs Effective Today

* Offers the official **`Apache-2.0`** `kubernetes-sigs` DRA driver (`v0.5.1`, `743` stars, `243` forks) for flexible GPU claims and MNNVL `ComputeDomain` isolation with host-managed IMEX, GPU Operator `v26.7.0` support, `SECURITY_CONTACTS`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Kubernetes GPU DRA controllers strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.5.1` digests and legacy redirects (`NVIDIA/k8s-dra-driver-gpu`, `NVIDIA/k8s-dra-driver`) inside `srx-verify`.
* **Peer alignment:** Sits beside `k8s-device-plugin`, `dcgm-exporter`, `gpu-operator`, and `node-feature-discovery`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Coupling vendor-specific NVML/MNNVL controller binaries into Sharbh's pure-Rust core runtime.
* Treating pre-1.0 DRA APIs as zero-churn drop-in replacements without upgrade verification.
* Missing root `SECURITY.md` disclosure policy.

---

## Primary Sources

* [kubernetes-sigs/dra-driver-nvidia-gpu Repository (Apache-2.0)](https://github.com/kubernetes-sigs/dra-driver-nvidia-gpu)
* [DRA Driver for NVIDIA GPUs Documentation](https://dra-driver-nvidia-gpu.sigs.k8s.io)
* [dra-driver-nvidia-gpu `v0.5.1` Release Notes](https://github.com/kubernetes-sigs/dra-driver-nvidia-gpu/releases/tag/v0.5.1)
* [dra-driver-nvidia-gpu `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/dra-driver-nvidia-gpu/blob/main/SECURITY_CONTACTS)

---

## Cross-References

* [NVIDIA k8s-device-plugin Dossier](../k8s-device-plugin/README.md)
* [NVIDIA DCGM Exporter Dossier](../dcgm-exporter/README.md)
* [Node Feature Discovery Dossier](../node-feature-discovery/README.md)
* [NVIDIA GPU Operator Dossier](../gpu-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
