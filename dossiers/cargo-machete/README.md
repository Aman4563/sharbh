# cargo-machete

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [bnjbvr/cargo-machete](https://github.com/bnjbvr/cargo-machete)
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE.md` verified)
* **Language / Stack:** **Rust** (`edition = "2024"`) fast heuristic scanner finding unused dependencies in `Cargo.toml` (`grep 0.4.1`, `ignore 0.4.25`, `rayon 1.11.0`, `.pre-commit-hooks.yaml`, `action.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cargo-machete** (`bnjbvr/cargo-machete`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `bnjbvr/cargo-machete` | SPDX `MIT` | release `v0.10.1` | stars `1,434` | pushed `2026-12-21` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `cargo machete` subcommand scanning workspaces for unused dependencies with optional `--fix`. |
| **TUI** | None | Non-interactive CLI output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | No web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,434` stars, `61` forks, `31` open issues, and `7` open PRs on `bnjbvr/cargo-machete` (`main` branch, HEAD `679a7de36f` committed `2026-12-16`, pushed `2026-12-21`).
* **Verified releases:** Latest **`v0.10.1`** (`2026-11-15`), after `v0.10.0` (`2026-11-14`), `v0.9.2` (`2026-04-15`), and `v0.9.1` (`2025-08-15`).
* **Live Security Advisories (`0`, verified `2026-12-30`):** Zero active GitHub Security Advisories; ships `.pre-commit-hooks.yaml`, `Dockerfile`, and `action.yml`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Zero-compile heuristic scanning (`grep 0.4.1`, `ignore 0.4.25`):** Searches Rust source files using ripgrep internals without invoking `rustc`, finding unused crates in milliseconds.
* **Parallel workspace traversal (`rayon 1.11.0`, `walkdir 3.1.0`):** Scans multi-crate workspaces concurrently with low memory overhead.
* **Musl allocator tuning (`tikv-jemallocator 0.8.0`):** Replaces musl's slow default allocator on 64-bit targets to preserve parallel `rayon` scan speed.
* **Manifest inspection and edits (`cargo_metadata 0.23.1`, `cargo_toml 1.0.0`, `toml_edit 0.25.12`):** Parses workspace dependencies cleanly and supports comment-preserving `--fix` removals.
* **Minimal CLI surface (`argh 0.1.19`, `edition = "2024"`):** Keeps binary footprint tiny alongside fast compile times.
* **Release triple and macOS fixes (`#291`, `#293`, `v0.10.1`):** Fixed `aarch64` musl triple selection in GitHub Actions and restored macOS release binaries.
* **Ignore metadata rules (`[package.metadata.cargo-machete]`):** Lets workspaces declare proc-macros, feature-only crates, or build-script dependencies as intentionally kept.
* **CI and hook integration (`.pre-commit-hooks.yaml`, `action.yml`, `Dockerfile`):** Ships ready-to-use wrappers for pre-commit and GitHub Actions hygiene checks.
* **Structured logging (`log 0.4.31`, `pretty_env_logger 0.6.0`, `anyhow 1.0.102`):** Surfaces clear match reasoning when debugging false positives.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `bnjbvr/cargo-machete`.
* **Why Sharbh uses it as Interop:** Sharbh invokes **`MIT`** `cargo-machete` strictly as an optional external CI hygiene **`Interop`** linter (`ADR-0008`).

```mermaid
flowchart LR
    Cargo["Cargo.toml & Workspace Crates"] --> Machete["cargo-machete CLI (v0.10.1)"]
    Machete --> Scan["ripgrep / rayon Parallel Text Scan"]
    Scan --> Report["Unused Crates / --fix"]
    Sharbh["Sharbh / srx-verify (Dep Hygiene Interop)"] --> Report
```

---

## Release Notes and Feature Evolution

* **`v0.10.1` (`2026-11-15`, `main` `679a7de36f`, `1,434` stars, `MIT`):** Restored macOS release builds (`#293`) and fixed the `aarch64` musl triple in GitHub Actions (`#291`), published immediately after `v0.10.0` (`2026-11-14`).
* **Low-churn maintenance:** Follows `v0.9.2` (`2026-04-15`) with only `31` open issues.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `[package.metadata.cargo-machete]` / `[workspace.metadata.cargo-machete]` `ignored` lists plus CLI flags (`--fix`, `--with-metadata`).
* **Trust scope:** Fast text heuristic scanner; never auto-apply `--fix` blindly on untrusted or macro-heavy crates without running `cargo check` afterward.
* **Keybindings:** None; non-interactive Cargo subcommand.

---

## Developer Workflow Analysis

1. **Run fast check:** Execute `cargo machete` (**`v0.10.1+`**) across workspace crates before pull requests.
2. **Review candidates:** Confirm flagged crates are not used indirectly via macros, build scripts, or re-exports.
3. **Prune safely:** Remove truly unused entries and re-run `cargo check` / `cargo nextest`.
4. **Archive hygiene check:** Record pass output inside `srx-verify` alongside `cargo-deny`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,434` stars, `61` forks, `31` open issues, and `7` open PRs on `bnjbvr/cargo-machete` (`MIT`).
* **Scan wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-30`):** Zero active advisories reported on `bnjbvr/cargo-machete`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Heuristic false positives:** Text-search matching misses implicit crate uses (proc-macros, feature unification, `build.rs` outputs), requiring manual `ignored` allowlists.
* **Unsafe `--fix` surprise:** Automated dependency removal can break feature-gated builds if not paired with full target compilation.

---

## Architectural Trade-offs and Limitations

* **Millisecond speed vs. compiler exactness:** Far faster than `cargo-udeps` (which needs nightly compilation), yet sacrifices semantic compiler precision.
* **Zero-compile hygiene vs. build verification:** Works great as a fast pre-commit signal when paired with `cargo check` and `cargo-deny`.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, `1,434` stars, `0` GHSAs, `31` issues. | Heuristic false positives on macro crates. |
| No nightly needed; Edition 2024 + `jemalloc`. | Missing root `SECURITY.md` file. |

| Opportunities | Threats |
| :--- | :--- |
| Shrinks attack surface & compile times. | Blind `--fix` breaks feature-gated builds. |
| Instant pre-commit check via `.pre-commit-hooks.yaml`. | Overlap with compiler-backed `cargo-udeps`. |

* **Strategic takeaway:** Keep **`MIT`** `cargo-machete` strictly as a fast external CI hygiene **`Interop`** tool (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | cargo-machete (`v0.10.1`) | cargo-deny (`0.22.3`) | cargo-llvm-cov (`v0.9.4`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Pure Rust |
| Primary role | Unused dep scanner | License/advisory/ban gate | LLVM test coverage | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** license; cuts transitive bloat and incremental build time at near-zero CI cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Keeps monorepo `Cargo.toml` dependency graphs lean by flagging dead crates rapidly on every PR.
* **SRE / operator:** Reduces third-party attack surface and CI build minutes by trimming unused dependencies.
* **Developer:** Spots leftover crates immediately after refactors without waiting for nightly `cargo-udeps` runs.
* **Switching costs and lock-in:** Low — metadata lives in standard `Cargo.toml`; migration friction is limited to removing `ignored` lists, and churn triggers include persistent false positives on macro-heavy crates.

---

## STRIDE Threat Model

| Category | Risk in cargo-machete (`v0.10.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered external GitHub Action tag | Pin action commit SHA in CI |
| **Tampering** | Untrusted PR ignores all crates | Review `metadata.cargo-machete` diffs |
| **Repudiation** | Unrecorded dependency pruning | Archive check output inside `srx-verify` |
| **Information Disclosure** | Ambient files scanned in repo | Scope scan strictly to workspace root |
| **Denial of Service** | Slow musl threading on large repos | Pin **`>= v0.10.1`** (`tikv-jemallocator`) |
| **Elevation of Privilege** | `--fix` removes security-critical crate | Never run `--fix` automatically in CI |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| False positive removes needed crate | Medium | Medium | Broken feature/platform build | `cargo check` CI gate | Revert & add to `ignored` metadata |
| Missed unused macro crate | Low | Medium | Extra compile/audit surface | Periodic `cargo-udeps` audit | Prune manually & re-test |
| Missing macOS release (`v0.10.0`) | Low | Low | Broken dev install on macOS | Download check | Upgrade **`>= v0.10.1`** (`#293`) |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vuln triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust workspace maintainers reducing compile times and dependency sprawl. |
| **Positioning & Messaging** | Blazing-fast unused Rust dependency finder that works without compiling your project. |
| **Distribution & Acquisition Channels** | Distributed via `bnjbvr/cargo-machete` (`1,434` stars), crates.io, Docker, and Actions. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); lightweight community tool. |
| **Sales Motion & Adoption Loop** | Immediate win over slow nightly `cargo-udeps` in developer pre-commit hooks. |
| **Ecosystem, Partnerships & Moats** | Simple ripgrep heuristic, `tikv-jemallocator` musl speed, and minimal dep tree. |
| **Retention, Expansion & Risks** | Heuristic trade-off encourages pairing with full compiler checks on macro-heavy repos. |

### Sharbh Counter-GTM Playbook

* **Fast external CI check:** Run `cargo-machete` **`v0.10.1+`** in hygiene lanes without `--fix` (`ADR-0008`).
* **Verify with compiler & `cargo-deny`:** Pair heuristic pruning with full builds and license checks.
* **Peer alignment:** Sits beside `cargo-deny`, `cargo-llvm-cov`, and `dprint`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cargo-machete Effective Today

* Lean **`MIT`** pure-Rust unused-dependency scanner (`1,434` stars, `61` forks, `31` open issues, `v0.10.1`) on Edition 2024 using `grep`/`ignore`/`rayon` plus `tikv-jemallocator` on musl, `.pre-commit-hooks.yaml`, `#291`/`#293` release fixes, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External hygiene `Interop`:** Executes `cargo machete` out-of-process in CI lanes (`ADR-0008`) to keep workspace graphs lean.
* **Safe verification:** Pairs candidate findings with compiler checks instead of blind `--fix` edits.
* **Peer alignment:** Sits beside `cargo-deny`, `cargo-llvm-cov`, and `cargo-semver-checks`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on text heuristics alone to mutate dependency manifests automatically.
* Missing root `SECURITY.md` disclosure policy in developer-facing CI tooling.
* Ignoring platform-specific musl allocator bottlenecks in parallel scans.

---

## Primary Sources

* [bnjbvr/cargo-machete Repository (MIT)](https://github.com/bnjbvr/cargo-machete)
* [cargo-machete `v0.10.1` Release Notes](https://github.com/bnjbvr/cargo-machete/releases/tag/v0.10.1)

---

## Cross-References

* [cargo-deny Dossier](../cargo-deny/README.md)
* [cargo-llvm-cov Dossier](../cargo-llvm-cov/README.md)
* [cargo-semver-checks Dossier](../cargo-semver-checks/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
