# cert-manager approver-policy

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [cert-manager/approver-policy](https://github.com/cert-manager/approver-policy) *(`cert-manager.io/docs/policy/approval/approver-policy/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `LICENSES` verified)
* **Language / Stack:** **Go** Kubernetes `CertificateRequest` approval policy controller (`cmd/`, `deploy/`, `design/`, `docs/`, `make/`, `pkg/`, `test/`, `klone.yaml`, `LICENSES`, `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `SECURITY.md`, `.golangci.kube-api-linter.yaml`, `.golangci.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cert-manager approver-policy** (`cert-manager/approver-policy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cert-manager/approver-policy` | SPDX `Apache-2.0` | release `v0.29.0` | stars `91` | pushed `2026-12-26` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster approval policy controller (`cmd/`); no developer CLI. |
| **TUI** | None | Headless Kubernetes controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster TLS policy controller; no bundled IDE extension. |
| **Web** | None | Docs hosted at `cert-manager.io/docs/policy/approval/approver-policy/` (`docs/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `91` stars, `45` forks, and `15` open issues on `cert-manager/approver-policy` (`main` branch).
* **Verified releases:** `v0.29.0` (`2026-10-27`), `v0.28.0` (`2026-09-16`), `v0.27.0` (`2026-07-30`), `v0.26.0` (`2026-06-18`), and `v0.25.1` (`2026-05-01`), pushed `2026-12-26`.
* **Governance & lint hygiene:** Tracks `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `SECURITY.md`, `LICENSES`, `klone.yaml`, `.golangci.kube-api-linter.yaml`, and `.golangci.yaml`.
* **Advisory status:** `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Policy-driven `CertificateRequest` approval (`cmd/`, `pkg/`):** Replaces blind auto-approval with declarative `CertificateRequestPolicy` constraints on domains, key types, durations, and issuers.
* **Design & API governance (`design/`, `.golangci.kube-api-linter.yaml`):** Tracks formal API design notes and Kubernetes API lint rules.
* **Shared `cert-manager` build recipes (`make/`, `klone.yaml`):** Syncs common Makefile helpers and repo tooling from sibling `cert-manager` repositories.
* **Steady pre-1.0 cadence (`v0.29.0`, `v0.28.0`, `v0.27.0`, `v0.26.0`, `v0.25.1`):** Five releases shipped across six months through October `2026`, with commits pushed `2026-12-26`.
* **Compact open backlog (`15` open issues across `91` stars):** Focused security policy scope backed by `45` forks.
* **License & security hygiene (`LICENSES`, `SECURITY.md`):** Publishes root disclosure guidance and license metadata; zero published GitHub Security Advisories as of `2026-12-28`.
* **Deployment & test suite (`deploy/`, `test/`):** Ships Helm/manifest deployment files and policy evaluation tests.
* **Completes the `cert-manager` suite:** Pairs with `cert-manager`, `trust-manager`, `cert-manager-csi-driver`, and `cmctl` for end-to-end certificate governance.
* **Fail-closed approval posture:** Forces operators to disable the built-in default approver so unauthorized certificate requests remain denied until matched by policy.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `cert-manager approver-policy` strictly as an optional remote TLS-governance **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CR["CertificateRequest Objects"] --> AP["approver-policy (v0.29.0)"]
    Pol["CertificateRequestPolicy Rules"] --> AP
    AP --> CM["cert-manager Issuer"]
    CM --> CSI["cert-manager-csi-driver / trust-manager"]
    CLI["cmctl Diagnostics"] --> CR
    Sharbh["Sharbh / srx-verify (TLS Policy Interop)"] --> AP
```

---

## Release Notes and Feature Evolution

* **`v0.29.0` (`2026-10-27`, pushed `2026-12-26`, `91` stars, `Apache-2.0`):** Latest minor release after `v0.28.0` (`2026-09-16`), `v0.27.0` (`2026-07-30`), `v0.26.0` (`2026-06-18`), and `v0.25.1` (`2026-05-01`).
* **Consistent pre-1.0 pace:** Monthly/six-week increments advancing policy enforcement stability.
* **Fresh December commits:** Pushes landed on `2026-12-26`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/`, `docs/`, `design/`, `make/`, `klone.yaml`, and `CertificateRequestPolicy` CRDs.
* **Security scope:** Disable `cert-manager`'s built-in auto-approver only after deploying and testing explicit policies, bind `use` RBAC per namespace strictly, pin `v0.29.0` image digests, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless Kubernetes policy controller.

---

## Developer Workflow Analysis

1. **Install pinned controller (`v0.29.0`):** Deploy `deploy/` charts with verified digests and disable blind default approval.
2. **Author scoped policies:** Restrict allowed DNS names, key sizes, and issuer refs per namespace.
3. **Verify denials & approvals:** Test valid and invalid `CertificateRequest` fixtures (`test/`) before production rollout.
4. **Archive receipts:** Store `v0.29.0` tags and policy hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `91` stars, `45` forks, and `15` open issues on `cert-manager/approver-policy` (`Apache-2.0`).
* **Policy evaluation latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (remote in-cluster Go controller).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `cert-manager/approver-policy`; follow `SECURITY.md` for private reporting.
* **Policy misconfiguration risk:** Overly broad wildcard DNS rules or `use` RBAC bindings effectively restore blind auto-approval.
* **Default-approver trap:** Leaving `cert-manager`'s built-in approver enabled bypasses `approver-policy` denials completely.
* **Small standalone footprint (`91` stars):** Specialized add-on primarily adopted by security-strict `cert-manager` operators.

---

## Architectural Trade-offs and Limitations

* **Dedicated `approver-policy` vs. default auto-approver:** Adds fine-grained domain/key/issuer governance over raw `cert-manager`, requiring careful RBAC setup and policy authoring.
* **Go controller vs. pure Rust:** Native `cert-manager` ecosystem component, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps TLS approval controllers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v0.29.0`, `15` issues, zero CVEs. | Small `91`-star standalone community. |
| `SECURITY.md`, `LICENSES`, `design/`, `.golangci.kube-api-linter.yaml`. | Easy to bypass if default approver stays on. |

| Opportunities | Threats |
| :--- | :--- |
| Hardens `cert-manager` & `csi-driver` issuance. | General policy engines cover simple checks. |
| Enforces zero-trust cert bounds per namespace. | Pre-1.0 `v0.29.x` requires tested upgrades. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `cert-manager approver-policy` strictly as an optional remote TLS-governance **`Interop`** target beside `cert-manager`, `trust-manager`, `cert-manager-csi-driver`, and `cmctl` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | approver-policy (`v0.29.0`) | cert-manager | cert-manager-csi-driver (`v0.16.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Controller) | Go (Controller) | Go (DaemonSet) | Pure Rust (`srx-verify`) |
| Primary role | Cert approval policy | X.509 issuance | Ephemeral TLS mounts | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund policy design, RBAC binding reviews, and upgrade verification.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants fail-closed `CertificateRequest` governance across multi-tenant clusters (`v0.29.0`).
* **SRE / operator:** Wants strict DNS, duration, and issuer bounds enforced automatically without manual `cmctl` approvals.
* **Developer:** Receives fast, deterministic denials when requesting unapproved certificate names.
* **Switching costs and lock-in:** Low — extends open `cert-manager` CRDs cleanly without altering application workloads.

---

## STRIDE Threat Model

| Category | Risk in approver-policy (`v0.29.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Tenant requests cert for foreign domain | Enforce strict DNS patterns per policy |
| **Tampering** | Default approver bypasses policy deny | Disable built-in `cert-manager` approver |
| **Repudiation** | Missing audit of denied/approved CRs | Log decisions & `v0.29.0` pins in `srx-verify` |
| **Information Disclosure** | Policy metadata leaks internal domains | Restrict cluster-scoped policy read RBAC |
| **Denial of Service** | Strict policy blocks valid renewals | Stage policies & alert on denied renewals |
| **Elevation of Privilege** | Broad `use` RBAC grants wildcard policy | Bind policy `use` strictly per namespace |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Default approver left on | High | Medium | Complete policy bypass | Deployment config check | Disable built-in approver |
| Overly strict policy | Medium | Medium | Renewal outage on valid apps | Denied CR metric alert | Update policy & re-test |
| Wildcard DNS misconfig | High | Low | Unauthorized cert issuance | GitOps policy review | Narrow allowed DNS list |
| Controller downtime | Medium | Low | Pending new certs | Readiness alert | Restore HA pod replica |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security-conscious platform teams running multi-tenant `cert-manager` clusters. |
| **Positioning & Messaging** | Markets declarative approval policy enforcement for `cert-manager` `CertificateRequest` objects. |
| **Distribution & Acquisition Channels** | Distributed via `cert-manager/approver-policy` (`91` stars) and official `cert-manager` docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF `cert-manager` ecosystem project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption by mature `cert-manager` operators hardening certificate issuance. |
| **Ecosystem, Partnerships & Moats** | `OWNERS`, `SECURITY.md`, `LICENSES`, `.golangci.kube-api-linter.yaml`, tight `cert-manager` fit. |
| **Retention, Expansion & Risks** | Small standalone visibility (`91` stars) and setup complexity if default approver remains active. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave TLS policy controllers external.
* **Fail-closed `Interop`:** Record `v0.29.0` tags and policy hashes inside `srx-verify` (`ADR-0008`).
* **Single approval path:** Verify the built-in default approver is disabled before enabling enforcement.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cert-manager approver-policy Effective Today

* Provides an **`Apache-2.0`** fail-closed `CertificateRequest` approval controller (`v0.29.0`, `91` stars, `45` forks, `15` issues) with `SECURITY.md`, `LICENSES`, `OWNERS`, `design/`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps TLS approval controllers strictly out-of-process (`ADR-0008`).
* **Policy receipts:** Tracks `v0.29.0` pins and approval policy digests inside `srx-verify`.
* **Peer alignment:** Sits beside `cert-manager`, `trust-manager`, `cert-manager-csi-driver`, and `cmctl` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Leaving default blind auto-approvers active alongside policy controllers.
* Granting cluster-wide `use` RBAC on permissive wildcard certificate policies.
* Embedding Go certificate-governance controllers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [cert-manager/approver-policy Repository (Apache-2.0)](https://github.com/cert-manager/approver-policy)
* [cert-manager approver-policy Docs](https://cert-manager.io/docs/policy/approval/approver-policy/)
* [approver-policy `v0.29.0` Release Notes](https://github.com/cert-manager/approver-policy/releases/tag/v0.29.0)
* [approver-policy `SECURITY.md`](https://github.com/cert-manager/approver-policy/blob/main/SECURITY.md)

---

## Cross-References

* [cert-manager Dossier](../cert-manager/README.md)
* [trust-manager Dossier](../trust-manager/README.md)
* [cert-manager CSI Driver Dossier](../cert-manager-csi-driver/README.md)
* [cmctl Dossier](../cmctl/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
