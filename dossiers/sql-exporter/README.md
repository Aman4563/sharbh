# SQL Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [burningalchemist/sql_exporter](https://github.com/burningalchemist/sql_exporter)
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.10`) database-agnostic Prometheus SQL query exporter (`cmd/sql_exporter/main.go`, `aws_iam*.go`, `collector.go`, `config/`, `documentation/`, `drivers*.go`, `errors/`, `examples/`, `exporter.go`, `helm/`, `job.go`, `metric.go`, `packaging/`, `query.go`, `reload.go`, `sql.go`, `target.go`, `tls_mysql.go`, `warmup.go`, `CONTRIBUTING.md`, `Dockerfile`, `Dockerfile.multi-arch`, `Makefile`, `README.md`, `SECURITY.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SQL Exporter** (`burningalchemist/sql_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `burningalchemist/sql_exporter` | SPDX `MIT` | release `0.25.1` | stars `615` | pushed `2026-12-24` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Exporter binary (`cmd/sql_exporter/main.go`) listening on `:9399`; supports `-config.check` and Windows service mode (`minwinsvc`). |
| **TUI** | None | Headless database metrics exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | None | Exposes HTTP `/metrics` on `:9399` and optional reload handler (`-web.enable-reload`); docs at `https://burningalchemist.github.io/sql_exporter/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `615` stars, `113` forks, and `2` open issues on `burningalchemist/sql_exporter` (`master` branch, HEAD `78ec7f9f1` committed `2026-12-24`).
* **Verified releases:** Latest **`0.25.1`** and chart **`chart-sql-exporter-0.19.1`** (`2026-12-24`), after breaking release **`0.25.0`** and chart **`chart-sql-exporter-0.19.0`** (`2026-12-03`).
* **CLI flags (`cmd/sql_exporter/main.go`):** `-version`, `-web.listen-address` (`:9399`), `-web.metrics-path` (`/metrics`), `-web.enable-reload` (`false`), `-web.config.file` (`[EXPERIMENTAL]` TLS/BasicAuth), `-config.file` (`sql_exporter.yml`), `-config.check` (`false`), `-config.enable-ping` (`true`), `-log.format` (`logfmt`), `-log.level` (`info`), `-log.file`.
* **Security reporting note:** Ships root **`SECURITY.md`**; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200). `0.25.1` fixed config `Secret` value redaction.

---

## Core Concepts and Technical Mechanisms

* **Multi-database driver matrix (`drivers*.go`, `go.mod`):** Exports custom SQL query metrics across ClickHouse (`clickhouse-go/v2 v2.53.0`), PostgreSQL (`pgx`), MySQL, MSSQL (with Kerberos auth fixed in `0.25.1` PR `#1196`), and additional SQL targets.
* **Cloud auth & secret integrations:** Supports AWS IAM DB authentication (`aws_iam_pgx.go`, `aws_iam_mysql.go`, `aws-sdk-go-v2 v1.51.1`) and Google Cloud Secret Manager (`secretmanager v1.26.0`).
* **Config validation & hot reload:** Provides `-config.check` for offline syntax verification and optional `-web.enable-reload` (`false` default).
* **Custom TLS & warmup (`tls_mysql.go`, `warmup.go`):** Handles MySQL TLS registration and target connection warmup cleanly.
* **Cross-platform packaging (`helm/`, `packaging/`, `minwinsvc`):** Ships Helm charts, multi-arch Dockerfiles, OS packages, and native Windows service integration.
* **Tight backlog (`2` open issues across `615` stars):** Active maintainer turnaround through `2026-12-24`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`MIT`** `SQL Exporter` strictly as an optional external database observability **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    DBs["PostgreSQL / MySQL / MSSQL / ClickHouse"] --> SQL["sql_exporter (0.25.1)"]
    Auth["AWS IAM / Kerberos / GCP Secret Manager"] --> SQL
    Cfg["sql_exporter.yml (-config.check)"] --> SQL
    SQL --> Prom["Prometheus /metrics (:9399)"]
    Sharbh["Sharbh / srx-verify (DB Metrics Interop)"] --> SQL
```

---

## Release Notes and Feature Evolution

* **`0.25.1` & `chart-sql-exporter-0.19.1` (`2026-12-24`, pushed `2026-12-24`, `615` stars, `MIT`):** Included Kerberos auth fix for MSSQL (`#1196`) and fixed redaction of config `Secret` values.
* **`0.25.0` & `chart-sql-exporter-0.19.0` (`2026-12-03`):** Breaking changes release advising staging verification before updating production environments.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `sql_exporter.yml` (`-config.file`), `helm/`, `examples/`, and `documentation/`.
* **Key flags:** `-web.listen-address` (`:9399`), `-web.metrics-path` (`/metrics`), `-web.enable-reload` (`false`), `-web.config.file`, `-config.file`, `-config.check`, `-config.enable-ping` (`true`), `-log.format` (`logfmt`), `-log.level` (`info`), `-log.file`.
* **Security scope:** Run `0.25.1+` for config `Secret` redaction, bind strictly read-only SQL roles, prefer AWS IAM / Kerberos / GCP Secret Manager over plaintext passwords, keep `-web.enable-reload=false` unless authenticated via `-web.config.file`, test breaking upgrades from `0.24.x` to `0.25.x`, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless Go exporter.

---

## Developer Workflow Analysis

1. **Validate YAML offline:** Run `-config.check -config.file sql_exporter.yml` in CI before rollout.
2. **Use read-only SQL roles:** Grant `SELECT`-only access scoped strictly to metric views or catalogs.
3. **Prefer federated DB auth:** Configure AWS IAM (`pgx`/`mysql`), MSSQL Kerberos (`0.25.1`), or GCP Secret Manager.
4. **Archive receipts:** Store `0.25.1` / chart `0.19.1` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `615` stars, `113` forks, and `2` open issues on `burningalchemist/sql_exporter` (`MIT`).
* **Query / scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (Go exporter daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `burningalchemist/sql_exporter`.
* **Security governance:** Ships root `SECURITY.md` and fixed `Secret` value redaction in `0.25.1`.
* **SQL execution & secret surface:** Misconfigured custom queries can overload production databases, and overprivileged DB accounts widen blast radius beyond observability.
* **Breaking upgrade note:** `0.25.0` shipped breaking changes, requiring staging validation before upgrading older deployments.

---

## Architectural Trade-offs and Limitations

* **Generic SQL query exporter vs. engine-native exporters (`postgres-exporter`, `mysqld-exporter`):** Consolidates custom business/domain queries across heterogeneous databases, while relying on operators to author safe, indexed SQL.
* **Dynamic reload endpoint (`-web.enable-reload`):** Useful operationally, but dangerous if left unauthenticated.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, root `SECURITY.md`, `2` open issues. | Breaking changes in `0.25.0` need staging tests. |
| Broad DB matrix, AWS IAM, Kerberos, Secret Manager. | Heavy custom SQL can degrade DB latency. |

| Opportunities | Threats |
| :--- | :--- |
| Single exporter across Postgres, MySQL, MSSQL, ClickHouse. | Pre-`0.25.1` unredacted `Secret` config output. |
| Native Windows service (`minwinsvc`) & Helm chart. | Overprivileged DB accounts or open reload port. |

* **Strategic takeaway:** Keep **`MIT`** `SQL Exporter` strictly as an optional external database-metrics **`Interop`** target pinned at `0.25.1+` with read-only SQL roles (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | sql_exporter (`0.25.1`) | postgres-exporter | mysqld-exporter | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Multi-DB Exporter) | Go (Exporter) | Go (Exporter) | Pure Rust (`srx-verify`) |
| Primary role | Custom multi-DB SQL metrics | Postgres system stats | MySQL system stats | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** OSS license; teams maintain read-only SQL queries, database indexes, and `0.25.x` config compatibility.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Exposes custom SLA, queue, and schema metrics across Postgres, MySQL, MSSQL, and ClickHouse (`0.25.1`).
* **SRE / operator:** Replaces ad-hoc cron scripts with validated (`-config.check`) read-only query collectors using IAM/Kerberos auth.
* **Developer:** Publishes domain-level SQL metrics without modifying application binaries for every engine.
* **Switching costs and lock-in:** Low — standard SQL queries and Prometheus exposition format keep migration friction low; main churn triggers are breaking upgrades (`0.25.0`) or single-maintainer delays.

---

## STRIDE Threat Model

| Category | Risk in sql_exporter (`0.25.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen static DB credentials | Use AWS IAM DB auth, Kerberos, or GCP Secret Manager |
| **Tampering** | Unauthorized config reload trigger | Keep `-web.enable-reload=false` unless authenticated |
| **Repudiation** | Unrecorded exporter/chart version | Pin `0.25.1` / `0.19.1` digests inside `srx-verify` |
| **Information Disclosure** | Pre-`0.25.1` unredacted `Secret` config output | Upgrade to `0.25.1+` & protect logs |
| **Denial of Service** | Unindexed custom SQL locks DB tables | Enforce query timeouts, read replicas & `-config.check` |
| **Elevation of Privilege** | Read/write DB account bound to exporter | Bind strictly read-only `SELECT` roles |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unredacted secret (`< 0.25.1`) | High | Low | DB password in logs/debug | Version audit | Upgrade to `0.25.1+` & rotate |
| Breaking `0.25.0` upgrade | Medium | Medium | Exporter fails startup | `-config.check` in CI | Migrate YAML & test in staging |
| Expensive SQL query | High | Medium | Database CPU spike | DB slow-query log | Optimize/index query or route to replica |
| Unauthenticated reload | Low | Low | Unauthorized scrape reloads | Config review | Keep `-web.enable-reload=false` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | DBAs and SREs collecting custom SQL metrics across mixed database engines. |
| **Positioning & Messaging** | Database-agnostic Go Prometheus exporter with cloud IAM and secret manager support. |
| **Distribution & Acquisition Channels** | Distributed via `burningalchemist/sql_exporter` (`615` stars), Helm (`0.19.1`), and OS packages. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); independent open-source project. |
| **Sales Motion & Adoption Loop** | Adopted when engine-specific exporters lack custom business/domain SQL collectors. |
| **Ecosystem, Partnerships & Moats** | Multi-DB driver coverage, AWS IAM, MSSQL Kerberos, `2` open issues, root `SECURITY.md`. |
| **Retention, Expansion & Risks** | Breaking major/minor upgrades (`0.25.0`) and maintenance by a compact maintainer pool. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave SQL exporters external.
* **Verified DB `Interop`:** Record `0.25.1` digests and secret-redaction patch verification inside `srx-verify` (`ADR-0008`).
* **Least-privilege DB policy:** Require read-only SQL roles and `-config.check` in CI pipelines.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes SQL Exporter Effective Today

* Delivers a tightly maintained **`MIT`** multi-DB SQL exporter (`0.25.1`, `615` stars, `113` forks, `2` open issues) with root `SECURITY.md`, AWS IAM DB auth, MSSQL Kerberos, GCP Secret Manager, and `0.25.1` secret-redaction fixes.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps multi-DB SQL exporters strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Records `0.25.1` / chart `0.19.1` digests and `-config.check` checks inside `srx-verify`.
* **Peer alignment:** Sits beside `postgres-exporter`, `mysqld-exporter`, and `pgbouncer-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Binding read/write database credentials or plaintext passwords to telemetry exporters.
* Exposing unauthenticated reload endpoints (`-web.enable-reload`) on reachable networks.
* Embedding multi-driver Go database exporters inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [burningalchemist/sql_exporter Repository (MIT)](https://github.com/burningalchemist/sql_exporter)
* [sql_exporter `0.25.1` Release Notes](https://github.com/burningalchemist/sql_exporter/releases/tag/0.25.1)
* [sql_exporter `0.25.0` Release Notes](https://github.com/burningalchemist/sql_exporter/releases/tag/0.25.0)
* [sql_exporter `SECURITY.md`](https://github.com/burningalchemist/sql_exporter/blob/master/SECURITY.md)

---

## Cross-References

* [Postgres Exporter Dossier](../postgres-exporter/README.md)
* [MySQLd Exporter Dossier](../mysqld-exporter/README.md)
* [PgBouncer Exporter Dossier](../pgbouncer-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
