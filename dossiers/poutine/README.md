# Poutine

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [boostsecurityio/poutine](https://github.com/boostsecurityio/poutine)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`module github.com/boostsecurityio/poutine`, `go 1.26.0`) static CI/CD build-pipeline security scanner for GitHub Actions and GitLab CI workflows (`cmd/`, `docs/`, `Dockerfile`, `MAINTAINERS.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Poutine** (`boostsecurityio/poutine`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `boostsecurityio/poutine` | SPDX `Apache-2.0` | release `v1.1.7` | stars `555` | pushed `2026-12-14` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `poutine` static scanner CLI (`cmd/`) inspecting local repos or remote CI workflows. |
| **TUI** | None | Non-interactive CLI output; no terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Repository `docs/` only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `555` stars, `48` forks, `9` open issues, and `11` open PRs on `boostsecurityio/poutine` (`main` branch, HEAD `5816b278bd` committed and pushed `2026-12-14`).
* **Verified releases:** Latest **`v1.1.7`** (`2026-12-14`), after `v1.1.6` (`2026-05-22`), `v1.1.5` (`2026-05-22`), and `v1.1.4` (`2026-04-17`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; ships `MAINTAINERS.md`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Static CI/CD pipeline analyzer (`cmd/`):** Scans GitHub Actions and GitLab CI YAML definitions for supply-chain misconfigurations, injection sinks, and unsafe trigger patterns without executing workflows.
* **Pure-Go CLI distribution (`go 1.26.0`, `github.com/boostsecurityio/poutine`):** Compiles into a portable single binary suitable for local pre-commit checks and CI gates.
* **Regex compilation optimization (`IsValidGitURL`, `#446`):** Hoisted SCP git URL regex compilation to package level in `v1.1.7` to cut repeated formatter allocations.
* **Module hygiene (`#441`):** Cleaned `go.mod` dependencies via `go mod tidy` inside `v1.1.7`.
* **Workflow poisoning detection:** Identifies `pull_request_target` checkouts, unpinned third-party actions, and untrusted script interpolations across CI graphs.
* **GitHub Actions & GitLab CI coverage:** Targets the two most widely adopted CI workflow formats through declarative rule evaluation.
* **Formatter output support (`formatters/`):** Emits machine-readable findings ready for CI gating and `srx-verify` ingestion.
* **Container packaging (`Dockerfile`):** Ships ready-to-run scanner images for ephemeral CI pipeline jobs.
* **Maintainer governance (`MAINTAINERS.md`, `docs/`):** Tracks lightweight project stewardship with only `9` open issues.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `boostsecurityio/poutine`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `Poutine` strictly as an optional external CI-security **`Interop`** linter (`ADR-0008`).

```mermaid
flowchart LR
    Repo["Git Repo (.github/workflows / .gitlab-ci.yml)"] --> Poutine["poutine CLI (v1.1.7)"]
    Poutine --> Rules["Static Supply-Chain Rule Engine"]
    Rules --> Report["Findings / CI Gate"]
    Sharbh["Sharbh / srx-verify (CI Audit Interop)"] --> Report
```

---

## Release Notes and Feature Evolution

* **`v1.1.7` (`2026-12-14`, `main` `5816b278bd`, `555` stars, `Apache-2.0`):** Hoisted SCP git URL regex to package level in `IsValidGitURL` (`#446`) and tidied `go.mod` (`#441`).
* **`v1.1.6` & `v1.1.5` (`2026-05-22`):** Previous maintenance patches following `v1.1.4` (`2026-04-17`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `poutine` CLI flags (`cmd/`) and rule/suppression settings documented inside `docs/`.
* **Trust scope:** Read-only static analyzer scanning untrusted CI YAML; never execute workflow scripts during analysis and pin scanner image digests to **`v1.1.7+`**.
* **Keybindings:** None; non-interactive CLI.

---

## Developer Workflow Analysis

1. **Run local scan:** Execute `poutine` **`v1.1.7+`** against `.github/workflows` or `.gitlab-ci.yml` before opening pull requests.
2. **Triage findings:** Pin unpinned actions, eliminate untrusted script interpolations, and isolate privileged PR triggers.
3. **Gate CI merges:** Run inside non-privileged CI jobs producing machine-readable reports.
4. **Archive receipts:** Store `v1.1.7+` scan outputs and suppression justifications inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `555` stars, `48` forks, `9` open issues, and `11` open PRs on `boostsecurityio/poutine` (`Apache-2.0`).
* **Scan wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Go CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `boostsecurityio/poutine`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repo root.
* **Episodic release cadence:** Seven-month gap between `v1.1.6` (`2026-05-22`) and `v1.1.7` (`2026-12-14`) can delay new CI vulnerability rules.
* **False-positive tuning:** Complex dynamic reusable workflows occasionally require explicit suppressions.

---

## Architectural Trade-offs and Limitations

* **Static CI linting vs. runtime protection:** Catches pipeline bugs cheaply before merge, but cannot detect runtime secret leaks or compromised external runners.
* **Focused CI scope:** Targets GitHub Actions and GitLab CI; excludes other CI orchestrators like Tekton or Jenkins.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `555` stars, `0` GHSAs. | No root `SECURITY.md` file. |
| Fast static GHA/GitLab CI checks. | Episodic release tempo (`May`->`Dec`). |

| Opportunities | Threats |
| :--- | :--- |
| Prevents `pull_request_target` attacks. | Dynamic workflows evading static rules. |
| Simple single-binary CI drop-in. | Overlap with `zizmor` / actionlint tools. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Poutine` strictly as an optional external CI/CD workflow **`Interop`** scanner (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Poutine (`v1.1.7`) | OPA Regal (`v0.45.0`) | regclient (`v0.12.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.0`) | Go (`go 1.27.0`) | Go (`go 1.26.0`) | Pure Rust |
| Primary role | CI/CD workflow scanner | Rego linter & LSP | OCI registry CLI/mirror | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; negligible CI compute cost preventing costly pipeline-compromise incidents.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Audits organization-wide GitHub Actions and GitLab CI workflows automatically for supply-chain antipatterns.
* **SRE / operator:** Flags unpinned action SHAs and privileged PR triggers before they enter production branches.
* **Developer:** Catches workflow injection bugs locally with `poutine` **`v1.1.7+`** before pushing commits.
* **Switching costs and lock-in:** Low — stateless static linter with zero runtime dependencies; migration friction involves porting rule suppressions, and churn triggers include slow rule updates or adopting Rust-native CI linters.

---

## STRIDE Threat Model

| Category | Risk in Poutine (`v1.1.7`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unpinned CI scanner image | Pin `v1.1.7+` SHA256 digest in CI |
| **Tampering** | Malicious repo suppresses rules | Enforce centrally managed rule configs |
| **Repudiation** | Skipped/missing scan record | Archive reports inside `srx-verify` |
| **Information Disclosure** | Over-scoped GitHub token on scan | Use read-only minimal repo token |
| **Denial of Service** | Slow regex parsing on huge YAML | Run **`v1.1.7+`** (`#446` regex hoist) |
| **Elevation of Privilege** | False sense of complete CI security | Pair with branch protections & reviews |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Missed dynamic workflow injection | High | Medium | Compromised CI runner | Runtime/peer review | Harden triggers & add manual gate |
| Suppressed real finding | Medium | Medium | Accepted unsafe workflow | Suppression audit | Require owner approval on ignores |
| Missing `SECURITY.md` disclosure | Low | Low | Slow vuln triage | Repo hygiene check | Track BoostSecurity advisories |
| Stale action-rule DB | Low | Medium | Missed new GHA patterns | Release age check | Pair with complementary scanners |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AppSec and DevSecOps teams securing GitHub Actions and GitLab CI fleets. |
| **Positioning & Messaging** | Open-source static security scanner detecting supply-chain flaws in CI/CD pipelines. |
| **Distribution & Acquisition Channels** | Distributed via `boostsecurityio/poutine` (`555` stars), GitHub Releases, and Docker. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community tool supporting BoostSecurity brand. |
| **Sales Motion & Adoption Loop** | Zero-friction CLI drop-in catching critical `pull_request_target` flaws immediately. |
| **Ecosystem, Partnerships & Moats** | Clean GitHub Actions + GitLab CI focus and `v1.1.7` simplicity. |
| **Retention, Expansion & Risks** | Episodic release pace and rising competition from newer CI linters. |

### Sharbh Counter-GTM Playbook

* **Zero external Go binary in core:** Keep CI scanners strictly external to Sharbh's pure-Rust workspace (`ADR-0008`).
* **Enforce findings in `srx-verify`:** Pair static workflow checks with Sharbh's own fail-closed hook rules.
* **Peer alignment:** Sits beside `chainloop`, `regal`, and `tekton-chains`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Poutine Effective Today

* Focused **`Apache-2.0`** static CI/CD workflow scanner (`555` stars, `48` forks, `9` open issues, `v1.1.7`) supporting GitHub Actions and GitLab CI on `go 1.26.0`, regex hoisting (`#446`), `MAINTAINERS.md`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External CI-audit `Interop`:** Invokes `poutine` out-of-process and archives findings in `srx-verify` (`ADR-0008`).
* **Defense-in-depth:** Complements Sharbh's native pure-Rust hooks preventing PR-head override attacks.
* **Peer alignment:** Sits beside `chainloop`, `regal`, and `regclient`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Treating static workflow lints as substitutes for strict runner isolation and secret scoping.
* Missing root `SECURITY.md` disclosure policy in security tooling.
* Allowing untrusted repositories to override scanner suppression configs silently.

---

## Primary Sources

* [boostsecurityio/poutine Repository (Apache-2.0)](https://github.com/boostsecurityio/poutine)
* [Poutine `v1.1.7` Release Notes](https://github.com/boostsecurityio/poutine/releases/tag/v1.1.7)

---

## Cross-References

* [Chainloop Dossier](../chainloop/README.md)
* [OPA Regal Dossier](../regal/README.md)
* [regclient Dossier](../regclient/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
