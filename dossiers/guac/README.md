# GUAC

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [guacsec/guac](https://github.com/guacsec/guac) *(`guac.sh`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** software supply-chain knowledge graph (`cmd/`, `pkg/`, `internal/`, `k8s/`, `demo/`, `docs/`, `tools/`, `container_files/`, `dockerfiles/`, `guac.yaml`, `docker-compose.yml`, `integration.docker-compose.yaml`, `.graphqlconfig.yaml`, `SECURITY.md`, `SECURITY-INSIGHTS.yml`, `GUAC_FRIENDS.md`, `TECHNICAL_ADVISORY_MEMBERS`, `RELEASES.md`, `ROADMAP.md`, `use-cases.md`, `shell.nix`, `Tiltfile`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **GUAC** (`guacsec/guac`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `guacsec/guac` | SPDX `Apache-2.0` | release `v1.1.0` | stars `1,599` | pushed `2026-12-25` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships ingestion, query, and collector commands under `cmd/` configured via `guac.yaml`. |
| **TUI** | None | Headless CLI, GraphQL API, and batch collector workflow only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `.graphqlconfig.yaml`, `shell.nix`, and `Tiltfile` developer configs. |
| **Web** | None | Exposes GraphQL API and docs hosted at `guac.sh` (`docs/`). |
| **Mobile** | None | Supply-chain metadata graph service only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,599` stars, `248` forks, and `62` open issues on `guacsec/guac` (`main` branch).
* **Verified releases & cadence note:** `v1.1.0` (`2026-03-13`, ~9-month tag gap despite continuous commits pushed `2026-12-25`), `v1.0.1` (`2025-09-24`), `v1.0.0` (`2025-06-12`), and `v0.14.0` (`2025-03-21`).
* **Advisory & governance files:** Root tracks `SECURITY.md`, `SECURITY-INSIGHTS.yml`, `GUAC_FRIENDS.md`, `TECHNICAL_ADVISORY_MEMBERS`, `RELEASES.md`, `ROADMAP.md`, and `use-cases.md`.
* **Local orchestration files:** Ships `docker-compose.yml`, `integration.docker-compose.yaml`, `k8s/`, `demo/`, `shell.nix`, and `Tiltfile`.

---

## Core Concepts and Technical Mechanisms

* **GraphQL query layer (`.graphqlconfig.yaml`, `pkg/`):** Exposes ingested supply-chain relationships (packages, artifacts, attestations, advisories) through a structured GraphQL API.
* **Modular collectors and assemblers (`cmd/`, `internal/`):** Separates artifact ingestion from graph assembly and backend query serving.
* **Central config manifest (`guac.yaml`):** Holds service endpoints, collector options, and backend settings in one declarative file.
* **Kubernetes and Compose deployment (`k8s/`, `docker-compose.yml`):** Supports both local demo stacks and production cluster deployments.
* **Integration test harness (`integration.docker-compose.yaml`, `demo/`):** Reproduces multi-service ingestion flows end to end for verification.
* **Reproducible dev environment (`shell.nix`, `Tiltfile`):** Standardizes contributor toolchains and inner-loop Kubernetes iteration.
* **Supply-chain security metadata (`SECURITY.md`, `SECURITY-INSIGHTS.yml`):** Publishes disclosure processes and machine-readable project security posture.
* **Multi-stakeholder governance (`GUAC_FRIENDS.md`, `TECHNICAL_ADVISORY_MEMBERS`):** Documents community adopters and technical advisory oversight.
* **Use-case blueprints (`use-cases.md`, `ROADMAP.md`):** Clarifies SBOM correlation, blast-radius queries, and planned graph capabilities.
* **Release gap awareness (`RELEASES.md`):** `v1.1.0` shipped `2026-03-13` while `main` remained active through `2026-12-25` (~9-month tag gap).
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer workspaces free of multi-container GraphQL graph stacks, and classifies **`Apache-2.0`** `GUAC` strictly as an optional remote supply-chain **`Interop`** backend (`ADR-0008`).

```mermaid
flowchart LR
    SBOM["SBOM / Attestation Inputs (Syft / Cosign)"] --> GUAC["GUAC Collectors & Server (v1.1.0)"]
    Cfg["guac.yaml & k8s/"] --> GUAC
    GUAC --> API["GraphQL Supply-Chain API"]
    Trivy["Trivy / SLSA Verifier"] --> GUAC
    Sharbh["Sharbh / srx-verify (Remote Graph Interop)"] --> API
```

---

## Release Notes and Feature Evolution

* **`v1.1.0` (`2026-03-13`, pushed `2026-12-25`, `1,599` stars, `Apache-2.0`):** Latest tagged release after `v1.0.1` (`2025-09-24`), `v1.0.0` (`2025-06-12`), and `v0.14.0` (`2025-03-21`).
* **Notable tag cadence gap:** No new tagged release in ~9 months between `2026-03-13` and `2026-12-25` despite active `main` commits.
* **Focused community (`248` forks, `62` open issues):** Compact OpenSSF/supply-chain contributor base with `TECHNICAL_ADVISORY_MEMBERS` and `GUAC_FRIENDS.md`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `guac.yaml`, `.graphqlconfig.yaml`, `k8s/` manifests, `docker-compose.yml`, `shell.nix`, and `Tiltfile`.
* **Security scope:** Protect the GraphQL API behind authenticated internal gateways, treat ingested third-party SBOMs and advisories as untrusted input, pin container digests rather than floating `main` builds, and isolate demo Compose stacks from production data.
* **Keybindings:** None; headless CLI and GraphQL API server.

---

## Developer Workflow Analysis

1. **Generate verifiable inputs:** Produce SBOMs and signed attestations using `Syft` and `Cosign` during CI builds.
2. **Ingest into remote graph:** Feed artifacts into a remote `GUAC` cluster via `guac.yaml` and `k8s/` deployments.
3. **Query blast radius:** Run GraphQL queries during incident triage to locate affected packages or artifacts.
4. **Track pinned release drift:** Check `RELEASES.md` before upgrading because `v1.1.0` lags active `main` commits by ~9 months.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,599` stars, `248` forks, and `62` open issues on `guacsec/guac` (`Apache-2.0`).
* **Graph ingestion rate & query latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Stack idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `SECURITY.md`, `SECURITY-INSIGHTS.yml`, and NVD for current CVEs (no CVEs invented).
* **9-month release lag:** Running `v1.1.0` (`2026-03-13`) leaves teams choosing between older tagged binaries and unversioned `main` commits (`2026-12-25`).
* **Multi-service operational overhead:** Deploying collectors, assemblers, and GraphQL servers adds cluster footprint compared with standalone CLI scanners (`Trivy`).
* **Unauthenticated exposure risk:** Exposing GraphQL supply-chain graphs publicly reveals an organization's full internal dependency inventory and vulnerable targets.

---

## Architectural Trade-offs and Limitations

* **Org-wide graph vs. point-in-time scanner:** Correlates dependencies and attestations across repositories over time, whereas `Trivy` and `Syft` scan single artifacts fast.
* **Rich GraphQL schema vs. release velocity:** Mature `v1.0.x`/`v1.1.0` graph model trades off against a slower 2026 tagging cadence.
* **External `Interop` vs. embedded DB:** Sharbh keeps remote supply-chain graph servers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** supply-chain graph (`1,599` stars, `62` open issues). | ~9-month tag gap since `v1.1.0` (`2026-03-13`). |
| Unifies SBOMs, attestations, and advisories via GraphQL. | Multi-component deployment (`k8s/`, Compose) adds ops load. |

| Opportunities | Threats |
| :--- | :--- |
| High value for enterprise SBOM blast-radius queries. | Commercial SBOM platforms bundle managed graphs and UIs. |
| Pairs smoothly with `Syft`, `Cosign`, `Sigstore`, and `Trivy`. | Slow release tagging may stall enterprise upgrade approvals. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `GUAC` as an optional enterprise supply-chain graph **`Interop`** target beside `Syft`, `Trivy`, and `Cosign` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | GUAC (`v1.1.0`) | Syft (`Interop`) | Trivy (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (GraphQL graph) | Go (SBOM CLI) | Go (scanner CLI) | Pure Rust (`srx-verify`) |
| Primary focus | Supply-chain graph | SBOM generation | Vuln/IaC scanning | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund backend storage, Kubernetes services, and CI ingestion pipelines.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants one queryable GraphQL graph connecting SBOMs, attestations, and vulnerability advisories across every service.
* **SRE / operator:** Wants reproducible `k8s/` deployments and clearer release tagging cadence beyond `v1.1.0`.
* **Developer:** Wants rapid answers to whether a newly disclosed dependency affects their shipped artifacts.
* **Switching costs and lock-in:** Low-to-moderate — source inputs (SBOMs, attestations) stay open standards even if the graph backend changes.

---

## STRIDE Threat Model

| Category | Risk in GUAC (`v1.1.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged SBOMs poison dependency graph | Verify `Cosign`/`Sigstore` signatures before ingest |
| **Tampering** | Modified `guac.yaml` redirects collectors | Keep deployment configs in signed Git repos |
| **Repudiation** | Missing audit log for graph deletions | Export API/admin logs to append-only storage |
| **Information Disclosure** | Public GraphQL endpoint exposes full BOM | Require auth proxy and strict internal network policy |
| **Denial of Service** | Heavy nested GraphQL queries exhaust DB | Enforce query depth limits and request timeouts |
| **Elevation of Privilege** | Over-scoped collector tokens pull secrets | Grant read-only registry credentials to collectors |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stale release lag (`v1.1.0`) | Medium | High | Missing fixes from `main` | Release audit | Track `main` commits or pin reviewed SHA |
| Malformed SBOM crashes collector | Medium | Medium | Dropped ingestion batch | Collector error metric | Quarantine input and retry clean artifact |
| Unauthenticated GraphQL exposure | High | Low | Full dependency disclosure | Ingress policy scan | Restrict ingress to internal SSO gateway |
| Graph storage saturation | Medium | Medium | Slow blast-radius queries | Disk/query latency alert | Prune obsolete artifact snapshots |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AppSec, DevSecOps, and enterprise platform teams aggregating SBOMs at scale. |
| **Positioning & Messaging** | Markets Graph for Understanding Artifact Composition (`guac.sh`). |
| **Distribution & Acquisition Channels** | Distributed via `guacsec/guac` (`1,599` stars), `k8s/`, Compose, and container images. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); security vendors monetize hosted supply-chain graphs. |
| **Sales Motion & Adoption Loop** | Adopted once teams outgrow isolated single-repo SBOM files (`Syft`/`Trivy`). |
| **Ecosystem, Partnerships & Moats** | `TECHNICAL_ADVISORY_MEMBERS`, `GUAC_FRIENDS.md`, and GraphQL metadata model. |
| **Retention, Expansion & Risks** | Slow tagging cadence (~9 months since `v1.1.0`) tests enterprise adoption confidence. |

### Sharbh Counter-GTM Playbook

* **Zero local graph bloat:** Keep developer machines free of multi-container GraphQL stacks.
* **Open-format `Interop`:** Emit standard SBOMs and receipts locally; feed remote `GUAC` clusters optionally (`ADR-0008`).
* **Cadence transparency:** Flag the ~9-month tag gap honestly during tool selection.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes GUAC Effective Today

* Offers an **`Apache-2.0`** GraphQL supply-chain graph (`1,599` stars, `62` open issues) that links SBOMs, attestations, and advisories across services (`guac.yaml`, `k8s/`, `SECURITY-INSIGHTS.yml`).

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps `GUAC` collectors and GraphQL services strictly out-of-process (`ADR-0008`).
* **Signed artifact pipeline:** Pairs clean local verification receipts in `srx-verify` with `Syft`, `Cosign`, `Sigstore`, and `Trivy`.
* **Honest maintenance tracking:** Discloses the ~9-month gap since `v1.1.0` (`2026-03-13`) transparently.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing full organizational dependency graphs through unauthenticated APIs.
* Running multi-container supply-chain graph databases on developer laptops.
* Deploying unpinned floating `main` images without reproducible digest checks.

---

## Primary Sources

* [guacsec/guac Repository (Apache-2.0)](https://github.com/guacsec/guac)
* [GUAC Official Site](https://guac.sh)
* [GUAC `v1.1.0` Release Notes](https://github.com/guacsec/guac/releases/tag/v1.1.0)
* [GUAC `LICENSE` (Apache-2.0)](https://github.com/guacsec/guac/blob/main/LICENSE)
* [GUAC `SECURITY.md`](https://github.com/guacsec/guac/blob/main/SECURITY.md)

---

## Cross-References

* [Syft Dossier](../syft/README.md)
* [Trivy Dossier](../trivy/README.md)
* [Cosign Dossier](../cosign/README.md)
* [Sigstore Dossier](../sigstore/README.md)
* [SLSA Verifier Dossier](../slsa-verifier/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
