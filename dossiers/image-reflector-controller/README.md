# Flux Image Reflector Controller

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [fluxcd/image-reflector-controller](https://github.com/fluxcd/image-reflector-controller) | [Flux Docs](https://fluxcd.io)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Flux GitOps controller scanning OCI registries (`api/`, `config/`, `docs/`, `hack/`, `internal/`, `tests/`, `main.go`, `Dockerfile`, `Makefile`, `PROJECT`, `AGENTS.md`, `DCO`, `DEVELOPMENT.md`, `MAINTAINERS`, `.goreleaser.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Flux Image Reflector Controller** (`fluxcd/image-reflector-controller`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fluxcd/image-reflector-controller` | SPDX `Apache-2.0` | release `v1.3.1` | stars `130` | pushed `2026-12-21` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Flux GitOps controller (`main.go`, `internal/`, `api/`); managed via `flux` CLI or manifests. |
| **TUI** | None | Headless Kubernetes registry-scanning controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster GitOps controller; no bundled IDE extension. |
| **Web** | None | Docs hosted at `fluxcd.io` and under `docs/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `130` stars, `90` forks, and `37` open issues on `fluxcd/image-reflector-controller` (`main` branch).
* **Verified releases:** **`v1.3.1`** (`2026-11-20`), `v1.3.0` (`2026-10-24`), `v1.2.5` (`2026-08-31`), `v1.2.4` (`2026-08-07`), and `v1.2.3` (`2026-07-13`), pushed `2026-12-21`.
* **Build & governance files:** Ships `AGENTS.md`, `DCO`, `DEVELOPMENT.md`, `MAINTAINERS`, `PROJECT`, `.goreleaser.yaml`, `Dockerfile`, `Makefile`, `api/`, `config/`, `docs/`, `hack/`, `internal/`, `main.go`, and `tests/`.
* **Security reporting note:** **No root `SECURITY.md` observed** (GitHub exposes org `securityPolicyUrl` under `fluxcd`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **`ImageRepository` & `ImagePolicy` CRDs (`api/`, `internal/`):** Polls OCI container registries for available tags and selects latest matching versions via semver, numerical, or alphabetical filters.
* **Registry authentication (`internal/`, `config/`):** Reads scoped pull secrets and cloud workload-identity credentials to query private registries safely.
* **Upstream partner to `image-automation-controller`:** Emits selected `ImagePolicy` statuses consumed directly by `image-automation-controller` (`v1.3.1`).
* **Test & build harness (`tests/`, `hack/`, `Makefile`, `PROJECT`):** Kubebuilder-layout operator with automated controller tests.
* **Release automation (`.goreleaser.yaml`, `Dockerfile`):** Builds multi-arch static Go binaries and container images.
* **Contributor governance (`DCO`, `MAINTAINERS`, `DEVELOPMENT.md`, `AGENTS.md`):** Follows Flux DCO sign-off and CNCF maintainer standards.
* **Lockstep GA release cadence (`v1.3.1`, `v1.3.0`, `v1.2.5`, `v1.2.4`, `v1.2.3`):** Five releases across four months matching `image-automation-controller`.
* **Moderate open backlog (`37` open issues across `130` stars):** Focused around cloud registry auth providers and tag-caching behavior.
* **Security policy surface:** Inherits `fluxcd` org `securityPolicyUrl`, without a root `SECURITY.md`.
* **Complements `flux`, `flagger`, `argocd-image-updater`, & `image-automation-controller`:** Provides registry scanning without requiring Git write credentials itself.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Flux Image Reflector Controller` strictly as an optional external OCI scanner **`Interop`** controller (`ADR-0008`).

```mermaid
flowchart LR
    Reg["OCI Container Registry"] --> Ref["image-reflector-controller (v1.3.1)"]
    Ref --> Pol["ImagePolicy Status"]
    Pol --> Auto["image-automation-controller (v1.3.1)"]
    Auto --> Flux["flux GitOps Reconcile"]
    Sharbh["Sharbh / srx-verify (GitOps Interop)"] --> Ref
```

---

## Release Notes and Feature Evolution

* **`v1.3.1` (`2026-11-20`, pushed `2026-12-21`, `130` stars, `Apache-2.0`):** Latest patch release after `v1.3.0` (`2026-10-24`), `v1.2.5` (`2026-08-31`), `v1.2.4` (`2026-08-07`), and `v1.2.3` (`2026-07-13`).
* **Synchronized Flux GA line:** Released identically with `fluxcd/image-automation-controller` (`v1.3.1`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `ImageRepository` / `ImagePolicy` CRD specs, `config/`, `docs/`, and controller flags in `main.go`.
* **Security scope:** Issue read-only pull credentials per registry, restrict tag selection with explicit semver ranges instead of unpinned wildcards, tune poll intervals to avoid registry rate limits, pin `v1.3.1` digests, and note **no root `SECURITY.md` observed (org `securityPolicyUrl` active)**.
* **Keybindings:** None; headless Kubernetes controller.

---

## Developer Workflow Analysis

1. **Pair matching tags (`v1.3.1`):** Deploy alongside `image-automation-controller` (`v1.3.1`).
2. **Scope registry pull auth:** Grant read-only repository credentials or workload identity.
3. **Constrain `ImagePolicy` filters:** Use tight semver ranges to block accidental pre-release promotions.
4. **Archive receipts:** Store `v1.3.1` digests and policy rules inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `130` stars, `90` forks, and `37` open issues on `fluxcd/image-reflector-controller` (`Apache-2.0`).
* **Registry scan latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go Flux controller).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `fluxcd/image-reflector-controller`.
* **Security contact layout:** Inherits `fluxcd` org `securityPolicyUrl`; no root `SECURITY.md` observed in this repo.
* **Registry rate-limit risk:** Aggressive polling intervals across large image catalogs can exhaust Docker Hub or cloud registry quotas.
* **Tag mutability:** Selecting tags solely by name without immutable digest verification exposes promotions to tag re-pointing.

---

## Architectural Trade-offs and Limitations

* **Split `image-reflector-controller` vs. monolithic updater:** Separates read-only OCI scanning cleanly from Git write-back (`image-automation-controller`), trading an extra controller pod to manage (`v1.3.1`).
* **Go controller vs. pure Rust:** Official CNCF Flux component, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps GitOps scanners out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, GA `v1.3.1`, zero advisories. | Small standalone visibility (`130` stars). |
| Clean privilege split (read-only OCI scan). | No root `SECURITY.md`; tag-rate-limit tuning. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `flux`, `flagger`, & automation. | Registry rate limits on frequent scans. |
| Active commits pushed `2026-12-21`. | CI push webhooks replace polling models. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Flux Image Reflector Controller` strictly as an optional external OCI scanner **`Interop`** controller with read-only registry credentials (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | image-reflector-controller (`v1.3.1`) | image-automation-controller (`v1.3.1`) | argocd-image-updater | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Controller) | Go (Controller) | Go (Controller) | Pure Rust (`srx-verify`) |
| Primary role | OCI tag scanning | Git tag write-back | Argo image sync | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage pull-credential scope and registry rate budgets.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Scans private OCI registries for new semver image tags without exposing Git push keys (`v1.3.1`).
* **SRE / operator:** Isolates registry pull auth from GitOps commit permissions cleanly.
* **Developer:** Publishes semver container images and relies on `ImagePolicy` filters to trigger staged promotions.
* **Switching costs and lock-in:** Low — standard OCI registry queries and Kubernetes CRDs.

---

## STRIDE Threat Model

| Category | Risk in image-reflector-controller (`v1.3.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Poisoned registry tag mimics release | Verify image signatures/digests downstream |
| **Tampering** | Broad policy picks untrusted pre-release | Enforce strict semver `ImagePolicy` filters |
| **Repudiation** | Missing audit of scanned tags | Log `v1.3.1` & digest receipts in `srx-verify` |
| **Information Disclosure** | Pull secret leaked across namespaces | Scope read-only secrets per namespace |
| **Denial of Service** | Poll storm exhausts registry quota | Set conservative `interval` & caching |
| **Elevation of Privilege** | Over-broad cloud IAM pulls unrelated repos | Bind minimal read-only repository roles |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Registry rate-limit `429` | Medium | Medium | Stale `ImagePolicy` | Controller error log | Increase poll interval & auth |
| Pre-release tag matched | High | Low | Unintended staging deploy | `ImagePolicy` diff | Tighten semver filter regex |
| Pull-secret expiry | Medium | Medium | Frozen tag discovery | Reconcile fail alert | Refresh workload identity / secret |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `fluxcd` org `securityPolicyUrl` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and SREs automating Flux image discovery across OCI registries. |
| **Positioning & Messaging** | Official Flux controller scanning container registries and publishing `ImagePolicy` updates. |
| **Distribution & Acquisition Channels** | Distributed via `fluxcd/image-reflector-controller` (`130` stars) and `flux` CLI installs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF Graduated Flux ecosystem component. |
| **Sales Motion & Adoption Loop** | Adopted alongside `image-automation-controller` inside Flux GitOps platforms. |
| **Ecosystem, Partnerships & Moats** | Lockstep `v1.3.1` cadence, `DCO`, read-only privilege split, zero advisories. |
| **Retention, Expansion & Risks** | Low standalone visibility (`130` stars) and event-driven CI promotion alternatives. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Flux controllers external.
* **Verified scanner `Interop`:** Record `v1.3.1` digests inside `srx-verify` (`ADR-0008`).
* **Immutable digests:** Pair semver discovery with strict digest verification before deployment.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Flux Image Reflector Controller Effective Today

* Offers the official **`Apache-2.0`** Flux OCI scanning controller (`v1.3.1`, `130` stars, `90` forks, `37` issues) with clean read-only privilege separation, lockstep releases, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go OCI scanners strictly out-of-process (`ADR-0008`).
* **Scan receipts:** Tracks `v1.3.1` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `flux`, `flagger`, `argocd-image-updater`, and `image-automation-controller`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing registry scan permissions with Git push credentials inside one process.
* Selecting mutable tags blindly without digest verification.
* Embedding Go GitOps controllers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [fluxcd/image-reflector-controller Repository (Apache-2.0)](https://github.com/fluxcd/image-reflector-controller)
* [image-reflector-controller `v1.3.1` Release Notes](https://github.com/fluxcd/image-reflector-controller/releases/tag/v1.3.1)
* [Flux Documentation](https://fluxcd.io)

---

## Cross-References

* [Flux Dossier](../flux/README.md)
* [Flagger Dossier](../flagger/README.md)
* [Argo CD Image Updater Dossier](../argocd-image-updater/README.md)
* [Flux Image Automation Controller Dossier](../image-automation-controller/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
