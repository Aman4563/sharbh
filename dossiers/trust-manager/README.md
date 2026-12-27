# trust-manager

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [cert-manager/trust-manager](https://github.com/cert-manager/trust-manager) *(`cert-manager.io/docs/projects/trust-manager/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `LICENSES` verified)
* **Language / Stack:** **Go** Kubernetes operator for distributing X.509 trust bundles (`cmd/`, `pkg/`, `deploy/`, `design/`, `docs/`, `make/`, `test/`, `trust-packages/`, `klone.yaml`, `.golangci.yaml`, `.golangci-kal.yml`, `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `SECURITY.md`, `LICENSE`, `LICENSES`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **trust-manager** (`cert-manager/trust-manager`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cert-manager/trust-manager` | SPDX `Apache-2.0` | release `v0.26.0` | stars `418` | pushed `2026-12-26` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes controller (`cmd/`) managed through `deploy/` manifests and `kubectl`. |
| **TUI** | None | Headless Kubernetes operator and declarative CRD workflow only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster trust-bundle operator; no bundled IDE extension. |
| **Web** | None | Documentation hosted at `cert-manager.io/docs/projects/trust-manager/`. |
| **Mobile** | None | Cluster CA trust-bundle operator only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `418` stars, `137` forks, and `34` open issues on `cert-manager/trust-manager` (`main` branch).
* **Verified release cadence:** `v0.26.0` (`2026-10-27`), `v0.25.0` (`2026-09-11`), `v0.24.0` (`2026-06-27`), and `v0.23.0` (`2026-06-10`), pushed `2026-12-26`.
* **Trust bundle packaging:** Dedicated `trust-packages/` directory alongside `design/`, `deploy/`, `make/`, and `klone.yaml`.
* **Strict cert-manager governance:** Root includes `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `SECURITY.md`, `LICENSE`, `LICENSES`, `.golangci.yaml`, and `.golangci-kal.yml`.

---

## Core Concepts and Technical Mechanisms

* **Declarative trust-bundle operator (`cmd/`, `pkg/`):** Watches configured CA certificate sources and distributes unified trust bundles across Kubernetes namespaces.
* **Packaged default CAs (`trust-packages/`):** Manages reusable certificate trust package definitions separately from operator controller code.
* **Source-to-target fanout:** Separates the trusted CA source namespace from target workload namespaces so applications consume consistent bundles.
* **Kubernetes API linting (`.golangci-kal.yml`, `.golangci.yaml`):** Enforces Kubernetes API conventions and Go static checks strictly across PRs.
* **Asset syncing (`klone.yaml`):** Tracks vendored or mirrored upstream configuration assets declaratively.
* **Architecture design docs (`design/`, `docs/`):** Documents bundle semantics, compatibility rules, and operator internals in-tree.
* **Deployment manifests (`deploy/`):** Packages installation templates and RBAC definitions for cluster administrators.
* **License transparency (`LICENSE`, `LICENSES`):** Publishes root **`Apache-2.0`** terms alongside secondary dependency notices.
* **Compact maintainer footprint (`OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`):** Shares stewardship and release procedures with the broader `cert-manager` project.
* **Automated verification (`test/`, `make/`):** Exercises reconciliation, rotation, and packaging behavior inside CI pipelines.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer workspaces free of cluster trust-bundle operators, and treats **`Apache-2.0`** `trust-manager` strictly as an optional remote Kubernetes PKI **`Interop`** companion (`ADR-0008`).

```mermaid
flowchart LR
    CA["step-ca / Public Root Sources"] --> TM["trust-manager Operator (v0.26.0)"]
    Pkgs["trust-packages/ & deploy/"] --> TM
    TM --> NS["Target Namespace Trust Bundles"]
    CM["cert-manager (Leaf Cert Issuance)"] --> NS
    Sharbh["Sharbh / srx-verify (Remote PKI Interop)"] --> TM
```

---

## Release Notes and Feature Evolution

* **`v0.26.0` (`2026-10-27`, pushed `2026-12-26`, `418` stars, `Apache-2.0`):** Active pre-1.0 minor line following `v0.25.0` (`2026-09-11`), `v0.24.0` (`2026-06-27`), and `v0.23.0` (`2026-06-10`).
* **Low backlog (`34` open issues, `137` forks):** Clean focused scope inside the `cert-manager` CNCF family.
* **Frequent maintenance commits:** `main` branch pushed `2026-12-26` despite focused star count (`418`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/` installation manifests, `trust-packages/` definitions, `klone.yaml`, and declarative YAML bundle resources.
* **Security scope:** Restrict write permissions on source CA bundles strictly to platform PKI admins, limit namespace distribution selectors explicitly, audit `trust-packages/` updates closely, and never store private CA keys in trust-bundle sources.
* **Keybindings:** None; headless Kubernetes operator and declarative YAML workflow.

---

## Developer Workflow Analysis

1. **Separate trust sources:** Store approved CA certificates inside a locked-down trust namespace accessible only to platform operators.
2. **Pin operator version:** Review `v0.26.0` release notes and `design/` docs before upgrading across production clusters.
3. **Scope target namespaces:** Use explicit namespace selectors rather than blindly broadcasting internal CAs everywhere.
4. **Archive rotation receipts:** Record CA bundle update dates and fingerprint metadata inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `418` stars, `137` forks, and `34` open issues on `cert-manager/trust-manager` (`Apache-2.0`).
* **Bundle reconciliation latency across large clusters:** `Unmeasured` inside the Sharbh benchmark harness.
* **Operator idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `SECURITY.md`, and NVD for current CVEs (no CVEs invented).
* **Global trust-store blast radius:** A compromised or erroneous CA added to a widely fanned-out bundle breaks TLS validation integrity across every subscribing namespace.
* **Pre-1.0 minor cadence:** Advancing from `v0.23.0` to `v0.26.0` in ~4.5 months requires careful upgrade review and staging tests.
* **Narrow standalone utility:** Operators still need `cert-manager`, `step-ca`, or `SPIRE` for issuing actual leaf certificates.

---

## Architectural Trade-offs and Limitations

* **Trust distribution vs. issuance:** Solves the often-overlooked CA bundle fanout problem cleanly, leaving certificate signing to `cert-manager`, `step-ca`, or `SPIRE`.
* **Kubernetes-only vs. host trust stores:** Manages cluster ConfigMaps/Secrets rather than developer laptops or bare-metal OS trust stores.
* **External `Interop` vs. embedded operator:** Sharbh keeps cluster PKI operators strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official `cert-manager` **`Apache-2.0`** companion (`34` open issues). | Small star count (`418`) reflects specialized niche. |
| Clean `trust-packages/` model and `.golangci-kal.yml` checks. | Rapid pre-1.0 minor churn (`v0.23.0` to `v0.26.0`). |

| Opportunities | Threats |
| :--- | :--- |
| Solves CA rotation pain across multi-namespace K8s fleets. | Simple GitOps scripts sometimes replace dedicated operators. |
| Pairs directly with `cert-manager`, `step-ca`, and `SPIRE`. | Misconfigured broadcast selectors carry high trust blast radius. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `trust-manager` as a focused remote Kubernetes CA-bundle **`Interop`** companion beside `cert-manager` and `step-ca` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | trust-manager (`v0.26.0`) | cert-manager (`Interop`) | step-ca (`v0.31.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (K8s operator) | Go (K8s controller) | Go (CA server) | Pure Rust (`srx-verify`) |
| Primary focus | Trust bundle fanout | Leaf cert renewal | Private CA/ACME/SSH | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; eliminates tedious manual ConfigMap copying across dozens of namespaces.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants automated, auditable X.509 trust-bundle propagation across Kubernetes namespaces during CA rotations.
* **SRE / operator:** Wants focused `cert-manager` governance, minimal open issues (`34`), and clear `SECURITY.md` disclosure paths.
* **Developer:** Wants workloads to verify internal TLS services cleanly without pasting static root PEM files into every chart.
* **Switching costs and lock-in:** Low — generated trust bundles remain standard PEM ConfigMaps/Secrets consumable by any runtime.

---

## STRIDE Threat Model

| Category | Risk in trust-manager (`v0.26.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue CA injected into shared trust bundle | Lock source namespace write access to PKI admins |
| **Tampering** | Altered `trust-packages/` or bundle manifest | Manage definitions under signed Git PR review |
| **Repudiation** | Unrecorded change to trusted root CAs | Archive cluster audit logs externally |
| **Information Disclosure** | Secret material placed in public ConfigMap | Never store private keys inside trust sources |
| **Denial of Service** | Bad bundle drops TLS trust cluster-wide | Stage CA rotations on canary namespaces first |
| **Elevation of Privilege** | Operator RBAC reads unintended secrets | Scope operator read grants to designated trust NS |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Bad PEM breaks bundle sync | High | Medium | Stale or invalid trust store | Reconciliation error alert | Revert source CA manifest in Git |
| Rogue root CA broadcast | High | Low | Cluster TLS integrity loss | Bundle fingerprint diff alert | Remove untrusted CA and force resync |
| Pre-1.0 upgrade API change | Medium | Medium | Bundle sync halt | Rollout health alert | Pin prior `v0.25.0` release and patch spec |
| Missed CA rotation window | High | Low | Expired internal TLS errors | Cert expiry monitoring | Rotate source CA and verify target NS |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform and security teams already running `cert-manager` or internal PKI. |
| **Positioning & Messaging** | Markets easy X.509 trust-bundle management inside `cert-manager` docs. |
| **Distribution & Acquisition Channels** | Distributed via `cert-manager/trust-manager` (`418` stars), `deploy/`, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); integrated into commercial `cert-manager` enterprise tooling. |
| **Sales Motion & Adoption Loop** | Natural companion adopted after teams standardize on `cert-manager`. |
| **Ecosystem, Partnerships & Moats** | Shared `cert-manager` CNCF trust, `137` forks, and `trust-packages/`. |
| **Retention, Expansion & Risks** | Small standalone scope (`418` stars) ties adoption closely to `cert-manager` growth. |

### Sharbh Counter-GTM Playbook

* **Zero local cluster trust mutations:** Never alter developer workstation trust stores automatically.
* **Clean remote `Interop`:** Record remote CA rotation metadata inside `srx-verify` (`ADR-0008`).
* **Least-privilege fanout:** Document explicit namespace selectors and source-NS isolation.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes trust-manager Effective Today

* Supplies a clean **`Apache-2.0`** `cert-manager` companion (`418` stars, `34` open issues) that automates cluster CA trust-bundle propagation (`v0.26.0`, `trust-packages/`).

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps trust-bundle reconciliation strictly on remote Kubernetes clusters (`ADR-0008`).
* **Evidence hygiene:** Tracks approved root CA fingerprints and rotation timestamps inside `srx-verify`.
* **Complementary layering:** Pairs beside `cert-manager`, `step-ca`, `SPIRE`, and `External Secrets` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Broadcasting internal CA certificates blindly to untrusted namespaces.
* Storing private signing keys alongside public trust-bundle ConfigMaps.
* Running cluster PKI operators on everyday developer laptops.

---

## Primary Sources

* [cert-manager/trust-manager Repository (Apache-2.0)](https://github.com/cert-manager/trust-manager)
* [trust-manager Official Documentation](https://cert-manager.io/docs/projects/trust-manager/)
* [trust-manager `v0.26.0` Release Notes](https://github.com/cert-manager/trust-manager/releases/tag/v0.26.0)
* [trust-manager `LICENSE` (Apache-2.0)](https://github.com/cert-manager/trust-manager/blob/main/LICENSE)
* [trust-manager `SECURITY.md`](https://github.com/cert-manager/trust-manager/blob/main/SECURITY.md)

---

## Cross-References

* [cert-manager Dossier](../cert-manager/README.md)
* [step-ca Dossier](../step-ca/README.md)
* [SPIRE Dossier](../spire/README.md)
* [External Secrets Dossier](../external-secrets/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
