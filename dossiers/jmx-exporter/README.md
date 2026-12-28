# JMX Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus/jmx_exporter](https://github.com/prometheus/jmx_exporter) | [JMX Exporter Docs](https://prometheus.github.io/jmx_exporter/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Java / Maven** multi-module JMX-to-Prometheus exporter (`pom.xml`, `mvnw`, `collector/`, `collector-benchmarks/`, `jmx_prometheus_common/`, `jmx_prometheus_common-benchmarks/`, `jmx_prometheus_javaagent/`, `jmx_prometheus_javaagent-benchmarks/`, `jmx_prometheus_isolator_javaagent/`, `jmx_prometheus_standalone/`, `integration_test_suite/`, `examples/`, `run-smoke-test.sh`, `run-stress-test.sh`, `AGENTS.md`, `MAINTAINERS.md`, `NOTICE`, `RELEASING.md`, `SECURITY.md`, `SIGNING_KEY.txt`, `renovate.json`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **JMX Exporter** (`prometheus/jmx_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus/jmx_exporter` | SPDX `Apache-2.0` | release `1.7.0` | stars `3331` | pushed `2026-12-24` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `jmx_prometheus_standalone` HTTP server JAR plus in-process JVM agent JARs (`jmx_prometheus_javaagent`, `jmx_prometheus_isolator_javaagent`). |
| **TUI** | None | Headless JVM metrics agent and HTTP exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | JVM telemetry exporter; no bundled IDE extension. |
| **Web** | Minimal | Exposes HTTP `/metrics` endpoint in Prometheus exposition format. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display; feed into Grafana dashboards. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,331` stars, `1,223` forks, and `10` open issues on `prometheus/jmx_exporter` (`main` branch).
* **Verified releases (no `v` prefix):** `1.7.0` (`2026-10-06`), `1.6.0` (`2026-06-05`), `1.5.0` (`2025-10-07`), `1.4.0` (`2025-08-25`), and `1.3.0` (`2025-05-16`), pushed `2026-12-24`.
* **Build, test & signing files:** Ships `pom.xml`, `mvnw`, `SIGNING_KEY.txt`, `SECURITY.md`, `MAINTAINERS.md`, `NOTICE`, `RELEASING.md`, `AGENTS.md`, `renovate.json`, `integration_test_suite/`, `examples/`, `run-smoke-test.sh`, and `run-stress-test.sh`.
* **Security reporting note:** Root **`SECURITY.md` present** with GPG artifact key in `SIGNING_KEY.txt`; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Multi-module Maven build (`pom.xml`, `mvnw`):** Packages shared collector code, Java agents, isolated agent, standalone server, and benchmark suites cleanly.
* **Core JMX scraper (`collector/`):** Connects to local or remote JVM MBean servers and converts MBean attributes into Prometheus metric families.
* **Shared configuration & HTTP runtime (`jmx_prometheus_common/`):** Handles YAML rule matching, HTTP server setup, and OpenMetrics/Prometheus formatting.
* **In-process Java agent (`jmx_prometheus_javaagent/`):** Attaches directly via `-javaagent` to scrape MBeans without exposing remote RMI ports.
* **Classloader-isolated agent (`jmx_prometheus_isolator_javaagent/`):** Separates exporter dependencies from target JVM application classpaths to avoid version conflicts.
* **Standalone HTTP process (`jmx_prometheus_standalone/`):** Runs out-of-process against remote JMX endpoints when modifying target JVM flags is impossible.
* **Dedicated benchmark modules (`collector-benchmarks/`, `jmx_prometheus_common-benchmarks/`, `jmx_prometheus_javaagent-benchmarks/`):** Tracks scrape latency and allocation cost inside the repository.
* **Comprehensive verification suites (`integration_test_suite/`, `run-smoke-test.sh`, `run-stress-test.sh`):** Exercises agent attachment, standalone scraping, and sustained load profiles.
* **Supply-chain & governance files (`SECURITY.md`, `SIGNING_KEY.txt`, `MAINTAINERS.md`, `NOTICE`, `RELEASING.md`, `AGENTS.md`):** Documents GPG verification keys, ownership, release rules, and contributor instructions.
* **Dependency automation (`renovate.json`, `examples/`):** Maintains updated Maven dependencies and sample rules for common JVM stacks.
* **Complements `prometheus`, `prometheus-operator`, `statsd-exporter`, & `graphite-exporter`:** Brings JVM telemetry cleanly into Prometheus stacks.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `JMX Exporter` strictly as an optional external JVM telemetry **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    JVM["Target JVM MBeans"] --> Agent["jmx_prometheus_javaagent (1.7.0)"]
    JVM --> Std["jmx_prometheus_standalone (1.7.0)"]
    Cfg["YAML Rule Config"] --> Agent
    Prom["prometheus Scraper"] --> Agent
    Prom --> Std
    Sharbh["Sharbh / srx-verify (JVM Interop)"] --> Agent
```

---

## Release Notes and Feature Evolution

* **`1.7.0` (`2026-10-06`, pushed `2026-12-24`, `3,331` stars, `Apache-2.0`):** Latest release (no `v` tag prefix) after `1.6.0` (`2026-06-05`), `1.5.0` (`2025-10-07`), `1.4.0` (`2025-08-25`), and `1.3.0` (`2025-05-16`).
* **Steady post-1.0 cadence:** Two minor releases across `2026` with active December `2026` pushes and only `10` open issues.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** YAML rule configs modeled on `examples/`, `-javaagent` options, standalone server flags, and `pom.xml` module settings.
* **Security scope:** Verify downloaded JAR signatures against `SIGNING_KEY.txt`, prefer in-process `jmx_prometheus_isolator_javaagent` over unauthenticated remote RMI ports, restrict `/metrics` endpoints to internal scrape networks, pin **`1.7.0`**, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless JVM agent and HTTP exporter.

---

## Developer Workflow Analysis

1. **Verify artifact signature (`1.7.0`):** Validate JAR checksums and GPG signatures with `SIGNING_KEY.txt`.
2. **Choose deployment mode:** Prefer `jmx_prometheus_isolator_javaagent` for classpath safety inside JVM services.
3. **Tune MBean allowlists:** Restrict YAML regex rules to required MBeans to control scrape latency and cardinality.
4. **Archive receipts:** Record `1.7.0` JAR digests and rule hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,331` stars, `1,223` forks, and `10` open issues on `prometheus/jmx_exporter` (`Apache-2.0`).
* **Scrape latency / GC impact:** `Unmeasured` inside the Sharbh benchmark harness (upstream ships `collector-benchmarks/`, `jmx_prometheus_common-benchmarks/`, and `jmx_prometheus_javaagent-benchmarks/`).
* **Idle RSS:** `Unmeasured` (JVM agent / standalone Java process).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `prometheus/jmx_exporter`.
* **Root `SECURITY.md` and `SIGNING_KEY.txt` present:** Official Prometheus disclosure policy and release signing key published in-repo.
* **Remote JMX/RMI exposure risk:** Standalone mode connecting over unencrypted or poorly authenticated RMI exposes powerful JVM management interfaces.
* **Regex rule overhead:** Overly broad MBean patterns increase scrape duration, JVM CPU use, and Prometheus series cardinality.

---

## Architectural Trade-offs and Limitations

* **Java agent vs. standalone sidecar:** In-process `jmx_prometheus_javaagent` avoids remote RMI exposure, while `jmx_prometheus_standalone` keeps third-party code outside application heaps.
* **JVM dependency vs. pure Rust:** Native JMX MBean access requires a JVM runtime, kept strictly outside Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps JVM telemetry exporters out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `3,331` stars, `10` issues. | Broad regex rules spike JVM scrape CPU. |
| `SECURITY.md`, `SIGNING_KEY.txt`, zero advisories. | Standalone mode risks exposed RMI ports. |

| Opportunities | Threats |
| :--- | :--- |
| Standard JVM bridge into `prometheus`. | Apps migrate to OpenTelemetry Java agent. |
| Isolator agent & benchmark suites in-repo. | High-cardinality MBeans overload TSDB RAM. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `JMX Exporter` strictly as an optional external JVM observability **`Interop`** target using signed `1.7.0` artifacts and tight MBean allowlists (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | jmx_exporter (`1.7.0`) | statsd_exporter (`v0.31.0`) | graphite_exporter (`v0.17.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Java / Maven | Go (Bridge) | Go (Bridge) | Pure Rust (`srx-verify`) |
| Primary role | JMX MBean metrics | StatsD bridge | Graphite bridge | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams maintain YAML MBean rules, JVM upgrade checks, and JAR signature verification.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes Prometheus monitoring across Kafka, Cassandra, and JVM microservice fleets (`1.7.0`).
* **SRE / operator:** Tracks heap, GC pauses, and thread pools without exposing remote JMX RMI ports.
* **Developer:** Attaches `jmx_prometheus_isolator_javaagent` locally to profile MBean counters during load tests.
* **Switching costs and lock-in:** Low — exports standard Prometheus metrics from standard JVM MBeans.

---

## STRIDE Threat Model

| Category | Risk in jmx_exporter (`1.7.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue target mimics JVM JMX endpoint | Prefer in-process agent & TLS auth |
| **Tampering** | Compromised JAR loaded into JVM | Verify release GPG signature via `SIGNING_KEY.txt` |
| **Repudiation** | Missing audit of active exporter JAR | Record `1.7.0` digests in `srx-verify` |
| **Information Disclosure** | Sensitive MBeans exposed on `/metrics` | Restrict YAML allowlist & internal network |
| **Denial of Service** | Heavy MBean regex scans stall JVM | Run `run-stress-test.sh` & cap patterns |
| **Elevation of Privilege** | Exposed RMI allows remote JVM exec | Disable remote RMI; isolate `/metrics` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Classpath conflict | High | Medium | Target JVM fails startup | Startup exception | Switch to `jmx_prometheus_isolator_javaagent` |
| Broad regex CPU spike | High | Medium | Elevated app latency | Scrape duration alert | Narrow MBean whitelist & reload |
| Exposed RMI port | Critical | Low | Remote JVM compromise | Network audit | Disable RMI & attach local agent |
| Unverified JAR swap | High | Low | Supply-chain compromise | Hash/GPG mismatch | Pin signed `1.7.0` artifact |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SREs and platform teams running JVM data stores and services with Prometheus. |
| **Positioning & Messaging** | Official Prometheus exporter converting JVM JMX MBeans into Prometheus metrics. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus/jmx_exporter` (`3,331` stars), Maven Central, and `prometheus.github.io/jmx_exporter/`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); official Prometheus community project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from teams deploying Kafka, ZooKeeper, and Java services on Prometheus. |
| **Ecosystem, Partnerships & Moats** | `1,223` forks, `10` open issues, `SIGNING_KEY.txt`, isolator agent, zero advisories. |
| **Retention, Expansion & Risks** | Gradual shift toward OpenTelemetry Java instrumentation in greenfield apps. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave JVM agents external.
* **Signed-artifact `Interop`:** Track `1.7.0` JAR digests and rule hashes inside `srx-verify` (`ADR-0008`).
* **Least-privilege scraping:** Avoid unencrypted remote RMI ports in favor of isolated local agents.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes JMX Exporter Effective Today

* Provides the official **`Apache-2.0`** Prometheus JVM exporter (`1.7.0`, `3,331` stars, `1,223` forks, `10` issues) with `SECURITY.md`, `SIGNING_KEY.txt`, classloader isolation, benchmark modules, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Java/Maven agents strictly out-of-process (`ADR-0008`).
* **Artifact receipts:** Tracks signed `1.7.0` JAR digests inside `srx-verify`.
* **Peer alignment:** Sits beside `prometheus`, `prometheus-operator`, `statsd-exporter`, and `graphite-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Attaching unverified JAR artifacts without GPG signature checks.
* Exposing remote JMX/RMI management ports over reachable networks.
* Embedding JVM runtime dependencies inside Sharbh's pure-Rust core.

---

## Primary Sources

* [prometheus/jmx_exporter Repository (Apache-2.0)](https://github.com/prometheus/jmx_exporter)
* [jmx_exporter `1.7.0` Release Notes](https://github.com/prometheus/jmx_exporter/releases/tag/1.7.0)
* [jmx_exporter `SECURITY.md`](https://github.com/prometheus/jmx_exporter/blob/main/SECURITY.md)
* [JMX Exporter Documentation](https://prometheus.github.io/jmx_exporter/)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [Prometheus Operator Dossier](../prometheus-operator/README.md)
* [StatsD Exporter Dossier](../statsd-exporter/README.md)
* [Graphite Exporter Dossier](../graphite-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
