# IPMI Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-community/ipmi_exporter](https://github.com/prometheus-community/ipmi_exporter) *(legacy alias `soundcloud/ipmi_exporter` redirects here)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `github.com/bougou/go-ipmi v0.9.2`, `kingpin/v2`, `exporter-toolkit/web`) remote and local IPMI/BMC hardware exporter for Prometheus (`main.go`, `config.go`, `collector*.go`, `collector_*_native.go`, `docs/`, `freeipmi/`, `ipmi_local.yml`, `ipmi_local_sudo.yml`, `ipmi_remote.yml`, `docker-compose.yml`, `CHANGELOG.md`, `CONTRIBUTING.md`, `Dockerfile`, `MAINTAINERS.md`, `Makefile`, `NOTICE`, `SECURITY.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **IPMI Exporter** (`prometheus-community/ipmi_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-community/ipmi_exporter` | SPDX `MIT` | release `v1.11.1` | stars `633` | pushed `2026-12-17` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Exporter daemon binary (`main.go`) listening on `:9290` by default via `exporter-toolkit/web`. |
| **TUI** | None | Headless bare-metal hardware metrics exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Infrastructure observability exporter; no bundled IDE extension. |
| **Web** | None | Exposes HTTP `/metrics` and remote multi-target `/ipmi?target=...` endpoint; docs under `docs/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `633` stars, `164` forks, and `40` open issues on `prometheus-community/ipmi_exporter` (`master` branch, HEAD `abeb6c322` committed `2026-12-17`).
* **Verified releases:** Latest **`v1.11.1`** (`2026-12-16`), after `v1.11.0` (`2026-12-16`), `v1.10.1` (`2025-07-11`), and `v1.10.0` (`2025-02-12`).
* **CLI flags (`kingpin`, `main.go`):** `--config.file`, `--freeipmi.path` (default `$PATH`), `--native-ipmi` (experimental Go-native IPMI via `bougou/go-ipmi`), plus `exporter-toolkit/web` listener flags defaulting to `:9290`.
* **Legacy alias:** `soundcloud/ipmi_exporter` redirects to `prometheus-community/ipmi_exporter` (verified `2026-12-29`).
* **Security reporting note:** Ships root **`SECURITY.md`**, `MAINTAINERS.md`, and `NOTICE`; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Dual collector backend:** Runs FreeIPMI subprocesses (`--freeipmi.path`) by default or experimental Go-native IPMI (`--native-ipmi`, `github.com/bougou/go-ipmi v0.9.2`) introduced in `v1.10.0`.
* **Broad hardware collector modules (`collector*.go`):** Covers BMC, BMC watchdog, chassis, DCMI, IPMI sensors, SEL, SEL events, and Supermicro LAN mode (`collector_sm_lan_mode*.go`).
* **Resilient FreeIPMI parsing (`v1.11.0`):** Replaces invalid UTF-8 bytes in FreeIPMI output so one malformed sensor name cannot fail an entire scrape (`#389`).
* **Subprocess timeout bounding (`collector_timeout`, `v1.11.0`):** Optional module setting capping FreeIPMI subprocess runtime (disabled by default).
* **Local vs. remote modes:** Includes reference configs `ipmi_local.yml`, `ipmi_local_sudo.yml`, and `ipmi_remote.yml` for out-of-band BMC scraping.
* **Structured logging (`slog`):** Adopted `slog` in `v1.10.0`, dropping legacy `go-kit/log`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`MIT`** `IPMI Exporter` strictly as an optional external bare-metal BMC **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Prom["Prometheus Server"] --> IPMI["ipmi_exporter (:9290, v1.11.1)"]
    IPMI -->|"FreeIPMI or --native-ipmi"| BMC["Remote / Local BMC (IPMI)"]
    Cfg["ipmi_remote.yml / collector_timeout"] --> IPMI
    IPMI --> Sensors["Chassis / DCMI / Sensors / SEL"]
    Sharbh["Sharbh / srx-verify (Hardware Interop)"] --> IPMI
```

---

## Release Notes and Feature Evolution

* **`v1.11.1` (`2026-12-16`, pushed `2026-12-17`, `633` stars, `MIT`):** Fixed `armv7` container image publishing (`#402`).
* **`v1.11.0` (`2026-12-16`):** Replaced invalid UTF-8 in FreeIPMI output (`#389`) and added optional `collector_timeout` module setting to bound FreeIPMI subprocess runtime (disabled by default).
* **`v1.10.1` (`2025-07-11`):** Fixed panic in native BMC collector (`#267`) and closed leaked native IPMI client handles (`#268`).
* **`v1.10.0` (`2025-02-12`):** Adopted `slog`, added Go-native IPMI (`#237`), BMC URL support (`#219`), and version collector metric (`#240`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `--config.file` referencing `ipmi_local.yml`, `ipmi_local_sudo.yml`, or `ipmi_remote.yml`, plus `docs/`.
* **Key flags:** `--config.file`, `--freeipmi.path`, `--native-ipmi` (experimental), listener defaults `:9290` (`exporter-toolkit/web`).
* **Security scope:** Isolate BMC management VLANs, use read-only IPMI users, restrict sudoers tightly if running `ipmi_local_sudo.yml`, set `collector_timeout` (`v1.11.0`) to prevent hung FreeIPMI subprocesses, protect credential-bearing YAML configs, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless bare-metal exporter.

---

## Developer Workflow Analysis

1. **Provision read-only BMC account:** Create dedicated read-only IPMI credentials on out-of-band management interfaces.
2. **Configure `collector_timeout` (`v1.11.0`):** Bound FreeIPMI subprocess runtime inside `--config.file` YAML modules.
3. **Test backend mode:** Choose battle-tested FreeIPMI or evaluate experimental `--native-ipmi` (`bougou/go-ipmi`).
4. **Archive receipts:** Store `v1.11.1` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `633` stars, `164` forks, and `40` open issues on `prometheus-community/ipmi_exporter` (`MIT`).
* **BMC scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (Go exporter daemon plus optional FreeIPMI subprocesses).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `prometheus-community/ipmi_exporter`.
* **Security governance:** Ships root `SECURITY.md`, `MAINTAINERS.md`, and `NOTICE`.
* **Sudo & BMC credential surface:** `ipmi_local_sudo.yml` relies on `sudo` elevation for local IPMI device access; remote YAML files hold sensitive BMC passwords.
* **Subprocess hang risk:** `collector_timeout` defaults to disabled (`v1.11.0`), so unresponsive BMCs can stall FreeIPMI calls unless configured explicitly.

---

## Architectural Trade-offs and Limitations

* **FreeIPMI subprocesses vs. `--native-ipmi`:** FreeIPMI handles quirky vendor BMCs reliably, while Go-native IPMI eliminates subprocess forks but stays marked experimental.
* **IPMI v2.0 protocol vs. Redfish:** Targets ubiquitous legacy IPMI BMCs rather than newer HTTPS Redfish APIs.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, root `SECURITY.md`, zero advisories. | `collector_timeout` disabled by default. |
| Dual FreeIPMI & Go-native backends; `v1.11.1`. | Legacy IPMI protocol; `ipmi_local_sudo` surface. |

| Opportunities | Threats |
| :--- | :--- |
| UTF-8 sanitization (`v1.11.0`) stabilizes flaky BMCs. | Static BMC credentials inside YAML configs. |
| Eliminates subprocess forks via `--native-ipmi`. | Exposed management VLANs risk host takeover. |

* **Strategic takeaway:** Keep **`MIT`** `IPMI Exporter` strictly as an optional external bare-metal BMC **`Interop`** target with `collector_timeout` enabled and isolated management VLANs (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | ipmi-exporter (`v1.11.1`) | smartctl-exporter | process-exporter (`v0.8.7`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go + FreeIPMI | Go + smartmontools | Go (Exporter) | Pure Rust (`srx-verify`) |
| Primary role | Out-of-band BMC/IPMI | Drive SMART health | Linux `/proc` groups | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** OSS license; teams manage out-of-band BMC networks, read-only hardware credentials, and occasional FreeIPMI updates.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Bare-metal / data-center SRE:** Collects fan, thermal, PSU, watchdog, and SEL hardware alerts from server BMCs (`v1.11.1`).
* **HPC / homelab operator:** Monitors aging IPMI servers remotely over dedicated management VLANs.
* **Switching costs and lock-in:** Low — standard Prometheus metrics format; fleets moving to Redfish can swap exporters per host generation.

---

## STRIDE Threat Model

| Category | Risk in ipmi-exporter (`v1.11.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen BMC credentials in YAML config | Use read-only IPMI users & secret-injected files |
| **Tampering** | Malformed sensor strings or sudo misuse | Run `v1.11.1+` (UTF-8 fix) & minimal sudoers rules |
| **Repudiation** | Unrecorded hardware exporter version | Pin `v1.11.1` digests inside `srx-verify` |
| **Information Disclosure** | Exposed `/metrics` leaks chassis topology | Restrict `:9290` listener & isolate BMC VLAN |
| **Denial of Service** | Hung FreeIPMI subprocess on dead BMC | Configure `collector_timeout` explicitly (`v1.11.0`) |
| **Elevation of Privilege** | Broad `sudo` rule in `ipmi_local_sudo.yml` | Prefer remote read-only BMC or strict sudo allowlist |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Hung FreeIPMI subprocess | Medium | Medium | Missed BMC scrapes | Scrape timeout alerts | Set `collector_timeout` (`v1.11.0`) |
| Invalid UTF-8 sensor name | Medium | Low | Entire host scrape fails | Exporter logs | Upgrade to `v1.11.0+` (`#389`) |
| Native client leak / panic | Medium | Low | Memory leak or restart | Process RSS / restart alert | Upgrade to `v1.10.1+` (`#267`/`#268`) |
| Exposed BMC credentials | High | Low | Out-of-band server control | Secret scan / IAM audit | Rotate & scope read-only IPMI user |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Bare-metal, HPC, and data-center SREs running IPMI-capable server fleets. |
| **Positioning & Messaging** | Official `prometheus-community` exporter for remote and local IPMI/BMC telemetry. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus-community/ipmi_exporter` (`633` stars) and multi-arch containers (`armv7` fixed `v1.11.1`). |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); community-maintained under `prometheus-community`. |
| **Sales Motion & Adoption Loop** | Installed directly for bare-metal thermal, power, and SEL alerting. |
| **Ecosystem, Partnerships & Moats** | Dual FreeIPMI/Go-native backends, broad collector modules, root `SECURITY.md`. |
| **Retention, Expansion & Risks** | Gradual industry transition from IPMI to Redfish and BMC vendor quirks. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave bare-metal exporters external.
* **Verified hardware `Interop`:** Record `v1.11.1` digests inside `srx-verify` (`ADR-0008`).
* **Timeout & secret hygiene:** Enforce `collector_timeout` and secret-isolated BMC credential configs.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes IPMI Exporter Effective Today

* Offers the standard **`MIT`** bare-metal IPMI exporter (`v1.11.1`, `633` stars, `164` forks) with root `SECURITY.md`, FreeIPMI UTF-8 sanitization, `collector_timeout`, experimental Go-native IPMI, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps hardware BMC exporters strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v1.11.1` digests and timeout policy inside `srx-verify`.
* **Peer alignment:** Sits beside `smartctl-exporter`, `systemd-exporter`, and `process-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Leaving subprocess timeouts (`collector_timeout`) disabled against flaky external hardware interfaces.
* Storing plaintext admin BMC credentials in repository-tracked YAML files.
* Embedding hardware-scraping Go binaries inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus-community/ipmi_exporter Repository (MIT)](https://github.com/prometheus-community/ipmi_exporter)
* [ipmi_exporter `v1.11.1` Release Notes](https://github.com/prometheus-community/ipmi_exporter/releases/tag/v1.11.1)
* [ipmi_exporter `v1.11.0` Release Notes](https://github.com/prometheus-community/ipmi_exporter/releases/tag/v1.11.0)
* [ipmi_exporter `SECURITY.md`](https://github.com/prometheus-community/ipmi_exporter/blob/master/SECURITY.md)

---

## Cross-References

* [smartctl Exporter Dossier](../smartctl-exporter/README.md)
* [systemd Exporter Dossier](../systemd-exporter/README.md)
* [Process Exporter Dossier](../process-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
