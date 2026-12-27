# kpack

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [buildpacks-community/kpack](https://github.com/buildpacks-community/kpack) *(alias `pivotal/kpack`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** Kubernetes-native container build service using Cloud Native Buildpacks (`api/`, `cmd/`, `config/`, `docs/`, `hack/`, `internal/`, `pkg/`, `rfcs/`, `samples/`, `test/`, `go.mod`, `go.sum`, `Makefile`, `PacmanFile`, `Tiltfile`, `ADOPTERS.md`, `CODEOWNERS`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `CONTRIBUTORS.md`, `DEVELOPMENT.md`, `GOVERNANCE.md`, `LICENSE`, `MAINTAINERS.md`, `NOTICE`, `RELEASE.md`, `SECURITY.md`, `SUPPORT.md`, `VERSIONING.md`, `.codecov.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **kpack** (`buildpacks-community/kpack`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `buildpacks-community/kpack` | SPDX `Apache-2.0` | release `v0.18.0` | stars `1,091` | pushed `2026-12-24` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as Kubernetes build controllers (`cmd/`, `pkg/`, `internal/`) configured via `config/` and `samples/`. |
| **TUI** | None | Headless Kubernetes build-service controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster container-build service; no bundled IDE extension. |
| **Web** | None | No web console; docs live under `docs/` and `rfcs/`. |
| **Mobile** | None | Cluster image-build service only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,091` stars, `177` forks, and `98` open issues on `buildpacks-community/kpack` (`main` branch).
* **Verified releases:** `v0.18.0` (`2026-07-15`), `v0.17.2` (`2026-06-18`), `v0.17.1` (`2025-12-09`), `v0.17.0` (`2025-04-17`), and `v0.16.1` (`2025-01-17`), pushed `2026-12-24` (~5-month tag gap since `v0.18.0`).
* **Verified org transfer:** Former `pivotal/kpack` redirects cleanly to `buildpacks-community/kpack`.
* **Governance & security hygiene:** Root tracks `ADOPTERS.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `NOTICE`, `RELEASE.md`, `SECURITY.md`, `SUPPORT.md`, `VERSIONING.md`, and `rfcs/`.

---

## Core Concepts and Technical Mechanisms

* **Buildpack image reconciliation (`api/`, `cmd/`, `internal/`, `pkg/`):** Watches source code and base-image updates to rebuild OCI container images automatically inside Kubernetes.
* **RFC design workflow (`rfcs/`, `docs/`, `samples/`):** Documents API and builder design changes openly with runnable cluster samples.
* **Community governance (`ADOPTERS.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `SUPPORT.md`, `VERSIONING.md`):** Establishes neutral stewardship after transfer from `pivotal/kpack`.
* **Local dev loop (`Tiltfile`, `Makefile`, `DEVELOPMENT.md`, `hack/`):** Simplifies testing Kubernetes controllers on local dev clusters.
* **Integration tests & coverage (`test/`, `.codecov.yml`):** Verifies controller reconciliation and build pod scheduling behavior.
* **Pre-1.0 ~5-month tag gap (`v0.18.0` on `2026-07-15`):** Active pushes continued through `2026-12-24` without a newer tagged release after `v0.18.0`.
* **Moderate open backlog (`98` open issues across `1,091` stars):** Manageable queue for a multi-component image-build controller.
* **Clean attribution & security (`LICENSE`, `NOTICE`, `SECURITY.md`, `CODEOWNERS`):** Documents **`Apache-2.0`** licensing and disclosure paths clearly.
* **Rebase-centric supply chain:** Companion to `pack` CLI, enabling automated base-OS patching across container fleets.
* **Registry & Git credentials boundary:** Build pods hold write credentials to OCI registries and read credentials to private source repos.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of Kubernetes image-build controllers and classifies **`Apache-2.0`** `kpack` strictly as a remote container-build **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Src["Git Repo / Base Image Updates"] --> Kpack["kpack Controller (v0.18.0)"]
    Kpack --> Build["Buildpack Builder Pods"]
    Build --> Reg["OCI Registry (Harbor)"]
    RFC["rfcs/ & config/"] --> Kpack
    Sharbh["Sharbh / srx-verify (Build Interop)"] --> Kpack
```

---

## Release Notes and Feature Evolution

* **`v0.18.0` (`2026-07-15`, pushed `2026-12-24`, `1,091` stars, `Apache-2.0`):** Latest minor after `v0.17.2` (`2026-06-18`), `v0.17.1` (`2025-12-09`), `v0.17.0` (`2025-04-17`), and `v0.16.1` (`2025-01-17`).
* **Measured semiannual pace:** Roughly one to two minors per year with active commits continuing past `v0.18.0`.
* **~5-month tag gap:** Commits landed through `2026-12-24` without a newer release tag since July `2026`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/`, `samples/`, `Tiltfile`, `VERSIONING.md`, `RELEASE.md`, and `go.mod`.
* **Security scope:** Scope OCI registry push tokens strictly to target repositories per namespace, isolate build pods with minimal permissions, pin `v0.18.0` controller and builder digests, verify security patch freshness across the ~5-month tag gap, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless Kubernetes build controller.

---

## Developer Workflow Analysis

1. **Install `v0.18.0` via `config/`:** Deploy kpack controllers and pinned Buildpack store/stack images.
2. **Scope registry/Git secrets:** Bind least-privilege credentials strictly to individual build namespaces.
3. **Trigger automated rebuilds:** Watch image and source revisions to keep base layers patched continuously.
4. **Archive receipts:** Store pinned `v0.18.0` digests, builder versions, and freshness notes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,091` stars, `177` forks, and `98` open issues on `buildpacks-community/kpack` (`Apache-2.0`).
* **Image rebuild latency & build-pod RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Registry write-key blast radius:** Compromising a build pod or namespace secret lets attackers push tampered images to production registries.
* **~5-month release gap (`v0.18.0` on `2026-07-15`):** Active pushes occurred without a newer patch tag, so teams should scan controller container digests regularly.
* **Builder supply-chain dependence:** Output image security depends directly on upstream Buildpack stack and builder maintenance.

---

## Architectural Trade-offs and Limitations

* **Automated Buildpacks (`kpack`) vs. `Tekton` pipelines:** Less flexible than arbitrary DAG CI pipelines (`Tekton`), far cleaner for automated base-image rebasing and rebuilds.
* **In-cluster controller vs. local `pack` CLI:** Scales fleet-wide rebuilds automatically at the cost of running dedicated Kubernetes build controllers.
* **External `Interop` vs. embedded runtime:** Sharbh keeps container build controllers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** K8s build service (`1,091` stars). | ~5-month tag gap since `v0.18.0` (`2026-07-15`). |
| `SECURITY.md`, `NOTICE`, `GOVERNANCE.md`, `rfcs/`. | Build pods hold sensitive registry push creds. |

| Opportunities | Threats |
| :--- | :--- |
| Automates OS CVE patching across OCI fleets. | General CI/CD (`Tekton`, GitHub Actions) overlaps. |
| Neutral `buildpacks-community` stewardship. | Smaller star base limits ecosystem momentum. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `kpack` as a remote container-build **`Interop`** target beside `pack`, `Tekton`, and `Harbor` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | kpack (`v0.18.0`) | pack | Tekton | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (controller) | Go (CLI) | Go (pipelines) | Pure Rust (`srx-verify`) |
| Primary focus | Auto Buildpack rebuilds | Local Buildpack builds | General CI/CD DAGs | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund build-cluster compute, OCI registry storage, and builder stack patching.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants automated, reproducible Buildpack container rebuilds across fleets without bespoke Dockerfiles (`v0.18.0`).
* **SRE / operator:** Wants transparent `NOTICE`, `SECURITY.md`, and automated base-image security rebasing.
* **Developer:** Wants source pushes compiled into signed OCI images automatically without local Docker builds.
* **Switching costs and lock-in:** Low for output (standard OCI images), moderate for image/builder CRD automation.

---

## STRIDE Threat Model

| Category | Risk in kpack (`v0.18.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue builder image injects backdoor | Pin builder and stack SHA256 digests |
| **Tampering** | Broad RBAC alters Image CRD source | Gate build manifests behind GitOps review |
| **Repudiation** | Missing record of image build provenance | Sign built OCI images and record digests |
| **Information Disclosure** | Shared secret leaks private repo creds | Scope Git/registry secrets per namespace |
| **Denial of Service** | Concurrent rebuilds starve cluster CPU | Cap parallel build pods and resource limits |
| **Elevation of Privilege** | Compromised build pod pushes prod tags | Restrict push tokens to staging repos first |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Compromised push token | Critical | Low | Tampered OCI images | Registry audit alert | Rotate tokens and verify signed tags |
| Stale builder stack | High | Medium | Unpatched OS CVEs in apps | Image SCA scan | Update cluster builder digests |
| Unpatched controller during gap | Medium | Medium | Controller CVE exposure | Trivy scan alert | Rebuild or patch `v0.18.0` image |
| Rebuild storm on stack bump | Medium | Medium | Cluster CPU saturation | Build queue alert | Throttle concurrent image builds |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineering and developer-experience teams running Buildpacks on Kubernetes. |
| **Positioning & Messaging** | Markets a Kubernetes-native container build service (`buildpacks-community/kpack`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`1,091` stars), `config/`, and Cloud Native Buildpacks ecosystem. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-stewarded after `pivotal/kpack` transfer. |
| **Sales Motion & Adoption Loop** | Adopted inside PaaS-style Kubernetes platforms standardizing on Buildpacks. |
| **Ecosystem, Partnerships & Moats** | `1,091` stars, `ADOPTERS.md`, `GOVERNANCE.md`, `rfcs/`, `SECURITY.md`. |
| **Retention, Expansion & Risks** | Competes with hosted CI builders and `Tekton` pipelines. |

### Sharbh Counter-GTM Playbook

* **Zero local build-service bloat:** Keep developer laptops clean of Kubernetes image-build controllers.
* **Clean remote `Interop`:** Record pinned `v0.18.0` digests, registry scopes, and release-gap notes in `srx-verify` (`ADR-0008`).
* **Provenance-first builds:** Require signed output images and scoped namespace push credentials.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes kpack Effective Today

* Delivers a focused **`Apache-2.0`** Kubernetes Buildpack service (`v0.18.0`, `1,091` stars, `177` forks, `98` issues) with `ADOPTERS.md`, `GOVERNANCE.md`, `NOTICE`, `SECURITY.md`, `rfcs/`, and active `2026-12-24` commits.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves cluster image-build controllers strictly out-of-process (`ADR-0008`).
* **Freshness receipts:** Tracks pinned `v0.18.0` digests, the ~5-month tag gap, and registry RBAC rules inside `srx-verify`.
* **Peer alignment:** Sits beside `pack`, `Tekton`, and `Harbor` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Sharing broad registry write credentials across unrelated build namespaces.
* Skipping SCA scans across multi-month release gaps.
* Embedding Kubernetes build controllers inside local developer ADE binaries.

---

## Primary Sources

* [buildpacks-community/kpack Repository (Apache-2.0)](https://github.com/buildpacks-community/kpack)
* [kpack `v0.18.0` Release Notes](https://github.com/buildpacks-community/kpack/releases/tag/v0.18.0)
* [kpack `LICENSE` (Apache-2.0)](https://github.com/buildpacks-community/kpack/blob/main/LICENSE)
* [kpack `SECURITY.md`](https://github.com/buildpacks-community/kpack/blob/main/SECURITY.md)

---

## Cross-References

* [pack Dossier](../pack/README.md)
* [Tekton Dossier](../tekton/README.md)
* [Harbor Dossier](../harbor/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
