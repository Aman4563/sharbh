# Altinity ClickHouse Operator

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [Altinity/clickhouse-operator](https://github.com/Altinity/clickhouse-operator) *(`altinity.com`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`, `NOTICE`, and `THIRD_PARTY_NOTICES.md` verified)
* **Language / Stack:** **Go** Kubernetes operator for ClickHouse analytics clusters (`cmd/`, `pkg/`, `config/`, `deploy/`, `dev/`, `dockerfile/`, `docs/`, `grafana-dashboard/`, `hack/`, `release/`, `releases/`, `tests/`, `tools/`, `devspace.yaml`, `go.mod`, `go.sum`, `CHANGELOG.md`, `CONTRIBUTING.md`, `LICENSE`, `NOTICE`, `README.md`, `THIRD_PARTY_NOTICES.md`, `.gitsecret`, `.yamllint.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Altinity ClickHouse Operator** (`Altinity/clickhouse-operator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Altinity/clickhouse-operator` | SPDX `Apache-2.0` | release `release-0.28.1` | stars `2,591` | pushed `2026-12-26` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes operator (`cmd/`) deployed via `deploy/` manifests and `kubectl`. |
| **TUI** | None | Headless Kubernetes ClickHouse operator and YAML CRDs only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Database operator; ships `devspace.yaml` for contributor loops only. |
| **Web** | Partial | Bundles `grafana-dashboard/` monitoring templates; vendor docs at `altinity.com`. |
| **Mobile** | None | Cluster OLAP database operator only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,591` stars, `606` forks, and `58` open issues on `Altinity/clickhouse-operator` (`master` branch).
* **Verified releases:** `release-0.28.1` (`2026-12-25`), `release-0.28.0` (`2026-12-07`), `release-0.27.4` (`2026-09-24`), `release-0.27.3` (`2026-08-12`), and `release-0.27.2` (`2026-07-23`), pushed `2026-12-26`.
* **No root `SECURITY.md` observed:** Top-level tree check returned `LICENSE`, `NOTICE`, `THIRD_PARTY_NOTICES.md`, `CHANGELOG.md`, `CONTRIBUTING.md`, and `.gitsecret`, with no root `SECURITY.md` visible.
* **Attribution & monitoring assets:** Ships `NOTICE`, `THIRD_PARTY_NOTICES.md`, `grafana-dashboard/`, and `releases/`.

---

## Core Concepts and Technical Mechanisms

* **Declarative ClickHouse clusters (`cmd/`, `pkg/`):** Provisions, scales, configures, and upgrades sharded and replicated ClickHouse clusters via Kubernetes custom resources.
* **Operational manifests (`deploy/`, `config/`):** Ships install YAML, RBAC templates, and sample cluster definitions ready for GitOps adoption.
* **Observability dashboards (`grafana-dashboard/`):** Bundles ClickHouse cluster metrics views compatible with `Prometheus` and `Grafana`.
* **Rapid release cadence (`release-0.28.1`, `release-0.28.0`, `release-0.27.4`):** Ships fresh patches right into late December `2026` (`2026-12-25`).
* **Low open-issue backlog (`58` open issues, `2,591` stars):** Clean day-to-day triage across `606` forks.
* **Notice & dependency attribution (`LICENSE`, `NOTICE`, `THIRD_PARTY_NOTICES.md`):** Documents **`Apache-2.0`** distribution and upstream notices transparently.
* **Release history ledger (`release/`, `releases/`, `CHANGELOG.md`):** Tracks historical manifest snapshots and upgrade notes in-tree.
* **Contributor loop (`dev/`, `devspace.yaml`, `dockerfile/`, `tools/`):** Uses `DevSpace` configs and container recipes for operator testing.
* **Automated test suites (`tests/`, `hack/`, `.yamllint.yaml`):** Validates cluster provisioning, scaling, and YAML syntax across releases.
* **Secret hygiene (`.gitsecret`):** Marks encrypted test/repo secret management explicitly in root.
* **Why Sharbh uses it as Interop:** Sharbh uses pure-Rust local storage for ADE state and classifies **`Apache-2.0`** `Altinity ClickHouse Operator` strictly as an optional remote OLAP-database **`Interop`** operator (`ADR-0008`).

```mermaid
flowchart LR
    CR["ClickHouseInstallation CRs"] --> Op["ClickHouse Operator (0.28.1)"]
    Op --> Pods["Sharded ClickHouse Pods + PVCs"]
    Op --> Dash["grafana-dashboard/ Telemetry"]
    Peers["MariaDB Op / CNPG (Peers)"] --> Pods
    Sharbh["Sharbh / srx-verify (OLAP Op Interop)"] --> Op
```

---

## Release Notes and Feature Evolution

* **`release-0.28.1` (`2026-12-25`, pushed `2026-12-26`, `2,591` stars, `Apache-2.0`):** Very fresh Christmas `2026` patch following `release-0.28.0` (`2026-12-07`) and `release-0.27.4` (`2026-09-24`).
* **Steady minor evolution:** Six tagged releases inside six months show consistent Altinity engineering velocity.
* **Focused backlog (`58` open issues, `606` forks):** Mature, dependable operator for self-hosted ClickHouse fleets.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/`, `config/`, `grafana-dashboard/`, `devspace.yaml`, `CHANGELOG.md`, and `go.mod`.
* **Security scope:** Store database passwords inside external secret managers or Kubernetes Secrets (never plaintext CRs), restrict operator RBAC to target namespaces, enforce TLS between ClickHouse replicas and clients, pin `release-0.28.1`, and note the absent root `SECURITY.md`.
* **Keybindings:** None; headless Kubernetes operator and `grafana-dashboard/` views.

---

## Developer Workflow Analysis

1. **Pin operator & DB version:** Match `release-0.28.1` against the target ClickHouse server release line before rollout.
2. **Deploy into scoped NS:** Apply `deploy/` manifests with namespace-scoped RBAC and encrypted secret mounts.
3. **Wire `grafana-dashboard/`:** Monitor query latency, replication lag, and disk usage during schema changes.
4. **Archive cluster receipts:** Record pinned `release-0.28.1` tags, backup tests, and restore verification inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,591` stars, `606` forks, and `58` open issues on `Altinity/clickhouse-operator` (`Apache-2.0`).
* **Cluster failover & shard-rebalance speed:** `Unmeasured` inside the Sharbh benchmark harness.
* **Operator idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, Altinity bulletins, and NVD for current CVEs (no CVEs invented). Also note no root `SECURITY.md` appeared in the `HEAD` tree listing.
* **Secret exposure in CR specs:** Inline user hashes or credentials inside declarative cluster manifests risk leaking into Git history.
* **Stateful upgrade risk:** Bad ClickHouse config or version jumps can stall replicated shards or corrupt table metadata without verified backups.
* **Coordination complexity:** Production clusters often require pairing ClickHouse Keeper/ZooKeeper reliably beside operator pods.

---

## Architectural Trade-offs and Limitations

* **Self-hosted K8s operator vs. managed OLAP cloud:** Full control over VPC, storage, and **`Apache-2.0`** software without SaaS markup, while shifting backup, Keeper, and disk ops onto internal SREs.
* **Dedicated ClickHouse focus vs. general DB operators:** Specialized strictly for ClickHouse analytics clusters beside `CloudNativePG` (Postgres) and `MariaDB Operator` (OLTP).
* **External `Interop` vs. embedded runtime:** Sharbh keeps database operators strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Active **`Apache-2.0`** operator (`release-0.28.1`, `2,591` stars). | No root `SECURITY.md` observed in repository listing. |
| `58` issues, `NOTICE`, `THIRD_PARTY_NOTICES.md`, dashboards. | Stateful backups & Keeper coordination stay operator duty. |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for observability, log, and telemetry backends. | Managed ClickHouse Cloud trims self-hosted operator demand. |
| Pairs with `Prometheus` and `Grafana` via bundled views. | Misconfigured CR upgrades can stall replicated shards. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Altinity ClickHouse Operator` as an optional remote analytics-database **`Interop`** target beside `CloudNativePG` and `MariaDB Operator` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | ClickHouse Op (`0.28.1`) | MariaDB Op (`26.10.2`) | CloudNativePG (Peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`MIT`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (operator) | Go (operator) | Go (operator) | Pure Rust (`srx-verify`) |
| Primary focus | ClickHouse OLAP | MariaDB OLTP | Postgres OLTP | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund NVMe PVCs, backups, Keeper HA, and database SRE operations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data / platform engineer:** Wants declarative sharded ClickHouse clusters managed through GitOps (`release-0.28.1`).
* **SRE / operator:** Wants bundled `grafana-dashboard/` views, `58`-issue responsiveness, and `THIRD_PARTY_NOTICES.md`.
* **Developer:** Wants repeatable staging analytics clusters matching production schemas.
* **Switching costs and lock-in:** Moderate-to-high — ClickHouse SQL schemas and large analytical data volumes carry heavy migration cost.

---

## STRIDE Threat Model

| Category | Risk in ClickHouse Operator (`0.28.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthorized client hits unauth HTTP port | Enforce TLS and auth on all DB listeners |
| **Tampering** | Compromised CR alters cluster settings | Lock CRDs via GitOps review and RBAC |
| **Repudiation** | Missing audit of schema/user edits | Log operator and DB query audits externally |
| **Information Disclosure** | Plaintext creds leaked in Git CR YAML | Reference Kubernetes/external Secrets only |
| **Denial of Service** | Unbounded query exhausts shard RAM | Set user quotas and disk monitoring alerts |
| **Elevation of Privilege** | Cluster-wide operator SA abused | Scope operator RBAC to target namespaces |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Keeper quorum loss | Critical | Low | Halted replicated writes | Quorum health alert | Restore Keeper node and verify sync |
| Disk full on shard PVC | High | Medium | Read-only / crashed shard | `grafana-dashboard/` alert | Expand PVC and drop stale partitions |
| Credential committed in Git | High | Low | DB unauthorized access | Secret scanner check | Rotate creds and move to Secret ref |
| Missing `SECURITY.md` delay | Low | Low | Slower advisory routing | Security review | Use Altinity/GitHub private advisory |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Analytics, observability, and data-platform teams self-hosting ClickHouse on Kubernetes. |
| **Positioning & Messaging** | Markets production ClickHouse cluster management on Kubernetes (`altinity.com`). |
| **Distribution & Acquisition Channels** | Distributed via `Altinity/clickhouse-operator` (`2,591` stars), `deploy/` YAML, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Altinity sells managed ClickHouse cloud and support. |
| **Sales Motion & Adoption Loop** | Adopted when teams run heavy log/analytics pipelines inside their own Kubernetes VPC. |
| **Ecosystem, Partnerships & Moats** | `606` forks, mature `release-0.28.1` track, and bundled `grafana-dashboard/` ops UX. |
| **Retention, Expansion & Risks** | Competes against ClickHouse Cloud and ClickHouse's own managed SaaS offerings. |

### Sharbh Counter-GTM Playbook

* **Zero local DB-operator bloat:** Keep developer laptops clean of OLAP cluster operators.
* **Clean remote `Interop`:** Track pinned `release-0.28.1` tags, backup tests, and Secret refs in `srx-verify` (`ADR-0008`).
* **Disclosure candor:** Flag the absent root `SECURITY.md` transparently.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Altinity ClickHouse Operator Effective Today

* Offers a dependable **`Apache-2.0`** ClickHouse Kubernetes operator (`release-0.28.1`, `2,591` stars, `58` issues) with `grafana-dashboard/`, `NOTICE`, `THIRD_PARTY_NOTICES.md`, and fresh patches.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves stateful OLAP operators strictly out-of-process (`ADR-0008`).
* **Backup & secret receipts:** Records Secret-ref checks, TLS gating, and pinned versions in `srx-verify`.
* **Peer alignment:** Sits beside `MariaDB Operator` and `CloudNativePG` dossiers in Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Storing plaintext database passwords inside Git-tracked custom resources.
* Upgrading sharded stateful databases without tested backups and Keeper quorum checks.
* Exposing unauthenticated ClickHouse HTTP/native ports outside private VPCs.

---

## Primary Sources

* [Altinity/clickhouse-operator Repository (Apache-2.0)](https://github.com/Altinity/clickhouse-operator)
* [Altinity Official Site](https://altinity.com)
* [ClickHouse Operator `release-0.28.1` Notes](https://github.com/Altinity/clickhouse-operator/releases/tag/release-0.28.1)
* [ClickHouse Operator `LICENSE` (Apache-2.0)](https://github.com/Altinity/clickhouse-operator/blob/master/LICENSE)
* [ClickHouse Operator `NOTICE`](https://github.com/Altinity/clickhouse-operator/blob/master/NOTICE)

---

## Cross-References

* [MariaDB Operator Dossier](../mariadb-operator/README.md)
* [CloudNativePG Dossier](../cloudnative-pg/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
