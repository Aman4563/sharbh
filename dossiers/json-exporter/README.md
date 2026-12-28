# JSON Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-community/json_exporter](https://github.com/prometheus-community/json_exporter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** HTTP JSON-to-Prometheus multi-target exporter (`cmd/`, `config/`, `examples/`, `exporter/`, `test/`, `main.go`, `Dockerfile`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `MAINTAINERS.md`, `SECURITY.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **JSON Exporter** (`prometheus-community/json_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-community/json_exporter` | SPDX `Apache-2.0` | release `v0.8.0` | stars `747` | pushed `2026-12-24` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone Go daemon (`main.go`, `cmd/`, `exporter/`) exposing HTTP `/metrics` and `/probe` endpoints. |
| **TUI** | None | Headless JSON metrics exporter daemon only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | Minimal | Serves Prometheus exposition endpoints (`/metrics`, `/probe`) for scraping. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `747` stars, `224` forks, and **`105` open issues** on `prometheus-community/json_exporter` (`master` branch).
* **Verified releases:** `v0.8.0` (`2026-08-13`), `v0.7.0` (`2025-02-05`), `v0.6.0` (`2023-06-06`), `v0.5.0` (`2022-07-11`), and `v0.4.0` (`2022-01-18`), pushed `2026-12-24`.
* **Build & governance files:** Ships `SECURITY.md`, `MAINTAINERS.md`, `VERSION`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `Dockerfile`, `cmd/`, `config/`, `examples/`, `exporter/`, `main.go`, and `test/`.
* **Security reporting note:** Root **`SECURITY.md` present**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Multi-target `/probe` engine (`exporter/`, `cmd/`, `main.go`):** Fetches remote HTTP JSON payloads on scrape and translates values into Prometheus metrics via JSONPath modules.
* **Module configuration (`config/`, `examples/`):** Defines named scraper modules specifying HTTP methods, headers, authentication, and metric extraction paths.
* **JSONPath extraction rules:** Maps nested JSON objects and arrays into labeled counters, gauges, and string-value series.
* **Integration test fixtures (`test/`):** Validates module parsing, JSONPath extraction, and scrape error handling.
* **Standard Prometheus release pipeline (`.promu.yml`, `VERSION`, `Dockerfile`):** Builds static Go binaries and container images under `prometheus-community`.
* **Static analysis & linting (`.golangci.yml`, `.yamllint`):** Checks Go code and YAML config fixtures.
* **Governance & security docs (`MAINTAINERS.md`, `SECURITY.md`):** Publishes official Prometheus community ownership and vulnerability contacts.
* **Slow pre-1.0 release cadence (`v0.8.0` `2026-08-13`, `v0.7.0` `2025-02-05`, `v0.6.0` `2023-06-06`):** Roughly `18` months between recent minor tags, though commits landed `2026-12-24`.
* **Elevated issue backlog (`105` open issues across `747` stars):** High ratio of open feature requests and JSONPath edge cases.
* **Complements `prometheus`, `blackbox-exporter`, `snmp-exporter`, & `statsd-exporter`:** Fits beside multi-target probers in Prometheus fleets.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `JSON Exporter` strictly as an optional external multi-target probe **`Interop`** daemon (`ADR-0008`).

```mermaid
flowchart LR
    Prom["prometheus Scraper"] --> Exp["json_exporter (v0.8.0)"]
    Cfg["Module YAML (config/)"] --> Exp
    Exp --> API["Target HTTP JSON API"]
    Sharbh["Sharbh / srx-verify (Probe Interop)"] --> Exp
```

---

## Release Notes and Feature Evolution

* **`v0.8.0` (`2026-08-13`, pushed `2026-12-24`, `747` stars, `Apache-2.0`):** Latest minor release after `v0.7.0` (`2025-02-05`), `v0.6.0` (`2023-06-06`), `v0.5.0` (`2022-07-11`), and `v0.4.0` (`2022-01-18`).
* **Low tag velocity with active commits:** Minor tags land roughly every `1.5` years, while repository pushes reached `2026-12-24`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Module YAML modeled on `config/` and `examples/`, CLI flags in `cmd/`, and Prometheus scrape relabel configs.
* **Security scope:** Restrict `/probe` target allowlists via network policies and auth to prevent SSRF, keep API credentials out of scrape query strings, pin `v0.8.0` digests, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless multi-target HTTP exporter.

---

## Developer Workflow Analysis

1. **Author scrape module YAML:** Define target JSONPath selectors modeled on `examples/`.
2. **Test locally (`test/`):** Validate extracted metric names, types, and label cardinality.
3. **Lock down `/probe` access:** Restrict exporter egress strictly to approved target API subnets.
4. **Archive receipts:** Store `v0.8.0` digests and module YAML hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `747` stars, `224` forks, and **`105` open issues** on `prometheus-community/json_exporter` (`Apache-2.0`).
* **Probe latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `prometheus-community/json_exporter`.
* **Root `SECURITY.md` present:** Official Prometheus community reporting channel available.
* **Classic SSRF exposure on `/probe`:** Accepting arbitrary `target=` URLs lets callers reach internal metadata services unless firewalled tightly.
* **Backlog & cadence (`105` open issues):** Long gaps between minor releases delay JSONPath enhancements and bug fixes.

---

## Architectural Trade-offs and Limitations

* **Generic `json_exporter` vs. dedicated exporter:** Avoids writing custom Go exporters for internal JSON APIs, trading complex JSONPath rules and SSRF surface (`v0.8.0`).
* **Go daemon vs. pure Rust:** Official Prometheus community prober, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps HTTP probe daemons out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `SECURITY.md`, zero advisories. | **`105` open issues**; slow `18`-month tag pace. |
| Flexible multi-target `/probe` modules. | SSRF risk on arbitrary `target=` URLs. |

| Opportunities | Threats |
| :--- | :--- |
| Bridges legacy REST APIs into `prometheus`. | APIs adopt native `/metrics` or OTel SDKs. |
| Pairs with `blackbox-exporter` & `snmp-exporter`. | Unbounded JSON arrays spike cardinality. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `JSON Exporter` strictly as an optional external HTTP probe **`Interop`** daemon with strict egress filtering (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | json_exporter (`v0.8.0`) | blackbox_exporter | snmp_exporter | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Prober) | Go (Prober) | Go (Prober) | Pure Rust (`srx-verify`) |
| Primary role | HTTP JSON scraping | Synthetic probes | SNMP polling | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams own JSONPath maintenance and egress firewall rules.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Scrapes metrics from third-party REST/JSON endpoints without writing bespoke exporters (`v0.8.0`).
* **SRE / operator:** Isolates `/probe` egress so generic probers cannot pivot to cloud metadata endpoints.
* **Developer:** Prototypes JSONPath modules quickly for internal service status JSON routes.
* **Switching costs and lock-in:** Low — standard YAML configs and Prometheus exposition output.

---

## STRIDE Threat Model

| Category | Risk in json_exporter (`v0.8.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Spoofed target returns false JSON | Validate TLS certificates on outbound calls |
| **Tampering** | Malicious module YAML alters labels | Review `config/` YAML under GitOps PR gates |
| **Repudiation** | Missing audit of active module file | Store `v0.8.0` & YAML digests in `srx-verify` |
| **Information Disclosure** | SSRF reads `169.254.169.254` metadata | Deny metadata/private CIDRs via netpol |
| **Denial of Service** | Large JSON array explodes TSDB series | Limit JSONPath matches & scrape timeouts |
| **Elevation of Privilege** | Auth header leaked via misconfigured probe | Store API tokens strictly in mounted secrets |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `/probe` SSRF pivot | Critical | Medium | Internal API disclosure | Egress/WAF alert | Enforce target allowlist & netpol |
| Cardinality spike | High | Medium | Prometheus OOM risk | Series count alert | Tighten JSONPath selector |
| API schema change | Medium | Medium | Silent missing metrics | Absent-metric alert | Update module YAML & test |
| Slow tag cadence | Low | Medium | Delayed feature fixes | Release audit | Track `prometheus-community` PRs |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SREs and platform teams extracting Prometheus metrics from existing HTTP JSON APIs. |
| **Positioning & Messaging** | Official Prometheus community exporter scraping JSON endpoints via JSONPath modules. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus-community/json_exporter` (`747` stars) and `.promu.yml` releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Prometheus community project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption alongside `blackbox-exporter` and `snmp-exporter`. |
| **Ecosystem, Partnerships & Moats** | `SECURITY.md`, `MAINTAINERS.md`, zero advisories, reusable module pattern. |
| **Retention, Expansion & Risks** | `105` open issues, ~`18`-month tag interval, and native OTel/Prometheus adoption. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave probe daemons external.
* **Verified probe `Interop`:** Track `v0.8.0` digests and module YAML hashes in `srx-verify` (`ADR-0008`).
* **Fail-closed egress:** Require outbound network policies on every multi-target `/probe` deployment.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes JSON Exporter Effective Today

* Offers a flexible **`Apache-2.0`** multi-target JSON prober (`v0.8.0`, `747` stars, `224` forks) with `SECURITY.md`, `test/` fixtures, and zero published advisories, while carrying `105` open issues.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go HTTP probe daemons strictly out-of-process (`ADR-0008`).
* **Config receipts:** Tracks `v0.8.0` digests and YAML hashes inside `srx-verify`.
* **Peer alignment:** Sits beside `prometheus`, `blackbox-exporter`, `snmp-exporter`, and `statsd-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Allowing generic `/probe` targets to reach unrestricted internal or metadata networks.
* Leaving large JSON array extractions uncapped against TSDB cardinality limits.
* Embedding Go probe daemons inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus-community/json_exporter Repository (Apache-2.0)](https://github.com/prometheus-community/json_exporter)
* [json_exporter `v0.8.0` Release Notes](https://github.com/prometheus-community/json_exporter/releases/tag/v0.8.0)
* [json_exporter `SECURITY.md`](https://github.com/prometheus-community/json_exporter/blob/master/SECURITY.md)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [Blackbox Exporter Dossier](../blackbox-exporter/README.md)
* [SNMP Exporter Dossier](../snmp-exporter/README.md)
* [StatsD Exporter Dossier](../statsd-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
