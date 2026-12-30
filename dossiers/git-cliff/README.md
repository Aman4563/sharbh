# git-cliff

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [orhun/git-cliff](https://github.com/orhun/git-cliff) | [git-cliff.org](https://git-cliff.org)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`resolver = "2"`, 2-crate workspace: `git-cliff-core`, `git-cliff`) customizable Conventional Commits changelog generator (`cliff.toml`, `SECURITY.md`, `flake.nix`, `npm/`, `pypi/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **git-cliff** (`orhun/git-cliff`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `orhun/git-cliff` | SPDX `Apache-2.0` | release `v2.14.2` | stars `12,533` | pushed `2026-12-05` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `git-cliff` binary (`git-cliff` crate) generating Markdown/JSON changelogs from Git history. |
| **TUI** | None | Non-interactive CLI with `tracing-indicatif` progress indicators only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Docs site `git-cliff.org` (`website/`) only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `12,533` stars, `372` forks, `147` open issues, and `59` open PRs on `orhun/git-cliff` (`main` branch, HEAD `39ddd92349` committed and pushed `2026-12-05`).
* **Verified releases:** Latest **`v2.14.2`** (`2026-09-18`), after `v2.14.1` (`2026-09-01`), `v2.13.1` (`2026-04-26`), and `v2.13.0` (`2026-04-26`).
* **Live Security Advisories (`0`, verified `2026-12-30`):** Zero active GitHub Security Advisories; ships root `SECURITY.md`, `cliff.toml`, `lychee.toml`, and `typos.toml`.

---

## Core Concepts and Technical Mechanisms

* **Two-crate architecture (`git-cliff-core`, `git-cliff`):** Exposes reusable changelog parsing/rendering library APIs embedded directly by downstream release tools such as `release-plz` (`git-cliff-core 2.14.2`).
* **Multi-parser commits (`#1611`, `v2.14.2`):** Commit `4644e5f` enables parsing a single Git commit through multiple commit parsers sequentially.
* **Workdir include resolution (`#1369` / `#1627`, `v2.14.2`):** Resolves `--workdir` cleanly into a repository-relative include path for monorepo changelog generation.
* **Pure-Rust TLS remote integration (`reqwest 0.12.28`, `rustls-tls`, `rustls-tls-native-roots`, `zstd`):** Fetches remote GitHub/GitLab/Gitea PR and contributor metadata without OpenSSL.
* **Secret wrapper hygiene (`secrecy 0.8.0`):** Wraps remote API tokens inside typed `secrecy` containers to reduce accidental debug leaks.
* **Regex and glob filtering (`regex 1.11.1`, `glob 0.3.2`, `.cliffignore`):** Groups, skips, and transforms commit messages and paths using declarative rules inside `cliff.toml`.
* **Optimized release profile (`opt-level = 3`, `lto = true`, `codegen-units = 1`, `strip = true`):** Ships fast, stripped single binaries alongside `bench` profiling symbols.
* **Cross-ecosystem distribution (`npm/`, `pypi/`, `flake.nix`, `Dockerfile`):** Publishes native binaries wrapped for Rust, Node, Python, and Nix CI pipelines.
* **Platform config paths and logging (`etcetera 0.11.0`, `tracing 0.1.44`, `tracing-indicatif 0.3.14`):** Respects XDG/OS config locations with structured tracing output.
* **Self-audited docs hygiene (`lychee.toml`, `typos.toml`, `SECURITY.md`):** Validates links, spelling, and vulnerability disclosure policies right in the repository root.
* **Why Sharbh uses it as Interop:** Sharbh relies on **`Apache-2.0`**/`MIT` `git-cliff` strictly as an optional external release-note generator **`Interop`** (`ADR-0008`).

```mermaid
flowchart LR
    Git["Git History & Conventional Commits"] --> Core["git-cliff-core (v2.14.2)"]
    Cfg["cliff.toml & Templates"] --> Core
    Core --> Cli["git-cliff CLI / release-plz"]
    Cli --> Notes["CHANGELOG.md / Release Notes"]
    Sharbh["Sharbh / srx-verify (Release Interop)"] --> Notes
```

---

## Release Notes and Feature Evolution

* **`v2.14.2` (`2026-09-18`, `main` `39ddd92349`, `12,533` stars, `Apache-2.0` / `MIT`):** Allowed commits to be parsed by multiple parsers (`#1611`, commit `4644e5f`) and fixed `--workdir` resolution to repo-relative include paths (`#1369`/`#1627`).
* **Steady 2026 cadence:** Followed `v2.14.1` (`2026-09-01`), `v2.13.1` (`2026-04-26`), and `v2.13.0` (`2026-04-26`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `cliff.toml` (plus presets in `config/` and `examples/`), `.cliffignore`, and CLI flags (`--workdir`, `--tag`, `--unreleased`).
* **Trust scope:** Read-only Git history processor unless optional remote API tokens are configured (`secrecy 0.8.0`); keep CI tokens read-only and review custom template expressions before running on untrusted forks.
* **Keybindings:** None; non-interactive CLI.

---

## Developer Workflow Analysis

1. **Author `cliff.toml`:** Define commit parser rules, Conventional Commits groups, and Markdown templates.
2. **Preview unreleased notes:** Run `git-cliff --unreleased` (`v2.14.2+`) against the current branch.
3. **Generate release changelog:** Invoke standalone or through `release-plz` during release preparation.
4. **Verify docs output:** Check generated Markdown links and spelling with `lychee` and `typos` inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `12,533` stars, `372` forks, `147` open issues, and `59` open PRs on `orhun/git-cliff` (`Apache-2.0` and `MIT`).
* **Generation wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-30`):** Zero active advisories reported on `orhun/git-cliff`; ships root `SECURITY.md`.
* **Template complexity:** Rich Tera-based templates can become fragile or slow when formatting massive multi-year commit histories.
* **Token handling on remote fetch:** Optional GitHub/GitLab API enrichment requires scoped read-only tokens even with `secrecy` wrapping.
* **Monorepo path edge cases (`#1369`):** Earlier versions mishandled `--workdir` include paths until `v2.14.2` (`#1627`).

---

## Architectural Trade-offs and Limitations

* **Template flexibility vs. zero-config simplicity:** Supports bespoke release-note formatting and multi-parser commits (`#1611`), yet demands upfront `cliff.toml` tuning.
* **Standalone CLI vs. full release orchestrator:** Generates changelogs cleanly while leaving version bumps and crate publishing to `release-plz` or `srx-xtask`.
* **External `Interop` vs. embedded crate:** Kept strictly out-of-process from Sharbh's runtime workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `12,533` stars, `0` GHSAs. | Complex `cliff.toml` template tuning. |
| Reusable `git-cliff-core` + `SECURITY.md`. | Remote API fetch needs scoped tokens. |

| Opportunities | Threats |
| :--- | :--- |
| Standard library embedded by `release-plz`. | Noisy or malformed commit messages. |
| Multi-parser commits (`#1611`) fit monorepos. | Overlap with GitHub auto-release notes. |

* **Strategic takeaway:** Keep **`git-cliff`** strictly as an external release-note **`Interop`** tool (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | git-cliff (`v2.14.2`) | release-plz (`v0.5.1`) | lychee (`v0.25.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`resolver = "2"`) | Rust (`edition = "2024"`) | Rust (`resolver = "2"`) | Pure Rust |
| Primary role | Changelog generator | Cargo release automation | Async link checker | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; eliminates manual release-note editing across high-velocity workspaces.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes deterministic `CHANGELOG.md` generation across Rust, Node, Python, and Nix repositories.
* **SRE / operator:** Generates auditable release notes linked directly to Conventional Commits and PR references.
* **Developer:** Previews upcoming release changes locally with `git-cliff --unreleased` before tagging.
* **Switching costs and lock-in:** Low — outputs plain Markdown and reads standard Git history; migration friction involves porting `cliff.toml` templates, and churn triggers include complex monorepo path rules or opting for GitHub's native release-note generator.

---

## STRIDE Threat Model

| Category | Risk in git-cliff (`v2.14.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged commit metadata in notes | Verify signed tags/commits (`ssh`/`%G?=G`) |
| **Tampering** | Untrusted PR alters `cliff.toml` | Protect `cliff.toml` via CODEOWNERS |
| **Repudiation** | Missing release-note provenance | Archive generated changelog in `srx-verify` |
| **Information Disclosure** | Over-scoped API token for remote fetch | Use read-only minimal tokens; `secrecy` wrap |
| **Denial of Service** | Slow regex on massive Git log | Scope tag range (`--latest`) in CI |
| **Elevation of Privilege** | Unsafe postprocessor shell command | Review/disable external postprocessors |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Mis-scoped monorepo `--workdir` | Low | Medium | Wrong commits in changelog | Diff review on PR | Upgrade **`>= v2.14.2`** (`#1627`) |
| Malformed template syntax | Low | Low | Failed release-prep job | CI dry-run | Validate `cliff.toml` in PR checks |
| Secret leaked via CI log | High | Low | Exposed API read token | Secret scanner | Keep tokens read-only & masked |
| Unverified commit text injection | Low | Medium | Misleading Markdown links | `lychee` + review | Sanitize untrusted PR titles |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Open-source maintainers and release-engineering teams using Conventional Commits. |
| **Positioning & Messaging** | Highly customizable pure-Rust changelog generator with zero runtime dependencies. |
| **Distribution & Acquisition Channels** | Distributed via `orhun/git-cliff` (`12,533` stars), crates.io, npm, PyPI, Nix, and Docker. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); community-funded open-source tool. |
| **Sales Motion & Adoption Loop** | Zero-friction CLI drop-in adopted natively and transitively via `release-plz`. |
| **Ecosystem, Partnerships & Moats** | Dominant star count (`12,533`), `git-cliff-core` reuse, and cross-ecosystem packaging. |
| **Retention, Expansion & Risks** | Competes lightly with hosted forge release-note generators. |

### Sharbh Counter-GTM Playbook

* **External release `Interop`:** Invoke `git-cliff` **`v2.14.2+`** inside release preparation (`ADR-0008`).
* **Pair with `typos` & `lychee`:** Verify generated Markdown notes cleanly before signing tags.
* **Peer alignment:** Sits beside `release-plz`, `typos`, and `lychee`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes git-cliff Effective Today

* Dominant **`Apache-2.0`** and **`MIT`** changelog generator (`12,533` stars, `372` forks, `v2.14.2`) with reusable `git-cliff-core`, multi-parser commits (`#1611`), `--workdir` fixes (`#1627`), pure-Rust `reqwest`/`rustls`, `secrecy` token wrapping, `SECURITY.md`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External changelog `Interop`:** Runs `git-cliff` out-of-process during release prep (`ADR-0008`) without bloating `srxd`.
* **Verified release notes:** Pairs `git-cliff` output with `srx-docgen`, `typos`, and `lychee`.
* **Peer alignment:** Sits beside `release-plz`, `typos`, and `lychee`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Invoking arbitrary external postprocessor shell hooks from declarative config files.
* Treating unverified commit messages as authoritative security provenance without signed tags.
* Monorepo path resolution bugs when running from nested subdirectories (`#1369`).

---

## Primary Sources

* [orhun/git-cliff Repository (Apache-2.0 / MIT)](https://github.com/orhun/git-cliff)
* [git-cliff Documentation](https://git-cliff.org)
* [git-cliff `v2.14.2` Release Notes](https://github.com/orhun/git-cliff/releases/tag/v2.14.2)

---

## Cross-References

* [release-plz Dossier](../release-plz/README.md)
* [typos Dossier](../typos/README.md)
* [lychee Dossier](../lychee/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
