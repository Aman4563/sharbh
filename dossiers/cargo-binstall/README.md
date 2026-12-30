# cargo-binstall

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [cargo-bins/cargo-binstall](https://github.com/cargo-bins/cargo-binstall)
* **Access & License:** Copyleft, **`GPL-3.0`** (excluded from Sharbh core code, templates, and runtime linkage under Section 1 license policy)
* **Language / Stack:** **Rust** (15-crate workspace: `crates/bin`, `crates/binstalk`, `crates/atomic-file-install`, `crates/binstalk-fetchers`, `crates/detect-targets`) prebuilt Cargo binary installer (`SIGNING.md`, `SUPPORT.md`, `action.yml`)
* **Sharbh Verdict:** **Disqualified**
* **Source Entry:** **cargo-binstall** (`cargo-bins/cargo-binstall`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cargo-bins/cargo-binstall` | SPDX `GPL-3.0` | release `v1.31.0` | stars `3,037` | pushed `2026-12-30` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `cargo binstall` subcommand (`crates/bin`) downloading and installing prebuilt Rust binaries. |
| **TUI** | None | Progress bars and interactive confirmation prompts only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Documentation in `docs/` and GitHub Action (`action.yml`) only. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,037` stars, `139` forks, `26` open issues, and `13` open PRs on `cargo-bins/cargo-binstall` (`main` branch, HEAD `80c1ea8619` committed `2026-12-29`, pushed `2026-12-30`).
* **Verified releases:** Latest **`v1.31.0`** (`2026-12-20`), alongside workspace crate tags `binstalk-v0.34.0`, `detect-targets-v0.1.101`, and `cargo-toml-workspace-v7.0.13`.
* **Live Security Advisories (`3`, verified `2026-12-30`):** Excluded as **`Disqualified`** due to **`GPL-3.0`**; external developer installs must pin **`>= v1.26.0`**. Ships `SIGNING.md`, `SUPPORT.md`, `AGENTS.md`; **lacks root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **15-crate modular installer (`crates/`):** Separates CLI (`crates/bin`), core engine (`crates/binstalk`), fetchers (`binstalk-fetchers`), registry clients (`binstalk-registry`), and target detection (`detect-targets`, `detect-wasi`).
* **Size-optimized release profile (`opt-level = "z"`, `lto = true`, `panic = "abort"`):** Shrinks binary size ~36% while overriding `opt-level = 3` for hot inflate crates (`zlib-rs`, `miniz_oxide`, `sirocco`).
* **Atomic installation primitives (`atomic-file-install`, `fs-lock`, `normalize-path`):** Coordinates concurrent installs safely and avoids partial binary writes.
* **OpenPGP signature verification (`v1.31.0`):** Supports `algorithm = "openpgp"` (alias `"gpg"`) inside `[package.metadata.binstall.signing]` for `.sig` and armored `.asc` detached signatures with upload-time expiry checks.
* **Bin-name escape fix (`GHSA-jxjx-4v2j-96qg`, `1.26.0`):** Rejects unvalidated crate binary names escaping the install directory (`<= 1.25.2`).
* **Unix zip symlink escape fix (`GHSA-8276-gxvh-4xr8`, `1.25.0`):** Blocks zip symlink entries with absolute targets escaping the extraction root.
* **Windows zip traversal fix (`GHSA-jrxx-5q54-fhjr`, `1.25.0`):** Blocks rooted entry names escaping extraction directories on Windows volumes.
* **Workspace manifest and API helpers (`cargo-toml-workspace`, `binstalk-manifests`, `binstalk-types`, `binstalk-git-repo-api`):** Resolves release metadata, custom `pkg-url` templates, and fallback GitHub API lookups.
* **Cross-platform CI artifacts (`action.yml`, `install-from-binstall-release.sh`, `install-from-binstall-release.ps1`):** Ships external install scripts and GitHub Action wrappers.
* **Copyleft license barrier (`GPL-3.0`):** Incompatible with Sharbh's **`Apache-2.0`** core distribution and clean-room crate allowlist (Section 1 policy).
* **Why Sharbh disqualifies it:** **`GPL-3.0`** copyleft requires strict **`Disqualified`** exclusion from Sharbh source, prompts, templates, and runtime linkage; Sharbh builds pure-Rust `Apache-2.0` binary-fetch logic independently using `sigstore-rs` verification concepts.

```mermaid
flowchart LR
    Meta["Crates.io Metadata & GitHub Release"] --> Binstall["cargo-binstall (v1.31.0 / GPL-3.0)"]
    Binstall --> Extract["Archive Unpack & OpenPGP Check"]
    Extract --> Bin["~/.cargo/bin"]
    Sharbh["Sharbh Core (Apache-2.0 - EXCLUDED)"] -. "Clean-Room Boundary" .-> Binstall
```

---

## Release Notes and Feature Evolution

* **`v1.31.0` (`2026-12-20`, `main` `80c1ea8619`, `3,037` stars, `GPL-3.0`):** Added OpenPGP/GnuPG signature verification (`algorithm = "openpgp"` / `"gpg"` in `[package.metadata.binstall.signing]`) checking key/signature expiry against package upload timestamps.
* **Concurrent crate releases (`2026-12-20`):** Published `binstalk-v0.34.0`, `detect-targets-v0.1.101`, and `cargo-toml-workspace-v7.0.13`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `[package.metadata.binstall]` and `[package.metadata.binstall.signing]` in upstream `Cargo.toml` manifests plus `action.yml` inputs.
* **Trust scope:** **Do not embed, bundle, or link** inside Sharbh (`GPL-3.0`). External developer environments choosing to install it independently must pin **`>= v1.26.0`** (prefer **`v1.31.0+`**).
* **Keybindings:** None; CLI installer.

---

## Developer Workflow Analysis

1. **Enforce Sharbh exclusion:** Do not add `cargo-binstall` or `binstalk` crates into Sharbh workspaces or release archives.
2. **Gate external developer setups:** Document **`>= v1.26.0`** minimum version if contributors run it locally to fetch third-party Cargo tools.
3. **Prefer permissive alternatives:** Build Sharbh-managed release installers with `Apache-2.0`/`MIT` tooling (`cargo-dist`, `sigstore-rs`, `srx-xtask`).
4. **Verify extraction invariants:** Apply lessons from its three archive-extraction GHSAs inside Sharbh's clean-room pure-Rust unpacker.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,037` stars, `139` forks, `26` open issues, and `13` open PRs on `cargo-bins/cargo-binstall` (`GPL-3.0`).
* **Binary size note:** Upstream comments report ~36% smaller release binaries via `opt-level = "z"` with `opt-level = 3` inflate overrides (`Unmeasured` by Sharbh).
* **Idle RSS:** `Unmeasured` (short-lived CLI; excluded from Sharbh).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`3`, verified `2026-12-30`, all patched by `1.26.0`):**
  * `GHSA-jxjx-4v2j-96qg` `[medium]` (`2026-10-13`, `<= 1.25.2`, patched `1.26.0`): Unvalidated crate bin name escapes `cargo-binstall` install directory.
  * `GHSA-8276-gxvh-4xr8` `[high]` (`2026-09-30`, `>= 1.10.10, <= 1.24.0`, patched `1.25.0`): Unix zip symlink entries with absolute targets write outside the extraction directory.
  * `GHSA-jrxx-5q54-fhjr` `[high]` (`2026-09-30`, `>= 1.10.10, <= 1.24.0`, patched `1.25.0`): Windows zip rooted entry names traverse to arbitrary volume paths.
* **License disqualification:** **`GPL-3.0`** forbids code copying, template reuse, or runtime linkage inside `Apache-2.0` Sharbh.
* **Missing root `SECURITY.md`:** Ships `SIGNING.md` and `SUPPORT.md` without a root `SECURITY.md`.

---

## Architectural Trade-offs and Limitations

* **Zero-compile speed vs. prebuilt trust:** Saves minutes over `cargo install` while shifting trust onto GitHub Release artifacts, metadata URLs, and archive unpackers.
* **Copyleft `GPL-3.0` vs. permissive ecosystem:** Popular for developer machines, yet unusable as an embedded crate or bundled binary in `Apache-2.0` products.
* **External `Disqualified` boundary:** Zero build or runtime dependency inside Sharbh.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Fast prebuilt binary installs (`3,037` stars). | **`GPL-3.0`** blocks `Apache-2.0` embedding. |
| `v1.31.0` adds OpenPGP signature verification. | `3` archive/bin-name escape GHSAs (`<= 1.25.2`). |

| Opportunities | Threats |
| :--- | :--- |
| Clean observable UX for fast tool fetching. | Supply-chain risk in unsigned third-party tarballs. |
| Teaches `opt-level` tuning for inflate paths. | Zip symlink and Windows rooted-path exploits. |

* **Strategic takeaway:** Keep **`GPL-3.0`** `cargo-binstall` strictly **`Disqualified`**; build Sharbh's clean-room **`Apache-2.0`** fetcher with strict archive containment and `sigstore-rs` verification.

---

## Competitive Positioning and TCO

| Dimension | cargo-binstall (`v1.31.0`) | cargo-dist (`v0.34.0`) | sigstore-rs (`v0.16.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`GPL-3.0`** | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Disqualified`** | **`Interop`** | **`Foundation`** | Core platform |
| Implementation lang | Rust (15 crates) | Rust (3 crates) | Rust (`edition = "2024"`) | Pure Rust |
| Primary role | Prebuilt Cargo installer | Release packaging/CI | Artifact signing/verify | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS externally, but unacceptable **`GPL-3.0`** compliance risk if linked or bundled inside Sharbh releases.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Avoids **`GPL-3.0`** contamination in CI images by routing release delivery through `Apache-2.0` tools (`cargo-dist`, `srx-xtask`).
* **SRE / operator:** Requires **`>= v1.26.0`** on any developer workstation running `cargo-binstall` outside Sharbh to block three path-traversal flaws.
* **Developer:** Wants instant prebuilt CLI installs without waiting for full `cargo install` source compilation.
* **Switching costs and lock-in:** Low — standard Cargo binaries work identically via `cargo install`, GitHub Releases, or `cargo-dist`; migration friction involves removing `[package.metadata.binstall]` tables, and churn triggers include `GPL-3.0` compliance bans or archive-extraction CVEs.

---

## STRIDE Threat Model

| Category | Risk in cargo-binstall (`v1.31.0`) | Mitigation in Sharbh (`srx` / Clean-Room) |
| :--- | :--- | :--- |
| **Spoofing** | Unsigned third-party release tarball | Require Sigstore bundles (`sigstore-rs`) |
| **Tampering** | Unvalidated bin name (`GHSA-jxjx-4v2j-96qg`) | Canonicalize output names in clean-room code |
| **Repudiation** | Unrecorded developer binary installs | Log exact SHA256 digests in `srx-verify` |
| **Information Disclosure** | Unauthorized GitHub token reuse | Zero credential leakage in `srx` fetcher |
| **Denial of Service** | Decompression bomb in zip/tgz | Cap extracted bytes and file counts |
| **Elevation of Privilege** | Zip symlink/rooted traversal (`<= 1.24.0`) | Reject symlinks and absolute paths always |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `GPL-3.0` linked into Sharbh | Critical | Low | License compliance breach | `cargo-deny` allowlist gate | Remove crate immediately |
| Zip symlink escape (`<= 1.24.0`) | High | Low | Host file overwrite | Version check (`>= v1.26.0`) | Upgrade & re-audit host dirs |
| Windows rooted entry (`<= 1.24.0`) | High | Low | Arbitrary volume write | Version check (`>= v1.26.0`) | Upgrade & sanitize volume |
| Bin-name escape (`<= 1.25.2`) | Medium | Low | File placed outside bin dir | Version check (`>= v1.26.0`) | Upgrade to **`v1.31.0+`** |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual Rust developers and CI scripts cutting `cargo install` compilation time. |
| **Positioning & Messaging** | Drop-in binary replacement for `cargo install` fetching prebuilt executables from releases. |
| **Distribution & Acquisition Channels** | Distributed via `cargo-bins/cargo-binstall` (`3,037` stars), crates.io, and GitHub Actions. |
| **Pricing, Packaging & Monetization** | Free **`GPL-3.0`** OSS (`$0`); community-maintained under `cargo-bins`. |
| **Sales Motion & Adoption Loop** | Viral CI speedup loop encouraged by crate README install instructions. |
| **Ecosystem, Partnerships & Moats** | Broad `[package.metadata.binstall]` adoption across major Rust CLIs. |
| **Retention, Expansion & Risks** | **`GPL-3.0`** restricts commercial/permissive embedding; zip extraction flaws erode trust. |

### Sharbh Counter-GTM Playbook

* **Zero `GPL-3.0` leakage:** Enforce Sharbh's Section 1 allowlist via `cargo-deny` on every commit.
* **Clean-room `Apache-2.0` fetcher:** Combine strict canonical unpack checks with `sigstore-rs` bundle verification.
* **Peer alignment:** Sits beside `cargo-dist`, `sigstore-rs`, and `cargo-deny`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cargo-binstall Effective Today

* Widely adopted **`GPL-3.0`** prebuilt Rust binary fetcher (`3,037` stars, `139` forks, `v1.31.0`) with 15 modular crates, atomic installs, size-optimized builds (`opt-level = "z"` plus `opt-level = 3` inflate overrides), and OpenPGP signature verification (`SIGNING.md`).

### 2. How Sharbh Outperforms or Uses It

* **Strict `Disqualified` boundary:** Zero code, template, prompt, or runtime dependency enters Sharbh (`GPL-3.0`).
* **Stronger trust model:** Sharbh's clean-room installer relies on Sigstore bundles (`sigstore-rs`) and rejects symlinks, rooted paths, and unvalidated binary names by design.
* **Peer alignment:** Contrasts with permissive `cargo-dist`, `sigstore-rs`, and `cargo-deny`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Adopting **`GPL-3.0`** copyleft inside an **`Apache-2.0`** developer platform.
* Extracting zip archives containing absolute symlink targets or Windows rooted entry names (`GHSA-8276-gxvh-4xr8`, `GHSA-jrxx-5q54-fhjr`).
* Placing binaries using unvalidated package metadata names (`GHSA-jxjx-4v2j-96qg`).

---

## Primary Sources

* [cargo-bins/cargo-binstall Repository (GPL-3.0)](https://github.com/cargo-bins/cargo-binstall)
* [cargo-binstall `v1.31.0` Release Notes](https://github.com/cargo-bins/cargo-binstall/releases/tag/v1.31.0)

---

## Cross-References

* [cargo-dist Dossier](../cargo-dist/README.md)
* [sigstore-rs Dossier](../sigstore-rs/README.md)
* [cargo-deny Dossier](../cargo-deny/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
