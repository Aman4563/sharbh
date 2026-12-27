# Perses

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [perses/perses](https://github.com/perses/perses) *(`perses.dev`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go + TypeScript** open dashboard and visualization platform (`cmd/`, `pkg/`, `internal/`, `go-sdk/`, `cue/`, `ui/`, `dev/`, `docs/`, `examples/`, `scripts/`, `Dockerfile`, `Dockerfile.dev`, `distroless-debug.Dockerfile`, `SECURITY.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `ROADMAP.md`, `RELEASE.md`, `STYLEGUIDE.md`, `VERSION`, `AGENTS.md`, `.snyk`, `.mdox.validate.yaml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Perses** (`perses/perses`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `perses/perses` | SPDX `Apache-2.0` | release `v0.55.2` | stars `2,612` | pushed `2026-12-24` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships dashboard CLI (`percli`) and server binaries under `cmd/` for GitOps validation and sync. |
| **TUI** | None | Headless CLI and web UI dashboard server only. |
| **Desktop GUI** | None | No native desktop app; runs as a web application. |
| **IDE** | Partial | Ships `AGENTS.md`, `cue/` schemas, and `go-sdk/` typed definitions for dashboard-as-code authoring. |
| **Web** | Full | Bundles web dashboard UI under `ui/` served by the Go backend. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | Responsive web only; no native tablet app. |
| **TV** | None | No native TV app. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,612` stars, `285` forks, and `251` open issues on `perses/perses` (`main` branch).
* **Verified releases:** `v0.55.2` (`2026-12-16`), pre-release `v0.56.0-alpha.0` (`2026-12-16`), `v0.55.1` (`2026-11-02`), and `v0.55.0` (`2026-10-21`), pushed `2026-12-24`.
* **Dashboard-as-code assets:** Ships `go-sdk/`, `cue/`, `examples/`, and `STYLEGUIDE.md` directly in root.
* **Security & docs hygiene:** Tracks `SECURITY.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `ROADMAP.md`, `.snyk`, `.mdox.validate.yaml`, and `distroless-debug.Dockerfile`.

---

## Core Concepts and Technical Mechanisms

* **Open dashboard specification (`cue/`, `go-sdk/`):** Models dashboards as typed, versionable schemas compiled from CUE or Go code.
* **Go server and CLI (`cmd/`, `pkg/`, `internal/`):** Serves dashboard APIs, validates specs in CI, and manages datasource definitions.
* **Web visualization frontend (`ui/`):** Renders browser-based dashboards backed by open query engines such as Prometheus.
* **GitOps-native workflow (`examples/`, `RELEASE.md`):** Encourages storing dashboard definitions in Git repositories instead of ad-hoc database clicks.
* **Container packaging (`Dockerfile`, `Dockerfile.dev`, `distroless-debug.Dockerfile`):** Supports both minimal distroless runtime images and debuggable variants.
* **Static security scanning (`.snyk`, `SECURITY.md`):** Embeds repository-level Snyk checks alongside explicit disclosure documentation.
* **Doc validation (`.mdox.validate.yaml`, `docs/`):** Checks embedded code blocks and links inside documentation automatically.
* **CNCF stewardship (`GOVERNANCE.md`, `MAINTAINERS.md`, `ROADMAP.md`):** Publishes neutral governance, maintainer roles, and planned milestones.
* **Active minor cadence (`v0.55.x` -> `v0.56.0-alpha.0`):** Balances stable patch releases (`v0.55.2`) with early alpha previews (`v0.56.0-alpha.0`).
* **Local dev sandbox (`dev/`, `scripts/`):** Provides developer tooling for iterating on backend APIs and frontend panels.
* **Why Sharbh uses it as Interop:** Sharbh keeps developer machines free of web dashboard servers, and treats **`Apache-2.0`** `Perses` strictly as an optional remote observability **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Code["cue/ & go-sdk/ (Dashboard Specs)"] --> CLI["Perses CLI & Server (v0.55.2)"]
    CLI --> UI["ui/ (Web Dashboard View)"]
    Prom["Prometheus / VictoriaMetrics"] --> CLI
    Grafana["Grafana (Alternative UI)"] --> Prom
    Sharbh["Sharbh / srx-verify (GitOps Spec Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v0.55.2` (`2026-12-16`, pushed `2026-12-24`, `2,612` stars, `Apache-2.0`):** Stable patch following `v0.55.1` (`2026-11-02`) and `v0.55.0` (`2026-10-21`).
* **Next-minor preview:** Pre-release `v0.56.0-alpha.0` published `2026-12-16` for early schema testing.
* **Permissive momentum (`285` forks, `251` open issues):** Growing CNCF alternative for teams avoiding copyleft `AGPL-3.0` dashboard licensing.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `cue/` schemas, `go-sdk/` builders, `examples/` specs, `VERSION`, and `.mdox.validate.yaml`.
* **Security scope:** Serve `ui/` behind authenticated reverse proxies, restrict datasource credentials to backend secrets, audit `.snyk` alerts before upgrades, and avoid exposing raw query endpoints to untrusted networks.
* **Keybindings:** Browser UI interactions only; CLI flags run non-interactively in CI.

---

## Developer Workflow Analysis

1. **Author dashboard-as-code:** Define panels using `cue/` or `go-sdk/` inside a version-controlled repository.
2. **Validate in CI:** Run the Perses CLI checks against `examples/`-style schemas before merging PRs.
3. **Deploy minimal container:** Promote the `v0.55.2` server image (preferring minimal distroless packaging over `distroless-debug.Dockerfile` in production).
4. **Record version receipts:** Capture validated dashboard commit SHAs and release tags inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,612` stars, `285` forks, and `251` open issues on `perses/perses` (`Apache-2.0`).
* **Query proxy latency & browser render cost:** `Unmeasured` inside the Sharbh benchmark harness.
* **Server idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `SECURITY.md`, `.snyk`, and NVD for current CVEs (no CVEs invented).
* **Pre-1.0 schema drift:** Active `v0.55.x` to `v0.56.0-alpha.0` iteration means dashboard specs and SDK versions must stay pinned together.
* **Debug container caution:** Shipping `distroless-debug.Dockerfile` into production expands shell and troubleshooting attack surface unnecessarily.
* **Datasource credential risk:** Misconfigured proxy settings can expose internal metrics stores or query credentials.

---

## Architectural Trade-offs and Limitations

* **`Apache-2.0` CNCF openness vs. plugin breadth:** Offers permissive licensing and clean GitOps schemas, yet has a smaller plugin catalog than `Grafana`.
* **Dashboard-as-code rigor vs. click-ops speed:** `cue/` and `go-sdk/` improve reviewability, though non-engineers may prefer drag-and-drop editors.
* **External `Interop` vs. embedded UI:** Sharbh keeps remote web dashboards strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** CNCF project (`2,612` stars, `285` forks). | Smaller plugin ecosystem than `Grafana`. |
| First-class `cue/` and `go-sdk/` dashboard-as-code support. | Pre-1.0 (`v0.55.2`) specs require version pinning. |

| Opportunities | Threats |
| :--- | :--- |
| Appeals to enterprises avoiding `AGPL` dashboard terms. | `Grafana` holds massive installed base and plugin moat. |
| Pairs naturally with `Prometheus`, `VictoriaMetrics`, and `OTel`. | Unified platforms like `OpenObserve` bundle UIs natively. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Perses` as a clean permissive observability **`Interop`** target beside `Grafana` and `Prometheus` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Perses (`v0.55.2`) | Grafana (`Interop`) | OpenObserve (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | Copyleft (`AGPL`) | Permissive/OSS mix | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go + TypeScript | Go + TypeScript | Rust | Pure Rust (`srx-verify`) |
| Primary focus | Open dashboard spec | Dashboards & plugins | Logs/metrics/traces | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund container hosting, TSDB storage (`Prometheus`/`VictoriaMetrics`), and GitOps maintenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants permissive **`Apache-2.0`** dashboards managed as GitOps code via `cue/` and `go-sdk/`.
* **SRE / operator:** Wants reproducible CI validation, `.snyk` hygiene, and clean distroless deployment images.
* **Developer:** Wants versioned service dashboards reviewed in the same pull request as application metrics changes.
* **Switching costs and lock-in:** Low — open dashboard specs and Git-native files migrate cleanly compared with opaque UI databases.

---

## STRIDE Threat Model

| Category | Risk in Perses (`v0.55.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthenticated access to dashboard UI | Terminate TLS and enforce SSO/OIDC at proxy |
| **Tampering** | Unauthorized edit to dashboard definitions | Review `cue/` and `go-sdk/` specs via signed Git PRs |
| **Repudiation** | Missing audit trail for datasource changes | Store config changes exclusively in Git history |
| **Information Disclosure** | Exposed TSDB credentials or internal metrics | Inject secrets externally and scope datasource RBAC |
| **Denial of Service** | Expensive ad-hoc queries overload Prometheus | Enforce query timeouts and rate limits at proxy |
| **Elevation of Privilege** | Production pod uses debug image shell | Deploy minimal distroless image without debug tools |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| SDK/server version mismatch | Medium | Medium | CI spec validation fail | Pipeline build error | Pin `go-sdk/`/`cue/` to deployed `v0.55.x` tag |
| Datasource timeout spike | Medium | Medium | Blank dashboard panels | Backend latency alert | Check TSDB load and enforce query limits |
| Debug image shipped to prod | Low | Low | Larger container surface | Image policy scan | Rebuild from standard `Dockerfile` |
| Unpatched UI dependency | High | Low | Browser XSS or auth risk | `.snyk` CI scan | Upgrade to latest `v0.55.x` patch |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native platform teams seeking permissive **`Apache-2.0`** dashboards-as-code. |
| **Positioning & Messaging** | Markets the CNCF open dashboard specification (`perses.dev`). |
| **Distribution & Acquisition Channels** | Distributed via `perses/perses` (`2,612` stars), `cue/`, `go-sdk/`, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); observability vendors embed it commercially. |
| **Sales Motion & Adoption Loop** | Wins legal/platform reviews where `AGPL` dashboards trigger compliance friction. |
| **Ecosystem, Partnerships & Moats** | CNCF governance (`GOVERNANCE.md`), `285` forks, and open GitOps specs. |
| **Retention, Expansion & Risks** | Deep `Grafana` plugin ecosystems keep switching costs noticeable for legacy teams. |

### Sharbh Counter-GTM Playbook

* **Zero local web-server bloat:** Keep developer machines free of dashboard servers.
* **Clean GitOps `Interop`:** Validate `cue/`/`go-sdk/` specs in CI and link remote UIs out-of-process (`ADR-0008`).
* **License clarity:** Highlight **`Apache-2.0`** compliance honestly beside `Grafana`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Perses Effective Today

* Supplies a permissive **`Apache-2.0`** CNCF dashboard platform (`2,612` stars, `285` forks) built around `cue/`, `go-sdk/`, `v0.55.2`, and `.snyk` hygiene.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Runs `Perses` strictly on remote observability clusters without embedding web UI servers in `srxd` (`ADR-0008`).
* **GitOps receipt tracking:** Links dashboard spec commits and version tags cleanly inside `srx-verify`.
* **Complementary layering:** Pairs beside `Prometheus`, `VictoriaMetrics`, `OTel Collector`, `Grafana`, and `OpenObserve` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring local web dashboard servers for everyday developer workflows.
* Managing observability panels solely through unreviewed database click-ops.
* Shipping debug container images (`distroless-debug.Dockerfile`) into production environments.

---

## Primary Sources

* [perses/perses Repository (Apache-2.0)](https://github.com/perses/perses)
* [Perses Official Site](https://perses.dev)
* [Perses `v0.55.2` Release Notes](https://github.com/perses/perses/releases/tag/v0.55.2)
* [Perses `LICENSE` (Apache-2.0)](https://github.com/perses/perses/blob/main/LICENSE)
* [Perses `SECURITY.md`](https://github.com/perses/perses/blob/main/SECURITY.md)

---

## Cross-References

* [Grafana Dossier](../grafana/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [VictoriaMetrics Dossier](../victoriametrics/README.md)
* [OpenTelemetry Collector Dossier](../otel-collector/README.md)
* [OpenObserve Dossier](../openobserve/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
