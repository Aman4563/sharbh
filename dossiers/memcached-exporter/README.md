# Memcached Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus/memcached_exporter](https://github.com/prometheus/memcached_exporter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Prometheus metrics exporter for Memcached (`cmd/`, `pkg/`, `scraper/`, `metrics.md`, `Dockerfile`, `Dockerfile.distroless`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `Makefile`, `Makefile.common`, `MAINTAINERS.md`, `NOTICE`, `SECURITY.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Memcached Exporter** (`prometheus/memcached_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus/memcached_exporter` | SPDX `Apache-2.0` | release `v0.18.0` | stars `210` | pushed `2026-12-19` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone Go daemon (`cmd/`, `pkg/`, `scraper/`) polling Memcached stats and serving `/metrics`. |
| **TUI** | None | Headless cache metrics exporter daemon only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | Minimal | Exposes HTTP `/metrics` endpoint for Prometheus scrapes. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `210` stars, `139` forks, and `6` open issues on `prometheus/memcached_exporter` (`master` branch).
* **Verified releases:** `v0.18.0` (`2026-10-22`), `v0.17.0` (`2026-08-14`), `v0.16.0` (`2026-04-08`), `v0.15.5` (`2026-01-17`), and `v0.15.4` (`2025-11-11`), pushed `2026-12-19`.
* **Build & governance files:** Ships `SECURITY.md`, `MAINTAINERS.md`, `NOTICE`, `VERSION`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `Dockerfile`, `Dockerfile.distroless`, `Makefile`, `Makefile.common`, `cmd/`, `pkg/`, `scraper/`, and `metrics.md`.
* **Security reporting note:** Root **`SECURITY.md` present**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Memcached protocol scraper (`scraper/`, `pkg/`):** Connects via TCP, Unix socket, or TLS to retrieve slab, item, command, and eviction statistics.
* **Exporter entrypoint (`cmd/`):** Configures Memcached address, timeout, TLS settings, and HTTP scrape listeners.
* **Documented metric catalog (`metrics.md`):** Enumerates exported cache hit, miss, eviction, memory, and connection series.
* **Minimal distroless target (`Dockerfile`, `Dockerfile.distroless`):** Offers a tiny container image reducing OS vulnerability surface.
* **Standard Prometheus pipeline (`.promu.yml`, `Makefile`, `Makefile.common`, `VERSION`, `NOTICE`):** Uses upstream Prometheus community build and license conventions.
* **Quality gates (`.golangci.yml`, `.yamllint`):** Enforces Go linting and YAML hygiene in CI.
* **Governance & security (`MAINTAINERS.md`, `SECURITY.md`):** Official Prometheus ownership and disclosure policy.
* **Quarterly `2026` release pace (`v0.18.0`, `v0.17.0`, `v0.16.0`, `v0.15.5`):** Four releases shipped across `2026`, with commits pushed `2026-12-19`.
* **Minimal open backlog (`6` open issues across `210` stars):** Highly focused, stable single-purpose exporter.
* **Complements `prometheus`, `redis-exporter`, `statsd-exporter`, & `node-exporter`:** Covers Memcached beside Redis and host exporters in Prometheus stacks.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Memcached Exporter` strictly as an optional external cache telemetry **`Interop`** daemon (`ADR-0008`).

```mermaid
flowchart LR
    Prom["prometheus Scraper"] --> Exp["memcached_exporter (v0.18.0)"]
    Exp --> MC["Memcached Instance (TLS or Socket)"]
    Redis["redis-exporter Peer"] --> Prom
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> Exp
```

---

## Release Notes and Feature Evolution

* **`v0.18.0` (`2026-10-22`, pushed `2026-12-19`, `210` stars, `Apache-2.0`):** Latest minor release after `v0.17.0` (`2026-08-14`), `v0.16.0` (`2026-04-08`), `v0.15.5` (`2026-01-17`), and `v0.15.4` (`2025-11-11`).
* **Consistent quarterly cadence:** Regular maintenance updates with only `6` open issues.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Flags in `cmd/`, TLS settings, `metrics.md`, and `.promu.yml` build metadata.
* **Security scope:** Prefer `Dockerfile.distroless`, colocate exporter sidecars over loopback/Unix sockets where possible to avoid exposed Memcached ports, restrict `/metrics` to internal scrape networks, pin `v0.18.0`, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless HTTP exporter daemon.

---

## Developer Workflow Analysis

1. **Select distroless image (`v0.18.0`):** Pin the immutable container digest inside cache pod manifests.
2. **Colocate over loopback/socket:** Keep Memcached stats polling inside the pod or private VPC subnet.
3. **Wire hit/eviction alerts:** Track slab evictions and memory saturation from `metrics.md`.
4. **Archive receipts:** Record `v0.18.0` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `210` stars, `139` forks, and `6` open issues on `prometheus/memcached_exporter` (`Apache-2.0`).
* **Scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `prometheus/memcached_exporter`.
* **Root `SECURITY.md` present:** Official Prometheus vulnerability reporting policy available.
* **Unauthenticated Memcached exposure:** Standard Memcached lacks auth by default; exporter links must stay private or TLS-protected.
* **Small standalone community (`210` stars):** Low issue volume reflects narrow mature scope, though few maintainers share triage.

---

## Architectural Trade-offs and Limitations

* **Sidecar `memcached_exporter` vs. custom client telemetry:** Gives uniform server-side slab and eviction stats across all clients, adding one tiny Go sidecar container (`v0.18.0`).
* **Go daemon vs. pure Rust:** Official Prometheus community tool, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cache exporters out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `SECURITY.md`, zero advisories. | Small `210`-star standalone community. |
| `Dockerfile.distroless`, `6` open issues. | Target Memcached often lacks native auth. |

| Opportunities | Threats |
| :--- | :--- |
| Complements `redis-exporter` in cache fleets. | Managed cloud caches ship built-in metrics. |
| Quarterly `2026` releases through `v0.18.0`. | Legacy plaintext TCP requires netpol care. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Memcached Exporter` strictly as an optional external cache observability **`Interop`** sidecar using `Dockerfile.distroless` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | memcached_exporter (`v0.18.0`) | redis_exporter (`v1.100.0`) | statsd_exporter (`v0.31.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`MIT`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Exporter) | Go (Exporter) | Go (Bridge) | Pure Rust (`srx-verify`) |
| Primary role | Memcached metrics | Redis metrics | StatsD bridge | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage sidecar digest updates and network isolation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes Prometheus telemetry across self-hosted Memcached clusters (`v0.18.0`).
* **SRE / operator:** Monitors slab evictions, cache hit ratios, and connection pressure proactively.
* **Developer:** Diagnoses cache churn during load tests via Prometheus and Grafana.
* **Switching costs and lock-in:** Low — standard Prometheus metric format.

---

## STRIDE Threat Model

| Category | Risk in memcached_exporter (`v0.18.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue target mimics Memcached stats | Colocate sidecar on loopback/Unix socket |
| **Tampering** | Modified exporter binary in pod | Pin immutable `v0.18.0` distroless digest |
| **Repudiation** | Missing audit of exporter version | Store `v0.18.0` digest inside `srx-verify` |
| **Information Disclosure** | Cache metrics reveal traffic profile | Restrict `/metrics` to internal scrape subnet |
| **Denial of Service** | Slow stats reply stalls scrape | Set strict exporter timeout flags |
| **Elevation of Privilege** | Container escape via sidecar | Run non-root `Dockerfile.distroless` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Memcached socket unreachable | Medium | Low | Blind cache alerts | `up == 0` alert | Restart sidecar or check socket |
| Unscoped TCP port | High | Low | Cache abuse / leak | Network audit | Enforce loopback/netpol isolation |
| Timeout during spike | Low | Medium | Dropped scrape sample | Scrape error alert | Tune timeout & scrape interval |
| Image CVE drift | Low | Low | Sidecar vuln window | Container scan | Update pinned `v0.18.0+` digest |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SREs and platform teams running self-hosted Memcached with Prometheus. |
| **Positioning & Messaging** | Official Prometheus exporter for Memcached server, slab, and item statistics. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus/memcached_exporter` (`210` stars), `.promu.yml`, and distroless images. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); official Prometheus repository. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from teams monitoring caches with `prometheus`. |
| **Ecosystem, Partnerships & Moats** | `SECURITY.md`, `Dockerfile.distroless`, `6` open issues, zero advisories. |
| **Retention, Expansion & Risks** | Small standalone star count (`210`) and cloud-managed cache metrics. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave cache exporters external.
* **Verified cache `Interop`:** Record `v0.18.0` digests inside `srx-verify` (`ADR-0008`).
* **Sidecar isolation:** Colocate exporters on loopback or Unix sockets next to Memcached.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Memcached Exporter Effective Today

* Offers the official **`Apache-2.0`** Prometheus Memcached exporter (`v0.18.0`, `210` stars, `139` forks, `6` issues) with `SECURITY.md`, `Dockerfile.distroless`, quarterly `2026` releases, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go cache exporters strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.18.0` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `prometheus`, `redis-exporter`, `statsd-exporter`, and `node-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Polling unauthenticated Memcached TCP ports over shared flat networks.
* Shipping bloated OS containers instead of minimal distroless binaries.
* Embedding Go telemetry daemons inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus/memcached_exporter Repository (Apache-2.0)](https://github.com/prometheus/memcached_exporter)
* [memcached_exporter `v0.18.0` Release Notes](https://github.com/prometheus/memcached_exporter/releases/tag/v0.18.0)
* [memcached_exporter `SECURITY.md`](https://github.com/prometheus/memcached_exporter/blob/master/SECURITY.md)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [Redis Exporter Dossier](../redis-exporter/README.md)
* [StatsD Exporter Dossier](../statsd-exporter/README.md)
* [Node Exporter Dossier](../node-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
