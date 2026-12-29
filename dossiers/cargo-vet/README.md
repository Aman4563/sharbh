# cargo-vet

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [mozilla/cargo-vet](https://github.com/mozilla/cargo-vet) | [mozilla.github.io/cargo-vet](https://mozilla.github.io/cargo-vet/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`edition = "2021"`, `rust-version = "1.86"`) Cargo subcommand enforcing third-party crate code-audit ledgers (`supply-chain/`, `registry.toml`, `book/`, `src/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cargo-vet** (`mozilla/cargo-vet`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mozilla/cargo-vet` | SPDX `Apache-2.0` | release `v0.10.5` | stars `1,028` | pushed `2026-12-14` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `cargo vet` subcommand verifying audits, diffs, imports, and exemptions in `supply-chain/`. |
| **TUI** | Partial | Interactive terminal progress and diff guidance via `console` and `indicatif`. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Static mdBook docs (`book/` / `mozilla.github.io/cargo-vet/`) only. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,028` stars, `70` forks, `121` open issues, and `36` open PRs on `mozilla/cargo-vet` (`main` branch, HEAD `540fa98fcd` committed and pushed `2026-12-14`).
* **Verified releases:** Latest **`v0.10.5`** (`2026-12-11`), after `v0.10.4` (`2026-11-18`), `v0.10.3` (`2026-10-22`), and `v0.10.0` (`2024-10-03`).
* **Live Security Advisories (`2`, verified `2026-12-29`):** Both medium advisories patched by **`v0.10.5`**; **lacks a root `SECURITY.md` file**.

---

## Core Concepts and Technical Mechanisms

* **Audit-ledger enforcement (`supply-chain/`):** Requires every third-party crate version in `Cargo.lock` to carry a recorded human audit, trusted import, or explicit exemption.
* **Federated audit imports (`registry.toml`):** Imports signed or curated audit sets published by peer organizations such as Mozilla, Google, and Embark.
* **Delta-diff auditing (`similar 2.7.0`):** Computes source diffs between previously audited crate versions and upgrades so reviewers inspect only changed code.
* **Git credential sanitization (`#717`, `v0.10.5`):** Scrubs `git credential fill` outputs from `--verbose debug` and `--verbose trace` logs when `--use-git-credentials` is passed, closing `GHSA-mqpw-924g-4mj5`.
* **Lowercase Git revision normalization (`#714`, `v0.10.5`):** Normalizes Git revision hashes to lowercase for deterministic exemption and audit matching.
* **Cargo graph inspection (`cargo_metadata 0.21.0`, `crates-index 3.10.0`):** Resolves workspace packages, features, and cached registry metadata across Rust workspaces.
* **HTTP fetch with Rustls (`reqwest 0.12.5`, `rustls-tls`):** Downloads crate tarballs and remote audit registries over pure-Rust TLS without OpenSSL.
* **Comment-preserving TOML edits (`toml_edit 0.22.26`):** Updates `audits.toml`, `config.toml`, and `imports.lock` cleanly without discarding reviewer annotations.
* **Async archive extraction (`tokio 1.45.1`, `tar 0.4.26`, `flate2 1.0.3`):** Streams and unpacks crate archives into isolated `tempfile 3.20.0` staging directories for diffing.
* **CLI parser and toolchain (`clap 4.5.39`, `edition = "2021"`, `rust-version = "1.86"`):** Updated MSRV to `1.86` inside `v0.10.5`.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `mozilla/cargo-vet`.
* **Why Sharbh uses it as Interop:** Sharbh uses **`cargo-vet`** strictly as an optional external human-audit **`Interop`** gate (`ADR-0008`) gated at **`>= v0.10.5`**.

```mermaid
flowchart LR
    Lock["Cargo.lock + supply-chain/"] --> Vet["cargo-vet CLI (v0.10.5)"]
    Reg["Federated Registries (registry.toml)"] --> Vet
    Vet --> Diff["Delta Diffs & Audit Gate"]
    Sharbh["Sharbh / srx-verify (Audit Interop >= v0.10.5)"] --> Diff
```

---

## Release Notes and Feature Evolution

* **`v0.10.5` (`2026-12-11`, `main` `540fa98fcd`, `1,028` stars, `Apache-2.0` / `MIT`):** Sanitized `git credential fill` debug/trace logs (`#717`, fixing `GHSA-mqpw-924g-4mj5`), normalized Git revision hashes to lowercase (`#714`), and updated MSRV to `1.86`.
* **`v0.10.4` (`2026-11-18`):** Fixed earlier `--use-git-credentials` logging issue (`GHSA-67mm-98mf-xfhf`) introduced in `v0.10.3` (`2026-10-22`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `supply-chain/config.toml`, `supply-chain/audits.toml`, `supply-chain/imports.lock`, and `registry.toml`.
* **Trust scope:** Enforce minimum version **`>= v0.10.5`**; avoid combining `--use-git-credentials` with `--verbose debug`/`trace` in shared CI logs, and review imported registry criteria carefully.
* **Keybindings:** Interactive terminal prompts during `cargo vet certify` and `cargo vet inspect`.

---

## Developer Workflow Analysis

1. **Enforce version floor:** Pin `cargo-vet` to **`>= v0.10.5`** inside CI and developer toolchains.
2. **Import trusted registries:** Pull peer audit sets declared in `supply-chain/config.toml` and lock them in `imports.lock`.
3. **Inspect upgrade deltas:** Run `cargo vet diff` to review only modified crate code before recording `safe-to-deploy` audits.
4. **Archive verification:** Store `cargo vet` pass logs and exemption justifications inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,028` stars, `70` forks, `121` open issues, and `36` open PRs on `mozilla/cargo-vet` (`Apache-2.0` and `MIT`).
* **Audit check wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`2`, verified `2026-12-29`, both patched by `v0.10.5`):**
  * `GHSA-mqpw-924g-4mj5` `[medium]` (`2026-12-11`, `<= 0.10.4`, patched `>= 0.10.5`): `--use-git-credentials` may log Git credentials (`git credential fill`) at debug/trace verbosity (fixed `#717`).
  * `GHSA-67mm-98mf-xfhf` `[medium]` (`2026-11-19`, `0.10.3`, patched `0.10.4`): Earlier `--use-git-credentials` credential logging exposure.
* **Mandatory version gate:** Block executions below **`>= v0.10.5`** inside CI and `srx-verify`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Review fatigue:** Large transitive dependency upgrades generate substantial human audit backlogs (`121` open issues upstream).

---

## Architectural Trade-offs and Limitations

* **Human code review vs. automated scanning:** Catches malicious supply-chain intent missed by CVE scanners, yet adds substantial reviewer cost compared to `cargo-deny`.
* **Federated trust vs. zero-trust:** Importing third-party audit registries speeds adoption while inheriting peer audit quality assumptions.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `1,028` stars, Mozilla-backed. | Missing root `SECURITY.md` file. |
| Federated audit reuse + delta-diff workflow. | Two `--use-git-credentials` log-leak GHSAs. |

| Opportunities | Threats |
| :--- | :--- |
| Mitigates typosquatting and malicious crate releases. | Long two-year gap (`v0.10.0`->`v0.10.3`) signals sporadic velocity. |
| Pairs with `cargo-deny` & `cargo-about`. | Large exemption lists weaken audit rigor. |

* **Strategic takeaway:** Keep **`cargo-vet`** as an optional external human-audit **`Interop`** tool (`ADR-0008`), gated at **`>= v0.10.5`**.

---

## Competitive Positioning and TCO

| Dimension | cargo-vet (`v0.10.5`) | cargo-deny (`0.22.3`) | cargo-about (`0.9.3`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2021"`) | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Pure Rust |
| Primary role | Human audit ledger | License/advisory/ban gate | `NOTICE`/license generator | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; real cost is engineering review hours offset by federated registry imports.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Governs third-party crate trust across high-assurance Rust repositories using federated audit registries.
* **SRE / operator:** Prevents unreviewed dependency upgrades from entering release builds and enforces **`>= v0.10.5`** in CI.
* **Developer:** Audits minimal version-to-version crate diffs via `cargo vet diff` instead of re-reading entire crates.
* **Switching costs and lock-in:** Low — audit records live in plain TOML under `supply-chain/`; migration friction involves porting historical exemptions and trust links, and churn triggers include audit fatigue or credential-leak regressions.

---

## STRIDE Threat Model

| Category | Risk in cargo-vet (`v0.10.5`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Malicious imported audit registry URL | Pin `registry.toml` imports in `imports.lock` |
| **Tampering** | Untrusted PR certifies self-audit | Require CODEOWNERS review on `supply-chain/` |
| **Repudiation** | Unattributed exemption additions | Record reviewer identity in Git + `srx-verify` |
| **Information Disclosure** | Git creds logged (`GHSA-mqpw-924g-4mj5`) | Gate **`>= v0.10.5`** and ban debug cred logging |
| **Denial of Service** | Massive delta diffs block CI upgrades | Batch upgrades + scope `safe-to-run` criteria |
| **Elevation of Privilege** | Over-broad `exemptions` mask malware | Track exemption age and shrink quarterly |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Credential leak in `< v0.10.5` logs | High | Medium | Exposed private Git tokens | `srx-verify` version gate | Upgrade **`>= v0.10.5`** & rotate tokens |
| Rubber-stamped delta audit | High | Medium | Malicious crate merged | Peer review sampling | Revert crate & tighten criteria |
| Stale upstream registry import | Medium | Medium | Outdated audit coverage | Lockfile age check | Refresh `imports.lock` regularly |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vuln reporting | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security-critical Rust teams (browsers, OS tooling, crypto, ADEs) auditing supply chains. |
| **Positioning & Messaging** | Reusable human-audit verification for third-party Rust crates powered by federated trust. |
| **Distribution & Acquisition Channels** | Distributed via `mozilla/cargo-vet` (`1,028` stars), crates.io, and GitHub Releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); community project initiated by Mozilla. |
| **Sales Motion & Adoption Loop** | Incremental adoption using baseline exemptions plus federated registry imports. |
| **Ecosystem, Partnerships & Moats** | Shared audit ecosystem (adopted by `cargo-deny` itself in `supply-chain/`). |
| **Retention, Expansion & Risks** | Episodic release cadence and human review cost limit adoption outside high-assurance teams. |

### Sharbh Counter-GTM Playbook

* **Gate strictly at `>= v0.10.5`:** Block older binaries susceptible to Git credential log leaks (`#717`).
* **Never pass secrets to child logs:** Sharbh's secret proxy keeps credentials outside child tool environments altogether.
* **Peer alignment:** Sits beside `cargo-deny`, `cargo-about`, and `go-tuf`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cargo-vet Effective Today

* Proven **`Apache-2.0`** and **`MIT`** Rust supply-chain auditing tool (`1,028` stars, `70` forks, `v0.10.5`) with delta-diff inspection (`similar`), comment-preserving TOML updates (`toml_edit`), federated audit imports (`registry.toml`), pure-Rust TLS (`reqwest` + `rustls-tls`), and same-day credential-leak patching (`#717`).

### 2. How Sharbh Outperforms or Uses It

* **External audit `Interop`:** Executes `cargo vet` gated at **`>= v0.10.5`** alongside `cargo-deny` (`ADR-0008`).
* **Secret isolation:** Keeps Git credentials completely out of verbose CLI child logs via Sharbh's secret proxy.
* **Peer alignment:** Sits beside `cargo-deny`, `cargo-about`, and `conftest`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Printing raw subprocess outputs (`git credential fill`) into debug or trace logs without structured redaction.
* Missing root `SECURITY.md` disclosure policy in supply-chain security tooling.
* Treating federated trust imports as equivalent to first-party verification without pinning criteria.

---

## Primary Sources

* [mozilla/cargo-vet Repository (Apache-2.0 / MIT)](https://github.com/mozilla/cargo-vet)
* [cargo-vet Book Documentation](https://mozilla.github.io/cargo-vet/)
* [cargo-vet `v0.10.5` Release Notes](https://github.com/mozilla/cargo-vet/releases/tag/v0.10.5)

---

## Cross-References

* [cargo-deny Dossier](../cargo-deny/README.md)
* [cargo-about Dossier](../cargo-about/README.md)
* [go-tuf Dossier](../go-tuf/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
