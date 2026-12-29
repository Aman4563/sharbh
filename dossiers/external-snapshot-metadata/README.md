# External Snapshot Metadata

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-csi/external-snapshot-metadata](https://github.com/kubernetes-csi/external-snapshot-metadata)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `container-storage-interface/spec v1.13.0`, `csi-lib-utils v0.25.0`, `external-snapshotter/v8 v8.7.1`, `external-snapshot-metadata/client v0.2.0`) Kubernetes CSI sidecar, `SnapshotMetadataService` CRD, and gRPC API (**Beta**, CSI Spec `1.10+`, min K8s `1.33`) (`cmd/`, `pkg/`, `proto/`, `client/`, `deploy/`, `vendor/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **External Snapshot Metadata** (`kubernetes-csi/external-snapshot-metadata`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-csi/external-snapshot-metadata` | SPDX `Apache-2.0` | release `v1.2.0` | stars `19` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | CSI sidecar binary (`cmd/`) and Go client SDK (`client/v1.2.0`) consuming gRPC APIs. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | No web UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `19` stars, `44` forks, `0` open issues, and `4` open PRs on `kubernetes-csi/external-snapshot-metadata` (`main` branch, HEAD `4255d73c85` committed `2026-12-01`, pushed `2026-12-28`).
* **Verified releases:** Latest **`v1.2.0`** plus Go client module **`client/v1.2.0`** (`2026-11-25`, **Beta**), preceded by `v1.1.0` (`2026-07-07`).
* **Platform requirements:** Requires **CSI Spec `1.10+`** and minimum **Kubernetes `1.33`**.
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; repository ships **`SECURITY.md`** and `SECURITY_CONTACTS`.

---

## Core Concepts and Technical Mechanisms

* **CSI snapshot metadata sidecar (`cmd/`):** Runs beside compatible CSI storage drivers to expose block-level changed-sector metadata over authenticated gRPC endpoints for efficient incremental backups.
* **`SnapshotMetadataService` CRD (`deploy/`):** Registers the Kubernetes custom resource advertising a CSI driver's snapshot metadata gRPC service endpoint, TLS CA bundle, and audience settings.
* **Protobuf & gRPC contract (`proto/`):** Defines wire-level RPC schemas for querying allocated and delta snapshot block ranges without mounting full volume copies.
* **Versioned Go client SDK (`client/`, `client/v1.2.0`):** Ships a dedicated client module so backup controllers discover `SnapshotMetadataService` records and stream metadata safely.
* **CSI specification alignment (`container-storage-interface/spec v1.13.0`):** Targets CSI Spec `1.10+` semantics built against `v1.13.0` definitions.
* **Shared CSI utilities (`csi-lib-utils v0.25.0`):** Reuses standard Kubernetes CSI sidecar connection, metrics, and leader/probe helpers.
* **Snapshotter integration (`external-snapshotter/v8 v8.7.1`):** Aligns with upstream `VolumeSnapshot` APIs and types from `external-snapshotter/v8 v8.7.1`.
* **Self-contained dependency tree (`vendor/`):** Vendors Go dependencies directly in-tree for reproducible offline and CI builds.
* **Delta base requirement (`spec.requireBaseSnapshotForDelta`, `v1.2.0`):** Adds `spec.requireBaseSnapshotForDelta` to enforce explicit base-snapshot validation when backup clients request incremental deltas.
* **Beta maturity & minimum cluster floor (CSI `1.10+`, K8s `1.33`):** Graduated into **Beta** status under `go 1.26.0`, requiring Kubernetes `1.33` or newer.
* **Governance and disclosure (`SECURITY.md`, `SECURITY_CONTACTS`):** Maintains Kubernetes CSI security contacts and disclosure docs with `0` open issues.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `external-snapshot-metadata` strictly as an optional external Kubernetes CSI backup **`Interop`** sidecar/API (`ADR-0008`).

```mermaid
flowchart LR
    Backup["Backup Controller (client/v1.2.0)"] --> CRD["SnapshotMetadataService CRD"]
    Backup -->|"TLS gRPC + Audience"| Sidecar["external-snapshot-metadata Sidecar (v1.2.0)"]
    Sidecar -->|"CSI Spec 1.10+ / Delta Base"| Driver["CSI Storage Driver (K8s 1.33+)"]
    Sharbh["Sharbh / srx-verify (CSI Interop)"] --> CRD
```

---

## Release Notes and Feature Evolution

* **`v1.2.0` & `client/v1.2.0` (`2026-11-25`, `main` `4255d73c85`, pushed `2026-12-28`, `19` stars, `Apache-2.0`, **Beta**):** Added `spec.requireBaseSnapshotForDelta`, aligned with `container-storage-interface/spec v1.13.0`, `external-snapshotter/v8 v8.7.1`, and `csi-lib-utils v0.25.0`.
* **`v1.1.0` (`2026-07-07`):** Prior Beta milestone preceding the `v1.2.0` delta-base validation field.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `SnapshotMetadataService` CRD manifests (`deploy/`), sidecar CLI flags (`cmd/`), `proto/` gRPC settings, and Go client config (`client/v1.2.0`).
* **Key `v1.2.0` schema field:** `spec.requireBaseSnapshotForDelta` controls whether delta queries must supply a valid base snapshot.
* **Trust scope:** Requires Kubernetes `1.33+` and CSI Spec `1.10+`; enforce TLS CA bundles and token audience validation on every gRPC metadata request, and follow `SECURITY.md` / `SECURITY_CONTACTS`.
* **Keybindings:** None; Kubernetes sidecar and gRPC API.

---

## Developer Workflow Analysis

1. **Confirm cluster floor:** Verify cluster runs **Kubernetes `1.33+`** with a CSI driver implementing **CSI Spec `1.10+`**.
2. **Deploy sidecar & CRD:** Apply `deploy/` manifests pinning `v1.2.0+` and configure `spec.requireBaseSnapshotForDelta` as required by the backup policy.
3. **Query changed blocks:** Use `client/v1.2.0` over authenticated gRPC to fetch incremental delta metadata from snapshots.
4. **Verify backup receipts:** Record snapshot IDs, base snapshot lineage, and byte delta summaries inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `19` stars, `44` forks, `0` open issues, and `4` open PRs on `kubernetes-csi/external-snapshot-metadata` (`Apache-2.0`).
* **Backup speedup ratio:** `Unmeasured` inside the Sharbh benchmark harness (depends on storage driver delta engine).
* **Idle RSS:** `Unmeasured` (in-cluster Go CSI sidecar).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `kubernetes-csi/external-snapshot-metadata`.
* **Governance strength:** Ships both `SECURITY.md` and `SECURITY_CONTACTS` under `kubernetes-csi` ownership with `0` open issues.
* **Beta API & floor constraint:** Remains **Beta** and requires Kubernetes `1.33+` plus CSI Spec `1.10+`; older clusters and legacy CSI drivers cannot adopt it directly.
* **Sensitive block-layout metadata:** Snapshot metadata reveals allocated block patterns and lineage; enforce strict gRPC TLS and token audience scoping.

---

## Architectural Trade-offs and Limitations

* **High backup efficiency vs. driver support:** Eliminates scanning full snapshot disks during backups, but delivers value only on CSI drivers implementing `1.10+` metadata RPCs.
* **Strict Kubernetes `1.33+` baseline:** Prevents adoption on older enterprise LTS clusters until control planes upgrade.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `kubernetes-csi`, `SECURITY.md`. | **Beta** maturity; `19` stars niche scale. |
| `spec.requireBaseSnapshotForDelta` (`v1.2.0`). | Requires K8s `1.33+` & CSI Spec `1.10+`. |

| Opportunities | Threats |
| :--- | :--- |
| Faster incremental K8s volume backups. | Slow driver rollout on older clusters. |
| Vendored builds (`vendor/`) aid air-gap. | Misconfigured gRPC audience/TLS settings. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `external-snapshot-metadata` strictly as an optional external Kubernetes CSI backup **`Interop`** sidecar/API (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | External Snapshot Metadata (`v1.2.0`) | TiDB Operator (`v2.2.0-alpha.14`) | Sonobuoy (`v0.57.6`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.0`) | Go (`go 1.27.0`) | Go (`go 1.26.11`) | Pure Rust |
| Primary role | CSI delta snapshot metadata | Distributed TiDB K8s operator | K8s conformance runner | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; lowers backup I/O and egress compute costs once clusters meet the K8s `1.33+` and CSI `1.10+` floor.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes vendor-neutral changed-block-tracking APIs across Kubernetes storage drivers using `SnapshotMetadataService`.
* **SRE / operator:** Shortens incremental backup windows and enforces explicit base snapshots via `spec.requireBaseSnapshotForDelta` (`v1.2.0`).
* **Developer:** Integrates backup controllers cleanly against the versioned Go SDK (`client/v1.2.0`) and `proto/` contracts.
* **Switching costs and lock-in:** Low — standard `kubernetes-csi` Beta API reduces proprietary vendor lock-in; migration friction involves upgrading clusters to K8s `1.33+`, and churn triggers include slow driver adoption or missing driver-side delta engines.

---

## STRIDE Threat Model

| Category | Risk in External Snapshot Metadata (`v1.2.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged backup client queries gRPC | Enforce Kubernetes token audience & TLS verification |
| **Tampering** | Invalid delta base snapshot lineage | Enable `spec.requireBaseSnapshotForDelta` (`v1.2.0`) |
| **Repudiation** | Unrecorded snapshot metadata access | Log backup lineage & RPC results in `srx-verify` |
| **Information Disclosure** | Exposed volume block allocation map | Restrict CRD/gRPC RBAC to backup service accounts |
| **Denial of Service** | Flooded metadata RPC requests | Apply sidecar limits & scoped client rate limits |
| **Elevation of Privilege** | Broad sidecar snapshot permissions | Scope `deploy/` RBAC strictly to snapshot resources |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Missing base snapshot on delta | Medium | Medium | Inconsistent incremental backup | `spec.requireBaseSnapshotForDelta` | Fall back to full snapshot & alert |
| Cluster below K8s `1.33` / CSI `1.10` | Medium | High | Sidecar refuses to start | Pre-flight version check | Upgrade cluster/driver or use full backups |
| Expired gRPC TLS cert / CA mismatch | Medium | Low | Blocked incremental backups | gRPC handshake failure | Rotate cert & update `SnapshotMetadataService` |
| `client` / sidecar version skew | Low | Low | RPC negotiation error | Dependency audit check | Pin aligned `v1.2.0` + `client/v1.2.0` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise Kubernetes storage vendors, backup ISVs, and stateful platform teams. |
| **Positioning & Messaging** | Standardized CSI Beta sidecar and gRPC API for incremental snapshot changed-block metadata. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-csi/external-snapshot-metadata` (`19` stars, `44` forks) and K8s CSI releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-governed Kubernetes CSI subproject. |
| **Sales Motion & Adoption Loop** | Adopted upstream by backup platforms (e.g., Velero-style tools) and CSI driver vendors. |
| **Ecosystem, Partnerships & Moats** | Official `kubernetes-csi` governance, `SECURITY_CONTACTS`, and `vendor/` build hygiene. |
| **Retention, Expansion & Risks** | Niche star count (`19`) and K8s `1.33+` floor gate rapid near-term uptake. |

### Sharbh Counter-GTM Playbook

* **Zero CSI sidecar bloat:** Keep storage-driver gRPC sidecars completely outside Sharbh's pure-Rust workspace.
* **Pre-flight gating:** Verify K8s `1.33+`, CSI `1.10+`, and `spec.requireBaseSnapshotForDelta` alignment inside `srx-verify` (`ADR-0008`).
* **Peer alignment:** Sits beside `tidb-operator` and `sonobuoy` in stateful Kubernetes verification.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes External Snapshot Metadata Effective Today

* Clean **`Apache-2.0`** `kubernetes-csi` Beta subproject (`19` stars, `44` forks, `0` open issues, `v1.2.0` + `client/v1.2.0`) built on `go 1.26.0`, `container-storage-interface/spec v1.13.0`, `external-snapshotter/v8 v8.7.1`, `csi-lib-utils v0.25.0`, `vendor/` reproducibility, `spec.requireBaseSnapshotForDelta`, `SECURITY.md`, and `SECURITY_CONTACTS`.

### 2. How Sharbh Outperforms or Uses It

* **External CSI `Interop`:** Keeps Kubernetes storage sidecars strictly out-of-process (`ADR-0008`).
* **Backup policy checks:** Records `v1.2.0` base-snapshot enforcement and cluster-floor verification (`K8s 1.33+`) in `srx-verify`.
* **Peer alignment:** Complements `tidb-operator` and stateful backup workflows.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Attempting incremental snapshot deltas without verifying base-snapshot lineage (`spec.requireBaseSnapshotForDelta`).
* Exposing snapshot block-layout gRPC services without strict TLS and token audience binding.
* Embedding Kubernetes CSI sidecar dependencies inside a local-first Rust ADE.

---

## Primary Sources

* [kubernetes-csi/external-snapshot-metadata Repository (Apache-2.0)](https://github.com/kubernetes-csi/external-snapshot-metadata)
* [External Snapshot Metadata `v1.2.0` Release Notes](https://github.com/kubernetes-csi/external-snapshot-metadata/releases/tag/v1.2.0)
* [External Snapshot Metadata Security Contacts](https://github.com/kubernetes-csi/external-snapshot-metadata/blob/main/SECURITY_CONTACTS)

---

## Cross-References

* [TiDB Operator Dossier](../tidb-operator/README.md)
* [Sonobuoy Dossier](../sonobuoy/README.md)
* [Kubernetes MCS API Dossier](../mcs-api/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
