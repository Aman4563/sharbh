# Amazon ECS Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-community/ecs_exporter](https://github.com/prometheus-community/ecs_exporter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `prometheus/exporter-toolkit v0.21.0`, `prometheus/client_golang v1.25.0`, `aws/amazon-ecs-agent/ecs-agent`, `docker/docker v27.5.1+incompatible`, `alecthomas/kingpin/v2`) sidecar Prometheus exporter for Amazon ECS (`main.go`, `ecscollector/`, `ecsmetadata/`, `tools/`, `Dockerfile`, `Makefile`, `SECURITY.md`, `CHANGELOG.md`, `MAINTAINERS.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Amazon ECS Exporter** (`prometheus-community/ecs_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-community/ecs_exporter` | SPDX `Apache-2.0` | release `v0.7.1` | stars `101` | pushed `2026-12-16` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Headless Amazon ECS task sidecar binary (`main.go`, `quay.io/prometheuscommunity/ecs-exporter`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | AWS ECS sidecar exporter; no bundled IDE extension. |
| **Web** | Partial | Exposes `:9779/metrics` and `:9779/health` via `prometheus/exporter-toolkit/bootstrap`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `101` stars, `26` forks, `3` open issues, and `2` open PRs on `prometheus-community/ecs_exporter` (`main` branch, HEAD `4d3f44e300` committed `2026-12-16`).
* **Verified releases:** Latest **`v0.7.1`** (`2026-12-16`), after `v0.7.0` (`2026-12-16`), `v0.6.0` (`2026-10-03`), and `v0.5.0` (`2026-09-30`).
* **Runtime defaults (`main.go`):** Uses `exporter-toolkit/bootstrap` defaulting to `:9779/metrics` with `MaxRequestsInFlight` support and a `/health` endpoint returning `200 ok`; reads ECS task metadata endpoint v4 URL from environment (`ecsmetadata.NewClientFromEnvironment`).
* **Security reporting note:** Ships **`SECURITY.md`**; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200). `v0.7.1` explicitly shipped Go `1.27.3`–`1.27.5` security fixes including eMudhra intermediate CA distrust (`#205`).

---

## Core Concepts and Technical Mechanisms

* **ECS task metadata v4 sidecar (`ecsmetadata/`, `ecscollector/`):** Runs inside each Amazon ECS or Fargate task definition and scrapes task-local metadata endpoint v4 for infrastructure telemetry.
* **Expanded CPU, memory, and clock metrics (`v0.5.0`, `v0.7.0`):** Exports cgroups v2 memory metrics, `ecs_container_cpu_user_seconds_total`, `ecs_container_cpu_kernel_seconds_total`, `ecs_task_clock_error_bound_seconds`, `ecs_task_clock_reference_timestamp_seconds`, and `ecs_task_clock_synchronized`.
* **ECS Managed Instances support (`v0.5.0`):** Extends metadata parsing beyond classic Fargate/EC2 tasks (`#181`).
* **Embeddable exporter convention (`v0.6.0`):** Refactored to follow the `prometheus-opentelemetry-collector` embeddable-exporter convention.
* **Explicit scrape error propagation (`v0.5.0`):** Returns HTTP `500` from `/metrics` when ECS metadata requests fail (`#111`) instead of serving partial empty payloads.
* **Toolkit bootstrap (`exporter-toolkit/bootstrap v0.21.0`):** Provides standardized TLS, basic auth, structured logging, and `versioncollector` metrics.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Amazon ECS Exporter` strictly as an optional external AWS sidecar telemetry **`Interop`** exporter (`ADR-0008`).

```mermaid
flowchart LR
    Meta["ECS Task Metadata v4 Endpoint"] --> ECS["ecs_exporter Sidecar (v0.7.1)"]
    ECS -->|":9779/metrics"| AMP["Prometheus / AMP Collector"]
    ECS -->|":9779/health"| Probe["Task Health Check"]
    Sharbh["Sharbh / srx-verify (AWS Interop)"] --> ECS
```

---

## Release Notes and Feature Evolution

* **`v0.7.1` (`2026-12-16`, `101` stars, `Apache-2.0`):** Security release picking up Go `1.27.3`, `1.27.4`, and `1.27.5` fixes including eMudhra intermediate CA distrust (`#205`).
* **`v0.7.0` (`2026-12-16`):** Added user/kernel CPU counters and task clock synchronization metrics (`#191`).
* **`v0.6.0` (`2026-10-03`):** Adopted the embeddable-exporter convention for Prometheus/OTel collector integration.
* **`v0.5.0` (`2026-09-30`):** Added container memory metrics, cgroups v2 support (`#175`, `#179`), ECS Managed Instances (`#181`), and HTTP `500` on ECS API failures (`#111`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** ECS task definition container spec (port `tcp/9779`), ECS metadata v4 environment variable, and `exporter-toolkit/bootstrap` web/TLS flags.
* **Key endpoints:** `:9779/metrics` (Prometheus/OpenMetrics exposition) and `:9779/health` (`200 ok`).
* **Security scope:** Keep port `9779` restricted to task/VPC scrapers (never public security groups), enable TLS/basic-auth via `exporter-toolkit` if traversing networks, pin `v0.7.1` digests for the eMudhra CA fix, and follow `SECURITY.md`.
* **Keybindings:** None; headless ECS task sidecar.

---

## Developer Workflow Analysis

1. **Add sidecar container:** Add `quay.io/prometheuscommunity/ecs-exporter:v0.7.1` exposing `tcp/9779` to the ECS/Fargate task definition.
2. **Restrict scraper access:** Limit security-group ingress on `9779` to Prometheus or AWS Managed Service for Prometheus (AMP) collectors.
3. **Monitor task clock and CPU:** Alert on `ecs_task_clock_synchronized`, CPU user/kernel split, and cgroups v2 memory metrics.
4. **Archive receipts:** Record `v0.7.1` digests and task definition revisions inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `101` stars, `26` forks, `3` open issues, and `2` open PRs on `prometheus-community/ecs_exporter` (`Apache-2.0`).
* **Sidecar scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (per-task Go sidecar container).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `prometheus-community/ecs_exporter`.
* **Rapid Go security rebuilds:** `v0.7.1` shipped immediately on `2026-12-16` with Go `1.27.3`–`1.27.5` fixes including eMudhra intermediate CA distrust (`#205`).
* **Per-task sidecar cost and exposure:** Running one sidecar container per ECS task multiplies memory overhead on dense Fargate fleets and exposes task metadata if port `9779` is left open.
* **Docker API type dependency:** `go.mod` still references `github.com/docker/docker v27.5.1+incompatible` via ECS metadata/stats structs.

---

## Architectural Trade-offs and Limitations

* **Sidecar exporter vs. CloudWatch/AMP agent:** Provides fine-grained task-local CPU/memory/clock metrics on `:9779/metrics` without CloudWatch polling bills, but adds a container to every task definition.
* **AWS ECS lock-in:** Reads ECS-specific task metadata endpoint v4; not portable outside Amazon ECS / Fargate / Managed Instances.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `SECURITY.md`, `3` open issues. | AWS ECS-only metadata v4 coupling. |
| Fast `v0.7.1` Go `1.27.5` CA fix; embeddable. | Per-task sidecar adds Fargate resource cost. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with AMP without CloudWatch poll lag. | OpenTelemetry ECS receiver overlaps role. |
| Clock-sync & cgroups v2 telemetry (`v0.7.0`). | `docker/docker v27.5.1+incompatible` dep. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Amazon ECS Exporter` strictly as an optional external AWS sidecar **`Interop`** target pinned at `v0.7.1+` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | ECS Exporter (`v0.7.1`) | CloudWatch Exporter | Avalanche (`v0.7.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.0` / `1.27.5` rel) | Java 25 | Go (`go 1.26.7`) | Pure Rust (`srx-verify`) |
| Primary role | ECS task v4 sidecar metrics | AWS CloudWatch API poll | Synthetic load test | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay per-task sidecar vCPU/RAM overhead on Fargate and collector ingestion costs, offsetting CloudWatch API polling fees.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes Prometheus task-level observability across ECS Fargate, EC2, and Managed Instances (`v0.5.0`).
* **SRE / operator:** Tracks container CPU user/kernel splits, cgroups v2 memory, and task clock synchronization (`v0.7.0`) with fast security rebuilds (`v0.7.1`).
* **Developer:** Adds one lightweight sidecar container to expose task metrics on `:9779/metrics` without modifying app code.
* **Switching costs and lock-in:** Low — uses standard Prometheus exposition and embeddable exporter conventions (`v0.6.0`); main churn triggers are per-task sidecar billing on large Fargate fleets and AWS-native OTel receiver adoption.

---

## STRIDE Threat Model

| Category | Risk in ECS Exporter (`v0.7.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthorized scraper hits `:9779/metrics` | Enable VPC SG rules & `exporter-toolkit` TLS/auth |
| **Tampering** | Untrusted CA or unpinned sidecar image | Pin `v0.7.1` digest (eMudhra CA distrust fix) |
| **Repudiation** | Unrecorded task-definition update | Track sidecar digest in `srx-verify` |
| **Information Disclosure** | Task metadata exposes container IDs/images | Keep port `9779` strictly private inside VPC |
| **Denial of Service** | Scrape flood stalls sidecar | Rely on `MaxRequestsInFlight` & scrape caps |
| **Elevation of Privilege** | Sidecar inherits app task IAM role | Scope sidecar strictly; no AWS API creds needed |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Metadata v4 endpoint failure | Medium | Low | Task loses metrics | HTTP `500` on `/metrics` (`#111`) | Restart task / check ECS agent |
| Unpatched TLS CA trust | High | Low | MITM risk on TLS clients | Image tag audit | Pin `v0.7.1+` (`#205` fix) |
| Sidecar memory overhead | Low | Medium | Higher Fargate bill | Task utilization metrics | Right-size task or use embedded collector |
| Open `9779` security group | Medium | Low | Exposed task metadata | SG compliance check | Restrict ingress to scraper SG only |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AWS platform engineers running ECS Fargate or Managed Instances with Prometheus or AMP. |
| **Positioning & Messaging** | Official `prometheus-community` sidecar exposing ECS task metadata v4 metrics on `:9779`. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus-community/ecs_exporter` (`101` stars) and `quay.io/prometheuscommunity/ecs-exporter`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); maintained by Prometheus Community. |
| **Sales Motion & Adoption Loop** | Featured in AWS AMP/Prometheus blog guidance as a drop-in Fargate sidecar. |
| **Ecosystem, Partnerships & Moats** | Official `prometheus-community` home and `v0.6.0` embeddable exporter design. |
| **Retention, Expansion & Risks** | Small star base (`101`) and overlap with ADOT/OpenTelemetry ECS receivers. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave cloud task sidecars external.
* **Verified `Interop` receipts:** Pin `v0.7.1` digests and private SG constraints inside `srx-verify` (`ADR-0008`).
* **Fresh CA baselines:** Highlight the `v0.7.1` eMudhra CA distrust rebuild in security audits.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Amazon ECS Exporter Effective Today

* Offers a clean **`Apache-2.0`** ECS metadata v4 sidecar (`v0.7.1`, `101` stars, `26` forks, `3` open issues) with Go `1.27.5` eMudhra CA distrust fix, cgroups v2 and clock-sync metrics, embeddable exporter structure, `SECURITY.md`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps AWS sidecar exporters strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.7.1` digests and private-network requirements inside `srx-verify`.
* **Peer alignment:** Sits beside `cloudwatch-exporter`, `stackdriver-exporter`, and `avalanche`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring one extra sidecar container per cloud task when embedded collectors suffice.
* Leaving scrape endpoints exposed without VPC/TLS restrictions.
* Carrying `+incompatible` legacy Docker type dependencies inside a core runtime.

---

## Primary Sources

* [prometheus-community/ecs_exporter Repository (Apache-2.0)](https://github.com/prometheus-community/ecs_exporter)
* [ecs_exporter `v0.7.1` Release Notes](https://github.com/prometheus-community/ecs_exporter/releases/tag/v0.7.1)
* [ecs_exporter `v0.7.0` Release Notes](https://github.com/prometheus-community/ecs_exporter/releases/tag/v0.7.0)
* [ecs_exporter `SECURITY.md`](https://github.com/prometheus-community/ecs_exporter/blob/main/SECURITY.md)

---

## Cross-References

* [CloudWatch Exporter Dossier](../cloudwatch-exporter/README.md)
* [Stackdriver Exporter Dossier](../stackdriver-exporter/README.md)
* [Avalanche Dossier](../avalanche/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
