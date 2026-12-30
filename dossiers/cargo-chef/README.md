# cargo-chef

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [LukeMathWalker/cargo-chef](https://github.com/LukeMathWalker/cargo-chef)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`edition = "2024"`, binary `cargo-chef`, library `chef`) Cargo subcommand caching Rust dependency builds across Docker layers (`guppy 0.19`, `cargo-manifest 0.21.0`, `docker/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cargo-chef** (`LukeMathWalker/cargo-chef`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `LukeMathWalker/cargo-chef` | SPDX `Apache-2.0` | release `v0.1.79` | stars `2,779` | pushed `2026-12-22` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `cargo chef` subcommand providing `prepare` and `cook` steps for Docker layer caching. |
| **TUI** | None | Non-interactive CLI output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | No web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,779` stars, `151` forks, `57` open issues, and `17` open PRs on `LukeMathWalker/cargo-chef` (`main` branch, HEAD `7acf1daaf0` committed and pushed `2026-12-22`).
* **Verified releases:** Latest **`v0.1.79`** (`2026-12-22`), after `v0.1.78` (`2026-08-12`), `v0.1.77` (`2026-03-03`), and `v0.1.76` (`2026-03-03`).
* **Live Security Advisories (`0`, verified `2026-12-30`):** Zero active GitHub Security Advisories; ships `.release-plz.toml`, `dist-workspace.toml`, and `docker/`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Two-phase recipe caching (`prepare` / `cook`):** Serializes workspace dependency skeletons into `recipe.json` so Docker caches compiled dependencies separately from application source edits.
* **Rust 2024 baseline (`edition = "2024"`, `v0.1.79`):** Upgraded both `2024` and `2021` support paths and resolved clippy lints on Rust `1.100`.
* **Dummy artifact cleanup (`v0.1.79`):** Fixed leftover compiled dummy artifacts during `cargo clean` inside cooked layers.
* **Workspace graph analysis (`guppy 0.19`, `cargo-manifest 0.21.0`):** Inspects Cargo manifests and dependency metadata reliably without hand-rolled regexes.
* **Comment/order-preserving TOML (`toml 1.2` with `preserve_order`):** Emits deterministic recipe manifests reducing spurious Docker cache invalidations.
* **Filesystem and path helpers (`fs-err 3.3.2`, `pathdiff 0.2.3`):** Improves file I/O diagnostics and normalizes relative workspace paths across nested crates.
* **Dual CLI and library crates (`src/main.rs`, `src/lib.rs`):** Exposes reusable `chef` internals separately from the `clap 4` CLI wrapper.
* **Distribution profile (`[profile.dist]`, `lto = "thin"`):** Publishes prebuilt binaries via `cargo-dist` (`dist-workspace.toml`) and `release-plz` (`.release-plz.toml`).
* **Structured serialization (`serde 1.0.230`, `serde_json 1.0.157`):** Encodes portable JSON recipes consumed across multi-stage Docker builds.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `LukeMathWalker/cargo-chef`.
* **Why Sharbh uses it as Interop:** Sharbh relies on `sccache` for local worktrees and treats **`Apache-2.0`**/`MIT` `cargo-chef` strictly as an optional external Docker-build **`Interop`** tool (`ADR-0008`).

```mermaid
flowchart LR
    Src["Rust Workspace (Cargo.toml + Cargo.lock)"] --> Prep["cargo chef prepare (recipe.json)"]
    Prep --> Cook["cargo chef cook (Cached Docker Layer)"]
    Cook --> Build["cargo build --release (Final Image)"]
    Sharbh["Sharbh / srx-verify (Container Build Interop)"] --> Cook
```

---

## Release Notes and Feature Evolution

* **`v0.1.79` (`2026-12-22`, `main` `7acf1daaf0`, `2,779` stars, `Apache-2.0` / `MIT`):** Fixed removal of compiled dummy artifacts with `cargo clean`, upgraded to Rust `2024` edition, updated dependencies, and fixed clippy lints on Rust `1.100`.
* **Steady 2026 cadence:** Followed `v0.1.78` (`2026-08-12`), `v0.1.77` (`2026-03-03`), and `v0.1.76` (`2026-03-03`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags on `prepare` and `cook` (`--recipe-path`, `--release`, `--target`, `--zigbuild`) plus `recipe.json` generated at build time.
* **Trust scope:** Executes Cargo dependency compilation inside container build stages; run inside unprivileged BuildKit stages, pin `cargo-chef` **`v0.1.79+`**, and keep private registry creds mounted as BuildKit secrets.
* **Keybindings:** None; non-interactive Cargo subcommand.

---

## Developer Workflow Analysis

1. **Plan stage:** Run `cargo chef prepare --recipe-path recipe.json` (`v0.1.79+`) in a minimal Docker planner stage.
2. **Cook stage:** Copy only `recipe.json` into the builder stage and run `cargo chef cook --release`.
3. **Final compile:** Copy full source files and execute `cargo build --release` reusing cached dependencies.
4. **Verify image:** Audit final container image with `grant` or `trivy` inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,779` stars, `151` forks, `57` open issues, and `17` open PRs on `LukeMathWalker/cargo-chef` (`Apache-2.0` and `MIT`).
* **Docker build speedup:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI inside container builds).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-30`):** Zero active advisories reported on `LukeMathWalker/cargo-chef`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Dummy artifact leftovers (fixed `v0.1.79`):** Earlier builds left compiled dummy artifacts after `cargo clean`, causing subtle container-layer bloat or stale outputs.
* **Cache busting on minor Cargo churn:** Workspace edits to `Cargo.toml` features or patch versions invalidate entire `cook` layers.

---

## Architectural Trade-offs and Limitations

* **Simple Docker layer caching vs. BuildKit mounts / `sccache`:** Works on every container engine without external cache servers, yet lacks fine-grained per-crate sharing offered by `sccache` or BuildKit cache mounts.
* **Container-only niche:** Solves Docker image rebuild speed while offering little value for local host worktrees.
* **External `Interop` vs. embedded crate:** Kept strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `2,779` stars, `0` GHSAs. | Whole-layer invalidation on dep edits. |
| Rust 2024 + Rust `1.100` ready (`v0.1.79`). | Missing root `SECURITY.md` file. |

| Opportunities | Threats |
| :--- | :--- |
| Works on any Docker/Podman/BuildKit host. | BuildKit cache mounts reduce demand. |
| Pairs smoothly with `cargo-zigbuild`. | Generates shell-script release installers. |

* **Strategic takeaway:** Keep **`cargo-chef`** strictly as an optional external Docker-build **`Interop`** tool (`ADR-0008`) while local worktrees use `sccache`.

---

## Competitive Positioning and TCO

| Dimension | cargo-chef (`v0.1.79`) | cargo-zigbuild (`v0.25.1`) | sccache (`sccache`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`MIT`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Rust | Pure Rust |
| Primary role | Docker dep-layer cache | Zig cross-linker for Cargo | Shared compile cache | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; trims repeated Docker CI build minutes dramatically on microservice images.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Cuts container-image CI build times across Rust microservices without operating shared remote cache clusters.
* **SRE / operator:** Reproduces deterministic multi-stage Docker builds cleanly with `v0.1.79+` dummy cleanup.
* **Developer:** Iterates on Rust server code in Docker without recompiling hundreds of unchanged crates each build.
* **Switching costs and lock-in:** Low — standard `Dockerfile` stages require only three lines; migration friction is removing `prepare`/`cook` stages in favor of BuildKit mounts or `sccache`, and churn triggers include whole-layer cache invalidations.

---

## STRIDE Threat Model

| Category | Risk in cargo-chef (`v0.1.79`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unpinned planner base image | Pin base image SHA256 digest in `Dockerfile` |
| **Tampering** | Stale dummy artifacts (`< v0.1.79`) | Pin **`>= v0.1.79`** clean fix |
| **Repudiation** | Missing build-layer provenance | Emit BuildKit attestations into `srx-verify` |
| **Information Disclosure** | Leaked registry token in Docker layer | Use BuildKit `--mount=type=secret` only |
| **Denial of Service** | Bloated Docker layer cache | Prune unused cache layers periodically |
| **Elevation of Privilege** | Running cook stage as root | Use unprivileged builder user & rootless BuildKit |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stale dummy binary (`< v0.1.79`) | Medium | Low | Wrong artifact in container | Image smoke test | Upgrade **`>= v0.1.79`** |
| Frequent layer cache busting | Low | High | Slow container CI builds | Build duration metric | Pair with `sccache` or cache mount |
| Registry secret baked in layer | High | Low | Leaked crate token | Secret scan on image | Switch to BuildKit secret mount |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vuln triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust backend and DevOps teams building containerized services in CI. |
| **Positioning & Messaging** | Zero-infrastructure Cargo dependency caching for Docker builds in three Dockerfile lines. |
| **Distribution & Acquisition Channels** | Distributed via `LukeMathWalker/cargo-chef` (`2,779` stars), crates.io, and Docker Hub. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); community-maintained project. |
| **Sales Motion & Adoption Loop** | Immediate 5–10x Docker rebuild speedup drives organic word-of-mouth adoption. |
| **Ecosystem, Partnerships & Moats** | Iconic Rust container workflow ("Zero to Production in Rust" lineage) + `guppy`. |
| **Retention, Expansion & Risks** | Competes gradually with native BuildKit cache mounts and remote `sccache`. |

### Sharbh Counter-GTM Playbook

* **Use `sccache` locally:** Keep Sharbh worktree caching shared across parallel agents without Docker.
* **Optional Docker `Interop`:** Recommend `cargo-chef` **`v0.1.79+`** only for external containerized services (`ADR-0008`).
* **Peer alignment:** Sits beside `cargo-zigbuild`, `cargo-hack`, and `release-plz`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cargo-chef Effective Today

* Proven **`Apache-2.0`** and **`MIT`** Docker caching helper (`2,779` stars, `151` forks, `v0.1.79`) on Rust `2024` edition (`1.100`-clean), backed by `guppy 0.19`, `cargo-manifest`, `preserve_order` TOML, `cargo clean` dummy fixes, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External container `Interop`:** Supports teams packaging Rust microservices with Docker while Sharbh uses `sccache` for native worktrees (`ADR-0008`).
* **Zero runtime footprint:** Never enters `srxd` or default developer build loops.
* **Peer alignment:** Sits beside `cargo-zigbuild`, `cargo-hack`, and `cargo-dist`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Leaving stale synthetic dummy artifacts behind after clean steps (`< v0.1.79`).
* Distributing prebuilt binaries primarily through curl-pipe-shell scripts.
* Missing root `SECURITY.md` disclosure policy in widely used build tooling.

---

## Primary Sources

* [LukeMathWalker/cargo-chef Repository (Apache-2.0 / MIT)](https://github.com/LukeMathWalker/cargo-chef)
* [cargo-chef `v0.1.79` Release Notes](https://github.com/LukeMathWalker/cargo-chef/releases/tag/v0.1.79)

---

## Cross-References

* [cargo-zigbuild Dossier](../cargo-zigbuild/README.md)
* [cargo-hack Dossier](../cargo-hack/README.md)
* [release-plz Dossier](../release-plz/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
