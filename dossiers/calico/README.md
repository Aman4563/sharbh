# Calico

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [projectcalico/calico](https://github.com/projectcalico/calico) *(`docs.tigera.io/calico/latest/about/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE.md` and `licenses/` verified)
* **Language / Stack:** **Go** cloud-native networking and network-security CNI monorepo (`felix/`, `cni-plugin/`, `calicoctl/`, `typha/`, `kube-controllers/`, `apiserver/`, `app-policy/`, `confd/`, `crypto/`, `goldmane/`, `guardian/`, `whisker/`, `whisker-backend/`, `istio/`, `key-cert-provisioner/`, `libcalico-go/`, `node/`, `operator/`, `pod2daemon/`, `webhooks/`, `api/`, `calico/`, `charts/`, `cmd/`, `design/`, `devstack/`, `docker/`, `e2e/`, `hack/`, `lib/`, `manifests/`, `networking-calico/`, `pkg/`, `process/`, `release/`, `test/`, `test-tools/`, `third_party/`, `go.mod`, `go.sum`, `Makefile`, `AI_POLICY.md`, `AUTHORS.md`, `CONTRIBUTING.md`, `DESIGN.md`, `DEVELOPER_GUIDE.md`, `SECURITY.md`, `.claude/`, `.golangci.yaml`, `.oss-scanner`, `renovate.json`, `LICENSE.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Calico** (`projectcalico/calico`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `projectcalico/calico` | SPDX `Apache-2.0` | release `v3.33.1` | stars `7,464` | pushed `2026-12-25` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `calicoctl/` CLI alongside `charts/`, `manifests/`, and `operator/` deployments. |
| **TUI** | None | Headless Kubernetes CNI/policy platform, CLI, and web observability only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `.claude/` contributor guidance and `DESIGN.md` / `AI_POLICY.md`. |
| **Web** | Partial | Ships `whisker/` and `whisker-backend/` observability UI components; docs at `docs.tigera.io`. |
| **Mobile** | None | Enterprise cloud-native networking platform only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `7,464` stars, `1,645` forks, and `84` open issues on `projectcalico/calico` (`master` branch).
* **Verified triple-branch releases:** `v3.33.1` (`2026-11-16`), `v3.32.4` (`2026-11-11`), `v3.32.3` (`2026-10-28`), `v3.33.0` (`2026-10-01`), `v3.32.2` (`2026-08-30`), and `v3.31.7` (`2026-08-21`), pushed `2026-12-25`.
* **Security & scanner hygiene:** Root tracks `SECURITY.md`, `.oss-scanner`, `AI_POLICY.md`, `crypto/`, `key-cert-provisioner/`, `licenses/`, and `renovate.json`.
* **Massive modular monorepo:** Consolidates `felix/`, `typha/`, `cni-plugin/`, `calicoctl/`, `goldmane/`, `whisker/`, `operator/`, and `app-policy/`.

---

## Core Concepts and Technical Mechanisms

* **Per-node policy agent (`felix/`, `node/`, `cni-plugin/`):** Programs Linux routes and network-security enforcement rules locally on each cluster node.
* **Control-plane fanout (`typha/`, `kube-controllers/`, `apiserver/`):** Scales datastore watches cleanly across large clusters without overloading the Kubernetes API server.
* **Operator & CLI (`operator/`, `calicoctl/`, `libcalico-go/`):** Standardizes installation, upgrades, and policy administration via typed Go client libraries.
* **Built-in flow observability (`goldmane/`, `whisker/`, `whisker-backend/`):** Aggregates and visualizes cluster network flow logs and policy verdicts natively.
* **Layer-7 & service-mesh tie-ins (`app-policy/`, `istio/`, `pod2daemon/`):** Extends network policy enforcement into workload-identity and Istio-integrated traffic paths.
* **BGP & cert tooling (`confd/`, `crypto/`, `key-cert-provisioner/`, `guardian/`):** Manages routing peers, TLS certificates, and cluster trust plumbing in-tree.
* **Triple-branch active patching (`v3.33.1`, `v3.32.4`, `v3.31.7`):** Maintains three concurrent release series with brisk monthly updates.
* **Clean backlog (`84` open issues, `7,464` stars):** Tight issue hygiene for a broad enterprise CNI monorepo.
* **Packaging & tests (`charts/`, `manifests/`, `e2e/`, `test-tools/`, `release/`):** Covers Helm, raw manifests, and end-to-end networking verification.
* **Governance & design records (`DESIGN.md`, `design/`, `SECURITY.md`, `AI_POLICY.md`, `.oss-scanner`):** Documents architectural changes and security policies transparently.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer workstations free of privileged CNI agents and BGP routers, and classifies **`Apache-2.0`** `Calico` strictly as a remote Kubernetes networking and policy **`Interop`** platform (`ADR-0008`).

```mermaid
flowchart LR
    API["apiserver/ & typha/"] --> Felix["felix/ & cni-plugin/ (v3.33.1)"]
    CLI["calicoctl/ & operator/"] --> API
    Felix --> Gold["goldmane/ & whisker/ Flows"]
    Peers["Flannel / Cilium / Antrea (Peers)"] --> Felix
    Sharbh["Sharbh / srx-verify (CNI/Policy Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v3.33.1` (`2026-11-16`), `v3.32.4` (`2026-11-11`), & `v3.33.0` (`2026-10-01`, pushed `2026-12-25`, `7,464` stars, `Apache-2.0`):** Active triple-branch release train with rapid patches.
* **Observability expansion:** Ships `goldmane/`, `whisker/`, and `whisker-backend/` directly inside the open-source monorepo.
* **Strong enterprise hygiene (`84` open issues, `1,645` forks):** Well-triaged backlog backed by `renovate.json` and `.oss-scanner`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `manifests/`, `operator/`, `calicoctl/` config, `DESIGN.md`, and `go.mod`.
* **Security scope:** Protect `whisker/` observability UI behind SSO/RBAC, apply default-deny `NetworkPolicy` namespaces carefully after staging, isolate BGP peering credentials and `key-cert-provisioner/` keys, and pin one track from `v3.33.x`/`v3.32.x`.
* **Keybindings:** Browser navigation inside `whisker/` only; none custom in `calicoctl/`.

---

## Developer Workflow Analysis

1. **Select release track:** Pin `v3.33.1` for new clusters or `v3.32.4` for existing LTS lines.
2. **Deploy via `operator/` or `charts/`:** Roll out Calico CNI with `typha/` sizing matched to cluster node count.
3. **Stage zero-trust policies:** Author namespaced deny/allow policies and inspect live verdicts via `whisker/` and `calicoctl/`.
4. **Archive network receipts:** Store pinned `v3.33.1` tags, policy revisions, and SSO gates inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,464` stars, `1,645` forks, and `84` open issues on `projectcalico/calico` (`Apache-2.0`).
* **Dataplane policy-scale throughput & latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **`felix/` and `typha/` idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Privileged node-agent blast radius:** `felix/` and `node/` run with elevated host-network and packet-filtering privileges on every cluster node.
* **Lockout risk from bad policies:** Misconfigured global network policies can sever kubelet, DNS, or API-server traffic cluster-wide.
* **Large monorepo surface:** Multiple daemons (`felix`, `typha`, `goldmane`, `whisker`, `apiserver`) demand disciplined upgrades across versions.

---

## Architectural Trade-offs and Limitations

* **Multi-dataplane CNI + policy vs. Flannel simplicity:** Delivers rich BGP, network policy, and `whisker/` observability compared to `Flannel`, with substantially higher moving-part count.
* **Mature BGP/iptables/eBPF support vs. Cilium:** Broad enterprise portability including mixed Windows/VM lineages, competing closely against eBPF-first `Cilium`.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cluster CNI/policy stacks strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Enterprise **`Apache-2.0`** CNI + policy (`7,464` stars, `84` issues). | Large multi-daemon monorepo adds ops complexity. |
| Triple-branch patches, `whisker/` UI, `SECURITY.md`, `.oss-scanner`. | Bad global policies can sever cluster control traffic. |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for regulated BGP and zero-trust K8s clusters. | `Cilium` captures greenfield eBPF-first cloud mindshare. |
| Native `goldmane/` + `whisker/` close observability gap. | Commercial Tigera upsells complicate feature expectations. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Calico` as a primary remote zero-trust CNI/policy **`Interop`** target beside `Cilium`, `Antrea`, and `Flannel` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Calico (`v3.33.1`) | Flannel (`v0.29.0`) | Antrea (Peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (monorepo) | Go (DaemonSet) | Go + OVS | Pure Rust (`srx-verify`) |
| Primary focus | BGP/CNI + policy + flows | Flat L3 CNI fabric | OVS K8s CNI | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund `typha/`/`whisker/` resources, BGP ops, and policy governance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants production-proven BGP/overlay networking, `typha/` scalability, and triple-branch patching (`v3.33.1`).
* **Security engineer:** Wants rich zero-trust `NetworkPolicy` enforcement, `goldmane/` flow logs, and `SECURITY.md` transparency.
* **Developer / operator:** Wants clear deny diagnostics in `whisker/` and predictable `calicoctl/` debugging commands.
* **Switching costs and lock-in:** High — custom Calico global policies, BGP topologies, and IP pools carry substantial CNI migration effort.

---

## STRIDE Threat Model

| Category | Risk in Calico (`v3.33.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged BGP peer hijacks pod routes | Authenticate BGP peers and restrict node access |
| **Tampering** | Compromised operator alters global policy | Gate policy CRDs via GitOps and RBAC |
| **Repudiation** | Missing audit of denied traffic flows | Retain `goldmane/` logs in signed sink |
| **Information Disclosure** | Exposed `whisker/` UI leaks cluster flows | Require SSO/RBAC before `whisker/` access |
| **Denial of Service** | Bad global deny rule blocks DNS/API | Stage policies and exempt system namespaces |
| **Elevation of Privilege** | Privileged `felix/` agent abused on node | Pin signed digests and isolate DaemonSets |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Global policy lockout | Critical | Medium | Cluster-wide outage | `whisker/` deny spike | Revert policy via break-glass RBAC |
| BGP peer flap | High | Low | Cross-rack route loss | BGP health alert | Re-sync `confd/` and verify peer state |
| `typha/` saturation | Medium | Medium | Slow policy propagation | API watch lag metric | Scale `typha/` replicas for node count |
| Unauthenticated `whisker/` | High | Low | Topology/flow leak | Ingress audit | Fail closed behind SSO proxy |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform, networking, and security teams running large multi-tenant Kubernetes clusters. |
| **Positioning & Messaging** | Markets cloud-native networking and network security (`docs.tigera.io/calico`). |
| **Distribution & Acquisition Channels** | Distributed via `projectcalico/calico` (`7,464` stars), `operator/`, Helm charts, and cloud distros. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Tigera sells commercial Calico Enterprise/Cloud editions. |
| **Sales Motion & Adoption Loop** | Adopted when clusters outgrow `Flannel` and need BGP plus strong zero-trust policy controls. |
| **Ecosystem, Partnerships & Moats** | `7,464` stars, `1,645` forks, widespread cloud CNI defaults, and `whisker/` observability. |
| **Retention, Expansion & Risks** | Faces strong greenfield competition from eBPF-native `Cilium`. |

### Sharbh Counter-GTM Playbook

* **Zero local CNI bloat:** Keep developer laptops free of `felix/`, `typha/`, and BGP agents.
* **Clean remote `Interop`:** Track pinned `v3.33.x` tracks and SSO-gated `whisker/` checks in `srx-verify` (`ADR-0008`).
* **Guardrail clarity:** Always document DNS/kube-system exemptions before global deny policies.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Calico Effective Today

* Offers enterprise **`Apache-2.0`** CNI and network-security enforcement (`v3.33.1`, `7,464` stars, `84` issues) with `typha/`, `calicoctl/`, `goldmane/`, `whisker/`, and triple-branch patching.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps CNI, BGP, and policy DaemonSets strictly out-of-process (`ADR-0008`).
* **Audit receipts:** Tracks pinned releases, policy exemptions, and SSO checks inside `srx-verify`.
* **Peer alignment:** Sits beside `Flannel`, `Antrea`, and `Cilium` dossiers in Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing `whisker/` observability consoles without SSO/RBAC authentication.
* Applying global deny policies without explicit DNS and control-plane exemptions.
* Embedding multi-daemon BGP/CNI stacks inside a local-first ADE runtime.

---

## Primary Sources

* [projectcalico/calico Repository (Apache-2.0)](https://github.com/projectcalico/calico)
* [Calico Documentation](https://docs.tigera.io/calico/latest/about/)
* [Calico `v3.33.1` Release Notes](https://github.com/projectcalico/calico/releases/tag/v3.33.1)
* [Calico `LICENSE.md` (Apache-2.0)](https://github.com/projectcalico/calico/blob/master/LICENSE.md)
* [Calico `SECURITY.md`](https://github.com/projectcalico/calico/blob/master/SECURITY.md)

---

## Cross-References

* [Flannel Dossier](../flannel/README.md)
* [Antrea Dossier](../antrea/README.md)
* [K3s / kind / Cilium / Tetragon / Prometheus Dossier](../k3s-kind-cilium-tetragon-prometheus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
