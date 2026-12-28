# Prometheus Adapter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/prometheus-adapter](https://github.com/kubernetes-sigs/prometheus-adapter) *(alias `DirectXMan12/k8s-prometheus-adapter`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** Kubernetes custom and external metrics APIService adapter (`cmd/`, `pkg/`, `deploy/`, `docs/`, `hack/`, `test/`, `SECURITY.md`, `SECURITY_CONTACTS`, `OWNERS`, `NOTICE`, `RELEASE.md`, `VERSION`, `cloudbuild.yaml`, `Dockerfile`, `.golangci.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Prometheus Adapter** (`kubernetes-sigs/prometheus-adapter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/prometheus-adapter` | SPDX `Apache-2.0` | release `v0.12.0` | stars `2,096` | pushed `2026-12-21` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes aggregated API server (`cmd/`); no developer CLI. |
| **TUI** | None | Headless Kubernetes metrics adapter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster HPA metrics adapter; no bundled IDE extension. |
| **Web** | None | Docs maintained under `docs/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,096` stars, `571` forks, and `3` open issues on `kubernetes-sigs/prometheus-adapter` (`master` branch).
* **Verified releases:** `v0.12.0` (`2024-05-17`), `v0.11.2` (`2023-11-13`), `v0.10.1` (`2023-08-24`), `v0.11.1` (`2023-08-24`), and `v0.11.0` (`2023-07-25`), pushed `2026-12-21` (**~2.5-year release tag gap since `v0.12.0`**).
* **Verified org transfer:** Former `DirectXMan12/k8s-prometheus-adapter` redirects cleanly to `kubernetes-sigs/prometheus-adapter`.
* **Governance & security hygiene:** Tracks `SECURITY.md`, `SECURITY_CONTACTS`, `OWNERS`, `NOTICE`, `RELEASE.md`, `VERSION`, `cloudbuild.yaml`, `Dockerfile`, and `.golangci.yml`.

---

## Core Concepts and Technical Mechanisms

* **Kubernetes custom & external metrics API (`cmd/`, `pkg/`):** Exposes `custom.metrics.k8s.io` and `external.metrics.k8s.io` endpoints backed by PromQL queries for HorizontalPodAutoscaler decisions.
* **Aggregated APIService deployment (`deploy/`, `docs/`):** Registers as a Kubernetes aggregated API server behind TLS client-CA verification.
* **Multi-year release lag (`v0.12.0`, `2024-05-17`):** Approximately 2.5 years elapsed since the last tagged release despite repository pushes landing `2026-12-21`.
* **Low open backlog (`3` open issues across `2,096` stars):** Small issue surface backed by `571` forks under SIG-Instrumentation.
* **Dual security governance (`SECURITY.md`, `SECURITY_CONTACTS`, `NOTICE`):** Publishes both root disclosure policy and Kubernetes security contacts; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).
* **Org transfer continuity (`DirectXMan12/k8s-prometheus-adapter`):** Preserves historical links via clean redirect.
* **Build & verification harness (`cloudbuild.yaml`, `Dockerfile`, `hack/`, `test/`):** Standardizes Kubernetes SIG image builds and CI checks.
* **Complements `metrics-server` & `kube-state-metrics`:** Extends core resource metrics (`metrics-server`) with application-defined Prometheus series.
* **Overlaps with `keda`:** Newer autoscaling stacks often favor `keda` `ScaledObject` controllers over aggregated APIService rules.
* **APIService failure blast radius:** Misconfigured or unhealthy aggregated API servers can stall `kubectl` discovery and namespace deletions across clusters.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Prometheus Adapter` strictly as an optional remote metrics-API **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Prom["prometheus TSDB"] --> PA["prometheus-adapter (v0.12.0)"]
    PA --> API["K8s Aggregated Metrics APIService"]
    API --> HPA["HorizontalPodAutoscaler"]
    Peers["metrics-server / kube-state-metrics / keda"] --> HPA
    Sharbh["Sharbh / srx-verify (Metrics API Interop)"] --> PA
```

---

## Release Notes and Feature Evolution

* **`v0.12.0` (`2024-05-17`, pushed `2026-12-21`, `2,096` stars, `Apache-2.0`):** Latest tagged release after `v0.11.2` (`2023-11-13`), `v0.10.1` (`2023-08-24`), `v0.11.1` (`2023-08-24`), and `v0.11.0` (`2023-07-25`).
* **Major tag-gap disclosure:** ~2.5 years separate `v0.12.0` from December `2026` commits (`2026-12-21`); verify base-image CVE freshness independently.
* **Mature niche role:** Core features remain stable while greenfield users frequently evaluate `keda`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/`, `docs/`, `VERSION`, `cloudbuild.yaml`, and PromQL rule ConfigMaps.
* **Security scope:** Restrict Prometheus query credentials used by the adapter, verify TLS certificates on the aggregated `APIService`, audit ~2.5-year-old `v0.12.0` binary dependencies for CVEs, consider `keda` for new clusters, and follow `SECURITY.md` / `SECURITY_CONTACTS` for disclosures.
* **Keybindings:** None; headless Kubernetes APIService adapter.

---

## Developer Workflow Analysis

1. **Assess tag freshness:** Audit `v0.12.0` (`2024-05-17`) container dependencies or evaluate `keda` for new clusters.
2. **Scope PromQL rules:** Limit adapter rules to cheap, bounded label queries matching HPA targets.
3. **Verify APIService HA:** Monitor `APIService` availability so namespace cleanup never hangs.
4. **Archive receipts:** Store `v0.12.0` digests and scan results inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,096` stars, `571` forks, and `3` open issues on `kubernetes-sigs/prometheus-adapter` (`Apache-2.0`).
* **Query & API latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (remote in-cluster Go APIService).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/prometheus-adapter`.
* **2.5-year release tag gap:** Dependency updates pushed on `master` through `2026-12-21` are not yet captured in a newer tagged release beyond `v0.12.0` (`2024-05-17`).
* **Aggregated APIService risk:** Unavailable endpoints disrupt cluster discovery and can stall `Terminating` namespaces.
* **PromQL query load:** Expensive regex rules polled continuously by HPA overload backend Prometheus instances.

---

## Architectural Trade-offs and Limitations

* **Aggregated `prometheus-adapter` vs. `keda`:** Uses native Kubernetes HPA objects directly, adding APIService fragility and complex YAML rule mapping compared to `keda`.
* **Go adapter vs. pure Rust:** Official SIG-Instrumentation runtime, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps remote metrics adapters strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `2,096` stars, `3` issues, zero CVEs. | ~2.5-year tag gap since `v0.12.0` (`2024-05-17`). |
| `SECURITY.md`, `SECURITY_CONTACTS`, `NOTICE`. | Aggregated APIService adds discovery risk. |

| Opportunities | Threats |
| :--- | :--- |
| Reuses native K8s HPA custom metrics APIs. | `keda` supersedes many custom-autoscaling flows. |
| Ongoing commits show repo is not archived. | Old `v0.12.0` images accumulate transitive CVEs. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Prometheus Adapter` strictly as an optional legacy/remote metrics-API **`Interop`** target and prefer `keda` for greenfield event autoscaling (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | prometheus-adapter (`v0.12.0`) | keda | metrics-server | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (APIService) | Go (Operator) | Go (APIService) | Pure Rust (`srx-verify`) |
| Primary role | PromQL custom metrics | Event/Prom autoscaling | CPU/mem HPA API | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund container rescanning, APIService HA, and PromQL tuning.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants existing HPA manifests backed by Prometheus custom metrics (`v0.12.0`).
* **SRE / operator:** Wants bounded query rules and monitored `APIService` health so cluster discovery stays responsive.
* **Developer:** Uses exported custom metrics indirectly through HPA scaling targets.
* **Switching costs and lock-in:** Moderate — migrating custom PromQL mapping rules to `keda` requires manifest rewrites.

---

## STRIDE Threat Model

| Category | Risk in prometheus-adapter (`v0.12.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue backend spoofs metrics API | Enforce client-CA TLS on `APIService` |
| **Tampering** | Stale `v0.12.0` image holds Go CVEs | Scan images & track `master` commits |
| **Repudiation** | Missing audit of rule changes | Version PromQL ConfigMaps in Git & `srx-verify` |
| **Information Disclosure** | Overbroad Prometheus creds leak metrics | Scope query backend to allowed namespaces |
| **Denial of Service** | Unhealthy `APIService` blocks discovery | Run HA replicas & monitor endpoint readiness |
| **Elevation of Privilege** | Broad RBAC on metrics server | Keep read-only namespace-scoped RBAC |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `APIService` unavailable | High | Medium | Namespace delete/discovery stall | `APIService` health alert | Restore pod or remove stale API |
| Transitive CVE in `v0.12.0` | Medium | High | Stale Go stdlib/deps | Container image scan | Rebuild/patch or adopt `keda` |
| Heavy PromQL rule load | Medium | Medium | Slow Prometheus queries | Scrape/eval latency alert | Simplify label matchers |
| Broken rule mapping | Low | Medium | HPA sees `unknown` metric | HPA condition event | Fix ConfigMap query template |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Existing Kubernetes platform teams using Prometheus-backed native `HorizontalPodAutoscaler` rules. |
| **Positioning & Messaging** | Kubernetes SIG-Instrumentation adapter implementing custom and external metrics APIs for Prometheus. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/prometheus-adapter` (`2,096` stars) and community Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); SIG-Instrumentation stewardship. |
| **Sales Motion & Adoption Loop** | Inherited by established Kubernetes clusters running HPA custom metrics. |
| **Ecosystem, Partnerships & Moats** | `OWNERS`, `SECURITY.md`, `SECURITY_CONTACTS`, `571` forks. |
| **Retention, Expansion & Risks** | ~2.5-year tag gap (`v0.12.0`) and `keda` adoption push new teams elsewhere. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave metrics adapters external.
* **Freshness-audited `Interop`:** Flag the ~2.5-year `v0.12.0` gap inside `srx-verify` (`ADR-0008`).
* **Greenfield guidance:** Prefer actively tagged `keda` stacks for new custom-metric autoscaling.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Prometheus Adapter Effective Today

* Provides the official **`Apache-2.0`** SIG-Instrumentation custom/external metrics adapter (`v0.12.0`, `2,096` stars, `571` forks, `3` issues) with `SECURITY.md`, `SECURITY_CONTACTS`, `NOTICE`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps aggregated API adapters strictly out-of-process (`ADR-0008`).
* **Freshness receipts:** Tracks `v0.12.0` tag age and container scan digests inside `srx-verify`.
* **Peer alignment:** Sits beside `prometheus`, `metrics-server`, `kube-state-metrics`, and `keda` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on 2.5-year-old tagged container images without continuous dependency scanning.
* Coupling cluster namespace deletion health to single-replica aggregated `APIService` pods.
* Embedding Go Kubernetes metrics adapters inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/prometheus-adapter Repository (Apache-2.0)](https://github.com/kubernetes-sigs/prometheus-adapter)
* [prometheus-adapter `v0.12.0` Release Notes](https://github.com/kubernetes-sigs/prometheus-adapter/releases/tag/v0.12.0)
* [prometheus-adapter `SECURITY.md`](https://github.com/kubernetes-sigs/prometheus-adapter/blob/master/SECURITY.md)
* [prometheus-adapter `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/prometheus-adapter/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [metrics-server Dossier](../metrics-server/README.md)
* [kube-state-metrics Dossier](../kube-state-metrics/README.md)
* [KEDA Dossier](../keda/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
