# RBAC Lookup

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [FairwindsOps/rbac-lookup](https://github.com/FairwindsOps/rbac-lookup) | [Fairwinds](https://fairwinds.com)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes RBAC inspection CLI and `kubectl` plugin (`cmd/`, `lookup/`, `docs/`, `e2e/`, `main.go`, `plugin.yaml`, `ROADMAP.md`, `CODEOWNERS`, `.goreleaser.yml`, `renovate.json`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **RBAC Lookup** (`FairwindsOps/rbac-lookup`, alias `reactiveops/rbac-lookup`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `FairwindsOps/rbac-lookup` | SPDX `Apache-2.0` | release `v0.10.3` | stars `986` | pushed `2026-12-24` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Standalone Go CLI (`main.go`, `cmd/`) and Krew `kubectl` plugin (`plugin.yaml`). |
| **TUI** | None | Tabular terminal stdout output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Read-only RBAC CLI; no bundled IDE extension. |
| **Web** | None | Documentation hosted under `docs/` and `fairwinds.com`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `986` stars, `48` forks, and `3` open issues on `FairwindsOps/rbac-lookup` (`master` branch; former alias `reactiveops/rbac-lookup`).
* **Verified releases:** `v0.10.3` (`2025-08-01`), `v0.10.2` (`2023-09-05`), `v0.10.1` (`2023-03-31`), `v0.10.0` (`2022-12-07`), and `v0.9.1` (`2022-08-17`), pushed `2026-12-24`.
* **Maintenance cadence note:** **~17-month release tag gap since `v0.10.3` (`2025-08-01`)**, though repository pushes continued through `2026-12-24`.
* **Build & governance files:** Ships `cmd/`, `lookup/`, `docs/`, `e2e/`, `main.go`, `plugin.yaml`, `ROADMAP.md`, `CODEOWNERS`, `.goreleaser.yml`, and `renovate.json`.
* **Security reporting note:** **No root `SECURITY.md` observed and `securityPolicyUrl: null`**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **CLI entrypoint (`main.go`, `cmd/`):** Queries Kubernetes `RoleBinding` and `ClusterRoleBinding` objects to resolve roles bound to users, groups, or service accounts.
* **Core resolution engine (`lookup/`):** Aggregates subject-to-role mappings across namespaces with wide and JSON/YAML output support.
* **Krew plugin manifest (`plugin.yaml`):** Integrates directly with `kubectl` as `kubectl rbac-lookup`.
* **End-to-end tests (`e2e/`):** Validates lookup accuracy against live cluster RBAC fixtures.
* **Release & dependency hygiene (`.goreleaser.yml`, `renovate.json`, `CODEOWNERS`):** Publishes cross-platform binaries and tracks dependency PRs.
* **Roadmap & docs (`ROADMAP.md`, `docs/`):** Documents supported lookup workflows and scope.
* **Renamed legacy alias (`reactiveops/rbac-lookup`):** Redirects to `FairwindsOps/rbac-lookup` on GitHub.
* **Slow release cadence (`v0.10.3` on `2025-08-01`):** Nearly `17` months since the latest tagged release despite pushes on `2026-12-24`.
* **Minimal open backlog (`3` open issues across `986` stars):** Small focused single-purpose utility.
* **Missing repo-local security pointer:** No root `SECURITY.md` observed and `securityPolicyUrl: null`.
* **Complements `rbac-manager`, `polaris`, `pluto`, & `nova`:** Read-only auditing companion inside the Fairwinds Kubernetes suite.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `RBAC Lookup` strictly as an optional read-only RBAC inspection **`Interop`** CLI (`ADR-0008`).

```mermaid
flowchart LR
    Kube["kubeconfig Read-Only Context"] --> CLI["rbac-lookup CLI (v0.10.3)"]
    CLI --> API["Kubernetes RBAC API"]
    CLI --> Out["Subject-to-Role Report"]
    Mgr["rbac-manager Operator"] --> API
    Sharbh["Sharbh / srx-verify (RBAC Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v0.10.3` (`2025-08-01`, pushed `2026-12-24`, `986` stars, `Apache-2.0`):** Latest tagged release after `v0.10.2` (`2023-09-05`), `v0.10.1` (`2023-03-31`), `v0.10.0` (`2022-12-07`), and `v0.9.1` (`2022-08-17`).
* **~17-month release tag gap:** Dependency updates landed through `2026-12-24`, while the latest GitHub tag remains `v0.10.3`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Standard `kubeconfig` context, `plugin.yaml`, and CLI flags under `cmd/`.
* **Security scope:** Run with read-only RBAC API credentials, verify release checksums from `.goreleaser.yml`, account for the **~17-month release tag gap since `v0.10.3`**, and note **no root `SECURITY.md` and `securityPolicyUrl: null`**.
* **Keybindings:** None; non-interactive CLI.

---

## Developer Workflow Analysis

1. **Install pinned binary (`v0.10.3`):** Verify binary checksum or Krew metadata before running.
2. **Audit effective subjects:** Run read-only queries after `rbac-manager` or Helm role updates.
3. **Spot overly broad bindings:** Flag unexpected `cluster-admin` grants during review.
4. **Archive receipts:** Save output snapshots and `v0.10.3` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `986` stars, `48` forks, and `3` open issues on `FairwindsOps/rbac-lookup` (`Apache-2.0`).
* **Query latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Go CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `FairwindsOps/rbac-lookup`.
* **No root `SECURITY.md` and `securityPolicyUrl: null`:** Missing repo-level disclosure policy.
* **~17-month release tag gap:** Binary users pinned to `v0.10.3` (`2025-08-01`) may miss newer Go dependency fixes merged on `master` before the next release tag.
* **Partial RBAC visibility:** Inspecting bindings requires read access to cluster RBAC objects; unprivileged users see incomplete maps.

---

## Architectural Trade-offs and Limitations

* **CLI `rbac-lookup` vs. custom `kubectl` jsonpath:** Gives clean aggregated subject reports without brittle shell pipelines, trading a slow-moving external binary (`v0.10.3`).
* **Go CLI vs. pure Rust:** Native `client-go` utility, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cluster inspection CLIs out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `3` issues, zero advisories. | **~17-month tag gap** (`v0.10.3`, `2025-08-01`). |
| Krew `plugin.yaml`, read-only audit scope. | No root `SECURITY.md` & `securityPolicyUrl: null`. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `rbac-manager` & `polaris`. | Built-in `kubectl auth can-i` suffices often. |
| Dependency commits pushed `2026-12-24`. | Stale tags leave Go deps unpatched in releases. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `RBAC Lookup` strictly as an optional read-only Kubernetes RBAC **`Interop`** CLI with checksum pins (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | rbac-lookup (`v0.10.3`) | rbac-manager (`v1.10.4`) | polaris | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI) | Go (Operator) | Go (CLI/Controller) | Pure Rust (`srx-verify`) |
| Primary role | RBAC lookup | Declarative RBAC | Workload auditing | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; monitor upstream Go rebuild cadence given the `v0.10.3` tag gap.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Quickly inspects which roles belong to a service account or group (`v0.10.3`).
* **SRE / operator:** Audits cluster-admin exposure during incident reviews or compliance checks.
* **Developer:** Confirms why a pod lacks API permissions before filing an RBAC change request.
* **Switching costs and lock-in:** None — read-only CLI over standard Kubernetes APIs.

---

## STRIDE Threat Model

| Category | Risk in rbac-lookup (`v0.10.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Pointed at untrusted kubeconfig | Verify active cluster context before queries |
| **Tampering** | Compromised release binary | Verify `.goreleaser.yml` SHA256 checksums |
| **Repudiation** | Ad-hoc audit left unlogged | Archive query snapshots inside `srx-verify` |
| **Information Disclosure** | Exports internal role topology | Restrict audit report storage permissions |
| **Denial of Service** | Large RBAC list queries API server | Scope lookups by namespace when possible |
| **Elevation of Privilege** | Over-privileged kubeconfig used | Bind strictly read-only RBAC audit context |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stale Go deps in `v0.10.3` | Medium | Medium | Local CLI vuln window | SBOM / vuln scan | Rebuild from verified HEAD if needed |
| Incomplete view | Medium | Medium | Missed risky binding | API `403` warning | Run with approved read-only audit role |
| Wrong kubeconfig | Low | Medium | Misread cluster state | Context check | Confirm target context explicitly |
| Missing `SECURITY.md` | Low | Medium | Slow disclosure path | Policy audit | Escalate via Fairwinds org |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security engineers, SREs, and developers debugging Kubernetes RBAC grants. |
| **Positioning & Messaging** | Simple CLI and `kubectl` plugin showing roles bound to any subject. |
| **Distribution & Acquisition Channels** | Distributed via `FairwindsOps/rbac-lookup` (`986` stars), Krew (`plugin.yaml`), and `.goreleaser.yml`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Fairwinds ecosystem utility. |
| **Sales Motion & Adoption Loop** | Adopted alongside `rbac-manager`, `polaris`, `pluto`, and `nova`. |
| **Ecosystem, Partnerships & Moats** | Minimal scope, `3` open issues, zero advisories. |
| **Retention, Expansion & Risks** | **~17-month release tag gap** and missing root `SECURITY.md`. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave RBAC CLIs external.
* **Verified audit `Interop`:** Record `v0.10.3` checksums and reports inside `srx-verify` (`ADR-0008`).
* **Dependency vigilance:** Flag release tag gaps when binaries lag behind `master` commits.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes RBAC Lookup Effective Today

* Provides a clean, single-purpose **`Apache-2.0`** Kubernetes RBAC lookup CLI (`v0.10.3`, `986` stars, `48` forks, `3` issues) with Krew `plugin.yaml` packaging and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go RBAC CLIs strictly out-of-process (`ADR-0008`).
* **Audit receipts:** Tracks `v0.10.3` checksums inside `srx-verify`.
* **Peer alignment:** Sits beside `rbac-manager`, `polaris`, `pluto`, and `nova`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on release tags that lag roughly `17` months behind active commits.
* Omitting a root `SECURITY.md` or `securityPolicyUrl`.
* Embedding Go Kubernetes CLIs inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [FairwindsOps/rbac-lookup Repository (Apache-2.0)](https://github.com/FairwindsOps/rbac-lookup)
* [rbac-lookup `v0.10.3` Release Notes](https://github.com/FairwindsOps/rbac-lookup/releases/tag/v0.10.3)
* [rbac-lookup `LICENSE` (Apache-2.0)](https://github.com/FairwindsOps/rbac-lookup/blob/master/LICENSE)

---

## Cross-References

* [RBAC Manager Dossier](../rbac-manager/README.md)
* [Polaris Dossier](../polaris/README.md)
* [Pluto Dossier](../pluto/README.md)
* [Nova Dossier](../nova/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
