# Kargo

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [akuity/kargo](https://github.com/akuity/kargo) *(`kargo.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** multi-stage GitOps promotion engine with CLI and web UI (`api/`, `charts/`, `cmd/`, `db/`, `docs/`, `hack/`, `pkg/`, `ui/`, `SECURITY.md`, `CODEOWNERS`, `AGENTS.md`, `CLAUDE.md`, `.coderabbit.yaml`, `Tiltfile`, `sqlc.yaml`, `swagger.json`, `kargo-base.apko.yaml`, `netlify.toml`, `codecov.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kargo** (`akuity/kargo`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `akuity/kargo` | SPDX `Apache-2.0` | release `v1.12.10` | stars `3,872` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `kargo` Go CLI (`cmd/`) for creating projects, approving freight, and triggering promotions. |
| **TUI** | None | No interactive terminal UI bundled. |
| **Desktop GUI** | None | No bundled desktop app. |
| **IDE** | None | Promotion engine and CLI; no bundled IDE extension. |
| **Web** | Full | Ships web dashboard (`ui/`, `swagger.json`) backed by the Kargo API server. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,872` stars, `499` forks, and `183` open issues on `akuity/kargo` (`main` branch).
* **Verified releases:** Simultaneous patch releases `v1.12.10`, `v1.11.15`, `v1.10.21`, and `v1.9.21` (`2026-12-18`), plus prerelease `v2.0.0-alpha.1` (`2026-12-16`), pushed `2026-12-28`.
* **Build & governance hygiene:** Tracks `SECURITY.md`, `CODEOWNERS`, `AGENTS.md`, `CLAUDE.md`, `.coderabbit.yaml`, `Tiltfile`, `sqlc.yaml`, `swagger.json`, `kargo-base.apko.yaml`, `netlify.toml`, and `codecov.yml`.
* **Security advisory volume:** `24` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200), including `7` critical and `3` recent high advisories published `2026-12-18`.

---

## Core Concepts and Technical Mechanisms

* **Multi-stage GitOps promotion (`api/`, `pkg/`):** Models `Warehouse`, `Freight`, and `Stage` custom resources to promote artifacts across environments beside `argocd`.
* **Helm & API server distribution (`charts/`, `cmd/`, `swagger.json`):** Packages controllers, webhooks, REST endpoints, and OpenAPI specs inside one monorepo.
* **Web dashboard (`ui/`, `netlify.toml`):** Provides stage visualization, freight approval, and promotion triggers over authenticated APIs.
* **Database-backed state (`db/`, `sqlc.yaml`):** Uses typed SQL generation via `sqlc.yaml` for API persistence components.
* **Promotion step pipeline (`git-clone`, `helm-template`, `kustomize-build`, `http-download`):** Executes multi-step artifact rendering and repository mutations that require strict sandboxing and input sanitization.
* **Four simultaneous LTS/patch lines (`v1.12.10`, `v1.11.15`, `v1.10.21`, `v1.9.21`):** Ships coordinated security backports across active minor branches alongside `v2.0.0-alpha.1`.
* **Hardened base image recipe (`kargo-base.apko.yaml`):** Defines minimal apko base images for container packaging.
* **Developer & agent tooling (`AGENTS.md`, `CLAUDE.md`, `.coderabbit.yaml`, `Tiltfile`):** Documents contributor loops and automated review settings.
* **High-density 2026 security posture (`24` advisories):** Published `7` critical findings across `kustomize-build`, `helm-template`, Git config, and generic API authz during `2026`.
* **Recent December 2026 high advisories (`GHSA-949p-fpw3-9722`, `GHSA-cj2f-3gwr-64w9`, `GHSA-f476-mx59-cjh8`):** Addresses project namespace hijacking, `repoCredentials()` missing authz, and `git-clone` credential exposure.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Kargo` strictly as an optional external GitOps-promotion **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    WH["Warehouse & Freight CRDs"] --> Kargo["Kargo Engine & UI (v1.12.10)"]
    Kargo --> Steps["Promotion Steps (git-clone, helm, kustomize)"]
    Steps --> Git["Git & OCI Targets"]
    Git --> Argo["argocd / argo-rollouts / flux"]
    Sharbh["Sharbh / srx-verify (Promo Interop)"] --> Kargo
```

---

## Release Notes and Feature Evolution

* **`v1.12.10` (`2026-12-18`, pushed `2026-12-28`, `3,872` stars, `Apache-2.0`):** Latest patch released simultaneously with `v1.11.15`, `v1.10.21`, and `v1.9.21` (`2026-12-18`) to deliver security fixes across four minor branches.
* **`v2.0.0-alpha.1` (`2026-12-16` prerelease):** Signals active next-major architectural development.
* **Rapid advisory-driven cadence:** Multiple critical and high security releases landed across `2026`, ending with three high advisories on `2026-12-18`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `api/`, `db/`, `sqlc.yaml`, `swagger.json`, `kargo-base.apko.yaml`, and `Tiltfile`.
* **Security scope:** Always run patched releases (`v1.12.10`, `v1.11.15`, `v1.10.21`, `v1.9.21`, or newer), disable untrusted `http-download` egress to metadata endpoints, restrict project creation and `repoCredentials()` access via strict RBAC, audit `helm-template` and `kustomize-build` promotion steps, and follow `SECURITY.md` for disclosures.
* **Keybindings:** Browser navigation shortcuts inside `ui/`; CLI flags documented in `docs/`.

---

## Developer Workflow Analysis

1. **Pin patched branch (`v1.12.10`):** Verify release versions match or exceed the `2026-12-18` security patch set.
2. **Isolate promotion workers:** Restrict network egress away from cloud link-local and non-link-local metadata endpoints.
3. **Gate freight approvals:** Require explicit RBAC and human review for stage promotions into production GitOps repos.
4. **Archive receipts:** Store promoted freight IDs, commit SHAs, and Kargo patch versions inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,872` stars, `499` forks, and `183` open issues on `akuity/kargo` (`Apache-2.0`).
* **Promotion latency & throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (remote Kubernetes controller, API server, and UI).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`24` total, verified `2026-12-28` HTTP 200):** Active disclosure velocity across `2026` signals both responsive patching and a large promotion-step and API attack surface.
* **Seven `critical` advisories:**
  * [GHSA-rg8q-xfch-p8jf](https://github.com/akuity/kargo/security/advisories/GHSA-rg8q-xfch-p8jf) (`2026-12-04`): Untrusted search path in promotion `kustomize-build` Helm chart inflation.
  * [GHSA-h7gj-wwq2-5px3](https://github.com/akuity/kargo/security/advisories/GHSA-h7gj-wwq2-5px3) (`2026-12-04`): Link following in promotion `helm-template` step.
  * [GHSA-fgw4-w7gp-pg85](https://github.com/akuity/kargo/security/advisories/GHSA-fgw4-w7gp-pg85) (`2026-12-04`): External control of Git configuration in promotion Git steps.
  * [GHSA-vv3f-3w27-vf83](https://github.com/akuity/kargo/security/advisories/GHSA-vv3f-3w27-vf83) (`2026-12-04`): Argument injection in promotion `kustomize-build` Helm chart inflation.
  * [GHSA-927c-fm24-cq67](https://github.com/akuity/kargo/security/advisories/GHSA-927c-fm24-cq67) (`2026-10-09`): Argument injection in promotion `kustomize-build` step.
  * [GHSA-mmqq-9f45-g6rh](https://github.com/akuity/kargo/security/advisories/GHSA-mmqq-9f45-g6rh) (`2026-09-05`): Incorrect authorization in generic resource API endpoints allowing writes to cluster-scoped resources.
  * **`CVE-2026-27112`** ([GHSA-7g9x-cp9g-92mr](https://github.com/akuity/kargo/security/advisories/GHSA-7g9x-cp9g-92mr), `2026-02-17`): Authorization bypass in batch resource creation API endpoints.
* **Three `high` advisories published `2026-12-18`:**
  * [GHSA-949p-fpw3-9722](https://github.com/akuity/kargo/security/advisories/GHSA-949p-fpw3-9722): Incorrect authorization in project creation permits hijacking of retained project namespaces.
  * [GHSA-cj2f-3gwr-64w9](https://github.com/akuity/kargo/security/advisories/GHSA-cj2f-3gwr-64w9): Missing authorization in `repoCredentials()` expression function.
  * [GHSA-f476-mx59-cjh8](https://github.com/akuity/kargo/security/advisories/GHSA-f476-mx59-cjh8): Insufficiently protected credentials in promotion `git-clone` step.
* **Additional notable `2026` advisories:**
  * [GHSA-pwcx-83q2-6p34](https://github.com/akuity/kargo/security/advisories/GHSA-pwcx-83q2-6p34) (`medium`, `2026-12-04`): SSRF in promotion `http`/`http-download` steps enabling access to cloud metadata endpoints outside link-local ranges.
  * [GHSA-c7rh-5f8r-rcxv](https://github.com/akuity/kargo/security/advisories/GHSA-c7rh-5f8r-rcxv) (`high`, `2026-12-04`): Path traversal in promotion `helm-template` and `kustomize-build` steps.
* **Operational pain point:** High patch velocity demands rapid upgrades across controller, CLI, and UI installations.

---

## Architectural Trade-offs and Limitations

* **Expressive promotion steps vs. attack surface:** Built-in `helm-template`, `kustomize-build`, `git-clone`, and `http-download` steps deliver power but generated repeated critical/high CVEs (`24` advisories in `2026`).
* **Go controller + Web UI vs. pure Rust:** Practical for GitOps teams, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps remote promotion orchestrators strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`** multi-stage GitOps (`3,872` stars). | `24` published advisories (`7` critical in `2026`). |
| Four patched release branches (`v1.9`–`v1.12`). | Large backlog (`183` open issues) and UI/API surface. |

| Opportunities | Threats |
| :--- | :--- |
| Fills promotion gap beside `argocd` & `flux`. | Frequent critical CVEs erode enterprise trust. |
| `v2.0.0-alpha.1` can tighten step sandboxing. | Native CI/GitOps pipelines avoid extra controllers. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kargo` strictly as an optional external GitOps-promotion **`Interop`** target gated on up-to-date security patch levels (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Kargo (`v1.12.10`) | Argo CD (`argocd`) | Argo Rollouts | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go + Web UI | Go + Web UI | Go controller | Pure Rust (`srx-verify`) |
| Primary role | Multi-stage promotion | Continuous delivery | Progressive rollout | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund frequent security patching, egress isolation, RBAC audits, and controller HA.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants declarative multi-stage artifact promotion across staging and production clusters (`v1.12.10`).
* **SRE / operator:** Wants auditable freight approvals with patched promotion workers and zero SSRF metadata exposure.
* **Developer:** Wants clear visibility into which release digest runs in each environment through `ui/` and `kargo` CLI.
* **Switching costs and lock-in:** Moderate — promotion step templates require rewrite if moving back to plain CI scripts, though target Git repos stay standard.

---

## STRIDE Threat Model

| Category | Risk in Kargo (`v1.12.10`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Namespace hijack (`GHSA-949p-fpw3-9722`) | Enforce patched `v1.12.10` & project RBAC |
| **Tampering** | Argument/Git config injection (`GHSA-fgw4-w7gp-pg85`) | Isolate step workers & patch immediately |
| **Repudiation** | Missing audit of promoted freight | Log freight digests & tags in `srx-verify` |
| **Information Disclosure** | `repoCredentials()` / `git-clone` leak (`GHSA-cj2f-3gwr-64w9`) | Scope repo tokens & block SSRF metadata |
| **Denial of Service** | Unbounded promotion loops stall queue | Apply project rate limits & step timeouts |
| **Elevation of Privilege** | Generic API authz bypass (`GHSA-mmqq-9f45-g6rh`) | Restrict API access & pin patched branches |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched critical step CVE | Critical | High | Cluster/repo compromise | Advisory scanner alert | Upgrade across `v1.9`–`v1.12` |
| SSRF metadata leak (`GHSA-pwcx-83q2-6p34`) | High | Medium | Cloud IAM credential theft | Egress network alert | Block metadata & rotate IAM |
| Credential exposure in `git-clone` | High | Medium | Private Git repo breach | Secret/audit alert | Rotate tokens & upgrade |
| Bad promotion pushes broken config | Medium | Medium | Degraded stage rollout | `argo-rollouts` / health alert | Roll back freight pin |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineering and GitOps teams coordinating multi-environment releases on `argocd`. |
| **Positioning & Messaging** | Markets multi-stage continuous promotion for Kubernetes and GitOps (`kargo.io`). |
| **Distribution & Acquisition Channels** | Distributed via `akuity/kargo` (`3,872` stars), Helm `charts/`, CLI, and `kargo.io`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); commercially backed by Akuity ecosystem. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from existing `argocd` and `argo-rollouts` deployments. |
| **Ecosystem, Partnerships & Moats** | `kargo-base.apko.yaml`, `sqlc.yaml`, UI, four simultaneous patch lines. |
| **Retention, Expansion & Risks** | Heavy `2026` advisory volume (`24` total) challenges security-sensitive adopters. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave promotion controllers external.
* **Advisory-gated `Interop`:** Block unpatched `akuity/kargo` tags below `2026-12-18` patches in `srx-verify` (`ADR-0008`).
* **Egress-denied workers:** Run rendering steps only inside isolated network namespaces without cloud metadata access.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kargo Effective Today

* Provides an **`Apache-2.0`** multi-stage GitOps promotion engine (`v1.12.10`, `3,872` stars, `499` forks, `183` issues) with `SECURITY.md`, simultaneous four-branch security backports, and deep `argocd` alignment.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps promotion engines and web APIs strictly out-of-process (`ADR-0008`).
* **Patch-level receipts:** Tracks Kargo branch versions and promoted freight digests inside `srx-verify`.
* **Peer alignment:** Sits beside `argocd`, `argo-rollouts`, `flagger`, and `flux` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Executing shell/template promotion steps (`helm-template`, `kustomize-build`, `git-clone`) without strict OS/network sandboxing (`24` advisories in `2026`).
* Allowing outbound promotion `http-download` steps to reach cloud metadata endpoints (`GHSA-pwcx-83q2-6p34`).
* Embedding Go API servers or web promotion dashboards inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [akuity/kargo Repository (Apache-2.0)](https://github.com/akuity/kargo)
* [Kargo Website](https://kargo.io/)
* [Kargo `v1.12.10` Release Notes](https://github.com/akuity/kargo/releases/tag/v1.12.10)
* [Kargo `SECURITY.md`](https://github.com/akuity/kargo/blob/main/SECURITY.md)
* [Kargo `GHSA-949p-fpw3-9722` (High, Namespace Hijack)](https://github.com/akuity/kargo/security/advisories/GHSA-949p-fpw3-9722)
* [Kargo `GHSA-cj2f-3gwr-64w9` (High, `repoCredentials()`)](https://github.com/akuity/kargo/security/advisories/GHSA-cj2f-3gwr-64w9)
* [Kargo `GHSA-f476-mx59-cjh8` (High, `git-clone` Credentials)](https://github.com/akuity/kargo/security/advisories/GHSA-f476-mx59-cjh8)
* [Kargo `GHSA-rg8q-xfch-p8jf` (Critical, `kustomize-build`)](https://github.com/akuity/kargo/security/advisories/GHSA-rg8q-xfch-p8jf)
* [Kargo `GHSA-fgw4-w7gp-pg85` (Critical, Git Config)](https://github.com/akuity/kargo/security/advisories/GHSA-fgw4-w7gp-pg85)
* [Kargo `GHSA-pwcx-83q2-6p34` (Medium, SSRF Metadata)](https://github.com/akuity/kargo/security/advisories/GHSA-pwcx-83q2-6p34)

---

## Cross-References

* [Argo CD Dossier](../argocd/README.md)
* [Argo Rollouts Dossier](../argo-rollouts/README.md)
* [Flagger Dossier](../flagger/README.md)
* [Flux Dossier](../flux/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
