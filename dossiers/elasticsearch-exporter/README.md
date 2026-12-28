# Elasticsearch Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-community/elasticsearch_exporter](https://github.com/prometheus-community/elasticsearch_exporter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Prometheus metrics exporter for Elasticsearch (`cluster/`, `collector/`, `config/`, `elasticsearch-mixin/`, `examples/`, `fixtures/`, `pkg/`, `main.go`, `metrics.md`, `probe.go`, `probe_test.go`, `tls.go`, `Dockerfile`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `MAINTAINERS.md`, `NOTICE`, `SECURITY.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Elasticsearch Exporter** (`prometheus-community/elasticsearch_exporter`, alias `justwatchcom/elasticsearch_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-community/elasticsearch_exporter` | SPDX `Apache-2.0` | release `v1.11.0` | stars `2094` | pushed `2026-12-21` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone Go daemon (`main.go`, `probe.go`, `collector/`) exposing HTTP `/metrics` and `/probe` endpoints. |
| **TUI** | None | Headless metrics exporter daemon only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | Minimal | Serves Prometheus exposition endpoints (`/metrics`, `/probe`) for scraping. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display; feed into Grafana dashboards (`elasticsearch-mixin/`). |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,094` stars, `843` forks, and **`176` open issues** on `prometheus-community/elasticsearch_exporter` (`master` branch; former alias `justwatchcom/elasticsearch_exporter`).
* **Verified releases:** `v1.11.0` (`2026-07-13`), `v1.10.0` (`2025-12-09`), `v1.9.0` (`2025-03-03`), `v1.8.0` (`2024-09-20`), and `v1.7.0` (`2023-12-21`), pushed `2026-12-21`.
* **Build, dashboard & governance files:** Ships `SECURITY.md`, `MAINTAINERS.md`, `NOTICE`, `VERSION`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `Dockerfile`, `cluster/`, `collector/`, `config/`, `elasticsearch-mixin/`, `examples/`, `fixtures/`, `pkg/`, `main.go`, `metrics.md`, `probe.go`, `probe_test.go`, and `tls.go`.
* **Security reporting note:** Root **`SECURITY.md` present**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Elasticsearch collectors (`collector/`, `cluster/`, `pkg/`):** Queries cluster health, node stats, shards, indices, and snapshot status into Prometheus metrics documented in `metrics.md`.
* **Multi-target probe handler (`probe.go`, `probe_test.go`):** Supports `/probe` scraping across multiple Elasticsearch clusters from one exporter deployment.
* **TLS configuration (`tls.go`, `config/`):** Configures mutual TLS, CA bundles, and authenticated Elasticsearch HTTP connections.
* **Monitoring mixin (`elasticsearch-mixin/`):** Ships reference dashboards and alerting rules for Prometheus and Grafana stacks.
* **Test fixtures & examples (`fixtures/`, `examples/`):** Captures sample Elasticsearch API responses for deterministic unit testing across versions.
* **Release pipeline (`.promu.yml`, `VERSION`, `Dockerfile`, `NOTICE`):** Uses Prometheus community build tooling and container packaging.
* **Lint & YAML hygiene (`.golangci.yml`, `.yamllint`):** Checks Go code and mixin/configuration YAML files in CI.
* **Renamed legacy alias (`justwatchcom/elasticsearch_exporter`):** Redirects to `prometheus-community/elasticsearch_exporter` in GitHub metadata.
* **High open issue backlog (`176` open issues):** Significant maintenance queue spanning Elasticsearch version compatibility and collector requests.
* **Annual/semi-annual pace (`v1.11.0`, `v1.10.0`, `v1.9.0`, `v1.8.0`, `v1.7.0`):** Roughly seven months between recent minor releases through July `2026`.
* **Complements `elasticsearch`, `prometheus`, `postgres-exporter`, & `redis-exporter`:** Completes search-and-database exporter coverage in Prometheus platforms.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Elasticsearch Exporter` strictly as an optional external search telemetry **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Prom["prometheus Scraper"] --> Exp["elasticsearch_exporter (v1.11.0)"]
    Exp --> ES["Elasticsearch Cluster (TLS)"]
    Mixin["elasticsearch-mixin Alerts"] --> Prom
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> Exp
```

---

## Release Notes and Feature Evolution

* **`v1.11.0` (`2026-07-13`, pushed `2026-12-21`, `2,094` stars, `Apache-2.0`):** Latest minor release after `v1.10.0` (`2025-12-09`), `v1.9.0` (`2025-03-03`), `v1.8.0` (`2024-09-20`), and `v1.7.0` (`2023-12-21`).
* **Steady community cadence:** Regular semi-annual releases with active December `2026` pushes alongside a `176`-issue backlog.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Flags in `main.go`, `config/`, `tls.go`, `examples/`, and `metrics.md` collector toggles.
* **Security scope:** Connect with dedicated read-only cluster monitoring credentials, enforce TLS verification via `tls.go`, restrict `/metrics` and `/probe` endpoints to private scrape networks, disable costly index-level collectors on huge clusters, pin `v1.11.0`, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless HTTP exporter daemon.

---

## Developer Workflow Analysis

1. **Pin exporter digest (`v1.11.0`):** Confirm compatibility with the target Elasticsearch major version.
2. **Scope monitoring role:** Grant read-only cluster monitor privileges and configure TLS via `tls.go`.
3. **Limit index cardinality:** Enable only required collectors listed in `metrics.md`.
4. **Archive receipts:** Store `v1.11.0` digests and mixin rules inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,094` stars, `843` forks, and **`176` open issues** on `prometheus-community/elasticsearch_exporter` (`Apache-2.0`).
* **Scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `prometheus-community/elasticsearch_exporter`.
* **Root `SECURITY.md` present:** Official Prometheus community security disclosure policy available.
* **Elevated issue backlog (`176` open issues):** Signals slower triage on newer Elasticsearch API changes and edge-case bugs.
* **Cluster load & `/probe` SSRF:** Expensive index/shard scrapes can stress master nodes; unauthenticated `/probe` endpoints widen SSRF exposure.

---

## Architectural Trade-offs and Limitations

* **External `elasticsearch_exporter` vs. Elastic native monitoring:** Avoids Elastic Stack license/agent lock-in for Prometheus shops, trading compatibility lag (`176` open issues) and scrape overhead.
* **Go binary vs. pure Rust:** Established community tool, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps search exporters out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `2,094` stars, zero advisories. | Large **`176` open-issue backlog**. |
| `SECURITY.md`, `elasticsearch-mixin/`, `tls.go`. | `/probe` SSRF & index-scrape load risks. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `elasticsearch` & `prometheus`. | Elastic/OpenSearch native telemetry grows. |
| Active pushes through `2026-12-21`. | Rapid ES API churn stresses collectors. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Elasticsearch Exporter` strictly as an optional external search observability **`Interop`** target with TLS, read-only roles, and bounded collectors (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | elasticsearch_exporter (`v1.11.0`) | postgres_exporter | redis_exporter (`v1.100.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Exporter) | Go (Exporter) | Go (Exporter) | Pure Rust (`srx-verify`) |
| Primary role | Search metrics | PostgreSQL metrics | Redis metrics | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage collector cardinality, ES API compatibility, and TLS rotation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Monitors self-hosted Elasticsearch health, shards, and JVM stats in Prometheus (`v1.11.0`).
* **SRE / operator:** Deploys `elasticsearch-mixin/` alerts to detect red clusters and disk watermarks early.
* **Developer:** Diagnoses slow indexing and shard relocation spikes through Grafana dashboards.
* **Switching costs and lock-in:** Low — standard Prometheus metric format.

---

## STRIDE Threat Model

| Category | Risk in elasticsearch_exporter (`v1.11.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue target mimics ES cluster | Enforce CA/TLS validation via `tls.go` |
| **Tampering** | Altered `/probe` query hits internal API | Firewall `/probe` or disable multi-target |
| **Repudiation** | Missing audit of exporter version | Record `v1.11.0` digest in `srx-verify` |
| **Information Disclosure** | Cluster topology leaked on `/metrics` | Restrict scrape ports to monitoring subnet |
| **Denial of Service** | Heavy index stats stall ES master | Disable high-cardinality index flags |
| **Elevation of Privilege** | Superuser ES credentials configured | Use minimal read-only monitor role |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| ES master node overload | High | Medium | Delayed cluster ops | Scrape timeout alert | Disable expensive index collectors |
| Exposed `/probe` SSRF | High | Low | Internal HTTP probing | Netpol / WAF alert | Bind internal interface & auth |
| ES major version skew | Medium | Medium | Missing collector stats | Error log counter | Upgrade exporter or pin fixtures |
| Credential expiry | Medium | Low | Blind search alerts | `up == 0` alert | Rotate secret & restart pod |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SREs and platform teams running Elasticsearch monitored by Prometheus and Grafana. |
| **Positioning & Messaging** | Community Prometheus exporter for Elasticsearch cluster, node, and index telemetry. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus-community/elasticsearch_exporter` (`2,094` stars) and `.promu.yml` releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Prometheus community project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from teams pairing `elasticsearch` with `prometheus`. |
| **Ecosystem, Partnerships & Moats** | `elasticsearch-mixin/`, `SECURITY.md`, `843` forks, zero advisories. |
| **Retention, Expansion & Risks** | Large `176`-issue backlog and vendor-native Elastic/OpenSearch telemetry options. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave search exporters external.
* **Verified search `Interop`:** Record `v1.11.0` digests inside `srx-verify` (`ADR-0008`).
* **Bounded collectors:** Require read-only roles and disabled wildcard index scraping by default.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Elasticsearch Exporter Effective Today

* Offers the established **`Apache-2.0`** Prometheus Elasticsearch exporter (`v1.11.0`, `2,094` stars, `843` forks) with `SECURITY.md`, `tls.go`, `elasticsearch-mixin/`, and zero published advisories, while carrying `176` open issues.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go telemetry exporters strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v1.11.0` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `elasticsearch`, `prometheus`, `postgres-exporter`, and `redis-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing unauthenticated multi-target `/probe` endpoints inside reachable networks.
* Allowing unbounded index-level scrapes to saturate master nodes.
* Embedding Go telemetry daemons inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus-community/elasticsearch_exporter Repository (Apache-2.0)](https://github.com/prometheus-community/elasticsearch_exporter)
* [elasticsearch_exporter `v1.11.0` Release Notes](https://github.com/prometheus-community/elasticsearch_exporter/releases/tag/v1.11.0)
* [elasticsearch_exporter `SECURITY.md`](https://github.com/prometheus-community/elasticsearch_exporter/blob/master/SECURITY.md)

---

## Cross-References

* [Elasticsearch Dossier](../elasticsearch/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [PostgreSQL Exporter Dossier](../postgres-exporter/README.md)
* [Redis Exporter Dossier](../redis-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
