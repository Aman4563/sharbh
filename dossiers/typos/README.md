# typos

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [crate-ci/typos](https://github.com/crate-ci/typos)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`edition = "2024"`, Cargo `resolver = "3"`, `rust-version = "1.95"`) low-false-positive source code spell checker (`crates/typos-cli`, `config.schema.json`, `deny.toml`, `AI_POLICY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **typos** (`crate-ci/typos`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `crate-ci/typos` | SPDX `Apache-2.0` | release `v1.53.0` | stars `4,264` | pushed `2026-12-27` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `typos` CLI (`crates/typos-cli`) checking identifiers, comments, and docs with optional `--write-changes`. |
| **TUI** | None | Non-interactive diagnostic output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension (community LSP wrappers consume CLI). |
| **Web** | None | Documentation in `docs/` only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `4,264` stars, `205` forks, `155` open issues, and `24` open PRs on `crate-ci/typos` (`main` branch, HEAD `0dbc987e79` committed and pushed `2026-12-27`).
* **Verified releases:** Latest **`v1.53.0`** (`2026-12-01`), after `v1.52.2` (`2026-11-11`), `v1.52.1` (`2026-11-09`), and `v1.52.0` (`2026-11-02`).
* **Live Security Advisories (`0`, verified `2026-12-30`):** Zero active GitHub Security Advisories; ships `AI_POLICY.md`, `deny.toml`, and `config.schema.json`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Curated typo dictionary (`v1.53.0`, `#1639`):** Matches strictly known high-confidence misspellings rather than open-ended edit distances, minimizing false positives in code identifiers.
* **Latest Rust workspace (`edition = "2024"`, `resolver = "3"`, `rust-version = "1.95"`):** Mirrors Sharbh's own Edition 2024 + Cargo resolver `3` baseline.
* **Strict workspace lints (`Cargo.toml`):** Enforces `unsafe_op_in_unsafe_fn`, `checked_conversions`, `non_ascii_idents`, `unreachable_pub`, and `unused_qualifications`.
* **Default CLI member (`default-members = ["crates/typos-cli"]`):** Splits dictionary, tokenizer, and CLI layers cleanly across `crates/*`.
* **Schema-validated config (`config.schema.json`, `_typos.toml`):** Supports IDE validation and explicit allowlists for domain identifiers and acronyms.
* **CI and hook wrappers (`action.yml`, `.pre-commit-hooks.yaml`, `Dockerfile`):** Integrates directly into GitHub Actions, pre-commit, and containerized doc-lint pipelines.
* **Performance regression harness (`benchsuite/`):** Tracks scanning throughput across large real-world repositories automatically.
* **Self-audited dependencies (`deny.toml`, `committed.toml`):** Enforces license/advisory gates and Conventional Commits hygiene on upstream PRs.
* **Contributor AI policy (`AI_POLICY.md`):** Documents explicit transparency guidelines for AI-assisted contributions.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `crate-ci/typos`.
* **Why Sharbh uses it as Interop:** Sharbh relies on **`Apache-2.0`**/`MIT` `typos` strictly as an optional external CI/docs spell-check **`Interop`** linter (`ADR-0008`).

```mermaid
flowchart LR
    Repo["Source Code & Markdown Docs"] --> Typos["typos CLI (v1.53.0)"]
    Dict["Curated Dictionary (#1639) + _typos.toml"] --> Typos
    Typos --> Report["Diagnostics / --write-changes"]
    Sharbh["Sharbh / srx-verify (Docs Interop)"] --> Report
```

---

## Release Notes and Feature Evolution

* **`v1.53.0` (`2026-12-01`, `main` `0dbc987e79`, `4,264` stars, `Apache-2.0` / `MIT`):** Updated the curated typo dictionary with November 2026 additions (`#1639`).
* **Frequent monthly cadence:** Followed `v1.52.2` (`2026-11-11`), `v1.52.1` (`2026-11-09`), and `v1.52.0` (`2026-11-02`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `_typos.toml` / `typos.toml` (validated by `config.schema.json`), inline ignore regexes, and `default.extend-exclude` rules.
* **Trust scope:** Read-only scanner unless `--write-changes` is passed; run read-only in CI and pin GitHub Action commit SHAs (`action.yml`).
* **Keybindings:** None; non-interactive CLI.

---

## Developer Workflow Analysis

1. **Configure exclusions:** Define domain-specific terms and generated paths inside `_typos.toml`.
2. **Run local check:** Execute `typos` (**`v1.53.0+`**) against source code and Markdown docs before committing.
3. **Review `--write-changes`:** Inspect suggested fixes carefully to avoid mutating public API names or historical quotes.
4. **Integrate in CI:** Record pass/fail status alongside `srx-docgen` and `lychee` inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `4,264` stars, `205` forks, `155` open issues, and `24` open PRs on `crate-ci/typos` (`Apache-2.0` and `MIT`).
* **Scan wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-30`):** Zero active advisories reported on `crate-ci/typos`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Public-API rename hazard:** Running `--write-changes` indiscriminately can rename misspelled exported symbols and break SemVer compatibility.
* **Dictionary gaps:** Precision-first design intentionally misses novel typos absent from its curated word list.

---

## Architectural Trade-offs and Limitations

* **Zero-noise precision vs. recall:** Far fewer false positives than `cspell` or `codespell` on codebases, while intentionally ignoring rare unknown misspellings.
* **Pure-Rust speed vs. grammar checking:** Catches typos fast across huge trees without replacing ASD-STE100 or grammar linters like `harper-core`.
* **External `Interop` vs. embedded crate:** Kept strictly out-of-process from Sharbh's runtime workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `4,264` stars, `0` GHSAs. | Misses typos absent from curated dict. |
| Edition 2024, `resolver = "3"`, `deny.toml`. | Missing root `SECURITY.md` file. |

| Opportunities | Threats |
| :--- | :--- |
| Fast CI check for code + Sharbh docs. | Blind `--write-changes` breaks APIs. |
| Schema-checked `_typos.toml` config. | Overlap with `cspell` & `harper-core`. |

* **Strategic takeaway:** Keep **`typos`** strictly as an external CI/docs spell-check **`Interop`** tool (`ADR-0008`), complementary to Sharbh's `harper-core` and STE-100 checks.

---

## Competitive Positioning and TCO

| Dimension | typos (`v1.53.0`) | lychee (`v0.25.0`) | git-cliff (`v2.14.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Rust (`resolver = "2"`) | Rust (`resolver = "2"`) | Pure Rust |
| Primary role | Source code spell check | Async link checker | Changelog generator | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; negligible CI cost catching embarrassing doc and identifier typos early.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Runs zero-noise typo gating across polyglot repositories without drowning developers in false positives.
* **SRE / operator:** Catches misspelled config keys, CLI flags, and runbook instructions before incidents occur.
* **Developer:** Checks identifiers, comments, and Markdown locally in milliseconds via pre-commit hooks.
* **Switching costs and lock-in:** Low — uses simple TOML allowlists (`_typos.toml`); migration friction involves translating ignore lists, and churn triggers include missing domain-specific terms or preferring full grammar checks (`harper-core`).

---

## STRIDE Threat Model

| Category | Risk in typos (`v1.53.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered external GitHub Action tag | Pin `action.yml` commit SHA in CI |
| **Tampering** | Untrusted PR disables `_typos.toml` | Review `_typos.toml` diffs via CODEOWNERS |
| **Repudiation** | Unrecorded CI doc-lint bypass | Archive check output inside `srx-verify` |
| **Information Disclosure** | Scans unintended secret files | Exclude private dirs in `_typos.toml` |
| **Denial of Service** | Slow scan on huge generated blobs | Exclude build/vendor artifacts |
| **Elevation of Privilege** | Auto-fix mutates exported identifiers | Run read-only in CI (no `--write-changes`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Blind `--write-changes` breaks API | Medium | Low | Compile or SemVer break | `cargo check` / `semver-checks` | Revert rename & add allowlist entry |
| Missed novel misspelling | Low | Medium | Typo ships in docs | Human review / `harper-core` | Add word upstream or local dict |
| MSRV build mismatch (`1.95`) | Low | Low | Failed source install | `srx doctor` check | Use prebuilt release binary |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vuln triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Open-source maintainers and Rust/polyglot engineering teams enforcing clean docs & code. |
| **Positioning & Messaging** | Source code spell checker fast and accurate enough to run automatically on every commit. |
| **Distribution & Acquisition Channels** | Distributed via `crate-ci/typos` (`4,264` stars), crates.io, Homebrew, and GitHub Actions. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); stewarded by `crate-ci`. |
| **Sales Motion & Adoption Loop** | Adopted immediately in CI because low-false-positive design requires minimal config. |
| **Ecosystem, Partnerships & Moats** | Curated dictionary, `config.schema.json`, and `resolver = "3"` Rust engineering quality. |
| **Retention, Expansion & Risks** | Focused strictly on typos; complements rather than replaces grammar or STE-100 linters. |

### Sharbh Counter-GTM Playbook

* **Read-only CI `Interop`:** Execute `typos` **`v1.53.0+`** alongside `srx-docgen` and `lychee` (`ADR-0008`).
* **Pair with `harper-core`:** Combine fast typo detection with Sharbh's native STE-100 grammar linting.
* **Peer alignment:** Sits beside `lychee`, `git-cliff`, and `cargo-machete`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes typos Effective Today

* Trusted **`Apache-2.0`** and **`MIT`** source spell checker (`4,264` stars, `205` forks, `v1.53.0`) on Edition 2024 + Cargo resolver `3` (`rust-version = "1.95"`), with strict workspace lints, `config.schema.json`, `deny.toml`, `benchsuite/`, `AI_POLICY.md`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External docs/code `Interop`:** Complements Sharbh's native pure-Rust `harper-core` / STE-100 linter inside `srx-verify` (`ADR-0008`).
* **Safe CI discipline:** Runs read-only without automatic `--write-changes` identifier mutation.
* **Peer alignment:** Sits beside `lychee`, `git-cliff`, and `dprint`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Automatically renaming source identifiers without compiler/SemVer verification.
* Missing root `SECURITY.md` disclosure policy in widely adopted CI tooling.
* Relying on typo dictionaries alone for controlled-vocabulary standards (`ASD-STE100`).

---

## Primary Sources

* [crate-ci/typos Repository (Apache-2.0 / MIT)](https://github.com/crate-ci/typos)
* [typos `v1.53.0` Release Notes](https://github.com/crate-ci/typos/releases/tag/v1.53.0)

---

## Cross-References

* [lychee Dossier](../lychee/README.md)
* [git-cliff Dossier](../git-cliff/README.md)
* [dprint Dossier](../dprint/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
