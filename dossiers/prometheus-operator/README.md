# Prometheus Operator

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-operator/prometheus-operator](https://github.com/prometheus-operator/prometheus-operator) *(`prometheus-operator.dev`, alias `coreos/prometheus-operator`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** Kubernetes operator managing Prometheus, Alertmanager, and Thanos monitoring stacks (`cmd/`, `internal/`, `pkg/`, `helm/`, `jsonnet/`, `contrib/`, `example/`, `Documentation/`, `scripts/`, `test/`, `go.mod`, `go.sum`, `Makefile`, `bundle.yaml`, `kustomization.yaml`, `Dockerfile`, `Dockerfile.distroless`, `VERSION`, `ADOPTERS.md`, `CHANGELOG.md`, `CNAME`, `CONTRIBUTING.md`, `DCO`, `LICENSE`, `MAINTAINERS.md`, `NOTICE`, `README.md`, `RELEASE.md`, `SECURITY.md`, `TESTING.md`, `code-of-conduct.md`, `governance.md`, `.custom-gcl.yml`, `.editorconfig`, `.golangci-kal.yml`, `.golangci.yml`, `.mdox.validate.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Prometheus Operator** (`prometheus-operator/prometheus-operator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-operator/prometheus-operator` | SPDX `Apache-2.0` | release `v0.96.0` | stars `10,003` | pushed `2026-12-25` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as Kubernetes operator and admission webhook (`cmd/`) deployed via `helm/`, `bundle.yaml`, `kustomization.yaml`, and `kubectl`. |
| **TUI** | None | Headless Kubernetes monitoring operator and YAML CRDs only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster observability operator; no bundled IDE extension. |
| **Web** | None | Documentation hosted at `prometheus-operator.dev` (`Documentation/`). |
| **Mobile** | None | Cluster monitoring lifecycle operator only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `10,003` stars, `3,919` forks, and `186` open issues on `prometheus-operator/prometheus-operator` (`main` branch).
* **Verified releases:** `v0.96.0` (`2026-12-14`), `v0.95.2` (`2026-11-12`), `v0.95.1` (`2026-11-06`), `v0.95.0` (`2026-11-06`), and `v0.94.2` (`2026-10-23`), pushed `2026-12-25`.
* **Verified org transfer:** Former `coreos/prometheus-operator` redirects cleanly to `prometheus-operator/prometheus-operator`.
* **Governance & security hygiene:** Root tracks `ADOPTERS.md`, `DCO`, `MAINTAINERS.md`, `NOTICE`, `RELEASE.md`, `SECURITY.md`, `TESTING.md`, `governance.md`, and `Dockerfile.distroless`.

---

## Core Concepts and Technical Mechanisms

* **Declarative monitoring CRDs (`pkg/`, `internal/`, `cmd/`):** Manages `Prometheus`, `Alertmanager`, `ServiceMonitor`, `PodMonitor`, and `PrometheusRule` lifecycles automatically on Kubernetes.
* **Multiple install formats (`helm/`, `jsonnet/`, `bundle.yaml`, `kustomization.yaml`):** Supports Helm, Jsonnet (`kube-prometheus`), Kustomize, and raw bundle workflows cleanly.
* **Distroless container target (`Dockerfile.distroless`, `Dockerfile`):** Cuts runtime container attack surface for production monitoring clusters.
* **Monthly minor cadence (`v0.96.0`, `v0.95.2`, `v0.94.2`):** Ships steady patches and feature minors through December `2026`.
* **High community adoption (`10,003` stars, `3,919` forks):** De facto standard Kubernetes metrics operator across nearly every enterprise stack.
* **Documentation validation (`.mdox.validate.yaml`, `Documentation/`, `TESTING.md`):** Tests embedded doc links and operator behavior continuously.
* **API lint discipline (`.golangci-kal.yml`, `.golangci.yml`, `.custom-gcl.yml`):** Guards CRD compatibility and Go style automatically.
* **Neutral CNCF-aligned governance (`governance.md`, `ADOPTERS.md`, `MAINTAINERS.md`, `DCO`, `NOTICE`):** Preserves open stewardship after transfer from CoreOS.
* **Security reporting (`SECURITY.md`):** Publishes root vulnerability disclosure procedures cleanly.
* **Pre-1.0 version maturity (`VERSION`):** Rapidly approaching `v1.0.0` stability while remaining at `v0.96.0` with only `186` open issues.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of Prometheus monitoring stacks and CRD operators, and classifies **`Apache-2.0`** `Prometheus Operator` strictly as a remote cluster-observability **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Monitors["ServiceMonitor / PodMonitor CRDs"] --> Op["Prometheus Operator (v0.96.0)"]
    Op --> Prom["Prometheus & Alertmanager Pods"]
    KSM["kube-state-metrics & Metrics Server"] --> Prom
    Op --> Dist["helm/ & jsonnet/ Stacks"]
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> Op
```

---

## Release Notes and Feature Evolution

* **`v0.96.0` (`2026-12-14`, pushed `2026-12-25`, `10,003` stars, `Apache-2.0`):** Fresh monthly minor following `v0.95.2` (`2026-11-12`) and `v0.95.0` (`2026-11-06`).
* **Strong release discipline:** Six tagged releases inside three months across `10,003` stars and `3,919` forks.
* **Manageable backlog (`186` open issues):** Tight triage considering its massive downstream footprint.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `helm/`, `jsonnet/`, `bundle.yaml`, `kustomization.yaml`, `VERSION`, and `go.mod`.
* **Security scope:** Restrict `Prometheus` UI and reload endpoints behind SSO/RBAC, scope `ServiceMonitor` namespace selectors so untrusted apps cannot scrape foreign secrets or overload memory, pin `Dockerfile.distroless` digests, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless Kubernetes operator and YAML CRDs.

---

## Developer Workflow Analysis

1. **Deploy `v0.96.0` via `helm/` or `bundle.yaml`:** Upgrade CRDs explicitly alongside the operator image.
2. **Scope `ServiceMonitor` selectors:** Limit scrape targets to explicit namespaces and enforce sample/label cardinality limits.
3. **Wire alerting rules:** Validate `PrometheusRule` YAML syntax before rolling out to `Alertmanager`.
4. **Archive monitoring receipts:** Record pinned `v0.96.0` tags, retention bounds, and alert-routing tests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `10,003` stars, `3,919` forks, and `186` open issues on `prometheus-operator/prometheus-operator` (`Apache-2.0`).
* **Config-reload latency & TSDB RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Operator idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Cardinality DoS from untrusted `PodMonitor`:** Overly broad monitor permissions let rogue apps explode TSDB memory and crash monitoring pods.
* **Secret access via scrape configs:** Misconfigured `ServiceMonitor` references can pull auth tokens from unintended namespaces.
* **CRD size & upgrade coordination:** Large monitoring CRDs require clean sync between Helm charts and `bundle.yaml`.

---

## Architectural Trade-offs and Limitations

* **Declarative K8s operator vs. OpenTelemetry collector:** Best-in-class Kubernetes-native `Prometheus`/`Alertmanager` lifecycle (`10,003` stars), heavier than a minimal `OpenTelemetry Operator` or single-node metrics agent.
* **Multi-format ecosystem (`helm/`, `jsonnet/`) vs. single opinionated chart:** Flexible for platform teams while demanding version-alignment discipline.
* **External `Interop` vs. embedded runtime:** Sharbh keeps monitoring operators strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| De facto **`Apache-2.0`** K8s monitoring operator (`10,003` stars). | Untrusted `PodMonitor` rules risk TSDB cardinality DoS. |
| `v0.96.0` cadence, `Dockerfile.distroless`, `SECURITY.md`. | Still pre-`1.0` versioning with large CRD specs. |

| Opportunities | Threats |
| :--- | :--- |
| Standard base for `kube-state-metrics`, `Thanos`, and `Perses`. | Managed Prometheus services hide operator ops. |
| Distroless default strengthens regulated cluster posture. | `Coroot` and `OTel` offer alternative integrated stacks. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Prometheus Operator` as the standard remote cluster-monitoring **`Interop`** target beside `kube-state-metrics`, `Metrics Server`, and `Coroot` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Prometheus Op (`v0.96.0`) | Coroot (`v1.30.4`) | Metrics Server (`v0.9.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (operator) | Go + frontend | Go (API aggregator) | Pure Rust (`srx-verify`) |
| Primary focus | Prometheus lifecycle | Full APM + RCA UI | HPA/VPA metrics API | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund TSDB RAM/disk, retention storage, and alert-rule hygiene.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants GitOps-managed `Prometheus`, `Alertmanager`, and `ServiceMonitor` configs across Kubernetes clusters (`v0.96.0`).
* **SRE / operator:** Wants distroless containers, monthly patches, and `ADOPTERS.md`-backed stability.
* **Developer:** Wants self-service metrics scraping for new services via small namespaced `ServiceMonitor` manifests.
* **Switching costs and lock-in:** Moderate — PromQL rules stay portable across `Thanos`/`Mimir`, while CRD schemas are operator-specific.

---

## STRIDE Threat Model

| Category | Risk in Prometheus Operator (`v0.96.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue target feeds fake metrics | Authenticate scrapes with mTLS/tokens |
| **Tampering** | Broad RBAC alters `Alertmanager` rules | Gate rule CRDs behind GitOps approvals |
| **Repudiation** | Missing record of silenced alerts | Export alert-config audit events externally |
| **Information Disclosure** | Exposed Prometheus UI leaks topology | Require SSO/RBAC before UI/API access |
| **Denial of Service** | High-cardinality labels OOM TSDB | Enforce `sampleLimit` and label allowlists |
| **Elevation of Privilege** | Monitor CR reads foreign secret token | Restrict `ServiceMonitor` secret selectors |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| TSDB cardinality OOM | High | High | Blind monitoring & alerts | Memory/series alert | Apply `sampleLimit` and drop noisy labels |
| CRD/operator skew | Medium | Medium | Ignored monitor CRs | Operator log error | Sync CRDs with pinned `v0.96.0` release |
| Unauth Prometheus UI | High | Low | Internal metric leak | Ingress audit | Fail closed behind SSO proxy |
| Alertmanager config bug | High | Medium | Missed incident pages | Config reload alert | Revert `AlertmanagerConfig` in Git |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Almost every Kubernetes platform, SRE, and observability engineering team globally. |
| **Positioning & Messaging** | Markets creating, configuring, and managing Prometheus atop Kubernetes (`prometheus-operator.dev`). |
| **Distribution & Acquisition Channels** | Distributed via `prometheus-operator/prometheus-operator` (`10,003` stars), Helm, and `kube-prometheus`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); cloud vendors build managed Prometheus around it. |
| **Sales Motion & Adoption Loop** | Adopted as the default day-1 observability foundation for self-managed Kubernetes. |
| **Ecosystem, Partnerships & Moats** | `10,003` stars, `3,919` forks, universal CRD convention (`ServiceMonitor`). |
| **Retention, Expansion & Risks** | Cloud-managed metrics services absorb infra overhead for smaller teams. |

### Sharbh Counter-GTM Playbook

* **Zero local monitoring bloat:** Keep developer laptops clean of cluster metrics operators.
* **Clean remote `Interop`:** Record pinned `v0.96.0` tags, `sampleLimit` policies, and SSO gates in `srx-verify` (`ADR-0008`).
* **Cardinality guardrails:** Enforce strict scrape caps on every multi-tenant cluster.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Prometheus Operator Effective Today

* Provides the canonical **`Apache-2.0`** Kubernetes monitoring operator (`v0.96.0`, `10,003` stars, `3,919` forks) with `Dockerfile.distroless`, `SECURITY.md`, `helm/`, and `jsonnet/`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves Prometheus/Alertmanager lifecycle operators strictly out-of-process (`ADR-0008`).
* **Guardrail receipts:** Tracks `sampleLimit` caps, SSO checks, and pinned versions inside `srx-verify`.
* **Peer alignment:** Sits beside `kube-state-metrics`, `Metrics Server`, and `Coroot` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Letting untrusted `PodMonitor` objects scrape unbounded label cardinality.
* Exposing Prometheus or Alertmanager web consoles without SSO/RBAC authentication.
* Running cluster monitoring stacks on developer laptops inside local ADE binaries.

---

## Primary Sources

* [prometheus-operator/prometheus-operator Repository (Apache-2.0)](https://github.com/prometheus-operator/prometheus-operator)
* [Prometheus Operator Official Site](https://prometheus-operator.dev)
* [Prometheus Operator `v0.96.0` Release Notes](https://github.com/prometheus-operator/prometheus-operator/releases/tag/v0.96.0)
* [Prometheus Operator `LICENSE` (Apache-2.0)](https://github.com/prometheus-operator/prometheus-operator/blob/main/LICENSE)
* [Prometheus Operator `SECURITY.md`](https://github.com/prometheus-operator/prometheus-operator/blob/main/SECURITY.md)

---

## Cross-References

* [kube-state-metrics Dossier](../kube-state-metrics/README.md)
* [Kubernetes Metrics Server Dossier](../metrics-server/README.md)
* [Coroot Dossier](../coroot/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
