# cargo-mutants

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [sourcefrog/cargo-mutants](https://github.com/sourcefrog/cargo-mutants) | [mutants.rs](https://mutants.rs/)
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Rust** (`edition = "2024"`, `rust-version = "1.88"`) mutation-testing tool injecting targeted AST faults across parallel reflink build trees (`mutants_attrs/`, `DESIGN.md`, `SECURITY.md`, `book/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cargo-mutants** (`sourcefrog/cargo-mutants`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sourcefrog/cargo-mutants` | SPDX `MIT` | release `v27.1.0` | stars `1,455` | pushed `2026-12-22` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `cargo mutants` subcommand discovering mutants, running test suites, and writing `mutants.out/`. |
| **TUI** | None | Non-interactive CLI output with console progress indicators only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Static book docs at `mutants.rs` (`book/`) only. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,455` stars, `80` forks, `121` open issues, and `15` open PRs on `sourcefrog/cargo-mutants` (`main` branch, HEAD `a7a932249b` committed and pushed `2026-12-22`).
* **Verified releases:** Latest **`v27.1.0`** (`2026-06-02`), after `v27.0.0` (`2026-03-07`), `v26.2.0` (`2026-02-01`), and `cargo-mutants-v26.1.2` (`2026-01-19`).
* **Live Security Advisories (`0`, verified `2026-12-30`):** Zero active GitHub Security Advisories; ships root `SECURITY.md`, `DESIGN.md`, `AGENTS.md`, and `CITATION.cff`.

---

## Core Concepts and Technical Mechanisms

* **Targeted AST mutation testing:** Generates semantically plausible bugs (return swaps, operator flips, `NonZero<T>` mutations) and verifies whether tests fail on each mutant.
* **Reflink copy isolation (`filetime 0.2.27`, `fs4 0.13`):** Clones source trees using CoW reflinks where supported and fixed reflink mtimes in `v27.1.0` to prevent spurious rebuilds.
* **TOML 1.1 compatibility (`v27.1.0`):** Supports TOML 1.1 manifest syntax introduced with Cargo/Rust `1.94`.
* **`NonZero<T>` mutant support (`v27.1.0`):** Mutates `NonZero<T>` return values to `1` and `-1` (when signed) rather than only `NonZeroUsize`.
* **Scoped skip attributes (`mutants_attrs/`, `#[mutants::skip]` / `#![mutants::skip]`):** Marks functions, `impl` blocks, traits, modules, files, and expressions explicitly excluded from mutation.
* **Parallel jobserver scheduling (`jobserver 0.1`, `ctrlc 3.4`):** Coordinates concurrent test runners cleanly across CPU cores with graceful cancellation.
* **Rust 2024 baseline (`edition = "2024"`, `rust-version = "1.88"`):** Pairs modest MSRV with clean modern crates (`jiff 0.1`, `fastrand 2`, `globset 0.4.16`, `ignore 0.4.23`).
* **Cargo & CLI integration (`cargo_metadata 0.23`, `clap 4.5`, `clap_complete 4`):** Integrates seamlessly with workspace targeting and `cargo-nextest` test execution.
* **Research-grade documentation (`DESIGN.md`, `CITATION.cff`, `SECURITY.md`, `book/`):** Documents internal architecture, academic citation metadata, and root vulnerability disclosure policy.
* **Why Sharbh uses it as Interop:** Sharbh relies on **`MIT`** `cargo-mutants` strictly as an optional external test-quality **`Interop`** verifier (`ADR-0008`), complementing `cargo-llvm-cov` and `cargo-nextest`.

```mermaid
flowchart LR
    Src["Rust Crate Sources"] --> Gen["cargo-mutants AST Mutator (v27.1.0)"]
    Gen --> Copy["Reflink Temp Tree + Test Run"]
    Copy --> Out["mutants.out/ (caught / missed / timeout)"]
    Sharbh["Sharbh / srx-verify (Quality Interop)"] --> Out
```

---

## Release Notes and Feature Evolution

* **`v27.1.0` (`2026-06-02`, `main` `a7a932249b`, `1,455` stars, `MIT`):** Added TOML 1.1 support (Cargo/Rust `1.94`), added `NonZero<T>` mutations (`1` and `-1`), clarified `#[mutants::skip]` / `#![mutants::skip]` scopes, and fixed mtimes on reflink-copied files.
* **Steady 2026 cadence:** Followed `v27.0.0` (`2026-03-07`), `v26.2.0` (`2026-02-01`), and `cargo-mutants-v26.1.2` (`2026-01-19`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `.cargo/mutants.toml` config, `#[mutants::skip]` attributes (`mutants_attrs`), and CLI flags (`--jobs`, `--shard`, `--test-tool nextest`, `--in-diff`).
* **Trust scope:** Clones and executes arbitrary mutated tests/build scripts; run inside secret-free `srx-sandbox` environments with bounded timeouts and CPU/disk limits.
* **Keybindings:** None; non-interactive Cargo subcommand.

---

## Developer Workflow Analysis

1. **Scope to PR diff:** Run `cargo mutants --in-diff` (`v27.1.0+`) against modified lines so runs stay fast.
2. **Use `nextest` runner:** Pass `--test-tool nextest` for process-isolated execution and faster timeouts.
3. **Inspect missed mutants:** Read `mutants.out/` reports to add missing assertions where tests pass despite injected bugs.
4. **Archive verification:** Record surviving-mutant counts inside `srx-verify` on critical security crates.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,455` stars, `80` forks, `121` open issues, and `15` open PRs on `sourcefrog/cargo-mutants` (`MIT`).
* **Mutation run wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI spawning test builds).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-30`):** Zero active advisories reported on `sourcefrog/cargo-mutants`; ships root `SECURITY.md`.
* **Compute and disk intensity:** Full-workspace mutation sweeps compile and execute tests hundreds of times unless scoped with `--in-diff` or `--shard`.
* **Infinite-loop mutants:** Mutated loops can hang until per-mutant timeouts fire, making strict process-group killing vital.
* **Six-month release gap:** Latest tag `v27.1.0` shipped `2026-06-02` though `main` stays actively updated (`2026-12-22`).

---

## Architectural Trade-offs and Limitations

* **Fault-detection rigor vs. CI cost:** Proves tests catch real bugs far better than line coverage (`cargo-llvm-cov`), while costing substantially more CPU time.
* **Reflink speedup vs. filesystem support:** Best performance on APFS/Btrfs/XFS reflink filesystems; ext4 falls back to heavier copies.
* **External `Interop` vs. embedded crate:** Kept strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, `1,455` stars, `0` GHSAs, `SECURITY.md`. | High CPU/disk cost without `--in-diff`. |
| Reflink CoW trees + `nextest` + TOML 1.1. | Longer tag gap (`Jun`->`Dec` `main` commits). |

| Opportunities | Threats |
| :--- | :--- |
| High-signal gate for security/parser crates. | Mutants introducing hangs/infinite loops. |
| `--shard` scales easily across CI workers. | Developer fatigue on noisy missed mutants. |

* **Strategic takeaway:** Keep **`cargo-mutants`** strictly as an optional external test-assurance **`Interop`** tool (`ADR-0008`), run selectively on security-critical crates and PR diffs.

---

## Competitive Positioning and TCO

| Dimension | cargo-mutants (`v27.1.0`) | cargo-llvm-cov (`v0.9.4`) | cargo-hack (`v0.6.48`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Pure Rust |
| Primary role | AST mutation testing | LLVM line/branch coverage | Feature/MSRV matrix tool | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** license; compute cost is controlled via `--in-diff`, `--shard`, and reflink temp trees.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Runs sharded mutation sweeps across security-critical crates to uncover blind spots missed by line coverage.
* **SRE / operator:** Caps mutant runtime timeouts and temp-tree disk usage inside isolated CI workers.
* **Developer:** Checks newly changed functions via `cargo mutants --in-diff` to verify assertions catch real faults.
* **Switching costs and lock-in:** Low — uses standard Cargo tests and optional `#[mutants::skip]` attributes; migration friction is trivial, and churn triggers include long CI runtime on non-reflink filesystems.

---

## STRIDE Threat Model

| Category | Risk in cargo-mutants (`v27.1.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered external CLI binary | Verify release checksums in CI |
| **Tampering** | Mutated code writes outside temp dir | Isolate temp trees inside `srx-sandbox` |
| **Repudiation** | Hidden skipped functions | Audit `#[mutants::skip]` diffs in PR review |
| **Information Disclosure** | Ambient tokens read by mutated tests | Run tests without secrets |
| **Denial of Service** | Infinite-loop or disk-filling mutant | Enforce timeouts, `--jobs` caps & cleanup |
| **Elevation of Privilege** | Malicious test/build script in PR | Sandbox runner with minimal rights |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Runaway infinite-loop mutant | Medium | High | Stalled CI worker | Per-mutant timeout | Kill process group & inspect mutant |
| Non-reflink disk exhaustion | Medium | Medium | Runner out-of-space | Disk usage alert | Scope with `--in-diff` / `--jobs` |
| Overuse of `#[mutants::skip]` | Low | Medium | Blind spots in core logic | PR diff review | Require justification comment |
| Stale mtime rebuild storm | Low | Low | Slow mutant iteration | Run duration metric | Upgrade **`>= v27.1.0`** |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | High-assurance Rust engineering teams verifying test suites on parsers, crypto, and runtimes. |
| **Positioning & Messaging** | Easy-to-run mutation testing that injects bugs into Rust code to measure real test effectiveness. |
| **Distribution & Acquisition Channels** | Distributed via `sourcefrog/cargo-mutants` (`1,455` stars), `mutants.rs`, crates.io, and Releases. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); community-maintained project with `CITATION.cff`. |
| **Sales Motion & Adoption Loop** | Diff-scoped `--in-diff` adoption surfaces glaring missing assertions on the first run. |
| **Ecosystem, Partnerships & Moats** | Clean reflink isolation, `nextest` integration, `DESIGN.md`, and zero-config ergonomics. |
| **Retention, Expansion & Risks** | Inherent compute cost keeps full sweeps scheduled or restricted to critical crates. |

### Sharbh Counter-GTM Playbook

* **Use CoW reflink lessons:** Sharbh's own agent worktree isolation aligns with `cargo-mutants`' reflink temp-tree design.
* **Selective assurance `Interop`:** Invoke `cargo-mutants` **`v27.1.0+`** on high-risk crates inside `srx-verify` (`ADR-0008`).
* **Peer alignment:** Sits beside `cargo-llvm-cov`, `cargo-nextest`, and `cargo-hack`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cargo-mutants Effective Today

* Leading **`MIT`** Rust mutation tester (`1,455` stars, `80` forks, `v27.1.0`) on Edition 2024 (`rust-version = "1.88"`), with CoW reflink isolation (mtime fix), TOML 1.1 support, `NonZero<T>` mutants, `#[mutants::skip]` scopes, `DESIGN.md`, `SECURITY.md`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External assurance `Interop`:** Executes `cargo mutants --in-diff` out-of-process on critical crates alongside `cargo-llvm-cov` (`ADR-0008`).
* **Sandboxed execution:** Prevents mutated code with side effects from escaping temp directories or accessing secrets.
* **Peer alignment:** Sits beside `cargo-llvm-cov`, `cargo-nextest`, and `cargo-hack`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Running fault-injected tests without strict timeouts and process-group teardown.
* Leaving unexamined `#[mutants::skip]` exemptions on security-critical paths.
* Copying full build trees blindly when reflink/CoW isolation is available.

---

## Primary Sources

* [sourcefrog/cargo-mutants Repository (MIT)](https://github.com/sourcefrog/cargo-mutants)
* [cargo-mutants Documentation](https://mutants.rs/)
* [cargo-mutants `v27.1.0` Release Notes](https://github.com/sourcefrog/cargo-mutants/releases/tag/v27.1.0)

---

## Cross-References

* [cargo-llvm-cov Dossier](../cargo-llvm-cov/README.md)
* [cargo-hack Dossier](../cargo-hack/README.md)
* [cargo-nextest Dossier](../cargo-nextest/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
