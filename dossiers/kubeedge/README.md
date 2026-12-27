# KubeEdge

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubeedge/kubeedge](https://github.com/kubeedge/kubeedge) *(`kubeedge.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `LICENSES/` verified)
* **Language / Stack:** **Go** CNCF cloud-to-edge Kubernetes extension (`cloud/`, `edge/`, `edgemesh/`, `edgesite/`, `keadm/`, `mappers/`, `common/`, `pkg/`, `staging/`, `manifests/`, `apidoc/`, `build/`, `docs/`, `hack/`, `tests/`, `vendor/`, `go.work`, `ADOPTERS.md`, `CHANGELOG.md`, `MAINTAINERS.md`, `OWNERS`, `LICENSES/`, `external-dependency.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **KubeEdge** (`kubeedge/kubeedge`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubeedge/kubeedge` | SPDX `Apache-2.0` | release `v1.23.1` | stars `7,659` | pushed `2026-11-28` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `keadm/` admin CLI alongside `cloud/` and `edge/` node daemons. |
| **TUI** | None | Headless cloud/edge daemons and CLI workflow only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Edge Kubernetes runtime; no bundled IDE extension. |
| **Web** | None | Docs hosted at `kubeedge.io` (`docs/`, `apidoc/`). |
| **Mobile** | None | Targets IoT/industrial edge nodes, not mobile apps. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `7,659` stars, `2,091` forks, and `937` open issues on `kubeedge/kubeedge` (`master` branch).
* **Verified triple-track releases & cadence note:** `v1.23.1`, `v1.22.2`, and `v1.21.2` all shipped `2026-07-15` (~5-month release gap despite commits pushed `2026-11-28`), following `v1.23.0` (`2026-03-11`).
* **No root `SECURITY.md` observed:** Top-level tree check returned `LICENSE`, `LICENSES/`, `ADOPTERS.md`, `MAINTAINERS.md`, `OWNERS`, and `external-dependency.md`, with no root `SECURITY.md` visible.
* **Go workspace monorepo:** Uses `go.work`, `vendor/`, `staging/`, and a `modbus` submodule commit reference.

---

## Core Concepts and Technical Mechanisms

* **Cloud-to-edge split (`cloud/`, `edge/`, `edgesite/`):** Separates centralized Kubernetes API control in the cloud from lightweight autonomous edge node runtimes.
* **Edge networking mesh (`edgemesh/`):** Provides service discovery and cross-node traffic forwarding across intermittently connected edge sites.
* **Cluster admin CLI (`keadm/`):** Bootstraps cloud and edge nodes cleanly without assembling separate install scripts manually.
* **Device mappers (`mappers/`, `modbus`):** Bridges industrial and IoT field protocols into Kubernetes device metadata representations.
* **Staged Go APIs (`staging/`, `common/`, `pkg/`, `go.work`):** Organizes reusable client types and core utilities across multi-module Go workspaces.
* **Synchronized triple-branch patches (`v1.23.1`, `v1.22.2`, `v1.21.2`):** Ships aligned maintenance tags simultaneously across three minor lines (`2026-07-15`).
* **API docs & manifests (`apidoc/`, `manifests/`, `build/`):** Publishes generated interface documentation and deployment manifests in-tree.
* **Dependency & license tracking (`LICENSES/`, `external-dependency.md`, `vendor/`):** Audits bundled third-party terms alongside the root **`Apache-2.0`** `LICENSE`.
* **Spellcheck & lint hygiene (`codespell.cfg`, `.golangci.yml`):** Enforces Go static checks and docs consistency across contributions.
* **Adopter & governance docs (`ADOPTERS.md`, `MAINTAINERS.md`, `OWNERS`):** Records CNCF stewardship and production edge deployments transparently.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of cloud/edge tunnel daemons and IoT mappers, and classifies **`Apache-2.0`** `KubeEdge` strictly as an optional remote edge-fleet **`Interop`** platform (`ADR-0008`).

```mermaid
flowchart LR
    K8s["Cloud Kubernetes Control Plane"] --> Cloud["KubeEdge Cloud (v1.23.1)"]
    Cloud --> Edge["edge/ & edgemesh/ Nodes"]
    Edge --> Devices["mappers/ & modbus Field Devices"]
    K3s["K3s / Cluster API (Peers)"] --> Edge
    Sharbh["Sharbh / srx-verify (Remote Edge Interop)"] --> Cloud
```

---

## Release Notes and Feature Evolution

* **`v1.23.1`, `v1.22.2` & `v1.21.2` (`2026-07-15`, pushed `2026-11-28`, `7,659` stars, `Apache-2.0`):** Synchronized triple-branch patches after `v1.23.0` (`2026-03-11`).
* **~5-month release gap:** Active `master` commits continued through `2026-11-28`, though no new tagged release shipped after `2026-07-15`.
* **Large backlog (`937` open issues, `2,091` forks):** Broad IoT/edge scope drives high open-issue count relative to `kOps` or `Kubespray`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `manifests/` deployment YAML, `go.work`, `external-dependency.md`, `keadm/` runtime flags, and `mappers/` configs.
* **Security scope:** Enforce mutual TLS between `cloud/` and `edge/` tunnels, treat physical edge nodes and `modbus` field networks as untrusted/hostile environments, rotate join tokens promptly, and monitor both the ~5-month tag lag and absent root `SECURITY.md`.
* **Keybindings:** None; headless cloud/edge daemons and `keadm/` CLI.

---

## Developer Workflow Analysis

1. **Choose supported branch:** Pin `v1.23.1`, `v1.22.2`, or `v1.21.2` matching the fleet's Kubernetes compatibility matrix.
2. **Bootstrap via `keadm/`:** Use short-lived join tokens and private mTLS links when registering remote edge nodes.
3. **Isolate `mappers/`:** Confine industrial/IoT field protocol connectors inside dedicated low-privilege edge workloads.
4. **Archive fleet receipts:** Store pinned edge release tags and tunnel audit checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,659` stars, `2,091` forks, and `937` open issues on `kubeedge/kubeedge` (`Apache-2.0`).
* **Edge offline-sync latency & node footprint:** `Unmeasured` inside the Sharbh benchmark harness.
* **Edge daemon idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented). Also note no root `SECURITY.md` appeared in the `HEAD` tree listing.
* **5-month release gap & `937` open issues:** Slower tagging cadence after `2026-07-15` plus high issue backlog complicates production security maintenance.
* **Physically exposed edge nodes:** Compromised remote edge hardware or `modbus` devices sit outside traditional datacenter perimeters.
* **Cloud-edge tunnel sensitivity:** Over-broad edge node RBAC lets one hijacked edge site read or disrupt cloud control-plane resources.

---

## Architectural Trade-offs and Limitations

* **Full cloud-edge IoT stack vs. lightweight K3s:** Adds `edgemesh/`, `mappers/`, and autonomous disconnected edge sync, whereas lightweight `K3s` clusters stay simpler when WAN links are reliable.
* **Broad device scope vs. lean maintenance:** Large monorepo (`go.work`, `modbus`, `edgesite/`) drives heavier backlog (`937` issues) than focused cluster installers.
* **External `Interop` vs. embedded runtime:** Sharbh keeps edge-orchestration daemons strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature CNCF **`Apache-2.0`** edge stack (`7,659` stars, `2,091` forks). | `937` open issues and ~5-month tag lag since `2026-07-15`. |
| Triple-branch patches (`v1.23.1`/`v1.22.2`/`v1.21.2`) and `edgemesh/`. | No root `SECURITY.md` observed in repository listing. |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for industrial IoT, telco, and intermittent-WAN fleets. | Lightweight distros (`K3s`, Talos) cover connected edge simply. |
| `external-dependency.md` and `LICENSES/` aid compliance checks. | Complex multi-module surface slows upgrade velocity. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `KubeEdge` as an optional industrial/edge-fleet **`Interop`** target beside `K3s`, `kOps`, and `Kubespray` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | KubeEdge (`v1.23.1`) | Kubespray (`v2.32.0`) | kOps (`v1.37.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`cloud/`/`edge/`) | Python / Ansible | Go (CLI + `nodeup/`) | Pure Rust (`srx-verify`) |
| Primary focus | Cloud-edge K8s/IoT | Bare-metal/Ansible K8s | Cloud K8s CLI | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | N/A (Ansible runner) | N/A (CLI tool) | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund cloud control plane, rugged edge hardware, mTLS PKI, and field-ops maintenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants cloud-managed Kubernetes workloads extended onto disconnected industrial/IoT edge nodes with `edgemesh/` and `mappers/`.
* **SRE / operator:** Wants triple-branch patches (`v1.23.1`, `v1.22.2`, `v1.21.2`), `keadm/` setup, and clear `LICENSES/` tracking.
* **Developer:** Wants containerized edge apps and device mappers deployed using familiar Kubernetes YAML.
* **Switching costs and lock-in:** High — device-mapper integrations, `edgemesh/` topologies, and physical edge provisioning lock fleets into KubeEdge semantics.

---

## STRIDE Threat Model

| Category | Risk in KubeEdge (`v1.23.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged edge node joins cloud controller | Use short-lived `keadm/` tokens and mutual TLS |
| **Tampering** | Physical tampering alters edge `mappers/` | Attest edge OS/images and pin signed digests |
| **Repudiation** | Disconnected node loses local audit window | Buffer signed logs locally and sync on reconnect |
| **Information Disclosure** | Stolen edge box leaks cloud credentials | Scope node certs strictly to local workloads |
| **Denial of Service** | Flaky WAN floods cloud-edge tunnel queue | Rate-limit syncs and isolate edge namespaces |
| **Elevation of Privilege** | Hijacked edge node queries cloud secrets | Restrict edge node RBAC to own assigned pods |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stale release lag (`v1.23.1`) | Medium | High | Missing fixes from `master` | Release watch | Track `master` commits and patch timeline |
| Compromised physical edge node | High | Medium | Single-site trust loss | Cert/telemetry anomaly | Revoke node cert and re-provision hardware |
| Missing `SECURITY.md` delay | Low | Low | Slower disclosure routing | Security review | Use CNCF/GitHub private advisory channels |
| `edgemesh/` partition outage | Medium | Medium | Broken cross-edge calls | Mesh health alert | Re-sync routing state on WAN recovery |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Industrial IoT, manufacturing, energy, and telecom edge-computing platform teams. |
| **Positioning & Messaging** | Markets Kubernetes native edge computing (`kubeedge.io`) under CNCF. |
| **Distribution & Acquisition Channels** | Distributed via `kubeedge/kubeedge` (`7,659` stars), `keadm/`, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); enterprise edge vendors bundle commercial platforms. |
| **Sales Motion & Adoption Loop** | Adopted where intermittent WAN links and field-device `mappers/` outgrow plain K8s. |
| **Ecosystem, Partnerships & Moats** | CNCF status, `2,091` forks, `ADOPTERS.md`, and triple-branch patch tracks. |
| **Retention, Expansion & Risks** | High `937`-issue backlog and ~5-month tag lag slow evaluation against simpler `K3s`. |

### Sharbh Counter-GTM Playbook

* **Zero local edge-tunnel bloat:** Keep developer machines free of cloud/edge daemons and `modbus` mappers.
* **Clean remote `Interop`:** Record pinned `v1.23.x` tags and edge-node RBAC reviews in `srx-verify` (`ADR-0008`).
* **Disclosure candor:** Flag the absent root `SECURITY.md` and ~5-month release gap transparently.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes KubeEdge Effective Today

* Offers CNCF **`Apache-2.0`** cloud-edge Kubernetes orchestration (`7,659` stars, `2,091` forks) with `edgemesh/`, `keadm/`, `mappers/`, and triple-branch patches (`v1.23.1`, `v1.22.2`, `v1.21.2`).

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves cloud/edge tunnels and IoT mappers strictly out-of-process (`ADR-0008`).
* **Evidence hygiene:** Tracks pinned release tags, tag lags, and edge RBAC audits inside `srx-verify`.
* **Complementary layering:** Pairs beside `K3s`, `kOps`, `Kubespray`, and `Cluster API` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Granting physically exposed edge nodes broad cloud-cluster RBAC access.
* Running industrial `modbus` mappers or edge-mesh tunnels on developer laptops.
* Reusing long-lived static join tokens across remote hardware fleets.

---

## Primary Sources

* [kubeedge/kubeedge Repository (Apache-2.0)](https://github.com/kubeedge/kubeedge)
* [KubeEdge Official Site](https://kubeedge.io)
* [KubeEdge `v1.23.1` Release Notes](https://github.com/kubeedge/kubeedge/releases/tag/v1.23.1)
* [KubeEdge `LICENSE` (Apache-2.0)](https://github.com/kubeedge/kubeedge/blob/master/LICENSE)
* [KubeEdge `external-dependency.md`](https://github.com/kubeedge/kubeedge/blob/master/external-dependency.md)

---

## Cross-References

* [K3s / kind / Cilium / Tetragon / Prometheus Dossier](../k3s-kind-cilium-tetragon-prometheus/README.md)
* [kOps Dossier](../kops/README.md)
* [Kubespray Dossier](../kubespray/README.md)
* [Cluster API Dossier](../cluster-api/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
