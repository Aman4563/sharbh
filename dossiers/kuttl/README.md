# KUTTL

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kudobuilder/kuttl](https://github.com/kudobuilder/kuttl)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `google/cel-go v0.31.0`, `Masterminds/sprig/v3`, `Masterminds/semver/v3`, `go.opentelemetry.io/otel/trace v1.47.0`, `spf13/pflag v1.1.0`) declarative Kubernetes Operator test harness (`cmd/kubectl-kuttl/main.go`, `internal/kuttlctl/cmd/test.go`, `pkg/`, `crds/`, `config/`, `docs/`, `keps/`, `kuttl-test.yaml`, `SECURITY_CONTACTS`, `.goreleaser.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **KUTTL** (`kudobuilder/kuttl`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kudobuilder/kuttl` | SPDX `Apache-2.0` | release `v0.29.0` | stars `829` | pushed `2026-12-21` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kubectl-kuttl` plugin and standalone CLI (`cmd/kubectl-kuttl/main.go`, `internal/kuttlctl/cmd/test.go`). |
| **TUI** | None | Streaming CLI test output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | CLI test runner; no bundled IDE extension. |
| **Web** | None | Docs live in `docs/`; emits JSON/XML CI reports. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `829` stars, `108` forks, `114` open issues, and `14` open PRs on `kudobuilder/kuttl` (`main` branch, HEAD `1010dcf5fd` committed `2026-12-14`, pushed `2026-12-21`).
* **Verified releases:** Latest **`v0.29.0`** (`2026-11-19`), after `v0.28.0` (`2026-10-22`), `v0.27.0` (`2026-09-23`), and `v0.26.0` (`2026-05-11`).
* **CLI flags (`internal/kuttlctl/cmd/test.go`):** `--report` (`JSON` or `XML`, default report name `kuttl-report`), auto-discovers `kuttl-test.yaml` when present in working directory, KIND context selection (`DefaultKINDContext`), embedded API server mode or existing cluster mode.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Declarative YAML test suites (`kuttl-test.yaml`, `pkg/`):** Runs numbered step, assert, and error YAML files to validate Kubernetes operators and arbitrary cluster objects without writing Go test boilerplate.
* **Flexible cluster backends:** Connects to an existing Kubernetes cluster, provisions/uses a KIND cluster (`DefaultKINDContext`), or starts an embedded Kubernetes API server for fast local feedback.
* **Lifecycle hooks and selectors (`v0.28.0`–`v0.29.0`):** Supports test-case `preCleanup` commands (`#739`), `TestCase`/`TestRunSelector` skip filters (`#730`), and failure collectors running even on early step errors (`#735`).
* **Failure diagnostics (`v0.28.0`):** Dumps remaining namespace contents when deletion times out (`#737`) to expose stuck finalizers.
* **CEL & templating (`cel-go v0.31.0`, `sprig/v3`):** Evaluates expressions alongside declarative assertions and emits OpenTelemetry trace spans (`otel/trace v1.47.0`).
* **Ephemeral namespace naming (`v0.26.0`):** Uses shorter `kuttl-<random>` namespaces instead of `kuttl-test-<random>` and retries transient API errors inside wait/poll loops.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `KUTTL` strictly as an optional external Kubernetes operator-testing **`Interop`** CLI (`ADR-0008`).

```mermaid
flowchart LR
    CLI["kubectl-kuttl (v0.29.0)"] -->|"kuttl-test.yaml"| Suite["Step / Assert / Error YAML"]
    CLI -->|"Apply & Poll"| Cluster["Existing / KIND / API Server"]
    Cluster -->|"preCleanup / Dump"| Report["JSON / XML Report + OTel"]
    Sharbh["Sharbh / srx-verify (Test Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v0.29.0` (`2026-11-19`, pushed `2026-12-21`, `829` stars, `Apache-2.0`):** Added test-case `preCleanup` commands (`#739`) and bumped `otel/trace` to `v1.47.0` and `pflag` to `v1.1.0`.
* **`v0.28.0` (`2026-10-22`):** Added `TestCase`/`TestRunSelector` skip support (`#730`), remaining namespace dump on deletion timeout (`#737`), and collectors on early step errors (`#735`).
* **`v0.27.0` (`2026-09-23`):** Enabled `thelper` linter (`#723`) to fix logger prefixes in test output.
* **`v0.26.0` (`2026-05-11`):** Shortened ephemeral namespaces to `kuttl-<random>` and added retries for transient API errors in wait/poll loops.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `kuttl-test.yaml` (auto-loaded if present), CRD schemas in `crds/`, and CLI flags in `internal/kuttlctl/cmd/test.go`.
* **Key settings:** `--report` (`JSON` or `XML`), report name (`kuttl-report`), `TestRunSelector`, `preCleanup`, KIND context, and ephemeral namespace mode.
* **Security scope:** Run against isolated KIND/ephemeral test clusters, avoid pointing default kubeconfigs at production, audit `preCleanup` / command hooks in untrusted PRs, pin `v0.29.0` digests, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; CLI test runner.

---

## Developer Workflow Analysis

1. **Author test cases:** Create YAML step, assert, and error manifests referenced from `kuttl-test.yaml`.
2. **Select cluster target:** Run `kubectl kuttl test ./test/integration/ --report xml` against KIND or an isolated test cluster.
3. **Debug failures:** Inspect early-step collector output and stuck-namespace dumps (`#737`) when teardowns time out.
4. **Archive receipts:** Store `kuttl-report` JSON/XML artifacts and `v0.29.0` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `829` stars, `108` forks, `114` open issues, and `14` open PRs on `kudobuilder/kuttl` (`Apache-2.0`).
* **Test-suite wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (CLI test harness process).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `kudobuilder/kuttl`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` without a root `SECURITY.md`.
* **Arbitrary command execution in tests:** Test suites with `preCleanup` (`v0.29.0`) or step commands execute shell commands locally, so untrusted PR test suites require CI sandboxing.
* **Report flag edge cases and backlog:** Unrecognized `--report` values log warnings and skip or default report generation rather than failing fast in every path; `114` open issues remain.

---

## Architectural Trade-offs and Limitations

* **KUTTL vs. Chainsaw:** KUTTL offers mature KUDO-lineage simplicity for step/assert/error YAML testing, while Chainsaw targets newer declarative Kubernetes E2E workflows with broader CEL expression features.
* **Cluster cleanup latency:** Stuck finalizers delay ephemeral namespace deletion until timeout dumps trigger (`v0.28.0`).
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `829` stars, active `2026` releases. | No root `SECURITY.md`; `114` open issues. |
| KIND/API-server modes; OTel + JSON/XML reports. | Arbitrary commands in test YAML hooks. |

| Opportunities | Threats |
| :--- | :--- |
| Fast declarative operator regression suites. | Competition from newer E2E tool `chainsaw`. |
| `preCleanup` + timeout dumps ease CI triage. | Silent mis-set `--report` warnings in CI. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `KUTTL` strictly as an optional external Kubernetes operator-testing **`Interop`** tool run inside isolated test clusters (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | KUTTL (`v0.29.0`) | Chainsaw | Popeye (`v0.22.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.0`) | Go CLI | Go (`go 1.23.0`) | Pure Rust (`srx-verify`) |
| Primary role | Declarative operator tests | Declarative K8s E2E tests | Live cluster linter | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb ephemeral KIND/cluster CI compute time and YAML suite maintenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Runs declarative integration tests against custom operators and CRDs before rolling out upgrades.
* **SRE / operator:** Uses `preCleanup` commands (`v0.29.0`), early-step collectors, and deletion-timeout dumps to debug flaky operator teardowns.
* **Developer:** Tests Kubernetes YAML changes locally against KIND or an embedded API server using `kuttl-test.yaml`.
* **Switching costs and lock-in:** Moderate — test suites encode custom step/assert/error YAML and `kuttl-test.yaml` conventions; main churn triggers are feature drift versus `chainsaw`, `--report` quirks, and stuck-finalizer CI timeouts.

---

## STRIDE Threat Model

| Category | Risk in KUTTL (`v0.29.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Wrong kubeconfig targets prod cluster | Require explicit isolated KIND/ephemeral context |
| **Tampering** | Malicious PR modifies `preCleanup` hooks | Sandbox CI runners & review test YAML diffs |
| **Repudiation** | Missing CI test artifact | Archive JSON/XML `kuttl-report` in `srx-verify` |
| **Information Disclosure** | Namespace dump exports secrets on failure | Redact Secret objects & restrict CI log access |
| **Denial of Service** | Orphaned `kuttl-*` namespaces leak quota | Enforce TTL reaping & `preCleanup` hooks |
| **Elevation of Privilege** | Test runner holds cluster-admin on prod | Scope runs strictly to disposable test clusters |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Accidental prod cluster run | Critical | Low | Mutated prod workloads | Context guard pre-check | Stop runner & use dedicated CI kubeconfig |
| Stuck namespace finalizer | Low | High | Timed-out CI job | `v0.28.0` timeout dump | Fix operator finalizer or add `preCleanup` |
| Invalid `--report` flag | Low | Low | Missing XML/JSON report | Stdout warning / artifact check | Validate `--report` value in CI script |
| Untrusted hook command | High | Low | Compromised CI runner | PR diff review | Run tests in ephemeral isolated containers |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes operator authors and platform engineers running declarative E2E tests in CI. |
| **Positioning & Messaging** | Declarative YAML test tool (`kubectl-kuttl`) for Kubernetes operators with zero Go boilerplate. |
| **Distribution & Acquisition Channels** | Distributed via `kudobuilder/kuttl` (`829` stars), Krew, Homebrew, and GitHub Releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-maintained KUDO lineage project. |
| **Sales Motion & Adoption Loop** | Adopted inside operator repositories with `kuttl-test.yaml` checked into Git. |
| **Ecosystem, Partnerships & Moats** | Established KUDO/operator community footprint and `v0.26.0`–`v0.29.0` monthly cadence. |
| **Retention, Expansion & Risks** | Mindshare competition from `chainsaw` and `114` open backlog issues. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave operator E2E harnesses external.
* **Verified `Interop` receipts:** Pin `v0.29.0` digests and archive JSON/XML reports inside `srx-verify` (`ADR-0008`).
* **Fail-closed test isolation:** Never invoke `kubectl-kuttl` against production contexts.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes KUTTL Effective Today

* Offers a mature **`Apache-2.0`** declarative Kubernetes operator test tool (`v0.29.0`, `829` stars, `108` forks) with monthly 2026 releases, `preCleanup` hooks, deletion-timeout namespace dumps, early-step collectors, OpenTelemetry tracing, `SECURITY_CONTACTS`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps operator test harnesses strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.29.0` digests and report artifacts inside `srx-verify`.
* **Peer alignment:** Sits beside `chainsaw`, `kind`, and `kwok`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Warning instead of failing closed on unrecognized `--report` formats.
* Missing root `SECURITY.md` disclosure policy.
* Running unreviewed shell hooks (`preCleanup`) outside isolated ephemeral sandboxes.

---

## Primary Sources

* [kudobuilder/kuttl Repository (Apache-2.0)](https://github.com/kudobuilder/kuttl)
* [KUTTL `v0.29.0` Release Notes](https://github.com/kudobuilder/kuttl/releases/tag/v0.29.0)
* [KUTTL `v0.28.0` Release Notes](https://github.com/kudobuilder/kuttl/releases/tag/v0.28.0)
* [KUTTL `SECURITY_CONTACTS`](https://github.com/kudobuilder/kuttl/blob/main/SECURITY_CONTACTS)

---

## Cross-References

* [Chainsaw Dossier](../chainsaw/README.md)
* [kind Dossier](../kind/README.md)
* [KWOK Dossier](../kwok/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
