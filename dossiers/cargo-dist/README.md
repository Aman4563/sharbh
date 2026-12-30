# cargo-dist

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [axodotdev/cargo-dist](https://github.com/axodotdev/cargo-dist) | [axodotdev.github.io/cargo-dist](https://axodotdev.github.io/cargo-dist/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`edition = "2021"`, `rust-version = "1.80"`, 3-crate workspace: `axoproject`, `cargo-dist`, `cargo-dist-schema`) release packaging and CI generator (`dist-workspace.toml`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cargo-dist** (`axodotdev/cargo-dist`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `axodotdev/cargo-dist` | SPDX `Apache-2.0` | release `v0.34.0` | stars `2,169` | pushed `2026-12-21` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `cargo dist` / `dist` CLI (`cargo-dist`) generating release workflows, archives, and installers. |
| **TUI** | Partial | Interactive setup prompts via `dialoguer 0.12.0` and `console 0.16.3`. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Static mdBook docs (`book/` / `axodotdev.github.io/cargo-dist/`) only. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,169` stars, `169` forks, `356` open issues, and `52` open PRs on `axodotdev/cargo-dist` (`main` branch, HEAD `96b686daf9` committed `2026-12-06`, pushed `2026-12-21`).
* **Verified releases:** Latest **`v0.34.0`** (`2026-11-02`), after `v0.33.1` (`2026-10-21`) and `v0.33.0` (`2026-09-11`).
* **Live Security Advisories (`0`, verified `2026-12-30`):** Zero active GitHub Security Advisories; ships root `SECURITY.md` and `dist-workspace.toml`.

---

## Core Concepts and Technical Mechanisms

* **3-crate workspace (`axoproject`, `cargo-dist`, `cargo-dist-schema`):** Separates project graph discovery, release planning/execution, and typed JSON Schema contracts.
* **Polyglot project discovery (`axoproject`):** Parses Cargo, generic, and npm workspaces behind a single release-manifest abstraction.
* **Self-updater integration (`axoupdater 0.10.0`):** Supports GitHub Releases self-updates directly in distributed Rust CLI binaries.
* **Axo utility stack (`axoasset 2.0.0`, `axocli 0.3.0`, `axoprocess 0.2.1`, `axotag 0.3.0`):** Handles remote/local asset manipulation, structured CLI errors, subprocess orchestration, and tag parsing.
* **Rich diagnostics and tables (`miette 7.6.0`, `thiserror 2.0.18`, `comfy-table 8.0.0`):** Presents release plans and configuration errors clearly in terminal sessions.
* **Metadata and hashing (`cargo_metadata 0.23.1`, `semver 1.0.28`, `sha2 0.11.0`, `camino 1.2.2`):** Resolves workspace targets, validates SemVer tags, and computes archive checksums.
* **Apple Silicon runner upgrade (`#2555`, `v0.34.0`):** Upgraded `aarch64-apple-darwin` build runners to `macos-15` by default (`macos-14` noted in release summary).
* **Generated CI and installers:** Produces GitHub Actions release YAML plus external `.sh` and `.ps1` installer scripts.
* **Pure-Rust boundary in Sharbh:** Sharbh bans checked-in `.sh`/`.ps1` scripts under `scripts/` and uses `srx-xtask` for workspace packaging instead of generated shell scripts.
* **Low MSRV (`edition = "2021"`, `rust-version = "1.80"`):** Compatible with broad stable Rust environments alongside root `SECURITY.md`.
* **Why Sharbh uses it as Interop:** Sharbh treats **`Apache-2.0`**/`MIT` `cargo-dist` strictly as an optional external release-packaging **`Interop`** reference (`ADR-0008`).

```mermaid
flowchart LR
    Config["dist-workspace.toml + Cargo.toml"] --> Dist["cargo-dist (v0.34.0)"]
    Dist --> Plan["axoproject & cargo-dist-schema"]
    Plan --> Release["GitHub Releases / Checksums / Installers"]
    Sharbh["Sharbh / srx-xtask (Pure-Rust Packaging)"] -. "Interop Ref Only" .-> Release
```

---

## Release Notes and Feature Evolution

* **`v0.34.0` (`2026-11-02`, `main` `96b686daf9`, `2,169` stars, `Apache-2.0` / `MIT`):** Upgraded `aarch64-apple-darwin` release runners (`#2555` defaulting Apple Silicon builds to `macos-15`).
* **Steady late-2026 cadence:** Followed `v0.33.1` (`2026-10-21`) and `v0.33.0` (`2026-09-11`) with zero active advisories.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `dist-workspace.toml` controlling installers, target triples, CI providers, and checksum/hosting options (`cargo-dist-schema`).
* **Trust scope:** Review every generated GitHub Actions workflow and installer script before publishing; pin action SHAs and run **`v0.34.0+`** for current macOS runner images.
* **Keybindings:** Interactive `dialoguer` prompts during `dist init`.

---

## Developer Workflow Analysis

1. **Inspect schema:** Review `dist-workspace.toml` targets and installer choices against repository policy.
2. **Generate release plan:** Run `dist plan` (`v0.34.0+`) to preview archives, checksums, and runner targets.
3. **Audit generated workflows:** Pin GitHub Actions commit SHAs and scan outputs with `zizmor`.
4. **Preserve pure-Rust rule:** Keep Sharbh's own packaging inside `srx-xtask` rather than committing generated `.sh`/`.ps1` scripts.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,169` stars, `169` forks, `356` open issues, and `52` open PRs on `axodotdev/cargo-dist` (`Apache-2.0` and `MIT`).
* **Packaging wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-30`):** Zero active advisories reported on `axodotdev/cargo-dist`; ships root `SECURITY.md`.
* **Curl-pipe-shell installer pattern:** Default generated `.sh`/`.ps1` installers rely on remote script execution rather than OS package managers or Sigstore-verified binaries.
* **Open issue backlog:** `356` open issues and `52` open PRs indicate heavy cross-platform matrix maintenance cost.
* **Generated CI drift:** Upgrading `cargo-dist` rewrites release workflows, requiring careful diff review and `zizmor` re-scans.

---

## Architectural Trade-offs and Limitations

* **Turnkey release matrices vs. custom Rust packaging:** Saves boilerplate for multi-OS releases while generating shell installers that conflict with Sharbh's zero-shell `scripts/` policy.
* **Broad target support vs. issue surface:** Supporting Homebrew, npm, Cargo, and shell/PowerShell installers creates `356` open issues upstream.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `2,169` stars, `0` GHSAs. | Generates `.sh`/`.ps1` curl-pipe installers. |
| Clean 3-crate schema + `SECURITY.md`. | `356` open issues across OS matrices. |

| Opportunities | Threats |
| :--- | :--- |
| Proven release-plan UX (`dist-workspace.toml`). | Upstream runner deprecations (`macos-14`/`15`). |
| Pairs with `zizmor` & `sigstore-rs`. | Workflow regeneration overwrites custom pins. |

* **Strategic takeaway:** Keep **`cargo-dist`** strictly as an external release-packaging **`Interop`** reference (`ADR-0008`) while Sharbh uses pure-Rust `srx-xtask`.

---

## Competitive Positioning and TCO

| Dimension | cargo-dist (`v0.34.0`) | cargo-binstall (`v1.31.0`) | cargo-semver-checks (`v0.52.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`GPL-3.0`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Disqualified`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2021"`) | Rust (15 crates) | Rust (`edition = "2024"`) | Pure Rust |
| Primary role | Multi-OS release generator | Prebuilt Cargo installer | API SemVer checker | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; trades custom CI maintenance for occasional workflow regeneration reviews.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Automates cross-platform archive builds, SHA256 checksums, and release metadata across Linux, macOS, and Windows.
* **SRE / operator:** Tracks macOS runner migrations (`#2555`) and verifies generated release workflows with `zizmor`.
* **Developer:** Ships tagged Rust binaries with minimal manual YAML authoring.
* **Switching costs and lock-in:** Low — builds still invoke standard Cargo and GitHub Releases; migration friction involves rewriting generated Actions YAML, and churn triggers include curl-pipe security policies or workflow regeneration drift.

---

## STRIDE Threat Model

| Category | Risk in cargo-dist (`v0.34.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Compromised remote installer script | Prefer signed releases (`sigstore-rs`) |
| **Tampering** | Generated CI uses mutable action tags | Pin action SHAs and scan with `zizmor` |
| **Repudiation** | Missing build provenance record | Archive SHA256 + attestations in `srx-verify` |
| **Information Disclosure** | Secret exposure in release CI jobs | Restrict token permissions per workflow job |
| **Denial of Service** | Deprecated CI runner breaks releases | Track **`v0.34.0+`** (`#2555` `macos-15`) |
| **Elevation of Privilege** | Broad `write-all` release token | Scope job tokens minimally (`contents: write`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Overwritten action SHA pins on regen | High | Medium | Unpinned CI supply chain | `zizmor` CI gate | Re-pin SHAs after `dist generate` |
| Deprecated macOS runner image | Medium | Medium | Broken ARM64 release job | CI failure alert | Upgrade **`>= v0.34.0`** (`#2555`) |
| Compromised curl-pipe endpoint | Critical | Low | Arbitrary user host exec | Provenance check | Use attested archive verification |
| Large upstream issue backlog | Low | Medium | Delayed edge-case fixes | Issue age tracking | Handle custom logic in `srx-xtask` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust CLI maintainers shipping multi-OS prebuilt binaries via GitHub Releases. |
| **Positioning & Messaging** | Ship-ready cross-platform release packaging and installers from one Cargo workspace config. |
| **Distribution & Acquisition Channels** | Distributed via `axodotdev/cargo-dist` (`2,169` stars), crates.io, and GitHub Releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); Axo open-source tooling. |
| **Sales Motion & Adoption Loop** | Zero-to-release onboarding via interactive `dist init` generating Actions YAML immediately. |
| **Ecosystem, Partnerships & Moats** | Typed `cargo-dist-schema`, `axoupdater`, and wide Rust CLI mindshare. |
| **Retention, Expansion & Risks** | Heavy matrix maintenance (`356` issues) and tension with zero-shell installer policies. |

### Sharbh Counter-GTM Playbook

* **Pure-Rust workspace packaging:** Sharbh keeps release automation in `srx-xtask` with zero committed `.sh`/`.ps1` scripts.
* **Pair with `zizmor` & `sigstore-rs`:** Audit external release workflows and verify binaries cryptographically.
* **Peer alignment:** Sits beside `cargo-semver-checks`, `cargo-llvm-cov`, and `cargo-deny`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cargo-dist Effective Today

* Popular **`Apache-2.0`** and **`MIT`** Rust release packager (`2,169` stars, `169` forks, `v0.34.0`) with clean 3-crate schema separation (`axoproject`, `cargo-dist`, `cargo-dist-schema`), `axoupdater`, `miette` diagnostics, `macos-15` runners (`#2555`), root `SECURITY.md`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External packaging `Interop`:** Uses `cargo-dist` strictly as an optional reference (`ADR-0008`), keeping Sharbh's own builds inside pure-Rust `srx-xtask`.
* **Zero shell-script sprawl:** Avoids committing generated `.sh`/`.ps1` installers in repository `scripts/`.
* **Peer alignment:** Sits beside `cargo-binstall` (contrasting `Disqualified` license), `cargo-semver-checks`, and `sigstore-rs`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on curl-pipe-shell scripts as the primary software installation mechanism.
* Regenerating CI YAML workflows that silently strip pinned action commit SHAs.
* Accumulating fragile platform-specific script branches outside typed Rust code.

---

## Primary Sources

* [axodotdev/cargo-dist Repository (Apache-2.0 / MIT)](https://github.com/axodotdev/cargo-dist)
* [cargo-dist Documentation](https://axodotdev.github.io/cargo-dist/)
* [cargo-dist `v0.34.0` Release Notes](https://github.com/axodotdev/cargo-dist/releases/tag/v0.34.0)

---

## Cross-References

* [cargo-binstall Dossier](../cargo-binstall/README.md)
* [cargo-semver-checks Dossier](../cargo-semver-checks/README.md)
* [sigstore-rs Dossier](../sigstore-rs/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
