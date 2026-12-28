# Graphite Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus/graphite_exporter](https://github.com/prometheus/graphite_exporter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Graphite-to-Prometheus telemetry bridge (`cmd/`, `collector/`, `reader/`, `e2e/`, `Dockerfile`, `Dockerfile.distroless`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `Makefile`, `Makefile.common`, `MAINTAINERS.md`, `NOTICE`, `SECURITY.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Graphite Exporter** (`prometheus/graphite_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus/graphite_exporter` | SPDX `Apache-2.0` | release `v0.17.0` | stars `407` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone Go daemon (`cmd/`, `reader/`, `collector/`) accepting Graphite TCP/UDP lines and serving `/metrics`. |
| **TUI** | None | Headless telemetry bridge daemon only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability bridge; no bundled IDE extension. |
| **Web** | Minimal | Exposes HTTP `/metrics` endpoint for Prometheus scrapes. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `407` stars, `122` forks, and `13` open issues on `prometheus/graphite_exporter` (`master` branch).
* **Verified releases:** `v0.17.0` (`2026-07-10`), `v0.16.0` (`2024-10-29`), `v0.15.2` (`2024-08-18`), `v0.15.1` (`2024-03-22`), and `v0.15.0` (`2023-12-06`), pushed `2026-12-28`.
* **Build, test & governance files:** Ships `SECURITY.md`, `MAINTAINERS.md`, `NOTICE`, `VERSION`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `Dockerfile`, `Dockerfile.distroless`, `Makefile`, `Makefile.common`, `cmd/`, `collector/`, `e2e/`, and `reader/`.
* **Security reporting note:** Root **`SECURITY.md` present**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Graphite line reader (`reader/`):** Ingests plaintext Graphite metrics over TCP or UDP connections cleanly.
* **Mapping collector (`collector/`):** Converts dot-delimited Graphite paths into labeled Prometheus series using YAML mapping rules.
* **Command entrypoint (`cmd/`):** Parses listener addresses, mapping file paths, expiration windows, and HTTP flags.
* **End-to-end verification (`e2e/`):** Exercises live metric ingestion and Prometheus scrape output end to end.
* **Minimal distroless image (`Dockerfile`, `Dockerfile.distroless`):** Offers a reduced attack-surface container runtime alongside the standard image.
* **Standard Prometheus pipeline (`.promu.yml`, `Makefile`, `Makefile.common`, `VERSION`, `NOTICE`):** Matches upstream Prometheus build and attribution conventions.
* **Quality gates (`.golangci.yml`, `.yamllint`):** Enforces Go linting and YAML syntax checks across CI runs.
* **Governance & security (`MAINTAINERS.md`, `SECURITY.md`):** Documents ownership and vulnerability reporting under `prometheus`.
* **Mature, slow-changing pace (`v0.17.0` `2026-07-10` after `v0.16.0` `2024-10-29`):** Active commits landed on `2026-12-28` with only `13` open issues.
* **Complements `graphite`, `prometheus`, `statsd-exporter`, & `pushgateway`:** Bridges legacy Graphite emitters cleanly into Prometheus stacks.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Graphite Exporter` strictly as an optional legacy telemetry bridge **`Interop`** daemon (`ADR-0008`).

```mermaid
flowchart LR
    App["Legacy Graphite Emitter"] --> Reader["reader (TCP or UDP)"]
    Reader --> Bridge["graphite_exporter (v0.17.0)"]
    Prom["prometheus Scraper"] --> Bridge
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> Bridge
```

---

## Release Notes and Feature Evolution

* **`v0.17.0` (`2026-07-10`, pushed `2026-12-28`, `407` stars, `Apache-2.0`):** Latest minor release after `v0.16.0` (`2024-10-29`), `v0.15.2` (`2024-08-18`), `v0.15.1` (`2024-03-22`), and `v0.15.0` (`2023-12-06`).
* **Stable low-churn bridge:** Small `13`-issue backlog with active commits pushed `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Mapping YAML files, CLI flags in `cmd/`, and `.promu.yml` build metadata.
* **Security scope:** Prefer `Dockerfile.distroless`, bind Graphite TCP/UDP listeners to private internal subnets or pod loopback, bound regex mapping complexity and series TTLs, pin `v0.17.0`, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless telemetry bridge daemon.

---

## Developer Workflow Analysis

1. **Author mapping rules:** Translate dot-delimited Graphite names into bounded Prometheus labels.
2. **Deploy distroless container (`v0.17.0`):** Run `Dockerfile.distroless` beside legacy Graphite emitters.
3. **Verify `e2e/` behavior:** Confirm expiration and label mapping under representative sample streams.
4. **Archive receipts:** Store `v0.17.0` digests and mapping hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `407` stars, `122` forks, and `13` open issues on `prometheus/graphite_exporter` (`Apache-2.0`).
* **Ingest throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go bridge daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `prometheus/graphite_exporter`.
* **Root `SECURITY.md` present:** Official Prometheus security reporting policy published in-repo.
* **Unauthenticated plaintext ingest:** Graphite protocol lacks built-in authentication or TLS; shared network listeners accept spoofed metrics.
* **Cardinality expansion:** Dynamic Graphite metric paths can blow up exporter memory and Prometheus TSDB size.

---

## Architectural Trade-offs and Limitations

* **Bridge `graphite_exporter` vs. native OpenTelemetry/Prometheus SDKs:** Lets teams retire Carbon/Graphite backends gradually, adding a stateful mapping hop (`v0.17.0`).
* **Go daemon vs. pure Rust:** Official Prometheus community bridge, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps legacy telemetry bridges out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `SECURITY.md`, zero advisories. | Plaintext unauthenticated TCP/UDP ingest. |
| `Dockerfile.distroless`, `e2e/`, `13` issues. | Slow minor tag pace (~`20` months gap before `v0.17.0`). |

| Opportunities | Threats |
| :--- | :--- |
| Smooth migration off legacy `graphite`. | Apps adopt native Prometheus/OTel SDKs. |
| Active commits pushed `2026-12-28`. | Unbounded paths overload TSDB memory. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Graphite Exporter` strictly as an optional external legacy telemetry **`Interop`** bridge using `Dockerfile.distroless` and private listeners (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | graphite_exporter (`v0.17.0`) | statsd_exporter (`v0.31.0`) | pushgateway | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Bridge) | Go (Bridge) | Go (Daemon) | Pure Rust (`srx-verify`) |
| Primary role | Graphite bridge | StatsD bridge | Batch push sink | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams maintain mapping YAML rules and listener network policies.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Retires Carbon/Graphite storage while keeping legacy emitters flowing into Prometheus (`v0.17.0`).
* **SRE / operator:** Isolates plaintext TCP/UDP ports and deploys minimal `Dockerfile.distroless` containers.
* **Developer:** Translates legacy Graphite paths into Prometheus metrics without immediate service rewrites.
* **Switching costs and lock-in:** Low — standard Graphite input and Prometheus output formats.

---

## STRIDE Threat Model

| Category | Risk in graphite_exporter (`v0.17.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Spoofed TCP/UDP Graphite lines | Bind loopback/sidecar or private subnet only |
| **Tampering** | Malicious mapping YAML alters labels | Review mapping YAML under GitOps PR gates |
| **Repudiation** | Missing audit of active mapping file | Store `v0.17.0` & YAML digests in `srx-verify` |
| **Information Disclosure** | Sensitive paths exposed on `/metrics` | Drop sensitive keys & isolate `/metrics` |
| **Denial of Service** | Unbounded metric paths exhaust RAM | Enforce drop rules & short metric TTLs |
| **Elevation of Privilege** | Container escape risk | Deploy non-root `Dockerfile.distroless` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Cardinality explosion | High | Medium | Exporter/TSDB OOM | Series count alert | Add drop rule & reload config |
| Spoofed plaintext lines | Medium | Low | Corrupted dashboards | Anomaly alert | Restrict listener subnet via netpol |
| Bad mapping regex | Medium | Low | High CPU latency | Scrape timeout alert | Revert mapping YAML commit |
| UDP packet loss | Low | Medium | Missing data points | Drop counter alert | Prefer TCP or colocate sidecar |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SREs migrating legacy Graphite-instrumented workloads onto Prometheus monitoring. |
| **Positioning & Messaging** | Official Prometheus bridge exporting metrics ingested over the Graphite plaintext protocol. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus/graphite_exporter` (`407` stars), `.promu.yml`, and distroless images. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); official Prometheus repository. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from organizations moving off `graphite` toward `prometheus`. |
| **Ecosystem, Partnerships & Moats** | `SECURITY.md`, `MAINTAINERS.md`, `e2e/`, `13` issues, zero advisories. |
| **Retention, Expansion & Risks** | Gradual displacement by native OpenTelemetry and Prometheus instrumentation. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave legacy bridges external.
* **Verified bridge `Interop`:** Record `v0.17.0` digests and mapping hashes in `srx-verify` (`ADR-0008`).
* **Sidecar isolation:** Colocate plaintext listeners per pod instead of exposing shared ports.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Graphite Exporter Effective Today

* Offers the official **`Apache-2.0`** Prometheus Graphite bridge (`v0.17.0`, `407` stars, `122` forks, `13` issues) with `SECURITY.md`, `Dockerfile.distroless`, `e2e/` tests, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go telemetry bridges strictly out-of-process (`ADR-0008`).
* **Mapping receipts:** Tracks `v0.17.0` digests and YAML hashes inside `srx-verify`.
* **Peer alignment:** Sits beside `graphite`, `prometheus`, `statsd-exporter`, and `pushgateway`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Accepting unauthenticated plaintext TCP/UDP metrics over broad shared networks.
* Letting unbounded dynamic metric paths bypass cardinality limits.
* Embedding Go telemetry bridges inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus/graphite_exporter Repository (Apache-2.0)](https://github.com/prometheus/graphite_exporter)
* [graphite_exporter `v0.17.0` Release Notes](https://github.com/prometheus/graphite_exporter/releases/tag/v0.17.0)
* [graphite_exporter `SECURITY.md`](https://github.com/prometheus/graphite_exporter/blob/master/SECURITY.md)

---

## Cross-References

* [Graphite Dossier](../graphite/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [StatsD Exporter Dossier](../statsd-exporter/README.md)
* [Pushgateway Dossier](../pushgateway/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
