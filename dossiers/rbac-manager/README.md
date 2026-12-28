# RBAC Manager

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [FairwindsOps/rbac-manager](https://github.com/FairwindsOps/rbac-manager) | [Fairwinds](https://fairwinds.com)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes operator for declarative RBAC (`cmd/`, `pkg/`, `deploy/`, `docs/`, `e2e/`, `examples/`, `version/`, `DESIGN.md`, `ROADMAP.md`, `Dockerfile`, `CODEOWNERS`, `fairwinds-insights.yaml`, `.goreleaser.yml`, `renovate.json`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **RBAC Manager** (`FairwindsOps/rbac-manager`, alias `reactiveops/rbac-manager`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `FairwindsOps/rbac-manager` | SPDX `Apache-2.0` | release `v1.10.4` | stars `1681` | pushed `2026-12-24` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes operator (`cmd/`, `pkg/`); deployed via `deploy/` or Helm. |
| **TUI** | None | Headless Kubernetes RBAC controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster RBAC operator; no bundled IDE extension. |
| **Web** | None | Documentation hosted under `docs/` and `fairwinds.com`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,681` stars, `131` forks, and `8` open issues on `FairwindsOps/rbac-manager` (`master` branch; former alias `reactiveops/rbac-manager`).
* **Verified releases:** `v1.10.4` (`2026-11-25`), `v1.10.3` (`2026-11-25`), `v1.10.2` (`2026-08-10`), `v1.10.1` (`2026-08-10`), and `v1.10.0` (`2026-04-27`), pushed `2026-12-24`.
* **Build & governance files:** Ships `cmd/`, `pkg/`, `deploy/`, `docs/`, `e2e/`, `examples/`, `version/`, `DESIGN.md`, `ROADMAP.md`, `Dockerfile`, `CODEOWNERS`, `fairwinds-insights.yaml`, `.goreleaser.yml`, and `renovate.json`.
* **Security reporting note:** **No root `SECURITY.md` observed and `securityPolicyUrl: null`**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Declarative RBAC CRDs (`cmd/`, `pkg/`):** Reconciles `RBACDefinition` custom resources into Kubernetes `ServiceAccount`, `RoleBinding`, and `ClusterRoleBinding` objects.
* **Deployment manifests (`deploy/`, `examples/`):** Provides standard YAML templates and example RBAC policies for namespace selectors.
* **End-to-end cluster tests (`e2e/`):** Verifies reconciliation behavior and label-selector updates against test clusters.
* **Architecture & planning docs (`DESIGN.md`, `ROADMAP.md`, `docs/`):** Documents design assumptions and operator scope.
* **Release automation (`.goreleaser.yml`, `version/`, `Dockerfile`):** Builds versioned static Go binaries and container images.
* **Dependency & review hygiene (`CODEOWNERS`, `renovate.json`, `fairwinds-insights.yaml`):** Tracks code ownership, automated dependency PRs, and policy scans.
* **Renamed legacy alias (`reactiveops/rbac-manager`):** Redirects to `FairwindsOps/rbac-manager` in GitHub metadata.
* **Steady `v1.10.x` maintenance (`v1.10.4`, `v1.10.3`, `v1.10.2`, `v1.10.1`, `v1.10.0`):** Five patch and minor releases across seven months in `2026`.
* **Very low open backlog (`8` open issues across `1,681` stars):** Narrow feature scope with minimal drift.
* **Missing repo-local security pointer:** No root `SECURITY.md` observed and `securityPolicyUrl: null`.
* **Complements `rbac-lookup`, `polaris`, `pluto`, & `nova`:** Shares the Fairwinds Kubernetes governance toolset.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `RBAC Manager` strictly as an optional cluster RBAC **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Git["GitOps RBACDefinition YAML"] --> Op["rbac-manager Operator (v1.10.4)"]
    Op --> SA["ServiceAccounts"]
    Op --> RB["RoleBindings and ClusterRoleBindings"]
    Lookup["rbac-lookup Audit CLI"] --> RB
    Sharbh["Sharbh / srx-verify (RBAC Interop)"] --> Op
```

---

## Release Notes and Feature Evolution

* **`v1.10.4` (`2026-11-25`, pushed `2026-12-24`, `1,681` stars, `Apache-2.0`):** Latest patch release after `v1.10.3` (`2026-11-25`), `v1.10.2` (`2026-08-10`), `v1.10.1` (`2026-08-10`), and `v1.10.0` (`2026-04-27`).
* **Stable post-1.0 lifecycle:** Incremental maintenance releases with active December `2026` pushes.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `RBACDefinition` CRDs, `deploy/`, `examples/`, and `docs/`.
* **Security scope:** Limit `rbac-manager` watch namespaces and cluster-role permissions tightly, audit generated bindings with `rbac-lookup`, pin `v1.10.4` image digests, and note **no root `SECURITY.md` and `securityPolicyUrl: null`**.
* **Keybindings:** None; headless Kubernetes operator.

---

## Developer Workflow Analysis

1. **Author `RBACDefinition` manifests:** Group service accounts and label-based namespace selectors cleanly.
2. **Review diff with security owners:** Enforce `CODEOWNERS` approval on cluster-wide bindings.
3. **Audit effective access:** Verify resulting bindings with `rbac-lookup` after reconciliation.
4. **Archive receipts:** Record `v1.10.4` digests and CRD hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,681` stars, `131` forks, and `8` open issues on `FairwindsOps/rbac-manager` (`Apache-2.0`).
* **Reconciliation latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (remote in-cluster Go operator).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `FairwindsOps/rbac-manager`.
* **No root `SECURITY.md` and `securityPolicyUrl: null`:** Missing repo-level disclosure contact.
* **High privilege concentration:** An RBAC operator requires broad permissions to bind roles; a compromised CRD input can grant cluster-admin access.
* **Label-selector sprawl:** Broad namespace selectors can unexpectedly propagate elevated roles to new namespaces.

---

## Architectural Trade-offs and Limitations

* **Operator `rbac-manager` vs. static YAML:** Cuts repetitive `RoleBinding` boilerplate, introducing a high-privilege controller inside the cluster.
* **Go operator vs. pure Rust:** Native Kubernetes ecosystem runtime, kept outside Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cluster RBAC operators out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v1.10.4`, zero advisories. | No root `SECURITY.md` & `securityPolicyUrl: null`. |
| `1,681` stars, `8` open issues, `e2e/` suite. | High-privilege blast radius if CRD is tampered. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `rbac-lookup` & `polaris`. | GitOps generators reduce operator need. |
| Active pushes through `2026-12-24`. | Policy engines cover overlap with admission rules. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `RBAC Manager` strictly as an optional remote Kubernetes RBAC **`Interop`** target with PR-gated `RBACDefinition` reviews (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | rbac-manager (`v1.10.4`) | rbac-lookup (`v0.10.3`) | polaris | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Operator) | Go (CLI) | Go (CLI/Controller) | Pure Rust (`srx-verify`) |
| Primary role | Declarative RBAC | RBAC inspection | Workload auditing | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams invest in CRD review controls and periodic binding audits.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants maintainable label-driven RBAC across multi-team clusters (`v1.10.4`).
* **SRE / operator:** Wants auditable automated binding updates when new team namespaces appear.
* **Developer:** Requests scoped namespace access through declarative `RBACDefinition` PRs.
* **Switching costs and lock-in:** Low — generated resources are standard Kubernetes RBAC objects.

---

## STRIDE Threat Model

| Category | Risk in rbac-manager (`v1.10.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue namespace label triggers binding | Protect namespace labels with admission rules |
| **Tampering** | Unauthorized `RBACDefinition` edit | Enforce `CODEOWNERS` & signed GitOps PRs |
| **Repudiation** | Unrecorded binding drift | Log `v1.10.4` & CRD digests in `srx-verify` |
| **Information Disclosure** | Secret read role over-assigned | Audit effective grants via `rbac-lookup` |
| **Denial of Service** | Reconcile loop stalls on huge clusters | Pin label selectors tightly per team |
| **Elevation of Privilege** | Compromised operator grants cluster-admin | Restrict operator namespace & API scopes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Wildcard selector leak | Critical | Low | Unintended cross-ns access | `rbac-lookup` diff | Restrict selector & reconcile |
| Tampered CRD PR | Critical | Low | Privilege escalation | GitOps review alert | Revert commit & audit bindings |
| Operator pod crash | Medium | Low | Delayed RBAC updates | Readiness alert | Restart pinned `v1.10.4` pod |
| Missing `SECURITY.md` | Low | Medium | Delayed vuln contact | Policy audit | Escalate via Fairwinds org |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and security operators managing multi-tenant Kubernetes RBAC. |
| **Positioning & Messaging** | Kubernetes operator simplifying RBAC definitions with label selectors. |
| **Distribution & Acquisition Channels** | Distributed via `FairwindsOps/rbac-manager` (`1,681` stars), `deploy/`, and `.goreleaser.yml` releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Fairwinds ecosystem tool. |
| **Sales Motion & Adoption Loop** | Adopted alongside `rbac-lookup`, `polaris`, `pluto`, and `nova`. |
| **Ecosystem, Partnerships & Moats** | Mature `v1.10.4`, `8` open issues, `e2e/` coverage, zero advisories. |
| **Retention, Expansion & Risks** | Standing high-privilege operator risk and missing root `SECURITY.md`. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave RBAC operators external.
* **Verified RBAC `Interop`:** Record `v1.10.4` pins and CRD hashes in `srx-verify` (`ADR-0008`).
* **Least-privilege admission:** Guard namespace labels and `RBACDefinition` writes strictly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes RBAC Manager Effective Today

* Offers a mature **`Apache-2.0`** Kubernetes RBAC operator (`v1.10.4`, `1,681` stars, `131` forks, `8` issues) with `e2e/` tests, `DESIGN.md`, `ROADMAP.md`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go RBAC controllers strictly out-of-process (`ADR-0008`).
* **Audit receipts:** Tracks `v1.10.4` pins inside `srx-verify`.
* **Peer alignment:** Sits beside `rbac-lookup`, `polaris`, `pluto`, and `nova`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Letting unreviewed namespace labels automatically trigger elevated RBAC bindings.
* Omitting a root `SECURITY.md` or `securityPolicyUrl` on a high-privilege operator.
* Embedding Go RBAC operators inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [FairwindsOps/rbac-manager Repository (Apache-2.0)](https://github.com/FairwindsOps/rbac-manager)
* [rbac-manager `v1.10.4` Release Notes](https://github.com/FairwindsOps/rbac-manager/releases/tag/v1.10.4)
* [rbac-manager `LICENSE` (Apache-2.0)](https://github.com/FairwindsOps/rbac-manager/blob/master/LICENSE)

---

## Cross-References

* [RBAC Lookup Dossier](../rbac-lookup/README.md)
* [Polaris Dossier](../polaris/README.md)
* [Pluto Dossier](../pluto/README.md)
* [Nova Dossier](../nova/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
