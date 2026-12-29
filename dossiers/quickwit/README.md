# Quickwit

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [quickwit-oss/quickwit](https://github.com/quickwit-oss/quickwit) | [quickwit.io](https://quickwit.io)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified; ships `LICENSE-3rdparty.csv`)
* **Language / Stack:** **Rust** (`quickwit/Cargo.toml`, `resolver = "2"`, 35+ crates) cloud-native search engine for logs, traces, and OTEL data on object storage (`Dockerfile`, `docker-compose.yml`, `monitoring/`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Quickwit** (`quickwit-oss/quickwit`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `quickwit-oss/quickwit` | SPDX `Apache-2.0` | release `v0.9.3` | stars `11,895` | pushed `2026-12-26` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `quickwit-cli` binary drives indexing, cluster serving, index management, and diagnostics. |
| **TUI** | None | No bundled terminal UI. |
| **Desktop GUI** | None | No bundled desktop app. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | Partial | HTTP/REST API and Jaeger/search endpoints via `quickwit-serve` plus docs at `quickwit.io`. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `11,895` stars, `661` forks, `898` open issues, and `100+` open PRs on `quickwit-oss/quickwit` (`main` branch, HEAD `fa65761370` committed `2026-12-24`, pushed `2026-12-26`).
* **Verified releases:** Latest **`v0.9.3`** (`2026-10-22`), after `v0.9.2` (`2026-10-16`), `v0.9.1` (`2026-09-23`), and `v0.9.0` (`2026-07-25`).
* **Live Security Advisories (`2` + CA patch, verified `2026-12-29`):** Ships root `SECURITY.md`; mandatory version floor **`>= v0.9.3`** covers critical RCE (`GHSA-g85h-2988-4cv8`), high DoS (`GHSA-55pj-w5q5-r3m6`), and `emSign ECC Root CA - G3` removal (`RUSTSEC-2026-0381`–`0383`).

---

## Core Concepts and Technical Mechanisms

* **Multi-crate Rust workspace (`quickwit/Cargo.toml`, `resolver = "2"`):** Organizes 35+ cohesive crates separating ingestion, indexing, compaction, metadata, search, and transport layers.
* **Actor-based runtime (`quickwit-actors`):** Coordinates indexing pipelines, janitors, and control-plane tasks with bounded mailbox backpressure and explicit lifecycle supervision.
* **Stateless object-storage search (`quickwit-storage`, `quickwit-directories`):** Stores immutable Tantivy-style splits directly on S3-compatible buckets rather than attaching large local SSD volumes.
* **OpenTelemetry and Jaeger ingestion (`quickwit-opentelemetry`, `quickwit-jaeger`):** Accepts OTLP logs/traces and exposes Jaeger-compatible query surfaces for cloud-native observability stacks.
* **Decoupled ingest and indexing (`quickwit-ingest`, `quickwit-indexing`, `quickwit-compaction`):** Buffers writes independently from background split indexing and merge compaction pipelines.
* **Cluster coordination and metastore (`quickwit-cluster`, `quickwit-control-plane`, `quickwit-metastore`):** Schedules shard assignments, tracks split states, and exposes cluster topology across searchers and indexers.
* **Distributed query and HTTP serving (`quickwit-query`, `quickwit-search`, `quickwit-serve`):** Executes fan-out leaf queries over remote object stores and serves REST/gRPC search traffic.
* **RPC transport layer (`quickwit-transport`, `quickwit-proto`):** Connects cluster peers using typed protobuf definitions for ingest, search, and control-plane RPCs.
* **CLI and deployment artifacts (`quickwit-cli`, `Dockerfile`, `docker-compose.yml`, `monitoring/`):** Packages local single-node experiments, containerized deployments, and Prometheus monitoring dashboards.
* **Supply-chain transparency (`LICENSE-3rdparty.csv`, `SECURITY.md`):** Documents transitive third-party licenses and maintains a formal vulnerability disclosure policy in the repo root.
* **TLS root-store hardening (`v0.9.3`):** Removes compromised `emSign ECC Root CA - G3` intermediates to address `RUSTSEC-2026-0381`, `RUSTSEC-2026-0382`, and `RUSTSEC-2026-0383`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its local-first ADE lean with SQLite/JSONL telemetry and invokes **`Apache-2.0`** Quickwit strictly as an optional external log/trace search backend **`Interop`** (`ADR-0008`), gated at **`>= v0.9.3`**.

```mermaid
flowchart LR
    Sources["OTLP / Kafka / JSON Logs"] --> Ingest["quickwit-ingest & quickwit-indexing"]
    Ingest --> Storage["Object Storage Splits (quickwit-storage)"]
    Storage --> Search["quickwit-search & quickwit-serve (v0.9.3)"]
    Sharbh["Sharbh / srx-verify (Telemetry Interop >= v0.9.3)"] --> Search
```

---

## Release Notes and Feature Evolution

* **`v0.9.3` (`2026-10-22`, `main` `fa65761370`, `11,895` stars, `Apache-2.0`):** Security patch rejecting TLS certificate chains through compromised `emSign` intermediates (`RUSTSEC-2026-0381`, `RUSTSEC-2026-0382`, `RUSTSEC-2026-0383`) by removing `emSign ECC Root CA - G3`.
* **`v0.9.2` (`2026-10-16`):** Patched critical unauthenticated RCE `GHSA-g85h-2988-4cv8` via Kafka source `client_params` in Linux release binaries.
* **`v0.9.1` (`2026-09-23`):** Patched high-severity DoS `GHSA-55pj-w5q5-r3m6` caused by unbounded trace search limits following `v0.9.0` (`2026-07-25`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Cluster and index YAML manifests under `config/` plus CLI flags exposed by `quickwit-cli`.
* **Trust scope:** Enforce minimum version **`>= v0.9.3`** across all cluster deployments; disable unauthenticated ingestion endpoints, restrict Kafka `client_params`, and isolate object-storage IAM permissions per index.
* **Keybindings:** None; headless server and CLI tool.

---

## Developer Workflow Analysis

1. **Enforce version floor:** Pin Quickwit binaries and container digests to **`>= v0.9.3`** before deploying any log or trace cluster.
2. **Configure object storage:** Define index doc-mappers (`quickwit-doc-mapper`) and bucket URIs inside YAML manifests under `config/`.
3. **Stream OTLP telemetry:** Route CI or production OTLP traces and logs into `quickwit-opentelemetry` with authenticated reverse proxies.
4. **Query and archive:** Run search/trace lookups through `quickwit-serve` and record incident queries inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `11,895` stars, `661` forks, `898` open issues, and `100+` open PRs on `quickwit-oss/quickwit` (`Apache-2.0`).
* **Query latency / ingest throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external distributed server cluster).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`2` + `v0.9.3` CA patch, verified `2026-12-29`):**
  * `GHSA-g85h-2988-4cv8` `[critical]` (`2026-10-16`, `>= 0.4.0, < 0.9.2`, patched `0.9.2`): Unauthenticated remote command execution via Kafka source `client_params` in Linux release binaries.
  * `GHSA-55pj-w5q5-r3m6` `[high]` (`2026-09-23`, `>= 0.5.0, < 0.9.1`, patched `0.9.1`): Unauthenticated denial of service via unbounded trace search limits.
  * `v0.9.3` TLS root-store patch (`2026-10-22`): Removes `emSign ECC Root CA - G3` (`RUSTSEC-2026-0381`, `RUSTSEC-2026-0382`, `RUSTSEC-2026-0383`).
* **Mandatory version gate:** Block every deployment below **`>= v0.9.3`** inside CI and `srx-verify`.
* **Operational backlog:** `898` open issues and `100+` open PRs signal significant maintenance surface across 35+ crates.
* **TLS endpoint fallout:** Endpoints chaining to `emSign ECC Root CA - G3` fail verification after upgrading to `v0.9.3`.

---

## Architectural Trade-offs and Limitations

* **Object-storage cost vs. sub-millisecond tail latency:** Cuts SSD storage bills sharply for logs and traces, while cold split fetches add remote I/O latency compared to RAM-heavy clusters.
* **Stateless Rust cluster vs. embedded ADE telemetry:** Great for fleet-wide observability, but far heavier than Sharbh's local-first single-developer runtime.
* **External `Interop` vs. embedded crate:** Kept strictly out-of-process from Sharbh's workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `11,895` stars, pure Rust. | Critical RCE (`GHSA-g85h-2988-4cv8`) in `< 0.9.2`. |
| Stateless object-storage cost efficiency. | `898` open issues across 35+ crates. |

| Opportunities | Threats |
| :--- | :--- |
| Native OTLP and Jaeger search drop-in. | Unauthenticated endpoints expose DoS/RCE risk. |
| Fast security patch cadence (`v0.9.1`–`v0.9.3`). | Overlap with Loki, ClickHouse, and OpenObserve. |

* **Strategic takeaway:** Keep **`Apache-2.0`** Quickwit strictly as an optional external observability **`Interop`** backend (`ADR-0008`), gated at **`>= v0.9.3`**.

---

## Competitive Positioning and TCO

| Dimension | Quickwit (`v0.9.3`) | cargo-deny (`0.22.3`) | Conftest (`v0.71.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`resolver = "2"`) | Rust (`edition = "2024"`) | Go (`go 1.26.8`) | Pure Rust |
| Primary role | Log & trace search engine | Rust dependency checker | Rego config policy CLI | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; cuts storage cost vs. Elasticsearch by keeping cold splits on object storage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Runs object-storage-backed log and trace search clusters replacing costly disk-heavy observability stacks.
* **SRE / operator:** Upgrades deployments to **`>= v0.9.3`**, bounds trace queries, and isolates Kafka/OTLP ingestion behind auth gateways.
* **Developer:** Queries CI logs and distributed traces via `quickwit-serve` REST/Jaeger endpoints without provisioning local search daemons.
* **Switching costs and lock-in:** Medium — object-storage splits use Quickwit-specific metadata (`quickwit-metastore`); migration friction involves re-indexing or dual-writing OTLP pipelines, and churn triggers include Kafka RCE exposure, slow issue triage, or standardization on Loki/ClickHouse.

---

## STRIDE Threat Model

| Category | Risk in Quickwit (`v0.9.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Compromised `emSign` CA TLS chains | Gate **`>= v0.9.3`** (`RUSTSEC-2026-0381`–`0383`) |
| **Tampering** | Unauthorized index modification via open API | Require authenticated gateway + IAM scope |
| **Repudiation** | Unlogged search or retention deletes | Archive query/audit receipts in `srx-verify` |
| **Information Disclosure** | Exposed trace/log data without tenant auth | Enforce RBAC proxy and encrypted buckets |
| **Denial of Service** | Unbounded trace search (`GHSA-55pj-w5q5-r3m6`) | Enforce **`>= v0.9.3`** + rate-limit search APIs |
| **Elevation of Privilege** | Kafka `client_params` RCE (`GHSA-g85h-2988-4cv8`) | Block `< 0.9.2`; sandbox worker pods |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched `< 0.9.2` Kafka RCE | Critical | Medium | Full indexer host compromise | `srx-verify` version gate | Upgrade to **`v0.9.3+`** and rotate creds |
| Unbounded trace query DoS | High | Medium | Searcher OOM / outage | Memory & latency alerts | Upgrade **`>= v0.9.3`** + enforce limits |
| `emSign` cert verification failure | Medium | Low | Blocked TLS egress/peers | TLS handshake error logs | Rotate affected certs to trusted CA |
| Object-store IAM misconfiguration | High | Low | Leaked or wiped splits | Bucket access audit | Restrict least-privilege IAM role |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SRE, observability, and platform teams seeking lower-cost log and trace search on S3. |
| **Positioning & Messaging** | Cloud-native Rust search engine delivering sub-second queries directly over object storage. |
| **Distribution & Acquisition Channels** | Distributed via `quickwit-oss/quickwit` (`11,895` stars), `quickwit.io`, Docker, and Helm. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); enterprise observability offerings sit alongside core OSS. |
| **Sales Motion & Adoption Loop** | Drop-in OTLP/Jaeger endpoint cutting Elasticsearch storage costs immediately. |
| **Ecosystem, Partnerships & Moats** | Pure-Rust 35-crate architecture, Tantivy search lineage, and object-storage economics. |
| **Retention, Expansion & Risks** | Large issue backlog (`898`) and strong competition from ClickHouse, Loki, and OpenObserve. |

### Sharbh Counter-GTM Playbook

* **Keep ADE local-first:** Never require a distributed search cluster for single-developer workflows (`ADR-0008`).
* **Enforce `>= v0.9.3` gate:** Block vulnerable `< 0.9.3` Quickwit targets inside `srx-verify` checks.
* **Peer alignment:** Sits beside `arroyo`, `iggy`, and `opentelemetry-ebpf-instrumentation`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Quickwit Effective Today

* Popular **`Apache-2.0`** pure-Rust search engine (`11,895` stars, `661` forks, `v0.9.3`) built on 35+ crates with actor supervision (`quickwit-actors`), stateless object-storage splits, native OTLP/Jaeger endpoints, `LICENSE-3rdparty.csv`, root `SECURITY.md`, and rapid security fixes (`v0.9.1`–`v0.9.3`).

### 2. How Sharbh Outperforms or Uses It

* **External telemetry `Interop`:** Connects to operator-managed Quickwit **`>= v0.9.3`** clusters only when teams export OTLP logs/traces remotely (`ADR-0008`).
* **Zero cluster bloat in core:** Keeps Sharbh's single-node footprint under its `<= 180 MiB` PSS budget without embedding `quickwit-cluster`.
* **Peer alignment:** Sits beside `iggy`, `arroyo`, and `conftest`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing unauthenticated ingestion or search endpoints capable of unbounded resource exhaustion.
* Passing raw untrusted source parameters (`client_params`) into subprocess or native plugin loaders.
* Bundling stale root CA certificates after intermediate compromises (`emSign ECC Root CA - G3`).

---

## Primary Sources

* [quickwit-oss/quickwit Repository (Apache-2.0)](https://github.com/quickwit-oss/quickwit)
* [Quickwit Documentation](https://quickwit.io)
* [Quickwit `v0.9.3` Release Notes](https://github.com/quickwit-oss/quickwit/releases/tag/v0.9.3)

---

## Cross-References

* [Apache Iggy Dossier](../iggy/README.md)
* [Arroyo Dossier](../arroyo/README.md)
* [Conftest Dossier](../conftest/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
