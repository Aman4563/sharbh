# zizmor

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [zizmorcore/zizmor](https://github.com/zizmorcore/zizmor) | [docs.zizmor.sh](https://docs.zizmor.sh) (alias `woodruffw/zizmor`)
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Rust** (`edition = "2024"`, `rust-version = "1.97.0"`, 10-crate workspace) static security analyzer for GitHub Actions workflows (`crates/`, `Dockerfile`, `AGENTS.md`, `CLAUDE.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **zizmor** (`zizmorcore/zizmor`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `zizmorcore/zizmor` | SPDX `MIT` | release `v1.34.0` | stars `7,403` | pushed `2026-12-29` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `zizmor` CLI (`crates/zizmor`) auditing local workflow YAML files and remote GitHub repositories. |
| **TUI** | None | Annotated terminal diagnostics via `annotate-snippets` only; no interactive TUI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension (emits SARIF for editors and code scanning). |
| **Web** | None | Documentation site `docs.zizmor.sh` (`mkdocs.yml`) only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `7,403` stars, `312` forks, `183` open issues, and `36` open PRs on `zizmorcore/zizmor` (`main` branch, HEAD `f5ced1a652` committed and pushed `2026-12-29`).
* **Verified redirect alias:** `woodruffw/zizmor` redirects cleanly to `zizmorcore/zizmor` (verified `2026-12-30`).
* **Verified releases:** Latest **`v1.34.0`** (`2026-12-29`), after `v1.33.1` (`2026-11-22`), `v1.33.0` (`2026-11-22`), and `v1.32.0` (`2026-11-02`).
* **Live Security Advisories (`1`, verified `2026-12-30`):** Mandatory version gate **`>= v1.28.0`** (recommend **`v1.34.0+`**); **lacks a root `SECURITY.md` file**.

---

## Core Concepts and Technical Mechanisms

* **10-crate Rust workspace (`edition = "2024"`, `rust-version = "1.97.0"`):** Splits parsing, expression evaluation, patching, and SARIF reporting across modular crates under `crates/`.
* **GitHub Actions AST and expressions (`github-actions-expressions`, `github-actions-models`):** Parses workflow YAML and embedded `${{ ... }}` expression contexts accurately for taint and injection audits.
* **Pre-commit model support (`pre-commit-models`):** Extends static security analysis beyond workflows into repository hook definitions.
* **Tree-sitter and YAML patching (`tree-sitter-iter`, `yamlpath`, `yamlpatch`):** Tracks exact AST spans to power automated remediation suggestions and deterministic fixes.
* **SARIF reporting (`zizmor-sarif`):** Emits standard SARIF output ready for GitHub code scanning and `srx-verify` ingestion.
* **New `weak-keygen` audit (`#2649`, `v1.34.0`):** Flags weak key-generation commands inside CI scripts automatically.
* **HTTP cache removal (`#2589`, `v1.34.0`):** Removed file-based HTTP caching and turned `--cache-dir` into a no-op pending future flag removal.
* **Debug credential fix (`GHSA-f42p-wjw5-97qh` / `CVE-2026-102289`):** Fixed `=1.27.0` cleartext printing of available GitHub credentials in debug logs inside `1.28.0`.
* **Rich CLI ergonomics (`clap 4.6.1`, `annotate-snippets 0.12.16`, `anstream 1.0.0`, `camino 1.2.2`):** Ships shell completions (`clap_complete`, `clap_complete_nushell`) and precise source snippets.
* **Internal tooling crates (`subfeature`, `zizmor-dev`, `bench/`):** Keeps maintainer utilities and benchmarks separate from the shipped scanner binary.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `zizmorcore/zizmor` (ships `CONTRIBUTING.md`, `AGENTS.md`, `CLAUDE.md`).
* **Why Sharbh uses it as Interop:** Sharbh executes **`MIT`** `zizmor` strictly as an optional external CI workflow-security **`Interop`** linter (`ADR-0008`), gated at **`>= v1.28.0`** (`v1.34.0+` recommended).

```mermaid
flowchart LR
    Workflows[".github/workflows / .pre-commit-config.yaml"] --> Zizmor["zizmor CLI (v1.34.0)"]
    Zizmor --> Engine["GHA Expression & YAML AST Audits"]
    Engine --> Sarif["zizmor-sarif / Annotated Diagnostics"]
    Sharbh["Sharbh / srx-verify (CI Interop >= v1.28.0)"] --> Sarif
```

---

## Release Notes and Feature Evolution

* **`v1.34.0` (`2026-12-29`, `main` `f5ced1a652`, `7,403` stars, `MIT`):** Added the `weak-keygen` audit (`#2649`) and removed the file-based HTTP cache, turning `--cache-dir` into a no-op (`#2589`).
* **Active late-2026 cadence (`v1.32.0` -> `v1.34.0`):** Shipped rapid updates including `v1.33.1` and `v1.33.0` (`2026-11-22`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `zizmor.yml` audit configs, inline `# zizmor: ignore[...]` comments, and CLI flags (`clap 4.6.1`); `--cache-dir` is a no-op from `v1.34.0` (`#2589`).
* **Trust scope:** Enforce minimum version **`>= v1.28.0`** (recommend **`v1.34.0+`**); run offline where possible, use read-only GitHub tokens, and never run `1.27.0` with debug logging enabled.
* **Keybindings:** None; non-interactive CLI.

---

## Developer Workflow Analysis

1. **Enforce version floor:** Pin `zizmor` binaries and containers to **`>= v1.28.0`** (prefer **`v1.34.0+`**).
2. **Audit locally:** Run `zizmor .github/workflows` before opening pull requests touching CI definitions.
3. **Emit SARIF in CI:** Generate `zizmor-sarif` reports inside unprivileged jobs with minimal permissions.
4. **Archive verification:** Store findings and scoped ignore rationales inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,403` stars, `312` forks, `183` open issues, and `36` open PRs on `zizmorcore/zizmor` (`MIT`).
* **Scan wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`1`, verified `2026-12-30`, gate `>= v1.28.0`):**
  * `GHSA-f42p-wjw5-97qh` / `CVE-2026-102289` `[medium]` (`2026-07-21`, `=1.27.0`, patched `1.28.0`): Debug logging prints available GitHub credentials in cleartext.
* **Mandatory version gate:** Block `1.27.0` completely and enforce **`>= v1.28.0`** (`v1.34.0+` recommended).
* **High MSRV requirement:** `rust-version = "1.97.0"` requires recent stable Rust toolchains when compiling from source.
* **Missing root `SECURITY.md`:** Lacks a formal root vulnerability disclosure policy file in `zizmorcore/zizmor`.

---

## Architectural Trade-offs and Limitations

* **Deep GitHub Actions fidelity vs. multi-CI breadth:** Unmatched precision on GitHub Actions expressions and triggers, yet narrower than tools targeting both GitHub Actions and GitLab CI (`poutine`).
* **Pure-Rust speed vs. high MSRV (`1.97.0`):** Delivers crisp single-binary performance while forcing prebuilt downloads or recent Rust upgrades.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's runtime workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, `7,403` stars, pure Rust 2024. | Missing root `SECURITY.md` file. |
| Deep `${{ ... }}` expression & SARIF support. | High source-build MSRV (`1.97.0`). |

| Opportunities | Threats |
| :--- | :--- |
| Strong replacement for shallow YAML linters. | Debug token-leak risk (`CVE-2026-102289`). |
| Automated fixes via `yamlpatch` + `weak-keygen`. | GitHub Actions syntax drift & CI fatigue. |

* **Strategic takeaway:** Keep **`MIT`** `zizmor` strictly as an external CI-security **`Interop`** linter (`ADR-0008`), gated at **`>= v1.28.0`** (`v1.34.0+`).

---

## Competitive Positioning and TCO

| Dimension | zizmor (`v1.34.0`) | Poutine (`v1.1.7`) | dprint (`0.67.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Go (`go 1.26.0`) | Rust (`resolver = "2"`) | Pure Rust |
| Primary role | GitHub Actions security audit | GHA/GitLab CI scanner | Pluggable code formatter | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** license; low CI runtime cost preventing expensive workflow-injection compromises.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Enforces consistent GitHub Actions hardening across organization repositories using SARIF gates.
* **SRE / operator:** Flags `pull_request_target`, weak key generation (`#2649`), and unpinned actions before production releases.
* **Developer:** Diagnoses workflow security flaws locally with `annotate-snippets` before pushing CI changes.
* **Switching costs and lock-in:** Low — standard YAML workflows and SARIF output remain portable; migration friction involves converting `# zizmor: ignore` comments, and churn triggers include MSRV churn (`1.97.0`) or needing GitLab CI coverage (`poutine`).

---

## STRIDE Threat Model

| Category | Risk in zizmor (`v1.34.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unpinned scanner action/container digest | Pin **`>= v1.34.0`** SHA256 digest in CI |
| **Tampering** | Untrusted PR edits `zizmor.yml` ignores | Protect `zizmor.yml` via CODEOWNERS |
| **Repudiation** | Skipped workflow security report | Archive `zizmor-sarif` outputs in `srx-verify` |
| **Information Disclosure** | Debug token leak (`CVE-2026-102289`) | Block `=1.27.0`; require **`>= v1.28.0`** |
| **Denial of Service** | Stale HTTP cache growth (`< v1.34.0`) | Upgrade **`>= v1.34.0`** (`#2589` removed cache) |
| **Elevation of Privilege** | Bypassed `pull_request_target` checks | Combine static audits with runner isolation |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| GitHub token logged (`=1.27.0`) | High | Low | Exposed repo/org CI token | `srx-verify` version gate | Upgrade **`>= v1.28.0`** & rotate token |
| Over-broad inline ignore comment | Medium | Medium | Accepted unsafe workflow | PR diff review | Require owner approval on ignores |
| Weak keygen missed (`< v1.34.0`) | Medium | Low | Weak crypto keys in CI | Release age audit | Upgrade **`>= v1.34.0`** (`#2649`) |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vuln triage | Repo hygiene check | Track GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AppSec, DevSecOps, and open-source maintainers hardening GitHub Actions fleets. |
| **Positioning & Messaging** | Fast pure-Rust static analysis catching real supply-chain exploits in GitHub Actions workflows. |
| **Distribution & Acquisition Channels** | Distributed via `zizmorcore/zizmor` (`7,403` stars), `docs.zizmor.sh`, Homebrew, PyPI/uv, and Docker. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); community project stewarded under `zizmorcore`. |
| **Sales Motion & Adoption Loop** | Zero-friction CLI drop-in surfacing actionable `annotate-snippets` fixes immediately. |
| **Ecosystem, Partnerships & Moats** | Deep GHA expression AST modeling, SARIF support, and `yamlpatch` auto-fixes. |
| **Retention, Expansion & Risks** | Focused on GitHub Actions; high MSRV (`1.97.0`) slows source builds on older toolchains. |

### Sharbh Counter-GTM Playbook

* **Gate strictly at `>= v1.28.0`:** Block `1.27.0` (`CVE-2026-102289`) automatically in `srx-verify`.
* **Pair with `poutine`:** Cover both deep GitHub Actions AST checks (`zizmor`) and GitLab CI (`poutine`).
* **Keep ADE core lean:** Invoke `zizmor` strictly out-of-process (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes zizmor Effective Today

* Leading **`MIT`** pure-Rust GitHub Actions security scanner (`7,403` stars, `312` forks, `v1.34.0`, alias `woodruffw/zizmor`) with 10 modular Edition 2024 crates, `github-actions-expressions` taint modeling, `yamlpatch` fixes, `zizmor-sarif`, `weak-keygen` (`#2649`), and cache removal (`#2589`).

### 2. How Sharbh Outperforms or Uses It

* **External CI audit `Interop`:** Runs `zizmor` out-of-process gated at **`>= v1.28.0`** (`v1.34.0+`) and archives SARIF outputs in `srx-verify` (`ADR-0008`).
* **Secret isolation:** Keeps tokens outside child process debug logs via Sharbh's secret proxy.
* **Peer alignment:** Sits beside `poutine`, `cargo-deny`, and `dprint`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Printing ambient authentication credentials in cleartext debug logs (`CVE-2026-102289`).
* Missing root `SECURITY.md` disclosure policy inside widely deployed security tooling.
* Maintaining unbounded disk HTTP caches inside stateless CI linters (`#2589`).

---

## Primary Sources

* [zizmorcore/zizmor Repository (MIT)](https://github.com/zizmorcore/zizmor)
* [zizmor Documentation](https://docs.zizmor.sh)
* [zizmor `v1.34.0` Release Notes](https://github.com/zizmorcore/zizmor/releases/tag/v1.34.0)

---

## Cross-References

* [Poutine Dossier](../poutine/README.md)
* [cargo-deny Dossier](../cargo-deny/README.md)
* [dprint Dossier](../dprint/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
