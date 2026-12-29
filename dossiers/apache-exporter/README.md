# Apache Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [Lusitaniae/apache_exporter](https://github.com/Lusitaniae/apache_exporter)
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `toolchain go1.26.10`, `client_golang v1.25.0`, `exporter-toolkit v0.20.0`, `kingpin/v2`) Prometheus exporter for Apache HTTP Server `mod_status` (`apache_exporter.go`, `apache_exporter_test.go`, `collector/`, `compose.yml`, `test/`, `CHANGELOG.md`, `Dockerfile`, `LICENSE`, `Makefile`, `Makefile.common`, `README.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Exporter** (`Lusitaniae/apache_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Lusitaniae/apache_exporter` | SPDX `MIT` | release `v1.1.3` | stars `358` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Exporter daemon binary (`apache_exporter.go`) listening on `:9117` via `exporter-toolkit/web`. |
| **TUI** | None | Headless Prometheus Apache exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | None | Exposes HTTP `/metrics` on `:9117`; docs reside in `README.md`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `358` stars, `155` forks, and `4` open issues on `Lusitaniae/apache_exporter` (`master` branch, HEAD `ec3720f9f` committed `2026-11-05`, pushed `2026-12-28`).
* **Verified releases:** Latest **`v1.1.3`** (`2026-11-05`), after security release **`v1.1.2`** (`2026-11-05`), **`v1.1.1`** (`2026-06-22`), and `v1.1.0` (`2026-06-15`).
* **CLI flags (`kingpin`, `apache_exporter.go`, default `:9117`):** `--telemetry.endpoint` (`/metrics`, env `METRICS_ENDPOINT`), `--scrape_uri` (`http://localhost/server-status?auto`, `SCRAPE_URI`), `--host_override` (`HOST_OVERRIDE`), `--insecure` (`INSECURE`), `--custom_headers`.
* **Security reporting note:** No root `SECURITY.md` or `SECURITY_CONTACTS` observed; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200), though `v1.1.1` and `v1.1.2` document proactive Go stdlib and `golang.org/x/*` security rebuilds.

---

## Core Concepts and Technical Mechanisms

* **`mod_status` scraper (`collector/`):** Queries Apache HTTP Server's `/server-status?auto` endpoint and translates scoreboard, worker, CPU, and traffic counters into Prometheus metrics.
* **Custom request controls (`--host_override`, `--custom_headers`):** Allows scraping virtual hosts or authenticated internal status endpoints cleanly.
* **Exporter toolkit listener (`:9117`):** Supports listener TLS and BasicAuth via `prometheus/exporter-toolkit/web`.
* **Proactive Go security releases (`v1.1.1`, `v1.1.2`):** Rebuilt with Go `1.26.10`, `golang.org/x/net v0.62.0`, `golang.org/x/crypto v0.58.0`, and `golang.org/x/text v0.43.0` to resolve stdlib/dependency advisories.
* **Graceful shutdown (`syscall` handling):** Listens for termination signals inside `apache_exporter.go`.
* **Tight backlog (`4` open issues):** Actively pushed through `2026-12-28`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`MIT`** `Apache Exporter` strictly as an optional external web-server metrics **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Apache["Apache HTTPD (/server-status?auto)"] --> AE["apache_exporter (:9117, v1.1.3)"]
    AE -->|"host_override / custom_headers"| Metrics["Prometheus /metrics"]
    Prom["Prometheus Server"] --> AE
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> AE
```

---

## Release Notes and Feature Evolution

* **`v1.1.3` (`2026-11-05`, pushed `2026-12-28`, `358` stars, `MIT`):** Updated GitHub Actions (`actions/checkout` v7.0.1, `actions/setup-go` v7.0.0).
* **`v1.1.2` (`2026-11-05`):** **Security release** rebuilding with Go `1.26.10` and updating `golang.org/x/net` (`v0.62.0`), `golang.org/x/crypto` (`v0.58.0`), and `golang.org/x/text` (`v0.43.0`).
* **`v1.1.1` (`2026-06-22`):** Bumped Go toolchain to `1.25.11` to resolve stdlib CVEs (`#294`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags or matching environment variables (`METRICS_ENDPOINT`, `SCRAPE_URI`, `HOST_OVERRIDE`, `INSECURE`), plus `compose.yml`.
* **Key flags:** `--telemetry.endpoint` (`/metrics`), `--scrape_uri`, `--host_override`, `--insecure`, `--custom_headers`, plus `exporter-toolkit/web` flags (`:9117`).
* **Security scope:** Restrict Apache `/server-status` to loopback, avoid `--insecure` (`INSECURE=true`) on HTTPS targets, run `v1.1.3+` for Go `1.26.10` / `x/net` CVE fixes, pin digests, and note **no root `SECURITY.md` or `SECURITY_CONTACTS` observed**.
* **Keybindings:** None; headless Go exporter.

---

## Developer Workflow Analysis

1. **Restrict `mod_status`:** Bind `/server-status?auto` strictly to `127.0.0.1` inside Apache HTTPD.
2. **Deploy `v1.1.3+`:** Set `--scrape_uri` with proper TLS verification (omit `--insecure`).
3. **Protect `/metrics`:** Configure `exporter-toolkit/web` TLS/BasicAuth or internal network policies on `:9117`.
4. **Archive receipts:** Store `v1.1.3` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `358` stars, `155` forks, and `4` open issues on `Lusitaniae/apache_exporter` (`MIT`).
* **Scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (Go exporter daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories under the repository's GitHub Security Advisories tab.
* **Proactive `2026` security rebuilds:** `v1.1.2` (`2026-11-05`) and `v1.1.1` (`2026-06-22`) directly remediated Go stdlib and `golang.org/x/*` advisories.
* **Security contact layout:** No root `SECURITY.md` or `SECURITY_CONTACTS` observed in the repository root.
* **Status endpoint & `--insecure` flag:** Exposing Apache `/server-status` publicly leaks active request metadata, and setting `--insecure` disables upstream TLS checks.

---

## Architectural Trade-offs and Limitations

* **Apache `mod_status` sidecar vs. native metrics:** Requires zero Apache C-module forks, at the cost of a small Go sidecar and basic `mod_status` metric depth.
* **Single-maintainer risk:** Lives under an individual GitHub namespace (`Lusitaniae`) rather than a CNCF/Prometheus org, though maintenance stayed active through `2026-12-28`.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, `4` open issues, Go `1.26.10`, `v1.1.3`. | No root `SECURITY.md` or `SECURITY_CONTACTS`. |
| Fast `2026` security rebuilds (`v1.1.1`, `v1.1.2`). | Individual namespace (`Lusitaniae`). |

| Opportunities | Threats |
| :--- | :--- |
| `--custom_headers` & `--host_override` flexibility. | Pre-`v1.1.2` images carry Go/`x/net` CVEs. |
| Pushed `2026-12-28`; low resource footprint. | Public `/server-status` leaks traffic details. |

* **Strategic takeaway:** Keep **`MIT`** `Apache Exporter` strictly as an optional external web-server metrics **`Interop`** target pinned at `v1.1.3+` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | apache_exporter (`v1.1.3`) | nginx-exporter (`v1.5.5`) | haproxy (native) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** | GPL-2.0 (external) | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Exporter) | Go (Exporter) | C (Built-in) | Pure Rust (`srx-verify`) |
| Primary role | Apache `mod_status` metrics | NGINX/Plus metrics | HAProxy metrics | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** OSS license; teams manage an extra sidecar container and track `v1.1.x` security rebuilds.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Monitors Apache HTTPD worker pools, scoreboard states, and throughput inside Prometheus (`v1.1.3`).
* **SRE / operator:** Tracks Apache saturation alerts cleanly using loopback `mod_status` scrapes on `:9117`.
* **Developer:** Diagnoses web-tier request queueing in Grafana without inspecting raw Apache logs manually.
* **Switching costs and lock-in:** Low — standard Prometheus metrics keep migration friction low; main churn triggers are migrating off Apache HTTPD or moving to OpenTelemetry collectors.

---

## STRIDE Threat Model

| Category | Risk in apache_exporter (`v1.1.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged HTTPS status endpoint with `--insecure` | Keep `--insecure=false` & validate upstream certs |
| **Tampering** | Compromised container or `--custom_headers` injection | Pin `v1.1.3` digests & lock runtime env vars |
| **Repudiation** | Unrecorded exporter version after security bumps | Store `v1.1.3` digests inside `srx-verify` |
| **Information Disclosure** | Public `/server-status` leaks URLs and client IPs | Bind `mod_status` strictly to `127.0.0.1` |
| **Denial of Service** | High scrape frequency burdens worker scoreboard | Set reasonable Prometheus scrape intervals |
| **Elevation of Privilege** | Exporter container running privileged | Run non-root read-only container |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched pre-`v1.1.2` image | High | Medium | Go stdlib / `x/net` CVEs | SBOM scan | Upgrade to `v1.1.3+` |
| `--insecure` left enabled | Low | Medium | Unverified HTTPS scrape | Config audit | Remove `--insecure` / `INSECURE` |
| `mod_status` unreachable | Medium | Medium | `apache_up == 0` alert | Exporter logs | Verify loopback ACL & URI |
| Missing `SECURITY.md` | Low | Low | Slower vuln reporting | Policy audit | Monitor GitHub releases |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SREs and web platform teams running Apache HTTP Server fleets monitored by Prometheus. |
| **Positioning & Messaging** | Minimalist Go exporter translating Apache `mod_status` into Prometheus metrics. |
| **Distribution & Acquisition Channels** | Distributed via `Lusitaniae/apache_exporter` (`358` stars), Quay/Docker, and `compose.yml`. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); independent community repository. |
| **Sales Motion & Adoption Loop** | Installed directly from Apache/Prometheus monitoring guides. |
| **Ecosystem, Partnerships & Moats** | Low backlog (`4` issues), timely Go security rebuilds, simple CLI/env flags. |
| **Retention, Expansion & Risks** | Individual maintainer bus factor and gradual shift toward NGINX/Envoy/OTel. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave web exporters external.
* **Verified telemetry `Interop`:** Record `v1.1.3` digests and Go `1.26.10` rebuild verification inside `srx-verify` (`ADR-0008`).
* **Strict TLS hygiene:** Flag `--insecure` usage across HTTPS scrape manifests.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Exporter Effective Today

* Provides a clean, responsive **`MIT`** Apache `mod_status` exporter (`v1.1.3`, `358` stars, `155` forks, `4` open issues) with proactive `2026` Go/`x/net`/`x/crypto` security rebuilds.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go web-server exporters strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v1.1.3` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `nginx-prometheus-exporter` and `haproxy`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Disabling TLS certificate validation (`--insecure`) against upstream status pages.
* Shipping web exporters without a root `SECURITY.md` or `SECURITY_CONTACTS` file.
* Embedding Go HTTP-scraping sidecars inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [Lusitaniae/apache_exporter Repository (MIT)](https://github.com/Lusitaniae/apache_exporter)
* [apache_exporter `v1.1.3` Release Notes](https://github.com/Lusitaniae/apache_exporter/releases/tag/v1.1.3)
* [apache_exporter `v1.1.2` Security Release Notes](https://github.com/Lusitaniae/apache_exporter/releases/tag/v1.1.2)

---

## Cross-References

* [NGINX Prometheus Exporter Dossier](../nginx-prometheus-exporter/README.md)
* [HAProxy Dossier](../haproxy/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
