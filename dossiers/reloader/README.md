# Reloader

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [stakater/Reloader](https://github.com/stakater/Reloader) *(`docs.stakater.com/reloader/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes controller for rolling workload updates on ConfigMap/Secret changes (`cmd/`, `internal/`, `pkg/`, `deployments/`, `adopters/`, `assets/`, `scripts/`, `styles/`, `test/`, `Dockerfile`, `Dockerfile.ubi`, `ubi-build-files-amd64.txt`, `ubi-build-files-arm64.txt`, `MAINTAINERS`, `VERSION`, `.trivyignore`, `.goreleaser.yml`, `.golangci.yml`, `renovate.json`, `okteto.yml`, `sonar-project.properties`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Reloader** (`stakater/Reloader`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `stakater/Reloader` | SPDX `Apache-2.0` | release `v1.4.25` | stars `10,658` | pushed `2026-12-13` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes controller binary (`cmd/`) configured via flags and workload annotations. |
| **TUI** | None | Headless Kubernetes controller and annotation workflow only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster automation controller; no bundled IDE extension. |
| **Web** | None | Documentation hosted at `docs.stakater.com/reloader/`. |
| **Mobile** | None | Cluster workload-reload controller only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `10,658` stars, `696` forks, and `136` open issues on `stakater/Reloader` (`v2` default branch).
* **Verified dual-track releases:** Stable `v1.4.25` (`2026-11-20`) & `chart-v2.2.21` (`2026-11-23`), alongside beta pre-releases `v2.0.0-beta.3` (`2026-11-20`) & `chart-v3.0.0-beta.6` (`2026-11-23`), pushed `2026-12-13`.
* **Enterprise packaging:** Ships `Dockerfile.ubi`, `ubi-build-files-amd64.txt`, and `ubi-build-files-arm64.txt` alongside standard `Dockerfile`.
* **Quality & dependency hygiene:** Root includes `.trivyignore`, `.goreleaser.yml`, `.golangci.yml`, `renovate.json`, `sonar-project.properties`, `okteto.yml`, and `adopters/`.

---

## Core Concepts and Technical Mechanisms

* **Config/Secret change watcher (`cmd/`, `internal/`, `pkg/`):** Monitors Kubernetes ConfigMaps and Secrets and triggers rolling restarts on annotated workloads when values change.
* **Annotation-driven opt-in:** Keeps workload restart triggers declarative inside deployment manifests rather than custom imperative scripts.
* **Dual `v1` and `v2` transition:** Default branch sits on `v2`, publishing beta tracks (`v2.0.0-beta.3`, `chart-v3.0.0-beta.6`) alongside stable `v1.4.25` (`chart-v2.2.21`).
* **UBI enterprise builds (`Dockerfile.ubi`, `ubi-build-files-amd64.txt`, `ubi-build-files-arm64.txt`):** Supports hardened multi-arch Red Hat UBI container builds for regulated clusters.
* **Automated releases (`.goreleaser.yml`, `VERSION`):** Standardizes binary builds and version tracking across controller and chart artifacts.
* **Static analysis & scanning (`sonar-project.properties`, `.golangci.yml`, `.trivyignore`):** Tracks code quality, Go lint rules, and explicit container CVE exceptions.
* **Dependency automation (`renovate.json`):** Keeps Go dependencies and build images current via automated PRs.
* **Deployment templates (`deployments/`):** Provides Helm charts and raw Kubernetes YAML manifests for cluster-wide or namespace-scoped installs.
* **Community adopters (`adopters/`, `MAINTAINERS`):** Documents real-world production usage and maintainer governance openly.
* **Style & dev tooling (`styles/`, `okteto.yml`, `test/`):** Supports contributor linting, remote dev environments, and controller regression tests.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer machines free of cluster watcher controllers, and treats **`Apache-2.0`** `Reloader` strictly as an optional remote Kubernetes **`Interop`** utility (`ADR-0008`).

```mermaid
flowchart LR
    Secret["Secret / ConfigMap Update (ESO / cert-manager)"] --> Rel["Reloader Controller (v1.4.25)"]
    Cfg["deployments/ (Annotations & RBAC)"] --> Rel
    Rel --> Roll["Rolling Restart of Workloads"]
    Argo["Argo CD (GitOps Sync)"] --> Secret
    Sharbh["Sharbh / srx-verify (Remote Cluster Interop)"] --> Rel
```

---

## Release Notes and Feature Evolution

* **`v1.4.25` & `chart-v2.2.21` (`2026-11-20` / `2026-11-23`, pushed `2026-12-13`, `10,658` stars, `Apache-2.0`):** Mature stable release line.
* **Active `v2` beta cycle:** Pre-releases `v2.0.0-beta.3` (`2026-11-20`) and `chart-v3.0.0-beta.6` (`2026-11-23`) advance on default branch `v2`.
* **Wide Kubernetes adoption (`696` forks, `136` open issues):** Popular single-purpose utility complementing `External Secrets`, `Sealed Secrets`, and `cert-manager`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deployments/` Helm values (`chart-v2.2.21` / `chart-v3.0.0-beta.6`), `VERSION`, `.trivyignore`, `Dockerfile.ubi`, and workload metadata annotations.
* **Security scope:** Restrict Secret-watch RBAC to approved namespaces rather than cluster-wide read grants, review `.trivyignore` entries before upgrades, pin either stable `v1.4.25` or beta `v2.0.0-beta.3` explicitly, and never expose controller metrics unauthenticated.
* **Keybindings:** None; headless Kubernetes controller binary.

---

## Developer Workflow Analysis

1. **Choose release track:** Pin stable `v1.4.25` (`chart-v2.2.21`) for production; evaluate `v2.0.0-beta.3` (`chart-v3.0.0-beta.6`) in staging first.
2. **Scope RBAC tightly:** Install namespace-scoped watchers wherever workloads do not require cluster-wide Secret observation.
3. **Pair with secret syncers:** Combine with `External Secrets`, `Sealed Secrets`, or `cert-manager` so rotated values reload apps cleanly.
4. **Archive rollout receipts:** Record pinned chart tags and annotation audits inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `10,658` stars, `696` forks, and `136` open issues on `stakater/Reloader` (`Apache-2.0`).
* **Watch-to-restart latency & API-server load:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `.trivyignore`, and NVD for current CVEs (no CVEs invented).
* **Cluster-wide Secret read risk:** Default cluster-scoped installs grant read/watch visibility across Secrets unless restricted to target namespaces.
* **Thundering-herd restarts:** Updating a shared ConfigMap or Secret referenced by many deployments can trigger simultaneous rolling restarts.
* **Stable vs. `v2` beta confusion:** Default branch `v2` serves beta code while production users pin `v1.4.25`, requiring explicit version selection.

---

## Architectural Trade-offs and Limitations

* **Simple annotation reload vs. GitOps hash suffixes:** Easier to adopt with static Secret/ConfigMap names from `External Secrets`, whereas Kustomize hash suffixes trigger native rollouts in `Argo CD`.
* **Focused watcher vs. full platform:** Excels at one narrow job without extra CRDs, though broad Secret watch RBAC demands discipline.
* **External `Interop` vs. embedded daemon:** Sharbh keeps cluster watcher controllers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Widely trusted **`Apache-2.0`** utility (`10,658` stars, `696` forks). | Cluster-wide Secret watch RBAC enlarges blast radius. |
| UBI multi-arch builds (`Dockerfile.ubi`) and `chart-v2.2.21`. | `v1` stable vs. `v2` beta branch split invites confusion. |

| Opportunities | Threats |
| :--- | :--- |
| Natural partner to `External Secrets` and `cert-manager`. | GitOps tools (`Argo CD`) and Kustomize handle some reloads natively. |
| Low friction keeps adoption high across platform teams. | Simultaneous reloads on shared secrets risk outages. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Reloader` as a focused remote Kubernetes workload-reload **`Interop`** utility (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Reloader (`v1.4.25`) | External Secrets (`Interop`) | Argo CD (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (K8s controller) | Go (K8s operator) | Go (GitOps server) | Pure Rust (`srx-verify`) |
| Primary focus | Config/Secret reload | Secret syncing | GitOps delivery | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; minimal single-controller footprint traded against Secret-watch RBAC review.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants rotated Secrets and ConfigMaps (`External Secrets`, `cert-manager`) to trigger clean rolling restarts automatically.
* **SRE / operator:** Wants hardened UBI multi-arch images (`Dockerfile.ubi`), `.trivyignore` transparency, and namespace-scoped watch modes.
* **Developer:** Wants config changes picked up by deployments without running manual `kubectl rollout restart` commands.
* **Switching costs and lock-in:** Very low — removing workload annotations returns pods to standard Kubernetes rollout behavior.

---

## STRIDE Threat Model

| Category | Risk in Reloader (`v1.4.25`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue pod impersonates controller identity | Bind dedicated minimal service account |
| **Tampering** | Malicious Secret update loops pod restarts | Lock down Secret write RBAC and GitOps review |
| **Repudiation** | Unexplained pod restarts during incidents | Export controller logs and K8s audit events |
| **Information Disclosure** | Cluster-wide Secret watch leaks data | Use namespace-scoped installs where feasible |
| **Denial of Service** | Shared ConfigMap edit restarts entire fleet | Add `PodDisruptionBudget` and limit opt-ins |
| **Elevation of Privilege** | Compromised watcher reads cluster Secrets | Scan images (`.trivyignore`) and pin digests |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Shared secret restart storm | High | Medium | Broad replica churn | Rollout spike alert | Pause controller and stagger restarts |
| Accidental `v2` beta rollout | Medium | Medium | Unexpected API/flag shift | Chart tag policy check | Pin `v1.4.25` and `chart-v2.2.21` |
| Stale `.trivyignore` exception | Medium | Low | Unpatched container flaw | Scheduled image scan | Upgrade image and prune ignore file |
| Over-broad Secret RBAC | High | Medium | Excess data exposure | RBAC audit check | Restrict watcher to target namespaces |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform and DevOps teams rotating ConfigMaps, Secrets, and TLS certs. |
| **Positioning & Messaging** | Markets automated rolling updates on Secret/ConfigMap changes (`docs.stakater.com/reloader/`). |
| **Distribution & Acquisition Channels** | Distributed via `stakater/Reloader` (`10,658` stars), Helm charts, and UBI images. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); boosts Stakater brand and enterprise consulting funnel. |
| **Sales Motion & Adoption Loop** | Solves an immediate day-two Kubernetes annoyance in under five minutes. |
| **Ecosystem, Partnerships & Moats** | `696` forks, `adopters/`, UBI multi-arch packaging, and near-universal K8s familiarity. |
| **Retention, Expansion & Risks** | Native GitOps hash strategies and `v2` beta migration friction pose modest headwinds. |

### Sharbh Counter-GTM Playbook

* **Zero local cluster bloat:** Keep developer machines free of Kubernetes watcher controllers.
* **Clean remote `Interop`:** Document pinned `v1.4.25` tags and namespace-scoped RBAC in `srx-verify` (`ADR-0008`).
* **Least-privilege stance:** Prefer scoped Secret watches over cluster-wide read grants.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Reloader Effective Today

* Solves Kubernetes ConfigMap/Secret rolling restarts cleanly under **`Apache-2.0`** (`10,658` stars, `696` forks) with `v1.4.25`, `chart-v2.2.21`, and UBI multi-arch builds (`Dockerfile.ubi`).

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps `Reloader` strictly on remote clusters without embedding Go controllers in `srxd` (`ADR-0008`).
* **Evidence hygiene:** Tracks pinned stable vs. beta chart tags and RBAC scope checks inside `srx-verify`.
* **Complementary layering:** Pairs beside `External Secrets`, `Sealed Secrets`, `cert-manager`, and `Argo CD` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Granting cluster-wide Secret read access when namespace-scoped watches suffice.
* Mixing default-branch `v2` beta tags into production manifests by accident.
* Allowing unthrottled shared-secret edits to restart every deployment simultaneously.

---

## Primary Sources

* [stakater/Reloader Repository (Apache-2.0)](https://github.com/stakater/Reloader)
* [Reloader Official Documentation](https://docs.stakater.com/reloader/)
* [Reloader `v1.4.25` Release Notes](https://github.com/stakater/Reloader/releases/tag/v1.4.25)
* [Reloader `LICENSE` (Apache-2.0)](https://github.com/stakater/Reloader/blob/v2/LICENSE)
* [Reloader `.trivyignore`](https://github.com/stakater/Reloader/blob/v2/.trivyignore)

---

## Cross-References

* [External Secrets Dossier](../external-secrets/README.md)
* [Sealed Secrets Dossier](../sealed-secrets/README.md)
* [cert-manager Dossier](../cert-manager/README.md)
* [Argo CD Dossier](../argocd/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
