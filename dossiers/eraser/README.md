# Eraser

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [eraser-dev/eraser](https://github.com/eraser-dev/eraser) | [eraser-dev.github.io/eraser](https://eraser-dev.github.io/eraser/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, toolchain `go1.26.5`, `go.opentelemetry.io/otel v1.45.0`, `go-logr/logr v1.4.4`, `onsi/ginkgo/v2`, `stretchr/testify`) Kubernetes operator for removing non-running images from cluster nodes (`main.go`, `controllers/`, `api/`, `pkg/`, `charts/`, `deploy/`, `config/`, `.trivyignore`, `MAINTAINERS.md`, `Makefile`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Eraser** (`eraser-dev/eraser`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `eraser-dev/eraser` | SPDX `Apache-2.0` | release `v1.4.2` | stars `629` | pushed `2026-12-16` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes operator deployed via Helm (`charts/`) or `deploy/`. |
| **TUI** | None | Headless node image-cleanup operator only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster hygiene operator; no bundled IDE extension. |
| **Web** | None | Docs hosted at `eraser-dev.github.io/eraser/` (`docs/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `629` stars, `78` forks, `63` open issues, and `44` open PRs on `eraser-dev/eraser` (`main` branch, HEAD `2f331f3895` committed `2026-09-28`, pushed `2026-12-16`).
* **Verified releases:** Latest stable **`v1.4.2`** (`2026-08-07`), after `v1.4.1` (`2025-12-02`); prerelease **`v1.5.0-beta.1`** shipped `2026-09-15`.
* **Legacy redirect alias:** `Azure/eraser` redirects cleanly to `eraser-dev/eraser` (verified `2026-12-29`).
* **Security reporting note:** **No root `SECURITY.md` observed**; ships `.trivyignore` and OpenSSF Best Practices / Scorecard badges; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Cluster-wide image removal (`controllers/`, `api/`):** Removes a specified list of non-running or vulnerable container images from all Kubernetes nodes via declarative `ImageList` CRDs.
* **Manager entrypoint (`main.go`, `config/`):** Runs the reconciliation manager built on `go 1.26.0` (toolchain `go1.26.5`) and structured logging via `go-logr/logr v1.4.4`.
* **CRI socket integration (`pkg/`):** Connects to node container runtime interfaces (`containerd` or other CRI runtimes) to inspect running containers and delete unreferenced target images safely.
* **Windows containerd named-pipe CRI (`v1.5.0-beta.1`):** Added Windows `containerd` named-pipe CRI endpoint support (`#1229`) alongside Linux nodes.
* **OpenTelemetry instrumentation (`go.opentelemetry.io/otel v1.45.0`):** Exports controller telemetry using OpenTelemetry standards across manager and worker runs.
* **Helm and manifest packaging (`charts/`, `deploy/`):** Ships Helm chart defaults and static deployment manifests for rapid installation after the `Azure/eraser` transfer.
* **Scheduled & scanner-driven cleanup:** Pairs with vulnerability scanners so vulnerable cached images do not linger on node disks after pod rollouts on `v1.4.2`.
* **Supply-chain ignore ledger (`.trivyignore`):** Tracks accepted scanner suppressions explicitly inside the repository for operator auditability.
* **OpenSSF posture:** Displays OpenSSF Best Practices and Scorecard badges alongside FOSSA license checks for **`Apache-2.0`**.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Eraser` strictly as an optional external Kubernetes node-hygiene **`Interop`** operator (`ADR-0008`).

```mermaid
flowchart LR
    List["ImageList / Scanner Trigger"] --> Ctrl["Eraser Manager (v1.4.2)"]
    Ctrl -->|"Pod per Node"| Worker["Collector / Remover Pods"]
    Worker -->|"CRI Socket / Named Pipe"| CRI["containerd / CRI Runtime"]
    Sharbh["Sharbh / srx-verify (Cluster Interop)"] --> Ctrl
```

---

## Release Notes and Feature Evolution

* **`v1.5.0-beta.1` (`2026-09-15`, prerelease):** Added Windows containerd named-pipe CRI endpoint support (`#1229`).
* **`v1.4.2` (`2026-08-07`, pushed `2026-12-16`, `629` stars, `Apache-2.0`):** Latest stable release with backported fixes (`#1225`).
* **`v1.4.1` (`2025-12-02`):** Prior stable release preparing the `v1.4.x` series.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Helm chart values (`charts/`), `deploy/`, and Kubernetes CRDs in `api/`.
* **Key settings and defaults:** Target image list/scanner config, cleanup schedule, excluded image patterns, `v1.4.2` stable release track, and CRI socket path (Linux Unix socket or Windows named pipe in `v1.5.0-beta.1`).
* **Precedence and trust scope:** Explicit CRD exclusions override scanner-generated removal lists. Worker pods mount host CRI sockets with image-deletion privileges; restrict CRD write RBAC strictly to platform admins, review `.trivyignore`, pin `v1.4.2` digests, and note **no root `SECURITY.md` observed**.
* **Keybindings:** None; headless Kubernetes operator.

---

## Developer Workflow Analysis

1. **Install operator:** Deploy `charts/` on clusters needing deterministic removal of stale or vulnerable cached images.
2. **Define exclusions:** Protect essential base/system images before enabling automated cleanup.
3. **Trigger cleanup:** Create an image-list CR or enable scheduled scanner-based removal.
4. **Archive receipts:** Record `v1.4.2` digests and cleanup results inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `629` stars, `78` forks, `63` open issues, and `44` open PRs on `eraser-dev/eraser` (`Apache-2.0`).
* **Node disk reclaimed:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go manager + ephemeral node pods).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `eraser-dev/eraser`.
* **No root `SECURITY.md`:** Lacks a repo-local vulnerability disclosure file; also keeps `.trivyignore`.
* **Privileged CRI socket mount:** Worker pods require host CRI socket access, which is high-privilege and must be tightly guarded via RBAC and admission policies.
* **Slow stable cadence & backlog:** Carries `63` open issues and `44` open PRs with `v1.5.0` still in beta (`v1.5.0-beta.1`, `2026-09-15`).

---

## Architectural Trade-offs and Limitations

* **Eraser vs. kubelet GC:** Kubelet garbage collection removes images only under disk-pressure thresholds, whereas Eraser actively removes specific non-running or vulnerable images on demand.
* **Registry pull impact:** Deleting cached base images can increase cold-start pull times and registry egress if exclusions are too narrow.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `629` stars, CNCF Sandbox lineage. | Privileged host CRI socket mounts. |
| On-demand & Windows CRI (`v1.5.0-beta.1`). | No root `SECURITY.md`; `v1.5` still in beta. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `copacetic` & `trivy-operator`. | Aggressive cleanup spikes cold-start pulls. |
| Reclaims disk on multi-tenant nodes. | Over-broad CRD RBAC risks CRI abuse. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Eraser` strictly as an optional external Kubernetes node image-hygiene **`Interop`** operator with tight CRD RBAC (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Eraser (`v1.4.2`) | Copacetic (`v0.16.0`) | Trivy Operator | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.0/5`) | Go (`go 1.27.5`) | Go operator | Pure Rust (`srx-verify`) |
| Primary role | Remove cached node images | Patch image CVEs | Cluster CVE scanning | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; offsets node disk bloat while adding ephemeral worker pod churn and occasional image re-pulls.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Purges stale and vulnerable cached container images from Kubernetes nodes beyond kubelet's disk-pressure GC (`v1.4.2`).
* **SRE / operator:** Reclaims node disk space and clears compliance scanner hits for unreferenced images across Linux and Windows nodes.
* **Developer:** Avoids node `DiskPressure` evictions in shared dev/staging clusters filled with rapid CI image builds.
* **Switching costs and lock-in:** Low — lightweight CRD/Helm operator with minimal migration friction and no app coupling; primary churn triggers are cold-start re-pull latency and slow `v1.5.0` GA progression.

---

## STRIDE Threat Model

| Category | Risk in Eraser (`v1.4.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthorized pod triggers cleanup CR | Restrict CRD write RBAC to platform admins |
| **Tampering** | Compromised worker abuses CRI socket | Pin `v1.4.2` digest & minimal pod caps |
| **Repudiation** | Unrecorded image deletion sweep | Archive cleanup CR status in `srx-verify` |
| **Information Disclosure** | Collector exposes private image names | Restrict report ConfigMap read RBAC |
| **Denial of Service** | Purging hot images causes pull storm | Maintain explicit image exclusion lists |
| **Elevation of Privilege** | Host CRI socket escape | Isolate worker namespace via admission policy |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Hot base image deleted | Medium | Medium | Slow pod starts / egress spike | Pull-time latency alert | Add image pattern to exclusion list |
| Beta CRI socket bug | Medium | Low | Stuck cleanup pods | Controller logs | Stay on stable `v1.4.2` until GA |
| Unaudited `.trivyignore` | Low | Low | Masked container CVE | Policy scan | Review ignore list before upgrades |
| Missing root `SECURITY.md` | Low | Low | Advisory lookup friction | Policy audit | Track org advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform and security ops teams managing shared or regulated node fleets. |
| **Positioning & Messaging** | Cleans up non-running and vulnerable container images across every Kubernetes node. |
| **Distribution & Acquisition Channels** | Distributed via `eraser-dev/eraser` (`629` stars), Helm charts, and CNCF/Azure docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-maintained after `Azure/eraser` transfer. |
| **Sales Motion & Adoption Loop** | Adopted alongside AKS, Trivy, and Copacetic image-hygiene workflows. |
| **Ecosystem, Partnerships & Moats** | OpenSSF badges, Windows containerd pipe support, and `Azure/eraser` lineage. |
| **Retention, Expansion & Risks** | Overlap with kubelet GC improvements and slow `v1.5.0` GA cadence. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave node-cleanup operators external.
* **Verified `Interop` receipts:** Pin `v1.4.2` digests and `Azure/eraser` alias inside `srx-verify` (`ADR-0008`).
* **Stable-track preference:** Favor stable `v1.4.2` over `v1.5.0-beta.1` in production clusters.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Eraser Effective Today

* Offers a focused **`Apache-2.0`** Kubernetes image-cleanup operator (`v1.4.2`, `629` stars, `78` forks) with OpenTelemetry telemetry, OpenSSF badges, upcoming Windows named-pipe CRI support (`v1.5.0-beta.1`), and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps CRI-socket operators strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v1.4.2` digests and legacy redirect `Azure/eraser` inside `srx-verify`.
* **Peer alignment:** Sits beside `copacetic` and `trivy-operator`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Granting broad write RBAC to operators that mount host CRI sockets.
* Missing root `SECURITY.md` disclosure policy.
* Running unexcluded cleanup sweeps that trigger registry pull storms.

---

## Primary Sources

* [eraser-dev/eraser Repository (Apache-2.0)](https://github.com/eraser-dev/eraser)
* [Eraser Documentation](https://eraser-dev.github.io/eraser/)
* [Eraser `v1.4.2` Release Notes](https://github.com/eraser-dev/eraser/releases/tag/v1.4.2)
* [Eraser `v1.5.0-beta.1` Release Notes](https://github.com/eraser-dev/eraser/releases/tag/v1.5.0-beta.1)

---

## Cross-References

* [Copacetic Dossier](../copacetic/README.md)
* [Trivy Operator Dossier](../trivy-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
