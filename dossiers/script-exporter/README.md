# Script Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [ricoberger/script_exporter](https://github.com/ricoberger/script_exporter)
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.27.4`, `goccy/go-yaml v1.19.2`, `influxdata/telegraf v1.40.4`, `client_golang v1.25.0`, `kingpin/v2`) Prometheus exporter executing configured scripts to collect exit status, duration, or output metrics (`cmd/`, `config/`, `discovery/`, `prober/`, `charts/`, `docker-compose.yaml`, `prometheus.yaml`, `script_exporter.alloy`, `scripts.yaml`, `Dockerfile`, `LICENSE`, `Makefile`, `README.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Script Exporter** (`ricoberger/script_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ricoberger/script_exporter` | SPDX `MIT` | release `v3.3.2` | stars `465` | pushed `2026-12-23` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Host/container daemon executing configured scripts on Prometheus scrapes; deployed via `charts/` or `docker-compose.yaml`. |
| **TUI** | None | Headless script-based Prometheus exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | None | Exposes HTTP probe, metrics, and discovery endpoints (IPv6 support fixed `v3.3.2`); docs in `README.md`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `465` stars, `92` forks, and **`0` open issues** on `ricoberger/script_exporter` (`main` branch, HEAD `92ffea3e1` committed `2026-12-23`).
* **Verified releases:** Latest **`v3.3.2`** (`2026-12-23`), after `v3.3.1` (`2026-12-01`), `v3.3.0` (`2026-09-13`), and `v3.2.1` (`2026-07-31`).
* **Bundled configs & integrations:** Ships `scripts.yaml`, `prometheus.yaml`, `script_exporter.alloy` (Grafana Alloy example), `docker-compose.yaml`, and Helm charts (`charts/`).
* **Security reporting note:** No root `SECURITY.md` or `SECURITY_CONTACTS` observed; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Script execution prober (`cmd/`, `prober/`, `config/`):** Runs configured commands from `scripts.yaml` on scrape and exports exit status, duration, and parsed stdout metrics.
* **Multi-format parsing (`influxdata/telegraf v1.40.4`, `client_golang v1.25.0`):** Supports Prometheus exposition output alongside Telegraf/Influx-style output parsing.
* **Target discovery handler (`discovery/`):** Exposes discovery helpers (IPv6 host handling added in `v3.3.2`).
* **Kubernetes Helm packaging (`charts/`):** Publishes versioned Helm charts with `topologySpreadConstraints` support (`v3.3.2` PR `#272`).
* **Grafana Alloy example (`script_exporter.alloy`):** Demonstrates pairing script probing with modern OpenTelemetry/Prometheus collectors.
* **Active `2026` maintenance (`go 1.27.4`, `0` open issues):** Frequent Dependabot bumps keeping Go and Alpine (`3.24.2` in `v3.3.1`) current.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust with sandboxed execution (`srx-sandbox`) and classifies **`MIT`** `Script Exporter` strictly as an optional external custom-probe **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Prom["Prometheus / Alloy"] --> SE["script_exporter (v3.3.2)"]
    Cfg["scripts.yaml (read-only mount)"] --> SE
    SE -->|"Executes sandboxed command"| Script["Custom Probe Script"]
    Script -->|"Exit code / stdout"| SE
    SE --> Metrics["Prometheus / Telegraf Metrics"]
    Sharbh["Sharbh / srx-sandbox (Probe Interop)"] --> SE
```

---

## Release Notes and Feature Evolution

* **`v3.3.2` (`2026-12-23`, pushed `2026-12-23`, `465` stars, `MIT`):** Applied `topologySpreadConstraints` to Helm chart deployments (`#272`) and handled IPv6 hosts in the discovery handler.
* **`v3.3.1` (`2026-12-01`):** Updated Go dependencies (`#266`) and bumped Alpine base image from `3.24.1` to `3.24.2`.
* **`v3.3.0` (`2026-09-13`) & `v3.2.1` (`2026-07-31`):** Added Helm chart CI publishing and routine Go/Alpine security bumps.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `scripts.yaml`, `charts/`, `prometheus.yaml`, `script_exporter.alloy`, and `docker-compose.yaml`.
* **Security scope:** Mount `scripts.yaml` and script directories strictly read-only, sanitize any scrape-supplied parameters against shell injection, run inside isolated least-privilege sandboxes, restrict HTTP listener access to trusted scrapers, pin `v3.3.2` digests, and note **no root `SECURITY.md` or `SECURITY_CONTACTS` observed**.
* **Keybindings:** None; headless Go exporter.

---

## Developer Workflow Analysis

1. **Write minimal probe scripts:** Keep scripts deterministic, non-interactive, and fast with explicit timeouts.
2. **Mount `scripts.yaml` read-only:** Never allow untrusted callers or writable paths to modify executed scripts.
3. **Restrict HTTP listener:** Allow scrapes solely from trusted Prometheus or Alloy collectors (`script_exporter.alloy`).
4. **Archive receipts:** Store `v3.3.2` digests and script review checksums inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `465` stars, `92` forks, and `0` open issues on `ricoberger/script_exporter` (`MIT`).
* **Script execution overhead:** `Unmeasured` inside the Sharbh benchmark harness (varies by configured script).
* **Idle RSS:** `Unmeasured` (Go exporter daemon plus child processes).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `ricoberger/script_exporter`.
* **Security contact layout:** No root `SECURITY.md` or `SECURITY_CONTACTS` observed in the repository root.
* **Command-execution blast radius:** By design, the exporter spawns OS commands on HTTP requests — misconfigured parameter passing or writable `scripts.yaml` files create severe RCE risk.
* **Subprocess DoS risk:** Slow or unthrottled scripts triggered concurrently by scrapers can exhaust CPU, memory, or file descriptors.

---

## Architectural Trade-offs and Limitations

* **Script exporter vs. dedicated native exporters:** Extremely flexible for one-off checks without compiling Go/Rust binaries, while trading away type safety, low per-scrape fork overhead, and narrow security boundaries.
* **Child-process isolation:** Unlike Sharbh's sandboxed `srx-sandbox` runner, deployments must enforce container/OS isolation around configured scripts manually.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, `0` open issues, Go `1.27.4`, `v3.3.2`. | Inherent OS command-execution risk (RCE). |
| Helm chart, Alloy example, Alpine `3.24.2` updates. | No root `SECURITY.md`; fork-per-scrape overhead. |

| Opportunities | Threats |
| :--- | :--- |
| Replaces ad-hoc cron textfile collectors quickly. | Unsanitized query params inject shell commands. |
| Supports IPv6 discovery & Telegraf output parsing. | Concurrent scrapes spawn fork storms. |

* **Strategic takeaway:** Keep **`MIT`** `Script Exporter` strictly as an optional external custom-probe **`Interop`** target behind read-only configs and strict sandboxing (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | script_exporter (`v3.3.2`) | sql_exporter (`0.25.1`) | ipmi_exporter (`v1.11.1`) | Sharbh Core (`srx-sandbox`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`MIT`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Script Runner) | Go (SQL Exporter) | Go + FreeIPMI | Pure Rust (`srx-sandbox`) |
| Primary role | Arbitrary script probes | Custom SQL queries | BMC/IPMI metrics | Sandboxed agent execution |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** OSS license; teams bear security review and sandboxing costs for every shell script executed by the exporter.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Bridges bespoke operational checks into Prometheus or Grafana Alloy without writing a custom exporter (`v3.3.2`).
* **SRE / operator:** Tracks exit statuses, run durations, and Telegraf-compatible script outputs via Helm-managed probes.
* **Developer:** Ships quick prototype health checks while planning proper native instrumentation later.
* **Switching costs and lock-in:** Low — simple YAML and Prometheus exposition format keep migration friction low; main churn triggers are command-execution security reviews and high fork overhead at scale.

---

## STRIDE Threat Model

| Category | Risk in script_exporter (`v3.3.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthorized HTTP caller triggers probes | Restrict listener via mTLS / NetworkPolicy |
| **Tampering** | Writable `scripts.yaml` or shell injection | Mount scripts read-only & forbid untrusted args |
| **Repudiation** | Unaudited ad-hoc script edits | Track script checksums & `v3.3.2` digests in `srx-verify` |
| **Information Disclosure** | Script stdout/stderr leaks host secrets | Strip secrets from env & restrict `/metrics` |
| **Denial of Service** | Slow scripts fork-bomb exporter | Enforce strict timeouts & scrape concurrency caps |
| **Elevation of Privilege** | Exporter runs scripts as root | Run non-root inside minimal sandboxed container |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Shell injection via params | Critical | Low | Remote code execution | Security config review | Remove shell interpolation; allowlist args |
| Slow script fork storm | High | Medium | Host CPU/PID exhaustion | Container CPU/PID alerts | Enforce timeouts & concurrency caps |
| Bad Helm chart spread | Low | Low | Uneven pod placement | K8s pod schedule audit | Use `v3.3.2+` (`topologySpreadConstraints`) |
| Missing `SECURITY.md` | Low | Low | Slower vuln reporting | Policy audit | Monitor upstream GitHub releases |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SREs and platform engineers exposing custom script checks in Prometheus or Alloy. |
| **Positioning & Messaging** | Actively maintained Go script-execution exporter with Helm, discovery, and Telegraf support. |
| **Distribution & Acquisition Channels** | Distributed via `ricoberger/script_exporter` (`465` stars), Helm charts, and containers. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); independent open-source project. |
| **Sales Motion & Adoption Loop** | Adopted quickly when custom checks do not justify maintaining a dedicated exporter. |
| **Ecosystem, Partnerships & Moats** | `0` open issues, Go `1.27.4`, fast Dependabot hygiene, Grafana Alloy examples. |
| **Retention, Expansion & Risks** | Security friction around arbitrary script execution in regulated enterprises. |

### Sharbh Counter-GTM Playbook

* **Sandboxed by default:** Sharbh executes untrusted/agent commands strictly inside `srx-sandbox` with secrets kept outside child processes.
* **Verified probe `Interop`:** Record `v3.3.2` digests and read-only config assertions inside `srx-verify` (`ADR-0008`).
* **Least-privilege configs:** Reject root execution or writable `scripts.yaml` mounts during review.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Script Exporter Effective Today

* Offers a crisp, actively maintained **`MIT`** script exporter (`v3.3.2`, `465` stars, `92` forks, `0` open issues) with Go `1.27.4`, IPv6 discovery, Telegraf parsing, Helm charts, and Grafana Alloy examples.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps HTTP-triggered script runners strictly out-of-process (`ADR-0008`).
* **Stronger isolation model:** Sharbh's `srx-sandbox` isolates child execution and keeps secrets outside child processes by default.
* **Peer alignment:** Sits beside `alloy`, `sql-exporter`, and `ipmi-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing HTTP endpoints capable of spawning arbitrary shell commands with untrusted inputs.
* Shipping script-execution utilities without a root `SECURITY.md` or `SECURITY_CONTACTS` file.
* Embedding Go command-runner daemons inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [ricoberger/script_exporter Repository (MIT)](https://github.com/ricoberger/script_exporter)
* [script_exporter `v3.3.2` Release Notes](https://github.com/ricoberger/script_exporter/releases/tag/v3.3.2)
* [script_exporter `v3.3.1` Release Notes](https://github.com/ricoberger/script_exporter/releases/tag/v3.3.1)

---

## Cross-References

* [Grafana Alloy Dossier](../alloy/README.md)
* [SQL Exporter Dossier](../sql-exporter/README.md)
* [IPMI Exporter Dossier](../ipmi-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
