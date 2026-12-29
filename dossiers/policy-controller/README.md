# Sigstore Policy Controller

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [sigstore/policy-controller](https://github.com/sigstore/policy-controller)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` file verified directly; GitHub reported `NOASSERTION`)
* **Language / Stack:** **Go** (`go 1.27.3`, `github.com/sigstore/cosign/v3 v3.1.3`, `github.com/sigstore/rekor v1.5.3`, `github.com/sigstore/sigstore-go v1.2.2`, `k8s.io/api v0.36.5`, `k8s.io/client-go v0.36.5`, `knative.dev/pkg`) Kubernetes admission controller enforcing Sigstore signature and attestation policies (`cmd/`, `pkg/`, `internal/`, `config/`, `docs/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Sigstore Policy Controller** (`sigstore/policy-controller`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sigstore/policy-controller` | SPDX `Apache-2.0` | release `v0.15.1` | stars `186` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Admission webhook daemon (`cmd/`), `ClusterImagePolicy` CRDs, and YAML manifests (`config/`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Docs under `docs/`; no native web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `186` stars, `87` forks, `43` open issues, and `18` open PRs on `sigstore/policy-controller` (`main` branch, HEAD `36603894f3` committed `2026-11-24`, pushed `2026-12-28`).
* **Verified releases:** Latest **`v0.15.1`** (`2026-03-26`), after `v0.15.0` (`2026-03-26`), `v0.14.0` (`2026-01-12`), and `v0.13.1` (`2025-09-17`).
* **Live Security Advisories (`1` historical):** **`GHSA-739f-hw6h-7wq8`** / **`CVE-2022-35930`** `[medium]` (`2022-08-04`, `<= 0.2.0`, **patched `0.2.1`**) — ability to bypass attestation verification.
* **Governance note:** Ships `docs/` and verified `Apache-2.0` `LICENSE`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Kubernetes admission webhook (`cmd/`, `config/`):** Intercepts Pod, Deployment, and workload creation requests to verify container image signatures and attestations before scheduling.
* **Declarative policy CRDs (`pkg/`, `internal/`):** Evaluates `ClusterImagePolicy` rules specifying allowed keyless OIDC issuers, KMS keys, and attestation predicates.
* **Cosign verification engine (`github.com/sigstore/cosign/v3 v3.1.3`):** Verifies OCI image signatures, SBOMs, and provenance attestations using `cosign/v3`.
* **Sigstore Go & delegation-aware TUF (`github.com/sigstore/sigstore-go v1.2.2`, `#1947`):** Updated `v0.15.1` to use the `sigstore-go` TUF client for delegation-aware target retrieval.
* **Rekor transparency verification (`github.com/sigstore/rekor v1.5.3`):** Checks inclusion proofs against configured Rekor transparency logs during admission.
* **Knative controller scaffolding (`knative.dev/pkg`):** Reuses webhook lifecycle, certificate rotation, and reconciliation helpers from `knative.dev/pkg`.
* **Kubernetes API alignment (`k8s.io/api v0.36.5`, `k8s.io/client-go v0.36.5`):** Targets current Kubernetes admission API contracts alongside `go 1.27.3`.
* **Historical attestation bypass fix (`GHSA-739f-hw6h-7wq8`, `CVE-2022-35930`, `0.2.1`):** Closed attestation-verification bypass vulnerability affecting `<= 0.2.0`.
* **CI dependency hygiene (`#1953`):** Tracks ongoing action/dependency bumps across `v0.15.1` and `main` (`pushed 2026-12-28`).
* **Documentation layout (`docs/`):** Publishes admission policy configuration examples and deployment notes.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `policy-controller` strictly as an optional external Kubernetes admission **`Interop`** webhook pinned at **`>= v0.15.1`** (`ADR-0008`).

```mermaid
flowchart LR
    Deploy["Pod Create (API Server)"] --> Webhook["policy-controller (v0.15.1+)"]
    Webhook --> TUF["sigstore-go TUF (#1947)"]
    Webhook --> Rekor["cosign/v3 + Rekor v1.5.3"]
    Webhook -->|"Allow / Deny Digest"| Cluster["Kubernetes Nodes"]
    Sharbh["Sharbh / srx-verify (Admission Interop)"] --> Webhook
```

---

## Release Notes and Feature Evolution

* **`v0.15.1` (`2026-03-26`, `main` `36603894f3`, pushed `2026-12-28`, `186` stars, `Apache-2.0`):** Switched TUF target lookup to `sigstore-go` client for delegation-aware target retrieval (`#1947`) and bumped `actions/upload-artifact` (`#1953`).
* **`v0.15.0` (`2026-03-26`):** Same-day minor release preceding the `v0.15.1` TUF delegation fix.
* **`v0.14.0` (`2026-01-12`) & `v0.13.1` (`2025-09-17`):** Earlier releases on the `cosign/v3` adoption track.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `ClusterImagePolicy` CRD YAML, webhook namespace labels, and `config/` deployment manifests.
* **Minimum safe version:** Pin **`>= v0.15.1`** strictly to obtain delegation-aware `sigstore-go` TUF verification (`#1947`) and remain well past `CVE-2022-35930` (`0.2.1`).
* **Trust scope:** Fail-closed admission webhooks block unsigned/unverified images cluster-wide; exclude critical system recovery namespaces carefully to avoid lockout.
* **Keybindings:** None; Kubernetes admission controller.

---

## Developer Workflow Analysis

1. **Deploy webhook:** Install `policy-controller` **`v0.15.1+`** using `config/` manifests with pinned digests.
2. **Author policy:** Define `ClusterImagePolicy` rules requiring `cosign/v3` signatures and attestation predicates.
3. **Label namespaces:** Opt target namespaces into fail-closed admission enforcement.
4. **Archive receipts:** Track policy definitions, TUF trust roots, and admission denials inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `186` stars, `87` forks, `43` open issues, and `18` open PRs on `sigstore/policy-controller` (`Apache-2.0`).
* **Admission latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go admission webhook Deployment).

---

## Security Posture, CVEs, and User Pain Points

* **Historical advisory (`GHSA-739f-hw6h-7wq8` / `CVE-2022-35930`, `[medium]`, `2022-08-04`):** Affects `<= 0.2.0`, **patched `0.2.1`** — ability to bypass attestation verification.
* **TUF delegation hardening (`#1947`):** `v0.15.1` adopted `sigstore-go` delegation-aware TUF retrieval.
* **Slow release cadence since March 2026:** `v0.15.1` released `2026-03-26`, though `main` stays active (`pushed 2026-12-28`, `go 1.27.3`, `k8s.io v0.36.5`), leaving newer dependency updates unreleased in a formal tag.
* **Missing root `SECURITY.md`:** Relies on parent `sigstore` org policies; GitHub reported license `NOASSERTION` despite verified `Apache-2.0` `LICENSE`.

---

## Architectural Trade-offs and Limitations

* **Fail-closed security vs. availability:** Blocking image pulls when Rekor/TUF verification fails protects supply-chain integrity, yet misconfigured webhooks can halt cluster deployments.
* **Release tag lag:** Nine-month gap between `v0.15.1` (`2026-03-26`) and active `main` commits (`2026-12-28`) forces operators to watch for stale Go/Sigstore pins in released images.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `cosign/v3`, `sigstore-go` TUF. | Gap since `v0.15.1` (`2026-03-26`). |
| Delegation-aware retrieval (`#1947`). | No root `SECURITY.md`; `NOASSERTION` tag. |

| Opportunities | Threats |
| :--- | :--- |
| Strong Sigstore-native K8s admission. | Webhook lockout on Rekor/TUF outage. |
| Active `main` (`go 1.27.3`, `pushed 2026-12-28`). | Competition from Kyverno / OPA Gatekeeper. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `policy-controller` strictly as an optional external Kubernetes Sigstore admission **`Interop`** webhook pinned at **`>= v0.15.1`** (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Policy Controller (`v0.15.1`) | Gitsign (`v0.18.0`) | Scheduler Plugins (`v0.36.8`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.3`) | Go (`go 1.27.4`) | Go (`go 1.26.0`) | Pure Rust |
| Primary role | K8s Sigstore admission | Keyless Git commit signing | Custom K8s scheduler plugins | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; operational cost centers on HA webhook availability, TUF root maintenance, and managing `ClusterImagePolicy` exceptions.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Enforces fail-closed `cosign/v3` signature and attestation checks across production Kubernetes namespaces before containers start.
* **SRE / operator:** Maintains HA admission webhooks and verifies delegation-aware TUF lookups (`#1947`) inside `v0.15.1+`.
* **Developer:** Receives fast, actionable admission denial messages when deploying unsigned images or missing attestations.
* **Switching costs and lock-in:** Moderate — Sigstore signatures stay portable across tools, yet `ClusterImagePolicy` CRD YAML creates migration friction; churn triggers include slow formal release tags after `v0.15.1` or consolidating admission onto Kyverno.

---

## STRIDE Threat Model

| Category | Risk in Policy Controller (`v0.15.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged image tag replaces verified digest | Require immutable SHA256 digests at admission |
| **Tampering** | Attestation bypass (`CVE-2022-35930`) | Enforce **`>= v0.15.1`** (`#1947` TUF fix) |
| **Repudiation** | Unrecorded admission overrides | Log webhook denials & exceptions in `srx-verify` |
| **Information Disclosure** | Policy CRDs expose internal KMS URIs | Restrict `ClusterImagePolicy` read RBAC |
| **Denial of Service** | Webhook outage blocks all pod starts | Run HA replicas & scope failurePolicy carefully |
| **Elevation of Privilege** | Over-broad namespace exemption labels | Audit exempted namespaces continuously |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Webhook outage blocks deploys | High | Low | Cluster-wide deployment stall | Webhook error-rate alert | Restore HA pods / controlled break-glass |
| Stale tag deps (`v0.15.1` vs `main`) | Medium | Medium | Unpatched Go/Sigstore deps | Image CVE scan | Monitor next `v0.16` release / rebuild |
| Historical bypass (`<= 0.2.0`) | High | Low | Unverified attestation admitted | Version gate `< 0.2.1` | Upgrade **`>= v0.15.1`** |
| Misconfigured TUF delegation | Medium | Low | Legitimate images rejected | Admission denial alert | Update TUF roots (`#1947`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security-focused Kubernetes teams standardizing on Sigstore `cosign` and Rekor. |
| **Positioning & Messaging** | Purpose-built Kubernetes admission controller for Sigstore image and attestation policies. |
| **Distribution & Acquisition Channels** | Distributed via `sigstore/policy-controller` (`186` stars) and Sigstore documentation. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); OpenSSF/Sigstore community governance. |
| **Sales Motion & Adoption Loop** | Adopted directly after CI pipelines start signing images with `cosign`. |
| **Ecosystem, Partnerships & Moats** | Deep `cosign/v3`, `sigstore-go`, `rekor`, and `knative.dev/pkg` alignment. |
| **Retention, Expansion & Risks** | Niche star count (`186`) and release gap since `2026-03-26` vs. broader policy engines. |

### Sharbh Counter-GTM Playbook

* **Zero admission webhook bloat:** Keep Kubernetes webhooks strictly outside Sharbh's pure-Rust workspace.
* **Verified `Interop` baseline:** Require **`>= v0.15.1`** (`#1947`) and track `main` Go/Sigstore bumps inside `srx-verify` (`ADR-0008`).
* **Peer alignment:** Sits beside `cosign`, `gitsign`, `rekor`, and `fulcio`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Sigstore Policy Controller Effective Today

* Focused **`Apache-2.0`** Sigstore admission controller (`186` stars, `87` forks, `v0.15.1`, active `main` pushed `2026-12-28`) integrating `cosign/v3 v3.1.3`, `sigstore-go v1.2.2` delegation-aware TUF retrieval (`#1947`), `rekor v1.5.3`, `knative.dev/pkg`, `go 1.27.3`, and `k8s.io v0.36.5`.

### 2. How Sharbh Outperforms or Uses It

* **External admission `Interop`:** Keeps Go Kubernetes webhooks strictly out-of-process (`ADR-0008`).
* **Baseline gating:** Pins **`>= v0.15.1`** and flags release-tag lag against `main` inside `srx-verify`.
* **Peer alignment:** Complements `gitsign`, `cosign`, `rekor`, and `fulcio`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Failing open or bypassing attestation verification (`CVE-2022-35930`).
* Letting container-image release tags drift nine months behind security bumps on `main`.
* Missing root `SECURITY.md` disclosure policies on security-enforcement controllers.

---

## Primary Sources

* [sigstore/policy-controller Repository (Apache-2.0)](https://github.com/sigstore/policy-controller)
* [Policy Controller `v0.15.1` Release Notes](https://github.com/sigstore/policy-controller/releases/tag/v0.15.1)
* [`GHSA-739f-hw6h-7wq8` / `CVE-2022-35930` Advisory](https://github.com/sigstore/policy-controller/security/advisories/GHSA-739f-hw6h-7wq8)

---

## Cross-References

* [Sigstore Gitsign Dossier](../gitsign/README.md)
* [Sigstore Cosign Dossier](../cosign/README.md)
* [Sigstore Rekor Dossier](../rekor/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
