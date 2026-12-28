# PgBouncer Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-community/pgbouncer_exporter](https://github.com/prometheus-community/pgbouncer_exporter)
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Go** Prometheus metrics exporter for PgBouncer (`pgbouncer_exporter.go`, `collector.go`, `collector_test.go`, `struct.go`, `pgbouncer.ini`, `docker-compose.yml`, `Dockerfile`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `Makefile`, `Makefile.common`, `MAINTAINERS.md`, `SECURITY.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **PgBouncer Exporter** (`prometheus-community/pgbouncer_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-community/pgbouncer_exporter` | SPDX `MIT` | release `v0.12.1` | stars `212` | pushed `2026-12-17` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone Go daemon (`pgbouncer_exporter.go`, `collector.go`) polling PgBouncer admin console and serving `/metrics`. |
| **TUI** | None | Headless connection-pool metrics exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | Minimal | Exposes HTTP `/metrics` endpoint for Prometheus scrapes. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `212` stars, `76` forks, and `12` open issues on `prometheus-community/pgbouncer_exporter` (`master` branch).
* **Verified releases:** `v0.12.1` (`2026-06-26`), `v0.12.0` (`2026-03-04`), `v0.11.1` (`2026-02-09`), `v0.11.0` (`2025-06-12`), and `v0.10.2` (`2024-10-19`), pushed `2026-12-17`.
* **Build & governance files:** Ships `SECURITY.md`, `MAINTAINERS.md`, `VERSION`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `Dockerfile`, `Makefile`, `Makefile.common`, `collector.go`, `collector_test.go`, `pgbouncer_exporter.go`, `pgbouncer.ini`, `struct.go`, and `docker-compose.yml`.
* **Security reporting note:** Root **`SECURITY.md` present**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **PgBouncer admin collector (`collector.go`, `struct.go`):** Executes read-only `SHOW` commands (`POOLS`, `STATS`, `DATABASES`, `LISTS`, `VERSION`) against the virtual `pgbouncer` database.
* **Exporter entrypoint (`pgbouncer_exporter.go`):** Parses connection string, scrape timeout, and HTTP flags while registering Prometheus collectors.
* **Unit tests & fixtures (`collector_test.go`, `pgbouncer.ini`, `docker-compose.yml`):** Validates response parsing across PgBouncer configurations in reproducible local tests.
* **Standard Prometheus pipeline (`.promu.yml`, `Makefile`, `Makefile.common`, `VERSION`, `Dockerfile`):** Builds static Go binaries and containers under `prometheus-community`.
* **Quality gates (`.golangci.yml`, `.yamllint`):** Enforces Go linting and YAML checks across commits.
* **Governance & security (`MAINTAINERS.md`, `SECURITY.md`):** Publishes official Prometheus community ownership and vulnerability disclosure policy.
* **Active `2026` release pace (`v0.12.1`, `v0.12.0`, `v0.11.1`):** Three releases shipped across the first half of `2026`, with commits pushed `2026-12-17`.
* **Low open backlog (`12` open issues across `212` stars):** Compact single-purpose exporter with clean scope.
* **Complements `postgres-exporter`, `prometheus`, `mysqld-exporter`, & `redis-exporter`:** Completes PostgreSQL pooling visibility alongside database exporters.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`MIT`** `PgBouncer Exporter` strictly as an optional external database-pool telemetry **`Interop`** daemon (`ADR-0008`).

```mermaid
flowchart LR
    Prom["prometheus Scraper"] --> Exp["pgbouncer_exporter (v0.12.1)"]
    Exp --> PGB["PgBouncer Virtual DB"]
    PG["postgres-exporter Peer"] --> Prom
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> Exp
```

---

## Release Notes and Feature Evolution

* **`v0.12.1` (`2026-06-26`, pushed `2026-12-17`, `212` stars, `MIT`):** Latest patch release after `v0.12.0` (`2026-03-04`), `v0.11.1` (`2026-02-09`), `v0.11.0` (`2025-06-12`), and `v0.10.2` (`2024-10-19`).
* **Steady community cadence:** Regular updates tracking PgBouncer virtual-DB columns, pushed `2026-12-17`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Flags in `pgbouncer_exporter.go`, `pgbouncer.ini` sample config, environment-injected connection string, and `docker-compose.yml`.
* **Security scope:** Bind a dedicated `stats_users` read-only PgBouncer account (never `admin_users`), inject credentials via mounted secret files instead of process argv, restrict `/metrics` to internal scrape networks, pin `v0.12.1`, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless HTTP exporter daemon.

---

## Developer Workflow Analysis

1. **Assign `stats_users` role:** Configure PgBouncer with a read-only stats account rather than full admin access.
2. **Pin exporter release (`v0.12.1`):** Align image digest with the deployed PgBouncer release.
3. **Alert on pool saturation:** Monitor `cl_waiting` and max wait time alongside `postgres-exporter`.
4. **Archive receipts:** Store `v0.12.1` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `212` stars, `76` forks, and `12` open issues on `prometheus-community/pgbouncer_exporter` (`MIT`).
* **Scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `prometheus-community/pgbouncer_exporter`.
* **Root `SECURITY.md` present:** Official Prometheus community reporting channel available.
* **Admin vs. stats privilege trap:** Using `admin_users` instead of `stats_users` grants unnecessary `PAUSE`/`KILL`/`RELOAD` authority to a metrics exporter.
* **Connection string exposure:** Placing passwords directly in CLI flags leaks credentials through process listings.

---

## Architectural Trade-offs and Limitations

* **Dedicated `pgbouncer_exporter` vs. SQL scripts:** Keeps PgBouncer pool monitoring decoupled cleanly from PostgreSQL backend scrapes, adding a lightweight sidecar daemon (`v0.12.1`).
* **Go daemon (`MIT`) vs. pure Rust (`Apache-2.0`):** Permissive community utility, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps pooling exporters out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, `SECURITY.md`, zero advisories. | Small `212`-star community. |
| `12` open issues, active `2026` releases. | Misconfigured `admin_users` expands blast radius. |

| Opportunities | Threats |
| :--- | :--- |
| Natural pair with `postgres-exporter`. | Newer PgBouncer releases change `SHOW` columns. |
| Active commits pushed `2026-12-17`. | Alternative poolers ship native `/metrics`. |

* **Strategic takeaway:** Keep **`MIT`** `PgBouncer Exporter` strictly as an optional external database-pool observability **`Interop`** sidecar using `stats_users` credentials (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | pgbouncer_exporter (`v0.12.1`) | postgres_exporter | mysqld_exporter | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Exporter) | Go (Exporter) | Go (Exporter) | Pure Rust (`srx-verify`) |
| Primary role | Pooler metrics | PostgreSQL metrics | MySQL metrics | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** OSS license; teams manage `stats_users` rotation and scrape network isolation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Tracks PostgreSQL connection pool wait queues and saturation beside `postgres-exporter` (`v0.12.1`).
* **SRE / operator:** Catches exhausted `max_client_conn` thresholds before app requests time out.
* **Developer:** Diagnoses leaky DB connection handling in staging load tests.
* **Switching costs and lock-in:** Low — standard Prometheus metric exposition format.

---

## STRIDE Threat Model

| Category | Risk in pgbouncer_exporter (`v0.12.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue listener mimics PgBouncer console | Colocate sidecar on loopback/TLS socket |
| **Tampering** | Modified exporter alters pool metrics | Pin immutable `v0.12.1` image digest |
| **Repudiation** | Missing audit of exporter release | Store `v0.12.1` digest inside `srx-verify` |
| **Information Disclosure** | DSN password leaked via argv/logs | Inject DSN via secret env/file, never argv |
| **Denial of Service** | Slow admin poll stalls scrape | Set scrape timeout & colocate sidecar |
| **Elevation of Privilege** | `admin_users` credential reused | Enforce read-only `stats_users` account |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `admin_users` compromise | High | Low | Pool reload/kill | Security audit | Switch immediately to `stats_users` |
| Column mismatch after upgrade | Medium | Medium | Broken scrape parse | Exporter error log | Upgrade exporter to matching release |
| Credential rotation miss | Medium | Medium | Blind pool alerts | `up == 0` alert | Reload secret & restart sidecar |
| Exposed `/metrics` port | Low | Low | DB load metadata leak | Network audit | Bind internal monitoring subnet |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | DBAs, SREs, and platform engineers running PgBouncer in front of PostgreSQL fleets. |
| **Positioning & Messaging** | Official Prometheus community exporter exposing PgBouncer pool and client metrics. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus-community/pgbouncer_exporter` (`212` stars) and `.promu.yml` releases. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); Prometheus community repository. |
| **Sales Motion & Adoption Loop** | Pull-through adoption alongside `postgres-exporter` and `prometheus`. |
| **Ecosystem, Partnerships & Moats** | `SECURITY.md`, `12` open issues, zero advisories. |
| **Retention, Expansion & Risks** | Small star count (`212`) and newer poolers shipping built-in metrics. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave pool exporters external.
* **Verified pool `Interop`:** Record `v0.12.1` digests inside `srx-verify` (`ADR-0008`).
* **Least-privilege stats:** Require `stats_users` instead of `admin_users` and keep secrets off argv.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes PgBouncer Exporter Effective Today

* Provides the clean **`MIT`** Prometheus community PgBouncer exporter (`v0.12.1`, `212` stars, `76` forks, `12` issues) with `SECURITY.md`, `collector_test.go`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go pool exporters strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.12.1` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `postgres-exporter`, `prometheus`, `mysqld-exporter`, and `redis-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Reusing `admin_users` credentials inside read-only monitoring sidecars.
* Passing database DSN passwords on process command lines.
* Embedding Go telemetry daemons inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus-community/pgbouncer_exporter Repository (MIT)](https://github.com/prometheus-community/pgbouncer_exporter)
* [pgbouncer_exporter `v0.12.1` Release Notes](https://github.com/prometheus-community/pgbouncer_exporter/releases/tag/v0.12.1)
* [pgbouncer_exporter `SECURITY.md`](https://github.com/prometheus-community/pgbouncer_exporter/blob/master/SECURITY.md)

---

## Cross-References

* [PostgreSQL Exporter Dossier](../postgres-exporter/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [MySQL Server Exporter Dossier](../mysqld-exporter/README.md)
* [Redis Exporter Dossier](../redis-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
