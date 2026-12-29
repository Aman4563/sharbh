# OPA Regal

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [open-policy-agent/regal](https://github.com/open-policy-agent/regal)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`module github.com/open-policy-agent/regal`, `go 1.27.0`, OPA `v1.23.3`) Rego linter and Language Server Protocol (LSP) server (`main.go`, `cmd/`, `internal/`, `pkg/`, `docs/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OPA Regal** (`open-policy-agent/regal`, alias `StyraInc/regal`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-policy-agent/regal` | SPDX `Apache-2.0` | release `v0.45.0` | stars `419` | pushed `2026-12-29` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `regal` CLI (`main.go`, `cmd/`) runs static lint rules, fixes, and tests for Rego policies. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Indirect | Ships built-in Rego LSP server consumed by editors and IDEs. |
| **Web** | None | Repository `docs/` only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `419` stars, `77` forks, `136` open issues, and `11` open PRs on `open-policy-agent/regal` (`main` branch, HEAD `007768d24c` committed and pushed `2026-12-29`).
* **Verified releases:** Latest **`v0.45.0`** (`2026-12-17`), after `v0.43.0` (`2026-09-29`), `v0.42.0` (`2026-07-16`), and `v0.41.1` (`2026-06-02`).
* **Verified redirect alias:** `StyraInc/regal` redirects to `open-policy-agent/regal` (verified `2026-12-29`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; note **no root `SECURITY.md`** is present (handled under parent `open-policy-agent`).

---

## Core Concepts and Technical Mechanisms

* **Rego linter & rule engine (`main.go`, `cmd/`, `pkg/`):** Executes static quality, style, and correctness rules across Open Policy Agent Rego bundles; `v0.45.0` added five new linter rules.
* **Built-in Rego LSP server (`internal/`):** Provides IDE features including find references, rename references, and go-to-definition implemented directly in Rego (`v0.45.0`).
* **OPA `v1.23.3` foundation (`#2147`, `#2160`, `#2216`, `#2235`, `#2236`):** Embeds current `open-policy-agent/opa` `v1.23.3` parser and evaluator engines for semantic accuracy.
* **Go `1.27.0` toolchain (`#2111`):** Upgraded `v0.45.0` builds to Go `1.27` keeping stdlib fixes and performance current.
* **Platform change (`#2133`):** Removed macOS Intel prebuilt binaries starting in `v0.45.0`, focusing macOS distribution on Apple Silicon.
* **Self-hosted Rego rules:** Evaluates Regal's own lint and LSP navigation queries using Rego itself, showcasing OPA dogfooding.
* **Repo ownership transfer (`StyraInc/regal` -> `open-policy-agent/regal`):** Moved directly under the CNCF Open Policy Agent GitHub organization.
* **Documentation layout (`docs/`):** Publishes rule documentation, custom rule authoring guides, and LSP integration instructions.
* **Reusable Go packages (`pkg/`):** Exposes linter APIs for embedding inside external policy CI pipelines.
* **Why Sharbh uses it as Interop:** Sharbh uses `cedar-policy` as native `Foundation` internally and treats **`Apache-2.0`** `OPA Regal` strictly as an optional external Rego lint/LSP **`Interop`** tool (`ADR-0008`).

```mermaid
flowchart LR
    Rego["Rego Policy Repo (*.rego)"] --> Regal["regal CLI / LSP (v0.45.0)"]
    Regal -->|"OPA v1.23.3"| Lint["5 New Rules + Diagnostics"]
    Regal -->|"LSP (stdio)"| IDE["Editor / IDE Navigation"]
    Sharbh["Sharbh / srx-verify (Policy Interop)"] --> Lint
```

---

## Release Notes and Feature Evolution

* **`v0.45.0` (`2026-12-17`, `main` `007768d24c`, pushed `2026-12-29`, `419` stars, `Apache-2.0`):** Added five new linter rules, expanded Rego LSP find/rename references and go-to-definition (implemented in Rego), upgraded to Go `1.27` (`#2111`) and OPA `v1.23.3` (`#2147`), and removed macOS Intel builds (`#2133`).
* **`v0.43.0` (`2026-09-29`), `v0.42.0` (`2026-07-16`), & `v0.41.1` (`2026-06-02`):** Steady quarterly enhancements across the `0.41`–`0.45` series.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `.regal/config.yaml`, `regal` CLI flags (`cmd/`), and LSP client initialization options documented in `docs/`.
* **Platform note (`#2133`):** `v0.45.0+` drops macOS Intel binaries; Intel Mac users must build from source or pin older releases.
* **Trust scope:** Executes locally over repository Rego files; restrict untrusted custom Rego rules from accessing arbitrary network/filesystem builtins during CI linting.
* **Keybindings:** None; CLI and LSP server (shortcuts belong to the host editor).

---

## Developer Workflow Analysis

1. **Install linter/LSP:** Install `regal` **`v0.45.0`** (noting Apple Silicon vs. Intel Mac change `#2133`).
2. **Edit with LSP:** Attach editor LSP client for find/rename references and go-to-definition inside `.rego` projects.
3. **Lint in CI:** Execute `regal` rules aligned with OPA `v1.23.3` (`#2147`) to block malformed or deprecated policies.
4. **Archive receipts:** Record `v0.45.0` digest and policy lint status inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `419` stars, `77` forks, `136` open issues, and `11` open PRs on `open-policy-agent/regal` (`Apache-2.0`).
* **Lint / LSP latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived CLI or editor-spawned Go LSP process).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `open-policy-agent/regal`.
* **Missing root `SECURITY.md`:** Relies on parent `open-policy-agent` org policy rather than a root `SECURITY.md`.
* **Removed Intel Mac artifact (`#2133`):** Older macOS Intel developer fleets lose prebuilt binary coverage in `v0.45.0`.
* **Issue backlog:** `136` open issues reflect rapid expansion of LSP features and rule requests.

---

## Architectural Trade-offs and Limitations

* **Self-hosted Rego rules vs. raw Go speed:** Implementing LSP features in Rego maximizes dogfooding and extensibility, but can trade off peak latency on very large policy trees.
* **Rego-only scope:** Does not cover Cedar (`cedar-policy`) or non-OPA policy languages.
* **External `Interop` vs. embedded runtime:** Sharbh keeps `cedar-policy` native and invokes `regal` strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, CNCF OPA org, `0` GHSAs. | macOS Intel builds dropped (`#2133`). |
| OPA `v1.23.3` + LSP rename/refs (`v0.45.0`). | `136` open issues; no root `SECURITY.md`. |

| Opportunities | Threats |
| :--- | :--- |
| Standard IDE DX for Rego policy teams. | Large Rego ASTs slowing LSP loops. |
| `StyraInc/regal` -> OPA org stability. | Competing policy stacks (Cedar/Kyverno). |

* **Strategic takeaway:** Keep **`Apache-2.0`** `OPA Regal` strictly as an optional external Rego lint/LSP **`Interop`** tool (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | OPA Regal (`v0.45.0`) | Poutine (`v1.1.7`) | Tekton Chains (`v0.30.4`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.0`) | Go (`go 1.26.0`) | Go (`go 1.27.4`) | Pure Rust |
| Primary role | Rego linter & LSP | CI/CD workflow scanner | Tekton SLSA signer | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; low maintenance cost while improving Rego developer productivity.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes Rego lint rules across OPA Gatekeeper and authorization repositories in CI.
* **SRE / operator:** Catches subtle policy bugs before deployment using OPA `v1.23.3` parity (`#2147`).
* **Developer:** Refactors Rego modules safely with LSP find/rename references and go-to-definition (`v0.45.0`).
* **Switching costs and lock-in:** Low — Rego files stay standard OPA syntax; migration friction involves `.regal/config.yaml` rule suppressions, and churn triggers include Intel Mac binary removal (`#2133`) or adopting Cedar policies.

---

## STRIDE Threat Model

| Category | Risk in OPA Regal (`v0.45.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unpinned CI binary downloaded | Pin `v0.45.0+` SHA256 digest |
| **Tampering** | Untrusted custom Rego lint rule | Disable untrusted custom rule paths in CI |
| **Repudiation** | Missing policy-lint audit trail | Archive lint JSON inside `srx-verify` |
| **Information Disclosure** | Builtin reads host env/files | Sandbox LSP/CLI invocations to workspace |
| **Denial of Service** | Heavy Rego AST stalls LSP | Bound workspace scope & CPU timeouts |
| **Elevation of Privilege** | Over-scoped editor LSP process | Run `regal` inside Sharbh child sandbox |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Missing Intel Mac binary (`#2133`) | Low | Medium | Failed local install on x86_64 Mac | Release download 404 | Build from source or use ARM64 |
| Slow LSP on huge policy monorepo | Low | Medium | Laggy editor diagnostics | LSP response timeout | Scope `.regal/config.yaml` roots |
| Untrusted custom rule side effects | Medium | Low | Unexpected local file read | Sandbox audit | Allowlist trusted rule bundles only |
| Missing root `SECURITY.md` | Low | Low | Slower disclosure routing | Repo hygiene check | Report via parent `open-policy-agent` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform security and policy-as-code teams authoring OPA Rego rules. |
| **Positioning & Messaging** | Official Open Policy Agent linter and Language Server for Rego. |
| **Distribution & Acquisition Channels** | Distributed via `open-policy-agent/regal` (`419` stars), GitHub Releases, and `StyraInc/regal` redirect. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF Open Policy Agent ecosystem. |
| **Sales Motion & Adoption Loop** | Adopted directly inside editors and CI by teams already running OPA/Gatekeeper. |
| **Ecosystem, Partnerships & Moats** | Official OPA org home, `OPA v1.23.3`, and self-hosted Rego LSP features. |
| **Retention, Expansion & Risks** | Rego-only scope faces gradual pressure from Cedar policy ecosystems. |

### Sharbh Counter-GTM Playbook

* **Native `cedar-policy` Foundation:** Sharbh evaluates its own authorization policies in pure Rust using `cedar-policy` without spawning Go LSPs.
* **Sandbox optional LSPs:** Run `regal` strictly inside Sharbh's sandboxed `Interop` layer (`ADR-0008`).
* **Alias hygiene:** Track `StyraInc/regal` -> `open-policy-agent/regal` in `dossiers/sources.md`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OPA Regal Effective Today

* Active **`Apache-2.0`** CNCF Open Policy Agent tool (`419` stars, `77` forks, `v0.45.0`, pushed `2026-12-29`) combining Go `1.27.0` (`#2111`), OPA `v1.23.3` (`#2147`), five new lint rules, Rego LSP find/rename references & go-to-definition, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External LSP/lint `Interop`:** Keeps Go Rego tooling strictly out-of-process (`ADR-0008`).
* **Alias hygiene:** Records `StyraInc/regal` -> `open-policy-agent/regal` inside `dossiers/sources.md`.
* **Peer alignment:** Complements `poutine` and `chainloop`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Dropping platform build targets silently without migration guidance inside CI templates.
* Running un-sandboxed editor LSP servers over untrusted repository rule plugins.
* Missing root `SECURITY.md` disclosure policies on active CNCF subprojects.

---

## Primary Sources

* [open-policy-agent/regal Repository (Apache-2.0)](https://github.com/open-policy-agent/regal)
* [OPA Regal `v0.45.0` Release Notes](https://github.com/open-policy-agent/regal/releases/tag/v0.45.0)

---

## Cross-References

* [Poutine Dossier](../poutine/README.md)
* [Chainloop Dossier](../chainloop/README.md)
* [Tekton Chains Dossier](../tekton-chains/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
