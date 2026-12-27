# KWOK

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/kwok](https://github.com/kubernetes-sigs/kwok) *(`kwok.sigs.k8s.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes node and cluster simulator (`cmd/`, `pkg/`, `stages/`, `charts/`, `kustomize/`, `images/`, `demo/`, `site/`, `hack/`, `test/`, `go.mod`, `go.sum`, `Makefile`, `action.yaml`, `cloudbuild.yaml`, `netlify.toml`, `supported_releases.txt`, `CONTRIBUTING.md`, `OWNERS`, `RELEASE.md`, `SECURITY.md`, `SECURITY_CONTACTS`, `code-of-conduct.md`, `.ct.yaml`, `.dependencies.yaml`, `.golangci.yaml`, `.yamlfmt.yaml`, `.yamllint.conf`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **KWOK** (`kubernetes-sigs/kwok`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/kwok` | SPDX `Apache-2.0` | release `v0.8.0` | stars `3,251` | pushed `2026-12-24` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `kwokctl` and `kwok` Go CLIs (`cmd/`), `charts/`, `kustomize/`, and GitHub `action.yaml`. |
| **TUI** | None | Headless Kubernetes simulation CLIs and declarative YAML `stages/` only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Simulation CLI and CI action; no bundled IDE extension. |
| **Web** | None | Documentation hosted at `kwok.sigs.k8s.io` (`site/`, `netlify.toml`). |
| **Mobile** | None | Kubernetes control-plane scale testing tool only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,251` stars, `282` forks, and `20` open issues on `kubernetes-sigs/kwok` (`main` branch).
* **Verified releases & cadence note:** `v0.8.0` (`2026-06-23`, ~6-month release gap despite commits pushed `2026-12-24`), following `v0.7.0` (`2025-05-16`), `v0.6.1` (`2024-10-29`), and `v0.6.0` (`2024-07-08`).
* **GitHub Actions integration:** Ships `action.yaml` in root for CI-based simulated cluster setup.
* **Security & governance docs:** Root tracks `SECURITY.md`, `SECURITY_CONTACTS`, `OWNERS`, `RELEASE.md`, and `supported_releases.txt`.

---

## Core Concepts and Technical Mechanisms

* **Kubelet-free simulation (`cmd/`, `pkg/`):** Simulates thousands of Kubernetes nodes and pods using minimal CPU and RAM by faking node/pod heartbeats without real container runtimes.
* **Declarative lifecycle stages (`stages/`):** Scripts deterministic node, pod, and status transitions using YAML stage definitions.
* **Cluster launcher & controller (`kwokctl` / `kwok` in `cmd/`):** Spins up ephemeral simulated clusters locally or attaches simulation controllers to existing test clusters.
* **CI action packaging (`action.yaml`):** Drops fast scale-testing clusters straight into automated CI workflows.
* **Helm & Kustomize assets (`charts/`, `kustomize/`, `demo/`):** Provides repeatable install manifests and ready-to-run simulation scenarios.
* **Ultra-lean backlog (`20` open issues, `3,251` stars):** Exceptionally clean issue tracker reflecting sharp single-purpose design.
* **Compatibility matrix (`supported_releases.txt`, `.dependencies.yaml`):** Explicitly tracks supported upstream Kubernetes versions and dependency bumps.
* **SIG-Scheduling governance (`OWNERS`, `SECURITY.md`, `SECURITY_CONTACTS`, `RELEASE.md`):** Follows official `kubernetes-sigs` review and disclosure standards.
* **Docs & build tooling (`site/`, `cloudbuild.yaml`, `netlify.toml`, `images/`):** Publishes docs and container builds automatically.
* **Static YAML & Go lint (`.golangci.yaml`, `.yamllint.conf`, `.yamlfmt.yaml`, `.ct.yaml`, `test/`):** Enforces clean Go and chart formatting before merge.
* **Why Sharbh uses it as Interop:** Sharbh uses pure-Rust harnesses for local ADE tests and classifies **`Apache-2.0`** `KWOK` strictly as an optional Kubernetes control-plane scale-testing **`Interop`** tool (`ADR-0008`).

```mermaid
flowchart LR
    Action["action.yaml / kwokctl (v0.8.0)"] --> API["Kubernetes API Server (No Kubelet)"]
    Stages["stages/ YAML Transitions"] --> Ctrl["kwok Controller (pkg/)"]
    Ctrl --> API
    Kind["kind / k3d / Autoscaler (Peers)"] --> API
    Sharbh["Sharbh / srx-verify (Scale-Test Interop)"] --> Action
```

---

## Release Notes and Feature Evolution

* **`v0.8.0` (`2026-06-23`, pushed `2026-12-24`, `3,251` stars, `Apache-2.0`):** Latest minor release after `v0.7.0` (`2025-05-16`) and `v0.6.1` (`2024-10-29`).
* **~6-month release tag gap:** Active commits continued on `main` through `2026-12-24`, though no tagged release followed `v0.8.0` (`2026-06-23`).
* **Annual-scale minor cadence:** Typically ships one major feature minor per year with ultra-low issue noise (`20` open issues).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `stages/`, `charts/`, `kustomize/`, `action.yaml`, `supported_releases.txt`, and `go.mod`.
* **Security scope:** Never deploy `kwok` controllers into production clusters (they forge node/pod readiness statuses), pin `v0.8.0` explicitly in CI `action.yaml`, isolate simulated clusters strictly inside disposable test environments, and track the ~6-month release gap since `2026-06-23`.
* **Keybindings:** None; headless CLI, YAML `stages/`, and GitHub Action.

---

## Developer Workflow Analysis

1. **Confirm K8s support:** Check `supported_releases.txt` against target controller API versions before running tests.
2. **Launch disposable cluster:** Spin up simulated nodes via `kwokctl` (`v0.8.0`) or CI `action.yaml`.
3. **Apply `stages/` profiles:** Model scheduling, taint, or autoscaler scale behavior declaratively without container compute cost.
4. **Archive test receipts:** Capture pinned `v0.8.0` tags, node counts, and scheduler test results inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,251` stars, `282` forks, and `20` open issues on `kubernetes-sigs/kwok` (`Apache-2.0`).
* **1,000-node simulation startup & RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, `SECURITY_CONTACTS`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Production misuse hazard:** Running `kwok` on a live cluster allows forged node and pod status reporting, corrupting scheduling and alerting trust.
* **6-month release tag lag:** Security/Go updates committed after `2026-06-23` sit on `main` awaiting a post-`v0.8.0` tag.
* **No real workload execution:** Simulated pods never verify kernel, CNI, CSI, or container-runtime security boundaries.

---

## Architectural Trade-offs and Limitations

* **Massive scale simulation vs. real runtime parity:** Simulates thousands of nodes for scheduler/controller testing at tiny cost, whereas `kind` and `k3d` run real container workloads inside real Linux namespaces.
* **Ultra-clean single purpose vs. annual release cycle:** Only `20` open issues, paired with ~12-month intervals between minor tags.
* **External `Interop` vs. embedded runtime:** Sharbh keeps Kubernetes simulation tooling strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official SIG **`Apache-2.0`** simulator (`3,251` stars, `20` issues). | ~6-month release gap since `v0.8.0` (`2026-06-23`). |
| `action.yaml`, `SECURITY.md`, `SECURITY_CONTACTS`, `stages/`. | Never validates real kernel, CNI, or runtime behavior. |

| Opportunities | Threats |
| :--- | :--- |
| Slashes CI cost for autoscaler/scheduler scale testing. | `kind`/`k3d` remain essential for end-to-end runtime tests. |
| Pairs with `Kubernetes Autoscaler` and `Koordinator`. | Annual minor cadence lags rapid K8s release velocity. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `KWOK` strictly as an optional disposable CI scale-testing **`Interop`** tool beside `kind` and `k3d` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | KWOK (`v0.8.0`) | kind (Peer) | k3d (Peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | `MIT` | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI + ctrl) | Go | Go | Pure Rust (`srx-verify`) |
| Primary focus | Fake-node scale sim | Real K8s in Docker | Real K3s in Docker | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; slashes cloud CI bills for thousand-node controller tests dramatically.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform / scheduler engineer:** Wants 1,000+ simulated nodes in CI to stress-test `Koordinator`, `Descheduler`, or `Kubernetes Autoscaler` without cloud bills.
* **Operator:** Wants explicit `supported_releases.txt`, `SECURITY.md`, and ultra-low issue noise (`20` open issues).
* **Developer:** Wants instant disposable Kubernetes API simulation via `kwokctl` or `action.yaml`.
* **Switching costs and lock-in:** Minimal — purely disposable dev/CI test harness with zero production state.

---

## STRIDE Threat Model

| Category | Risk in KWOK (`v0.8.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged node status tricks prod scheduler | Block `kwok` deployment in prod clusters |
| **Tampering** | Mutated `stages/` hides test regressions | Pin immutable `stages/` YAML inside Git |
| **Repudiation** | Fake test results confused with real runs | Tag CI receipts clearly as simulated |
| **Information Disclosure** | CI test cluster leaks shared secrets | Never load real creds into simulated clusters |
| **Denial of Service** | Over-large sim saturates CI API server | Cap simulated node counts per workflow |
| **Elevation of Privilege** | Broad controller RBAC deployed mistakenly | Restrict `kwok` strictly to isolated test envs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Deployed into prod cluster | Critical | Low | Fake readiness across prod | Env/admission policy | Block CRD/image in prod and remove |
| Missed real-runtime bug | Medium | High | Fault escapes CI to prod | E2E `kind` test gate | Pair simulation with real `kind` tests |
| Post-`v0.8.0` tag lag | Low | High | Stale Go deps in binary | Release monitor | Track `main` commits and pin verified build |
| OOM on huge API sim | Low | Medium | Failed CI scale test | CI memory limit | Lower simulated node/pod counts |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes controller, operator, scheduler, and autoscaler engineering teams. |
| **Positioning & Messaging** | Markets Kubernetes WithOut Kubelet simulating thousands of nodes and clusters (`kwok.sigs.k8s.io`). |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/kwok` (`3,251` stars), `action.yaml`, and `kwokctl` releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); embedded across upstream Kubernetes CI pipelines. |
| **Sales Motion & Adoption Loop** | Adopted when real multi-node cloud test clusters become too slow or costly for PR CI. |
| **Ecosystem, Partnerships & Moats** | Official `kubernetes-sigs/` org, `20` open issues, and zero-runtime scale niche. |
| **Retention, Expansion & Risks** | Strictly limited to simulation; real runtime tests still require `kind` or `k3d`. |

### Sharbh Counter-GTM Playbook

* **Zero false confidence:** Label simulated `KWOK` receipts distinctly from real-runtime verification inside `srx-verify`.
* **Clean disposable `Interop`:** Never ship or run `kwok` controllers against production kubeconfigs (`ADR-0008`).
* **Cadence transparency:** Surface the ~6-month post-`v0.8.0` release gap clearly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes KWOK Effective Today

* Offers the official SIG **`Apache-2.0`** Kubernetes simulator (`3,251` stars, `20` open issues) with `stages/`, `action.yaml`, `SECURITY.md`, and `supported_releases.txt`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped test-only `Interop`:** Keeps simulation tools strictly inside disposable CI pipelines (`ADR-0008`).
* **Evidence labeling:** Separates simulated scale receipts from real-cluster checks in `srx-verify`.
* **Peer alignment:** Pairs beside `Kubernetes Autoscaler`, `Koordinator`, and `kind` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Allowing `kwok` controllers anywhere near production Kubernetes clusters.
* Treating simulated pod readiness as proof of real kernel/CNI/CSI behavior.
* Skipping real-runtime E2E tests for security-sensitive deployments.

---

## Primary Sources

* [kubernetes-sigs/kwok Repository (Apache-2.0)](https://github.com/kubernetes-sigs/kwok)
* [KWOK Official Site](https://kwok.sigs.k8s.io)
* [KWOK `v0.8.0` Release Notes](https://github.com/kubernetes-sigs/kwok/releases/tag/v0.8.0)
* [KWOK `LICENSE` (Apache-2.0)](https://github.com/kubernetes-sigs/kwok/blob/main/LICENSE)
* [KWOK `SECURITY.md`](https://github.com/kubernetes-sigs/kwok/blob/main/SECURITY.md)

---

## Cross-References

* [Kubernetes Autoscaler Dossier](../autoscaler/README.md)
* [Koordinator Dossier](../koordinator/README.md)
* [K3s / kind / Cilium / Tetragon / Prometheus Dossier](../k3s-kind-cilium-tetragon-prometheus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
