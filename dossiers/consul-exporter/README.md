# Consul Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus/consul_exporter](https://github.com/prometheus/consul_exporter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `hashicorp/consul/api v1.33.4`, `client_golang v1.25.0`, `kingpin/v2`, `exporter-toolkit/web`) official Prometheus exporter for HashiCorp Consul metrics (`cmd/consul_exporter/consul_exporter.go`, `pkg/exporter/`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `Dockerfile`, `Dockerfile.distroless`, `MAINTAINERS.md`, `Makefile`, `Makefile.common`, `NOTICE`, `README.md`, `SECURITY.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Consul Exporter** (`prometheus/consul_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus/consul_exporter` | SPDX `Apache-2.0` | release `v0.13.0` | stars `469` | pushed `2026-12-17` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Exporter binary (`cmd/consul_exporter/consul_exporter.go`) listening on `:9107` via `exporter-toolkit/web`. |
| **TUI** | None | Headless Prometheus Consul exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | None | Exposes HTTP `/metrics` on `:9107` and imports `net/http/pprof`; docs live in `README.md`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `469` stars, `176` forks, and `30` open issues on `prometheus/consul_exporter` (`master` branch, HEAD `cd2630e29` committed `2026-12-17`).
* **Verified releases:** Latest **`v0.13.0`** (`2024-11-06`), after `v0.12.1` (`2024-07-31`), `v0.12.0` (`2024-04-26`), and `v0.11.0` (`2023-12-25`) — roughly a **25-month tag gap** compared with `2026-12-17` pushes.
* **CLI flags (`cmd/consul_exporter/consul_exporter.go`):** `--web.telemetry-path` (`/metrics`), `--consul.health-summary`, agent-only mode flag (`v0.11.0`), plus `exporter-toolkit/web` (`:9107`) and `promslog` flags.
* **Container packaging:** Ships both standard `Dockerfile` and `Dockerfile.distroless`.
* **Security reporting note:** Ships root **`SECURITY.md`**, `MAINTAINERS.md`, and `NOTICE`; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Consul HTTP API collector (`pkg/exporter/`, `hashicorp/consul/api v1.33.4`):** Scrapes cluster health, service catalogs, service metadata (`v0.11.0`), and member info (`v0.12.0`).
* **Agent-only mode (`v0.11.0`):** Restricts scraping to the local Consul agent rather than querying cluster-wide catalog endpoints.
* **Health summary toggle (`--consul.health-summary`):** Generates aggregate service health summaries alongside individual checks.
* **Case-sensitive service fix (`v0.12.1`):** Fixed duplicate service reporting when service names differ only by casing (`#321`).
* **Distroless container (`Dockerfile.distroless`):** Minimizes shipped runtime surface inside container deployments.
* **Maintenance cadence (`go 1.26.0` vs. `v0.13.0` tag):** Automated/common dependency commits landed through `2026-12-17`, while no new release tag shipped since `2024-11-06`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Consul Exporter` strictly as an optional external Consul telemetry **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Consul["Consul Agent / Cluster HTTP API"] --> CE["consul_exporter (:9107, v0.13.0)"]
    CE -->|"Service / Health / Member metrics"| Prom["Prometheus /metrics"]
    Dist["Dockerfile.distroless"] --> CE
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> CE
```

---

## Release Notes and Feature Evolution

* **`v0.13.0` (`2024-11-06`, pushed `2026-12-17`, `469` stars, `Apache-2.0`):** Updated logging library (`#334`).
* **`v0.12.1` (`2024-07-31`):** Fixed duplicate services differing only by casing (`#321`).
* **`v0.12.0` (`2024-04-26`) & `v0.11.0` (`2023-12-25`):** Added member info metrics (`#300`), service metadata metrics (`#264`), and agent-only mode flag (`#283`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags on `cmd/consul_exporter/consul_exporter.go` plus `exporter-toolkit/web` config files.
* **Key flags:** `--web.telemetry-path` (`/metrics`), `--consul.health-summary`, agent-only mode, and `:9107` listener flags.
* **Security scope:** Use read-only Consul ACL tokens, restrict `:9107` (which imports `net/http/pprof`) to internal monitoring networks, prefer `Dockerfile.distroless` builds, track the ~25-month tag gap since `v0.13.0`, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless Prometheus exporter.

---

## Developer Workflow Analysis

1. **Issue read-only ACL token:** Grant strictly service/health/node read permissions inside Consul.
2. **Choose scrape scope:** Run agent-only mode on local agents or central mode against a dedicated server.
3. **Evaluate distroless image:** Use `Dockerfile.distroless` and audit `v0.13.0` vs. current `go 1.26.0` `master` builds.
4. **Archive receipts:** Store pinned digests and the ~25-month tag gap note inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `469` stars, `176` forks, and `30` open issues on `prometheus/consul_exporter` (`Apache-2.0`).
* **Scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (Go exporter daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `prometheus/consul_exporter`.
* **Security governance:** Ships root `SECURITY.md`, `MAINTAINERS.md`, `NOTICE`, and `Dockerfile.distroless`.
* **~25-month tag gap:** No tagged release since `2024-11-06` (`v0.13.0`) despite `master` pushes through `2026-12-17` (`go 1.26.0`).
* **Exposed `pprof` & Consul ACLs:** Imports `net/http/pprof` and queries Consul APIs using tokens that must remain strictly read-only.

---

## Architectural Trade-offs and Limitations

* **Out-of-process `consul_exporter` vs. native Consul Prometheus telemetry:** Exposes rich service catalog/health check gauges that native agent metrics omit, at the cost of extra HTTP API polling load and another sidecar.
* **BSL-1.1 Consul upstream vs. `Apache-2.0` exporter:** The exporter stays cleanly `Apache-2.0` while Consul itself carries non-permissive licensing constraints for Sharbh core.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, root `SECURITY.md`, zero advisories. | ~25-month gap since `v0.13.0` tag (`2024-11-06`). |
| `Dockerfile.distroless` & agent-only mode. | Imports `net/http/pprof`; Consul API polling load. |

| Opportunities | Threats |
| :--- | :--- |
| Active `go 1.26.0` & `consul/api v1.33.4` on `master`. | Stale tagged container builds miss CVE bumps. |
| Rich service metadata & member info metrics. | Broad Consul ACL tokens expose service topology. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Consul Exporter` strictly as an optional external Consul telemetry **`Interop`** target with read-only ACL tokens (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | consul_exporter (`v0.13.0`) | bind_exporter (`v0.8.0`) | PushProx (`v0.2.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Exporter) | Go (Exporter) | Go (Proxy + Client) | Pure Rust (`srx-verify`) |
| Primary role | Consul service/health metrics | BIND DNS stats metrics | NAT scrape traversal | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage Consul ACLs and consider building pinned `master` snapshots between rare release tags.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Exports Consul service health, metadata, and member info gauges into Prometheus (`v0.13.0`).
* **SRE / operator:** Monitors cluster-wide or agent-local Consul health summaries on `:9107`.
* **Developer:** Tracks service readiness alerts in Grafana without calling Consul HTTP APIs directly.
* **Switching costs and lock-in:** Low — standard Prometheus metric names keep migration friction low; main churn triggers are the ~25-month tag gap and adoption of Consul's native telemetry or Kubernetes service discovery.

---

## STRIDE Threat Model

| Category | Risk in consul_exporter (`v0.13.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen Consul ACL token | Issue least-privilege read-only ACL tokens |
| **Tampering** | Altered untagged container image | Pin immutable digests inside `srx-verify` |
| **Repudiation** | Unrecorded version across ~25-month tag gap | Track exact commit/digest in `srx-verify` |
| **Information Disclosure** | Exposed `pprof` or `/metrics` leaks catalog | Restrict `:9107` behind TLS & internal ACLs |
| **Denial of Service** | Heavy catalog scrapes hit Consul servers | Use agent-only mode & tune scrape intervals |
| **Elevation of Privilege** | Overbroad container runtime surface | Deploy `Dockerfile.distroless` non-root |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stale `v0.13.0` CVEs | Medium | High | Exporter runtime exposure | Container/SBOM scan | Build pinned `master` (`go 1.26.0`) |
| Consul catalog overload | Medium | Medium | Degraded service discovery | Consul API latency alerts | Switch to agent-only mode |
| Overbroad ACL token | Medium | Low | Topology metadata leak | Consul ACL audit | Replace with read-only token |
| Exposed `pprof` handler | Low | Low | Runtime profile leak | Network policy audit | Restrict `:9107` internally |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and SREs running HashiCorp Consul service discovery fleets. |
| **Positioning & Messaging** | Official Prometheus exporter for Consul service health, catalog, and member metrics. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus/consul_exporter` (`469` stars) and distroless containers. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-maintained under `prometheus`. |
| **Sales Motion & Adoption Loop** | Installed directly from Consul observability guides alongside `node_exporter`. |
| **Ecosystem, Partnerships & Moats** | Official `prometheus` org home, distroless image, `consul/api v1.33.4`. |
| **Retention, Expansion & Risks** | ~25-month tag gap and upstream Consul license shifts reducing new adoption. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Consul exporters external.
* **Verified telemetry `Interop`:** Record pinned digests and the ~25-month tag gap inside `srx-verify` (`ADR-0008`).
* **Read-only ACL baseline:** Reject write-capable Consul tokens in observability configs.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Consul Exporter Effective Today

* Offers the official **`Apache-2.0`** Consul exporter (`v0.13.0`, `469` stars, `176` forks) with root `SECURITY.md`, `Dockerfile.distroless`, agent-only mode, service metadata metrics, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Consul telemetry exporters strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Records `v0.13.0` / `go 1.26.0` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `consul`, `bind-exporter`, and `pushprox`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Leaving tagged releases dormant for ~25 months while `master` tracks newer Go toolchains.
* Importing `net/http/pprof` onto the same default listener as metrics without network isolation.
* Embedding Go telemetry exporters for external service-discovery tools inside Sharbh's pure-Rust core.

---

## Primary Sources

* [prometheus/consul_exporter Repository (Apache-2.0)](https://github.com/prometheus/consul_exporter)
* [consul_exporter `v0.13.0` Release Notes](https://github.com/prometheus/consul_exporter/releases/tag/v0.13.0)
* [consul_exporter `SECURITY.md`](https://github.com/prometheus/consul_exporter/blob/master/SECURITY.md)

---

## Cross-References

* [Consul Dossier](../consul/README.md)
* [BIND Exporter Dossier](../bind-exporter/README.md)
* [PushProx Dossier](../pushprox/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
