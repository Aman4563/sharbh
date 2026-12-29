# Yet Another CloudWatch Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-community/yet-another-cloudwatch-exporter](https://github.com/prometheus-community/yet-another-cloudwatch-exporter) *(legacy aliases `nerdswords/yet-another-cloudwatch-exporter` and `ivx/yet-another-cloudwatch-exporter` redirect here)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `aws-sdk-go-v2 v1.48.2`) Prometheus exporter discovering AWS resources by tags and exporting CloudWatch `GetMetricData` metrics (`cmd/yace/main.go`, `pkg/clients`, `pkg/config`, `docker-compose/`, `docs/`, `examples/`, `mixin/`, `CHANGELOG.md`, `CONTRIBUTE.md`, `Dockerfile`, `MAINTAINERS.md`, `Makefile`, `NOTICE`, `RELEASE.md`, `SECURITY.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Yet Another CloudWatch Exporter** (`prometheus-community/yet-another-cloudwatch-exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-community/yet-another-cloudwatch-exporter` | SPDX `Apache-2.0` | release `v0.69.0` | stars `1248` | pushed `2026-12-17` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Exporter server binary (`cmd/yace/main.go`, `urfave/cli/v2`) listening on `:5000` by default. |
| **TUI** | None | Headless AWS CloudWatch Prometheus exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cloud observability exporter; no bundled IDE extension. |
| **Web** | Minimal | Minimal HTML landing page displaying version, `/metrics`, and optional `/debug/pprof` links; docs under `docs/` and `mixin/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1248` stars, `423` forks, and `257` open issues on `prometheus-community/yet-another-cloudwatch-exporter` (`master` branch, HEAD `9dc93bd55` committed `2026-12-17`).
* **Verified releases:** Latest **`v0.69.0`** (`2026-12-07`), after `v0.68.0` (`2026-09-30`), `v0.67.0` (`2026-07-03`), and `v0.66.0` (`2026-07-02`).
* **CLI flags (`cmd/yace/main.go`):** `--listen-address` (`:5000`, env `listen-address`), `--config.file` (env `config.file`), `--log.level` (`info`), `--log.format` (`json`), `--fips`, `--disable-account-alias-lookup` (added `v0.68.0`), `--enable-feature`, plus CloudWatch/tag concurrency, scraping interval, and profiling flags.
* **Legacy aliases:** Both `nerdswords/yet-another-cloudwatch-exporter` and `ivx/yet-another-cloudwatch-exporter` redirect here (verified `2026-12-29`).
* **Security reporting note:** Ships root **`SECURITY.md`**, `MAINTAINERS.md`, and `NOTICE`; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Tag-driven AWS service discovery (`pkg/clients`, `pkg/config`):** Discovers AWS resources via resource tags and attaches AWS tags as Prometheus labels.
* **Batched CloudWatch `GetMetricData` scrapes:** Tracks requested metric counts via `yace_cloudwatch_getmetricdata_metrics_requested_total` (now carrying `account_id` label since `v0.69.0`).
* **FIPS & reduced IAM surface:** Supports `--fips` endpoints and `--disable-account-alias-lookup` (`v0.68.0`) to skip IAM `ListAccountAliases` calls.
* **Structured JSON logging default:** Emits JSON logs via `promslog` (`defaultLogFormat = "json"`).
* **Root-CA trust store hardening (`v0.69.0`):** Dropped distrusted eMudhra root certificates from container images (PR `#1954`).
* **Monitoring mixin (`mixin/`):** Ships reusable Prometheus alerts and dashboards alongside `docs/` and `examples/`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Yet Another CloudWatch Exporter` strictly as an optional external AWS observability **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    AWS["AWS Resource Tagging & CloudWatch API"] --> YACE["yace (v0.69.0)"]
    Cfg["YAML config (--config.file)"] --> YACE
    YACE -->|"GetMetricData + tag labels"| Prom["Prometheus /metrics (:5000)"]
    YACE --> Mixin["Grafana / Alert Mixin (mixin/)"]
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> YACE
```

---

## Release Notes and Feature Evolution

* **`v0.69.0` (`2026-12-07`, pushed `2026-12-17`, `1248` stars, `Apache-2.0`):** Dropped distrusted eMudhra root certificates from container images (`#1954`) and added `account_id` label to `yace_cloudwatch_getmetricdata_metrics_requested_total` (`#1974`).
* **`v0.68.0` (`2026-09-30`):** Added `-disable-account-alias-lookup` (`#1925`) to skip IAM `ListAccountAliases` calls during scrapes.
* **`v0.67.0` (`2026-07-03`) & `v0.66.0` (`2026-07-02`):** Updated AWS SDK dependencies (`#1890`) and replaced package-level `pkg/promutil` collectors with `promutil.ScrapeMetrics` (breaking Go library change).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** YAML file passed via `--config.file`, `examples/`, `docker-compose/`, and `docs/`.
* **Key flags:** `--listen-address` (`:5000`), `--config.file`, `--log.level` (`info`), `--log.format` (`json`), `--fips`, `--disable-account-alias-lookup`, `--enable-feature`.
* **Security scope:** Run `v0.69.0+` to exclude distrusted eMudhra root CAs, enable `--disable-account-alias-lookup` when IAM `ListAccountAliases` is unnecessary, use IAM roles (IRSA/Pod Identity) instead of static keys, keep profiling disabled in production, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless Prometheus exporter.

---

## Developer Workflow Analysis

1. **Scope IAM role:** Grant read-only CloudWatch and Tagging permissions (omitting `iam:ListAccountAliases` when `--disable-account-alias-lookup` is set).
2. **Author scrape YAML:** Define target regions, AWS services, tag filters, and scrape intervals.
3. **Deploy `v0.69.0`:** Monitor `yace_cloudwatch_getmetricdata_metrics_requested_total` by `account_id` to control CloudWatch API bills.
4. **Archive receipts:** Store `v0.69.0` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1248` stars, `423` forks, and `257` open issues on `prometheus-community/yet-another-cloudwatch-exporter` (`Apache-2.0`).
* **AWS API cost / scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go exporter daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `prometheus-community/yet-another-cloudwatch-exporter`.
* **Container CA hardening (`v0.69.0`):** Explicitly removed distrusted eMudhra root certificates from container images (PR `#1954`).
* **Large open backlog (`257` issues):** Reflects the breadth of AWS service integrations and ongoing user feature/bug requests.
* **CloudWatch API spend & IAM scope:** Broad tag discovery rules can trigger unexpected AWS API bills or excessive label cardinality.

---

## Architectural Trade-offs and Limitations

* **YACE (Go) vs. `cloudwatch_exporter` (Java, unmaintained):** YACE is actively maintained under `prometheus-community` with tag-based discovery and lower JVM overhead, making it the recommended successor to `prometheus/cloudwatch_exporter`.
* **AWS-specific exporter:** Tied strictly to AWS CloudWatch and Resource Groups Tagging APIs.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, root `SECURITY.md`, zero advisories. | Large `257`-issue open backlog. |
| Active `v0.69.0` (eMudhra CA removal, `--fips`). | AWS CloudWatch API cost & cardinality traps. |

| Opportunities | Threats |
| :--- | :--- |
| Official recommended successor to `cloudwatch_exporter`. | Unbounded AWS tag labels bloat TSDB memory. |
| Per-account metric tracking (`account_id` label). | Overbroad IAM policies expose cross-account metadata. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Yet Another CloudWatch Exporter` as the preferred external AWS CloudWatch **`Interop`** target (`v0.69.0`) over unmaintained `cloudwatch_exporter` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | YACE (`v0.69.0`) | cloudwatch_exporter (`v0.18.0`) | stackdriver_exporter (`v0.20.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Exporter) | Java (Temurin 25, unmaintained) | Go (Exporter) | Pure Rust (`srx-verify`) |
| Primary role | Tag-based AWS CloudWatch | Legacy AWS CloudWatch | GCP Cloud Monitoring | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay AWS CloudWatch `GetMetricData` and Tagging API charges based on scrape interval and metric count.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **AWS platform / FinOps SRE:** Consolidates multi-account CloudWatch metrics into Prometheus with tag labels and `account_id` API cost telemetry (`v0.69.0`).
* **Regulated cloud operator:** Runs with `--fips` and `--disable-account-alias-lookup` to minimize IAM permissions.
* **Switching costs and lock-in:** Moderate — Prometheus metric names are open, though alert rules and tag-label schemas reflect YACE conventions.

---

## STRIDE Threat Model

| Category | Risk in YACE (`v0.69.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Distrusted CA or stolen static AWS keys | Run `v0.69.0+` (no eMudhra CA) & IRSA/Pod Identity |
| **Tampering** | Unreviewed scrape YAML inflates API calls | Validate `--config.file` changes in Git |
| **Repudiation** | Missing audit of multi-account scrapes | Track `account_id` metric & pin `v0.69.0` digest |
| **Information Disclosure** | Exposed `/debug/pprof` endpoint | Keep profiling disabled in production |
| **Denial of Service** | AWS API throttling or CloudWatch bill spike | Tune concurrency, interval & alert on requested metrics |
| **Elevation of Privilege** | Excess IAM permissions (`ListAccountAliases`) | Pass `--disable-account-alias-lookup` & narrow IAM |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| CloudWatch API cost spike | High | Medium | Monthly AWS bill surge | `getmetricdata_metrics_requested_total` | Lengthen scrape interval / filter metrics |
| AWS throttling (`429`) | Medium | Medium | Stale Prometheus gauges | Exporter JSON logs | Lower concurrency flags |
| Pre-`v0.69.0` container CA | Medium | Low | Distrusted root CA in image | Image scan / version check | Upgrade to `v0.69.0+` |
| Breaking `pkg/promutil` import | Low | Low | Go library build break | Compiler check | Adopt `promutil.ScrapeMetrics` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AWS platform engineers and SREs centralizing multi-account CloudWatch metrics in Prometheus. |
| **Positioning & Messaging** | Tag-driven Go Prometheus exporter replacing legacy Java `cloudwatch_exporter`. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus-community/yet-another-cloudwatch-exporter` (`1248` stars) and Helm. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); teams pay AWS CloudWatch API usage charges. |
| **Sales Motion & Adoption Loop** | Directly recommended inside `prometheus/cloudwatch_exporter`'s own README. |
| **Ecosystem, Partnerships & Moats** | `prometheus-community` governance, `v0.69.0` CA hygiene, `mixin/` dashboards, `--fips`. |
| **Retention, Expansion & Risks** | `257`-issue backlog and CloudWatch API billing complexity. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave cloud exporters external.
* **Verified telemetry `Interop`:** Record `v0.69.0` digests inside `srx-verify` (`ADR-0008`).
* **Cost & IAM guardrails:** Prefer `--disable-account-alias-lookup` and monitor `account_id` request metrics.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Yet Another CloudWatch Exporter Effective Today

* Offers the active **`Apache-2.0`** Go CloudWatch exporter (`v0.69.0`, `1248` stars, `423` forks) with root `SECURITY.md`, `--fips`, tag-based discovery, `account_id` API-usage labels, and eMudhra root-CA removal.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps AWS telemetry exporters strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.69.0` digests and IAM minimization flags inside `srx-verify`.
* **Peer alignment:** Sits beside `cloudwatch-exporter`, `aws-ebs-csi-driver`, and `aws-fsx-csi-driver`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping unpinned CloudWatch configs that generate runaway `GetMetricData` API charges.
* Leaving profiling endpoints (`/debug/pprof`) reachable in production deployments.
* Embedding cloud-specific Go exporters inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus-community/yet-another-cloudwatch-exporter Repository (Apache-2.0)](https://github.com/prometheus-community/yet-another-cloudwatch-exporter)
* [yet-another-cloudwatch-exporter `v0.69.0` Release Notes](https://github.com/prometheus-community/yet-another-cloudwatch-exporter/releases/tag/v0.69.0)
* [yet-another-cloudwatch-exporter `v0.68.0` Release Notes](https://github.com/prometheus-community/yet-another-cloudwatch-exporter/releases/tag/v0.68.0)
* [yet-another-cloudwatch-exporter `SECURITY.md`](https://github.com/prometheus-community/yet-another-cloudwatch-exporter/blob/master/SECURITY.md)

---

## Cross-References

* [CloudWatch Exporter Dossier](../cloudwatch-exporter/README.md)
* [AWS FSx for Lustre CSI Driver Dossier](../aws-fsx-csi-driver/README.md)
* [AWS EBS CSI Driver Dossier](../aws-ebs-csi-driver/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
