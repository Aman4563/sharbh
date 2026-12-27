# Fluid

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [fluid-cloudnative/fluid](https://github.com/fluid-cloudnative/fluid) *(`fluid-cloudnative.github.io/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CNCF elastic data abstraction and acceleration operator for Kubernetes (`addons/`, `api/`, `charts/`, `cmd/`, `config/`, `csi/`, `docker/`, `docs/`, `hack/`, `integration/`, `pkg/`, `samples/`, `sdk/`, `security/`, `static/`, `test/`, `tools/`, `vendor/`, `version.go`, `go.mod`, `go.sum`, `Makefile`, `ADOPTERS.md`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `MAINTAINERS_COMMITTERS.md`, `OWNERS`, `PROJECT`, `RELEASE.md`, `ROADMAP.md`, `SECURITY.md`, `SECURITY_CONTACTS`, `.golangci.yml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Fluid** (`fluid-cloudnative/fluid`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fluid-cloudnative/fluid` | SPDX `Apache-2.0` | release `v1.0.8` | stars `2,003` | pushed `2026-12-23` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as Kubernetes controllers and `csi/` plugins deployed via `charts/`, `config/`, and `kubectl`. |
| **TUI** | None | Headless Kubernetes data-acceleration operator and YAML CRDs only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster data-caching operator; no bundled IDE extension. |
| **Web** | None | Documentation hosted at `fluid-cloudnative.github.io/` (`docs/`). |
| **Mobile** | None | Cluster AI/big-data storage acceleration only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,003` stars, `1,272` forks, and `234` open issues on `fluid-cloudnative/fluid` (`master` branch).
* **Verified releases & cadence note:** `v1.0.8` (`2025-10-31`, ~14-month tag gap despite commits pushed `2026-12-23`), following `v1.0.7` (`2025-09-20`), `v1.0.6` (`2025-07-12`), and `v1.0.5` (`2025-02-26`).
* **Strong security doc coverage:** Root tracks `SECURITY.md`, `SECURITY_CONTACTS`, and a dedicated `security/` directory.
* **Go operator & vendored build:** Uses `go.mod`, `go.sum`, `vendor/`, `version.go`, `PROJECT`, and `k8s-mod.sh`.

---

## Core Concepts and Technical Mechanisms

* **Data-abstraction operator (`api/`, `cmd/`, `pkg/`):** Models remote datasets and cache runtimes as declarative Kubernetes custom resources.
* **CSI volume bridge (`csi/`):** Mounts accelerated distributed cache layers directly into AI training and big-data pods.
* **Pluggable runtime addons (`addons/`):** Extends core dataset scheduling with engine-specific storage and caching integrations.
* **Helm & manifest packaging (`charts/`, `config/`, `samples/`):** Ships installable charts and sample dataset specs for cluster onboarding.
* **Companion SDK (`sdk/`):** Exposes programmatic helpers for integrating dataset workflows from external ML pipelines.
* **Dedicated security layout (`SECURITY.md`, `SECURITY_CONTACTS`, `security/`):** Centralizes disclosure contacts and security assets in-tree.
* **CNCF governance (`ADOPTERS.md`, `GOVERNANCE.md`, `MAINTAINERS_COMMITTERS.md`, `OWNERS`):** Documents community stewardship and adopter deployments.
* **Vendored dependency hygiene (`vendor/`, `go.mod`, `go.sum`):** Locks Go dependency snapshots inside the repository.
* **Integration & container builds (`integration/`, `docker/`, `test/`, `tools/`):** Verifies controller-to-CSI workflows across Kubernetes versions.
* **Bilingual docs (`README.md`, `README-zh_CN.md`, `docs/`):** Reaches global and Chinese cloud-native AI infrastructure teams.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of CSI daemons and distributed cache clusters, and treats **`Apache-2.0`** `Fluid` strictly as an optional remote AI/big-data **`Interop`** layer (`ADR-0008`).

```mermaid
flowchart LR
    Data["Remote Object / File Storage"] --> Fluid["Fluid Operator (v1.0.8)"]
    Fluid --> CSI["csi/ & addons/ Cache Runtimes"]
    CSI --> Workloads["AI Training & Big-Data Pods"]
    JFS["JuiceFS & KubeRay (Peers)"] --> CSI
    Sharbh["Sharbh / srx-verify (Remote Storage Interop)"] --> Fluid
```

---

## Release Notes and Feature Evolution

* **`v1.0.8` (`2025-10-31`, pushed `2026-12-23`, `2,003` stars, `Apache-2.0`):** Latest stable tag after `v1.0.7` (`2025-09-20`), `v1.0.6` (`2025-07-12`), and `v1.0.5` (`2025-02-26`).
* **~14-month release tag gap:** Commits landed on `master` through `2026-12-23`, yet no new tagged release followed `v1.0.8` (`2025-10-31`).
* **High fork ratio (`1,272` forks vs. `2,003` stars):** Broad customization activity alongside `234` open issues.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `config/`, `samples/`, `addons/`, `k8s-mod.sh`, `version.go`, and `go.mod`.
* **Security scope:** Restrict privileged `csi/` mount capabilities to dedicated storage nodes, isolate dataset credentials per namespace, monitor the ~14-month gap since `v1.0.8`, and follow `SECURITY.md` for vulnerability reporting.
* **Keybindings:** None; headless Kubernetes operator and CSI plugin.

---

## Developer Workflow Analysis

1. **Assess release lag:** Review `master` commits since `v1.0.8` (`2025-10-31`) before production rollout.
2. **Install via `charts/`:** Deploy Fluid controllers and `csi/` components into isolated storage namespaces.
3. **Declare datasets & runtimes:** Bind remote object storage using scoped credentials and `samples/` templates.
4. **Archive audit receipts:** Record pinned chart tags, backend runtime versions, and CSI RBAC checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,003` stars, `1,272` forks, and `234` open issues on `fluid-cloudnative/fluid` (`Apache-2.0`).
* **Cache hit ratio & AI training read speedup:** `Unmeasured` inside the Sharbh benchmark harness.
* **Operator and CSI plugin idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, `SECURITY_CONTACTS`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **14-month tag gap:** Long delay since `v1.0.8` (`2025-10-31`) leaves production users choosing between stale tags and untagged `master` builds.
* **Privileged CSI surface:** Host-mount `csi/` plugins hold elevated node capabilities and require tight RBAC isolation.
* **Vendor drift risk:** Vendored Go dependencies inside `vendor/` age quickly when releases lag by over a year.

---

## Architectural Trade-offs and Limitations

* **Kubernetes cache abstraction vs. direct POSIX client:** Coordinates dataset locality across pods better than per-pod clients, while adding operator and CSI overhead compared to standalone `JuiceFS`.
* **High fork customization vs. release cadence:** `1,272` forks signal strong enterprise interest, yet slow official tags create version uncertainty.
* **External `Interop` vs. embedded runtime:** Sharbh keeps distributed data-caching daemons strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF **`Apache-2.0`** data abstraction (`2,003` stars, `1,272` forks). | ~14-month tag gap since `v1.0.8` (`2025-10-31`). |
| `SECURITY.md`, `SECURITY_CONTACTS`, `security/`, and `csi/`. | `234` open issues and privileged CSI host-mount scope. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `KubeRay`, `JuiceFS`, and `Kubeflow Pipelines`. | Direct storage CSIs reduce need for an extra cache layer. |
| High fork ratio supports broad ecosystem extensions. | Stale release cadence hurts regulated-cluster adoption. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Fluid` strictly as an optional remote AI/big-data caching **`Interop`** target (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Fluid (`v1.0.8`) | JuiceFS (`v1.4.2`) | SeaweedFS (`4.59`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (operator + CSI) | Go (FUSE + SDK) | Go (+ Rust work) | Pure Rust (`srx-verify`) |
| Primary focus | K8s dataset cache | POSIX over S3 | S3/file/block store | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund NVMe/RAM cache nodes, object-storage egress, CSI security audits, and patch tracking.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML platform engineer:** Wants elastic Kubernetes-native data caching across GPU training pods without rewriting job storage code.
* **Storage operator:** Wants declarative `api/` datasets, `addons/` runtimes, and `SECURITY_CONTACTS` disclosure channels.
* **Developer:** Wants remote datasets exposed as standard PVCs inside training containers.
* **Switching costs and lock-in:** Moderate — PVC consumers stay portable, while dataset CRDs and `addons/` runtime tuning require migration effort.

---

## STRIDE Threat Model

| Category | Risk in Fluid (`v1.0.8`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue pod claims tenant dataset PVC | Enforce namespace RBAC and admission policies |
| **Tampering** | Cache node corrupts shared dataset | Validate backing-store checksums and read-only mounts |
| **Repudiation** | Missing record of cache eviction/access | Export signed operator and CSI audit logs |
| **Information Disclosure** | Shared cache leaks cross-tenant data | Segregate cache runtimes per tenant namespace |
| **Denial of Service** | Unbounded cache fill evicts node pods | Apply storage quotas and dedicated cache pools |
| **Elevation of Privilege** | Compromised `csi/` pod escapes node | Isolate node plugins and restrict host mounts |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 14-month release lag (`v1.0.8`) | High | High | Unpatched Go CVEs | Release monitor | Audit `master` and rebuild patched images |
| Privileged CSI failure | High | Medium | Node-level mount outage | Node/CSI alert | Restart plugin and drain affected node |
| Cache eviction thrash | Medium | Medium | Slow GPU training I/O | Latency metrics | Tune cache tier sizing and quotas |
| Credential leak in dataset CR | High | Low | Remote bucket exposure | Secret scanner | Rotate bucket keys and scope IAM |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native AI and big-data teams running I/O-bound training clusters on Kubernetes. |
| **Positioning & Messaging** | Markets elastic data abstraction and acceleration (`fluid-cloudnative.github.io`) under CNCF. |
| **Distribution & Acquisition Channels** | Distributed via `fluid-cloudnative/fluid` (`2,003` stars), Helm `charts/`, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); enterprise platforms offer commercial cache runtimes. |
| **Sales Motion & Adoption Loop** | Adopted when remote object-storage latency starves expensive GPU clusters. |
| **Ecosystem, Partnerships & Moats** | High fork ratio (`1,272` forks), CNCF brand, and `ADOPTERS.md` references. |
| **Retention, Expansion & Risks** | ~14-month release tag gap undermines buyer confidence versus active storage peers. |

### Sharbh Counter-GTM Playbook

* **Zero local CSI bloat:** Keep developer laptops clean of privileged mount plugins and cache daemons.
* **Clean remote `Interop`:** Record pinned `v1.0.8` tags and post-`2025-10-31` patch reviews inside `srx-verify` (`ADR-0008`).
* **Cadence disclosure:** Flag the ~14-month tag gap transparently before production selection.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Fluid Effective Today

* Offers CNCF **`Apache-2.0`** Kubernetes dataset orchestration (`2,003` stars, `1,272` forks) with `csi/`, `addons/`, `sdk/`, and strong root security metadata (`SECURITY.md`, `SECURITY_CONTACTS`, `security/`).

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps CSI mount plugins and cache runtimes strictly out-of-process (`ADR-0008`).
* **Audit discipline:** Tracks release-tag lags, pinned chart versions, and namespace isolation inside `srx-verify`.
* **Complementary pairing:** Sits beside `JuiceFS`, `Kubeflow Pipelines`, and `KubeRay` in Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Deploying privileged `csi/` mount plugins on developer workstations.
* Sharing unsegregated cache runtimes across untrusted tenants.
* Treating a 14-month-old tag (`v1.0.8`) as automatically current without inspecting `master`.

---

## Primary Sources

* [fluid-cloudnative/fluid Repository (Apache-2.0)](https://github.com/fluid-cloudnative/fluid)
* [Fluid Documentation Site](https://fluid-cloudnative.github.io/)
* [Fluid `v1.0.8` Release Notes](https://github.com/fluid-cloudnative/fluid/releases/tag/v1.0.8)
* [Fluid `LICENSE` (Apache-2.0)](https://github.com/fluid-cloudnative/fluid/blob/master/LICENSE)
* [Fluid `SECURITY.md`](https://github.com/fluid-cloudnative/fluid/blob/master/SECURITY.md)

---

## Cross-References

* [JuiceFS Dossier](../juicefs/README.md)
* [Kubeflow Pipelines Dossier](../kubeflow-pipelines/README.md)
* [KubeRay Dossier](../kuberay/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
