# Prometheus Pushgateway

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus/pushgateway](https://github.com/prometheus/pushgateway)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** metrics intermediary for ephemeral batch jobs (`api/`, `asset/`, `handler/`, `histogram/`, `resources/`, `storage/`, `testutil/`, `main.go`, `Dockerfile`, `Dockerfile.distroless`, `README-containers.md`, `SECURITY.md`, `MAINTAINERS.md`, `NOTICE`, `VERSION`, `.promu.yml`, `.golangci.yml`, `.yamllint`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Prometheus Pushgateway** (`prometheus/pushgateway`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus/pushgateway` | SPDX `Apache-2.0` | release `v1.11.4` | stars `3,378` | pushed `2026-12-18` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a daemon configured through CLI flags (`main.go`, `VERSION`). |
| **TUI** | None | No terminal UI bundled. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Metrics intermediary; no bundled IDE extension. |
| **Web** | Partial | Ships built-in status web UI (`asset/`, `resources/`) alongside HTTP push and `/metrics` scrape endpoints. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,378` stars, `507` forks, and `5` open issues on `prometheus/pushgateway` (`master` branch).
* **Verified releases:** `v1.11.4` (`2026-10-08`), `v1.11.3` (`2026-05-27`), `v1.11.2` (`2025-10-30`), `v1.11.1` (`2025-04-09`), and `v1.11.0` (`2025-01-09`), pushed `2026-12-18`.
* **Container & build hygiene:** Tracks `Dockerfile`, `Dockerfile.distroless`, `README-containers.md`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `NOTICE`, `MAINTAINERS.md`, and `SECURITY.md`.
* **Advisory status:** `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Ephemeral batch metrics cache (`api/`, `handler/`, `storage/`):** Accepts pushed metrics from short-lived cron or CI jobs and exposes them for pull-based `prometheus` scraping.
* **Native histogram support (`histogram/`):** Handles structured histogram metric families inside the in-memory and optional persistence store.
* **Distroless container packaging (`Dockerfile.distroless`, `README-containers.md`):** Ships minimal runtime images reducing container attack surface.
* **Prometheus release builder (`.promu.yml`, `VERSION`, `main.go`):** Shares standardized CNCF Prometheus build, lint, and tagging pipelines.
* **Embedded status UI (`asset/`, `resources/`):** Lets operators inspect grouped pushed series and stale job entries in a browser.
* **Predictable maintenance cadence (`v1.11.4`, `v1.11.3`, `v1.11.2`, `v1.11.1`, `v1.11.0`):** Ships targeted patch updates twice per year with only `5` open issues.
* **Strong governance (`MAINTAINERS.md`, `NOTICE`, `SECURITY.md`):** Official Prometheus org repository with zero published GitHub Security Advisories (`2026-12-28`).
* **Test utilities (`testutil/`):** Covers API, handler, and storage persistence regression paths.
* **Unauthenticated write/delete hazard:** Exposing HTTP push or admin delete endpoints without proxy auth allows arbitrary metric injection or wiping.
* **Complements `prometheus`, `alertmanager`, `prometheus-operator`, & `blackbox-exporter`:** Bridges short-lived batch jobs into pull-centric Prometheus alerting stacks.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Prometheus Pushgateway` strictly as an optional external metrics-intermediary **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Batch["Short-Lived Batch & CI Jobs"] --> PGW["pushgateway (v1.11.4)"]
    PGW --> Mem["storage/ & histogram/ Cache"]
    Prom["prometheus / prometheus-operator"] --> PGW
    Prom --> Alert["alertmanager"]
    Sharbh["Sharbh / srx-verify (Batch Interop)"] --> PGW
```

---

## Release Notes and Feature Evolution

* **`v1.11.4` (`2026-10-08`, pushed `2026-12-18`, `3,378` stars, `Apache-2.0`):** Latest patch after `v1.11.3` (`2026-05-27`), `v1.11.2` (`2025-10-30`), `v1.11.1` (`2025-04-09`), and `v1.11.0` (`2025-01-09`).
* **Low-churn stability:** Mature `v1.11.x` line focusing on dependency updates and reliability.
* **Fresh December commits:** Pushes landed on `2026-12-18`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `main.go` flags, `Dockerfile.distroless`, `README-containers.md`, and `.promu.yml`.
* **Security scope:** Always place Pushgateway behind authenticated TLS reverse proxies or strict network policies, avoid exposing admin delete endpoints publicly, cap group cardinality to prevent OOM growth, pin `v1.11.4` distroless digests, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; HTTP service and minimal web status page.

---

## Developer Workflow Analysis

1. **Pin distroless digest (`v1.11.4`):** Verify container image digests before deploying inside private cluster networks.
2. **Restrict write access:** Allow pushes strictly from trusted batch job namespaces or authenticated proxies.
3. **Clean stale job groups:** Remove retired batch labels explicitly so old metrics do not mask failed jobs.
4. **Archive receipts:** Store `v1.11.4` tags and scrape config hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,378` stars, `507` forks, and `5` open issues on `prometheus/pushgateway` (`Apache-2.0`).
* **Push throughput & memory per series:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `prometheus/pushgateway`; follow `SECURITY.md`.
* **Stale-metric blind spot:** Pushgateway keeps the last pushed value indefinitely, so dead batch jobs still look alive unless timestamp alerts exist.
* **Single point of failure & non-HA cache:** Designed intentionally as a single-instance cache rather than a clustered database.
* **High-cardinality OOM risk:** Unbounded label sets pushed by buggy scripts grow memory continuously until evicted or crashed.

---

## Architectural Trade-offs and Limitations

* **Pushgateway vs. direct Prometheus scrape:** Solves ephemeral service-level batch jobs cleanly, yet breaks native `up` health semantics for long-running services.
* **Go daemon vs. pure Rust:** Canonical CNCF Prometheus binary, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps metrics intermediaries strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `3,378` stars, `5` issues, zero CVEs. | Single-instance cache; retains stale metrics. |
| `Dockerfile.distroless`, `SECURITY.md`, `NOTICE`. | Unbounded push cardinality risks OOM. |

| Opportunities | Threats |
| :--- | :--- |
| Simple bridge for cron/CI batch telemetry. | OTel Collectors & remote-write replace bridges. |
| Pairs directly with `prometheus` & `alertmanager`. | Misuse for long-running services hurts alerts. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Prometheus Pushgateway` strictly as an optional external batch-metrics **`Interop`** target behind authenticated networks (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | pushgateway (`v1.11.4`) | blackbox-exporter | prometheus | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Daemon) | Go (Daemon) | Go (TSDB + server) | Pure Rust (`srx-verify`) |
| Primary role | Batch metrics cache | Active endpoint probes | TSDB & alerting | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund proxy auth, cardinality guardrails, and persistence disk if enabled.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants simple scrape-compatible batch metrics without adding push support across Prometheus servers (`v1.11.4`).
* **SRE / operator:** Wants minimal distroless containers (`Dockerfile.distroless`) with clear timestamp staleness alerts.
* **Developer:** Wants one HTTP POST from short-lived scripts to publish completion metrics to `prometheus`.
* **Switching costs and lock-in:** Low — uses standard Prometheus exposition format over HTTP.

---

## STRIDE Threat Model

| Category | Risk in pushgateway (`v1.11.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue client pushes fake job metrics | Enforce TLS & network-policy auth proxy |
| **Tampering** | Unauthenticated DELETE wipes alerts | Disable public admin API & restrict ingress |
| **Repudiation** | Missing record of push sources | Log client identity at auth reverse proxy |
| **Information Disclosure** | Status UI exposes internal job labels | Restrict web UI to internal ops network |
| **Denial of Service** | Cardinality flood exhausts RAM | Cap label cardinality & pod memory limits |
| **Elevation of Privilege** | Container escape risk | Deploy `Dockerfile.distroless` non-root |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Silent dead batch job | High | High | Missed backup/cron failure | Timestamp-age alert | Fix job & prune stale group |
| Cardinality OOM crash | Medium | Medium | Lost ephemeral metrics | Memory usage alert | Restrict labels & restart |
| Unauth metric spoofing | High | Low | False alerts or muted pages | Proxy audit log | Gate behind TLS/auth proxy |
| Disk persistence loss | Low | Low | Reset after restart | Pod restart metric | Wait for next batch push |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SRE, platform, and DevOps teams running batch jobs alongside `prometheus`. |
| **Positioning & Messaging** | Official Prometheus intermediary allowing ephemeral and batch jobs to expose metrics. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus/pushgateway` (`3,378` stars), distroless images, and Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF Prometheus governance. |
| **Sales Motion & Adoption Loop** | Adopted natively from Prometheus docs for short-lived job instrumentation. |
| **Ecosystem, Partnerships & Moats** | `Dockerfile.distroless`, `5` open issues, `SECURITY.md`, native histogram support. |
| **Retention, Expansion & Risks** | OpenTelemetry remote-write and agent collectors reduce push-cache needs over time. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave metrics caches external.
* **Timestamp-checked `Interop`:** Record `v1.11.4` pins inside `srx-verify` (`ADR-0008`).
* **Auth-proxy default:** Block public unauthenticated push or delete endpoints.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Prometheus Pushgateway Effective Today

* Provides the official **`Apache-2.0`** CNCF batch-metrics intermediary (`v1.11.4`, `3,378` stars, `507` forks, `5` issues) with `Dockerfile.distroless`, `SECURITY.md`, `NOTICE`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps metrics daemons strictly out-of-process (`ADR-0008`).
* **Config receipts:** Tracks `v1.11.4` distroless digests inside `srx-verify`.
* **Peer alignment:** Sits beside `prometheus`, `alertmanager`, `prometheus-operator`, and `blackbox-exporter` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on pushed metrics forever without explicit job-freshness expiration alerts.
* Exposing unauthenticated HTTP metric-write and group-delete endpoints broadly.
* Embedding Go telemetry servers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus/pushgateway Repository (Apache-2.0)](https://github.com/prometheus/pushgateway)
* [pushgateway `v1.11.4` Release Notes](https://github.com/prometheus/pushgateway/releases/tag/v1.11.4)
* [pushgateway `SECURITY.md`](https://github.com/prometheus/pushgateway/blob/master/SECURITY.md)
* [pushgateway `LICENSE` (Apache-2.0)](https://github.com/prometheus/pushgateway/blob/master/LICENSE)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [Alertmanager Dossier](../alertmanager/README.md)
* [Prometheus Operator Dossier](../prometheus-operator/README.md)
* [blackbox-exporter Dossier](../blackbox-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
