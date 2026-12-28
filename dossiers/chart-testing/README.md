# chart-testing (ct)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [helm/chart-testing](https://github.com/helm/chart-testing)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CLI linting and testing Helm charts in CI (`ct/`, `pkg/`, `doc/`, `etc/`, `examples/`, `Dockerfile`, `build.sh`, `e2e-kind.sh`, `setup.sh`, `.goreleaser.yml`, `.golangci.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **chart-testing** (`helm/chart-testing`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `helm/chart-testing` | SPDX `Apache-2.0` | release `v3.15.0` | stars `1,648` | pushed `2026-12-24` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `ct` Go CLI (`ct/`, `pkg/`) linting, installing, and testing changed Helm charts in CI. |
| **TUI** | None | Headless CI CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Helm CI CLI; no bundled IDE extension. |
| **Web** | None | Docs maintained under `doc/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,648` stars, `260` forks, and `2` open issues on `helm/chart-testing` (`main` branch).
* **Verified releases:** `v3.15.0` (`2026-10-06`), `v3.14.0` (`2025-10-08`), `v3.13.0` (`2025-06-02`), `v3.12.0` (`2025-01-13`), and `v3.11.0` (`2024-04-27`), pushed `2026-12-24`.
* **CI & container hygiene:** Ships `Dockerfile`, `e2e-kind.sh`, `build.sh`, `setup.sh`, `etc/`, `examples/`, `.goreleaser.yml`, and `.golangci.yml`.
* **Security reporting note:** **No root `SECURITY.md` observed and `securityPolicyUrl: null`**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Change-aware chart linting & testing (`ct/`, `pkg/`):** Detects modified Helm charts via Git diff, runs lint checks, and executes ephemeral install/test cycles inside Kubernetes.
* **Ephemeral `kind` test harness (`e2e-kind.sh`):** Validates chart installation flows cleanly against local disposable `kind` clusters.
* **Packaged CI container (`Dockerfile`, `etc/`, `examples/`):** Bundles `ct` and supporting config presets for reproducible CI jobs.
* **Annual/semi-annual cadence (`v3.15.0`, `v3.14.0`, `v3.13.0`, `v3.12.0`, `v3.11.0`):** Steady mature release rhythm with commits pushed `2026-12-24`.
* **Ultra-low issue queue (`2` open issues across `1,648` stars):** Clean focused scope backed by `260` forks under the `helm` org.
* **Release automation (`.goreleaser.yml`, `.golangci.yml`, `build.sh`, `setup.sh`):** Keeps static Go binaries and lint verification reproducible.
* **Missing repo-local security pointer:** No root `SECURITY.md` observed and `securityPolicyUrl: null` on `helm/chart-testing`; escalate via parent Helm org security channels.
* **Helm ecosystem synergy (`helm`, `helm-diff`, `kind`):** Complements `helm` authoring and `helm-diff` previews with automated install/upgrade CI verification.
* **Untrusted PR chart execution:** Running `ct install` on external pull requests deploys attacker-supplied templates and container images into CI test clusters.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `chart-testing` strictly as an optional external Helm-CI **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    PR["Changed Helm Charts (Git Diff)"] --> CT["ct CLI (v3.15.0)"]
    CT --> Lint["Lint & Schema Checks"]
    CT --> Kind["Ephemeral kind Cluster Install"]
    Peers["helm & helm-diff"] --> PR
    Sharbh["Sharbh / srx-verify (Helm CI Interop)"] --> CT
```

---

## Release Notes and Feature Evolution

* **`v3.15.0` (`2026-10-06`, pushed `2026-12-24`, `1,648` stars, `Apache-2.0`):** Latest minor release after `v3.14.0` (`2025-10-08`), `v3.13.0` (`2025-06-02`), `v3.12.0` (`2025-01-13`), and `v3.11.0` (`2024-04-27`).
* **Stable `v3.x` utility:** Low churn focused on maintaining CI compatibility with modern Helm and Kubernetes releases.
* **Fresh December commits:** Pushes landed on `2026-12-24`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `etc/`, `examples/`, `doc/`, `Dockerfile`, and `.goreleaser.yml`.
* **Security scope:** Never run `ct install` for untrusted forked PRs against shared clusters or secret-bearing CI runners; restrict install tests to disposable `kind` clusters, pin `v3.15.0` digests, and note **no root `SECURITY.md` and `securityPolicyUrl: null`**.
* **Keybindings:** None; headless CI CLI tool.

---

## Developer Workflow Analysis

1. **Pin verified binary/image (`v3.15.0`):** Check release SHA256 digests inside CI templates.
2. **Lint changed charts:** Run `ct lint` before creating any ephemeral cluster resources.
3. **Test in disposable `kind`:** Execute `ct install` strictly inside isolated `kind` clusters with zero production credentials.
4. **Archive receipts:** Store `v3.15.0` tags and test pass logs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,648` stars, `260` forks, and `2` open issues on `helm/chart-testing` (`Apache-2.0`).
* **CI install/test runtime:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI tool).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `helm/chart-testing`.
* **No root `SECURITY.md` and `securityPolicyUrl: null`:** Relies on parent Helm organization security guidance rather than a repo-local file.
* **Forked-PR execution risk:** Chart install tests run arbitrary Helm hooks and pod images, so CI isolation is mandatory.
* **External dependency bundling:** Container images bundle companion tools whose own CVE cadence needs periodic rebuilds.

---

## Architectural Trade-offs and Limitations

* **`chart-testing` vs. ad-hoc shell CI:** Standardizes changed-chart detection, linting, and install/upgrade checks cleanly (`ct/`, `pkg/`), adding one extra wrapper tool over raw `helm` commands.
* **Go CLI vs. pure Rust:** Official Helm ecosystem tool, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps Helm CI CLIs strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v3.15.0`, `2` issues, zero CVEs. | No root `SECURITY.md` & `securityPolicyUrl: null`. |
| Official `helm` org CI standard (`e2e-kind.sh`). | PR installs run untrusted chart hooks/images. |

| Opportunities | Threats |
| :--- | :--- |
| Integrates cleanly with `kind` & `helm-diff`. | Custom CI workflows replace thin CLI wrappers. |
| Saves CI time via Git-diff changed-chart runs. | Bundled tool images drift without rebuilds. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `chart-testing` strictly as an optional external Helm-CI **`Interop`** target running against disposable `kind` clusters (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | chart-testing (`v3.15.0`) | helm | helm-diff (`v3.15.16`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI) | Go (CLI) | Go (CLI plugin) | Pure Rust (`srx-verify`) |
| Primary role | Chart CI lint & test | Package manager | Pre-upgrade diff | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund ephemeral `kind` CI runners and container rebuild checks.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized CI lint and install validation for multi-chart monorepos (`v3.15.0`).
* **SRE / operator:** Wants broken chart upgrades caught inside disposable `kind` clusters before production rollout.
* **Developer:** Wants fast feedback solely on charts modified inside the current pull request.
* **Switching costs and lock-in:** Low — wraps standard `helm` charts and plain YAML config files.

---

## STRIDE Threat Model

| Category | Risk in chart-testing (`v3.15.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered `ct` binary in CI | Pin `v3.15.0` SHA256 release digests |
| **Tampering** | Forked PR modifies CI config rules | Lock CI `etc/` config outside PR diffs |
| **Repudiation** | Missing record of CI chart checks | Archive `v3.15.0` pass logs in `srx-verify` |
| **Information Disclosure** | Chart test leaks CI runner secrets | Zero prod creds inside ephemeral `kind` |
| **Denial of Service** | Stuck chart hook hangs CI runner | Set explicit install/test timeouts |
| **Elevation of Privilege** | Privileged test pod escapes node | Isolate `kind` inside ephemeral VM runners |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Untrusted PR hook in shared cluster | Critical | Low | Cluster/secret compromise | Runner policy review | Restrict `ct install` to `kind` |
| Stale bundled CI image CVEs | Medium | Medium | Runner image exposure | Container scan alert | Rebuild/pin updated image |
| Missing repo `SECURITY.md` | Low | Medium | Delayed vuln contact | Policy audit check | Route via Helm org security |
| Timeout during chart install | Low | Medium | Red CI check | Timeout log | Inspect pod events & tune chart |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Helm chart maintainers, platform teams, and OSS projects testing charts in CI. |
| **Positioning & Messaging** | Official Helm CLI tool for linting and testing Helm charts across pull requests. |
| **Distribution & Acquisition Channels** | Distributed via `helm/chart-testing` (`1,648` stars), `Dockerfile`, and GitHub Actions. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF Helm org stewardship. |
| **Sales Motion & Adoption Loop** | Adopted naturally when teams publish multi-chart Helm repositories. |
| **Ecosystem, Partnerships & Moats** | `2` open issues, `e2e-kind.sh`, official `helm` org backing, zero CVEs. |
| **Retention, Expansion & Risks** | Lack of root `SECURITY.md` and narrow CI wrapper scope bound standalone growth. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Helm CI CLIs external.
* **Ephemeral-only `Interop`:** Record `v3.15.0` pins and test logs inside `srx-verify` (`ADR-0008`).
* **Zero-secret `kind` runners:** Ban chart install tests against shared or secret-bearing clusters.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes chart-testing Effective Today

* Provides the official **`Apache-2.0`** Helm chart CI CLI (`v3.15.0`, `1,648` stars, `260` forks, `2` issues) with `e2e-kind.sh`, `.goreleaser.yml`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go Helm CI CLIs strictly out-of-process (`ADR-0008`).
* **Check receipts:** Tracks `v3.15.0` tags and lint/install outcomes inside `srx-verify`.
* **Peer alignment:** Sits beside `helm`, `helm-diff`, and `kind` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Executing `ct install` on untrusted forked PRs inside shared or credentialed clusters.
* Omitting a repo-local `SECURITY.md` or `securityPolicyUrl` on official CI tooling.
* Embedding Go Helm CI wrappers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [helm/chart-testing Repository (Apache-2.0)](https://github.com/helm/chart-testing)
* [chart-testing `v3.15.0` Release Notes](https://github.com/helm/chart-testing/releases/tag/v3.15.0)
* [chart-testing `e2e-kind.sh`](https://github.com/helm/chart-testing/blob/main/e2e-kind.sh)
* [chart-testing `LICENSE` (Apache-2.0)](https://github.com/helm/chart-testing/blob/main/LICENSE)

---

## Cross-References

* [Helm Dossier](../helm/README.md)
* [helm-diff Dossier](../helm-diff/README.md)
* [kind Dossier](../kind/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
