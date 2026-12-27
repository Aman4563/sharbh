# Kubernetes Metrics Server

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/metrics-server](https://github.com/kubernetes-sigs/metrics-server) *(`kubernetes.io`, alias `kubernetes-incubator/metrics-server`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** core Kubernetes resource-metrics API aggregator (`cmd/`, `pkg/`, `charts/`, `manifests/`, `docs/`, `scripts/`, `test/`, `go.mod`, `go.sum`, `Dockerfile`, `Makefile`, `skaffold.yaml`, `cloudbuild.yaml`, `CONTRIBUTING.md`, `FAQ.md`, `KNOWN_ISSUES.md`, `LICENSE`, `OWNERS`, `README.md`, `RELEASE.md`, `SECURITY.md`, `SECURITY_CONTACTS`, `code-of-conduct.md`, `.golangci.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kubernetes Metrics Server** (`kubernetes-sigs/metrics-server`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/metrics-server` | SPDX `Apache-2.0` | release `v0.9.2` | stars `6,818` | pushed `2026-12-25` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a cluster API extension (`cmd/`) deployed via `charts/`/`manifests/` and queried via `kubectl top`. |
| **TUI** | None | Headless Kubernetes resource-metrics aggregator only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Core cluster metrics addon; no bundled IDE extension. |
| **Web** | None | Docs hosted on `kubernetes.io` and in-tree `docs/`. |
| **Mobile** | None | Cluster resource-metrics pipeline only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `6,818` stars, `2,065` forks, and `30` open issues on `kubernetes-sigs/metrics-server` (`master` branch).
* **Verified releases:** `v0.9.2` (`2026-12-18`), `v0.9.1` (`2026-10-29`), `metrics-server-helm-chart-3.14.0` (`2026-08-19`), `v0.9.0` (`2026-07-13`), and `v0.8.1` (`2026-01-29`), pushed `2026-12-25`.
* **Verified org transfer:** Former `kubernetes-incubator/metrics-server` redirects cleanly to `kubernetes-sigs/metrics-server`.
* **Security & troubleshooting docs:** Root ships `SECURITY.md`, `SECURITY_CONTACTS`, `FAQ.md`, `KNOWN_ISSUES.md`, and `OWNERS`.

---

## Core Concepts and Technical Mechanisms

* **In-memory resource metrics API (`cmd/`, `pkg/`):** Scrapes kubelet summary stats and exposes CPU and memory usage through `metrics.k8s.io` for autoscaling pipelines and `kubectl top`.
* **Built-in autoscaling foundation:** Feeds HorizontalPodAutoscaler and VerticalPodAutoscaler (`kubernetes/autoscaler`) without requiring a heavy historical TSDB.
* **Helm & raw manifests (`charts/`, `manifests/`):** Distributes production-ready deployments with `metrics-server-helm-chart-3.14.0`.
* **Ultra-lean backlog (`30` open issues, `6,818` stars):** Exceptionally tidy official SIG codebase across `2,065` forks.
* **Clear ops docs (`FAQ.md`, `KNOWN_ISSUES.md`, `RELEASE.md`):** Documents TLS certificate verification, kubelet quirks, and compatibility matrices candidly.
* **Full security metadata (`SECURITY.md`, `SECURITY_CONTACTS`, `OWNERS`):** Publishes official Kubernetes disclosure paths at repository root.
* **Active patch train (`v0.9.2`, `v0.9.1`, `v0.9.0`):** Ships crisp Go/security updates aligned with upstream Kubernetes minors.
* **Single-purpose minimalist footprint:** Deliberately omits historical retention, alerting, and query languages to stay lightweight.
* **CI & build hygiene (`cloudbuild.yaml`, `skaffold.yaml`, `test/`, `.golangci.yml`):** Verifies end-to-end API aggregation across cluster versions.
* **Standard Go module (`go.mod`, `go.sum`, `Dockerfile`, `Makefile`):** Builds a compact standalone cluster addon image cleanly.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of Kubernetes API aggregators and classifies **`Apache-2.0`** `Kubernetes Metrics Server` strictly as a remote cluster **`Interop`** addon (`ADR-0008`).

```mermaid
flowchart LR
    Kubelet["Kubelet Summary Endpoints"] --> MS["Metrics Server (v0.9.2)"]
    MS --> API["metrics.k8s.io Aggregated API"]
    API --> HPA["HPA / VPA & kubectl top"]
    Prom["Prometheus Op (Peer)"] --> Kubelet
    Sharbh["Sharbh / srx-verify (Metrics API Interop)"] --> API
```

---

## Release Notes and Feature Evolution

* **`v0.9.2` (`2026-12-18`, pushed `2026-12-25`, `6,818` stars, `Apache-2.0`):** Fresh patch release following `v0.9.1` (`2026-10-29`) and `v0.9.0` (`2026-07-13`).
* **Independent chart tag (`metrics-server-helm-chart-3.14.0`):** Separates Helm template fixes cleanly from binary releases.
* **Rock-solid stability (`30` open issues, `2,065` forks):** Foundational cluster addon with minimal churn.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `manifests/`, `FAQ.md`, `KNOWN_ISSUES.md`, `RELEASE.md`, and `go.mod`.
* **Security scope:** Never pass `--kubelet-insecure-tls` in production (use valid kubelet serving certs signed by the cluster CA), restrict `metrics-server` RBAC strictly to summary reads, run HA replicas for autoscaling resilience, and pin `v0.9.2` alongside `metrics-server-helm-chart-3.14.0`.
* **Keybindings:** None; headless Kubernetes API aggregator queried by `kubectl top`.

---

## Developer Workflow Analysis

1. **Verify kubelet serving certs:** Confirm valid cluster-CA kubelet TLS before deploying (avoid insecure-tls shortcuts).
2. **Deploy `v0.9.2` via `charts/`:** Install HA replicas (`>=2`) with minimal read-only RBAC.
3. **Confirm `metrics.k8s.io`:** Validate `kubectl top nodes` and `kubectl top pods` responses for HPA/VPA readiness.
4. **Archive addon receipts:** Record pinned `v0.9.2` tags, chart versions, and TLS verification flags inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,818` stars, `2,065` forks, and `30` open issues on `kubernetes-sigs/metrics-server` (`Apache-2.0`).
* **Scrape latency at 1,000+ nodes:** `Unmeasured` inside the Sharbh benchmark harness.
* **Aggregator idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, `SECURITY_CONTACTS`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Common `--kubelet-insecure-tls` misconfig:** Operators sometimes bypass kubelet TLS validation in `kind`/lab guides and copy that flag into production.
* **Single-point autoscaling failure:** Running only 1 replica can interrupt HPA/VPA scaling decisions during node drains or restarts.
* **Not for historical debugging:** In-memory only — drops past metrics immediately, requiring `Prometheus Operator` or `Coroot` for history.

---

## Architectural Trade-offs and Limitations

* **Lightweight autoscaling API vs. full TSDB:** Minimal memory and zero disk needs for `metrics.k8s.io`, versus full retention, alerting, and PromQL in `Prometheus Operator`.
* **Core SIG focus vs. custom metrics:** Covers CPU/memory only; custom app metrics require adapters or Prometheus-backed pipelines.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cluster API extensions strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official SIG **`Apache-2.0`** addon (`6,818` stars, `30` issues). | In-memory CPU/memory only; zero historical retention. |
| Active `v0.9.2`, `SECURITY.md`, `SECURITY_CONTACTS`, `FAQ.md`. | Lab `--kubelet-insecure-tls` habit leaks into prod. |

| Opportunities | Threats |
| :--- | :--- |
| Ubiquitous baseline for HPA, VPA, and `kubectl top`. | Managed K8s distros pre-install and hide lifecycle ops. |
| Tiny footprint fits edge and `K3s` clusters cleanly. | Full observability stacks overlap for dashboard needs. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kubernetes Metrics Server` as the lightweight remote cluster **`Interop`** addon beside `Kubernetes Autoscaler` and `Prometheus Operator` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Metrics Server (`v0.9.2`) | Prometheus Op (`v0.96.0`) | Autoscaler (Peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (API aggregator) | Go (operator) | Go (controllers) | Pure Rust (`srx-verify`) |
| Primary focus | `metrics.k8s.io` API | Prometheus lifecycle | Node/pod scaling | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; negligible compute overhead compared to full TSDB platforms.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants reliable `metrics.k8s.io` backing HPA/VPA autoscaling across clusters (`v0.9.2`).
* **SRE / operator:** Wants minimal issue noise (`30` open issues), clear `KNOWN_ISSUES.md`, and secure TLS defaults.
* **Developer:** Wants instant `kubectl top` CPU/memory checks without deploying Prometheus first.
* **Switching costs and lock-in:** None — implements the standard upstream Kubernetes `metrics.k8s.io` API.

---

## STRIDE Threat Model

| Category | Risk in Metrics Server (`v0.9.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | `--kubelet-insecure-tls` accepts fake node | Require valid cluster-CA kubelet certs |
| **Tampering** | Fake metrics skew HPA/VPA decisions | Protect kubelet endpoints and API RBAC |
| **Repudiation** | Missing audit of who queried pod stats | Audit `metrics.k8s.io` via API server logs |
| **Information Disclosure** | Broad RBAC reads cluster-wide pod usage | Scope `metrics.k8s.io` read permissions |
| **Denial of Service** | Single-replica crash stalls HPA scaling | Run HA replicas with PDB protection |
| **Elevation of Privilege** | Over-broad aggregator SA hits secret APIs | Bind strictly read-only summary permissions |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Insecure kubelet TLS flag | High | Medium | Spoofed node metrics | Manifest policy scan | Enable cluster-CA serving certs |
| Single-replica outage | Medium | Medium | HPA/VPA stall | APIService ready alert | Scale replicas to `>= 2` with PDB |
| K8s API minor skew | Medium | Low | Scrape/aggregation errors | `KNOWN_ISSUES.md` check | Upgrade to matched `v0.9.2` release |
| Confused with TSDB history | Low | High | Lost incident context | Runbook review | Pair with `Prometheus Operator`/`Coroot` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Virtually every Kubernetes cluster operator needing `kubectl top`, HPA, or VPA metrics. |
| **Positioning & Messaging** | Markets scalable resource metrics for Kubernetes built-in autoscaling pipelines. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/metrics-server` (`6,818` stars), Helm, and managed K8s. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); bundled by default in most Kubernetes distributions. |
| **Sales Motion & Adoption Loop** | Installed automatically during cluster bootstrap whenever autoscaling is enabled. |
| **Ecosystem, Partnerships & Moats** | Official `kubernetes-sigs/` org, `2,065` forks, and `30`-issue stability. |
| **Retention, Expansion & Risks** | Strictly limited to live CPU/memory; long-term metrics require separate TSDB stacks. |

### Sharbh Counter-GTM Playbook

* **Zero local aggregator bloat:** Keep developer laptops clean of cluster metrics addons.
* **Clean remote `Interop`:** Flag `--kubelet-insecure-tls` anti-patterns in `srx-verify` receipts (`ADR-0008`).
* **Right-tool clarity:** Pair beside `Prometheus Operator` when historical retention is required.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kubernetes Metrics Server Effective Today

* Provides the official SIG **`Apache-2.0`** `metrics.k8s.io` aggregator (`v0.9.2`, `6,818` stars, `30` issues) with `SECURITY.md`, `SECURITY_CONTACTS`, `FAQ.md`, and `KNOWN_ISSUES.md`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps cluster API extensions strictly out-of-process (`ADR-0008`).
* **TLS & HA hygiene:** Audits out `--kubelet-insecure-tls` and tracks HA replica counts inside `srx-verify`.
* **Peer alignment:** Sits beside `Kubernetes Autoscaler`, `Prometheus Operator`, and `kube-state-metrics`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Copying lab `--kubelet-insecure-tls` flags into production cluster manifests.
* Running a single-replica aggregator backing critical production autoscalers.
* Treating ephemeral in-memory metrics as an incident-forensics archive.

---

## Primary Sources

* [kubernetes-sigs/metrics-server Repository (Apache-2.0)](https://github.com/kubernetes-sigs/metrics-server)
* [Kubernetes Resource Metrics Pipeline Docs](https://kubernetes.io/docs/tasks/debug-application-cluster/resource-metrics-pipeline/)
* [Metrics Server `v0.9.2` Release Notes](https://github.com/kubernetes-sigs/metrics-server/releases/tag/v0.9.2)
* [Metrics Server `LICENSE` (Apache-2.0)](https://github.com/kubernetes-sigs/metrics-server/blob/master/LICENSE)
* [Metrics Server `SECURITY.md`](https://github.com/kubernetes-sigs/metrics-server/blob/master/SECURITY.md)

---

## Cross-References

* [Prometheus Operator Dossier](../prometheus-operator/README.md)
* [Kubernetes Autoscaler Dossier](../autoscaler/README.md)
* [kube-state-metrics Dossier](../kube-state-metrics/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
