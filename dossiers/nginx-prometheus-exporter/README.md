# NGINX Prometheus Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [nginx/nginx-prometheus-exporter](https://github.com/nginx/nginx-prometheus-exporter) *(legacy alias `nginxinc/nginx-prometheus-exporter` redirects here)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.27.5`, `nginx-plus-go-client/v3 v3.0.2`, `go-proxyproto v0.16.0`, `client_golang v1.25.0`) official exporter for NGINX and NGINX Plus (`exporter.go`, `exporter_test.go`, `build/`, `client/`, `collector/`, `examples/`, `grafana/`, `scripts/`, `CHANGELOG.md`, `CODEOWNERS`, `CONTRIBUTING.md`, `ISSUE_LIFECYCLE.md`, `Makefile`, `SECURITY.md`, `release-process.md`, `renovate.json`, `.goreleaser.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **NGINX Prometheus Exporter** (`nginx/nginx-prometheus-exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nginx/nginx-prometheus-exporter` | SPDX `Apache-2.0` | release `v1.5.5` | stars `2026` | pushed `2026-12-21` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Exporter daemon binary (`exporter.go`) scraping NGINX `stub_status` or NGINX Plus API on `:9113`. |
| **TUI** | None | Headless Prometheus exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | None | Exposes HTTP `/metrics` plus bundled dashboards under `grafana/` and examples under `examples/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2026` stars, `370` forks, and `5` open issues on `nginx/nginx-prometheus-exporter` (`main` branch, HEAD `ff9c26342` committed `2026-12-21`).
* **Verified releases:** Latest **`v1.5.5`** (`2026-12-21`), after `v1.5.4` (`2026-12-04`), `v1.5.3` (`2026-08-14`), and retracted `v1.5.2` (`2026-08-14`).
* **CLI flags (`kingpin`, `exporter.go`, default `:9113`):** `--web.telemetry-path` (`/metrics`, env `TELEMETRY_PATH`), `--nginx.plus` (`false`, `NGINX_PLUS`), `--nginx.scrape-uri` (`http://127.0.0.1:8080/stub_status`, `SCRAPE_URI`, repeatable), `--nginx.ssl-verify` (`false` default, `SSL_VERIFY`), `--nginx.ssl-ca-cert` (`SSL_CA_CERT`), `--nginx.ssl-client-cert` (`SSL_CLIENT_CERT`), `--nginx.ssl-client-key` (`SSL_CLIENT_KEY`), `--nginx.proxy-protocol` (`false`, `PROXY_PROTOCOL`).
* **Legacy alias:** `nginxinc/nginx-prometheus-exporter` redirects to `nginx/nginx-prometheus-exporter` (verified `2026-12-29`).
* **Security reporting note:** Ships root **`SECURITY.md`**, `CODEOWNERS`, `ISSUE_LIFECYCLE.md`, and goreleaser bundle signing (`v1.5.3+`); `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Dual-mode scraper (`client/`, `collector/`):** Collects NGINX OSS `stub_status` metrics by default or NGINX Plus API metrics when `--nginx.plus` is enabled.
* **Multi-URI & Unix socket scraping (`--nginx.scrape-uri`):** Supports repeatable HTTP/HTTPS URIs and Unix domain socket paths with optional PROXY protocol (`--nginx.proxy-protocol`).
* **mTLS client options:** Accepts `--nginx.ssl-ca-cert`, `--nginx.ssl-client-cert`, and `--nginx.ssl-client-key` for mutually authenticated scrapes against upstream NGINX status listeners.
* **Signed release artifacts (`v1.5.3+`):** Configures `goreleaser` bundle signing and automated dependency hygiene via `renovate.json`.
* **Exporter toolkit listener (`:9113`):** Uses `prometheus/exporter-toolkit/web` for listener TLS and BasicAuth configuration.
* **Go currency (`go 1.27.5`) & low backlog (`5` open issues):** Tight upstream governance with `2026` releases through `2026-12-21`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `NGINX Prometheus Exporter` strictly as an optional external web-proxy metrics **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    NGINX["NGINX stub_status / NGINX Plus API"] --> Exp["nginx-prometheus-exporter (v1.5.5)"]
    Exp -->|"HTTP / HTTPS / Unix socket"| Metrics["Prometheus /metrics (:9113)"]
    Exp --> Grafana["Bundled Grafana Dashboards (grafana/)"]
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> Exp
```

---

## Release Notes and Feature Evolution

* **`v1.5.5` (`2026-12-21`, pushed `2026-12-21`, `2026` stars, `Apache-2.0`):** Dependency updates including `golangci/golangci-lint-action` v10.
* **`v1.5.4` (`2026-12-04`):** Fixed release image tags and snapshot version handling in release images.
* **`v1.5.3` (`2026-08-14`):** Added `goreleaser` bundle signing after `v1.5.2` (`2026-08-14`) was retracted due to a partial pipeline failure.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags or matching environment variables (`TELEMETRY_PATH`, `NGINX_PLUS`, `SCRAPE_URI`, `SSL_VERIFY`, `SSL_CA_CERT`, `SSL_CLIENT_CERT`, `SSL_CLIENT_KEY`, `PROXY_PROTOCOL`), plus `examples/` and `grafana/`.
* **Security scope:** Set `--nginx.ssl-verify=true` (`SSL_VERIFY=true`) whenever scraping HTTPS endpoints instead of keeping the `false` default, restrict `stub_status` to loopback or Unix sockets, verify `v1.5.5` bundle signatures, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless Prometheus exporter.

---

## Developer Workflow Analysis

1. **Expose `stub_status` or Plus API:** Bind status endpoints to localhost or a Unix socket with access restrictions.
2. **Start exporter (`v1.5.5`):** Pass `--nginx.scrape-uri` and explicitly enable `--nginx.ssl-verify=true` for HTTPS targets.
3. **Import dashboard:** Load templates from `grafana/` into Prometheus/Grafana monitoring stacks.
4. **Archive receipts:** Verify bundle signatures and pin `v1.5.5` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2026` stars, `370` forks, and `5` open issues on `nginx/nginx-prometheus-exporter` (`Apache-2.0`).
* **Scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (sidecar Go exporter daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `nginx/nginx-prometheus-exporter`.
* **Security governance:** Ships root `SECURITY.md`, `CODEOWNERS`, `ISSUE_LIFECYCLE.md`, and `goreleaser` bundle signing (`v1.5.3+`).
* **Insecure TLS verification default:** `--nginx.ssl-verify` defaults to `false`, so HTTPS scrapes skip certificate validation unless operators opt in explicitly.
* **Retracted release lesson:** `v1.5.2` (`2026-08-14`) was retracted after partial artifact publication, reinforcing digest pinning and signature verification.

---

## Architectural Trade-offs and Limitations

* **Out-of-process exporter vs. native metrics:** Works cleanly with both OSS NGINX `stub_status` and NGINX Plus without modifying core proxy binaries, at the cost of a sidecar process.
* **OSS `stub_status` richness vs. Plus API:** OSS exposes basic connection counters only; rich upstream/zone metrics require NGINX Plus.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, root `SECURITY.md`, `5` open issues. | `--nginx.ssl-verify=false` default. |
| Go `1.27.5`, bundle signing (`v1.5.3+`), zero advisories. | Limited OSS `stub_status` metric depth. |

| Opportunities | Threats |
| :--- | :--- |
| Unix socket & repeatable multi-URI scraping. | MitM risk if HTTPS scrapes omit `SSL_VERIFY=true`. |
| Bundled `grafana/` dashboards & active Renovate. | Partial pipeline failures (e.g., retracted `v1.5.2`). |

* **Strategic takeaway:** Keep **`Apache-2.0`** `NGINX Prometheus Exporter` strictly as an optional external proxy-metrics **`Interop`** target with `--nginx.ssl-verify=true` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | nginx-exporter (`v1.5.5`) | haproxy (native) | envoy (native) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | GPL-2.0 (external) | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Sidecar Exporter) | C (Built-in) | C++ (Built-in) | Pure Rust (`srx-verify`) |
| Primary role | NGINX / Plus metrics | HAProxy proxy metrics | Envoy proxy metrics | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams run an extra sidecar container alongside NGINX OSS or license NGINX Plus for expanded API metrics.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / web SRE:** Exports NGINX request and connection metrics into Prometheus without changing existing NGINX configs (`v1.5.5`).
* **Kubernetes ingress operator:** Runs the exporter as a sidecar alongside NGINX deployments using Unix domain sockets.
* **Switching costs and lock-in:** Low — standard Prometheus exposition format decouples metrics scraping from downstream dashboards.

---

## STRIDE Threat Model

| Category | Risk in nginx-prometheus-exporter (`v1.5.5`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged HTTPS status endpoint | Set `--nginx.ssl-verify=true` & `--nginx.ssl-ca-cert` |
| **Tampering** | Retracted or tampered release artifact | Verify `goreleaser` bundle signatures & pin `v1.5.5` |
| **Repudiation** | Unrecorded sidecar version | Archive `v1.5.5` digests inside `srx-verify` |
| **Information Disclosure** | Publicly reachable `stub_status` or `/metrics` | Bind Unix socket / loopback & enable web TLS |
| **Denial of Service** | High scrape frequency overloading status endpoint | Tune scrape interval & timeout flags |
| **Elevation of Privilege** | Sidecar running with excess pod privileges | Run non-root read-only container filesystem |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `SSL_VERIFY=false` on HTTPS | Medium | High | Unverified upstream TLS | Config policy check | Enable `--nginx.ssl-verify=true` |
| Retracted release tag | Low | Low | Missing multi-arch image | CI pull failure | Move to `v1.5.5+` verified tag |
| Unreachable `stub_status` | Medium | Medium | `nginx_up == 0` alert | Prometheus scrape error | Fix socket path or ACL |
| Plus API mismatch | Low | Low | Missing upstream metrics | Exporter log error | Match `--nginx.plus` mode |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SREs and platform engineers operating NGINX OSS and NGINX Plus fleets. |
| **Positioning & Messaging** | Official vendor-maintained Prometheus exporter for NGINX and NGINX Plus. |
| **Distribution & Acquisition Channels** | Distributed via `nginx/nginx-prometheus-exporter` (`2026` stars), containers, and Helm/examples. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); supports commercial NGINX Plus API upsell. |
| **Sales Motion & Adoption Loop** | Adopted directly alongside NGINX Ingress and edge proxy deployments. |
| **Ecosystem, Partnerships & Moats** | Official `nginx` org stewardship, Go `1.27.5`, signed bundles, `5` open issues. |
| **Retention, Expansion & Risks** | Limited OSS `stub_status` metrics compared with NGINX Plus or native Envoy stats. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave proxy exporters external.
* **Verified telemetry `Interop`:** Record `v1.5.5` digests and bundle signatures inside `srx-verify` (`ADR-0008`).
* **Fail-closed TLS policy:** Flag `--nginx.ssl-verify=false` defaults inside HTTPS scrape configs.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes NGINX Prometheus Exporter Effective Today

* Delivers the official **`Apache-2.0`** exporter (`v1.5.5`, `2026` stars, `370` forks, `5` open issues) with root `SECURITY.md`, Go `1.27.5`, `goreleaser` bundle signing, mTLS client flags, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps NGINX sidecar exporters strictly out-of-process (`ADR-0008`).
* **Signature & TLS policy gates:** Verifies `v1.5.5` signatures and enforces `--nginx.ssl-verify=true` on HTTPS URIs.
* **Peer alignment:** Sits beside `nginx`, `haproxy`, and `kube-rbac-proxy`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Defaulting TLS certificate verification to `false` (`--nginx.ssl-verify=false`).
* Skipping signature verification on retracted or partial release artifacts.
* Embedding Go sidecar exporters inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [nginx/nginx-prometheus-exporter Repository (Apache-2.0)](https://github.com/nginx/nginx-prometheus-exporter)
* [nginx-prometheus-exporter `v1.5.5` Release Notes](https://github.com/nginx/nginx-prometheus-exporter/releases/tag/v1.5.5)
* [nginx-prometheus-exporter `v1.5.3` Release Notes](https://github.com/nginx/nginx-prometheus-exporter/releases/tag/v1.5.3)
* [nginx-prometheus-exporter `SECURITY.md`](https://github.com/nginx/nginx-prometheus-exporter/blob/main/SECURITY.md)

---

## Cross-References

* [NGINX Dossier](../nginx/README.md)
* [HAProxy Dossier](../haproxy/README.md)
* [kube-rbac-proxy Dossier](../kube-rbac-proxy/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
