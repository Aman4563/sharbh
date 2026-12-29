# SOCI Snapshotter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [awslabs/soci-snapshotter](https://github.com/awslabs/soci-snapshotter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.8`, `github.com/containerd/containerd/v2 v2.3.8`, `opencontainers/image-spec v1.1.1`, `runtime-spec v1.3.0`, `go-digest v1.0.0`, `google.golang.org/grpc v1.86.0`, `k8s.io/api v0.36.3`, `k8s.io/client-go v0.36.3`, `prometheus/client_golang v1.25.0`) Seekable OCI lazy-loading snapshotter for `containerd` (`cmd/`, `config/`, `docs/`, `internal/`, `Dockerfile`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SOCI Snapshotter** (`awslabs/soci-snapshotter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `awslabs/soci-snapshotter` | SPDX `Apache-2.0` | release `v0.16.1` | stars `800` | pushed `2026-12-29` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `soci-snapshotter-grpc` daemon and `soci` index CLI (`cmd/`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Docs under `docs/`; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `800` stars, `106` forks, `142` open issues, and `27` open PRs on `awslabs/soci-snapshotter` (`main` branch, HEAD `41691060b2` committed `2026-12-22`, pushed `2026-12-29`).
* **Verified releases:** Latest **`v0.16.1`** (`2026-09-30`, compiled with `glibc 2.34`), after `v0.16.0` (`2026-09-21`), `v0.15.0` (`2026-07-30`), and `v0.14.1` (`2026-06-12`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; note **no root `SECURITY.md`** is present.
* **Peer relationship:** Direct AWS Seekable OCI peer to [stargz-snapshotter](../stargz-snapshotter/README.md) (`containerd/stargz-snapshotter`).

---

## Core Concepts and Technical Mechanisms

* **Seekable OCI sidecar indices (`cmd/`, `internal/`):** Stores lazy-pull index metadata separately as OCI artifacts so existing container images do not need to be rebuilt or re-tagged.
* **`containerd` v2 snapshotter plugin (`github.com/containerd/containerd/v2 v2.3.8`):** Serves FUSE-backed on-demand container layer mounts over `google.golang.org/grpc v1.86.0` proxy snapshotter RPCs.
* **OCI spec compliance (`opencontainers/image-spec v1.1.1`, `runtime-spec v1.3.0`, `go-digest v1.0.0`):** Preserves immutable image digests and references standard OCI index artifacts.
* **Kubernetes API integration (`k8s.io/api v0.36.3`, `k8s.io/client-go v0.36.3`):** Supports node CRI pull authentication and cluster configuration integration.
* **High-load race crash fix (`v0.16.1`, `#2101`):** Fixed a daemon crash caused by a race condition under heavy concurrent image-pull load.
* **`glibc 2.34` binary baseline (`v0.16.1`):** Official release binaries compile against `glibc 2.34`, setting the minimum Linux host ABI floor.
* **Operational metrics (`prometheus/client_golang v1.25.0`):** Exports lazy-pull latency, cache hit, and background fetch metrics for SRE alerting.
* **Configuration & deployment (`config/`, `docs/`, `Dockerfile`):** Ships sample daemon TOML/YAML configs, operational guides, and container build files on `go 1.26.8`.
* **No image rebuild required:** Differentiates from `estargz` conversion by attaching standalone SOCI indices alongside untouched upstream images.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `soci-snapshotter` strictly as an optional external `containerd` lazy-pull **`Interop`** daemon pinned at **`>= v0.16.1`** (`ADR-0008`).

```mermaid
flowchart LR
    CRI["containerd v2.3.8 / CRI"] --> SOCI["soci-snapshotter (v0.16.1+)"]
    Idx["SOCI Index Artifact (OCI)"] --> SOCI
    SOCI -->|"Range Fetch (No Rebuild)"| Reg["OCI Registry"]
    Sharbh["Sharbh / srx-verify (CRI Interop)"] --> SOCI
```

---

## Release Notes and Feature Evolution

* **`v0.16.1` (`2026-09-30`, `main` `41691060b2`, pushed `2026-12-29`, `800` stars, `Apache-2.0`):** Fixed daemon crash in race condition under heavy image pull load (`#2101`); binaries compiled using `glibc 2.34`.
* **`v0.16.0` (`2026-09-21`):** Minor feature release immediately preceding the `#2101` race fix.
* **`v0.15.0` (`2026-07-30`) & `v0.14.1` (`2026-06-12`):** Earlier `v0.14`/`v0.15` releases along the `containerd v2` track.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Daemon config files (`config/`), `containerd` proxy-snapshotter plugin block, and `soci` CLI flags (`cmd/`).
* **Minimum recommended version:** Pin **`>= v0.16.1`** to include the heavy-load race crash fix (`#2101`), verifying host compatibility with `glibc 2.34`.
* **Trust scope:** Lazy-loading indices and cached blobs share node-level FUSE state; verify index/image digests (`go-digest v1.0.0`) and scope registry credentials strictly.
* **Keybindings:** None; system daemon and CLI.

---

## Developer Workflow Analysis

1. **Generate SOCI index:** Run `soci` CLI (`cmd/`) to publish a separate Seekable OCI index referencing an untouched container image digest.
2. **Deploy daemon:** Install **`v0.16.1+`** on Linux hosts meeting `glibc 2.34` alongside `containerd v2.3.8`.
3. **Observe pull metrics:** Scrape `prometheus/client_golang v1.25.0` endpoints for lazy-fetch errors and cache efficiency.
4. **Archive audit receipts:** Record daemon digest, index digest, and `v0.16.1+` baseline inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `800` stars, `106` forks, `142` open issues, and `27` open PRs on `awslabs/soci-snapshotter` (`Apache-2.0`).
* **Cold-start speedup:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (node-level Go FUSE daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `awslabs/soci-snapshotter`.
* **Concurrency crash lesson (`#2101`):** Heavy concurrent pull load triggered a daemon crash before `v0.16.1`.
* **Missing root `SECURITY.md`:** Relies on AWS org disclosure conventions rather than a root `SECURITY.md`.
* **Shared cache risk profile:** Even with zero published CVEs here, peer `stargz-snapshotter` (`CVE-2026-77395`) demonstrates why multi-tenant FUSE snapshot caches require strict isolation and digest verification.

---

## Architectural Trade-offs and Limitations

* **Sidecar index vs. single-artifact simplicity:** Avoiding image rebuilds preserves upstream signatures, yet adds a second OCI index artifact to sign, store, and garbage-collect.
* **`glibc 2.34` requirement:** Prebuilt `v0.16.1` binaries exclude older enterprise Linux distributions lacking `glibc 2.34`.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `800` stars, `0` advisories. | `142` open issues; no root `SECURITY.md`. |
| No image rebuild (standalone OCI index). | `glibc 2.34` floor; extra index GC lifecycle. |

| Opportunities | Threats |
| :--- | :--- |
| Fast AI/ECS/EKS cold starts untouched. | Registry lag stalling uncached reads. |
| `#2101` race fix + `containerd v2.3.8`. | Shared FUSE cache risks (`stargz` peer). |

* **Strategic takeaway:** Keep **`Apache-2.0`** `soci-snapshotter` strictly as an optional external `containerd` lazy-pull **`Interop`** daemon pinned at **`>= v0.16.1`** (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | SOCI Snapshotter (`v0.16.1`) | Stargz Snapshotter (`v0.19.1`) | Ceph-CSI (`v3.18.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.8`) | Go (`go 1.26.6`) | Go (`go 1.26.4`) | Pure Rust |
| Primary role | Sidecar-index lazy mount | `estargz` lazy mount | Ceph RBD/FS/NVMe-oF CSI | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; reduces cold-start compute waste while adding registry storage/GC for sidecar SOCI indices.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Accelerates cold starts on untouched upstream container images by attaching separate SOCI indices.
* **SRE / operator:** Tracks `v0.16.1+` stability (`#2101` race fix), `glibc 2.34` host compatibility, and Prometheus lazy-pull metrics (`v1.25.0`).
* **Developer:** Deploys large ML/service images faster without altering existing Dockerfile pipelines.
* **Switching costs and lock-in:** Low — dropping SOCI indices falls back cleanly to standard OCI image pulls; migration friction involves updating index-generation CI jobs, and churn triggers include FUSE daemon crashes or `stargz`/EROFS consolidation.

---

## STRIDE Threat Model

| Category | Risk in SOCI Snapshotter (`v0.16.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Substituted sidecar SOCI index | Verify OCI index signatures & digests |
| **Tampering** | Corrupted range-fetched layer bytes | Enforce `go-digest v1.0.0` verification |
| **Repudiation** | Unrecorded daemon/index versions | Archive digests inside `srx-verify` |
| **Information Disclosure** | Cross-tenant cache exposure | Isolate node caches & scoped pull secrets |
| **Denial of Service** | Heavy-load race crash (`#2101`) | Pin **`>= v0.16.1`** & monitor metrics |
| **Elevation of Privilege** | Privileged FUSE daemon compromise | Restrict host mounts & track AWS advisories |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Heavy-load pull crash (`< v0.16.1`) | High | Medium | Node image pulls stall | Daemon restart alert | Upgrade **`v0.16.1+`** (`#2101`) |
| Missing `glibc 2.34` on old node | Medium | Low | Daemon fails to exec | Node pre-flight check | Upgrade OS or build from source |
| Registry outage during lazy read | Medium | Low | Runtime I/O error in pod | FUSE/Prometheus alert | Fall back to eager pull / mirror |
| Orphaned SOCI index GC drift | Low | Medium | Extra registry storage cost | Registry GC audit | Prune unreferenced index tags |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AWS EKS, ECS Fargate, and Kubernetes platform teams running large container images. |
| **Positioning & Messaging** | Lazy-load untouched OCI images using sidecar Seekable OCI indices. |
| **Distribution & Acquisition Channels** | Distributed via `awslabs/soci-snapshotter` (`800` stars) and AWS Fargate/container docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); drives faster startup UX across AWS container fleets. |
| **Sales Motion & Adoption Loop** | Adopted seamlessly without rebuilding existing signed container images. |
| **Ecosystem, Partnerships & Moats** | Native AWS backing, `containerd v2.3.8`, and untouched-image compatibility. |
| **Retention, Expansion & Risks** | `142` open issues and missing root `SECURITY.md` require active monitoring. |

### Sharbh Counter-GTM Playbook

* **Zero FUSE daemon inside `srxd`:** Keep node snapshotters strictly outside Sharbh's pure-Rust workspace.
* **Verified `Interop` baseline:** Pin **`>= v0.16.1`** (`#2101`) and pair with index-digest verification (`ADR-0008`).
* **Peer alignment:** Sits beside `stargz-snapshotter` and `runwasi`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes SOCI Snapshotter Effective Today

* Active **`Apache-2.0`** AWS lazy-pull snapshotter (`800` stars, `106` forks, `v0.16.1`, pushed `2026-12-29`) built on `go 1.26.8`, `containerd/v2 v2.3.8`, `grpc v1.86.0`, `image-spec v1.1.1`, `prometheus/client_golang v1.25.0`, heavy-load race fix (`#2101`), and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External CRI `Interop`:** Keeps Go FUSE snapshotters strictly out-of-process (`ADR-0008`).
* **Hardened baseline:** Recommends **`>= v0.16.1`** (`#2101`) and signed index verification inside `srx-verify`.
* **Peer alignment:** Complements `stargz-snapshotter` and `runwasi`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Operating unverified multi-tenant FUSE caches without strict digest binding.
* Missing root `SECURITY.md` disclosure policy on privileged node daemons.
* Adding a second un-signed OCI artifact lifecycle without automated GC.

---

## Primary Sources

* [awslabs/soci-snapshotter Repository (Apache-2.0)](https://github.com/awslabs/soci-snapshotter)
* [SOCI Snapshotter `v0.16.1` Release Notes](https://github.com/awslabs/soci-snapshotter/releases/tag/v0.16.1)

---

## Cross-References

* [Stargz Snapshotter Dossier](../stargz-snapshotter/README.md)
* [containerd runwasi Dossier](../runwasi/README.md)
* [Ceph-CSI Dossier](../ceph-csi/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
