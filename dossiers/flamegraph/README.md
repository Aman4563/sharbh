# flamegraph

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [flamegraph-rs/flamegraph](https://github.com/flamegraph-rs/flamegraph)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`edition = "2021"`, `rust-version = "1.88"`) profiling wrapper shipping `cargo-flamegraph` and `flamegraph` (`inferno 0.12.2`, `rustc-demangle`, `cargo_metadata 0.23`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **flamegraph** (`flamegraph-rs/flamegraph`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `flamegraph-rs/flamegraph` | SPDX `Apache-2.0` | release `v0.6.15` | stars `6096` | pushed `2026-12-29` | verified `2026-12-31` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships both `cargo-flamegraph` and standalone `flamegraph` binaries. |
| **TUI** | None | Non-interactive profiling wrapper only. |
| **Desktop GUI** | None | Emits SVG output for browser inspection; no desktop shell. |
| **IDE** | None | No bundled IDE plugin. |
| **Web** | Partial | Generated SVG flamegraphs support interactive browser zoom and search via `inferno`. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `6,096` stars, `199` forks, `78` open issues, and `8` open PRs on `flamegraph-rs/flamegraph` (`main` branch, HEAD `da9049c9a2` committed `2026-12-29`).
* **Verified releases:** Latest **`v0.6.15`** (`2026-11-02`), after `v0.6.14` (`2026-08-12`), `v0.6.13` (`2026-06-03`), and `v0.6.12` (`2026-04-08`).
* **Live Security Advisories (`0`, verified `2026-12-31`):** Zero active GitHub Security Advisories; ships `deny.toml`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Dual binary entrypoints (`cargo-flamegraph`, `flamegraph`):** Profiles Cargo targets directly or wraps arbitrary native executables on Linux, macOS, and Windows.
* **Pure-Rust SVG rendering (`inferno 0.12.2`, `multithreaded`, `nameattr`):** Replaces legacy Perl scripts with parallel Rust stack collapse and interactive SVG generation.
* **Symbol demangling (`rustc-demangle`):** Converts mangled Rust symbol names into readable crate and function paths inside flamegraph frames.
* **Platform profiler backends (`blondie 0.7`, `quick-xml 0.43`, `indicatif 0.18`):** Integrates `perf` on Linux, `xctrace`/`dtrace` XML parsing (`quick-xml 0.43`) on macOS, and ETW via `blondie 0.7` on Windows.
* **Workspace metadata resolution (`cargo_metadata 0.23`):** Discovers binary, test, bench, and example targets cleanly across multi-crate workspaces.
* **CLI and shell generation (`clap 4.0.11`, `clap_complete 4.0.2`):** Parses profiler flags and emits shell completions.
* **Safe argument and signal handling (`shlex 2.0.1`, `signal-hook 0.4.1`, `opener 0.9`):** Splits custom profiler flags safely, handles interrupt signals cleanly, and optionally opens rendered SVGs.
* **Recent `v0.6.15` maintenance (`#469`, `#471`, `#474`):** Updates `quick-xml` handling (`#469`), refreshes dependencies (`#471`), and bumps release version (`#474`).
* **Edition and MSRV (`edition = "2021"`, `rust-version = "1.88"`):** Keeps compatibility well below Sharbh's rolling MSRV `1.92.0+`.
* **License hygiene (`deny.toml`):** Enforces automated dependency checks across permissive **`Apache-2.0`** and **`MIT`** crates.
* **Why Sharbh uses it as Interop:** Sharbh invokes **`flamegraph`** strictly as an optional external developer-profiling **`Interop`** tool for hot-path audits, never as a runtime dependency.

```mermaid
flowchart LR
    Target["Rust Binary / Bench / Test"] --> CLI["cargo-flamegraph (v0.6.15)"]
    CLI --> OS["perf / dtrace+xctrace / blondie ETW"]
    OS --> Collapse["inferno 0.12.2 + rustc-demangle"]
    Collapse --> SVG["Interactive flamegraph.svg"]
    Sharbh["Sharbh / srx-bench (Profiling Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v0.6.15` (`2026-11-02`, `main` `da9049c9a2`, `6,096` stars, `Apache-2.0` / `MIT`):** Updated `quick-xml` integration (`#469`), refreshed crate dependencies (`#471`), and bumped version (`#474`).
* **Steady 2026 cadence:** Followed `v0.6.14` (`2026-08-12`), `v0.6.13` (`2026-06-03`), and `v0.6.12` (`2026-04-08`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags (`--bin`, `--bench`, `--test`, `--profile`, `--freq`, `--output`, `--open`, `--root`, `--deterministic`) and `CARGO_PROFILE_RELEASE_DEBUG=true`.
* **Trust scope:** Invokes privileged OS profilers (`perf`, `dtrace`, `xctrace`) that may require elevated rights (`sudo` or relaxed `perf_event_paranoid`).
* **Keybindings:** Rendered SVGs support click-to-zoom, right-click reset, and `Ctrl+F` frame search inside browsers.

---

## Developer Workflow Analysis

1. **Enable debug symbols:** Build profiling targets with line tables (`debug = "line-tables-only"`) for accurate stack resolution.
2. **Capture CPU profile:** Run `cargo flamegraph --bench <name>` on dedicated local or CI profiling hosts.
3. **Inspect hot frames:** Open `flamegraph.svg` to locate allocator spikes, lock contention, or parser stalls.
4. **Archive artifact:** Store baseline SVG artifacts outside Git or inside release benchmark reports.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,096` stars, `199` forks, `78` open issues, and `8` open PRs on `flamegraph-rs/flamegraph` (`Apache-2.0` and `MIT`).
* **Sampling overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived CLI wrapper).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-31`):** Zero active advisories reported on `flamegraph-rs/flamegraph`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Elevated OS profiler privileges:** Linux `perf` and macOS `dtrace` often push developers toward `--root`, expanding local attack surface if profiling untrusted binaries.
* **Host-dependent sampling gaps:** Stripped system frames or missing frame pointers produce broken call stacks in release builds.

---

## Architectural Trade-offs and Limitations

* **OS profiler wrapper vs. embedded agent:** Zero runtime footprint inside production binaries, yet requires host-specific tools (`perf`, `xctrace`, `dtrace`).
* **Static SVG snapshot vs. continuous telemetry:** Ideal for one-shot hot-path debugging, not continuous production flamegraph aggregation.
* **Privileged sampling vs. sandbox isolation:** Cannot capture kernel stacks inside locked-down unprivileged containers.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `6,096` stars, `0` GHSAs. | Often needs elevated OS profiler rights. |
| Pure-Rust `inferno 0.12.2`, macOS/Linux/Windows. | Missing root `SECURITY.md` file. |

| Opportunities | Threats |
| :--- | :--- |
| Replaces legacy Perl flamegraph scripts cleanly. | Frame-pointer omissions degrade stack quality. |
| Pairs well with `cargo-bench` regression checks. | Untrusted targets profiled under `--root`. |

* **Strategic takeaway:** Keep **`flamegraph`** strictly as an external local/CI profiling **`Interop`** tool for hot-path verification against trusted Sharbh binaries.

---

## Competitive Positioning and TCO

| Dimension | flamegraph (`v0.6.15`) | pyroscope (`v2.5.1`) | cargo-mutants (`v27.1.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`AGPL-3.0`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Disqualified`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2021"`) | Go + TS `ui/` | Rust (`edition = "2024"`) | Pure Rust |
| Primary role | On-demand CPU flamegraph | Continuous profiling server | AST mutation tester | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; runs on developer hosts with zero persistent daemon cost.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Diagnoses CPU regressions in `srxd` daemons and Cargo build pipelines before cutting releases.
* **SRE / operator:** Profiles reproducible microbenchmarks locally without deploying copyleft continuous-profiling backends.
* **Developer:** Generates readable SVG call graphs from one `cargo flamegraph` command during optimization sprints.
* **Switching costs and lock-in:** Low — emits standard SVG and folded stack outputs; migration friction is minimal, and churn triggers include restricted container `perf` permissions or need for continuous `pprof`/`OTLP` ingestion.

---

## STRIDE Threat Model

| Category | Risk in flamegraph (`v0.6.15`) | Mitigation in Sharbh (`srx` / Profiling Lane) |
| :--- | :--- | :--- |
| **Spoofing** | Altered profiler wrapper on `PATH` | Resolve pinned binaries via verified toolchains |
| **Tampering** | Malicious XML fed to `quick-xml 0.43` parser | Parse only locally generated `xctrace` traces |
| **Repudiation** | Unrecorded performance regression baseline | Attach commit SHA and build profile to SVG reports |
| **Information Disclosure** | Symbol names or paths leaked in shared SVGs | Scrub host-specific paths before publishing SVGs |
| **Denial of Service** | Huge trace buffers exhaust tmp disk | Cap sampling duration and frequency flags |
| **Elevation of Privilege** | `--root` executes untrusted PR binaries | Never profile untrusted code with `--root` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `--root` runs untrusted binary | High | Low | Host compromise | Policy gate review | Ban `--root` on PR branches |
| `perf_event_paranoid` blocks run | Low | High | Failed profile capture | Non-zero exit code | Use macOS `xctrace` or sysctl host |
| Missing frame pointers / debug info | Low | Medium | Hex-only unreadable frames | Visual SVG check | Enable `debug = "line-tables-only"` |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vulnerability triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust systems engineers, runtime maintainers, and performance-focused CLI teams. |
| **Positioning & Messaging** | One-command Rust flamegraphs with zero Perl dependency across major OS targets. |
| **Distribution & Acquisition Channels** | Distributed via `flamegraph-rs/flamegraph` (`6,096` stars), crates.io, and GitHub Releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); community-maintained under `flamegraph-rs`. |
| **Sales Motion & Adoption Loop** | Drop-in `cargo flamegraph` ergonomics turn one profiling session into habitual use. |
| **Ecosystem, Partnerships & Moats** | Powered by `inferno 0.12.2` and trusted across Rust performance guides. |
| **Retention, Expansion & Risks** | Durable utility for one-shot profiling; competes only with full continuous `pprof`/`OTLP` platforms. |

### Sharbh Counter-GTM Playbook

* **Zero continuous-agent bloat:** Keep on-demand profiling outside `srxd` steady-state RSS (`<= 180 MiB` PSS).
* **Open trace alignment:** Pair local `flamegraph` SVGs with `pprof`/`OTLP` export rather than `AGPL-3.0` servers.
* **Trusted-binary rule:** Run privileged OS profilers strictly on audited local Sharbh targets.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes flamegraph Effective Today

* Widely adopted **`Apache-2.0`** and **`MIT`** Rust profiling wrapper (`6,096` stars, `199` forks, `v0.6.15`) powered by `inferno 0.12.2`, `rustc-demangle`, `quick-xml 0.43` (`#469`), and `blondie 0.7`, with `deny.toml` and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **Optional profiling `Interop`:** Developers invoke `cargo flamegraph` on demand to verify `srxd` latency and CPU budgets without adding runtime dependencies.
* **Zero-daemon overhead:** Keeps production binaries free of continuous profiling background threads.
* **Cross-platform parity:** Supports Linux `perf`, macOS `xctrace`, and Windows ETW from one CLI contract.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring elevated `--root` privileges inside automated PR verification lanes.
* Running unguarded external OS profilers on untrusted repository binaries.
* Missing root `SECURITY.md` disclosure policy in widely installed developer tooling.

---

## Primary Sources

* [flamegraph-rs/flamegraph Repository (Apache-2.0 / MIT)](https://github.com/flamegraph-rs/flamegraph)
* [flamegraph `v0.6.15` Release Notes](https://github.com/flamegraph-rs/flamegraph/releases/tag/v0.6.15)

---

## Cross-References

* [Grafana Pyroscope Dossier](../pyroscope/README.md)
* [cargo-mutants Dossier](../cargo-mutants/README.md)
* [cargo-hack Dossier](../cargo-hack/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
