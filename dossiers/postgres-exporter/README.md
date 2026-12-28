# postgres_exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-community/postgres_exporter](https://github.com/prometheus-community/postgres_exporter) *(alias `wrouesnel/postgres_exporter`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** Prometheus metrics exporter for PostgreSQL (`cmd/`, `collector/`, `config/`, `docs/`, `exporter/`, `internal/`, `postgres_mixin/`, `queries.yaml`, `Dockerfile`, `SECURITY.md`, `MAINTAINERS.md`, `NOTICE`, `VERSION`, `AGENTS.md`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `.chloggen/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **postgres_exporter** (`prometheus-community/postgres_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-community/postgres_exporter` | SPDX `Apache-2.0` | release `v0.21.1` | stars `3,671` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a daemon configured via CLI flags (`cmd/`, `VERSION`). |
| **TUI** | None | Headless database metrics exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | Partial | Exposes HTTP `/metrics` Prometheus scrape endpoint (`exporter/`, `config/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,671` stars, `881` forks, and `90` open issues on `prometheus-community/postgres_exporter` (`master` branch).
* **Verified releases:** `v0.21.1` (`2026-11-18`), `v0.21.0` (`2026-11-18`), `v0.20.1` (`2026-07-08`), `v0.20.0` (`2026-06-29`), and `v0.19.1` (`2026-02-25`), pushed `2026-12-28`.
* **Verified org transfer:** Former `wrouesnel/postgres_exporter` redirects cleanly to `prometheus-community/postgres_exporter`.
* **Governance & security hygiene:** Tracks `SECURITY.md`, `MAINTAINERS.md`, `NOTICE`, `VERSION`, `AGENTS.md`, `.promu.yml`, `.golangci.yml`, `.yamllint`, and `.chloggen/`.

---

## Core Concepts and Technical Mechanisms

* **PostgreSQL collector architecture (`collector/`, `exporter/`, `internal/`):** Queries PostgreSQL system views and exports Prometheus counters, gauges, and histograms over HTTP.
* **Custom query definitions (`queries.yaml`, `config/`):** Lets operators declare supplementary SQL metrics while balancing query cost and label cardinality.
* **Observability mixin (`postgres_mixin/`):** Ships reusable Grafana dashboards and Prometheus alert rules beside the exporter binary.
* **Active pre-1.0 release cadence (`v0.21.1`, `v0.21.0`, `v0.20.1`, `v0.20.0`, `v0.19.1`):** Five releases shipped across nine months through November `2026`, with commits pushed `2026-12-28`.
* **Community governance (`MAINTAINERS.md`, `NOTICE`, `SECURITY.md`, `.chloggen/`):** Maintained under `prometheus-community` with zero published GitHub Security Advisories (`2026-12-28` HTTP 200).
* **Agent-ready docs (`AGENTS.md`, `docs/`):** Documents contributor conventions and exporter setup guidance.
* **Prometheus build tooling (`.promu.yml`, `.golangci.yml`, `.yamllint`, `Dockerfile`):** Standardizes static Go binary packaging and lint gates.
* **Org transfer continuity (`wrouesnel/postgres_exporter`):** Preserves historical links via clean redirect.
* **High fork engagement (`881` forks across `3,671` stars):** Widely embedded in Kubernetes PostgreSQL stacks (`cloudnative-pg`, `zalando-postgres-operator`).
* **Database credential boundary:** Requires a dedicated read-only monitoring role with scoped `pg_monitor` grants to avoid over-privileged DSNs.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `postgres_exporter` strictly as an optional external database-metrics **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    PG["PostgreSQL / cloudnative-pg"] --> Exp["postgres_exporter (v0.21.1)"]
    Exp --> Scrape["HTTP /metrics Endpoint"]
    Prom["prometheus / prometheus-operator"] --> Scrape
    Mix["postgres_mixin/ Alerts"] --> Prom
    Sharbh["Sharbh / srx-verify (DB Metrics Interop)"] --> Exp
```

---

## Release Notes and Feature Evolution

* **`v0.21.1` (`2026-11-18`, pushed `2026-12-28`, `3,671` stars, `Apache-2.0`):** Same-day patch following `v0.21.0` (`2026-11-18`), after `v0.20.1` (`2026-07-08`), `v0.20.0` (`2026-06-29`), and `v0.19.1` (`2026-02-25`).
* **Regular quarterly cadence:** Steady collector updates aligned with recent PostgreSQL releases.
* **Same-day December activity:** Pushes landed on `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/`, `queries.yaml`, `docs/`, `postgres_mixin/`, and DSN environment variables.
* **Security scope:** Supply database credentials via read-only monitoring roles and secret files rather than command-line flags, review custom `queries.yaml` SQL for load and cardinality safety, restrict `/metrics` ingress to authorized scrapers, pin `v0.21.1` digests, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless metrics daemon.

---

## Developer Workflow Analysis

1. **Pin verified image (`v0.21.1`):** Lock container digests matching the target PostgreSQL cluster.
2. **Create least-privilege role:** Bind DSNs strictly to read-only monitoring permissions (`pg_monitor`).
3. **Review `queries.yaml`:** Cap expensive table scans and high-cardinality labels before scraping in production.
4. **Archive receipts:** Store `v0.21.1` pins and collector configs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,671` stars, `881` forks, and `90` open issues on `prometheus-community/postgres_exporter` (`Apache-2.0`).
* **Scrape latency & DB query overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `prometheus-community/postgres_exporter`; follow `SECURITY.md`.
* **CLI DSN secret leak:** Passing PostgreSQL passwords directly in process arguments exposes credentials inside process lists.
* **Expensive custom queries:** Unbounded SQL in `queries.yaml` can add lock or CPU pressure onto production databases during scrape storms.
* **Pre-1.0 minor drift:** `v0.21.x` metric changes require checking `CHANGELOG.md` and `postgres_mixin/` alerts during upgrades.

---

## Architectural Trade-offs and Limitations

* **External `postgres_exporter` vs. native operator metrics:** Works universally across managed and self-hosted PostgreSQL instances, whereas `cloudnative-pg` exposes built-in metrics directly.
* **Go daemon vs. pure Rust:** Community Prometheus standard, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps database exporters strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `3,671` stars, `881` forks, zero CVEs. | Pre-1.0 `v0.21.x` churn; `90` open issues. |
| `SECURITY.md`, `NOTICE`, `postgres_mixin/`. | Custom `queries.yaml` can overload DBs. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `zalando-postgres-operator` & RDS. | `cloudnative-pg` bundles native metrics. |
| Broad `prometheus-community` adoption. | OTel receivers compete for unified agents. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `postgres_exporter` strictly as an optional external database-metrics **`Interop`** target beside `prometheus`, `cloudnative-pg`, and `zalando-postgres-operator` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | postgres_exporter (`v0.21.1`) | mysqld_exporter (`v0.21.0`) | cloudnative-pg | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Daemon) | Go (Daemon) | Go (Operator) | Pure Rust (`srx-verify`) |
| Primary target | PostgreSQL | MySQL/MariaDB | K8s Postgres | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund scrape storage, DB monitoring role hygiene, and query tuning.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized Prometheus PostgreSQL dashboards (`postgres_mixin/`) across managed and self-hosted databases (`v0.21.1`).
* **SRE / operator:** Wants read-only monitoring roles with safe scrape timeouts and zero DB impact.
* **Developer:** Consumes exported connection and lock metrics indirectly when troubleshooting slow queries.
* **Switching costs and lock-in:** Low — exposes standard Prometheus OpenMetrics text over HTTP.

---

## STRIDE Threat Model

| Category | Risk in postgres_exporter (`v0.21.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue listener serves fake DB metrics | Enforce TLS & scraper allowlists |
| **Tampering** | Malicious `queries.yaml` alters SQL | Lock query configs under GitOps PR review |
| **Repudiation** | Missing record of collector edits | Hash `config/` & `v0.21.1` in `srx-verify` |
| **Information Disclosure** | DSN password exposed in flags or `/metrics` | Load creds from secret files & firewall port |
| **Denial of Service** | Slow SQL queries exhaust DB pool | Cap scrape timeouts & review custom queries |
| **Elevation of Privilege** | Superuser DSN used for scraping | Enforce read-only `pg_monitor` role only |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Superuser DSN compromise | Critical | Low | Full database exposure | Auth/RBAC audit | Rotate creds & drop extra grants |
| Scrape query DB spike | High | Medium | Elevated query latency | DB CPU & scrape duration | Disable heavy collector / tune SQL |
| Public `/metrics` leak | Medium | Medium | Schema/role disclosure | Port scan alert | Bind private network & TLS |
| Breaking `v0.21.x` metric rename | Low | Medium | Blank Grafana panels | Missing alert metric | Update `postgres_mixin/` rules |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers, DBAs, and SREs monitoring PostgreSQL with `prometheus`. |
| **Positioning & Messaging** | Canonical Prometheus exporter for PostgreSQL server metrics (`prometheus-community`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`3,671` stars), `.promu.yml`, containers, and Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); neutral `prometheus-community` stewardship. |
| **Sales Motion & Adoption Loop** | Pull-through adoption alongside `prometheus` and `prometheus-operator`. |
| **Ecosystem, Partnerships & Moats** | `881` forks, `postgres_mixin/`, `SECURITY.md`, zero advisories. |
| **Retention, Expansion & Risks** | Built-in operator exporters (`cloudnative-pg`) reduce sidecar needs on K8s. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave DB exporters external.
* **Read-only `Interop`:** Record `v0.21.1` pins and query config hashes inside `srx-verify` (`ADR-0008`).
* **No CLI passwords:** Reject secret-bearing command-line flags across exporter deployments.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes postgres_exporter Effective Today

* Provides the leading **`Apache-2.0`** Prometheus PostgreSQL exporter (`v0.21.1`, `3,671` stars, `881` forks, `90` issues) with `SECURITY.md`, `NOTICE`, `postgres_mixin/`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go database exporters strictly out-of-process (`ADR-0008`).
* **Config receipts:** Tracks `v0.21.1` digests and `queries.yaml` hashes inside `srx-verify`.
* **Peer alignment:** Sits beside `prometheus`, `prometheus-operator`, `cloudnative-pg`, and `zalando-postgres-operator` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Passing database credentials inside plain command-line flags.
* Running unreviewed custom SQL collectors against latency-sensitive production primaries.
* Embedding Go telemetry exporters inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus-community/postgres_exporter Repository (Apache-2.0)](https://github.com/prometheus-community/postgres_exporter)
* [postgres_exporter `v0.21.1` Release Notes](https://github.com/prometheus-community/postgres_exporter/releases/tag/v0.21.1)
* [postgres_exporter `SECURITY.md`](https://github.com/prometheus-community/postgres_exporter/blob/master/SECURITY.md)
* [postgres_exporter `LICENSE` (Apache-2.0)](https://github.com/prometheus-community/postgres_exporter/blob/master/LICENSE)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [Prometheus Operator Dossier](../prometheus-operator/README.md)
* [CloudNativePG Dossier](../cloudnative-pg/README.md)
* [Zalando Postgres Operator Dossier](../zalando-postgres-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
