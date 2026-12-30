# cargo-semver-checks

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [obi1kenobi/cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`edition = "2024"`, `rust-version = "1.98"`) Trustfall-based SemVer linter querying rustdoc JSON (`trustfall 0.8.2`, `trustfall_rustdoc 0.41.0`, `gix 0.91.0`, `AGENTS.md`, `CODEOWNERS`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cargo-semver-checks** (`obi1kenobi/cargo-semver-checks`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `obi1kenobi/cargo-semver-checks` | SPDX `Apache-2.0` | release `v0.52.0` | stars `1,718` | pushed `2026-12-29` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `cargo semver-checks` subcommand comparing baseline and current crate APIs. |
| **TUI** | None | Structured CLI diagnostics rendered via Handlebars templates only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | No web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,718` stars, `154` forks, `204` open issues, and `29` open PRs on `obi1kenobi/cargo-semver-checks` (`main` branch, HEAD `2f6c38b9d3` committed and pushed `2026-12-29`).
* **Verified releases:** Latest **`v0.52.0`** (`2026-12-02`), after `v0.51.0` (`2026-10-03`), `v0.50.0` (`2026-08-01`), and `v0.49.0` (`2026-07-18`).
* **Live Security Advisories (`0`, verified `2026-12-30`):** Zero active GitHub Security Advisories; ships `AGENTS.md` and `CODEOWNERS`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Graph-query lint engine (`trustfall 0.8.2`, `trustfall_rustdoc 0.41.0`):** Expresses SemVer checks as declarative Trustfall queries over `v60`/`v61` rustdoc JSON schemas with `rayon` and `rustc-hash`.
* **279 lint rules (`v0.52.0`):** Added 20 new lints (7 breaking-change defaults, 13 opt-in API addition checks), fixed 51 existing lints, and retired 1 older lint.
* **Procedural-macro crate support (`v0.52.0`):** Checks proc-macro crates both across workspaces and when targeted individually via `--package`.
* **Rust 2024 baseline (`edition = "2024"`, `rust-version = "1.98"`):** Tracks cutting-edge stable rustdoc JSON formats and nightly PGO training (`scripts/pgo-nightlies.toml`).
* **Pure-Rust Git baseline loading (`gix 0.91.0`):** Extracts baseline crate revisions directly via `gitoxide` (`sha1`, `sha256`, `revision`, `unstable` for symlink handling).
* **Crates.io baseline client (`tame-index 0.28`, `reqwest 0.13.1` with `rustls`):** Fetches published baseline tarballs over pure-Rust TLS without OpenSSL.
* **Metadata and serialization (`cargo_metadata 0.23.0`, `semver 1.0.25`, `ron 0.12.0`, `handlebars 6.3.0`):** Resolves workspace packages, parses lint definitions, and formats human-readable failure reports.
* **CLI interface (`clap 4.5.26`, `clap-cargo 0.19.0`, `clap-verbosity-flag 3.0.2`):** Integrates seamlessly with Cargo package/workspace selection flags.
* **Error reporting and Windows ARM64 (`human-panic 2.0.2`, `bugreport 0.6.0`, `fs-err 3.0.0`):** Ships native Windows ARM64 binaries in `v0.52.0`.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `obi1kenobi/cargo-semver-checks`.
* **Why Sharbh uses it as Interop:** Sharbh invokes **`Apache-2.0`**/`MIT` `cargo-semver-checks` strictly as an optional external CI API-compatibility **`Interop`** gate (`ADR-0008`).

```mermaid
flowchart LR
    Base["Baseline Crate (gix / crates.io)"] --> Doc["rustdoc JSON (v60/v61)"]
    Cur["Current Workspace Crate"] --> Doc
    Doc --> Query["trustfall_rustdoc (279 Lints / v0.52.0)"]
    Query --> Report["SemVer Pass/Fail Gate"]
    Sharbh["Sharbh / srx-verify (API Gate Interop)"] --> Report
```

---

## Release Notes and Feature Evolution

* **`v0.52.0` (`2026-12-02`, `main` `2f6c38b9d3`, `1,718` stars, `Apache-2.0` / `MIT`):** Added 20 new lints (total `279`), fixed 51 existing lints covering methods, constants, enums, traits, and derives, added proc-macro crate support, and shipped Windows ARM64 binaries.
* **Consistent monthly cadence:** Followed `v0.51.0` (`2026-10-03`), `v0.50.0` (`2026-08-01`), and `v0.49.0` (`2026-07-18`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `[package.metadata.cargo-semver-checks]` / `[workspace.metadata.cargo-semver-checks]` lint overrides and CLI flags (`--package`, `--baseline-rev`).
* **Trust scope:** Executes `rustdoc` against the target crate graph; run in isolated CI sandboxes for untrusted PRs and pin **`v0.52.0+`** for proc-macro and `v60`/`v61` rustdoc compatibility.
* **Keybindings:** None; non-interactive Cargo subcommand.

---

## Developer Workflow Analysis

1. **Select baseline:** Compare HEAD against the previous release tag (`--baseline-rev`) or published crates.io version.
2. **Run local check:** Execute `cargo semver-checks` (**`v0.52.0+`**) before cutting minor or patch releases.
3. **Triage lint hits:** Fix accidental breaking changes or bump SemVer major/minor versions cleanly.
4. **Archive CI output:** Store pass/fail receipts inside `srx-verify` before release signing.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,718` stars, `154` forks, `204` open issues, and `29` open PRs on `obi1kenobi/cargo-semver-checks` (`Apache-2.0` and `MIT`).
* **Check wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-30`):** Zero active advisories reported on `obi1kenobi/cargo-semver-checks`.
* **Very high MSRV (`1.98`):** Building from source requires Rust `1.98+` matching tight `rustdoc` JSON format coupling (`v60`/`v61`).
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Untrusted build/proc-macro execution:** Running `rustdoc` executes build scripts and procedural macros from the scanned workspace.

---

## Architectural Trade-offs and Limitations

* **Query-driven accuracy vs. rustdoc JSON churn:** Trustfall queries make adding lints clean (`279` total), while coupling releases tightly to evolving rustdoc JSON schemas (`v60`/`v61`).
* **Library API scope vs. runtime behavior:** Detects public type/signature breaks statically, yet cannot catch semantic behavioral regressions tested by `cargo-nextest`.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `1,718` stars, `0` GHSAs. | Very high MSRV (`1.98`). |
| `279` Trustfall lints + pure-Rust `gix`/`rustls`. | Missing root `SECURITY.md` file. |

| Opportunities | Threats |
| :--- | :--- |
| Prevents accidental breaking crate releases. | Frequent rustdoc JSON format breakage. |
| Proc-macro checking landed in `v0.52.0`. | Runs untrusted `build.rs` during `rustdoc`. |

* **Strategic takeaway:** Keep **`cargo-semver-checks`** strictly as an external release-gate **`Interop`** tool (`ADR-0008`) for library API stability.

---

## Competitive Positioning and TCO

| Dimension | cargo-semver-checks (`v0.52.0`) | cargo-llvm-cov (`v0.9.4`) | cargo-machete (`v0.10.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Pure Rust |
| Primary role | SemVer API linter | LLVM test coverage | Unused dep scanner | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; saves downstream consumers from surprise breaking patch/minor releases.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Gates public Rust library crate releases automatically against accidental SemVer breaks.
* **SRE / operator:** Reduces emergency rollback releases caused by unannounced API incompatibilities.
* **Developer:** Verifies public enums, traits, methods, and proc-macros locally with `279` Trustfall lints before publishing.
* **Switching costs and lock-in:** Low — uses standard rustdoc JSON and `Cargo.toml` metadata; migration friction is minimal, and churn triggers include MSRV jumps (`1.98`) or `rustdoc` build-time overhead on huge workspaces.

---

## STRIDE Threat Model

| Category | Risk in cargo-semver-checks (`v0.52.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered baseline revision tag | Pin commit SHAs in `--baseline-rev` |
| **Tampering** | Untrusted PR disables lint rules | Protect `Cargo.toml` lint config via CODEOWNERS |
| **Repudiation** | Skipped SemVer check on release | Archive gate output inside `srx-verify` |
| **Information Disclosure** | Ambient tokens read by `build.rs` | Run inside `srx-sandbox` without secrets |
| **Denial of Service** | Slow `rustdoc` JSON build on huge crate | Cache baseline rustdoc artifacts in CI |
| **Elevation of Privilege** | Malicious proc-macro in PR | Never run unreviewed PRs outside sandbox |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Breaking change missed (semantic) | Medium | Medium | Downstream compile/logic bug | Test suite (`nextest`) | Yank/patch & add regression test |
| MSRV mismatch (`1.98`) | Low | Medium | Failed source install | `srx doctor` check | Install pinned prebuilt binary |
| False positive on edge trait | Low | Medium | Delayed crate release | Lint output review | Suppress scoped lint & file upstream |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vuln triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust library crate authors, SDK maintainers, and open-source workspace teams. |
| **Positioning & Messaging** | Automated SemVer violation detector preventing accidental breaking releases before publish. |
| **Distribution & Acquisition Channels** | Distributed via `obi1kenobi/cargo-semver-checks` (`1,718` stars), crates.io, and Actions. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); community-driven project. |
| **Sales Motion & Adoption Loop** | Zero-config CI adoption catching real breaking changes on first release PR. |
| **Ecosystem, Partnerships & Moats** | Deep Trustfall query engine, `279` lints, and `rustdoc` JSON collaboration. |
| **Retention, Expansion & Risks** | Tight rustdoc format coupling pushes MSRV upward (`1.98`). |

### Sharbh Counter-GTM Playbook

* **Use as external release gate:** Run `cargo-semver-checks` **`v0.52.0+`** inside `srx-verify` for library crates (`ADR-0008`).
* **Isolate `rustdoc` execution:** Always invoke inside secret-free sandboxes for PR checks.
* **Peer alignment:** Sits beside `cargo-llvm-cov`, `cargo-machete`, and `cargo-deny`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cargo-semver-checks Effective Today

* Best-in-class **`Apache-2.0`** and **`MIT`** Rust API SemVer linter (`1,718` stars, `154` forks, `v0.52.0`) on Edition 2024 (`rust-version = "1.98"`), shipping `279` Trustfall lints, proc-macro support, pure-Rust `gix`/`rustls`, Windows ARM64 binaries, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External API-gate `Interop`:** Invokes `cargo semver-checks` out-of-process inside `srx-verify` release lanes (`ADR-0008`).
* **Sandboxed PR checks:** Protects secrets during `rustdoc` compilation of untrusted PR branches.
* **Peer alignment:** Sits beside `cargo-llvm-cov`, `cargo-machete`, and `cargo-dist`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring bleeding-edge MSRV (`1.98`) inside core runtime workspace crates.
* Missing root `SECURITY.md` disclosure policy in widely used release-gate tooling.
* Executing untrusted build scripts and proc-macros without environment isolation.

---

## Primary Sources

* [obi1kenobi/cargo-semver-checks Repository (Apache-2.0 / MIT)](https://github.com/obi1kenobi/cargo-semver-checks)
* [cargo-semver-checks `v0.52.0` Release Notes](https://github.com/obi1kenobi/cargo-semver-checks/releases/tag/v0.52.0)

---

## Cross-References

* [cargo-llvm-cov Dossier](../cargo-llvm-cov/README.md)
* [cargo-machete Dossier](../cargo-machete/README.md)
* [cargo-dist Dossier](../cargo-dist/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
