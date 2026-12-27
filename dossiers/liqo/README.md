# Liqo

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [liqotech/liqo](https://github.com/liqotech/liqo) *(`liqo.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes multi-cluster peering and virtual-node framework (`apis/`, `build/`, `cmd/`, `deployments/`, `docs/`, `examples/`, `hack/`, `internal/`, `pkg/`, `test/`, `go.mod`, `go.sum`, `Makefile`, `ADOPTERS.md`, `CODE_OF_CONDUCT.md`, `COMMUNITY.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `README.md`, `ROADMAP.md`, `SECURITY.md`, `.devcontainer/`, `.gitguardian.yml`, `.golangci.yml`, `.krew.yaml`, `.markdownlint.yml`, `.pre-commit-config.yaml`, `.readthedocs.yaml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Liqo** (`liqotech/liqo`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `liqotech/liqo` | SPDX `Apache-2.0` | release `v1.3.0` | stars `1,509` | pushed `2026-12-21` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `liqoctl` CLI (`cmd/`, `.krew.yaml`) alongside cluster `deployments/` manifests. |
| **TUI** | None | Headless Kubernetes multi-cluster peering controllers and CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `.devcontainer/` contributor setup alongside `.pre-commit-config.yaml`. |
| **Web** | None | Documentation hosted at `liqo.io` (`docs/`, `.readthedocs.yaml`). |
| **Mobile** | None | Multi-cluster Kubernetes networking/offloading only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,509` stars, `172` forks, and `68` open issues on `liqotech/liqo` (`master` branch).
* **Verified releases:** `v1.3.0` (`2026-10-30`), `v1.2.0` (`2026-07-03`), `v1.1.2` (`2026-03-03`), `v1.1.1` (`2026-02-17`), and `v1.1.0` (`2026-02-17`), pushed `2026-12-21`.
* **Krew plugin distribution:** Ships `.krew.yaml` for installing `liqoctl` via `kubectl krew`.
* **Governance & security hygiene:** Root tracks `ADOPTERS.md`, `COMMUNITY.md`, `GOVERNANCE.md`, `ROADMAP.md`, `SECURITY.md`, and `.gitguardian.yml`.

---

## Core Concepts and Technical Mechanisms

* **Dynamic cluster peering (`apis/`, `pkg/`, `internal/`):** Connects independent Kubernetes clusters through declarative peering resources and virtual-node abstractions.
* **Krew-packaged CLI (`cmd/`, `.krew.yaml`):** Simplifies peering setup, status checks, and troubleshooting directly from `kubectl`.
* **Deployment manifests (`deployments/`, `build/`):** Packages multi-cluster controller deployments and container build recipes in-tree.
* **Regular minor cadence (`v1.3.0`, `v1.2.0`, `v1.1.2`):** Ships steady quarterly/four-month feature releases with active patches through `2026-12-21`.
* **Clean backlog (`68` open issues, `1,509` stars):** Focused issue load signals healthy maintenance discipline.
* **Secret-scanning hygiene (`.gitguardian.yml`):** Guards commits against accidental credential leaks in multi-cluster manifests.
* **Community & adopter docs (`ADOPTERS.md`, `COMMUNITY.md`, `GOVERNANCE.md`, `ROADMAP.md`):** Documents transparent open-source stewardship.
* **Security reporting (`SECURITY.md`):** Publishes root vulnerability disclosure procedures for peering and transport flaws.
* **Reference examples (`examples/`, `docs/`, `.readthedocs.yaml`):** Demonstrates multi-cluster offloading and networking patterns clearly.
* **Lint & test pipeline (`test/`, `hack/`, `.golangci.yml`, `.markdownlint.yml`):** Checks Go modules (`go.mod`, `go.sum`) and docs consistency automatically.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of cross-cluster peering daemons and VPN gateways, and classifies **`Apache-2.0`** `Liqo` strictly as an optional remote multi-cluster **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CLI["liqoctl CLI (.krew.yaml)"] --> Home["Home K8s Cluster (v1.3.0)"]
    Home --> Peer["Remote Peered K8s Cluster"]
    Sub["Submariner / Karmada / Skupper (Peers)"] --> Peer
    Sharbh["Sharbh / srx-verify (Multi-Cluster Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v1.3.0` (`2026-10-30`, pushed `2026-12-21`, `1,509` stars, `Apache-2.0`):** Latest minor release after `v1.2.0` (`2026-07-03`) and `v1.1.2` (`2026-03-03`).
* **Steady 2026 velocity:** Five tagged releases across `2026` with ongoing `master` activity into late December.
* **Healthy ratio (`68` open issues, `172` forks):** Manageable operational footprint relative to heavier federation platforms.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deployments/`, `examples/`, `.krew.yaml`, `.gitguardian.yml`, `Makefile`, and `go.mod`.
* **Security scope:** Restrict peering credentials and RBAC strictly to offloaded namespaces, rotate cross-cluster authentication tokens regularly, encrypt cross-cluster links with mutual TLS, and treat remote peered clusters as distinct trust domains.
* **Keybindings:** None; headless controllers and `liqoctl` CLI.

---

## Developer Workflow Analysis

1. **Install `liqoctl`:** Deploy the pinned `v1.3.0` CLI plugin via `.krew.yaml` or release binary.
2. **Establish scoped peering:** Peer home and remote clusters with explicit namespace quotas and minimal RBAC.
3. **Offload test workloads:** Schedule target namespaces across virtual nodes using `examples/` manifests.
4. **Archive peering receipts:** Record pinned `v1.3.0` tags, trust-domain boundaries, and teardown checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,509` stars, `172` forks, and `68` open issues on `liqotech/liqo` (`Apache-2.0`).
* **Cross-cluster pod scheduling & WAN throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller & gateway idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Cross-cluster trust boundary:** Misconfigured peering lets a compromised remote cluster affect home-cluster scheduling or read shared resources.
* **Network-overlay complexity:** Overlapping pod/service CIDRs across clouds require careful NAT/gateway configuration.
* **Smaller maintainer pool (`172` forks):** Narrower contributor base than `Karmada` or `Submariner` demands clear exit planning.

---

## Architectural Trade-offs and Limitations

* **Virtual-node offloading vs. federation API:** Presents remote clusters as standard nodes inside one control plane, contrasting with `Karmada`'s multi-cluster propagation model and `Skupper`'s Layer-7 service network.
* **Dynamic peering vs. operational simplicity:** Great for bursty multi-cloud capacity, heavier than single-cluster autoscaling.
* **External `Interop` vs. embedded runtime:** Sharbh keeps multi-cluster peering daemons strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Active **`Apache-2.0`** peering (`v1.3.0`, `1,509` stars, `68` issues). | Smaller ecosystem (`172` forks) than `Karmada`/`Submariner`. |
| `SECURITY.md`, `.gitguardian.yml`, and `.krew.yaml` CLI UX. | Cross-cluster trust and CIDR planning add ops risk. |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for bursting workloads across hybrid K8s. | `Karmada`, `Submariner`, and `Skupper` compete closely. |
| Steady quarterly cadence builds operator confidence. | Cloud-vendor managed multi-cluster simplifies overlap. |

* **Strategic takeaway:** Classify **`Apache-2.0`** `Liqo` as an optional remote multi-cluster **`Interop`** option beside `Karmada`, `Submariner`, and `Skupper` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Liqo (`v1.3.0`) | Skupper (`2.2.5`) | Submariner (Peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI + ctrl) | Go (L7 VAN) | Go (L3 gateway) | Pure Rust (`srx-verify`) |
| Primary focus | Virtual-node peering | L7 service network | L3 cluster interconnect | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund cross-cloud egress, gateway nodes, mTLS PKI, and peering-policy governance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants dynamic multi-cluster capacity offloading exposed as virtual Kubernetes nodes via `liqoctl`.
* **SRE / operator:** Wants explicit peering lifecycles, `.gitguardian.yml` secret guards, and `SECURITY.md` governance.
* **Developer:** Wants workloads scheduled across peered clusters without rewriting standard pod manifests.
* **Switching costs and lock-in:** Moderate — workloads remain standard Kubernetes specs, while peering and virtual-node topology configs are Liqo-specific.

---

## STRIDE Threat Model

| Category | Risk in Liqo (`v1.3.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthorized cluster joins peering | Require mutual TLS and short-lived tokens |
| **Tampering** | Peered control plane mutates specs | Restrict remote RBAC to offloaded namespaces |
| **Repudiation** | Offloaded pod lacks origin cluster log | Tag and export signed multi-cluster audits |
| **Information Disclosure** | Cross-cluster secret leaks to remote | Block unintended secret reflection per policy |
| **Denial of Service** | Remote WAN flap triggers reschedule storm | Set backoff, quotas, and taint guards |
| **Elevation of Privilege** | Broad peering role exposes home API | Enforce strict least-privilege RBAC |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Cross-cluster WAN loss | Medium | Medium | Unreachable offloaded pods | Virtual-node alert | Drain/reschedule on healthy cluster |
| CIDR overlap collision | High | Medium | Broken pod connectivity | Preflight check | Adjust pool NAT/CIDR mappings |
| Over-broad peering RBAC | High | Low | Home-cluster API exposure | RBAC audit | Revoke peering and tighten roles |
| Token leak in YAML | High | Low | Rogue peer attempt | `.gitguardian.yml` scan | Rotate tokens and re-peer |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Hybrid-cloud, telco, and research teams sharing compute across multiple Kubernetes clusters. |
| **Positioning & Messaging** | Markets dynamic, seamless Kubernetes multi-cluster topologies (`liqo.io`). |
| **Distribution & Acquisition Channels** | Distributed via `liqotech/liqo` (`1,509` stars), `.krew.yaml` (`liqoctl`), and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); enterprise services layer on top of open tooling. |
| **Sales Motion & Adoption Loop** | Adopted when teams need elastic cross-cluster scheduling without full federation rework. |
| **Ecosystem, Partnerships & Moats** | `ADOPTERS.md`, active `v1.3.0` cadence, and Kubernetes-native virtual-node UX. |
| **Retention, Expansion & Risks** | Overlaps with `Karmada`, `Submariner`, and `Skupper` across narrower adoption base. |

### Sharbh Counter-GTM Playbook

* **Zero local peering bloat:** Keep developer machines free of cross-cluster gateway daemons.
* **Clean remote `Interop`:** Document pinned `v1.3.0` peering boundaries inside `srx-verify` (`ADR-0008`).
* **Least-privilege peering:** Disallow broad secret reflection across untrusted clusters.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Liqo Effective Today

* Offers active **`Apache-2.0`** virtual-node multi-cluster peering (`v1.3.0`, `1,509` stars, `68` issues) with `liqoctl` (`.krew.yaml`), `.gitguardian.yml`, and `SECURITY.md`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps multi-cluster peering controllers and gateways strictly out-of-process (`ADR-0008`).
* **Boundary verification:** Records pinned versions, peering RBAC, and teardown audits in `srx-verify`.
* **Peer alignment:** Sits beside `Karmada`, `Submariner`, and `Skupper` in Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Reflecting cluster secrets unconditionally across remote peering boundaries.
* Running multi-cluster gateway or VPN daemons locally on developer laptops.
* Skipping CIDR and RBAC preflight checks before pairing clusters.

---

## Primary Sources

* [liqotech/liqo Repository (Apache-2.0)](https://github.com/liqotech/liqo)
* [Liqo Official Site](https://liqo.io)
* [Liqo `v1.3.0` Release Notes](https://github.com/liqotech/liqo/releases/tag/v1.3.0)
* [Liqo `LICENSE` (Apache-2.0)](https://github.com/liqotech/liqo/blob/master/LICENSE)
* [Liqo `SECURITY.md`](https://github.com/liqotech/liqo/blob/master/SECURITY.md)

---

## Cross-References

* [Skupper Dossier](../skupper/README.md)
* [Submariner Dossier](../submariner/README.md)
* [Karmada Dossier](../karmada/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
