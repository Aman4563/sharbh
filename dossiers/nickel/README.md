# Nickel

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [nickel-lang/nickel](https://github.com/nickel-lang/nickel) ([Nickel Docs](https://nickel-lang.org/))
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE`)
* **Language / Stack:** **Rust** (`edition = "2024"`, `rust-version = "1.89"`) 14-crate workspace for programmable configuration (`cli`, `core`, `flock`, `fmt`, `git`, `lsp/nls`, `package`, `parser`, `vector`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Nickel** (`nickel-lang/nickel`, alias `tweag/nickel`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nickel-lang/nickel` | SPDX `MIT` | release `1.19.0` | stars `3069` | pushed `2026-12-30` | verified `2026-12-31` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `nickel` CLI exports JSON, YAML, and TOML, formats files, and manages packages. |
| **TUI** | Partial | Interactive `nickel repl` evaluates expressions in terminal sessions. |
| **Desktop GUI** | None | No bundled desktop shell. |
| **IDE** | Full | Ships `lsp/nls` language server, `lsp/lsp-harness`, and `.vscode/` editor support. |
| **Web** | Partial | Opt-in `wasm-repl` crate enables browser-based playground evaluation. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,069` stars, `139` forks, `189` open issues, and `39` open PRs on `nickel-lang/nickel` (`master` branch, HEAD `97c983a128` committed `2026-12-28`, pushed `2026-12-30`; alias `tweag/nickel`).
* **Verified releases:** Latest **`1.19.0`** (`2026-12-24`), after `1.18.0` (`2026-09-19`), `1.17.0` (`2026-06-09`), and `1.16.0` (`2026-02-27`).
* **Live Security Advisories (`0`, verified `2026-12-31`):** Zero active GitHub Security Advisories; ships `RATIONALE.md`, `rfcs/`, `flake.nix`, and `Dockerfile`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **14-crate Rust workspace:** Splits `cli`, `core`, `flock`, `fmt`, `git`, `lsp/nls`, `lsp/lsp-harness`, `package`, `parser`, `utils`, and `vector`, plus opt-in `nickel`, `py-nickel`, and `wasm-repl`.
* **Pointwise function merging (`f & g`, `1.19.0`):** Extends record merge semantics directly to functions inside release `1.19.0`.
* **YAML 1.2 core schema (`saphyr`, `--yaml-version`):** Replaces legacy YAML parsing with `saphyr` and exposes `nickel export --yaml-version`.
* **Gradual typing and runtime contracts:** Combines optional static types with runtime validation contracts that catch malformed configs before export.
* **Built-in language server (`lsp/nls`, `lsp/lsp-harness`):** Delivers IDE diagnostics, completion, and hover support directly from the core Rust workspace.
* **Hermetic package management (`package`, `git`, `flock`):** Resolves and locks configuration dependencies with file-locked local caches.
* **Formatter and vector runtime (`fmt`, `vector`):** Provides canonical source formatting and persistent vector primitives inside the evaluator.
* **Multi-target packaging (`flake.nix`, `Dockerfile`, `wasm-repl`, `py-nickel`):** Supports Nix flakes, containers, browser Wasm evaluation, and Python bindings.
* **Design transparency (`RATIONALE.md`, `rfcs/`):** Documents language trade-offs and evolution proposals inside the repository.
* **Edition and MSRV (`edition = "2024"`, `rust-version = "1.89"`):** Aligns cleanly with modern stable Rust toolchains.
* **Why Sharbh uses it as Interop:** Sharbh uses plain YAML manifests internally; **`Nickel`** serves strictly as an optional external configuration-generation **`Interop`** target.

```mermaid
flowchart LR
    Src["Nickel Modules (.ncl) + Contracts"] --> Parse["parser / core Evaluator (1.19.0)"]
    Parse --> Merge["Pointwise Merge (f & g) + Type Check"]
    Merge --> Export["nickel export --yaml-version (saphyr)"]
    Export --> Out["JSON / YAML 1.2 / TOML Artifacts"]
    LSP["lsp/nls Server"] --> Parse
    Sharbh["Sharbh / srx-config (Optional Config Interop)"] --> Export
```

---

## Release Notes and Feature Evolution

* **`1.19.0` (`2026-12-24`, `master` `97c983a128`, `3,069` stars, `MIT`):** Added pointwise function merging (`f & g`), switched YAML handling to `saphyr` with YAML 1.2 core schema, and added `nickel export --yaml-version`.
* **Quarterly 2026 cadence:** Followed `1.18.0` (`2026-09-19`), `1.17.0` (`2026-06-09`), and `1.16.0` (`2026-02-27`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `.ncl` source modules, `Nickel-pkg.ncl` package manifests, `flake.nix`, and CLI flags (`--yaml-version`, `--format`, `--override`).
* **Trust scope:** Evaluating untrusted `.ncl` packages can pull remote `git` dependencies or trigger heavy recursive computation; sandbox untrusted evaluation.
* **Keybindings:** Editor shortcuts come from `.vscode/` and `lsp/nls` client integrations; `nickel repl` uses line-editing controls.

---

## Developer Workflow Analysis

1. **Validate contracts:** Run `nickel typecheck` across external `.ncl` configuration modules.
2. **Export deterministic YAML:** Run `nickel export --format yaml --yaml-version 1.2` (`1.19.0+`) via `saphyr`.
3. **Format source files:** Run `nickel format` using the `fmt` crate before review.
4. **Consume static output:** Feed exported YAML or JSON files directly into Sharbh without adding runtime evaluator linkage.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,069` stars, `139` forks, `189` open issues, and `39` open PRs on `nickel-lang/nickel` (`MIT`).
* **Evaluation latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived CLI; `lsp/nls` not benchmarked).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-31`):** Zero active advisories reported on `nickel-lang/nickel`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Non-termination / resource exhaustion:** Lazy programmable evaluation can consume high memory or CPU on pathological inputs without explicit limits.
* **Package fetch surface:** The `git` and `package` crates widen supply-chain review scope when evaluating unpinned third-party modules.

---

## Architectural Trade-offs and Limitations

* **Programmable contracts vs. plain YAML:** Catches complex schema errors early, yet adds a new language learning curve for simple config ledgers.
* **Lazy evaluation vs. predictable memory:** Enables clean modular overrides, yet complicates CPU and RAM debugging on deep merges.
* **Opt-in multi-target crates (`py-nickel`, `wasm-repl`):** Broadens reach while requiring separate packaging hygiene.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, `3,069` stars, `0` GHSAs, `lsp/nls`. | New language curve over plain YAML. |
| `saphyr` YAML 1.2, `1.19.0` pointwise merge. | Missing root `SECURITY.md`, `189` issues. |

| Opportunities | Threats |
| :--- | :--- |
| Strong typed alternative to Helm/YAML sprawl. | Lazy-eval memory spikes on large configs. |
| `wasm-repl` and `py-nickel` widen adoption. | Competes with Cue, Jsonnet, and Dhall. |

* **Strategic takeaway:** Keep **`Nickel`** strictly as an optional external **`Interop`** config generator; Sharbh stores checked-in ledgers directly in YAML.

---

## Competitive Positioning and TCO

| Dimension | Nickel (`1.19.0`) | Conftest (`v0.69.0`) | Regal (`v0.41.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Go | Go | Pure Rust |
| Primary role | Typed config generator | Policy verification | Rego linter/LSP | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` `MIT` license; zero daemon overhead when exporting static YAML during CI.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Replaces fragile multi-file YAML templates with typed, contract-checked `.ncl` modules and deterministic exports.
* **SRE / operator:** Diffs exported YAML 1.2 outputs (`--yaml-version`) inside GitOps pipelines before applying cluster changes.
* **Developer:** Edits structured configs with live autocomplete and type diagnostics via `lsp/nls`.
* **Switching costs and lock-in:** Medium — exported JSON/YAML/TOML stays portable, yet refactoring `.ncl` contracts back to raw YAML creates migration friction; churn triggers include slow lazy evaluation, team ramp-up cost, or preference for standard JSON Schema/YAML tooling.

---

## STRIDE Threat Model

| Category | Risk in Nickel (`1.19.0`) | Mitigation in Sharbh (`srx` / Config Lane) |
| :--- | :--- | :--- |
| **Spoofing** | Redirected alias (`tweag/nickel`) or forged git pkg | Track `nickel-lang/nickel` and pin lock commits |
| **Tampering** | YAML 1.1/1.2 coercion mismatch in export | Use `--yaml-version 1.2` (`saphyr`) in `1.19.0+` |
| **Repudiation** | Generated config drifts from source `.ncl` | Commit exported checksums or regenerate in CI |
| **Information Disclosure** | Secrets accidentally embedded in `.ncl` exports | Keep secrets out of config source; scan outputs |
| **Denial of Service** | Recursive contract exhausts CPU or RAM | Enforce timeout and memory caps on eval jobs |
| **Elevation of Privilege** | Malicious git package triggers build side effects | Run `nickel export` inside offline sandboxes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| YAML 1.1/1.2 parse divergence | Medium | Medium | Wrong deployed config | Schema validation check | Pass `--yaml-version 1.2` (`1.19.0+`) |
| Recursive eval exhausts memory | Medium | Low | Stalled CI export step | Process memory/time limit | Break cycle; simplify merge |
| Remote package fetch fails offline | Low | Medium | Blocked config build | Exit status / `flock` log | Vendor locked packages locally |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vulnerability triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform teams outgrowing raw YAML, Helm templates, and untyped JSON pipelines. |
| **Positioning & Messaging** | Pure-Rust gradual configuration language with contracts, merging, and built-in LSP. |
| **Distribution & Acquisition Channels** | Distributed via `nickel-lang/nickel` (`3,069` stars), crates.io, Nix (`flake.nix`), and `nickel-lang.org`. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); originated by Tweag and hosted under `nickel-lang`. |
| **Sales Motion & Adoption Loop** | Browser `wasm-repl` playground and `lsp/nls` UX drive developer trials. |
| **Ecosystem, Partnerships & Moats** | Rich `RATIONALE.md`/`rfcs/` governance, Nix community reach, and Rust 2024 codebase. |
| **Retention, Expansion & Risks** | Strong contract ergonomics compete against Cue, Jsonnet, and YAML+Schema tools. |

### Sharbh Counter-GTM Playbook

* **YAML-first repository rule:** Keep Sharbh ledgers (`features/ledger.yaml`, `research/catalog.yaml`) in plain YAML with Rust validation (`cargo xtask`).
* **Export-only boundary:** Accept static YAML/JSON produced by `nickel export` rather than linking `nickel-lang-core` into `srxd`.
* **Alias hygiene:** Record `tweag/nickel` -> `nickel-lang/nickel` inside `dossiers/sources.md`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Nickel Effective Today

* Capable **`MIT`** Rust configuration language (`3,069` stars, `139` forks, `1.19.0`) across a 14-crate Edition 2024 workspace (`rust-version = "1.89"`), with `lsp/nls`, `saphyr` YAML 1.2 (`--yaml-version`), pointwise function merging (`f & g`), `flake.nix`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **Optional external `Interop`:** Teams can author external deployment configs in `.ncl` and feed static YAML/JSON outputs into Sharbh pipelines.
* **Zero language overhead in core:** Sharbh keeps checked-in manifests plain YAML parsed strictly by pure-Rust `cargo xtask` checks.
* **Provenance clarity:** Tracks redirect alias `tweag/nickel` cleanly inside `dossiers/sources.md`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Introducing a custom configuration DSL where simple schema-checked YAML suffices.
* Unbounded lazy evaluation without runtime memory and timeout limits.
* Missing root `SECURITY.md` disclosure policy in core developer tooling.

---

## Primary Sources

* [nickel-lang/nickel Repository (MIT)](https://github.com/nickel-lang/nickel)
* [Nickel `1.19.0` Release Notes](https://github.com/nickel-lang/nickel/releases/tag/1.19.0)
* [Nickel Documentation](https://nickel-lang.org/)

---

## Cross-References

* [Conftest Dossier](../conftest/README.md)
* [Regal Dossier](../regal/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
