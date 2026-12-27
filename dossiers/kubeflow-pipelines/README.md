# Kubeflow Pipelines

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubeflow/pipelines](https://github.com/kubeflow/pipelines) *(`www.kubeflow.org/docs/components/pipelines/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go / Python / React** ML workflow orchestration platform for Kubernetes (`api/`, `backend/`, `components/`, `docs/`, `frontend/`, `hack/`, `images/`, `kubernetes_platform/`, `manifests/`, `proposals/`, `release/`, `samples/`, `sdk/`, `test/`, `test_data/`, `third_party/`, `tools/`, `go.mod`, `pyproject.toml`, `uv.lock`, `justfile`, `developer_guide.md`, `ADOPTERS.md`, `AGENTS.md`, `AUTHORS`, `CHANGELOG.md`, `CLAUDE.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `OWNERS`, `RELEASE.md`, `ROADMAP.md`, `SECURITY.md`, `VERSION`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kubeflow Pipelines** (`kubeflow/pipelines`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubeflow/pipelines` | SPDX `Apache-2.0` | release `2.18.3` | stars `4,302` | pushed `2026-12-27` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships Python SDK (`sdk/`) compilation tooling (`pyproject.toml`, `uv.lock`) alongside `manifests/` and `kubectl`. |
| **TUI** | None | Headless Kubernetes ML backend, Python SDK, and web UI only. |
| **Desktop GUI** | None | No bundled desktop app. |
| **IDE** | Partial | Ships `AGENTS.md` and `CLAUDE.md` contributor guidance in root. |
| **Web** | Full | Ships `frontend/` web console for DAG runs, artifacts, and experiment tracking. |
| **Mobile** | None | Cluster ML-pipeline orchestration platform only. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `4,302` stars, `2,297` forks, and `351` open issues on `kubeflow/pipelines` (`main` branch).
* **Verified dual-track releases:** `2.18.3` and `sdk-2.18.3` (`2026-12-02`), `2.18.2` and `sdk-2.18.2` (`2026-11-23`), and `2.18.1` and `sdk-2.18.1` (`2026-11-18`), pushed `2026-12-27`.
* **Build & Python hygiene:** Ships `go.mod`, `pyproject.toml`, `uv.lock`, `justfile`, `Makefile`, `mypy.ini`, `pytest.ini`, and `.pylintrc`.
* **Governance & security docs:** Root maintains `ADOPTERS.md`, `OWNERS`, `RELEASE.md`, `ROADMAP.md`, `SECURITY.md`, `VERSION`, `CHANGELOG.md`, and `proposals/`.

---

## Core Concepts and Technical Mechanisms

* **Multi-layer platform split (`backend/`, `frontend/`, `api/`):** Separates Go API and orchestration services from the React web UI and versioned pipeline schemas.
* **Python SDK (`sdk/`, `pyproject.toml`, `uv.lock`):** Compiles Python ML step definitions into declarative Kubernetes pipeline IR specs (`sdk-2.18.3`).
* **Reusable components (`components/`, `samples/`):** Packages containerized tasks and reference workflows for repeat training and evaluation runs.
* **Kubernetes platform layer (`kubernetes_platform/`, `manifests/`):** Extends core pipeline graphs with persistent volume, secret, and pod-metadata controls.
* **Aligned dual-track releases (`2.18.3`, `sdk-2.18.3`):** Publishes server and Python SDK versions simultaneously to limit schema skew across upgrades.
* **Proposal & adopter tracking (`proposals/`, `ADOPTERS.md`, `ROADMAP.md`):** Documents design evolution and production ML deployments publicly.
* **Automated test suites (`test/`, `test_data/`, `pytest.ini`, `mypy.ini`):** Validates Go services, Python SDK typing, and end-to-end pipeline fixtures.
* **Third-party & release tooling (`third_party/`, `tools/`, `release/`, `hack/`):** Manages vendored dependencies, image builds (`images/`), and release automation.
* **Agent-aware contributor docs (`AGENTS.md`, `CLAUDE.md`, `developer_guide.md`):** Provides structured repository context for human and coding-agent contributors.
* **Lint & formatting hygiene (`.golangci.yaml`, `.pylintrc`, `.pre-commit-config.yaml`):** Enforces consistent Go, Python, and manifest checks before merge.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of ML orchestration backends, object stores, and metadata databases, and treats **`Apache-2.0`** `Kubeflow Pipelines` strictly as a remote cluster **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    SDK["Python SDK (sdk-2.18.3)"] --> API["api/ & backend/ Services (2.18.3)"]
    API --> K8s["kubernetes_platform/ & manifests/"]
    API --> UI["frontend/ Web Console"]
    Ray["KubeRay & KServe (Peers)"] --> K8s
    Sharbh["Sharbh / srx-verify (Remote ML Interop)"] --> API
```

---

## Release Notes and Feature Evolution

* **`2.18.3` & `sdk-2.18.3` (`2026-12-02`, pushed `2026-12-27`, `4,302` stars, `Apache-2.0`):** Synchronized backend and SDK patch release following rapid November cadence.
* **`2.18.2` & `sdk-2.18.2` (`2026-11-23`) and `2.18.1` & `sdk-2.18.1` (`2026-11-18`):** Short-cycle patch cadence shows active maintainer responsiveness.
* **Active backlog (`351` open issues, `2,297` forks):** Broad Go/Python/frontend monorepo keeps ongoing maintenance volume moderate.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `manifests/`, `kubernetes_platform/`, `pyproject.toml`, `uv.lock`, `VERSION`, `go.mod`, and `justfile`.
* **Security scope:** Gate the `frontend/` UI and `api/` endpoint behind cluster SSO and RBAC, isolate untrusted ML container images inside restricted namespaces, scope object-store credentials per pipeline run, and pin matching `2.18.x` server and SDK releases.
* **Keybindings:** Browser shortcuts in `frontend/` only; none in CLI.

---

## Developer Workflow Analysis

1. **Author pipeline graph:** Define typed ML steps via `sdk/` (`sdk-2.18.3`) and compile YAML IR locally with `uv.lock` dependencies.
2. **Submit to remote cluster:** Push compiled pipeline specs to the SSO-gated `api/` endpoint running `2.18.3`.
3. **Inspect run artifacts:** Track DAG state, logs, and metrics in `frontend/` without running backend services locally.
4. **Archive run receipts:** Record pinned `sdk/` versions, container digests, and evaluation outputs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `4,302` stars, `2,297` forks, and `351` open issues on `kubeflow/pipelines` (`Apache-2.0`).
* **Pipeline scheduling latency & artifact throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Backend stack idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Multi-language attack surface:** Go (`backend/`), Python (`sdk/`), and browser UI (`frontend/`) each carry distinct dependency update streams.
* **Arbitrary pipeline container risk:** User-submitted ML steps run arbitrary code inside cluster pods and can abuse mounted credentials if RBAC is broad.
* **Monorepo upgrade skew:** Mismatched `backend/` and `sdk/` minor versions break compiled pipeline specs across shared teams.

---

## Architectural Trade-offs and Limitations

* **Full ML platform vs. lightweight task runner:** Delivers lineage UI (`frontend/`), Python SDK, and artifact storage, whereas plain Kubernetes Jobs stay lighter for simple batch tasks.
* **Kubernetes-native vs. laptop-local UX:** Heavy backend stack suits shared GPU clusters, not local single-user ADE workflows.
* **External `Interop` vs. embedded runtime:** Sharbh leaves ML pipeline orchestration strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`Apache-2.0`** ML orchestrator (`4,302` stars, `2,297` forks). | Multi-stack Go/Python/React footprint adds ops burden. |
| Aligned `2.18.3` & `sdk-2.18.3` releases plus `SECURITY.md`. | `351` open issues and broad RBAC surface for untrusted steps. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `KubeRay`, `KServe`, and `Fluid` for AI pipelines. | Simpler orchestrators compete on setup speed. |
| `uv.lock`, `AGENTS.md`, and `CLAUDE.md` improve dev ergonomics. | Schema drift hurts teams that skip lockstep SDK upgrades. |

* **Strategic takeaway:** Classify **`Apache-2.0`** `Kubeflow Pipelines` as an optional remote AI/ML **`Interop`** target beside `KubeRay` and `KServe` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Kubeflow Pipelines (`2.18.3`) | KubeRay (`v1.8.0`) | KServe (Peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go / Python / React | Go | Go / Python | Pure Rust (`srx-verify`) |
| Primary focus | ML DAG pipelines | Ray on K8s | Model serving | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund cluster compute, metadata DB, object storage, SSO gateway, and ML-platform SRE maintenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML engineer:** Wants reproducible Python-authored training DAGs compiled into Kubernetes pipelines with lineage in `frontend/`.
* **Platform engineer:** Wants aligned `2.18.x` server and SDK releases, `manifests/`, and `SECURITY.md` governance across GPU clusters.
* **Operator / developer:** Wants reusable `components/` and versioned `samples/` without maintaining ad-hoc shell scripts.
* **Switching costs and lock-in:** High — component libraries, compiled IR specs, and metadata lineage schemas tie teams to KFP semantics.

---

## STRIDE Threat Model

| Category | Risk in Kubeflow Pipelines (`2.18.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthenticated submission hits `api/` | Require SSO/OIDC and cluster RBAC on ingress |
| **Tampering** | Untrusted container mutates shared artifacts | Pin image digests and immutable object paths |
| **Repudiation** | Missing link between SDK code and run | Record Git commit, `sdk-2.18.3`, and digest |
| **Information Disclosure** | Pipeline pod reads another tenant secret | Isolate namespaces and scope secret mounts |
| **Denial of Service** | Fan-out DAG exhausts cluster GPU quota | Enforce namespace quotas and step retries |
| **Elevation of Privilege** | Step pod uses broad controller service account | Run steps under minimal non-root pod accounts |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| SDK/backend version skew | Medium | Medium | Failed pipeline compile | `VERSION` check | Pin matching `2.18.x` tags |
| Over-broad pod RBAC | High | Medium | Cross-tenant secret read | RBAC policy scan | Restrict service-account scope |
| Artifact store outage | High | Low | Stalled training DAGs | Storage alert | Restore bucket and retry step |
| Frontend/API auth drift | High | Low | Unauthorized UI access | Ingress audit | Fail closed at SSO proxy |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise ML platform teams running repeatable training and evaluation DAGs on Kubernetes. |
| **Positioning & Messaging** | Markets modular ML pipelines (`kubeflow.org`) standalone or inside the Kubeflow ecosystem. |
| **Distribution & Acquisition Channels** | Distributed via `kubeflow/pipelines` (`4,302` stars), PyPI `kfp`, and `manifests/`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); cloud providers offer managed pipeline services. |
| **Sales Motion & Adoption Loop** | Adopted when teams standardize Python ML workflows on shared Kubernetes clusters. |
| **Ecosystem, Partnerships & Moats** | Deep Kubeflow lineage (`2,297` forks), `ADOPTERS.md`, and `components/` reuse. |
| **Retention, Expansion & Risks** | Heavy backend ops and multi-stack complexity push smaller teams to lighter runners. |

### Sharbh Counter-GTM Playbook

* **Zero local ML backend bloat:** Keep developer laptops clean of metadata DBs and pipeline UI servers.
* **Clean remote `Interop`:** Archive pinned `2.18.3` / `sdk-2.18.3` specs and run receipts in `srx-verify` (`ADR-0008`).
* **Least-privilege defaults:** Document namespace isolation and scoped secret mounts for every ML step.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kubeflow Pipelines Effective Today

* Combines **`Apache-2.0`** Python SDK (`sdk-2.18.3`), Go `backend/`, and React `frontend/` with active synchronized releases (`2.18.3`) and `4,302` stars.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves cluster ML orchestration, metadata storage, and UI strictly out-of-process (`ADR-0008`).
* **Verification hygiene:** Tracks pinned server/SDK tags, container digests, and RBAC checks inside `srx-verify`.
* **Ecosystem pairing:** Complements `KubeRay`, `KServe`, and `Fluid` dossiers inside Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Running full Go/Python/React ML orchestration stacks locally on developer laptops.
* Executing untrusted pipeline steps with broad cluster-controller service accounts.
* Allowing unpinned SDK and backend minor versions to drift across deployments.

---

## Primary Sources

* [kubeflow/pipelines Repository (Apache-2.0)](https://github.com/kubeflow/pipelines)
* [Kubeflow Pipelines Documentation](https://www.kubeflow.org/docs/components/pipelines/)
* [Kubeflow Pipelines `2.18.3` Release Notes](https://github.com/kubeflow/pipelines/releases/tag/2.18.3)
* [Kubeflow Pipelines `LICENSE` (Apache-2.0)](https://github.com/kubeflow/pipelines/blob/main/LICENSE)
* [Kubeflow Pipelines `SECURITY.md`](https://github.com/kubeflow/pipelines/blob/main/SECURITY.md)

---

## Cross-References

* [KubeRay Dossier](../kuberay/README.md)
* [KServe Dossier](../kserve/README.md)
* [Fluid Dossier](../fluid/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
