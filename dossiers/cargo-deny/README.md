# cargo-deny

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [EmbarkStudios/cargo-deny](https://github.com/EmbarkStudios/cargo-deny) | [embark.rs](http://embark.rs)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`edition = "2024"`, `rust-version = "1.95.0"`, `src/cargo-deny/main.rs`) Cargo plugin auditing dependency graphs (`licenses`, `advisories`, `bans`, `sources`, `deny.toml`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cargo-deny** (`EmbarkStudios/cargo-deny`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `EmbarkStudios/cargo-deny` | SPDX `Apache-2.0` | release `0.22.3` | stars `2,547` | pushed `2026-12-08` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `cargo deny` subcommand (`src/cargo-deny/main.rs`) checking licenses, advisories, bans, and sources. |
| **TUI** | None | Non-interactive diagnostic output via `codespan-reporting` only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Docs in `docs/` only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,547` stars, `156` forks, `108` open issues, and `18` open PRs on `EmbarkStudios/cargo-deny` (`main` branch, HEAD `20320c6fdf` committed and pushed `2026-12-08`).
* **Verified releases:** Latest **`0.22.3`** (`2026-12-03`), after `0.22.2` (`2026-11-27`), `0.22.1` (`2026-11-24`), `0.22.0` (`2026-11-19`), and `0.21.0` (`2026-11-16`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; ships root `SECURITY.md`, `deny.toml`, `deny.template.toml`, and `supply-chain/`.

---

## Core Concepts and Technical Mechanisms

* **Four-pillar graph checks (`licenses`, `advisories`, `bans`, `sources`):** Evaluates SPDX license allowlists, RustSec advisories, banned/duplicate crate versions, and allowed registry/git sources in one pass.
* **Rust 2024 baseline (`edition = "2024"`, `rust-version = "1.95.0"`):** Tracks modern stable Rust toolchains and matches Sharbh's own Edition 2024 posture.
* **Structured diagnostics (`codespan 0.13`, `codespan-reporting 0.13`):** Renders precise TOML line/column spans and dependency-path traces when policies reject a crate.
* **Target-aware evaluation (`cfg-expr 0.20`):** Filters conditional dependencies using real target cfg expressions to cut false-positive license or advisory failures.
* **Parallel analysis (`crossbeam 0.8`):** Checks large Cargo workspaces concurrently without spawning external interpreters.
* **UTF-8 path safety (`camino 1.1`):** Normalizes workspace and cache paths predictably across Linux, macOS, and Windows.
* **Index cache client (`tame-index`):** Reads sparse crates.io index entries directly; `0.22.3` (`PR#942`) updates `tame-index` and removes an intentional panic on yank-status parse errors.
* **Declarative policy templates (`deny.toml`, `deny.template.toml`):** Supports workspace-checked allowlists, exceptions, and clarify blocks for non-standard SPDX metadata.
* **CLI interface (`clap 4.5` with `env`, `nu-ansi-term 0.50`):** Supports environment-variable overrides, machine-readable JSON output, and pre-commit integration (`.pre-commit-hooks.yaml`).
* **Self-audited supply chain (`supply-chain/`, `SECURITY.md`):** Ships `cargo-vet` metadata and root disclosure policy alongside `benchmarks` (`benches/`).
* **Why Sharbh uses it as Interop:** Sharbh relies on **`cargo-deny`** as its external CI supply-chain gate **`Interop`** (`ADR-0008`) enforcing the Section 17 license allowlist without linking `cargo-deny` as a runtime crate inside `srxd`.

```mermaid
flowchart LR
    Graph["Cargo.lock + deny.toml"] --> Deny["cargo-deny CLI (0.22.3)"]
    Deny --> Checks["licenses / advisories / bans / sources"]
    Checks --> Diag["codespan-reporting / CI Gate"]
    Sharbh["Sharbh / srx-verify (Cargo Policy Interop)"] --> Diag
```

---

## Release Notes and Feature Evolution

* **`0.22.3` (`2026-12-03`, `main` `20320c6fdf`, `2,547` stars, `Apache-2.0` / `MIT`):** Removed an intentional panic when failing to parse the yank status of a cached index entry (`PR#942`), propagated errors cleanly when zero versions deserialize, and updated `tame-index`.
* **Rapid `0.22.x` cadence (`2026-11-19` to `2026-12-03`):** Shipped four consecutive releases after `0.21.0` (`2026-11-16`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deny.toml` (generated from `deny.template.toml`) controlling `[advisories]`, `[licenses]`, `[bans]`, and `[sources]`.
* **Trust scope:** Enforce centrally maintained `deny.toml` files in CI; pin RustSec database sources and run **`0.22.3+`** so malformed index entries fail with diagnostics instead of panicking.
* **Keybindings:** None; non-interactive Cargo subcommand.

---

## Developer Workflow Analysis

1. **Initialize policy:** Copy `deny.template.toml` into `deny.toml` and encode the workspace SPDX allowlist and banned crates.
2. **Run local gate:** Execute `cargo deny check` (`0.22.3+`) before committing dependency changes.
3. **Audit exceptions:** Scope `[[licenses.clarify]]` and `[[licenses.exceptions]]` strictly per crate and version.
4. **Archive CI output:** Store JSON check results and advisory DB snapshots inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,547` stars, `156` forks, `108` open issues, and `18` open PRs on `EmbarkStudios/cargo-deny` (`Apache-2.0` and `MIT`).
* **Check wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `EmbarkStudios/cargo-deny`; ships root `SECURITY.md`.
* **Advisory DB freshness dependency:** Stale local RustSec caches miss newly published CVEs or `RUSTSEC` entries until updated.
* **Duplicate-crate noise:** Large transitive graphs require curated `[bans]` exemptions to avoid blocking unrelated upgrades.
* **Cached index parse panic (fixed `0.22.3`):** Earlier versions panicked on unexpected yank-status entries inside cached crates.io metadata (`PR#942`).

---

## Architectural Trade-offs and Limitations

* **Automated policy checks vs. human code review:** Blocks license drift and known CVEs rapidly, while manual crate audits belong to `cargo-vet`.
* **Cargo-only scope vs. polyglot SBOM:** Excels on Rust graphs, yet non-Cargo C/C++/Zig dependencies still need `cargo-about` or external SBOM tools.
* **External `Interop` vs. embedded runtime:** Invoked strictly from CI/developer tooling (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `2,547` stars, `0` GHSAs. | Cargo-only; misses non-Rust C/Zig sources. |
| Fast Edition 2024 CLI with `codespan` output. | Depends on fresh RustSec advisory DB pulls. |

| Opportunities | Threats |
| :--- | :--- |
| Direct enforcement of Sharbh license rules. | Frequent RustSec / crates.io format churn. |
| Pairs seamlessly with `cargo-vet` & `cargo-about`. | Over-broad `exceptions` erode policy rigor. |

* **Strategic takeaway:** Keep **`cargo-deny`** as a core CI supply-chain **`Interop`** gate (`ADR-0008`), paired with `cargo-vet` and `cargo-about`.

---

## Competitive Positioning and TCO

| Dimension | cargo-deny (`0.22.3`) | cargo-vet (`v0.10.5`) | cargo-about (`0.9.3`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Rust (`edition = "2021"`) | Rust (`edition = "2024"`) | Pure Rust |
| Primary role | License/advisory/ban gate | Human audit ledger | `NOTICE`/license generator | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; prevents expensive GPL/copyleft contamination and unpatched CVE regressions before merge.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Enforces consistent SPDX license allowlists, registry sources, and RustSec gates across every repository in CI.
* **SRE / operator:** Catches yanked crates, duplicate crypto stacks, and vulnerable dependencies before release artifacts ship.
* **Developer:** Diagnoses exact failing dependency chains locally using `codespan-reporting` output before pushing commits.
* **Switching costs and lock-in:** Low — standard `Cargo.lock` and SPDX expressions stay portable; migration friction involves porting `deny.toml` exceptions, and churn triggers include MSRV jumps (`1.95.0`) or RustSec cache hiccups.

---

## STRIDE Threat Model

| Category | Risk in cargo-deny (`0.22.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Spoofed registry or git crate source | Enforce `[sources]` allowlist in `deny.toml` |
| **Tampering** | Untrusted PR relaxes `deny.toml` rules | Protect `deny.toml` via CODEOWNERS review |
| **Repudiation** | Ignored advisory without justification | Require pinned expiry and `srx-verify` logs |
| **Information Disclosure** | Private git creds during source checks | Scope minimal tokens in CI environments |
| **Denial of Service** | Yank-status parse panic (`< 0.22.3`) | Pin **`0.22.3+`** (`PR#942` fix) |
| **Elevation of Privilege** | Vulnerable crate slips via stale DB | Refresh RustSec DB before release gates |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stale advisory DB skips new CVE | High | Medium | Vulnerable binary ships | DB timestamp check | Fetch fresh RustSec DB and re-run |
| Broad license exception bypass | High | Low | Copyleft leak into archive | PR diff on `deny.toml` | Scope exception to exact crate/version |
| Cached index panic (`< 0.22.3`) | Medium | Low | Blocked CI merge pipeline | Cargo exit status | Upgrade to **`0.22.3+`** (`PR#942`) |
| MSRV mismatch (`1.95.0`) | Low | Medium | Failed local dev build | `srx doctor` check | Install pinned `cargo-deny` binary |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust engineering, security, and legal-compliance teams shipping commercial or OSS workspaces. |
| **Positioning & Messaging** | De facto single-binary Cargo plugin enforcing dependency licenses, advisories, bans, and sources. |
| **Distribution & Acquisition Channels** | Distributed via `EmbarkStudios/cargo-deny` (`2,547` stars), crates.io, GitHub Releases, and Actions. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); community-maintained Embark Studios project. |
| **Sales Motion & Adoption Loop** | Zero-cost CI drop-in (`cargo deny check`) catching GPL leaks and RustSec CVEs immediately. |
| **Ecosystem, Partnerships & Moats** | Edition 2024 velocity, `tame-index` speed, and deep RustSec ecosystem integration. |
| **Retention, Expansion & Risks** | High MSRV (`1.95.0`) and Cargo-only boundary create room for complementary SBOM tools. |

### Sharbh Counter-GTM Playbook

* **Use as external CI gate:** Invoke `cargo-deny` **`0.22.3+`** strictly in CI/verify lanes (`ADR-0008`).
* **Pair with `cargo-about` and `cargo-vet`:** Close both `NOTICE` generation and human code-audit gaps.
* **Zero runtime embedding:** Keep `srxd` free of Cargo index parsing dependencies.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cargo-deny Effective Today

* Best-in-class **`Apache-2.0`** and **`MIT`** Rust dependency policy checker (`2,547` stars, `156` forks, `0.22.3`) on Edition 2024 (`rust-version = "1.95.0"`), combining `licenses`, `advisories`, `bans`, and `sources` checks with `codespan-reporting`, `tame-index`, `PR#942` stability fixes, `SECURITY.md`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External CI policy `Interop`:** Executes `cargo deny check` inside `srx-verify` and release gates (`ADR-0008`) to protect Sharbh's `Apache-2.0` boundary.
* **Multi-tool chain:** Complements `cargo-deny` with `cargo-vet` (human audits) and `cargo-about` (`NOTICE` bundles).
* **Peer alignment:** Sits beside `cargo-vet`, `cargo-about`, and `cargo-nextest`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Intentional panics (`< 0.22.3`) when deserializing unexpected external registry cache records.
* Relying exclusively on automated SPDX tags without verifying non-Cargo C/C++/Zig dependencies.
* Running unreviewed PR updates against `deny.toml` policy exceptions without owner approval.

---

## Primary Sources

* [EmbarkStudios/cargo-deny Repository (Apache-2.0 / MIT)](https://github.com/EmbarkStudios/cargo-deny)
* [Embark Studios](http://embark.rs)
* [cargo-deny `0.22.3` Release Notes](https://github.com/EmbarkStudios/cargo-deny/releases/tag/0.22.3)

---

## Cross-References

* [cargo-vet Dossier](../cargo-vet/README.md)
* [cargo-about Dossier](../cargo-about/README.md)
* [cargo-nextest Dossier](../cargo-nextest/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
