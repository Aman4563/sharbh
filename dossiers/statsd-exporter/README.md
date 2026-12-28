# StatsD Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus/statsd_exporter](https://github.com/prometheus/statsd_exporter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** StatsD-to-Prometheus bridge (`pkg/`, `main.go`, `main_test.go`, `bridge_test.go`, `exporter_benchmark_test.go`, `line_benchmark_test.go`, `config.example.yml`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `Dockerfile`, `Dockerfile.distroless`, `MAINTAINERS.md`, `NOTICE`, `SECURITY.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **StatsD Exporter** (`prometheus/statsd_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus/statsd_exporter` | SPDX `Apache-2.0` | release `v0.31.0` | stars `989` | pushed `2026-12-23` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone Go daemon (`main.go`, `pkg/`) receiving StatsD UDP/TCP/Unix events and serving `/metrics`. |
| **TUI** | None | Headless telemetry bridge daemon only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability bridge; no bundled IDE extension. |
| **Web** | Minimal | Exposes HTTP `/metrics` endpoint for Prometheus scrapes. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `989` stars, `277` forks, and `22` open issues on `prometheus/statsd_exporter` (`master` branch).
* **Verified releases:** `v0.31.0` (`2026-09-02`), `v0.30.0` (`2026-05-28`), `v0.29.0` (`2026-03-03`), `v0.28.0` (`2024-10-25`), and `v0.27.2` (`2024-10-07`), pushed `2026-12-23`.
* **Build, benchmark & governance files:** Ships `SECURITY.md`, `MAINTAINERS.md`, `NOTICE`, `VERSION`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `Dockerfile`, `Dockerfile.distroless`, `config.example.yml`, `bridge_test.go`, `exporter_benchmark_test.go`, `line_benchmark_test.go`, `main.go`, `main_test.go`, and `pkg/`.
* **Security reporting note:** Root **`SECURITY.md` present**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **StatsD line & bridge engine (`pkg/`, `bridge_test.go`):** Parses StatsD counters, gauges, timers, and DogStatsD tags into Prometheus metrics.
* **Mapping configuration (`config.example.yml`, `.yamllint`):** Maps hierarchical dot-delimited StatsD names into labeled Prometheus series using glob or regex rules.
* **Performance benchmarks (`exporter_benchmark_test.go`, `line_benchmark_test.go`):** Measures line parsing and bridge throughput directly in Go tests.
* **Standard Prometheus build pipeline (`.promu.yml`, `VERSION`, `NOTICE`):** Uses Prometheus community release tooling and attribution conventions.
* **Distroless container target (`Dockerfile`, `Dockerfile.distroless`):** Offers a minimal attack-surface container image alongside the standard image.
* **Code quality checks (`.golangci.yml`, `main_test.go`):** Guards parser and concurrency correctness across releases.
* **Governance & security docs (`MAINTAINERS.md`, `SECURITY.md`):** Establishes clear ownership and vulnerability reporting channels under `prometheus`.
* **Quarterly `2026` release pace (`v0.31.0`, `v0.30.0`, `v0.29.0`):** Active maintenance resumed in `2026` after `v0.28.0` (`2024-10-25`).
* **Low open backlog (`22` open issues across `989` stars):** Mature bridge with predictable scope.
* **Complements `prometheus`, `pushgateway`, & `prometheus-operator`:** Bridges legacy StatsD emitters cleanly into modern Prometheus stacks.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `StatsD Exporter` strictly as an optional telemetry bridge **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    App["Legacy StatsD Emitter"] --> Bridge["statsd_exporter (v0.31.0)"]
    Cfg["Mapping YAML (config.example.yml)"] --> Bridge
    Prom["prometheus Scraper"] --> Bridge
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> Bridge
```

---

## Release Notes and Feature Evolution

* **`v0.31.0` (`2026-09-02`, pushed `2026-12-23`, `989` stars, `Apache-2.0`):** Latest minor release after `v0.30.0` (`2026-05-28`), `v0.29.0` (`2026-03-03`), `v0.28.0` (`2024-10-25`), and `v0.27.2` (`2024-10-07`).
* **Renewed `2026` cadence:** Three minor releases across `2026` following late-`2024` maintenance.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Mapping YAML modeled on `config.example.yml`, CLI flags in `main.go`, and `.promu.yml` build metadata.
* **Security scope:** Prefer `Dockerfile.distroless`, isolate StatsD UDP/TCP listener ports to internal subnets, cap regex mapping complexity and label cardinality, pin `v0.31.0` digests, and reference root **`SECURITY.md`**.
* **Keybindings:** None; headless telemetry bridge daemon.

---

## Developer Workflow Analysis

1. **Author mapping rules:** Validate YAML syntax with `.yamllint` against `config.example.yml`.
2. **Select distroless image (`v0.31.0`):** Deploy `Dockerfile.distroless` beside legacy StatsD emitters.
3. **Verify cardinality:** Monitor exported metric count to catch unmapped dynamic tags.
4. **Archive receipts:** Store `v0.31.0` digests and mapping hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `989` stars, `277` forks, and `22` open issues on `prometheus/statsd_exporter` (`Apache-2.0`).
* **Ingest throughput:** `Unmeasured` inside the Sharbh benchmark harness (upstream ships `exporter_benchmark_test.go` and `line_benchmark_test.go`).
* **Idle RSS:** `Unmeasured` (external Go bridge daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `prometheus/statsd_exporter`.
* **Root `SECURITY.md` present:** Official Prometheus security reporting policy available.
* **Unauthenticated UDP ingestion:** Spoofed UDP packets inside flat networks can inject bogus metrics or spike cardinality.
* **Regex mapping CPU cost:** Complex mapping rules can slow ingestion under heavy burst traffic.

---

## Architectural Trade-offs and Limitations

* **Bridge `statsd_exporter` vs. native OpenTelemetry/Prometheus instrumentation:** Avoids immediate legacy app rewrites, adding a stateful aggregation hop and mapping maintenance.
* **Go daemon vs. pure Rust:** Official Prometheus community tool, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps telemetry bridges out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `SECURITY.md`, zero advisories. | Unauthenticated UDP listener risk. |
| `Dockerfile.distroless` & built-in benchmarks. | Mapping YAML cardinality/CPU overhead. |

| Opportunities | Threats |
| :--- | :--- |
| Smooth migration path to `prometheus`. | Apps migrate directly to OTel/Prometheus SDKs. |
| Renewed `2026` releases (`v0.29.0`–`v0.31.0`). | High-cardinality tags overload scrape memory. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `StatsD Exporter` strictly as an optional external legacy telemetry **`Interop`** target using `Dockerfile.distroless` and private listeners (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | statsd_exporter (`v0.31.0`) | pushgateway | prometheus-operator | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Bridge) | Go (Daemon) | Go (Operator) | Pure Rust (`srx-verify`) |
| Primary role | StatsD bridge | Batch push sink | Scrape CRD manager | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams maintain mapping rules and network isolation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants legacy StatsD emitters bridged cleanly into Prometheus (`v0.31.0`).
* **SRE / operator:** Wants bounded metric series and low-footprint `Dockerfile.distroless` containers.
* **Developer:** Translates existing StatsD timers and counters without rewriting legacy services first.
* **Switching costs and lock-in:** Low — standard StatsD input and Prometheus output formats.

---

## STRIDE Threat Model

| Category | Risk in statsd_exporter (`v0.31.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Spoofed UDP StatsD packets | Bind localhost/sidecar or private subnet only |
| **Tampering** | Malicious mapping YAML alters labels | Review mapping YAML under GitOps PR gates |
| **Repudiation** | Missing audit of active mapping file | Store `v0.31.0` & YAML digests in `srx-verify` |
| **Information Disclosure** | Sensitive tags exposed on `/metrics` | Filter sensitive labels & isolate `/metrics` |
| **Denial of Service** | Tag explosion exhausts memory | Apply strict mapping drops & series limits |
| **Elevation of Privilege** | Container escape risk | Deploy minimal `Dockerfile.distroless` non-root |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Cardinality explosion | High | Medium | Prometheus OOM risk | Series count alert | Add drop rule & reload config |
| UDP packet drops | Medium | Medium | Under-counted metrics | Kernel drop counter | Tune buffer & colocate sidecar |
| Bad regex rule | Medium | Low | High CPU latency | Scrape timeout alert | Revert mapping YAML commit |
| Unscoped listener | High | Low | Forged metrics | Netpol violation | Restrict bind address to pod |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SREs migrating legacy StatsD workloads onto Prometheus monitoring stacks. |
| **Positioning & Messaging** | Official Prometheus bridge receiving StatsD metrics and exporting Prometheus format. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus/statsd_exporter` (`989` stars), `.promu.yml`, and distroless images. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); official Prometheus community repository. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from teams standardizing on `prometheus`. |
| **Ecosystem, Partnerships & Moats** | `SECURITY.md`, `MAINTAINERS.md`, built-in benchmarks, zero advisories. |
| **Retention, Expansion & Risks** | Gradual displacement by native OpenTelemetry and Prometheus instrumentation. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave telemetry bridges external.
* **Verified bridge `Interop`:** Record `v0.31.0` digests and mapping hashes in `srx-verify` (`ADR-0008`).
* **Sidecar isolation:** Colocate StatsD listeners per pod instead of exposing shared UDP ports.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes StatsD Exporter Effective Today

* Delivers the official **`Apache-2.0`** Prometheus StatsD bridge (`v0.31.0`, `989` stars, `277` forks, `22` issues) with `SECURITY.md`, `MAINTAINERS.md`, `Dockerfile.distroless`, benchmark suites, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go telemetry bridges strictly out-of-process (`ADR-0008`).
* **Mapping receipts:** Stores `v0.31.0` digests and YAML hashes inside `srx-verify`.
* **Peer alignment:** Sits beside `prometheus`, `pushgateway`, and `prometheus-operator`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Accepting unauthenticated UDP telemetry over broad shared networks.
* Allowing unbounded dynamic tags to bypass cardinality controls.
* Embedding Go telemetry bridges inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus/statsd_exporter Repository (Apache-2.0)](https://github.com/prometheus/statsd_exporter)
* [statsd_exporter `v0.31.0` Release Notes](https://github.com/prometheus/statsd_exporter/releases/tag/v0.31.0)
* [statsd_exporter `SECURITY.md`](https://github.com/prometheus/statsd_exporter/blob/master/SECURITY.md)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [Pushgateway Dossier](../pushgateway/README.md)
* [Prometheus Operator Dossier](../prometheus-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
