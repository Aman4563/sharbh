# Carvel imgpkg

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [carvel-dev/imgpkg](https://github.com/carvel-dev/imgpkg) *(`carvel.dev/imgpkg`, alias `vmware-tanzu/carvel-imgpkg`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** CLI storing application configuration bundles in OCI registries (`cmd/`, `pkg/`, `docs/`, `examples/`, `hack/`, `test/`, `vendor/`, `go.mod`, `go.sum`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `LICENSE`, `MAINTAINERS.md`, `NOTICE`, `README.md`, `ROADMAP.md`, `SECURITY.md`, `code-header-template.txt`, `.golangci.yml`, `.goreleaser.yml`, `.wokeignore`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Carvel imgpkg** (`carvel-dev/imgpkg`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `carvel-dev/imgpkg` | SPDX `Apache-2.0` | release `v0.49.2` | stars `283` | pushed `2026-12-19` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `imgpkg` Go CLI (`cmd/`, `pkg/`) pushing, pulling, locking, and copying OCI configuration bundles. |
| **TUI** | None | Headless OCI bundle CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Bundle CLI tool; no bundled IDE extension. |
| **Web** | None | Docs hosted at `carvel.dev/imgpkg` (`docs/`). |
| **Mobile** | None | Air-gap OCI bundle CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `283` stars, `75` forks, and `58` open issues on `carvel-dev/imgpkg` (`develop` branch).
* **Verified releases:** `v0.49.2` (`2026-11-16`), `v0.49.0` (`2026-10-13`), `v0.48.3` (`2026-10-08`), `v0.48.2` (`2026-09-24`), and `v0.48.1` (`2026-06-01`), pushed `2026-12-19`.
* **Verified org transfer:** Former `vmware-tanzu/carvel-imgpkg` redirects cleanly to `carvel-dev/imgpkg`.
* **Governance & security hygiene:** Root tracks `GOVERNANCE.md`, `LICENSE`, `MAINTAINERS.md`, `NOTICE`, `ROADMAP.md`, `SECURITY.md`, `.goreleaser.yml`, and `vendor/`.

---

## Core Concepts and Technical Mechanisms

* **Relocatable OCI config bundles (`cmd/`, `pkg/`, `examples/`):** Packages Kubernetes manifests and referenced image digests together inside standard OCI registries so air-gapped mirrors stay complete.
* **Vendored Go builds (`vendor/`, `go.mod`, `go.sum`):** Pins dependencies inside the repository for deterministic offline builds.
* **Consistent pre-1.0 cadence (`v0.49.2`, `v0.49.0`, `v0.48.3`, `v0.48.2`, `v0.48.1`):** Five releases shipped across six months through November `2026`, with commits continuing through `2026-12-19`.
* **Neutral Carvel governance (`GOVERNANCE.md`, `MAINTAINERS.md`, `ROADMAP.md`, `NOTICE`):** Preserves open stewardship post-transfer from `vmware-tanzu`.
* **Release & lint hygiene (`.goreleaser.yml`, `.golangci.yml`, `.wokeignore`):** Keeps static Go binaries and lint checks automated.
* **Compact open backlog (`58` open issues across `283` stars):** Manageable queue focused on bundle lock and copy reliability.
* **Security reporting (`SECURITY.md`, `code-header-template.txt`):** Publishes root disclosure guidance and **`Apache-2.0`** headers.
* **Integration with `kapp-controller`:** Serves as the immutable OCI bundle transport beneath `kapp-controller` deployments.
* **Complements `ORAS` & `crane`:** Specializes in tracking nested image-digest lockfiles inside config bundles rather than raw single files or single images.
* **Registry auth boundary:** Needs scoped pull/push tokens when copying multi-image bundles across registries or tar archives.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Carvel imgpkg` strictly as an optional external OCI-bundle **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Cfg["K8s Manifests & Image Locks"] --> Img["imgpkg CLI (v0.49.2)"]
    Img --> Reg["OCI Registry / Air-Gap Tar"]
    Reg --> KC["kapp-controller (v0.61.2)"]
    Peers["ORAS & crane Tooling"] --> Reg
    Sharbh["Sharbh / srx-verify (Bundle Interop)"] --> Img
```

---

## Release Notes and Feature Evolution

* **`v0.49.2` (`2026-11-16`, pushed `2026-12-19`, `283` stars, `Apache-2.0`):** Latest patch after `v0.49.0` (`2026-10-13`), `v0.48.3` (`2026-10-08`), `v0.48.2` (`2026-09-24`), and `v0.48.1` (`2026-06-01`).
* **Steady pre-1.0 reliability:** Monthly patch and minor cadence heading toward `v0.50`.
* **Fresh December maintenance:** Active pushes landed on `2026-12-19`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `examples/`, `docs/`, `vendor/`, `.goreleaser.yml`, and standard Docker registry auth files.
* **Security scope:** Always verify copied bundle SHA256 digests, scope CI registry copy tokens tightly to target repositories, extract untrusted bundles only inside isolated empty directories, pin `v0.49.2` checksums, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless OCI bundle CLI.

---

## Developer Workflow Analysis

1. **Pin `v0.49.2` binary:** Verify release SHA256 checksums before use in air-gap CI.
2. **Generate locked bundle:** Freeze referenced image tags into immutable SHA256 digests before push.
3. **Copy cleanly to target registry:** Mirror the full bundle and nested images atomically.
4. **Archive receipts:** Store final bundle digest and `v0.49.2` tag inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `283` stars, `75` forks, and `58` open issues on `carvel-dev/imgpkg` (`Apache-2.0`).
* **Bundle copy throughput & tar size:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI process).

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Broad registry token scope:** Mirroring multi-image bundles encourages wide push credentials unless scoped carefully.
* **Untrusted bundle extraction:** Pulling external bundles onto developer machines requires clean isolated destination paths.
* **Smaller community footprint (`283` stars):** Fewer external guides and integrations than `ORAS` or `crane`.

---

## Architectural Trade-offs and Limitations

* **Image-aware `imgpkg` vs. generic `ORAS`:** Tracks nested container-image references automatically for air-gap relocation, narrower outside Kubernetes config workflows than `ORAS` (`v1.5.0`).
* **Go CLI vs. pure Rust:** Lightweight static binary, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps bundle CLIs strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Purpose-built **`Apache-2.0`** air-gap bundler (`v0.49.2`). | Small `283`-star community ecosystem. |
| `vendor/`, `NOTICE`, `SECURITY.md`, Carvel fit. | Multi-image copy encourages broad tokens. |

| Opportunities | Threats |
| :--- | :--- |
| Simplifies immutable air-gapped K8s delivery. | `ORAS` expands generic OCI artifact support. |
| Pairs directly with `kapp-controller` & `crane`. | Cloud mirrors reduce manual tar relocation. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Carvel imgpkg` as an optional external OCI-bundle **`Interop`** target beside `kapp-controller`, `ORAS`, and `crane` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | imgpkg (`v0.49.2`) | ORAS (`v1.5.0`) | crane (`v0.22.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI) | Go (CLI) | Go (CLI + SDK) | Pure Rust (`srx-verify`) |
| Primary focus | K8s config bundles | Generic OCI artifacts | Container images | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund OCI registry storage, air-gap transfer bandwidth, and auth hygiene.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants atomic, digest-locked relocation of Kubernetes config bundles and images (`v0.49.2`).
* **SRE / operator:** Wants reproducible air-gapped mirroring (`vendor/`, `SECURITY.md`) with zero missing image refs.
* **Developer:** Wants simple bundle pushes alongside chart/template repos without custom copy scripts.
* **Switching costs and lock-in:** Low — bundles remain standard OCI artifacts readable by generic registry clients.

---

## STRIDE Threat Model

| Category | Risk in imgpkg (`v0.49.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue mirror swaps nested image | Verify TLS and bundle SHA256 digests |
| **Tampering** | Mutable tag alters bundle contents | Lock and copy strictly by immutable digest |
| **Repudiation** | Missing record of mirrored bundle | Log bundle digests inside `srx-verify` |
| **Information Disclosure** | Broad copy token leaks private repos | Scope tokens to destination mirror paths |
| **Denial of Service** | Large multi-image tar fills CI disk | Enforce runner quotas & stream copies |
| **Elevation of Privilege** | Unsafe pull overwrites local files | Pull strictly into empty scratch directory |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Incomplete air-gap mirror | High | Medium | Pods fail `ImagePullBackOff` | Pre-import digest check | Re-run copy with full lockfile |
| Broad registry token leak | High | Low | Tampered mirror repos | Registry audit alert | Rotate creds & verify signed digests |
| Mutable tag drift | High | Medium | Unreproducible deploy | Digest check mismatch | Switch bundle refs to SHA256 |
| Runner disk exhaustion | Low | Medium | Failed tar export | Disk usage alert | Increase scratch volume or stream |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform and SRE teams running air-gapped or regulated Kubernetes delivery. |
| **Positioning & Messaging** | Markets storing application configuration files in Docker/OCI registries (`carvel.dev/imgpkg`). |
| **Distribution & Acquisition Channels** | Distributed via `carvel-dev/imgpkg` (`283` stars), `.goreleaser.yml`, and Carvel docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); neutral Carvel community stewardship. |
| **Sales Motion & Adoption Loop** | Adopted naturally inside `kapp-controller` and enterprise offline-install pipelines. |
| **Ecosystem, Partnerships & Moats** | `vendor/`, nested image lockfiles, `GOVERNANCE.md`, `SECURITY.md`. |
| **Retention, Expansion & Risks** | `ORAS` and broader OCI artifact tooling compete for generic bundling. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and invoke `imgpkg` only when needed.
* **Clean bundle `Interop`:** Record immutable bundle digests and `v0.49.2` tags inside `srx-verify` (`ADR-0008`).
* **Digest-only mirrors:** Reject mutable tag copies inside automated air-gap pipelines.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Carvel imgpkg Effective Today

* Provides an air-gap-ready **`Apache-2.0`** OCI config-bundle CLI (`v0.49.2`, `283` stars, `75` forks, `58` issues) with `vendor/`, `NOTICE`, `GOVERNANCE.md`, `SECURITY.md`, and nested digest locks.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Leaves OCI bundle mirroring strictly out-of-process (`ADR-0008`).
* **Relocation receipts:** Tracks bundle SHA256 digests and `v0.49.2` tags inside `srx-verify`.
* **Peer alignment:** Sits beside `kapp-controller`, `ORAS`, and `crane` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Copying unpinned mutable bundle tags into air-gapped registries.
* Sharing wide org-level push tokens across unrelated mirror jobs.
* Embedding Go OCI CLIs inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [carvel-dev/imgpkg Repository (Apache-2.0)](https://github.com/carvel-dev/imgpkg)
* [Carvel imgpkg Docs](https://carvel.dev/imgpkg)
* [imgpkg `v0.49.2` Release Notes](https://github.com/carvel-dev/imgpkg/releases/tag/v0.49.2)
* [imgpkg `LICENSE` (Apache-2.0)](https://github.com/carvel-dev/imgpkg/blob/develop/LICENSE)
* [imgpkg `SECURITY.md`](https://github.com/carvel-dev/imgpkg/blob/develop/SECURITY.md)

---

## Cross-References

* [Carvel kapp-controller Dossier](../kapp-controller/README.md)
* [ORAS Dossier](../oras/README.md)
* [crane Dossier](../crane/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
