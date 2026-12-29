# Kafka Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [danielqsj/kafka_exporter](https://github.com/danielqsj/kafka_exporter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.27.4`, `IBM/sarama v1.61.0`, `alecthomas/kingpin/v2`, `aws-msk-iam-sasl-signer-go v1.0.4`, `panjf2000/ants/v2 v2.12.1`, `krallistic/kazoo-go`, `prometheus/client_golang v1.20.5`, `golang.org/x/oauth2`) Prometheus metrics exporter for Apache Kafka (`kafka_exporter.go`, `consumer_groups.go`, `offset_batch.go`, `scram_client.go`, `topic_config.go`, `charts/`, `deploy/`, `kafka_exporter_overview.json`, `RELEASE_NOTES_1.12.0.md`, `Dockerfile`, `Makefile`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kafka Exporter** (`danielqsj/kafka_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `danielqsj/kafka_exporter` | SPDX `Apache-2.0` | release `v1.12.0` | stars `2543` | pushed `2026-12-14` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Headless Prometheus exporter binary configured via Kingpin flags (`kafka_exporter.go`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Kafka telemetry exporter; no bundled IDE extension. |
| **Web** | Partial | Serves `/metrics` over HTTP; ships Grafana JSON dashboard (`kafka_exporter_overview.json`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display; pairs with Grafana dashboards. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,543` stars, `700` forks, `213` open issues, and `55` open PRs on `danielqsj/kafka_exporter` (`master` branch, HEAD `98d74a6b41` committed `2026-12-14`).
* **Verified releases:** Latest **`v1.12.0`** (`2026-12-03`), after `v1.11.0` (`2026-10-23`), `v1.10.0` (`2026-09-08`), and `v1.9.0` (`2025-02-17`).
* **Deployment wrappers:** Ships `charts/` (Helm chart), `deploy/`, and `Dockerfile` alongside `RELEASE_NOTES_1.12.0.md`.
* **Security reporting note:** **No root `SECURITY.md` observed**; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200). `v1.10.0` removed the default `/debug` endpoint (`#490`) and bumped dependencies for CVEs (`#491`).

---

## Core Concepts and Technical Mechanisms

* **Leader-batched offset collection (`offset_batch.go`, `v1.12.0`):** Batches Kafka partition offset requests by leader broker instead of issuing per-partition round trips, lowering broker load on large clusters.
* **Consumer-group lag and discovery (`consumer_groups.go`):** Queries brokers via `IBM/sarama v1.61.0` using a bounded `ants/v2` worker pool (`group.metrics-timeout`) and exports `consumergroupCurrentOffset`, `consumergroupLag`, and sum series.
* **Deleted-topic resilience (`topicGone`, `kafka_exporter.go`):** Detects deleted topics during scrapes (`v1.12.0`) to prevent spurious scrape errors and stalled offset collectors.
* **Multi-auth and rotated credentials (`scram_client.go`):** Supports TLS/mTLS, SASL/SCRAM, OAuth2 client-credentials, AWS MSK IAM (`v1.9.0`), and rotated on-disk credential files (such as Kubernetes projected secrets).
* **Topic and group regex filters:** Limits series cardinality via `topicFilter`, `topicExclude`, `groupFilter`, and `groupExclude` patterns.
* **Legacy ZooKeeper option (`kazoo-go`):** Keeps optional legacy ZooKeeper lag collection alongside modern Kafka-broker consumer offsets.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Kafka Exporter` strictly as an optional external messaging telemetry **`Interop`** exporter (`ADR-0008`).

```mermaid
flowchart LR
    Prom["Prometheus Scraper"] -->|"HTTP /metrics"| KE["kafka_exporter (v1.12.0)"]
    KE -->|"Batched Offsets (Sarama)"| Brokers["Apache Kafka Brokers"]
    KE -->|"SCRAM / OAuth2 / MSK IAM"| Auth["Credential Provider"]
    Sharbh["Sharbh / srx-verify (Telemetry Interop)"] --> KE
```

---

## Release Notes and Feature Evolution

* **`v1.12.0` (`2026-12-03`, pushed `2026-12-14`, `2,543` stars, `Apache-2.0`):** Batched offset queries by leader broker, fixed consumer group discovery and deleted-topic handling, and updated Go (`1.27.4`) and networking dependencies.
* **`v1.11.0` (`2026-10-23`):** Fixed startup panic when metrics use the root path (`#534`) and upgraded `IBM/sarama` to `v1.61.0`.
* **`v1.10.0` (`2026-09-08`):** Updated dependencies to fix CVEs (`#491`) and removed the default `/debug` endpoint (`#490`).
* **`v1.9.0` (`2025-02-17`):** Added AWS MSK IAM authentication (`#415`) and improved README metric descriptions.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags in `kafka_exporter.go`, Helm values in `charts/`, and projected credential/certificate files on disk.
* **Key settings:** Topic/group include and exclude regexes, SASL/SCRAM/OAuth2/MSK IAM auth flags, `group.metrics-timeout`, and TLS certificate paths (reloaded from disk on rotation).
* **Security scope:** Grant read-only Kafka ACLs (`Describe` on cluster/topics/groups), keep `/debug` disabled (removed in `v1.10.0`), pin `v1.12.0` digests, and note **no root `SECURITY.md` observed** on this individual-maintainer repo.
* **Keybindings:** None; headless Prometheus exporter.

---

## Developer Workflow Analysis

1. **Provision read-only ACLs:** Configure a dedicated Kafka principal with minimal `Describe` permissions and optional MSK IAM or SCRAM secrets.
2. **Filter cardinality:** Set topic and group regex filters before scraping high-partition production clusters.
3. **Deploy via Helm:** Install `charts/` and import `kafka_exporter_overview.json` into Grafana.
4. **Archive receipts:** Record `v1.12.0` digests and filter regexes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,543` stars, `700` forks, `213` open issues, and `55` open PRs on `danielqsj/kafka_exporter` (`Apache-2.0`).
* **Scrape latency at scale:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go Prometheus exporter container).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `danielqsj/kafka_exporter`.
* **Security hardening history:** `v1.10.0` removed the default `/debug` pprof endpoint (`#490`) and updated dependencies for CVEs (`#491`), and `go.mod` targets `go 1.27.4`.
* **Governance and backlog risk:** Single-maintainer repository with `213` open issues, `55` open PRs, and **no root `SECURITY.md` observed**.
* **Legacy transitive dependency:** Still imports `github.com/krallistic/kazoo-go v0.0.0-20170526135507-a15279744f4e` for optional ZooKeeper lag, and `prometheus/client_golang` trails at `v1.20.5`.

---

## Architectural Trade-offs and Limitations

* **Client-protocol exporter vs. JMX exporter:** `kafka_exporter` gathers broker, topic, and consumer-group lag cleanly over Kafka RPC without Java JMX agents, whereas JMX exporter captures deeper JVM and broker-internal metrics.
* **Cardinality risk on unfiltered clusters:** Exporting per-partition lag across thousands of topics/groups inflates Prometheus series unless regex filters are configured.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `2,543` stars, Go `1.27.4`. | Single-maintainer; `213` open issues. |
| Batched offsets, MSK IAM, rotated creds. | No root `SECURITY.md`; stale `kazoo-go` dep. |

| Opportunities | Threats |
| :--- | :--- |
| Fast consumer-lag alerting without JMX. | High-cardinality scrape spikes on large fleets. |
| Leader-broker batching lowers broker load. | Upstream maintenance bus-factor risk. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kafka Exporter` strictly as an optional external messaging **`Interop`** target with regex cardinality filters and read-only Kafka ACLs (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Kafka Exporter (`v1.12.0`) | SQL Exporter | CloudWatch Exporter | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`MIT`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.4`) | Go exporter | Java 25 | Pure Rust (`srx-verify`) |
| Primary role | Kafka offset & lag metrics | SQL query metrics | AWS CloudWatch scrape | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb Prometheus series storage costs, regex filter upkeep, and single-maintainer risk tracking.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Exposes broker, topic, partition, and consumer-group lag metrics across MSK, self-managed, and SCRAM/OAuth2 Kafka clusters.
* **SRE / operator:** Tunes leader-batched offset scrapes, `group.metrics-timeout`, and regex filters to prevent scrape timeouts on busy brokers.
* **Developer:** Diagnoses stalled consumer groups in Grafana (`kafka_exporter_overview.json`) without direct Kafka CLI access.
* **Switching costs and lock-in:** Low to moderate — Prometheus metric names are widely embedded in alerts and dashboards; main churn triggers are single-maintainer backlog (`213` issues), high-cardinality costs, or JVM-internal visibility gaps.

---

## STRIDE Threat Model

| Category | Risk in Kafka Exporter (`v1.12.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen Kafka SCRAM/OAuth2 credentials | Use short-lived MSK IAM or rotated projected files |
| **Tampering** | Compromised unpinned exporter image | Verify `v1.12.0` digest inside `srx-verify` |
| **Repudiation** | Unrecorded regex filter changes | Pin Helm values & filter config in GitOps |
| **Information Disclosure** | Topic/group names leak tenant IDs | Restrict `/metrics` via NetworkPolicy & TLS |
| **Denial of Service** | Unfiltered offset scrapes overload brokers | Enable topic/group filters & `group.metrics-timeout` |
| **Elevation of Privilege** | Over-scoped Kafka ACLs on exporter | Grant read-only `Describe` ACLs only |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Scrape timeout on huge cluster | Medium | High | Missing lag alerts | `up == 0` / scrape duration | Narrow regex filters & raise timeout |
| Deleted-topic error loop | Low | Medium | Noisy logs / partial metrics | Exporter log errors | Upgrade to `v1.12.0+` (`topicGone` fix) |
| Cardinality explosion | High | Medium | Prometheus OOM / high cost | TSDB head series alert | Apply topic/group exclude regexes |
| Maintainer inactivity | Medium | Low | Delayed CVE rebuilds | `govulncheck` / repo audit | Track forks or switch to OTel Kafka receiver |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Streaming platform engineers and SREs running Apache Kafka or AWS MSK with Prometheus. |
| **Positioning & Messaging** | Lightweight Go Prometheus exporter for Kafka consumer-group lag without Java JMX agents. |
| **Distribution & Acquisition Channels** | Distributed via `danielqsj/kafka_exporter` (`2,543` stars), Docker Hub, and Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); individual-maintainer project. |
| **Sales Motion & Adoption Loop** | Drop-in sidecar/Deployment for Prometheus + Grafana Kafka lag monitoring. |
| **Ecosystem, Partnerships & Moats** | De facto community dashboard conventions (`700` forks) and broad auth support (MSK IAM, OAuth2). |
| **Retention, Expansion & Risks** | `213` open issues, no `SECURITY.md`, and OpenTelemetry Kafka metrics competition. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Kafka exporters external.
* **Verified `Interop` configs:** Pin `v1.12.0` digests and verify `/debug` stays disabled (`ADR-0008`).
* **Least-privilege scraping:** Pair read-only Kafka ACLs with strict topic/group cardinality filters.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kafka Exporter Effective Today

* Offers a mature **`Apache-2.0`** Kafka lag exporter (`v1.12.0`, `2,543` stars, `700` forks) with Go `1.27.4`, Sarama `v1.61.0`, leader-batched offset queries, MSK IAM/OAuth2/SCRAM rotated credentials, `/debug` removed (`v1.10.0`), and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go Prometheus exporters strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v1.12.0` digests, ACL scope, and filter rules inside `srx-verify`.
* **Peer alignment:** Sits beside `sql-exporter`, `cloudwatch-exporter`, and `avalanche`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Single-maintainer governance with `213` open issues and no root `SECURITY.md`.
* Carrying unmaintained 2017 ZooKeeper dependencies (`kazoo-go`) inside a default build.
* Exposing unfiltered per-partition metrics without cardinality guardrails.

---

## Primary Sources

* [danielqsj/kafka_exporter Repository (Apache-2.0)](https://github.com/danielqsj/kafka_exporter)
* [kafka_exporter `v1.12.0` Release Notes](https://github.com/danielqsj/kafka_exporter/releases/tag/v1.12.0)
* [kafka_exporter `v1.10.0` Release Notes](https://github.com/danielqsj/kafka_exporter/releases/tag/v1.10.0)
* [kafka_exporter `kafka_exporter.go`](https://github.com/danielqsj/kafka_exporter/blob/master/kafka_exporter.go)

---

## Cross-References

* [SQL Exporter Dossier](../sql-exporter/README.md)
* [CloudWatch Exporter Dossier](../cloudwatch-exporter/README.md)
* [Avalanche Dossier](../avalanche/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
