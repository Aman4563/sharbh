# Redis Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [oliver006/redis_exporter](https://github.com/oliver006/redis_exporter)
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Go** Prometheus metrics exporter for Redis (`exporter/`, `contrib/`, `main.go`, `main_test.go`, `Dockerfile`, `docker-compose.yml`, `package-github-binaries.sh`, `AGENTS.md`, `CLAUDE.md`, `.golangci.yaml`, `Makefile`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Redis Exporter** (`oliver006/redis_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `oliver006/redis_exporter` | SPDX `MIT` | release `v1.100.0` | stars `3736` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone Go daemon (`main.go`, `exporter/`) that exposes HTTP `/metrics` and `/scrape` endpoints. |
| **TUI** | None | Headless metrics exporter daemon only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Infrastructure exporter; no bundled IDE extension. |
| **Web** | Minimal | Serves Prometheus exposition text endpoints (`/metrics`, `/scrape`) for scraping. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display; feed into Grafana dashboards. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,736` stars, `964` forks, and `7` open issues on `oliver006/redis_exporter` (`master` branch).
* **Verified releases:** `v1.100.0` (`2026-12-13`), `v1.99.0` (`2026-11-24`), `v1.98.0` (`2026-11-21`), `v1.97.0` (`2026-11-04`), and `v1.96.0` (`2026-10-24`), pushed `2026-12-28`.
* **Packaging & tests:** Ships `exporter/`, `contrib/`, `main.go`, `main_test.go`, `Dockerfile`, `docker-compose.yml`, `package-github-binaries.sh`, `.golangci.yaml`, `Makefile`, `AGENTS.md`, and `CLAUDE.md`.
* **Security reporting note:** **No root `SECURITY.md` observed and `securityPolicyUrl: null`**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Core exporter package (`exporter/`):** Connects to Redis instances via TCP, Unix socket, or TLS and translates `INFO`, `CONFIG`, `LATENCY`, and cluster state into Prometheus metrics.
* **Entrypoint & unit tests (`main.go`, `main_test.go`):** Parses flags and environment configuration and registers HTTP scrape handlers.
* **Contributed manifests & dashboards (`contrib/`):** Provides reference Grafana dashboards, Kubernetes manifests, and deployment examples.
* **Container & local compose builds (`Dockerfile`, `docker-compose.yml`):** Packages static Go binaries and reproducible local test topologies.
* **Release binary packaging (`package-github-binaries.sh`, `Makefile`):** Automates cross-platform archive builds and checksum verification.
* **Static analysis config (`.golangci.yaml`):** Enforces Go lint checks across exporter collectors and tests.
* **Repository agent guidance (`AGENTS.md`, `CLAUDE.md`):** Documents contributor conventions inside the repository root.
* **Rapid release cadence (`v1.100.0`, `v1.99.0`, `v1.98.0`, `v1.97.0`, `v1.96.0`):** Five releases shipped across under two months through December `2026`.
* **Very low open backlog (`7` open issues across `3,736` stars):** Indicates mature maintenance and rapid triage.
* **Missing repo-local security pointer:** No root `SECURITY.md` observed and `securityPolicyUrl: null`.
* **Complements `redis`, `prometheus`, `postgres-exporter`, & `mysqld-exporter`:** Fits beside database and cache exporters in Prometheus stacks.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`MIT`** `Redis Exporter` strictly as an optional external observability **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Prom["prometheus Scraper"] --> Exp["redis_exporter (v1.100.0)"]
    Exp --> Redis["Redis Cluster or Instance"]
    Contrib["contrib Dashboards"] --> Prom
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> Exp
```

---

## Release Notes and Feature Evolution

* **`v1.100.0` (`2026-12-13`, pushed `2026-12-28`, `3,736` stars, `MIT`):** Latest release after `v1.99.0` (`2026-11-24`), `v1.98.0` (`2026-11-21`), `v1.97.0` (`2026-11-04`), and `v1.96.0` (`2026-10-24`).
* **High release velocity:** Ships steady collector updates across late `2026`.
* **Same-day December pushes:** Repository activity reached `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Command flags in `main.go`, environment variables, and reference files under `contrib/` and `docker-compose.yml`.
* **Security scope:** Connect with dedicated read-only Redis ACL credentials, restrict `/metrics` and `/scrape` to internal monitoring networks, enforce TLS on remote Redis links, pin `v1.100.0` image digests, and note **no root `SECURITY.md` and `securityPolicyUrl: null`**.
* **Keybindings:** None; headless HTTP exporter daemon.

---

## Developer Workflow Analysis

1. **Pin exporter release (`v1.100.0`):** Select the verified container digest matching the Redis deployment.
2. **Scope Redis ACL user:** Grant read-only telemetry permissions instead of default admin credentials.
3. **Wire Prometheus scrape job:** Add static or Kubernetes service-discovery targets and test dashboards from `contrib/`.
4. **Archive receipts:** Store `v1.100.0` image digests and scrape configs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,736` stars, `964` forks, and `7` open issues on `oliver006/redis_exporter` (`MIT`).
* **Scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `oliver006/redis_exporter`.
* **No root `SECURITY.md` and `securityPolicyUrl: null`:** Missing repo-level vulnerability disclosure policy.
* **SSRF surface on `/scrape`:** Multi-target `/scrape` endpoints must sit behind strict network policies and authentication.
* **High-cardinality key metrics:** Broad key-space inspection can spike Redis CPU and Prometheus memory usage.

---

## Architectural Trade-offs and Limitations

* **Sidecar `redis_exporter` vs. embedded Redis module:** Avoids loading C modules inside Redis, adding an extra sidecar process and network hop.
* **Go binary vs. pure Rust:** Mature ecosystem standard, kept outside Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cache exporters out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, `3,736` stars, `7` open issues. | No root `SECURITY.md` & `securityPolicyUrl: null`. |
| `v1.100.0`, zero advisories, `contrib/` assets. | `/scrape` endpoint expands network attack surface. |

| Opportunities | Threats |
| :--- | :--- |
| Standard pair with `redis` & `prometheus`. | Managed cloud Redis exports metrics natively. |
| Fast release cadence through `2026-12-28`. | Key-space scraping can overload large clusters. |

* **Strategic takeaway:** Keep **`MIT`** `Redis Exporter` strictly as an optional external cache observability **`Interop`** target with scoped ACLs and network isolation (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | redis_exporter (`v1.100.0`) | postgres_exporter | mysqld_exporter | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Exporter) | Go (Exporter) | Go (Exporter) | Pure Rust (`srx-verify`) |
| Primary role | Redis metrics | PostgreSQL metrics | MySQL metrics | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** OSS license; teams manage ACL scoping, scrape cardinality, and digest upgrades.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized Prometheus telemetry for self-hosted Redis fleets (`v1.100.0`).
* **SRE / operator:** Wants low-overhead alerting on memory pressure, evictions, and replication lag.
* **Developer:** Imports `contrib/` dashboards to diagnose slow cache paths during load tests.
* **Switching costs and lock-in:** Low — standard Prometheus metric exposition format.

---

## STRIDE Threat Model

| Category | Risk in redis_exporter (`v1.100.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue exporter impersonates Redis target | Restrict scrapes with TLS and service identity |
| **Tampering** | Altered scrape target redirects traffic | Disable or firewall multi-target `/scrape` |
| **Repudiation** | Missing audit of exporter version | Record `v1.100.0` digest in `srx-verify` |
| **Information Disclosure** | Credentials leaked via env or logs | Mount read-only ACL secrets via vault |
| **Denial of Service** | Expensive key scans block Redis thread | Avoid wildcard key checks in production |
| **Elevation of Privilege** | Default admin Redis password reused | Require dedicated read-only monitoring ACL |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Key scan stalls Redis | High | Medium | Cache latency spike | Latency alert | Disable broad key-pattern flags |
| Exposed `/scrape` SSRF | High | Low | Internal network probe | WAF / netpol alert | Bind internal interface & auth |
| Auth failure after rotation | Medium | Medium | Blind cache metrics | `up == 0` alert | Reload ACL secret & restart pod |
| Missing `SECURITY.md` | Low | Medium | Slow disclosure path | Policy audit | Contact maintainer via GitHub |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SREs and platform teams running Redis with Prometheus and Grafana. |
| **Positioning & Messaging** | De facto open-source Prometheus exporter for Redis instances and clusters. |
| **Distribution & Acquisition Channels** | Distributed via `oliver006/redis_exporter` (`3,736` stars), container releases, and `package-github-binaries.sh`. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); community-maintained project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from teams deploying `redis` and `prometheus`. |
| **Ecosystem, Partnerships & Moats** | `v1.100.0` maturity, `964` forks, `7` open issues, zero advisories. |
| **Retention, Expansion & Risks** | Native OpenTelemetry/cloud metrics and missing root `SECURITY.md`. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave cache exporters external.
* **Verified observability `Interop`:** Record `v1.100.0` pins inside `srx-verify` (`ADR-0008`).
* **Least-privilege defaults:** Require read-only Redis ACLs and private scrape networks.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Redis Exporter Effective Today

* Delivers a widely adopted **`MIT`** Prometheus exporter (`v1.100.0`, `3,736` stars, `964` forks, `7` issues) with `contrib/` dashboards, rapid December `2026` releases, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go metrics daemons strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Stores `v1.100.0` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `redis`, `prometheus`, `postgres-exporter`, and `mysqld-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing unauthenticated multi-target `/scrape` endpoints on reachable networks.
* Omitting a root `SECURITY.md` or `securityPolicyUrl`.
* Embedding third-party Go exporters inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [oliver006/redis_exporter Repository (MIT)](https://github.com/oliver006/redis_exporter)
* [redis_exporter `v1.100.0` Release Notes](https://github.com/oliver006/redis_exporter/releases/tag/v1.100.0)
* [redis_exporter `LICENSE` (MIT)](https://github.com/oliver006/redis_exporter/blob/master/LICENSE)

---

## Cross-References

* [Redis Dossier](../redis/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [PostgreSQL Exporter Dossier](../postgres-exporter/README.md)
* [MySQL Server Exporter Dossier](../mysqld-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
