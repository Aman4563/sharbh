# Arroyo

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [ArroyoSystems/arroyo](https://github.com/ArroyoSystems/arroyo) | [arroyo.dev](https://arroyo.dev)
* **Access & License:** Open-source dual permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`) verified
* **Language / Stack:** **Rust** (`datafusion =54.1.0`, `arrow =58.4.0`, `arrow-ord`, `arrow-array`, `arrow-schema`, `arrow-json =58.4.0`, `tonic 0.14` with `zstd`/`tls-ring`/`tls-native-roots`, `tonic-prost 0.14`, `tonic-web 0.14`, `tonic-reflection 0.14`, `tower 0.5`, `tower-http 0.6`, `axum 0.7`) distributed SQL stream-processing engine (`Cargo.toml`, `crates/`, `LICENSE-APACHE`, `LICENSE-MIT`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Arroyo** (`ArroyoSystems/arroyo`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ArroyoSystems/arroyo` | SPDX `Apache-2.0` | release `v0.16.0` | stars `5115` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `arroyo` cluster/worker binaries (`crates/`) for compiling and running streaming SQL pipelines. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | Partial | Embedded HTTP/gRPC-Web API (`axum 0.7`, `tonic-web 0.14`) and docs at `arroyo.dev`. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `5,115` stars, `408` forks, `108` open issues, and `46` open PRs on `ArroyoSystems/arroyo` (`master` branch, HEAD `fbf15e9d69` committed `2026-12-16`, pushed `2026-12-28`).
* **Verified releases:** Latest **`v0.16.0`** (`2026-11-17`, over `140` PRs merged; marks GA release powering Cloudflare Basin Pipelines), after `v0.15.0` (`2025-12-01`), `v0.14.1` (`2025-06-23`), and `v0.14.0` (`2025-03-26`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; note **no root `SECURITY.md`** is present.
* **Dual license clarity:** Ships both `LICENSE-APACHE` (`Apache-2.0`) and `LICENSE-MIT` (`MIT`).

---

## Core Concepts and Technical Mechanisms

* **Distributed Rust stream SQL engine (`Cargo.toml`, `crates/`):** Executes stateful streaming SQL pipelines across worker clusters without JVM garbage-collection overhead.
* **Apache DataFusion planner (`datafusion =54.1.0`):** Compiles SQL queries into optimized vectorized physical execution plans using pinned `datafusion =54.1.0`.
* **Apache Arrow columnar memory (`arrow =58.4.0`, `arrow-array`, `arrow-schema`):** Represents streaming batches in zero-copy columnar layout with `arrow-ord` and `arrow-json` (`=58.4.0`) helpers.
* **Compressed gRPC control plane (`tonic 0.14`, `zstd`, `tls-ring`, `tls-native-roots`):** Exchanges cluster control and checkpoint metadata securely with `zstd` compression and `rustls`/`ring` TLS.
* **Protobuf & browser RPC layers (`tonic-prost 0.14`, `tonic-web 0.14`, `tonic-reflection 0.14`):** Exposes typed gRPC services directly to web dashboards and CLI clients.
* **HTTP service middleware (`axum 0.7`, `tower 0.5`, `tower-http 0.6`):** Hosts REST endpoints and API middleware cleanly in async Rust.
* **Cloudflare Basin Pipelines GA (`v0.16.0`):** `v0.16.0` (`2026-11-17`) delivered over `140` PRs focused on scalability, reliability, and performance powering Cloudflare Basin Pipelines GA.
* **Long annual stabilization cycle (`v0.15.0` -> `v0.16.0`):** Nearly one year of hardening separates `v0.15.0` (`2025-12-01`) from `v0.16.0` (`2026-11-17`).
* **Dual permissive license (`LICENSE-APACHE`, `LICENSE-MIT`):** Allows integration under `Apache-2.0` terms compatible with Sharbh's clean-room boundary.
* **Governance note:** Lacks a root `SECURITY.md` despite strong production scale (`5,115` stars, `408` forks).
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime minimal and treats `Arroyo` strictly as an optional external streaming SQL **`Interop`** engine (`ADR-0008`).

```mermaid
flowchart LR
    Src["Event Sources (Kafka / Iggy / HTTP)"] --> Arroyo["Arroyo v0.16.0 (DataFusion 54 + Arrow 58)"]
    Arroyo -->|"tonic zstd + tls-ring"| Workers["Streaming Worker Cluster"]
    Workers --> Sink["Iceberg / Basin Pipelines / Sinks"]
    Sharbh["Sharbh / srx-verify (Stream SQL Interop)"] --> Arroyo
```

---

## Release Notes and Feature Evolution

* **`v0.16.0` (`2026-11-17`, `master` `fbf15e9d69`, pushed `2026-12-28`, `5,115` stars, `Apache-2.0`):** Over `140` PRs merged targeting scalability, reliability, and performance; marks the GA release of Cloudflare Basin Pipelines.
* **`v0.15.0` (`2025-12-01`):** Prior annual milestone preceding the `v0.16.0` GA wave.
* **`v0.14.1` (`2025-06-23`) & `v0.14.0` (`2025-03-26`):** Earlier `2025` releases along the DataFusion/Arrow track.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Cluster config files, SQL pipeline definitions, and gRPC/HTTP API endpoints (`tonic-web 0.14`, `axum 0.7`) documented at `arroyo.dev`.
* **Pinned core crates:** Exact pins on `arrow =58.4.0` and `datafusion =54.1.0` keep execution plans deterministic across cluster builds.
* **Trust scope:** Streaming SQL jobs read/write external brokers and object stores; enforce `tls-ring` / `tls-native-roots` transport security and isolate sink credentials per pipeline.
* **Keybindings:** None; distributed streaming SQL engine.

---

## Developer Workflow Analysis

1. **Deploy cluster:** Launch Arroyo **`v0.16.0`** control plane and workers alongside durable checkpoint storage.
2. **Author streaming SQL:** Define windowed transforms over `arrow =58.4.0` columnar streams using `datafusion =54.1.0` SQL.
3. **Wire TLS & compression:** Enable `zstd` and `tls-ring` across inter-worker `tonic 0.14` gRPC links.
4. **Archive receipts:** Record `v0.16.0` image digests and sink credential scopes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,115` stars, `408` forks, `108` open issues, and `46` open PRs on `ArroyoSystems/arroyo` (`LICENSE-APACHE` / `LICENSE-MIT`).
* **Throughput / checkpoint latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external worker cluster).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `ArroyoSystems/arroyo`.
* **Missing root `SECURITY.md`:** High-profile project (`5,115` stars) lacks a root `SECURITY.md` disclosure policy file.
* **Long release spacing:** Almost a full year elapsed between `v0.15.0` (`2025-12-01`) and `v0.16.0` (`2026-11-17`), concentrating major changes into big release jumps.
* **Credentialed pipeline surface:** Connecting SQL pipelines to cloud object stores and brokers requires strict per-job IAM boundaries.

---

## Architectural Trade-offs and Limitations

* **Rust Arrow/DataFusion efficiency vs. ecosystem breadth:** Avoids Apache Flink JVM overhead, yet ships fewer legacy enterprise connectors than Flink.
* **Exact version pins (`=`):** Pinning `arrow =58.4.0` and `datafusion =54.1.0` keeps stable builds while delaying independent transitive upgrades.
* **External `Interop` vs. embedded crate:** Kept strictly out-of-process to avoid pulling DataFusion/Arrow compile weight into Sharbh (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`** & **`MIT`**, `5,115` stars. | No root `SECURITY.md` file. |
| Powers Cloudflare Basin Pipelines GA. | ~1-year gap (`v0.15.0` -> `v0.16.0`). |

| Opportunities | Threats |
| :--- | :--- |
| Vectorized Arrow + DataFusion SQL speed. | Large upgrade jumps between tags. |
| Clean `tonic 0.14` + `tls-ring` transport. | Heavy Flink connector ecosystem moat. |

* **Strategic takeaway:** Keep `Arroyo` strictly as an optional external pure-Rust streaming SQL **`Interop`** engine (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Arroyo (`v0.16.0`) | Apache Iggy (`server-0.10.0`) | Linkerd2 Proxy (`v2.381.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` & `MIT` | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`datafusion 54`) | Rust (`1.95`, `io-uring`) | Rust (`edition 2021`) | Pure Rust |
| Primary role | Stream SQL engine | Message streaming broker | L4/L7 mesh sidecar proxy | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual-permissive OSS license; lowers compute and memory spend vs. JVM Flink clusters while running outside Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Operates real-time streaming SQL pipelines backed by `arrow 58.4.0` and `datafusion 54.1.0` without JVM clusters.
* **SRE / operator:** Tracks `v0.16.0` stability, checkpoint storage health, and `tls-ring` encryption across worker links.
* **Developer:** Writes SQL transforms over live streams (for example, feeding Iceberg/Basin tables) with zero Java boilerplate.
* **Switching costs and lock-in:** Moderate — SQL and Arrow/Iceberg outputs stay portable, yet custom connector configs and state checkpoints create migration friction; churn triggers include missing `SECURITY.md` or infrequent release cadence.

---

## STRIDE Threat Model

| Category | Risk in Arroyo (`v0.16.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthenticated gRPC/HTTP SQL submission | Enforce auth + `tls-ring` on `tonic`/`axum` |
| **Tampering** | Unauthorized pipeline SQL modification | Restrict control-plane API RBAC |
| **Repudiation** | Unrecorded SQL job deploys | Archive job specs & `v0.16.0` digest in `srx-verify` |
| **Information Disclosure** | Over-scoped sink credentials in jobs | Use per-pipeline least-privilege secrets |
| **Denial of Service** | Unbounded windowed state OOM | Configure state TTLs & memory limits |
| **Elevation of Privilege** | Missing `SECURITY.md` slows triage | Monitor upstream commits & tag advisories |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unbounded SQL window state OOM | High | Medium | Crashed worker pipeline | Memory/checkpoint alert | Bound window TTL & replay checkpoint |
| Slow security bump between tags | Medium | Medium | Stale transitive crate deps | `Cargo.lock` scan | Rebuild pinned branch / track upstream |
| Checkpoint object-store outage | High | Low | Paused stateful recovery | Checkpoint failure alert | Restore bucket access & resume |
| `tonic-reflection` info leak | Low | Low | Exposed RPC schema metadata | Network exposure audit | Disable reflection on public listeners |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data platform teams replacing Apache Flink with cloud-native Rust stream SQL. |
| **Positioning & Messaging** | Distributed stream processing engine built in Rust on Apache Arrow and DataFusion. |
| **Distribution & Acquisition Channels** | Distributed via `ArroyoSystems/arroyo` (`5,115` stars), `arroyo.dev`, and Cloudflare Basin Pipelines. |
| **Pricing, Packaging & Monetization** | Free `Apache-2.0` / `MIT` OSS (`$0`); powers commercial Cloudflare Basin Pipelines GA. |
| **Sales Motion & Adoption Loop** | Adopted through DataFusion/Arrow affinity and Cloudflare production proof points. |
| **Ecosystem, Partnerships & Moats** | Cloudflare production backing (`v0.16.0`), `datafusion 54`, and `arrow 58`. |
| **Retention, Expansion & Risks** | Annual release spacing and missing root `SECURITY.md`. |

### Sharbh Counter-GTM Playbook

* **Zero DataFusion bloat in `srxd`:** Keep streaming SQL clusters strictly out-of-process (`ADR-0008`).
* **Strict license hygiene:** Consume concepts under `Apache-2.0` (`LICENSE-APACHE`).
* **Peer alignment:** Sits beside `iggy` and `linkerd2-proxy`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Arroyo Effective Today

* Production-proven **`Apache-2.0`** and **`MIT`** Rust streaming SQL engine (`5,115` stars, `408` forks, `v0.16.0` with `>140` PRs powering Cloudflare Basin Pipelines GA) using `datafusion =54.1.0`, `arrow =58.4.0`, `tonic 0.14` (`zstd`/`tls-ring`), `axum 0.7`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External streaming SQL `Interop`:** Keeps Arrow/DataFusion worker clusters completely outside Sharbh's lightweight ADE workspace (`ADR-0008`).
* **Governance tracking:** Flags missing root `SECURITY.md` inside `srx-verify`.
* **Peer alignment:** Complements `iggy` and `linkerd2-proxy`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Publishing `5,000+` star infrastructure repos without a root `SECURITY.md`.
* Holding back fixes inside year-long gaps between release tags.
* Embedding heavy analytics/streaming engines inside a local-first developer ADE.

---

## Primary Sources

* [ArroyoSystems/arroyo Repository (Apache-2.0 / MIT)](https://github.com/ArroyoSystems/arroyo)
* [Arroyo Official Website](https://arroyo.dev)
* [Arroyo `v0.16.0` Release Notes](https://github.com/ArroyoSystems/arroyo/releases/tag/v0.16.0)

---

## Cross-References

* [Apache Iggy Dossier](../iggy/README.md)
* [Linkerd2 Proxy Dossier](../linkerd2-proxy/README.md)
* [Knative Eventing Dossier](../knative-eventing/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
