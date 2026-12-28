# KEDA HTTP Add-on

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kedacore/http-add-on](https://github.com/kedacore/http-add-on) *(`keda.sh/http-add-on/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes HTTP autoscaling operator, interceptor, scaler, and CLI helper (`interceptor/`, `operator/`, `scaler/`, `cli/`, `config/`, `docs/`, `examples/`, `hack/`, `pkg/`, `test/`, `ADOPTERS.md`, `AGENTS.md`, `CHANGELOG.md`, `RELEASE-PROCESS.md`, `SECURITY.md`, `buf.yaml`, `buf.gen.yaml`, `.ko.yaml`, `lychee.toml`, `.pre-commit-config.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **KEDA HTTP Add-on** (`kedacore/http-add-on`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kedacore/http-add-on` | SPDX `Apache-2.0` | release `v0.16.1` | stars `562` | pushed `2026-12-11` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships helper CLI (`cli/`) alongside in-cluster `operator/`, `interceptor/`, and `scaler/` components. |
| **TUI** | None | Headless Kubernetes autoscaling add-on only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster HTTP autoscaler; no bundled IDE extension. |
| **Web** | None | Docs hosted at `keda.sh/http-add-on/` (`docs/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `562` stars, `185` forks, and `20` open issues on `kedacore/http-add-on` (`main` branch).
* **Verified releases:** `v0.16.1` (`2026-12-11`), `v0.16.0` (`2026-09-16`), `v0.15.0` (`2026-06-15`), `v0.14.0` (`2026-04-24`), and `v0.13.0` (`2026-03-23`), pushed `2026-12-11`.
* **Build & governance hygiene:** Tracks `ADOPTERS.md`, `AGENTS.md`, `CHANGELOG.md`, `RELEASE-PROCESS.md`, `SECURITY.md`, `buf.yaml`, `buf.gen.yaml`, `.ko.yaml`, `lychee.toml`, and `.pre-commit-config.yaml`.
* **Advisory status:** `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Three-component architecture (`operator/`, `interceptor/`, `scaler/`):** Intercepts inbound HTTP requests, buffers traffic during scale-from-zero cold starts, and reports queue depth to `keda`.
* **External scaler gRPC contract (`buf.yaml`, `buf.gen.yaml`):** Uses Protobuf code generation to communicate queue metrics cleanly between `interceptor/` and `scaler/`.
* **Container image build via `ko` (`.ko.yaml`):** Builds minimal Go container images without Dockerfiles, matching `ko` conventions.
* **Helper CLI & manifests (`cli/`, `config/`, `examples/`):** Supports local configuration and deployment setup around `HTTPScaledObject` resources.
* **Consistent quarterly/monthly cadence (`v0.16.1`, `v0.16.0`, `v0.15.0`, `v0.14.0`, `v0.13.0`):** Five releases shipped between March and December `2026`.
* **Clean issue queue (`20` open issues across `562` stars):** Tightly scoped backlog backed by `185` forks and `ADOPTERS.md`.
* **Docs & link hygiene (`lychee.toml`, `.pre-commit-config.yaml`, `AGENTS.md`):** Automates documentation link checks and contributor conventions.
* **Security reporting (`SECURITY.md`, `RELEASE-PROCESS.md`):** Publishes root disclosure policy; zero published GitHub Security Advisories as of `2026-12-28`.
* **Data-plane proxy boundary (`interceptor/`):** Sits directly in the inbound HTTP path, so TLS termination, request timeouts, and HA replicas directly affect reliability.
* **Complements `keda` core:** Extends `keda` event-driven autoscaling from queues and cron jobs to HTTP traffic with scale-to-zero.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `KEDA HTTP Add-on` strictly as an optional remote autoscaling **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    HTTP["Inbound HTTP Traffic"] --> Int["interceptor/ Proxy"]
    Int --> Buf["buf.yaml gRPC Queue Metrics"]
    Buf --> Sca["scaler/ External Scaler"]
    Sca --> Keda["keda Core Autoscaler"]
    Op["operator/ (v0.16.1, .ko.yaml)"] --> Int
    Sharbh["Sharbh / srx-verify (Scale Interop)"] --> Op
```

---

## Release Notes and Feature Evolution

* **`v0.16.1` (`2026-12-11`, pushed `2026-12-11`, `562` stars, `Apache-2.0`):** Latest patch after `v0.16.0` (`2026-09-16`), `v0.15.0` (`2026-06-15`), `v0.14.0` (`2026-04-24`), and `v0.13.0` (`2026-03-23`).
* **Active pre-1.0 development:** Still on `v0.16.x`, so upgrades warrant staging validation for cold-start routing behavior.
* **Fresh December release:** Tag and latest push match on `2026-12-11`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/`, `examples/`, `buf.yaml`, `.ko.yaml`, `RELEASE-PROCESS.md`, and `HTTPScaledObject` manifests.
* **Security scope:** Run `interceptor/` behind TLS ingress with bounded request timeouts, configure HA replicas to avoid a single data-plane bottleneck, pin `v0.16.1` image digests, scope `operator/` RBAC narrowly, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless Kubernetes autoscaling add-on.

---

## Developer Workflow Analysis

1. **Install pinned add-on (`v0.16.1`):** Deploy `operator/`, `interceptor/`, and `scaler/` with verified digests beside `keda`.
2. **Define `HTTPScaledObject` rules:** Set target hosts, scaling bounds, and cold-start timeout limits.
3. **Validate cold starts:** Test scale-from-zero traffic spikes and proxy failure handling in staging (`test/`).
4. **Archive receipts:** Store `v0.16.1` tags and chart digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `562` stars, `185` forks, and `20` open issues on `kedacore/http-add-on` (`Apache-2.0`).
* **Interceptor latency & cold-start time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (remote in-cluster Go proxy, scaler, and operator).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kedacore/http-add-on`; follow `SECURITY.md` for private reporting.
* **In-path proxy blast radius:** Putting `interceptor/` inline on HTTP traffic creates a single failure point unless deployed HA with strict resource limits.
* **Pre-1.0 maturity (`v0.16.1`):** API fields and scaling defaults can still evolve before `v1.0`.
* **Cold-start DoS exposure:** Unauthenticated HTTP floods targeting scaled-to-zero routes can trigger rapid pod churn without ingress rate limits.

---

## Architectural Trade-offs and Limitations

* **KEDA HTTP Add-on vs. full serverless platforms:** Lightweight addition for existing `keda` clusters (`operator/`, `interceptor/`, `scaler/`), trading away richer routing/revision features.
* **Go add-on vs. pure Rust:** Idiomatic CNCF stack (`ko` builds via `.ko.yaml`), kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps autoscaling add-ons strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v0.16.1`, `20` issues, zero CVEs. | Pre-1.0 `v0.16.x` add-on status. |
| `SECURITY.md`, `ADOPTERS.md`, `.ko.yaml`, `buf.yaml`. | Inline `interceptor/` adds proxy hop & SPOF risk. |

| Opportunities | Threats |
| :--- | :--- |
| Brings scale-to-zero HTTP to `keda` users. | Gateway/mesh autoscaling overlaps HTTP metrics. |
| Clean `buf.yaml` gRPC scaler interface. | Traffic spikes raise cold-start latency costs. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `KEDA HTTP Add-on` strictly as an optional remote autoscaling **`Interop`** target beside `keda` and `ko` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | keda-http-add-on (`v0.16.1`) | keda Core | Standard HPA | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Op + proxy) | Go (Operator) | Go (K8s core) | Pure Rust (`srx-verify`) |
| Primary role | HTTP scale-to-zero | Event autoscaling | CPU/mem scaling | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund HA `interceptor/` pods, ingress rate limits, and staging cold-start tests.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants HTTP scale-to-zero on existing `keda` clusters without deploying full Knative (`v0.16.1`).
* **SRE / operator:** Wants bounded cold-start buffering and reliable `interceptor/` HA during burst traffic.
* **Developer:** Wants preview and low-traffic APIs to scale down cleanly without manual cron scripts.
* **Switching costs and lock-in:** Low — wraps standard Kubernetes `Deployment` and `Service` targets behind removable CRDs.

---

## STRIDE Threat Model

| Category | Risk in keda-http-add-on (`v0.16.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Spoofed `Host` header routes wrong target | Enforce strict ingress host validation |
| **Tampering** | Compromised `interceptor/` modifies traffic | Pin signed `v0.16.1` digests & mTLS |
| **Repudiation** | Missing audit of scaling overrides | Record `HTTPScaledObject` pins in `srx-verify` |
| **Information Disclosure** | Unencrypted internal proxy hop leaks data | Enable TLS end-to-end across `interceptor/` |
| **Denial of Service** | Flood wakes scaled-to-zero pods & fills queue | Rate-limit at ingress & cap max replicas |
| **Elevation of Privilege** | Broad RBAC on `operator/` | Scope operator roles strictly to target ns |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `interceptor/` bottleneck | High | Medium | Dropped/slow HTTP routes | 5xx & queue depth alerts | Scale `interceptor/` HA replicas |
| Cold-start timeout | Medium | Medium | Client request failures | Latency SLA alert | Tune timeout or `minReplicas: 1` |
| Flood causes pod thrash | High | Low | Cluster compute exhaustion | Replica cap & cost alert | Add ingress WAF/rate limit |
| Pre-1.0 CRD upgrade break | Medium | Medium | Stalled reconciliation | Staging `test/` check | Pin `v0.16.1` until validated |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform teams and SREs already running `keda` who want lightweight HTTP scale-to-zero. |
| **Positioning & Messaging** | Markets Kubernetes HTTP autoscaling and scale-to-zero built on `keda` (`keda.sh/http-add-on/`). |
| **Distribution & Acquisition Channels** | Distributed via `kedacore/http-add-on` (`562` stars), Helm charts, and CNCF `keda` docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF `keda` ecosystem project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from existing `keda` users adding HTTP workloads. |
| **Ecosystem, Partnerships & Moats** | `ADOPTERS.md`, `SECURITY.md`, `buf.yaml`, `.ko.yaml`, active `v0.16.x` pace. |
| **Retention, Expansion & Risks** | Pre-1.0 status and inline proxy HA overhead bound production adoption on high-RPS APIs. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave autoscalers external.
* **Pinned-proxy `Interop`:** Record `v0.16.1` tags and HA digests inside `srx-verify` (`ADR-0008`).
* **Edge-protected zero-scale:** Pair scaled-to-zero routes with strict ingress rate limits and `maxReplicas`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes KEDA HTTP Add-on Effective Today

* Provides a clean **`Apache-2.0`** HTTP scale-to-zero add-on for `keda` (`v0.16.1`, `562` stars, `185` forks, `20` issues) with `SECURITY.md`, `ADOPTERS.md`, `buf.yaml`, `.ko.yaml`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps autoscaling proxies and operators strictly out-of-process (`ADR-0008`).
* **Version receipts:** Tracks `v0.16.1` tags and image digests inside `srx-verify`.
* **Peer alignment:** Sits beside `keda` and `ko` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Deploying a single-replica inline `interceptor/` proxy on critical HTTP traffic paths.
* Exposing un-rate-limited scale-from-zero endpoints directly to public traffic floods.
* Embedding Go autoscaling controllers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kedacore/http-add-on Repository (Apache-2.0)](https://github.com/kedacore/http-add-on)
* [KEDA HTTP Add-on Docs](https://keda.sh/http-add-on/)
* [http-add-on `v0.16.1` Release Notes](https://github.com/kedacore/http-add-on/releases/tag/v0.16.1)
* [http-add-on `SECURITY.md`](https://github.com/kedacore/http-add-on/blob/main/SECURITY.md)

---

## Cross-References

* [KEDA Dossier](../keda/README.md)
* [ko Dossier](../ko/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
