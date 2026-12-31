# cargo-expand

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [dtolnay/cargo-expand](https://github.com/dtolnay/cargo-expand)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`edition = "2021"`, `rust-version = "1.96"`) Cargo subcommand wrapping `rustc -Zunpretty=expanded` (`syn 3.0.12`, `prettyplease 0.3.2`, `bat 0.27`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cargo-expand** (`dtolnay/cargo-expand`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `dtolnay/cargo-expand` | SPDX `Apache-2.0` | release `1.0.132` | stars `3160` | pushed `2026-12-28` | verified `2026-12-31` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `cargo expand` subcommand prints macro-expanded Rust source. |
| **TUI** | None | Optional terminal paging via `bat 0.27` only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE plugin. |
| **Web** | None | No web interface. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,160` stars, `83` forks, `14` open issues, and `3` open PRs on `dtolnay/cargo-expand` (`master` branch, HEAD `f44df17c2a` committed `2026-12-28`).
* **Verified releases:** Latest **`1.0.132`** (`2026-12-28`), after `1.0.131` (`2026-12-25`), `1.0.130` (`2026-12-09`), and `1.0.129` (`2026-12-01`).
* **Live Security Advisories (`0`, verified `2026-12-31`):** Zero active GitHub Security Advisories; **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Nightly expansion wrapper (`rustc -Zunpretty=expanded`):** Invokes unstable rustc pretty-printing to emit post-macro Rust AST source without manual flags.
* **Item selector syntax (`syn 3.0.12`, `syn-select-next =0.4.0-alpha.1`):** Filters expanded output to a single function, struct, or module path rather than dumping entire crates.
* **Deterministic formatting (`prettyplease 0.3.2`, `verbatim`):** Formats expanded token streams cleanly in-process without spawning `rustfmt`.
* **Syntax-highlighted paging (`bat 0.27`, `paging`, `regex-fancy`, `console 0.16`):** Colorizes and pages terminal output interactively when stdout targets a TTY.
* **Macro token stack (`proc-macro2 1.0.113`, `quote 1.0.35`):** Supports clean AST manipulation and code emission alongside `syn 3.0.12`.
* **Toolchain discovery (`toolchain_find 0.5`):** Locates installed nightly Rust toolchains automatically when the active default is stable.
* **Cargo CLI integration (`clap 4`, `clap-cargo 0.19`, `cargo-subcommand-metadata 0.1`):** Matches native Cargo flag conventions and workspace target discovery.
* **Filesystem and argument helpers (`fs-err 3`, `tempfile 3.0`, `shlex 2`, `windows-sys 0.101`):** Reports clear I/O paths, manages temp expansion files, and handles Windows console APIs.
* **Recent `1.0.132` update (`2026-12-28`):** Added forced-keyword syntax support for builtins in `syn` selector handling.
* **High MSRV note (`rust-version = "1.96"`):** Requires Rust `1.96+` to build from source, above Sharbh's rolling `1.92.0+` floor.
* **Why Sharbh uses it as Interop:** Sharbh runs **`cargo-expand`** strictly as an optional local debugging **`Interop`** tool for proc-macro inspection, never as a workspace dependency.

```mermaid
flowchart LR
    Src["Rust Crate + Macros"] --> Expand["cargo-expand (1.0.132)"]
    Expand --> Rustc["rustc -Zunpretty=expanded (nightly)"]
    Rustc --> Syn["syn 3.0.12 / syn-select-next"]
    Syn --> Format["prettyplease 0.3.2 + bat 0.27"]
    Sharbh["Sharbh Developer (Macro Debug Interop)"] --> Expand
```

---

## Release Notes and Feature Evolution

* **`1.0.132` (`2026-12-28`, `master` `f44df17c2a`, `3,160` stars, `Apache-2.0` / `MIT`):** Added support for forced-keyword syntax for builtins.
* **Frequent late-2026 cadence:** Followed `1.0.131` (`2026-12-25`), `1.0.130` (`2026-12-09`), and `1.0.129` (`2026-12-01`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags (`--lib`, `--bin`, `--test`, `--tests`, `--theme`, `--ugly`, `--color`) and optional item path selectors.
* **Trust scope:** Executes crate `build.rs` scripts and procedural macros during expansion; never run on untrusted repositories outside a sandbox.
* **Keybindings:** Inherits `bat 0.27` pager keys (`j`, `k`, `/`, `q`) when paging is active.

---

## Developer Workflow Analysis

1. **Install nightly toolchain:** Install a Rust nightly toolchain via `rustup` alongside stable `1.96+`.
2. **Inspect target item:** Run `cargo expand module::item` to inspect derived trait code and declarative macros.
3. **Skip slow formatting:** Pass `--ugly` when expanded output is huge and raw compiler tokens suffice.
4. **Keep out of CI:** Avoid gating stable CI builds on unstable `-Zunpretty=expanded` output.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,160` stars, `83` forks, `14` open issues, and `3` open PRs on `dtolnay/cargo-expand` (`Apache-2.0` and `MIT`).
* **Expansion latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-31`):** Zero active advisories reported on `dtolnay/cargo-expand`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Compile-time code execution:** Expanding untrusted crates executes arbitrary `proc-macro` and `build.rs` code on the host.
* **Nightly compiler coupling:** Depends on unstable `-Zunpretty=expanded`, which can break across nightly compiler changes and demands Rust `1.96+` to build.

---

## Architectural Trade-offs and Limitations

* **In-process `prettyplease` vs. external `rustfmt`:** Faster and more resilient formatting on compiler-emitted code, yet adds `syn 3.0.12` compile weight.
* **Nightly-only feature vs. stable portability:** Accesses full rustc macro expansion directly, yet cannot run without nightly installed.
* **Pre-release selector crate (`syn-select-next =0.4.0-alpha.1`):** Pinned exact alpha version tracks upstream syntax changes closely.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `3,160` stars, `0` GHSAs. | Requires nightly `rustc` for expansion. |
| Fast `prettyplease`, `syn` item filtering. | `rust-version = "1.96"`, no root `SECURITY.md`. |

| Opportunities | Threats |
| :--- | :--- |
| Cuts proc-macro debugging time sharply. | Unstable `-Zunpretty=expanded` churn. |
| Clean `dtolnay` maintenance (`14` open issues). | Runs arbitrary `build.rs`/proc-macros. |

* **Strategic takeaway:** Keep **`cargo-expand`** strictly as an external local debugging **`Interop`** tool; never depend on nightly expansion or `1.96` MSRV in Sharbh CI.

---

## Competitive Positioning and TCO

| Dimension | cargo-expand (`1.0.132`) | cargo-hack (`v0.6.48`) | cargo-mutants (`v27.1.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2021"`) | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Pure Rust |
| Primary role | Macro expansion inspector | Feature/MSRV matrix tool | AST mutation tester | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; minimal disk cost for an optional nightly toolchain.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Audits generated `serde`, `clap`, or custom derive code when debugging compile errors or bloat.
* **SRE / operator:** Inspects expanded macro code inside sandboxed environments during dependency review.
* **Developer:** Verifies `macro_rules!` expansions quickly without hand-writing temporary debug files.
* **Switching costs and lock-in:** Zero — stateless CLI helper requiring no checked-in configuration; migration friction is zero, and churn triggers include nightly breakage or IDE-native expansion views inside `rust-analyzer`.

---

## STRIDE Threat Model

| Category | Risk in cargo-expand (`1.0.132`) | Mitigation in Sharbh (`srx` / Local Lane) |
| :--- | :--- | :--- |
| **Spoofing** | Altered nightly toolchain via unpinned installer | Pin rustup channels and verify checksums |
| **Tampering** | Modified proc-macro outputs altered code | Review `Cargo.lock` and audit macro crates |
| **Repudiation** | Debug expansion cited without commit pin | Record target SHA when sharing snippets |
| **Information Disclosure** | Ambient env read by `build.rs` or proc-macro | Run expansion inside secret-free sandbox |
| **Denial of Service** | Massive expanded AST stalls terminal pager | Scope output with item path selector |
| **Elevation of Privilege** | Untrusted crate executes arbitrary proc-macro | Never expand untrusted repos on host |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Nightly `-Zunpretty=expanded` change | Low | Medium | Local CLI error | Exit status | Update `cargo-expand` or pin nightly |
| MSRV `1.96` mismatch on old runner | Low | Medium | Install from source fails | `rustc --version` check | Keep outside stable `1.92.0+` CI |
| Untrusted proc-macro executes | High | Low | Developer host compromise | Sandboxing policy | Run only inside isolated container |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vulnerability triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust library authors, proc-macro maintainers, and systems developers. |
| **Positioning & Messaging** | Canonical one-command macro expansion viewer for the Rust ecosystem. |
| **Distribution & Acquisition Channels** | Distributed via `dtolnay/cargo-expand` (`3,160` stars), crates.io, and GitHub Releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); maintained by `dtolnay`. |
| **Sales Motion & Adoption Loop** | Cited directly inside Rust macro tutorials and compiler error discussions. |
| **Ecosystem, Partnerships & Moats** | Shares `syn`, `quote`, `proc-macro2`, and `prettyplease` stewardship with `dtolnay`. |
| **Retention, Expansion & Risks** | Essential debugging niche; partially overlaps with IDE `rust-analyzer` expansion actions. |

### Sharbh Counter-GTM Playbook

* **Stable-first CI:** Keep Sharbh builds on rolling MSRV `1.92.0+`; never depend on nightly `cargo-expand` or `1.96`.
* **Sandbox rule:** Treat macro expansion identically to compilation when inspecting external crates.
* **Peer alignment:** Complements `cargo-hack`, `cargo-mutants`, and `flamegraph` in developer toolbelts.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cargo-expand Effective Today

* Focused **`Apache-2.0`** and **`MIT`** Rust macro inspector (`3,160` stars, `83` forks, `1.0.132`) combining `rustc -Zunpretty=expanded`, `syn 3.0.12`, `syn-select-next =0.4.0-alpha.1`, `prettyplease 0.3.2`, `bat 0.27`, and `toolchain_find 0.5`, with `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **Optional local `Interop`:** Developers inspect proc-macro output without committing nightly requirements to Sharbh CI.
* **MSRV protection:** Isolates `rust-version = "1.96"` outside Sharbh's stable `1.92.0+` workspace graph.
* **Security posture:** Keeps untrusted macro expansion inside secret-free sandboxes.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Gating core build pipelines on unstable nightly compiler flags (`-Zunpretty=expanded`).
* Raising workspace MSRV (`1.96`) above rolling stable floors for auxiliary debug tools.
* Missing root `SECURITY.md` disclosure policy in widely used Rust CLI tooling.

---

## Primary Sources

* [dtolnay/cargo-expand Repository (Apache-2.0 / MIT)](https://github.com/dtolnay/cargo-expand)
* [cargo-expand `1.0.132` Release Notes](https://github.com/dtolnay/cargo-expand/releases/tag/1.0.132)

---

## Cross-References

* [cargo-hack Dossier](../cargo-hack/README.md)
* [cargo-mutants Dossier](../cargo-mutants/README.md)
* [flamegraph Dossier](../flamegraph/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
