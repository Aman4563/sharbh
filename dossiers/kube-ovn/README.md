# Kube-OVN

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubeovn/kube-ovn](https://github.com/kubeovn/kube-ovn) *(`kube-ovn.io`, alias `alauda/kube-ovn`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes CNI built on OVN and Open vSwitch (`cmd/`, `pkg/`, `charts/`, `dist/`, `docs/`, `fastpath/`, `hack/`, `makefiles/`, `mocks/`, `talos/`, `test/`, `versions/`, `yamls/`, `SECURITY.md`, `GOVERNANCE.md`, `MAINTAINERS`, `USERS.md`, `NEXT.md`, `VERSION`, `.trivyignore`, `renovate.json`, `AGENTS.md`, `CLAUDE.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kube-OVN** (`kubeovn/kube-ovn`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubeovn/kube-ovn` | SPDX `Apache-2.0` | release `v1.17.5` | stars `2,431` | pushed `2026-12-26` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships controller, CNI, and helper binaries under `cmd/` plus manifests in `yamls/` and `charts/`. |
| **TUI** | None | Headless Kubernetes CNI control plane and CLI workflow only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `AGENTS.md` and `CLAUDE.md` contributor guidance in root. |
| **Web** | None | Documentation hosted at `kube-ovn.io` (`docs/`). |
| **Mobile** | None | Cluster virtual-networking CNI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,431` stars, `581` forks, and `39` open issues on `kubeovn/kube-ovn` (`master` branch).
* **Verified triple-track releases:** `v1.17.5` (`2026-12-19`), `v1.17.4` (`2026-12-11`), `v1.16.23` (`2026-12-11`), and `v1.15.38` (`2026-12-11`), pushed `2026-12-26`.
* **Tiny open-issue backlog:** Only `39` open issues across `2,431` stars reflects unusually tight maintainer triage.
* **Agent & distro files:** Includes `talos/`, `fastpath/`, `mocks/`, `versions/`, `.trivyignore`, `renovate.json`, `AGENTS.md`, and `CLAUDE.md`.

---

## Core Concepts and Technical Mechanisms

* **OVN/OVS virtual networking:** Brings SDN-style logical switches, routers, and subnets into Kubernetes on top of OVN and Open vSwitch.
* **Control and agent binaries (`cmd/`, `pkg/`):** Separates centralized OVN northbound synchronization from per-node CNI enforcement.
* **Triple-branch patch discipline (`v1.17.x`, `v1.16.x`, `v1.15.x`):** Sustains very deep patch queues (`v1.17.5`, `v1.16.23`, `v1.15.38`).
* **Dataplane acceleration (`fastpath/`):** Houses optional kernel fastpath components alongside standard OVS packet handling.
* **Immutable OS integration (`talos/`):** Tracks dedicated Talos Linux packaging/manifest support inside the main repository.
* **Deployment formats (`charts/`, `yamls/`, `dist/`):** Distributes Helm charts, raw YAML manifests, and release artifacts for varied cluster installers.
* **Automated dependency hygiene (`renovate.json`, `.trivyignore`):** Automates upstream update PRs and documents explicit Trivy vulnerability ignores.
* **Governance and adopters (`GOVERNANCE.md`, `MAINTAINERS`, `USERS.md`):** Publishes neutral project governance, maintainer roster, and production adopter list.
* **Planning & version tracking (`NEXT.md`, `VERSION`, `versions/`):** Documents upcoming milestones and supported release matrix clearly.
* **Testability (`mocks/`, `test/`, `makefiles/`, `hack/`):** Ships mock packages and multi-version test automation to protect triple-branch stability.
* **Why Sharbh uses it as Interop:** Sharbh keeps developer machines free of privileged OVN/OVS daemons, and targets **`Apache-2.0`** `Kube-OVN` strictly as a remote cluster networking **`Interop`** option (`ADR-0008`).

```mermaid
flowchart LR
    Subnets["Kubernetes Subnets / Policies"] --> Ctrl["Kube-OVN Controller (v1.17.5)"]
    Talos["charts/ / yamls/ / talos/"] --> Ctrl
    Ctrl --> OVN["OVN & OVS (with fastpath/)"]
    OVN --> Pods["Cluster Pods & VMs"]
    Sharbh["Sharbh / srx-verify (Remote Cluster Interop)"] --> Ctrl
```

---

## Release Notes and Feature Evolution

* **`v1.17.5` (`2026-12-19`, pushed `2026-12-26`, `2,431` stars, `Apache-2.0`):** Fast patch cadence following `v1.17.4` (`2026-12-11`).
* **Deep LTS patch queues (`2026-12-11`):** Parallel releases `v1.16.23` and `v1.15.38` show mature multi-year branch support.
* **Exceptionally low backlog (`39` open issues, `581` forks):** High responsiveness alongside `renovate.json` and `GOVERNANCE.md`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/` Helm values, `yamls/` manifests, `talos/` assets, `versions/` matrix, `renovate.json`, and `.trivyignore`.
* **Security scope:** Restrict OVN/OVS control-plane access to platform operators, audit every entry in `.trivyignore` before upgrades, keep `fastpath/` kernel modules strictly scoped to dedicated cluster nodes, and never install host OVN daemons on developer laptops.
* **Keybindings:** None; headless Kubernetes CNI control plane and CLI workflow.

---

## Developer Workflow Analysis

1. **Check compatibility matrix:** Inspect `versions/` and `talos/` assets to align Kube-OVN with the target cluster OS and Kubernetes version.
2. **Audit ignores:** Review `.trivyignore` alongside current container image scan reports before promoting a release.
3. **Stage network upgrades:** Roll `v1.17.x`, `v1.16.x`, or `v1.15.x` updates across canary nodes before production promotion.
4. **Archive verification receipts:** Store version tags and subnet connectivity checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,431` stars, `581` forks, and `39` open issues on `kubeovn/kube-ovn` (`Apache-2.0`).
* **OVN rule-sync latency & `fastpath/` throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller/agent idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `SECURITY.md`, `.trivyignore`, and NVD for current CVEs (no CVEs invented).
* **Centralized OVN database risk:** OVN northbound/southbound database outages or corruption affect cluster-wide pod networking simultaneously.
* **Kernel `fastpath/` surface:** Optional kernel modules expand the host trusted computing base compared with userspace-only tooling.
* **Suppressed CVE drift:** `.trivyignore` entries must be re-evaluated periodically so accepted exceptions do not go stale.

---

## Architectural Trade-offs and Limitations

* **OVN SDN richness vs. simplicity:** Provides virtual routers, subnets, and VPC-style isolation that simpler CNIs omit, yet introduces OVN DB operations.
* **`Kube-OVN` vs. `Antrea`:** Both build on **`Apache-2.0`** OVS ecosystems; Kube-OVN adds full OVN control-plane abstractions while Antrea programs OVS flows more directly.
* **External `Interop` vs. embedded CNI:** Sharbh keeps cluster SDN stacks strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`** SDN CNI (`2,431` stars) with only `39` open issues. | OVN DB + optional `fastpath/` raises ops complexity. |
| Deep patch tracks (`v1.17.5`, `v1.16.23`, `v1.15.38`) and `talos/`. | Smaller Western mindshare than `Cilium`. |

| Opportunities | Threats |
| :--- | :--- |
| Appeals to private-cloud and VM-plus-pod Kubernetes operators. | eBPF CNIs (`Cilium`) dominate greenfield cloud-native stacks. |
| Former `alauda/kube-ovn` now sits under neutral `kubeovn`. | `Antrea` competes for OVS-focused Kubernetes teams. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kube-OVN` as an optional private-cloud SDN **`Interop`** target beside `Antrea` and `Cilium` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Kube-OVN (`v1.17.5`) | Antrea (`v2.8.0`) | Cilium (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | Permissive OSS | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go + OVN / OVS | Go + Open vSwitch | Go + eBPF | Pure Rust (`srx-verify`) |
| Primary focus | OVN virtual net CNI | OVS K8s CNI | eBPF K8s CNI | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund cluster compute overhead, OVN DB HA backups, and network SRE staff.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants VPC-like subnets, static routes, and OVN virtual networking inside Kubernetes and `talos/` clusters.
* **SRE / operator:** Wants ultra-responsive maintenance (`39` open issues) and long patch tails (`v1.15.38`, `v1.16.23`, `v1.17.5`).
* **Developer:** Wants stable pod networking and isolated tenant subnets without configuring OVN northbound tables manually.
* **Switching costs and lock-in:** High — subnet CRDs and OVN-backed IPAM tie cluster workloads deeply to the CNI layer.

---

## STRIDE Threat Model

| Category | Risk in Kube-OVN (`v1.17.5`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue node joins OVN southbound channel | Secure OVN DB links with mutual TLS |
| **Tampering** | Unauthorized edit to subnet or ACL CRDs | Store `yamls/` and `charts/` in signed Git repos |
| **Repudiation** | Missing record of ACL or route changes | Archive cluster audit logs append-only |
| **Information Disclosure** | Overly broad cross-subnet routing leaks data | Isolate tenant subnets with explicit ACLs |
| **Denial of Service** | OVN DB outage breaks new pod scheduling | Deploy HA OVN DB quorum with backup tests |
| **Elevation of Privilege** | Compromised `fastpath/` or privileged CNI pod | Minimize optional kernel modules and scan images |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| OVN DB split-brain or crash | High | Low | Cluster-wide net control stall | OVN quorum health alert | Restore HA leader or snapshot backup |
| Upgrade mismatch on `talos/` | High | Medium | Node net outage | Canary rollout alert | Roll back using `versions/` compatibility matrix |
| Stale `.trivyignore` entry | Medium | Medium | Unnoticed image vuln | Periodic scan review | Patch image and remove obsolete ignore |
| Subnet IP exhaustion | Medium | Medium | Pods stuck pending | IPAM usage alert | Expand subnet pool under Git change control |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Private-cloud, telco, bare-metal, and VM-converged Kubernetes platform teams. |
| **Positioning & Messaging** | Markets enterprise-grade OVN virtual networking for Kubernetes (`kube-ovn.io`). |
| **Distribution & Acquisition Channels** | Distributed via `kubeovn/kube-ovn` (`2,431` stars), `charts/`, `yamls/`, and `dist/`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); enterprise integrators sell commercial support. |
| **Sales Motion & Adoption Loop** | Wins teams needing subnet/VPC semantics and deep LTS patch trains (`v1.15.38`). |
| **Ecosystem, Partnerships & Moats** | `581` forks, `39` open issues, `USERS.md`, `talos/`, and `fastpath/` assets. |
| **Retention, Expansion & Risks** | OVN DB operations and `Cilium` momentum constrain broad greenfield adoption. |

### Sharbh Counter-GTM Playbook

* **Zero local SDN agents:** Keep developer workstations free of OVN/OVS daemons.
* **Clean remote `Interop`:** Record remote CNI posture cleanly without embedding Go networking stacks (`ADR-0008`).
* **Transparent peer comparisons:** Map `Kube-OVN`, `Antrea`, `Cilium`, and `Multus` objectively.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kube-OVN Effective Today

* Provides disciplined **`Apache-2.0`** OVN virtual networking (`2,431` stars, `39` open issues) with deep patch tracks (`v1.17.5`, `v1.16.23`, `v1.15.38`), `talos/` assets, and `fastpath/` options.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps cluster CNI and OVN DB operations strictly out-of-process (`ADR-0008`).
* **Evidence hygiene:** Tracks version tags, `.trivyignore` reviews, and subnet smoke checks inside `srx-verify`.
* **Complementary layering:** Pairs beside `Antrea`, `Cilium`, `Multus`, and `Tinkerbell` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Attaching privileged OVN/OVS daemons or kernel modules to developer laptops.
* Leaving OVN DB quorum recovery untested before production upgrades.
* Carrying permanent unreviewed `.trivyignore` exceptions across releases.

---

## Primary Sources

* [kubeovn/kube-ovn Repository (Apache-2.0)](https://github.com/kubeovn/kube-ovn)
* [Kube-OVN Official Site](https://kube-ovn.io)
* [Kube-OVN `v1.17.5` Release Notes](https://github.com/kubeovn/kube-ovn/releases/tag/v1.17.5)
* [Kube-OVN `LICENSE` (Apache-2.0)](https://github.com/kubeovn/kube-ovn/blob/master/LICENSE)
* [Kube-OVN `SECURITY.md`](https://github.com/kubeovn/kube-ovn/blob/master/SECURITY.md)

---

## Cross-References

* [Antrea Dossier](../antrea/README.md)
* [Cilium Dossier](../cilium/README.md)
* [Multus Dossier](../multus/README.md)
* [Tinkerbell Dossier](../tinkerbell/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
