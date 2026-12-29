# Stackdriver Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-community/stackdriver_exporter](https://github.com/prometheus-community/stackdriver_exporter) *(legacy alias `frodenas/stackdriver_exporter` redirects here)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `kingpin/v2`, `exporter-toolkit/web`, `PuerkitoBio/rehttp v1.4.0`) Google Cloud Monitoring (Stackdriver) Prometheus exporter (`stackdriver_exporter.go`, `stackdriver_exporter_test.go`, `collectors/`, `config/`, `delta/`, `hash/`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `Dockerfile`, `MAINTAINERS.md`, `Makefile`, `Makefile.common`, `NOTICE`, `Procfile`, `README.md`, `SECURITY.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Stackdriver Exporter** (`prometheus-community/stackdriver_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-community/stackdriver_exporter` | SPDX `Apache-2.0` | release `v0.20.0` | stars `299` | pushed `2026-12-17` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Exporter daemon binary (`stackdriver_exporter.go`) listening on `:9255` via `exporter-toolkit/web`. |
| **TUI** | None | Headless GCP Cloud Monitoring exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cloud observability exporter; no bundled IDE extension. |
| **Web** | None | Exposes HTTP `/metrics` (and optional separate Stackdriver path) on `:9255`; docs in `README.md`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `299` stars, `121` forks, and `76` open issues on `prometheus-community/stackdriver_exporter` (`master` branch, HEAD `676d2aa4a` committed `2026-12-17`).
* **Verified releases:** Latest **`v0.20.0`** (`2026-12-02`), after `v0.19.0` (`2026-06-08`), `v0.18.0` (`2025-01-21`), and `v0.17.0` (`2024-11-04`).
* **CLI flags (`kingpin`, `stackdriver_exporter.go`, default `:9255`):** `--web.telemetry-path` (`/metrics`), `--web.stackdriver-telemetry-path` (`/metrics`), `--google.project-ids` (repeatable), `--google.projects.filter-refresh-interval` (added `v0.20.0`), `--google.universe-domain` (added `v0.19.0`), `--monitoring.metrics-prefixes` (repeatable).
* **Legacy alias:** `frodenas/stackdriver_exporter` redirects to `prometheus-community/stackdriver_exporter` (verified `2026-12-29`).
* **Security reporting note:** Ships root **`SECURITY.md`**, `MAINTAINERS.md`, and `NOTICE`; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **GCP Cloud Monitoring scraper (`collectors/`, `config/`):** Queries Google Cloud Monitoring APIs across repeatable `--google.project-ids` and `--monitoring.metrics-prefixes` (replacing deprecated comma-delimited flags from `v0.17.0`).
* **Dynamic project refresh (`v0.20.0`):** Opt-in `--google.projects.filter-refresh-interval` (`#540`) refreshes matching GCP projects without restarting the exporter.
* **Custom universe domains (`v0.19.0`):** `--google.universe-domain` (`#430`) supports non-default Google Cloud universes.
* **Selective `?collect` scraping (`v0.18.0`):** Supports granular prefixes, aggregate deltas (`delta/`), and descriptor caching (`#387`, `#389`).
* **Container CA trust-store hardening (`v0.20.0`):** Updated container CA certificates to distrust `emSign` / `eMudhra` root CAs.
* **Retry HTTP transport (`PuerkitoBio/rehttp v1.4.0`):** Smooths transient GCP API failures during metric pulls.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Stackdriver Exporter` strictly as an optional external GCP observability **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    GCP["Google Cloud Monitoring API"] --> SD["stackdriver_exporter (:9255, v0.20.0)"]
    SD -->|"delta / descriptor cache"| Prom["Prometheus /metrics"]
    Filters["google.project-ids / prefixes"] --> SD
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> SD
```

---

## Release Notes and Feature Evolution

* **`v0.20.0` (`2026-12-02`, pushed `2026-12-17`, `299` stars, `Apache-2.0`):** Added opt-in `--google.projects.filter-refresh-interval` (`#540`) and updated container CA certificates to distrust `emSign`/`eMudhra` CAs.
* **`v0.19.0` (`2026-06-08`):** Added `--google.universe-domain` (`#430`) and fixed colons (`:`) in metrics filter queries (`#428`).
* **`v0.18.0` (`2025-01-21`):** Expanded `?collect` prefix support (`#387`) and descriptor cache / aggregate delta options (`#389`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags on `stackdriver_exporter.go` plus `exporter-toolkit/web` listener configs (`:9255`).
* **Key flags:** `--web.telemetry-path`, `--web.stackdriver-telemetry-path`, `--google.project-ids`, `--google.projects.filter-refresh-interval`, `--google.universe-domain`, `--monitoring.metrics-prefixes`.
* **Security scope:** Run `v0.20.0+` to exclude distrusted `emSign`/`eMudhra` CAs, authenticate with GKE Workload Identity instead of static service-account JSON keys, migrate off deprecated comma-delimited flags, restrict `:9255`, pin digests, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless Go exporter.

---

## Developer Workflow Analysis

1. **Bind Workload Identity:** Grant read-only Cloud Monitoring viewer IAM roles without static JSON key files.
2. **Scope metric prefixes:** Use repeatable `--monitoring.metrics-prefixes` and `?collect` filters to avoid API quota exhaustion.
3. **Deploy `v0.20.0+`:** Benefit from distrusted-CA removal and dynamic project filter refresh (`#540`).
4. **Archive receipts:** Store `v0.20.0` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `299` stars, `121` forks, and `76` open issues on `prometheus-community/stackdriver_exporter` (`Apache-2.0`).
* **GCP API latency / quota burn:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (Go exporter daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `prometheus-community/stackdriver_exporter`.
* **Container CA hardening (`v0.20.0`):** Explicitly updated container CA certificates to distrust `emSign`/`eMudhra` root CAs.
* **Security governance:** Ships root `SECURITY.md`, `MAINTAINERS.md`, and `NOTICE`.
* **GCP quota & IAM credential surface:** Broad metric prefixes burn Monitoring API quotas quickly, and static service-account JSON keys remain an unnecessary risk compared with Workload Identity.

---

## Architectural Trade-offs and Limitations

* **Out-of-process Stackdriver exporter vs. native GCP Managed Service for Prometheus:** Pulls vendor-specific GCP Cloud Monitoring gauges into self-hosted Prometheus cleanly, at the cost of API latency, delta buffering, and quota management.
* **GCP-specific scope:** Couples strictly to Google Cloud Monitoring APIs.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, root `SECURITY.md`, zero advisories. | `76` open issues; GCP API quota sensitivity. |
| `v0.20.0` CA hardening & project refresh. | GCP-specific; requires Workload Identity setup. |

| Opportunities | Threats |
| :--- | :--- |
| Custom `--google.universe-domain` support. | Pre-`v0.20.0` images trust distrusted CAs. |
| Granular `?collect` & descriptor cache options. | Broad metric prefixes blow GCP API budgets. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Stackdriver Exporter` strictly as an optional external GCP telemetry **`Interop`** target pinned at `v0.20.0+` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | stackdriver_exporter (`v0.20.0`) | YACE (`v0.69.0`) | cloudwatch_exporter (`v0.18.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Exporter) | Go (Exporter) | Java (unmaintained) | Pure Rust (`srx-verify`) |
| Primary role | GCP Cloud Monitoring | AWS CloudWatch (active) | AWS CloudWatch (legacy) | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay Google Cloud Monitoring API read charges and manage prefix/interval tuning.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Consolidates multi-project GCP Cloud Monitoring metrics into central Prometheus (`v0.20.0`).
* **SRE / operator:** Refreshes project filters automatically without restarts and tunes delta/descriptor caching to control API usage.
* **Developer:** Views GCP managed-service alerts alongside Kubernetes metrics in one Grafana stack.
* **Switching costs and lock-in:** Low — standard Prometheus metrics keep migration friction low; main churn triggers are GCP Managed Service for Prometheus adoption or API read-quota costs.

---

## STRIDE Threat Model

| Category | Risk in stackdriver_exporter (`v0.20.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Distrusted CA or leaked JSON key file | Run `v0.20.0+` & use GKE Workload Identity |
| **Tampering** | Altered metric filter or project list | Manage CLI flags/configs declaratively in Git |
| **Repudiation** | Unrecorded exporter image version | Pin `v0.20.0` digests inside `srx-verify` |
| **Information Disclosure** | Exposed `:9255` leaks cloud metadata | Protect `/metrics` with TLS/BasicAuth & ACLs |
| **Denial of Service** | Unbounded prefixes hit GCP quota caps | Narrow `--monitoring.metrics-prefixes` & `?collect` |
| **Elevation of Privilege** | Overbroad GCP IAM role | Grant read-only Monitoring viewer role only |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Pre-`v0.20.0` container CA | Medium | Low | Distrusted root CA in image | Image scan | Upgrade to `v0.20.0+` |
| GCP Monitoring quota hit | Medium | Medium | Stale cloud metrics | Exporter error logs | Narrow prefixes / widen interval |
| Static JSON key leak | High | Low | Unauthorized GCP reads | Secret scanner | Rotate & adopt Workload Identity |
| Deprecated flag failure | Low | Low | Startup error on future cut | CI config check | Use repeatable `--google.project-ids` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | GCP platform engineers and SREs centralizing Cloud Monitoring metrics inside self-hosted Prometheus. |
| **Positioning & Messaging** | Official `prometheus-community` exporter for Google Cloud Monitoring (Stackdriver). |
| **Distribution & Acquisition Channels** | Distributed via `prometheus-community/stackdriver_exporter` (`299` stars) and containers. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); teams pay GCP Cloud Monitoring API read costs. |
| **Sales Motion & Adoption Loop** | Adopted for multi-cloud Prometheus stacks aggregating AWS (YACE) and GCP telemetry. |
| **Ecosystem, Partnerships & Moats** | Official `prometheus-community` governance, `v0.20.0` CA hygiene, universe-domain support. |
| **Retention, Expansion & Risks** | Native GCP Managed Service for Prometheus and `76`-issue backlog. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave GCP exporters external.
* **Verified telemetry `Interop`:** Record `v0.20.0` digests inside `srx-verify` (`ADR-0008`).
* **Keyless cloud auth:** Prefer Workload Identity over static service-account JSON keys.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Stackdriver Exporter Effective Today

* Offers the official **`Apache-2.0`** GCP Monitoring exporter (`v0.20.0`, `299` stars, `121` forks) with root `SECURITY.md`, `emSign`/`eMudhra` CA removal, dynamic project filter refresh, universe domains, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps cloud telemetry exporters strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.20.0` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `yet-another-cloudwatch-exporter` and `gcp-compute-persistent-disk-csi-driver`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping static GCP service-account JSON keys inside exporter manifests.
* Scraping unbounded metric prefixes that silently burn cloud API quotas.
* Embedding cloud-specific Go exporters inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus-community/stackdriver_exporter Repository (Apache-2.0)](https://github.com/prometheus-community/stackdriver_exporter)
* [stackdriver_exporter `v0.20.0` Release Notes](https://github.com/prometheus-community/stackdriver_exporter/releases/tag/v0.20.0)
* [stackdriver_exporter `v0.19.0` Release Notes](https://github.com/prometheus-community/stackdriver_exporter/releases/tag/v0.19.0)
* [stackdriver_exporter `SECURITY.md`](https://github.com/prometheus-community/stackdriver_exporter/blob/master/SECURITY.md)

---

## Cross-References

* [Yet Another CloudWatch Exporter Dossier](../yet-another-cloudwatch-exporter/README.md)
* [CloudWatch Exporter Dossier](../cloudwatch-exporter/README.md)
* [GCP Compute Persistent Disk CSI Driver Dossier](../gcp-compute-persistent-disk-csi-driver/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
