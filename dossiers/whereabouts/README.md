# Whereabouts

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [k8snetworkplumbingwg/whereabouts](https://github.com/k8snetworkplumbingwg/whereabouts)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** cluster-wide CNI IPAM plugin and DaemonSet (`cmd/`, `pkg/`, `deployment/`, `doc/`, `e2e/`, `hack/`, `script/`, `yamls/`, `Dockerfile`, `Dockerfile.arm64`, `NOTICE`, `CLAUDE.md`, `tools.go`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Whereabouts** (`k8snetworkplumbingwg/whereabouts`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `k8snetworkplumbingwg/whereabouts` | SPDX `Apache-2.0` | release `v0.9.4` | stars `407` | pushed `2026-12-21` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Node-level CNI IPAM plugin binary and DaemonSet (`cmd/`, `deployment/`); no developer CLI. |
| **TUI** | None | Headless Kubernetes IPAM plugin only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster CNI IPAM plugin; no bundled IDE extension. |
| **Web** | None | Docs maintained under `doc/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `407` stars, `173` forks, and `17` open issues on `k8snetworkplumbingwg/whereabouts` (`master` branch).
* **Verified releases:** `v0.9.4` (`2026-06-03`), `v0.9.3` (`2026-02-19`), `v0.9.2` (`2025-07-24`), `v0.9.1` (`2025-06-30`), and `v0.8.1` (`2025-04-01`), pushed `2026-12-21` (**~6.5-month tag gap since `v0.9.4`**).
* **Container & repo hygiene:** Ships `Dockerfile`, `Dockerfile.arm64`, `NOTICE`, `CLAUDE.md`, `tools.go`, `yamls/`, `deployment/`, and `e2e/`.
* **Security reporting note:** **No root `SECURITY.md` observed and `securityPolicyUrl: null`**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Cluster-wide dynamic IPAM (`cmd/`, `pkg/`):** Assigns non-overlapping secondary IP addresses across Kubernetes nodes using Kubernetes CRDs instead of node-local `host-local` pools.
* **DaemonSet & manifest deployment (`deployment/`, `yamls/`):** Installs the IPAM binary onto cluster nodes alongside `multus` and `cni-plugins`.
* **Multi-arch builds (`Dockerfile`, `Dockerfile.arm64`):** Supports both x86_64 and ARM64 Kubernetes worker nodes.
* **Pre-1.0 cadence & tag lag (`v0.9.4`, pushed `2026-12-21`):** ~6.5 months elapsed between `v0.9.4` (`2026-06-03`) and ongoing December commits.
* **Compact open backlog (`17` open issues across `407` stars):** Focused scope backed by `173` forks under `k8snetworkplumbingwg`.
* **End-to-end verification (`e2e/`, `script/`, `hack/`):** Tests multi-node secondary interface IP allocation and leak recovery.
* **Notice & agent docs (`NOTICE`, `CLAUDE.md`, `doc/`):** Preserves **`Apache-2.0`** attribution and contributor guidance.
* **Missing security metadata:** No root `SECURITY.md` observed and `securityPolicyUrl: null`.
* **Complements `multus` & `cni-plugins`:** Commonly paired with `multus` `NetworkAttachmentDefinition` objects and `macvlan`/`ipvlan` plugins from `cni-plugins`.
* **Privileged node DaemonSet boundary:** Writes directly into host CNI binary directories and holds cluster IP-pool CRD permissions.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Whereabouts` strictly as an optional remote node-IPAM **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Multus["multus Meta-CNI"] --> WB["whereabouts IPAM (v0.9.4)"]
    WB --> CRD["IPPool CRDs (K8s API)"]
    CNI["cni-plugins (macvlan / ipvlan)"] --> Multus
    Arm["x86_64 & ARM64 Nodes"] --> WB
    Sharbh["Sharbh / srx-verify (IPAM Interop)"] --> WB
```

---

## Release Notes and Feature Evolution

* **`v0.9.4` (`2026-06-03`, pushed `2026-12-21`, `407` stars, `Apache-2.0`):** Latest patch after `v0.9.3` (`2026-02-19`), `v0.9.2` (`2025-07-24`), `v0.9.1` (`2025-06-30`), and `v0.8.1` (`2025-04-01`).
* **Tag-gap disclosure:** Approximately 6.5 months since `v0.9.4` despite commits landing `2026-12-21`.
* **Pre-1.0 stability:** Approaches `v1.0` with a manageable `17`-issue queue.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deployment/`, `yamls/`, `doc/`, `Dockerfile.arm64`, and `NetworkAttachmentDefinition` JSON specs.
* **Security scope:** Restrict access to cluster-wide `IPPool` CRDs, lock down node CNI binary directories as root-only writable, pin `v0.9.4` image digests, and note **no root `SECURITY.md` and `securityPolicyUrl: null`**.
* **Keybindings:** None; headless node CNI IPAM plugin.

---

## Developer Workflow Analysis

1. **Pin DaemonSet digest (`v0.9.4`):** Lock x86_64 / ARM64 image digests alongside matching `multus` releases.
2. **Define bounded IP pools:** Carve dedicated non-overlapping CIDRs for secondary pod interfaces.
3. **Verify leak cleanup:** Confirm deleted pods release IP allocations inside `IPPool` CRDs (`e2e/`).
4. **Archive receipts:** Store `v0.9.4` pins and CIDR specs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `407` stars, `173` forks, and `17` open issues on `k8snetworkplumbingwg/whereabouts` (`Apache-2.0`).
* **IP allocation latency & API load:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (remote node-level Go DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `k8snetworkplumbingwg/whereabouts`.
* **No root `SECURITY.md` and `securityPolicyUrl: null`:** Missing repo-level disclosure pointer despite privileged node DaemonSet placement.
* **Tag gap (`~6.5` months):** Commits pushed through `2026-12-21` are not yet tagged beyond `v0.9.4` (`2026-06-03`).
* **IP leak & etcd contention risk:** Stale allocations or rapid pod churn across large clusters can exhaust pools or add Kubernetes API load.

---

## Architectural Trade-offs and Limitations

* **Cluster-wide `whereabouts` vs. `host-local`:** Eliminates duplicate secondary IPs across multi-node clusters without manual per-node subnet carving, adding CRD/etcd coordination overhead.
* **Go DaemonSet vs. pure Rust:** Standard `k8snetworkplumbingwg` runtime, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps node IPAM plugins strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v0.9.4`, `17` issues, zero CVEs. | No root `SECURITY.md` & `securityPolicyUrl: null`. |
| Multi-arch (`Dockerfile.arm64`), pairs with `multus`. | ~6.5-month tag gap; privileged DaemonSet. |

| Opportunities | Threats |
| :--- | :--- |
| Simplifies secondary-network IPAM in K8s. | High pod churn stresses CRD-backed IP pools. |
| Active commits through `2026-12-21`. | Full CNIs (`cilium`) cover single-network cases. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Whereabouts` strictly as an optional remote node-IPAM **`Interop`** target beside `multus` and `cni-plugins` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | whereabouts (`v0.9.4`) | multus | cni-plugins (`v1.10.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (DaemonSet + CNI) | Go (Meta-CNI) | Go (CNI bins) | Pure Rust (`srx-verify`) |
| Primary role | Cluster-wide IPAM | Multi-network CNI | Base pod plumbing | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund secondary-network CIDR hygiene, DaemonSet upgrades, and IP-leak monitoring.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants non-overlapping cluster-wide IP allocation for `multus` secondary interfaces (`v0.9.4`).
* **SRE / operator:** Wants clean multi-arch DaemonSets (`Dockerfile.arm64`) with reliable stale-IP reconciliation.
* **Developer:** Relies indirectly on assigned secondary pod IPs for specialized telecom or bare-metal workloads.
* **Switching costs and lock-in:** Low — implements the open CNI IPAM plugin contract using standard Kubernetes CRDs.

---

## STRIDE Threat Model

| Category | Risk in whereabouts (`v0.9.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue pod claims foreign IP | Restrict `IPPool` CRD write RBAC |
| **Tampering** | Writable host CNI dir swaps binary | Enforce immutable root-owned node mounts |
| **Repudiation** | Missing audit of pool allocations | Log CIDR specs & `v0.9.4` in `srx-verify` |
| **Information Disclosure** | Pool CRDs leak internal subnet map | Scope read RBAC to network admins |
| **Denial of Service** | Leaked IPs exhaust CIDR range | Monitor pool utilization & reconcile |
| **Elevation of Privilege** | Privileged DaemonSet escape risk | Minimize DaemonSet caps & scan images |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| IP pool exhaustion | High | Medium | Pods stuck `ContainerCreating` | CNI allocation error | Reconcile stale leases / expand |
| CRD API contention | Medium | Medium | Slow pod startup at scale | API latency metric | Throttle churn / segment pools |
| Stale `v0.9.4` tag lag | Low | Medium | Delayed fixes (`~6.5` mo) | Release watch check | Monitor `master` & CVE scans |
| Missing `SECURITY.md` | Low | Medium | Delayed vuln contact | Policy audit | Escalate via org maintainers |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Telco, edge, and bare-metal Kubernetes teams running multi-homed pods via `multus`. |
| **Positioning & Messaging** | Cluster-wide CNI IPAM plugin assigning non-overlapping IP addresses dynamically. |
| **Distribution & Acquisition Channels** | Distributed via `k8snetworkplumbingwg/whereabouts` (`407` stars) and `multus` guides. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community `k8snetworkplumbingwg` stewardship. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from operators configuring `multus` secondary networks. |
| **Ecosystem, Partnerships & Moats** | `Dockerfile.arm64`, `173` forks, `17` issues, tight `multus` alignment. |
| **Retention, Expansion & Risks** | Niche multi-homed scope, ~6.5-month tag lag, and missing `SECURITY.md`. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave IPAM DaemonSets external.
* **Digest-pinned `Interop`:** Record `v0.9.4` tags and pool specs inside `srx-verify` (`ADR-0008`).
* **Least-privilege nodes:** Restrict host CNI mounts and `IPPool` RBAC strictly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Whereabouts Effective Today

* Provides an **`Apache-2.0`** cluster-wide CNI IPAM plugin (`v0.9.4`, `407` stars, `173` forks, `17` issues) with `Dockerfile.arm64`, `NOTICE`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps privileged node IPAM plugins strictly out-of-process (`ADR-0008`).
* **Pool receipts:** Tracks `v0.9.4` pins and CIDR allocations inside `srx-verify`.
* **Peer alignment:** Sits beside `multus` and `cni-plugins` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Omitting a root `SECURITY.md` or `securityPolicyUrl` on privileged node DaemonSet repos.
* Running unmonitored CRD-backed IP pools without stale-lease alerts.
* Embedding Go CNI IPAM plugins inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [k8snetworkplumbingwg/whereabouts Repository (Apache-2.0)](https://github.com/k8snetworkplumbingwg/whereabouts)
* [Whereabouts `v0.9.4` Release Notes](https://github.com/k8snetworkplumbingwg/whereabouts/releases/tag/v0.9.4)
* [Whereabouts `LICENSE` (Apache-2.0)](https://github.com/k8snetworkplumbingwg/whereabouts/blob/master/LICENSE)

---

## Cross-References

* [Multus Dossier](../multus/README.md)
* [CNI Plugins Dossier](../cni-plugins/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
