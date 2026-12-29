# Avalanche

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-community/avalanche](https://github.com/prometheus-community/avalanche)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** (`go 1.26.7`, `alecthomas/kingpin/v2`, `prometheus/client_golang v1.25.0`, `prometheus/client_model v0.6.3`, `oklog/run v1.2.0`, `nelkinda/health-go`) synthetic Prometheus and OpenMetrics load generator (`cmd/avalanche/avalanche.go`, `metricsgen/`, `example/`, `Dockerfile`, `Makefile`, `SECURITY.md`, `CHANGELOG.md`, `MAINTAINERS.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Avalanche** (`prometheus-community/avalanche`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-community/avalanche` | SPDX `Apache-2.0` | release `v0.7.0` | stars `460` | pushed `2026-12-17` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Load-testing server/sender binary configured via Kingpin flags (`cmd/avalanche/avalanche.go`). |
| **TUI** | None | Headless synthetic metrics generator only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Load-testing tool; no bundled IDE extension. |
| **Web** | Partial | Exposes HTTP `/metrics` on default port `9001` and health endpoint. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `460` stars, `112` forks, `18` open issues, and `5` open PRs on `prometheus-community/avalanche` (`main` branch, HEAD `097f1870fb` committed `2026-12-17`).
* **Verified releases:** Latest **`v0.7.0`** (`2025-01-15`), after `v0.6.0` (`2024-10-14`) and `v0.5.0` (`2024-09-16`); ~23-month release tag gap despite active `main` commits through `2026-12-17`.
* **Legacy redirect alias:** `open-fresh/avalanche` redirects cleanly to `prometheus-community/avalanche` (verified `2026-12-29`).
* **Key flags (`cmd/avalanche/avalanche.go`, `README.md`):** `--port` (default `9001`), `--gauge-metric-count`, `--const-label`, `--value-interval`, `--series-interval`, `--metric-interval` (default `0`), `--series-operation-mode` (`double-halve`, `gradual-change`), `--series-change-interval`, `--series-change-rate`, `--min-series-count`, `--max-series-count`, `--remote-out-of-order`, `--tls-client-insecure`, `--tls-client-cert-file`, `--tls-client-key-file`, `--tls-ca-cert-file`.
* **Security reporting note:** Ships **`SECURITY.md`**; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Dual ingestion modes (`cmd/avalanche/avalanche.go`, `metricsgen/`):** Serves Prometheus/OpenMetrics scrape endpoints at `:9001/metrics` or pushes samples via Prometheus Remote Write v1 (`metricsgen.RunRemoteWriting`).
* **Cardinality churn simulation:** Rotates metric names and series labels over time using `--value-interval`, `--series-interval`, `--metric-interval`, and `--const-label`.
* **Dynamic series operation modes:** Supports `double-halve` (alternating 2x / 0.5x series spikes, never below `1`) and `gradual-change` (ramping between `--min-series-count` and `--max-series-count` at `--series-change-rate`).
* **mTLS remote-write client flags:** Requires `--tls-client-cert-file` and `--tls-client-key-file` together alongside optional `--tls-ca-cert-file`; offers `--tls-client-insecure` only for lab testing.
* **Out-of-order testing (`--remote-out-of-order`):** Injects out-of-order samples to stress-test TSDB ingestion buffers in Prometheus, Thanos, Cortex, M3DB, or VictoriaMetrics.
* **Breaking cleanup in `v0.7.0`:** Removed deprecated `--metric-count` (`#119`) and `remote-pprof-urls` (`#104`) to tighten surface area.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Avalanche` strictly as an optional external observability load-test **`Interop`** tool (`ADR-0008`).

```mermaid
flowchart LR
    Ava["avalanche (v0.7.0 / main)"] -->|"HTTP :9001/metrics"| Scrape["Prometheus / OTel Collector"]
    Ava -->|"Remote Write v1 (mTLS)"| RW["Thanos / Cortex / VictoriaMetrics"]
    Sharbh["Sharbh / srx-verify (Load Interop)"] --> Ava
```

---

## Release Notes and Feature Evolution

* **`v0.7.0` (`2025-01-15`, ~23-month tag gap despite `main` commits through `2026-12-17`, `460` stars, `Apache-2.0`):** Breaking removal of `--metric-count` (`#119`, use `--gauge-metric-count`) and `remote-pprof-urls` (`#104`); fixed `--const-label` (`#113`).
* **`v0.6.0` (`2024-10-14`):** Breaking change setting `--metric-interval` default to `0` (from `120`) and renaming `out-of-order` to `--remote-out-of-order` (`#101`).
* **`v0.5.0` (`2024-09-16`):** First official release tag captured under `prometheus-community`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Kingpin CLI flags in `cmd/avalanche/avalanche.go` and example manifests under `example/`.
* **Key settings:** `--port` (`9001`), `--gauge-metric-count`, `--series-operation-mode` (`double-halve|gradual-change`), `--series-change-interval`, `--series-change-rate`, `--min-series-count`, `--max-series-count`, mTLS client cert/key/CA flags.
* **Security scope:** Never target production TSDB endpoints without load approval, avoid `--tls-client-insecure` outside isolated labs, pin commit SHA if tracking `main` past `v0.7.0`, and follow `SECURITY.md`.
* **Keybindings:** None; headless load-test generator.

---

## Developer Workflow Analysis

1. **Choose mode and target:** Point Avalanche at a staging scrape target (`:9001/metrics`) or Remote Write v1 endpoint with mTLS.
2. **Model series churn:** Configure `--gauge-metric-count` and `--series-operation-mode` (`double-halve` or `gradual-change`).
3. **Run bounded load test:** Monitor target TSDB memory, WAL lag, and compaction metrics during the ramp window.
4. **Archive receipts:** Record the `v0.7.0` tag or `097f1870fb` commit digest and flag profile inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `460` stars, `112` forks, `18` open issues, and `5` open PRs on `prometheus-community/avalanche` (`Apache-2.0`).
* **Generated samples/sec ceiling:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go load generator).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `prometheus-community/avalanche`.
* **Tag lag vs. active `main`:** Latest tagged release `v0.7.0` (`2025-01-15`) lags ~23 months behind active `main` commits (`2026-12-17`, `go 1.26.7`, `client_golang v1.25.0`), so tagged container users miss newer dependency updates.
* **Remote Write v1 only:** README notes Remote Write v2 is not supported yet, limiting parity tests against newer RW2 endpoints.
* **Intentional DoS capability:** Designed to generate massive series churn; misrouting it at a shared or production TSDB causes immediate ingestion OOM or billing spikes.

---

## Architectural Trade-offs and Limitations

* **Synthetic churn vs. trace replay:** Quickly stresses cardinality and compaction paths with zero production data, but does not capture real label distributions or query shapes.
* **Remote Write v1 only:** Lacks RW2 protocol support for benchmarking next-generation Prometheus ingestion.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `460` stars, `SECURITY.md`. | ~23-month release tag gap behind `main`. |
| Supports scrape, RW v1, mTLS, & churn modes. | Remote Write v1 only (no RW2 yet). |

| Opportunities | Threats |
| :--- | :--- |
| Standard TSDB stress-test harness. | Misrouted tests overload prod TSDBs. |
| Out-of-order & `double-halve` testing. | Tagged `v0.7.0` misses Go `1.26.7` updates. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Avalanche` strictly as an optional external observability load-test **`Interop`** tool restricted to staging TSDB targets (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Avalanche (`v0.7.0`) | Kafka Exporter (`v1.12.0`) | ECS Exporter (`v0.7.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.7`) | Go (`go 1.27.4`) | Go (`go 1.26.0`) | Pure Rust (`srx-verify`) |
| Primary role | Synthetic metrics load test | Kafka lag exporter | ECS task metrics | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb staging TSDB compute/storage costs during high-cardinality load runs.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Stress-tests Prometheus, Thanos, Cortex, or VictoriaMetrics sizing and retention before production rollout.
* **SRE / operator:** Reproduces high-cardinality churn (`double-halve`, `gradual-change`) and out-of-order ingestion in isolated staging clusters.
* **Developer:** Tests OpenTelemetry Collector and TSDB behavior locally on `:9001/metrics` without exporting real production data.
* **Switching costs and lock-in:** Low — stateless CLI invoked with flags; main churn triggers are the ~23-month `v0.7.0` tag gap and lack of Remote Write v2 support.

---

## STRIDE Threat Model

| Category | Risk in Avalanche (`v0.7.0` / `main`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Disabled TLS check (`--tls-client-insecure`) | Require mTLS cert/key/CA on non-loopback targets |
| **Tampering** | Stale `v0.7.0` binary vs. `main` drift | Pin exact commit SHA or image digest in `srx-verify` |
| **Repudiation** | Unrecorded load-test parameters | Archive flag sets & commit SHA in `srx-verify` |
| **Information Disclosure** | Client private key exposed on CLI host | Mount mTLS keys read-only with `0600` perms |
| **Denial of Service** | Misrouted generator floods prod TSDB | Isolate tests via NetworkPolicy & staging-only URLs |
| **Elevation of Privilege** | Test job inherits prod RW tokens | Issue short-lived staging-only write credentials |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Flood aimed at prod TSDB | Critical | Low | Prod ingestion outage / cost spike | Target URL policy check | Kill load job & drop test tenant series |
| Stale `v0.7.0` deps | Medium | High | Outdated Go/client deps | SBOM scan | Build from pinned `main` commit (`097f1870fb`) |
| RW2 incompatibility | Low | Medium | Benchmark gap for RW2 | Test plan review | Use RW v1 endpoint or alternate generator |
| Broken `--metric-count` flag | Low | Medium | Script exit on upgrade | CLI smoke test | Switch to `--gauge-metric-count` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Observability engineers benchmarking Prometheus-compatible TSDBs and ingestion pipelines. |
| **Positioning & Messaging** | Standard `prometheus-community` synthetic series generator for scrape and Remote Write load testing. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus-community/avalanche` (`460` stars) and `go install`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); maintained by Prometheus Community. |
| **Sales Motion & Adoption Loop** | Invoked ad-hoc or in CI benchmark rigs across Thanos, Cortex, and VictoriaMetrics teams. |
| **Ecosystem, Partnerships & Moats** | Official `prometheus-community` home and `open-fresh/avalanche` lineage. |
| **Retention, Expansion & Risks** | ~23-month release tag gap and Remote Write v1-only protocol support. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave load generators external.
* **Verified `Interop` receipts:** Pin `097f1870fb` or `v0.7.0` digests and staging-only scopes inside `srx-verify` (`ADR-0008`).
* **No prod targets:** Gate mTLS flags and block `--tls-client-insecure` outside loopback tests.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Avalanche Effective Today

* Offers the official **`Apache-2.0`** `prometheus-community` load generator (`460` stars, `112` forks, `18` open issues) with scrape and Remote Write v1 modes, mTLS flags, dynamic series churn (`double-halve`, `gradual-change`), `SECURITY.md`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps synthetic load generators strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.7.0` vs. `main` (`097f1870fb`) and legacy alias `open-fresh/avalanche` inside `srx-verify`.
* **Peer alignment:** Sits beside `prom-label-proxy`, `kafka-exporter`, and `ecs-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Letting release tags fall ~23 months behind `main` dependency updates.
* Supporting only Remote Write v1 without clear protocol capability checks.
* Leaving `--tls-client-insecure` enabled in shared benchmark scripts.

---

## Primary Sources

* [prometheus-community/avalanche Repository (Apache-2.0)](https://github.com/prometheus-community/avalanche)
* [avalanche `v0.7.0` Release Notes](https://github.com/prometheus-community/avalanche/releases/tag/v0.7.0)
* [avalanche `cmd/avalanche/avalanche.go`](https://github.com/prometheus-community/avalanche/blob/main/cmd/avalanche/avalanche.go)
* [avalanche `SECURITY.md`](https://github.com/prometheus-community/avalanche/blob/main/SECURITY.md)

---

## Cross-References

* [prom-label-proxy Dossier](../prom-label-proxy/README.md)
* [Kafka Exporter Dossier](../kafka-exporter/README.md)
* [Amazon ECS Exporter Dossier](../ecs-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
