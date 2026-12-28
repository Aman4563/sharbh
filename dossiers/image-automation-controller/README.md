# Flux Image Automation Controller

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [fluxcd/image-automation-controller](https://github.com/fluxcd/image-automation-controller) | [Flux Docs](https://fluxcd.io)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Flux GitOps controller committing container image tag updates (`api/`, `config/`, `docs/`, `hack/`, `internal/`, `tests/`, `main.go`, `Dockerfile`, `Makefile`, `PROJECT`, `AGENTS.md`, `DCO`, `DEVELOPMENT.md`, `MAINTAINERS`, `.goreleaser.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Flux Image Automation Controller** (`fluxcd/image-automation-controller`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fluxcd/image-automation-controller` | SPDX `Apache-2.0` | release `v1.3.1` | stars `204` | pushed `2026-12-21` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Flux GitOps controller (`main.go`, `internal/`, `api/`); managed via `flux` CLI or manifests. |
| **TUI** | None | Headless Kubernetes GitOps controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster GitOps controller; no bundled IDE extension. |
| **Web** | None | Docs hosted at `fluxcd.io` and under `docs/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `204` stars, `109` forks, and `66` open issues on `fluxcd/image-automation-controller` (`main` branch).
* **Verified releases:** **`v1.3.1`** (`2026-11-20`), `v1.3.0` (`2026-10-24`), `v1.2.5` (`2026-08-31`), `v1.2.4` (`2026-08-07`), and `v1.2.3` (`2026-07-13`), pushed `2026-12-21`.
* **Build & governance files:** Ships `AGENTS.md`, `DCO`, `DEVELOPMENT.md`, `MAINTAINERS`, `PROJECT`, `.goreleaser.yaml`, `Dockerfile`, `Makefile`, `api/`, `config/`, `docs/`, `hack/`, `internal/`, `main.go`, and `tests/`.
* **Security reporting note:** **No root `SECURITY.md` observed** (GitHub exposes org `securityPolicyUrl` under `fluxcd`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **`ImageUpdateAutomation` CRD (`api/`, `internal/`):** Watches `ImagePolicy` outputs from `image-reflector-controller`, updates marked YAML manifests in Git, and commits/pushes changes automatically.
* **Git write-back loop (`internal/`, `config/`):** Clones target repositories, updates setter comments, signs optional commits, and pushes to configured branches.
* **Paired Flux architecture:** Executes downstream of `image-reflector-controller` (`v1.3.1`) inside standard `flux` GitOps installations.
* **Test & build harness (`tests/`, `hack/`, `Makefile`, `PROJECT`):** Kubebuilder-layout operator with Go integration tests.
* **Release automation (`.goreleaser.yaml`, `Dockerfile`):** Publishes multi-arch static Go binaries and container images.
* **Contributor governance (`DCO`, `MAINTAINERS`, `DEVELOPMENT.md`, `AGENTS.md`):** Enforces Developer Certificate of Origin sign-offs and Flux community standards.
* **Tight GA release cadence (`v1.3.1`, `v1.3.0`, `v1.2.5`, `v1.2.4`, `v1.2.3`):** Five GA-line releases shipped across four months in lockstep with `image-reflector-controller`.
* **Security policy surface:** Inherits `fluxcd` org `securityPolicyUrl`, without a root `SECURITY.md`.
* **Git write-credential risk:** Unlike read-only GitOps controllers, write-back automation requires SSH/token push credentials to target Git branches.
* **Complements `flux`, `flagger`, `argocd-image-updater`, `kargo`, & `image-reflector-controller`:** Completes automated container promotion inside Flux ecosystems.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Flux Image Automation Controller` strictly as an optional GitOps write-back **`Interop`** controller (`ADR-0008`).

```mermaid
flowchart LR
    Ref["image-reflector-controller (v1.3.1)"] --> Pol["ImagePolicy CR"]
    Pol --> Auto["image-automation-controller (v1.3.1)"]
    Auto --> Git["Target GitOps Branch"]
    Git --> Flux["flux Reconcile"]
    Sharbh["Sharbh / srx-verify (GitOps Interop)"] --> Auto
```

---

## Release Notes and Feature Evolution

* **`v1.3.1` (`2026-11-20`, pushed `2026-12-21`, `204` stars, `Apache-2.0`):** Latest patch release after `v1.3.0` (`2026-10-24`), `v1.2.5` (`2026-08-31`), `v1.2.4` (`2026-08-07`), and `v1.2.3` (`2026-07-13`).
* **Synchronized Flux GA cadence:** Ships in exact lockstep with `fluxcd/image-reflector-controller` (`v1.3.1`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `ImageUpdateAutomation` CRD specs, `config/`, `docs/`, and controller flags in `main.go`.
* **Security scope:** Restrict Git push keys to dedicated automation branches or PR workflows instead of unprotected `main`, enable commit signing, pin `v1.3.1` digests, and note **no root `SECURITY.md` observed (org `securityPolicyUrl` active)**.
* **Keybindings:** None; headless Kubernetes controller.

---

## Developer Workflow Analysis

1. **Pair matching tags (`v1.3.1`):** Deploy alongside `image-reflector-controller` (`v1.3.1`).
2. **Scope Git write-back:** Target dedicated staging/automation branches with signed commits.
3. **Restrict marker comments:** Audit YAML setter annotations across reviewed directories.
4. **Archive receipts:** Record `v1.3.1` digests and commit-signing configs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `204` stars, `109` forks, and `66` open issues on `fluxcd/image-automation-controller` (`Apache-2.0`).
* **Update commit latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go Flux controller).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `fluxcd/image-automation-controller`.
* **Security contact layout:** Uses `fluxcd` org `securityPolicyUrl`; no root `SECURITY.md` observed in this repo.
* **Git write-key concentration:** Holds push access to GitOps repositories; misconfigured markers or compromised policies can push unwanted image tags.
* **Branch-protection friction:** Direct pushes to protected `main` conflict with strict human-review policies.

---

## Architectural Trade-offs and Limitations

* **Git write-back `image-automation-controller` vs. `kargo` / PR bots:** Keeps Git strictly authoritative for image tags inside Flux, adding standing Git write credentials and merge-conflict edge cases (`v1.3.1`).
* **Go controller vs. pure Rust:** Official CNCF Flux component, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps GitOps controllers out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, GA `v1.3.1`, zero advisories. | Holds Git push credentials in-cluster. |
| Lockstep with `image-reflector-controller`. | No root `SECURITY.md`; `66` open issues. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs cleanly with `flux` & `flagger`. | `kargo` & PR-based CI promotions compete. |
| Active commits pushed `2026-12-21`. | Unreviewed direct-branch tag pushes. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Flux Image Automation Controller` strictly as an optional external GitOps **`Interop`** controller pushing to scoped signed branches (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | image-automation-controller (`v1.3.1`) | argocd-image-updater | kargo | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Controller) | Go (Controller) | Go + Web UI | Pure Rust (`srx-verify`) |
| Primary role | Git tag write-back | Argo image sync | Stage promotion | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage Git write-key rotation and branch-protection policy.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Automates container image tag updates cleanly inside Flux GitOps repositories (`v1.3.1`).
* **SRE / operator:** Enforces signed commits and scoped branch policies on automated image promotions.
* **Developer:** Ships new image tags and observes automated GitOps rollouts without manual YAML edits.
* **Switching costs and lock-in:** Low — writes standard Git commits over plain Kubernetes YAML.

---

## STRIDE Threat Model

| Category | Risk in image-automation-controller (`v1.3.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unsigned bot commit mimics automation | Enable commit signing & verify bot identity |
| **Tampering** | Broad setter alters unintended manifests | Restrict `update.path` to scoped app dirs |
| **Repudiation** | Missing audit of automated tag bumps | Preserve signed Git history & `srx-verify` |
| **Information Disclosure** | Git write token leaked from cluster | Mount scoped deploy keys per repository |
| **Denial of Service** | Push conflicts stall automation loop | Isolate automation branch & alert on lag |
| **Elevation of Privilege** | Direct push bypasses `main` protection | Push to automation branch for PR/policy check |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Bad image tag promoted | High | Medium | Broken app rollout | Readiness / `flagger` | Revert Git commit & tighten policy |
| Git push key expiry | Medium | Medium | Frozen image updates | Controller error log | Rotate deploy key secret |
| Branch merge conflict | Low | Medium | Delayed tag commit | Reconcile fail alert | Resolve branch & re-sync |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `fluxcd` org `securityPolicyUrl` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and SREs running CNCF Flux GitOps with automated image updates. |
| **Positioning & Messaging** | Official Flux controller committing updated container image tags straight to Git. |
| **Distribution & Acquisition Channels** | Distributed via `fluxcd/image-automation-controller` (`204` stars) and `flux` CLI manifests. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF Graduated Flux ecosystem component. |
| **Sales Motion & Adoption Loop** | Bundled as an optional Flux toolkit component alongside `image-reflector-controller`. |
| **Ecosystem, Partnerships & Moats** | `v1.3.1` lockstep cadence, `DCO`, zero advisories. |
| **Retention, Expansion & Risks** | Standing Git write credentials and rising competition from PR-driven `kargo` flows. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Flux controllers external.
* **Signed-branch `Interop`:** Track `v1.3.1` digests inside `srx-verify` (`ADR-0008`).
* **Least-privilege Git:** Scope deploy keys to dedicated repositories and non-admin branches.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Flux Image Automation Controller Effective Today

* Delivers the official **`Apache-2.0`** Flux image write-back controller (`v1.3.1`, `204` stars, `109` forks, `66` issues) with `DCO`, lockstep releases alongside `image-reflector-controller`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go GitOps controllers strictly out-of-process (`ADR-0008`).
* **Audit receipts:** Tracks `v1.3.1` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `flux`, `flagger`, `argocd-image-updater`, `kargo`, and `image-reflector-controller`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Granting unprotected `main` branch push access to automated cluster controllers.
* Operating write-back bots without commit signing or scoped `update.path` limits.
* Embedding Go GitOps controllers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [fluxcd/image-automation-controller Repository (Apache-2.0)](https://github.com/fluxcd/image-automation-controller)
* [image-automation-controller `v1.3.1` Release Notes](https://github.com/fluxcd/image-automation-controller/releases/tag/v1.3.1)
* [Flux Documentation](https://fluxcd.io)

---

## Cross-References

* [Flux Dossier](../flux/README.md)
* [Flagger Dossier](../flagger/README.md)
* [Argo CD Image Updater Dossier](../argocd-image-updater/README.md)
* [Kargo Dossier](../kargo/README.md)
* [Flux Image Reflector Controller Dossier](../image-reflector-controller/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
