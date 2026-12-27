# Kong Ingress Controller

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [Kong/kubernetes-ingress-controller](https://github.com/Kong/kubernetes-ingress-controller) *(`docs.konghq.com/kubernetes-ingress-controller/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `LICENSES/` verified)
* **Language / Stack:** **Go** official Kong Ingress Controller for Kubernetes (`pkg/`, `internal/`, `config/`, `deploy/`, `docs/`, `examples/`, `keps/`, `test/`, `hack/`, `scripts/`, `go.mod`, `go.sum`, `Dockerfile`, `Dockerfile.debug`, `Makefile`, `skaffold.yaml`, `grafana.json`, `CHANGELOG.md`, `CODEOWNERS`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `FEATURE_GATES.md`, `FEATURE_PREVIEW_DOCUMENTATION.md`, `LICENSE`, `LICENSES`, `MAINTAINERS.md`, `PROJECT`, `RELEASE.md`, `SECURITY.md`, `TESTING.md`, `.mise.toml`, `.tools_versions.yaml`, `renovate.json`, `staticcheck.conf`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kong Ingress Controller** (`Kong/kubernetes-ingress-controller`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Kong/kubernetes-ingress-controller` | SPDX `Apache-2.0` | release `v3.5.16` | stars `2,411` | pushed `2026-12-24` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes ingress controller (`pkg/`, `internal/`) deployed via `deploy/` and `config/`. |
| **TUI** | None | Headless Kubernetes ingress controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster ingress controller; no bundled IDE extension. |
| **Web** | None | Docs hosted at `docs.konghq.com/kubernetes-ingress-controller/`; ships `grafana.json` dashboard. |
| **Mobile** | None | Cluster API-gateway controller only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,411` stars, `631` forks, and `248` open issues on `Kong/kubernetes-ingress-controller` (`main` branch).
* **Verified releases:** `v3.5.16` (`2026-12-21`), `v3.4.23` (`2026-12-21`), `v3.4.22` (`2026-11-20`), `v3.5.15` (`2026-11-20`), and `v3.4.21` (`2026-10-22`), pushed `2026-12-24`.
* **Toolchain & feature hygiene:** Root tracks `FEATURE_GATES.md`, `FEATURE_PREVIEW_DOCUMENTATION.md`, `.mise.toml`, `.tools_versions.yaml`, `skaffold.yaml`, and `grafana.json`.
* **Governance & security hygiene:** Root ships `SECURITY.md`, `LICENSE`, `LICENSES/`, `CODEOWNERS`, `MAINTAINERS.md`, `RELEASE.md`, and `TESTING.md`.

---

## Core Concepts and Technical Mechanisms

* **Kong Kubernetes reconciliation (`pkg/`, `internal/`, `config/`, `deploy/`):** Translates Ingress and routing resources into Kong proxy gateway configuration declaratively.
* **Dual LTS-style patch streams (`v3.5.16`, `v3.4.23`, `v3.5.15`, `v3.4.22`):** Publishes synchronized monthly patches on both `v3.4.x` and `v3.5.x` lines on matching days.
* **Feature-gate discipline (`FEATURE_GATES.md`, `FEATURE_PREVIEW_DOCUMENTATION.md`, `keps/`):** Separates experimental capabilities from GA routing behavior explicitly.
* **Pinned dev environment (`.mise.toml`, `.tools_versions.yaml`, `skaffold.yaml`):** Keeps contributor CLI versions and cluster dev loops reproducible.
* **Bundled observability asset (`grafana.json`):** Ships ready-to-import dashboard definitions alongside controller code.
* **Comprehensive testing (`test/`, `TESTING.md`, `staticcheck.conf`):** Guards controller translation logic with static analysis and integration tests.
* **Debug image separation (`Dockerfile`, `Dockerfile.debug`):** Keeps production container images distinct from debug builds.
* **Mature adoption (`2,411` stars, `631` forks):** Widely deployed controller pairing Kong API management with Kubernetes.
* **Notable backlog (`248` open issues):** Reflects deep enterprise edge-case breadth across plugins and API versions.
* **Complete license & security docs (`LICENSE`, `LICENSES/`, `SECURITY.md`, `RELEASE.md`):** Documents permissive **`Apache-2.0`** terms and disclosure steps clearly.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of Kubernetes API-gateway controllers and classifies **`Apache-2.0`** `Kong Ingress Controller` strictly as a remote cluster ingress **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Routes["Ingress / Gateway CRDs"] --> KIC["Kong Ingress Controller (v3.5.16)"]
    KIC --> Proxy["Kong Proxy Data Plane"]
    Gates["FEATURE_GATES.md / deploy/"] --> KIC
    Dash["grafana.json Observability"] --> KIC
    Sharbh["Sharbh / srx-verify (Ingress Interop)"] --> KIC
```

---

## Release Notes and Feature Evolution

* **`v3.5.16` & `v3.4.23` (`2026-12-21`, pushed `2026-12-24`, `2,411` stars, `Apache-2.0`):** Synchronized monthly patch wave following `v3.5.15` / `v3.4.22` (`2026-11-20`) and `v3.4.21` (`2026-10-22`).
* **Strong enterprise release discipline:** Dual-branch monthly patching aids regulated clusters planning gradual minor upgrades.
* **Active backlog (`248` open issues):** Larger than minimal single-purpose controllers due to broad API-gateway plugin surface.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/`, `deploy/`, `FEATURE_GATES.md`, `.mise.toml`, `skaffold.yaml`, and `go.mod`.
* **Security scope:** Restrict admin API access between controller and Kong proxy via mTLS/auth, leave experimental `FEATURE_GATES.md` flags off in production unless reviewed, avoid deploying `Dockerfile.debug` in prod, pin `v3.5.16` digests, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless Kubernetes ingress controller.

---

## Developer Workflow Analysis

1. **Choose supported branch (`v3.5.16` or `v3.4.23`):** Align controller and CRD manifests carefully before rollout.
2. **Audit enabled feature gates:** Review `FEATURE_GATES.md` so preview behaviors do not leak into prod clusters.
3. **Import `grafana.json` metrics:** Track config-push latency and proxy sync errors post-deployment.
4. **Archive receipts:** Store pinned `v3.5.16` digests, admin mTLS checks, and feature-gate flags in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,411` stars, `631` forks, and `248` open issues on `Kong/kubernetes-ingress-controller` (`Apache-2.0`).
* **Config-sync latency & proxy throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Admin API trust boundary:** Unauthenticated control-to-proxy admin channels let attackers inject arbitrary routes or plugins.
* **Enterprise complexity (`248` issues):** Broad plugin compatibility creates upgrade edge cases across major Kong releases.
* **Debug image misuse:** Accidentally deploying `Dockerfile.debug` expands attack surface in production clusters.

---

## Architectural Trade-offs and Limitations

* **Kong plugin ecosystem vs. `HAProxy Ingress`:** Richer API-gateway features out of the box, higher operational complexity and open issue count (`248` vs. `107`).
* **Controller-specific CRDs vs. pure `Gateway API`:** Supports portable `Gateway API` alongside Kong-specific extensions that can tie manifests to Kong.
* **External `Interop` vs. embedded runtime:** Sharbh keeps ingress controllers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`Apache-2.0`** Kong controller (`2,411` stars). | Larger `248`-issue backlog and plugin complexity. |
| Dual `v3.5.16` / `v3.4.23` patches, `SECURITY.md`. | Kong-specific CRDs raise switching friction. |

| Opportunities | Threats |
| :--- | :--- |
| Bridges legacy Ingress and `Gateway API` on Kong. | `Envoy Gateway` & `HAProxy Ingress` compete. |
| `FEATURE_GATES.md` keeps rollouts explicit. | Commercial Kong upgrades complicate self-hosted ops. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kong Ingress Controller` as a remote API-gateway ingress **`Interop`** target beside `Kong`, `HAProxy Ingress`, and `Gateway API` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Kong Ingress (`v3.5.16`) | HAProxy Ingress (`v3.4.4`) | Gateway API | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (controller) | Go (controller) | Go (API spec) | Pure Rust (`srx-verify`) |
| Primary focus | Kong API-gateway ingress | HAProxy K8s ingress | Routing API CRDs | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund proxy compute, controller HA, plugin testing, and optional enterprise Kong support.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants declarative Kubernetes routing paired with Kong's API-gateway plugin suite (`v3.5.16`).
* **SRE / operator:** Wants dual-branch monthly security patches (`v3.5.16`, `v3.4.23`) and `grafana.json` telemetry.
* **Developer:** Wants route rate-limiting and auth rules expressed beside service manifests in Git.
* **Switching costs and lock-in:** Moderate — core `Gateway API` routes stay portable, while Kong plugin CRDs are vendor-specific.

---

## STRIDE Threat Model

| Category | Risk in Kong Ingress (`v3.5.16`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue client hits proxy admin port | Enforce mTLS & internal network isolation |
| **Tampering** | Broad RBAC alters route/plugin CRDs | Gate manifests behind GitOps approvals |
| **Repudiation** | Missing audit of gateway config pushes | Export controller sync logs externally |
| **Information Disclosure** | Debug container leaks internal routes | Forbid `Dockerfile.debug` in production |
| **Denial of Service** | Bad plugin config breaks proxy reload | Test configs in staging & monitor `grafana.json` |
| **Elevation of Privilege** | Overbroad controller SA mutates cluster | Scope controller RBAC & pin `v3.5.16` digest |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Admin API exposed | Critical | Low | Full gateway takeover | Network-policy audit | Block external access and rotate mTLS |
| Bad plugin stalls sync | High | Medium | Frozen route updates | Config-push error alert | Revert CRD commit in Git |
| Feature-gate surprise | Medium | Low | Unexpected routing change | `FEATURE_GATES.md` check | Disable preview flag and redeploy |
| CRD/controller skew | Medium | Medium | Reconcile failures | Startup error log | Match CRDs with `v3.5.16` tag |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform and API engineering teams standardizing on Kong in Kubernetes. |
| **Positioning & Messaging** | Markets the official Kong Ingress Controller for Kubernetes (`docs.konghq.com/kubernetes-ingress-controller/`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`2,411` stars), Helm charts, and Kong documentation. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); funnels teams toward Kong Konnect / Enterprise plans. |
| **Sales Motion & Adoption Loop** | Adopted directly by Kong gateway users migrating APIs onto Kubernetes. |
| **Ecosystem, Partnerships & Moats** | `2,411` stars, `631` forks, dual-branch LTS-style monthly patching, `grafana.json`. |
| **Retention, Expansion & Risks** | Neutral `Envoy Gateway` and `HAProxy Ingress` compete for non-Kong clusters. |

### Sharbh Counter-GTM Playbook

* **Zero local gateway bloat:** Keep developer laptops clean of Kubernetes ingress controllers.
* **Clean remote `Interop`:** Record pinned `v3.5.16` tags, feature-gate audits, and mTLS checks in `srx-verify` (`ADR-0008`).
* **Portability focus:** Prefer standard `Gateway API` routes over vendor-specific plugin CRDs where feasible.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kong Ingress Controller Effective Today

* Delivers a mature **`Apache-2.0`** Kubernetes ingress controller (`v3.5.16` / `v3.4.23`, `2,411` stars, `631` forks) with `SECURITY.md`, `LICENSES/`, `FEATURE_GATES.md`, `grafana.json`, and `keps/`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves API-gateway ingress controllers strictly out-of-process (`ADR-0008`).
* **Governance receipts:** Tracks pinned `v3.5.16` tags, feature-gate selections, and admin API mTLS checks inside `srx-verify`.
* **Peer alignment:** Sits beside `Kong`, `HAProxy Ingress`, and `Gateway API` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing proxy admin APIs without strict mTLS and network isolation.
* Enabling experimental feature gates in production without explicit approval.
* Coupling local developer ADE binaries to cluster API-gateway controllers.

---

## Primary Sources

* [Kong/kubernetes-ingress-controller Repository (Apache-2.0)](https://github.com/Kong/kubernetes-ingress-controller)
* [Kong Ingress Controller Docs](https://docs.konghq.com/kubernetes-ingress-controller/)
* [Kong Ingress Controller `v3.5.16` Release Notes](https://github.com/Kong/kubernetes-ingress-controller/releases/tag/v3.5.16)
* [Kong Ingress Controller `LICENSE` (Apache-2.0)](https://github.com/Kong/kubernetes-ingress-controller/blob/main/LICENSE)
* [Kong Ingress Controller `SECURITY.md`](https://github.com/Kong/kubernetes-ingress-controller/blob/main/SECURITY.md)

---

## Cross-References

* [Kong Dossier](../kong/README.md)
* [HAProxy Ingress Controller Dossier](../haproxy-ingress/README.md)
* [Kubernetes Gateway API Dossier](../gateway-api/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
