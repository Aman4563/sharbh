# Kubernetes Gateway API

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/gateway-api](https://github.com/kubernetes-sigs/gateway-api) *(`gateway-api.sigs.k8s.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** official Kubernetes SIG-Network routing and load-balancing APIs (`api/`, `apis/`, `apisx/`, `applyconfiguration/`, `config/`, `conformance/`, `examples/`, `geps/`, `gwctl/`, `hack/`, `pkg/`, `roles/`, `site/`, `tests/`, `tools/`, `wasm/`, `go.work`, `go.mod`, `go.sum`, `Makefile`, `AI-POLICY.md`, `CHANGELOG.md`, `CONTRIBUTING.md`, `OWNERS`, `OWNERS_ALIASES`, `README.md`, `RELEASE.md`, `RELEASE_MANAGEMENT.md`, `SECURITY_CONTACTS`, `code-of-conduct.md`, `crd-ref-docs.yaml`, `crdify.yaml`, `netlify.toml`, `.custom-gcl.yml`, `.golangci-kal.yml`, `.golangci.yml`, `.openvex/`, `.yamllint.yaml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kubernetes Gateway API** (`kubernetes-sigs/gateway-api`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/gateway-api` | SPDX `Apache-2.0` | release `v1.7.1` | stars `3,098` | pushed `2026-12-25` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `gwctl/` inspection CLI alongside CRD `config/`, `roles/`, and `conformance/` suites. |
| **TUI** | None | Headless Kubernetes API specification, CRDs, and CLI tooling only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | API specification and CRD repo; no bundled IDE extension. |
| **Web** | None | Documentation hosted at `gateway-api.sigs.k8s.io` (`site/`, `netlify.toml`). |
| **Mobile** | None | Kubernetes networking API standard only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,098` stars, `844` forks, and `122` open issues on `kubernetes-sigs/gateway-api` (`main` branch).
* **Verified dual-track releases:** `v1.7.1` (`2026-12-18`), `v1.7.0` (`2026-10-29`), `v1.7.0-rc.3` (`2026-10-23`, pre-release), `v1.6.3` (`2026-10-06`), and `v1.6.2` (`2026-09-03`), pushed `2026-12-25`.
* **Security & VEX metadata:** Root ships `SECURITY_CONTACTS` and `.openvex/` (no root `SECURITY.md` observed).
* **CRD compatibility tooling:** Tracks `crdify.yaml`, `crd-ref-docs.yaml`, `applyconfiguration/`, `wasm/`, and `go.work`.

---

## Core Concepts and Technical Mechanisms

* **Role-oriented routing APIs (`api/`, `apis/`, `apisx/`, `roles/`):** Replaces monolithic Ingress annotations with structured `GatewayClass`, `Gateway`, and route resources separated by team role.
* **Conformance suite (`conformance/`, `tests/`):** Provides vendor-neutral verification tests confirming that controllers like `Envoy Gateway`, `Contour`, or `Cilium` implement the spec faithfully.
* **Enhancement proposals (`geps/`):** Documents every API addition and graduation path openly under SIG-Network governance.
* **Inspection CLI (`gwctl/`):** Helps platform engineers and developers debug cross-namespace routes, policies, and gateway attachments cleanly.
* **CRD compatibility gating (`crdify.yaml`, `crd-ref-docs.yaml`):** Checks API diff safety automatically before shipping new CRD releases.
* **Wasm & experimental tracks (`wasm/`, `apisx/`):** Explores extensible filters and next-generation experimental routing features without destabilizing GA resources.
* **OpenVEX vulnerability tracking (`.openvex/`, `SECURITY_CONTACTS`):** Publishes machine-readable vulnerability exploitability statements in-tree.
* **Dual-branch maintenance (`v1.7.1`, `v1.6.3`):** Keeps both current and previous stable minors patched through late `2026`.
* **Multi-module workspace (`go.work`, `go.mod`, `applyconfiguration/`):** Separates API types, client helpers, and tooling cleanly.
* **Governance & AI policy (`OWNERS`, `OWNERS_ALIASES`, `AI-POLICY.md`, `RELEASE_MANAGEMENT.md`):** Follows official `kubernetes-sigs` stewardship rules.
* **Why Sharbh uses it as Interop:** Sharbh uses pure-Rust HTTP/3 and transport layers locally, and classifies **`Apache-2.0`** `Kubernetes Gateway API` strictly as the standard remote cluster ingress-API **`Interop`** specification (`ADR-0008`).

```mermaid
flowchart LR
    Spec["Gateway API CRDs (v1.7.1)"] --> Impl["Envoy Gateway / Cilium / APISIX"]
    CLI["gwctl/ & conformance/"] --> Spec
    GEP["geps/ & crdify.yaml"] --> Spec
    Routes["HTTPRoute / GRPCRoute (roles/)"] --> Impl
    Sharbh["Sharbh / srx-verify (Ingress API Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v1.7.1` (`2026-12-18`, pushed `2026-12-25`, `3,098` stars, `Apache-2.0`):** Fresh patch following `v1.7.0` (`2026-10-29`) and `v1.6.3` (`2026-10-06`).
* **Strong SIG-Network velocity:** Active `v1.6.x` and `v1.7.x` tracks with RC gates (`v1.7.0-rc.3`) and `844` forks.
* **Balanced backlog (`122` open issues):** Manageable spec-level volume given multi-vendor adoption across nearly all ingress and mesh controllers.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/` standard vs. experimental CRDs, `roles/`, `conformance/`, `crdify.yaml`, `.openvex/`, and `go.work`.
* **Security scope:** Separate infrastructure `Gateway` write RBAC from app-team `HTTPRoute` RBAC (`roles/`), avoid enabling experimental `apisx/` channels unintentionally in production, match CRD version (`v1.7.1`) strictly to your controller's supported matrix, and route disclosures via `SECURITY_CONTACTS`.
* **Keybindings:** None; Kubernetes API specification, CRDs, and `gwctl/` CLI.

---

## Developer Workflow Analysis

1. **Match controller matrix:** Confirm target controller (`Envoy Gateway`, `Contour`, `Cilium`, or `APISIX`) supports `v1.7.1` CRDs.
2. **Choose standard channel:** Install standard-channel CRDs from `config/` (avoid experimental channels unless explicitly needed).
3. **Run conformance checks:** Verify cluster routing behavior against `conformance/` and debug routes via `gwctl/`.
4. **Archive API receipts:** Record pinned `v1.7.1` CRD tags, channel choices, and RBAC `roles/` inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,098` stars, `844` forks, and `122` open issues on `kubernetes-sigs/gateway-api` (`Apache-2.0`).
* **Controller routing latency:** Implementation-dependent (`Unmeasured` inside Sharbh; this repo holds the API spec and conformance suite).
* **Daemon RSS:** N/A (specification, CRDs, and `gwctl/` CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY_CONTACTS`, `.openvex/`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented). Also note no root `SECURITY.md` appeared alongside `SECURITY_CONTACTS`.
* **Cross-namespace route hijacking:** Overly permissive `ReferenceGrant` or `allowedRoutes` lets untrusted namespaces bind routes onto shared gateways.
* **CRD version collision:** Installing two different controllers that ship mismatched Gateway API CRD bundles can break cluster upgrades.
* **Experimental API drift:** `apisx/` and experimental-channel resources change faster than standard-channel GA types.

---

## Architectural Trade-offs and Limitations

* **Portable role-based spec vs. controller coupling:** Eliminates vendor-specific Ingress annotations, while relying on external implementations (`Envoy Gateway`, `Cilium`, `Contour`) for actual packet handling.
* **Standard vs. experimental channels:** Preserves stability on GA types while gating emerging capabilities behind explicit channel opt-in.
* **External `Interop` vs. embedded runtime:** Sharbh keeps Kubernetes routing specs strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official SIG **`Apache-2.0`** standard (`v1.7.1`, `3,098` stars). | Requires external controller to execute traffic routing. |
| `conformance/`, `gwctl/`, `crdify.yaml`, `.openvex/`. | No root `SECURITY.md` (uses `SECURITY_CONTACTS`). |

| Opportunities | Threats |
| :--- | :--- |
| Unifies ingress and mesh APIs across CNCF vendors. | Divergent controller extensions reintroduce portability gaps. |
| Role-based `roles/` model improves multi-team security. | Dual-controller CRD version collisions trip upgrades. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kubernetes Gateway API` as the canonical remote ingress-API **`Interop`** specification beside `Envoy Gateway`, `Contour`, and `APISIX` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Gateway API (`v1.7.1`) | Envoy Gateway (Peer) | Contour (Peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CRDs + `gwctl/`) | Go + Envoy | Go + Envoy | Pure Rust (`srx-verify`) |
| Primary focus | Routing API spec | Gateway controller | Ingress controller | Local-first ADE |
| Idle RAM / footprint | N/A (spec + CLI) | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS standard; teams fund whichever conforming controller they deploy and CRD lifecycle governance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants vendor-neutral `GatewayClass` and `roles/` APIs separating infra operators from app developers.
* **Developer:** Wants portable `HTTPRoute`/`GRPCRoute` manifests without learning vendor Ingress annotations.
* **Operator / security engineer:** Wants `conformance/` verification, `crdify.yaml` diff checks, and `.openvex/` transparency.
* **Switching costs and lock-in:** Very low — designed explicitly so teams can swap conforming controllers without rewriting app routes.

---

## STRIDE Threat Model

| Category | Risk in Gateway API (`v1.7.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthorized route binds shared hostname | Restrict `allowedRoutes` and `ReferenceGrant` |
| **Tampering** | Conflicting controller overwrites CRDs | Own CRD lifecycle centrally in GitOps |
| **Repudiation** | Unclear route owner in shared cluster | Separate `roles/` RBAC and audit CR writes |
| **Information Disclosure** | Route attaches cross-NS TLS secret | Enforce explicit `ReferenceGrant` approvals |
| **Denial of Service** | Unbounded route attach exhausts proxy | Apply namespace quotas on route objects |
| **Elevation of Privilege** | App team modifies infra `GatewayClass` | Gate `GatewayClass`/`Gateway` to platform admins |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Cross-NS CRD collision | High | Medium | Broken cluster routing API | GitOps diff / `crdify` | Consolidate to one pinned `v1.7.1` bundle |
| Over-broad `ReferenceGrant` | High | Medium | Unintended secret/route link | RBAC & policy audit | Narrow grant scope to explicit object |
| Controller lag behind `v1.7.1` | Medium | Medium | Unsupported route fields | `conformance/` check | Pin CRDs to controller's supported tag |
| Experimental channel drift | Low | Medium | API breaks on upgrade | Channel audit | Standardize prod on standard channel |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineering teams and ingress/mesh vendors standardizing Kubernetes routing APIs. |
| **Positioning & Messaging** | Markets the official next-generation replacement for Kubernetes Ingress (`gateway-api.sigs.k8s.io`). |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/gateway-api` (`3,098` stars) and bundled across major controllers. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS standard (`$0`); zero vendor lock-in. |
| **Sales Motion & Adoption Loop** | Adopted natively as Ingress reaches end-of-evolution across modern K8s stacks. |
| **Ecosystem, Partnerships & Moats** | Official SIG-Network backing, `conformance/` badge program, and `844` forks. |
| **Retention, Expansion & Risks** | Controller-specific policy extensions can erode strict cross-vendor portability. |

### Sharbh Counter-GTM Playbook

* **Zero local controller bloat:** Keep Sharbh laptops free of ingress controllers while validating manifests remotely.
* **Clean remote `Interop`:** Record pinned `v1.7.1` CRD channel choices and `ReferenceGrant` audits in `srx-verify` (`ADR-0008`).
* **Disclosure candor:** Note `SECURITY_CONTACTS` + `.openvex/` and absent root `SECURITY.md` clearly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kubernetes Gateway API Effective Today

* Provides the official SIG-Network **`Apache-2.0`** routing specification (`v1.7.1`, `3,098` stars) with `conformance/`, `gwctl/`, `crdify.yaml`, `.openvex/`, and `roles/`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Uses Gateway API strictly as an external cluster specification beside conforming controllers (`ADR-0008`).
* **Governance receipts:** Tracks pinned CRD channels, `ReferenceGrant` scopes, and conformance runs in `srx-verify`.
* **Peer alignment:** Sits beside `Envoy Gateway`, `Contour`, `APISIX`, and `kgateway` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Letting multiple controllers install conflicting Gateway API CRD bundles.
* Granting wildcard `ReferenceGrant` permissions across untrusted namespaces.
* Running experimental `apisx/` resources in production without explicit opt-in.

---

## Primary Sources

* [kubernetes-sigs/gateway-api Repository (Apache-2.0)](https://github.com/kubernetes-sigs/gateway-api)
* [Kubernetes Gateway API Documentation](https://gateway-api.sigs.k8s.io)
* [Gateway API `v1.7.1` Release Notes](https://github.com/kubernetes-sigs/gateway-api/releases/tag/v1.7.1)
* [Gateway API `LICENSE` (Apache-2.0)](https://github.com/kubernetes-sigs/gateway-api/blob/main/LICENSE)
* [Gateway API `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/gateway-api/blob/main/SECURITY_CONTACTS)

---

## Cross-References

* [Envoy Gateway Dossier](../envoy-gateway/README.md)
* [Contour Dossier](../contour/README.md)
* [APISIX Dossier](../apisix/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
