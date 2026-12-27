# Zalando Postgres Operator

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [zalando/postgres-operator](https://github.com/zalando/postgres-operator) *(`postgres-operator.readthedocs.io`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes operator managing PostgreSQL clusters, connection poolers, backups, and a web UI (`cmd/`, `pkg/`, `charts/`, `manifests/`, `pooler/`, `logical-backup/`, `ui/`, `docker/`, `docs/`, `e2e/`, `hack/`, `mocks/`, `go.mod`, `go.sum`, `Makefile`, `delivery.yaml`, `mkdocs.yml`, `build-ci.sh`, `run_operator_locally.sh`, `CODEOWNERS`, `CONTRIBUTING.md`, `LICENSE`, `MAINTAINERS`, `README.md`, `SECURITY.md`, `.flake8`, `.golangci.yml`, `.zappr.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Zalando Postgres Operator** (`zalando/postgres-operator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `zalando/postgres-operator` | SPDX `MIT` | release `v2.0.3` | stars `5,280` | pushed `2026-12-23` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes operator (`cmd/`) deployed via `charts/` and `manifests/`, with local execution helper `run_operator_locally.sh`. |
| **TUI** | None | Headless Kubernetes database operator and YAML CRDs only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster database operator; no bundled IDE extension. |
| **Web** | Partial | Ships an optional web management console under `ui/` plus docs hosted at `postgres-operator.readthedocs.io`. |
| **Mobile** | None | Cluster PostgreSQL operator only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `5,280` stars, `1,098` forks, and `480` open issues on `zalando/postgres-operator` (`master` branch).
* **Verified releases:** `v2.0.3` (`2026-10-02`), `v2.0.2` (`2026-08-20`), `v2.0.1` (`2026-07-29`), `v2.0.0` (`2026-07-27`), and `v1.15.1` (`2025-12-18`), pushed `2026-12-23`.
* **Companion components:** Repository bundles `pooler/`, `logical-backup/`, and `ui/` alongside the core Go operator (`cmd/`, `pkg/`).
* **Governance & security hygiene:** Root tracks `CODEOWNERS`, `CONTRIBUTING.md`, `LICENSE`, `MAINTAINERS`, `SECURITY.md`, and `.golangci.yml`.

---

## Core Concepts and Technical Mechanisms

* **Declarative PostgreSQL CRDs (`cmd/`, `pkg/`, `manifests/`):** Creates and manages PostgreSQL clusters on Kubernetes from versioned custom resource manifests.
* **Bundled connection pooler (`pooler/`):** Ships pooler artifacts alongside the operator to limit direct database connections per pod.
* **Logical backup companion (`logical-backup/`):** Provides scheduled logical dump tooling separate from core database pod reconciliation.
* **Optional web console (`ui/`):** Exposes cluster provisioning and status views outside the headless operator control loop.
* **Helm and raw manifests (`charts/`, `manifests/`):** Supports both chart-based and manifest-driven cluster installations.
* **Major `v2.0` transition (`v2.0.3`, `v2.0.2`, `v2.0.0`):** Moved from `v1.15.1` (`2025-12-18`) to the `v2.0.x` line in July `2026`, followed by three patch releases.
* **High community footprint (`5,280` stars, `1,098` forks):** Widely adopted open-source Kubernetes PostgreSQL operator outside cloud-managed RDS offerings.
* **Large open backlog (`480` open issues):** Reflects long-lived production edge cases across upgrades, backups, and multi-component packaging.
* **End-to-end and CI tooling (`e2e/`, `mocks/`, `delivery.yaml`, `build-ci.sh`):** Validates operator loops through mocks and cluster E2E tests.
* **Documentation and linting (`docs/`, `mkdocs.yml`, `.golangci.yml`, `.flake8`):** Tracks Go and Python companion checks cleanly across `master`.
* **Security reporting (`SECURITY.md`, `CODEOWNERS`, `MAINTAINERS`):** Publishes root vulnerability disclosure policy and reviewer ownership.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer machines free of Kubernetes database operators and classifies **`MIT`** `Zalando Postgres Operator` strictly as a remote OLTP database **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CR["PostgreSQL CRD Manifest"] --> Op["Zalando Postgres Operator (v2.0.3)"]
    Op --> DB["PostgreSQL Stateful Pods"]
    Op --> Pool["Connection Pooler (pooler/)"]
    Op --> Bkp["Logical Backup (logical-backup/)"]
    UI["Optional Web Console (ui/)"] --> Op
    Sharbh["Sharbh / srx-verify (OLTP Interop)"] --> Op
```

---

## Release Notes and Feature Evolution

* **`v2.0.3` (`2026-10-02`, pushed `2026-12-23`, `5,280` stars, `MIT`):** Latest patch on the `v2.0.x` line after `v2.0.2` (`2026-08-20`), `v2.0.1` (`2026-07-29`), and `v2.0.0` (`2026-07-27`).
* **Active `v2` transition from `v1.15.1` (`2025-12-18`):** Nearly seven months elapsed between `v1.15.1` and `v2.0.0`, followed by steady stabilization patches.
* **Backlog weight (`480` open issues):** Demands careful release-note review and staging tests before major cluster upgrades.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `manifests/`, `pooler/`, `logical-backup/`, `ui/`, `delivery.yaml`, and `go.mod`.
* **Security scope:** Keep the optional `ui/` console behind SSO and RBAC, isolate `logical-backup/` object-store credentials in dedicated secrets, verify `v2.0.3` upgrade compatibility from `v1.15.x`, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; Kubernetes operator, YAML CRDs, and optional web UI.

---

## Developer Workflow Analysis

1. **Pin `v2.0.3` charts and manifests:** Align CRDs, operator image, `pooler/`, and `logical-backup/` tags before rollout.
2. **Provision cluster manifests:** Define PostgreSQL version, storage class, resource limits, and role policies in Git.
3. **Verify backup restore drills:** Test `logical-backup/` restores in isolated namespaces before production cutover.
4. **Record verification receipts:** Log pinned `v2.0.3` versions, restore timing, and access policies in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,280` stars, `1,098` forks, and `480` open issues on `zalando/postgres-operator` (`MIT`).
* **Failover time & backup throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Operator idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Open issue backlog (`480` issues):** Long-running production deployments surface edge cases across storage, failover, and `v1` to `v2` upgrades.
* **Optional `ui/` exposure risk:** Exposing the bundled web console without auth middleware reveals cluster metadata and provisioning paths.
* **Backup credential sprawl:** Broad bucket credentials for `logical-backup/` increase blast radius if a dump pod is compromised.

---

## Architectural Trade-offs and Limitations

* **All-in-one operator repo vs. minimal CRD controller:** Bundling `pooler/`, `logical-backup/`, and `ui/` simplifies initial setup while widening surface area and maintenance scope.
* **`MIT` community operator vs. managed cloud SQL:** Eliminates software license fees while shifting HA failover, disk tuning, and patch testing to platform teams.
* **External `Interop` vs. embedded runtime:** Sharbh keeps OLTP database operators strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`MIT`** PostgreSQL operator (`5,280` stars). | Large `480`-issue backlog across components. |
| Bundles `pooler/`, `logical-backup/`, `ui/`, `SECURITY.md`. | `v1` to `v2` upgrade changes need staging tests. |

| Opportunities | Threats |
| :--- | :--- |
| Standard self-hosted OLTP alternative to managed RDS. | Newer K8s Postgres operators compete for new teams. |
| `v2.0.x` patch cadence stabilizes long-term deployments. | Managed cloud databases remove operator maintenance. |

* **Strategic takeaway:** Keep **`MIT`** `Zalando Postgres Operator` as a scoped remote OLTP **`Interop`** target beside `MariaDB Operator` and `Altinity ClickHouse Operator` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Zalando Postgres Op (`v2.0.3`) | MariaDB Operator | ClickHouse Operator | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`MIT`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (operator + `ui/`) | Go (operator) | Go (operator) | Pure Rust (`srx-verify`) |
| Primary focus | PostgreSQL OLTP | MariaDB OLTP | ClickHouse OLAP | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** OSS license; teams fund persistent volumes, backup object storage, failover drills, and DBA effort.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants GitOps-managed PostgreSQL clusters, `pooler/` configs, and `charts/` across Kubernetes environments (`v2.0.3`).
* **SRE / operator:** Wants repeatable `logical-backup/` runs, `SECURITY.md` reporting, and clear failover procedures.
* **Developer:** Wants self-service PostgreSQL instances via concise CRD manifests without filing manual DBA tickets.
* **Switching costs and lock-in:** Low for SQL data (standard PostgreSQL dumps), moderate for operator-specific CRD schemas and `ui/` automation.

---

## STRIDE Threat Model

| Category | Risk in Zalando Postgres Operator (`v2.0.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged client connects to database or `ui/` | Require TLS certs and SSO auth |
| **Tampering** | Broad RBAC alters PostgreSQL CRD specs | Gate cluster manifests behind GitOps review |
| **Repudiation** | Missing record of manual failover or UI action | Export operator and DB audit logs externally |
| **Information Disclosure** | Exposed `ui/` or backup bucket leaks rows | Encrypt backups and block public `ui/` routes |
| **Denial of Service** | Connection storm exhausts PostgreSQL slots | Route apps through `pooler/` with strict limits |
| **Elevation of Privilege** | Compromised backup pod reads other secrets | Scope `logical-backup/` RBAC to single namespace |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `v1` to `v2` upgrade mismatch | High | Medium | Database reconcile stall | Operator log & readiness probe | Stage upgrade and roll back pinned chart |
| Unverified backup archive | High | Medium | Data loss during incident | Scheduled restore drill alert | Fix `logical-backup/` config and re-run dump |
| Exposed `ui/` console | High | Low | Cluster topology disclosure | Ingress auth audit | Fail closed behind SSO proxy |
| Connection exhaustion | High | Medium | App query timeouts | Pooler saturation metric | Tune `pooler/` caps and pod limits |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineering, SRE, and backend teams running self-managed PostgreSQL on Kubernetes. |
| **Positioning & Messaging** | Markets creating and managing PostgreSQL clusters inside Kubernetes (`postgres-operator.readthedocs.io`). |
| **Distribution & Acquisition Channels** | Distributed via `zalando/postgres-operator` (`5,280` stars), Helm `charts/`, and raw `manifests/`. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); no hosted SaaS tier in repository metadata. |
| **Sales Motion & Adoption Loop** | Adopted organically by teams wanting full PostgreSQL control without cloud RDS lock-in. |
| **Ecosystem, Partnerships & Moats** | `5,280` stars, `1,098` forks, bundled `pooler/`, `logical-backup/`, and `ui/`. |
| **Retention, Expansion & Risks** | `480` open issues and competing Kubernetes Postgres operators challenge retention. |

### Sharbh Counter-GTM Playbook

* **Zero local DB operator bloat:** Keep developer laptops free of Kubernetes database controllers.
* **Clean remote `Interop`:** Record pinned `v2.0.3` tags, backup restore checks, and SSO policies in `srx-verify` (`ADR-0008`).
* **License clarity:** Document upstream **`MIT`** status separately while Sharbh core remains strictly **`Apache-2.0`**.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Zalando Postgres Operator Effective Today

* Provides a widely adopted **`MIT`** Kubernetes PostgreSQL operator (`v2.0.3`, `5,280` stars, `1,098` forks) with bundled `pooler/`, `logical-backup/`, `ui/`, and `SECURITY.md`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves PostgreSQL cluster lifecycle operators strictly out-of-process (`ADR-0008`).
* **Operational receipts:** Tracks pinned `v2.0.3` versions, restore drills, and `ui/` auth checks inside `srx-verify`.
* **License boundary:** Keeps Sharbh core strictly **`Apache-2.0`** while documenting upstream **`MIT`** terms.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing optional database management web consoles without SSO and RBAC enforcement.
* Shipping database backup jobs without automated restore verification.
* Running cluster OLTP operators inside local developer ADE binaries.

---

## Primary Sources

* [zalando/postgres-operator Repository (MIT)](https://github.com/zalando/postgres-operator)
* [Zalando Postgres Operator Documentation](https://postgres-operator.readthedocs.io/)
* [Zalando Postgres Operator `v2.0.3` Release Notes](https://github.com/zalando/postgres-operator/releases/tag/v2.0.3)
* [Zalando Postgres Operator `LICENSE` (MIT)](https://github.com/zalando/postgres-operator/blob/master/LICENSE)
* [Zalando Postgres Operator `SECURITY.md`](https://github.com/zalando/postgres-operator/blob/master/SECURITY.md)

---

## Cross-References

* [MariaDB Operator Dossier](../mariadb-operator/README.md)
* [Altinity ClickHouse Operator Dossier](../clickhouse-operator/README.md)
* [K8up Dossier](../k8up/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
