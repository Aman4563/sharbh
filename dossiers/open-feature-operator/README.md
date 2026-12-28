# OpenFeature Operator

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [open-feature/open-feature-operator](https://github.com/open-feature/open-feature-operator) *(`openfeature.dev`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes operator managing feature-flag sidecars and CRDs (`api/`, `chart/`, `cmd/`, `common/`, `config/`, `docs/`, `hack/`, `images/`, `internal/`, `test/`, `.chainsaw.yaml`, `.chainsaw-local.yaml`, `.clomonitor.yml`, `release-please-config.json`, `codecov.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenFeature Operator** (`open-feature/open-feature-operator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-feature/open-feature-operator` | SPDX `Apache-2.0` | release `v0.9.4` | stars `323` | pushed `2026-12-25` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster operator installed via Helm (`chart/`); not a developer CLI. |
| **TUI** | None | Headless Kubernetes controller and admission webhook only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster feature-flag operator; no bundled IDE extension. |
| **Web** | None | Docs hosted at `openfeature.dev` (`docs/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `323` stars, `68` forks, and `38` open issues on `open-feature/open-feature-operator` (`main` branch).
* **Verified releases:** `v0.9.4` (`2026-10-29`), `v0.9.3` (`2026-08-28`), `api/v0.2.50` (`2026-08-28`), `v0.9.2` (`2026-05-27`), and `api/v0.2.49` (`2026-05-27`), pushed `2026-12-25`.
* **Testing & CNCF hygiene:** Ships Chainsaw end-to-end configs (`.chainsaw.yaml`, `.chainsaw-local.yaml`), `.clomonitor.yml`, `release-please-config.json`, and `codecov.yml`.
* **Security reporting note:** **No root `SECURITY.md` observed** (GitHub exposes `securityPolicyUrl`); `2` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Kubernetes-native feature flags (`api/`, `internal/`, `common/`):** Reconciles `FeatureFlagSource` and `InProcessConfiguration` custom resources to inject flag evaluation into pods.
* **Separate API module releases (`api/v0.2.50`, `api/v0.2.49`):** Versions Go CRD schemas separately from controller releases (`v0.9.4`, `v0.9.3`, `v0.9.2`).
* **Helm chart packaging (`chart/`, `config/`):** Ships CRD definitions, webhook TLS hooks, and RBAC templates for cluster deployment.
* **Mutating admission webhook (`cmd/`, `internal/`):** Injects flag-evaluation sidecars or env configuration into annotated pods at creation time.
* **Chainsaw E2E testing (`.chainsaw.yaml`, `.chainsaw-local.yaml`, `test/`):** Executes declarative Kubernetes test suites matching `chainsaw` patterns.
* **CNCF governance readiness (`.clomonitor.yml`, `codecov.yml`):** Tracks OpenFeature project health and test coverage automation.
* **Multi-tenant isolation boundary (`CVE-2026-54495`):** Cross-namespace CRD references must remain restricted so tenants cannot read foreign flag configurations.
* **Cluster RBAC boundary (`CVE-2023-29018`):** Historical cluster-level privilege escalation reinforces strict least-privilege webhook and operator roles.
* **Pre-1.0 operator cadence (`v0.9.4`, pushed `2026-12-25`):** Active maintenance approaching `v1.0` with manageable backlog (`38` issues).
* **No root `SECURITY.md` observed:** Relies on GitHub `securityPolicyUrl` for private disclosure routing.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `OpenFeature Operator` strictly as an optional remote feature-flag **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CR["FeatureFlagSource & InProcessConfiguration"] --> Op["open-feature-operator (v0.9.4)"]
    Op --> WH["Mutating Admission Webhook"]
    WH --> Pod["Annotated Application Pods"]
    Test["chainsaw E2E Suite"] --> Op
    Sharbh["Sharbh / srx-verify (Flag Interop)"] --> Op
```

---

## Release Notes and Feature Evolution

* **`v0.9.4` (`2026-10-29`, pushed `2026-12-25`, `323` stars, `Apache-2.0`):** Latest patch after `v0.9.3` (`2026-08-28`), `api/v0.2.50` (`2026-08-28`), `v0.9.2` (`2026-05-27`), and `api/v0.2.49` (`2026-05-27`).
* **Two-month release rhythm:** Steady minor/patch updates alongside separate `api/` module tags.
* **Fresh December commits:** Pushes landed on `2026-12-25`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `chart/`, `config/`, `api/`, `.chainsaw.yaml`, `.clomonitor.yml`, and `release-please-config.json`.
* **Security scope:** Patch past `CVE-2026-54495` and `CVE-2023-29018`, restrict cross-namespace `FeatureFlagSource` and `InProcessConfiguration` references on multi-tenant clusters, audit webhook RBAC, pin `v0.9.4` image digests, and use GitHub `securityPolicyUrl` (no root `SECURITY.md` observed).
* **Keybindings:** None; headless Kubernetes operator.

---

## Developer Workflow Analysis

1. **Install pinned release (`v0.9.4`):** Deploy `chart/` with verified container digests and scoped namespace RBAC.
2. **Isolate tenant CRs:** Block unauthorized cross-namespace `FeatureFlagSource` and `InProcessConfiguration` reads.
3. **Validate with Chainsaw:** Run `.chainsaw.yaml` checks in staging before rolling flag configs to production.
4. **Archive receipts:** Store chart digests and `v0.9.4` tags inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `323` stars, `68` forks, and `38` open issues on `open-feature/open-feature-operator` (`Apache-2.0`).
* **Webhook latency & flag-eval throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (remote in-cluster Go operator).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`2`, verified `2026-12-28` HTTP 200):**
  * **`CVE-2026-54495`** ([GHSA-398h-7f66-3h4p](https://github.com/open-feature/open-feature-operator/security/advisories/GHSA-398h-7f66-3h4p), `medium`, published `2026-06-04`): Cross-namespace `FeatureFlagSource` and `InProcessConfiguration` resolution exposes spec contents on multi-tenant clusters.
  * **`CVE-2023-29018`** ([GHSA-cwf6-xj49-wp83](https://github.com/open-feature/open-feature-operator/security/advisories/GHSA-cwf6-xj49-wp83), `medium`, published `2023-04-12`): Cluster-level Privilege Escalation.
* **No root `SECURITY.md` observed:** Check GitHub `securityPolicyUrl` for org-level disclosure instructions.
* **Multi-tenant RBAC friction:** Teams sharing clusters must explicitly guard cross-namespace CRDs and webhook permissions.

---

## Architectural Trade-offs and Limitations

* **Kubernetes-native operator vs. SDK-only flags:** Centralizes flag injection and lifecycle via CRDs (`api/v0.2.50`), adding admission-webhook latency and multi-tenant RBAC complexity (`CVE-2026-54495`, `CVE-2023-29018`).
* **Go operator vs. pure Rust:** Standard CNCF controller stack, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps remote feature-flag operators strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`** OpenFeature operator (`v0.9.4`). | Two advisories (`CVE-2026-54495`, `CVE-2023-29018`). |
| `.chainsaw.yaml`, `.clomonitor.yml`, `api/` tags. | No root `SECURITY.md` observed. |

| Opportunities | Threats |
| :--- | :--- |
| Vendor-neutral feature flags in Kubernetes. | Hosted flag SDKs bypass cluster webhooks. |
| Active CNCF backing (`openfeature.dev`). | Multi-tenant CVE history slows adoption. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `OpenFeature Operator` strictly as an optional remote feature-flag **`Interop`** target with strict namespace isolation (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | open-feature-operator (`v0.9.4`) | Direct Flag SDK | chainsaw (testing peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | Varies | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | External | **`Interop`** | Core platform |
| Implementation lang | Go (Operator) | Multi-lang | Go (CLI) | Pure Rust (`srx-verify`) |
| Primary role | K8s flag injection | App-level flags | E2E K8s testing | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund cluster webhook availability, multi-tenant RBAC reviews, and advisory patching.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized Kubernetes-native flag delivery without vendor lock-in (`openfeature.dev`, `v0.9.4`).
* **SRE / operator:** Wants tested webhook upgrades (`.chainsaw.yaml`) and strict tenant isolation against `CVE-2026-54495`.
* **Developer:** Wants declarative feature flags injected transparently without custom sidecar boilerplate.
* **Switching costs and lock-in:** Low — OpenFeature APIs decouple application code from backing flag providers.

---

## STRIDE Threat Model

| Category | Risk in open-feature-operator (`v0.9.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Cross-namespace CR spoof | Restrict namespace selectors & webhook certs |
| **Tampering** | Unauthorized flag flip alters app | Require GitOps PR review on flag CRs |
| **Repudiation** | Missing audit of flag rollout | Record CR digests & `v0.9.4` in `srx-verify` |
| **Information Disclosure** | Cross-tenant spec leak (`CVE-2026-54495`) | Upgrade & disallow cross-ns refs |
| **Denial of Service** | Webhook outage blocks pod creation | Set safe failurePolicy & HA replicas |
| **Elevation of Privilege** | Cluster escalation (`CVE-2023-29018`) | Patch & apply least-privilege RBAC |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Cross-ns spec leak (`CVE-2026-54495`) | High | Medium | Multi-tenant config exposure | Advisory scan & RBAC audit | Upgrade & enforce ns boundary |
| Webhook outage | High | Low | Pod scheduling stalls | Admission error metrics | Restore pods / tune policy |
| Privilege escalation (`CVE-2023-29018`) | High | Low | Cluster-wide compromise | Security scan | Upgrade past affected tags |
| `api/` schema mismatch | Low | Medium | Failed CR apply | CI manifest validation | Align `chart/` and `api/` tags |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineering teams adopting OpenFeature inside multi-service Kubernetes clusters. |
| **Positioning & Messaging** | Markets Kubernetes-native feature flagging aligned with `openfeature.dev`. |
| **Distribution & Acquisition Channels** | Distributed via `open-feature/open-feature-operator` (`323` stars), Helm `chart/`, and CNCF ecosystem. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); vendor-neutral OpenFeature project. |
| **Sales Motion & Adoption Loop** | Adopted by teams already using OpenFeature SDKs who want CRD-driven injection. |
| **Ecosystem, Partnerships & Moats** | `.clomonitor.yml`, `.chainsaw.yaml`, `api/v0.2.50`, CNCF OpenFeature alignment. |
| **Retention, Expansion & Risks** | Multi-tenant CVEs and admission-webhook overhead push simple apps toward direct SDKs. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave feature-flag operators external.
* **Advisory-gated `Interop`:** Block releases vulnerable to `CVE-2026-54495` or `CVE-2023-29018` in `srx-verify` (`ADR-0008`).
* **Tenant isolation default:** Require same-namespace `FeatureFlagSource` bindings on shared clusters.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OpenFeature Operator Effective Today

* Provides a CNCF-aligned **`Apache-2.0`** Kubernetes feature-flag operator (`v0.9.4`, `api/v0.2.50`, `323` stars, `68` forks, `38` issues) with `.chainsaw.yaml` E2E tests and `.clomonitor.yml` tracking.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps admission-webhook operators strictly out-of-process (`ADR-0008`).
* **Advisory & digest receipts:** Tracks `v0.9.4` pins and CVE posture inside `srx-verify`.
* **Peer alignment:** Sits beside the `chainsaw` dossier.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Allowing unrestricted cross-namespace CRD reads on multi-tenant clusters (`CVE-2026-54495`).
* Running mutating admission webhooks with broad cluster-level privileges (`CVE-2023-29018`).
* Embedding Go feature-flag operators inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [open-feature/open-feature-operator Repository (Apache-2.0)](https://github.com/open-feature/open-feature-operator)
* [OpenFeature Website](https://openfeature.dev)
* [open-feature-operator `v0.9.4` Release Notes](https://github.com/open-feature/open-feature-operator/releases/tag/v0.9.4)
* [open-feature-operator `GHSA-398h-7f66-3h4p` / `CVE-2026-54495` Advisory](https://github.com/open-feature/open-feature-operator/security/advisories/GHSA-398h-7f66-3h4p)
* [open-feature-operator `GHSA-cwf6-xj49-wp83` / `CVE-2023-29018` Advisory](https://github.com/open-feature/open-feature-operator/security/advisories/GHSA-cwf6-xj49-wp83)

---

## Cross-References

* [Chainsaw Dossier](../chainsaw/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
