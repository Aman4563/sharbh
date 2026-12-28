# Local Volume Static Provisioner

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/sig-storage-local-static-provisioner](https://github.com/kubernetes-sigs/sig-storage-local-static-provisioner)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`) Kubernetes static local PersistentVolume provisioner (`cmd/local-volume-provisioner/main.go`, `pkg/common`, `pkg/controller`, `pkg/deleter`, `pkg/metrics`, `pkg/watcher`, `deployment/`, `docs/`, `helm/`, `test/`, `vendor/`, `CHANGELOG.md`, `KNOWN_ISSUES.md`, `Makefile`, `OWNERS`, `RELEASE.md`, `SECURITY_CONTACTS`, `.trivyignore`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Local Volume Static Provisioner** (`kubernetes-sigs/sig-storage-local-static-provisioner`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/sig-storage-local-static-provisioner` | SPDX `Apache-2.0` | release `node-cleanup-controller-2.10.0` | stars `1213` | pushed `2026-12-23` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster node DaemonSet binary (`cmd/local-volume-provisioner/main.go`); installed via `helm/` or `deployment/`. |
| **TUI** | None | Headless local volume static provisioner only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster storage daemon; no bundled IDE extension. |
| **Web** | None | User guide and FAQs under `docs/` and `README.md`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1213` stars, `348` forks, and `11` open issues on `kubernetes-sigs/sig-storage-local-static-provisioner` (`master` branch, HEAD `0737a1fda` committed `2026-12-23`).
* **Verified releases:** Latest chart **`node-cleanup-controller-2.10.0`** (`2026-11-03`), alongside `local-static-provisioner-2.10.0` (`2026-10-10`) and binary **`v2.10.0`** (`2026-10-08`); prior `local-static-provisioner-2.9.0` (`2026-07-25`), `v2.9.0` (`2026-07-24`), and `local-static-provisioner-2.8.0` (`2026-03-06`).
* **CLI flags (`cmd/local-volume-provisioner/main.go`):** `--listen-address` (`:8080`), `--metrics-path` (`/metrics`), `--discovery-period` (`10s`), `--config-sync-period` (`5s`); default `MinResyncPeriod` is `5m`.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)** and `.trivyignore`; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Static local PV discovery (`pkg/watcher`, `pkg/controller`):** Scans configured host discovery directories every `--discovery-period` (`10s`) and registers pre-allocated `Filesystem` mounts or `Block` devices as Kubernetes `PersistentVolume` objects with node affinity.
* **No dynamic provisioning:** Explicitly requires administrators to pre-format or pre-allocate local host disks before discovery.
* **Disk cleanup & deletion (`pkg/deleter`):** Wipes and releases local volumes when PVCs are released, paired with the companion `node-cleanup-controller` Helm chart.
* **Prometheus metrics endpoint (`pkg/metrics`, `pkg/metrics/collectors`):** Serves discovery and volume state metrics plus readiness checks at `--listen-address` (`:8080`) and `--metrics-path` (`/metrics`).
* **Windows compatibility (`github.com/kubernetes-csi/csi-proxy/client v1.0.2`):** Includes client hooks for local storage integration alongside Linux nodes.
* **GA maturity:** General Availability since Kubernetes `1.14`, with active pushes through `2026-12-23`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Local Volume Static Provisioner` strictly as an optional external bare-metal/local-disk **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Disks["Pre-allocated Host Disks (Filesystem / Block)"] --> Watch["local-volume-provisioner (v2.10.0)"]
    Watch --> PV["Static Local PV (Node Affinity)"]
    PV --> Pod["StatefulSet Pod"]
    Watch --> Metrics["Prometheus /metrics (:8080)"]
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> Watch
```

---

## Release Notes and Feature Evolution

* **`node-cleanup-controller-2.10.0` (`2026-11-03`, pushed `2026-12-23`, `1213` stars, `Apache-2.0`):** Helm chart release for the companion SIG Storage Local Volume Node Cleanup Controller.
* **`local-static-provisioner-2.10.0` (`2026-10-10`) & `v2.10.0` (`2026-10-08`):** Current binary and chart releases, following `local-static-provisioner-2.9.0` (`2026-07-25`) and `v2.9.0` (`2026-07-24`).
* **Stable quarterly cadence:** `2.8.0` -> `2.9.0` -> `2.10.0` across `2026` with ongoing maintenance commits.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `common.ProvisionerConfigPath` (mounted ConfigMap YAML), `helm/`, `deployment/`, and `KNOWN_ISSUES.md`.
* **Key flags:** `--listen-address` (`:8080`), `--metrics-path` (`/metrics`), `--discovery-period` (`10s`), `--config-sync-period` (`5s`); default `MinResyncPeriod` (`5m`).
* **Security scope:** Restrict privileged host mount paths strictly to dedicated disk discovery directories, isolate metrics endpoints inside the cluster network, review `.trivyignore` per release, pin `v2.10.0` digests, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes DaemonSet.

---

## Developer Workflow Analysis

1. **Pre-configure local disks:** Mount filesystem volumes or expose raw block devices under dedicated host discovery directories.
2. **Deploy provisioner (`v2.10.0`):** Apply `helm/` chart with `StorageClass` discovery mappings (`WaitForFirstConsumer`).
3. **Monitor `/metrics`:** Scrape `:8080/metrics` for discovery errors, capacity, and cleanup latency.
4. **Archive receipts:** Store `v2.10.0` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1213` stars, `348` forks, and `11` open issues on `kubernetes-sigs/sig-storage-local-static-provisioner` (`Apache-2.0`).
* **Discovery / cleanup latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/sig-storage-local-static-provisioner`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` and `.trivyignore` without a root `SECURITY.md`.
* **Privileged host disk access:** Node DaemonSet requires broad host filesystem and device permissions to discover and wipe local disks.
* **Static-only operational overhead:** Administrators must pre-provision disks and handle failed-node PV cleanup (`node-cleanup-controller`).

---

## Architectural Trade-offs and Limitations

* **Static local provisioner vs. dynamic `local-path-provisioner`:** Eliminates directory-quota surprises on pre-formatted raw/NVMe disks, but gives up dynamic provisioning.
* **Host-pinned node affinity vs. network storage:** Maximizes local disk throughput, while losing pod mobility if a node fails.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, GA since K8s `1.14`, zero advisories. | No dynamic provisioning; pre-allocated disks required. |
| Supports both `Filesystem` and raw `Block` devices. | Privileged host mounts; no root `SECURITY.md`. |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for bare-metal NVMe databases & AI caches. | Node failure leaves workloads stuck without replication. |
| Companion `node-cleanup-controller-2.10.0` chart. | Misconfigured discovery path risks wiping unintended data. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Local Volume Static Provisioner` as an optional external **`Interop`** target for static bare-metal disks (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | local-static-provisioner (`v2.10.0`) | local-path-provisioner | openebs | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (DaemonSet) | Go (Controller) | Go / Rust engines | Pure Rust (`srx-verify`) |
| Primary role | Static pre-allocated local PVs | Dynamic host-path PVs | Local & replicated storage | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams bear manual disk provisioning, node replacement, and data-replication costs at the application layer.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Bare-metal platform engineer:** Exposes dedicated local NVMe partitions as node-affine Kubernetes PVs without network storage overhead (`v2.10.0`).
* **Database / SRE operator:** Runs replicated stateful sets (Kafka, Cassandra, ClickHouse) with deterministic local disk isolation.
* **Switching costs and lock-in:** Low — uses native Kubernetes `PersistentVolume` objects with standard node affinity.

---

## STRIDE Threat Model

| Category | Risk in local-static-provisioner (`v2.10.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue pod claims mismatched node PV | Enforce `WaitForFirstConsumer` & RBAC boundaries |
| **Tampering** | Misconfigured discovery path wipes wrong disk | Pin strict dedicated mount directories in config |
| **Repudiation** | Unrecorded PV release or wipe actions | Archive `v2.10.0` digests & audit logs in `srx-verify` |
| **Information Disclosure** | Incomplete disk erase leaks prior tenant bytes | Configure verified erase/block-cleanup policies |
| **Denial of Service** | Slow cleanup stalls PV reuse | Alert on `:8080/metrics` cleanup latency |
| **Elevation of Privilege** | Privileged host DaemonSet escape | Minimize host mounts & review `.trivyignore` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Failed node leaves stale PV | High | Medium | StatefulSet unschedulable | Node readiness alerts | Run `node-cleanup-controller` / replace PV |
| Wrong discovery path mounted | Critical | Low | Local disk data loss | Config review before deploy | Restore from backup & fix ConfigMap |
| Unreviewed `.trivyignore` | Low | Medium | Masked container CVE | CI scan check | Re-audit ignores each `2.x` release |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Bare-metal and high-IOPS Kubernetes operators managing pre-allocated local NVMe/SSD disks. |
| **Positioning & Messaging** | Official GA Kubernetes SIG Storage static provisioner for local volumes. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/sig-storage-local-static-provisioner` (`1213` stars) and Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); backed by Kubernetes SIG Storage. |
| **Sales Motion & Adoption Loop** | Installed by platform teams deploying distributed databases on bare metal. |
| **Ecosystem, Partnerships & Moats** | GA since Kubernetes `1.14`, zero advisories, companion `node-cleanup-controller`. |
| **Retention, Expansion & Risks** | Operational effort of static disks vs. dynamic CSI local storage operators. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave host disk daemons external.
* **Verified storage `Interop`:** Record `v2.10.0` digests inside `srx-verify` (`ADR-0008`).
* **Strict discovery scoping:** Require explicit discovery directory allowlists before approving manifests.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Local Volume Static Provisioner Effective Today

* Provides the official GA **`Apache-2.0`** static local PV provisioner (`v2.10.0`, `1213` stars, `348` forks, `11` open issues) covering both `Filesystem` and raw `Block` disks with zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Kubernetes host-disk daemons strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v2.10.0` and `node-cleanup-controller-2.10.0` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `local-path-provisioner`, `openebs`, `nfs-subdir-external-provisioner`, and `csi-driver-nfs`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Granting broad host disk discovery mounts without explicit directory allowlists.
* Operating local-only stateful clusters without application-level replication or backup testing.
* Embedding privileged Go storage DaemonSets inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/sig-storage-local-static-provisioner Repository (Apache-2.0)](https://github.com/kubernetes-sigs/sig-storage-local-static-provisioner)
* [node-cleanup-controller `2.10.0` Release Notes](https://github.com/kubernetes-sigs/sig-storage-local-static-provisioner/releases/tag/node-cleanup-controller-2.10.0)
* [sig-storage-local-static-provisioner `v2.10.0` Release Notes](https://github.com/kubernetes-sigs/sig-storage-local-static-provisioner/releases/tag/v2.10.0)
* [sig-storage-local-static-provisioner `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/sig-storage-local-static-provisioner/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [Local Path Provisioner Dossier](../local-path-provisioner/README.md)
* [OpenEBS Dossier](../openebs/README.md)
* [NFS Subdir External Provisioner Dossier](../nfs-subdir-external-provisioner/README.md)
* [NFS CSI Driver Dossier](../csi-driver-nfs/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
