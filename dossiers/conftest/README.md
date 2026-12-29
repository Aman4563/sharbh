# Conftest

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [open-policy-agent/conftest](https://github.com/open-policy-agent/conftest) | [conftest.dev](https://conftest.dev) (alias `instrumenta/conftest`)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified; GitHub API reports `NOASSERTION` due to header copyright banner)
* **Language / Stack:** **Go** (`module github.com/open-policy-agent/conftest`, `go 1.26.8`, `toolchain go1.27.1`) Rego policy testing CLI for structured configs (`parser/`, `policy/`, `runner/`, `downloader/`, `plugin/`, `output/`, `SECURITY.md`, `.regal/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Conftest** (`open-policy-agent/conftest`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-policy-agent/conftest` | SPDX `Apache-2.0` | release `v0.71.1` | stars `3,328` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `conftest` CLI evaluating Rego policies against local or remote structured config files. |
| **TUI** | None | Non-interactive CLI output only; no terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension (pairs with OPA Regal LSP). |
| **Web** | None | Docs at `conftest.dev` only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,328` stars, `378` forks, `63` open issues, and `33` open PRs on `open-policy-agent/conftest` (`master` branch, HEAD `c53335ef1e` committed `2026-12-16`, pushed `2026-12-28`).
* **Verified redirect alias:** `instrumenta/conftest` redirects cleanly to `open-policy-agent/conftest` (verified `2026-12-29`).
* **Verified releases:** Latest **`v0.71.1`** (`2026-10-06`), after `v0.71.0` (`2026-09-30`), `v0.70.1` (`2026-09-19`), and `v0.70.0` (`2026-09-12`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; ships root `SECURITY.md` and self-lints Rego with `.regal/`.

---

## Core Concepts and Technical Mechanisms

* **Multi-format config parser (`parser/`):** Normalizes YAML, JSON, TOML (`BurntSushi/toml v1.6.0`), HCL (`hashicorp/hcl`), CUE (`cuelang.org/go v0.18.0`), Jsonnet (`google/go-jsonnet v0.22.0`), INI, XML, and Protobuf (`bufbuild/protocompile`).
* **CODEOWNERS parsing (`#1404`, `v0.71.0`):** Added first-class parsing support for repository `CODEOWNERS` files via `hmarr/codeowners v1.2.1`.
* **Embedded OPA/Rego engine (`policy/`, `open-policy-agent/opa v1.21.1`):** Compiles and evaluates declarative Rego policies locally without running an external OPA server; bumped to `1.21.1` in `v0.71.1` (`#1439`).
* **OCI & remote policy bundles (`downloader/`, `hashicorp/go-getter v1.8.10`):** Pulls shared policy bundles from Git, HTTP, or OCI registries before local evaluation.
* **Structured output formatters (`output/`):** Emits JSON, TAP (fixed single TAP plan across files in `#1435`), JUnit XML (`go-junit-report`), and table reports for CI gating.
* **Plugin architecture (`plugin/`):** Extends `conftest` commands with external subcommand plugins discovered at runtime.
* **SBOM and Dockerfile inspection (`CycloneDX/cyclonedx-go v0.12.0`, `moby/buildkit v0.35.2`):** Evaluates CycloneDX SBOMs and Dockerfile ASTs; bumped BuildKit in `v0.71.1` (`#1440`) and `go.mod` (`v0.35.2`).
* **Test execution runner (`runner/`):** Coordinates input loading, namespace selection, policy evaluation, exception handling, and exit-code aggregation.
* **Self-linted Rego hygiene (`.regal/`):** Uses OPA Regal rules inside the repository itself to keep sample and test policies consistent.
* **Go toolchain baseline (`go 1.26.8`, `toolchain go1.27.1`):** Builds portable single binaries alongside `flake.nix` and `Dockerfile` packaging.
* **Security policy and license caveat (`SECURITY.md`, `LICENSE`):** Verified `Apache-2.0` text despite GitHub API reporting `NOASSERTION` from the custom header banner.
* **Why Sharbh uses it as Interop:** Sharbh keeps policy enforcement inside pure Rust (Cedar / native hooks) and treats **`Apache-2.0`** Conftest strictly as an optional external Rego config-testing **`Interop`** CLI (`ADR-0008`).

```mermaid
flowchart LR
    Configs["YAML / HCL / CUE / CODEOWNERS / SBOM"] --> Parser["conftest parser/ (v0.71.1)"]
    Parser --> Engine["Embedded OPA/Rego (policy/ + runner/)"]
    Engine --> Out["output/ (JSON / TAP / JUnit)"]
    Sharbh["Sharbh / srx-verify (Policy Interop)"] --> Out
```

---

## Release Notes and Feature Evolution

* **`v0.71.1` (`2026-10-06`, `master` `c53335ef1e`, `3,328` stars, `Apache-2.0`):** Bumped `github.com/open-policy-agent/opa` from `1.21.0` to `1.21.1` (`#1439`) and `github.com/moby/buildkit` from `0.33.0` to `0.33.1` (`#1440`).
* **`v0.71.0` (`2026-09-30`):** Added parser support for `CODEOWNERS` files (`#1404`), fixed single TAP plan emission across multiple files (`#1435`), and fixed Netlify docs builds (`#1433`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `conftest.toml` or CLI flags (`runner/`), Rego policies under `policy/`, and `.regal/` linter configs.
* **Trust scope:** Read-only evaluator for structured configuration files; pin downloaded remote policy bundles via immutable digests (`downloader/`) and run **`v0.71.1+`** to pick up updated OPA and BuildKit dependencies.
* **Keybindings:** None; non-interactive CLI.

---

## Developer Workflow Analysis

1. **Write Rego rules:** Author declarative policy checks under `policy/` and lint them with OPA Regal.
2. **Test configs locally:** Run `conftest test` (**`v0.71.1+`**) against Kubernetes YAML, Terraform HCL, CUE, Dockerfiles, or `CODEOWNERS`.
3. **Consume CI reports:** Emit JUnit or TAP (`#1435` fix) output inside pull-request checks.
4. **Archive verification:** Store policy evaluation receipts inside `srx-verify` alongside Cedar/Rust checks.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,328` stars, `378` forks, `63` open issues, and `33` open PRs on `open-policy-agent/conftest` (`Apache-2.0`).
* **Evaluation latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Go CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories on `open-policy-agent/conftest`; ships root `SECURITY.md`.
* **License-detector quirk:** GitHub SPDX API returns `NOASSERTION` because `LICENSE` prepends a project copyright header above the standard `Apache-2.0` text.
* **Transitive parser surface:** Embeds 10+ format parsers (`go-getter`, `buildkit`, `protocompile`, `hcl`, `cuelang`), requiring steady dependency bumps (`#1439`, `#1440`).
* **Remote bundle trust:** Unpinned `conftest pull` URLs can fetch mutable external Rego policies if digests are omitted.

---

## Architectural Trade-offs and Limitations

* **Breadth of config parsers vs. binary size:** Supports nearly every IaC/CI format in one CLI while inheriting a large Go dependency graph (`go.mod`).
* **Offline CLI vs. cluster admission:** Ideal for shift-left CI gates, while runtime Kubernetes admission belongs to Gatekeeper or Kyverno.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `3,328` stars, `0` GHSAs. | GitHub API flags `NOASSERTION` license. |
| Broad parser coverage (`YAML`/`HCL`/`CUE`/`SBOM`). | Large transitive Go parser dependency tree. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs cleanly with OPA Regal (`v0.45.0`). | Unpinned remote policy bundle fetches. |
| Shift-left checks for `CODEOWNERS` & Dockerfiles. | Overlap with native Cedar / Kyverno CLI tools. |

* **Strategic takeaway:** Keep **`Apache-2.0`** Conftest strictly as an optional external Rego config-testing **`Interop`** CLI (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Conftest (`v0.71.1`) | OPA Regal (`v0.45.0`) | Poutine (`v1.1.7`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.8`) | Go (`go 1.27.0`) | Go (`go 1.26.0`) | Pure Rust |
| Primary role | Rego config test CLI | Rego linter & LSP | CI/CD workflow scanner | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; avoids running stateful admission servers for simple pre-merge config tests.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes CI policy gates across Kubernetes YAML, Terraform HCL, Dockerfiles, and `CODEOWNERS` using shared Rego bundles.
* **SRE / operator:** Catches misconfigured resource limits, image tags, and network policies before merge using offline `conftest` runs.
* **Developer:** Tests local config changes against organization Rego rules in seconds with TAP, JSON, or JUnit output.
* **Switching costs and lock-in:** Low — Rego policies remain portable across OPA and Gatekeeper; migration friction involves rewriting parser-specific input paths, and churn triggers include slow Go dependency updates or adopting Rust-native Cedar policies.

---

## STRIDE Threat Model

| Category | Risk in Conftest (`v0.71.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Mutable remote policy bundle tags | Pin OCI/Git bundle digests in `downloader/` |
| **Tampering** | Untrusted repo supplies lax policy dir | Enforce centrally pinned policy directory |
| **Repudiation** | Unrecorded CI policy exceptions | Archive TAP/JSON outputs in `srx-verify` |
| **Information Disclosure** | Secret values parsed in config inputs | Redact matched snippets in CI logs |
| **Denial of Service** | Malicious nested YAML/HCL/CUE input | Run inside bounded timeout/memory sandbox |
| **Elevation of Privilege** | Untrusted `plugin/` executable hook | Disable external plugins in CI sandboxes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Vulnerable transitive parser dep | High | Low | Arbitrary parse bug in CI | Dep audit (`go.mod`) | Upgrade **`v0.71.1+`** promptly |
| Mutable remote bundle drift | Medium | Medium | Silent rule relaxation | Digest pin check | Pin immutable commit/OCI SHA |
| Untrusted repo policy override | Medium | Medium | Bypassed merge gate | Central CI config check | Lock `--policy` path in pipeline |
| `NOASSERTION` false license fail | Low | Medium | Blocked automated SBOM gate | Manual `LICENSE` check | Allowlist verified `Apache-2.0` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform, DevSecOps, and SRE teams enforcing Policy-as-Code across heterogeneous config formats. |
| **Positioning & Messaging** | Write Rego tests once and validate Kubernetes, Terraform, Dockerfiles, and CI configs anywhere. |
| **Distribution & Acquisition Channels** | Distributed via `open-policy-agent/conftest` (`3,328` stars), `conftest.dev`, Homebrew, and Docker. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF/OPA ecosystem project. |
| **Sales Motion & Adoption Loop** | Zero-daemon CLI adoption in PR pipelines with immediate pass/fail output. |
| **Ecosystem, Partnerships & Moats** | Official `open-policy-agent` backing, broad format parsers, and Regal linter pairing. |
| **Retention, Expansion & Risks** | Faces competition from CEL-based K8s policies, Kyverno CLI, and Cedar-native stacks. |

### Sharbh Counter-GTM Playbook

* **Keep policy core pure Rust:** Sharbh uses Cedar and native Rust rules without embedding Go OPA runtimes (`ADR-0008`).
* **Archive `conftest` outputs in `srx-verify`:** Accept JUnit/TAP/JSON outputs from external **`v0.71.1+`** CI steps cleanly.
* **Peer alignment:** Sits beside `regal`, `poutine`, and `go-tuf`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Conftest Effective Today

* Established **`Apache-2.0`** Rego config-testing CLI (`3,328` stars, `378` forks, `v0.71.1`) under `open-policy-agent` (redirected from `instrumenta/conftest`), with `0` active advisories, root `SECURITY.md`, broad format parsers including `CODEOWNERS` (`#1404`), and active OPA/BuildKit bumps (`#1439`, `#1440`).

### 2. How Sharbh Outperforms or Uses It

* **External policy `Interop`:** Invokes `conftest` out-of-process with pinned policy bundles and logs outputs in `srx-verify` (`ADR-0008`).
* **No Go bloat inside ADE core:** Keeps Cedar/Rust policy checks sub-millisecond in-process while preserving Rego interoperability.
* **Peer alignment:** Sits beside `regal`, `poutine`, and `cargo-deny`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Allowing untrusted repositories to inject dynamic runtime plugins (`plugin/`) or override central policy paths.
* Relying on unpinned mutable URLs (`downloader/`) for security-critical policy bundles.
* Embedding non-standard license headers that break automated SPDX scanners (`NOASSERTION`).

---

## Primary Sources

* [open-policy-agent/conftest Repository (Apache-2.0)](https://github.com/open-policy-agent/conftest)
* [Conftest Documentation](https://conftest.dev)
* [Conftest `v0.71.1` Release Notes](https://github.com/open-policy-agent/conftest/releases/tag/v0.71.1)

---

## Cross-References

* [OPA Regal Dossier](../regal/README.md)
* [Poutine Dossier](../poutine/README.md)
* [Quickwit Dossier](../quickwit/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
