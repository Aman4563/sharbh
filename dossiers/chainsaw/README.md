# Chainsaw

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kyverno/chainsaw](https://github.com/kyverno/chainsaw) *(`kyverno.github.io/chainsaw/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** declarative Kubernetes end-to-end testing CLI (`main.go`, `pkg/`, `testdata/`, `website/`, `hack/`, `.crds/`, `.schemas/`, `.docs/`, `.release-notes/`, `.vscode/`, `.assets/`, `chainsaw.rb`, `go.mod`, `go.sum`, `Makefile`, `requirements.txt`, `ADOPTERS.md`, `CODEOWNERS`, `CODE_OF_CONDUCT.md`, `LICENSE`, `MAINTAINERS.md`, `ROADMAP.md`, `.golangci.yml`, `.goreleaser.yaml`, `.ko.yaml`, `codecov.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Chainsaw** (`kyverno/chainsaw`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kyverno/chainsaw` | SPDX `Apache-2.0` | release `v0.2.15` | stars `640` | pushed `2026-12-24` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `chainsaw` Go CLI (`main.go`, `pkg/`) plus Homebrew formula `chainsaw.rb`. |
| **TUI** | None | Headless declarative Kubernetes E2E test runner CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `.schemas/` JSON/CRD schemas and `.vscode/` configs for YAML editing. |
| **Web** | None | Documentation hosted at `kyverno.github.io/chainsaw/` (`website/`, `.docs/`). |
| **Mobile** | None | Kubernetes CI/E2E test runner only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `640` stars, `109` forks, and `39` open issues on `kyverno/chainsaw` (`main` branch).
* **Verified releases & cadence note:** Latest stable `v0.2.15` (`2026-05-06`, ~7-month stable tag gap despite commits pushed `2026-12-24`), with pre-release `v0.2.16-beta.1` (`2026-12-23`), `v0.2.15-beta.4` (`2026-05-06`), and `v0.2.15-beta.3` (`2026-01-13`).
* **No root `SECURITY.md` observed:** Top-level tree check returned `LICENSE`, `ADOPTERS.md`, `CODEOWNERS`, `MAINTAINERS.md`, and `ROADMAP.md`, with no root `SECURITY.md` visible.
* **Schema & container tooling:** Ships `.crds/`, `.schemas/`, `.ko.yaml`, `.goreleaser.yaml`, and `chainsaw.rb`.

---

## Core Concepts and Technical Mechanisms

* **Declarative K8s E2E runner (`main.go`, `pkg/`):** Executes Kubernetes integration tests, assertions, and cleanups directly from structured YAML specs.
* **CRD & schema validation (`.crds/`, `.schemas/`):** Publishes machine-readable definitions powering IDE autocomplete and static test linting.
* **Cross-platform packaging (`.goreleaser.yaml`, `.ko.yaml`, `chainsaw.rb`):** Distributes standalone binaries, container images, and Homebrew installs seamlessly.
* **Active beta progress (`v0.2.16-beta.1`, `v0.2.15`):** Shows renewed late-December `2026` release activity following a ~7-month stable pause.
* **Lean backlog (`39` open issues, `640` stars):** Clean maintenance footprint matching its focused test-runner scope.
* **Governance & roadmap docs (`ADOPTERS.md`, `CODEOWNERS`, `MAINTAINERS.md`, `ROADMAP.md`):** Documents ownership under the `kyverno` ecosystem transparently.
* **Fixture suite (`testdata/`, `hack/`, `Makefile`):** Validates declarative test assertions and error reporting end to end.
* **Docs & release notes (`website/`, `.docs/`, `.release-notes/`, `requirements.txt`):** Keeps operator docs and version notes co-located with source.
* **Go lint & coverage (`.golangci.yml`, `codecov.yml`):** Guards static code quality and test coverage on pull requests.
* **Clean Go module (`go.mod`, `go.sum`):** Builds standalone without external daemon servers or cluster-side agents.
* **Why Sharbh uses it as Interop:** Sharbh runs local Rust unit and integration tests natively, and classifies **`Apache-2.0`** `Chainsaw` strictly as an optional Kubernetes E2E-testing **`Interop`** CLI for operator and manifest validation (`ADR-0008`).

```mermaid
flowchart LR
    Tests["YAML E2E Tests (.schemas/)"] --> CLI["chainsaw CLI (v0.2.15)"]
    CLI --> Cluster["Disposable kind / k3d Cluster"]
    Kyv["Kyverno / KWOK (Peers)"] --> Cluster
    CLI --> Report["Pass / Fail Test Output"]
    Sharbh["Sharbh / srx-verify (K8s E2E Interop)"] --> Report
```

---

## Release Notes and Feature Evolution

* **`v0.2.15` (`2026-05-06`) & `v0.2.16-beta.1` (`2026-12-23`, pushed `2026-12-24`, `640` stars, `Apache-2.0`):** Pre-release `v0.2.16-beta.1` ends a ~7-month quiet stretch after `v0.2.15`.
* **Focused `v0.2.x` evolution:** Pre-1.0 API maturity means teams should pin exact patch/beta versions inside CI pipelines.
* **Tidy backlog (`39` open issues, `109` forks):** Fast, approachable repository under the `kyverno` org.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Declarative test YAML validated by `.schemas/` and `.crds/`, `chainsaw.rb`, `.goreleaser.yaml`, `.ko.yaml`, and `go.mod`.
* **Security scope:** Point `chainsaw` strictly at disposable CI clusters (`kind`, `k3d`, or ephemeral namespaces), review YAML test steps that invoke shell scripts or commands before executing untrusted repos, pin `v0.2.15` (not mutable tags), and note the absent root `SECURITY.md`.
* **Keybindings:** None; headless CLI test runner.

---

## Developer Workflow Analysis

1. **Author declarative specs:** Write Kubernetes apply/assert/cleanup test steps with `.schemas/` validation in the editor.
2. **Target disposable cluster:** Bind `kubeconfig` to a throwaway `kind` or `k3d` cluster (never production).
3. **Run `chainsaw` in CI:** Execute `v0.2.15` against operator PRs and collect deterministic pass/fail logs.
4. **Archive verification receipts:** Store pinned CLI versions, cluster versions, and test outputs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `640` stars, `109` forks, and `39` open issues on `kyverno/chainsaw` (`Apache-2.0`).
* **E2E suite execution overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **CLI peak RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check GitHub Security Advisories and NVD for current CVEs (no CVEs invented). Also note no root `SECURITY.md` appeared in the `HEAD` tree listing.
* **Untrusted test step execution:** Declarative Kubernetes test suites can deploy privileged pods or execute command hooks against active kubeconfigs.
* **7-month stable release gap:** Production CI teams wait on `v0.2.16-beta.1` promotion after `v0.2.15` (`2026-05-06`).
* **Pre-1.0 schema drift:** Occasional CRD/schema tweaks require pinning exact CLI releases alongside test YAML.

---

## Architectural Trade-offs and Limitations

* **Declarative YAML E2E vs. Go test code:** Lowers authoring friction for Kubernetes operators compared to hand-written Go harnesses, while offering less general-purpose debugging than native code.
* **Client-side CLI vs. cluster-side daemon:** Leaves zero persistent agents inside test clusters, improving cleanup over operator-hosted test runners.
* **External `Interop` vs. embedded runtime:** Sharbh keeps Kubernetes E2E runners strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** declarative K8s E2E CLI (`640` stars). | No root `SECURITY.md` observed in repository listing. |
| `.schemas/`, `.crds/`, `chainsaw.rb`, `39` open issues. | ~7-month gap between `v0.2.15` and `v0.2.16-beta.1`. |

| Opportunities | Threats |
| :--- | :--- |
| Ideal companion for `Kyverno`, `Kubebuilder`, and `kind`. | Go native test suites (`envtest`) cover many operator needs. |
| Zero cluster-side daemon makes CI cleanup effortless. | Pre-1.0 status slows strict enterprise standardization. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Chainsaw` as an optional disposable CI Kubernetes E2E **`Interop`** CLI beside `Kyverno`, `Kubebuilder`, and `KWOK` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Chainsaw (`v0.2.15`) | KWOK (`v0.8.0`) | Kubebuilder (`v4.16.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI) | Go (sim CLI/ctrl) | Go (CLI + SDK) | Pure Rust (`srx-verify`) |
| Primary focus | Declarative K8s E2E | Fake-node scale sim | Operator scaffolding | Local-first ADE |
| Idle RAM / footprint | N/A (CI CLI) | `Unmeasured` | N/A (CLI tool) | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund ephemeral CI cluster runtime only.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants readable YAML E2E tests for operators, policies, and Helm charts without verbose Go boilerplate.
* **Developer:** Wants `.schemas/` autocomplete and fast Homebrew (`chainsaw.rb`) installs for local `kind` checks.
* **Operator / QA:** Wants deterministic cleanup and crisp failure diffs in CI logs (`39` open issues).
* **Switching costs and lock-in:** Low — test suites stay small standalone YAML assets targeting standard Kubernetes APIs.

---

## STRIDE Threat Model

| Category | Risk in Chainsaw (`v0.2.15`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unpinned binary downloads compromised CLI | Pin `v0.2.15` release digests in CI |
| **Tampering** | Untrusted PR edits test steps/hooks | Review PR test YAML before privileged CI runs |
| **Repudiation** | Missing link between test and cluster | Archive CLI version and logs in `srx-verify` |
| **Information Disclosure** | Test logs dump secret YAML resources | Use synthetic secrets inside disposable clusters |
| **Denial of Service** | Stuck cleanup leaks namespaces/pods | Destroy ephemeral CI clusters after every job |
| **Elevation of Privilege** | Test applies against ambient prod context | Enforce isolated throwaway kubeconfig in CI |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Wrong kubeconfig targeted | Critical | Low | Mutates non-test cluster | Context preflight gate | Isolate ephemeral CI kubeconfigs |
| Untrusted hook in test YAML | High | Medium | CI runner compromise | PR diff review | Sandbox runner and block unreviewed hooks |
| Pre-1.0 schema break | Low | Medium | Failing test parse | `.schemas/` lint check | Pin exact `v0.2.15` release version |
| Missing `SECURITY.md` delay | Low | Low | Slower advisory routing | Security review | Use `kyverno` org private advisory |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes operator, policy, and platform engineering teams running declarative E2E CI. |
| **Positioning & Messaging** | Markets declarative Kubernetes end-to-end testing (`kyverno.github.io/chainsaw/`). |
| **Distribution & Acquisition Channels** | Distributed via `kyverno/chainsaw` (`640` stars), `chainsaw.rb`, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); zero commercial SaaS dependency. |
| **Sales Motion & Adoption Loop** | Adopted organically by `Kyverno` and operator teams replacing ad-hoc bash E2E scripts. |
| **Ecosystem, Partnerships & Moats** | `kyverno` ecosystem trust, `.schemas/` IDE UX, and zero cluster-side daemon overhead. |
| **Retention, Expansion & Risks** | Pre-1.0 cadence and modest community size (`640` stars) limit broad awareness. |

### Sharbh Counter-GTM Playbook

* **Zero local runtime bloat:** Run native Rust tests inside Sharbh without spawning Kubernetes clusters unnecessarily.
* **Clean optional `Interop`:** Invoke `Chainsaw` strictly against ephemeral CI clusters (`ADR-0008`).
* **Disclosure candor:** Flag the absent root `SECURITY.md` and ~7-month stable gap transparently.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Chainsaw Effective Today

* Provides a crisp **`Apache-2.0`** declarative Kubernetes E2E CLI (`640` stars, `39` open issues) with `.schemas/`, `.crds/`, `chainsaw.rb`, and zero cluster-side daemon overhead.

### 2. How Sharbh Outperforms or Uses It

* **Scoped CI `Interop`:** Keeps declarative Kubernetes E2E runners strictly out-of-process (`ADR-0008`).
* **Safety receipts:** Enforces isolated disposable kubeconfigs and records pinned CLI logs in `srx-verify`.
* **Peer alignment:** Sits beside `Kyverno`, `KWOK`, and `Kubebuilder` dossiers in Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Running declarative E2E test suites against ambient developer or production kubeconfigs.
* Executing unreviewed YAML command hooks from untrusted pull requests.
* Depending on mutable pre-1.0 tags inside reproducible verification pipelines.

---

## Primary Sources

* [kyverno/chainsaw Repository (Apache-2.0)](https://github.com/kyverno/chainsaw)
* [Chainsaw Documentation](https://kyverno.github.io/chainsaw/)
* [Chainsaw `v0.2.15` Release Notes](https://github.com/kyverno/chainsaw/releases/tag/v0.2.15)
* [Chainsaw `LICENSE` (Apache-2.0)](https://github.com/kyverno/chainsaw/blob/main/LICENSE)

---

## Cross-References

* [Kyverno Dossier](../kyverno/README.md)
* [KWOK Dossier](../kwok/README.md)
* [Kubebuilder Dossier](../kubebuilder/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
