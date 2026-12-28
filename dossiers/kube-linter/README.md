# KubeLinter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [stackrox/kube-linter](https://github.com/stackrox/kube-linter) *(`docs.kubelinter.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** static Kubernetes YAML and Helm chart linter (`cmd/`, `pkg/`, `internal/`, `schemas/`, `docs/`, `e2etests/`, `tests/`, `scripts/`, `tool-imports/`, `config.yaml.example`, `kubelinter-cosign.pub`, `.pre-commit-hooks.yaml`, `.goreleaser.yaml`, `.golangci.yml`, `RELEASE.md`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **KubeLinter** (`stackrox/kube-linter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `stackrox/kube-linter` | SPDX `Apache-2.0` | release `v0.8.3` | stars `3,542` | pushed `2026-12-23` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `kube-linter` Go CLI (`cmd/`, `pkg/`) running static policy and best-practice checks on YAML and Helm charts. |
| **TUI** | None | Headless static linter CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | CI/CLI linter; no bundled IDE extension. |
| **Web** | None | Documentation hosted at `docs.kubelinter.io` (`docs/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,542` stars, `295` forks, and `80` open issues on `stackrox/kube-linter` (`main` branch).
* **Verified releases:** `v0.8.3` (`2026-03-10`), `v0.8.1` (`2025-12-19`), `v0.8.0` (`2025-12-17`), `v0.7.6` (`2025-09-12`), and `v0.7.5` (`2025-08-04`), pushed `2026-12-23` (**~9.5-month tag gap since `v0.8.3`**).
* **Verification & hook hygiene:** Ships `kubelinter-cosign.pub`, `.pre-commit-hooks.yaml`, `config.yaml.example`, `.goreleaser.yaml`, `RELEASE.md`, and `SECURITY.md`.
* **Advisory status:** `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Static manifest & chart checks (`cmd/`, `pkg/`, `internal/`):** Evaluates Kubernetes YAML and rendered Helm charts offline against built-in security and reliability checks.
* **Schema & check configuration (`schemas/`, `config.yaml.example`):** Defines reusable check templates, exclusions, and custom rules via YAML config.
* **Cosign release verification (`kubelinter-cosign.pub`, `.goreleaser.yaml`):** Publishes a repository-root Cosign public key for release artifact verification.
* **Pre-commit integration (`.pre-commit-hooks.yaml`):** Exposes developer hook entrypoints for shifting manifest checks left before push.
* **Test harness (`e2etests/`, `tests/`, `scripts/`):** Covers unit and end-to-end lint scenarios across chart and YAML inputs.
* **Dependency tool tracking (`tool-imports/`):** Pins auxiliary Go tooling used in generation and build workflows.
* **Release tag lag (`v0.8.3`, pushed `2026-12-23`):** Commits continued through December `2026`, leaving an approximate 9.5-month gap since `v0.8.3` (`2026-03-10`).
* **Security reporting (`SECURITY.md`):** Publishes root disclosure policy; zero published GitHub Security Advisories as of `2026-12-28`.
* **Complements `kubeconform` & `polaris`:** Pairs best-practice security lint checks with `kubeconform` OpenAPI schema validation and cluster-level `polaris` scoring.
* **Complements `kyverno` & `opa`:** Runs fast CI pre-checks before cluster admission enforcement in `kyverno` or `opa`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `KubeLinter` strictly as an optional external manifest-lint **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    YAML["K8s YAML & Helm Charts"] --> KL["kube-linter CLI (v0.8.3)"]
    KC["kubeconform Schema Check"] --> YAML
    KL --> Report["Static Security & Reliability Findings"]
    Peers["polaris / kyverno / opa"] --> Report
    Sharbh["Sharbh / srx-verify (Lint Interop)"] --> KL
```

---

## Release Notes and Feature Evolution

* **`v0.8.3` (`2026-03-10`, pushed `2026-12-23`, `3,542` stars, `Apache-2.0`):** Latest tagged release after `v0.8.1` (`2025-12-19`), `v0.8.0` (`2025-12-17`), `v0.7.6` (`2025-09-12`), and `v0.7.5` (`2025-08-04`).
* **Tag cadence caveat:** Approximately 9.5 months elapsed between `v0.8.3` and ongoing December `2026` pushes.
* **Cosign-signed releases:** Artifact integrity backed by `kubelinter-cosign.pub`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config.yaml.example`, `schemas/`, `.pre-commit-hooks.yaml`, `kubelinter-cosign.pub`, and `.goreleaser.yaml`.
* **Security scope:** Verify downloaded binaries against `kubelinter-cosign.pub`, audit check exclusions in config files so untrusted repos cannot silence critical rules, pin `v0.8.3` checksums, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless CLI linter.

---

## Developer Workflow Analysis

1. **Pin verified binary (`v0.8.3`):** Confirm signature against `kubelinter-cosign.pub` before running in CI.
2. **Run schema + lint pair:** Execute `kubeconform` for schema validity alongside `kube-linter` for security rules.
3. **Review suppressions:** Reject inline or config exclusions lacking explicit security justification.
4. **Archive receipts:** Record finding counts and `v0.8.3` pins inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,542` stars, `295` forks, and `80` open issues on `stackrox/kube-linter` (`Apache-2.0`).
* **Lint throughput on large manifest sets:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI process).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `stackrox/kube-linter`; follow `SECURITY.md` for private reporting.
* **Tag gap (`~9.5` months):** Users waiting on newer checks or bug fixes face lag between `v0.8.3` (`2026-03-10`) and ongoing commits (`2026-12-23`).
* **Rule suppression risk:** Untrusted PR configs can disable security checks silently unless CI locks policy templates.
* **Static-only blind spot:** Does not verify live cluster state or runtime admission policies (`kyverno`, `opa`).

---

## Architectural Trade-offs and Limitations

* **Built-in checks `kube-linter` vs. Rego/CEL `opa`/`kyverno`:** Zero-boilerplate onboarding for standard YAML hygiene, less flexible for org-custom policy languages.
* **Go CLI vs. pure Rust:** Portable static binary, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps manifest linters strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `3,542` stars, zero CVEs. | ~9.5-month tag gap since `v0.8.3`. |
| `kubelinter-cosign.pub` & `.pre-commit-hooks.yaml`. | Static-only; no live cluster admission. |

| Opportunities | Threats |
| :--- | :--- |
| Fast CI gate paired with `kubeconform`. | `kyverno`/`opa` CLI modes absorb custom rules. |
| Shifts manifest hygiene left via pre-commit. | Slow release cadence nudges teams to alternatives. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `KubeLinter` strictly as an optional external manifest-lint **`Interop`** target beside `kubeconform`, `polaris`, `kyverno`, and `opa` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | kube-linter (`v0.8.3`) | kubeconform (`v0.8.0`) | polaris | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI) | Go (CLI) | Go (CLI + dashboard) | Pure Rust (`srx-verify`) |
| Primary role | Best-practice YAML lint | OpenAPI schema check | Audit & scoring | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund CI check runtime and policy-config review.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized baseline security checks across Helm charts and YAML repos (`v0.8.3`).
* **SRE / operator:** Wants signed CI linter binaries (`kubelinter-cosign.pub`) flagging missing probes and privileged pods.
* **Developer:** Wants immediate `.pre-commit-hooks.yaml` feedback before opening Kubernetes pull requests.
* **Switching costs and lock-in:** Low — plain YAML config with zero runtime cluster dependency.

---

## STRIDE Threat Model

| Category | Risk in kube-linter (`v0.8.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered linter binary in CI cache | Verify signature with `kubelinter-cosign.pub` |
| **Tampering** | PR config disables critical checks | Lock central CI policy config outside PRs |
| **Repudiation** | Missing record of lint run results | Archive check logs & `v0.8.3` in `srx-verify` |
| **Information Disclosure** | Secret values printed in lint context | Redact secret manifests from CI artifacts |
| **Denial of Service** | Massive chart tree slows CI step | Scope checks to changed manifest paths |
| **Elevation of Privilege** | Helm template hook executes locally | Render charts cleanly without untrusted plugins |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Silent rule suppression | High | Medium | Insecure manifest merges | Central config diff check | Enforce locked CI config |
| Release tag lag (`~9.5` mo) | Medium | Medium | Stale K8s check coverage | Release cadence check | Pair with `kubeconform` & `kyverno` |
| False positive fatigue | Low | Medium | Engineers bypass CI checks | Override count metric | Tune check policy centrally |
| Helm render failure | Low | Medium | Blocked PR check | CI exit code | Validate chart deps cleanly |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes developers, DevSecOps, and platform teams running static YAML/Helm CI checks. |
| **Positioning & Messaging** | Markets fast static analysis for Kubernetes YAML security and production readiness (`docs.kubelinter.io`). |
| **Distribution & Acquisition Channels** | Distributed via `stackrox/kube-linter` (`3,542` stars), `.pre-commit-hooks.yaml`, and `.goreleaser.yaml`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); StackRox / Red Hat open-source stewardship. |
| **Sales Motion & Adoption Loop** | Bottom-up CI and pre-commit adoption across Kubernetes app repositories. |
| **Ecosystem, Partnerships & Moats** | Cosign-signed binaries, built-in checks, `SECURITY.md`, zero advisories. |
| **Retention, Expansion & Risks** | ~9.5-month tag lag and broader policy-as-code tools (`kyverno`, `opa`) cap expansion. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and invoke `kube-linter` only as needed.
* **Receipt-backed `Interop`:** Record `v0.8.3` pins and Cosign verification inside `srx-verify` (`ADR-0008`).
* **Anti-tamper policy lock:** Reject repo-supplied suppression lists in enforced CI gates.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes KubeLinter Effective Today

* Provides a widely adopted **`Apache-2.0`** static Kubernetes YAML/Helm linter (`v0.8.3`, `3,542` stars, `295` forks, `80` issues) with `kubelinter-cosign.pub`, `.pre-commit-hooks.yaml`, `SECURITY.md`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Leaves Go static linters strictly out-of-process (`ADR-0008`).
* **Audit receipts:** Tracks `v0.8.3` signatures and lint outcomes inside `srx-verify`.
* **Peer alignment:** Sits beside `kubeconform`, `polaris`, `kyverno`, and `opa` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Allowing untrusted repository config files to suppress security lint rules silently.
* Relying on static YAML linting without matching admission enforcement (`kyverno` / `opa`).
* Embedding Go manifest linters inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [stackrox/kube-linter Repository (Apache-2.0)](https://github.com/stackrox/kube-linter)
* [KubeLinter Documentation](https://docs.kubelinter.io/)
* [KubeLinter `v0.8.3` Release Notes](https://github.com/stackrox/kube-linter/releases/tag/v0.8.3)
* [KubeLinter `kubelinter-cosign.pub`](https://github.com/stackrox/kube-linter/blob/main/kubelinter-cosign.pub)
* [KubeLinter `SECURITY.md`](https://github.com/stackrox/kube-linter/blob/main/SECURITY.md)

---

## Cross-References

* [kubeconform Dossier](../kubeconform/README.md)
* [Polaris Dossier](../polaris/README.md)
* [Kyverno Dossier](../kyverno/README.md)
* [OPA Dossier](../opa/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
