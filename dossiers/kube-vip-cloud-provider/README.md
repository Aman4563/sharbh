# Kube-VIP Cloud Provider

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kube-vip/kube-vip-cloud-provider](https://github.com/kube-vip/kube-vip-cloud-provider)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.27.1`, `k8s.io/api v0.37.2`, `spf13/pflag v1.1.0`, `go4.org/netipx`) out-of-tree `loadBalancer`-only bare-metal Kubernetes cloud controller (`main.go`, `pkg/`, `manifest/`, `example/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kube-VIP Cloud Provider** (`kube-vip/kube-vip-cloud-provider`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kube-vip/kube-vip-cloud-provider` | SPDX `Apache-2.0` | release `v0.0.13` | stars `149` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Controller daemon binary (`main.go`) configured via flags and Kubernetes manifests (`manifest/`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | No web UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `149` stars, `33` forks, `11` open issues, and `7` open PRs on `kube-vip/kube-vip-cloud-provider` (`main` branch, HEAD `f71d0ca253` committed `2026-11-18`, pushed `2026-12-28`).
* **Verified releases:** Latest **`v0.0.13`** (`2026-09-28`), after `v0.0.12` (`2025-05-01`), `v0.0.11` (`2025-01-22`), and `v0.0.10` (`2024-06-24`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; note **no root `SECURITY.md`** is present.
* **Decoupled architecture:** Lives independently from the `kube-vip` data-plane daemon so operators assign LoadBalancer IPs cleanly via standard Kubernetes cloud-controller interfaces.

---

## Core Concepts and Technical Mechanisms

* **Out-of-tree `loadBalancer`-only CCM (`main.go`):** Implements strictly the Kubernetes Cloud Controller Manager `loadBalancer` interface for bare-metal clusters without node-lifecycle or route-controller overhead.
* **Decoupled from `kube-vip`:** Separates IP address allocation (`kube-vip-cloud-provider`) from ARP/BGP advertisement (`kube-vip`), keeping responsibilities modular.
* **IP range calculation (`go4.org/netipx`):** Parses and manages IPv4/IPv6 CIDR pools and IP ranges safely using `go4.org/netipx` primitives.
* **Kubernetes API alignment (`k8s.io/api v0.37.2`):** Tracks modern Kubernetes `v0.37.2` API contracts directly inside `go.mod`.
* **Current Go toolchain (`go 1.27.1`):** Builds against `go 1.27.1` to keep stdlib runtime fixes current.
* **CLI flag parsing (`spf13/pflag v1.1.0`):** Configures controller flags cleanly through POSIX-style `spf13/pflag v1.1.0` definitions.
* **Core IPAM packages (`pkg/`):** Encapsulates ConfigMap-backed address pool lookup, lease allocation, and Service status synchronization.
* **`loadBalancerClass` E2E validation (`#131`):** Adds end-to-end tests confirming selective LoadBalancer reconciliation when clusters run multiple controllers via `loadBalancerClass`.
* **Deployment manifests (`manifest/`):** Ships ready-to-apply RBAC, ServiceAccount, and Deployment YAML manifests for bare-metal clusters.
* **Example service specs (`example/`):** Demonstrates pool configuration and `Service` definitions for operator onboarding.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `kube-vip-cloud-provider` strictly as an optional external bare-metal Kubernetes controller **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Svc["Service (type=LoadBalancer)"] --> CCM["kube-vip-cloud-provider (v0.0.13)"]
    Pool["ConfigMap IP Pool (netipx)"] --> CCM
    CCM -->|"Assign IP + loadBalancerClass"| VIP["kube-vip Data Plane (ARP/BGP)"]
    Sharbh["Sharbh / srx-verify (Bare-Metal Interop)"] --> CCM
```

---

## Release Notes and Feature Evolution

* **`v0.0.13` (`2026-09-28`, `main` `f71d0ca253`, pushed `2026-12-28`, `149` stars, `Apache-2.0`):** Latest release pairing `go 1.27.1`, `k8s.io/api v0.37.2`, and `loadBalancerClass` E2E coverage (`#131`).
* **`v0.0.12` (`2025-05-01`):** Previous annual patch milestone following `v0.0.11` (`2025-01-22`).
* **`v0.0.10` (`2024-06-24`):** Earlier baseline release before the `v0.0.11`–`v0.0.13` updates.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `manifest/` RBAC and Deployment YAML, `example/` Service specs, `spf13/pflag` controller flags, and ConfigMap-based IP pool definitions.
* **Selective matching:** Supports `loadBalancerClass` filtering (E2E verified in `#131`) so multiple LoadBalancer controllers can coexist safely.
* **Trust scope:** Writes external IP assignments to `Service` status fields across watched namespaces; limit RBAC strictly to required Service/ConfigMap verbs and pin `v0.0.13+`.
* **Keybindings:** None; Kubernetes controller binary.

---

## Developer Workflow Analysis

1. **Deploy controller:** Apply `manifest/` YAML with pinned `v0.0.13+` image digests to the bare-metal cluster.
2. **Define IP pools:** Create ConfigMaps declaring allowed CIDR ranges parsed via `go4.org/netipx`.
3. **Request LoadBalancer:** Apply a `Service` spec (optionally scoping `loadBalancerClass` per `#131`) using `example/` patterns.
4. **Verify assignment:** Confirm allocated external IPs match `kube-vip` data-plane announcements and log state in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `149` stars, `33` forks, `11` open issues, and `7` open PRs on `kube-vip/kube-vip-cloud-provider` (`Apache-2.0`).
* **IP assignment latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go controller pod).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `kube-vip/kube-vip-cloud-provider`.
* **Missing `SECURITY.md`:** No root `SECURITY.md` file is present in the repository for formal vulnerability disclosure routing.
* **Release cadence:** `v0.0.13` arrived ~17 months after `v0.0.12` (`2025-05-01`), though `go.mod` tracks fresh `go 1.27.1` and `k8s.io/api v0.37.2`.
* **IP pool exhaustion / conflict risk:** Misconfigured overlapping ConfigMap CIDR pools can cause address collisions on flat bare-metal Layer-2 networks.

---

## Architectural Trade-offs and Limitations

* **Minimalist scope:** Implementing only the `loadBalancer` CCM interface keeps code footprint tiny compared to full cloud-provider controllers, but excludes node/route management.
* **Pre-`v1.0` versioning:** Release tags remain on `v0.0.x` (`v0.0.13`), indicating lighter semantic-versioning guarantees than GA cloud controllers.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `go 1.27.1`, `k8s.io v0.37.2`. | No root `SECURITY.md` file. |
| Decoupled `loadBalancer`-only + `#131`. | Slow `v0.0.x` release cadence. |

| Opportunities | Threats |
| :--- | :--- |
| Clean multi-controller `loadBalancerClass`. | Overlapping L2 bare-metal IP pools. |
| Lightweight homelab/edge bare-metal fit. | Competition from MetalLB / Cilium LB-IPAM. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `kube-vip-cloud-provider` strictly as an optional external bare-metal LoadBalancer **`Interop`** controller (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Kube-VIP Cloud Provider (`v0.0.13`) | FRR-K8s (`v0.0.27`) | MCS API (`v0.5.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** (FRR `GPL-2.0+`) | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.1`) | Go (`go 1.26.0`) | Go (`go 1.24.0`) | Pure Rust |
| Primary role | Bare-metal LB IPAM CCM | Shared FRR BGP DaemonSet | Multi-cluster Service CRDs | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; low bare-metal operational footprint compared to managed cloud LoadBalancer charges, requiring manual CIDR pool governance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Exposes `Service` `type=LoadBalancer` cleanly on bare-metal or edge Kubernetes clusters decoupled from `kube-vip`.
* **SRE / operator:** Coexists with multiple LoadBalancer controllers by targeting `loadBalancerClass` (`#131`) safely.
* **Developer:** Deploys homelab and staging apps with standard Kubernetes `Service` manifests (`example/`).
* **Switching costs and lock-in:** Low — uses standard Kubernetes `Service` and ConfigMap resources; migration friction involves re-assigning existing external IP ranges, and churn triggers include slow `v0.0.x` patch releases or moving to BGP-backed Cilium/MetalLB stacks.

---

## STRIDE Threat Model

| Category | Risk in Kube-VIP Cloud Provider (`v0.0.13`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue ARP/LB claiming assigned IP | Pair with scoped `loadBalancerClass` & network policy |
| **Tampering** | Unauthorized ConfigMap IP pool edits | Restrict ConfigMap write RBAC to cluster admins |
| **Repudiation** | Unrecorded IP allocation changes | Log Service status transitions in `srx-verify` |
| **Information Disclosure** | Pool topology exposed via read RBAC | Restrict Service/ConfigMap read access |
| **Denial of Service** | Exhausted IP pool blocks new Services | Alert on pool utilization & audit stale Services |
| **Elevation of Privilege** | Over-scoped CCM cluster role | Trim `manifest/` RBAC strictly to LB/ConfigMap verbs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Overlapping bare-metal CIDR pool | High | Medium | Traffic hijacking / flaky VIPs | IPAM overlap check | Reassign non-overlapping CIDR ranges |
| Pool exhaustion (`Pending` LB) | Medium | Medium | New external Services unreachable | Service event warning | Expand ConfigMap pool or clean unused LBs |
| Missing `SECURITY.md` disclosure path | Low | Low | Delayed vuln reporting | Repo hygiene check | Monitor GitHub tags & commits closely |
| Dual-controller race without class | Medium | Low | Conflicting Service status writes | `loadBalancerClass` audit (`#131`) | Set explicit `loadBalancerClass` on Services |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Homelab, edge, and on-premises Kubernetes teams deploying `kube-vip` on bare metal. |
| **Positioning & Messaging** | Minimalist, decoupled `loadBalancer` Cloud Controller Manager for `kube-vip`. |
| **Distribution & Acquisition Channels** | Distributed via `kube-vip/kube-vip-cloud-provider` (`149` stars), GitHub Releases, and `kube-vip` docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-maintained companion to `kube-vip`. |
| **Sales Motion & Adoption Loop** | Adopted directly alongside `kube-vip` for Layer-2/BGP bare-metal clusters. |
| **Ecosystem, Partnerships & Moats** | Clean `go 1.27.1` / `k8s.io v0.37.2` maintenance and `loadBalancerClass` support. |
| **Retention, Expansion & Risks** | Infrequent `v0.0.x` tags and missing `SECURITY.md` limit strict enterprise adoption. |

### Sharbh Counter-GTM Playbook

* **Zero bare-metal controller bloat:** Keep Kubernetes cloud controllers out of Sharbh's pure-Rust workspace.
* **Hygiene checks:** Pin `v0.0.13+` digests, verify non-overlapping CIDR pools, and flag missing root `SECURITY.md` (`ADR-0008`).
* **Peer alignment:** Sits beside `kube-vip`, `metallb`, and `frr-k8s`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kube-VIP Cloud Provider Effective Today

* Focused **`Apache-2.0`** out-of-tree `loadBalancer`-only controller (`149` stars, `33` forks, `v0.0.13`) decoupled from `kube-vip`, tracking `go 1.27.1` and `k8s.io/api v0.37.2`, using `go4.org/netipx` IP range logic, and E2E-tested for `loadBalancerClass` (`#131`).

### 2. How Sharbh Outperforms or Uses It

* **External bare-metal `Interop`:** Keeps Go cloud-controller pods strictly out-of-process (`ADR-0008`).
* **Config hygiene:** Encourages explicit `loadBalancerClass` scoping and non-overlapping ConfigMap pools in `srx-verify`.
* **Peer alignment:** Complements `frr-k8s` and `cloud-provider-aws` / `cloud-provider-azure` / `cloud-provider-gcp`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Operating bare-metal LoadBalancer pools without conflict checks or `loadBalancerClass` isolation.
* Missing root `SECURITY.md` disclosure policy in infrastructure controllers.
* Shipping long-gap `v0.0.x` releases without automated vulnerability monitoring.

---

## Primary Sources

* [kube-vip/kube-vip-cloud-provider Repository (Apache-2.0)](https://github.com/kube-vip/kube-vip-cloud-provider)
* [Kube-VIP Cloud Provider `v0.0.13` Release Notes](https://github.com/kube-vip/kube-vip-cloud-provider/releases/tag/v0.0.13)

---

## Cross-References

* [FRR-K8s Dossier](../frr-k8s/README.md)
* [Kubernetes Cloud Provider AWS Dossier](../cloud-provider-aws/README.md)
* [MCS API Dossier](../mcs-api/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
