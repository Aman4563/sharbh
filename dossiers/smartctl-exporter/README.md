# SMARTctl Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-community/smartctl_exporter](https://github.com/prometheus-community/smartctl_exporter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Prometheus exporter for disk S.M.A.R.T. health (`main.go`, `metrics.go`, `smartctl.go`, `smartctl_test.go`, `smartctlinfo.go`, `device_filter.go`, `device_filter_test.go`, `gjsonext.go`, `readjson.go`, `systemd/`, `testdata/`, `Dockerfile`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `EXAMPLE.md`, `MAINTAINERS.md`, `SECURITY.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SMARTctl Exporter** (`prometheus-community/smartctl_exporter`, alias `Sheridan/smartctl_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-community/smartctl_exporter` | SPDX `Apache-2.0` | release `v0.15.0` | stars `631` | pushed `2026-12-16` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone Go host daemon (`main.go`, `smartctl.go`, `metrics.go`) invoking local `smartctl` and serving `/metrics`. |
| **TUI** | None | Headless hardware disk-health exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Infrastructure hardware exporter; no bundled IDE extension. |
| **Web** | Minimal | Exposes HTTP `/metrics` endpoint for Prometheus scrapes. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `631` stars, `145` forks, and `62` open issues on `prometheus-community/smartctl_exporter` (`master` branch; former alias `Sheridan/smartctl_exporter`).
* **Verified releases:** `v0.15.0` (`2026-10-07`), `v0.14.0` (`2025-04-22`), `v0.13.0` (`2024-12-21`), `v0.12.0` (`2024-03-03`), and `v0.11.0` (`2023-08-27`), pushed `2026-12-16`.
* **Build & governance files:** Ships `SECURITY.md`, `MAINTAINERS.md`, `EXAMPLE.md`, `VERSION`, `.promu.yml`, `.golangci.yml`, `.yamllint`, `Dockerfile`, `device_filter.go`, `device_filter_test.go`, `gjsonext.go`, `main.go`, `metrics.go`, `readjson.go`, `smartctl.go`, `smartctl_test.go`, `smartctlinfo.go`, `systemd/`, and `testdata/`.
* **Security reporting note:** Root **`SECURITY.md` present**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **`smartctl` JSON runner (`smartctl.go`, `readjson.go`, `smartctlinfo.go`):** Invokes external `smartctl --json` probes against physical block devices and parses structured health attributes.
* **Metric translation (`metrics.go`, `gjsonext.go`):** Converts ATA, NVMe, and SCSI S.M.A.R.T. attributes into typed Prometheus series.
* **Device filtering (`device_filter.go`, `device_filter_test.go`):** Applies include/exclude regex filters so operators monitor intended drives only.
* **Host service packaging (`systemd/`, `Dockerfile`):** Deploys either as a native systemd unit or privileged hardware-access container.
* **Fixture tests (`smartctl_test.go`, `testdata/`, `EXAMPLE.md`):** Tests JSON parsing against captured drive outputs across vendors.
* **Prometheus release tooling (`.promu.yml`, `VERSION`, `.golangci.yml`, `.yamllint`):** Matches standard `prometheus-community` CI and packaging pipelines.
* **Renamed legacy alias (`Sheridan/smartctl_exporter`):** Redirects cleanly to `prometheus-community/smartctl_exporter`.
* **Annual/semi-annual cadence (`v0.15.0`, `v0.14.0`, `v0.13.0`, `v0.12.0`, `v0.11.0`):** Active pushes landed `2026-12-16` with `62` open issues.
* **Privilege caveat:** Direct drive SMART queries require elevated host device permissions (`CAP_SYS_RAWIO` / root or privileged device mounts).
* **Complements `prometheus`, `node-exporter`, `statsd-exporter`, & `redis-exporter`:** Extends bare-metal node monitoring with predictive disk-failure telemetry.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `SMARTctl Exporter` strictly as an optional bare-metal observability **`Interop`** daemon (`ADR-0008`).

```mermaid
flowchart LR
    Drives["Physical NVMe and SATA Drives"] --> SC["smartctl Binary"]
    SC --> Exp["smartctl_exporter (v0.15.0)"]
    Prom["prometheus Scraper"] --> Exp
    Node["node-exporter Host Metrics"] --> Prom
    Sharbh["Sharbh / srx-verify (Host Interop)"] --> Exp
```

---

## Release Notes and Feature Evolution

* **`v0.15.0` (`2026-10-07`, pushed `2026-12-16`, `631` stars, `Apache-2.0`):** Latest minor release after `v0.14.0` (`2025-04-22`), `v0.13.0` (`2024-12-21`), `v0.12.0` (`2024-03-03`), and `v0.11.0` (`2023-08-27`).
* **Steady hardware maintenance:** Regular updates supporting newer NVMe/SATA `smartctl` JSON schemas, pushed `2026-12-16`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags in `main.go`, device filters (`device_filter.go`), `systemd/` unit overrides, and `EXAMPLE.md`.
* **Security scope:** Restrict `/metrics` to internal monitoring networks, grant only required device capabilities instead of full `--privileged` mode where supported, avoid waking spun-down standby drives unnecessarily, pin `v0.15.0`, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless host daemon.

---

## Developer Workflow Analysis

1. **Install pinned binary (`v0.15.0`):** Verify `smartctl` compatibility on target bare-metal hosts.
2. **Filter target drives (`device_filter.go`):** Exclude virtual or standby disks from periodic polling.
3. **Restrict host privileges:** Bind minimal capabilities via `systemd/` hardening or scoped device mounts.
4. **Archive receipts:** Store `v0.15.0` digests and scrape rules inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `631` stars, `145` forks, and `62` open issues on `prometheus-community/smartctl_exporter` (`Apache-2.0`).
* **Poll latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go host daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `prometheus-community/smartctl_exporter`.
* **Root `SECURITY.md` present:** Official Prometheus community reporting channel available.
* **Elevated device privilege requirement:** Querying raw SMART registers requires root/raw-I/O host capabilities and invokes external `smartctl`.
* **Hardware edge cases (`62` open issues):** Diverse RAID controllers and NVMe firmware variations drive ongoing parser bug reports.

---

## Architectural Trade-offs and Limitations

* **Dedicated `smartctl_exporter` vs. `node-exporter` textfile scripts:** Gives structured Prometheus metrics and JSON parsing directly, adding an elevated daemon wrapping external `smartctl` (`v0.15.0`).
* **Go daemon vs. pure Rust:** Standard Prometheus community tool, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps bare-metal host exporters out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `SECURITY.md`, zero advisories. | Needs elevated raw-I/O host privileges. |
| Structured NVMe/SATA/SCSI JSON parsing. | Wraps external `smartctl`; `62` open issues. |

| Opportunities | Threats |
| :--- | :--- |
| Natural companion to `node-exporter`. | Cloud VMs hide physical SMART telemetry. |
| Active commits pushed `2026-12-16`. | Diverse RAID firmware quirks add toil. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `SMARTctl Exporter` strictly as an optional external bare-metal disk-health **`Interop`** daemon with scoped capabilities (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | smartctl_exporter (`v0.15.0`) | node-exporter | statsd_exporter (`v0.31.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go + `smartctl` | Go (Daemon) | Go (Bridge) | Pure Rust (`srx-verify`) |
| Primary role | Disk SMART health | OS host metrics | StatsD bridge | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage bare-metal capability hardening and disk-poll intervals.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Collects fleet-wide NVMe wear and SATA error metrics on bare-metal Kubernetes nodes (`v0.15.0`).
* **SRE / operator:** Receives early warnings on reallocated sectors and drive temperature spikes before failures hit.
* **Developer:** Diagnoses local lab or homelab storage degradation inside Prometheus dashboards.
* **Switching costs and lock-in:** Low — standard Prometheus metrics over standard `smartctl` output.

---

## STRIDE Threat Model

| Category | Risk in smartctl_exporter (`v0.15.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue binary substitutes `smartctl` | Pin absolute system path & root permissions |
| **Tampering** | Malicious filter flags alter checks | Review `systemd/` & DaemonSet specs in GitOps |
| **Repudiation** | Missing audit of exporter version | Record `v0.15.0` digests inside `srx-verify` |
| **Information Disclosure** | Drive serials leaked on `/metrics` | Restrict `/metrics` to internal scrape network |
| **Denial of Service** | Frequent polls degrade slow drives | Set sane scrape & cache intervals |
| **Elevation of Privilege** | Full `--privileged` container used | Scope device mounts & minimal capabilities |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Missing host capability | Medium | Medium | Empty drive metrics | Absent-series alert | Add `CAP_SYS_RAWIO` / device path |
| Firmware JSON quirk | Medium | Medium | Parser errors | Exporter error log | Add fixture & update `v0.15.0` |
| Excessive poll load | Low | Medium | Disk latency bump | I/O latency alert | Lengthen `smartctl` cache interval |
| Exposed `/metrics` port | Low | Low | Hardware inventory leak | Network audit | Bind internal monitoring subnet |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SREs, homelabbers, and bare-metal platform teams monitoring physical disk health. |
| **Positioning & Messaging** | Official Prometheus community exporter exposing `smartctl` drive health metrics. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus-community/smartctl_exporter` (`631` stars) and `.promu.yml` releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Prometheus community project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption alongside `node-exporter` and `prometheus`. |
| **Ecosystem, Partnerships & Moats** | `SECURITY.md`, `testdata/`, `systemd/`, zero advisories. |
| **Retention, Expansion & Risks** | Cloud-only environments lack raw SMART access; firmware quirks drive `62` issues. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave host hardware exporters external.
* **Verified host `Interop`:** Record `v0.15.0` digests inside `srx-verify` (`ADR-0008`).
* **Least-privilege devices:** Avoid unrestricted `--privileged` deployments when collecting drive telemetry.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes SMARTctl Exporter Effective Today

* Provides the standard **`Apache-2.0`** Prometheus SMART disk exporter (`v0.15.0`, `631` stars, `145` forks, `62` issues) with `SECURITY.md`, `device_filter.go`, `systemd/`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go host hardware daemons strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.15.0` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `prometheus`, `node-exporter`, `statsd-exporter`, and `redis-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Granting full `--privileged` host access for read-only telemetry collectors.
* Invoking external system binaries without pinned absolute paths.
* Embedding hardware-specific Go daemons inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus-community/smartctl_exporter Repository (Apache-2.0)](https://github.com/prometheus-community/smartctl_exporter)
* [smartctl_exporter `v0.15.0` Release Notes](https://github.com/prometheus-community/smartctl_exporter/releases/tag/v0.15.0)
* [smartctl_exporter `SECURITY.md`](https://github.com/prometheus-community/smartctl_exporter/blob/master/SECURITY.md)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [Node Exporter Dossier](../node-exporter/README.md)
* [StatsD Exporter Dossier](../statsd-exporter/README.md)
* [Redis Exporter Dossier](../redis-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
