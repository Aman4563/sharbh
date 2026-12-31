# cargo-generate

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [cargo-generate/cargo-generate](https://github.com/cargo-generate/cargo-generate) ([cargo-generate Docs](https://cargo-generate.github.io/cargo-generate))
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`edition = "2021"`) project scaffolder (`liquid 0.26`, `rhai 1.27`, `gix 0.91`, `reqwest 0.13`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cargo-generate** (`cargo-generate/cargo-generate`, alias `ashleygwilliams/cargo-generate`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cargo-generate/cargo-generate` | SPDX `Apache-2.0` | release `v0.26.1` | stars `2502` | pushed `2026-12-30` | verified `2026-12-31` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `cargo generate` subcommand scaffolds Rust projects from Git or local templates. |
| **TUI** | Partial | Interactive prompts powered by `dialoguer 0.12` and `cliclack 0.5`. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Documentation site only (`cargo-generate.github.io/cargo-generate`). |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,502` stars, `210` forks, `23` open issues, and `8` open PRs on `cargo-generate/cargo-generate` (`main` branch, HEAD `1bbff53774` committed `2026-12-23`, pushed `2026-12-30`; alias `ashleygwilliams/cargo-generate`).
* **Verified releases:** Latest **`v0.26.1`** (`2026-12-08`), after `v0.26.0` (`2026-10-30`), `v0.25.1` (`2026-10-21`), and `v0.25.0` (`2026-09-18`).
* **Live Security Advisories (`0`, verified `2026-12-31`):** Zero active GitHub Security Advisories; ships `TEMPLATES.md`, `cliff.toml`, `release-plz.toml`, and `typos.toml`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Liquid template engine (`liquid 0.26`):** Substitutes project names, authors, and custom placeholders across template source files.
* **Embedded Rhai hook scripts (`rhai 1.27`):** Runs pre-generate, post-generate, and conditional scripts directly inside templates — creating a key supply-chain execution boundary.
* **Pure-Rust Git cloning (`gix 0.91`, `rust-tls`):** Fetches remote Git templates without shelling out to `git` (`GPL-2.0`) or OpenSSL.
* **Network client with SOCKS support (`reqwest 0.13`, `socks`):** Downloads favorite templates and handles proxied corporate environments.
* **Interactive CLI UX (`dialoguer 0.12`, `cliclack 0.5`):** Guides developers through placeholder prompts cleanly in terminal sessions.
* **Filename and ignore safety (`sanitize-filename 0.6`, `fs-err 3.3`, `ignore 0.4`, `regex 1.12`):** Sanitizes generated paths, surfaces clear filesystem errors, and skips ignored template files.
* **Workspace opt-out (`#1817`, `v0.26.1`):** Lets templates opt out of automatic parent workspace `members` registration.
* **Destination hook cwd (`#1818`, `v0.26.1`):** Executes final hooks inside the generated destination directory reliably.
* **Template documentation updates (`#1819`, `#1820`, `v0.26.1`):** Clarifies hook lifecycles and placeholder conventions in `TEMPLATES.md`.
* **Hygiene toolchain (`cliff.toml`, `release-plz.toml`, `typos.toml`):** Standardizes changelogs, automated releases, and spell checks across upstream CI.
* **Why Sharbh uses it as Interop:** Sharbh scaffolds internal crates via deterministic `srx-xtask` code; **`cargo-generate`** stays an optional external **`Interop`** scaffolder used only with trusted templates.

```mermaid
flowchart LR
    Repo["Git / Local Template + cargo-generate.toml"] --> Clone["gix 0.91 (rust-tls) / reqwest 0.13"]
    Clone --> Liquid["liquid 0.26 Placeholders + dialoguer/cliclack"]
    Liquid --> Rhai["rhai 1.27 Pre/Post Hooks (Trusted Only)"]
    Rhai --> Dest["Generated Crate (#1817 / #1818)"]
    Sharbh["Sharbh / srx-xtask (Optional Template Interop)"] --> Dest
```

---

## Release Notes and Feature Evolution

* **`v0.26.1` (`2026-12-08`, `main` `1bbff53774`, `2,502` stars, `Apache-2.0` / `MIT`):** Added opt-out for workspace registration (`#1817`), ran final hooks inside the destination directory (`#1818`), and updated hook/placeholder docs (`#1819`, `#1820`).
* **Steady late-2026 cadence:** Followed `v0.26.0` (`2026-10-30`), `v0.25.1` (`2026-10-21`), and `v0.25.0` (`2026-09-18`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `cargo-generate.toml` inside templates, user favorites file (`cargo-generate.toml` in user config dir), and CLI flags (`--git`, `--path`, `--name`, `--define`, `--silent`, `--allow-commands`).
* **Trust scope:** Embedded `rhai 1.27` hook scripts and optional system commands execute logic supplied by the template repository; never run untrusted templates without `--no-hooks` or sandbox isolation.
* **Keybindings:** Interactive terminal prompts (`ArrowUp`/`ArrowDown`, `Space`, `Enter`) powered by `dialoguer 0.12` and `cliclack 0.5`.

---

## Developer Workflow Analysis

1. **Audit template source:** Inspect `cargo-generate.toml` and every `.rhai` hook script before running generation.
2. **Pin commit or tag:** Use `--rev` or `--tag` when pulling remote templates via `gix 0.91`.
3. **Skip hooks for untrusted repos:** Review output files before enabling post-generate scripts.
4. **Verify workspace registration:** Use `#1817` opt-out inside `v0.26.1+` when generating nested crates.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,502` stars, `210` forks, `23` open issues, and `8` open PRs on `cargo-generate/cargo-generate` (`Apache-2.0` and `MIT`).
* **Scaffold latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-31`):** Zero active advisories reported on `cargo-generate/cargo-generate`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Embedded `rhai 1.27` hook risk:** Running third-party templates with active hooks turns scaffolding into code execution unless tightly audited or gated with explicit flags.
* **Workspace mutation surprise:** Auto-editing parent `Cargo.toml` files broke nested monorepo layouts until `#1817` added opt-out controls.

---

## Architectural Trade-offs and Limitations

* **Expressive `rhai` hooks vs. pure declarative templates:** Handles complex conditional scaffolding, yet widens security review requirements for every template.
* **Pure-Rust `gix 0.91` vs. system `git`:** Removes `GPL-2.0` CLI dependency, yet requires tracking `gix` edge cases on rare auth setups.
* **External `Interop` vs. built-in scaffolder:** Sharbh avoids embedding `rhai` template hooks inside `srxd`.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `2,502` stars, `0` GHSAs. | **`rhai 1.27`** hooks expand trust surface. |
| Pure-Rust `gix 0.91` (`rust-tls`), `liquid 0.26`. | Missing root `SECURITY.md` file. |

| Opportunities | Threats |
| :--- | :--- |
| Opt-out workspace edit (`#1817`) aids monorepos. | Untrusted templates abusing hook scripts. |
| Active hygiene (`cliff.toml`, `release-plz.toml`). | `reqwest`/`socks` widens proxy config surface. |

* **Strategic takeaway:** Keep **`cargo-generate`** strictly as an optional external **`Interop`** scaffolder restricted to pinned, hook-audited templates.

---

## Competitive Positioning and TCO

| Dimension | cargo-generate (`v0.26.1`) | cargo-dist (`v0.33.0`) | release-plz (`v0.5.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2021"`) | Rust | Rust (`edition = "2024"`) | Pure Rust |
| Primary role | Template project scaffolder | Release workflow generator | Release PR/publish CLI | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; speeds up greenfield project bootstrapping across teams.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes new microservice and crate repositories using curated internal templates with license headers and CI files.
* **SRE / operator:** Enforces consistent telemetry, container, and policy starter layouts across newly provisioned repositories.
* **Developer:** Scaffolds ready-to-compile Rust crates from one command without manual copy-paste cleanup.
* **Switching costs and lock-in:** Low — templates stay plain Git trees with `liquid` placeholders; migration friction is minimal, and churn triggers include hook security concerns or monorepo-specific internal scaffolding scripts.

---

## STRIDE Threat Model

| Category | Risk in cargo-generate (`v0.26.1`) | Mitigation in Sharbh (`srx` / Scaffold Lane) |
| :--- | :--- | :--- |
| **Spoofing** | Transferred slug (`ashleygwilliams/cargo-generate`) | Pin `cargo-generate/cargo-generate` and `--rev` |
| **Tampering** | Path traversal in template filenames | Rely on `sanitize-filename 0.6` and review diffs |
| **Repudiation** | Unrecorded template commit used to scaffold | Record template URL and SHA in project commit |
| **Information Disclosure** | Hook script reads ambient env secrets | Run untrusted templates inside secret-free sandbox |
| **Denial of Service** | Pathological `rhai` loop or huge template clone | Enforce timeout and disk caps in sandbox |
| **Elevation of Privilege** | Embedded `rhai 1.27` hook runs commands | Audit hooks and require explicit opt-in (`--allow-commands`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Malicious `rhai 1.27` hook executes | High | Low | Developer host compromise | Template code review | Audit `.rhai` files; sandbox run |
| Unexpected parent `Cargo.toml` edit | Low | Medium | Dirty monorepo manifest | `git diff` check | Enable `#1817` opt-out (`v0.26.1+`) |
| Final hook runs in wrong directory | Low | Low | Broken generated setup | Hook exit status | Upgrade to **`v0.26.1+`** (`#1818`) |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vulnerability triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust framework authors, developer advocates, and platform engineering teams. |
| **Positioning & Messaging** | Standard Rust template scaffolder powered by `liquid`, `rhai`, and pure-Rust `gix`. |
| **Distribution & Acquisition Channels** | Distributed via `cargo-generate/cargo-generate` (`2,502` stars), crates.io, and GitHub Releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); community-maintained org. |
| **Sales Motion & Adoption Loop** | Embedded guides for `embassy`, `leptos`, and `wasm-pack` drive constant new-user inflow. |
| **Ecosystem, Partnerships & Moats** | Clean `gix 0.91` (`rust-tls`) transport, rich `TEMPLATES.md`, and broad ecosystem mindshare. |
| **Retention, Expansion & Risks** | Steady utility; exposed primarily to supply-chain scrutiny around `rhai` hook scripts. |

### Sharbh Counter-GTM Playbook

* **Hook-free default:** Keep Sharbh internal scaffolding pure declarative Rust (`srx-xtask`) with zero embedded scripting hooks.
* **Pinned-template rule:** Require `--rev` and human review of `.rhai` scripts for external **`Interop`** usage.
* **Alias hygiene:** Record `ashleygwilliams/cargo-generate` -> `cargo-generate/cargo-generate` inside `dossiers/sources.md`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cargo-generate Effective Today

* Widely used **`Apache-2.0`** and **`MIT`** Rust scaffolder (`2,502` stars, `210` forks, `v0.26.1`) combining `liquid 0.26`, pure-Rust `gix 0.91` (`rust-tls`), `reqwest 0.13`, `cliclack 0.5`, workspace opt-out (`#1817`), destination-cwd final hooks (`#1818`), and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **Optional external `Interop`:** Developers may scaffold standalone repos with pinned, audited templates while Sharbh keeps core tooling hook-free.
* **Zero `rhai` risk in core:** Avoids embedding dynamic scripting hooks inside `srxd` or repository bootstrap paths.
* **Provenance clarity:** Tracks redirect alias `ashleygwilliams/cargo-generate` inside `dossiers/sources.md`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Executing embedded dynamic scripts (`rhai 1.27`) automatically during project scaffolding.
* Mutating parent workspace manifests silently without explicit opt-in (`#1817`).
* Missing root `SECURITY.md` disclosure policy in repository-bootstrap tooling.

---

## Primary Sources

* [cargo-generate/cargo-generate Repository (Apache-2.0 / MIT)](https://github.com/cargo-generate/cargo-generate)
* [cargo-generate `v0.26.1` Release Notes](https://github.com/cargo-generate/cargo-generate/releases/tag/v0.26.1)
* [cargo-generate Documentation](https://cargo-generate.github.io/cargo-generate)

---

## Cross-References

* [release-plz Dossier](../release-plz/README.md)
* [git-cliff Dossier](../git-cliff/README.md)
* [cargo-dist Dossier](../cargo-dist/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
