# Prometheus Blackbox Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus/blackbox_exporter](https://github.com/prometheus/blackbox_exporter) *(`prometheus.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** synthetic endpoint prober exporter for Prometheus (`main.go`, `main_test.go`, `prober/`, `config/`, `e2e/`, `blackbox.yml`, `example.yml`, `CONFIGURATION.md`, `Dockerfile`, `Dockerfile.distroless`, `VERSION`, `go.mod`, `go.sum`, `Makefile`, `Makefile.common`, `AGENTS.md`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `LICENSE`, `MAINTAINERS.md`, `NOTICE`, `README.md`, `RELEASE.md`, `SECURITY.md`, `.dockerignore`, `.golangci.yml`, `.promu.yml`, `.yamllint`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Prometheus Blackbox Exporter** (`prometheus/blackbox_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus/blackbox_exporter` | SPDX `Apache-2.0` | release `v0.30.0` | stars `6,016` | pushed `2026-12-22` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as Go HTTP exporter binary (`main.go`) configured with `blackbox.yml` and deployed alongside Prometheus scrapers. |
| **TUI** | None | Headless synthetic probing exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster observability exporter; no bundled IDE extension. |
| **Web** | None | Exposes HTTP probe/metrics endpoints; docs live on `prometheus.io` and `CONFIGURATION.md`. |
| **Mobile** | None | Synthetic network prober only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `6,016` stars, `1,263` forks, and `58` open issues on `prometheus/blackbox_exporter` (`master` branch).
* **Verified releases:** `v0.30.0` (`2026-12-05`), `v0.29.1` (`2026-10-21`), `v0.29.0` (`2026-10-07`), `v0.28.0` (`2025-12-06`), and `v0.27.0` (`2025-06-30`), pushed `2026-12-22`.
* **Build and container hygiene:** Root includes `Dockerfile.distroless`, `Dockerfile`, `.promu.yml`, `.golangci.yml`, `.yamllint`, and `e2e/`.
* **Governance & security hygiene:** Root tracks `LICENSE`, `NOTICE`, `SECURITY.md`, `MAINTAINERS.md`, `CHANGELOG.md`, `RELEASE.md`, and `AGENTS.md`.

---

## Core Concepts and Technical Mechanisms

* **Multi-protocol synthetic probing (`prober/`, `config/`):** Executes external endpoint probes over network targets and exports results as Prometheus scrape metrics.
* **Module configuration (`blackbox.yml`, `example.yml`, `CONFIGURATION.md`):** Declares probe modules separately from Prometheus scrape jobs so teams reuse probe definitions cleanly.
* **Single Go binary (`main.go`, `main_test.go`, `VERSION`):** Ships as a compact self-contained exporter built via `.promu.yml` and `Makefile.common`.
* **Distroless container image (`Dockerfile.distroless`, `Dockerfile`):** Cuts runtime container packages and limits attack surface on probe nodes.
* **End-to-end probe suite (`e2e/`):** Exercises probe execution paths beyond unit tests (`main_test.go`).
* **Strong adoption (`6,016` stars, `1,263` forks):** Standard synthetic probing companion inside self-managed Prometheus stacks.
* **Tight backlog (`58` open issues):** Focused single-purpose scope keeps bug triage small relative to repository scale.
* **Active late-2026 cadence (`v0.30.0`, `v0.29.1`, `v0.29.0`):** Three releases shipped between October and December `2026` after `v0.28.0` (`2025-12-06`).
* **Neutral CNCF stewardship (`MAINTAINERS.md`, `NOTICE`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`):** Preserves open governance inside the Prometheus organization.
* **Security reporting & agent rules (`SECURITY.md`, `AGENTS.md`):** Documents vulnerability disclosure and repository automation guidance explicitly.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of synthetic network-probing daemons and classifies **`Apache-2.0`** `Prometheus Blackbox Exporter` strictly as a remote observability **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Prom["Prometheus Scraper / Operator"] --> BB["Blackbox Exporter (v0.30.0)"]
    Cfg["Module Config (blackbox.yml)"] --> BB
    BB --> Targets["External Service Endpoints"]
    Dist["Dockerfile.distroless"] --> BB
    Sharbh["Sharbh / srx-verify (Probe Interop)"] --> BB
```

---

## Release Notes and Feature Evolution

* **`v0.30.0` (`2026-12-05`, pushed `2026-12-22`, `6,016` stars, `Apache-2.0`):** Latest minor following `v0.29.1` (`2026-10-21`) and `v0.29.0` (`2026-10-07`).
* **Renewed release pace in Q4 2026:** Followed a ten-month interval between `v0.28.0` (`2025-12-06`) and `v0.29.0` (`2026-10-07`) with three rapid releases.
* **Pre-1.0 maturity (`58` open issues):** Stable production staple approaching `v1.0` conventions with low open defect count.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `blackbox.yml`, `example.yml`, `CONFIGURATION.md`, `VERSION`, `.promu.yml`, and `go.mod`.
* **Security scope:** Restrict access to the `/probe` endpoint so attackers cannot trigger SSRF scans against internal cluster services, avoid embedding plaintext probe secrets in `blackbox.yml`, pin `Dockerfile.distroless` digests, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless Go HTTP exporter.

---

## Developer Workflow Analysis

1. **Author probe modules in `blackbox.yml`:** Define tight timeouts and strict target allowlists before deployment.
2. **Deploy `v0.30.0` distroless image:** Run behind network policies limiting egress to intended probe destinations.
3. **Register scrape jobs:** Point `Prometheus Operator` scrape configs at allowed external service targets.
4. **Archive verification receipts:** Store pinned `v0.30.0` tags, SSRF egress rules, and probe test outputs in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,016` stars, `1,263` forks, and `58` open issues on `prometheus/blackbox_exporter` (`Apache-2.0`).
* **Probe latency & scrape RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Exporter idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **SSRF exposure risk:** An exposed `/probe` endpoint accepts caller-supplied target URLs and acts as an internal network scanner unless locked behind auth and egress policies.
* **Credential handling in module configs:** Static auth tokens inside `blackbox.yml` leak if config maps lack tight RBAC restrictions.
* **ICMP capability considerations:** Certain probe types require elevated network capabilities unless scoped carefully in container specs.

---

## Architectural Trade-offs and Limitations

* **Synthetic external prober vs. in-process metrics:** Captures user-visible reachability and TLS validity from outside services without replacing internal `node-exporter` or app metrics.
* **Focused single binary vs. hosted uptime SaaS:** Eliminates recurring vendor bills while placing probe placement, egress security, and alerting on platform teams.
* **External `Interop` vs. embedded runtime:** Sharbh keeps observability exporters strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Standard **`Apache-2.0`** synthetic prober (`6,016` stars). | Exposed `/probe` endpoint creates SSRF risk. |
| `v0.30.0`, `Dockerfile.distroless`, `SECURITY.md`. | Still pre-`1.0`; occasional multi-month tag gaps. |

| Opportunities | Threats |
| :--- | :--- |
| Complements `Prometheus Operator` and `Alertmanager`. | Hosted synthetic monitoring SaaS simplifies multi-region checks. |
| Tight `58`-issue backlog keeps maintenance low. | Misconfigured network policies expose internal APIs. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Prometheus Blackbox Exporter` as a scoped remote synthetic-probing **`Interop`** target beside `Prometheus Operator`, `node-exporter`, and `Alertmanager` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Blackbox Exporter (`v0.30.0`) | node-exporter | Alertmanager | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (exporter) | Go (exporter) | Go (router) | Pure Rust (`srx-verify`) |
| Primary focus | External endpoint probing | Host OS metrics | Alert routing | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund exporter pods, egress firewall rules, and Prometheus storage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants GitOps-managed synthetic uptime checks integrated with existing Prometheus scraping (`v0.30.0`).
* **SRE / operator:** Wants distroless images, clear `CONFIGURATION.md` docs, and predictable probe timeouts.
* **Developer:** Wants simple reachability alerts for deployed service endpoints without custom polling scripts.
* **Switching costs and lock-in:** Very low — standard Prometheus metric exposition format and small `blackbox.yml` module definitions.

---

## STRIDE Threat Model

| Category | Risk in Blackbox Exporter (`v0.30.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged target mimics healthy endpoint | Validate TLS certificates and DNS pins |
| **Tampering** | Broad RBAC alters `blackbox.yml` targets | Gate probe configs behind GitOps review |
| **Repudiation** | Missing record of ad-hoc probe requests | Log probe access via ingress proxy |
| **Information Disclosure** | SSRF via `/probe` maps internal hosts | Block private CIDRs and require scrape auth |
| **Denial of Service** | Flooded `/probe` calls saturate exporter | Rate-limit requests and enforce short timeouts |
| **Elevation of Privilege** | Overbroad network caps on exporter pod | Drop unneeded caps and use `Dockerfile.distroless` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| SSRF via open `/probe` | High | Medium | Internal network scan | Ingress/network-policy audit | Restrict caller auth and egress CIDRs |
| Probe timeout storm | Medium | Medium | False outage alerts | Scrape duration alert | Raise timeout floor or throttle targets |
| Expired module secret | Medium | Low | Auth probe failure | Probe success drop | Rotate secret mounted outside `blackbox.yml` |
| Unpinned image tag | Medium | Low | Unexpected probe change | Admission digest policy | Pin `v0.30.0` SHA256 digest |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SRE, platform, and observability teams operating self-managed Prometheus clusters. |
| **Positioning & Messaging** | Markets a blackbox prober exporter (`prometheus/blackbox_exporter`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`6,016` stars), container registries, and Prometheus Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no hosted SaaS tier in repository metadata. |
| **Sales Motion & Adoption Loop** | Adopted naturally alongside `Prometheus Operator` and `node-exporter`. |
| **Ecosystem, Partnerships & Moats** | `6,016` stars, `1,263` forks, neutral CNCF Prometheus stewardship. |
| **Retention, Expansion & Risks** | Multi-region SaaS uptime monitors reduce self-hosted appeal for smaller teams. |

### Sharbh Counter-GTM Playbook

* **Zero local exporter bloat:** Keep developer laptops clean of synthetic probe daemons.
* **Clean remote `Interop`:** Record pinned `v0.30.0` tags, SSRF network policies, and digest pins in `srx-verify` (`ADR-0008`).
* **Egress-first posture:** Fail closed on `/probe` callers and internal address ranges.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Prometheus Blackbox Exporter Effective Today

* Provides the standard **`Apache-2.0`** synthetic prober exporter (`v0.30.0`, `6,016` stars, `1,263` forks, `58` issues) with `Dockerfile.distroless`, `CONFIGURATION.md`, `SECURITY.md`, `NOTICE`, and `e2e/`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves synthetic probe exporters strictly out-of-process (`ADR-0008`).
* **Security receipts:** Tracks SSRF egress rules, `v0.30.0` digests, and module configs inside `srx-verify`.
* **Peer alignment:** Sits beside `Prometheus Operator`, `node-exporter`, and `Alertmanager` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing caller-controlled `/probe` endpoints without auth and egress allowlists.
* Storing plaintext probe tokens inside shared YAML ConfigMaps.
* Running cluster synthetic probers inside local developer ADE binaries.

---

## Primary Sources

* [prometheus/blackbox_exporter Repository (Apache-2.0)](https://github.com/prometheus/blackbox_exporter)
* [Prometheus Official Site](https://prometheus.io)
* [Blackbox Exporter `v0.30.0` Release Notes](https://github.com/prometheus/blackbox_exporter/releases/tag/v0.30.0)
* [Blackbox Exporter `LICENSE` (Apache-2.0)](https://github.com/prometheus/blackbox_exporter/blob/master/LICENSE)
* [Blackbox Exporter `SECURITY.md`](https://github.com/prometheus/blackbox_exporter/blob/master/SECURITY.md)

---

## Cross-References

* [Prometheus Operator Dossier](../prometheus-operator/README.md)
* [node-exporter Dossier](../node-exporter/README.md)
* [Alertmanager Dossier](../alertmanager/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
