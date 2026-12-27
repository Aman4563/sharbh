# Flannel

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [flannel-io/flannel](https://github.com/flannel-io/flannel) *(alias `coreos/flannel`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes overlay network fabric and CNI backend (`main.go`, `main_test.go`, `cmd/`, `pkg/`, `chart/`, `dist/`, `Documentation/`, `e2e/`, `functional/`, `images/`, `logos/`, `go.mod`, `go.sum`, `Makefile`, `ACTIVITY_SUMMARY_2025.md`, `ADOPTERS.md`, `CLAUDE.md`, `CONTRIBUTING.md`, `DCO`, `GOVERNANCE.md`, `OWNERS`, `README.md`, `ROADMAP.md`, `SECURITY.md`, `code-of-conduct.md`, `.clusterfuzzlite/`, `.trivyignore`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Flannel** (`flannel-io/flannel`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `flannel-io/flannel` | SPDX `Apache-2.0` | release `v0.29.0` | stars `9,590` | pushed `2026-12-21` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships `flanneld` node daemon (`main.go`, `cmd/`) deployed via `chart/` Helm chart and `dist/` manifests. |
| **TUI** | None | Headless Kubernetes overlay network DaemonSet only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `CLAUDE.md` contributor guidance in root. |
| **Web** | None | Docs live inside `Documentation/` Markdown files. |
| **Mobile** | None | Cluster pod-networking infrastructure only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `9,590` stars, `2,877` forks, and `13` open issues on `flannel-io/flannel` (`master` branch).
* **Verified releases:** `v0.29.0` (`2026-12-18`), `v0.28.11` (`2026-11-19`), `v0.28.10` (`2026-10-08`), `v0.28.9` (`2026-08-07`), and `v0.28.8` (`2026-07-22`), pushed `2026-12-21`.
* **Verified org transfer:** Former `coreos/flannel` redirects cleanly to `flannel-io/flannel`.
* **Fuzzing & governance hygiene:** Root ships `.clusterfuzzlite/`, `SECURITY.md`, `GOVERNANCE.md`, `DCO`, `OWNERS`, `ADOPTERS.md`, and `.trivyignore`.

---

## Core Concepts and Technical Mechanisms

* **Simple L3 overlay fabric (`main.go`, `cmd/`, `pkg/`):** Assigns per-node pod subnets across Kubernetes hosts to deliver flat pod-to-pod routing with minimal configuration.
* **Helm & raw manifests (`chart/`, `dist/`):** Distributes ready-to-apply DaemonSet installs compatible with `K3s`, `kubeadm`, and bare-metal clusters.
* **Continuous fuzzing (`.clusterfuzzlite/`):** Hardens packet and subnet parsing paths via automated OSS-Fuzz/ClusterFuzzLite checks.
* **Monthly patch cadence (`v0.29.0`, `v0.28.11`, `v0.28.10`):** Delivers steady security and Go dependency refreshes through December `2026`.
* **Ultra-lean backlog (`13` open issues, `9,590` stars):** Exceptionally clean maintenance posture across nearly 10,000 stars and `2,877` forks.
* **Community governance (`GOVERNANCE.md`, `OWNERS`, `DCO`, `ADOPTERS.md`, `ROADMAP.md`):** Preserves neutral `flannel-io` stewardship after transfer from CoreOS.
* **Security & scan hygiene (`SECURITY.md`, `.trivyignore`):** Publishes root vulnerability reporting instructions and tracked container-scan exceptions.
* **Automated test suites (`main_test.go`, `e2e/`, `functional/`):** Validates backend subnet allocation and cluster connectivity regressions.
* **Container image pipeline (`images/`, `Makefile`, `go.mod`, `go.sum`):** Builds compact cross-platform DaemonSet images cleanly.
* **Activity & contributor context (`ACTIVITY_SUMMARY_2025.md`, `CLAUDE.md`, `Documentation/`):** Documents annual maintenance output and agent-friendly repo guidance.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of kernel overlay interfaces and CNI DaemonSets, and classifies **`Apache-2.0`** `Flannel` strictly as a remote Kubernetes networking **`Interop`** baseline (`ADR-0008`).

```mermaid
flowchart LR
    API["Kubernetes Node CIDRs"] --> Daemon["flanneld DaemonSet (v0.29.0)"]
    Daemon --> Fabric["Host-GW / VXLAN Pod Subnet Fabric"]
    Fabric --> Pods["Cluster Pods (Flat L3)"]
    Peers["Calico / Cilium / K3s (Peers)"] --> Fabric
    Sharbh["Sharbh / srx-verify (CNI Interop)"] --> Daemon
```

---

## Release Notes and Feature Evolution

* **`v0.29.0` (`2026-12-18`, pushed `2026-12-21`, `9,590` stars, `Apache-2.0`):** Fresh minor release following rapid `v0.28.x` patches (`v0.28.11` `2026-11-19`, `v0.28.10` `2026-10-08`).
* **Remarkably quiet backlog (`13` open issues, `2,877` forks):** Signals high operational stability across widespread `K3s` and lab/edge deployments.
* **Continuous fuzzing posture:** Maintains `.clusterfuzzlite/` alongside monthly container refreshes.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `chart/` Helm values, `dist/` manifests, `Documentation/`, `.trivyignore`, `Makefile`, and `go.mod`.
* **Security scope:** Remember that Flannel alone does not enforce Kubernetes `NetworkPolicy` isolation (pair with a policy engine or choose `Calico`/`Cilium` when zero-trust pod segmentation is required), encrypt cross-host traffic separately on untrusted networks, and restrict DaemonSet RBAC tightly.
* **Keybindings:** None; headless Kubernetes CNI DaemonSet.

---

## Developer Workflow Analysis

1. **Assess policy needs:** Confirm whether simple flat routing suffices or if `NetworkPolicy` enforcement (`Calico`/`Cilium`) is required.
2. **Deploy via `chart/` or `dist/`:** Roll out pinned `v0.29.0` manifests matched to cluster pod CIDR ranges.
3. **Verify node connectivity:** Run `e2e/` or smoke tests verifying cross-node pod routing and MTU sizing.
4. **Archive network receipts:** Record pinned `v0.29.0` tags, CIDR plans, and policy-pairing choices inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `9,590` stars, `2,877` forks, and `13` open issues on `flannel-io/flannel` (`Apache-2.0`).
* **VXLAN encapsulation throughput & latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **`flanneld` DaemonSet idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **No built-in `NetworkPolicy` enforcement:** Every pod can talk to every other pod unless paired with an additional policy controller.
* **Privileged host-network DaemonSet:** Requires host networking and subnet route permissions on every Kubernetes node.
* **Unencrypted default overlay risk:** Plain VXLAN or host-gw overlays require separate link encryption over untrusted networks.

---

## Architectural Trade-offs and Limitations

* **Minimalist simplicity vs. full policy/observability:** Much easier to operate and debug (`13` open issues) than `Calico` or `Cilium`, while lacking native L3/L4/L7 network policy enforcement and flow UIs.
* **Overlay portability vs. native BGP:** Works cleanly across simple cloud/edge networks without BGP peering setup.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cluster CNI DaemonSets strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Ultra-mature **`Apache-2.0`** CNI (`9,590` stars, `13` issues). | No built-in `NetworkPolicy` enforcement. |
| Active `v0.29.0`, `.clusterfuzzlite/`, `SECURITY.md`. | Lacks built-in flow observability UIs (`whisker`/`Hubble`). |

| Opportunities | Threats |
| :--- | :--- |
| Default simplicity for `K3s`, homelabs, and simple clusters. | `Cilium` and `Calico` dominate zero-trust production CNIs. |
| Minimal footprint keeps upgrade regressions rare. | Multi-tenant clusters outgrow flat pod networking fast. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Flannel` strictly as a lightweight remote Kubernetes CNI **`Interop`** baseline beside `Calico` and `Cilium` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Flannel (`v0.29.0`) | Calico (`v3.33.1`) | Cilium (Peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (DaemonSet) | Go (monorepo) | Go / eBPF | Pure Rust (`srx-verify`) |
| Primary focus | Flat L3 CNI fabric | CNI + network policy | eBPF CNI + security | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; lowest day-2 ops effort among CNIs for trusted single-tenant clusters.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants a zero-drama flat pod network for dev, edge, or `K3s` clusters with `13` open issues.
* **SRE / operator:** Wants monthly `v0.29.0` patches, `.clusterfuzzlite/` fuzzing, and straightforward `chart/` installs.
* **Developer:** Wants pods across nodes to communicate reliably without complex BGP or eBPF debugging.
* **Switching costs and lock-in:** Low-to-moderate — replacing a CNI on live clusters requires planned node recycling, while pod specs stay standard.

---

## STRIDE Threat Model

| Category | Risk in Flannel (`v0.29.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unencrypted overlay traffic spoofed | Require encrypted underlay/WireGuard on WAN |
| **Tampering** | Compromised node modifies subnet routes | Restrict DaemonSet RBAC and node OS integrity |
| **Repudiation** | Missing pod-level flow audit logs | Pair with external firewall/flow telemetry |
| **Information Disclosure** | Flat network lets compromised pod scan all | Add `NetworkPolicy` engine or use `Calico`/`Cilium` |
| **Denial of Service** | MTU mismatch fragments pod traffic | Validate overlay MTU in `e2e/` preflight checks |
| **Elevation of Privilege** | Privileged `flanneld` pod abused on host | Pin signed `v0.29.0` images and restrict NS |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Missing `NetworkPolicy` isolation | High | High | Flat lateral movement | Security policy audit | Deploy `Calico`/`Cilium` for multi-tenant |
| Overlay MTU blackhole | Medium | Medium | Large HTTP/TLS hangs | `e2e/` connectivity test | Match interface MTU to underlay |
| Stale `.trivyignore` waiver | Low | Low | Missed container CVE | Periodic scan review | Prune obsolete suppressions |
| Backend subnet exhaustion | Medium | Low | Pods fail scheduling | CIDR utilization alert | Expand node pod-CIDR pool |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Edge, lab, `K3s`, and small-team Kubernetes operators favoring simplicity over policy breadth. |
| **Positioning & Messaging** | Markets a simple container network fabric designed for Kubernetes. |
| **Distribution & Acquisition Channels** | Distributed via `flannel-io/flannel` (`9,590` stars), `K3s` defaults, and `chart/`/`dist/`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); zero commercial SaaS lock-in. |
| **Sales Motion & Adoption Loop** | Adopted effortlessly as the default CNI in lightweight distributions and tutorials. |
| **Ecosystem, Partnerships & Moats** | `9,590` stars, `2,877` forks, `K3s` reach, and rock-solid `13`-issue stability. |
| **Retention, Expansion & Risks** | Regulated multi-tenant teams migrate to `Calico` or `Cilium` for zero-trust policies. |

### Sharbh Counter-GTM Playbook

* **Zero local CNI bloat:** Keep developer workstations free of overlay network daemons.
* **Clean remote `Interop`:** Document flat-network limits clearly inside `srx-verify` (`ADR-0008`).
* **Zero-trust honesty:** Recommend `Calico` or `Cilium` whenever tenant `NetworkPolicy` is mandatory.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Flannel Effective Today

* Provides the simplest battle-tested **`Apache-2.0`** Kubernetes overlay CNI (`9,590` stars, `13` open issues) with active `v0.29.0` releases, `.clusterfuzzlite/`, and `SECURITY.md`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps Kubernetes CNI DaemonSets strictly out-of-process (`ADR-0008`).
* **Policy-gap disclosure:** Records whether a target cluster lacks `NetworkPolicy` enforcement inside `srx-verify`.
* **Peer alignment:** Sits beside `Calico` and `Cilium` dossiers in Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Assuming flat pod-to-pod networking provides multi-tenant security isolation.
* Running unencrypted overlays across untrusted public or cross-site networks.
* Coupling local developer ADE workflows to Linux host-network DaemonSets.

---

## Primary Sources

* [flannel-io/flannel Repository (Apache-2.0)](https://github.com/flannel-io/flannel)
* [Flannel `v0.29.0` Release Notes](https://github.com/flannel-io/flannel/releases/tag/v0.29.0)
* [Flannel `LICENSE` (Apache-2.0)](https://github.com/flannel-io/flannel/blob/master/LICENSE)
* [Flannel `SECURITY.md`](https://github.com/flannel-io/flannel/blob/master/SECURITY.md)

---

## Cross-References

* [Calico Dossier](../calico/README.md)
* [K3s / kind / Cilium / Tetragon / Prometheus Dossier](../k3s-kind-cilium-tetragon-prometheus/README.md)
* [Antrea Dossier](../antrea/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
