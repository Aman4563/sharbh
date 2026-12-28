# CSI External Resizer

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-csi/external-resizer](https://github.com/kubernetes-csi/external-resizer)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes CSI volume expansion sidecar (`cmd/`, `deploy/`, `pkg/`, `release-tools/`, `vendor/`, `CHANGELOG/`, `Dockerfile`, `Makefile`, `cloudbuild.yaml`, `.cloudbuild.sh`, `.prow.sh`, `OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **CSI External Resizer** (`kubernetes-csi/external-resizer`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-csi/external-resizer` | SPDX `Apache-2.0` | release `v2.3.1` | stars `148` | pushed `2026-12-21` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster CSI controller sidecar (`cmd/`, `pkg/`) deployed beside storage drivers via `deploy/`. |
| **TUI** | None | Headless Kubernetes volume-expansion sidecar only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Storage controller sidecar; no bundled IDE extension. |
| **Web** | None | No web UI. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `148` stars, `169` forks, and `5` open issues on `kubernetes-csi/external-resizer` (`master` branch).
* **Verified releases:** `v2.3.1` (`2026-11-23`), `v2.3.0` (`2026-09-25`), `v2.2.1` (`2026-06-29`), `v2.2.0` (`2026-05-28`), and `v2.1.0` (`2026-02-12`), pushed `2026-12-21`.
* **Build & governance files:** Ships `OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`, `CHANGELOG/`, `Dockerfile`, `Makefile`, `cloudbuild.yaml`, `.cloudbuild.sh`, `.prow.sh`, `cmd/`, `deploy/`, `pkg/`, `release-tools/`, and `vendor/`.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed**; GitHub exposes `securityPolicyUrl`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **PVC resize watcher (`cmd/`, `pkg/`):** Watches Kubernetes `PersistentVolumeClaim` objects and invokes the CSI `ControllerExpandVolume` RPC when requested capacity grows.
* **Reference RBAC & deployment YAML (`deploy/`):** Ships minimal sidecar RBAC templates and controller manifests.
* **Shared CSI release tooling (`release-tools/`, `CHANGELOG/`):** Reuses standard `kubernetes-csi` build, verification, and release conventions.
* **Vendored Go dependencies (`vendor/`):** Pins dependency sources inside the repository tree for reproducible builds.
* **Upstream CI pipelines (`cloudbuild.yaml`, `.cloudbuild.sh`, `.prow.sh`):** Runs Kubernetes Prow and Cloud Build checks.
* **SIG Storage ownership (`OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`):** Maintained under official Kubernetes CSI governance.
* **Steady `v2.x` cadence (`v2.3.1`, `v2.3.0`, `v2.2.1`, `v2.2.0`, `v2.1.0`):** Five releases shipped across ten months through November `2026`, with pushes on `2026-12-21`.
* **Very low open backlog (`5` open issues across `148` stars):** Narrow single-purpose sidecar with stable behavior.
* **Security contact layout:** Ships `SECURITY_CONTACTS` and GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Complements `external-provisioner`, `external-attacher`, `external-snapshotter`, `node-driver-registrar`, & `aws-ebs-csi-driver`:** Completes the standard `kubernetes-csi` sidecar matrix.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `CSI External Resizer` strictly as an optional storage sidecar **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    PVC["Expanded PVC Spec"] --> Res["external-resizer (v2.3.1)"]
    Res --> Drv["aws-ebs-csi-driver Controller"]
    Drv --> Vol["Underlying Cloud Volume"]
    Ext["external-provisioner and attacher"] --> Drv
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> Res
```

---

## Release Notes and Feature Evolution

* **`v2.3.1` (`2026-11-23`, pushed `2026-12-21`, `148` stars, `Apache-2.0`):** Latest patch release after `v2.3.0` (`2026-09-25`), `v2.2.1` (`2026-06-29`), `v2.2.0` (`2026-05-28`), and `v2.1.0` (`2026-02-12`).
* **Consistent quarterly pace:** Reliable `v2.x` maintenance aligned with Kubernetes storage releases.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/`, `CHANGELOG/`, and sidecar CLI flags pointing to the CSI Unix socket and leader-election settings.
* **Security scope:** Keep `deploy/` RBAC scoped strictly to PVC/PV expansion, run pinned `v2.3.1` digests inside driver controller pods, set ResourceQuotas to cap unbounded expansion requests, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless CSI sidecar.

---

## Developer Workflow Analysis

1. **Pin sidecar digest (`v2.3.1`):** Align image version with the target Kubernetes minor release and CSI driver.
2. **Apply least-privilege RBAC (`deploy/`):** Restrict controller permissions to required PVC/PV/event resources.
3. **Verify online expansion:** Test resizing a sample PVC with `allowVolumeExpansion: true` in staging.
4. **Archive receipts:** Store `v2.3.1` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `148` stars, `169` forks, and `5` open issues on `kubernetes-csi/external-resizer` (`Apache-2.0`).
* **Resize latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go CSI sidecar).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-csi/external-resizer`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` with GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Quota / cost amplification:** Without storage `ResourceQuota` limits, accidental or abused PVC edits can trigger irreversible cloud volume growth.
* **Driver compatibility skew:** Mismatched sidecar and driver versions can leave PVCs stuck in `Resizing` state.

---

## Architectural Trade-offs and Limitations

* **Sidecar `external-resizer` vs. driver-embedded logic:** Standardizes CSI expansion across every vendor driver, adding one more sidecar container per controller deployment (`v2.3.1`).
* **Go sidecar vs. pure Rust:** Official `kubernetes-csi` component, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps storage sidecars out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v2.3.1`, zero advisories. | Small standalone visibility (`148` stars). |
| `5` open issues, `SECURITY_CONTACTS`. | No root `SECURITY.md`; irreversible grow risk. |

| Opportunities | Threats |
| :--- | :--- |
| Completes `kubernetes-csi` sidecar matrix. | CSI driver skew stalls `Resizing` PVCs. |
| Active commits pushed `2026-12-21`. | Unbounded PVC edits inflate cloud bills. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `CSI External Resizer` strictly as an optional external storage sidecar **`Interop`** target paired with storage quotas (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | external-resizer (`v2.3.1`) | external-provisioner | aws-ebs-csi-driver (`v1.70.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Sidecar) | Go (Sidecar) | Go (CSI Driver) | Pure Rust (`srx-verify`) |
| Primary role | Volume expansion | Volume provisioning | AWS EBS storage | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage driver-sidecar compatibility and storage quotas.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Packages compliant online/offline volume expansion into CSI storage drivers (`v2.3.1`).
* **SRE / operator:** Expands stateful database PVCs safely without rebuilding volumes from backups.
* **Developer:** Requests extra disk space declaratively via standard PVC YAML edits.
* **Switching costs and lock-in:** Low — standard Kubernetes CSI sidecar protocol.

---

## STRIDE Threat Model

| Category | Risk in external-resizer (`v2.3.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue container mimics driver socket | Keep CSI socket strictly pod-local |
| **Tampering** | Modified sidecar image alters RPCs | Pin immutable `v2.3.1` image digests |
| **Repudiation** | Missing record of sidecar version | Store `v2.3.1` digests inside `srx-verify` |
| **Information Disclosure** | Over-broad RBAC reads unrelated objects | Apply minimal `deploy/` RBAC rules |
| **Denial of Service** | Cloud resize quota hit stalls PVC | Enforce namespace storage `ResourceQuota` |
| **Elevation of Privilege** | Over-privileged controller pod | Drop unneeded capabilities & run non-root |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unbounded PVC growth | High | Medium | Surprise cloud bill | Quota / cost alert | Cap namespace `ResourceQuota` |
| Stuck `Resizing` PVC | High | Low | Deferred filesystem grow | PVC condition alert | Check node plugin & driver logs |
| Sidecar version skew | Medium | Low | Failed expansion RPC | Sidecar error log | Align `v2.3.1` with CSI driver |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` / policy URL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | CSI driver vendors and platform teams operating dynamic Kubernetes storage. |
| **Positioning & Messaging** | Official `kubernetes-csi` sidecar watching PVCs and invoking CSI volume expansion RPCs. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-csi/external-resizer` (`148` stars) and vendor CSI charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Kubernetes SIG Storage project. |
| **Sales Motion & Adoption Loop** | Bundled inside upstream CSI drivers such as `aws-ebs-csi-driver`. |
| **Ecosystem, Partnerships & Moats** | `release-tools/`, `SECURITY_CONTACTS`, `5` open issues, zero advisories. |
| **Retention, Expansion & Risks** | Very low standalone visibility (`148` stars) as an embedded sidecar. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave CSI sidecars external.
* **Verified storage `Interop`:** Record `v2.3.1` digests inside `srx-verify` (`ADR-0008`).
* **Cost-guarded expansion:** Require storage `ResourceQuota` policies alongside dynamic resizers.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes CSI External Resizer Effective Today

* Offers the official **`Apache-2.0`** Kubernetes CSI volume-expansion sidecar (`v2.3.1`, `148` stars, `169` forks, `5` issues) with `SECURITY_CONTACTS`, `release-tools/`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go CSI sidecars strictly out-of-process (`ADR-0008`).
* **Sidecar receipts:** Tracks `v2.3.1` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `external-provisioner`, `external-attacher`, `external-snapshotter`, `node-driver-registrar`, and `aws-ebs-csi-driver`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Enabling unconstrained PVC expansion without namespace storage quotas.
* Mixing unpinned sidecar tags across CSI driver upgrades.
* Embedding Go storage sidecars inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-csi/external-resizer Repository (Apache-2.0)](https://github.com/kubernetes-csi/external-resizer)
* [external-resizer `v2.3.1` Release Notes](https://github.com/kubernetes-csi/external-resizer/releases/tag/v2.3.1)
* [external-resizer `SECURITY_CONTACTS`](https://github.com/kubernetes-csi/external-resizer/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [External Provisioner Dossier](../external-provisioner/README.md)
* [External Attacher Dossier](../external-attacher/README.md)
* [External Snapshotter Dossier](../external-snapshotter/README.md)
* [Node Driver Registrar Dossier](../node-driver-registrar/README.md)
* [AWS EBS CSI Driver Dossier](../aws-ebs-csi-driver/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
