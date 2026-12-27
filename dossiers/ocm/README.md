# Open Cluster Management (OCM)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [open-cluster-management-io/ocm](https://github.com/open-cluster-management-io/ocm) *(`open-cluster-management.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CNCF Incubating multi-cluster management control plane (`cmd/`, `pkg/`, `deploy/`, `manifests/`, `solutions/`, `troubleshooting/`, `build/`, `dependencymagnet/`, `test/`, `vendor/`, `go.mod`, `go.sum`, `Makefile`, `ADOPTERS.md`, `AGENTS.md`, `AI_POLICY.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `DCO`, `LICENSE`, `OWNERS`, `README.md`, `SECURITY-INSIGHTS.yml`, `SECURITY.md`, `SELF_ASSESSMENT.md`, `development.md`, `.codecov.yml`, `.golangci.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Open Cluster Management (OCM)** (`open-cluster-management-io/ocm`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-cluster-management-io/ocm` | SPDX `Apache-2.0` | release `v1.4.0` | stars `1,161` | pushed `2026-12-23` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as hub/spoke Kubernetes controllers (`cmd/`, `pkg/`) deployed via `deploy/` and `manifests/`. |
| **TUI** | None | Headless multi-cluster Kubernetes control plane only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Fleet management platform; no bundled IDE extension. |
| **Web** | None | Docs hosted at `open-cluster-management.io`; no bundled web UI in core repo. |
| **Mobile** | None | Cluster fleet control plane only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,161` stars, `208` forks, and `43` open issues on `open-cluster-management-io/ocm` (`main` branch).
* **Verified releases:** `v1.4.0` (`2026-10-07`), `v1.3.1` (`2026-05-19`), `v1.3.0` (`2026-05-09`), `v1.2.1` (`2026-04-10`), and `v1.0.1` (`2026-04-10`), pushed `2026-12-23`.
* **CNCF Incubating governance:** Root ships `ADOPTERS.md`, `AI_POLICY.md`, `AGENTS.md`, `DCO`, `OWNERS`, `SECURITY.md`, `SECURITY-INSIGHTS.yml`, and `SELF_ASSESSMENT.md`.
* **Vendored Go dependencies:** Commits `vendor/` and `dependencymagnet/` beside `go.mod` and `go.sum`.

---

## Core Concepts and Technical Mechanisms

* **Hub-spoke multi-cluster core (`cmd/`, `pkg/`, `deploy/`, `manifests/`):** Coordinates Kubernetes cluster registration, work distribution, and placement across fleets under CNCF Incubating stewardship.
* **Vendored reproducible builds (`vendor/`, `dependencymagnet/`, `build/`):** Pins Go dependencies inside the repo for consistent air-gapped builds.
* **Solution patterns & troubleshooting (`solutions/`, `troubleshooting/`, `development.md`):** Documents real multi-cluster deployment recipes and operational triage paths.
* **Mature post-1.0 releases (`v1.4.0`, `v1.3.1`, `v1.3.0`, `v1.2.1`, `v1.0.1`):** Active multi-minor progression through October `2026` with pushes continuing through `2026-12-23`.
* **Security transparency (`SECURITY.md`, `SECURITY-INSIGHTS.yml`, `SELF_ASSESSMENT.md`):** Tracks formal CNCF security self-assessment and machine-readable insights.
* **AI & agent governance (`AI_POLICY.md`, `AGENTS.md`):** Publishes explicit policy rules for AI-assisted contributions.
* **DCO & contributor hygiene (`DCO`, `OWNERS`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`):** Enforces signed-off commits and structured reviewer ownership.
* **Production proof (`ADOPTERS.md`):** Lists real organizations running OCM multi-cluster fleets.
* **Low open backlog (`43` open issues across `1,161` stars):** Well-triaged core control plane relative to fleet complexity.
* **Automated quality checks (`.golangci.yaml`, `.codecov.yml`, `test/`):** Covers Go lint rules, coverage tracking, and multi-cluster integration suites.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of multi-cluster hub/spoke control planes and classifies **`Apache-2.0`** `OCM` strictly as a remote fleet-orchestration **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Hub["OCM Hub Control Plane (v1.4.0)"] --> SpokeA["Managed Cluster A Agent"]
    Hub --> SpokeB["Managed Cluster B Agent"]
    Man["manifests/ & solutions/"] --> Hub
    Sec["SECURITY-INSIGHTS.yml"] --> Hub
    Sharbh["Sharbh / srx-verify (Fleet Interop)"] --> Hub
```

---

## Release Notes and Feature Evolution

* **`v1.4.0` (`2026-10-07`, pushed `2026-12-23`, `1,161` stars, `Apache-2.0`):** Latest minor after `v1.3.1` (`2026-05-19`), `v1.3.0` (`2026-05-09`), and `v1.2.1` (`2026-04-10`).
* **Strong post-1.0 cadence:** Four minor lines (`v1.0` through `v1.4`) maintained within `2026` alongside `SELF_ASSESSMENT.md`.
* **Focused core backlog (`43` open issues):** Consolidated CNCF Incubating monorepo simplifies issue tracking.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/`, `manifests/`, `solutions/`, `build/`, `SECURITY-INSIGHTS.yml`, and `go.mod`.
* **Security scope:** Protect hub-cluster kubeconfigs and registration approval policies tightly so rogue spokes cannot join or pull sensitive workloads, pin `v1.4.0` image digests, review `SELF_ASSESSMENT.md` and `SECURITY-INSIGHTS.yml`, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless multi-cluster control plane.

---

## Developer Workflow Analysis

1. **Bootstrap OCM hub (`v1.4.0`):** Deploy hub control-plane manifests into a dedicated management cluster.
2. **Approve spoke registrations:** Gate cluster join requests explicitly rather than auto-accepting unknown clusters.
3. **Distribute workload manifests:** Promote signed GitOps manifests across target cluster groups using `solutions/` patterns.
4. **Archive verification receipts:** Store pinned `v1.4.0` tags, `SELF_ASSESSMENT.md` notes, and spoke approval policies in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,161` stars, `208` forks, and `43` open issues on `open-cluster-management-io/ocm` (`Apache-2.0`).
* **Hub-to-spoke sync latency & fleet RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, `SECURITY-INSIGHTS.yml`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Hub compromise blast radius:** A compromised hub control plane can push arbitrary manifests to every registered spoke cluster.
* **Multi-cluster RBAC complexity:** Separating cluster-admin rights across hub and spokes requires careful policy audits.
* **Spoke registration governance:** Loose auto-approval lets unauthorized clusters request fleet workloads or secrets.

---

## Architectural Trade-offs and Limitations

* **OCM hub-spoke vs. `Karmada`:** Strong pull-based agent model and CNCF security docs (`SECURITY-INSIGHTS.yml`, `SELF_ASSESSMENT.md`), while `Karmada` emphasizes transparent Kubernetes API scheduling federation.
* **Multi-cluster control plane vs. single-cluster GitOps:** Adds management-cluster operational overhead unnecessary for small single-region teams.
* **External `Interop` vs. embedded runtime:** Sharbh keeps fleet control planes strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF Incubating **`Apache-2.0`** core (`1,161` stars). | Hub compromise spans all registered spokes. |
| `SECURITY.md`, `SECURITY-INSIGHTS.yml`, `SELF_ASSESSMENT.md`. | Higher operational complexity than single-cluster GitOps. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `Cluster API` and `Submariner` fleets. | `Karmada` and hosted fleet SaaS compete directly. |
| `AI_POLICY.md` and `vendor/` fit regulated orgs. | Multi-cluster RBAC drift weakens tenant isolation. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `OCM` as a scoped remote multi-cluster fleet **`Interop`** target beside `Karmada`, `Cluster API`, and `Submariner` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | OCM (`v1.4.0`) | Karmada | Cluster API | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (hub/spoke) | Go (control plane) | Go (lifecycle) | Pure Rust (`srx-verify`) |
| Primary focus | Fleet placement & work | Federated K8s API | Cluster provisioning | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund a dedicated hub cluster, spoke agents, TLS PKI, and fleet RBAC audits.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants declarative pull-based fleet management across hybrid and edge Kubernetes clusters (`v1.4.0`).
* **SRE / operator:** Wants audited CNCF Incubating governance, `SELF_ASSESSMENT.md`, and `troubleshooting/` guides.
* **Developer:** Wants approved workloads routed to target clusters without managing cluster-specific kubeconfigs.
* **Switching costs and lock-in:** Moderate — spoke agents and placement APIs are OCM-specific, though deployed workloads remain standard Kubernetes YAML.

---

## STRIDE Threat Model

| Category | Risk in OCM (`v1.4.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue spoke requests fleet membership | Require explicit hub CSR approval gates |
| **Tampering** | Compromised hub injects malicious specs | Sign workload manifests outside hub cluster |
| **Repudiation** | Missing audit of cross-cluster rollout | Export hub placement and apply audit logs |
| **Information Disclosure** | Spoke pulls secrets meant for peer cluster | Enforce strict placement and RBAC boundaries |
| **Denial of Service** | Hub outage pauses fleet reconciliation | Keep spokes autonomous when disconnected |
| **Elevation of Privilege** | Overbroad spoke agent alters host cluster | Scope agent permissions to allowed namespaces |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Compromised hub credentials | High | Low | Fleet-wide workload risk | Hub audit alert | Rotate CA/tokens and quarantine spokes |
| Spoke cert expiry | Medium | Medium | Disconnected cluster agent | Heartbeat age alert | Re-issue CSR and renew agent cert |
| Placement rule typo | High | Medium | Wrong region rollout | Policy dry-run check | Revert placement manifest in Git |
| Version skew (`v1.3` vs `v1.4`) | Medium | Medium | Agent sync errors | Status condition alert | Upgrade hub and spokes in staged waves |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform and edge SRE teams managing fleets of Kubernetes clusters. |
| **Positioning & Messaging** | Markets core components for the CNCF Incubating OCM project (`open-cluster-management.io`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`1,161` stars), `manifests/`, and CNCF Incubating channels. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); backed by enterprise fleet platforms. |
| **Sales Motion & Adoption Loop** | Adopted for multi-cluster governance, hybrid edge, and air-gapped fleets. |
| **Ecosystem, Partnerships & Moats** | CNCF Incubating status, `ADOPTERS.md`, `SECURITY-INSIGHTS.yml`, `vendor/`. |
| **Retention, Expansion & Risks** | Competes with `Karmada` and cloud-vendor fleet managers. |

### Sharbh Counter-GTM Playbook

* **Zero local fleet bloat:** Keep developer laptops clean of hub/spoke control planes.
* **Clean remote `Interop`:** Record pinned `v1.4.0` tags, `SECURITY-INSIGHTS.yml`, and CSR approval rules in `srx-verify` (`ADR-0008`).
* **Least-privilege spokes:** Keep hub compromises isolated from local developer credentials.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OCM Effective Today

* Delivers a CNCF Incubating **`Apache-2.0`** multi-cluster core (`v1.4.0`, `1,161` stars, `208` forks, `43` issues) with `SECURITY.md`, `SECURITY-INSIGHTS.yml`, `SELF_ASSESSMENT.md`, `ADOPTERS.md`, `AI_POLICY.md`, and `vendor/`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves multi-cluster fleet control planes strictly out-of-process (`ADR-0008`).
* **Governance receipts:** Tracks pinned `v1.4.0` tags, CSR policies, and CNCF security assessments inside `srx-verify`.
* **Peer alignment:** Sits beside `Karmada`, `Cluster API`, and `Submariner` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Auto-approving unknown spoke cluster registrations without manual or cryptographic review.
* Granting unrestricted cluster-admin blast radius to every hub-managed agent.
* Embedding multi-cluster hub controllers inside local developer ADE binaries.

---

## Primary Sources

* [open-cluster-management-io/ocm Repository (Apache-2.0)](https://github.com/open-cluster-management-io/ocm)
* [Open Cluster Management Official Site](https://open-cluster-management.io)
* [OCM `v1.4.0` Release Notes](https://github.com/open-cluster-management-io/ocm/releases/tag/v1.4.0)
* [OCM `LICENSE` (Apache-2.0)](https://github.com/open-cluster-management-io/ocm/blob/main/LICENSE)
* [OCM `SECURITY.md`](https://github.com/open-cluster-management-io/ocm/blob/main/SECURITY.md)
* [OCM `SECURITY-INSIGHTS.yml`](https://github.com/open-cluster-management-io/ocm/blob/main/SECURITY-INSIGHTS.yml)

---

## Cross-References

* [Karmada Dossier](../karmada/README.md)
* [Cluster API Dossier](../cluster-api/README.md)
* [Submariner Dossier](../submariner/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
