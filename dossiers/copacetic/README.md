# Copacetic (Copa)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [project-copacetic/copacetic](https://github.com/project-copacetic/copacetic) | [project-copacetic.github.io/copacetic](https://project-copacetic.github.io/copacetic/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.27.5`, `aquasecurity/trivy v0.77.0`, `canonical/chisel-manifest v1.2.0`, `Masterminds/semver/v3 v3.5.0`, `charmbracelet/lipgloss v0.13.1`, `cenkalti/backoff/v4`) BuildKit-based CLI tool for directly patching container image vulnerabilities (`main.go`, `cmd/`, `pkg/`, `internal/`, `frontend.Dockerfile`, `ADOPTERS.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `SECURITY.md`, `SUPPORT.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Copacetic** (`project-copacetic/copacetic`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `project-copacetic/copacetic` | SPDX `Apache-2.0` | release `v0.16.0` | stars `1793` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `copa` CLI (`main.go`, `cmd/`) built on BuildKit for direct image patching. |
| **TUI** | None | Styled CLI output (`lipgloss`); no interactive terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Container-patching CLI; no bundled IDE extension. |
| **Web** | None | Docs hosted at `project-copacetic.github.io/copacetic/` (`website/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,793` stars, `144` forks, `15` open issues, and `35` open PRs on `project-copacetic/copacetic` (`main` branch, HEAD `1b9891ca14` committed `2026-12-22`, pushed `2026-12-28`).
* **Verified releases:** Latest **`v0.16.0`** (`2026-12-17`), after `v0.16.0-rc.1` (`2026-12-14`), `v0.15.1` (`2026-12-13`), and `v0.15.0` (`2026-09-04`).
* **Live Security Advisory (`1`, verified `2026-12-29` HTTP 200):** **`GHSA-3vcx-5jf6-h589`** (`medium`, published `2026-12-19`, affects `>= 0.8.0, <= 0.16.0-rc.1`, **patched in `0.16.0`**) — untrusted `BaseImage` label allows pulling and republishing another repository's image using Copa's credentials.
* **Security reporting note:** Ships **`SECURITY.md`**, `GOVERNANCE.md`, `SUPPORT.md`, and OpenSSF Best Practices / Scorecard badges.

---

## Core Concepts and Technical Mechanisms

* **Direct BuildKit image patching (`pkg/`, `frontend.Dockerfile`):** Applies OS and application-library security updates directly as a new layer on top of existing container images without running full Dockerfile rebuilds.
* **Scanner-driven remediation (`aquasecurity/trivy v0.77.0`):** Ingests vulnerability scan reports (such as Trivy JSON) to target only reported fixable packages.
* **Local OCI layout & BuildKit app-library patching (`v0.16.0`):** Patches images directly from an OCI layout directory on disk, patches application libraries during BuildKit builds, and verifies fixes separately per application.
* **Minimal image support (`v0.15.0`, `canonical/chisel-manifest`):** Supports Ubuntu Chiseled image patching, SLES 16, and experimental Helm chart-aware patching.
* **Hardened Go runtime (`v0.15.1` -> `v0.16.0`):** `v0.15.1` moved from Go `1.25.13` to `1.26.12` fixing stdlib CVEs (`GO-2026-6809`, `GO-2026-7037`..`7051`), and `main` tracks `go 1.27.5`.
* **Advisory fix (`GHSA-3vcx-5jf6-h589`, `v0.16.0`):** Closed the untrusted `BaseImage` label vulnerability that allowed credential confusion across registries when patching untrusted images.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Copacetic` strictly as an optional external container-patching **`Interop`** CLI pinned at **`>= v0.16.0`** (`ADR-0008`).

```mermaid
flowchart LR
    Scan["Trivy / Scanner JSON Report"] --> Copa["copa CLI (v0.16.0+)"]
    Img["OCI Layout / Registry Image"] --> Copa
    Copa -->|"BuildKit Layer Patch"| Patched["Patched Image + Verify"]
    Sharbh["Sharbh / srx-verify (Supply-Chain Interop)"] --> Copa
```

---

## Release Notes and Feature Evolution

* **`v0.16.0` (`2026-12-17`, pushed `2026-12-28`, `1,793` stars, `Apache-2.0`):** Added local OCI layout patching, BuildKit application-library patching with per-app fix verification, and patched **`GHSA-3vcx-5jf6-h589`**.
* **`v0.15.1` (`2026-12-13`):** Security patch upgrading Go to `1.26.12` (from `1.25.13`) to remediate `GO-2026-6809` (`crypto/x509`) and additional stdlib CVEs (`GO-2026-7037`, `7039`, `7049`, `7051`).
* **`v0.15.0` (`2026-09-04`):** Added Ubuntu Chiseled image patching, SLES 16 support, and experimental Helm chart-aware patching.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `copa` CLI subcommands (`cmd/`), BuildKit daemon connection/socket, Trivy/scanner JSON reports, and OCI layout directories on disk.
* **Minimum safe version:** Require **`v0.16.0+`** strictly so **`GHSA-3vcx-5jf6-h589`** is remediated.
* **Security scope:** Never run `copa < 0.16.0` with broad registry push credentials against untrusted images; pin `v0.16.0+` digests, verify patched images with a post-patch rescan, and follow `SECURITY.md`.
* **Keybindings:** None; non-interactive CLI.

---

## Developer Workflow Analysis

1. **Scan target image:** Generate a vulnerability report (for example via Trivy) against the image or local OCI layout.
2. **Patch directly with `v0.16.0+`:** Invoke `copa` against BuildKit using least-privilege registry credentials or local OCI layouts.
3. **Re-verify fixes:** Re-scan patched output and confirm per-application library verification passes.
4. **Archive receipts:** Record `v0.16.0+` digest, pre/post scan outputs, and SBOM updates inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,793` stars, `144` forks, `15` open issues, and `35` open PRs on `project-copacetic/copacetic` (`Apache-2.0`).
* **Patch wall time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Go CLI invoking external BuildKit).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisory (`1`, verified `2026-12-29` HTTP 200):** **`GHSA-3vcx-5jf6-h589`** (`medium`, `2026-12-19`, affects `>= 0.8.0, <= 0.16.0-rc.1`, **patched in `0.16.0`**) — untrusted `BaseImage` label lets a patched image pull and republish another repository's image using Copa's credentials.
* **Rapid stdlib remediation:** `v0.15.1` fixed multiple 2026 Go stdlib CVEs (`GO-2026-6809` et al.), and `main` tracks `go 1.27.5`.
* **Source-drift trade-off:** Patching binary images directly without rebuilding from source fixes OS/app CVEs quickly, but diverges from upstream Dockerfile lockfiles until the next full rebuild.
* **Governance strength:** Ships `SECURITY.md`, `GOVERNANCE.md`, `ADOPTERS.md`, and OpenSSF Scorecard badges.

---

## Architectural Trade-offs and Limitations

* **Direct image patching vs. full rebuild:** `copa` slashes mean-time-to-patch for unmaintained or slow-to-rebuild base images, but should complement rather than permanently replace deterministic source rebuilds.
* **BuildKit dependency:** Requires a reachable BuildKit daemon or local OCI layout workflow.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `1,793` stars, `go 1.27.5`. | `GHSA-3vcx-5jf6-h589` in `< 0.16.0`. |
| Local OCI layout + app-lib patch (`v0.16.0`). | Temporary drift from source lockfiles. |

| Opportunities | Threats |
| :--- | :--- |
| Rapid CVE triage on frozen prod images. | Broad registry creds abused by bad labels. |
| Ubuntu Chiseled + Helm-aware patching. | Skipping full rebuilds indefinitely. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Copacetic` strictly as an optional external container-patching **`Interop`** CLI gated to **`>= v0.16.0`** with scoped registry credentials (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Copacetic (`v0.16.0`) | Eraser (`v1.4.2`) | k8gb (`v1.1.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.5`) | Go (`go 1.26.0`) | Go (`go 1.27.5`) | Pure Rust (`srx-verify`) |
| Primary role | Direct image CVE patching | Node image cleanup | Global DNS load balance | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; reduces urgent rebuild labor while requiring BuildKit CI compute and post-patch signing/verification steps.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Patches critical OS and application-library CVEs across container fleets without waiting for every upstream app team to rebuild.
* **SRE / operator:** Uses local OCI layout patching (`v0.16.0`) to remediate frozen production images quickly and verify fixes per app.
* **Developer:** Tests BuildKit-based image remediation locally before rolling back or cutting a full dependency bump release.
* **Switching costs and lock-in:** Low — outputs standard OCI container images compatible with any registry or runtime; primary churn triggers are version drift from source builds and BuildKit CI constraints.

---

## STRIDE Threat Model

| Category | Risk in Copacetic (`v0.16.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Untrusted `BaseImage` label abuses creds | Enforce **`>= v0.16.0`** (`GHSA-3vcx-5jf6-h589` fix) |
| **Tampering** | Unsigned patched image layer | Re-sign patched OCI digests & attest in `srx-verify` |
| **Repudiation** | Unrecorded out-of-band binary patch | Store pre/post scan JSON & `copa` version |
| **Information Disclosure** | Registry token exposed via label pull | Use repo-scoped short-lived registry tokens |
| **Denial of Service** | Unbounded BuildKit cache growth | Run periodic BuildKit GC & disk quotas |
| **Elevation of Privilege** | Broad push perms across all repos | Scope push creds strictly to target repo |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `GHSA-3vcx-5jf6-h589` exploit | High | Medium | Cross-repo image pull/push | Version check `< 0.16.0` | Upgrade to `v0.16.0+` & scope creds |
| Broken app after OS patch | Medium | Medium | Runtime crash in patched image | Post-patch smoke test | Roll back digest & rebuild from source |
| Unrebuilt drift accumulation | Low | High | Diverged SBOM vs. source repo | Scheduled rebuild audit | Trigger full source rebuild pipeline |
| Failed BuildKit connection | Low | Low | Blocked CI patch job | CLI exit code | Verify BuildKit socket or use OCI layout |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform security, AppSec, and DevSecOps teams facing high container CVE SLAs. |
| **Positioning & Messaging** | Directly patch container image vulnerabilities with BuildKit without full rebuilds. |
| **Distribution & Acquisition Channels** | Distributed via `project-copacetic/copacetic` (`1,793` stars), GitHub Releases, and CNCF Sandbox channels. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-governed CNCF project. |
| **Sales Motion & Adoption Loop** | Pairs tightly with Trivy scans inside GitHub Actions and enterprise CI pipelines. |
| **Ecosystem, Partnerships & Moats** | Trivy integration, Ubuntu Chiseled support, and OpenSSF governance. |
| **Retention, Expansion & Risks** | Security advisories like `GHSA-3vcx-5jf6-h589` require tight version gating. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave BuildKit image patchers external.
* **Verified `Interop` receipts:** Block `< v0.16.0` (`GHSA-3vcx-5jf6-h589`) and archive patched OCI digests inside `srx-verify` (`ADR-0008`).
* **Least-privilege tokens:** Enforce single-repository scoped registry credentials on every patch job.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Copacetic Effective Today

* Offers an active **`Apache-2.0`** container-patching CLI (`v0.16.0`, `1,793` stars, `144` forks) with Go `1.27.5`, local OCI layout patching, BuildKit app-library patching, Ubuntu Chiseled support, `SECURITY.md`, and prompt fixing of **`GHSA-3vcx-5jf6-h589`**.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps BuildKit patching CLIs strictly out-of-process (`ADR-0008`).
* **Advisory-gated receipts:** Records **`>= v0.16.0`** requirement and post-patch attestations inside `srx-verify`.
* **Peer alignment:** Sits beside `eraser`, `trivy-operator`, and `kube-bench`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Trusting arbitrary image metadata labels (`BaseImage`) to steer authenticated pulls.
* Running unpinned `< v0.16.0` container patchers with multi-repository push tokens.
* Treating hot-patched images as permanent replacements for deterministic source rebuilds.

---

## Primary Sources

* [project-copacetic/copacetic Repository (Apache-2.0)](https://github.com/project-copacetic/copacetic)
* [Copacetic Documentation](https://project-copacetic.github.io/copacetic/)
* [Copacetic `v0.16.0` Release Notes](https://github.com/project-copacetic/copacetic/releases/tag/v0.16.0)
* [`GHSA-3vcx-5jf6-h589` Security Advisory](https://github.com/project-copacetic/copacetic/security/advisories/GHSA-3vcx-5jf6-h589)

---

## Cross-References

* [Eraser Dossier](../eraser/README.md)
* [Trivy Operator Dossier](../trivy-operator/README.md)
* [kube-bench Dossier](../kube-bench/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
