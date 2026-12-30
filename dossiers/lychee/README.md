# lychee

* **Category:** Section 12. CI/CD, Build, Monorepo & Release Automation (Domain D)
* **Source / Distribution:** [lycheeverse/lychee](https://github.com/lycheeverse/lychee) | [lychee.cli.rs](https://lychee.cli.rs)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE-APACHE`) and **`MIT`** (`LICENSE-MIT`)
* **Language / Stack:** **Rust** (`resolver = "2"`, workspace: `lychee-bin`, `lychee-lib`, `examples/*`, `benches`, `test-utils`) fast async link checker for Markdown, HTML, and plaintext (`lychee.toml`, `flake.nix`, `Dockerfile`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **lychee** (`lycheeverse/lychee`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `lycheeverse/lychee` | SPDX `Apache-2.0` | release `lychee-v0.25.0` | stars `4,254` | pushed `2026-12-30` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `lychee` CLI (`lychee-bin`) checking local paths, fragments, and HTTP/HTTPS URLs asynchronously. |
| **TUI** | None | Non-interactive terminal summary output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Docs site `lychee.cli.rs` only; no hosted console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `4,254` stars, `266` forks, `101` open issues, and `31` open PRs on `lycheeverse/lychee` (`master` branch, HEAD `d423472de6` committed and pushed `2026-12-30`).
* **Verified releases:** Latest stable **`lychee-v0.25.0`** (`2026-12-28`, plus `lychee-lib-v0.25.0` and `nightly` prerelease), after `lychee-v0.24.2` (`2026-05-01`).
* **Live Security Advisories (`0`, verified `2026-12-30`):** Zero active GitHub Security Advisories; ships `lychee.toml`, `lychee.example.toml`, `.pre-commit-hooks.yaml`, and `typos.toml`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Library-plus-CLI split (`lychee-lib`, `lychee-bin`):** Exposes reusable async link extraction and validation logic separately from the CLI binary.
* **Per-host accept status codes (`#2223`, `lychee-v0.25.0`):** Lets operators configure distinct allowed HTTP status codes per target domain inside `lychee.toml`.
* **Configurable request cache (`--cache-location`, `#2285`, `lychee-v0.25.0`):** Separates cached link results cleanly from default working directories for repeatable CI caching.
* **GitHub Markdown fragments (`#2153`, `lychee-v0.25.0`):** Matches GitHub's heading-anchor slugification rules so internal `#section` checks cut false positives.
* **Ignored-links reporting (`#2243`, `lychee-v0.25.0`):** Lists `IGNORED` links explicitly in run summaries so skipped checks stay visible.
* **Transient retry handling (`#2324`, `lychee-v0.25.0`):** Retries rejected transient HTTP status codes automatically to reduce flaky CI failures.
* **Multi-format input support:** Extracts links from Markdown, HTML, and plaintext files alongside local relative path validation.
* **Packaging breadth (`Dockerfile`, `Dockerfile-CI.alpine.Dockerfile`, `flake.nix`, `snap/`):** Distributes portable images and reproducible Nix definitions.
* **Quality and benchmark harnesses (`benches/`, `test-utils/`, `fixtures/`, `clippy.toml`):** Keeps parser edge cases and HTTP mock tests isolated inside workspace helper crates.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `lycheeverse/lychee`.
* **Why Sharbh uses it as Interop:** Sharbh uses `srx-docgen` for offline local-link checks and invokes **`Apache-2.0`**/`MIT` `lychee` strictly as an optional external live-URL CI **`Interop`** checker (`ADR-0008`).

```mermaid
flowchart LR
    Docs["Markdown / HTML / Text Docs"] --> Lib["lychee-lib (lychee-v0.25.0)"]
    Cfg["lychee.toml & --cache-location"] --> Lib
    Lib --> Http["Async HTTP + Fragment Checks"]
    Http --> Sum["Summary (OK / FAIL / IGNORED)"]
    Sharbh["Sharbh / srx-verify (Link Interop)"] --> Sum
```

---

## Release Notes and Feature Evolution

* **`lychee-v0.25.0` (`2026-12-28`, `master` `d423472de6`, `4,254` stars, `Apache-2.0` / `MIT`):** Added per-host accept status codes (`#2223`), `--cache-location` (`#2285`), GitHub-compatible Markdown fragment generation (`#2153`), `IGNORED` link listings (`#2243`), and transient HTTP retry fixes (`#2324`).
* **Active recovery after `v0.24.2` (`2026-05-01`):** Published both `lychee-v0.25.0` and `lychee-lib-v0.25.0` alongside ongoing `nightly` builds.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `lychee.toml` (template `lychee.example.toml`), CLI flags (`--cache-location`, `--offline`), and per-host accept maps (`#2223`).
* **Trust scope:** Makes outbound HTTP requests when run online; restrict SSRF targets (loopback/RFC1918/metadata IPs) in CI runners and pass `--offline` inside `Airgap-Local` workflows.
* **Keybindings:** None; non-interactive CLI.

---

## Developer Workflow Analysis

1. **Configure exclusions:** Copy `lychee.example.toml` into `lychee.toml` and pin per-host status rules (`#2223`).
2. **Run offline checks locally:** Execute `lychee --offline` (**`lychee-v0.25.0+`**) to catch broken relative links and anchors (`#2153`).
3. **Run cached CI sweeps:** Use `--cache-location` (`#2285`) in scheduled jobs to verify external URLs gently.
4. **Audit ignored links:** Review `IGNORED` entries (`#2243`) in summaries and archive receipts inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `4,254` stars, `266` forks, `101` open issues, and `31` open PRs on `lycheeverse/lychee` (`Apache-2.0` and `MIT`).
* **Link-check wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-30`):** Zero active advisories reported on `lycheeverse/lychee`.
* **Missing root `SECURITY.md`:** Lacks a formal vulnerability disclosure policy file in the repository root.
* **Outbound SSRF surface:** Checking arbitrary URLs from untrusted PR markdown can probe internal runner networks if egress is unrestricted.
* **External HTTP flakiness:** Rate limits (`429`) and bot shields cause intermittent CI failures despite retry fixes (`#2324`).

---

## Architectural Trade-offs and Limitations

* **Async live HTTP verification vs. offline determinism:** Catches dead external docs URLs cleanly, yet introduces network flakiness compared to Sharbh's offline `srx-docgen` link check.
* **Rich Markdown/HTML parsing vs. build weight:** Pulls async networking and HTML parsers suited to CI rather than embedding inside `srxd`.
* **External `Interop` vs. embedded crate:** Kept strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**/`MIT`, `4,254` stars, `0` GHSAs. | Live URL checks flake on rate limits/WAFs. |
| GitHub anchors (`#2153`) & per-host rules (`#2223`). | Missing root `SECURITY.md` file. |

| Opportunities | Threats |
| :--- | :--- |
| Ideal companion to offline `srx-docgen`. | SSRF risk on untrusted PR markdown URLs. |
| `--cache-location` (`#2285`) speeds CI sweeps. | Occasional long gaps (`May`->`Dec`). |

* **Strategic takeaway:** Keep **`lychee`** strictly as an external docs-link **`Interop`** checker (`ADR-0008`), run offline in PR gates and network-isolated in scheduled live sweeps.

---

## Competitive Positioning and TCO

| Dimension | lychee (`lychee-v0.25.0`) | typos (`v1.53.0`) | git-cliff (`v2.14.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`resolver = "2"`) | Rust (`edition = "2024"`) | Rust (`resolver = "2"`) | Pure Rust |
| Primary role | Async link checker | Source code spell check | Changelog generator | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` dual permissive license; prevents broken external and anchor links across large documentation trees.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Automates periodic external link checks across docs portals using `--cache-location` (`#2285`) and per-host accept maps (`#2223`).
* **SRE / operator:** Isolates live link checks from internal VPC/metadata endpoints while auditing `IGNORED` lists (`#2243`).
* **Developer:** Validates relative Markdown links and GitHub `#heading` fragments locally with `--offline`.
* **Switching costs and lock-in:** Low — uses standard Markdown/HTML and simple `lychee.toml`; migration friction involves porting exclusion regexes, and churn triggers include flaky external WAF blocks.

---

## STRIDE Threat Model

| Category | Risk in lychee (`lychee-v0.25.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Redirects to malicious landing pages | Audit redirect targets & pin `lychee.toml` |
| **Tampering** | Untrusted PR disables link rules | Protect `lychee.toml` via CODEOWNERS |
| **Repudiation** | Hidden skipped/ignored links | Review `IGNORED` summary (`#2243`) in `srx-verify` |
| **Information Disclosure** | SSRF probing internal runner metadata | Block private/link-local egress in CI |
| **Denial of Service** | Slow external servers stall PR gate | Use `--offline` in PRs & cache scheduled runs |
| **Elevation of Privilege** | Crafted HTML/URL parser edge case | Sandbox runner with minimal privileges |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Flaky HTTP 429/403 breaks PR CI | Low | High | Blocked merge queue | Retry/status logs | Move live checks to scheduled job |
| SSRF from untrusted PR link | High | Low | Internal endpoint probe | Egress firewall logs | Restrict runner egress / use `--offline` |
| Stale cache hides dead URL | Low | Medium | Broken link stays published | Periodic uncached run | Clear `--cache-location` weekly |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vuln triage | Repo hygiene check | Monitor GitHub Security Advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Docs-heavy open-source projects, developer-relations, and platform engineering teams. |
| **Positioning & Messaging** | Blazing-fast async Rust link checker catching broken Markdown, HTML, and local anchor links. |
| **Distribution & Acquisition Channels** | Distributed via `lycheeverse/lychee` (`4,254` stars), `lychee.cli.rs`, crates.io, Nix, and Docker. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** and **`MIT`** OSS (`$0`); community-maintained project. |
| **Sales Motion & Adoption Loop** | Zero-config CLI adopted alongside `typos` and `git-cliff` in repo CI. |
| **Ecosystem, Partnerships & Moats** | Reusable `lychee-lib`, GitHub fragment parity (`#2153`), and fast caching. |
| **Retention, Expansion & Risks** | External bot shields create noise unless scheduled separately from PR merge gates. |

### Sharbh Counter-GTM Playbook

* **Offline-first in core:** Sharbh uses `srx-docgen` for deterministic local links and invokes `lychee` only for optional external sweeps (`ADR-0008`).
* **Zero SSRF exposure:** Isolate live HTTP runs from private networks and credentials.
* **Peer alignment:** Sits beside `typos`, `git-cliff`, and `dprint`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes lychee Effective Today

* Capable **`Apache-2.0`** and **`MIT`** async link checker (`4,254` stars, `266` forks, `lychee-v0.25.0`) splitting `lychee-lib` and `lychee-bin`, adding per-host status rules (`#2223`), `--cache-location` (`#2285`), GitHub anchor matching (`#2153`), `IGNORED` summaries (`#2243`), transient retries (`#2324`), and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External docs `Interop`:** Supplements offline `srx-docgen` link validation with scheduled `lychee` live-URL sweeps (`ADR-0008`).
* **Clean core boundary:** Never links async HTTP link-checking crates into `srxd`.
* **Peer alignment:** Sits beside `typos`, `git-cliff`, and `dprint`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Coupling synchronous PR merge gates directly to flaky third-party HTTP servers.
* Hiding skipped or ignored verification entries from summary logs (`#2243`).
* Running arbitrary outbound URL checks without private-network egress blocks.

---

## Primary Sources

* [lycheeverse/lychee Repository (Apache-2.0 / MIT)](https://github.com/lycheeverse/lychee)
* [lychee Documentation](https://lychee.cli.rs)
* [lychee `lychee-v0.25.0` Release Notes](https://github.com/lycheeverse/lychee/releases/tag/lychee-v0.25.0)

---

## Cross-References

* [typos Dossier](../typos/README.md)
* [git-cliff Dossier](../git-cliff/README.md)
* [release-plz Dossier](../release-plz/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 12)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
