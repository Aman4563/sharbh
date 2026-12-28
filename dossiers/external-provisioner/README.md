# CSI external-provisioner

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-csi/external-provisioner](https://github.com/kubernetes-csi/external-provisioner)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes CSI sidecar controller (`cmd/`, `pkg/`, `deploy/`, `doc/`, `examples/`, `extras/`, `release-tools/`, `test/`, `vendor/`, `OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`, `CHANGELOG`, `cloudbuild.yaml`, `run_prov.sh`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **CSI external-provisioner** (`kubernetes-csi/external-provisioner`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-csi/external-provisioner` | SPDX `Apache-2.0` | release `v6.4.1` | stars `421` | pushed `2026-12-21` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster CSI sidecar binary (`cmd/csi-provisioner`) deployed beside storage drivers; not a developer CLI. |
| **TUI** | None | Headless Kubernetes sidecar controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster storage sidecar; no bundled IDE extension. |
| **Web** | None | Docs maintained under `doc/` and Kubernetes CSI references. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `421` stars, `401` forks, and `22` open issues on `kubernetes-csi/external-provisioner` (`master` branch).
* **Verified releases:** `v6.4.1` (`2026-11-23`), `v6.4.0` (`2026-10-09`), `v6.2.1` (`2026-08-10`), `v6.1.2` (`2026-08-10`), and `v6.0.2` (`2026-08-10`), pushed `2026-12-21`.
* **Governance & build hygiene:** Tracks `OWNERS`, `OWNERS_ALIASES`, `release-tools/`, `cloudbuild.yaml`, `vendor/`, and `CHANGELOG`.
* **Security reporting note:** Root publishes `SECURITY_CONTACTS` (**no root `SECURITY.md` observed**; GitHub exposes `securityPolicyUrl`); `0` published GitHub Security Advisories as of `2026-12-28`.

---

## Core Concepts and Technical Mechanisms

* **Dynamic CSI volume provisioning (`cmd/`, `pkg/`):** Watches Kubernetes `PersistentVolumeClaim` objects and invokes gRPC `CreateVolume` / `DeleteVolume` calls on co-located CSI drivers.
* **Vendored Go builds (`vendor/`):** Pins transitive dependencies inside the repository for reproducible CSI sidecar builds.
* **Multi-branch release maintenance (`v6.4.1`, `v6.4.0`, `v6.2.1`, `v6.1.2`, `v6.0.2`):** Ships coordinated patch updates across active `v6.x` minor branches on `2026-08-10` through `2026-11-23`.
* **Shared CSI release harness (`release-tools/`, `cloudbuild.yaml`):** Standardizes image builds and verification across `kubernetes-csi` repositories.
* **Deployment manifests & examples (`deploy/`, `examples/`, `extras/`):** Provides reference RBAC rules and sidecar YAML templates.
* **SIG-Storage ownership (`OWNERS`, `OWNERS_ALIASES`):** Maintains formal Kubernetes reviewer governance and nearly 1:1 fork-to-star participation (`401` forks / `421` stars).
* **Security contact roster (`SECURITY_CONTACTS`):** Uses Kubernetes `SECURITY_CONTACTS` instead of a root `SECURITY.md` file.
* **Local dev helper (`run_prov.sh`):** Includes a helper script for driver testing alongside `test/`.
* **Complements `external-snapshotter`:** Pairs dynamic volume creation with `external-snapshotter` lifecycle backups.
* **Supports storage drivers (`longhorn`, `openebs`):** Runs as a standard sidecar beside third-party CSI storage backends.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `CSI external-provisioner` strictly as an optional remote cluster storage **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    PVC["Kubernetes PVC Events"] --> Prov["external-provisioner (v6.4.1)"]
    Prov --> Drv["CSI Driver Socket (gRPC)"]
    Drv --> Back["longhorn / openebs Storage"]
    Snap["external-snapshotter"] --> Drv
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> Prov
```

---

## Release Notes and Feature Evolution

* **`v6.4.1` (`2026-11-23`, pushed `2026-12-21`, `421` stars, `Apache-2.0`):** Latest patch after `v6.4.0` (`2026-10-09`) plus backports `v6.2.1`, `v6.1.2`, and `v6.0.2` (`2026-08-10`).
* **Active backport discipline:** Maintains multiple concurrent `v6.x` patch lines for storage-driver compatibility.
* **Fresh December commits:** Pushes landed on `2026-12-21`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/`, `examples/`, `extras/`, `release-tools/`, `SECURITY_CONTACTS`, and `vendor/`.
* **Security scope:** Restrict RBAC templates from `deploy/` to required volume resources, mount the CSI Unix socket inside shared pod volumes with tight permissions, pin `v6.4.1` image digests, and follow `SECURITY_CONTACTS` / GitHub `securityPolicyUrl` (no root `SECURITY.md` observed).
* **Keybindings:** None; headless CSI sidecar controller.

---

## Developer Workflow Analysis

1. **Pin sidecar digest (`v6.4.1`):** Lock container image digests matching the target Kubernetes and CSI driver matrix.
2. **Audit `deploy/` RBAC:** Remove unnecessary cluster permissions before applying driver manifests.
3. **Verify PVC round-trip:** Test dynamic volume create, mount, and reclaim paths in staging (`test/`).
4. **Archive receipts:** Store sidecar digests and `v6.4.1` tags inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `421` stars, `401` forks, and `22` open issues on `kubernetes-csi/external-provisioner` (`Apache-2.0`).
* **Provisioning latency & throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (remote in-cluster Go sidecar).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-csi/external-provisioner`.
* **No root `SECURITY.md` observed:** Relies on `SECURITY_CONTACTS` and GitHub's `securityPolicyUrl` for Kubernetes Security Response Committee reporting.
* **Privileged socket boundary:** Sidecar communicates directly over the CSI gRPC Unix socket and manages cluster-wide `PersistentVolume` objects.
* **Version matrix coupling:** Mismatched `v6.x` sidecar versions against Kubernetes minor releases can stall dynamic provisioning.

---

## Architectural Trade-offs and Limitations

* **Standard `external-provisioner` vs. bespoke drivers:** Shares Kubernetes CSI lifecycle logic (`release-tools/`, `vendor/`), reducing duplicated driver code at the cost of extra sidecar pods.
* **Go sidecar vs. pure Rust:** Canonical Kubernetes SIG-Storage runtime, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps CSI sidecars strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official **`Apache-2.0`** SIG-Storage sidecar (`v6.4.1`). | No root `SECURITY.md` (uses `SECURITY_CONTACTS`). |
| `vendor/`, `401` forks, active `v6.x` backports. | Tightly coupled to Kubernetes & driver matrix. |

| Opportunities | Threats |
| :--- | :--- |
| Standardizes storage beside `external-snapshotter`. | Sidecar sprawl increases per-driver maintenance. |
| Powers `longhorn` and `openebs` provisioning. | Managed cloud CSI hides upstream versioning. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `CSI external-provisioner` strictly as an optional remote cluster storage **`Interop`** target beside `external-snapshotter` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | external-provisioner (`v6.4.1`) | external-snapshotter | longhorn | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI sidecar) | Go (CSI sidecar) | Go (Storage platform) | Pure Rust (`srx-verify`) |
| Primary role | Dynamic PV creation | Volume snapshots | Distributed block storage | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund storage backend capacity, sidecar upgrades, and RBAC audits.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized, vendored dynamic volume provisioning across Kubernetes storage drivers (`v6.4.1`).
* **SRE / operator:** Wants coordinated `v6.x` security backports and predictable PVC reclaim semantics.
* **Developer:** Wants dynamic `PersistentVolumeClaim` binding to work reliably without manual storage ops.
* **Switching costs and lock-in:** Low — implements open Kubernetes CSI gRPC APIs decoupled from specific vendors.

---

## STRIDE Threat Model

| Category | Risk in external-provisioner (`v6.4.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue process writes to CSI Unix socket | Restrict socket dir & pod security context |
| **Tampering** | Compromised sidecar alters PV bindings | Pin signed `v6.4.1` digests from SIG-Storage |
| **Repudiation** | Missing record of PV provisioning runs | Audit K8s events & pin digests in `srx-verify` |
| **Information Disclosure** | Cross-tenant secrets passed in params | Scope `StorageClass` secret refs per namespace |
| **Denial of Service** | PVC flood exhausts backend storage | Enforce namespace `ResourceQuota` limits |
| **Elevation of Privilege** | Overbroad cluster RBAC on sidecar | Minimize verbs in `deploy/` RBAC roles |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Version skew stalls PVCs | High | Medium | Pods stuck `Pending` | Sidecar gRPC error logs | Align `v6.x` sidecar with K8s |
| Orphaned backend volume | Medium | Medium | Storage cost leak | Backend vs PV audit | Reconcile or delete orphan |
| StorageClass secret misuse | High | Low | Cross-tenant data access | RBAC & audit check | Restrict namespace secret refs |
| Quota-less PVC storm | Medium | Low | Full storage pool | Pool capacity alert | Add `ResourceQuota` & expand |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes storage driver authors, platform teams, and SREs running CSI-backed clusters. |
| **Positioning & Messaging** | Official Kubernetes CSI sidecar controller for dynamic volume provisioning and deletion. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-csi/external-provisioner` (`421` stars, `401` forks) and driver Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community SIG-Storage governance. |
| **Sales Motion & Adoption Loop** | Bundled automatically inside third-party CSI driver manifests (`longhorn`, `openebs`). |
| **Ecosystem, Partnerships & Moats** | `OWNERS`, `release-tools/`, `vendor/`, multi-branch `v6.x` backports. |
| **Retention, Expansion & Risks** | Sidecar-to-Kubernetes version skew and lack of root `SECURITY.md` require clear operator docs. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave CSI sidecars external.
* **Clean storage `Interop`:** Record sidecar image digests and `v6.4.1` tags inside `srx-verify` (`ADR-0008`).
* **Quota-first hygiene:** Require namespace `ResourceQuota` alongside dynamic `StorageClass` specs.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes CSI external-provisioner Effective Today

* Provides the canonical **`Apache-2.0`** Kubernetes CSI dynamic-provisioning sidecar (`v6.4.1`, `421` stars, `401` forks, `22` issues) with `vendor/`, `OWNERS`, `SECURITY_CONTACTS`, active `v6.x` backports, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps cluster storage sidecars strictly out-of-process (`ADR-0008`).
* **Matrix receipts:** Tracks `v6.4.1` tags and container digests inside `srx-verify`.
* **Peer alignment:** Sits beside `external-snapshotter`, `longhorn`, and `openebs` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Deploying CSI sidecars without matching Kubernetes minor-version compatibility pins.
* Relying on root `SECURITY.md` assumptions when `SECURITY_CONTACTS` carries the policy pointer.
* Embedding Go Kubernetes storage sidecars inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-csi/external-provisioner Repository (Apache-2.0)](https://github.com/kubernetes-csi/external-provisioner)
* [external-provisioner `v6.4.1` Release Notes](https://github.com/kubernetes-csi/external-provisioner/releases/tag/v6.4.1)
* [external-provisioner `SECURITY_CONTACTS`](https://github.com/kubernetes-csi/external-provisioner/blob/master/SECURITY_CONTACTS)
* [external-provisioner `LICENSE` (Apache-2.0)](https://github.com/kubernetes-csi/external-provisioner/blob/master/LICENSE)

---

## Cross-References

* [CSI external-snapshotter Dossier](../external-snapshotter/README.md)
* [Longhorn Dossier](../longhorn/README.md)
* [OpenEBS Dossier](../openebs/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
