# OpenYurt

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [openyurtio/openyurt](https://github.com/openyurtio/openyurt) *(`openyurt.io`, alias `alibaba/openyurt`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CNCF cloud-edge Kubernetes extension (`cmd/`, `pkg/`, `charts/`, `config/`, `docs/`, `hack/`, `test/`, `go.mod`, `go.sum`, `Makefile`, `CHANGELOG.md`, `CODEOWNERS`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `OWNERS`, `PROJECT`, `RELEASE-PROCESS.md`, `RELEASES.md`, `ROADMAP.md`, `SECURITY.md`, `.claude/`, `.golangci.yaml`, `.goreleaser.yaml`, `typos.toml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenYurt** (`openyurtio/openyurt`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `openyurtio/openyurt` | SPDX `Apache-2.0` | release `v1.7.0` | stars `2,012` | pushed `2026-12-23` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `cmd/` cluster and edge-node CLIs alongside Helm `charts/` and `config/`. |
| **TUI** | None | Headless cloud-edge Kubernetes controllers and YAML manifests only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `.claude/` repository guidance alongside `typos.toml` and `.golangci.yaml`. |
| **Web** | None | Documentation hosted at `openyurt.io` (`docs/`). |
| **Mobile** | None | Targets edge servers and IoT gateways, not mobile apps. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,012` stars, `503` forks, and `34` open issues on `openyurtio/openyurt` (`master` branch).
* **Verified releases & cadence note:** `v1.7.0` (`2026-05-06`, ~7-month tag gap despite commits pushed `2026-12-23`), following `v1.6.1` (`2025-02-03`), `v1.6.0` (`2025-01-08`), and `v1.5.1` (`2025-01-04`).
* **Neutral CNCF org transfer:** Former `alibaba/openyurt` redirects cleanly to `openyurtio/openyurt`.
* **Governance & security docs:** Root tracks `GOVERNANCE.md`, `MAINTAINERS.md`, `OWNERS`, `PROJECT`, `RELEASE-PROCESS.md`, `RELEASES.md`, `ROADMAP.md`, and `SECURITY.md`.

---

## Core Concepts and Technical Mechanisms

* **Non-intrusive Kubernetes edge extension (`cmd/`, `pkg/`):** Extends standard upstream Kubernetes clusters to remote edge sites without replacing core API semantics.
* **Helm packaging (`charts/`, `config/`):** Deploys cloud controllers and edge components through declarative Helm charts and Kustomize bases.
* **Low open-issue backlog (`34` issues):** Lean maintenance footprint across `2,012` stars and `503` forks signals focused scope relative to larger IoT stacks.
* **Release engineering (`.goreleaser.yaml`, `RELEASE-PROCESS.md`, `RELEASES.md`):** Documents repeatable binary builds and branch-release procedures.
* **CNCF neutral governance (`GOVERNANCE.md`, `MAINTAINERS.md`, `OWNERS`):** Reflects community ownership after transfer from `alibaba/openyurt`.
* **Security reporting (`SECURITY.md`):** Publishes an explicit vulnerability disclosure path at the repository root.
* **Bilingual docs (`README.md`, `README.zh.md`, `docs/`):** Serves international and China-region edge-computing operators.
* **Code quality gates (`.golangci.yaml`, `.codecov.yml`, `typos.toml`, `sonar-project.properties`):** Checks Go lint, coverage, spelling, and static quality.
* **Verification harness (`test/`, `hack/`, `Makefile`):** Runs automated unit and integration checks against Go modules (`go.mod`, `go.sum`).
* **Contributor guidance (`.claude/`, `CODEOWNERS`, `CONTRIBUTING.md`):** Captures review ownership and repository conventions directly in tree.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of edge-node agents and cloud-edge tunnels, and treats **`Apache-2.0`** `OpenYurt` strictly as an optional remote edge-fleet **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    K8s["Upstream Kubernetes Cloud"] --> OY["OpenYurt Cloud Controllers (v1.7.0)"]
    OY --> Charts["charts/ & config/ Manifests"]
    Charts --> Edge["Remote Edge Node Pools"]
    KE["KubeEdge (Peer)"] --> Edge
    Sharbh["Sharbh / srx-verify (Remote Edge Interop)"] --> OY
```

---

## Release Notes and Feature Evolution

* **`v1.7.0` (`2026-05-06`, pushed `2026-12-23`, `2,012` stars, `Apache-2.0`):** Latest tagged release after the `v1.6.x` line (`2025-01` to `2025-02`).
* **~7-month tag gap:** Active commits continued on `master` through `2026-12-23`, though no new tagged release shipped after `2026-05-06`.
* **Focused backlog (`34` open issues, `503` forks):** Notably leaner issue backlog than peer `KubeEdge` (`937` open issues).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `config/`, `cmd/` CLI flags, `Makefile`, `.goreleaser.yaml`, and `go.mod`.
* **Security scope:** Restrict edge-node RBAC to node-local pods and pools, enforce mTLS on cloud-edge connections, treat physically remote edge sites as untrusted hardware, and track the ~7-month tag gap after `v1.7.0`.
* **Keybindings:** None; headless controllers, Helm charts, and `cmd/` CLIs.

---

## Developer Workflow Analysis

1. **Validate Kubernetes compatibility:** Confirm upstream cluster version alignment against `v1.7.0` (`RELEASES.md`).
2. **Deploy via `charts/`:** Roll out OpenYurt cloud controllers and edge-pool manifests through GitOps pipelines.
3. **Scope node permissions:** Apply minimal per-pool RBAC and mTLS identity certs for remote edge sites.
4. **Archive fleet receipts:** Record pinned `v1.7.0` tags and post-`2026-05-06` commit checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,012` stars, `503` forks, and `34` open issues on `openyurtio/openyurt` (`Apache-2.0`).
* **Disconnected-edge failover latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Edge node agent idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **7-month release lag:** Fixes committed on `master` through `2026-12-23` have not yet landed in a post-`v1.7.0` tagged release.
* **Physical edge exposure:** Edge hosts sit outside datacenter security boundaries and require minimal credential scope.
* **Annual-scale minor cadence:** Gap between `v1.6.1` (`2025-02-03`) and `v1.7.0` (`2026-05-06`) requires teams to plan upgrade windows carefully.

---

## Architectural Trade-offs and Limitations

* **Native K8s preservation vs. full IoT mapper suite:** Stays closer to standard upstream Kubernetes than `KubeEdge`, with fewer built-in field-device mapper trees.
* **Lean issue surface vs. slower tag cadence:** Only `34` open issues, but multi-month gaps between tagged releases.
* **External `Interop` vs. embedded runtime:** Sharbh keeps edge-orchestration agents strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Neutral CNCF **`Apache-2.0`** stack (`2,012` stars, `34` issues). | ~7-month gap since `v1.7.0` (`2026-05-06`) and slow minors. |
| Root `SECURITY.md`, `GOVERNANCE.md`, and Helm `charts/`. | Smaller community footprint than `KubeEdge` (`7,659` stars). |

| Opportunities | Threats |
| :--- | :--- |
| Clean fit for teams extending standard K8s to edge pools. | `K3s` and `KubeEdge` capture opposite ends of edge demand. |
| Org transfer from `alibaba/openyurt` builds vendor neutrality. | Slow release tags stall strict compliance adoption. |

* **Strategic takeaway:** Classify **`Apache-2.0`** `OpenYurt` as an optional remote cloud-edge **`Interop`** target beside `KubeEdge` and `K3s` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | OpenYurt (`v1.7.0`) | KubeEdge (`v1.23.1`) | Kubespray (`v2.32.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`cmd/`/`pkg/`) | Go (`cloud/`/`edge/`) | Python / Ansible | Pure Rust (`srx-verify`) |
| Primary focus | Native edge K8s | Cloud-edge K8s/IoT | Bare-metal/cloud K8s | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | N/A (Ansible runner) | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund cloud control plane, edge hardware, mTLS PKI, and periodic release tracking.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standard upstream Kubernetes extended to remote edge node pools without replacing core API tools.
* **SRE / operator:** Wants lean issue volume (`34` open issues), Helm `charts/`, and explicit `SECURITY.md` governance.
* **Developer:** Wants unchanged Kubernetes manifests deployed to cloud and edge pools consistently.
* **Switching costs and lock-in:** Moderate — lower than custom IoT mappers because upstream Kubernetes APIs stay intact, though pool topology configs still migrate manually.

---

## STRIDE Threat Model

| Category | Risk in OpenYurt (`v1.7.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue host impersonates edge node | Authenticate edge joins with scoped mTLS certs |
| **Tampering** | Compromised edge host alters manifests | Pin signed image digests and read-only mounts |
| **Repudiation** | Disconnected site drops audit events | Retain local signed logs until link recovery |
| **Information Disclosure** | Edge host reads cross-pool secrets | Scope node RBAC strictly to assigned pool |
| **Denial of Service** | Unstable WAN floods API sync loop | Rate-limit reconnects and isolate node pools |
| **Elevation of Privilege** | Hijacked edge daemon escalates in cloud | Deny cluster-admin roles to edge identities |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Post-`v1.7.0` tag lag | Medium | High | Delayed security patches | Release watch | Audit `master` commits and backport |
| Stolen edge hardware | High | Medium | Single edge site | Cert anomaly | Revoke node cert and re-image host |
| Helm chart value drift | Medium | Medium | Misconfigured edge pool | GitOps diff | Reconcile pinned `charts/` state |
| Edge-cloud partition | Medium | Medium | Stale remote status | Heartbeat alert | Re-sync autonomous workloads on link |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform teams extending existing upstream Kubernetes clusters to branch or retail edge sites. |
| **Positioning & Messaging** | Markets non-intrusive Kubernetes edge extension (`openyurt.io`) under CNCF. |
| **Distribution & Acquisition Channels** | Distributed via `openyurtio/openyurt` (`2,012` stars), Helm `charts/`, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); enterprise edge vendors sell managed support. |
| **Sales Motion & Adoption Loop** | Adopted by Kubernetes teams seeking edge autonomy without adopting a new IoT stack. |
| **Ecosystem, Partnerships & Moats** | CNCF governance (`GOVERNANCE.md`), `503` forks, and neutral `openyurtio` org. |
| **Retention, Expansion & Risks** | Multi-month release gaps slow adoption compared to faster-moving distros. |

### Sharbh Counter-GTM Playbook

* **Zero local edge-agent bloat:** Keep developer laptops free of cloud-edge tunnel processes.
* **Clean remote `Interop`:** Track pinned `v1.7.0` releases and pool RBAC audits in `srx-verify` (`ADR-0008`).
* **Cadence transparency:** Surface the ~7-month post-`v1.7.0` release gap explicitly in review receipts.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OpenYurt Effective Today

* Provides neutral CNCF **`Apache-2.0`** edge extension for standard Kubernetes (`2,012` stars, `34` open issues) with `SECURITY.md`, `GOVERNANCE.md`, and Helm `charts/`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps edge controllers and node tunnels strictly out-of-process (`ADR-0008`).
* **Audit receipts:** Tracks release-tag lags, pinned chart versions, and node-pool RBAC inside `srx-verify`.
* **Peer alignment:** Complements `KubeEdge`, `K3s`, and `Kubespray` dossiers in Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Installing edge-node agents or cloud-edge tunnels on developer laptops.
* Granting remote edge sites cluster-wide Kubernetes secret access.
* Ignoring multi-month release tag gaps during production patching.

---

## Primary Sources

* [openyurtio/openyurt Repository (Apache-2.0)](https://github.com/openyurtio/openyurt)
* [OpenYurt Official Site](https://openyurt.io)
* [OpenYurt `v1.7.0` Release Notes](https://github.com/openyurtio/openyurt/releases/tag/v1.7.0)
* [OpenYurt `LICENSE` (Apache-2.0)](https://github.com/openyurtio/openyurt/blob/master/LICENSE)
* [OpenYurt `SECURITY.md`](https://github.com/openyurtio/openyurt/blob/master/SECURITY.md)

---

## Cross-References

* [KubeEdge Dossier](../kubeedge/README.md)
* [Kubespray Dossier](../kubespray/README.md)
* [K3s / kind / Cilium / Tetragon / Prometheus Dossier](../k3s-kind-cilium-tetragon-prometheus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
