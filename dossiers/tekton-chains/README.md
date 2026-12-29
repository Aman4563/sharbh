# Tekton Chains

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [tektoncd/chains](https://github.com/tektoncd/chains)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`module github.com/tektoncd/chains`, `go 1.27.4`) Kubernetes supply-chain security controller signing Tekton TaskRuns and PipelineRuns into SLSA/in-toto attestations (`cmd/`, `config/`, `docs/`, `internal/`, `pkg/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Tekton Chains** (`tektoncd/chains`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `tektoncd/chains` | SPDX `Apache-2.0` | release `v0.30.4` | stars `279` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Kubernetes controller binary (`cmd/`) and release YAML (`config/`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Repository `docs/` only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `279` stars, `171` forks, `58` open issues, and `36` open PRs on `tektoncd/chains` (`main` branch, HEAD `24d304d2f6` committed `2026-12-24`, pushed `2026-12-28`).
* **Verified releases:** Latest **`v0.30.4`** (`2026-12-24`), alongside `v0.29.13` (`2026-12-17`), `v0.30.3` (`2026-12-17`), `v0.29.12` (`2026-12-14`), and major `v0.30.0` (`2026-11-05`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; note **no root `SECURITY.md`** is present (handled via parent Tekton org).
* **Companion dossier:** Supply-chain signing companion to [tekton](../tekton/README.md).

---

## Core Concepts and Technical Mechanisms

* **Out-of-band CI observation (`cmd/`, `internal/`):** Watches completed Tekton `TaskRun` and `PipelineRun` objects via Kubernetes APIs so workload build steps never touch signing private keys.
* **SLSA & in-toto provenance generation (`pkg/`):** Emits signed provenance attestations capturing build inputs, parameters, and output artifact digests.
* **Declarative Kubernetes install (`config/`, `release.yaml`):** Ships versioned `release.yaml` manifests via `infra.tekton.dev` for repeatable cluster deployment (`v0.30.0`–`v0.30.4`).
* **Dual-branch patch cadence (`v0.30.4` & `v0.29.13`):** Publishes rapid security/maintenance patches simultaneously across `v0.29` and `v0.30` release lines.
* **Current Go toolchain (`go 1.27.4`):** Keeps stdlib security updates current across controller container builds.
* **Zero-trust key isolation:** Separates build execution namespaces from Chains signing keys, reducing supply-chain blast radius if a build container is compromised.
* **Multiple attestation storage targets:** Supports publishing signatures and attestations to OCI registries, transparency logs, or Tekton status annotations.
* **Repository docs & examples (`docs/`, `examples/`):** Bundles version-pinned guides matching each release tag (`v0.30.0/docs`, `v0.30.0/examples`).
* **Ecosystem alignment:** Pairs naturally with `tekton`, `cosign`, `rekor`, and `policy-controller` admission gates.
* **Governance note:** Maintains `171` forks under Tekton/CDF stewardship while lacking a root `SECURITY.md`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `Tekton Chains` strictly as an optional external Kubernetes CI-signing **`Interop`** controller (`ADR-0008`).

```mermaid
flowchart LR
    Run["Tekton TaskRun / PipelineRun"] --> Chains["tekton-chains (v0.30.4)"]
    Chains -->|"Isolated Signing Key"| Attest["SLSA / in-toto Attestation"]
    Attest --> Reg["OCI Registry / Transparency Log"]
    Sharbh["Sharbh / srx-verify (Signing Interop)"] --> Attest
```

---

## Release Notes and Feature Evolution

* **`v0.30.4` (`2026-12-24`, `main` `24d304d2f6`, pushed `2026-12-28`, `279` stars, `Apache-2.0`):** Latest patch on the `v0.30` release line following `v0.30.3` (`2026-12-17`).
* **`v0.29.13` (`2026-12-17`) & `v0.29.12` (`2026-12-14`):** Parallel maintenance patches on the `v0.29` branch.
* **`v0.30.0` (`2026-11-05`):** Minor feature milestone published with `infra.tekton.dev` `release.yaml`, docs, and examples.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/` Kubernetes manifests, `chains-config` ConfigMap, signing secret/KMS URIs, and `infra.tekton.dev` `release.yaml`.
* **Version matching:** Match `tekton-chains` **`v0.30.4`** cleanly against supported Tekton Pipelines minor versions.
* **Trust scope:** Chains holds signing keys for cluster-wide build provenance; isolate its namespace, restrict `chains-config` write RBAC, and prefer KMS/OIDC signing over static keys.
* **Keybindings:** None; Kubernetes controller.

---

## Developer Workflow Analysis

1. **Install controller:** Apply `tekton-chains` **`v0.30.4`** pinned manifests beside Tekton Pipelines.
2. **Configure signer:** Bind KMS or isolated key secrets inside the Chains namespace (never inside build task namespaces).
3. **Run pipelines:** Trigger Tekton runs producing immutable OCI digests that Chains signs automatically out-of-band.
4. **Archive receipts:** Verify signed SLSA/in-toto attestations via `policy-controller` and store digests in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `279` stars, `171` forks, `58` open issues, and `36` open PRs on `tektoncd/chains` (`Apache-2.0`).
* **Signing latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go controller Deployment).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `tektoncd/chains`.
* **Strong architectural isolation:** Observing `TaskRun`/`PipelineRun` state out-of-band prevents compromised build steps from stealing signing private keys.
* **Missing root `SECURITY.md`:** Relies on parent Tekton org policies rather than a root `SECURITY.md`.
* **Tekton-only scope:** Delivers automated signing strictly inside Tekton clusters, not GitHub Actions or local builds.

---

## Architectural Trade-offs and Limitations

* **Out-of-band signing vs. Tekton coupling:** Cleanly isolates keys from build steps, yet couples provenance generation to Tekton CRD schemas and cluster operations.
* **Fast patch volume:** Frequent `v0.29.x` / `v0.30.x` point releases require automated GitOps bumps to stay current.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `go 1.27.4`, `0` GHSAs. | Coupled strictly to Tekton Pipelines. |
| Out-of-band key isolation; fast patches. | No root `SECURITY.md`; `58` open issues. |

| Opportunities | Threats |
| :--- | :--- |
| Zero-trust SLSA provenance on K8s CI. | Misconfigured `chains-config` RBAC. |
| Clean pairing with `policy-controller`. | Shift toward GitHub Actions / Dagger CI. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Tekton Chains` strictly as an optional external Kubernetes CI-signing **`Interop`** controller paired with `tekton` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Tekton Chains (`v0.30.4`) | Chainloop (`v1.143.0`) | regclient (`v0.12.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.4`) | Go (`go 1.27.5`) | Go (`go 1.26.0`) | Pure Rust |
| Primary role | Tekton SLSA signer | Supply-chain control plane | OCI registry CLI/mirror | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; low incremental overhead on existing Tekton clusters (adds KMS signing and registry storage).

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Automates SLSA/in-toto signing for every Tekton build without giving tasks access to signing keys.
* **SRE / operator:** Maintains dual-branch patch parity (`v0.30.4` / `v0.29.13`) and KMS signer availability.
* **Developer:** Receives signed provenance attestations automatically without altering `Task` YAML scripts.
* **Switching costs and lock-in:** Low-to-moderate — emitted SLSA/in-toto attestations stay standard across verifiers, yet integration depends on Tekton Pipelines; churn triggers include migrating CI off Tekton or adopting central hubs like Chainloop.

---

## STRIDE Threat Model

| Category | Risk in Tekton Chains (`v0.30.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged `TaskRun` status before sign | Restrict `TaskRun` status write RBAC |
| **Tampering** | Unauthorized `chains-config` edit | Lock Chains namespace RBAC strictly |
| **Repudiation** | Missing transparency log publication | Publish to Rekor & archive in `srx-verify` |
| **Information Disclosure** | Signing key exposed in build pods | Keep keys strictly inside Chains namespace |
| **Denial of Service** | Heavy backlog delays attestation | Scale controller & monitor reconcile lag |
| **Elevation of Privilege** | Over-scoped KMS IAM role | Scope KMS role to sign-only on target key |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| KMS outage halts signing | Medium | Low | Blocked admission downstream | Signing error metric | Restore KMS access & reconcile backlog |
| Mutable tag instead of digest | High | Medium | Ambiguous signed artifact | Policy admission reject | Emit immutable SHA256 results from Tasks |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vulnerability routing | Repo hygiene check | Track Tekton org advisories |
| `chains` / `pipelines` version skew | Medium | Low | Missed result fields | Pre-upgrade matrix check | Align `v0.30.4` with Tekton minor |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise Kubernetes platform teams running Tekton Pipelines for CI/CD. |
| **Positioning & Messaging** | Out-of-band supply-chain signing controller generating SLSA/in-toto provenance for Tekton. |
| **Distribution & Acquisition Channels** | Distributed via `tektoncd/chains` (`279` stars), `infra.tekton.dev`, and CDF Tekton releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-governed Continuous Delivery Foundation project. |
| **Sales Motion & Adoption Loop** | Installed directly alongside Tekton Pipelines for compliance mandates. |
| **Ecosystem, Partnerships & Moats** | Tight Tekton integration, out-of-band key isolation, and rapid `v0.29`/`v0.30` patching. |
| **Retention, Expansion & Risks** | Tied strictly to Tekton Pipelines adoption; lacks root `SECURITY.md`. |

### Sharbh Counter-GTM Playbook

* **Mirror out-of-band secret isolation:** Sharbh applies the exact same principle locally — child agent processes never read signing keys or API secrets.
* **External `Interop`:** Keep Tekton controllers out-of-process and archive attestations in `srx-verify` (`ADR-0008`).
* **Peer alignment:** Sits beside `tekton`, `chainloop`, and `policy-controller`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Tekton Chains Effective Today

* Dependable **`Apache-2.0`** Tekton SLSA/in-toto signing controller (`279` stars, `171` forks, `v0.30.4`, pushed `2026-12-28`) built on `go 1.27.4` with out-of-band key isolation, rapid dual-branch patching (`v0.30.4` / `v0.29.13`), and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External CI-signing `Interop`:** Keeps Kubernetes controllers strictly out-of-process (`ADR-0008`).
* **Shared architectural principle:** Sharbh isolates secrets outside child processes locally just as Chains isolates signing keys outside build pods.
* **Peer alignment:** Complements `tekton`, `chainloop`, and `regclient`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on mutable image tags instead of immutable digests in attestation results.
* Missing root `SECURITY.md` disclosure policy on signing controllers.
* Coupling local signing workflows to cluster-only Tekton CRDs.

---

## Primary Sources

* [tektoncd/chains Repository (Apache-2.0)](https://github.com/tektoncd/chains)
* [Tekton Chains `v0.30.4` Release](https://github.com/tektoncd/chains/releases/tag/v0.30.4)
* [Tekton Chains `v0.30.0` Release Notes](https://github.com/tektoncd/chains/releases/tag/v0.30.0)

---

## Cross-References

* [Tekton Pipelines Dossier](../tekton/README.md)
* [Chainloop Dossier](../chainloop/README.md)
* [regclient Dossier](../regclient/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
