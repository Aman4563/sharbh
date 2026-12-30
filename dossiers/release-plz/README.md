# release-plz

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [release-plz/release-plz](https://github.com/release-plz/release-plz) | [release-plz.dev](https://release-plz.dev) (alias `MarcoIeni/release-plz`)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`edition = "2024"`, Cargo `resolver = "3"`, `crates/*`) automated Cargo release PR and crates.io publishing CLI (`cargo 0.102.0`, `git2 0.21.0`, `git-cliff-core 2.14.2`, `release-plz.toml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **release-plz** (`release-plz/release-plz`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `release-plz/release-plz` | SPDX `Apache-2.0` | release `release-plz-v0.5.1` | stars `1,543` | pushed `2026-12-30` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `release-plz` CLI running `update`, `release-pr`, and `release` commands across Cargo workspaces. |
| **TUI** | None | Non-interactive CLI output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Documentation site `release-plz.dev` (`website/`) only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,543` stars, `209` forks, `143` open issues, and `53` open PRs on `release-plz/release-plz` (`main` branch, HEAD `b2dc5643a1` committed and pushed `2026-12-30`).
* **Verified redirect alias:** `MarcoIeni/release-plz` redirects cleanly to `release-plz/release-plz` (verified `2026-12-30`).
* **Verified releases:** Latest **`release-plz-v0.5.1`** (`2026-12-26`), after `release-plz-v0.5.0` (`2026-12-03`), `release-plz-v0.4.3` (`2026-11-02`), and `release-plz-v0.4.2` (`2026-10-27`).
* **Live Security Advisories (`0`, verified `2026-12-30`):** Zero active GitHub Security Advisories; ships `AGENTS.md`, `deny.toml`, `lychee.toml`, `release-plz.toml`, and `.schema/`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Automated release PRs (`release-pr`, `release`):** Detects API/commit changes, bumps versions, updates changelogs, opens reviewable release PRs, and publishes tags/crates on merge.
* **Latest Rust workspace (`edition = "2024"`, `resolver = "3"`):** Tracks modern Cargo resolution semantics across modular crates under `crates/*`.
* **Embedded Cargo & SemVer stack (`cargo 0.102.0`, `cargo_metadata 0.23.0`, `semver 1.0.26`):** Reuses real Cargo internals for dependency ordering and registry checks.
* **Changelog integration (`git-cliff-core 2.14.2`, `git-conventional 1.0.0`, `parse-changelog 0.6.13`, `tera 2.0.0`):** Generates formatted release notes directly using `git-cliff`'s library crate.
* **Checkout credential fix (`#3395`, `release-plz-v0.5.1`):** Honors the checkout credential persistence prompt during initialization to prevent unwanted stored tokens.
* **Unreleased changelog & metadata fixes (`#3356`, `#3370`, `#3362`, `#3361`):** Applies `changelog_include` on unreleased packages, bumps build-metadata diffs, reports invalid version requirements without panicking, and updates wildcard pre-release requirements.
* **Git and HTTP resilience (`git2 0.21.0`, `reqwest 0.13.1`, `reqwest-retry 0.9.0`, `tokio 1.47.1`):** Retries transient forge/registry failures automatically while wrapping secrets with `secrecy 0.10.3`.
* **Schema and TOML editing (`schemars 1.0.4`, `toml 1.0.0`, `toml_edit 0.25.0`):** Generates JSON Schema (`.schema/`) and updates `Cargo.toml` preserving comments and formatting.
* **Self-checked CI hygiene (`deny.toml`, `lychee.toml`, `clippy.toml`, `rustfmt.toml`):** Enforces dependency licenses, docs links, and formatting inside upstream CI.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `release-plz/release-plz`.
* **Why Sharbh uses it as Interop:** Sharbh manages its single-source `VERSION` via `srx-xtask` and treats **`Apache-2.0`**/`MIT` `release-plz` strictly as an optional external Cargo-publishing **`Interop`** tool (`ADR-0008`).

```mermaid
flowchart LR
    Commits["Main Branch Commits"] --> RP["release-plz (v0.5.1 / cargo 0.102)"]
    Cliff["git-cliff-core 2.14.2"] --> RP
    RP --> PR["Release PR (Cargo.toml + CHANGELOG)"]
    PR --> Pub["Tag & crates.io Publish"]
    Sharbh["Sharbh / srx-xtask (VERSION Sync)"] -. "Interop Ref" .-> Pub
```

---

## Release Notes and Feature Evolution

* **`release-plz-v0.5.1` (`2026-12-26`, `main` `b2dc5643a1`, `1,543` stars, `Apache-2.0` / `MIT`):** Honored checkout credential persistence prompts (`#3395`), applied `changelog_include` for unreleased packages (`#3356`), bumped build-metadata diffs (`#3370`), reported invalid version requirements without panicking (`#3362`), and updated wildcard pre-release requirements (`#3361`).
* **Active late-2026 cadence:** Followed `release-plz-v0.5.0` (`2026-12-03`) and `release-plz-v0.4.3` (`2026-11-02`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `release-plz.toml` (validated against `.schema/`) controlling `changelog_include`, SemVer update flags, and publish settings.
* **Trust scope:** Holds write permissions to open PRs, create tags, and publish to crates.io; run **`release-plz-v0.5.1+`** (`#3395` credential prompt fix), use `persist-credentials: false` in Actions checkouts, and scope publish tokens per crate.
* **Keybindings:** None; non-interactive CLI.

---

## Developer Workflow Analysis

1. **Validate config schema:** Check `release-plz.toml` against `.schema/` inside PR checks.
2. **Generate release PR:** Run `release-plz release-pr` (**`v0.5.1+`**) on `main` pushes with minimal repo tokens.
3. **Review version bumps:** Verify changelogs and SemVer changes (`cargo-semver-checks`) before merging.
4. **Publish & attest:** Execute `release-plz release` on merge using scoped crates.io tokens and archive receipts in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,543` stars, `209` forks, `143` open issues, and `53` open PRs on `release-plz/release-plz` (`Apache-2.0` and `MIT`).
* **Release-prep wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-30`):** Zero active advisories reported on `release-plz/release-plz`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **High CI privilege blast radius:** Automated publishing workflows hold Git tag and crates.io publish tokens, requiring strict `zizmor` auditing and `#3395` credential-persistence hygiene.
* **Embedded `cargo` compile weight:** Linking `cargo 0.102.0` directly produces heavy source builds relative to lightweight CLI tools.

---

## Architectural Trade-offs and Limitations

* **End-to-end Rust release automation vs. custom `srx-xtask`:** Automates crates.io publishing cleanly, yet Sharbh enforces a single repository `VERSION` with SSH-signed tags via pure-Rust `srx-xtask`.
* **Embedded `cargo` crate vs. CLI invocation:** Gains accurate resolver behavior at the cost of fast-moving Cargo API coupling.
* **External `Interop` vs. embedded crate:** Kept strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `1,543` stars, `0` GHSAs. | High privilege scope in publish workflows. |
| Edition 2024, `resolver = "3"`, `git-cliff-core`. | Missing root `SECURITY.md` file. |

| Opportunities | Threats |
| :--- | :--- |
| Natural companion to `cargo-semver-checks`. | Persisted Git tokens if misconfigured (`#3395`). |
| Rapid fixes (`v0.5.1` `#3356`–`#3395`). | Heavy `cargo 0.102` source-build cost. |

* **Strategic takeaway:** Keep **`release-plz`** strictly as an optional external Cargo-publishing **`Interop`** tool (`ADR-0008`), audited with `zizmor` and pinned at **`>= release-plz-v0.5.1`**.

---

## Competitive Positioning and TCO

| Dimension | release-plz (`v0.5.1`) | git-cliff (`v2.14.2`) | cargo-dist (`v0.34.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Rust (`resolver = "2"`) | Rust (`edition = "2021"`) | Pure Rust |
| Primary role | Cargo release PR/publish | Changelog generator | Multi-OS release packager | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; eliminates repetitive manual crate version bumps and publish steps.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Automates release PRs, changelog updates, and multi-crate crates.io publishing across workspaces.
* **SRE / operator:** Enforces scoped tokens, `persist-credentials: false` (`#3395`), and signed tags on release merges.
* **Developer:** Reviews generated version bumps and release notes in a single pull request before publishing.
* **Switching costs and lock-in:** Low — uses standard `Cargo.toml` and Git tags; migration friction involves porting `release-plz.toml`, and churn triggers include credential-persistence policies or custom monorepo signing rules.

---

## STRIDE Threat Model

| Category | Risk in release-plz (`v0.5.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unsigned release tags/commits | Require SSH-signed tags (`tag.gpgsign=true`) |
| **Tampering** | Untrusted PR edits `release-plz.toml` | Protect config & workflows via CODEOWNERS |
| **Repudiation** | Unreviewed auto-publish on main | Require human merge of release PR |
| **Information Disclosure** | Persisted checkout creds (`#3395`) | Pin **`>= v0.5.1`** + `persist-credentials: false` |
| **Denial of Service** | Panic on invalid version req (`#3362`) | Pin **`>= v0.5.1`** clean error handling |
| **Elevation of Privilege** | Over-scoped crates.io publish token | Use crate-scoped OIDC trusted publishing |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Persisted Git token in CI | High | Low | Repo write token exposure | `zizmor` + `#3395` check | Upgrade **`>= v0.5.1`** & rotate token |
| Accidental breaking publish | High | Low | Broken downstream builds | `cargo-semver-checks` gate | Yank version & cut patched release |
| Invalid version req panic | Low | Low | Failed update PR job | Tool exit code | Upgrade **`>= v0.5.1`** (`#3362`) |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vuln triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust library and multi-crate workspace maintainers publishing regularly to crates.io. |
| **Positioning & Messaging** | Release Rust crates directly from CI without writing fragile bash scripts. |
| **Distribution & Acquisition Channels** | Distributed via `release-plz/release-plz` (`1,543` stars), `release-plz.dev`, crates.io, and Actions. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); community-maintained project. |
| **Sales Motion & Adoption Loop** | Zero-friction GitHub Action replacing manual `cargo publish` checklists. |
| **Ecosystem, Partnerships & Moats** | Deep `git-cliff-core` + `cargo` embedding, `.schema/` validation, and strong community adoption. |
| **Retention, Expansion & Risks** | Heavy `cargo` crate dep churn and security sensitivity around publish tokens. |

### Sharbh Counter-GTM Playbook

* **Keep Sharbh version control native:** Sharbh enforces `VERSION` + SSH-signed tags via pure-Rust `srx-xtask`.
* **Audit publish workflows:** Scan any external `release-plz` workflow with `zizmor` (`>= v1.28.0`).
* **Peer alignment:** Sits beside `git-cliff`, `cargo-dist`, and `cargo-semver-checks`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes release-plz Effective Today

* Strong **`Apache-2.0`** and **`MIT`** Rust release orchestrator (`1,543` stars, `209` forks, `release-plz-v0.5.1`, alias `MarcoIeni/release-plz`) on Edition 2024 + resolver `3`, embedding `cargo 0.102.0` and `git-cliff-core 2.14.2`, with `.schema/`, `deny.toml`, `#3395`/`#3362` fixes, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External publishing `Interop`:** Supports teams automating crates.io releases while Sharbh keeps `VERSION` sync and SSH-signed tags in `srx-xtask` (`ADR-0008`).
* **Tighter default posture:** Pairs external release PRs with `zizmor` and `cargo-semver-checks`.
* **Peer alignment:** Sits beside `git-cliff`, `cargo-dist`, and `cargo-semver-checks`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Persisting checkout credentials on disk in automated CI workflows (`#3395`).
* Panicking on malformed user-supplied version requirement strings (`#3362`).
* Missing root `SECURITY.md` disclosure policy in high-privilege release tooling.

---

## Primary Sources

* [release-plz/release-plz Repository (Apache-2.0 / MIT)](https://github.com/release-plz/release-plz)
* [release-plz Documentation](https://release-plz.dev)
* [release-plz `release-plz-v0.5.1` Release Notes](https://github.com/release-plz/release-plz/releases/tag/release-plz-v0.5.1)

---

## Cross-References

* [git-cliff Dossier](../git-cliff/README.md)
* [cargo-dist Dossier](../cargo-dist/README.md)
* [cargo-semver-checks Dossier](../cargo-semver-checks/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
