# windows_exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-community/windows_exporter](https://github.com/prometheus-community/windows_exporter) *(alias `martinlindhe/wmi_exporter`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Go** Prometheus metrics exporter for Windows hosts (`cmd/`, `internal/`, `pkg/`, `installer/`, `contrib/`, `docs/`, `tools/`, `config.yaml`, `Dockerfile`, `SECURITY.md`, `PRIVACY.md`, `UPGRADE.md`, `RELEASE.md`, `MAINTAINERS.md`, `AGENTS.md`, `CLAUDE.md`, `.goreleaser.yaml`, `.golangci.yaml`, `renovate.json`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **windows_exporter** (`prometheus-community/windows_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-community/windows_exporter` | SPDX `MIT` | release `v0.32.2` | stars `3,674` | pushed `2026-12-26` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships Windows service and CLI exporter binary (`cmd/`, `installer/`) collecting host telemetry. |
| **TUI** | None | Headless metrics exporter daemon only. |
| **Desktop GUI** | None | No bundled desktop UI (MSI `installer/` packaging only). |
| **IDE** | None | Infrastructure exporter; no bundled IDE extension. |
| **Web** | Partial | Exposes HTTP `/metrics` Prometheus scrape endpoint (`config.yaml`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,674` stars, `788` forks, and `2` open issues on `prometheus-community/windows_exporter` (`main` branch).
* **Verified releases:** `v0.32.2` (`2026-12-01`), `v0.32.1` (`2026-10-30`), `v0.32.0` (`2026-10-22`), `v0.32.0-beta.7` (`2026-10-16`, prerelease), and `v0.32.0-beta.6` (`2026-10-16`, prerelease), pushed `2026-12-26`.
* **Verified org transfer:** Former `martinlindhe/wmi_exporter` redirects cleanly to `prometheus-community/windows_exporter`.
* **Governance & security hygiene:** Tracks `SECURITY.md`, `PRIVACY.md`, `UPGRADE.md`, `RELEASE.md`, `MAINTAINERS.md`, `AGENTS.md`, `CLAUDE.md`, `.goreleaser.yaml`, `.golangci.yaml`, and `renovate.json`.

---

## Core Concepts and Technical Mechanisms

* **Windows host metrics collection (`cmd/`, `internal/`, `pkg/`):** Scrapes OS, service, CPU, memory, and networking counters for Prometheus pipelines.
* **Windows installer & container options (`installer/`, `Dockerfile`):** Ships MSI packaging for native hosts plus container artifacts for Windows Kubernetes nodes.
* **Declarative collector config (`config.yaml`, `UPGRADE.md`):** Enables or disables individual collectors and tracks breaking changes across `v0.32.x` upgrades.
* **Active December release cadence (`v0.32.2`, `v0.32.1`, `v0.32.0`):** Three stable releases plus two beta prereleases shipped between October and December `2026`, with commits pushed `2026-12-26`.
* **Tiny open issue queue (`2` open issues across `3,674` stars):** High triage discipline backed by `788` forks.
* **Security & privacy governance (`SECURITY.md`, `PRIVACY.md`, `MAINTAINERS.md`):** Publishes root disclosure and privacy documentation; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).
* **Agent-ready docs (`AGENTS.md`, `CLAUDE.md`, `docs/`, `contrib/`):** Documents repository conventions and community dashboards/configs.
* **Automation & release hygiene (`.goreleaser.yaml`, `.golangci.yaml`, `renovate.json`, `tools/`):** Standardizes static builds, lint checks, and dependency updates.
* **Org transfer continuity (`martinlindhe/wmi_exporter`):** Redirects legacy WMI exporter links to `prometheus-community/windows_exporter`.
* **Complements `node-exporter`, `blackbox-exporter`, & `prometheus-operator`:** Provides Windows-host parity beside Linux `node-exporter` scraped by `prometheus`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`MIT`** `windows_exporter` strictly as an optional external observability **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Win["Windows Hosts & Nodes"] --> Exp["windows_exporter (v0.32.2)"]
    Exp --> Scrape["HTTP /metrics Endpoint"]
    Prom["prometheus / prometheus-operator"] --> Scrape
    Peers["node-exporter & blackbox-exporter"] --> Prom
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> Exp
```

---

## Release Notes and Feature Evolution

* **`v0.32.2` (`2026-12-01`, pushed `2026-12-26`, `3,674` stars, `MIT`):** Latest patch after `v0.32.1` (`2026-10-30`), `v0.32.0` (`2026-10-22`), `v0.32.0-beta.7` (`2026-10-16` prerelease), and `v0.32.0-beta.6` (`2026-10-16` prerelease).
* **Fast stabilization cycle:** Moved rapidly from beta tags through two patch releases before December `2026`.
* **Fresh December maintenance:** Active commits pushed on `2026-12-26`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config.yaml`, `installer/`, `UPGRADE.md`, `contrib/`, `docs/`, and `.goreleaser.yaml`.
* **Security scope:** Restrict access to the `/metrics` HTTP endpoint with firewall rules, TLS, or network policies, enable only required collectors in `config.yaml`, verify `v0.32.2` MSI/binary checksums, and follow `SECURITY.md` and `PRIVACY.md` for disclosures.
* **Keybindings:** None; headless Windows metrics service.

---

## Developer Workflow Analysis

1. **Pin verified artifact (`v0.32.2`):** Check release SHA256 checksums before deploying `installer/` MSIs or containers.
2. **Minimize collectors (`config.yaml`):** Enable strictly needed Windows counters to lower host load and scrape exposure.
3. **Restrict scrape ingress:** Allow `/metrics` connections only from authorized `prometheus` scrapers.
4. **Archive receipts:** Store exporter versions and collector configs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,674` stars, `788` forks, and `2` open issues on `prometheus-community/windows_exporter` (`MIT`).
* **Collector CPU & scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Windows Go daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `prometheus-community/windows_exporter`; follow `SECURITY.md` and `PRIVACY.md`.
* **Unauthenticated `/metrics` exposure:** Binding the exporter to public interfaces leaks host service names, process metadata, and network counters.
* **Collector privilege requirement:** Gathering low-level OS telemetry requires elevated Windows service permissions.
* **Upgrade breaking-change watch:** Pre-1.0 `v0.32.x` minor shifts merit reading `UPGRADE.md` before fleet rollouts.

---

## Architectural Trade-offs and Limitations

* **Windows-native `windows_exporter` vs. `node-exporter`:** Delivers native Windows host telemetry where Linux-only `node-exporter` does not apply, adding MSI lifecycle management.
* **Go daemon vs. pure Rust:** Community standard under `prometheus-community`, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps host telemetry exporters strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, `3,674` stars, `2` issues, zero CVEs. | Pre-1.0 `v0.32.x` needs `UPGRADE.md` checks. |
| `SECURITY.md`, `PRIVACY.md`, MSI `installer/`. | Elevated Windows service permissions needed. |

| Opportunities | Threats |
| :--- | :--- |
| Unifies Windows/Linux metrics under `prometheus`. | OTel collectors consolidate host metrics stacks. |
| Strong `prometheus-community` backing (`788` forks). | Unscoped `/metrics` leaks host inventory data. |

* **Strategic takeaway:** Keep **`MIT`** `windows_exporter` strictly as an optional external observability **`Interop`** target beside `prometheus`, `node-exporter`, `blackbox-exporter`, and `prometheus-operator` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | windows_exporter (`v0.32.2`) | node-exporter | blackbox-exporter | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Windows svc) | Go (Daemon) | Go (Daemon) | Pure Rust (`srx-verify`) |
| Primary target | Windows hosts | Linux/Unix hosts | Network probes | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** OSS license; teams fund MSI rollout automation, firewall scoping, and Prometheus scrape storage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized Prometheus-format telemetry across mixed Windows and Linux clusters (`v0.32.2`).
* **SRE / operator:** Wants minimal-overhead MSI deployments with `SECURITY.md`, `PRIVACY.md`, and `UPGRADE.md` discipline.
* **Developer:** Consumes exported Windows metrics indirectly inside dashboards when debugging services.
* **Switching costs and lock-in:** Low — exposes standard Prometheus text/OpenMetrics format over HTTP.

---

## STRIDE Threat Model

| Category | Risk in windows_exporter (`v0.32.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue listener serves forged metrics | Enforce TLS & scraper allowlists |
| **Tampering** | Altered MSI binary installed on host | Verify `v0.32.2` release SHA256 checksums |
| **Repudiation** | Missing record of collector changes | Track `config.yaml` hashes in `srx-verify` |
| **Information Disclosure** | Public `/metrics` leaks host services | Bind private interface & firewall port |
| **Denial of Service** | Heavy collectors spike Windows CPU | Disable unused collectors & cap scrape rate |
| **Elevation of Privilege** | Over-privileged service account compromised | Minimize service rights & patch promptly |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Exposed `/metrics` port | High | Medium | Host topology disclosure | Port/firewall scan alert | Restrict bind IP & add TLS |
| High collector CPU | Medium | Medium | Degraded host latency | Host CPU metric alert | Trim `config.yaml` collectors |
| Breaking `v0.32.x` upgrade | Medium | Low | Missing dashboard metrics | Scrape gap alert | Check `UPGRADE.md` & fix names |
| Stalled Windows service | Low | Low | Blind monitoring window | `up == 0` alert | Restart service & check logs |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise SRE and platform teams monitoring Windows Server hosts or Windows Kubernetes nodes. |
| **Positioning & Messaging** | Canonical Prometheus exporter for Windows machines (`prometheus-community/windows_exporter`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`3,674` stars), `.goreleaser.yaml`, MSI `installer/`, and containers. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); neutral `prometheus-community` stewardship. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from organizations already operating `prometheus`. |
| **Ecosystem, Partnerships & Moats** | `788` forks, `2` open issues, `SECURITY.md`, `PRIVACY.md`, MSI packaging. |
| **Retention, Expansion & Risks** | OpenTelemetry Collector Windows receivers compete for unified agent deployments. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave host exporters external.
* **Least-collector `Interop`:** Record `v0.32.2` pins and `config.yaml` hashes inside `srx-verify` (`ADR-0008`).
* **Private-bind default:** Block public exposure of unauthenticated `/metrics` endpoints.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes windows_exporter Effective Today

* Provides the leading **`MIT`** Prometheus Windows host exporter (`v0.32.2`, `3,674` stars, `788` forks, `2` issues) with `SECURITY.md`, `PRIVACY.md`, `UPGRADE.md`, MSI `installer/`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps host telemetry daemons strictly out-of-process (`ADR-0008`).
* **Audit receipts:** Tracks `v0.32.2` tags and collector configs inside `srx-verify`.
* **Peer alignment:** Sits beside `prometheus`, `node-exporter`, `blackbox-exporter`, and `prometheus-operator` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing unauthenticated host `/metrics` endpoints to untrusted networks.
* Shipping exporters without clear `UPGRADE.md` migration guidance across minor bumps.
* Embedding external Go host exporters inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus-community/windows_exporter Repository (MIT)](https://github.com/prometheus-community/windows_exporter)
* [windows_exporter `v0.32.2` Release Notes](https://github.com/prometheus-community/windows_exporter/releases/tag/v0.32.2)
* [windows_exporter `SECURITY.md`](https://github.com/prometheus-community/windows_exporter/blob/main/SECURITY.md)
* [windows_exporter `PRIVACY.md`](https://github.com/prometheus-community/windows_exporter/blob/main/PRIVACY.md)
* [windows_exporter `LICENSE` (MIT)](https://github.com/prometheus-community/windows_exporter/blob/main/LICENSE)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [node_exporter Dossier](../node-exporter/README.md)
* [blackbox-exporter Dossier](../blackbox-exporter/README.md)
* [Prometheus Operator Dossier](../prometheus-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
