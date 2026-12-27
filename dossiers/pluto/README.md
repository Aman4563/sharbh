# Pluto

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [FairwindsOps/pluto](https://github.com/FairwindsOps/pluto) *(`fairwinds.com`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CLI discovering deprecated Kubernetes `apiVersions` (`cmd/`, `pkg/`, `e2e/`, `docs/`, `github-action/`, `orb/`, `img/`, `embed.go`, `versions.yaml`, `go.mod`, `go.sum`, `Dockerfile`, `Makefile`, `CODEOWNERS`, `CODE_OF_CONDUCT.md`, `LICENSE`, `README.md`, `fairwinds-insights.yaml`, `release-orb.sh`, `renovate.json`, `.circleci/`, `.goreleaser.yml`, `.licenserc.yaml`, `.pre-commit-config.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Pluto** (`FairwindsOps/pluto`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `FairwindsOps/pluto` | SPDX `Apache-2.0` | release `v5.24.7` | stars `2,622` | pushed `2026-12-24` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `pluto` Go CLI (`cmd/`, `pkg/`) scanning manifests, Helm releases, and clusters for deprecated APIs. |
| **TUI** | None | Headless CI/CLI deprecation scanner only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | CLI and CI tool; no bundled IDE extension. |
| **Web** | None | Vendor info hosted at `fairwinds.com`; docs live under `docs/`. |
| **Mobile** | None | Cluster-upgrade CLI scanner only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,622` stars, `143` forks, and `5` open issues on `FairwindsOps/pluto` (`master` branch).
* **Verified releases:** `v5.24.7` (`2026-12-10`), `v5.24.6` (`2026-11-25`), `v5.24.5` (`2026-11-03`), `v5.24.4` (`2026-09-15`), and `v5.24.3` (`2026-08-10`), pushed `2026-12-24`.
* **Security file observation:** No root `SECURITY.md` observed on `HEAD` (`master`), and GitHub GraphQL returned `securityPolicyUrl: null`.
* **CI integrations:** Bundles `github-action/`, CircleCI `orb/` (`release-orb.sh`), and `fairwinds-insights.yaml`.

---

## Core Concepts and Technical Mechanisms

* **Deprecated API detection (`cmd/`, `pkg/`, `versions.yaml`, `embed.go`):** Embeds curated Kubernetes API deprecation metadata directly into the Go binary for offline checks.
* **Extremely low open backlog (`5` open issues across `2,622` stars):** Reflects razor-sharp single-purpose scope and active upkeep.
* **Rapid patch cadence (`v5.24.7`, `v5.24.6`, `v5.24.5`, `v5.24.4`, `v5.24.3`):** Five releases shipped across four months through December `2026`.
* **Built-in CI wrappers (`github-action/`, `orb/`, `release-orb.sh`):** Drops cleanly into GitHub Actions and CircleCI upgrade gates.
* **Automated dependency & release hygiene (`renovate.json`, `.goreleaser.yml`, `.licenserc.yaml`):** Keeps Go releases, license checks, and version bumps automated.
* **End-to-end validation (`e2e/`, `Dockerfile`, `Makefile`):** Tests manifest and version-matrix scanning automatically.
* **Code ownership & pre-commit checks (`CODEOWNERS`, `.pre-commit-config.yaml`, `CODE_OF_CONDUCT.md`):** Preserves consistent review and formatting checks.
* **Vendor SaaS bridge (`fairwinds-insights.yaml`):** Integrates optionally with commercial Fairwinds Insights reporting.
* **No published security policy:** Root omits `SECURITY.md` and GitHub reports `securityPolicyUrl: null`.
* **Fast Kubernetes upgrade companion:** Catches removed `apiVersions` before cluster minor upgrades break production rollouts.
* **Why Sharbh uses it as Interop:** Sharbh keeps domain-specific Kubernetes upgrade linters out of its core ADE binary and classifies **`Apache-2.0`** `Pluto` strictly as an optional CI/upgrade-check **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    YAML["K8s Manifests / Helm Outputs"] --> Pluto["Pluto CLI (v5.24.7)"]
    Meta["Embedded versions.yaml (embed.go)"] --> Pluto
    CI["github-action/ & orb/"] --> Pluto
    Pluto --> Gate["Upgrade Deprecation Report"]
    Sharbh["Sharbh / srx-verify (CI Interop)"] --> Pluto
```

---

## Release Notes and Feature Evolution

* **`v5.24.7` (`2026-12-10`, pushed `2026-12-24`, `2,622` stars, `Apache-2.0`):** Latest patch after `v5.24.6` (`2026-11-25`), `v5.24.5` (`2026-11-03`), `v5.24.4` (`2026-09-15`), and `v5.24.3` (`2026-08-10`).
* **Strong `v5.x` maturity:** Monthly maintenance keeps `versions.yaml` aligned with upstream Kubernetes releases.
* **Minimal defect queue (`5` open issues):** One of the lowest issue ratios across Section 16B CLI scanners.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `versions.yaml`, `github-action/`, `orb/`, `fairwinds-insights.yaml`, `.goreleaser.yml`, and `go.mod`.
* **Security scope:** Run static manifest checks offline without cluster credentials when possible, use read-only RBAC for live cluster scans, pin `v5.24.7` container/action SHAs, and track the missing security policy (`securityPolicyUrl: null`).
* **Keybindings:** None; headless CLI and CI action.

---

## Developer Workflow Analysis

1. **Pin `v5.24.7` in CI:** Run via `github-action/` or verified binary digest against rendered YAML.
2. **Pass target Kubernetes version:** Check upcoming cluster minor targets before scheduling maintenance windows.
3. **Remediate deprecated kinds:** Update stale manifests ahead of control-plane upgrades.
4. **Archive receipts:** Store pinned `v5.24.7` tags and deprecation-free reports inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,622` stars, `143` forks, and `5` open issues on `FairwindsOps/pluto` (`Apache-2.0`).
* **Scan throughput & memory footprint:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI process).

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **No security policy published:** Root has no `SECURITY.md` and GitHub reports `securityPolicyUrl: null`.
* **Unpinned CI action risk:** Consuming `github-action/` by floating tag exposes CI pipelines to upstream changes.
* **Live-cluster read RBAC:** In-cluster scanning requires read permissions across API groups, widening credential exposure if misused.

---

## Architectural Trade-offs and Limitations

* **Static embedded `versions.yaml` vs. live API discovery:** Fast offline CI scanning (`embed.go`), requires keeping `Pluto` updated for newly deprecated Kubernetes versions.
* **Focused deprecation checker vs. `Polaris` / `kube-bench`:** Catches removed `apiVersions` cleanly without replacing full security or CIS benchmark auditing.
* **External `Interop` vs. embedded runtime:** Sharbh keeps Kubernetes upgrade scanners strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Ultra-lean **`Apache-2.0`** deprecation scanner (`2,622` stars). | No `SECURITY.md`; `securityPolicyUrl` is `null`. |
| Only `5` issues, `embed.go`, `v5.24.7` cadence. | Covers API deprecations only (not full security). |

| Opportunities | Threats |
| :--- | :--- |
| Fits every pre-upgrade K8s CI pipeline cleanly. | Built-in `kubectl` warnings catch basic cases. |
| Offline `versions.yaml` works inside air-gapped CI. | Floating CI action tags add supply-chain risk. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Pluto` as a lean remote/CI Kubernetes upgrade-gate **`Interop`** target beside `Polaris`, `Krew`, and `kube-bench` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Pluto (`v5.24.7`) | Polaris | kube-bench | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI/action) | Go (CLI/webhook) | Go (CLI/job) | Pure Rust (`srx-verify`) |
| Primary focus | Deprecated `apiVersions` | Best-practice checks | CIS K8s benchmarks | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams keep the binary/action pinned ahead of cluster upgrades.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants automated CI gates blocking deprecated Kubernetes `apiVersions` before upgrades (`v5.24.7`).
* **SRE / operator:** Wants offline-capable scanning via embedded `versions.yaml` with minimal maintenance (`5` issues).
* **Developer:** Wants clear PR failure messages pointing to removed manifest fields early.
* **Switching costs and lock-in:** Very low — stateless CLI tool with zero cluster CRDs or persistent data.

---

## STRIDE Threat Model

| Category | Risk in Pluto (`v5.24.7`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Floating CI action tag serves bad binary | Pin `github-action/` to immutable commit SHA |
| **Tampering** | Stale `versions.yaml` hides real removals | Enforce monthly `v5.24.x` updates in CI |
| **Repudiation** | Missing record of skipped scan warnings | Store exit status and reports in `srx-verify` |
| **Information Disclosure** | Live scan token exposes cluster objects | Prefer offline manifest scanning in CI |
| **Denial of Service** | Massive manifest tree slows CI run | Scope scan paths to changed chart directories |
| **Elevation of Privilege** | Broad kubeconfig granted to live scanner | Use minimal read-only RBAC for cluster mode |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Outdated `versions.yaml` | High | Medium | Missed API removal on upgrade | Release age check | Upgrade `Pluto` to latest `v5.24.x` |
| Unpinned CI action | High | Low | Pipeline supply-chain risk | CI lint check | Pin SHA256/commit digest |
| Missing `SECURITY.md` contact | Low | Low | Delayed vuln disclosure | Governance audit | Track upstream issues & advisories |
| False negative on CRD APIs | Medium | Medium | Post-upgrade reconcile fail | Staging cluster test | Combine with staging dry-run |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform, DevOps, and SRE teams preparing cluster version upgrades. |
| **Positioning & Messaging** | Markets discovering deprecated `apiVersions` in Kubernetes (`FairwindsOps/pluto`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`2,622` stars), `github-action/`, CircleCI `orb/`, and Homebrew. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); feeds optional Fairwinds Insights SaaS (`fairwinds-insights.yaml`). |
| **Sales Motion & Adoption Loop** | Adopted directly as a drop-in pre-upgrade CI check. |
| **Ecosystem, Partnerships & Moats** | `2,622` stars, `embed.go`, tiny `5`-issue queue, strong Fairwinds OSS catalog. |
| **Retention, Expansion & Risks** | Native API warnings and umbrella scanners overlap simple checks. |

### Sharbh Counter-GTM Playbook

* **Zero cluster-linter bloat:** Keep Kubernetes upgrade scanners outside local ADE core binaries.
* **Clean CI `Interop`:** Record pinned `v5.24.7` SHAs and offline scan receipts in `srx-verify` (`ADR-0008`).
* **Policy transparency:** Flag the missing `SECURITY.md` and `securityPolicyUrl: null` honestly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Pluto Effective Today

* Provides a crisp **`Apache-2.0`** Kubernetes deprecation scanner (`v5.24.7`, `2,622` stars, `143` forks, `5` issues) with `embed.go`, `versions.yaml`, `github-action/`, `orb/`, and `e2e/`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped CI `Interop`:** Runs `pluto` strictly out-of-process in CI or upgrade pipelines (`ADR-0008`).
* **Upgrade receipts:** Records pinned `v5.24.7` SHAs, offline outputs, and missing security-policy note inside `srx-verify`.
* **Peer alignment:** Sits beside `Polaris`, `Krew`, and `kube-bench` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Consuming floating CI action tags without immutable SHA pins.
* Granting unnecessary live cluster credentials when static offline scanning suffices.
* Publishing repos without a root vulnerability disclosure policy.

---

## Primary Sources

* [FairwindsOps/pluto Repository (Apache-2.0)](https://github.com/FairwindsOps/pluto)
* [Fairwinds Official Site](https://fairwinds.com)
* [Pluto `v5.24.7` Release Notes](https://github.com/FairwindsOps/pluto/releases/tag/v5.24.7)
* [Pluto `LICENSE` (Apache-2.0)](https://github.com/FairwindsOps/pluto/blob/master/LICENSE)

---

## Cross-References

* [Polaris Dossier](../polaris/README.md)
* [Krew Dossier](../krew/README.md)
* [kube-bench Dossier](../kube-bench/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
