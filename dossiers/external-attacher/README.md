# CSI external-attacher

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-csi/external-attacher](https://github.com/kubernetes-csi/external-attacher)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes CSI `VolumeAttachment` sidecar controller (`cmd/`, `pkg/`, `deploy/`, `doc/`, `release-tools/`, `vendor/`, `CHANGELOG/`, `OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`, `cloudbuild.yaml`, `.cloudbuild.sh`, `.prow.sh`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **CSI external-attacher** (`kubernetes-csi/external-attacher`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-csi/external-attacher` | SPDX `Apache-2.0` | release `v4.13.1` | stars `196` | pushed `2026-12-21` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster CSI sidecar binary (`cmd/`) deployed beside storage drivers; not a developer CLI. |
| **TUI** | None | Headless Kubernetes sidecar controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster storage sidecar; no bundled IDE extension. |
| **Web** | None | Docs maintained under `doc/` and Kubernetes CSI references. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `196` stars, `209` forks, and `8` open issues on `kubernetes-csi/external-attacher` (`master` branch).
* **Verified releases:** `v4.13.1` (`2026-11-23`), `v4.13.0` (`2026-09-04`), `v4.12.0` (`2026-05-21`), `v4.11.0` (`2026-02-13`), and `v4.10.0` (`2025-09-18`), pushed `2026-12-21`.
* **Governance & build hygiene:** Tracks `OWNERS`, `OWNERS_ALIASES`, `release-tools/`, `cloudbuild.yaml`, `.cloudbuild.sh`, `.prow.sh`, `CHANGELOG/`, and `vendor/`.
* **Security reporting note:** Root publishes `SECURITY_CONTACTS` (**no root `SECURITY.md` observed**; GitHub exposes `securityPolicyUrl`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Volume attachment lifecycle (`cmd/`, `pkg/`):** Watches Kubernetes `VolumeAttachment` objects and invokes gRPC `ControllerPublishVolume` / `ControllerUnpublishVolume` calls on co-located CSI drivers.
* **Vendored Go builds (`vendor/`):** Pins transitive dependencies inside the repository for reproducible CSI sidecar builds.
* **Steady SIG-Storage cadence (`v4.13.1`, `v4.13.0`, `v4.12.0`, `v4.11.0`, `v4.10.0`):** Five releases shipped across 14 months through November `2026`, with commits pushed `2026-12-21`.
* **High fork-to-star participation (`209` forks / `196` stars):** Reflects widespread driver-vendor contribution and consumption.
* **Tiny open backlog (`8` open issues):** Focused maintenance scope tied to attachment reliability.
* **Shared CSI release harness (`release-tools/`, `cloudbuild.yaml`, `.cloudbuild.sh`, `.prow.sh`):** Standardizes builds and presubmit testing across `kubernetes-csi` sidecars.
* **Deployment templates (`deploy/`, `doc/`):** Ships reference RBAC roles and sidecar manifests for CSI driver authors.
* **Security contact roster (`SECURITY_CONTACTS`):** Uses Kubernetes `SECURITY_CONTACTS` instead of a root `SECURITY.md`.
* **Complements `external-provisioner` & `external-snapshotter`:** Completes the core `kubernetes-csi` sidecar triad for create, attach, and snapshot flows.
* **Privileged socket boundary:** Shares a local gRPC Unix socket with the storage driver and updates cluster `VolumeAttachment` status.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `CSI external-attacher` strictly as an optional remote cluster storage **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    VA["Kubernetes VolumeAttachment CR"] --> Att["external-attacher (v4.13.1)"]
    Att --> Sock["CSI Driver Socket (gRPC)"]
    Prov["external-provisioner"] --> Sock
    Snap["external-snapshotter"] --> Sock
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> Att
```

---

## Release Notes and Feature Evolution

* **`v4.13.1` (`2026-11-23`, pushed `2026-12-21`, `196` stars, `Apache-2.0`):** Latest patch after `v4.13.0` (`2026-09-04`), `v4.12.0` (`2026-05-21`), `v4.11.0` (`2026-02-13`), and `v4.10.0` (`2025-09-18`).
* **Mature `v4.x` reliability:** Predictable quarterly minor increments matching Kubernetes CSI needs.
* **Fresh December commits:** Pushes landed on `2026-12-21`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/`, `doc/`, `release-tools/`, `vendor/`, and `SECURITY_CONTACTS`.
* **Security scope:** Restrict `deploy/` RBAC strictly to `VolumeAttachment` and required node resources, lock down the shared CSI Unix socket directory, pin `v4.13.1` container image digests, and follow `SECURITY_CONTACTS` / GitHub `securityPolicyUrl` (no root `SECURITY.md` observed).
* **Keybindings:** None; headless CSI sidecar controller.

---

## Developer Workflow Analysis

1. **Pin sidecar digest (`v4.13.1`):** Lock container digests matching the target Kubernetes and CSI driver matrix.
2. **Audit `deploy/` RBAC:** Trim excessive cluster verbs before deploying driver manifests.
3. **Verify node failover:** Test volume detach and reattach paths across drained nodes in staging.
4. **Archive receipts:** Store sidecar digests and `v4.13.1` tags inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `196` stars, `209` forks, and `8` open issues on `kubernetes-csi/external-attacher` (`Apache-2.0`).
* **Attach/detach latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (remote in-cluster Go sidecar).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-csi/external-attacher`.
* **No root `SECURITY.md` observed:** Uses `SECURITY_CONTACTS` and GitHub `securityPolicyUrl` for Kubernetes Security Response Committee reporting.
* **Multi-attach corruption risk:** Misbehaving detach timers or stale node states can trigger `Multi-Attach error` or data-safety hazards on block volumes.
* **Version skew coupling:** Sidecar tags must stay aligned with Kubernetes minor versions and driver capabilities.

---

## Architectural Trade-offs and Limitations

* **Standard `external-attacher` vs. bespoke drivers:** Centralizes `VolumeAttachment` reconciliation cleanly (`release-tools/`, `vendor/`), adding one extra sidecar container per CSI controller pod.
* **Go sidecar vs. pure Rust:** Canonical Kubernetes SIG-Storage stack, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps CSI sidecars strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official **`Apache-2.0`** SIG-Storage sidecar (`v4.13.1`). | No root `SECURITY.md` (uses `SECURITY_CONTACTS`). |
| `vendor/`, `209` forks, `8` issues, zero CVEs. | Extra sidecar pod & K8s matrix coupling. |

| Opportunities | Threats |
| :--- | :--- |
| Completes sidecar triad with provisioner/snapshotter. | Managed cloud CSI abstracts operator visibility. |
| Reduces duplicated attach logic across drivers. | Slow detach edge cases stall stateful failovers. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `CSI external-attacher` strictly as an optional remote cluster storage **`Interop`** target beside `external-provisioner` and `external-snapshotter` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | external-attacher (`v4.13.1`) | external-provisioner (`v6.4.1`) | external-snapshotter (`v8.7.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI sidecar) | Go (CSI sidecar) | Go (CSI sidecar) | Pure Rust (`srx-verify`) |
| Primary role | Volume attach/detach | Dynamic PV creation | Volume snapshots | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund storage failover testing, sidecar upgrades, and RBAC hygiene.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized, vendored `VolumeAttachment` handling across cluster storage drivers (`v4.13.1`).
* **SRE / operator:** Wants reliable detach/attach transitions during node drains and zone failovers.
* **Developer:** Expects stateful pods to reattach persistent volumes transparently without manual intervention.
* **Switching costs and lock-in:** Low — implements open Kubernetes CSI gRPC APIs decoupled from specific storage vendors.

---

## STRIDE Threat Model

| Category | Risk in external-attacher (`v4.13.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue process writes to CSI socket | Restrict socket dir & pod security context |
| **Tampering** | Altered sidecar flips attach state | Pin signed `v4.13.1` SIG-Storage digests |
| **Repudiation** | Missing record of attach failures | Audit K8s events & pin digests in `srx-verify` |
| **Information Disclosure** | VolumeAttachment exposes backend IDs | Scope RBAC read access strictly |
| **Denial of Service** | Stalled detach blocks stateful pod | Monitor attach alerts & drain timeouts |
| **Elevation of Privilege** | Overbroad cluster RBAC on sidecar | Minimize verbs in `deploy/` manifests |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Multi-attach deadlock | High | Medium | Stateful pod stuck `ContainerCreating` | `Multi-Attach error` event | Verify node fenced & detach safely |
| Sidecar/K8s version skew | High | Low | Attach loops fail | CSI gRPC error logs | Align `v4.x` sidecar with K8s |
| Missing `SECURITY.md` | Low | Medium | Delayed contact lookup | Policy check | Route via `SECURITY_CONTACTS` |
| RBAC misconfiguration | Medium | Low | Blocked volume status updates | Controller 403 logs | Restore scoped `deploy/` rules |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | CSI storage driver maintainers, platform teams, and SREs running stateful Kubernetes workloads. |
| **Positioning & Messaging** | Official Kubernetes CSI sidecar controller monitoring `VolumeAttachment` objects. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-csi/external-attacher` (`196` stars, `209` forks) and driver charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); SIG-Storage community stewardship. |
| **Sales Motion & Adoption Loop** | Bundled automatically inside third-party CSI driver deployments. |
| **Ecosystem, Partnerships & Moats** | `OWNERS`, `vendor/`, `release-tools/`, `8` open issues, zero advisories. |
| **Retention, Expansion & Risks** | Niche visibility outside CSI driver stacks and lack of root `SECURITY.md`. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave CSI sidecars external.
* **Matrix-pinned `Interop`:** Record `v4.13.1` tags and digests inside `srx-verify` (`ADR-0008`).
* **Triad consistency:** Align sidecar versions together across `external-attacher`, `external-provisioner`, and `external-snapshotter`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes CSI external-attacher Effective Today

* Provides the official **`Apache-2.0`** Kubernetes CSI `VolumeAttachment` sidecar (`v4.13.1`, `196` stars, `209` forks, `8` issues) with `vendor/`, `OWNERS`, `SECURITY_CONTACTS`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps cluster storage sidecars strictly out-of-process (`ADR-0008`).
* **Digest receipts:** Tracks `v4.13.1` pins inside `srx-verify`.
* **Peer alignment:** Sits beside `external-provisioner` and `external-snapshotter` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Deploying mismatched CSI sidecar versions against production Kubernetes minor releases.
* Assuming root `SECURITY.md` exists when `SECURITY_CONTACTS` carries the policy pointer.
* Embedding Go Kubernetes storage sidecars inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-csi/external-attacher Repository (Apache-2.0)](https://github.com/kubernetes-csi/external-attacher)
* [external-attacher `v4.13.1` Release Notes](https://github.com/kubernetes-csi/external-attacher/releases/tag/v4.13.1)
* [external-attacher `SECURITY_CONTACTS`](https://github.com/kubernetes-csi/external-attacher/blob/master/SECURITY_CONTACTS)
* [external-attacher `LICENSE` (Apache-2.0)](https://github.com/kubernetes-csi/external-attacher/blob/master/LICENSE)

---

## Cross-References

* [CSI external-provisioner Dossier](../external-provisioner/README.md)
* [CSI external-snapshotter Dossier](../external-snapshotter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
