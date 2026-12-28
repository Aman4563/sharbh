# MongoDB Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [percona/mongodb_exporter](https://github.com/percona/mongodb_exporter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Prometheus metrics exporter for MongoDB (`exporter/`, `internal/`, `docs/`, `test-setup/`, `tools/`, `main.go`, `main_test.go`, `REFERENCE.md`, `CHANGELOG`, `VERSION`, `Dockerfile`, `Makefile`, `docker-compose.yml`, `.golangci.yml`, `.goreleaser.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **MongoDB Exporter** (`percona/mongodb_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `percona/mongodb_exporter` | SPDX `Apache-2.0` | release `v0.56.0` | stars `1367` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone Go daemon (`main.go`, `exporter/`, `internal/`) serving Prometheus `/metrics` from MongoDB instances. |
| **TUI** | None | Headless database metrics exporter daemon only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | Minimal | Exposes HTTP `/metrics` endpoint for Prometheus scraping. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display; feed into Grafana dashboards. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,367` stars, `474` forks, and `34` open issues on `percona/mongodb_exporter` (`main` branch).
* **Verified releases:** `v0.56.0` (`2026-12-16`), `v0.55.0` (`2026-11-26`), `v0.54.0` (`2026-10-22`), `v0.53.0` (`2026-08-20`), and `v0.52.0` (`2026-07-30`), pushed `2026-12-28`.
* **Build, test & reference files:** Ships `REFERENCE.md`, `CHANGELOG`, `VERSION`, `Dockerfile`, `Makefile`, `docker-compose.yml`, `.golangci.yml`, `.goreleaser.yml`, `docs/`, `exporter/`, `internal/`, `main.go`, `main_test.go`, `test-setup/`, and `tools/`.
* **Security reporting note:** **No root `SECURITY.md` observed and `securityPolicyUrl: null`**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Collector framework (`exporter/`, `internal/`):** Scrapes MongoDB diagnostic commands (`serverStatus`, replica-set state, sharding, WiredTiger, and index/collection stats) into Prometheus metrics.
* **Entrypoint & tests (`main.go`, `main_test.go`, `test-setup/`):** Handles URI flags, TLS, authentication options, and reproducible MongoDB test harnesses.
* **Flag & metric catalog (`REFERENCE.md`, `docs/`):** Documents supported CLI flags, collector switches, and exported metric definitions.
* **Local compose & build tooling (`docker-compose.yml`, `Dockerfile`, `Makefile`, `tools/`):** Supports multi-version MongoDB verification and container image builds.
* **Release automation (`.goreleaser.yml`, `CHANGELOG`, `VERSION`):** Publishes cross-platform static Go binaries and tracked release notes.
* **Static analysis (`.golangci.yml`):** Enforces Go linting standards across collector packages.
* **Monthly `2026` cadence (`v0.56.0`, `v0.55.0`, `v0.54.0`, `v0.53.0`, `v0.52.0`):** Five releases shipped inside five months through December `2026`, with commits pushed `2026-12-28`.
* **Healthy issue ratio (`34` open issues across `1,367` stars):** Active maintenance backed by Percona engineering.
* **Missing repo-local security pointer:** No root `SECURITY.md` observed and `securityPolicyUrl: null`.
* **Complements `mongodb`, `prometheus`, `postgres-exporter`, `mysqld-exporter`, & `redis-exporter`:** Completes database exporter coverage inside Prometheus platforms.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `MongoDB Exporter` strictly as an optional external database telemetry **`Interop`** daemon (`ADR-0008`).

```mermaid
flowchart LR
    Prom["prometheus Scraper"] --> Exp["mongodb_exporter (v0.56.0)"]
    Exp --> MDB["MongoDB Replica Set (TLS)"]
    PG["postgres-exporter Peer"] --> Prom
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> Exp
```

---

## Release Notes and Feature Evolution

* **`v0.56.0` (`2026-12-16`, pushed `2026-12-28`, `1,367` stars, `Apache-2.0`):** Latest release after `v0.55.0` (`2026-11-26`), `v0.54.0` (`2026-10-22`), `v0.53.0` (`2026-08-20`), and `v0.52.0` (`2026-07-30`).
* **High release velocity:** Monthly minor releases across late `2026` tracking MongoDB and Percona Server updates.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags in `main.go` and `REFERENCE.md`, MongoDB URI environment variables, `docs/`, and `docker-compose.yml`.
* **Security scope:** Supply MongoDB connection URIs through mounted secrets rather than command-line arguments, bind a dedicated read-only `clusterMonitor` user, enforce TLS on remote connections, pin `v0.56.0`, and note **no root `SECURITY.md` and `securityPolicyUrl: null`**.
* **Keybindings:** None; headless HTTP exporter daemon.

---

## Developer Workflow Analysis

1. **Create least-privilege DB role:** Provision a dedicated MongoDB monitoring user with read-only diagnostic privileges.
2. **Pin exporter release (`v0.56.0`):** Deploy verified container digests with URI secrets injected via files or environment.
3. **Control collection cardinality:** Enable per-collection or index-usage collectors selectively on large deployments.
4. **Archive receipts:** Record `v0.56.0` digests and scrape settings inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,367` stars, `474` forks, and `34` open issues on `percona/mongodb_exporter` (`Apache-2.0`).
* **Scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `percona/mongodb_exporter`.
* **No root `SECURITY.md` and `securityPolicyUrl: null`:** Missing repo-level disclosure pointer; escalate via Percona security channels.
* **URI credential exposure:** Passing `--mongodb.uri` inline on process argv can expose credentials in process lists or crash logs.
* **Heavy diagnostic queries:** Enabling `indexstats` or `collstats` across thousands of namespaces can spike MongoDB CPU and TSDB cardinality.

---

## Architectural Trade-offs and Limitations

* **Percona `mongodb_exporter` vs. vendor cloud metrics:** Keeps Prometheus monitoring open and portable across self-hosted MongoDB and Percona Server, adding credential rotation and cardinality tuning (`v0.56.0`).
* **Go daemon vs. pure Rust:** De facto open-source MongoDB exporter, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps database exporters out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `1,367` stars, `34` issues. | No root `SECURITY.md` & `securityPolicyUrl: null`. |
| Monthly `2026` releases, zero advisories. | `collstats`/`indexstats` add heavy query load. |

| Opportunities | Threats |
| :--- | :--- |
| Complements `mongodb` & `prometheus`. | Managed Atlas monitoring handles telemetry natively. |
| Active pushes through `2026-12-28`. | Inline URI flags risk credential exposure. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `MongoDB Exporter` strictly as an optional external database observability **`Interop`** daemon with scoped `clusterMonitor` credentials (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | mongodb_exporter (`v0.56.0`) | postgres_exporter | mysqld_exporter | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Exporter) | Go (Exporter) | Go (Exporter) | Pure Rust (`srx-verify`) |
| Primary role | MongoDB metrics | PostgreSQL metrics | MySQL metrics | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage monitoring roles, TLS certificates, and collector cardinality.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes Prometheus telemetry across self-hosted MongoDB replica sets and shards (`v0.56.0`).
* **SRE / operator:** Tracks WiredTiger cache pressure, replication lag, and connection saturation early.
* **Developer:** Diagnoses slow collection scans and missing indexes via Prometheus dashboards.
* **Switching costs and lock-in:** Low — standard Prometheus metric exposition format.

---

## STRIDE Threat Model

| Category | Risk in mongodb_exporter (`v0.56.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue node mimics MongoDB primary | Enforce TLS cert verification on DB links |
| **Tampering** | Altered flags widen scraped stats | Pin config manifests in GitOps PR review |
| **Repudiation** | Missing audit of exporter version | Store `v0.56.0` digests inside `srx-verify` |
| **Information Disclosure** | DB password leaked via process argv | Inject URI via secret env/file, never CLI flag |
| **Denial of Service** | Unbounded `collstats` stalls mongod | Disable costly collectors on huge clusters |
| **Elevation of Privilege** | Admin DB role reused by exporter | Require read-only `clusterMonitor` role |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `collstats` CPU spike | High | Medium | Database query lag | Scrape duration alert | Disable heavy per-collection flags |
| Credential leak in argv | High | Low | Read-only DB metadata | Config lint audit | Move URI into mounted secret |
| Auth failure on rotation | Medium | Medium | Blind DB alerts | `up == 0` alert | Reload secret & restart exporter |
| Missing `SECURITY.md` | Low | Medium | Delayed vuln contact | Policy audit | Escalate via Percona security portal |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SREs, DBAs, and platform teams operating MongoDB or Percona Server with Prometheus. |
| **Positioning & Messaging** | Leading open-source Prometheus exporter for MongoDB and Percona Server metrics. |
| **Distribution & Acquisition Channels** | Distributed via `percona/mongodb_exporter` (`1,367` stars), `.goreleaser.yml`, and Percona PMM. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); backed by Percona. |
| **Sales Motion & Adoption Loop** | Pull-through adoption alongside `mongodb`, Percona PMM, and `prometheus`. |
| **Ecosystem, Partnerships & Moats** | Monthly `v0.5x` cadence, `474` forks, `34` issues, zero advisories. |
| **Retention, Expansion & Risks** | Vendor-native cloud telemetry (Atlas) and missing repo-level `SECURITY.md`. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave database exporters external.
* **Verified DB `Interop`:** Track `v0.56.0` digests inside `srx-verify` (`ADR-0008`).
* **Secret hygiene:** Never expose database URIs on process argv; keep secrets outside child processes.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes MongoDB Exporter Effective Today

* Delivers the widely adopted **`Apache-2.0`** Percona MongoDB Prometheus exporter (`v0.56.0`, `1,367` stars, `474` forks, `34` issues) with `REFERENCE.md`, monthly `2026` releases, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go database exporters strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.56.0` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `mongodb`, `prometheus`, `postgres-exporter`, `mysqld-exporter`, and `redis-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Passing database connection credentials directly on command-line arguments.
* Omitting a root `SECURITY.md` or `securityPolicyUrl`.
* Embedding Go telemetry daemons inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [percona/mongodb_exporter Repository (Apache-2.0)](https://github.com/percona/mongodb_exporter)
* [mongodb_exporter `v0.56.0` Release Notes](https://github.com/percona/mongodb_exporter/releases/tag/v0.56.0)
* [mongodb_exporter `REFERENCE.md`](https://github.com/percona/mongodb_exporter/blob/main/REFERENCE.md)

---

## Cross-References

* [MongoDB Dossier](../mongodb/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [PostgreSQL Exporter Dossier](../postgres-exporter/README.md)
* [MySQL Server Exporter Dossier](../mysqld-exporter/README.md)
* [Redis Exporter Dossier](../redis-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
