# Retina

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [microsoft/retina](https://github.com/microsoft/retina) | [retina.sh](https://retina.sh)
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.12`, `prometheus/client_golang v1.25.0`, `spf13/cobra v1.10.2`, `go-chi/chi/v5 v5.5.0`, `go.uber.org/zap v1.28.0`, `k8s.io/client-go v0.36.4`, `sigs.k8s.io/cloud-provider-azure/pkg/azclient v0.26.6`) cloud-agnostic eBPF Kubernetes network observability platform (`cmd/`, `cli/`, `controller/`, `operator/`, `crd/`, `captureworkload/`, `windows/`, `deploy/`, `.krew.yaml`, `SECURITY.md`, `SUPPORT.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Retina** (`microsoft/retina`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `microsoft/retina` | SPDX `MIT` | release `v1.3.6` | stars `3201` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kubectl-retina` Krew plugin and CLI (`cli/`, `.krew.yaml`) for captures and diagnostics. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Kubernetes network observability platform; no bundled IDE extension. |
| **Web** | Partial | Docs site at `retina.sh` (`site/`); visualizes metrics via Grafana or Azure Log Analytics. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,201` stars, `318` forks, `113` open issues, and `40` open PRs on `microsoft/retina` (`main` branch, HEAD `1d9e657baa` committed `2026-12-19`, pushed `2026-12-28`).
* **Verified releases:** Latest **`v1.3.6`** (`2026-12-16`), after `v1.3.5` (`2026-12-16`), `v1.3.4` (`2026-12-07`), and `v1.3.3` (`2026-11-18`).
* **Dual-OS support:** Ships Linux eBPF agents alongside Windows Server 2025 Dockerfiles and dual-stack `CiliumEndpoints` support (`v1.3.4`).
* **Security reporting note:** Ships **`SECURITY.md`**, `SUPPORT.md`, and CodeQL badge; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200). `v1.3.5` shipped CVE dependency fixes including `golang.org/x/net` `0.62.0 -> 0.64.0` (`#3032`).

---

## Core Concepts and Technical Mechanisms

* **Cloud-agnostic eBPF observability (`controller/`, `operator/`, `crd/`):** Collects customizable network health, drop, DNS, and application-connectivity telemetry across Linux and Windows Kubernetes nodes without mandating a specific CNI.
* **Multi-backend telemetry export:** Exports Prometheus metrics, Azure Monitor telemetry, and visualizations for Grafana or Azure Log Analytics.
* **Zero-TTL pod series cleanup (`v1.3.6`):** Deletes zero-TTL pod series immediately on pod deletion (`#2994`) to curb stale Prometheus cardinality.
* **Packet capture workflows (`captureworkload/`):** Triggered on demand via `kubectl-retina` CLI with path-traversal hardening (`v1.3.3` validated download host paths against base directory, `#2974`).
* **Windows Server 2025 & dual-stack (`v1.3.4`):** Added Windows Server 2025 container builds (`#2975`), Windows-only endpoints reusing `cilium-operator` identities (`#2957`), and dual-stack `CiliumEndpoints` (`#2958`).
* **Error-message hygiene (`v1.3.3`):** Trims URLs from upload errors (`#2971`) to prevent leaking presigned storage URLs into logs.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`MIT`** `Retina` strictly as an optional external Kubernetes network observability **`Interop`** platform (`ADR-0008`).

```mermaid
flowchart LR
    Nodes["Linux (eBPF) / Windows 2025 Nodes"] --> Retina["Retina Daemon & Operator (v1.3.6)"]
    Retina -->|"Metrics"| Backends["Prometheus / Azure Monitor"]
    CLI["kubectl-retina"] -->|"Capture CRD"| Retina
    Retina -->|"Packet Capture"| Storage["Blob / Local Path (Validated)"]
    Sharbh["Sharbh / srx-verify (Net Interop)"] --> Retina
```

---

## Release Notes and Feature Evolution

* **`v1.3.6` (`2026-12-16`, pushed `2026-12-28`, `3,201` stars, `MIT`):** Deleted zero-TTL pod series on pod deletion (`#2994`) to reduce stale cardinality.
* **`v1.3.5` (`2026-12-16`):** Shipped CVE remediations updating `golang.org/x/net` from `0.62.0` to `0.64.0` (`#3032`) and root dependency bumps.
* **`v1.3.4` (`2026-12-07`):** Added Windows Server 2025 build support (`#2975`), Windows-only endpoints (`#2957`), and dual-stack `CiliumEndpoints` for Windows pods (`#2958`).
* **`v1.3.3` (`2026-11-18`):** Added download host-path base-directory checks (`#2974`) and trimmed URLs from upload errors (`#2971`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CRDs in `crd/`, Helm/deploy manifests in `deploy/`, and `kubectl-retina` CLI flags (`cli/`).
* **Key settings:** Enabled metric plugins, pod-series TTL cleanup (`v1.3.6`), capture output destinations, Windows/Linux node selectors, and Prometheus/Azure Monitor exporters.
* **Security scope:** Requires privileged host network/eBPF access; keep capture upload targets tightly scoped, validate download paths (`v1.3.3+`), pin `v1.3.6` digests for CVE fixes (`v1.3.5`), and follow `SECURITY.md`.
* **Keybindings:** None; CLI and Kubernetes operator.

---

## Developer Workflow Analysis

1. **Deploy operator and agent:** Install Retina via `deploy/` across Linux and optional Windows Server 2025 node pools.
2. **Collect network metrics:** Scrape Prometheus endpoints into Grafana or Azure Monitor with zero-TTL cleanup active (`v1.3.6`).
3. **Run targeted captures:** Use `kubectl-retina` to collect bounded packet captures for failing pods.
4. **Archive receipts:** Record `v1.3.6` digests and CVE-remediation baselines inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,201` stars, `318` forks, `113` open issues, and `40` open PRs on `microsoft/retina` (`MIT`).
* **Datapath overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go + eBPF DaemonSet/operator).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `microsoft/retina`.
* **Active CVE and hardening cadence:** `v1.3.5` patched `golang.org/x/net` (`0.62.0 -> 0.64.0`), `v1.3.3` added path-traversal validation (`#2974`) and error-URL scrubbing (`#2971`), and `go.mod` tracks `go 1.26.12`.
* **Privileged capture blast radius:** Packet captures touch live cluster traffic and write to host paths or blob storage, so tight RBAC on capture CRDs is essential.
* **Backlog volume:** Carries `113` open issues and `40` open PRs across dual Linux/Windows codepaths.

---

## Architectural Trade-offs and Limitations

* **Retina vs. Cilium Hubble vs. `pwru`:** Retina works across arbitrary CNIs and Windows nodes, whereas Hubble couples to Cilium and `pwru` serves ad-hoc Linux kernel drop debugging.
* **Fleet DaemonSet cost:** Continuous observability consumes per-node CPU/RAM and TSDB series storage even with `v1.3.6` zero-TTL deletion.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, `3,201` stars, active `v1.3.x` CVE fixes. | Privileged DaemonSet + capture RBAC risk. |
| Cloud-agnostic + Linux/Windows 2025 support. | `113` open issues / `40` open PRs. |

| Opportunities | Threats |
| :--- | :--- |
| Unified AKS/EKS/GKE network observability. | Overlap with Cilium Hubble on Cilium fleets. |
| `v1.3.6` zero-TTL cleanup curbs TSDB cost. | Capture leakage if CRD RBAC is loose. |

* **Strategic takeaway:** Keep **`MIT`** `Retina` strictly as an optional external Kubernetes network observability **`Interop`** platform pinned at `v1.3.6+` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Retina (`v1.3.6`) | pwru (`v1.0.12`) | Cilium | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | `Apache-2.0` + `GPL-2.0/BSD-2` | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.12`) | C + Go (`go 1.26.0`) | Go + eBPF | Pure Rust (`srx-verify`) |
| Primary role | CNI-agnostic net obs | Ad-hoc drop debug | Full CNI + Hubble | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** OSS license; teams absorb per-node agent memory, TSDB storage costs, and capture storage governance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes DNS, drop, and connectivity telemetry across mixed Linux and Windows Server 2025 clusters (`v1.3.4`).
* **SRE / operator:** Runs on-demand `kubectl-retina` packet captures with hardened path checks (`v1.3.3`) and zero-TTL series pruning (`v1.3.6`).
* **Developer:** Diagnoses pod network latency and failed connections in Grafana without privileged node SSH access.
* **Switching costs and lock-in:** Low to moderate — Prometheus metrics and CRD captures are portable; main churn triggers are overlap with Cilium Hubble and dual-OS operational complexity.

---

## STRIDE Threat Model

| Category | Risk in Retina (`v1.3.6`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthorized capture CRD trigger | Restrict capture CRD RBAC to SRE roles |
| **Tampering** | Path traversal on capture download | Enforce `v1.3.3+` base-dir check (`#2974`) |
| **Repudiation** | Unrecorded packet capture session | Log capture CRDs & `v1.3.6` digest in `srx-verify` |
| **Information Disclosure** | Upload error leaks presigned URL | Upgrade to `v1.3.3+` URL trimming (`#2971`) |
| **Denial of Service** | Stale pod series bloat Prometheus | Enable `v1.3.6+` zero-TTL deletion (`#2994`) |
| **Elevation of Privilege** | Privileged DaemonSet compromise | Use least-privilege caps & pinned images |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Transitive `x/net` CVE | High | Low | Exposed control plane | SBOM / Dependabot | Pin `v1.3.5+` (`#3032` fix) |
| Stale pod series spike | Medium | Medium | Elevated TSDB memory | Series count alert | Upgrade to `v1.3.6+` zero-TTL fix |
| Oversized packet capture | Medium | Medium | Node disk pressure | Capture size/duration cap | Abort capture & purge temp files |
| Presigned URL leak in logs | Medium | Low | Unauthorized blob read | Log scrubber alert | Run `v1.3.3+` (`#2971` fix) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise Kubernetes platform/network teams running mixed Linux/Windows or multi-cloud clusters. |
| **Positioning & Messaging** | Cloud-agnostic, CNI-agnostic eBPF network observability hub for Kubernetes. |
| **Distribution & Acquisition Channels** | Distributed via `microsoft/retina` (`3,201` stars), Krew, Helm, and AKS integrations. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); backed by Microsoft/Azure networking team. |
| **Sales Motion & Adoption Loop** | Adopted natively on AKS and multi-cloud clusters needing drop/DNS visibility without switching CNI. |
| **Ecosystem, Partnerships & Moats** | Strong Windows Server 2025 story, `MIT` license, and rapid biweekly CVE patching. |
| **Retention, Expansion & Risks** | Overlap with Cilium Hubble on clusters that standardize on Cilium. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave network DaemonSets external.
* **Verified `Interop` receipts:** Pin `v1.3.6` digests and CVE-fix baselines inside `srx-verify` (`ADR-0008`).
* **Least-privilege captures:** Restrict capture CRDs and scrub presigned URLs from diagnostic artifacts.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Retina Effective Today

* Offers an active **`MIT`** CNI-agnostic eBPF network observability platform (`v1.3.6`, `3,201` stars, `318` forks) with Windows Server 2025 support, zero-TTL series pruning, `v1.3.5` CVE fixes, path-traversal/URL hardening, `SECURITY.md`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Kubernetes network DaemonSets strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v1.3.6` digests and capture RBAC scopes inside `srx-verify`.
* **Peer alignment:** Sits beside `pwru`, `cilium`, and `node-problem-detector`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Carrying privileged DaemonSet capture machinery inside an ADE core runtime.
* Retaining stale zero-TTL pod series after workloads terminate.
* Logging raw presigned upload URLs inside error traces.

---

## Primary Sources

* [microsoft/retina Repository (MIT)](https://github.com/microsoft/retina)
* [Retina Documentation (`retina.sh`)](https://retina.sh)
* [Retina `v1.3.6` Release Notes](https://github.com/microsoft/retina/releases/tag/v1.3.6)
* [Retina `SECURITY.md`](https://github.com/microsoft/retina/blob/main/SECURITY.md)

---

## Cross-References

* [pwru Dossier](../pwru/README.md)
* [Cilium Dossier](../cilium/README.md)
* [Node Problem Detector Dossier](../node-problem-detector/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
