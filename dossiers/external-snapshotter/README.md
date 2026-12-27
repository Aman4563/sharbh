# CSI external-snapshotter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-csi/external-snapshotter](https://github.com/kubernetes-csi/external-snapshotter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes CSI sidecar controller managing `VolumeSnapshot` CRDs (`cmd/`, `pkg/`, `client/`, `deploy/`, `examples/`, `hack/`, `release-tools/`, `vendor/`, `go.mod`, `go.sum`, `Makefile`, `CHANGELOG`, `CONTRIBUTING.md`, `LICENSE`, `OWNERS`, `OWNERS_ALIASES`, `README.md`, `SECURITY_CONTACTS`, `cloudbuild.yaml`, `code-of-conduct.md`, `.cloudbuild.sh`, `.prow.sh`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **CSI external-snapshotter** (`kubernetes-csi/external-snapshotter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-csi/external-snapshotter` | SPDX `Apache-2.0` | release `v8.7.1` | stars `650` | pushed `2026-12-22` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes CSI controller and sidecar (`cmd/`, `pkg/`) deployed via `deploy/` and `examples/`. |
| **TUI** | None | Headless Kubernetes CSI snapshot controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster storage snapshot controller; no bundled IDE extension. |
| **Web** | None | No web console; reference docs live in `README.md` and `examples/`. |
| **Mobile** | None | Cluster CSI snapshot sidecar only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `650` stars, `455` forks, and `19` open issues on `kubernetes-csi/external-snapshotter` (`master` branch).
* **Verified releases:** `v8.7.1` (`2026-11-23`), `client/v8.7.0` (`2026-10-13`), `v8.7.0` (`2026-10-13`), `client/v8.6.0` (`2026-06-02`), and `v8.6.0` (`2026-05-28`), pushed `2026-12-22`.
* **Security file observation:** Root tracks `SECURITY_CONTACTS`, `OWNERS`, and `OWNERS_ALIASES` (no root `SECURITY.md` observed on `HEAD`, while GitHub exposes `securityPolicyUrl`).
* **Vendored Go builds:** Commits `vendor/` and `release-tools/` alongside `go.mod` and `go.sum`.

---

## Core Concepts and Technical Mechanisms

* **CSI Snapshot CRD controller (`cmd/`, `pkg/`, `client/`):** Watches Kubernetes snapshot objects and invokes `CreateSnapshot`/`DeleteSnapshot` operations against CSI storage driver endpoints.
* **Mature `v8.x` release line (`v8.7.1`, `v8.7.0`, `client/v8.7.0`, `v8.6.0`, `client/v8.6.0`):** Ships paired controller and typed Go client module tags consistently.
* **Very high fork-to-star ratio (`455` forks across `650` stars):** Driven by nearly every CSI storage vendor embedding or tracking this canonical sidecar.
* **Tiny open backlog (`19` open issues):** Narrow spec-governed scope keeps maintenance disciplined and predictable.
* **Vendored dependencies (`vendor/`, `go.mod`, `go.sum`):** Enables reproducible offline builds inside air-gapped CI pipelines.
* **Shared CSI release plumbing (`release-tools/`, `cloudbuild.yaml`, `.cloudbuild.sh`, `.prow.sh`):** Aligns testing and releases with official Kubernetes CSI infrastructure.
* **Reference manifests (`deploy/`, `examples/`):** Supplies standard CRD definitions, RBAC specs, and snapshot samples.
* **Governance & contacts (`OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`, `code-of-conduct.md`):** Follows official Kubernetes CSI stewardship with `SECURITY_CONTACTS` instead of a root `SECURITY.md`.
* **Foundational storage layer:** Consumed underneath `Longhorn`, `OpenEBS`, `Velero`, and `Kanister` workflows.
* **Snapshot durability boundary:** Creates point-in-time volume snaps on the CSI backend; off-cluster replication remains the responsibility of backup tools.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of Kubernetes CSI sidecars and classifies **`Apache-2.0`** `CSI external-snapshotter` strictly as a remote cluster-storage **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CRD["VolumeSnapshot CRDs (client/)"] --> Snap["external-snapshotter (v8.7.1)"]
    Snap --> CSI["CSI Driver Endpoint (Longhorn / OpenEBS)"]
    Kan["Kanister / Velero Backups"] --> CRD
    Deploy["deploy/ & examples/"] --> Snap
    Sharbh["Sharbh / srx-verify (Snapshot Interop)"] --> Snap
```

---

## Release Notes and Feature Evolution

* **`v8.7.1` (`2026-11-23`, pushed `2026-12-22`, `650` stars, `Apache-2.0`):** Latest patch after paired `v8.7.0` / `client/v8.7.0` (`2026-10-13`) and `v8.6.0` / `client/v8.6.0` (`2026-05-28` / `2026-06-02`).
* **Gold-standard `v8.x` maturity:** Low defect count (`19` issues) across heavy downstream vendor consumption (`455` forks).
* **Synchronized client module:** Publishes `client/v8.x` tags cleanly for Go operators integrating snapshot CRDs.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/`, `examples/`, `client/`, `release-tools/`, `CHANGELOG`, and `go.mod`.
* **Security scope:** Restrict `VolumeSnapshotContent` deletion policies carefully to avoid accidental snapshot loss, scope controller RBAC to least privilege, pin `v8.7.1` image digests, and follow `SECURITY_CONTACTS` plus the GitHub security policy tab because no root `SECURITY.md` is present.
* **Keybindings:** None; headless Kubernetes CSI controller and sidecar.

---

## Developer Workflow Analysis

1. **Install `v8.7.1` CRDs and controller:** Keep CRD versions synced with CSI storage drivers (`Longhorn`, `OpenEBS`).
2. **Set `Retain` deletion policies:** Guard critical production snapshot contents from accidental namespace deletion.
3. **Pair with off-cluster backups:** Combine volume snapshots with `Kanister` or `Velero` for true disaster recovery.
4. **Archive receipts:** Record pinned `v8.7.1` digests and CSI driver compatibility inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `650` stars, `455` forks, and `19` open issues on `kubernetes-csi/external-snapshotter` (`Apache-2.0`).
* **Snapshot creation latency & sidecar RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY_CONTACTS`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **No root `SECURITY.md` observed:** Root uses Kubernetes CSI `SECURITY_CONTACTS` instead of a standalone `SECURITY.md`.
* **Crash-consistent vs. app-consistent:** Raw block snapshots alone do not quiesce active databases without hooks (`Kanister`).
* **Deletion policy hazard:** Misconfigured `Delete` policies can drop restore points when a PVC or namespace is removed.

---

## Architectural Trade-offs and Limitations

* **Standard CSI sidecar vs. `Kanister` / `K8up`:** Universal fast storage primitive (`v8.7.1`), lacks off-cluster encryption, retention policies, and app-level quiescing.
* **Vendor-neutral API vs. storage-driver maturity:** Actual snapshot speed and durability depend entirely on the underlying CSI driver.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cluster storage sidecars strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Canonical **`Apache-2.0`** CSI snapshotter (`v8.7.1`). | No off-cluster replication or app quiescing. |
| `455` forks, `19` issues, `vendor/`, `client/v8.7.0`. | No root `SECURITY.md` (`SECURITY_CONTACTS` only). |

| Opportunities | Threats |
| :--- | :--- |
| Core dependency of `Longhorn`, `OpenEBS`, `Velero`. | Cloud-specific snapshot APIs bypass K8s CRDs. |
| Paired `client/` tags simplify Go operator builds. | `Delete` policy typos risk snapshot loss. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `CSI external-snapshotter` as a foundational remote cluster-storage **`Interop`** target beside `Kanister`, `Longhorn`, and `OpenEBS` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | external-snapshotter (`v8.7.1`) | Kanister (`0.121.0`) | Longhorn | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI sidecar) | Go (controller) | Go (storage stack) | Pure Rust (`srx-verify`) |
| Primary focus | CSI snapshot CRDs | App-aware backup hooks | Replicated block HA | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay underlying storage snapshot capacity and off-cluster backup egress.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized Kubernetes-native volume snapshots across diverse storage backends (`v8.7.1`).
* **SRE / operator:** Wants deterministic `vendor/` builds, low issue churn (`19` issues), and predictable `v8.x` upgrades.
* **Developer:** Wants self-service point-in-time PVC snapshots declared simply in YAML.
* **Switching costs and lock-in:** Low at the API layer (standard CSI CRDs), higher inside underlying cloud/SAN snapshot storage.

---

## STRIDE Threat Model

| Category | Risk in external-snapshotter (`v8.7.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthorized caller binds foreign snapshot | Enforce strict namespace/owner RBAC |
| **Tampering** | Broad RBAC switches `Retain` to `Delete` | Gate snapshot classes behind GitOps |
| **Repudiation** | Missing audit of deleted snapshots | Export Kubernetes snapshot events |
| **Information Disclosure** | Cloned snapshot exposes tenant data | Restrict cross-namespace restore refs |
| **Denial of Service** | Uncapped snapshots exhaust disk pool | Enforce quota limits per namespace |
| **Elevation of Privilege** | Overbroad sidecar SA mutates cluster | Scope sidecar RBAC & pin `v8.7.1` digest |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Accidental `Delete` policy | High | Medium | Lost restore points | Class policy audit | Default to `Retain` & copy off-cluster |
| Unquiesced DB corruption | High | Medium | Broken restore image | Restore drill alert | Pair with `Kanister` app hooks |
| CRD/sidecar version skew | Medium | Medium | Ignored snapshot fields | Startup log error | Align CRDs with `v8.7.1` release |
| Storage pool exhaustion | High | Low | Write stalls on PVCs | Storage usage alert | Enforce snapshot retention quotas |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | CSI storage vendors, Kubernetes distro maintainers, and platform SRE teams globally. |
| **Positioning & Messaging** | Markets the official Kubernetes CSI sidecar for VolumeSnapshot CRDs (`kubernetes-csi/external-snapshotter`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`650` stars, `455` forks) and bundled into CSI driver charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); neutral Kubernetes CSI community standard. |
| **Sales Motion & Adoption Loop** | Adopted invisibly whenever teams install CSI-compliant Kubernetes storage drivers. |
| **Ecosystem, Partnerships & Moats** | `455` forks, `v8.7.1` maturity, official `kubernetes-csi` ownership, `vendor/`. |
| **Retention, Expansion & Risks** | Native cloud APIs exist, though CSI remains dominant inside Kubernetes. |

### Sharbh Counter-GTM Playbook

* **Zero local storage-sidecar bloat:** Keep developer laptops clean of Kubernetes CSI controllers.
* **Clean remote `Interop`:** Record pinned `v8.7.1` digests, `Retain` policies, and off-cluster pairing in `srx-verify` (`ADR-0008`).
* **Disaster-recovery honesty:** Never equate single-cluster volume snapshots with off-cluster backups.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes CSI external-snapshotter Effective Today

* Supplies the canonical **`Apache-2.0`** Kubernetes CSI snapshot sidecar (`v8.7.1`, `650` stars, `455` forks, `19` issues) with `client/v8.7.0`, `vendor/`, `release-tools/`, and `SECURITY_CONTACTS`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves CSI snapshot sidecars strictly out-of-process (`ADR-0008`).
* **Durability receipts:** Tracks pinned `v8.7.1` digests, `Retain` defaults, and `SECURITY_CONTACTS` inside `srx-verify`.
* **Peer alignment:** Sits beside `Kanister`, `Longhorn`, and `OpenEBS` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Treating local crash-consistent snapshots as complete off-cluster disaster recovery.
* Defaulting snapshot deletion policies to destructive `Delete` on critical namespaces.
* Coupling local developer ADE binaries to cluster CSI sidecars.

---

## Primary Sources

* [kubernetes-csi/external-snapshotter Repository (Apache-2.0)](https://github.com/kubernetes-csi/external-snapshotter)
* [external-snapshotter `v8.7.1` Release Notes](https://github.com/kubernetes-csi/external-snapshotter/releases/tag/v8.7.1)
* [external-snapshotter `LICENSE` (Apache-2.0)](https://github.com/kubernetes-csi/external-snapshotter/blob/master/LICENSE)
* [external-snapshotter `SECURITY_CONTACTS`](https://github.com/kubernetes-csi/external-snapshotter/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [Kanister Dossier](../kanister/README.md)
* [Longhorn Dossier](../longhorn/README.md)
* [OpenEBS Dossier](../openebs/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
