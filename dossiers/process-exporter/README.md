# Process Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [ncabatoff/process-exporter](https://github.com/ncabatoff/process-exporter)
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.23.0`, `toolchain go1.23.8`) Prometheus exporter that mines Linux `/proc` to report grouped process metrics (`cmd/process-exporter/main.go`, `collector/`, `common.go`, `config/`, `fixtures/`, `packaging/`, `proc/`, `.goreleaser.yml`, `Dockerfile`, `Dockerfile.cloudbuild`, `Makefile`, `README.md`, `cloudbuild.yaml`, `cloudbuild.release.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Process Exporter** (`ncabatoff/process-exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ncabatoff/process-exporter` | SPDX `MIT` | release `v0.8.7` | stars `2176` | pushed `2025-04-21` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Host daemon binary (`cmd/process-exporter/main.go`) exporting Prometheus metrics from Linux `/proc`. |
| **TUI** | None | Headless Prometheus exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | None | Exposes HTTP `/metrics` and optional `net/http/pprof`; docs reside in `README.md`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2176` stars, `327` forks, and `111` open issues on `ncabatoff/process-exporter` (`master` branch, HEAD `e52ab0a1c` committed `2025-04-21`).
* **Verified releases:** Latest **`v0.8.7`** (`2025-04-21`), after `v0.8.6` (`2025-04-21`), `v0.8.5` (`2025-01-10`), and `v0.8.4` (`2024-10-17`) — roughly a **20-month release and push inactivity gap** as of `2026-12-29`.
* **CLI flags (`cmd/process-exporter/main.go`):** `-config.path` (YAML group config), `-procnames` (comma-separated process names), `-namemapping` (regex name remapping pairs), `-children` (default `true`, folds subprocess usage into parent group), plus `exporter-toolkit/web` listener flags.
* **Security reporting note:** No root `SECURITY.md` or `SECURITY_CONTACTS` observed; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Linux `/proc` scraper (`proc/`, `collector/`):** Reads `/proc/<pid>/stat` (where the second field process name truncates at 15 characters) and aggregates CPU, memory, IO, and file descriptor counts per named group.
* **Process group selection (`-config.path` / `-procnames`):** Matches processes via YAML configuration rules or quick CLI flags (`-procnames` and `-namemapping` regex pairs).
* **Subprocess rollup (`-children`, default `true`):** Walks the process tree upward so ungrouped subprocesses report resource consumption under their parent group.
* **Graceful shutdown (`v0.8.6`):** Handles `SIGTERM` and `SIGINT` cleanly (PR `#345`).
* **Web toolkit & profiling (`exporter-toolkit/web`, `net/http/pprof`):** Serves scrape endpoints and imports standard Go profiling handlers.
* **Aging Go toolchain (`go 1.23.0`, `go1.23.8`):** No commits pushed since `2025-04-21`, leaving toolchain security patches behind modern `1.26`/`1.27` baselines.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`MIT`** `Process Exporter` strictly as an optional external Linux host metrics **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Proc["Linux /proc/<pid>/stat"] --> PE["process-exporter (v0.8.7)"]
    Cfg["YAML config / -procnames"] --> PE
    PE --> Group["Grouped Process Metrics (-children=true)"]
    Group --> Prom["Prometheus /metrics"]
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> PE
```

---

## Release Notes and Feature Evolution

* **`v0.8.7` (`2025-04-21`, pushed `2025-04-21`, `2176` stars, `MIT`):** Fixed container image tagging (`e52ab0a`).
* **`v0.8.6` (`2025-04-21`):** Added graceful shutdown on `SIGTERM`/`SIGINT` (PR `#345`), updated `README.md` (`#335`), and updated Go build version to fix CVEs (`#343`).
* **`v0.8.5` (`2025-01-10`) & `v0.8.4` (`2024-10-17`):** Updated Go modules (`#332`) and Go toolchain (`#320`) for detected CVEs.
* **Inactivity window:** No new releases or commits between `2025-04-21` and `2026-12-29` (~20 months).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** YAML file passed to `-config.path`, systemd/package units under `packaging/`, and CLI flags.
* **Key flags:** `-config.path`, `-procnames`, `-namemapping`, `-children` (`true`), plus `exporter-toolkit/web` flags.
* **Security scope:** Avoid exposing `/metrics` or `pprof` endpoints outside private monitoring networks, run with minimum host `/proc` permissions, monitor the ~20-month inactivity gap on `go1.23.8`, pin `v0.8.7` digests, and note **no root `SECURITY.md` or `SECURITY_CONTACTS` observed**.
* **Keybindings:** None; headless Prometheus exporter.

---

## Developer Workflow Analysis

1. **Author group YAML:** Define process selectors matching `/proc/<pid>/stat` or full command lines via `-config.path`.
2. **Deploy host exporter (`v0.8.7`):** Run as a Linux systemd unit or DaemonSet with read-only `/proc` access.
3. **Track scrape cardinality:** Limit `-namemapping` regex groups to prevent unbounded Prometheus time series.
4. **Archive receipts:** Record `v0.8.7` digests and Go `1.23.8` risk note inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2176` stars, `327` forks, and `111` open issues on `ncabatoff/process-exporter` (`MIT`).
* **Scrape CPU / latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (host Go exporter daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `ncabatoff/process-exporter`.
* **Security contact layout:** No root `SECURITY.md` or `SECURITY_CONTACTS` observed in the repository root.
* **~20-month maintenance gap & `go1.23.8`:** Prior releases (`v0.8.4`–`v0.8.6`) shipped Go CVE bumps, but no updates landed after `2025-04-21`.
* **`/proc` visibility & cardinality:** Requires host `/proc` read access (exposing command-line arguments if misconfigured) and accumulates `111` open issues.

---

## Architectural Trade-offs and Limitations

* **Dedicated `/proc` exporter vs. `node_exporter`:** Offers per-process grouping beyond aggregate host stats, at the cost of extra `/proc` scan overhead and series cardinality.
* **Linux-only:** Reads Linux `/proc/<pid>/stat`, providing no macOS or Windows process collection.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, `2176` stars, zero advisories. | ~20-month inactivity gap on Go `1.23.8`. |
| Simple YAML / `-procnames` grouping & `-children`. | No root `SECURITY.md`; `111` open issues. |

| Opportunities | Threats |
| :--- | :--- |
| Fill-in process telemetry beside `node_exporter`. | Unpatched Go stdlib CVEs since `2025-04`. |
| Graceful `SIGTERM`/`SIGINT` shutdown (`v0.8.6`). | High series cardinality from broad regex rules. |

* **Strategic takeaway:** Keep **`MIT`** `Process Exporter` strictly as an optional external legacy Linux **`Interop`** target and rebuild from patched Go toolchains if deployed (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | process-exporter (`v0.8.7`) | ipmi-exporter (`v1.11.1`) | systemd-exporter (`v0.7.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`MIT`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Exporter) | Go (Exporter) | Go (Exporter) | Pure Rust (`srx-verify`) |
| Primary role | Linux `/proc` group metrics | Remote BMC/IPMI metrics | systemd unit metrics | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** OSS license; teams absorb maintenance risk and custom Go rebuilds given the ~20-month upstream pause.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Linux SRE / systems operator:** Tracks per-application CPU, RSS, and IO on bare-metal or VM hosts (`v0.8.7`).
* **Platform engineer:** Monitors legacy services that lack native Prometheus instrumentation.
* **Switching costs and lock-in:** Low — standard Prometheus metrics format; teams can migrate to eBPF/OTel collectors or custom patched builds cleanly.

---

## STRIDE Threat Model

| Category | Risk in process-exporter (`v0.8.7`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthenticated `/metrics` scraping | Enforce TLS/BasicAuth via `exporter-toolkit/web` |
| **Tampering** | Malicious `-config.path` regex rules | Lock config file permissions & validate rules |
| **Repudiation** | Unrecorded host binary version | Pin `v0.8.7` digests inside `srx-verify` |
| **Information Disclosure** | `/proc` cmdlines or `pprof` leak secrets | Isolate scrape port & disable external `pprof` |
| **Denial of Service** | Unbounded label cardinality or slow `/proc` | Constrain `-namemapping` groups strictly |
| **Elevation of Privilege** | Overbroad host container privileges | Mount `/proc` read-only with least privilege |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched `go1.23.8` stdlib CVE | High | High | Host exporter exposure | Binary/SBOM scan | Rebuild with current Go or switch collector |
| Series cardinality explosion | Medium | Medium | Prometheus TSDB pressure | TSDB head series alerts | Tighten `-config.path` regexes |
| 15-char `/proc/stat` truncation | Low | Medium | Misgrouped process names | Dashboard audit | Match full cmdline in YAML |
| Missing `SECURITY.md` | Low | Low | Slower vuln reporting | Policy audit | Monitor upstream GitHub issues |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux SREs and infrastructure teams monitoring legacy processes without native metrics. |
| **Positioning & Messaging** | Minimalist Prometheus exporter mining `/proc` for grouped process resource metrics. |
| **Distribution & Acquisition Channels** | Distributed via `ncabatoff/process-exporter` (`2176` stars), containers, and OS packages. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); independent community repository. |
| **Sales Motion & Adoption Loop** | Installed directly from Prometheus ecosystem guides alongside `node_exporter`. |
| **Ecosystem, Partnerships & Moats** | Large install base and simple YAML / CLI process grouping. |
| **Retention, Expansion & Risks** | ~20-month inactivity gap and competition from modern OTel/eBPF collectors. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave host exporters external.
* **Flag stale toolchains:** Record `v0.8.7` and the Go `1.23.8` inactivity gap inside `srx-verify` (`ADR-0008`).
* **Least-privilege telemetry:** Require read-only `/proc` mounts and restricted scrape listeners.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Process Exporter Effective Today

* Offers a widely deployed **`MIT`** Linux `/proc` exporter (`v0.8.7`, `2176` stars, `327` forks) with simple process grouping, subprocess rollups (`-children`), and graceful shutdown.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps host Go exporters strictly out-of-process (`ADR-0008`).
* **Stale-release visibility:** Flags the ~20-month inactivity window and `go1.23.8` pin inside `srx-verify`.
* **Peer alignment:** Sits beside `systemd-exporter`, `smartctl-exporter`, and `ipmi-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping unmaintained `go1.23.8` binaries into production without automated toolchain patching.
* Exposing `pprof` or `/proc` cmdline-derived labels onto untrusted networks.
* Embedding legacy Go exporters inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [ncabatoff/process-exporter Repository (MIT)](https://github.com/ncabatoff/process-exporter)
* [process-exporter `v0.8.7` Release Notes](https://github.com/ncabatoff/process-exporter/releases/tag/v0.8.7)
* [process-exporter `v0.8.6` Release Notes](https://github.com/ncabatoff/process-exporter/releases/tag/v0.8.6)

---

## Cross-References

* [systemd Exporter Dossier](../systemd-exporter/README.md)
* [IPMI Exporter Dossier](../ipmi-exporter/README.md)
* [smartctl Exporter Dossier](../smartctl-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
