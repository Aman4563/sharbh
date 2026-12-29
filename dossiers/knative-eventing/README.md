# Knative Eventing

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [knative/eventing](https://github.com/knative/eventing) | [knative.dev/docs/eventing](https://knative.dev/docs/eventing)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `github.com/cloudevents/sdk-go/v2 v2.16.1`, `sdk-go/observability/opentelemetry/v2 v2.16.1`, `sdk-go/sql/v2`, `sdk-go/protocol/mqtt_paho/v2`, `go.opentelemetry.io/otel v1.47.0`, `k8s.io/api v0.36.8`, `k8s.io/client-go v0.36.8`, `knative.dev/pkg`) Kubernetes event-driven CloudEvents routing runtime (`cmd/`, `pkg/`, `config/`, `docs/`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Knative Eventing** (`knative/eventing`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `knative/eventing` | SPDX `Apache-2.0` | release `knative-v1.24.1` | stars `1565` | pushed `2026-12-21` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Eventing control-plane controllers (`cmd/`) and YAML manifests (`config/`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Documentation at `knative.dev/docs/eventing`; no native console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,565` stars, `645` forks, `94` open issues, and `25` open PRs on `knative/eventing` (`main` branch, HEAD `9584c92b53` committed `2026-12-21`).
* **Verified releases:** Latest **`knative-v1.24.1`** (`2026-12-01`, PR `#9626`), alongside `knative-v1.23.2` (`2026-12-01`), `knative-v1.24.0` (`2026-10-27`), and `knative-v1.23.1` (`2026-10-08`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; repository ships **`SECURITY.md`**.
* **Companion dossier:** Pairs directly with [knative](../knative/README.md) (`knative/serving`, `knative-v1.24.2`).

---

## Core Concepts and Technical Mechanisms

* **CloudEvents native routing (`github.com/cloudevents/sdk-go/v2 v2.16.1`):** Standardizes event ingestion, broker dispatch, and trigger delivery across Kubernetes workloads using CloudEvents v2 envelopes.
* **OpenTelemetry tracing (`sdk-go/observability/opentelemetry/v2 v2.16.1`, `go.opentelemetry.io/otel v1.47.0`):** Propagates distributed trace context across asynchronous event hops, brokers, and sinks.
* **Event filtering expressions (`sdk-go/sql/v2`):** Evaluates CESQL filter predicates to route matching CloudEvents to subscribed consumers.
* **Protocol adapters (`sdk-go/protocol/mqtt_paho/v2`):** Supports alternative messaging protocol bindings alongside HTTP event delivery.
* **Shared Knative foundation (`knative.dev/pkg`):** Reuses controller scaffolding, webhook helpers, and leader-election utilities aligned with `knative/serving`.
* **Kubernetes API alignment (`k8s.io/api v0.36.8`, `k8s.io/client-go v0.36.8`):** Reconciles Brokers, Triggers, Channels, and Subscriptions on current Kubernetes `v0.36.8` client libraries.
* **Control-plane binaries (`cmd/`, `pkg/`):** Separates executable controllers and dispatchers (`cmd/`) from reusable API/reconciliation packages (`pkg/`).
* **Declarative manifests (`config/`):** Bundles CRD definitions, RBAC policies, and broker/channel installation YAML.
* **Dual-branch patch cadence (`knative-v1.24.1`, `knative-v1.23.2`):** Ships coordinated dependency updates (`#9626`) simultaneously across active minor release trains.
* **Security governance (`SECURITY.md`):** Maintains CNCF Knative vulnerability disclosure instructions with `0` active advisories on `go 1.26.0`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `knative/eventing` strictly as an optional external Kubernetes event-mesh **`Interop`** platform (`ADR-0008`).

```mermaid
flowchart LR
    Src["Event Source"] -->|"CloudEvents v2"| Broker["Knative Broker (knative-v1.24.1)"]
    Broker -->|"CESQL Trigger (otel v1.47)"| Sink["Knative Serving / Consumer"]
    Sharbh["Sharbh / srx-verify (Eventing Interop)"] --> Broker
```

---

## Release Notes and Feature Evolution

* **`knative-v1.24.1` (`2026-12-01`, `main` `9584c92b53`, pushed `2026-12-21`, `1,565` stars, `Apache-2.0`):** Upgraded dependencies (`#9626`) on the `1.24` release train.
* **`knative-v1.23.2` (`2026-12-01`):** Same-day maintenance patch keeping the `1.23` branch current.
* **`knative-v1.24.0` (`2026-10-27`) & `knative-v1.23.1` (`2026-10-08`):** Prior minor and patch releases preceding `knative-v1.24.1`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CRD manifests under `config/`, Broker/Trigger YAML specs, and controller env/ConfigMap parameters documented at `knative.dev/docs/eventing`.
* **Observability wiring:** Configure OTLP export endpoints compatible with `go.opentelemetry.io/otel v1.47.0`.
* **Trust scope:** Enforce namespace RBAC, TLS transport, and dead-letter sink policies on Brokers; align Eventing minor version with `knative/serving` (`knative-v1.24.x`).
* **Keybindings:** None; Kubernetes eventing control plane.

---

## Developer Workflow Analysis

1. **Install Eventing:** Apply `config/` manifests pinned to **`knative-v1.24.1`** matching installed `knative/serving`.
2. **Create Broker & Trigger:** Define CloudEvents routing rules with optional CESQL filters (`sdk-go/sql/v2`).
3. **Trace delivery:** Inspect OpenTelemetry spans (`otel v1.47.0`) across source, broker, and sink hops.
4. **Record receipts:** Store version parity (`1.24.x`) and dead-letter policy checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,565` stars, `645` forks, `94` open issues, and `25` open PRs on `knative/eventing` (`Apache-2.0`).
* **Event dispatch latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go control plane and broker pods).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `knative/eventing`.
* **Coordinated dependency updates:** Simultaneous patches (`knative-v1.24.1`, `knative-v1.23.2`, PR `#9626`) reflect mature CNCF release engineering alongside `SECURITY.md`.
* **Version skew risk:** Mixing `knative/eventing` and `knative/serving` minor branches causes webhook or API mismatches.
* **Operational complexity:** Managing Brokers, Channels, Triggers, dead-letter sinks, and OTLP collectors adds cluster overhead for simple HTTP services.

---

## Architectural Trade-offs and Limitations

* **Event portability vs. broker ops:** CloudEvents v2 standardizes event schemas across sources, yet production durability requires backing Channels (e.g., Kafka/RabbitMQ).
* **Heavy Kubernetes control plane:** Ideal for multi-team event meshes, overkill for single-host local developer workflows.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `1,565` stars, `SECURITY.md`. | Operational complexity for small teams. |
| CloudEvents v2 + OTel `v1.47.0` native. | Requires paired `knative/serving` minor. |

| Opportunities | Threats |
| :--- | :--- |
| Event-driven agentic/AI pipelines. | Competition from lighter queue/webhook glue. |
| Dual-branch patch hygiene (`1.23`/`1.24`). | Misconfigured dead-letter sinks dropping events. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `knative/eventing` strictly as an optional external Kubernetes event-mesh **`Interop`** target paired with `knative/serving` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Knative Eventing (`v1.24.1`) | Knative Serving (`v1.24.2`) | llm-d (`v1.1.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.0`) | Go (`go 1.26.0`) | Python + Go | Pure Rust |
| Primary role | CloudEvents broker/trigger | Scale-to-zero HTTP | Distributed LLM inference | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; operational cost stems from backing messaging brokers, OTel trace storage, and maintaining synced Knative minor versions.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes multi-source CloudEvents v2 routing across Kubernetes teams using Brokers, Triggers, and OTel tracing (`v1.47.0`).
* **SRE / operator:** Tracks synchronized minor releases (`knative-v1.24.1` / `v1.23.2`) and monitors dead-letter sinks across event pipelines.
* **Developer:** Subscribes serverless consumers to filtered events via CESQL (`sdk-go/sql/v2`) without coupling to underlying broker SDKs.
* **Switching costs and lock-in:** Low-to-moderate — CloudEvents v2 payloads stay portable, yet Trigger/Broker CRDs and CESQL filters create migration friction; churn triggers include control-plane overhead or choosing simpler native queue clients.

---

## STRIDE Threat Model

| Category | Risk in Knative Eventing (`v1.24.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged CloudEvents injected into Broker | Enforce TLS + auth/OIDC verification on ingress |
| **Tampering** | Unauthorized Trigger or Channel edits | Scope CRD write RBAC per namespace |
| **Repudiation** | Missing audit of dropped events | Trace via OTel `v1.47.0` & dead-letter sinks |
| **Information Disclosure** | Sensitive payloads leaked in traces/logs | Redact CloudEvent bodies before OTLP export |
| **Denial of Service** | Event storm saturates dispatcher pods | Set retry caps, rate limits, & dead-letter queues |
| **Elevation of Privilege** | Over-privileged event source SA | Bind minimal namespace RBAC to source adapters |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Silent event loss (no dead-letter sink) | High | Medium | Dropped business/workflow events | Failed delivery metric | Configure DLQ sink & replay events |
| `serving`/`eventing` version skew | Medium | Medium | Webhook/API reconciliation failure | Version matrix check | Align both to `knative-v1.24.x` |
| Retry storm on failing sink | High | Medium | Cascading cluster load | Dispatcher latency alert | Apply backoff limits & circuit breaking |
| Trace span leak of event PII | Medium | Low | Sensitive data in observability | OTel span scrubber | Disable payload attributes in exporters |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform teams building event-driven serverless architectures on Kubernetes. |
| **Positioning & Messaging** | Vendor-neutral CloudEvents routing and broker orchestration for Kubernetes. |
| **Distribution & Acquisition Channels** | Distributed via `knative/eventing` (`1,565` stars), `knative.dev/docs/eventing`, and CNCF. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-governed CNCF Graduated ecosystem. |
| **Sales Motion & Adoption Loop** | Adopted directly alongside `knative/serving` for serverless workloads. |
| **Ecosystem, Partnerships & Moats** | Deep CloudEvents v2, CESQL, and OpenTelemetry `v1.47.0` alignment. |
| **Retention, Expansion & Risks** | Cluster control-plane complexity can push smaller teams toward lighter queues. |

### Sharbh Counter-GTM Playbook

* **Zero broker bloat in `srxd`:** Keep Kubernetes event meshes strictly out-of-process.
* **Version parity checks:** Verify `knative/eventing` (`v1.24.1`) matches `knative/serving` (`v1.24.2`) inside `srx-verify` (`ADR-0008`).
* **Peer alignment:** Complements `knative` (Serving) and `llm-d`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Knative Eventing Effective Today

* Mature **`Apache-2.0`** CNCF event-routing runtime (`1,565` stars, `645` forks, `knative-v1.24.1`) built on `cloudevents/sdk-go/v2 v2.16.1`, `go.opentelemetry.io/otel v1.47.0`, `k8s.io v0.36.8`, CESQL filtering (`sql/v2`), `SECURITY.md`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External event-mesh `Interop`:** Keeps Go Brokers and dispatchers strictly outside Sharbh's pure-Rust core (`ADR-0008`).
* **Parity tracking:** Logs `1.24.x` parity against `knative/serving` inside `srx-verify`.
* **Peer alignment:** Sits directly beside `knative` and `llm-d`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Operating event brokers without dead-letter sinks or retry caps.
* Mixing incompatible Knative minor branches across Serving and Eventing.
* Embedding heavy Kubernetes messaging control planes inside a local-first Rust ADE.

---

## Primary Sources

* [knative/eventing Repository (Apache-2.0)](https://github.com/knative/eventing)
* [Knative Eventing Documentation](https://knative.dev/docs/eventing)
* [Knative Eventing `knative-v1.24.1` Release Notes](https://github.com/knative/eventing/releases/tag/knative-v1.24.1)

---

## Cross-References

* [Knative Serving Dossier](../knative/README.md)
* [llm-d Dossier](../llm-d/README.md)
* [Kubernetes Scheduler Plugins Dossier](../scheduler-plugins/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
