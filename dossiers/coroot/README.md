# Coroot

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [coroot/coroot](https://github.com/coroot/coroot) *(`coroot.com`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go / Frontend** observability, APM, and root-cause-analysis platform (`main.go`, `api/`, `auditor/`, `cache/`, `ch/`, `clickhouse/`, `cloud/`, `cloud-pricing/`, `collector/`, `config/`, `constructor/`, `datasource/`, `db/`, `deploy/`, `docs/`, `front/`, `grpc/`, `manifests/`, `model/`, `notifications/`, `prom/`, `rbac/`, `stats/`, `timeseries/`, `utils/`, `watchers/`, `Dockerfile`, `dev.dockerfile`, `go.mod`, `go.sum`, `Makefile`, `ADOPTERS.md`, `CNAME`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `LICENSE`, `README.md`, `.golangci.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Coroot** (`coroot/coroot`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `coroot/coroot` | SPDX `Apache-2.0` | release `v1.30.4` | stars `8,070` | pushed `2026-12-26` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships `coroot` Go server binary (`main.go`) deployed via `deploy/` and `manifests/`. |
| **TUI** | None | Headless observability server and browser APM UI only. |
| **Desktop GUI** | None | No bundled desktop binary. |
| **IDE** | None | Observability/APM platform; no bundled IDE extension. |
| **Web** | Full | Ships `front/` web console combining metrics, logs, traces, profiles, SLO alerts, and inspections. |
| **Mobile** | None | Cluster APM and incident-analysis server only. |
| **Tablet** | None | No native tablet app. |
| **TV** | None | No dedicated TV app. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `8,070` stars, `430` forks, and `127` open issues on `coroot/coroot` (`main` branch).
* **Verified rapid releases:** `v1.30.4` (`2026-12-21`), `v1.30.3` (`2026-12-18`), `v1.30.2` (`2026-12-14`), `v1.30.1` (`2026-12-08`), `v1.30.0` (`2026-12-03`), and `v1.29.5` (`2026-12-02`), pushed `2026-12-26`.
* **No root `SECURITY.md` observed:** Top-level tree check returned `LICENSE`, `ADOPTERS.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, and `rbac/`, with no root `SECURITY.md` visible.
* **Built-in backends & RBAC:** Houses `clickhouse/`, `ch/`, `prom/`, `datasource/`, `collector/`, `rbac/`, `notifications/`, and `cloud-pricing/`.

---

## Core Concepts and Technical Mechanisms

* **Unified observability backend (`collector/`, `prom/`, `clickhouse/`, `ch/`):** Combines metrics, logs, traces, and continuous profiles inside one **`Apache-2.0`** server rather than separate siloed products.
* **Automated auditor & inspections (`auditor/`, `constructor/`, `model/`):** Evaluates service SLOs, latency, errors, and resource bottlenecks automatically with predefined inspection logic.
* **Integrated web console (`front/`, `api/`, `grpc/`):** Exposes service maps, dashboards, and root-cause summaries from a single web UI.
* **Built-in RBAC & alerting (`rbac/`, `notifications/`, `watchers/`):** Provides access-control primitives and alert routing directly inside the core server.
* **Cost awareness (`cloud/`, `cloud-pricing/`, `stats/`):** Pairs infrastructure utilization telemetry with cloud pricing estimates.
* **Hyper-active release cadence (`v1.30.4` to `v1.29.5`):** Shipped six releases inside a single month (`2026-12-02` to `2026-12-21`).
* **Deployment flexibility (`deploy/`, `manifests/`, `Dockerfile`):** Runs across Kubernetes clusters and standalone container hosts.
* **Clean backlog (`127` open issues, `8,070` stars):** Strong responsiveness across rapid growth and `430` forks.
* **Adopter documentation (`ADOPTERS.md`, `docs/`, `config/`):** Tracks real production usage and configuration guides openly.
* **Caching & timeseries helpers (`cache/`, `db/`, `timeseries/`, `utils/`):** Organizes query acceleration and state persistence inside modular Go packages.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of APM backends and ClickHouse/Prometheus stores, and classifies **`Apache-2.0`** `Coroot` strictly as an optional remote observability **`Interop`** platform (`ADR-0008`).

```mermaid
flowchart LR
    Agents["eBPF / OTel Agents"] --> Col["collector/ & prom/ (v1.30.4)"]
    Col --> CH["clickhouse/ & db/ Storage"]
    CH --> Aud["auditor/ & rbac/ Engine"]
    Aud --> UI["front/ Web APM Console"]
    Peers["Prometheus Op / Parca (Peers)"] --> Col
    Sharbh["Sharbh / srx-verify (APM Interop)"] --> UI
```

---

## Release Notes and Feature Evolution

* **`v1.30.4` (`2026-12-21`, pushed `2026-12-26`, `8,070` stars, `Apache-2.0`):** Five rapid `v1.30.x` releases inside 19 days show intense maintainer momentum.
* **High velocity with low noise (`127` open issues, `430` forks):** Strong adoption signal as a permissive alternative to copyleft APM stacks.
* **Unified stack:** Ships `cloud-pricing/`, `notifications/`, `clickhouse/`, and `rbac/` natively inside one binary tree.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/`, `deploy/`, `manifests/`, `rbac/`, `datasource/`, and `go.mod`.
* **Security scope:** Enable `rbac/` and SSO/TLS in front of the `front/` console before production exposure, authenticate `collector/` and `grpc/` ingestion endpoints, scope ClickHouse/Prometheus credentials tightly, and note the absent root `SECURITY.md` file.
* **Keybindings:** Browser navigation inside `front/`; none custom in CLI.

---

## Developer Workflow Analysis

1. **Deploy remote stack:** Install `coroot` `v1.30.4` via `deploy/` or `manifests/` with SSO and `rbac/` enabled.
2. **Connect telemetry sources:** Attach `datasource/` (`Prometheus`, `ClickHouse`) or `collector/` ingestion with retention limits.
3. **Triage SLO regressions:** Inspect automated `auditor/` root-cause views inside `front/` during incident response.
4. **Archive incident receipts:** Record pinned `v1.30.4` tags, SLO thresholds, and RBAC checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,070` stars, `430` forks, and `127` open issues on `coroot/coroot` (`Apache-2.0`).
* **Ingestion throughput & RCA accuracy:** `Unmeasured` inside the Sharbh benchmark harness.
* **Server & backing-store idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check GitHub Security Advisories and NVD for current CVEs (no CVEs invented). Also note no root `SECURITY.md` appeared in the `HEAD` tree listing.
* **Broad telemetry sensitivity:** Combining logs, traces, profiles, and service maps creates a high-value data target if `front/` lacks strict `rbac/` and SSO.
* **Heavy backing-store requirements:** Full observability fidelity leans on external `ClickHouse` and `Prometheus` storage sizing and backup care.
* **Very rapid release churn:** Six releases in December `2026` mean teams should soak-test tags rather than auto-tracking `latest`.

---

## Architectural Trade-offs and Limitations

* **All-in-one APM vs. composable best-of-breed:** Faster day-1 UX than wiring `Prometheus Operator` + `Parca` + `Tempo` + `Loki` separately, while concentrating UI and inspection logic inside one vendor-steered repo.
* **Permissive **`Apache-2.0`** vs. `AGPL` stacks:** Avoids copyleft obligations common in competing observability suites.
* **External `Interop` vs. embedded runtime:** Sharbh keeps APM servers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Fast **`Apache-2.0`** all-in-one APM (`8,070` stars, `v1.30.4`). | No root `SECURITY.md` observed in repository listing. |
| Unified metrics/logs/traces/profiles, `rbac/`, `cloud-pricing/`. | Six releases in 19 days demands careful soak pinning. |

| Opportunities | Threats |
| :--- | :--- |
| Compelling permissive alternative to heavy SaaS APMs. | Established `Grafana`/`Prometheus`/`OTel` stacks dominate. |
| Automated `auditor/` inspections shrink MTTR. | Unprotected `front/` UI leaks deep service telemetry. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Coroot` as an optional remote APM/observability **`Interop`** platform beside `Prometheus Operator` and `Parca` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Coroot (`v1.30.4`) | Prometheus Op (`v0.96.0`) | Parca (Peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go + frontend | Go (operator) | Go + TypeScript | Pure Rust (`srx-verify`) |
| Primary focus | Full APM + RCA UI | Prometheus lifecycle | Continuous profiling | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund `ClickHouse`/`Prometheus` storage, ingestion CPU, and SSO/RBAC ops.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **SRE / operator:** Wants turnkey SLO alerts, service maps, and automated root-cause inspections without assembling five separate tools.
* **Developer:** Wants traces, logs, and profiles correlated inside one `front/` console during incident debugging.
* **Platform engineer:** Wants permissive **`Apache-2.0`** licensing, `rbac/`, and `cloud-pricing/` cost visibility.
* **Switching costs and lock-in:** Low-to-moderate — backing data stays inside standard `Prometheus`/`ClickHouse`, while automated inspections and UI rules are Coroot-specific.

---

## STRIDE Threat Model

| Category | Risk in Coroot (`v1.30.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue agent injects false trace/metric | Authenticate `collector/` and `grpc/` endpoints |
| **Tampering** | Compromised user alters alert rules | Enforce `rbac/` and audit config changes |
| **Repudiation** | Missing record of dashboard edits | Log `rbac/` admin actions to external sink |
| **Information Disclosure** | Exposed `front/` UI leaks logs/profiles | Gate `front/` strictly behind SSO + `rbac/` |
| **Denial of Service** | High ingestion volume fills ClickHouse | Enforce retention caps and ingest quotas |
| **Elevation of Privilege** | Broad collector token writes global config | Scope ingestion keys separately from admin |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unauthenticated `front/` UI | Critical | Medium | Logs, traces, profile leak | Ingress/RBAC audit | Fail closed behind SSO + `rbac/` |
| Backing ClickHouse disk full | High | Medium | Dropped APM history | Storage quota alert | Trim retention and expand PVC |
| Un-soaked rapid upgrade | Medium | Medium | UI/collector regression | Staging canary check | Roll back to pinned `v1.30.x` tag |
| Missing `SECURITY.md` delay | Low | Low | Slower advisory routing | Security review | Use GitHub private advisory channel |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native SRE, DevOps, and engineering teams replacing costly SaaS APM tools. |
| **Positioning & Messaging** | Markets open-source observability and APM with root-cause analysis (`coroot.com`). |
| **Distribution & Acquisition Channels** | Distributed via `coroot/coroot` (`8,070` stars), `deploy/`/`manifests/`, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Coroot sells commercial Enterprise/Cloud editions. |
| **Sales Motion & Adoption Loop** | Adopted rapidly for quick self-hosted observability without complex multi-tool glue. |
| **Ecosystem, Partnerships & Moats** | Permissive **`Apache-2.0`** posture, `8,070` stars, and blazing release cadence. |
| **Retention, Expansion & Risks** | Competes against entrenched `Grafana`/`Prometheus`/`Datadog` workflows. |

### Sharbh Counter-GTM Playbook

* **Zero local APM bloat:** Keep developer laptops clean of ClickHouse and observability servers.
* **Clean remote `Interop`:** Record pinned `v1.30.4` tags and SSO/`rbac/` audits in `srx-verify` (`ADR-0008`).
* **Disclosure candor:** Flag the absent root `SECURITY.md` and rapid release churn transparently.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Coroot Effective Today

* Delivers a fast-moving **`Apache-2.0`** all-in-one APM server (`v1.30.4`, `8,070` stars, `127` issues) combining metrics, logs, traces, profiles, `rbac/`, and `cloud-pricing/`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves APM backends and storage stores strictly out-of-process (`ADR-0008`).
* **Security receipts:** Tracks SSO/`rbac/` gating, retention caps, and pinned tags inside `srx-verify`.
* **Peer alignment:** Sits beside `Prometheus Operator` and `Parca` dossiers in Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing unified log, trace, and profile consoles without SSO and `rbac/`.
* Auto-tracking `latest` images on a multi-release-per-week observability server.
* Embedding full APM/ClickHouse stacks into a local-first ADE binary.

---

## Primary Sources

* [coroot/coroot Repository (Apache-2.0)](https://github.com/coroot/coroot)
* [Coroot Official Site](https://coroot.com)
* [Coroot `v1.30.4` Release Notes](https://github.com/coroot/coroot/releases/tag/v1.30.4)
* [Coroot `LICENSE` (Apache-2.0)](https://github.com/coroot/coroot/blob/main/LICENSE)

---

## Cross-References

* [Prometheus Operator Dossier](../prometheus-operator/README.md)
* [Parca Dossier](../parca/README.md)
* [Altinity ClickHouse Operator Dossier](../clickhouse-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
