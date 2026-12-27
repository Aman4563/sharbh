# Carvel kapp-controller

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [carvel-dev/kapp-controller](https://github.com/carvel-dev/kapp-controller) *(`carvel.dev/kapp-controller`, alias `vmware-tanzu/carvel-kapp-controller`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** Kubernetes continuous delivery and package-management controller (`cli/`, `cmd/`, `pkg/`, `config/`, `config-dev/`, `config-release/`, `alpha-releases/`, `docs/`, `examples/`, `hack/`, `test/`, `vendor/`, `features.yml`, `package-build.yml`, `package-resources.yml`, `go.mod`, `go.sum`, `Dockerfile`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `LICENSE`, `MAINTAINERS.md`, `NOTICE`, `README.md`, `ROADMAP.md`, `SECURITY.md`, `code-header-template.txt`, `.dockerignore`, `.golangci.yml`, `.wokeignore`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Carvel kapp-controller** (`carvel-dev/kapp-controller`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `carvel-dev/kapp-controller` | SPDX `Apache-2.0` | release `v0.61.2` | stars `327` | pushed `2026-12-26` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes CD/package controller (`cmd/`, `pkg/`) with companion `cli/` tooling (`kctrl`). |
| **TUI** | None | Headless Kubernetes packaging and reconciliation controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster CD controller; no bundled IDE extension. |
| **Web** | None | Docs hosted at `carvel.dev/kapp-controller` (`docs/`). |
| **Mobile** | None | Cluster package-management controller only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `327` stars, `134` forks, and `148` open issues on `carvel-dev/kapp-controller` (`develop` branch).
* **Verified releases:** `v0.61.2` (`2026-12-04`), `v0.61.1` (`2026-12-02`), `v0.61.0` (`2026-11-16`), `v0.60.10` (`2026-10-20`), and `v0.60.9` (`2026-09-24`), pushed `2026-12-26`.
* **Verified org transfer:** Former `vmware-tanzu/carvel-kapp-controller` redirects cleanly to `carvel-dev/kapp-controller`.
* **Governance & security hygiene:** Root tracks `GOVERNANCE.md`, `LICENSE`, `MAINTAINERS.md`, `NOTICE`, `ROADMAP.md`, `SECURITY.md`, `features.yml`, and `vendor/`.

---

## Core Concepts and Technical Mechanisms

* **Declarative Kubernetes CD & packaging (`cmd/`, `pkg/`, `cli/`):** Fetches, templates (`ytt`), deploys (`kapp`), and reconciles versioned Kubernetes applications and packages continuously.
* **Vendored reproducible builds (`vendor/`, `go.mod`, `go.sum`):** Pins Go dependencies cleanly inside the repository for air-gapped CI reliability.
* **Release configuration split (`config/`, `config-dev/`, `config-release/`, `alpha-releases/`):** Separates development manifests from stable release definitions cleanly.
* **Feature flags & package specs (`features.yml`, `package-build.yml`, `package-resources.yml`):** Tracks experimental controller features and Carvel package metadata explicitly.
* **Steady late-2026 cadence (`v0.61.2`, `v0.61.1`, `v0.61.0`, `v0.60.10`, `v0.60.9`):** Five releases shipped across three months through December `2026`, with pushes on `2026-12-26`.
* **Neutral Carvel governance (`GOVERNANCE.md`, `MAINTAINERS.md`, `ROADMAP.md`, `NOTICE`):** Preserves open stewardship post-transfer from `vmware-tanzu`.
* **Security reporting & headers (`SECURITY.md`, `code-header-template.txt`):** Documents disclosure procedures and **`Apache-2.0`** file headers clearly.
* **Companion Carvel suite:** Orchestrates `kapp`, `ytt`, and `imgpkg` directly inside the cluster control loop.
* **Notable backlog (`148` open issues across `327` stars):** Reflects broad enterprise packaging edge cases relative to smaller star base.
* **Namespace RBAC boundary:** Each `App` or `PackageInstall` executes reconciliation using an explicitly bound Kubernetes ServiceAccount.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of Kubernetes CD controllers and classifies **`Apache-2.0`** `Carvel kapp-controller` strictly as a remote cluster-delivery **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Repo["OCI Bundles (imgpkg) / Git"] --> KC["kapp-controller (v0.61.2)"]
    KC --> Ytt["ytt Templating Stage"]
    Ytt --> Kapp["kapp Deploy Engine"]
    Kapp --> Cluster["Target Namespace Resources"]
    Sharbh["Sharbh / srx-verify (CD Interop)"] --> KC
```

---

## Release Notes and Feature Evolution

* **`v0.61.2` (`2026-12-04`, pushed `2026-12-26`, `327` stars, `Apache-2.0`):** Latest patch after `v0.61.1` (`2026-12-02`), `v0.61.0` (`2026-11-16`), `v0.60.10` (`2026-10-20`), and `v0.60.9` (`2026-09-24`).
* **Strong pre-1.0 cadence:** Consistent monthly minors and fast patch follow-ups through late `2026`.
* **Heavy issue-to-star ratio (`148` issues / `327` stars):** Highlights active production use in complex enterprise clusters.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config-release/`, `features.yml`, `package-build.yml`, `package-resources.yml`, `vendor/`, and `go.mod`.
* **Security scope:** Bind least-privilege per-namespace ServiceAccounts to every `App` and `PackageInstall` (never default to cluster-admin), pin `v0.61.2` controller digests, fetch OCI bundles via `imgpkg` digests, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless Kubernetes CD controller and `cli/` helper.

---

## Developer Workflow Analysis

1. **Install `v0.61.2` via `config-release/`:** Verify pinned container digests before cluster rollout.
2. **Bind scoped ServiceAccounts:** Require every `App` CR to reference a dedicated least-privilege ServiceAccount.
3. **Compose Carvel packages:** Pair `imgpkg` bundles with `ytt` overlays and `kapp` diffing.
4. **Archive receipts:** Record pinned `v0.61.2` tags, `features.yml` flags, and bundle digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `327` stars, `134` forks, and `148` open issues on `carvel-dev/kapp-controller` (`Apache-2.0`).
* **Reconciliation latency & controller RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **ServiceAccount privilege creep:** Binding cluster-admin ServiceAccounts to tenant `App` objects enables full cluster takeover.
* **Untrusted fetch/template stage:** Executing arbitrary remote repos or unpinned bundles risks supply-chain injection during templating.
* **High open backlog (`148` issues):** Demands testing upgrades carefully in staging clusters.

---

## Architectural Trade-offs and Limitations

* **Carvel composable CD vs. `Flux` / `Argo CD`:** Strong Unix-style composition (`imgpkg` + `ytt` + `kapp`), smaller community footprint (`327` stars) than `Flux` or `Argo`.
* **Air-gap bundle strength vs. learning curve:** Excels with locked `imgpkg` bundles while requiring teams to learn Carvel CRD conventions.
* **External `Interop` vs. embedded runtime:** Sharbh keeps CD controllers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** Carvel CD core (`v0.61.2`). | Small `327`-star footprint; `148` open issues. |
| `vendor/`, `SECURITY.md`, `NOTICE`, air-gap fit. | Carvel-specific CRDs add onboarding curve. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs tightly with `kapp`, `ytt`, `imgpkg`. | `Flux` & `Argo CD` dominate new GitOps mindshare. |
| Per-`App` ServiceAccounts enforce tenant bounds. | Misconfigured cluster-admin SA breaks isolation. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Carvel kapp-controller` as a remote cluster-delivery **`Interop`** target beside `kapp`, `ytt`, and `imgpkg` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | kapp-controller (`v0.61.2`) | kapp | imgpkg (`v0.49.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (controller + `cli/`) | Go (CLI) | Go (CLI) | Pure Rust (`srx-verify`) |
| Primary focus | K8s CD & packaging | Diff/apply CLI | OCI config bundles | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage package repositories, per-`App` RBAC, and OCI registries.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants composable, air-gap-friendly Kubernetes package distribution (`v0.61.2`).
* **SRE / operator:** Wants deterministic `vendor/` builds, `SECURITY.md`, and per-`App` RBAC isolation.
* **Developer:** Wants repeatable package installs combining `ytt` configs with `imgpkg` lockfiles.
* **Switching costs and lock-in:** Moderate — `App` and `PackageInstall` CRDs are Carvel-specific while rendered YAML stays standard Kubernetes.

---

## STRIDE Threat Model

| Category | Risk in kapp-controller (`v0.61.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue registry serves forged bundle | Fetch strictly by immutable `imgpkg` digest |
| **Tampering** | Broad RBAC modifies `App` fetch spec | Gate `App` CRDs behind GitOps approvals |
| **Repudiation** | Missing record of reconciled bundle digest | Export reconciliation logs externally |
| **Information Disclosure** | Shared fetch secret exposes private repos | Scope secrets strictly per namespace |
| **Denial of Service** | Runaway `ytt` template spikes CPU | Cap controller resources & reconcile rates |
| **Elevation of Privilege** | Tenant `App` uses cluster-admin SA | Require least-privilege per-`App` SA |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Overbroad `App` ServiceAccount | Critical | Medium | Cluster-wide takeover | RBAC admission check | Narrow SA verbs to target namespace |
| Unpinned bundle tag | High | Medium | Unexpected prod drift | Digest verification gate | Lock bundle refs via `imgpkg` |
| Reconcile loop failure | Medium | Medium | Stalled package upgrade | App status alert | Inspect `kapp` diff & roll back tag |
| Upgrade regression (`v0.60`->`v0.61`) | Medium | Low | Controller reconcile lag | Staging smoke test | Pin previous `v0.60.10` release |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform teams using Carvel packaging or air-gapped Kubernetes delivery. |
| **Positioning & Messaging** | Markets continuous delivery and package management for Kubernetes (`carvel.dev/kapp-controller`). |
| **Distribution & Acquisition Channels** | Distributed via `carvel-dev/kapp-controller` (`327` stars), `config-release/`, and Carvel docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); neutral governance post-transfer from VMware Tanzu. |
| **Sales Motion & Adoption Loop** | Adopted through Carvel package repositories and air-gapped enterprise stacks. |
| **Ecosystem, Partnerships & Moats** | `vendor/`, `kapp`/`ytt`/`imgpkg` integration, `GOVERNANCE.md`, `SECURITY.md`. |
| **Retention, Expansion & Risks** | `Flux` and `Argo CD` absorb most greenfield GitOps adoption. |

### Sharbh Counter-GTM Playbook

* **Zero local CD-controller bloat:** Keep developer laptops clean of Kubernetes CD controllers.
* **Clean remote `Interop`:** Record pinned `v0.61.2` tags, `imgpkg` digests, and per-`App` SA bounds inside `srx-verify` (`ADR-0008`).
* **Least-privilege tenancy:** Reject cluster-admin ServiceAccounts on tenant packages.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Carvel kapp-controller Effective Today

* Supplies an air-gap-ready **`Apache-2.0`** Kubernetes CD/package controller (`v0.61.2`, `327` stars, `134` forks) with `vendor/`, `NOTICE`, `GOVERNANCE.md`, `SECURITY.md`, and `cli/`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves Kubernetes CD controllers strictly out-of-process (`ADR-0008`).
* **Delivery receipts:** Tracks pinned `v0.61.2` digests, `features.yml`, and SA scopes inside `srx-verify`.
* **Peer alignment:** Sits beside `kapp`, `ytt`, and `imgpkg` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Granting cluster-admin ServiceAccounts to tenant package installations.
* Fetching mutable remote bundle tags without immutable digest locking.
* Coupling local developer ADE binaries to cluster CD controllers.

---

## Primary Sources

* [carvel-dev/kapp-controller Repository (Apache-2.0)](https://github.com/carvel-dev/kapp-controller)
* [Carvel kapp-controller Docs](https://carvel.dev/kapp-controller)
* [kapp-controller `v0.61.2` Release Notes](https://github.com/carvel-dev/kapp-controller/releases/tag/v0.61.2)
* [kapp-controller `LICENSE` (Apache-2.0)](https://github.com/carvel-dev/kapp-controller/blob/develop/LICENSE)
* [kapp-controller `SECURITY.md`](https://github.com/carvel-dev/kapp-controller/blob/develop/SECURITY.md)

---

## Cross-References

* [kapp Dossier](../kapp/README.md)
* [ytt Dossier](../ytt/README.md)
* [imgpkg Dossier](../imgpkg/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
