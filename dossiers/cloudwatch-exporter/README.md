# CloudWatch Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus/cloudwatch_exporter](https://github.com/prometheus/cloudwatch_exporter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Java** (Maven `pom.xml`, Temurin Java 25 release binaries/Docker images since `v0.17.0`, Java 11+ build baseline) legacy Prometheus exporter for Amazon CloudWatch (`src/`, `example.yml`, `examples/`, `mvnw`, `mvnw.cmd`, `pom.xml`, `scripts/`, `version-rules.xml`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `Dockerfile`, `MAINTAINERS.md`, `Makefile`, `NOTICE`, `README.md`, `RELEASING.md`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **CloudWatch Exporter** (`prometheus/cloudwatch_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus/cloudwatch_exporter` | SPDX `Apache-2.0` | release `v0.18.0` | stars `984` | pushed `2026-12-24` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Executable JAR (`java -jar cloudwatch_exporter-*-jar-with-dependencies.jar 9106 example.yml`); supports `--check-config`. |
| **TUI** | None | Headless Prometheus exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cloud observability exporter; no bundled IDE extension. |
| **Web** | None | Exposes HTTP `/metrics` on configured port (example `9106`); docs reside in `README.md`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `984` stars, `344` forks, and `48` open issues on `prometheus/cloudwatch_exporter` (`master` branch, HEAD `fd18ed64d` committed `2026-12-17`, pushed `2026-12-24`).
* **Verified releases:** Latest **`v0.18.0`** (`2026-07-01`), after `v0.17.0` (`2026-06-08`), `v0.16.0` (`2024-08-18`), and `v0.15.6` (`2024-08-18`).
* **Maintenance notice (upstream `README.md`):** Explicitly states *"This repository is currently unmaintained and has no active maintainers"* and directs users toward `yet-another-cloudwatch-exporter` (YACE) or `ecs_exporter`.
* **CLI flags & env vars:** Positional `<port> <config.yml>`, `--check-config` (validates YAML without starting HTTP server or calling AWS), and AWS Java SDK credentials (`AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, or IAM role chain).
* **Security reporting note:** Ships root **`SECURITY.md`**, `MAINTAINERS.md`, and `NOTICE`; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **AWS CloudWatch Java exporter (`src/`, `pom.xml`):** Calls `cloudwatch:ListMetrics`, `cloudwatch:GetMetricStatistics`, and `cloudwatch:GetMetricData` to expose AWS metrics over HTTP.
* **Tag selection (`aws_tag_select`):** Optional resource discovery requiring `tag:GetResources` IAM permission.
* **Offline config validator (`--check-config`):** Exits `0` on valid YAML and `1` on invalid YAML without starting a server or contacting AWS.
* **JVM runtime baseline:** Built with Temurin Java 25 for release binaries and Docker images since `v0.17.0` (minimum Java 11 per `README.md`).
* **Maintenance status:** Despite occasional automated/release bumps (`v0.17.0`, `v0.18.0`), upstream explicitly labels the repository unmaintained.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `CloudWatch Exporter` strictly as a legacy external AWS **`Interop`** target while steering new stacks to `yet-another-cloudwatch-exporter` (`ADR-0008`).

```mermaid
flowchart LR
    AWS["AWS CloudWatch & Tagging API"] --> CW["cloudwatch_exporter (v0.18.0, Java 25)"]
    YAML["YAML config (--check-config)"] --> CW
    CW --> Prom["Prometheus /metrics (:9106)"]
    CW -. "unmaintained; migrate to" .-> YACE["yet-another-cloudwatch-exporter (v0.69.0)"]
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> CW
```

---

## Release Notes and Feature Evolution

* **`v0.18.0` (`2026-07-01`, pushed `2026-12-24`, `984` stars, `Apache-2.0`):** Refactored container publishing (`#860`) and bumped `software.amazon.awssdk` from `2.46.5` to `2.46.17`.
* **`v0.17.0` (`2026-06-08`):** Switched release binaries and Docker images to Temurin Java 25 after a nearly 22-month pause from `v0.16.0` (`2024-08-18`).
* **Unmaintained posture:** Upstream `README.md` retains its explicit no-active-maintainers notice and points users to YACE and `ecs_exporter`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `example.yml`, `examples/`, and user-supplied YAML files checked via `--check-config`.
* **Required IAM permissions:** `cloudwatch:ListMetrics`, `cloudwatch:GetMetricStatistics`, `cloudwatch:GetMetricData`, plus `tag:GetResources` for `aws_tag_select`.
* **Security scope:** Avoid static `AWS_ACCESS_KEY_ID` / `AWS_SECRET_ACCESS_KEY` env vars (prefer IAM roles), validate configs with `--check-config` in CI, plan migration to `yet-another-cloudwatch-exporter` (`v0.69.0`), pin `v0.18.0` digests, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless Java exporter.

---

## Developer Workflow Analysis

1. **Check config offline:** Run `--check-config example.yml` before deploying changes.
2. **Scope IAM role:** Grant strictly the three CloudWatch read actions plus `tag:GetResources` only if `aws_tag_select` is used.
3. **Plan YACE migration:** Map YAML jobs to `yet-another-cloudwatch-exporter` (`v0.69.0`) to exit an unmaintained dependency.
4. **Archive receipts:** Record `v0.18.0` digest and unmaintained status inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `984` stars, `344` forks, and `48` open issues on `prometheus/cloudwatch_exporter` (`Apache-2.0`).
* **JVM heap / scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (Temurin Java 25 JVM process).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `prometheus/cloudwatch_exporter`.
* **Security governance:** Ships root `SECURITY.md`, `MAINTAINERS.md`, and `NOTICE`.
* **Unmaintained status:** Upstream explicitly declares no active maintainers, increasing long-term risk of delayed CVE remediation or AWS SDK drift.
* **JVM footprint & credential hygiene:** Heavier runtime than Go alternatives and easy to misconfigure with static AWS keys if IAM roles are omitted.

---

## Architectural Trade-offs and Limitations

* **Java `cloudwatch_exporter` vs. Go `yet-another-cloudwatch-exporter`:** Legacy Java JAR lacks active maintenance and automatic multi-service tag discovery richness offered by YACE (`v0.69.0`).
* **JVM runtime:** Temurin Java 25 adds larger image and memory footprint than static Go or Rust binaries.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, root `SECURITY.md`, zero advisories. | Upstream explicitly marked unmaintained. |
| `--check-config` offline validation & Java 25 images. | Heavier JVM footprint; `48` open issues. |

| Opportunities | Threats |
| :--- | :--- |
| Direct documented migration path to YACE (`v0.69.0`). | Slow patch turnaround without active maintainers. |
| Long-standing `984`-star install base. | Static AWS key leakage in env configs. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `CloudWatch Exporter` strictly as a legacy external **`Interop`** target and prefer `yet-another-cloudwatch-exporter` (`v0.69.0`) for new AWS monitoring (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | cloudwatch_exporter (`v0.18.0`) | YACE (`v0.69.0`) | nginx-exporter (`v1.5.5`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Java (Temurin 25) | Go (Exporter) | Go (Exporter) | Pure Rust (`srx-verify`) |
| Primary role | Legacy AWS CloudWatch | Active AWS CloudWatch | NGINX/Plus metrics | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; higher ongoing maintenance burden and JVM memory cost compared with YACE, plus AWS CloudWatch API fees.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Audits unmaintained observability components and migrates CloudWatch jobs toward YACE (`v0.69.0`) or `ecs_exporter`.
* **SRE / operator:** Maintains existing `cloudwatch_exporter` YAML deployments safely while planning cutover (`v0.18.0`).
* **Developer:** Reads CloudWatch-derived Prometheus alerts without coupling application code to the exporter JAR.
* **Switching costs and lock-in:** Low — standard Prometheus metric exposition keeps migration friction low; main churn triggers are the upstream unmaintained notice and JVM heap overhead.

---

## STRIDE Threat Model

| Category | Risk in cloudwatch_exporter (`v0.18.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen static AWS keys in env vars | Use IAM roles / IRSA instead of static keys |
| **Tampering** | Invalid or altered YAML config | Run `--check-config` in CI & Git review |
| **Repudiation** | Unrecorded unmaintained JAR version | Flag `v0.18.0` status inside `srx-verify` |
| **Information Disclosure** | Exposed `/metrics` port leaks resource names | Restrict HTTP listener to internal network |
| **Denial of Service** | Heavy CloudWatch polling / JVM OOM | Bound metrics list, set heap limits & migrate to YACE |
| **Elevation of Privilege** | Overbroad IAM policies | Restrict strictly to 3–4 read actions |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stalled CVE patching | High | Medium | Unpatched AWS SDK / JVM | SBOM scan | Migrate to YACE (`v0.69.0`) |
| Bad YAML deployed | Low | Medium | Exporter fails startup | `--check-config` exit code `1` | Fix YAML before rollout |
| High CloudWatch API bill | Medium | Medium | Unexpected AWS cost | Billing alerts | Trim metrics & widen period |
| JVM memory pressure | Low | Medium | Container OOM kill | Container RSS alerts | Raise heap cap or move to Go YACE |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Legacy AWS teams still operating early Prometheus CloudWatch deployments. |
| **Positioning & Messaging** | Original official Prometheus CloudWatch exporter (now explicitly unmaintained). |
| **Distribution & Acquisition Channels** | Distributed via `prometheus/cloudwatch_exporter` (`984` stars), Maven Central, and containers. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); users pay AWS CloudWatch API costs. |
| **Sales Motion & Adoption Loop** | Primarily legacy retention; README directs new users to YACE and `ecs_exporter`. |
| **Ecosystem, Partnerships & Moats** | Historical `prometheus` org brand and Maven artifact continuity. |
| **Retention, Expansion & Risks** | Active migration away due to explicit unmaintained status and JVM overhead. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Java CloudWatch exporters external.
* **Explicit deprecation flag:** Record upstream's unmaintained notice inside `srx-verify` (`ADR-0008`).
* **Steer to active peers:** Recommend `yet-another-cloudwatch-exporter` (`v0.69.0`) for new CloudWatch setups.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes CloudWatch Exporter Effective Today

* Offers the original **`Apache-2.0`** Prometheus CloudWatch exporter (`v0.18.0`, `984` stars, `344` forks) with `--check-config`, root `SECURITY.md`, Temurin Java 25 builds, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps legacy Java exporters strictly out-of-process (`ADR-0008`).
* **Risk visibility:** Surfaces upstream's unmaintained status inside `srx-verify` and links directly to YACE.
* **Peer alignment:** Sits beside `yet-another-cloudwatch-exporter`, `aws-ebs-csi-driver`, and `aws-fsx-csi-driver`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Adopting explicitly unmaintained observability exporters for greenfield deployments.
* Embedding JVM runtimes inside Sharbh's pure-Rust core ADE (`<= 180 MiB` PSS budget).
* Supplying static AWS credentials in environment variables instead of short-lived IAM roles.

---

## Primary Sources

* [prometheus/cloudwatch_exporter Repository (Apache-2.0)](https://github.com/prometheus/cloudwatch_exporter)
* [cloudwatch_exporter `v0.18.0` Release Notes](https://github.com/prometheus/cloudwatch_exporter/releases/tag/v0.18.0)
* [cloudwatch_exporter `v0.17.0` Release Notes](https://github.com/prometheus/cloudwatch_exporter/releases/tag/v0.17.0)
* [cloudwatch_exporter `SECURITY.md`](https://github.com/prometheus/cloudwatch_exporter/blob/master/SECURITY.md)

---

## Cross-References

* [Yet Another CloudWatch Exporter Dossier](../yet-another-cloudwatch-exporter/README.md)
* [AWS FSx for Lustre CSI Driver Dossier](../aws-fsx-csi-driver/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
