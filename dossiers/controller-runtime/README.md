# Controller Runtime

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/controller-runtime](https://github.com/kubernetes-sigs/controller-runtime)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** library and SDK for Kubernetes controllers (`pkg/`, `tools/`, `hack/`, `designs/`, `examples/`, `alias.go`, `doc.go`, `example_test.go`, `Makefile`, `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `VERSIONING.md`, `FAQ.md`, `SECURITY_CONTACTS`, `.golangci.yml`, `.gomodcheck.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Controller Runtime** (`kubernetes-sigs/controller-runtime`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/controller-runtime` | SPDX `Apache-2.0` | release `v0.25.3` | stars `3013` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Go library/SDK (`pkg/`, `alias.go`) consumed by Kubernetes operators and controllers; includes `tools/` helpers. |
| **TUI** | None | Headless Go SDK library only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Controller SDK; scaffolded externally via `kubebuilder` and `operator-sdk`. |
| **Web** | None | No bundled web UI. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,013` stars, `1,357` forks, and `62` open issues on `kubernetes-sigs/controller-runtime` (`main` branch).
* **Verified releases:** `v0.25.3` (`2026-11-16`), `v0.25.2` (`2026-10-01`), `v0.25.1` (`2026-09-14`), `v0.25.0` (`2026-09-03`), and `v0.24.1` (`2026-05-12`), pushed `2026-12-28`.
* **Build & governance files:** Ships `pkg/`, `tools/`, `hack/`, `designs/`, `examples/`, `alias.go`, `doc.go`, `example_test.go`, `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `VERSIONING.md`, `FAQ.md`, `SECURITY_CONTACTS`, `.golangci.yml`, and `.gomodcheck.yaml`.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed**; GitHub exposes `securityPolicyUrl`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Core controller abstractions (`pkg/`, `alias.go`, `doc.go`):** Exposes `Manager`, `Controller`, `Reconciler`, `Client`, `Cache`, webhook servers, and leader election primitives for Go operators.
* **Informer-backed caching (`pkg/`):** Buffers Kubernetes API watches locally to minimize control-plane load during reconciliation loops.
* **Design proposals (`designs/`):** Tracks architectural evolution across caching, multi-cluster, and controller lifecycle features.
* **Executable examples (`examples/`, `example_test.go`):** Demonstrates idiomatic webhook registration, custom reconcilers, and manager wiring.
* **Developer tooling (`tools/`, `hack/`, `Makefile`):** Automates envtest bootstrapping, verification scripts, and code checks.
* **Module & lint checks (`.golangci.yml`, `.gomodcheck.yaml`):** Enforces Go lint hygiene and prevents accidental dependency drift.
* **Versioning contract (`VERSIONING.md`, `RELEASE.md`):** Documents pre-1.0 compatibility windows aligned with Kubernetes minor releases.
* **SIG governance (`OWNERS`, `OWNERS_ALIASES`, `FAQ.md`, `SECURITY_CONTACTS`):** Maintains official Kubernetes SIG API Machinery stewardship.
* **Active minor & patch pace (`v0.25.3`, `v0.25.2`, `v0.25.1`, `v0.25.0`, `v0.24.1`):** Five releases across six months through November `2026`, with commits pushed `2026-12-28`.
* **Security contact surface:** Publishes `SECURITY_CONTACTS` and GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Complements `kubebuilder`, `operator-sdk`, `kueue`, & `cluster-api`:** Forms the shared Go runtime layer beneath major Kubernetes operators.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Controller Runtime` strictly as an external Go Kubernetes SDK **`Interop`** dependency (`ADR-0008`).

```mermaid
flowchart LR
    API["kube-apiserver Watch Stream"] --> Cache["Shared Informer Cache (pkg/)"]
    Cache --> Mgr["Manager and Leader Election"]
    Mgr --> Rec["User Reconciler (v0.25.3)"]
    KB["kubebuilder and operator-sdk"] --> Mgr
    Sharbh["Sharbh / srx-verify (SDK Interop)"] --> Mgr
```

---

## Release Notes and Feature Evolution

* **`v0.25.3` (`2026-11-16`, pushed `2026-12-28`, `3,013` stars, `Apache-2.0`):** Latest patch release after `v0.25.2` (`2026-10-01`), `v0.25.1` (`2026-09-14`), `v0.25.0` (`2026-09-03`), and `v0.24.1` (`2026-05-12`).
* **Pre-1.0 Kubernetes alignment:** Fast patch cadence following `VERSIONING.md` with same-day commits on `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Go module version pin (`go.mod`), manager options in `pkg/`, `.gomodcheck.yaml`, and webhook TLS settings.
* **Security scope:** Pin `v0.25.3` in downstream operators, validate admission webhook TLS certificates and authz, restrict informer cache namespaces to minimize secret exposure, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; Go library SDK.

---

## Developer Workflow Analysis

1. **Scaffold operator:** Initialize project layout with `kubebuilder` or `operator-sdk`.
2. **Pin SDK release (`v0.25.3`):** Align `controller-runtime` version with the target Kubernetes API minor release per `VERSIONING.md`.
3. **Verify reconciliation:** Run integration tests against `envtest` and enforce `.golangci.yml` checks.
4. **Archive receipts:** Record `v0.25.3` module checksums and operator SBOMs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,013` stars, `1,357` forks, and `62` open issues on `kubernetes-sigs/controller-runtime` (`Apache-2.0`).
* **Reconcile latency / cache RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (Go library embedded inside external operator binaries).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/controller-runtime`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` with GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Cluster-wide informer caches:** Default un-scoped caches can mirror sensitive objects across all namespaces into operator memory.
* **Pre-1.0 breaking churn:** Minor bumps (`v0.24.x` to `v0.25.x`) require coordinated operator upgrades across `cluster-api`, `kueue`, and custom controllers.

---

## Architectural Trade-offs and Limitations

* **Shared SDK vs. raw `client-go`:** Cuts boilerplate dramatically for reconcilers and webhooks, trading deeper abstraction and pre-1.0 upgrade coupling.
* **Go SDK vs. pure Rust:** De facto Kubernetes operator foundation in Go, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh does not link Go controller SDKs into `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `3,013` stars, zero advisories. | Pre-1.0 breaking minor bumps (`v0.25.x`). |
| Foundation of `kubebuilder` & `cluster-api`. | Cluster-wide cache widens memory/secret scope. |

| Opportunities | Threats |
| :--- | :--- |
| Standardized base for `kueue` & operators. | Alternative Rust (`kube-rs`) operators grow. |
| Active commits pushed `2026-12-28`. | Version skew stalls multi-operator upgrades. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Controller Runtime` strictly as an external Go Kubernetes operator SDK **`Interop`** reference (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | controller-runtime (`v0.25.3`) | kubebuilder | operator-sdk | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (SDK Library) | Go (CLI Scaffolder) | Go (CLI/Toolkit) | Pure Rust (`srx-verify`) |
| Primary role | Operator runtime | Project scaffolding | Operator lifecycle | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb minor-version migration work following `VERSIONING.md`.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Builds reliable Kubernetes operators with leader election and admission webhooks (`v0.25.3`).
* **SRE / operator:** Runs standardized Go controllers whose metrics, probes, and caches behave uniformly.
* **Developer:** Writes focused `Reconciler` logic while delegating informer caching and retries to `pkg/`.
* **Switching costs and lock-in:** High within Go operator codebases; mitigated only by rewriting directly against `client-go` or another language SDK.

---

## STRIDE Threat Model

| Category | Risk in controller-runtime (`v0.25.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged webhook request targets manager | Enforce mTLS certs & Kubernetes API auth |
| **Tampering** | Altered `go.mod` pulls rogue dependency | Guard module graph with `.gomodcheck.yaml` |
| **Repudiation** | Missing audit of operator SDK version | Record `v0.25.3` pins inside `srx-verify` |
| **Information Disclosure** | Over-broad cache stores cluster secrets | Scope cache namespaces & disable unused watches |
| **Denial of Service** | Hot reconcile loop floods API server | Configure rate limiters & bounded queues |
| **Elevation of Privilege** | Broad operator RBAC grants extra access | Generate least-privilege Role manifests |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Operator OOM from cache | High | Medium | Controller crash loop | Memory usage alert | Scope cache by namespace/label |
| Hot reconcile storm | High | Medium | API server throttling | Request rate alert | Fix status-write churn & backoff |
| Pre-1.0 API breakage | Medium | High | Blocked operator build | CI compile error | Follow `VERSIONING.md` migration |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` / policy URL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform engineers and ISVs authoring custom controllers and operators in Go. |
| **Positioning & Messaging** | Official Kubernetes SIG library powering `kubebuilder`, `operator-sdk`, and production operators. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/controller-runtime` (`3,013` stars), Go modules, and scaffolders. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Kubernetes SIG API Machinery project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption whenever teams scaffold operators with `kubebuilder` or `operator-sdk`. |
| **Ecosystem, Partnerships & Moats** | `1,357` forks, `cluster-api` & `kueue` adoption, `VERSIONING.md`, zero advisories. |
| **Retention, Expansion & Risks** | Pre-1.0 breaking minor updates and growing interest in non-Go operator SDKs. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Go operator SDKs external.
* **Pinned-SDK `Interop`:** Record `v0.25.3` module checksums inside `srx-verify` (`ADR-0008`).
* **Least-privilege caches:** Restrict informer scopes instead of watching whole clusters blindly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Controller Runtime Effective Today

* Supplies the dominant **`Apache-2.0`** Go Kubernetes controller SDK (`v0.25.3`, `3,013` stars, `1,357` forks, `62` issues) with `SECURITY_CONTACTS`, `VERSIONING.md`, `.gomodcheck.yaml`, active December `2026` commits, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go operator SDKs strictly out-of-process (`ADR-0008`).
* **SBOM receipts:** Tracks `v0.25.3` pins inside `srx-verify`.
* **Peer alignment:** Sits beside `kubebuilder`, `operator-sdk`, `kueue`, and `cluster-api`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Caching sensitive cluster-wide objects by default inside operator memory.
* Shipping breaking minor changes indefinitely under `v0.x` tags without long-term stability tiers.
* Embedding Go Kubernetes SDKs inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/controller-runtime Repository (Apache-2.0)](https://github.com/kubernetes-sigs/controller-runtime)
* [controller-runtime `v0.25.3` Release Notes](https://github.com/kubernetes-sigs/controller-runtime/releases/tag/v0.25.3)
* [controller-runtime `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/controller-runtime/blob/main/SECURITY_CONTACTS)
* [controller-runtime `VERSIONING.md`](https://github.com/kubernetes-sigs/controller-runtime/blob/main/VERSIONING.md)

---

## Cross-References

* [Kubebuilder Dossier](../kubebuilder/README.md)
* [Operator SDK Dossier](../operator-sdk/README.md)
* [Kueue Dossier](../kueue/README.md)
* [Cluster API Dossier](../cluster-api/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
