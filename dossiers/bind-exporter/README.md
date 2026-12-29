# BIND Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-community/bind_exporter](https://github.com/prometheus-community/bind_exporter) *(legacy alias `digitalocean/bind_exporter` redirects here)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `client_golang v1.25.0`, `exporter-toolkit v0.21.0`, `kingpin/v2`) official Prometheus exporter for BIND DNS servers (`bind_exporter.go`, `bind_exporter_test.go`, `bind/json/`, `bind/xml/`, `fixtures/`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md`, `Dockerfile`, `MAINTAINERS.md`, `Makefile`, `Makefile.common`, `NOTICE`, `README.md`, `SECURITY.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **BIND Exporter** (`prometheus-community/bind_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-community/bind_exporter` | SPDX `Apache-2.0` | release `v0.8.0` | stars `356` | pushed `2026-12-17` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Exporter daemon binary (`bind_exporter.go`) listening on `:9119` via `exporter-toolkit/web`. |
| **TUI** | None | Headless Prometheus DNS exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | Minimal | Serves HTTP `/metrics` and landing page on `:9119` (imports `net/http/pprof`); docs live in `README.md`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `356` stars, `112` forks, and `9` open issues on `prometheus-community/bind_exporter` (`master` branch, HEAD `b1d9e4776` committed `2026-12-17`).
* **Verified releases:** Latest **`v0.8.0`** (`2024-11-06`), after `v0.7.0` (`2023-08-11`), `v0.6.1` (`2023-03-22`), and `v0.6.0` (`2022-11-16`) — roughly a **25-month tag gap** compared with `2026-12-17` pushes.
* **CLI flags (`kingpin`, `bind_exporter.go`, default `:9119`):** `--bind.stats-groups` (default `server,view`), `--bind.pid-file` (optional process collector), `--bind.stats-url`, `--bind.stats-version`, `--bind.timeout`, `--web.telemetry-path`, plus `exporter-toolkit/web` and `promslog` flags.
* **Legacy alias:** `digitalocean/bind_exporter` redirects to `prometheus-community/bind_exporter` (verified `2026-12-29`).
* **Security reporting note:** Ships root **`SECURITY.md`**, `MAINTAINERS.md`, and `NOTICE`; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Dual stats-channel parser (`bind/json/`, `bind/xml/`):** Scrapes BIND statistics channels over HTTP using XML v3 or JSON v1 (`v0.7.0` PR `#169`); dropped legacy XML v2 in `v0.8.0` (`#171`).
* **Selective stat groups (`--bind.stats-groups`):** Defaults to `server,view` and deprecated noisy task stats collection by default (`v0.8.0` `#200`).
* **DNS & RPZ telemetry:** Exports resolver error labels (incl. `REFUSED`, `v0.6.0` `#125`), boot time, query success, and `rpz_rewrites` (`v0.8.0` `#208`).
* **Optional PID-file process collector:** Registers `collectors.NewProcessCollector` when `--bind.pid-file` is set.
* **Exporter toolkit listener (`:9119`):** Supports TLS/BasicAuth and landing page links via `prometheus/exporter-toolkit/web`.
* **Maintenance cadence (`go 1.26.0` vs. `v0.8.0` tag):** Dependency commits pushed through `2026-12-17`, while no release tag shipped since `2024-11-06`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `BIND Exporter` strictly as an optional external DNS telemetry **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    BIND["BIND9 Stats Channel (XML v3 / JSON v1)"] --> BE["bind_exporter (:9119, v0.8.0)"]
    BE -->|"server, view, rpz_rewrites"| Prom["Prometheus /metrics"]
    PID["Optional bind.pid-file"] --> BE
    Sharbh["Sharbh / srx-verify (DNS Interop)"] --> BE
```

---

## Release Notes and Feature Evolution

* **`v0.8.0` (`2024-11-06`, pushed `2026-12-17`, `356` stars, `Apache-2.0`):** Dropped XML statistics v2 (`#171`), deprecated task stats by default (`#200`), updated logging library (`#212`), and added `rpz_rewrites` metric (`#208`).
* **`v0.7.0` (`2023-08-11`):** Implemented JSON stats v1 parsing (`#169`).
* **`v0.6.1` (`2023-03-22`) & `v0.6.0` (`2022-11-16`):** Fixed negative-value unmarshalling (`#166`) and added `REFUSED` label to `bind_resolver_response_errors_total` (`#125`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags on `bind_exporter.go` plus `exporter-toolkit/web` listener configs.
* **Key flags:** `--bind.stats-groups` (`server,view`), `--bind.pid-file`, `--bind.stats-url`, `--bind.stats-version`, `--bind.timeout`, `--web.telemetry-path`, `:9119` listener flags.
* **Security scope:** Bind BIND9's statistics channel strictly to `127.0.0.1`, isolate `:9119` (which imports `net/http/pprof`) inside internal monitoring networks, track the ~25-month tag gap since `v0.8.0`, pin digests, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless Prometheus exporter.

---

## Developer Workflow Analysis

1. **Lock down BIND stats channel:** Restrict `statistics-channels` inside `named.conf` to loopback only.
2. **Select stats format:** Use JSON v1 or XML v3 (XML v2 was dropped in `v0.8.0`).
3. **Control cardinality:** Keep default `--bind.stats-groups=server,view` unless zone/task stats are explicitly needed.
4. **Archive receipts:** Store pinned digests and the ~25-month tag gap note inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `356` stars, `112` forks, and `9` open issues on `prometheus-community/bind_exporter` (`Apache-2.0`).
* **DNS stats scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (Go exporter daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `prometheus-community/bind_exporter`.
* **Security governance:** Ships root `SECURITY.md`, `MAINTAINERS.md`, and `NOTICE`.
* **~25-month tag gap:** No tagged release since `2024-11-06` (`v0.8.0`) despite `master` pushes through `2026-12-17` (`go 1.26.0`).
* **Exposed `pprof` & stats channel:** Imports `net/http/pprof` and scrapes BIND's local statistics HTTP endpoint, which leaks DNS zone/query metadata if exposed.

---

## Architectural Trade-offs and Limitations

* **Out-of-process `bind_exporter` vs. BIND native stats:** Converts BIND's XML/JSON statistics cleanly into Prometheus gauges without patching BIND, while adding a Go sidecar.
* **Task stats deprecated (`v0.8.0`):** Cuts scrape overhead and noise on busy resolvers.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, root `SECURITY.md`, `9` open issues. | ~25-month gap since `v0.8.0` tag (`2024-11-06`). |
| Supports JSON v1, XML v3, & `rpz_rewrites`. | Imports `net/http/pprof`; BIND-only scope. |

| Opportunities | Threats |
| :--- | :--- |
| Active `go 1.26.0` updates on `master`. | Stale tagged images miss Go CVE fixes. |
| Drops noisy task stats by default (`v0.8.0`). | Exposed stats channel leaks DNS zone info. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `BIND Exporter` strictly as an optional external DNS telemetry **`Interop`** target with loopback stats channels (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | bind_exporter (`v0.8.0`) | consul_exporter (`v0.13.0`) | stackdriver_exporter (`v0.20.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Exporter) | Go (Exporter) | Go (Exporter) | Pure Rust (`srx-verify`) |
| Primary role | BIND9 DNS metrics | Consul metrics | GCP Monitoring metrics | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams maintain BIND statistics-channel ACLs and consider pinned `master` rebuilds between infrequent tags.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Monitors authoritative and recursive BIND9 resolver error rates, RPZ rewrites, and uptime (`v0.8.0`).
* **SRE / operator:** Tracks `REFUSED` query spikes and DNS latency alerts inside Prometheus on `:9119`.
* **Developer:** Diagnoses internal DNS resolution regressions via shared dashboards without reading BIND XML dumps.
* **Switching costs and lock-in:** Low — standard Prometheus metrics keep migration friction low; main churn triggers are the ~25-month tag gap or migrating DNS servers off BIND9.

---

## STRIDE Threat Model

| Category | Risk in bind_exporter (`v0.8.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Spoofed BIND stats channel endpoint | Bind `statistics-channels` strictly to `127.0.0.1` |
| **Tampering** | Altered untagged container image | Pin immutable digests inside `srx-verify` |
| **Repudiation** | Unrecorded version across ~25-month gap | Record exact commit/digest in `srx-verify` |
| **Information Disclosure** | Exposed `pprof` or BIND zone stats | Restrict `:9119` behind TLS & internal ACLs |
| **Denial of Service** | Heavy zone/task stats slow BIND | Keep default `--bind.stats-groups=server,view` |
| **Elevation of Privilege** | Broad host access for PID file | Mount PID read-only & run non-root |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stale `v0.8.0` CVEs | Medium | High | Exporter runtime exposure | Container/SBOM scan | Build pinned `master` (`go 1.26.0`) |
| XML v2 incompatible | Low | Low | Failed BIND stats parse | `bind_up == 0` alert | Switch BIND/exporter to JSON v1 or XML v3 |
| Exposed DNS stats | Medium | Low | Internal zone name leak | Network policy audit | Bind loopback only |
| Exposed `pprof` handler | Low | Low | Runtime profile leak | Policy audit | Isolate `:9119` internally |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Network SREs and platform engineers running BIND9 authoritative or recursive DNS servers. |
| **Positioning & Messaging** | Official `prometheus-community` exporter for BIND9 XML/JSON statistics channels. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus-community/bind_exporter` (`356` stars) and containers. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-maintained under `prometheus-community`. |
| **Sales Motion & Adoption Loop** | Adopted directly from BIND9 and ISP/enterprise DNS monitoring guides. |
| **Ecosystem, Partnerships & Moats** | Official `prometheus-community` stewardship, JSON v1 + XML v3 support, `rpz_rewrites`. |
| **Retention, Expansion & Risks** | ~25-month release tag gap and gradual shift to CoreDNS/Unbound in Kubernetes. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave DNS exporters external.
* **Verified telemetry `Interop`:** Record pinned digests and the ~25-month tag gap inside `srx-verify` (`ADR-0008`).
* **Loopback stats baseline:** Require loopback-only BIND stats channels in reviewed configs.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes BIND Exporter Effective Today

* Offers the official **`Apache-2.0`** BIND9 exporter (`v0.8.0`, `356` stars, `112` forks, `9` open issues) with root `SECURITY.md`, JSON v1 / XML v3 parsing, `rpz_rewrites`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go DNS exporters strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.8.0` / `go 1.26.0` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `consul-exporter` and `coredns`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Leaving tagged releases dormant for ~25 months while `master` updates Go toolchains.
* Importing `net/http/pprof` onto the default metrics listener without access isolation.
* Embedding Go DNS exporters inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus-community/bind_exporter Repository (Apache-2.0)](https://github.com/prometheus-community/bind_exporter)
* [bind_exporter `v0.8.0` Release Notes](https://github.com/prometheus-community/bind_exporter/releases/tag/v0.8.0)
* [bind_exporter `SECURITY.md`](https://github.com/prometheus-community/bind_exporter/blob/master/SECURITY.md)

---

## Cross-References

* [Consul Exporter Dossier](../consul-exporter/README.md)
* [CoreDNS Dossier](../coredns/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
