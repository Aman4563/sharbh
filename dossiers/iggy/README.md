# Apache Iggy

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [apache/iggy](https://github.com/apache/iggy) | [iggy.apache.org](https://iggy.apache.org)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Rust** (`rust-version = "1.95"`, `compio 0.19.2`, `compio-buf 0.8.3`, `compio-quic 0.8.2`, `compio-ws 0.4.0`, `io-uring 0.7.15`, `axum 0.8.9`, `axum-server 0.9.2` with `tls-rustls`, `hyper 1.12.0`, `hyper-util 0.1.21`, `clap 4.6.7`, `clap_complete 4.6.11`, `opentelemetry 0.33.1`, `opentelemetry-appender-tracing 0.33.1`) high-throughput persistent message-streaming server (`Cargo.toml`, `Dockerfile`, `LICENSE`, `SECURITY.md`, `docs/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Iggy** (`apache/iggy`, alias `iggy-rs/iggy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/iggy` | SPDX `Apache-2.0` | release `server-0.10.0` | stars `5485` | pushed `2026-12-29` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Server binary and CLI tooling built with `clap 4.6.7` and `clap_complete 4.6.11`. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | Partial | HTTP/WebSocket API via `axum 0.8.9` and docs at `iggy.apache.org`. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `5,485` stars, `587` forks, `100` open issues, and `57` open PRs on `apache/iggy` (`master` branch, HEAD `0ca1311711` committed and pushed `2026-12-29`).
* **Verified releases:** Latest **`server-0.10.0`** (`2026-11-07`), after `server-0.9.0` (`2026-09-18`), `server-0.8.0` (`2026-04-22`), and `server-0.7.0` (`2026-02-25`).
* **Verified redirect alias:** `iggy-rs/iggy` redirects to `apache/iggy` (verified `2026-12-29`, Apache Incubating transition).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; repository ships **`SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Pure-Rust streaming broker (`Cargo.toml`, `rust-version = "1.95"`):** Implements persistent, partitioned message streaming directly in Rust as an Apache Incubating alternative to JVM brokers.
* **Completion-based `io_uring` runtime (`compio 0.19.2`, `compio-buf 0.8.3`, `io-uring 0.7.15`):** Replaces epoll-style async overhead with thread-per-core completion I/O for low-latency disk and network writes.
* **Multi-protocol transport (`compio-quic 0.8.2`, `compio-ws 0.4.0`):** Supports TCP, QUIC, WebSocket, and HTTP endpoints inside a single server binary.
* **TLS-terminated HTTP server (`axum 0.8.9`, `axum-server 0.9.2`, `tls-rustls`):** Serves control and ingestion REST endpoints using pure-Rust `rustls` termination.
* **Modern Hyper core (`hyper 1.12.0`, `hyper-util 0.1.21`):** Uses `hyper 1.12.0` server helpers for HTTP/1 and HTTP/2 connection pooling.
* **Ergonomic CLI & shell completions (`clap 4.6.7`, `clap_complete 4.6.11`):** Generates shell completions and structured CLI commands across server and client workflows.
* **Native OpenTelemetry export (`opentelemetry 0.33.1`, `opentelemetry-appender-tracing 0.33.1`):** Emits distributed traces and structured log telemetry cleanly over OTLP.
* **Container packaging (`Dockerfile`, `docs/`):** Ships reproducible container definitions alongside Apache documentation at `iggy.apache.org`.
* **Zero-JVM footprint advantage:** Avoids garbage-collection pause spikes compared with Kafka or Pulsar deployments.
* **Governance continuity (`SECURITY.md`, `iggy-rs/iggy`):** Tracks formal Apache Incubating disclosure policy after migrating from `iggy-rs/iggy`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its local-first runtime lightweight and treats **`Apache-2.0`** `Apache Iggy` strictly as an optional external message-streaming **`Interop`** broker (`ADR-0008`).

```mermaid
flowchart LR
    Prod["Producer (TCP / QUIC / WS / HTTP)"] --> Iggy["Apache Iggy (server-0.10.0)"]
    Iggy -->|"compio + io-uring"| Log["Persistent Partition Log"]
    Log --> Cons["Consumer Groups"]
    Iggy -->|"opentelemetry 0.33.1"| OTel["OTLP Telemetry"]
    Sharbh["Sharbh / srx-verify (Streaming Interop)"] --> Iggy
```

---

## Release Notes and Feature Evolution

* **`server-0.10.0` (`2026-11-07`, `master` `0ca1311711`, pushed `2026-12-29`, `5,485` stars, `Apache-2.0`):** Latest Apache Incubating server milestone aligned with `compio 0.19.2`, `io-uring 0.7.15`, `axum 0.8.9`, and `opentelemetry 0.33.1`.
* **`server-0.9.0` (`2026-09-18`) & `server-0.8.0` (`2026-04-22`):** Earlier `2026` releases maturing the Apache Iggy broker and simulator tooling.
* **`server-0.7.0` (`2026-02-25`):** Baseline release leading into the `0.8`–`0.10` cycle.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Server TOML configs, `clap 4.6.7` CLI flags, environment overrides, and `Dockerfile` deployment settings documented at `iggy.apache.org`.
* **Transport selection:** Toggle TCP, QUIC (`compio-quic`), WebSocket (`compio-ws`), or HTTP (`axum` + `tls-rustls`).
* **Trust scope:** Enforce TLS (`tls-rustls`) on client listeners, isolate persistent storage volumes, and follow Apache `SECURITY.md` advisories; note `rust-version = "1.95"` for source builds.
* **Keybindings:** None; streaming server daemon and CLI.

---

## Developer Workflow Analysis

1. **Provision broker:** Deploy `apache/iggy` **`server-0.10.0`** container or build from source (`rust-version = "1.95"`).
2. **Choose transport:** Connect producers/consumers via QUIC (`compio-quic`), TCP, WebSocket, or HTTPS (`tls-rustls`).
3. **Wire observability:** Export traces and logs via `opentelemetry 0.33.1` to your OTLP collector.
4. **Archive receipts:** Record broker digest, transport TLS mode, and `iggy-rs/iggy` alias hygiene inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,485` stars, `587` forks, `100` open issues, and `57` open PRs on `apache/iggy` (`Apache-2.0`).
* **Throughput / p99 latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external server process).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `apache/iggy`.
* **Apache Incubating governance:** Ships `SECURITY.md` and follows ASF disclosure and release processes.
* **Pre-`1.0` maturity:** Release tags remain at `server-0.10.0`, indicating ongoing protocol/storage evolution before `1.0` GA stability.
* **High Rust MSRV (`1.95`):** Requires a newer Rust compiler than Sharbh's rolling `1.92.0+` baseline if compiled from source.

---

## Architectural Trade-offs and Limitations

* **`io_uring` performance vs. kernel floor:** Completion-based `compio`/`io-uring` unlocks strong Linux throughput, yet older kernels or restricted container seccomp profiles can block `io_uring` syscalls.
* **Young ecosystem vs. Kafka incumbents:** Fewer third-party connectors exist relative to mature JVM streaming platforms.
* **External `Interop` vs. embedded crate:** Kept strictly out-of-process from Sharbh's local-first ADE (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `5,485` stars, `SECURITY.md`. | Pre-`1.0` (`server-0.10.0`) evolution. |
| Pure Rust `compio` + `io-uring` + QUIC. | High MSRV (`1.95`); `io_uring` kernel floor. |

| Opportunities | Threats |
| :--- | :--- |
| Lower-RSS replacement for JVM brokers. | Restricted seccomp blocking `io_uring`. |
| Apache Incubating community growth. | Smaller connector ecosystem vs. Kafka. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Apache Iggy` strictly as an optional external pure-Rust streaming **`Interop`** broker (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Apache Iggy (`server-0.10.0`) | Arroyo (`v0.16.0`) | Linkerd2 Proxy (`v2.381.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | `Apache-2.0` & `MIT` | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`1.95`, `io-uring`) | Rust (`datafusion`) | Rust (`edition 2021`) | Pure Rust |
| Primary role | Message streaming broker | Stream SQL engine | L4/L7 mesh sidecar proxy | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; substantially reduces JVM memory overhead while running outside Sharbh's core footprint.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Runs persistent multi-protocol (`TCP`/`QUIC`/`WS`/`HTTP`) streaming infrastructure without JVM GC tuning.
* **SRE / operator:** Tracks Apache Incubating releases (`server-0.10.0`), `tls-rustls` enforcement, and `opentelemetry 0.33.1` metrics.
* **Developer:** Publishes and consumes event streams rapidly using `clap` CLI tools and multi-transport SDKs.
* **Switching costs and lock-in:** Moderate — moving off Kafka-wire ecosystems requires rewriting client SDK calls; migration friction involves stream migration and connector gaps, while churn triggers include `io_uring` host blocks or pre-`1.0` breaking wire updates.

---

## STRIDE Threat Model

| Category | Risk in Apache Iggy (`server-0.10.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthenticated TCP/QUIC/WS clients | Enforce `tls-rustls` & token auth |
| **Tampering** | Unverified stream data at rest | Protect persistent volumes & backups |
| **Repudiation** | Missing audit trail of admin actions | Export OTel `0.33.1` logs to `srx-verify` |
| **Information Disclosure** | Plaintext streaming traffic | Require TLS on HTTP/QUIC/TCP listeners |
| **Denial of Service** | Flooded partitions exhaust disk/I/O | Enforce quotas, retention, & rate limits |
| **Elevation of Privilege** | Restricted host enabling unsafe `io_uring` | Validate kernel/seccomp policy on nodes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Seccomp blocks `io_uring` syscall | Medium | Medium | Broker startup failure | Container startup log | Allow scoped `io_uring` or fallback |
| Disk exhaustion on un-retained stream | High | Medium | Halted producer ingestion | Disk usage alert | Enforce retention policies & expand disk |
| Pre-`1.0` wire protocol mismatch | Medium | Medium | Client/server error | SDK version check | Pin matching client & `server-0.10.0` |
| MSRV `1.95` source build failure | Low | Low | Broken CI build | `rustc --version` check | Use prebuilt release or Rust `1.95+` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Low-latency platform and backend teams replacing heavy JVM streaming brokers. |
| **Positioning & Messaging** | Hyper-efficient Rust message streaming platform under Apache Incubator. |
| **Distribution & Acquisition Channels** | Distributed via `apache/iggy` (`5,485` stars), `iggy.apache.org`, and `iggy-rs/iggy` redirect. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-governed Apache Incubating project. |
| **Sales Motion & Adoption Loop** | Strong developer interest via `5,485` stars and QUIC/Rust benchmarks. |
| **Ecosystem, Partnerships & Moats** | Apache Software Foundation umbrella, `compio` + `io-uring`, and multi-protocol server. |
| **Retention, Expansion & Risks** | Pre-`1.0` protocol maturity and `io_uring` kernel requirements gate enterprise rollout. |

### Sharbh Counter-GTM Playbook

* **Zero broker bloat in `srxd`:** Keep streaming servers strictly external to Sharbh's local-first ADE (`ADR-0008`).
* **Architectural study:** Mirror `apache/iggy`'s pure-Rust `rustls` and `opentelemetry 0.33.1` hygiene.
* **Alias hygiene:** Track `iggy-rs/iggy` -> `apache/iggy` automatically in `dossiers/sources.md`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Iggy Effective Today

* High-velocity **`Apache-2.0`** Apache Incubating Rust streaming broker (`5,485` stars, `587` forks, `server-0.10.0`, pushed `2026-12-29`) built on `compio 0.19.2`, `io-uring 0.7.15`, `compio-quic 0.8.2`, `axum 0.8.9`, `hyper 1.12.0`, `opentelemetry 0.33.1`, `SECURITY.md`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External streaming `Interop`:** Keeps message brokers and their `1.95` MSRV strictly out-of-process (`ADR-0008`).
* **Alias tracking:** Records `iggy-rs/iggy` -> `apache/iggy` inside `dossiers/sources.md`.
* **Peer alignment:** Complements `arroyo` and `linkerd2-proxy`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring `io_uring` syscalls without fallback on locked-down container sandboxes.
* Shipping pre-`1.0` brokers without explicit retention and protocol-version pinning.
* Bundling external broker daemons inside a lightweight developer ADE.

---

## Primary Sources

* [apache/iggy Repository (Apache-2.0)](https://github.com/apache/iggy)
* [Apache Iggy Official Website](https://iggy.apache.org)
* [Apache Iggy `server-0.10.0` Release Notes](https://github.com/apache/iggy/releases/tag/server-0.10.0)
* [Apache Iggy `SECURITY.md`](https://github.com/apache/iggy/blob/master/SECURITY.md)

---

## Cross-References

* [Arroyo Dossier](../arroyo/README.md)
* [Linkerd2 Proxy Dossier](../linkerd2-proxy/README.md)
* [Knative Eventing Dossier](../knative-eventing/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
