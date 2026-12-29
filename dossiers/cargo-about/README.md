# cargo-about

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [EmbarkStudios/cargo-about](https://github.com/EmbarkStudios/cargo-about) | [embark.rs](http://embark.rs)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`edition = "2024"`, `rust-version = "1.88.0"`, `src/cargo-about/main.rs`) Cargo plugin generating third-party license listings and `NOTICE` bundles (`about.toml`, `about.hbs`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cargo-about** (`EmbarkStudios/cargo-about`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `EmbarkStudios/cargo-about` | SPDX `Apache-2.0` | release `0.9.3` | stars `820` | pushed `2026-10-26` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `cargo about` subcommand (`src/cargo-about/main.rs`, `cli` feature) generating HTML/text `NOTICE` bundles. |
| **TUI** | None | Non-interactive CLI generator only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Docs in `docs/` only; emits static HTML output files. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `820` stars, `59` forks, `47` open issues, and `14` open PRs on `EmbarkStudios/cargo-about` (`main` branch, HEAD `8dd595a270` committed and pushed `2026-10-26`).
* **Verified releases:** Latest **`0.9.3`** (`2026-10-26`), after `0.9.2` (`2026-08-18`), `0.9.1` (`2026-07-02`), and `0.9.0` (`2026-04-24`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; ships root `SECURITY.md`, `about.toml`, `about.hbs`, `about_list_by_crate_example.hbs`, and `deny.toml`.

---

## Core Concepts and Technical Mechanisms

* **Attribution bundle generator (`about.hbs`, `about_list_by_crate_example.hbs`):** Renders Handlebars templates combining SPDX expressions, copyright notices, and full license texts across Cargo dependency trees.
* **Rust 2024 baseline (`edition = "2024"`, `rust-version = "1.88.0"`):** Matches modern Cargo workspaces and compiles release binaries with `strip = "debuginfo"` and `lto = true`.
* **Dependency graphing (`krates 0.21` with `serialize`):** Reconstructs workspace dependency graphs cleanly with platform/feature filtering.
* **Feature-gated CLI (`cli`):** Separates core library logic from CLI crates (`clap`, `fern`, `jiff`, `mimalloc`, `nu-ansi-term`, `handlebars`).
* **Diagnostic spans (`codespan 0.13`, `codespan-reporting 0.13`):** Reports missing license texts or SPDX parse errors with exact TOML source context.
* **Manifest synthesis fixes (`#319`, `#320`, `0.9.3`):** Repaired synthetic manifest resolution issues affecting complex workspace layouts.
* **Verifiable release checksums (`#324` / `#323`, `0.9.3`):** Writes archive filenames into each `.sha256` release file so `sha256sum -c` verifies downloads directly.
* **CA bundle refresh (`#328`, `0.9.3`):** Updated `rustls` and root CA dependencies to address compromised intermediate certificates.
* **Ignore-aware file discovery (`ignore 0.4`):** Walks crate license files efficiently while respecting ignore rules.
* **Declarative configuration (`about.toml`, `deny.toml`, `SECURITY.md`):** Lets teams specify accepted licenses, clarify rules, and self-checks alongside root disclosure docs.
* **Why Sharbh uses it as Interop:** Sharbh relies on **`cargo-about`** strictly as an external release-time `NOTICE` generator **`Interop`** (`ADR-0008`), directly supporting Section 17 attribution bundles.

```mermaid
flowchart LR
    Graph["Cargo.lock + about.toml"] --> About["cargo-about CLI (0.9.3)"]
    Tmpl["about.hbs Handlebars Template"] --> About
    About --> Notice["NOTICE / Third-Party HTML Bundle"]
    Sharbh["Sharbh / srx-verify (Attribution Interop)"] --> Notice
```

---

## Release Notes and Feature Evolution

* **`0.9.3` (`2026-10-26`, `main` `8dd595a270`, `820` stars, `Apache-2.0` / `MIT`):** Fixed manifest synthesis (`#319`, `#320`), added archive names into release `.sha256` files for `sha256sum -c` (`#324`/`#323`), and updated `rustls` CA roots (`#328`).
* **Steady `0.9.x` cadence (`2026-04-24` to `2026-10-26`):** Shipped four maintenance releases following `0.8.4` (`2025-12-04`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `about.toml` policy settings, `about.hbs` / `about_list_by_crate_example.hbs` templates, and `resources/` assets.
* **Trust scope:** Release-time read-only attribution tool; verify downloaded release archives with `sha256sum -c` (**`0.9.3+`**) and review generated `NOTICE` files for non-Cargo C/C++/Zig dependencies separately.
* **Keybindings:** None; non-interactive Cargo subcommand.

---

## Developer Workflow Analysis

1. **Configure template:** Maintain `about.toml` and `about.hbs` aligned with Sharbh's Section 17 `Apache-2.0` attribution rules.
2. **Generate `NOTICE`:** Run `cargo about generate` (**`0.9.3+`**) during release preparation.
3. **Append non-Cargo items:** Combine output with manually audited C/C++/Zig/model-weight attribution entries.
4. **Verify and archive:** Confirm release `.sha256` integrity and record attribution outputs in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `820` stars, `59` forks, `47` open issues, and `14` open PRs on `EmbarkStudios/cargo-about` (`Apache-2.0` and `MIT`).
* **Generation wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `EmbarkStudios/cargo-about`; ships root `SECURITY.md`.
* **Non-Cargo blind spot:** Only discovers Rust crate metadata; bundled C/C++/Zig sources or external weights require separate tracking.
* **Template fragility:** Custom Handlebars templates (`about.hbs`) can silently omit text fields after upstream schema updates.
* **Checksum usability (fixed `0.9.3`):** Earlier `.sha256` files omitted archive filenames, breaking direct `sha256sum -c` verification (`#323`/`#324`).

---

## Architectural Trade-offs and Limitations

* **Release-time `NOTICE` generation vs. policy blocking:** Excels at producing redistributable attribution bundles, while failing builds on banned licenses belongs to `cargo-deny`.
* **Handlebars flexibility vs. strict SBOM formats:** Easy human-readable output, though SPDX/CycloneDX SBOM consumers often need additional converters.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `820` stars, `0` GHSAs. | Misses non-Cargo C/C++/Zig artifacts. |
| Edition 2024 CLI with flexible `about.hbs`. | Manual template maintenance on upgrades. |

| Opportunities | Threats |
| :--- | :--- |
| Direct fit for Sharbh Section 17 `NOTICE` flow. | Competition from generic SPDX/CycloneDX SBOM tools. |
| `0.9.3` fixes `sha256sum -c` & `rustls` CA roots. | Incomplete license files in third-party crates. |

* **Strategic takeaway:** Keep **`cargo-about`** strictly as a release-time attribution **`Interop`** generator (`ADR-0008`), paired with `cargo-deny` and `cargo-vet`.

---

## Competitive Positioning and TCO

| Dimension | cargo-about (`0.9.3`) | cargo-deny (`0.22.3`) | Anchore Grant (`v0.8.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Go (`go 1.26.8`) | Pure Rust |
| Primary role | `NOTICE`/license generator | License/advisory/ban gate | SBOM license gate | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; eliminates hours of manual third-party license text collection per release.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Automates reproducible third-party `NOTICE` and HTML attribution files during release packaging.
* **SRE / operator:** Verifies release archive checksums (`#324`) and keeps `rustls` CA bundles current (`#328`).
* **Developer:** Diagnoses missing upstream license files cleanly with `codespan-reporting` diagnostics before release freeze.
* **Switching costs and lock-in:** Low — templates are plain Handlebars and configs are TOML; migration friction involves rewriting `about.hbs` layouts, and churn triggers include non-Cargo SBOM requirements or missing SPDX/CycloneDX emitters.

---

## STRIDE Threat Model

| Category | Risk in cargo-about (`0.9.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Tampered release binary download | Verify `.sha256` with `sha256sum -c` (**`0.9.3+`**) |
| **Tampering** | Modified `about.toml` hides license | Protect `about.toml` via CODEOWNERS review |
| **Repudiation** | Unrecorded attribution release artifact | Archive generated `NOTICE` in `srx-verify` |
| **Information Disclosure** | Unwanted local paths in HTML report | Sanitize generated bundle before publishing |
| **Denial of Service** | Huge transitive graph template render | Run in CI with bounded memory/timeout |
| **Elevation of Privilege** | Compromised CA during license fetch | Require **`0.9.3+`** (`#328` `rustls` CA fix) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Omitted non-Cargo C/Zig notice | High | Medium | Incomplete legal attribution | Section 17 audit | Append verified non-Cargo notices |
| Broken `about.hbs` field omission | Medium | Low | Blank entries in `NOTICE` | Diff check on output | Fix template & add CI test |
| Stale `rustls` CA (`< 0.9.3`) | Medium | Low | TLS verification risk | Version gate check | Upgrade to **`0.9.3+`** (`#328`) |
| Missing filename in `.sha256` | Low | Low | Failed scripted verification | `sha256sum -c` check | Pin release **`0.9.3+`** (`#324`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust release-engineering and legal-compliance teams shipping binaries or containers. |
| **Positioning & Messaging** | Simple Cargo plugin compiling full third-party license attribution bundles from your dependency graph. |
| **Distribution & Acquisition Channels** | Distributed via `EmbarkStudios/cargo-about` (`820` stars), crates.io, and GitHub Releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); Embark Studios open-source tool. |
| **Sales Motion & Adoption Loop** | Natural companion adopted alongside `cargo-deny` to automate `NOTICE` files. |
| **Ecosystem, Partnerships & Moats** | Shared `krates`/`codespan` foundation with `cargo-deny` and clean Handlebars templates. |
| **Retention, Expansion & Risks** | Cargo-only visibility encourages pairing with container SBOM scanners like `grant`. |

### Sharbh Counter-GTM Playbook

* **Direct Section 17 integration:** Run `cargo-about` **`0.9.3+`** at release time to build Sharbh's `NOTICE` bundle (`ADR-0008`).
* **Cover non-Cargo sources:** Pair with `grant` / manual Section 17 manifests for C/C++/Zig dependencies.
* **Peer alignment:** Sits beside `cargo-deny`, `cargo-vet`, and `grant`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cargo-about Effective Today

* Focused **`Apache-2.0`** and **`MIT`** attribution generator (`820` stars, `59` forks, `0.9.3`) on Edition 2024 (`rust-version = "1.88.0"`), with `krates`, `handlebars`, `codespan-reporting`, `0.9.3` fixes (`#319`, `#320`, `#324`, `#328`), `SECURITY.md`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External attribution `Interop`:** Executes `cargo about generate` during Sharbh release builds (`ADR-0008`) without bloating runtime binaries.
* **Defense-in-depth:** Complements `cargo-deny` (policy gates) and `cargo-vet` (human code audits).
* **Peer alignment:** Sits beside `cargo-deny`, `cargo-vet`, and `grant`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Publishing release checksum files without archive filenames compatible with `sha256sum -c`.
* Assuming Cargo-only license graphs capture bundled C/C++/Zig assets or model weights.
* Allowing unreviewed edits to attribution templates to silently drop mandatory copyright notices.

---

## Primary Sources

* [EmbarkStudios/cargo-about Repository (Apache-2.0 / MIT)](https://github.com/EmbarkStudios/cargo-about)
* [Embark Studios](http://embark.rs)
* [cargo-about `0.9.3` Release Notes](https://github.com/EmbarkStudios/cargo-about/releases/tag/0.9.3)

---

## Cross-References

* [cargo-deny Dossier](../cargo-deny/README.md)
* [cargo-vet Dossier](../cargo-vet/README.md)
* [Anchore Grant Dossier](../grant/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
