# ORAS

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [oras-project/oras](https://github.com/oras-project/oras) *(`oras.land`, alias `deislabs/oras`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** OCI registry client CLI managing arbitrary artifacts, images, and packages (`cmd/`, `internal/`, `docs/`, `scripts/`, `test/`, `go.mod`, `go.sum`, `Dockerfile`, `Makefile`, `KEYS`, `LICENSE`, `CODEOWNERS`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `MAINTAINERS.md`, `OWNERS.md`, `README.md`, `RELEASING.md`, `SECURITY.md`, `copyright.tmpl`, `snapcraft.yaml`, `.golangci.yml`, `.goreleaser.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **ORAS** (`oras-project/oras`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `oras-project/oras` | SPDX `Apache-2.0` | release `v1.5.0` | stars `2,545` | pushed `2026-12-27` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `oras` Go CLI (`cmd/`, `internal/`) pushing, pulling, discovering, and managing generic OCI artifacts. |
| **TUI** | None | Headless OCI artifact CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | CLI tool; no bundled IDE extension. |
| **Web** | None | Docs hosted at `oras.land` (`docs/`); no web console. |
| **Mobile** | None | OCI registry CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,545` stars, `340` forks, and `18` open issues on `oras-project/oras` (`main` branch).
* **Verified releases:** `v1.5.0` (`2026-12-16`), `v1.4.0` (`2026-11-17`), `v1.3.6` (`2026-10-24`), `v1.3.5` (`2026-10-19`), and `v1.3.4` (`2026-08-27`), pushed `2026-12-27`.
* **Verified org transfer:** Former `deislabs/oras` redirects cleanly to `oras-project/oras`.
* **Governance & signing hygiene:** Root tracks `KEYS`, `LICENSE`, `CODEOWNERS`, `MAINTAINERS.md`, `OWNERS.md`, `RELEASING.md`, `SECURITY.md`, and `copyright.tmpl`.

---

## Core Concepts and Technical Mechanisms

* **Generic OCI artifact client (`cmd/`, `internal/`):** Stores and fetches arbitrary files, Helm charts, SBOMs, signatures, and config bundles inside OCI registries beyond container images.
* **Post-1.0 GA momentum (`v1.5.0`, `v1.4.0`, `v1.3.6`, `v1.3.5`, `v1.3.4`):** Five tagged releases shipped within four months through December `2026`, with active pushes on `2026-12-27`.
* **Ultra-low backlog (`18` open issues across `2,545` stars):** Strong signal of disciplined spec alignment and tight triage.
* **Release signing keys (`KEYS`, `RELEASING.md`, `.goreleaser.yml`):** Publishes maintainer verification keys alongside automated release packaging.
* **Neutral CNCF stewardship (`MAINTAINERS.md`, `OWNERS.md`, `CODEOWNERS`, `CODE_OF_CONDUCT.md`):** Preserves open community governance post-transfer from `deislabs/oras`.
* **License template discipline (`copyright.tmpl`, `LICENSE`):** Keeps source headers cleanly aligned with **`Apache-2.0`**.
* **Linux Snap & container builds (`snapcraft.yaml`, `Dockerfile`, `Makefile`):** Offers multi-channel installation targets across developer and CI hosts.
* **Test & lint suite (`test/`, `.golangci.yml`, `go.mod`, `go.sum`):** Verifies artifact push/pull/discovery paths continuously.
* **Security reporting (`SECURITY.md`):** Documents clear root vulnerability disclosure procedures.
* **Complements `crane` & `imgpkg`:** Targets general OCI artifact standards while `crane` specializes in container images and `imgpkg` bundles Kubernetes configs.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `ORAS` strictly as an optional external OCI-artifact **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Files["SBOMs / Charts / Config Bundles"] --> ORAS["ORAS CLI (v1.5.0)"]
    ORAS --> Reg["OCI Registry (Zot / Distribution)"]
    Keys["KEYS & RELEASING.md"] --> ORAS
    Peer["crane & imgpkg"] --> Reg
    Sharbh["Sharbh / srx-verify (Artifact Interop)"] --> ORAS
```

---

## Release Notes and Feature Evolution

* **`v1.5.0` (`2026-12-16`, pushed `2026-12-27`, `2,545` stars, `Apache-2.0`):** Latest minor after `v1.4.0` (`2026-11-17`), `v1.3.6` (`2026-10-24`), `v1.3.5` (`2026-10-19`), and `v1.3.4` (`2026-08-27`).
* **Strong post-1.0 cadence:** Two consecutive monthly minor releases (`v1.4.0`, `v1.5.0`) closing `2026`.
* **Tiny open queue (`18` open issues):** Focused spec-compliant CLI keeps defect volume very low.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `go.mod`, `KEYS`, `.goreleaser.yml`, `snapcraft.yaml`, and standard OCI/Docker auth configs.
* **Security scope:** Verify `oras` release signatures against `KEYS`, pull artifacts strictly by SHA256 digest in automated pipelines, isolate untrusted pulled files before extraction, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless OCI artifact CLI.

---

## Developer Workflow Analysis

1. **Verify `v1.5.0` binary signature:** Check release artifact signatures against published `KEYS`.
2. **Push artifacts with immutable refs:** Record returned SHA256 digests alongside SBOMs or release assets.
3. **Pull into isolated paths:** Restrict extraction directories to prevent path-traversal surprises on untrusted artifacts.
4. **Archive receipts:** Store `v1.5.0` tags and artifact digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,545` stars, `340` forks, and `18` open issues on `oras-project/oras` (`Apache-2.0`).
* **Push/pull throughput & memory usage:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI process).

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Untrusted artifact extraction:** Pulling arbitrary external artifacts onto developer disks requires strict path and permission checks.
* **Registry credential exposure:** Broad auth tokens expose peer artifacts and images if a CI job is compromised.
* **Tag mutability:** Relying on tags rather than digests undermines reproducible supply-chain fetches.

---

## Architectural Trade-offs and Limitations

* **Generic `ORAS` vs. image-focused `crane`:** Best for arbitrary OCI artifacts and CNCF alignment (`v1.5.0`), whereas `crane` offers a richer Go image-manipulation SDK.
* **CLI client vs. embedded Rust OCI client:** Zero daemon overhead and broad registry compatibility, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps external registry CLIs strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF-aligned **`Apache-2.0`** OCI client (`v1.5.0`). | Tag pulls risk drift unless digest-pinned. |
| Only `18` issues, `KEYS`, `SECURITY.md`, rapid pace. | Auth helpers still risk broad token scope. |

| Opportunities | Threats |
| :--- | :--- |
| Standard transport for SBOMs, charts, Wasm. | `crane` and `imgpkg` overlap niche use cases. |
| Pairs directly with `Zot` and `Distribution`. | Untrusted artifact pulls risk local overwrite. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `ORAS` as an optional external OCI-artifact **`Interop`** target beside `crane`, `Zot`, and `imgpkg` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | ORAS (`v1.5.0`) | crane (`v0.22.1`) | imgpkg (`v0.49.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI) | Go (CLI + SDK) | Go (CLI) | Pure Rust (`srx-verify`) |
| Primary focus | Generic OCI artifacts | Container images | K8s config bundles | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage OCI registry storage, auth scoping, and signature verification.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants one standardized OCI CLI for charts, SBOMs, and release bundles (`v1.5.0`).
* **SRE / operator:** Wants signed binaries (`KEYS`), `SECURITY.md`, and ultra-low issue churn (`18` issues).
* **Developer:** Wants simple artifact push/pull workflows backed by existing container registries.
* **Switching costs and lock-in:** Very low — strictly implements open OCI distribution specifications.

---

## STRIDE Threat Model

| Category | Risk in ORAS (`v1.5.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Fake registry serves forged artifact | Verify TLS and artifact signatures |
| **Tampering** | Mutable tag swaps released bundle | Fetch strictly by immutable SHA256 digest |
| **Repudiation** | Missing record of pushed artifact digest | Log push digests inside `srx-verify` |
| **Information Disclosure** | Shared token exposes private artifacts | Scope short-lived CI auth tokens tightly |
| **Denial of Service** | Large artifact pull fills runner disk | Enforce size limits & isolated scratch dir |
| **Elevation of Privilege** | Unsafe extraction overwrites local files | Pull into restricted empty target dir |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unverified artifact pull | High | Medium | Poisoned bundle on disk | Digest/sig verify gate | Reject artifact and alert CI |
| Mutable tag drift | High | Medium | Non-reproducible build | Digest check mismatch | Switch references to SHA256 digests |
| Expired registry token | Medium | Medium | Blocked release upload | CLI 401 error | Rotate ephemeral OIDC credential |
| Disk exhaustion on pull | Low | Low | Failed CI step | Runner disk alert | Clean scratch dir & set quotas |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform, supply-chain security, and DevOps teams storing non-image artifacts in OCI registries. |
| **Positioning & Messaging** | Markets an OCI registry client managing artifacts, images, and packages (`oras.land`). |
| **Distribution & Acquisition Channels** | Distributed via `oras-project/oras` (`2,545` stars), Snap, Homebrew, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); neutral CNCF ecosystem tool. |
| **Sales Motion & Adoption Loop** | Adopted directly alongside `Zot`, `Harbor`, Helm OCI charts, and SBOM tools. |
| **Ecosystem, Partnerships & Moats** | `2,545` stars, `18` issues, `KEYS`, GA `v1.5.0`, rapid monthly velocity. |
| **Retention, Expansion & Risks** | Language-native OCI SDKs can bypass the standalone CLI for automated apps. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime lock-in:** Keep Sharbh core pure Rust while calling `oras` optionally out-of-process.
* **Clean artifact `Interop`:** Record signed `v1.5.0` tags and pulled SHA256 digests inside `srx-verify` (`ADR-0008`).
* **Digest-only fetches:** Block unverified tag pulls inside automated workflows.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes ORAS Effective Today

* Delivers a GA **`Apache-2.0`** OCI artifact client (`v1.5.0`, `2,545` stars, `340` forks, `18` issues) with `KEYS`, `RELEASING.md`, `SECURITY.md`, `snapcraft.yaml`, and active `2026-12-27` pushes.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Invokes `oras` strictly out-of-process for OCI artifacts (`ADR-0008`).
* **Supply-chain receipts:** Tracks `KEYS` verification and immutable digests inside `srx-verify`.
* **Peer alignment:** Sits beside `crane`, `Zot`, and `imgpkg` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Pulling mutable artifact tags without digest or signature validation.
* Extracting untrusted remote artifacts directly into privileged workspace roots.
* Embedding Go OCI CLIs inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [oras-project/oras Repository (Apache-2.0)](https://github.com/oras-project/oras)
* [ORAS Official Site](https://oras.land)
* [ORAS `v1.5.0` Release Notes](https://github.com/oras-project/oras/releases/tag/v1.5.0)
* [ORAS `LICENSE` (Apache-2.0)](https://github.com/oras-project/oras/blob/main/LICENSE)
* [ORAS `SECURITY.md`](https://github.com/oras-project/oras/blob/main/SECURITY.md)

---

## Cross-References

* [crane Dossier](../crane/README.md)
* [Zot Dossier](../zot/README.md)
* [imgpkg Dossier](../imgpkg/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
