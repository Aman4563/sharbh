# mdBook

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [rust-lang/mdBook](https://github.com/rust-lang/mdBook) ([mdBook Docs](https://rust-lang.github.io/mdBook/))
* **Access & License:** Weak copyleft, **`MPL-2.0`**
* **Language / Stack:** **Rust** (`edition = "2024"`, `rust-version = "1.91.0"`) static documentation generator (`mdbook-core`, `mdbook-driver`, `mdbook-html`, `mdbook-markdown`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **mdBook** (`rust-lang/mdBook`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rust-lang/mdBook` | SPDX `MPL-2.0` | release `v0.5.4` | stars `22449` | pushed `2026-12-24` | verified `2026-12-31` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `mdbook` binary supports `init`, `build`, `watch`, `serve`, `test`, and `clean`. |
| **TUI** | None | Non-interactive terminal output only. |
| **Desktop GUI** | None | No bundled desktop application. |
| **IDE** | None | No first-party IDE extension. |
| **Web** | Partial | Outputs static HTML sites with client-side `elasticlunr-rs` search and live-reload `axum` server. |
| **Mobile** | None | Responsive static HTML output only; no native app. |
| **Tablet** | None | Responsive static HTML output only; no native app. |
| **TV** | None | No wallboard display target. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `22,449` stars, `1,927` forks, `622` open issues, and `79` open PRs on `rust-lang/mdBook` (`main` branch, HEAD `fa459cce6a` committed `2026-12-24`).
* **Verified releases:** Latest **`v0.5.4`** (`2026-07-06`), after `v0.5.3` (`2026-05-19`), `v0.5.2` (`2025-12-11`), and `v0.5.1` (`2025-11-20`).
* **Live Security Advisories (`1` historical, verified `2026-12-31`):** `GHSA-gx5w-rrhp-f436` / `CVE-2020-26297` `[high]` (`2021-01-04`, affected `>= 0.1.4`, patched `0.4.5`) covered XSS in the search page; **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Four-crate workspace architecture (`mdbook-core`, `mdbook-driver`, `mdbook-html`, `mdbook-markdown`):** Splits core configuration, build orchestration, HTML rendering, and Markdown parsing into clean internal crates.
* **Rust 2024 baseline (`edition = "2024"`, `rust-version = "1.91.0"`):** Adopts modern Rust language semantics across workspace members.
* **Local preview server (`axum 0.8.9`, `futures-util 0.3.33`):** Serves built HTML books locally with WebSocket live reload.
* **Static search index (`elasticlunr-rs 3.1.0`):** Generates client-side JSON search indexes without any backend database.
* **HTML and template stack (`html5ever 0.40.0`, `ego-tree 0.11.0`, `handlebars 6.4.3`):** Parses HTML fragments into DOM trees and renders Handlebars themes.
* **Filesystem traversal (`glob 0.3.4`, `ignore 0.4.31`, `indexmap 2.14.0`):** Matches source chapters, respects ignore rules, and keeps deterministic ordering.
* **CLI and shell completions (`clap 4.6.5`, `clap_complete 4.6.8`):** Generates flag parsers and shell completion scripts.
* **Bundled icon font (`font-awesome-as-a-crate 0.4.0`):** Embeds UI icons directly into rendered book assets.
* **Frontend lint tooling (`eslint.config.mjs`, `package.json`):** Validates embedded JavaScript search and theme assets separately from Cargo.
* **Historical search XSS advisory (`GHSA-gx5w-rrhp-f436` / `CVE-2020-26297`):** Demonstrated risk when static search snippets render untrusted HTML; patched in `0.4.5`.
* **License exclusion rationale (`MPL-2.0`):** Weak copyleft `MPL-2.0` is excluded from Sharbh's Cargo allowlist; Sharbh builds clean-room documentation tooling (`srx-docgen`) under **`Apache-2.0`**.

```mermaid
flowchart LR
    Src["Markdown Chapters & book.toml"] --> Core["mdbook-core / mdbook-markdown"]
    Core --> Driver["mdbook-driver CLI (v0.5.4)"]
    Driver --> Html["mdbook-html (handlebars / html5ever)"]
    Html --> Index["elasticlunr-rs Search Index"]
    Index --> Serve["axum Preview / Static Site"]
    Sharbh["Sharbh / srx-docgen (Apache-2.0 Clean-Room)"] -.->|"MPL-2.0 Excluded"| Driver
```

---

## Release Notes and Feature Evolution

* **`v0.5.4` (`2026-07-06`, `main` `fa459cce6a`, `22,449` stars, `MPL-2.0`):** Latest release in the `0.5.x` line following the split into `mdbook-core`, `mdbook-driver`, `mdbook-html`, and `mdbook-markdown`.
* **Release cadence:** Followed `v0.5.3` (`2026-05-19`), `v0.5.2` (`2025-12-11`), and `v0.5.1` (`2025-11-20`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `book.toml` defines book metadata, preprocessors, output renderers, and search settings alongside `SUMMARY.md`.
* **Trust scope:** External preprocessor commands in `book.toml` run arbitrary shell processes during `mdbook build`; never run untrusted books outside a sandbox.
* **Keybindings:** Rendered HTML pages bind `S` or `/` to search, `ArrowLeft`/`ArrowRight` to chapter navigation, and `?` to help.

---

## Developer Workflow Analysis

1. **Author chapters:** Store Markdown files and `SUMMARY.md` inside `src/`.
2. **Build locally:** External `MPL-2.0` projects run `mdbook build` or `mdbook serve` with `axum 0.8.9`.
3. **Verify code blocks:** External Rust books run `mdbook test` against doctests.
4. **Sharbh clean-room path:** Sharbh avoids `MPL-2.0` linkage and runs pure-Rust `srx-docgen` under **`Apache-2.0`**.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `22,449` stars, `1,927` forks, `622` open issues, and `79` open PRs on `rust-lang/mdBook` (`MPL-2.0`).
* **Build throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (excluded `MPL-2.0` tool).

---

## Security Posture, CVEs, and User Pain Points

* **Historical Advisory (`GHSA-gx5w-rrhp-f436` / `CVE-2020-26297`, `[high]`, `2021-01-04`):** Search-page XSS affected `>= 0.1.4` and received a fix in `0.4.5`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Arbitrary preprocessor execution:** Configured `[preprocessor.*]` commands execute local binaries directly from `book.toml`.
* **High backlog volume:** `622` open issues and `79` open PRs signal slow maintenance throughput for niche feature requests.

---

## Architectural Trade-offs and Limitations

* **`MPL-2.0` copyleft vs. permissive reuse:** File-level copyleft blocks direct crate embedding or code copying inside **`Apache-2.0`** Sharbh.
* **Bundled JavaScript theme vs. pure-Rust static output:** Ships JS assets checked by `eslint.config.mjs` and `package.json`, adding cross-toolchain hygiene overhead.
* **Hand-configured preprocessors vs. deterministic doc sync:** Relies on external shell preprocessors instead of verified zero-crate sync markers.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| `22,449` stars, Rust ecosystem standard docs format. | **`MPL-2.0`** excluded from Sharbh Cargo allowlist. |
| Modular `0.5.x` 4-crate layout, Rust 2024. | `622` open issues, no root `SECURITY.md`. |

| Opportunities | Threats |
| :--- | :--- |
| Clean UX reference for `SUMMARY.md` navigation. | Historical XSS (`CVE-2020-26297`) in search UI. |
| `mdbook-markdown` split improves upstream clarity. | Arbitrary preprocessor commands in `book.toml`. |

* **Strategic takeaway:** Keep **`mdBook`** strictly **`Disqualified`** under `MPL-2.0`; study only its observable navigation UX while building pure-Rust `srx-docgen` under **`Apache-2.0`**.

---

## Competitive Positioning and TCO

| Dimension | mdBook (`v0.5.4`) | dprint (`v0.54.3`) | lychee (`lychee-v0.25.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MPL-2.0`** | **`MIT`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Disqualified`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Rust + Wasm | Rust (`resolver = "2"`) | Pure Rust |
| Primary role | Static docs generator | Code formatter | Link checker | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` upstream license, yet `MPL-2.0` compliance review cost prevents direct embedding in Sharbh.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Publishes internal engineering handbooks and versioned API guides without database infrastructure.
* **SRE / operator:** Hosts static HTML documentation artifacts offline inside air-gapped clusters with zero backend services.
* **Developer:** Reads searchable Markdown chapters and runs embedded Rust doctests from one repository tree.
* **Switching costs and lock-in:** Medium — `SUMMARY.md` and standard Markdown migrate cleanly, yet custom Handlebars themes and external preprocessors add migration friction; churn triggers include `MPL-2.0` policy bans, slow PR triage, and preprocessor security risks.

---

## STRIDE Threat Model

| Category | Risk in mdBook (`v0.5.4`) | Mitigation in Sharbh (`srx` / `srx-docgen`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered external preprocessor binary on `PATH` | Zero external shell preprocessors in `srx-docgen` |
| **Tampering** | Unsafe HTML injection in generated search page | Strict escaping and CSP headers on static output |
| **Repudiation** | Stale docs built from unverified source tree | Enforce `cargo xtask docs check` in CI hooks |
| **Information Disclosure** | Ambient secrets read by custom preprocessors | Keep doc generation pure Rust with zero ambient env reads |
| **Denial of Service** | Unbounded search JSON size on huge doc sets | Bound index generation and paginate large catalogs |
| **Elevation of Privilege** | Arbitrary command execution in `book.toml` | Never execute untrusted repo config commands |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `MPL-2.0` crate enters `Cargo.lock` | High | Low | License compliance failure | `cargo xtask` license check | Remove crate; use `srx-docgen` |
| Search-page XSS (`CVE-2020-26297`) | High | Low | Reader browser session | Security audit / CSP | Pin `>= 0.4.5` or avoid tool |
| Untrusted `book.toml` preprocessor runs | High | Medium | Local developer host | Static config review | Isolate builds in sandbox |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vulnerability triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust project maintainers, documentation teams, and OSS ecosystems. |
| **Positioning & Messaging** | Canonical Rust-native Markdown book generator behind The Rust Programming Language book. |
| **Distribution & Acquisition Channels** | Distributed via `rust-lang/mdBook` (`22,449` stars), crates.io, and GitHub Releases. |
| **Pricing, Packaging & Monetization** | Free **`MPL-2.0`** OSS (`$0`); backed by Rust project contributors. |
| **Sales Motion & Adoption Loop** | Official Rust book showcase drives organic adoption across Rust repositories. |
| **Ecosystem, Partnerships & Moats** | Large third-party preprocessor ecosystem and `SUMMARY.md` familiarity. |
| **Retention, Expansion & Risks** | High adoption creates inertia, while `MPL-2.0` blocks permissive crate embedding. |

### Sharbh Counter-GTM Playbook

* **Zero copyleft leakage:** Exclude `MPL-2.0` `mdBook` from Sharbh runtime and build dependencies (`srx-docgen` stays **`Apache-2.0`**).
* **Zero-JS verification:** Sync repository docs deterministically with `srx-docgen` rather than JS-linted themes (`eslint.config.mjs`).
* **Peer alignment:** Pair pure-Rust doc checks with `typos` and `lychee` CI **`Interop`** lanes.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes mdBook Effective Today

* Mature Rust documentation generator (`22,449` stars, `1,927` forks, `v0.5.4`) on Edition 2024 (`rust-version = "1.91.0"`), split into `mdbook-core`, `mdbook-driver`, `mdbook-html`, and `mdbook-markdown`, with `elasticlunr-rs 3.1.0` static search and `axum 0.8.9` live reload.

### 2. How Sharbh Outperforms or Uses It

* **Excluded (`Disqualified`):** Sharbh does not link, embed, or copy code from `MPL-2.0` `mdBook`.
* **Clean-room pure Rust:** `srx-docgen` handles deterministic Markdown sync, header enforcement, and link verification with zero external crates under **`Apache-2.0`**.
* **Safe-by-default design:** Eliminates arbitrary shell preprocessor hooks found in `book.toml`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Weak copyleft `MPL-2.0` licensing inside permissive **`Apache-2.0`** build pipelines.
* Arbitrary shell command execution through repository-supplied preprocessor tables.
* Historical client-side search XSS (`GHSA-gx5w-rrhp-f436` / `CVE-2020-26297`) and missing root `SECURITY.md`.

---

## Primary Sources

* [rust-lang/mdBook Repository (MPL-2.0)](https://github.com/rust-lang/mdBook)
* [mdBook `v0.5.4` Release Notes](https://github.com/rust-lang/mdBook/releases/tag/v0.5.4)
* [GHSA-gx5w-rrhp-f436 / CVE-2020-26297 Advisory](https://github.com/rust-lang/mdBook/security/advisories/GHSA-gx5w-rrhp-f436)

---

## Cross-References

* [typos Dossier](../typos/README.md)
* [lychee Dossier](../lychee/README.md)
* [dprint Dossier](../dprint/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
