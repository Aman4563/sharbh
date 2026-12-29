# Kubernetes Cloud Provider Azure

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/cloud-provider-azure](https://github.com/kubernetes-sigs/cloud-provider-azure) | [cloud-provider-azure.sigs.k8s.io](https://cloud-provider-azure.sigs.k8s.io/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.27.0`, `azure-sdk-for-go/sdk/azcore v1.24.1`, `azidentity v1.15.0`, `armcompute/v7 v7.3.0`, `armnetwork/v12 v12.2.0`, `armprivatedns v1.3.0`) out-of-tree Kubernetes Cloud Controller Manager and `cloud-node-manager` for Azure (`cmd/`, `pkg/`, `internal/`, `helm/`, `health-probe-proxy/`, `vendor/`, `cloud-node-manager.Dockerfile`, `cloud-node-manager-windows.Dockerfile`, `cloud-node-manager-windows-hpc.Dockerfile`, `SECURITY.md`, `SECURITY_CONTACTS`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kubernetes Cloud Provider Azure** (`kubernetes-sigs/cloud-provider-azure`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/cloud-provider-azure` | SPDX `Apache-2.0` | release `v1.37.7` | stars `293` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes CCM and `cloud-node-manager` deployed via `helm/` or manifests. |
| **TUI** | None | Headless Kubernetes cloud-provider controllers only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Azure control-plane component; no bundled IDE extension. |
| **Web** | None | Docs hosted at `cloud-provider-azure.sigs.k8s.io/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `293` stars, `362` forks, `31` open issues, and `53` open PRs on `kubernetes-sigs/cloud-provider-azure` (`master` branch, HEAD `24c803df45` committed `2026-12-28`, pushed `2026-12-28`).
* **Verified releases:** Latest **`v1.37.7`** (`2026-12-22`), alongside synchronized releases `v1.36.13`, `v1.35.16`, and `v1.34.21` (all `2026-12-22`).
* **Legacy redirect alias:** `kubernetes/cloud-provider-azure` redirects cleanly to `kubernetes-sigs/cloud-provider-azure` (verified `2026-12-29`).
* **Security reporting note:** Ships both **`SECURITY.md`** and **`SECURITY_CONTACTS`**; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Out-of-tree Azure CCM (`cmd/`, `pkg/`):** Replaces deprecated in-tree Azure cloud provider code (deprecated since Kubernetes `v1.20`), managing Azure Load Balancers, VM/VMSS lifecycle, routes, and private DNS.
* **Multi-OS `cloud-node-manager`:** Ships dedicated Dockerfiles for Linux, Windows, and Windows HPC node managers alongside `health-probe-proxy/`.
* **LoadBalancer reconciliation fix (`2026-12-22`):** Synchronized `v1.37.7`, `v1.36.13`, `v1.35.16`, and `v1.34.21` releases fixed a regression where LoadBalancer reconciliation triggered forced `VirtualMachines.List` calls.
* **Modern Azure SDK v2 (`azcore v1.24.1`):** Targets `armcompute/v7`, `armnetwork/v12`, and `armprivatedns` on `go 1.27.0` with vendored Go dependencies (`vendor/`).
* **AKS & Cluster API integration:** Includes `kubetest2-aks/` and Helm charts (`helm/`) shared across AKS and self-managed Azure clusters (`cluster-api-provider-azure`).
* **Multi-branch discipline:** Maintains four concurrent Kubernetes minor release lines with same-day bug/regression backports.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Kubernetes Cloud Provider Azure` strictly as an optional external Azure control-plane **`Interop`** component (`ADR-0008`).

```mermaid
flowchart LR
    API["Kubernetes API Server"] --> CCM["cloud-provider-azure CCM (v1.37.7)"]
    CCM -->|"Azure SDK (ARM)"| ARM["Azure Compute / Network / Private DNS"]
    API --> CNM["cloud-node-manager (Linux / Win)"]
    Sharbh["Sharbh / srx-verify (Azure Interop)"] --> CCM
```

---

## Release Notes and Feature Evolution

* **`v1.37.7`, `v1.36.13`, `v1.35.16`, & `v1.34.21` (`2026-12-22`, pushed `2026-12-28`, `293` stars, `Apache-2.0`):** Synchronized multi-branch releases fixing LoadBalancer reconciliation triggering forced `VirtualMachines.List` calls.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Helm chart values in `helm/`, Azure cloud-config JSON, and Workload Identity / Managed Identity credentials.
* **Security scope:** CCM and `cloud-node-manager` hold Azure ARM Compute/Network write rights; prefer Managed Identity / Workload Identity over service-principal secrets, align minor version with Kubernetes minor version, pin `v1.37.7` digests, and follow `SECURITY.md` / `SECURITY_CONTACTS`.
* **Keybindings:** None; headless Kubernetes controllers.

---

## Developer Workflow Analysis

1. **Match Kubernetes minor version:** Pair `v1.37.x` with Kubernetes `1.37`, `v1.36.x` with `1.36`, etc.
2. **Use Managed/Workload Identity:** Bind least-privilege Azure RBAC roles instead of static client secrets.
3. **Monitor ARM rate limits:** Verify LoadBalancer fixes (`v1.37.7+`) prevent forced `VirtualMachines.List` throttling.
4. **Archive receipts:** Record `v1.37.7` digests and `kubernetes/cloud-provider-azure` alias inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `293` stars, `362` forks, `31` open issues, and `53` open PRs on `kubernetes-sigs/cloud-provider-azure` (`Apache-2.0`).
* **ARM reconciliation latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go control-plane + DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `kubernetes-sigs/cloud-provider-azure`.
* **Active security posture:** Tracks `go 1.27.0`, ships `SECURITY.md`, `SECURITY_CONTACTS`, and vendored dependencies (`vendor/`).
* **ARM API throttling risk:** Regressions like forced `VirtualMachines.List` calls during LoadBalancer reconciliation can exhaust subscription ARM read quotas quickly.
* **Broad Azure ARM privileges:** Requires VM, NIC, LoadBalancer, and DNS permissions; compromise threatens cluster ingress and node networking.

---

## Architectural Trade-offs and Limitations

* **Out-of-tree CCM vs. managed AKS:** AKS manages the CCM automatically, while self-managed Azure clusters (`cluster-api-provider-azure`) deploy and patch it directly.
* **Azure-specific scope:** Works solely on Microsoft Azure infrastructure.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `go 1.27.0`, `SECURITY.md`. | Azure-only; requires ARM write RBAC. |
| Linux + Windows/HPC; 4 active K8s branches. | ARM `List` throttling on regressions. |

| Opportunities | Threats |
| :--- | :--- |
| Seamless parity with AKS & CAPZ fleets. | Minor-version skew across upgrades. |
| Same-day multi-branch bug backports. | Open PR backlog (`53` open PRs). |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kubernetes Cloud Provider Azure` strictly as an optional external control-plane **`Interop`** target aligned with Kubernetes minor versions (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | cloud-provider-azure (`v1.37.7`) | cloud-provider-aws (`v1.37.1`) | cloud-provider-gcp (`v37.3.17`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.0`) | Go (`go 1.27.0`) | Go (`go 1.27.4`) | Pure Rust (`srx-verify`) |
| Primary role | Azure CCM + node mgr | AWS CCM controllers | GCP CCM + auth plugin | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage control-plane upgrades and Azure ARM API quota budgets.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Operates out-of-tree Azure CCM and Linux/Windows `cloud-node-manager` across self-managed Azure clusters (`v1.37.7`).
* **SRE / operator:** Patches four concurrent Kubernetes minor lines rapidly to prevent ARM `VirtualMachines.List` throttling storms.
* **Developer:** Gets automated Azure Load Balancer provisioning and node health wiring without direct ARM scripts.
* **Switching costs and lock-in:** Low — implements standard Kubernetes external cloud-provider contract; main churn trigger is moving to managed AKS.

---

## STRIDE Threat Model

| Category | Risk in cloud-provider-azure (`v1.37.7`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen Azure client secret | Use Workload Identity / Managed Identity |
| **Tampering** | Unpinned CCM or node-manager image | Verify `v1.37.7` digest in `srx-verify` |
| **Repudiation** | Unrecorded LB/NSG rule edits | Monitor Azure Activity Log for CCM role |
| **Information Disclosure** | Node labels leak subscription metadata | Restrict cluster node read RBAC |
| **Denial of Service** | Forced `VirtualMachines.List` quota exhaustion | Upgrade to `v1.37.7+` / branch patch |
| **Elevation of Privilege** | Subscription-wide Owner role on CCM | Scope Azure RBAC to cluster resource group |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| ARM `List` throttling | High | Medium | Stalled LoadBalancer updates | Azure 429 metrics | Upgrade to `v1.37.7+` (`2026-12-22` fix) |
| K8s/CCM version skew | High | Low | Broken node registration | Upgrade pre-flight check | Align CCM minor tag to K8s minor |
| Windows node-manager bug | Medium | Low | Unready Windows nodes | NodeReady alert | Roll back `cloud-node-manager` tag |
| Static secret leak | Critical | Low | Azure RG compromise | Secret scanner | Switch to Workload Identity & rotate |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform teams running AKS or self-managed Kubernetes (CAPZ) on Microsoft Azure. |
| **Positioning & Messaging** | Official `kubernetes-sigs` out-of-tree cloud provider for Azure Linux and Windows clusters. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/cloud-provider-azure` (`293` stars), Helm, and CAPZ. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); co-maintained by Microsoft AKS & SIG Cloud Provider. |
| **Sales Motion & Adoption Loop** | Bundled automatically in AKS and `cluster-api-provider-azure` deployments. |
| **Ecosystem, Partnerships & Moats** | Deep Windows/Windows HPC support and same-day 4-branch patching. |
| **Retention, Expansion & Risks** | Most users consume managed AKS rather than operating CCM directly. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Azure CCMs external.
* **Verified `Interop` receipts:** Pin `v1.37.7` digests and `kubernetes/cloud-provider-azure` alias inside `srx-verify` (`ADR-0008`).
* **Resource-group RBAC:** Scope Managed Identity strictly to the target cluster resource group.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kubernetes Cloud Provider Azure Effective Today

* Offers the official **`Apache-2.0`** out-of-tree Azure CCM and multi-OS `cloud-node-manager` (`v1.37.7`, `293` stars, `362` forks) on `go 1.27.0` with same-day 4-branch bug backports, `SECURITY.md`, `SECURITY_CONTACTS`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Azure control-plane controllers strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v1.37.7` digests and legacy redirect `kubernetes/cloud-provider-azure` inside `srx-verify`.
* **Peer alignment:** Sits beside `kubelogin`, `cloud-provider-aws`, and `cloud-provider-gcp`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Coupling Azure ARM SDKs inside Sharbh's pure-Rust core runtime.
* Issuing subscription-wide credentials instead of resource-group-scoped Managed Identity.
* Letting LoadBalancer controllers issue uncached `VirtualMachines.List` storms.

---

## Primary Sources

* [kubernetes-sigs/cloud-provider-azure Repository (Apache-2.0)](https://github.com/kubernetes-sigs/cloud-provider-azure)
* [Cloud Provider Azure Documentation](https://cloud-provider-azure.sigs.k8s.io/)
* [cloud-provider-azure `v1.37.7` Release Notes](https://github.com/kubernetes-sigs/cloud-provider-azure/releases/tag/v1.37.7)
* [cloud-provider-azure `SECURITY.md`](https://github.com/kubernetes-sigs/cloud-provider-azure/blob/master/SECURITY.md)

---

## Cross-References

* [Azure kubelogin Dossier](../kubelogin/README.md)
* [Kubernetes Cloud Provider AWS Dossier](../cloud-provider-aws/README.md)
* [Kubernetes Cloud Provider GCP Dossier](../cloud-provider-gcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
