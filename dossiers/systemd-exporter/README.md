# systemd Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-community/systemd_exporter](https://github.com/prometheus-community/systemd_exporter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Prometheus exporter for systemd unit metrics (`systemd/`, `examples/`, `main.go`, `test_image.sh`, `Dockerfile`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `Makefile`, `Makefile.common`, `MAINTAINERS.md`, `SECURITY.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **systemd Exporter** (`prometheus-community/systemd_exporter`, alias `povilasv/systemd_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-community/systemd_exporter` | SPDX `Apache-2.0` | release `v0.7.0` | stars `422` | pushed `2026-12-17` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone Go host daemon (`main.go`, `systemd/`) querying D-Bus systemd status and serving `/metrics`. |
| **TUI** | None | Headless Linux service-health exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Host observability exporter; no bundled IDE extension. |
| **Web** | Minimal | Exposes HTTP `/metrics` endpoint for Prometheus scraping. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `422` stars, `59` forks, and `29` open issues on `prometheus-community/systemd_exporter` (`main` branch; former alias `povilasv/systemd_exporter`).
* **Verified releases:** `v0.7.0` (`2025-03-14`), `v0.6.0` (`2023-10-30`), `v0.5.0` (`2022-07-20`), `v0.4.0` (`2020-04-21`), and `v0.3.0` (`2020-03-28`), pushed `2026-12-17`.
* **Maintenance cadence note:** **~21-month release tag gap since `v0.7.0` (`2025-03-14`)**, though repository pushes continued through `2026-12-17`.
* **Build & governance files:** Ships `SECURITY.md`, `MAINTAINERS.md`, `VERSION`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `Dockerfile`, `Makefile`, `Makefile.common`, `examples/`, `main.go`, `systemd/`, and `test_image.sh`.
* **Security reporting note:** Root **`SECURITY.md` present**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **D-Bus systemd collector (`systemd/`):** Connects to the host systemd D-Bus socket to export unit state, restart counts, memory, and file-descriptor metrics.
* **Entrypoint & flag filtering (`main.go`):** Configures unit include/exclude regexes, optional collectors, and HTTP scrape listeners.
* **Container & unit examples (`examples/`, `Dockerfile`, `test_image.sh`):** Provides sample deployment manifests and container smoke checks.
* **Standard Prometheus pipeline (`.promu.yml`, `Makefile`, `Makefile.common`, `VERSION`):** Matches upstream `prometheus-community` build tooling.
* **Quality gates (`.golangci.yml`, `.yamllint`):** Enforces Go linting and YAML checks across commits.
* **Governance & security (`MAINTAINERS.md`, `SECURITY.md`):** Official Prometheus community ownership and vulnerability disclosure policy.
* **Renamed legacy alias (`povilasv/systemd_exporter`):** Redirects cleanly to `prometheus-community/systemd_exporter`.
* **Slow release tag cadence (`v0.7.0` on `2025-03-14`):** ~`21` months since the latest release tag despite commits on `2026-12-17`.
* **Complements `prometheus`, `node-exporter`, & `smartctl-exporter`:** Extends Linux host monitoring alongside `node-exporter` (which also offers a built-in basic systemd collector).
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `systemd Exporter` strictly as an optional Linux host observability **`Interop`** daemon (`ADR-0008`).

```mermaid
flowchart LR
    DBus["Host systemd D-Bus Socket"] --> Exp["systemd_exporter (v0.7.0)"]
    Prom["prometheus Scraper"] --> Exp
    Node["node-exporter Host Metrics"] --> Prom
    Sharbh["Sharbh / srx-verify (Host Interop)"] --> Exp
```

---

## Release Notes and Feature Evolution

* **`v0.7.0` (`2025-03-14`, pushed `2026-12-17`, `422` stars, `Apache-2.0`):** Latest release tag after `v0.6.0` (`2023-10-30`), `v0.5.0` (`2022-07-20`), `v0.4.0` (`2020-04-21`), and `v0.3.0` (`2020-03-28`).
* **~21-month release tag gap:** Dependency updates landed through `2026-12-17`, while tagged releases remain at `v0.7.0`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Flags in `main.go`, `examples/`, unit regex filters, and `.promu.yml`.
* **Security scope:** Restrict D-Bus socket access to read-only queries, filter exported units with tight allowlists to prevent cardinality spikes and unit-name disclosure, monitor the **~21-month release tag gap since `v0.7.0`**, restrict `/metrics` to internal scrape networks, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless host daemon.

---

## Developer Workflow Analysis

1. **Check overlap with `node-exporter`:** Confirm whether `node-exporter`'s built-in systemd collector suffices before adding another daemon.
2. **Scope unit allowlists:** Filter transient scope/slice units to control cardinality.
3. **Lock down D-Bus & `/metrics`:** Run as a restricted non-root monitoring user on internal scrape interfaces.
4. **Archive receipts:** Record `v0.7.0` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `422` stars, `59` forks, and `29` open issues on `prometheus-community/systemd_exporter` (`Apache-2.0`).
* **Scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go host daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `prometheus-community/systemd_exporter`.
* **Root `SECURITY.md` present:** Official Prometheus community reporting channel available.
* **~21-month release tag gap:** Prebuilt `v0.7.0` binaries lag behind newer Go dependency commits merged on `main`.
* **Host D-Bus exposure:** Mounting the host systemd D-Bus socket inside containers requires strict read-only policy and isolation.

---

## Architectural Trade-offs and Limitations

* **Standalone `systemd_exporter` vs. `node-exporter` collector:** Offers richer per-unit restart/task/FD metrics, adding a second Linux host daemon with a `21`-month tag gap (`v0.7.0`).
* **Go daemon vs. pure Rust:** Standard Prometheus community tool, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps host exporters out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `SECURITY.md`, zero advisories. | **~21-month tag gap** (`v0.7.0`, `2025-03-14`). |
| Detailed unit restart/FD/memory metrics. | Overlaps with `node-exporter`; D-Bus mount risk. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `node-exporter` & `smartctl-exporter`. | Users stick with `node-exporter` built-in flag. |
| Active commits pushed `2026-12-17`. | Stale tags leave Go deps unrefreshed. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `systemd Exporter` strictly as an optional external Linux host **`Interop`** daemon with scoped D-Bus access (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | systemd_exporter (`v0.7.0`) | node-exporter | smartctl_exporter (`v0.15.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Daemon) | Go (Daemon) | Go + `smartctl` | Pure Rust (`srx-verify`) |
| Primary role | systemd unit stats | OS host metrics | Disk SMART health | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams weigh extra daemon upkeep and `v0.7.0` release lag against `node-exporter`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Monitors granular systemd service restart counts and socket states across Linux fleets (`v0.7.0`).
* **SRE / operator:** Alerts quickly on crash-looping host daemons before workloads degrade.
* **Developer:** Tracks custom service unit health during bare-metal or VM staging runs.
* **Switching costs and lock-in:** Low — standard Prometheus metrics format.

---

## STRIDE Threat Model

| Category | Risk in systemd_exporter (`v0.7.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue container mounts alternate socket | Pin host systemd socket read-only |
| **Tampering** | Unscoped D-Bus allows unit control | Restrict D-Bus policy to read-only methods |
| **Repudiation** | Missing audit of exporter version | Store `v0.7.0` digest inside `srx-verify` |
| **Information Disclosure** | Full unit inventory leaked on `/metrics` | Filter unit names & isolate scrape network |
| **Denial of Service** | Transient units spike metric cardinality | Apply explicit include/exclude regexes |
| **Elevation of Privilege** | Privileged container escapes via host mount | Prefer native non-root systemd host unit |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stale Go deps in `v0.7.0` | Medium | Medium | Local daemon vuln window | SBOM / vuln scan | Rebuild from HEAD or use `node-exporter` |
| Transient unit cardinality | Medium | Medium | TSDB memory growth | Series count alert | Tighten unit include regex |
| D-Bus disconnect | Low | Low | Missing unit stats | `up == 0` alert | Restart exporter & check socket |
| Exposed `/metrics` port | Low | Low | Service inventory leak | Network audit | Bind internal monitoring interface |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux SREs and bare-metal platform teams tracking granular systemd unit telemetry. |
| **Positioning & Messaging** | Official Prometheus community exporter exposing rich systemd metrics via D-Bus. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus-community/systemd_exporter` (`422` stars) and `.promu.yml` releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Prometheus community project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from `node-exporter` users wanting deeper unit metrics. |
| **Ecosystem, Partnerships & Moats** | `SECURITY.md`, `MAINTAINERS.md`, zero advisories. |
| **Retention, Expansion & Risks** | **~21-month release tag gap** and overlap with `node-exporter`. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave host exporters external.
* **Freshness-aware `Interop`:** Flag the `v0.7.0` release gap inside `srx-verify` (`ADR-0008`).
* **Least-privilege host telemetry:** Prefer read-only host units over privileged D-Bus containers.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes systemd Exporter Effective Today

* Offers a focused **`Apache-2.0`** Prometheus systemd exporter (`v0.7.0`, `422` stars, `59` forks, `29` issues) with `SECURITY.md`, active December `2026` pushes, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go host daemons strictly out-of-process (`ADR-0008`).
* **Release receipts:** Flags `v0.7.0` tag age inside `srx-verify`.
* **Peer alignment:** Sits beside `prometheus`, `node-exporter`, and `smartctl-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on release tags lagging ~`21` months behind active dependency commits.
* Mounting writable host D-Bus sockets inside unisolated containers.
* Embedding Go host daemons inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus-community/systemd_exporter Repository (Apache-2.0)](https://github.com/prometheus-community/systemd_exporter)
* [systemd_exporter `v0.7.0` Release Notes](https://github.com/prometheus-community/systemd_exporter/releases/tag/v0.7.0)
* [systemd_exporter `SECURITY.md`](https://github.com/prometheus-community/systemd_exporter/blob/main/SECURITY.md)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [Node Exporter Dossier](../node-exporter/README.md)
* [SMARTctl Exporter Dossier](../smartctl-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
