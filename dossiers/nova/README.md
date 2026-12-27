# Nova

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [FairwindsOps/nova](https://github.com/FairwindsOps/nova) *(`fairwinds.com`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CLI finding outdated or deprecated Helm charts running in Kubernetes (`main.go`, `cmd/`, `pkg/`, `docs/`, `img/`, `go.mod`, `go.sum`, `Dockerfile`, `Makefile`, `CHANGELOG.md`, `CODEOWNERS`, `CODE_OF_CONDUCT.md`, `LICENSE`, `README.md`, `renovate.json`, `.circleci/`, `.goreleaser.yml`, `.licenserc.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Nova** (`FairwindsOps/nova`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `FairwindsOps/nova` | SPDX `Apache-2.0` | release `v3.13.1` | stars `881` | pushed `2026-12-24` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `nova` Go CLI (`main.go`, `cmd/`, `pkg/`) querying installed Helm releases against upstream chart indexes. |
| **TUI** | None | Headless CLI Helm-freshness scanner only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | CLI/CI auditing tool; no bundled IDE extension. |
| **Web** | None | Vendor site at `fairwinds.com`; docs live under `docs/`. |
| **Mobile** | None | Cluster Helm audit CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `881` stars, `49` forks, and `10` open issues on `FairwindsOps/nova` (`master` branch).
* **Verified releases:** `v3.13.1` (`2026-12-18`), `v3.13.0` (`2026-12-16`), `v3.12.5` (`2026-12-10`), `v3.12.4` (`2026-11-25`), and `v3.12.3` (`2026-11-03`), pushed `2026-12-24`.
* **Security file observation:** No root `SECURITY.md` observed on `HEAD` (`master`), and GitHub GraphQL returned `securityPolicyUrl: null`.
* **Release automation:** Root tracks `CHANGELOG.md`, `CODEOWNERS`, `LICENSE`, `renovate.json`, `.circleci/`, `.goreleaser.yml`, and `.licenserc.yaml`.

---

## Core Concepts and Technical Mechanisms

* **Helm chart staleness scanner (`main.go`, `cmd/`, `pkg/`):** Compares deployed Helm release versions in a cluster against upstream chart repositories to flag outdated or deprecated charts.
* **Rapid `v3.x` cadence (`v3.13.1`, `v3.13.0`, `v3.12.5`, `v3.12.4`, `v3.12.3`):** Five releases shipped in under two months through December `2026`.
* **Tiny open backlog (`10` open issues across `881` stars):** Clean single-purpose scope keeps maintenance lightweight.
* **Automated CI/release plumbing (`.circleci/`, `.goreleaser.yml`, `.licenserc.yaml`, `renovate.json`):** Enforces license headers, dependency bumps, and reproducible binary releases.
* **Changelog discipline (`CHANGELOG.md`, `docs/`, `CODEOWNERS`):** Tracks release updates and ownership clearly.
* **Container packaging (`Dockerfile`, `Makefile`):** Runs neatly as a scheduled CronJob or CI container step.
* **Companion to `Pluto` & `Polaris`:** Checks chart freshness while `Pluto` detects deprecated Kubernetes `apiVersions` and `Polaris` checks manifest hygiene.
* **No published security policy:** Root omits `SECURITY.md` and GitHub reports `securityPolicyUrl: null`.
* **Network & read-RBAC boundary:** Requires cluster read access to Helm release secrets plus outbound HTTPS to upstream chart repos.
* **Clear upgrade visibility:** Surfaces stale cluster add-ons before unpatched CVEs linger across namespaces.
* **Why Sharbh uses it as Interop:** Sharbh keeps cluster Helm-audit scanners outside its core ADE binary and classifies **`Apache-2.0`** `Nova` strictly as a remote/CI cluster-audit **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Helm["Cluster Helm Releases"] --> Nova["Nova CLI (v3.13.1)"]
    Repos["Upstream Chart Indexes"] --> Nova
    Nova --> Report["Outdated & Deprecated Chart Report"]
    Peers["Pluto & Polaris Audits"] --> Report
    Sharbh["Sharbh / srx-verify (Audit Interop)"] --> Nova
```

---

## Release Notes and Feature Evolution

* **`v3.13.1` (`2026-12-18`, pushed `2026-12-24`, `881` stars, `Apache-2.0`):** Latest patch after `v3.13.0` (`2026-12-16`), `v3.12.5` (`2026-12-10`), `v3.12.4` (`2026-11-25`), and `v3.12.3` (`2026-11-03`).
* **Strong `v3.x` maturity:** Fast patch turnaround with minimal open defect count (`10` issues).
* **Fresh December 2026 commits:** Active maintenance through `2026-12-24`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `docs/`, `CHANGELOG.md`, `renovate.json`, `.goreleaser.yml`, and `go.mod`.
* **Security scope:** Grant strictly read-only RBAC limited to Helm release metadata where feasible, avoid exposing raw Helm release Secret payloads in logs, pin `v3.13.1` binary digests, and note the absent security policy (`securityPolicyUrl: null`).
* **Keybindings:** None; headless CLI and scheduled job.

---

## Developer Workflow Analysis

1. **Pin `v3.13.1` binary/image:** Verify SHA256 digests before running inside CI or CronJobs.
2. **Scope read-only kubeconfig:** Grant minimal cluster permissions for release-version discovery.
3. **Pair with `Pluto`:** Combine chart-freshness checks with deprecated-API scans ahead of upgrades.
4. **Archive receipts:** Store pinned `v3.13.1` outputs and remediation notes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `881` stars, `49` forks, and `10` open issues on `FairwindsOps/nova` (`Apache-2.0`).
* **Scan runtime & peak RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI process).

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **No security policy published:** Root omits `SECURITY.md` and GitHub reports `securityPolicyUrl: null`.
* **Helm Secret read scope:** Helm stores release metadata inside Kubernetes Secrets, so live scans require careful Secret-read RBAC hygiene.
* **Outbound chart-index fetches:** Air-gapped clusters cannot reach public Artifact Hub or vendor indexes without mirrors.

---

## Architectural Trade-offs and Limitations

* **Focused Helm auditor (`Nova`) vs. GitOps bots (`Renovate`):** Finds live deployed drift across clusters without editing Git repos directly.
* **Cluster-live lookup vs. offline `Pluto`:** Requires live cluster RBAC and network access to upstream indexes.
* **External `Interop` vs. embedded runtime:** Sharbh keeps Helm audit tools strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Fast **`Apache-2.0`** Helm drift scanner (`881` stars). | No `SECURITY.md`; `securityPolicyUrl` is `null`. |
| Only `10` issues, `v3.13.1` cadence, clean CLI. | Needs Secret-read RBAC and outbound HTTPS. |

| Opportunities | Threats |
| :--- | :--- |
| Clean companion to `Pluto` and `Polaris`. | `Renovate` / GitOps tools track chart versions in Git. |
| Spots shadow Helm releases outside GitOps. | Air-gapped networks block live index queries. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Nova` as a scoped remote/CI Helm-audit **`Interop`** target beside `Pluto`, `Polaris`, and `Helm` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Nova (`v3.13.1`) | Pluto (`v5.24.7`) | Polaris | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI/job) | Go (CLI/action) | Go (CLI/webhook) | Pure Rust (`srx-verify`) |
| Primary focus | Outdated Helm charts | Deprecated `apiVersions` | Best-practice checks | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage read-only RBAC and outbound index mirrors.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants quick inventory of outdated Helm charts across production clusters (`v3.13.1`).
* **SRE / operator:** Wants minimal maintenance (`10` issues) and fast `v3.x` updates spotting stale add-ons.
* **Developer:** Wants clear notice when shared chart dependencies fall behind upstream patches.
* **Switching costs and lock-in:** Very low — stateless CLI tool with zero cluster CRDs.

---

## STRIDE Threat Model

| Category | Risk in Nova (`v3.13.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Poisoned chart index fakes latest tag | Verify TLS and allowlist trusted repo URLs |
| **Tampering** | Unpinned scanner image alters report | Pin `v3.13.1` SHA256 digest in CI |
| **Repudiation** | Missing audit of skipped outdated alerts | Persist scan JSON/logs inside `srx-verify` |
| **Information Disclosure** | Live RBAC reads Helm Secret values | Scope strictly to release-metadata namespaces |
| **Denial of Service** | Slow upstream index stalls CI job | Enforce HTTP timeouts and repo allowlists |
| **Elevation of Privilege** | Broad kubeconfig granted to CronJob | Use minimal read-only ServiceAccount |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Overbroad Secret-read RBAC | High | Low | Secret payload exposure | RBAC audit check | Narrow RBAC to target namespaces |
| Air-gap HTTPS timeout | Low | Medium | Failed freshness report | CronJob exit error | Point to internal chart mirror |
| Missing `SECURITY.md` contact | Low | Low | Delayed disclosure | Governance audit | Track upstream repo advisories |
| Missed custom chart repo | Low | Medium | Partial drift blindspot | Coverage review | Configure explicit repo list |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform, SRE, and DevOps teams auditing deployed Helm releases across Kubernetes clusters. |
| **Positioning & Messaging** | Markets finding outdated or deprecated Helm charts in clusters (`FairwindsOps/nova`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`881` stars), `.goreleaser.yml` binaries, and Fairwinds docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); complements commercial Fairwinds Insights. |
| **Sales Motion & Adoption Loop** | Adopted naturally alongside `Pluto` and `Polaris` for cluster hygiene audits. |
| **Ecosystem, Partnerships & Moats** | `881` stars, `10` issues, rapid `v3.x` cadence, Fairwinds OSS portfolio. |
| **Retention, Expansion & Risks** | GitOps dependency bots like `Renovate` handle declared chart updates earlier. |

### Sharbh Counter-GTM Playbook

* **Zero local audit-scanner bloat:** Keep Kubernetes audit CLIs outside Sharbh core binaries.
* **Clean CI `Interop`:** Record pinned `v3.13.1` digests and remediation logs inside `srx-verify` (`ADR-0008`).
* **Policy transparency:** Flag absent `SECURITY.md` and `securityPolicyUrl: null` honestly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Nova Effective Today

* Delivers a focused **`Apache-2.0`** Helm-freshness CLI (`v3.13.1`, `881` stars, `49` forks, `10` issues) with rapid `v3.x` releases, `CHANGELOG.md`, `.goreleaser.yml`, and `.licenserc.yaml`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote/CI `Interop`:** Runs `nova` strictly out-of-process (`ADR-0008`).
* **Audit receipts:** Tracks pinned `v3.13.1` digests, read-RBAC bounds, and missing security-policy note inside `srx-verify`.
* **Peer alignment:** Sits beside `Pluto`, `Polaris`, and `Helm` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Granting cluster-wide Secret-read RBAC to audit jobs without scoping.
* Publishing repos without a root vulnerability disclosure policy.
* Bundling cluster-audit CLIs inside local developer ADE binaries.

---

## Primary Sources

* [FairwindsOps/nova Repository (Apache-2.0)](https://github.com/FairwindsOps/nova)
* [Fairwinds Official Site](https://fairwinds.com)
* [Nova `v3.13.1` Release Notes](https://github.com/FairwindsOps/nova/releases/tag/v3.13.1)
* [Nova `LICENSE` (Apache-2.0)](https://github.com/FairwindsOps/nova/blob/master/LICENSE)

---

## Cross-References

* [Pluto Dossier](../pluto/README.md)
* [Polaris Dossier](../polaris/README.md)
* [Helm Dossier](../helm/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
