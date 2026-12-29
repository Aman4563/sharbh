# Anchore Grant

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [anchore/grant](https://github.com/anchore/grant)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`module github.com/anchore/grant`, `go 1.26.8`) SBOM and container-image license compliance CLI (`cmd/`, `grant/`, `internal/`, `.grant.yaml`, `SECURITY.md`, `llms.txt`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Anchore Grant** (`anchore/grant`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `anchore/grant` | SPDX `Apache-2.0` | release `v0.8.1` | stars `202` | pushed `2026-12-25` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `grant` CLI checking licenses across container images, directories, and SBOM files (`cmd/`). |
| **TUI** | None | Formatted console tables (`go-pretty/v6`) only; no interactive TUI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Documentation inside `docs/` only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `202` stars, `23` forks, `27` open issues, and `10` open PRs on `anchore/grant` (`main` branch, HEAD `53cbaeabd6` committed `2026-12-18`, pushed `2026-12-25`).
* **Verified releases:** Latest **`v0.8.1`** (`2026-12-16`), after `v0.8.0` (`2026-11-16`), `v0.7.1` (`2026-11-09`), and `v0.7.0` (`2026-11-02`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active repo-level GitHub Security Advisories; `v0.8.1` remediated 3 transitive dependency vulnerabilities (incl. `GHSA-8r27-mm5g-38ww` High and `GO-2026-5932`). Ships root `SECURITY.md` and `llms.txt`.

---

## Core Concepts and Technical Mechanisms

* **Syft-powered discovery (`anchore/syft v1.58.0`, `anchore/stereoscope v0.4.3`):** Reuses Syft catalogs and container-layer inspection to extract package licenses across OCI images and filesystems.
* **SPDX and license classification (`github/go-spdx/v2 v2.8.0`, `google/licenseclassifier/v2 v2.0.0`):** Parses SPDX expressions and matches raw license texts deterministically.
* **Declarative policy rules (`.grant.yaml`, `grant/`):** Evaluates `allow`, `deny`, and `ignore-packages` rules across discovered dependencies; `v0.8.1` fixed mixed `.*`/`.+` patterns (`#645`/`#647`).
* **Concluded-license toggle (`#217` / `#638`, `v0.8.0`):** Added option to ignore `licenseConcluded` fields when upstream SBOM assertions are untrusted.
* **Secure path handling (`cyphar/filepath-securejoin v0.7.0`):** Guards archive extraction and filesystem walks against path traversal.
* **Embedded SQLite support (`modernc.org/sqlite v1.64.0`):** Uses pure-Go SQLite without CGO for local metadata storage and fixtures.
* **Structured CLI and progress reporting (`anchore/clio v0.1.2`, `cobra v1.10.2`, `go-partybus`, `go-progress`):** Integrates cleanly with Anchore CLI conventions and CI output streams.
* **Table and terminal formatting (`go-pretty/v6 v6.9.6`, `gookit/color v1.6.3`, `x/term v0.49.0`):** Produces readable pass/fail license reports alongside machine-friendly output.
* **Transitive vulnerability remediation (`v0.8.1`, `v0.8.0`):** Patched `GHSA-8r27-mm5g-38ww` (High) and `GO-2026-5932` in `v0.8.1`, plus `GHSA-q7gw-24fr-5p69` (Medium) in `v0.8.0`.
* **Agent-friendly docs (`llms.txt`, `SECURITY.md`, `docs/`):** Ships structured LLM documentation plus a formal root vulnerability disclosure policy.
* **Why Sharbh uses it as Interop:** Sharbh uses `cargo-deny`/`cargo-about` for Cargo graphs and treats **`Apache-2.0`** Anchore Grant strictly as an optional external container/SBOM license-gate **`Interop`** CLI (`ADR-0008`).

```mermaid
flowchart LR
    Target["OCI Image / Dir / SBOM"] --> Syft["syft v1.58.0 & stereoscope"]
    Syft --> Grant["grant CLI (v0.8.1 + .grant.yaml)"]
    Grant --> Report["License Pass/Fail Gate"]
    Sharbh["Sharbh / srx-verify (SBOM License Interop)"] --> Report
```

---

## Release Notes and Feature Evolution

* **`v0.8.1` (`2026-12-16`, `main` `53cbaeabd6`, `202` stars, `Apache-2.0`):** Fixed policy `allow` patterns containing both `.*` and `.+` (`#645`/`#647`), updated `59` dependencies, and remediated `3` transitive vulnerabilities including `GHSA-8r27-mm5g-38ww` (High) and `GO-2026-5932`.
* **`v0.8.0` (`2026-11-16`):** Added support to ignore `licenseConcluded` (`#217`/`#638`) and remediated `GHSA-q7gw-24fr-5p69` (Medium).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `.grant.yaml` policy definitions and CLI flags (`cmd/`) documented in `docs/`.
* **Trust scope:** Read-only license compliance scanner; pin **`>= v0.8.1`** so policy regexes (`#647`) and transitive dependency fixes stay active, and audit `ignore-packages` rules carefully.
* **Keybindings:** None; non-interactive CLI.

---

## Developer Workflow Analysis

1. **Define policy:** Create `.grant.yaml` encoding permitted SPDX licenses and exception rationales.
2. **Scan containers/SBOMs:** Run `grant check` (**`>= v0.8.1`**) against built OCI images or Syft SBOM artifacts.
3. **Review false positives:** Toggle `licenseConcluded` handling (`#638`) when third-party SBOM tags conflict with source texts.
4. **Archive receipts:** Store license compliance outputs inside `srx-verify` beside `cargo-about` bundles.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `202` stars, `23` forks, `27` open issues, and `10` open PRs on `anchore/grant` (`Apache-2.0`).
* **Scan wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Go CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0` repo-level, verified `2026-12-29`):** Zero active advisories directly on `anchore/grant`; ships root `SECURITY.md`.
* **Transitive Go dependency churn:** Embedding `syft v1.58.0` and `stereoscope v0.4.3` pulls `50+` updated packages per release cycle (e.g., `v0.8.1` remediating `GHSA-8r27-mm5g-38ww` High and `GO-2026-5932`).
* **Pattern-matching edge case (fixed `v0.8.1`):** Earlier versions left `.+` unconverted when `allow` patterns combined `.*` and `.+` (`#645`/`#647`).
* **Smaller maintainer pool:** `202` stars and `23` forks mean narrower community adoption compared to `cargo-deny` or `syft`.

---

## Architectural Trade-offs and Limitations

* **Polyglot container coverage vs. Go dependency weight:** Reuses Syft to scan non-Rust container layers cleanly, while inheriting a large transitive dependency graph.
* **Policy gate vs. `NOTICE` generation:** Blocks forbidden licenses inside CI without replacing `cargo-about` for generating legal attribution bundles.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `SECURITY.md`, `0` repo GHSAs. | Small community (`202` stars, `23` forks). |
| Syft-backed polyglot container license checks. | Heavy transitive dep updates (`59` in `v0.8.1`). |

| Opportunities | Threats |
| :--- | :--- |
| Closes non-Cargo OCI license gaps cleanly. | Regex policy bugs (`#645`) can misclassify rules. |
| Fast monthly remediation cadence (`v0.7`–`v0.8`). | Overlap with `trivy` and `scancode` license gates. |

* **Strategic takeaway:** Keep **`Apache-2.0`** Anchore Grant strictly as an optional external container/SBOM license-gate **`Interop`** CLI (`ADR-0008`), pinned at **`>= v0.8.1`**.

---

## Competitive Positioning and TCO

| Dimension | Anchore Grant (`v0.8.1`) | cargo-about (`0.9.3`) | cargo-deny (`0.22.3`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.8`) | Rust (`edition = "2024"`) | Rust (`edition = "2024"`) | Pure Rust |
| Primary role | Container/SBOM license gate | `NOTICE`/license generator | Rust dep policy gate | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; cuts legal-review effort on multi-language container release images.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Gates final OCI container images and SBOMs against corporate SPDX allowlists using `.grant.yaml`.
* **SRE / operator:** Runs `grant` **`>= v0.8.1`** in release pipelines so transitive vulnerability fixes and `#647` regex fixes stay active.
* **Developer:** Checks local directory or image license compliance without needing separate per-language scanners.
* **Switching costs and lock-in:** Low — policies stay concise in `.grant.yaml` over standard SPDX IDs; migration friction involves rewriting `allow`/`ignore` rules, and churn triggers include slow container scans or consolidation onto `trivy`.

---

## STRIDE Threat Model

| Category | Risk in Anchore Grant (`v0.8.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unpinned scanner container tag | Pin **`>= v0.8.1`** SHA256 digest in CI |
| **Tampering** | Untrusted PR edits `.grant.yaml` | Protect `.grant.yaml` via CODEOWNERS |
| **Repudiation** | Unrecorded license waiver | Store reports and waivers in `srx-verify` |
| **Information Disclosure** | Registry creds passed to image pull | Use read-only minimal pull tokens |
| **Denial of Service** | Transitive parser CVE (`GHSA-8r27-mm5g-38ww`) | Pin **`>= v0.8.1`** + timeout sandbox |
| **Elevation of Privilege** | Broken `allow` pattern (`#645`) | Pin **`>= v0.8.1`** (`#647` pattern fix) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Mixed `.*`/`.+` rule mis-match | Medium | Medium | False allow/deny on license | Pattern unit test | Upgrade **`>= v0.8.1`** (`#647`) |
| Unpatched transitive Go dep | High | Low | Scanner bug on malicious image | Release dep scan | Upgrade **`>= v0.8.1`** promptly |
| Untrusted `licenseConcluded` tag | Medium | Medium | Copyleft mislabeled permissive | Source license audit | Enable ignore flag (`#638`) |
| Large image scan timeout | Low | Medium | Delayed CI release pipeline | Job duration alert | Cache Syft SBOM and scan JSON |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | DevSecOps, OSS release, and compliance teams auditing container-image licenses. |
| **Positioning & Messaging** | Simple YAML-driven license compliance checker built directly on top of Syft SBOMs. |
| **Distribution & Acquisition Channels** | Distributed via `anchore/grant` (`202` stars), GitHub Releases, Homebrew, and Docker. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); complements Anchore's Syft/Grype ecosystem. |
| **Sales Motion & Adoption Loop** | Lightweight adoption by teams already emitting Syft SBOMs in CI pipelines. |
| **Ecosystem, Partnerships & Moats** | Tight Syft (`v1.58.0`) integration, `llms.txt` readiness, and automated vuln-bump releases. |
| **Retention, Expansion & Risks** | Smaller standalone community; competes with multi-purpose scanners like Trivy. |

### Sharbh Counter-GTM Playbook

* **Keep license gates out-of-process:** Invoke `grant` **`>= v0.8.1`** only on final OCI/SBOM artifacts (`ADR-0008`).
* **Primary Rust path stays Cargo-native:** Use `cargo-deny` and `cargo-about` for workspace Rust crates.
* **Peer alignment:** Sits beside `cargo-about`, `cargo-deny`, and `timestamp-authority`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Anchore Grant Effective Today

* Clean **`Apache-2.0`** Syft-backed license compliance CLI (`202` stars, `23` forks, `v0.8.1`) on `go 1.26.8`, pairing `syft v1.58.0`, `go-spdx/v2`, `licenseclassifier/v2`, and `filepath-securejoin` with root `SECURITY.md`, `llms.txt`, and fast transitive vulnerability remediation (`GHSA-8r27-mm5g-38ww`, `GO-2026-5932`).

### 2. How Sharbh Outperforms or Uses It

* **External OCI license `Interop`:** Covers non-Cargo container layers alongside `cargo-deny` and `cargo-about` (`ADR-0008`).
* **Pure-Rust boundary:** Keeps Go SBOM/archive libraries outside Sharbh's `<= 180 MiB` PSS core runtime.
* **Peer alignment:** Sits beside `cargo-about`, `cargo-deny`, and `regclient`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Subtle regex/glob rewrite bugs (`.*`/`.+` in `#645`) inside security or compliance allowlists.
* Blindly trusting unverified `licenseConcluded` assertions in third-party SBOM manifests.
* Heavy multi-dozen transitive dependency churn inside a core developer runtime.

---

## Primary Sources

* [anchore/grant Repository (Apache-2.0)](https://github.com/anchore/grant)
* [Anchore Grant `v0.8.1` Release Notes](https://github.com/anchore/grant/releases/tag/v0.8.1)

---

## Cross-References

* [cargo-about Dossier](../cargo-about/README.md)
* [cargo-deny Dossier](../cargo-deny/README.md)
* [regclient Dossier](../regclient/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
