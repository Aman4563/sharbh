# cargo-release

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [crate-ci/cargo-release](https://github.com/crate-ci/cargo-release)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`edition = "2024"`, `rust-version = "1.97"`) Cargo subcommand for versioning, tagging, and crates.io publishing
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cargo-release** (`crate-ci/cargo-release`, alias `sunng87/cargo-release`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `crate-ci/cargo-release` | SPDX `Apache-2.0` | release `v1.1.7` | stars `1607` | pushed `2026-12-28` | verified `2026-12-31` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `cargo release` subcommand manages `version`, `changes`, `replace`, `hook`, `commit`, `tag`, `publish`, and `push`. |
| **TUI** | None | Non-interactive dry-run-by-default CLI output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | No web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,607` stars, `141` forks, `72` open issues, and `12` open PRs on `crate-ci/cargo-release` (`main` branch, HEAD `66d30a72cf` committed `2026-12-28`; alias `sunng87/cargo-release`).
* **Verified releases:** Latest **`v1.1.7`** (`2026-10-21`), after `v1.1.6` (`2026-09-16`), `v1.1.5` (`2026-08-11`), and `v1.1.2` (`2026-03-24`).
* **Live Security Advisories (`0`, verified `2026-12-31`):** Zero active GitHub Security Advisories; ships `AI_POLICY.md`, `deny.toml`, `committed.toml`, `typos.toml`, and `release.toml`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Dry-run-by-default release pipeline:** Prints every version bump, file replacement, commit, tag, publish, and push action until callers pass `--execute`.
* **Granular subcommands (`version`, `changes`, `replace`, `hook`, `commit`, `tag`, `publish`, `push`):** Lets teams compose individual release steps independently inside custom scripts or CI jobs.
* **Strict Rust 2024 lint discipline (`edition = "2024"`, `rust-version = "1.97"`):** Enforces `unsafe_op_in_unsafe_fn`, `checked_conversions`, `dbg_macro`, `cast_possible_truncation`, and `allow_attributes_without_reason`.
* **Dependency security refresh (`v1.1.7`, `2026-10-21`):** Resolves reported security advisories across transitive dependencies cleanly.
* **Workspace-wide version bumps:** Coordinates dependent crate versions and `Cargo.toml` requirements inside multi-crate workspaces.
* **Pre-release text replacements (`pre-release-replacements`):** Updates version badges, changelogs, and documentation headers declaratively inside `release.toml`.
* **Explicit AI contribution policy (`AI_POLICY.md`):** Documents upstream contributor expectations for AI-assisted patches.
* **Automated repository hygiene (`deny.toml`, `committed.toml`, `typos.toml`):** Validates dependency licenses, Conventional Commit headers, and spelling in CI.
* **High MSRV note (`rust-version = "1.97"`):** Requires Rust `1.97+` to compile from source, exceeding Sharbh's rolling `1.92.0+` floor.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `crate-ci/cargo-release`.
* **Why Sharbh uses it as Interop:** Sharbh coordinates repository versions through `cargo xtask version` and `VERSION`; **`cargo-release`** serves strictly as an optional external **`Interop`** reference or helper for third-party Cargo repos.

```mermaid
flowchart LR
    Cfg["release.toml + Cargo Workspace"] --> Plan["cargo release (Dry-Run Default)"]
    Plan --> Exec["--execute: version / replace / hook"]
    Exec --> Sign["commit / tag (SSH Sign) / push"]
    Sign --> Pub["crates.io Publish"]
    Sharbh["Sharbh / srx-xtask (Optional Release Interop)"] --> Plan
```

---

## Release Notes and Feature Evolution

* **`v1.1.7` (`2026-10-21`, `main` `66d30a72cf`, `1,607` stars, `Apache-2.0` / `MIT`):** Resolved security advisories in dependencies.
* **Steady 2026 cadence:** Followed `v1.1.6` (`2026-09-16`), `v1.1.5` (`2026-08-11`), and `v1.1.2` (`2026-03-24`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `release.toml` (workspace or crate level), `[workspace.metadata.release]` inside `Cargo.toml`, and CLI flags (`--execute`, `--workspace`, `--no-publish`, `--sign-commit`, `--sign-tag`).
* **Trust scope:** `pre-release-hook` commands run arbitrary shell executables during release, and `--execute` pushes signed tags and publishes crates permanently to `crates.io`.
* **Keybindings:** None; non-interactive Cargo subcommand.

---

## Developer Workflow Analysis

1. **Preview changes safely:** Run `cargo release patch` without `--execute` to inspect planned diffs and publish order.
2. **Enforce commit and tag signing:** Enable `--sign-commit` and `--sign-tag` matching SSH `gpg.format=ssh` settings.
3. **Avoid unpinned MSRV failures:** Use prebuilt binaries or Rust `1.97+` runners when installing `v1.1.7+`.
4. **Keep Sharbh authoritative:** Run `cargo xtask version sync` and `cargo xtask release prepare` inside Sharbh itself.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,607` stars, `141` forks, `72` open issues, and `12` open PRs on `crate-ci/cargo-release` (`Apache-2.0` and `MIT`).
* **Release latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-31`):** Zero active advisories reported on `crate-ci/cargo-release`; `v1.1.7` patched dependency advisories promptly.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Arbitrary hook execution:** `pre-release-hook` runs repository-defined commands directly on maintainer machines carrying publish tokens.
* **Irreversible publish risk:** One misplaced `--execute` without `--no-publish` pushes permanent crate versions to `crates.io`.

---

## Architectural Trade-offs and Limitations

* **Local CLI release vs. PR-bot workflow (`release-plz`):** Gives maintainers direct local SSH-signing control, whereas `release-plz` automates PR-driven CI publishing.
* **Single `VERSION` source vs. `pre-release-replacements`:** Sharbh's `cargo xtask version` avoids regex replacement drift across docs.
* **High MSRV (`1.97`):** Keeps upstream codebase modern, yet prevents compilation on older `1.92.0+` builders.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `1,607` stars, `0` GHSAs. | `rust-version = "1.97"` exceeds `1.92.0+`. |
| Dry-run default, strict Rust 2024 lints. | Missing root `SECURITY.md`, hook risk. |

| Opportunities | Threats |
| :--- | :--- |
| Granular subcommands compose cleanly in CI. | Accidental irreversible `crates.io` publish. |
| Clear `AI_POLICY.md`, `deny.toml`, `committed.toml`. | Overlap with `release-plz` and `srx-xtask`. |

* **Strategic takeaway:** Keep **`cargo-release`** strictly as an optional external **`Interop`** tool; Sharbh drives its own SemVer and signed tags through pure-Rust `srx-xtask`.

---

## Competitive Positioning and TCO

| Dimension | cargo-release (`v1.1.7`) | release-plz (`v0.5.1`) | git-cliff (`v2.14.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Rust (`resolver = "2"`) | Pure Rust |
| Primary role | Local release orchestrator | Automated release PR/publish | Changelog generator | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; prevents botched multi-crate publish ordering.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Publishes ordered multi-crate Cargo workspaces reliably with dry-run verification before tagging.
* **SRE / operator:** Requires SSH-signed commits and release tags matching organization provenance policy.
* **Developer:** Automates repetitive version bumps and changelog updates locally with minimal configuration.
* **Switching costs and lock-in:** Low — `release.toml` is a small standalone TOML file; migration friction is low, and churn triggers include adopting PR-driven CI bots (`release-plz`), internal `xtask` pipelines, or MSRV `1.97` constraints.

---

## STRIDE Threat Model

| Category | Risk in cargo-release (`v1.1.7`) | Mitigation in Sharbh (`srx` / Release Lane) |
| :--- | :--- | :--- |
| **Spoofing** | Transferred slug (`sunng87/cargo-release`) | Pin `crate-ci/cargo-release` and verify SSH tags |
| **Tampering** | Compromised transitive dep in release CLI | Pin **`v1.1.7+`** (dependency advisory fixes) |
| **Repudiation** | Unsigned release commit or tag | Require `commit.gpgsign=true` and `tag.gpgsign=true` |
| **Information Disclosure** | `pre-release-hook` reads crates.io token | Split build/prep hooks from publish credentials |
| **Denial of Service** | Partial workspace publish leaves broken deps | Preview full publish plan with dry-run first |
| **Elevation of Privilege** | Untrusted `release.toml` runs shell hook | Never execute `--execute` on unreviewed PR repos |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Accidental `--execute` publishes crate | High | Low | Immutable `crates.io` release | Dry-run discipline | Yank broken version; cut patch |
| Untrusted `pre-release-hook` runs | High | Low | Maintainer host / token leak | Config review | Audit `release.toml`; isolate env |
| MSRV `1.97` install failure | Low | Medium | CI release job fails | `rustc --version` check | Pin runner or use prebuilt binary |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vulnerability triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust workspace maintainers publishing directly to `crates.io` under maintainer control. |
| **Positioning & Messaging** | Trusted, dry-run-first `crate-ci` Cargo release orchestrator with strict lint discipline. |
| **Distribution & Acquisition Channels** | Distributed via `crate-ci/cargo-release` (`1,607` stars), crates.io, and GitHub Releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); maintained under `crate-ci`. |
| **Sales Motion & Adoption Loop** | Safe dry-run preview builds immediate maintainer trust for multi-crate releases. |
| **Ecosystem, Partnerships & Moats** | Part of the respected `crate-ci` suite with `deny.toml`, `committed.toml`, and `AI_POLICY.md`. |
| **Retention, Expansion & Risks** | Steady incumbent facing competition from automated PR bots like `release-plz`. |

### Sharbh Counter-GTM Playbook

* **Single `VERSION` source:** Sharbh manages SemVer deterministically with `cargo xtask version sync` instead of regex `release.toml` edits.
* **Signed-tag gate:** Keep SSH signing mandatory (`tag.gpgsign=true`) across every release promotion.
* **Alias hygiene:** Record `sunng87/cargo-release` -> `crate-ci/cargo-release` inside `dossiers/sources.md`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cargo-release Effective Today

* Proven **`Apache-2.0`** and **`MIT`** Rust release CLI (`1,607` stars, `141` forks, `v1.1.7`) on Edition 2024 (`rust-version = "1.97"`), with dry-run defaults, strict workspace lints, `AI_POLICY.md`, `deny.toml`, `committed.toml`, dependency advisory fixes (`v1.1.7`), and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **Optional external `Interop`:** Available for external Cargo workspaces needing local signed release orchestration.
* **Deterministic internal tooling:** Sharbh replaces regex text replacements with `srx-xtask` reading one canonical `VERSION` file.
* **MSRV and provenance hygiene:** Keeps `1.97` outside Sharbh's `1.92.0+` workspace graph and tracks `sunng87/cargo-release` inside `dossiers/sources.md`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing arbitrary `pre-release-hook` shell execution with `crates.io` publish tokens.
* Relying on ad-hoc regex replacements instead of structured `srx:sync` markers and `VERSION`.
* Missing root `SECURITY.md` disclosure policy in release-critical supply-chain tooling.

---

## Primary Sources

* [crate-ci/cargo-release Repository (Apache-2.0 / MIT)](https://github.com/crate-ci/cargo-release)
* [cargo-release `v1.1.7` Release Notes](https://github.com/crate-ci/cargo-release/releases/tag/v1.1.7)

---

## Cross-References

* [release-plz Dossier](../release-plz/README.md)
* [git-cliff Dossier](../git-cliff/README.md)
* [cargo-dist Dossier](../cargo-dist/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
