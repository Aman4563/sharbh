# Prometheus NATS Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [nats-io/prometheus-nats-exporter](https://github.com/nats-io/prometheus-nats-exporter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Prometheus metrics exporter for NATS servers (`collector/`, `exporter/`, `main.go`, `test/`, `walkthrough/`, `docker/`, `cicd/`, `docker-bake.hcl`, `.goreleaser.yml`, `.golangci.yaml`, `Makefile`, `GOVERNANCE.md`, `MAINTAINERS.md`, `CLAUDE.md`, `dependencies.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Prometheus NATS Exporter** (`nats-io/prometheus-nats-exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nats-io/prometheus-nats-exporter` | SPDX `Apache-2.0` | release `v0.20.3` | stars `510` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone Go daemon (`main.go`, `exporter/`, `collector/`) serving Prometheus `/metrics` from NATS HTTP monitoring ports. |
| **TUI** | None | Headless NATS metrics exporter daemon only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | Minimal | Exposes HTTP `/metrics` endpoint for Prometheus scraping. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display; pair with Grafana dashboards under `walkthrough/`. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `510` stars, `179` forks, and `24` open issues on `nats-io/prometheus-nats-exporter` (`main` branch).
* **Verified releases:** `v0.20.3` (`2026-10-21`), `v0.20.2` (`2026-08-19`), `v0.20.1` (`2026-06-01`), `v0.20.0` (`2026-05-18`), and `v0.19.2` (`2026-03-26`), pushed `2026-12-28`.
* **Build & governance files:** Ships `collector/`, `exporter/`, `main.go`, `test/`, `walkthrough/`, `docker/`, `cicd/`, `docker-bake.hcl`, `.goreleaser.yml`, `.golangci.yaml`, `Makefile`, `GOVERNANCE.md`, `MAINTAINERS.md`, `CLAUDE.md`, and `dependencies.md`.
* **Security reporting note:** **No root `SECURITY.md` observed and `securityPolicyUrl: null`**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **NATS monitoring collector (`collector/`, `exporter/`):** Polls NATS HTTP monitoring endpoints (`varz`, `connz`, `routez`, `subsz`, `jsz`) and maps them to Prometheus metrics.
* **Daemon entrypoint (`main.go`):** Parses CLI flags covering endpoint selection, scrape paths, TLS, and HTTP timeouts.
* **Guided dashboards & examples (`walkthrough/`, `test/`):** Provides sample Prometheus/Grafana configurations and exporter verification tests.
* **Container & release automation (`docker/`, `docker-bake.hcl`, `.goreleaser.yml`, `cicd/`):** Produces multi-arch static Go binaries and container images.
* **Code quality & deps (`.golangci.yaml`, `Makefile`, `dependencies.md`, `CLAUDE.md`):** Documents Go linting, build targets, client dependency notes, and contributor rules.
* **Project governance (`GOVERNANCE.md`, `MAINTAINERS.md`):** Mirrors `nats-io` CNCF maintainer structure.
* **Steady pre-1.0 pace (`v0.20.3`, `v0.20.2`, `v0.20.1`, `v0.20.0`, `v0.19.2`):** Five releases across seven months through October `2026`, with pushes on `2026-12-28`.
* **Low open backlog (`24` open issues across `510` stars):** Focused scope around NATS and JetStream metrics parity.
* **Missing repo-local security pointer:** No root `SECURITY.md` observed and `securityPolicyUrl: null`.
* **Complements `nack`, `prometheus`, `prometheus-operator`, & `statsd-exporter`:** Monitors NATS JetStream fleets managed via `nack`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Prometheus NATS Exporter` strictly as an optional external messaging telemetry **`Interop`** daemon (`ADR-0008`).

```mermaid
flowchart LR
    Prom["prometheus Scraper"] --> Exp["prometheus-nats-exporter (v0.20.3)"]
    Exp --> NATS["NATS HTTP Monitor Port"]
    Nack["nack JetStream Controller"] --> NATS
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> Exp
```

---

## Release Notes and Feature Evolution

* **`v0.20.3` (`2026-10-21`, pushed `2026-12-28`, `510` stars, `Apache-2.0`):** Latest patch release after `v0.20.2` (`2026-08-19`), `v0.20.1` (`2026-06-01`), `v0.20.0` (`2026-05-18`), and `v0.19.2` (`2026-03-26`).
* **Active pre-1.0 cadence:** Consistent bi-monthly releases matching `nack` (`v0.25.0`), with pushes on `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags in `main.go`, `walkthrough/` examples, `docker/`, and Prometheus scrape configs.
* **Security scope:** Restrict NATS monitoring ports to private internal networks or sidecar loopback, cap high-cardinality `connz`/`subsz` collection on large hubs, pin `v0.20.3` digests, and note **no root `SECURITY.md` and `securityPolicyUrl: null`**.
* **Keybindings:** None; headless HTTP exporter daemon.

---

## Developer Workflow Analysis

1. **Pin exporter digest (`v0.20.3`):** Align exporter version with the deployed NATS server release.
2. **Isolate monitoring port:** Bind NATS HTTP monitoring locally or behind internal network policies.
3. **Select bounded endpoints:** Enable `varz`/`jsz` by default and limit detailed per-connection metrics.
4. **Archive receipts:** Record `v0.20.3` digests and scrape rules inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `510` stars, `179` forks, and `24` open issues on `nats-io/prometheus-nats-exporter` (`Apache-2.0`).
* **Scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go sidecar/exporter).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `nats-io/prometheus-nats-exporter`.
* **No root `SECURITY.md` and `securityPolicyUrl: null`:** Missing repo-level vulnerability reporting pointer; escalate via parent `nats-io` org guidance.
* **Unauthenticated NATS monitor ports:** NATS HTTP monitoring exposes server topology and connection metadata unless bound internally.
* **High cardinality:** Broad `connz`/`subsz` flags can inflate memory and scrape latency on large multi-tenant clusters.

---

## Architectural Trade-offs and Limitations

* **Sidecar `prometheus-nats-exporter` vs. native server metrics:** Keeps Prometheus formatting decoupled from NATS core, adding a sidecar process and HTTP poll hop (`v0.20.3`).
* **Go binary vs. pure Rust:** Official CNCF `nats-io` exporter, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps messaging exporters out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v0.20.3`, zero advisories. | No root `SECURITY.md` & `securityPolicyUrl: null`. |
| `GOVERNANCE.md`, `docker-bake.hcl`, `24` issues. | `connz`/`subsz` can spike cardinality. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs directly with `nack` & `prometheus`. | Pre-1.0 churn tracks NATS JetStream updates. |
| Active commits pushed `2026-12-28`. | Exposed monitor ports leak cluster topology. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Prometheus NATS Exporter` strictly as an optional external messaging telemetry **`Interop`** sidecar with isolated monitor ports (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | prometheus-nats-exporter (`v0.20.3`) | nack (`v0.25.0`) | statsd_exporter (`v0.31.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Exporter) | Go (Controller) | Go (Bridge) | Pure Rust (`srx-verify`) |
| Primary role | NATS metrics | JetStream CRDs | StatsD bridge | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage monitor-port isolation and cardinality flags.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Collects standardized JetStream and route metrics inside Prometheus (`v0.20.3`).
* **SRE / operator:** Alerts on consumer lag, slow consumers, and cluster quorum shifts.
* **Developer:** Diagnoses message-queue backpressure using `walkthrough/` Grafana dashboards.
* **Switching costs and lock-in:** Low — standard Prometheus exposition format.

---

## STRIDE Threat Model

| Category | Risk in prometheus-nats-exporter (`v0.20.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue endpoint impersonates NATS monitor | Bind exporter locally beside NATS pod |
| **Tampering** | Altered flags widen scrape endpoints | Manage exporter manifests via GitOps PRs |
| **Repudiation** | Missing record of exporter version | Store `v0.20.3` digests inside `srx-verify` |
| **Information Disclosure** | Exposed `varz`/`connz` leaks topology | Restrict `/metrics` & monitor ports via netpol |
| **Denial of Service** | Heavy `subsz` poll stalls NATS monitor | Keep expensive flags off in large hubs |
| **Elevation of Privilege** | Container escape via sidecar pod | Run non-root with read-only root filesystem |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Cardinality spike | High | Medium | Prometheus OOM risk | Series count alert | Disable `connz`/`subsz` detail flags |
| Exposed monitor port | Medium | Low | Topology info leak | Network audit | Bind loopback/internal subnet only |
| NATS version skew | Medium | Low | Missing JetStream stats | Exporter error logs | Align `v0.20.3` with server release |
| Missing `SECURITY.md` | Low | Medium | Delayed vuln contact | Policy audit | Escalate via `nats-io` org |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SREs and platform engineers operating NATS and JetStream clusters monitored by Prometheus. |
| **Positioning & Messaging** | Official `nats-io` Prometheus exporter exposing NATS server and JetStream telemetry. |
| **Distribution & Acquisition Channels** | Distributed via `nats-io/prometheus-nats-exporter` (`510` stars), `.goreleaser.yml`, and NATS Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF NATS ecosystem project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption alongside NATS servers and `nack`. |
| **Ecosystem, Partnerships & Moats** | `GOVERNANCE.md`, `docker-bake.hcl`, bi-monthly cadence, zero advisories. |
| **Retention, Expansion & Risks** | Pre-1.0 churn and missing repo-local `SECURITY.md`. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave NATS exporters external.
* **Verified telemetry `Interop`:** Record `v0.20.3` digests inside `srx-verify` (`ADR-0008`).
* **Sidecar isolation:** Colocate exporters next to NATS servers instead of exposing monitor ports broadly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Prometheus NATS Exporter Effective Today

* Delivers the official **`Apache-2.0`** CNCF NATS Prometheus exporter (`v0.20.3`, `510` stars, `179` forks, `24` issues) with `GOVERNANCE.md`, `docker-bake.hcl`, active December `2026` commits, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go messaging exporters strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.20.3` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `nack`, `prometheus`, `prometheus-operator`, and `statsd-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing unauthenticated NATS monitoring endpoints across reachable networks.
* Omitting a root `SECURITY.md` or `securityPolicyUrl`.
* Embedding Go messaging exporters inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [nats-io/prometheus-nats-exporter Repository (Apache-2.0)](https://github.com/nats-io/prometheus-nats-exporter)
* [prometheus-nats-exporter `v0.20.3` Release Notes](https://github.com/nats-io/prometheus-nats-exporter/releases/tag/v0.20.3)
* [prometheus-nats-exporter `LICENSE` (Apache-2.0)](https://github.com/nats-io/prometheus-nats-exporter/blob/main/LICENSE)

---

## Cross-References

* [NATS NACK Controller Dossier](../nack/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [Prometheus Operator Dossier](../prometheus-operator/README.md)
* [StatsD Exporter Dossier](../statsd-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
