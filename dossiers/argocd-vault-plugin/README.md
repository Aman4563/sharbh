# Argo CD Vault Plugin

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [argoproj-labs/argocd-vault-plugin](https://github.com/argoproj-labs/argocd-vault-plugin) | [Argo CD Vault Plugin Docs](https://argocd-vault-plugin.readthedocs.io)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Argo CD Config Management Plugin for secret injection (`cmd/`, `pkg/`, `assets/`, `docs/`, `examples/`, `fixtures/`, `manifests/`, `version/`, `main.go`, `Dockerfile`, `Makefile`, `mkdocs.yml`, `.goreleaser.yaml`, `SECURITY.md`, `USERS.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Argo CD Vault Plugin** (`argoproj-labs/argocd-vault-plugin`, alias `IBM/argocd-vault-plugin`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `argoproj-labs/argocd-vault-plugin` | SPDX `Apache-2.0` | release `v1.18.1` | stars `978` | pushed `2024-12-18` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `argocd-vault-plugin` Go binary (`main.go`, `cmd/`, `pkg/`) invoked by Argo CD repo-server CMP sidecars. |
| **TUI** | None | Non-interactive secret-substitution plugin CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Argo CD plugin; no bundled IDE extension. |
| **Web** | None | Docs hosted at `argocd-vault-plugin.readthedocs.io` (`docs/`, `mkdocs.yml`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `978` stars, `218` forks, and **`117` open issues** on `argoproj-labs/argocd-vault-plugin` (`main` branch; former alias `IBM/argocd-vault-plugin`).
* **Verified releases:** `v1.18.1` (`2024-06-07`), `v1.18.0` (`2024-05-28`), `v1.17.0` (`2023-11-12`), `v1.16.1` (`2023-08-17`), and `v1.16.0` (`2023-08-01`), pushed **`2024-12-18`**.
* **Maintenance cadence warning:** **~30-month release tag gap since `v1.18.1` (`2024-06-07`), ~24-month push gap since `2024-12-18`, and `117` open issues**.
* **Build & governance files:** Ships `cmd/`, `pkg/`, `assets/`, `docs/`, `examples/`, `fixtures/`, `manifests/`, `version/`, `main.go`, `Dockerfile`, `Makefile`, `mkdocs.yml`, `.goreleaser.yaml`, `SECURITY.md`, and `USERS.md`.
* **Security reporting note:** Root **`SECURITY.md` present**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Secret-replacement CLI (`main.go`, `cmd/`, `pkg/`):** Reads rendered Kubernetes YAML manifests and substitutes placeholder tokens using external secret managers before Argo CD applies them.
* **Multi-backend adapters (`pkg/`):** Supports HashiCorp Vault, cloud secret stores, and AWS/GCP/Azure integrations configured through environment variables or secret refs.
* **Manifest & CMP templates (`manifests/`, `examples/`):** Demonstrates sidecar Config Management Plugin wiring inside `argocd` repo-server pods.
* **Test fixtures (`fixtures/`):** Stores sample YAML manifests and secret substitution cases for regression validation.
* **Packaging & docs (`Dockerfile`, `.goreleaser.yaml`, `mkdocs.yml`, `docs/`, `assets/`):** Builds release binaries and Read the Docs guides.
* **Legacy alias redirect (`IBM/argocd-vault-plugin`):** Redirects to `argoproj-labs/argocd-vault-plugin` on GitHub.
* **Adoption list (`USERS.md`, `SECURITY.md`):** Records historic community adopters and vulnerability disclosure policy.
* **Severe staleness warning (`v1.18.1`, pushed `2024-12-18`):** Roughly `30` months without a tagged release and `24` months without any repository push as of `2026-12-28`.
* **Heavy unresolved queue (`117` open issues across `978` stars):** Signals unaddressed maintenance backlog compared to active `external-secrets` operator workflows.
* **Complements `argocd`, `argocd-autopilot`, `vault`, & `external-secrets`:** Historical GitOps secret pattern superseded in many teams by `external-secrets`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Argo CD Vault Plugin` strictly as an optional legacy **`Interop`** plugin with strong freshness warnings (`ADR-0008`).

```mermaid
flowchart LR
    Repo["Git Manifest Placeholders"] --> AVP["argocd-vault-plugin (v1.18.1)"]
    Vault["vault or Secret Store"] --> AVP
    AVP --> Argo["argocd Repo Server CMP"]
    ESO["external-secrets Alternative"] -.-> Vault
    Sharbh["Sharbh / srx-verify (Legacy Interop)"] --> AVP
```

---

## Release Notes and Feature Evolution

* **`v1.18.1` (`2024-06-07`, pushed `2024-12-18`, `978` stars, `Apache-2.0`):** Latest release after `v1.18.0` (`2024-05-28`), `v1.17.0` (`2023-11-12`), `v1.16.1` (`2023-08-17`), and `v1.16.0` (`2023-08-01`).
* **Inactive maintenance window:** **~30-month release tag gap** and **~24-month push gap** as of `2026-12-28`, with `117` open issues unresolved.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `argocd-vault-plugin` CLI flags, backend auth environment variables, `manifests/` CMP sidecar specs, and `examples/`.
* **Security scope:** Plan migration toward actively maintained `external-secrets` for new clusters; if pinned at **`v1.18.1`**, scan Go dependencies rigorously, isolate CMP sidecar network access, restrict secret read scopes tightly, and follow root **`SECURITY.md`**.
* **Keybindings:** None; non-interactive plugin CLI.

---

## Developer Workflow Analysis

1. **Audit staleness first:** Flag the ~`30`-month release gap and ~`24`-month push gap during architecture review.
2. **Evaluate `external-secrets`:** Prefer CRD-based secret syncing over repo-server CMP secret injection for new stacks.
3. **Isolate legacy CMP sidecar (`v1.18.1`):** Mount scoped read-only Vault tokens if keeping legacy manifests temporarily.
4. **Archive receipts:** Record `v1.18.1` digests and dependency scan reports inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `978` stars, `218` forks, and **`117` open issues** on `argoproj-labs/argocd-vault-plugin` (`Apache-2.0`).
* **Substitution latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (Argo CD CMP sidecar Go CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `argoproj-labs/argocd-vault-plugin`.
* **Root `SECURITY.md` present:** Formal disclosure policy exists, though repository activity halted `2024-12-18`.
* **High staleness & dependency risk:** **~30-month release tag gap, ~24-month push gap, and `117` open issues** mean `v1.18.1` ships unrefreshed Go and cloud SDK dependencies.
* **Argo CD repo-server blast radius:** Running secret-reading plugins inside shared repo-server pods exposes Vault credentials to rendered manifest bugs or multi-tenant template misuse.

---

## Architectural Trade-offs and Limitations

* **CMP plugin `argocd-vault-plugin` vs. `external-secrets`:** Avoids extra cluster CRDs when substituting values at render time, trading stale upstream maintenance (`v1.18.1`) and centralized secret credentials inside Argo CD.
* **Go CLI vs. pure Rust:** Legacy Argo Labs plugin, kept strictly outside Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps GitOps secret plugins out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `978` stars, `SECURITY.md`. | **~30m tag gap & ~24m push gap** (`2024-12-18`). |
| Multi-backend substitution, zero advisories. | **`117` open issues**; broad repo-server secret scope. |

| Opportunities | Threats |
| :--- | :--- |
| Clear legacy migration baseline to `external-secrets`. | Stale Go/cloud SDKs accumulate unpatched CVEs. |
| Alias `IBM/argocd-vault-plugin` tracked cleanly. | Multi-tenant Argo CD template secret leaks. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Argo CD Vault Plugin` strictly as an optional legacy **`Interop`** reference while recommending active `external-secrets` for new deployments (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | argocd-vault-plugin (`v1.18.1`) | external-secrets | vault | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | Source-available (`BSL`) | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CMP Plugin) | Go (Operator) | Go (Server) | Pure Rust (`srx-verify`) |
| Primary role | Render-time inject | CRD secret sync | Secret store | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams incur high maintenance/patching debt running a `24`-month-stale secret injector (`v1.18.1`).

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Maintains legacy Argo CD CMP secret injection pipelines while planning migration to `external-secrets` (`v1.18.1`).
* **SRE / operator:** Isolates secret-manager credentials inside repo-server sidecars and monitors unpatched dependency scans.
* **Developer:** References secret placeholders in Git manifests without committing plaintext secrets.
* **Switching costs and lock-in:** Moderate — migrating `<path:...>` placeholders to `ExternalSecret` CRDs requires manifest refactors.

---

## STRIDE Threat Model

| Category | Risk in argocd-vault-plugin (`v1.18.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue backend impersonates secret store | Enforce TLS & pinned CA bundles |
| **Tampering** | Stale binary deps alter rendered YAML | Scan SBOM & migrate to `external-secrets` |
| **Repudiation** | Missing audit of secret fetches | Record `v1.18.1` digests inside `srx-verify` |
| **Information Disclosure** | Multi-tenant app reads wrong secret path | Scope Vault policies per project/namespace |
| **Denial of Service** | Secret backend outage blocks Argo sync | Cache secrets via `external-secrets` CRDs |
| **Elevation of Privilege** | Repo-server holds cluster-wide secrets | Isolate CMP sidecars with minimal tokens |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched dep CVE (`v1.18.1`) | High | High | Secret-injector compromise | SBOM / vuln scan | Migrate to active `external-secrets` |
| Cross-tenant secret read | Critical | Medium | Credential disclosure | Vault audit log | Split CMP instances & narrow policies |
| Argo CD upgrade break | High | Medium | Broken manifest renders | Staging sync error | Upgrade pattern to `ExternalSecret` |
| Abandoned backlog (`117`) | Medium | High | Unfixed runtime bugs | Push-age audit | Freeze use & schedule deprecation |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Legacy Argo CD teams using CMP plugins to inject Vault or cloud secrets during GitOps renders. |
| **Positioning & Messaging** | Argo CD plugin replacing placeholder tokens inside manifests from external secret stores. |
| **Distribution & Acquisition Channels** | Distributed via `argoproj-labs/argocd-vault-plugin` (`978` stars) and Read the Docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Argo Labs community project. |
| **Sales Motion & Adoption Loop** | Historic pull-through from early `argocd` + `vault` adopters. |
| **Ecosystem, Partnerships & Moats** | `argoproj-labs` origin (`IBM/argocd-vault-plugin`), `USERS.md`, zero advisories. |
| **Retention, Expansion & Risks** | **~30m tag gap, ~24m push gap**, `117` open issues, and displacement by `external-secrets`. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave secret plugins external.
* **Freshness-first `Interop`:** Flag **`v1.18.1`** staleness (`2024-12-18`) explicitly inside `srx-verify` (`ADR-0008`).
* **Never put secrets in child processes:** Sharbh itself keeps secrets outside agent/tool child processes by design.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Argo CD Vault Plugin Effective Today

* Provides a recognizable **`Apache-2.0`** legacy Argo CD secret-injection plugin (`v1.18.1`, `978` stars, `218` forks) with `SECURITY.md` and zero published advisories, while carrying a ~`30`-month release gap, ~`24`-month push gap, and `117` open issues.

### 2. How Sharbh Outperforms or Uses It

* **Scoped legacy `Interop`:** Keeps Go CMP plugins strictly out-of-process (`ADR-0008`).
* **Staleness receipts:** Flags `v1.18.1` age and tracks SBOM findings inside `srx-verify`.
* **Peer alignment:** Sits beside `argocd`, `argocd-autopilot`, `vault`, and `external-secrets`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Running `24`-month-stale binaries with broad secret-store access inside shared repo servers.
* Mixing tenant manifests and secret-manager credentials in the same rendering process.
* Embedding legacy Go secret plugins inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [argoproj-labs/argocd-vault-plugin Repository (Apache-2.0)](https://github.com/argoproj-labs/argocd-vault-plugin)
* [argocd-vault-plugin `v1.18.1` Release Notes](https://github.com/argoproj-labs/argocd-vault-plugin/releases/tag/v1.18.1)
* [argocd-vault-plugin `SECURITY.md`](https://github.com/argoproj-labs/argocd-vault-plugin/blob/main/SECURITY.md)
* [Argo CD Vault Plugin Documentation](https://argocd-vault-plugin.readthedocs.io)

---

## Cross-References

* [Argo CD Dossier](../argocd/README.md)
* [Argo CD Autopilot Dossier](../argocd-autopilot/README.md)
* [Vault Dossier](../vault/README.md)
* [External Secrets Operator Dossier](../external-secrets/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
