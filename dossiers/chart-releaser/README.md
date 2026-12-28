# Chart Releaser

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [helm/chart-releaser](https://github.com/helm/chart-releaser)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Helm chart release CLI (`cr/`, `pkg/`, `doc/`, `magefile.go`, `Dockerfile`, `.goreleaser.yml`, `.golangci.yml`, `code-of-conduct.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Chart Releaser** (`helm/chart-releaser`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `helm/chart-releaser` | SPDX `Apache-2.0` | release `v1.10.1` | stars `783` | pushed `2026-12-27` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `cr` Go CLI (`cr/`, `pkg/`) packaging Helm charts and publishing GitHub Release indexes. |
| **TUI** | None | Non-interactive CI/release CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Chart publishing CLI; no bundled IDE extension. |
| **Web** | None | Generates static `index.yaml` files commonly served via GitHub Pages. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `783` stars, `136` forks, and `6` open issues on `helm/chart-releaser` (`main` branch).
* **Verified releases:** `v1.10.1` (`2026-10-31`), `v1.10.0` (`2026-10-31`), `v1.9.0` (`2026-10-27`), `v1.8.1` (`2025-06-02`), and `v1.8.0` (`2025-06-02`), pushed `2026-12-27`.
* **Build & governance files:** Ships `cr/`, `pkg/`, `doc/`, `magefile.go`, `Dockerfile`, `.goreleaser.yml`, `.golangci.yml`, and `code-of-conduct.md`.
* **Security reporting note:** **No root `SECURITY.md` observed and `securityPolicyUrl: null`**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **CLI commands (`cr/`, `pkg/`):** Implements `package`, `upload`, and `index` commands to turn Helm chart directories into GitHub Release artifacts.
* **GitHub Releases repository indexing:** Downloads release assets and updates a Helm `index.yaml` file hosted in a Pages branch.
* **Mage build targets (`magefile.go`):** Drives local build, test, and lint workflows in pure Go.
* **Release automation (`.goreleaser.yml`, `Dockerfile`):** Publishes cross-platform `cr` binaries and container images.
* **Static analysis (`.golangci.yml`):** Enforces Go linting standards across `cr/` and `pkg/`.
* **Documentation & governance (`doc/`, `code-of-conduct.md`):** Documents subcommand flags and Helm community conduct expectations.
* **Burst release cadence (`v1.10.1`, `v1.10.0`, `v1.9.0`):** Active October `2026` updates after `v1.8.1` (`2025-06-02`).
* **Minimal open backlog (`6` open issues across `783` stars):** Narrow, well-scoped CI utility.
* **Missing repo-local security pointer:** No root `SECURITY.md` observed and `securityPolicyUrl: null`.
* **Complements `helm`, `chart-testing`, & `helm-diff`:** Sits directly after `chart-testing` inside Helm chart CI pipelines.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Chart Releaser` strictly as an optional chart publishing **`Interop`** CLI (`ADR-0008`).

```mermaid
flowchart LR
    CT["chart-testing Validation"] --> CR["chart-releaser CLI (v1.10.1)"]
    CR --> GHR["GitHub Releases Artifacts"]
    CR --> Idx["Helm index.yaml (Pages)"]
    Helm["helm CLI"] --> Idx
    Sharbh["Sharbh / srx-verify (CI Interop)"] --> CR
```

---

## Release Notes and Feature Evolution

* **`v1.10.1` (`2026-10-31`, pushed `2026-12-27`, `783` stars, `Apache-2.0`):** Latest patch release after `v1.10.0` (`2026-10-31`), `v1.9.0` (`2026-10-27`), `v1.8.1` (`2025-06-02`), and `v1.8.0` (`2025-06-02`).
* **Late-`2026` updates:** Three releases landed in late October `2026`, with commits pushed `2026-12-27`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `cr` CLI flags, GitHub token environment configuration, and YAML config files documented under `doc/`.
* **Security scope:** Issue fine-grained least-privilege GitHub tokens scoped to release and Pages writes, pin `v1.10.1` binary checksums/digests, consider OCI registries for signed provenance, and note **no root `SECURITY.md` and `securityPolicyUrl: null`**.
* **Keybindings:** None; non-interactive CLI.

---

## Developer Workflow Analysis

1. **Validate charts:** Run `chart-testing` lint and install checks on pull requests.
2. **Package & upload (`v1.10.1`):** Publish versioned `.tgz` chart archives to GitHub Releases.
3. **Update `index.yaml`:** Regenerate the Pages index pointing to uploaded release archives.
4. **Archive receipts:** Store `v1.10.1` digests and published chart hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `783` stars, `136` forks, and `6` open issues on `helm/chart-releaser` (`Apache-2.0`).
* **Publish latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Go CI CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `helm/chart-releaser`.
* **No root `SECURITY.md` and `securityPolicyUrl: null`:** Missing repo-level disclosure pointer; follow parent `helm` org security policy.
* **GitHub write-token scope:** Automated CI runs hold tokens able to publish releases and rewrite `index.yaml`.
* **Mutable Pages index:** Git-branch `index.yaml` hosting lacks native OCI signature binding compared to OCI chart registries.

---

## Architectural Trade-offs and Limitations

* **GitHub Releases `chart-releaser` vs. OCI registries:** Free zero-infra hosting for open-source chart repos, trading OCI immutability and modern registry signatures.
* **Go CLI vs. pure Rust:** Official Helm ecosystem tool, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps Helm publishing CLIs out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v1.10.1`, zero advisories. | No root `SECURITY.md` & `securityPolicyUrl: null`. |
| `6` open issues, official `helm` org tool. | Write-token exposure & mutable `index.yaml`. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs smoothly with `chart-testing` & `helm`. | OCI registries replace `index.yaml` hosting. |
| Active pushes through `2026-12-27`. | GitHub API rate limits on large monorepos. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Chart Releaser` strictly as an optional external Helm CI **`Interop`** CLI with scoped tokens (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | chart-releaser (`v1.10.1`) | chart-testing | helm-diff | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI) | Go (CLI) | Go (Plugin) | Pure Rust (`srx-verify`) |
| Primary role | Release & index | Chart CI testing | Upgrade diffing | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage CI token scope and chart provenance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Automates public Helm chart publishing onto GitHub Releases (`v1.10.1`).
* **SRE / operator:** Consumes reproducible `index.yaml` feeds for downstream cluster deployments.
* **Developer:** Ships versioned chart changes without maintaining a separate artifact server.
* **Switching costs and lock-in:** Low — standard `.tgz` Helm charts and `index.yaml`.

---

## STRIDE Threat Model

| Category | Risk in chart-releaser (`v1.10.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged chart release asset | Sign chart archives & verify checksums |
| **Tampering** | Compromised CI mutates `index.yaml` | Protect Pages branch & require signed tags |
| **Repudiation** | Missing record of published chart | Log `v1.10.1` & chart digests in `srx-verify` |
| **Information Disclosure** | Over-scoped GitHub token leaked | Use ephemeral short-lived OIDC/fine-grained tokens |
| **Denial of Service** | GitHub API rate limit blocks index | Cache release metadata & run sequentially |
| **Elevation of Privilege** | PR workflow runs with release token | Separate read-only PR jobs from publish jobs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Leaked publish token | Critical | Low | Poisoned chart releases | Secret scanning alert | Revoke token & rotate releases |
| Stale/corrupt `index.yaml` | High | Low | Failed `helm repo update` | CI check failure | Rebuild index from immutable tags |
| Rate-limit failure | Low | Medium | Delayed release job | CI exit status | Re-run with backoff |
| Missing `SECURITY.md` | Low | Medium | Slow disclosure path | Policy audit | Escalate via `helm` org policy |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Open-source maintainers and platform teams hosting Helm charts on GitHub Pages. |
| **Positioning & Messaging** | Official Helm CLI turning GitHub repositories into self-hosted chart repositories. |
| **Distribution & Acquisition Channels** | Distributed via `helm/chart-releaser` (`783` stars), `.goreleaser.yml`, and GitHub Actions workflows. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF Helm ecosystem utility. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from teams running `helm` and `chart-testing`. |
| **Ecosystem, Partnerships & Moats** | Official Helm org, `6` open issues, zero advisories. |
| **Retention, Expansion & Risks** | Migration toward OCI Helm registries and missing repo-level `SECURITY.md`. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Helm CLIs external.
* **Verified publish `Interop`:** Record `v1.10.1` digests and chart hashes in `srx-verify` (`ADR-0008`).
* **Least-privilege CI:** Separate untrusted PR validation from release-publishing tokens.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Chart Releaser Effective Today

* Offers the official **`Apache-2.0`** Helm chart publishing CLI (`v1.10.1`, `783` stars, `136` forks, `6` issues) with `magefile.go`, active December `2026` pushes, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go chart publishing CLIs strictly out-of-process (`ADR-0008`).
* **Artifact receipts:** Tracks `v1.10.1` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `helm`, `chart-testing`, and `helm-diff`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Granting broad long-lived repository tokens to release automation.
* Omitting a root `SECURITY.md` or `securityPolicyUrl`.
* Embedding Go CI utilities inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [helm/chart-releaser Repository (Apache-2.0)](https://github.com/helm/chart-releaser)
* [chart-releaser `v1.10.1` Release Notes](https://github.com/helm/chart-releaser/releases/tag/v1.10.1)
* [chart-releaser `LICENSE` (Apache-2.0)](https://github.com/helm/chart-releaser/blob/main/LICENSE)

---

## Cross-References

* [Helm Dossier](../helm/README.md)
* [Chart Testing Dossier](../chart-testing/README.md)
* [Helm Diff Dossier](../helm-diff/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
