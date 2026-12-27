# crane (go-containerregistry)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [google/go-containerregistry](https://github.com/google/go-containerregistry)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** library and CLI suite (`crane`, `gcrane`, `krane`) for container registries (`cmd/`, `pkg/`, `internal/`, `images/`, `hack/`, `vendor/`, `go.mod`, `go.sum`, `cloudbuild.yaml`, `cloudbuild_v2.yaml`, `CONTRIBUTING.md`, `LICENSE`, `README.md`, `SECURITY.md`, `.codecov.yaml`, `.golangci.yaml`, `.goreleaser.yml`, `.ko/`, `.wokeignore`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **crane (go-containerregistry)** (`google/go-containerregistry`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `google/go-containerregistry` | SPDX `Apache-2.0` | release `v0.22.1` | stars `4,199` | pushed `2026-12-23` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `crane` and registry CLIs under `cmd/` for inspecting, copying, mutating, and pushing OCI images without a Docker daemon. |
| **TUI** | None | Headless OCI registry CLI and Go library only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Registry CLI/library; no bundled IDE extension. |
| **Web** | None | No web console; docs live in `README.md` and `cmd/` docs. |
| **Mobile** | None | OCI registry CLI and library only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `4,199` stars, `738` forks, and `85` open issues on `google/go-containerregistry` (`main` branch).
* **Verified releases:** `v0.22.1` (`2026-09-04`), `v0.22.0` (`2026-08-25`), `v0.21.9` (`2026-08-05`), `v0.21.8` (`2026-07-31`), and `v0.21.7` (`2026-06-17`), pushed `2026-12-23`.
* **Vendored Go dependencies:** Commits `vendor/` beside `go.mod` and `go.sum` for deterministic offline builds.
* **Security & release hygiene:** Root ships `SECURITY.md`, `CONTRIBUTING.md`, `LICENSE`, `.goreleaser.yml`, `.golangci.yaml`, `.ko/`, and `cloudbuild_v2.yaml`.

---

## Core Concepts and Technical Mechanisms

* **Daemonless OCI library & CLI (`cmd/`, `pkg/`, `internal/`):** Interacts directly with remote OCI registries over HTTP without requiring a running container daemon.
* **Wide Go ecosystem adoption (`4,199` stars, `738` forks):** Backbone library behind `ko`, build pipelines, and supply-chain tools.
* **Vendored builds (`vendor/`, `go.mod`, `go.sum`):** Enables reproducible air-gapped compilation with minimal external fetch risk.
* **Self-hosted `ko` config (`.ko/`, `images/`):** Builds minimal container images cleanly via Cloud Build (`cloudbuild.yaml`, `cloudbuild_v2.yaml`).
* **Frequent pre-1.0 patches (`v0.22.1`, `v0.22.0`, `v0.21.9`, `v0.21.8`, `v0.21.7`):** Five releases shipped across three months in mid-2026, with pushes continuing through `2026-12-23`.
* **Moderate backlog (`85` open issues):** Focused maintenance scope considering its large downstream dependency footprint.
* **Release automation (`.goreleaser.yml`, `.codecov.yaml`, `.golangci.yaml`):** Keeps Go lint rules, coverage, and binary releases automated.
* **Security reporting (`SECURITY.md`):** Publishes standalone root vulnerability disclosure instructions.
* **Credential helper boundary:** Reads local Docker/registry auth helpers when copying or mutating remote artifacts.
* **Distinct from `oras`:** Excels at container image manipulation and Go SDK embedding, whereas `oras` emphasizes arbitrary non-image OCI artifacts.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `crane (go-containerregistry)` strictly as an optional external OCI-registry **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CLI["crane CLI (v0.22.1)"] --> Lib["pkg/ & internal/ OCI Client"]
    Lib --> Reg["OCI Registry (Distribution / Zot)"]
    Vendor["vendor/ & .ko/"] --> CLI
    Peer["ORAS & Skopeo Workflows"] --> Reg
    Sharbh["Sharbh / srx-verify (OCI Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v0.22.1` (`2026-09-04`, pushed `2026-12-23`, `4,199` stars, `Apache-2.0`):** Latest patch after `v0.22.0` (`2026-08-25`), `v0.21.9` (`2026-08-05`), `v0.21.8` (`2026-07-31`), and `v0.21.7` (`2026-06-17`).
* **Active late-2026 pushes:** Commits landed through `2026-12-23` after a ~3.5-month release gap since `v0.22.1`.
* **Tight backlog (`85` open issues):** Stable foundational Go library for registry automation.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `go.mod`, `vendor/`, `.ko/`, `.goreleaser.yml`, and standard Docker registry config files.
* **Security scope:** Never store plaintext registry passwords inside local config files, scope CI copy/push tokens strictly to target repositories, pin `v0.22.1` binary checksums, verify image digests rather than mutable tags, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless CLI and Go library.

---

## Developer Workflow Analysis

1. **Pin `crane` `v0.22.1` binary:** Verify release SHA256 digests before use in CI pipelines.
2. **Copy/promote by digest:** Mirror verified container images across registries without mutable tag drift.
3. **Restrict auth scopes:** Pass ephemeral short-lived tokens for push operations rather than admin credentials.
4. **Archive receipts:** Record promoted image digests and `v0.22.1` tags inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `4,199` stars, `738` forks, and `85` open issues on `google/go-containerregistry` (`Apache-2.0`).
* **Image copy throughput & memory footprint:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI process).

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Registry auth helper blast radius:** Unscoped credentials let compromised CI jobs pull or overwrite unrelated registry repositories.
* **Mutable tag substitution:** Copying images by tag name instead of SHA256 digest opens TOCTOU supply-chain drift.
* **Pre-1.0 versioning (`v0.22.1`):** Downstream Go callers must pin module versions carefully during minor bumps.

---

## Architectural Trade-offs and Limitations

* **`crane` vs. `skopeo` / `oras`:** Best-in-class Go SDK and daemonless image manipulation (`4,199` stars), narrower for arbitrary non-image artifacts than `oras` (`v1.5.0`).
* **Go binary vs. pure Rust:** Lightweight static CLI without Docker daemon overhead, though external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps registry CLIs strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Standard **`Apache-2.0`** Go OCI toolkit (`4,199` stars). | Pre-`1.0` (`v0.22.1`) module versioning. |
| `vendor/`, `SECURITY.md`, `738` forks, daemonless. | Tag-based commands risk drift without digests. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs cleanly with `ORAS`, `Skopeo`, `Distribution`. | `ORAS` expands across generic OCI artifacts. |
| Reproducible `vendor/` aids air-gapped CI builds. | Scoped registry tokens stay easy to misconfigure. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `crane (go-containerregistry)` as an optional external OCI-registry **`Interop`** target beside `ORAS`, `Skopeo`, and `Distribution` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | crane (`v0.22.1`) | ORAS (`v1.5.0`) | Skopeo | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI + SDK) | Go (CLI) | Go (CLI) | Pure Rust (`srx-verify`) |
| Primary focus | Container image ops | Generic OCI artifacts | Multi-transport copy | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage registry auth tokens, digest pinning, and CI bandwidth.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants fast daemonless image promotion and inspection inside CI (`v0.22.1`).
* **SRE / operator:** Wants deterministic `vendor/` builds, digest-verified copies, and `SECURITY.md` coverage.
* **Developer:** Wants quick remote image layer checks without starting a local container daemon.
* **Switching costs and lock-in:** Very low — standard OCI distribution HTTP APIs shared with `ORAS` and `Skopeo`.

---

## STRIDE Threat Model

| Category | Risk in crane (`v0.22.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue registry serves substituted tag | Enforce TLS and immutable SHA256 digests |
| **Tampering** | Compromised CI token overwrites prod tag | Use immutable repos and short-lived tokens |
| **Repudiation** | Missing audit of image promotion | Record source/dest digests in `srx-verify` |
| **Information Disclosure** | Auth config leaks plaintext registry pass | Keep tokens outside child env / use helpers |
| **Denial of Service** | Unbounded layer pulls exhaust CI disk | Stream directly and apply mirror caches |
| **Elevation of Privilege** | Overbroad registry token hits all org repos | Scope tokens to single repository path |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Mutable tag overwritten | High | Medium | Wrong image deployed | Digest mismatch gate | Promote strictly by immutable digest |
| Expired CI registry token | Medium | Medium | Blocked image copy | CLI 401 error | Rotate short-lived OIDC token |
| Unpatched `v0.22.1` deps | Medium | Low | Local CLI vuln exposure | Binary SCA scan | Rebuild from updated `main` branch |
| Cross-arch manifest drop | Medium | Low | Runtime exec error | Multi-arch smoke test | Verify index digest after copy |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform, CI/CD, and cloud-native Go engineering teams working with OCI registries. |
| **Positioning & Messaging** | Markets a Go library and CLIs for container registries (`google/go-containerregistry`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`4,199` stars), Go modules, `.goreleaser.yml`, and Homebrew. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no hosted SaaS tier in repository metadata. |
| **Sales Motion & Adoption Loop** | Adopted virally through `ko`, CI copy jobs, and downstream Go tools. |
| **Ecosystem, Partnerships & Moats** | `4,199` stars, `738` forks, Google stewardship, `vendor/`, daemonless speed. |
| **Retention, Expansion & Risks** | `ORAS` captures broader non-image OCI artifact workflows. |

### Sharbh Counter-GTM Playbook

* **Zero local daemon requirement:** Matches Sharbh's lean local-first ethos without entering core binaries.
* **Clean optional `Interop`:** Record promoted SHA256 digests and `v0.22.1` tags inside `srx-verify` (`ADR-0008`).
* **Digest-first promotion:** Reject mutable tag copies in automated release pipelines.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes crane (go-containerregistry) Effective Today

* Provides the widely reused **`Apache-2.0`** Go OCI toolkit (`v0.22.1`, `4,199` stars, `738` forks, `85` issues) with `vendor/`, `SECURITY.md`, `.ko/`, and daemonless `cmd/` CLIs.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Invokes `crane` strictly out-of-process for OCI promotion (`ADR-0008`).
* **Provenance receipts:** Tracks source/target digests and `v0.22.1` tags inside `srx-verify`.
* **Peer alignment:** Sits beside `ORAS`, `Skopeo`, and `Distribution` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Promoting mutable image tags instead of immutable SHA256 digests.
* Storing plaintext registry passwords in shared developer config files.
* Embedding Go OCI libraries directly inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [google/go-containerregistry Repository (Apache-2.0)](https://github.com/google/go-containerregistry)
* [go-containerregistry `v0.22.1` Release Notes](https://github.com/google/go-containerregistry/releases/tag/v0.22.1)
* [go-containerregistry `LICENSE` (Apache-2.0)](https://github.com/google/go-containerregistry/blob/main/LICENSE)
* [go-containerregistry `SECURITY.md`](https://github.com/google/go-containerregistry/blob/main/SECURITY.md)

---

## Cross-References

* [ORAS Dossier](../oras/README.md)
* [Skopeo Dossier](../skopeo/README.md)
* [Distribution Dossier](../distribution/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
