# mysqld_exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus/mysqld_exporter](https://github.com/prometheus/mysqld_exporter) *(`prometheus.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** Prometheus metrics exporter for MySQL and MariaDB (`collector/`, `config/`, `mysqld-mixin/`, `mysqld_exporter.go`, `mysqld_exporter_test.go`, `probe.go`, `test_exporter.cnf`, `Dockerfile`, `Dockerfile.distroless`, `SECURITY.md`, `MAINTAINERS.md`, `NOTICE`, `VERSION`, `AGENTS.md`, `.promu.yml`, `.golangci.yml`, `.yamllint`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **mysqld_exporter** (`prometheus/mysqld_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus/mysqld_exporter` | SPDX `Apache-2.0` | release `v0.21.0` | stars `2,476` | pushed `2026-12-17` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a daemon configured via CLI flags (`mysqld_exporter.go`, `VERSION`). |
| **TUI** | None | Headless database metrics exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | Partial | Exposes HTTP `/metrics` and multi-target `/probe` endpoints (`probe.go`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,476` stars, `828` forks, and `95` open issues on `prometheus/mysqld_exporter` (`main` branch).
* **Verified releases:** `v0.21.0` (`2026-10-22`), `v0.20.0` (`2026-08-13`), `v0.19.0` (`2026-03-18`), `v0.18.0` (`2025-09-29`), and `v0.17.2` (`2025-02-26`), pushed `2026-12-17`.
* **Container & build hygiene:** Tracks `Dockerfile`, `Dockerfile.distroless`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `SECURITY.md`, `MAINTAINERS.md`, `NOTICE`, `VERSION`, and `AGENTS.md`.
* **Advisory status:** `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **MySQL/MariaDB collector suite (`collector/`, `config/`):** Queries status variables, InnoDB metrics, replication lag, and performance schema counters cleanly.
* **Multi-target `/probe` mode (`probe.go`):** Lets one exporter instance scrape multiple database targets dynamically like `blackbox-exporter`.
* **Distroless container image (`Dockerfile.distroless`):** Minimizes OS package surface inside Kubernetes deployments.
* **Bundled alerting mixin (`mysqld-mixin/`):** Provides reusable Grafana dashboards and Prometheus alert definitions.
* **Config-file credential loading (`test_exporter.cnf`, `config/`):** Loads `.my.cnf` authentication profiles from disk instead of leaking DSNs in process flags.
* **Consistent quarterly cadence (`v0.21.0`, `v0.20.0`, `v0.19.0`, `v0.18.0`, `v0.17.2`):** Five releases shipped across 20 months through October `2026`, with commits pushed `2026-12-17`.
* **Official Prometheus org stewardship (`MAINTAINERS.md`, `NOTICE`, `SECURITY.md`):** Backed by `828` forks and zero published GitHub Security Advisories (`2026-12-28`).
* **Agent & test hygiene (`AGENTS.md`, `mysqld_exporter_test.go`, `test_image.sh`):** Maintains structured contributor docs and smoke tests.
* **SSRF caution on `/probe`:** Exposing `/probe?target=` openly lets untrusted callers initiate outbound connections to internal MySQL ports.
* **Complements `postgres-exporter`, `blackbox-exporter`, & `prometheus-operator`:** Provides MySQL parity beside PostgreSQL exporters inside Prometheus stacks.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `mysqld_exporter` strictly as an optional external database-metrics **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    DB["MySQL / MariaDB Instances"] --> Exp["mysqld_exporter (v0.21.0)"]
    Exp --> Endp["/metrics & /probe Endpoints"]
    Prom["prometheus / prometheus-operator"] --> Endp
    Peers["postgres-exporter & blackbox-exporter"] --> Prom
    Sharbh["Sharbh / srx-verify (DB Metrics Interop)"] --> Exp
```

---

## Release Notes and Feature Evolution

* **`v0.21.0` (`2026-10-22`, pushed `2026-12-17`, `2,476` stars, `Apache-2.0`):** Latest minor release after `v0.20.0` (`2026-08-13`), `v0.19.0` (`2026-03-18`), `v0.18.0` (`2025-09-29`), and `v0.17.2` (`2025-02-26`).
* **Steady `v0.21.x` evolution:** Predictable upgrades keeping pace with modern MySQL and MariaDB releases.
* **Fresh December commits:** Pushes landed on `2026-12-17`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/`, `.my.cnf` credential files, `mysqld-mixin/`, `Dockerfile.distroless`, and `.promu.yml`.
* **Security scope:** Store credentials inside restricted `.my.cnf` secret files, grant minimal read-only MySQL grants (`PROCESS`, `REPLICATION CLIENT`, scoped `SELECT`), restrict `/probe` and `/metrics` endpoints strictly to Prometheus scrapers, pin `v0.21.0` distroless digests, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless metrics daemon.

---

## Developer Workflow Analysis

1. **Pin distroless digest (`v0.21.0`):** Verify container image digests before deploying sidecars or probe gateways.
2. **Scope MySQL grants:** Create a dedicated read-only exporter account backed by mounted `.my.cnf` secrets.
3. **Disable unneeded collectors:** Turn off heavy `perf_schema` or `info_schema` collectors when database CPU is tight.
4. **Archive receipts:** Store `v0.21.0` tags and collector configs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,476` stars, `828` forks, and `95` open issues on `prometheus/mysqld_exporter` (`Apache-2.0`).
* **Scrape latency & DB query load:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `prometheus/mysqld_exporter`; follow `SECURITY.md`.
* **Multi-target `/probe` SSRF surface:** Unrestricted access to `/probe` allows probing internal TCP endpoints with configured exporter credentials.
* **Heavy schema collector overhead:** Enabling broad `info_schema.tables` collectors on instances with thousands of tables stalls MySQL latency.
* **Pre-1.0 minor drift:** `95` open issues reflect varied MySQL/MariaDB fork differences across versions.

---

## Architectural Trade-offs and Limitations

* **Multi-target `/probe` vs. per-host sidecar:** Centralizes fleet scraping cleanly with fewer containers, trading away isolated per-database credential scoping.
* **Go daemon vs. pure Rust:** Official CNCF Prometheus exporter, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps database exporters strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `2,476` stars, `828` forks, zero CVEs. | Open `/probe` exposes SSRF risk if unguarded. |
| `Dockerfile.distroless`, `SECURITY.md`, `mysqld-mixin/`. | Heavy collectors impact large MySQL schemas. |

| Opportunities | Threats |
| :--- | :--- |
| Multi-target scraping simplifies fleet ops. | Cloud-native DB operators embed native metrics. |
| Broad MySQL and MariaDB compatibility. | OTel receivers compete for unified agents. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `mysqld_exporter` strictly as an optional external database-metrics **`Interop`** target with scoped `.my.cnf` auth and firewalled `/probe` endpoints (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | mysqld_exporter (`v0.21.0`) | postgres_exporter (`v0.21.1`) | blackbox-exporter | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Daemon) | Go (Daemon) | Go (Daemon) | Pure Rust (`srx-verify`) |
| Primary target | MySQL/MariaDB | PostgreSQL | HTTP/TCP probes | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund scraper ACLs, `.my.cnf` rotation, and collector tuning.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized Prometheus MySQL monitoring (`mysqld-mixin/`, `v0.21.0`).
* **SRE / operator:** Wants minimal distroless containers and safe multi-target `/probe` network policies.
* **Developer:** Reads exported replication and InnoDB metrics when investigating database bottlenecks.
* **Switching costs and lock-in:** Low — exposes standard Prometheus OpenMetrics text over HTTP.

---

## STRIDE Threat Model

| Category | Risk in mysqld_exporter (`v0.21.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue target mimics MySQL server | Enforce TLS verification on DB connections |
| **Tampering** | Altered `.my.cnf` redirects DSN | Mount config read-only via secret manager |
| **Repudiation** | Missing audit of collector flags | Hash configs & `v0.21.0` in `srx-verify` |
| **Information Disclosure** | `/probe` leaks internal port status | Firewall `/metrics` & `/probe` strictly |
| **Denial of Service** | `info_schema` scrape locks large DB | Disable expensive table-scan collectors |
| **Elevation of Privilege** | Broad MySQL user grants exposed | Restrict exporter account to read-only |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| SSRF via open `/probe` | High | Medium | Internal DB/port probing | Network policy audit | Restrict `/probe` to Prometheus |
| `info_schema` stall | High | Medium | Slow prod MySQL queries | Query latency alert | Disable heavy collector flag |
| Expired `.my.cnf` secret | Medium | Low | Blind monitoring window | `mysql_up == 0` alert | Rotate secret & reload exporter |
| MySQL/MariaDB drift | Low | Medium | Missing collector metric | Scrape warning log | Upgrade to matching `v0.21.x` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers, DBAs, and SREs monitoring MySQL or MariaDB with `prometheus`. |
| **Positioning & Messaging** | Official Prometheus exporter for MySQL server metrics (`prometheus/mysqld_exporter`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`2,476` stars), distroless images, and Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF Prometheus governance. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from `prometheus` and `prometheus-operator` users. |
| **Ecosystem, Partnerships & Moats** | `828` forks, `Dockerfile.distroless`, `mysqld-mixin/`, `/probe` mode, `SECURITY.md`. |
| **Retention, Expansion & Risks** | Heavy default collectors require tuning on huge multi-table instances. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave DB exporters external.
* **Firewalled `Interop`:** Record `v0.21.0` distroless pins inside `srx-verify` (`ADR-0008`).
* **Least-privilege `.my.cnf`:** Block public `/probe` access and oversized MySQL grants.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes mysqld_exporter Effective Today

* Provides the official **`Apache-2.0`** Prometheus MySQL/MariaDB exporter (`v0.21.0`, `2,476` stars, `828` forks, `95` issues) with `Dockerfile.distroless`, `SECURITY.md`, `NOTICE`, `mysqld-mixin/`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go database exporters strictly out-of-process (`ADR-0008`).
* **Config receipts:** Tracks `v0.21.0` digests and collector lists inside `srx-verify`.
* **Peer alignment:** Sits beside `prometheus`, `postgres-exporter`, `blackbox-exporter`, and `prometheus-operator` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing multi-target `/probe` endpoints to untrusted network callers.
* Enabling costly `info_schema` collectors blindly on large production schemas.
* Embedding Go database exporters inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus/mysqld_exporter Repository (Apache-2.0)](https://github.com/prometheus/mysqld_exporter)
* [Prometheus Website](http://prometheus.io/)
* [mysqld_exporter `v0.21.0` Release Notes](https://github.com/prometheus/mysqld_exporter/releases/tag/v0.21.0)
* [mysqld_exporter `SECURITY.md`](https://github.com/prometheus/mysqld_exporter/blob/main/SECURITY.md)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [postgres_exporter Dossier](../postgres-exporter/README.md)
* [blackbox-exporter Dossier](../blackbox-exporter/README.md)
* [Prometheus Operator Dossier](../prometheus-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
