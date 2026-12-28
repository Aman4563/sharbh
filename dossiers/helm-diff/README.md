# helm-diff

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [databus23/helm-diff](https://github.com/databus23/helm-diff)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Helm plugin previewing release diffs (`cmd/`, `diff/`, `manifest/`, `scripts/`, `testdata/`, `main.go`, `main_test.go`, `plugin.yaml`, `install-binary.sh`, `install-binary.ps1`, `Dockerfile.release`, `.goreleaser.yml`, `.golangci.yaml`, `staticcheck.conf`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **helm-diff** (`databus23/helm-diff`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `databus23/helm-diff` | SPDX `Apache-2.0` | release `v3.15.16` | stars `3,537` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `helm diff` plugin (`plugin.yaml`, `cmd/`, `main.go`) showing unified diffs between deployed and proposed Helm releases. |
| **TUI** | None | Headless CLI plugin output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Helm CLI plugin; no bundled IDE extension. |
| **Web** | None | No web dashboard. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,537` stars, `347` forks, and `40` open issues on `databus23/helm-diff` (`master` branch).
* **Verified releases:** `v3.15.16` (`2026-12-04`), `v3.15.15` (`2026-09-26`), `v3.15.14` (`2026-09-25`), `v3.15.13` (`2026-09-11`), and `v3.15.12` (`2026-08-30`), pushed `2026-12-28`.
* **Packaging hygiene:** Ships `plugin.yaml`, `install-binary.sh`, `install-binary.ps1`, `Dockerfile.release`, `.goreleaser.yml`, `.golangci.yaml`, and `staticcheck.conf`.
* **Security reporting note:** **No root `SECURITY.md` observed and `securityPolicyUrl: null`**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Pre-upgrade release diffing (`cmd/`, `diff/`, `manifest/`):** Compares live Kubernetes Helm release manifests against proposed chart renders before mutating clusters.
* **Helm plugin contract (`plugin.yaml`, `main.go`):** Integrates directly under `helm diff` and serves as a foundational dependency beneath `helmfile`.
* **Cross-platform binary installers (`install-binary.sh`, `install-binary.ps1`, `Dockerfile.release`):** Automates plugin installation across Unix, Windows, and container CI environments.
* **Rapid patch cadence (`v3.15.16`, `v3.15.15`, `v3.15.14`, `v3.15.13`, `v3.15.12`):** Five releases shipped across four months through December `2026`, with commits pushed `2026-12-28`.
* **Static analysis discipline (`.golangci.yaml`, `staticcheck.conf`, `main_test.go`):** Runs Go linters and fixture tests (`testdata/`).
* **Compact open backlog (`40` open issues across `3,537` stars):** Steady community maintenance backed by `347` forks.
* **Missing security metadata:** Neither root `SECURITY.md` nor GitHub `securityPolicyUrl` is present on the personal-namespace repo (`databus23/helm-diff`).
* **Secret-diff exposure risk:** Diffing Kubernetes `Secret` objects can print sensitive values straight into CI logs unless masked or suppressed.
* **Complements `helm`, `helmfile`, & `chart-testing`:** Provides human-readable change review between `helm` renders and `helmfile` applies alongside CI `chart-testing`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `helm-diff` strictly as an optional external Helm-diff **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Chart["Helm Chart & Values"] --> Diff["helm-diff Plugin (v3.15.16)"]
    Live["Live Cluster Release State"] --> Diff
    Diff --> Out["Colorized / Masked Manifest Diff"]
    HF["helmfile Orchestrator"] --> Diff
    CT["chart-testing CI"] --> Chart
    Sharbh["Sharbh / srx-verify (Helm Diff Interop)"] --> Diff
```

---

## Release Notes and Feature Evolution

* **`v3.15.16` (`2026-12-04`, pushed `2026-12-28`, `3,537` stars, `Apache-2.0`):** Latest patch after `v3.15.15` (`2026-09-26`), `v3.15.14` (`2026-09-25`), `v3.15.13` (`2026-09-11`), and `v3.15.12` (`2026-08-30`).
* **Active maintenance:** Frequent `v3.15.x` patches keeping pace with Helm updates and edge cases.
* **Same-day repository activity:** Pushes landed on `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `plugin.yaml`, `install-binary.sh`, `install-binary.ps1`, `.goreleaser.yml`, and standard `helm` plugin directories.
* **Security scope:** Always suppress or redact Kubernetes `Secret` values in CI diff output, pin `v3.15.16` release SHA256 checksums instead of unverified installer fetches, note **no root `SECURITY.md` and `securityPolicyUrl: null`**, and scope kubeconfig read permissions for dry-run diffs.
* **Keybindings:** None; headless Helm CLI plugin.

---

## Developer Workflow Analysis

1. **Pin verified plugin (`v3.15.16`):** Download checksummed release binaries rather than unpinned `install-binary.sh` fetches.
2. **Suppress secret output:** Configure diff runs to mask Kubernetes `Secret` payloads before printing to CI logs.
3. **Preview before apply:** Inspect `helm diff` output inside `helmfile` or PR reviews before applying releases.
4. **Archive receipts:** Store redacted diff hashes and `v3.15.16` tags inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,537` stars, `347` forks, and `40` open issues on `databus23/helm-diff` (`Apache-2.0`).
* **Diff render latency on large charts:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI plugin).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `databus23/helm-diff`.
* **No root `SECURITY.md` and `securityPolicyUrl: null`:** Personal repo lacks a formal disclosure policy pointer.
* **CI secret-leak footgun:** Default diffing of changed `Secret` resources exposes plaintext or base64 credentials in pull-request comments and build logs.
* **Installer script trust:** Running `install-binary.sh` / `install-binary.ps1` dynamically pulls binaries during plugin install unless pre-pinned.

---

## Architectural Trade-offs and Limitations

* **Client plugin `helm-diff` vs. GitOps UIs:** Instant local and CI diffing with zero cluster controller footprint, lacking continuous drift reconciliation.
* **Go CLI plugin vs. pure Rust:** Tightly coupled to Helm's plugin runtime (`plugin.yaml`), kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps Helm plugins strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `3,537` stars, zero CVEs. | No root `SECURITY.md` & `securityPolicyUrl: null`. |
| De facto `helmfile` diff backbone (`v3.15.16`). | Secret-diff leak risk in CI logs. |

| Opportunities | Threats |
| :--- | :--- |
| Safer Helm upgrades across CI and `helmfile`. | GitOps UIs (`argocd`) show diffs natively. |
| Active `v3.15.x` maintenance cadence. | Single-owner namespace raises bus-factor risk. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `helm-diff` strictly as an optional external Helm-diff **`Interop`** target with mandatory secret masking (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | helm-diff (`v3.15.16`) | helm | helmfile | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI plugin) | Go (CLI) | Go (CLI) | Pure Rust (`srx-verify`) |
| Primary role | Pre-upgrade diff | Package manager | Declarative Helm | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund pinned plugin distribution and CI secret-redaction controls.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants clear manifest diffs across multi-chart `helmfile` PRs before applying changes (`v3.15.16`).
* **SRE / operator:** Wants secret-masked preview output before approving production Helm upgrades.
* **Developer:** Wants immediate terminal feedback on which Kubernetes fields a values edit changes.
* **Switching costs and lock-in:** Low — read-only plugin sitting cleanly atop standard Helm charts.

---

## STRIDE Threat Model

| Category | Risk in helm-diff (`v3.15.16`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered release fetched by installer | Pin `v3.15.16` SHA256 checksums offline |
| **Tampering** | Chart hook mutates local workspace | Disable untrusted plugins & dry-run diffs |
| **Repudiation** | Missing record of reviewed diff | Save redacted diff hash in `srx-verify` |
| **Information Disclosure** | `Secret` values printed into PR logs | Enable secret suppression & log redaction |
| **Denial of Service** | Massive release diff hangs CI job | Limit scope to changed releases |
| **Elevation of Privilege** | Over-privileged kubeconfig for diffs | Use read-only kubeconfig contexts |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Plaintext `Secret` in CI log | High | Medium | Credential exposure | Secret-scanner CI alert | Rotate secrets & mask diffs |
| Installer fetch outage | Low | Medium | Broken CI plugin setup | Plugin install exit code | Cache pinned binary in runner |
| Missing `SECURITY.md` | Low | Medium | Unclear vuln contact | Repo policy audit | Watch releases & pin hashes |
| Helm version incompatibility | Medium | Low | Failed diff render | Plugin CLI error | Match `v3.15.x` with Helm |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform teams, SREs, and developers managing Kubernetes apps via `helm` and `helmfile`. |
| **Positioning & Messaging** | Markets a Helm plugin that previews cluster changes before running upgrades. |
| **Distribution & Acquisition Channels** | Distributed via `databus23/helm-diff` (`3,537` stars), `plugin.yaml`, and `helmfile` docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); independent open-source project. |
| **Sales Motion & Adoption Loop** | Installed automatically by `helmfile` users and Helm CI templates. |
| **Ecosystem, Partnerships & Moats** | `3,537` stars, `347` forks, fast `v3.15.x` patch cadence, `staticcheck.conf`. |
| **Retention, Expansion & Risks** | Personal-namespace bus factor and missing `SECURITY.md` warrant pinning discipline. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Helm plugins external.
* **Redacted `Interop`:** Store masked diff hashes and `v3.15.16` pins inside `srx-verify` (`ADR-0008`).
* **Checksum-pinned install:** Block unverified dynamic installer scripts in CI pipelines.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes helm-diff Effective Today

* Provides the standard **`Apache-2.0`** Helm release-diff plugin (`v3.15.16`, `3,537` stars, `347` forks, `40` issues) with active December `2026` commits, `staticcheck.conf`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go Helm plugins strictly out-of-process (`ADR-0008`).
* **Diff receipts:** Tracks `v3.15.16` pins and redacted diff hashes inside `srx-verify`.
* **Peer alignment:** Sits beside `helm`, `helmfile`, and `chart-testing` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Printing unmasked Kubernetes `Secret` payloads straight into shared CI logs or PR comments.
* Relying on personal repositories without a root `SECURITY.md` or `securityPolicyUrl`.
* Embedding Go Helm plugins inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [databus23/helm-diff Repository (Apache-2.0)](https://github.com/databus23/helm-diff)
* [helm-diff `v3.15.16` Release Notes](https://github.com/databus23/helm-diff/releases/tag/v3.15.16)
* [helm-diff `plugin.yaml`](https://github.com/databus23/helm-diff/blob/master/plugin.yaml)
* [helm-diff `LICENSE` (Apache-2.0)](https://github.com/databus23/helm-diff/blob/master/LICENSE)

---

## Cross-References

* [Helm Dossier](../helm/README.md)
* [Helmfile Dossier](../helmfile/README.md)
* [chart-testing Dossier](../chart-testing/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
