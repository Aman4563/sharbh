# PushProx

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-community/PushProx](https://github.com/prometheus-community/PushProx) *(legacy alias `RobustPerception/PushProx` redirects here)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `kingpin/v2`, `backoff/v4`, `client_golang v1.25.0`) proxy and client pair enabling Prometheus scrapes across NAT and firewalls (`cmd/proxy/main.go`, `cmd/client/main.go`, `util/`, `docs/`, `end-to-end/`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md`, `Dockerfile`, `MAINTAINERS.md`, `Makefile`, `Makefile.common`, `README.md`, `SECURITY.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **PushProx** (`prometheus-community/PushProx`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-community/PushProx` | SPDX `Apache-2.0` | release `v0.2.0` | stars `811` | pushed `2026-12-17` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Two Go binaries: `proxy` (`cmd/proxy/main.go`) and `client` (`cmd/client/main.go`). |
| **TUI** | None | Headless Prometheus scrape traversal proxy only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability proxy; no bundled IDE extension. |
| **Web** | None | Exposes HTTP `/clients` JSON discovery endpoint and Prometheus proxy metrics on `:8080`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `811` stars, `157` forks, and `35` open issues on `prometheus-community/PushProx` (`master` branch, HEAD `97a2325c2` committed `2026-12-17`).
* **Verified releases:** Latest **`v0.2.0`** (`2024-03-30`), after `v0.1.0` (`2020-05-26`) — roughly a **33-month tag gap** compared with `2026-12-17` pushes.
* **Proxy CLI flags (`cmd/proxy/main.go`):** `--web.listen-address` (`:8080`), `--scrape.max-timeout` (`5m`), `--scrape.default-timeout` (`15s`), plus `promslog` flags.
* **Legacy alias:** `RobustPerception/PushProx` redirects to `prometheus-community/PushProx` (verified `2026-12-29`).
* **Security reporting note:** Ships root **`SECURITY.md`** and `MAINTAINERS.md`; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Two-binary NAT traversal (`cmd/proxy`, `cmd/client`):** Remote clients behind NAT or strict firewalls establish outbound polling connections to the central proxy so Prometheus scrapes through the proxy instead of opening inbound ports.
* **Timeout clamping (`--scrape.max-timeout`, `--scrape.default-timeout`):** Bounds scrape waits (`5m` max, `15s` default) to prevent hung clients from exhausting proxy queues.
* **Client discovery (`/clients`):** Returns registered targets with `application/json` `Content-Type` (fixed in `v0.2.0` PR `#121`).
* **Backoff & error traceability (`backoff/v4`, `scrape_id`):** Supports retry delay flags (`v0.2.0` PR `#83`) and logs `scrape_id` on scrape errors (`#120`).
* **Proxy self-metrics:** Tracks request volume via `pushprox_http_requests_total` under namespace `pushprox_proxy`.
* **External auth requirement:** Terminates plain HTTP proxy traffic on `:8080`; operators must place TLS/mTLS and authentication in front of exposed proxy endpoints.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust (using `iroh` / `QUIC` for first-party traversal) and classifies **`Apache-2.0`** `PushProx` strictly as an optional external Prometheus NAT-proxy **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Prom["Prometheus Server"] --> Proxy["PushProx proxy (:8080, v0.2.0)"]
    Edge["PushProx client (behind NAT)"] -->|"Outbound poll"| Proxy
    Edge --> Target["Local Metrics Target"]
    Proxy --> Clients["/clients JSON discovery"]
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> Proxy
```

---

## Release Notes and Feature Evolution

* **`v0.2.0` (`2024-03-30`, pushed `2026-12-17`, `811` stars, `Apache-2.0`):** Added retry delay flags (`#83`), logged `scrape_id` in error messages (`#120`), and set `application/json` `Content-Type` on `/clients` (`#121`).
* **`v0.1.0` (`2020-05-26`):** Initial release.
* **~33-month tag gap:** `master` carries `go 1.26.0` updates through `2026-12-17` with no tagged release since `2024-03-30`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags on `cmd/proxy/main.go` and `cmd/client/main.go`, plus `docs/` and `end-to-end/` examples.
* **Key proxy flags:** `--web.listen-address` (`:8080`), `--scrape.max-timeout` (`5m`), `--scrape.default-timeout` (`15s`).
* **Security scope:** Terminate mTLS and authentication in front of `:8080` (do not expose unauthenticated PushProx proxies to the public internet), watch the ~33-month gap since `v0.2.0`, pin digests, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless Go proxy/client pair.

---

## Developer Workflow Analysis

1. **Deploy proxy behind mTLS:** Run `proxy` behind a TLS/mTLS reverse proxy enforcing client certificate auth.
2. **Connect edge clients:** Run `client` beside firewalled metrics targets polling outbound to the proxy.
3. **Point Prometheus:** Use `/clients` discovery and proxy HTTP routing to collect metrics.
4. **Archive receipts:** Store pinned image digests and the ~33-month tag gap note inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `811` stars, `157` forks, and `35` open issues on `prometheus-community/PushProx` (`Apache-2.0`).
* **Proxy scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (Go proxy and client binaries).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `prometheus-community/PushProx`.
* **Security governance:** Ships root `SECURITY.md` and `MAINTAINERS.md`.
* **~33-month tag gap:** Latest release tag dates to `2024-03-30` (`v0.2.0`), even though `master` updates continued through `2026-12-17` (`go 1.26.0`).
* **Authentication delegation:** Proxy relies on external TLS/mTLS/auth layers to prevent rogue client registration or unauthorized scrapes.

---

## Architectural Trade-offs and Limitations

* **PushProx vs. Prometheus `remote_write` / OTLP push:** Preserves pull-based Prometheus semantics across NAT without rewriting targets, at the cost of running an unauthenticated HTTP proxy wrapper needing external mTLS.
* **Polling queue vs. direct QUIC mesh (`iroh`):** Simpler HTTP polling, with higher tail latency and no built-in end-to-end encrypted P2P transport like Sharbh's `Foundation` transport stack.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, root `SECURITY.md`, zero advisories. | ~33-month gap since `v0.2.0` tag (`2024-03-30`). |
| Minimal two-binary NAT traversal design. | No built-in mTLS/auth; external proxy needed. |

| Opportunities | Threats |
| :--- | :--- |
| Bridges legacy pull-only targets across firewalls. | Exposed proxy allows spoofed client registration. |
| Active `go 1.26.0` updates on `master`. | Long-polling queues stall under flaky WAN links. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `PushProx` strictly as an optional external Prometheus NAT-proxy **`Interop`** target behind mTLS (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | PushProx (`v0.2.0`) | kube-rbac-proxy (`v0.23.1`) | pushgateway | Sharbh Core (`srx-net`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform (`iroh` `Foundation`) |
| Implementation lang | Go (Proxy + Client) | Go (RBAC Proxy) | Go (Server) | Pure Rust |
| Primary role | NAT scrape traversal | K8s RBAC HTTP proxy | Batch job push buffer | Encrypted P2P transport |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams maintain external mTLS termination and track untagged `master` builds between infrequent releases.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Edge / IoT observability engineer:** Scrapes Prometheus targets behind NAT without opening inbound firewall ports (`v0.2.0`).
* **Network SRE:** Keeps central Prometheus pull semantics while isolating remote site networks.
* **Switching costs and lock-in:** Low — standard Prometheus scraping behind an interchangeable proxy layer; easy to replace with `remote_write` or OTLP collectors.

---

## STRIDE Threat Model

| Category | Risk in PushProx (`v0.2.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue client registers on `/clients` | Enforce mTLS client certificates in front of proxy |
| **Tampering** | Plaintext HTTP scrape payload interception | Terminate TLS strictly on all external hops |
| **Repudiation** | Unrecorded untagged build across ~33-month gap | Pin digests inside `srx-verify` |
| **Information Disclosure** | Unauthorized query of `/clients` topology | Restrict `/clients` behind auth proxy & ACLs |
| **Denial of Service** | Hung scrape exhausts proxy goroutines | Clamp `--scrape.max-timeout` & rate-limit ingress |
| **Elevation of Privilege** | Client scrapes unintended local host port | Allowlist local target addresses tightly |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unauthenticated public proxy | High | Medium | Spoofed scrapes & data leak | Network/TLS policy check | Place mTLS reverse proxy in front |
| Stale `v0.2.0` binary CVEs | Medium | High | Proxy exposure | SBOM/image scan | Rebuild pinned commit on `go 1.26` |
| Hung client timeouts | Medium | Medium | Dropped scrape series | `pushprox_http_requests_total` | Tune `--scrape.max-timeout` & backoff |
| WAN reconnect storm | Low | Medium | Proxy CPU spikes | Error logs (`scrape_id`) | Increase retry delay flags |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SREs and edge operators scraping pull-only Prometheus targets behind NAT/firewalls. |
| **Positioning & Messaging** | Lightweight Prometheus community proxy preserving pull semantics across NAT. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus-community/PushProx` (`811` stars) and containers. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-maintained under `prometheus-community`. |
| **Sales Motion & Adoption Loop** | Adopted when inbound firewall rules block standard Prometheus scraping. |
| **Ecosystem, Partnerships & Moats** | Official `prometheus-community` home and minimal two-binary design. |
| **Retention, Expansion & Risks** | Infrequent release tags (~33 months) and growing shift to OTLP/Alloy push agents. |

### Sharbh Counter-GTM Playbook

* **Built-in encrypted transport:** Sharbh uses pure-Rust `iroh` (`QUIC`) rather than unauthenticated HTTP polling proxies.
* **Verified telemetry `Interop`:** Record `v0.2.0` digests and mTLS requirements inside `srx-verify` (`ADR-0008`).
* **Fail-closed ingress:** Reject public exposure of unauthenticated proxy ports.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes PushProx Effective Today

* Provides a minimal **`Apache-2.0`** two-binary NAT traversal proxy (`v0.2.0`, `811` stars, `157` forks) with root `SECURITY.md`, timeout clamping, retry backoff, `scrape_id` logs, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Prometheus NAT proxies strictly out-of-process (`ADR-0008`).
* **Encrypted core transport:** Sharbh's `Foundation` transport uses `iroh` / `QUIC` / `rustls` with zero external proxy wrappers.
* **Peer alignment:** Sits beside `kube-rbac-proxy`, `pushgateway`, and `alloy`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing unauthenticated HTTP proxy endpoints without built-in mTLS or auth.
* Shipping production binaries across multi-year (~33-month) release tag gaps without digest tracking.
* Embedding Go polling proxies inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus-community/PushProx Repository (Apache-2.0)](https://github.com/prometheus-community/PushProx)
* [PushProx `v0.2.0` Release Notes](https://github.com/prometheus-community/PushProx/releases/tag/v0.2.0)
* [PushProx `SECURITY.md`](https://github.com/prometheus-community/PushProx/blob/master/SECURITY.md)

---

## Cross-References

* [kube-rbac-proxy Dossier](../kube-rbac-proxy/README.md)
* [Pushgateway Dossier](../pushgateway/README.md)
* [Grafana Alloy Dossier](../alloy/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
