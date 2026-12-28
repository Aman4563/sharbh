# Gateway API Inference Extension

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/gateway-api-inference-extension](https://github.com/kubernetes-sigs/gateway-api-inference-extension) *(`gateway-api-inference-extension.sigs.k8s.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes Gateway API inference CRDs and Endpoint Picker extension (`api/`, `apix/`, `client-go/`, `cmd/`, `config/`, `conformance/`, `docs/`, `hack/`, `internal/`, `pkg/`, `site-src/`, `test/`, `tools/`, `version/`, `go.work`, `lwepp.Dockerfile`, `cloudbuild.yaml`, `crd-ref-docs.yaml`, `mkdocs.yml`, `netlify.toml`, `OWNERS`, `OWNERS_ALIASES`, `PROJECT`, `RELEASE.md`, `SECURITY.md`, `SECURITY_CONTACTS`, `.golangci-kal.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Gateway API Inference Extension** (`kubernetes-sigs/gateway-api-inference-extension`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/gateway-api-inference-extension` | SPDX `Apache-2.0` | release `v1.6.2` | stars `821` | pushed `2026-12-21` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes CRDs and Endpoint Picker extension (`cmd/`, `api/`); no developer CLI. |
| **TUI** | None | Headless Kubernetes inference routing extension only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster inference routing extension; no bundled IDE extension. |
| **Web** | None | Docs hosted at `gateway-api-inference-extension.sigs.k8s.io` (`site-src/`, `mkdocs.yml`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `821` stars, `340` forks, and `9` open issues on `kubernetes-sigs/gateway-api-inference-extension` (`main` branch).
* **Verified releases:** `v1.6.2` (`2026-09-17`), `v1.6.1` (`2026-09-11`), `v1.6.0` (`2026-08-17`), `v1.5.0` (`2026-04-19`), and `v1.5.0-rc.2` (`2026-04-16`, prerelease), pushed `2026-12-21`.
* **Governance & build hygiene:** Tracks `OWNERS`, `OWNERS_ALIASES`, `PROJECT`, `RELEASE.md`, `SECURITY.md`, `SECURITY_CONTACTS`, `go.work`, `lwepp.Dockerfile`, `cloudbuild.yaml`, `crd-ref-docs.yaml`, and `.golangci-kal.yml`.
* **Advisory status:** `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Inference-aware Gateway API CRDs (`api/`, `apix/`, `client-go/`):** Extends standard `gateway-api` routing objects to model AI model pools and serving targets declaratively.
* **Endpoint Picker extension (`cmd/`, `internal/`, `pkg/`, `lwepp.Dockerfile`):** Selects optimal LLM serving replicas (such as `vllm`) using live inference routing signals over Gateway external-processing hooks.
* **Formal conformance suite (`conformance/`, `test/`):** Verifies compatible gateway implementations like `envoy-gateway` against shared routing expectations.
* **Multi-module Go workspace (`go.work`, `tools/`, `version/`):** Separates API types, client generation, and runtime picker packages cleanly.
* **Rapid post-1.0 cadence (`v1.6.2`, `v1.6.1`, `v1.6.0`, `v1.5.0`, `v1.5.0-rc.2`):** Five releases shipped between April and September `2026`, with commits continuing through `2026-12-21`.
* **Tight issue backlog (`9` open issues across `821` stars):** High contributor engagement backed by `340` forks under Kubernetes SIGs.
* **Dual security governance (`SECURITY.md`, `SECURITY_CONTACTS`):** Publishes both root disclosure policy and Kubernetes security contacts; zero published GitHub Security Advisories (`2026-12-28`).
* **Generated API docs (`crd-ref-docs.yaml`, `mkdocs.yml`, `site-src/`, `netlify.toml`):** Keeps CRD references synchronized with repository schemas.
* **Complements `gateway-api`, `envoy-gateway`, `vllm`, & `lws`:** Connects Gateway ingress routing directly to distributed model-serving pods managed by `lws`.
* **Data-plane routing boundary:** Placing Endpoint Picker inline on inference calls means picker outages or unbounded prompt inspection can affect serving latency and privacy.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Gateway API Inference Extension` strictly as an optional remote AI-routing **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Client["Inference Client Requests"] --> GW["gateway-api / envoy-gateway"]
    GW --> EPP["Endpoint Picker Extension (v1.6.2)"]
    EPP --> Pool["vllm / lws Model Serving Pools"]
    Conf["conformance/ Suite"] --> GW
    Sharbh["Sharbh / srx-verify (AI Gateway Interop)"] --> EPP
```

---

## Release Notes and Feature Evolution

* **`v1.6.2` (`2026-09-17`, pushed `2026-12-21`, `821` stars, `Apache-2.0`):** Latest patch after `v1.6.1` (`2026-09-11`), `v1.6.0` (`2026-08-17`), `v1.5.0` (`2026-04-19`), and `v1.5.0-rc.2` (`2026-04-16` prerelease).
* **Fast post-1.0 iteration:** Rapid patch/minor rhythm tracking evolving LLM serving patterns.
* **Fresh December commits:** Pushes landed on `2026-12-21`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/`, `api/`, `conformance/`, `lwepp.Dockerfile`, `crd-ref-docs.yaml`, and `go.work`.
* **Security scope:** Protect Endpoint Picker gRPC links with mTLS, avoid logging raw user prompts inside routing telemetry, constrain model-pool RBAC per namespace, pin `v1.6.2` image digests, and follow `SECURITY.md` / `SECURITY_CONTACTS` for disclosures.
* **Keybindings:** None; headless Kubernetes CRDs and routing extension.

---

## Developer Workflow Analysis

1. **Pin matching versions (`v1.6.2`):** Align inference CRDs with compatible `gateway-api` and `envoy-gateway` releases.
2. **Verify conformance (`conformance/`):** Run conformance tests inside staging clusters before switching model traffic.
3. **Protect prompt privacy:** Disable raw payload logging inside picker and gateway telemetry hooks.
4. **Archive receipts:** Store `v1.6.2` tags and routing CRD digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `821` stars, `340` forks, and `9` open issues on `kubernetes-sigs/gateway-api-inference-extension` (`Apache-2.0`).
* **Endpoint Picker decision latency & TTFT impact:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (remote in-cluster Go controller/picker).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/gateway-api-inference-extension`; follow `SECURITY.md` and `SECURITY_CONTACTS`.
* **Prompt-metadata exposure risk:** Routing extensions that inspect HTTP request bodies or model headers can leak sensitive prompts if debug logging is enabled.
* **Inline routing dependency:** Endpoint Picker latency or crashes directly impact inference gateway throughput unless configured with HA and safe fail policies.
* **Cross-CRD compatibility churn:** Aligning `v1.6.2` with `gateway-api`, `envoy-gateway`, and `vllm` requires disciplined upgrade testing.

---

## Architectural Trade-offs and Limitations

* **Inference-aware routing vs. generic HTTP LB:** Matches requests cleanly to optimal GPU model replicas (`vllm`, `lws`), adding CRD and picker-extension complexity over plain round-robin load balancing.
* **Go extension vs. pure Rust:** Official Kubernetes SIG-Network stack, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps AI gateway extensions strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v1.6.2`, `9` issues, zero CVEs. | Inline picker hop adds latency/HA needs. |
| `SECURITY.md`, `SECURITY_CONTACTS`, `conformance/`. | Rapid evolution requires version matrix care. |

| Opportunities | Threats |
| :--- | :--- |
| Standardizes K8s AI routing beside `gateway-api`. | Proprietary AI gateways bundle full stacks. |
| Pairs directly with `envoy-gateway`, `vllm`, `lws`. | Request-body inspection raises privacy risk. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Gateway API Inference Extension` strictly as an optional remote AI-routing **`Interop`** target beside `gateway-api`, `envoy-gateway`, `vllm`, and `lws` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | inference-extension (`v1.6.2`) | gateway-api | envoy-gateway | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CRDs + picker) | Go (CRDs) | Go (Controller) | Pure Rust (`srx-verify`) |
| Primary role | LLM-aware routing | Generic ingress API | Envoy control plane | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund HA Endpoint Picker pods, mTLS, and GPU serving compatibility tests.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized Kubernetes-native model routing without vendor-locked AI proxies (`v1.6.2`).
* **SRE / operator:** Wants conformance-tested upgrades (`conformance/`) and mTLS-protected picker extensions.
* **Developer:** Wants stable model endpoints across rolling `vllm` and `lws` deployments.
* **Switching costs and lock-in:** Low — builds on open Kubernetes `gateway-api` CRDs backed by multiple gateway implementations.

---

## STRIDE Threat Model

| Category | Risk in inference-extension (`v1.6.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue picker hijacks gateway decisions | Enforce mTLS between gateway & picker |
| **Tampering** | Crafted model header misroutes tenant | Validate allowed model names per route |
| **Repudiation** | Missing audit of routing CRD changes | Version CRDs in Git & log in `srx-verify` |
| **Information Disclosure** | Prompt data logged by picker | Disable raw payload logging in production |
| **Denial of Service** | Picker outage stalls AI inference | Deploy HA replicas & safe fallback policy |
| **Elevation of Privilege** | Overbroad RBAC across model pools | Scope CRD and secret RBAC per namespace |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Picker pod outage | High | Low | Degraded/stalled LLM routing | Gateway ext-proc errors | Scale HA / restore picker |
| Prompt leak in debug logs | High | Medium | Sensitive data exposure | Log policy scanner | Strip body logs & rotate creds |
| Gateway/CRD skew | Medium | Medium | Ignored routing rules | `conformance/` CI check | Align `v1.6.x` & gateway tags |
| Unbounded model backlog | Medium | Medium | High inference tail latency | Queue depth metrics | Cap concurrency & autoscale |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI infrastructure, platform engineering, and SRE teams serving LLMs on Kubernetes. |
| **Positioning & Messaging** | Official Kubernetes SIG-Network extension adding inference-aware routing to `gateway-api`. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/gateway-api-inference-extension` (`821` stars) and docs site. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); SIG-Network community governance. |
| **Sales Motion & Adoption Loop** | Pull-through adoption alongside `envoy-gateway`, `vllm`, and `lws` GPU clusters. |
| **Ecosystem, Partnerships & Moats** | `OWNERS`, `SECURITY.md`, `SECURITY_CONTACTS`, `conformance/`, `340` forks. |
| **Retention, Expansion & Risks** | Cross-stack version coupling and privacy-sensitive prompt inspection need strict ops controls. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave AI routing extensions external.
* **Privacy-first `Interop`:** Record `v1.6.2` tags and CRD digests inside `srx-verify` (`ADR-0008`).
* **Zero prompt logging:** Block raw prompt-body logging across inference gateway telemetry.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Gateway API Inference Extension Effective Today

* Provides the official **`Apache-2.0`** Kubernetes SIG-Network inference routing extension (`v1.6.2`, `821` stars, `340` forks, `9` issues) with `SECURITY.md`, `SECURITY_CONTACTS`, `conformance/`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps AI gateway control planes strictly out-of-process (`ADR-0008`).
* **CRD & tag receipts:** Tracks `v1.6.2` pins inside `srx-verify`.
* **Peer alignment:** Sits beside `gateway-api`, `envoy-gateway`, `vllm`, and `lws` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Logging raw user prompt bodies inside routing extensions or ingress telemetry.
* Connecting external-processing gRPC hooks without mTLS and HA replicas.
* Embedding Go Kubernetes gateway extensions inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/gateway-api-inference-extension Repository (Apache-2.0)](https://github.com/kubernetes-sigs/gateway-api-inference-extension)
* [Gateway API Inference Extension Docs](https://gateway-api-inference-extension.sigs.k8s.io/)
* [inference-extension `v1.6.2` Release Notes](https://github.com/kubernetes-sigs/gateway-api-inference-extension/releases/tag/v1.6.2)
* [inference-extension `SECURITY.md`](https://github.com/kubernetes-sigs/gateway-api-inference-extension/blob/main/SECURITY.md)

---

## Cross-References

* [Gateway API Dossier](../gateway-api/README.md)
* [Envoy Gateway Dossier](../envoy-gateway/README.md)
* [vLLM Dossier](../vllm/README.md)
* [LeaderWorkerSet Dossier](../lws/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
