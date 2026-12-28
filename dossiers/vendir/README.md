# Carvel vendir

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [carvel-dev/vendir](https://github.com/carvel-dev/vendir) *(`carvel.dev/vendir`, alias `vmware-tanzu/carvel-vendir`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** CLI declaring and syncing external directory dependencies (`cmd/`, `pkg/`, `docs/`, `examples/`, `hack/`, `test/`, `vendor/`, `GOVERNANCE.md`, `MAINTAINERS.md`, `NOTICE`, `ROADMAP.md`, `SECURITY.md`, `.goreleaser.yml`, `.golangci.yml`, `.wokeignore`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Carvel vendir** (`carvel-dev/vendir`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `carvel-dev/vendir` | SPDX `Apache-2.0` | release `v0.47.0` | stars `420` | pushed `2026-12-19` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `vendir` Go CLI (`cmd/`, `pkg/`) syncing declared external Git, Helm, OCI, and HTTP directories into lockfiles. |
| **TUI** | None | Headless dependency-sync CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Declarative sync CLI; no bundled IDE extension. |
| **Web** | None | Docs hosted at `carvel.dev/vendir` (`docs/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `420` stars, `82` forks, and `52` open issues on `carvel-dev/vendir` (`develop` branch).
* **Verified releases:** `v0.47.0` (`2026-11-16`), `v0.46.3` (`2026-10-19`), `v0.46.2` (`2026-09-08`), `v0.46.1` (`2026-08-25`), and `v0.46.0` (`2026-06-10`), pushed `2026-12-19`.
* **Verified org transfer:** Former `vmware-tanzu/carvel-vendir` redirects cleanly to `carvel-dev/vendir`.
* **Governance & security hygiene:** Root tracks `GOVERNANCE.md`, `MAINTAINERS.md`, `NOTICE`, `ROADMAP.md`, `SECURITY.md`, `.goreleaser.yml`, `.golangci.yml`, `.wokeignore`, and `vendor/`.

---

## Core Concepts and Technical Mechanisms

* **Declarative directory vendoring (`cmd/`, `pkg/`, `examples/`):** Conforms local folder trees to declared external sources with deterministic lockfile pins.
* **Vendored Go builds (`vendor/`):** Pins transitive dependencies inside the repository for reproducible offline compilation.
* **Consistent pre-1.0 cadence (`v0.47.0`, `v0.46.3`, `v0.46.2`, `v0.46.1`, `v0.46.0`):** Five releases shipped across six months through November `2026`, with commits continuing through `2026-12-19`.
* **Neutral Carvel governance (`GOVERNANCE.md`, `MAINTAINERS.md`, `ROADMAP.md`, `NOTICE`):** Preserves open stewardship post-transfer from `vmware-tanzu`.
* **Release & lint automation (`.goreleaser.yml`, `.golangci.yml`, `.wokeignore`):** Keeps static Go builds and repo checks automated.
* **Compact open backlog (`52` open issues across `420` stars):** Manageable queue focused on sync stability and source handling.
* **Security reporting (`SECURITY.md`):** Publishes root disclosure policy; `0` published GitHub Security Advisories as of `2026-12-28`.
* **Pairs with `ytt`, `imgpkg`, and `kapp-controller`:** Vendors upstream manifests and templates locally before templating or OCI bundling.
* **Org transfer continuity (`vmware-tanzu/carvel-vendir`):** Clean redirect keeps older documentation links functional.
* **Supply-chain fetch boundary:** Pulls external repositories and archives onto disk, so lockfile verification and clean destination directories matter.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Carvel vendir` strictly as an optional external manifest-sync **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Src["Upstream Git / Helm / OCI Sources"] --> Ven["vendir CLI (v0.47.0)"]
    Ven --> Lock["Vendored Dir & Lockfile"]
    Lock --> Ytt["ytt / imgpkg Tooling"]
    Ytt --> KC["kapp-controller"]
    Sharbh["Sharbh / srx-verify (Sync Interop)"] --> Ven
```

---

## Release Notes and Feature Evolution

* **`v0.47.0` (`2026-11-16`, pushed `2026-12-19`, `420` stars, `Apache-2.0`):** Latest minor release after `v0.46.3` (`2026-10-19`), `v0.46.2` (`2026-09-08`), `v0.46.1` (`2026-08-25`), and `v0.46.0` (`2026-06-10`).
* **Steady Carvel cadence:** Monthly patch and minor progress toward `v0.50`.
* **Fresh December maintenance:** Active pushes landed on `2026-12-19`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `examples/`, `docs/`, `vendor/`, `.goreleaser.yml`, and project `vendir.yml` / `vendir.lock.yml` manifests.
* **Security scope:** Always commit and verify locked checksums, isolate synced output paths inside dedicated subdirectories, scope fetch credentials strictly to required repos, pin `v0.47.0` release checksums, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless directory-sync CLI.

---

## Developer Workflow Analysis

1. **Pin `v0.47.0` binary:** Verify release SHA256 checksums before CI or local sync runs.
2. **Sync into locked folder:** Fetch external manifests into dedicated vendored directories with immutable lockfile pins.
3. **Feed downstream tools:** Pass synced trees into `ytt`, `imgpkg`, or `kapp-controller` pipelines.
4. **Archive receipts:** Store lockfile digests and `v0.47.0` tags inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `420` stars, `82` forks, and `52` open issues on `carvel-dev/vendir` (`Apache-2.0`).
* **Sync throughput & disk overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI process).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `carvel-dev/vendir`; follow `SECURITY.md` for private reporting.
* **Supply-chain fetch risk:** Pulling unpinned upstream refs lets compromised repos inject modified manifests into Git history.
* **Directory overwrite risk:** Misconfigured output paths can wipe unrelated local files during sync.
* **Pre-1.0 CLI niche:** Smaller standalone audience (`420` stars) outside Carvel ecosystems.

---

## Architectural Trade-offs and Limitations

* **Declarative `vendir` vs. Git submodules:** Supports mixed Git, Helm, OCI, and HTTP sources inside one lockfile, trading away native Git submodule tooling.
* **Go CLI vs. pure Rust:** Lightweight static binary, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps manifest-sync CLIs strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`** declarative sync CLI (`v0.47.0`). | Niche `420`-star audience outside Carvel. |
| `vendor/`, `NOTICE`, `SECURITY.md`, zero CVEs. | Misconfigured sync paths overwrite files. |

| Opportunities | Threats |
| :--- | :--- |
| Replaces brittle Git submodules cleanly. | OCI-native GitOps (`imgpkg`, Flux) reduces vendoring. |
| Integrates tightly with `ytt` and `kapp-controller`. | Pre-1.0 version ceiling slows some adopters. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Carvel vendir` strictly as an optional external manifest-sync **`Interop`** target beside `ytt`, `imgpkg`, and `kapp-controller` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | vendir (`v0.47.0`) | imgpkg | ytt | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI) | Go (CLI) | Go (CLI) | Pure Rust (`srx-verify`) |
| Primary role | Directory vendoring | OCI config bundles | YAML templating | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund repository storage for vendored trees and lockfile review overhead.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants reproducible, lockfile-pinned external manifest trees before templating (`ytt`, `v0.47.0`).
* **SRE / operator:** Wants auditable vendored diffs inside Git without fragile submodule workflows.
* **Developer:** Wants one CLI command to refresh external configs cleanly inside repository subdirectories.
* **Switching costs and lock-in:** Low — output remains plain directories tracked in Git with zero proprietary runtime dependency.

---

## STRIDE Threat Model

| Category | Risk in vendir (`v0.47.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue upstream replaces branch ref | Lock commits & digests in `vendir.lock.yml` |
| **Tampering** | Unreviewed synced diff alters manifests | Require PR review on vendored changes |
| **Repudiation** | Missing record of synced source digest | Archive lockfile hashes in `srx-verify` |
| **Information Disclosure** | Overbroad fetch token leaks private repos | Scope tokens read-only to target repos |
| **Denial of Service** | Large upstream archive fills CI disk | Restrict `includePaths` and runner quotas |
| **Elevation of Privilege** | Unsafe target path overwrites repo files | Scope output strictly to dedicated subdirs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpinned upstream drift | High | Medium | Unexpected manifest edits | Lockfile diff check | Pin commit SHA / digest |
| Destructive target path | High | Low | Deleted local files | Git status / path guard | Restore via Git & fix path |
| Stale fetch credential | Low | Medium | Failed CI sync | CI exit code alert | Rotate read-only token |
| Bloated vendored repo | Low | Medium | Slow clones | Repo size check | Narrow `includePaths` filter |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform and GitOps teams consolidating external YAML, Helm, and OCI configs in Git. |
| **Positioning & Messaging** | Markets declarative directory conformance to external sources (`carvel.dev/vendir`). |
| **Distribution & Acquisition Channels** | Distributed via `carvel-dev/vendir` (`420` stars), `.goreleaser.yml`, and Carvel docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); neutral Carvel community stewardship. |
| **Sales Motion & Adoption Loop** | Adopted naturally alongside `ytt`, `imgpkg`, and `kapp-controller`. |
| **Ecosystem, Partnerships & Moats** | `vendor/`, `GOVERNANCE.md`, `SECURITY.md`, zero CVEs, multi-source lockfiles. |
| **Retention, Expansion & Risks** | OCI-native delivery and Git submodule conventions compete for simple setups. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and call `vendir` only when needed.
* **Lockfile-only `Interop`:** Record lockfile digests and `v0.47.0` tags inside `srx-verify` (`ADR-0008`).
* **Diff review discipline:** Treat every vendored directory refresh as a reviewed supply-chain update.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Carvel vendir Effective Today

* Provides an **`Apache-2.0`** declarative directory-sync CLI (`v0.47.0`, `420` stars, `82` forks, `52` issues) with `vendor/`, `NOTICE`, `GOVERNANCE.md`, `SECURITY.md`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps external manifest-sync CLIs strictly out-of-process (`ADR-0008`).
* **Audit receipts:** Tracks `v0.47.0` tags and lockfile digests inside `srx-verify`.
* **Peer alignment:** Sits beside `ytt`, `imgpkg`, and `kapp-controller` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Syncing unpinned mutable branches into trusted deployment repositories.
* Granting write-capable credentials to read-only manifest sync jobs.
* Embedding Go Carvel CLIs inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [carvel-dev/vendir Repository (Apache-2.0)](https://github.com/carvel-dev/vendir)
* [Carvel vendir Docs](https://carvel.dev/vendir)
* [vendir `v0.47.0` Release Notes](https://github.com/carvel-dev/vendir/releases/tag/v0.47.0)
* [vendir `LICENSE` (Apache-2.0)](https://github.com/carvel-dev/vendir/blob/develop/LICENSE)
* [vendir `SECURITY.md`](https://github.com/carvel-dev/vendir/blob/develop/SECURITY.md)

---

## Cross-References

* [Carvel ytt Dossier](../ytt/README.md)
* [Carvel imgpkg Dossier](../imgpkg/README.md)
* [Carvel kapp-controller Dossier](../kapp-controller/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
