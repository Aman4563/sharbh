# Carvel kbld

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [carvel-dev/kbld](https://github.com/carvel-dev/kbld) *(`carvel.dev/kbld`, alias `vmware-tanzu/carvel-kbld`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** CLI building container images and resolving immutable SHA256 digests (`cmd/`, `pkg/`, `docs/`, `examples/`, `hack/`, `test/`, `tools/`, `vendor/`, `GOVERNANCE.md`, `MAINTAINERS.md`, `NOTICE`, `ROADMAP.md`, `SECURITY.md`, `code-header-template.txt`, `.goreleaser.yml`, `.golangci.yml`, `.wokeignore`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Carvel kbld** (`carvel-dev/kbld`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `carvel-dev/kbld` | SPDX `Apache-2.0` | release `v0.50.0` | stars `330` | pushed `2026-11-29` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `kbld` Go CLI (`cmd/`, `pkg/`) building images and rewriting Kubernetes manifests with immutable image digests. |
| **TUI** | None | Headless image-digest CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Pipeline CLI tool; no bundled IDE extension. |
| **Web** | None | Docs hosted at `carvel.dev/kbld` (`docs/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `330` stars, `56` forks, and `57` open issues on `carvel-dev/kbld` (`develop` branch).
* **Verified releases:** `v0.50.0` (`2026-11-16`), `v0.49.2` (`2026-09-29`), `v0.49.1` (`2026-06-17`), `v0.49.0` (`2026-06-11`), and `v0.48.1` (`2026-06-01`), pushed `2026-11-29`.
* **Verified org transfer:** Former `vmware-tanzu/carvel-kbld` redirects cleanly to `carvel-dev/kbld`.
* **Governance & security hygiene:** Root tracks `GOVERNANCE.md`, `MAINTAINERS.md`, `NOTICE`, `ROADMAP.md`, `SECURITY.md`, `code-header-template.txt`, `.goreleaser.yml`, `.golangci.yml`, `.wokeignore`, and `vendor/`.

---

## Core Concepts and Technical Mechanisms

* **Immutable digest resolution (`cmd/`, `pkg/`):** Reads rendered Kubernetes YAML, resolves mutable tags against OCI registries, and writes pinned SHA256 digests cleanly.
* **Lockfile generation (`examples/`):** Records resolved image digests and origin metadata for reproducible deployments across environments.
* **Vendored Go builds (`vendor/`):** Pins transitive dependencies inside the repository for deterministic offline compilation.
* **Steady Carvel pre-1.0 cadence (`v0.50.0`, `v0.49.2`, `v0.49.1`, `v0.49.0`, `v0.48.1`):** Five releases shipped across six months through November `2026`.
* **Neutral Carvel governance (`GOVERNANCE.md`, `MAINTAINERS.md`, `ROADMAP.md`, `NOTICE`):** Preserves open stewardship post-transfer from `vmware-tanzu`.
* **Release & lint hygiene (`.goreleaser.yml`, `.golangci.yml`, `.wokeignore`):** Automates static Go binaries and code quality checks.
* **Security reporting (`SECURITY.md`, `code-header-template.txt`):** Publishes root disclosure policy; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).
* **Org transfer continuity (`vmware-tanzu/carvel-kbld`):** Clean redirect preserves existing references.
* **Pipeline centerpiece across Carvel:** Sits directly between `ytt` / `vendir` rendering and `imgpkg` / `kapp` / `kapp-controller` delivery.
* **Complements `crane` & `ko`:** Resolves arbitrary Kubernetes YAML references whereas `ko` builds Go images and `crane` inspects raw registries.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Carvel kbld` strictly as an optional external digest-resolution **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Ren["ytt / vendir Manifests"] --> Kbld["kbld CLI (v0.50.0)"]
    Kbld --> Reg["OCI Registry (crane / ko)"]
    Kbld --> Out["Digest-Pinned YAML & Lockfile"]
    Out --> Del["imgpkg / kapp / kapp-controller"]
    Sharbh["Sharbh / srx-verify (Digest Interop)"] --> Kbld
```

---

## Release Notes and Feature Evolution

* **`v0.50.0` (`2026-11-16`, pushed `2026-11-29`, `330` stars, `Apache-2.0`):** Latest minor release after `v0.49.2` (`2026-09-29`), `v0.49.1` (`2026-06-17`), `v0.49.0` (`2026-06-11`), and `v0.48.1` (`2026-06-01`).
* **Milestone `v0.50.0`:** Steady Carvel cadence advancing immutable digest locking.
* **Recent November push:** Active maintenance landed `2026-11-29`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `examples/`, `docs/`, `vendor/`, `.goreleaser.yml`, and project `kbld` lockfile YAML.
* **Security scope:** Always commit and enforce digest lockfiles instead of mutable tags, scope registry pull/push tokens narrowly, pin `v0.50.0` binary SHA256 checksums, avoid executing untrusted image-build hooks in CI, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless CLI tool.

---

## Developer Workflow Analysis

1. **Pin `v0.50.0` binary:** Verify release SHA256 checksums before CI digest-locking steps.
2. **Resolve rendered YAML:** Pipe `ytt` output through `kbld` to replace tags with immutable SHA256 digests.
3. **Feed downstream bundle/deploy:** Pass locked manifests into `imgpkg`, `kapp`, or `kapp-controller`.
4. **Archive receipts:** Store lockfile digests and `v0.50.0` tags inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `330` stars, `56` forks, and `57` open issues on `carvel-dev/kbld` (`Apache-2.0`).
* **Digest resolution latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI process).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `carvel-dev/kbld`; follow `SECURITY.md` for private reporting.
* **Build-hook execution risk:** Configuring `kbld` to invoke external container builders executes repo-defined build steps unless disabled in read-only resolve runs.
* **Registry token scope:** Resolving private images across multiple repos requires scoped read-only credentials.
* **Small standalone footprint (`330` stars):** Most adoption sits inside existing Carvel pipelines.

---

## Architectural Trade-offs and Limitations

* **YAML-aware `kbld` vs. `crane`/`ko`:** Rewrites full Kubernetes manifest streams into digest-locked YAML automatically, narrower than `crane` for generic registry manipulation or `ko` for pure Go image builds.
* **Go CLI vs. pure Rust:** Lightweight static binary, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps image-resolution CLIs strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v0.50.0`, `vendor/`, zero CVEs. | Small `330`-star community outside Carvel. |
| `NOTICE`, `GOVERNANCE.md`, `SECURITY.md`. | Optional build hooks widen CI trust scope. |

| Opportunities | Threats |
| :--- | :--- |
| Completes Carvel suite (`ytt`, `vendir`, `imgpkg`, `kapp`). | `ko`/Helm digest plugins overlap narrow cases. |
| Enforces immutable SHA256 deploy hygiene. | Pre-1.0 version ceiling slows standalone growth. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Carvel kbld` strictly as an optional external digest-resolution **`Interop`** target beside `ytt`, `vendir`, `imgpkg`, `kapp`, `kapp-controller`, `crane`, and `ko` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | kbld (`v0.50.0`) | crane (`v0.22.1`) | ko | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI) | Go (CLI + SDK) | Go (CLI) | Pure Rust (`srx-verify`) |
| Primary role | Manifest digest lock | OCI registry ops | Go image build | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund OCI registry lookups and lockfile review overhead.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants every Kubernetes manifest tag resolved to immutable SHA256 digests before deploy (`v0.50.0`).
* **SRE / operator:** Wants reproducible rollback-safe releases locked inside Git via `kbld` lockfiles.
* **Developer:** Wants simple pipeable YAML resolution after `ytt` or Helm rendering without custom sed scripts.
* **Switching costs and lock-in:** Low — output remains standard Kubernetes YAML with pinned `@sha256:` image references.

---

## STRIDE Threat Model

| Category | Risk in kbld (`v0.50.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue registry swaps mutable tag | Resolve over TLS & lock SHA256 digests |
| **Tampering** | Untrusted config triggers build step | Disable arbitrary build hooks in CI resolve |
| **Repudiation** | Missing record of image digest set | Store lockfile hashes inside `srx-verify` |
| **Information Disclosure** | Broad registry token leaks repos | Scope read-only creds to target namespaces |
| **Denial of Service** | Registry rate limits fail bulk resolve | Reuse lockfiles & cache digest lookups |
| **Elevation of Privilege** | Privileged Docker daemon socket mount | Use daemonless registry resolution mode |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Mutable tag slips through | High | Medium | Unreproducible deployment | Lockfile/digest gate check | Re-run `kbld` & fail CI on tags |
| Registry rate-limit error | Low | Medium | Failed CI resolution | HTTP 429 error log | Reuse lockfile / auth mirror |
| Untrusted build hook run | High | Low | Compromised CI runner | Config review policy | Reject build blocks in resolve |
| Stale lockfile mismatch | Medium | Low | Wrong image deployed | Lockfile diff review | Regenerate & review PR diff |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform and GitOps teams enforcing immutable image digests across Kubernetes manifests. |
| **Positioning & Messaging** | Markets image building and immutable SHA256 digest resolution for Kubernetes (`carvel.dev/kbld`). |
| **Distribution & Acquisition Channels** | Distributed via `carvel-dev/kbld` (`330` stars), `.goreleaser.yml`, and Carvel docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); neutral Carvel community stewardship. |
| **Sales Motion & Adoption Loop** | Adopted naturally alongside `ytt`, `vendir`, `imgpkg`, `kapp`, and `kapp-controller`. |
| **Ecosystem, Partnerships & Moats** | `vendor/`, `GOVERNANCE.md`, `SECURITY.md`, zero CVEs, Unix-pipe composability. |
| **Retention, Expansion & Risks** | Niche standalone adoption outside the Carvel suite. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave digest CLIs external.
* **Digest-only `Interop`:** Record `kbld` lockfile hashes and `v0.50.0` pins inside `srx-verify` (`ADR-0008`).
* **Resolve-only CI mode:** Separate untrusted image builds from manifest digest locking.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Carvel kbld Effective Today

* Provides an **`Apache-2.0`** immutable image-digest resolver (`v0.50.0`, `330` stars, `56` forks, `57` issues) with `vendor/`, `NOTICE`, `GOVERNANCE.md`, `SECURITY.md`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go image-resolution CLIs strictly out-of-process (`ADR-0008`).
* **Lockfile receipts:** Tracks `v0.50.0` tags and resolved SHA256 digests inside `srx-verify`.
* **Peer alignment:** Sits beside `kapp`, `kapp-controller`, `imgpkg`, `vendir`, `ytt`, `crane`, and `ko` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Deploying Kubernetes manifests carrying floating mutable image tags instead of SHA256 digests.
* Executing untrusted repo-defined build commands inside read-only digest resolution jobs.
* Embedding Go Carvel CLIs inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [carvel-dev/kbld Repository (Apache-2.0)](https://github.com/carvel-dev/kbld)
* [Carvel kbld Docs](https://carvel.dev/kbld)
* [kbld `v0.50.0` Release Notes](https://github.com/carvel-dev/kbld/releases/tag/v0.50.0)
* [kbld `LICENSE` (Apache-2.0)](https://github.com/carvel-dev/kbld/blob/develop/LICENSE)
* [kbld `SECURITY.md`](https://github.com/carvel-dev/kbld/blob/develop/SECURITY.md)

---

## Cross-References

* [Carvel kapp Dossier](../kapp/README.md)
* [Carvel kapp-controller Dossier](../kapp-controller/README.md)
* [Carvel imgpkg Dossier](../imgpkg/README.md)
* [Carvel vendir Dossier](../vendir/README.md)
* [Carvel ytt Dossier](../ytt/README.md)
* [crane Dossier](../crane/README.md)
* [ko Dossier](../ko/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
