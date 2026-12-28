# NFS Subdir External Provisioner

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/nfs-subdir-external-provisioner](https://github.com/kubernetes-sigs/nfs-subdir-external-provisioner)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26` / `go1.26.0` runtime; GitHub reports `Shell` primary language from scripts and packaging) Kubernetes dynamic NFS subdirectory provisioner (`cmd/nfs-subdir-external-provisioner/provisioner.go`, `charts/`, `deploy/`, `docker/`, `vendor/`, `CHANGELOG.md`, `Dockerfile`, `Dockerfile.multiarch`, `Makefile`, `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `SECURITY_CONTACTS`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **NFS Subdir External Provisioner** (`kubernetes-sigs/nfs-subdir-external-provisioner`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/nfs-subdir-external-provisioner` | SPDX `Apache-2.0` | release `nfs-subdir-external-provisioner-4.0.18` | stars `3054` | pushed `2026-11-16` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes external provisioner controller (`cmd/nfs-subdir-external-provisioner/provisioner.go`); installed via `charts/` or `deploy/`. |
| **TUI** | None | Headless Kubernetes storage provisioner controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster storage controller; no bundled IDE extension. |
| **Web** | None | Repository README and Helm chart docs under `charts/nfs-subdir-external-provisioner/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3054` stars, `835` forks, and `4` open issues on `kubernetes-sigs/nfs-subdir-external-provisioner` (`master` branch, HEAD `05abcf2e0` committed `2026-11-16`).
* **Verified releases:** Latest release **`nfs-subdir-external-provisioner-4.0.18`** (`2023-03-13`), after `4.0.17` (`2022-08-03`), `4.0.16` (`2022-02-10`), and `4.0.15` (`2022-01-27`) — roughly a **44-month tag gap** compared with the `2026-11-16` push.
* **Environment variables & runtime constants:** Reads `PROVISIONER_NAME`, `NFS_SERVER`, and `NFS_PATH`; mounts target exports at `/persistentvolumes`; uses annotation prefix `k8s-sigs.io`.
* **Container image & origin:** Publishes `registry.k8s.io/sig-storage/nfs-subdir-external-provisioner` and migrated from `kubernetes-incubator/external-storage/tree/master/nfs-client` (`kubernetes-retired/external-storage`); retains `nfs-client-provisioner` in legacy deployment manifests.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **External provisioner library (`sigs.k8s.io/sig-storage-lib-external-provisioner/v6/controller`):** Watches Kubernetes `PersistentVolumeClaim` objects and creates `PersistentVolume` objects against an existing NFS server.
* **Subdirectory naming (`cmd/nfs-subdir-external-provisioner/provisioner.go`):** Provisions directories formatted as `${namespace}-${pvcName}-${pvName}` under `/persistentvolumes`.
* **Path pattern interpolation:** Parses `${.PVC.(labels|annotations).*|...}` expressions via regular expression matching to construct custom directory templates.
* **Multi-arch container packaging (`Dockerfile`, `Dockerfile.multiarch`, `cloudbuild.yaml`):** Builds container images for multiple architectures with vendored dependencies under `vendor/`.
* **Helm chart distribution (`charts/nfs-subdir-external-provisioner/`):** Installs `StorageClass`, RBAC, `Deployment`, and NFS server settings cleanly.
* **Maintenance cadence (`go 1.26` vs. `4.0.18` tag):** Dependency updates push to `master` through `2026-11-16`, while the latest tagged release stays at `2023-03-13`.
* **Testing gap:** Upstream `README.md` notes automated end-to-end tests remain pending after the migration from `kubernetes-incubator/external-storage`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `NFS Subdir External Provisioner` strictly as an optional legacy external **`Interop`** storage target (`ADR-0008`).

```mermaid
flowchart LR
    PVC["Kubernetes PVC"] --> Ctrl["nfs-subdir-external-provisioner (4.0.18)"]
    Ctrl --> Match["Path pattern regex (.PVC labels/annotations)"]
    Match --> Mount["NFS Export (/persistentvolumes)"]
    Mount --> PV["Dynamic PV (namespace-pvc-pv)"]
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> Ctrl
```

---

## Release Notes and Feature Evolution

* **`nfs-subdir-external-provisioner-4.0.18` (`2023-03-13`, pushed `2026-11-16`, `3054` stars, `Apache-2.0`):** Latest published release tag, continuing the `4.0.x` line after `4.0.17` (`2022-08-03`), `4.0.16` (`2022-02-10`), and `4.0.15` (`2022-01-27`).
* **Post-release maintenance gap:** `master` advanced to `05abcf2e0` (`2026-11-16`) with `go 1.26` / `go1.26.0` in `go.mod`, leaving an approximately 44-month gap between the last tagged release and current commits.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/nfs-subdir-external-provisioner/`, `deploy/`, and Kubernetes `StorageClass` parameters.
* **Key environment variables:** `PROVISIONER_NAME` (provisioner identifier), `NFS_SERVER` (existing NFS server host), and `NFS_PATH` (exported base path mounted at `/persistentvolumes`).
* **Security scope:** Restrict NFS export ACLs to authorized cluster subnets, pin immutable container image digests, avoid unvalidated PVC label/annotation characters in custom path templates, and note the ~44-month gap since `4.0.18` alongside **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes controller.

---

## Developer Workflow Analysis

1. **Provision existing NFS server:** Expose an NFS export reachable from cluster worker nodes before installing the chart.
2. **Install via Helm or Kustomize:** Configure `nfs.server` and `nfs.path` inside `charts/nfs-subdir-external-provisioner/`.
3. **Evaluate migration to CSI:** Compare `nfs-subdir-external-provisioner` against `csi-driver-nfs` (`v4.13.6`) for new clusters needing snapshots, cloning, and active releases.
4. **Archive receipts:** Store pinned image digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3054` stars, `835` forks, and `4` open issues on `kubernetes-sigs/nfs-subdir-external-provisioner` (`Apache-2.0`).
* **Provisioning latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go controller process).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/nfs-subdir-external-provisioner`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` without a root `SECURITY.md`.
* **Stale release cadence:** The latest tagged release dates to `2023-03-13` (`nfs-subdir-external-provisioner-4.0.18`), even though `master` received pushes through `2026-11-16`.
* **No CSI capabilities & missing e2e suite:** Lacks CSI snapshots and cloning, and upstream `README.md` notes automated e2e tests remain pending.

---

## Architectural Trade-offs and Limitations

* **Legacy external provisioner vs. CSI driver (`csi-driver-nfs`):** Simpler single-Deployment setup for existing NFS shares, but lacks CSI snapshots, cloning, and active tagged releases.
* **Go controller vs. pure Rust:** Kept strictly outside Sharbh's pure-Rust runtime (`ADR-0008`).
* **Shared root NFS export vs. isolated per-volume auth:** All dynamic subdirectories live beneath one mounted export path (`/persistentvolumes`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `3054` stars, simple Deployment setup. | ~44-month gap since `4.0.18` tag (`2023-03-13`). |
| Supports custom PVC label/annotation path patterns. | No CSI snapshots/cloning; pending e2e test suite. |

| Opportunities | Threats |
| :--- | :--- |
| Clear migration path to `csi-driver-nfs` (`v4.13.6`). | Container base-image drift without new tagged releases. |
| Broad installed base across homelab and dev clusters. | Unsanitized export ACLs expose sibling PVC directories. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `NFS Subdir External Provisioner` strictly as a legacy external **`Interop`** target and prefer `csi-driver-nfs` (`v4.13.6`) for new deployments (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | nfs-subdir-provisioner (`4.0.18`) | csi-driver-nfs (`v4.13.6`) | csi-driver-smb (`v1.20.4`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (External Provisioner) | Go (CSI Driver) | Go (CSI Driver) | Pure Rust (`srx-verify`) |
| Primary role | Legacy dynamic NFS subdirs | GA NFSv3/NFSv4 CSI | GA Linux/Windows SMB CSI | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams run and patch their own NFS server plus track base-image CVEs manually between infrequent tags.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Homelab / dev platform operator:** Adds ReadWriteMany dynamic PVCs on top of an existing NFS server without configuring a full CSI stack.
* **Platform engineer maintaining legacy clusters:** Keeps existing `nfs-client-provisioner` StorageClasses operating during phased upgrades.
* **Switching costs and lock-in:** Low — subdirectories reside directly on the NFS export, simplifying migration to `csi-driver-nfs` with static or re-imported PVs.

---

## STRIDE Threat Model

| Category | Risk in nfs-subdir-external-provisioner (`4.0.18`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue node mounts open NFS export | Restrict NFS server export ACLs by subnet/host |
| **Tampering** | Path template manipulation via PVC metadata | Validate allowed `StorageClass` path templates |
| **Repudiation** | Unversioned image rollouts across ~44-month tag gap | Pin container image digests in `srx-verify` |
| **Information Disclosure** | Single mounted parent path exposes sibling dirs | Isolate namespaces with separate exports or `csi-driver-nfs` |
| **Denial of Service** | Exhausted NFS server space or IOPS | Apply Kubernetes PVC quotas and NFS server quotas |
| **Elevation of Privilege** | Permissive NFS `no_root_squash` exports | Enforce `root_squash` and narrow container RBAC |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stale base image between tags | Medium | High | Cluster controller CVE exposure | Container image scan | Rebuild pinned digest or migrate to `csi-driver-nfs` |
| Unreachable NFS server | High | Medium | Pods stall in `ContainerCreating` | Provisioner logs & events | Restore NFS connectivity & remount |
| Missing e2e test regression | Medium | Medium | Broken PVC template behavior | Staging smoke test | Roll back digest & pin config |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | DevOps engineers and homelab operators with existing NFS servers needing quick RWX PVCs. |
| **Positioning & Messaging** | Lightweight Kubernetes SIG Storage dynamic subdirectory provisioner for existing NFS exports. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/nfs-subdir-external-provisioner` (`3054` stars) and Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-maintained under Kubernetes SIG Storage. |
| **Sales Motion & Adoption Loop** | Drop-in `helm install` with `nfs.server` and `nfs.path` flags. |
| **Ecosystem, Partnerships & Moats** | Large legacy install base from `kubernetes-incubator/external-storage`. |
| **Retention, Expansion & Risks** | Aging `4.0.18` release tag and active migration toward `csi-driver-nfs`. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave NFS provisioners external.
* **Verified storage `Interop`:** Record pinned digests inside `srx-verify` (`ADR-0008`).
* **Steer new clusters to CSI:** Flag the ~44-month release gap and recommend `csi-driver-nfs` (`v4.13.6`) when teams adopt new storage.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes NFS Subdir External Provisioner Effective Today

* Provides a widely adopted **`Apache-2.0`** external provisioner (`3054` stars, `835` forks, `4` open issues) that turns any existing NFS export into dynamic Kubernetes PVCs with minimal setup.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Kubernetes storage provisioners strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Records container digests and policy checks inside `srx-verify` / `srx-policy`.
* **Peer alignment:** Sits beside `csi-driver-nfs`, `csi-driver-smb`, `sig-storage-local-static-provisioner`, and `external-provisioner`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Operating unversioned production controllers across multi-year release tag gaps.
* Sharing a single flat parent NFS export across untrusted tenants without ACL isolation.
* Embedding legacy Go Kubernetes provisioners inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/nfs-subdir-external-provisioner Repository (Apache-2.0)](https://github.com/kubernetes-sigs/nfs-subdir-external-provisioner)
* [nfs-subdir-external-provisioner `4.0.18` Release Notes](https://github.com/kubernetes-sigs/nfs-subdir-external-provisioner/releases/tag/nfs-subdir-external-provisioner-4.0.18)
* [nfs-subdir-external-provisioner `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/nfs-subdir-external-provisioner/blob/master/SECURITY_CONTACTS)
* [kubernetes-retired/external-storage Origin Repo](https://github.com/kubernetes-retired/external-storage)

---

## Cross-References

* [NFS CSI Driver Dossier](../csi-driver-nfs/README.md)
* [SMB CSI Driver Dossier](../csi-driver-smb/README.md)
* [Local Volume Static Provisioner Dossier](../sig-storage-local-static-provisioner/README.md)
* [External Provisioner Dossier](../external-provisioner/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
