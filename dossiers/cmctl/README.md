# cmctl

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [cert-manager/cmctl](https://github.com/cert-manager/cmctl) *(`cert-manager.io/docs/reference/cmctl/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CLI utility for `cert-manager` (`main.go`, `cmd/`, `internal/`, `make/`, `pkg/`, `test/`, `klone.yaml`, `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `.goreleaser.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cmctl** (`cert-manager/cmctl`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cert-manager/cmctl` | SPDX `Apache-2.0` | release `v2.7.0` | stars `112` | pushed `2026-12-25` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `cmctl` Go CLI (`main.go`, `cmd/`, `pkg/`) managing, checking, approving, and inspecting `cert-manager` resources. |
| **TUI** | None | Headless operator CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster TLS CLI; no bundled IDE extension. |
| **Web** | None | Docs hosted at `cert-manager.io/docs/reference/cmctl/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `112` stars, `27` forks, and `5` open issues on `cert-manager/cmctl` (`main` branch).
* **Verified releases:** `v2.7.0` (`2026-12-18`), `v2.6.2` (`2026-10-27`), `v2.6.1` (`2026-09-18`), `v2.5.0` (`2026-04-30`), and `v2.4.1` (`2026-02-23`), pushed `2026-12-25`.
* **Build & governance layout:** Uses `main.go`, `make/`, `klone.yaml`, `.goreleaser.yml`, `OWNERS`, `OWNERS_ALIASES`, and `RELEASE.md`.
* **Security reporting note:** **No root `SECURITY.md` observed and `securityPolicyUrl: null`** on the standalone repo; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Certificate lifecycle CLI (`main.go`, `cmd/`, `pkg/`):** Inspects `Certificate` status, approves or denies `CertificateRequest` objects, triggers renewals, and validates cluster API readiness.
* **Shared `cert-manager` build recipes (`make/`, `klone.yaml`):** Syncs common Makefile helpers and checks from sibling `cert-manager` repos.
* **Static release automation (`.goreleaser.yml`, `RELEASE.md`):** Publishes standalone cross-platform Go binaries matching `v2.7.0`.
* **Fresh `v2.x` release cadence (`v2.7.0`, `v2.6.2`, `v2.6.1`, `v2.5.0`, `v2.4.1`):** Five releases shipped across `2026`, with `v2.7.0` landing `2026-12-18` and commits pushed `2026-12-25`.
* **Tiny open backlog (`5` open issues across `112` stars):** Clean focused scope with `27` forks.
* **Dedicated repo split (`cert-manager/cmctl`):** Separates CLI versioning from core `cert-manager` controller releases.
* **Missing repo-local security pointer:** Neither root `SECURITY.md` nor GitHub `securityPolicyUrl` is populated on this repository; escalate via parent `cert-manager` org security guidance.
* **Test suite (`test/`, `internal/`):** Verifies CLI commands and Kubernetes API interactions.
* **Complements `cert-manager`, `trust-manager`, & `cert-manager-csi-driver`:** Acts as the interactive diagnostic and approval companion for the entire `cert-manager` suite.
* **RBAC approval boundary:** Commands that approve `CertificateRequest` objects carry high trust and require scoped operator permissions.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `cmctl` strictly as an optional external TLS-diagnostic **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Op["Operator / CI Workflow"] --> CLI["cmctl CLI (v2.7.0)"]
    CLI --> CM["cert-manager CRDs & API"]
    CM --> CSI["cert-manager csi-driver"]
    CM --> Trust["trust-manager Bundles"]
    Sharbh["Sharbh / srx-verify (TLS CLI Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v2.7.0` (`2026-12-18`, pushed `2026-12-25`, `112` stars, `Apache-2.0`):** Latest minor release after `v2.6.2` (`2026-10-27`), `v2.6.1` (`2026-09-18`), `v2.5.0` (`2026-04-30`), and `v2.4.1` (`2026-02-23`).
* **Active December release:** `v2.7.0` shipped ten days before this verification snapshot with follow-up pushes on `2026-12-25`.
* **Mature `v2.x` CLI:** Independent release cadence decoupled from controller upgrades.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `main.go`, `cmd/`, `pkg/`, `.goreleaser.yml`, `klone.yaml`, and standard kubeconfig contexts.
* **Security scope:** Pin `v2.7.0` binary checksums, scope kubeconfig RBAC to read-only checks unless approving `CertificateRequest` objects explicitly, note **no root `SECURITY.md` observed and `securityPolicyUrl: null`**, and route disclosures via the parent `cert-manager` security policy.
* **Keybindings:** None; headless operator CLI.

---

## Developer Workflow Analysis

1. **Pin `v2.7.0` binary:** Verify release SHA256 checksums before running in CI or operator shells.
2. **Inspect certificate state:** Run read-only `cmctl` status and API checks against the selected kubeconfig context.
3. **Gate request approvals:** Restrict manual approve/deny commands to audited operator roles.
4. **Archive receipts:** Store `v2.7.0` tags and verification output inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `112` stars, `27` forks, and `5` open issues on `cert-manager/cmctl` (`Apache-2.0`).
* **CLI command latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI process).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `cert-manager/cmctl`.
* **No root `SECURITY.md` and `securityPolicyUrl: null`:** Standalone repo lacks a direct security policy pointer; users must look up parent `cert-manager` guidance.
* **High-trust approval actions:** Broad kubeconfig permissions let CLI users approve unauthorized `CertificateRequest` resources.
* **Small repo visibility (`112` stars):** Modest standalone metrics reflect its split-out companion role.

---

## Architectural Trade-offs and Limitations

* **Dedicated `cmctl` vs. raw `kubectl`:** Adds `cert-manager`-aware checks, renewals, and approvals beyond generic `kubectl`, adding one extra CLI binary to pin.
* **Go CLI vs. pure Rust:** Lightweight static binary, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps TLS diagnostic CLIs strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`** `v2.7.0` CLI (`5` issues, zero CVEs). | No root `SECURITY.md` & `securityPolicyUrl: null`. |
| Purpose-built for `cert-manager` workflows. | Approval actions require high RBAC trust. |

| Opportunities | Threats |
| :--- | :--- |
| Simplifies `cert-manager` & `csi-driver` triage. | Generic `kubectl` plugins cover basic checks. |
| Independent `v2.x` cadence ships fixes fast. | Small standalone star count limits discovery. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `cmctl` strictly as an optional external TLS-diagnostic **`Interop`** target beside `cert-manager`, `trust-manager`, and `cert-manager-csi-driver` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | cmctl (`v2.7.0`) | cert-manager | trust-manager | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI) | Go (Controller) | Go (Controller) | Pure Rust (`srx-verify`) |
| Primary role | Cert ops & triage CLI | X.509 issuance | Trust bundle sync | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund CLI version pinning and kubeconfig RBAC hygiene.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants fast API readiness checks and structured `cert-manager` diagnostics (`v2.7.0`).
* **SRE / operator:** Wants audited manual renewal and `CertificateRequest` approval ergonomics without raw YAML patching.
* **Developer:** Wants readable local failure hints when staging TLS certificates stay `Pending`.
* **Switching costs and lock-in:** Low — operates strictly over public Kubernetes `cert-manager` CRDs.

---

## STRIDE Threat Model

| Category | Risk in cmctl (`v2.7.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered CLI binary downloaded | Verify `v2.7.0` release SHA256 checksums |
| **Tampering** | Unauthorized cert approval or renewal | Scope approval RBAC to designated ops roles |
| **Repudiation** | Missing audit of manual cert actions | Record operator actions in `srx-verify` |
| **Information Disclosure** | Secret inspection exposes TLS keys | Use read-only status checks, avoid raw dump |
| **Denial of Service** | Bulk forced renewals hit CA rate limits | Rate-limit renewal commands per namespace |
| **Elevation of Privilege** | Cluster-admin kubeconfig used for checks | Enforce read-only kubeconfig for diagnostics |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Missing security contact | Low | Medium | Delayed vuln disclosure | Repo policy check | Route via `cert-manager` org |
| Accidental cert approval | High | Low | Unauthorized TLS cert issued | K8s audit log alert | Revoke cert & tighten RBAC |
| Mass renewal CA throttle | Medium | Low | Delayed cert issuance | CA rate-limit errors | Pause & pace renewals |
| Version mismatch | Low | Medium | Missing CRD flag support | CLI check exit code | Upgrade `cmctl` to `v2.7.0` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and SREs managing `cert-manager` certificates across Kubernetes clusters. |
| **Positioning & Messaging** | Official command-line companion for inspecting and operating `cert-manager` (`cert-manager.io`). |
| **Distribution & Acquisition Channels** | Distributed via `cert-manager/cmctl` (`112` stars), `.goreleaser.yml`, and `cert-manager` docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF `cert-manager` ecosystem project. |
| **Sales Motion & Adoption Loop** | Adopted directly from `cert-manager` troubleshooting guides and CI health checks. |
| **Ecosystem, Partnerships & Moats** | `OWNERS`, `klone.yaml`, `.goreleaser.yml`, `v2.7.0` rapid cadence. |
| **Retention, Expansion & Risks** | Missing repo-level `SECURITY.md` and `securityPolicyUrl` leave a minor governance paper cut. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and call `cmctl` only when requested.
* **Check-first `Interop`:** Record `v2.7.0` binary pins and check receipts inside `srx-verify` (`ADR-0008`).
* **Least-privilege shells:** Default to read-only kubeconfig contexts for routine diagnostics.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cmctl Effective Today

* Provides an **`Apache-2.0`** `cert-manager` companion CLI (`v2.7.0`, `112` stars, `27` forks, `5` issues) with `.goreleaser.yml`, `OWNERS`, `klone.yaml`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go TLS CLIs strictly out-of-process (`ADR-0008`).
* **Command receipts:** Tracks `v2.7.0` tags and check outputs inside `srx-verify`.
* **Peer alignment:** Sits beside `cert-manager`, `trust-manager`, and `cert-manager-csi-driver` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Leaving standalone repositories without a root `SECURITY.md` or `securityPolicyUrl` pointer.
* Running routine read-only diagnostics under cluster-admin kubeconfig credentials.
* Embedding Go certificate CLIs inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [cert-manager/cmctl Repository (Apache-2.0)](https://github.com/cert-manager/cmctl)
* [cmctl Reference Docs](https://cert-manager.io/docs/reference/cmctl/)
* [cmctl `v2.7.0` Release Notes](https://github.com/cert-manager/cmctl/releases/tag/v2.7.0)
* [cmctl `LICENSE` (Apache-2.0)](https://github.com/cert-manager/cmctl/blob/main/LICENSE)

---

## Cross-References

* [cert-manager Dossier](../cert-manager/README.md)
* [trust-manager Dossier](../trust-manager/README.md)
* [cert-manager CSI Driver Dossier](../cert-manager-csi-driver/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
