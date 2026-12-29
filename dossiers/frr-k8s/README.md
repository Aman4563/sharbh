# FRR-K8s

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [metallb/frr-k8s](https://github.com/metallb/frr-k8s)
* **Access & License:** Open-source permissive wrapper, **`Apache-2.0`** (`LICENSE` verified); note embedded external **FRRouting (`FRR`)** daemon is **`GPL-2.0+`** (out-of-process boundary)
* **Language / Stack:** **Go** (`go 1.26.0`, toolchain `go1.27.5`, `go-kit/log v0.2.1`, `onsi/ginkgo/v2 v2.28.0`) DaemonSet exposing FRRouting (`FRR`) configuration through `FRRConfiguration` CRDs (`cmd/`, `api/`, `internal/`, `pkg/`, `charts/`, `config/`, `design/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **FRR-K8s** (`metallb/frr-k8s`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `metallb/frr-k8s` | SPDX `Apache-2.0` | release `v0.0.27` | stars `118` | pushed `2026-12-16` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | DaemonSet controller (`cmd/`) managed through Helm chart (`frr-k8s-chart-0.0.27`) and CRDs (`api/`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Docs in `API-DOCS.md` and `RELEASE_NOTES.md`; no web dashboard. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `118` stars, `56` forks, `7` open issues, and `19` open PRs on `metallb/frr-k8s` (`main` branch, HEAD `01790835cf` committed `2026-12-16`).
* **Verified releases:** Latest **`v0.0.27`** (`2026-10-14`), accompanied by Helm chart **`frr-k8s-chart-0.0.27`**.
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; ships `DCO`, `API-DOCS.md`, and `RELEASE_NOTES.md`, with **no root `SECURITY.md`**.
* **Copyleft daemon boundary:** Repository code is **`Apache-2.0`**, while the runtime FRRouting (`FRR`) daemon is **`GPL-2.0+`**; keep strictly out-of-process with zero source linking inside Sharbh.

---

## Core Concepts and Technical Mechanisms

* **Shared FRR DaemonSet (`cmd/`, `internal/`):** Runs a single FRRouting (`FRR`) instance per Kubernetes node so MetalLB and peer networking controllers share BGP/BFD sessions without duplicating routing daemons.
* **`FRRConfiguration` CRD API (`api/`, `API-DOCS.md`):** Exposes declarative Kubernetes custom resources for routers, neighbors, prefixes, and BGP session policies.
* **Go controller stack (`go 1.26.0`, toolchain `go1.27.5`):** Builds reconciliation controllers on `go 1.26.0` with toolchain `go1.27.5` to keep stdlib patches current.
* **Structured logging (`go-kit/log v0.2.1`):** Emits structured operational logs via `go-kit/log v0.2.1` across controller and reload loops.
* **Behavior-driven test suite (`onsi/ginkgo/v2 v2.28.0`):** Executes integration and controller verification scenarios with `onsi/ginkgo/v2 v2.28.0`.
* **Shared Go packages (`pkg/`):** Isolates reusable CRD helpers, metrics hooks, and status reporting primitives outside `internal/`.
* **Helm chart distribution (`charts/`, `frr-k8s-chart-0.0.27`):** Packages aligned CRD, RBAC, and DaemonSet manifests alongside versioned releases.
* **Kustomize & base manifests (`config/`):** Provides base YAML configurations for operators installing without Helm.
* **Architecture specs (`design/`, `RELEASE_NOTES.md`):** Documents multi-actor merging rules, conflict resolution, and release changes alongside `DCO` contribution hygiene.
* **Strict **`GPL-2.0+`** runtime boundary:** Isolates **`Apache-2.0`** Go control code from the external **`GPL-2.0+`** `FRR` routing daemon process so Sharbh never links copyleft networking code.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust **`Apache-2.0`** and treats `frr-k8s` strictly as an optional out-of-process **`Interop`** DaemonSet (`ADR-0008`).

```mermaid
flowchart LR
    Actors["MetalLB / Peer Controllers"] --> CR["FRRConfiguration CRDs (api/)"]
    CR --> Ctrl["frr-k8s Controller (Apache-2.0, v0.0.27)"]
    Ctrl -->|"Reload Config"| FRR["FRRouting Daemon (GPL-2.0+, Out-of-Process)"]
    FRR --> Net["Node BGP / BFD Routing"]
    Sharbh["Sharbh / srx-verify (Network Interop)"] --> CR
```

---

## Release Notes and Feature Evolution

* **`v0.0.27` (`2026-10-14`, `main` `01790835cf`, pushed `2026-12-16`, `118` stars, `Apache-2.0`):** Latest synchronized release pairing controller tag `v0.0.27` and Helm chart `frr-k8s-chart-0.0.27`, recorded in `RELEASE_NOTES.md`.
* **Active toolchain maintenance:** `main` compiles with `go 1.26.0` and toolchain `go1.27.5`, alongside `onsi/ginkgo/v2 v2.28.0`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `FRRConfiguration` CRDs (`api/`, documented in `API-DOCS.md`), Helm values (`frr-k8s-chart-0.0.27`), and Kustomize base manifests (`config/`).
* **Multi-actor merging:** Merges multiple `FRRConfiguration` objects targeting a shared node `FRR` instance according to `design/` rules.
* **Trust scope:** Node DaemonSets manage real BGP/BFD routing tables; restrict `FRRConfiguration` write RBAC to trusted networking controllers and verify `FRR` (`GPL-2.0+`) container image digests.
* **Keybindings:** None; Kubernetes DaemonSet and CRD API.

---

## Developer Workflow Analysis

1. **Install DaemonSet:** Deploy `frr-k8s-chart-0.0.27` or `config/` manifests across target routing nodes.
2. **Apply `FRRConfiguration`:** Publish peer and advertisement policies conforming to `API-DOCS.md` from MetalLB or custom actors.
3. **Verify reload & logs:** Inspect `go-kit/log v0.2.1` controller logs and confirm node `FRR` BGP sessions establish cleanly.
4. **Record boundary:** Audit **`Apache-2.0`** wrapper vs. **`GPL-2.0+`** `FRR` daemon license separation inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `118` stars, `56` forks, `7` open issues, and `19` open PRs on `metallb/frr-k8s` (`Apache-2.0`).
* **BGP convergence time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (DaemonSet running controller + `FRR` sidecar).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `metallb/frr-k8s`.
* **License boundary risk:** While `metallb/frr-k8s` is **`Apache-2.0`**, the embedded `FRR` routing daemon carries **`GPL-2.0+`** obligations and separate CVE exposure; track `FRR` container rebuilds independently.
* **Missing `SECURITY.md`:** No root `SECURITY.md` file is present in the repository.
* **High routing blast radius:** Conflicting or overly permissive `FRRConfiguration` CRDs can announce invalid prefixes across physical top-of-rack switches.

---

## Architectural Trade-offs and Limitations

* **Shared FRR efficiency vs. shared blast radius:** Consolidating multiple actors onto one per-node `FRR` instance avoids duplicate BGP sessions, but a bad reload or daemon crash affects every consumer on that node.
* **External copyleft daemon:** Cannot be statically linked or embedded inside Sharbh's pure-Rust **`Apache-2.0`** core.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`** wrapper, `go1.27.5`, `DCO`. | Embedded `FRR` daemon is **`GPL-2.0+`**. |
| Shared `FRRConfiguration` CRD API. | No root `SECURITY.md` in repository. |

| Opportunities | Threats |
| :--- | :--- |
| Clean multi-actor BGP consolidation. | Misconfigured CRDs causing route leaks. |
| Aligned chart (`frr-k8s-chart-0.0.27`). | Upstream `FRR` CVEs inside node images. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `frr-k8s` strictly as an optional out-of-process Kubernetes BGP **`Interop`** DaemonSet, isolating **`GPL-2.0+`** `FRR` completely from Sharbh (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | FRR-K8s (`v0.0.27`) | Kube-VIP Cloud Provider (`v0.0.13`) | MCS API (`v0.5.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** (FRR **`GPL-2.0+`**) | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.0`) + FRR | Go (`go 1.27.1`) | Go (`go 1.24.0`) | Pure Rust |
| Primary role | Shared FRR BGP DaemonSet | Bare-metal LB IPAM CCM | Multi-cluster Service CRDs | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license; primary cost involves BGP peer management, network engineering review, and scanning/updating `FRR` container images.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Shares a single per-node `FRR` daemon cleanly across MetalLB and other Kubernetes networking actors via `FRRConfiguration` CRDs.
* **SRE / operator:** Upgrades controller and Helm manifests together (`v0.0.27` / `frr-k8s-chart-0.0.27`) while auditing BGP session logs (`go-kit/log v0.2.1`).
* **Developer:** Tests multi-actor routing configurations reproducibly using `onsi/ginkgo/v2 v2.28.0` suites.
* **Switching costs and lock-in:** Moderate — BGP itself is standardized, but `FRRConfiguration` CRD specs tie controllers to `frr-k8s` merging semantics; migration friction centers on rewriting router-policy CRDs, and churn triggers include route-leak blast radius or moving to native CNI BGP implementations.

---

## STRIDE Threat Model

| Category | Risk in FRR-K8s (`v0.0.27`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue BGP peer session hijack | Enforce BGP authentication & prefix lists |
| **Tampering** | Malicious `FRRConfiguration` CRD edit | Restrict CRD write RBAC strictly to controllers |
| **Repudiation** | Unaudited route reload events | Export `go-kit/log` & CRD audit trails to `srx-verify` |
| **Information Disclosure** | Exposed internal route topology | Limit `FRRConfiguration` read RBAC to netops |
| **Denial of Service** | Bad reload crashes shared node `FRR` | Roll out DaemonSet updates via canary nodes |
| **Elevation of Privilege** | Privileged host-network pod compromise | Pin signed `FRR` digests & patch upstream CVEs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Conflicting `FRRConfiguration` route leak | Critical | Low | Cluster/rack-wide traffic blackhole | Switch prefix-limit alert | Roll back bad CRD & verify merge rules |
| `FRR` daemon crash affects all actors | High | Low | Dropped BGP sessions on node | DaemonSet liveness alert | Restart pod and inspect reload logs |
| Unpatched `FRR` (`GPL-2.0+`) CVE | High | Medium | Node network-namespace compromise | Container image scan | Bump `v0.0.27+` / rebuilt FRR digest |
| Missing `SECURITY.md` disclosure path | Low | Low | Slow vulnerability routing | Repo hygiene check | Monitor GitHub tags and `RELEASE_NOTES.md` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | On-premises and telco Kubernetes teams running BGP via MetalLB or multi-actor routers. |
| **Positioning & Messaging** | Kubernetes DaemonSet exposing a shared `FRR` instance through declarative CRDs. |
| **Distribution & Acquisition Channels** | Distributed via `metallb/frr-k8s` (`118` stars), `frr-k8s-chart-0.0.27`, and MetalLB docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** wrapper (`$0`) driving **`GPL-2.0+`** `FRR` container deployments. |
| **Sales Motion & Adoption Loop** | Adopted directly as the BGP backend layer beneath MetalLB and custom network operators. |
| **Ecosystem, Partnerships & Moats** | Maintained by MetalLB authors with `DCO` governance and `API-DOCS.md` clarity. |
| **Retention, Expansion & Risks** | Dual license boundary (`Apache-2.0` + `GPL-2.0+`) and missing `SECURITY.md`. |

### Sharbh Counter-GTM Playbook

* **Strict license isolation:** Keep **`GPL-2.0+`** `FRR` strictly out-of-process and never link copyleft networking code into Sharbh (`Apache-2.0`).
* **External `Interop` auditing:** Track `frr-k8s` controller tags alongside separate `FRR` container CVE scans in `srx-verify` (`ADR-0008`).
* **Peer alignment:** Sits beside `metallb`, `kube-vip-cloud-provider`, and `mcs-api`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes FRR-K8s Effective Today

* Focused **`Apache-2.0`** Kubernetes controller (`118` stars, `56` forks, `v0.0.27` + `frr-k8s-chart-0.0.27`) using `go 1.26.0` / `go1.27.5`, `go-kit/log v0.2.1`, and `onsi/ginkgo/v2 v2.28.0` to let MetalLB and peer actors share one `FRR` DaemonSet through `FRRConfiguration` CRDs with `DCO` and `API-DOCS.md`.

### 2. How Sharbh Outperforms or Uses It

* **Out-of-process `Interop`:** Keeps both the Go controller and **`GPL-2.0+`** `FRR` daemon strictly external to Sharbh's pure-Rust **`Apache-2.0`** core (`ADR-0008`).
* **Dual-layer scan policy:** Audits controller tags separately from `FRR` container image CVEs inside `srx-verify`.
* **Peer alignment:** Complements `kube-vip-cloud-provider`, `mcs-api`, and `k8gb`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Linking **`GPL-2.0+`** routing daemons directly inside **`Apache-2.0`** workspaces.
* Deploying privileged host-network BGP DaemonSets without prefix-limit safeguards and strict RBAC.
* Operating infrastructure controllers without a root `SECURITY.md`.

---

## Primary Sources

* [metallb/frr-k8s Repository (Apache-2.0)](https://github.com/metallb/frr-k8s)
* [FRR-K8s `v0.0.27` Release Notes](https://github.com/metallb/frr-k8s/releases/tag/v0.0.27)
* [FRR-K8s API Docs (`API-DOCS.md`)](https://github.com/metallb/frr-k8s/blob/main/API-DOCS.md)

---

## Cross-References

* [Kube-VIP Cloud Provider Dossier](../kube-vip-cloud-provider/README.md)
* [MCS API Dossier](../mcs-api/README.md)
* [k8gb Dossier](../k8gb/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
