# Flagger

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [fluxcd/flagger](https://github.com/fluxcd/flagger) *(`docs.flagger.app/main`, alias `weaveworks/flagger`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** progressive-delivery operator for Kubernetes (`cmd/`, `pkg/`, `charts/`, `kustomize/`, `artifacts/`, `docs/`, `hack/`, `test/`, `Dockerfile`, `Dockerfile.loadtester`, `GOVERNANCE.md`, `MAINTAINERS`, `DCO`, `CHANGELOG.md`, `.clomonitor.yml`, `.goreleaser.yml`, `.gitbook.yaml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Flagger** (`fluxcd/flagger`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fluxcd/flagger` | SPDX `Apache-2.0` | release `v1.45.0` | stars `5,454` | pushed `2026-12-08` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes operator binary (`cmd/`) managed via `charts/`, `kustomize/`, and `kubectl`. |
| **TUI** | None | Headless Kubernetes progressive-delivery operator and YAML CRD workflow only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster rollout operator; no bundled IDE extension. |
| **Web** | None | Documentation hosted at `docs.flagger.app/main` (`docs/`, `.gitbook.yaml`). |
| **Mobile** | None | Cluster progressive-delivery controller only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `5,454` stars, `814` forks, and `328` open issues on `fluxcd/flagger` (`main` branch).
* **Verified releases:** `v1.45.0` (`2026-09-01`), `v1.44.0` (`2026-07-21`), `v1.43.0` (`2026-04-21`), and `v1.42.0` (`2025-10-16`), pushed `2026-12-08`.
* **No root `SECURITY.md` observed:** Top-level tree check returned `GOVERNANCE.md`, `MAINTAINERS`, `DCO`, `CHANGELOG.md`, `.clomonitor.yml`, `.goreleaser.yml`, and `LICENSE`, with no root `SECURITY.md` visible.
* **Transferred org lineage:** Former `weaveworks/flagger` redirects cleanly to `fluxcd/flagger`.

---

## Core Concepts and Technical Mechanisms

* **Canary automation operator (`cmd/`, `pkg/`):** Automates canary, A/B, and blue-green traffic shifting with metric-driven promotion or rollback on Kubernetes.
* **Companion load-tester (`Dockerfile.loadtester`):** Packages a separate load-generation helper image used for synthetic canary verification hooks.
* **Packaging options (`charts/`, `kustomize/`, `artifacts/`):** Distributes Helm charts, Kustomize overlays, and raw release manifests for Flux-managed clusters.
* **CNCF Flux governance (`GOVERNANCE.md`, `MAINTAINERS`, `DCO`):** Uses DCO sign-off and open CNCF stewardship under the `fluxcd` organization.
* **Health auditing (`.clomonitor.yml`):** Declares repository best-practice checks tracked inside the CNCF CLOMonitor framework.
* **Automated releases (`.goreleaser.yml`, `CHANGELOG.md`):** Standardizes multi-arch Go container and binary builds cleanly.
* **Metrics integration:** Evaluates live health queries from `Prometheus` or gateway telemetry before shifting traffic weights.
* **Gateway and mesh neutrality:** Integrates with Gateway API controllers such as `Envoy Gateway` without owning the underlying data plane.
* **Test and helper tooling (`test/`, `hack/`):** Verifies controller reconciliation and canary rollback behavior across cluster test fixtures.
* **GitBook docs (`.gitbook.yaml`, `docs/`):** Maintains user reference docs for rollout policies, metric templates, and alert hooks.
* **Why Sharbh uses it as Interop:** Sharbh keeps developer laptops free of progressive-delivery operators, and treats **`Apache-2.0`** `Flagger` strictly as an optional remote Kubernetes rollout **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Flux["Flux / GitOps Release"] --> Flagger["Flagger Operator (v1.45.0)"]
    Prom["Prometheus Metrics"] --> Flagger
    Flagger --> GW["Envoy Gateway / Service Mesh"]
    AR["Argo Rollouts (Peer)"] --> GW
    Sharbh["Sharbh / srx-verify (Remote Rollout Interop)"] --> Flagger
```

---

## Release Notes and Feature Evolution

* **`v1.45.0` (`2026-09-01`, pushed `2026-12-08`, `5,454` stars, `Apache-2.0`):** Steady quarterly-ish cadence following `v1.44.0` (`2026-07-21`), `v1.43.0` (`2026-04-21`), and `v1.42.0` (`2025-10-16`).
* **Active CNCF adoption (`814` forks, `328` open issues):** Established progressive-delivery counterpart to `Argo Rollouts` under `fluxcd`.
* **Disclosure gap note:** No root `SECURITY.md` was visible in the `HEAD` tree listing; check org-level `fluxcd` security policy when filing reports.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/` Helm values, `kustomize/` overlays, `artifacts/` CRDs, `.clomonitor.yml`, and declarative rollout specs.
* **Security scope:** Restrict rollout-controller RBAC to target namespaces and approved gateway routes, authenticate metric-template endpoints (`Prometheus`), isolate `Dockerfile.loadtester` away from production data mutations, and track the missing root `SECURITY.md` explicitly.
* **Keybindings:** None; headless Kubernetes operator and GitOps YAML workflow.

---

## Developer Workflow Analysis

1. **Attach metric checks:** Define `Prometheus` error-rate and latency thresholds in Git-reviewed rollout manifests before promotion.
2. **Pair with `Flux`:** Commit image updates to Git and let `Flagger` shift `Envoy Gateway` traffic weights progressively.
3. **Verify rollback path:** Rehearse synthetic failure webhooks in staging to confirm automated rollback completes cleanly.
4. **Archive rollout receipts:** Store pinned `v1.45.0` tags and metric-template revisions inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,454` stars, `814` forks, and `328` open issues on `fluxcd/flagger` (`Apache-2.0`).
* **Canary detection lag & rollback time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Operator idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented). Also note no root `SECURITY.md` appeared in the `HEAD` tree listing.
* **Load-tester webhook risk:** Misconfigured `Dockerfile.loadtester` webhook hooks allow arbitrary command or HTTP probes if left unrestricted.
* **Broad routing RBAC:** Traffic-shifting controllers mutate live ingress/gateway routes, giving compromised policies high availability blast radius.
* **Steady ~4-month tag cadence:** Moderate release pacing (`v1.45.0` on `2026-09-01`, commits through `2026-12-08`) plus `328` open issues requires patient triage on edge integrations.

---

## Architectural Trade-offs and Limitations

* **`Flux`-aligned simplicity vs. `Argo Rollouts` breadth:** Integrates tightly into `Flux` and Gateway API stacks, whereas `Argo Rollouts` pairs natively with `Argo CD` and ships richer dashboard UX.
* **Metrics-gated safety vs. webhook complexity:** Relies on accurate `Prometheus` telemetry; blind spots let bad releases promote silently.
* **External `Interop` vs. embedded operator:** Sharbh keeps remote progressive-delivery controllers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`Apache-2.0`** CNCF operator (`5,454` stars, `814` forks). | No root `SECURITY.md` observed in repository listing. |
| Clean `Flux` and `Envoy Gateway` integration (`v1.45.0`). | `328` open issues and webhook load-tester surface. |

| Opportunities | Threats |
| :--- | :--- |
| Gateway API adoption expands portable canary rollouts. | `Argo Rollouts` captures large share of progressive-delivery mindshare. |
| `.clomonitor.yml` and `DCO` reinforce enterprise governance. | Cloud-managed rollout services simplify DIY stacks. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Flagger` as the primary `Flux`-aligned progressive-delivery **`Interop`** target beside `Argo Rollouts` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Flagger (`v1.45.0`) | Argo Rollouts (`Interop`) | Flux (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (K8s operator) | Go (K8s controller) | Go (GitOps toolkit) | Pure Rust (`srx-verify`) |
| Primary focus | Canary/A-B rollout | Canary/Blue-Green | GitOps sync | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund operator hosting, `Prometheus` metric queries, and gateway/mesh integration maintenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants automated metric-gated canary promotion across `Flux` and `Envoy Gateway` clusters without bespoke scripts.
* **SRE / operator:** Wants deterministic rollback on `Prometheus` error spikes and clear `GOVERNANCE.md` + `DCO` stewardship.
* **Developer:** Wants risky changes rolled out to small traffic slices automatically before reaching full production.
* **Switching costs and lock-in:** Moderate — canary CRDs and custom metric templates require translation to move to `Argo Rollouts`.

---

## STRIDE Threat Model

| Category | Risk in Flagger (`v1.45.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Spoofed metric endpoint fakes healthy canary | Authenticate `Prometheus` endpoints with mTLS/tokens |
| **Tampering** | Modified rollout spec disables failure checks | Require signed Git PR review for `kustomize/`/`charts/` |
| **Repudiation** | Missing record of forced canary promotion | Archive rollout events and audit logs externally |
| **Information Disclosure** | Load-tester logs leak internal auth headers | Keep test payloads synthetic and secret-free |
| **Denial of Service** | Bad canary or webhook stalls traffic shifting | Restrict `Dockerfile.loadtester` and cap timeouts |
| **Elevation of Privilege** | Over-scoped operator edits unrelated routes | Scope RBAC to designated ingress namespaces |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Broken metric query blocks rollout | Medium | Medium | Stuck canary promotion | Analysis failure alert | Fix `Prometheus` query and retry rollout |
| Silent metric blind spot | High | Low | Bad version promoted | Downstream SLO alert | Roll back deployment via `Flux` Git revert |
| Unrestricted load-tester hook | High | Low | Arbitrary cluster probes | Network/RBAC policy scan | Restrict load-tester ingress and commands |
| Missing `SECURITY.md` confusion | Low | Low | Delayed vuln report | Security review | Use org-level `fluxcd` disclosure channel |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform and SRE teams practicing GitOps with `Flux` and Gateway API meshes. |
| **Positioning & Messaging** | Markets progressive delivery for Kubernetes (`docs.flagger.app/main`). |
| **Distribution & Acquisition Channels** | Distributed via `fluxcd/flagger` (`5,454` stars), `charts/`, and `kustomize/`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); supported by CNCF `fluxcd` community. |
| **Sales Motion & Adoption Loop** | Adopted naturally alongside `Flux` GitOps rollouts after `Weaveworks` transfer. |
| **Ecosystem, Partnerships & Moats** | `814` forks, CNCF governance, `.clomonitor.yml`, and broad ingress/mesh adapters. |
| **Retention, Expansion & Risks** | `Argo Rollouts` and cloud-native progressive delivery tools compete for mindshare. |

### Sharbh Counter-GTM Playbook

* **Zero local rollout daemons:** Keep developer laptops free of Kubernetes canary controllers.
* **Clean remote `Interop`:** Record pinned `v1.45.0` tags and metric-gate checks in `srx-verify` (`ADR-0008`).
* **Disclosure clarity:** Note the absent root `SECURITY.md` explicitly while linking `fluxcd` governance.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Flagger Effective Today

* Provides mature **`Apache-2.0`** progressive delivery (`5,454` stars, `814` forks) with `v1.45.0`, `GOVERNANCE.md`, `DCO`, and tight `Flux`/`Envoy Gateway` integration.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps canary operators strictly out-of-process (`ADR-0008`).
* **Receipt tracking:** Archives rollout policy revisions and metric-check results inside `srx-verify`.
* **Complementary layering:** Pairs beside `Flux`, `Argo Rollouts`, `Envoy Gateway`, and `Prometheus` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Promoting canary releases blindly without authenticated metric gates.
* Exposing synthetic `Dockerfile.loadtester` webhook runners without strict network boundaries.
* Running cluster rollout controllers inside everyday developer workspaces.

---

## Primary Sources

* [fluxcd/flagger Repository (Apache-2.0)](https://github.com/fluxcd/flagger)
* [Flagger Official Documentation](https://docs.flagger.app/main)
* [Flagger `v1.45.0` Release Notes](https://github.com/fluxcd/flagger/releases/tag/v1.45.0)
* [Flagger `LICENSE` (Apache-2.0)](https://github.com/fluxcd/flagger/blob/main/LICENSE)
* [Flagger `GOVERNANCE.md`](https://github.com/fluxcd/flagger/blob/main/GOVERNANCE.md)

---

## Cross-References

* [Flux Dossier](../flux/README.md)
* [Argo Rollouts Dossier](../argo-rollouts/README.md)
* [Envoy Gateway Dossier](../envoy-gateway/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
