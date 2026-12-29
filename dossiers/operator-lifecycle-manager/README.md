# Operator Lifecycle Manager (OLM v0)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [operator-framework/operator-lifecycle-manager](https://github.com/operator-framework/operator-lifecycle-manager) | [olm.operatorframework.io](https://olm.operatorframework.io)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.5`, `go-air/gini v1.0.4`, `blang/semver/v4`, `coreos/go-semver`, `evanphx/json-patch v5.9.11+incompatible`, `fsnotify v1.10.1`, `distribution/reference`) Kubernetes operator installation, dependency resolution, and lifecycle controller (**maintenance mode — v0**) (`cmd/`, `pkg/`, `deploy/`, `doc/`, `util/`, `vendor/`, `OWNERS`, `Makefile`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Operator Lifecycle Manager (OLM v0)** (`operator-framework/operator-lifecycle-manager`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `operator-framework/operator-lifecycle-manager` | SPDX `Apache-2.0` | release `v0.46.0` | stars `1865` | pushed `2026-12-23` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes operator lifecycle controllers installed via `deploy/` / `install.sh`. |
| **TUI** | None | Headless Kubernetes controller suite only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster operator manager; no bundled IDE extension. |
| **Web** | None | Docs hosted at `olm.operatorframework.io` (`doc/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,865` stars, `591` forks, `1` open issue, and `22` open PRs on `operator-framework/operator-lifecycle-manager` (`master` branch, HEAD `0c44dbd98f` committed `2026-12-18`, pushed `2026-12-23`).
* **Verified releases:** Latest **`v0.46.0`** (`2026-07-23`), after `v0.45.0` (`2026-06-15`), `v0.44.0` (`2026-06-08`), and `v0.43.0` (`2026-05-27`).
* **CRITICAL lifecycle status (`README.md`):** Upstream explicitly marks **OLM v0** in **maintenance mode** — accepts no new features and no non-critical outage fixes — while work moves to **OLM v1** (`operator-framework/operator-controller`).
* **Security reporting note:** **No root `SECURITY.md` observed**; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **SAT-based dependency resolution (`go-air/gini v1.0.4`):** Computes compatible operator version sets across catalogs using a Boolean satisfiability solver and semantic version constraints (`blang/semver/v4`).
* **Operator installation & upgrade orchestration (`pkg/`, `cmd/`):** Manages operator bundles, CRDs, RBAC, and rolling upgrades inside Kubernetes clusters via declarative subscriptions and catalogs.
* **Vendored Go build (`vendor/`):** Pins dependency versions (`go 1.26.5`) and ships release tarballs/manifests through `goreleaser` and `install.sh`.
* **Maintenance-mode posture:** Receives periodic dependency bumps (`v0.43.0`–`v0.46.0`) and critical fixes only; zero new architectural features accepted.
* **Migration target (`OLM v1`):** Upstream recommends evaluating `operator-framework/operator-controller` for new greenfield deployments to avoid v0 architectural limits.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `OLM v0` strictly as an optional external legacy Kubernetes operator-management **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Catalog["Operator Catalogs"] --> OLM["OLM v0 Controllers (v0.46.0, Maint)"]
    OLM -->|"SAT Resolver (gini)"| Plan["InstallPlan / Upgrade Graph"]
    Plan --> K8s["CRDs / RBAC / Operator Pods"]
    Sharbh["Sharbh / srx-verify (Legacy Interop)"] --> OLM
```

---

## Release Notes and Feature Evolution

* **`v0.46.0` (`2026-07-23`, pushed `2026-12-23`, `1,865` stars, `Apache-2.0`):** Maintenance release bumping dependencies under OLM v0 maintenance-mode policy.
* **`v0.45.0` (`2026-06-15`), `v0.44.0` (`2026-06-08`), & `v0.43.0` (`2026-05-27`):** Dependency-maintenance releases keeping Go and upstream packages current with zero new features.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/` manifests, `install.sh` release bundles, and Kubernetes CRD resources (`Subscription`, `OperatorGroup`, `CatalogSource`).
* **Key lifecycle caveat:** Plan migrations toward `OLM v1` (`operator-controller`) for new clusters rather than expanding greenfield dependencies on v0.
* **Security scope:** OLM holds broad cluster-level RBAC to install CRDs and operator RBAC; restrict catalog sources strictly to trusted registries, pin `v0.46.0` digests, and note **no root `SECURITY.md` observed**.
* **Keybindings:** None; headless Kubernetes controller suite.

---

## Developer Workflow Analysis

1. **Assess v0 vs. v1:** Use `OLM v0` only for existing fleets that already depend on it; prefer `operator-controller` (`OLM v1`) for new clusters.
2. **Restrict catalogs:** Configure only approved internal or signed operator catalogs to prevent arbitrary CRD/RBAC installation.
3. **Track upgrades manually:** Pin catalog bundle digests and watch release tags because v0 accepts critical fixes only.
4. **Archive receipts:** Record `v0.46.0` digests and maintenance-mode status inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,865` stars, `591` forks, `1` open issue, and `22` open PRs on `operator-framework/operator-lifecycle-manager` (`Apache-2.0`).
* **Resolution latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go controller suite).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `operator-framework/operator-lifecycle-manager`.
* **Maintenance-mode risk:** Accepts no new features and no non-critical outage fixes; long-term users face eventual deprecation as OLM v1 matures.
* **High RBAC blast radius:** By design, installs CRDs, ClusterRoles, and workloads from catalog bundles — untrusted catalogs become full cluster-takeover vectors.
* **No root `SECURITY.md` and legacy dep:** Missing root `SECURITY.md`, and `go.mod` carries `evanphx/json-patch v5.9.11+incompatible`.

---

## Architectural Trade-offs and Limitations

* **SAT resolver vs. Helm/GitOps:** Automated dependency resolution simplifies multi-operator upgrades on OpenShift/Kubernetes, but adds opaque failure states compared to explicit Helm or GitOps manifests.
* **Maintenance mode (v0) vs. OLM v1:** Upstream itself directs future architectural work to `operator-framework/operator-controller`.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `1,865` stars, `591` forks. | **Maintenance mode** (no new features). |
| Proven SAT dependency resolver (`gini`). | Broad cluster-admin RBAC; no `SECURITY.md`. |

| Opportunities | Threats |
| :--- | :--- |
| Predictable legacy bridge to OLM v1. | Untrusted catalog supply-chain risk. |
| Periodic dep bumps keep `go 1.26.5` fresh. | Complex migration off v0 CRDs/bundles. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `OLM v0` strictly as a legacy external Kubernetes **`Interop`** target flagged in maintenance mode, not a default recommendation for new clusters (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | OLM v0 (`v0.46.0`) | Helm | Kustomize | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** (maint mode) | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.5`) | Go CLI | Go CLI | Pure Rust (`srx-verify`) |
| Primary role | Legacy operator lifecycle | Chart packaging | Overlay patching | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb maintenance-mode risk, cluster-RBAC auditing, and future migration cost to OLM v1 or GitOps tooling.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Maintains existing Kubernetes/OpenShift operator catalogs and automated SemVer upgrades on legacy OLM v0 fleets.
* **SRE / operator:** Audits cluster-level `InstallPlan` approvals and restricts `CatalogSource` registries to prevent unauthorized installs.
* **Developer:** Consumes pre-approved operators exposed in namespaces without manually installing CRDs.
* **Switching costs and lock-in:** High — `Subscription`, `OperatorGroup`, and `CatalogSource` resources plus bundle formats create substantial migration friction when transitioning to OLM v1 or Helm/GitOps; maintenance mode is the primary churn trigger.

---

## STRIDE Threat Model

| Category | Risk in OLM v0 (`v0.46.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue `CatalogSource` serves fake bundle | Allowlist signed registries & verify digests |
| **Tampering** | Compromised operator bundle installs backdoor | Enforce manual `InstallPlan` approval |
| **Repudiation** | Unrecorded auto-upgrade of operator | Archive `v0.46.0` & bundle digests in `srx-verify` |
| **Information Disclosure** | Over-broad operator RBAC reads Secrets | Audit bundle RBAC before approving installs |
| **Denial of Service** | Failed SAT resolution stalls upgrades | Freeze pinned channels & test in staging |
| **Elevation of Privilege** | Catalog installer holds cluster-admin | Restrict `OperatorGroup` namespace scopes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unfixed non-critical bug | Medium | High | Operational friction (v0 maint) | Issue triage | Work around or migrate to OLM v1 |
| Malicious catalog bundle | Critical | Low | Full cluster compromise | Registry/RBAC audit | Revoke catalog & audit installed CRDs |
| Broken SAT dependency graph | Medium | Medium | Blocked operator upgrades | `InstallPlan` status | Pin operator channel & resolve conflict |
| Missing root `SECURITY.md` | Low | Low | Advisory lookup friction | Policy audit | Track Operator Framework org advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise Kubernetes and OpenShift teams operating existing OLM v0 operator fleets. |
| **Positioning & Messaging** | Legacy maintenance-mode framework for managing Kubernetes Operators pending OLM v1 transition. |
| **Distribution & Acquisition Channels** | Distributed via `operator-framework/operator-lifecycle-manager` (`1,865` stars), Quay, and OpenShift. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Operator Framework community project. |
| **Sales Motion & Adoption Loop** | Installed by default in legacy OpenShift/OperatorHub workflows; greenfield moves to OLM v1. |
| **Ecosystem, Partnerships & Moats** | Deep historical OpenShift/OperatorHub install base (`591` forks). |
| **Retention, Expansion & Risks** | Explicit **maintenance mode** freezes feature growth and drives v1 migration. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave operator lifecycle managers external.
* **Explicit lifecycle flag:** Mark OLM v0 as **maintenance mode** and pin `v0.46.0` digests inside `srx-verify` (`ADR-0008`).
* **Registry allowlisting:** Treat external operator catalogs as privileged supply-chain inputs.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Operator Lifecycle Manager (OLM v0) Effective Today

* Offers a battle-tested **`Apache-2.0`** operator lifecycle manager (`v0.46.0`, `1,865` stars, `591` forks, `1` open issue) with SAT-based dependency resolution (`go-air/gini`), vendored `go 1.26.5` builds, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped legacy `Interop`:** Keeps OLM v0 strictly out-of-process and flags its maintenance-mode status (`ADR-0008`).
* **Pin receipts:** Tracks `v0.46.0` digests and catalog trust boundaries inside `srx-verify`.
* **Peer alignment:** Sits beside `helm`, `kustomize`, and `kuttl`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Adopting a maintenance-mode controller as the foundation for greenfield clusters.
* Allowing untrusted catalogs to trigger automatic cluster-admin CRD/RBAC mutations.
* Missing root `SECURITY.md` disclosure policy.

---

## Primary Sources

* [operator-framework/operator-lifecycle-manager Repository (Apache-2.0)](https://github.com/operator-framework/operator-lifecycle-manager)
* [OLM Documentation (`olm.operatorframework.io`)](https://olm.operatorframework.io)
* [OLM `v0.46.0` Release Notes](https://github.com/operator-framework/operator-lifecycle-manager/releases/tag/v0.46.0)
* [OLM v1 Successor (`operator-framework/operator-controller`)](https://github.com/operator-framework/operator-controller)

---

## Cross-References

* [Helm Dossier](../helm/README.md)
* [Kustomize Dossier](../kustomize/README.md)
* [KUTTL Dossier](../kuttl/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
