# Stargz Snapshotter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [containerd/stargz-snapshotter](https://github.com/containerd/stargz-snapshotter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.6`, `github.com/containerd/containerd/v2 v2.4.2`, `github.com/opencontainers/image-spec v1.1.1`, `github.com/opencontainers/go-digest v1.0.0`, `k8s.io/api v0.37.3`, `k8s.io/client-go v0.37.3`, `github.com/Microsoft/go-winio v0.6.3`) lazy-pulling `estargz` snapshotter for `containerd` (`cmd/`, `docs/`, `Dockerfile`, `MAINTAINERS`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Stargz Snapshotter** (`containerd/stargz-snapshotter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `containerd/stargz-snapshotter` | SPDX `Apache-2.0` | release `v0.19.1` | stars `1610` | pushed `2026-12-22` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `containerd-stargz-grpc`, `ctr-remote`, and `cmd/` analyzer utilities. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Repository `docs/` only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,610` stars, `169` forks, `65` open issues, and `31` open PRs on `containerd/stargz-snapshotter` (`main` branch, HEAD `5f997da293` committed `2026-12-16`, pushed `2026-12-22`).
* **Verified releases:** Latest **`v0.19.1`** (`2026-10-27`), after `v0.19.0` (`2026-10-08`), `v0.18.2` (`2026-01-21`), and `v0.18.1` (`2025-11-06`).
* **Live Security Advisories (`2`, published `2026-10-08`, both `<= 0.18.2`, patched in `0.19.0`):** (1) **`GHSA-6j84-h5gg-w3gr`** / **`CVE-2026-77395`** `[high]` — snapshot cache poisoning leads to command execution in another container on a `containerd` CRI node; (2) **`GHSA-6q59-3mx3-jpgq`** / **`CVE-2026-71482`** `[medium]` — cyclic hardlink causes stack overflow in the `estargz` decoder.
* **Governance note:** Ships `MAINTAINERS` and `Dockerfile`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Lazy-pulling snapshotter (`github.com/containerd/containerd/v2 v2.4.2`):** Mounts remote `estargz` container image layers over FUSE on demand so containers start before downloading entire image tarballs.
* **OCI image alignment (`github.com/opencontainers/image-spec v1.1.1`, `go-digest v1.0.0`):** Preserves standard OCI digest verification and image-spec compatibility while indexing seekable tar entries.
* **Kubernetes CRI integration (`k8s.io/api v0.37.3`, `k8s.io/client-go v0.37.3`):** Integrates node-level CRI image pulling and secret resolution with current Kubernetes API libraries.
* **Decoupled `fusemanager` (`#2411`):** Removed direct `logrus` imports inside `fusemanager` in `v0.19.1` to slim down logging coupling.
* **Hardened `verifier` separation (`#2418`, `#2422`):** Separated `verifier` packages to cut import dependencies and fixed hang issues inside `v0.19.1`.
* **Moved `analyzer` module (`cmd/`, `#2410`, `#2409`):** Relocated `analyzer` into the `cmd` module and replaced `ctr` signal helpers with local implementations.
* **Windows IPC dependency bump (`github.com/Microsoft/go-winio v0.6.3`, `#2412`):** Updated `go-winio` to `v0.6.3` in `v0.19.1` alongside `go 1.26.6`.
* **High cache-poisoning fix (`GHSA-6j84-h5gg-w3gr`, `CVE-2026-77395`, `0.19.0`):** Remediated snapshot cache poisoning enabling cross-container command execution on shared `containerd` CRI nodes.
* **Decoder stack-overflow fix (`GHSA-6q59-3mx3-jpgq`, `CVE-2026-71482`, `0.19.0`):** Fixed cyclic hardlink recursion that caused stack overflows inside the `estargz` decoder.
* **Documentation and packaging (`docs/`, `Dockerfile`, `MAINTAINERS`):** Publishes container deployment guidance, build Dockerfile, and CNCF containerd maintainer list.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `stargz-snapshotter` strictly as an optional external `containerd` snapshotter **`Interop`** target gated at **`>= v0.19.0`** (prefer **`v0.19.1+`**) (`ADR-0008`).

```mermaid
flowchart LR
    CRI["containerd v2.4.2 / CRI"] --> Snap["stargz-snapshotter (v0.19.1+)"]
    Snap --> Fuse["fusemanager + estargz Decoder"]
    Snap --> Ver["verifier (Fixed #2422)"]
    Fuse --> Reg["OCI Registry (Range Fetch)"]
    Sharbh["Sharbh / srx-verify (CRI Interop)"] --> Snap
```

---

## Release Notes and Feature Evolution

* **`v0.19.1` (`2026-10-27`, `main` `5f997da293`, pushed `2026-12-22`, `1,610` stars, `Apache-2.0`):** Removed direct `logrus` imports in `fusemanager` (`#2411`), bumped `github.com/Microsoft/go-winio` to `v0.6.3` (`#2412`), separated `verifier` packages (`#2418`), fixed `verifier` hangs (`#2422`), moved `analyzer` into `cmd` (`#2410`), and replaced `ctr` signal helpers (`#2409`).
* **`v0.19.0` (`2026-10-08`):** Critical security release fixing **`GHSA-6j84-h5gg-w3gr`** (`CVE-2026-77395`) and **`GHSA-6q59-3mx3-jpgq`** (`CVE-2026-71482`).
* **`v0.18.2` (`2026-01-21`) & `v0.18.1` (`2025-11-06`):** Last vulnerable releases affected by both `2026-10-08` advisories.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `containerd` proxy-snapshotter plugin config, `containerd-stargz-grpc` daemon flags, and Kubernetes CRI image-pull secret helpers.
* **Minimum safe version:** Hard-gate node deployments at **`>= v0.19.0`** (prefer **`v0.19.1+`** for `verifier` hang fixes `#2422`).
* **Trust scope:** Shared node FUSE snapshot caches span multiple tenant pods; enforce digest verification (`go-digest v1.0.0`) and never run `<= v0.18.2` on multi-tenant CRI nodes.
* **Keybindings:** None; system daemon and CLI utilities.

---

## Developer Workflow Analysis

1. **Build or convert image:** Produce `estargz`-formatted OCI images using `ctr-remote` or compatible builders.
2. **Deploy patched daemon:** Install `stargz-snapshotter` **`v0.19.1+`** alongside `containerd v2.4.2` on Kubernetes nodes.
3. **Enable lazy pull:** Configure `containerd` snapshotter plugin so `fusemanager` streams needed files on demand with `verifier` checks active.
4. **Record node audit:** Log active snapshotter digest and `>= v0.19.0` advisory clearance inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,610` stars, `169` forks, `65` open issues, and `31` open PRs on `containerd/stargz-snapshotter` (`Apache-2.0`).
* **Cold-start speedup:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (node-level Go FUSE daemon).

---

## Security Posture, CVEs, and User Pain Points

* **High advisory (`GHSA-6j84-h5gg-w3gr` / `CVE-2026-77395`, `2026-10-08`):** Affects `<= 0.18.2`, **patched `0.19.0`** — snapshot cache poisoning allows command execution inside another container on a shared `containerd` CRI node.
* **Medium advisory (`GHSA-6q59-3mx3-jpgq` / `CVE-2026-71482`, `2026-10-08`):** Affects `<= 0.18.2`, **patched `0.19.0`** — cyclic hardlink causes stack overflow inside the `estargz` decoder.
* **Missing root `SECURITY.md`:** Relies on parent `containerd` org policies rather than a root `SECURITY.md` inside this repository.
* **Multi-tenant node exposure:** Shared cache bugs inside lazy image snapshotters carry immediate cross-container blast radius.

---

## Architectural Trade-offs and Limitations

* **Startup latency vs. registry dependency:** Lazy HTTP range pulls cut cold-start waits on large images, yet runtime stalls occur if registries degrade before layers cache locally.
* **FUSE complexity:** Adds a privileged node daemon, digest verifier, and shared cache directory requiring tight isolation (`CVE-2026-77395`).
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `1,610` stars, `containerd` org. | `CVE-2026-77395` cache poisoning in `<= 0.18.2`. |
| Standard `estargz` + `verifier` fixes (`#2422`). | No root `SECURITY.md`; FUSE node overhead. |

| Opportunities | Threats |
| :--- | :--- |
| Faster cold starts for large AI images. | Registry outages hurting uncached reads. |
| Cleaner `cmd` / `verifier` modularity. | Competing EROFS/Nydus lazy loaders. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `stargz-snapshotter` strictly as an optional external `containerd` lazy-pull **`Interop`** daemon gated at **`>= v0.19.0`** (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Stargz Snapshotter (`v0.19.1`) | llm-d (`v1.1.0`) | Security Profiles Operator (`v1.1.3`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.6`) | Python umbrella + Go | Go + C/eBPF (`go 1.27.0`) | Pure Rust |
| Primary role | Lazy `estargz` image mount | Distributed LLM inference | Seccomp/SELinux/AppArmor | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; cuts cold-start compute waste on large container fleets at the cost of running node FUSE daemons and tracking `containerd` security upgrades.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Accelerates node scale-up and cold starts for multi-gigabyte container images using lazy `estargz` mounts on `containerd v2.4.2`.
* **SRE / operator:** Isolates multi-tenant node caches by pinning **`v0.19.1+`** (`CVE-2026-77395` fix) and keeping `verifier` checks active (`#2422`).
* **Developer:** Tests large ML and tool images faster without waiting for full registry layer downloads.
* **Switching costs and lock-in:** Low-to-moderate — `estargz` remains backwards-compatible with standard tar-gzip registries; migration friction involves rebuilding conversion pipelines and tuning node FUSE configs, while churn triggers include cross-container cache CVEs or registry latency regressions.

---

## STRIDE Threat Model

| Category | Risk in Stargz Snapshotter (`v0.19.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Registry layer substitution on range fetch | Enforce `verifier` + `go-digest v1.0.0` pinning |
| **Tampering** | Cache poisoning (`CVE-2026-77395`) | Hard-block `<= 0.18.2`; require `v0.19.1+` |
| **Repudiation** | Unrecorded snapshotter image version | Log node daemon digest inside `srx-verify` |
| **Information Disclosure** | Cross-tenant cache sharing leaks | Scope cache keys & run `>= v0.19.0` |
| **Denial of Service** | Cyclic hardlink overflow (`CVE-2026-71482`) | Patch `>= v0.19.0` & apply `verifier` fix `#2422` |
| **Elevation of Privilege** | Cross-container exec via poisoned cache | Isolate nodes & enforce `v0.19.1+` baseline |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Snapshot cache poisoning (`<= 0.18.2`) | Critical | Medium | Cross-container node compromise | Version gate `< 0.19.0` | Upgrade `v0.19.1+` & flush cache |
| Cyclic hardlink DoS (`<= 0.18.2`) | Medium | Low | Crashed `estargz` decoder | Daemon restart alert | Upgrade `v0.19.1+` & reject bad image |
| `verifier` hang (`v0.19.0`) | Medium | Medium | Stalled container image startup | CRI pull timeout alert | Upgrade to `v0.19.1+` (`#2422`) |
| Registry outage during lazy pull | Medium | Low | Runtime I/O errors in pods | FUSE read error metric | Prefetch critical images / mirror |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform and AI infra teams pulling multi-GB container images at scale. |
| **Positioning & Messaging** | Standard `containerd` lazy-pulling snapshotter using backwards-compatible `estargz`. |
| **Distribution & Acquisition Channels** | Distributed via `containerd/stargz-snapshotter` (`1,610` stars) and CNCF `containerd` docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community maintained under CNCF `containerd`. |
| **Sales Motion & Adoption Loop** | Drop-in `containerd` plugin adopted where full image pulls dominate pod cold starts. |
| **Ecosystem, Partnerships & Moats** | `containerd v2.4.2` backing and standard tar-compatible `estargz` format. |
| **Retention, Expansion & Risks** | Multi-tenant cache advisories (`CVE-2026-77395`) require disciplined node upgrades. |

### Sharbh Counter-GTM Playbook

* **Zero FUSE daemon inside `srxd`:** Keep node snapshotters strictly external to Sharbh's pure-Rust workspace.
* **Hard version gate:** Block `<= v0.18.2` automatically inside `srx-verify` (`ADR-0008`).
* **Peer alignment:** Sits beside `llm-d` and `security-profiles-operator` in node runtime hardening.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Stargz Snapshotter Effective Today

* Proven **`Apache-2.0`** CNCF `containerd` lazy-pull snapshotter (`1,610` stars, `169` forks, `v0.19.1`) aligned with `containerd/v2 v2.4.2`, `k8s.io v0.37.3`, `image-spec v1.1.1`, `verifier` hang fixes (`#2422`), `fusemanager` cleanup (`#2411`), and `v0.19.0` fixes for `CVE-2026-77395` and `CVE-2026-71482`.

### 2. How Sharbh Outperforms or Uses It

* **Advisory-gated `Interop`:** Blocks `<= v0.18.2` and recommends **`v0.19.1+`** (`#2422`) inside `srx-verify` (`ADR-0008`).
* **Out-of-process boundary:** Keeps Go FUSE snapshotters strictly external to Sharbh's pure-Rust runtime.
* **Peer alignment:** Complements `llm-d` (large AI container pulls) and `security-profiles-operator`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Sharing unverified node-level caches across untrusted tenant containers (`CVE-2026-77395`).
* Decoding recursive tar hardlinks without cycle guards (`CVE-2026-71482`).
* Shipping infrastructure snapshotters without a root `SECURITY.md`.

---

## Primary Sources

* [containerd/stargz-snapshotter Repository (Apache-2.0)](https://github.com/containerd/stargz-snapshotter)
* [Stargz Snapshotter `v0.19.1` Release Notes](https://github.com/containerd/stargz-snapshotter/releases/tag/v0.19.1)
* [`GHSA-6j84-h5gg-w3gr` / `CVE-2026-77395` Advisory](https://github.com/containerd/stargz-snapshotter/security/advisories/GHSA-6j84-h5gg-w3gr)
* [`GHSA-6q59-3mx3-jpgq` / `CVE-2026-71482` Advisory](https://github.com/containerd/stargz-snapshotter/security/advisories/GHSA-6q59-3mx3-jpgq)

---

## Cross-References

* [llm-d Dossier](../llm-d/README.md)
* [Security Profiles Operator Dossier](../security-profiles-operator/README.md)
* [Kubernetes Scheduler Plugins Dossier](../scheduler-plugins/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
