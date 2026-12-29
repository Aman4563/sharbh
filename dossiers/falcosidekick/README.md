# Falcosidekick

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [falcosecurity/falcosidekick](https://github.com/falcosecurity/falcosidekick)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.11`, `go.opentelemetry.io/otel v1.47.0`, `google.golang.org/grpc v1.85.0`, `k8s.io/client-go v0.37.3`, `prometheus/client_golang v1.25.0`) event fan-out companion for Falco runtime security alerts (`cmd/`, `internal/`, `docs/`, `config_example_outputs.yaml`, `config_example_sidekick.yaml`, `Dockerfile`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Falcosidekick** (`falcosecurity/falcosidekick`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `falcosecurity/falcosidekick` | SPDX `Apache-2.0` | release `2.35.1` | stars `715` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | HTTP/gRPC forwarding daemon (`cmd/`) configured via YAML (`config_example_sidekick.yaml`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Optional companion UI lives separately; docs in `docs/`. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `715` stars, `247` forks, `11` open issues, and `32` open PRs on `falcosecurity/falcosidekick` (`master` branch, HEAD `84c0f1da4e` committed `2026-12-14`, pushed `2026-12-28`).
* **Verified releases:** Latest stable **`2.35.1`** (`2026-10-26`), plus prerelease `v3.0.0-beta.1` (`2026-11-12`), `2.35.0` (`2026-08-31`), and `2.34.1` (`2026-06-04`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; note **no root `SECURITY.md`** is present.
* **Companion dossier:** Direct fan-out router pairing with [falco](../falco/README.md).

---

## Core Concepts and Technical Mechanisms

* **Alert fan-out daemon (`cmd/`, `internal/`):** Receives Falco runtime security events once and forwards them concurrently to dozens of downstream SIEM, chat, queue, and OTLP targets.
* **OpenTelemetry log export (`go.opentelemetry.io/otel v1.47.0`):** Exports structured Falco alerts over OTLP gRPC (`google.golang.org/grpc v1.85.0`) into central observability pipelines.
* **OTLP CA & client-cert env fix (`2.35.1`):** Fixed OTLP gRPC log export ignoring CA and client certificates supplied through environment variables.
* **OTLP backpressure CPU-spin fix (`2.35.1`):** Updated the OTLP log batch processor to eliminate CPU spin loops under slow exporter backpressure.
* **eMudhra CA trust refresh (`2.35.1`):** Refreshed container CA trust bundles to include eMudhra distrust updates and bumped minimum source build toolchain to Go `1.26.10` (`master` tracks `go 1.26.11`).
* **Output configuration schema (`config_example_outputs.yaml`, `config_example_sidekick.yaml`):** Separates sink target configs cleanly from core listener/retry settings.
* **Kubernetes client integration (`k8s.io/client-go v0.37.3`):** Supports Kubernetes enrichment and sink integrations against fresh `v0.37.3` client APIs.
* **Operational telemetry (`prometheus/client_golang v1.25.0`):** Exposes forwarded alert counts, drop counters, and output latency metrics.
* **Next-gen v3 beta (`v3.0.0-beta.1`, `2026-11-12`):** Signals active evolution toward the `3.0` architecture alongside stable `2.35.1`.
* **Container & docs layout (`Dockerfile`, `docs/`):** Publishes build instructions and sink setup references for operators.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `falcosidekick` strictly as an optional external Falco alert-routing **`Interop`** daemon pinned at **`>= 2.35.1`** (`ADR-0008`).

```mermaid
flowchart LR
    Falco["Falco Runtime Alerts"] --> FSK["falcosidekick (2.35.1+)"]
    FSK -->|"OTLP gRPC + mTLS"| OTel["OTLP / SIEM Backend"]
    FSK --> Outputs["Slack / Queues / Webhooks"]
    Sharbh["Sharbh / srx-verify (Security Interop)"] --> FSK
```

---

## Release Notes and Feature Evolution

* **`2.35.1` (`2026-10-26`, `master` `84c0f1da4e`, pushed `2026-12-28`, `715` stars, `Apache-2.0`):** Required Go `1.26.10` for source builds, refreshed container CA trust bundle for eMudhra distrust, fixed OTLP gRPC log export ignoring env CA/client certs, and fixed OTLP log batch processor CPU spin under exporter backpressure.
* **`v3.0.0-beta.1` (`2026-11-12`):** Early prerelease for the upcoming `v3` major branch.
* **`2.35.0` (`2026-08-31`) & `2.34.1` (`2026-06-04`):** Prior stable releases preceding the `2.35.1` TLS/OTLP fixes.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config_example_sidekick.yaml` (core daemon), `config_example_outputs.yaml` (downstream sinks), env vars (OTLP CA/client cert paths fixed in `2.35.1`), and Helm values.
* **Minimum recommended version:** Pin **`>= 2.35.1`** strictly to obtain eMudhra CA distrust updates, OTLP env-cert fixes, and backpressure CPU-spin remediation.
* **Trust scope:** Holds credentials/webhooks for every configured downstream alerting sink; avoid mixing untrusted sinks and monitor `prometheus/client_golang` drop metrics.
* **Keybindings:** None; forwarding daemon.

---

## Developer Workflow Analysis

1. **Deploy companion:** Install `falcosidekick` **`2.35.1+`** behind Falco in Kubernetes.
2. **Wire OTLP/mTLS sinks:** Supply CA and client certificate env vars (`2.35.1` fix) and sink secrets from `config_example_outputs.yaml`.
3. **Verify backpressure:** Monitor CPU usage and drop counters (`prometheus/client_golang v1.25.0`) during simulated sink stalls.
4. **Archive receipts:** Record `2.35.1+` digest and CA-bundle refresh date inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `715` stars, `247` forks, `11` open issues, and `32` open PRs on `falcosecurity/falcosidekick` (`Apache-2.0`).
* **Fan-out throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go HTTP/gRPC daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `falcosecurity/falcosidekick`.
* **CA & mTLS hygiene (`2.35.1`):** Proactive refresh for eMudhra distrust and fix for ignored OTLP env CA/client certificates prevented silent TLS misconfigurations.
* **Missing root `SECURITY.md`:** Relies on parent `falcosecurity` org policies rather than a root `SECURITY.md`.
* **Credential concentration:** Fanning out alerts to many sinks concentrates webhook URLs, API tokens, and cloud keys inside one pod.

---

## Architectural Trade-offs and Limitations

* **Centralized fan-out vs. single blast radius:** Routing all Falco alerts through one router simplifies Falco config, yet compromises or outages in `falcosidekick` impact every downstream alerting channel.
* **No guaranteed durable queue:** Without a backing message queue output, heavy backpressure drops alerts once buffers saturate.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `715` stars, `0` advisories. | Concentrates sink tokens in one pod. |
| eMudhra CA + OTLP fixes (`2.35.1`). | No root `SECURITY.md`; no native durability. |

| Opportunities | Threats |
| :--- | :--- |
| Clean OTLP gRPC alert consolidation. | Silent alert drops under sink outage. |
| `v3.0.0-beta.1` architectural refresh. | Breaking config changes on `v3` jump. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `falcosidekick` strictly as an optional external Falco alert-routing **`Interop`** daemon pinned at **`>= 2.35.1`** (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Falcosidekick (`2.35.1`) | OpenTelemetry Weaver (`v0.30.0`) | SOCI Snapshotter (`v0.16.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.11`) | Rust (`1.95.0`) | Go (`go 1.26.8`) | Pure Rust |
| Primary role | Falco alert fan-out router | OTel schema codegen/verify | Lazy SOCI image mount | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; low footprint, avoiding bespoke webhook integration scripts per downstream SIEM.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Connects Falco clusters to centralized SIEM, OTLP, and notification sinks without recompiling Falco plugins.
* **SRE / operator:** Enforces updated CA bundles (`2.35.1` eMudhra distrust), OTLP mTLS env vars, and backpressure health via Prometheus metrics (`v1.25.0`).
* **Developer:** Routes staging runtime security alerts to team channels quickly using `config_example_outputs.yaml`.
* **Switching costs and lock-in:** Low — stateless forwarding daemon emitting standard OTLP/JSON payloads; migration friction involves migrating sink configs to `v3.0` or OTel Collector pipelines, and churn triggers include credential-concentration concerns or missing durable buffering.

---

## STRIDE Threat Model

| Category | Risk in Falcosidekick (`2.35.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged alerts sent to sidekick listener | Restrict network policy & enable mTLS/auth |
| **Tampering** | Stale CA bundle trusts revoked certs | Pin **`>= 2.35.1`** (eMudhra refresh) |
| **Repudiation** | Silent dropped alerts during backpressure | Monitor Prometheus drop counters |
| **Information Disclosure** | Sink secret leakage or plaintext OTLP | Enforce `2.35.1` OTLP CA/client certs |
| **Denial of Service** | OTLP exporter CPU spin (`< 2.35.1`) | Pin **`>= 2.35.1`** & set CPU/RAM limits |
| **Elevation of Privilege** | Over-broad sink cloud IAM tokens | Grant write-only minimal scopes per sink |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| OTLP exporter CPU spin (`< 2.35.1`) | Medium | Medium | Saturated alert router CPU | CPU/throttle alert | Upgrade **`>= 2.35.1`** |
| Ignored OTLP CA/client env certs | Medium | Medium | Failed TLS / unverified export | OTLP error counter | Upgrade **`>= 2.35.1`** |
| Alert drop during SIEM outage | High | Medium | Blind security incident window | Drop metric alert | Add durable queue sink |
| Sink token compromise | High | Low | Spam/unauthorized SIEM write | Secret scan / audit | Rotate sink creds & restrict RBAC |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security ops and platform teams running Falco across Kubernetes fleets. |
| **Positioning & Messaging** | Simple single-binary fan-out daemon connecting Falco to your security ecosystem. |
| **Distribution & Acquisition Channels** | Distributed via `falcosecurity/falcosidekick` (`715` stars) and CNCF Falco ecosystem. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community maintained under CNCF Falcosecurity. |
| **Sales Motion & Adoption Loop** | Installed directly beside Falco in standard Helm security stacks. |
| **Ecosystem, Partnerships & Moats** | Wide sink matrix (`config_example_outputs.yaml`) and OTLP `v1.47.0` support. |
| **Retention, Expansion & Risks** | Upcoming `v3.0` transition and competition from unified OTel Collectors. |

### Sharbh Counter-GTM Playbook

* **Zero alert-router bloat in `srxd`:** Keep Falco companions strictly external to Sharbh's pure-Rust runtime.
* **TLS-hardened baseline:** Pin **`>= 2.35.1`** for eMudhra CA and OTLP env-cert fixes (`ADR-0008`).
* **Peer alignment:** Sits directly beside `falco` and `weaver`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Falcosidekick Effective Today

* Focused **`Apache-2.0`** CNCF Falco fan-out router (`715` stars, `247` forks, `11` open issues, `2.35.1`, pushed `2026-12-28`) built on `go 1.26.11`, `otel v1.47.0`, `grpc v1.85.0`, `k8s.io/client-go v0.37.3`, eMudhra CA refresh, OTLP env-cert and backpressure fixes, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External security `Interop`:** Keeps Go forwarding daemons strictly out-of-process (`ADR-0008`).
* **Hardened baseline:** Pins **`>= 2.35.1`** and checks CA/mTLS settings inside `srx-verify`.
* **Peer alignment:** Complements `falco` and `weaver`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Silently ignoring TLS CA/client certificate environment variables on export paths (`< 2.35.1`).
* Running exporter batch loops that spin CPU under downstream backpressure (`< 2.35.1`).
* Missing root `SECURITY.md` disclosure policy on alert-routing security components.

---

## Primary Sources

* [falcosecurity/falcosidekick Repository (Apache-2.0)](https://github.com/falcosecurity/falcosidekick)
* [Falcosidekick `2.35.1` Release Notes](https://github.com/falcosecurity/falcosidekick/releases/tag/2.35.1)

---

## Cross-References

* [Falco Dossier](../falco/README.md)
* [OpenTelemetry Weaver Dossier](../weaver/README.md)
* [Security Profiles Operator Dossier](../security-profiles-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
