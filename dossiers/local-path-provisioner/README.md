# Rancher local-path-provisioner

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [rancher/local-path-provisioner](https://github.com/rancher/local-path-provisioner)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes dynamic local-storage provisioner (`main.go`, `provisioner.go`, `util.go`, `config_lock_test.go`, `health_test.go`, `helper_pod_test.go`, `nodepath_test.go`, `path_pattern_test.go`, `provisioner_test.go`, `util_test.go`, `deploy/`, `examples/`, `package/`, `debug/`, `scripts/`, `test/`, `vendor/`, `go.mod`, `go.sum`, `Dockerfile`, `Dockerfile.dockerignore`, `Makefile`, `LICENSE`, `README.md`, `.dockerignore`, `.golangci.json`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Rancher local-path-provisioner** (`rancher/local-path-provisioner`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `rancher/local-path-provisioner` | SPDX `Apache-2.0` | release `v0.0.39` | stars `2,980` | pushed `2026-12-25` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a lightweight Kubernetes controller (`main.go`, `provisioner.go`) applied via `deploy/` YAML manifests. |
| **TUI** | None | Headless Kubernetes local-storage provisioner only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster storage provisioner; no bundled IDE extension. |
| **Web** | None | No web console; docs live in `README.md` and `examples/`. |
| **Mobile** | None | Cluster storage controller only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,980` stars, `536` forks, and `24` open issues on `rancher/local-path-provisioner` (`master` branch).
* **Verified releases:** `v0.0.39` (`2026-12-13`), `v0.0.39-rc1` (`2026-12-11`, pre-release), `v0.0.38` (`2026-12-02`), `v0.0.38-rc1` (`2026-12-02`, pre-release), and `v0.0.37` (`2026-08-05`), pushed `2026-12-25`.
* **Security file observation:** No root `SECURITY.md` observed on `HEAD` (`master`); GitHub exposes a repository-level `securityPolicyUrl`.
* **Vendored Go build:** Commits `vendor/` beside `go.mod` and `go.sum` for deterministic offline builds.

---

## Core Concepts and Technical Mechanisms

* **Dynamic local-path provisioning (`main.go`, `provisioner.go`, `util.go`):** Creates host-backed persistent volumes dynamically on Kubernetes worker nodes without external block storage.
* **Helper pod execution (`helper_pod_test.go`):** Uses short-lived helper pods to initialize and clean node directories on volume lifecycle events.
* **Config locking & path safety (`config_lock_test.go`, `nodepath_test.go`, `path_pattern_test.go`):** Validates configuration reloads, node-path mapping, and path pattern rules via dedicated unit tests.
* **Compact single-package layout (`provisioner.go`, `provisioner_test.go`, `health_test.go`):** Keeps the core provisioner small enough to read and audit directly.
* **Vendored dependencies (`vendor/`, `go.mod`, `go.sum`):** Enables reproducible builds inside air-gapped or restricted CI environments.
* **Ready-to-apply manifests (`deploy/`, `examples/`, `package/`, `debug/`):** Bundles default deployment YAML, usage samples, packaging assets, and debug helpers.
* **Tiny open backlog (`24` open issues across `2,980` stars):** Strong signal of narrow scope and mature edge-case coverage.
* **RC-gated releases (`v0.0.39`, `v0.0.39-rc1`, `v0.0.38`, `v0.0.38-rc1`, `v0.0.37`):** Validates changes via release candidates prior-step tags before final `v0.0.x` promotion.
* **Active December 2026 maintenance (pushed `2026-12-25`):** Ships steady updates supporting `k3s` and local Kubernetes clusters.
* **No root `SECURITY.md` observed:** Root ships `LICENSE` and `.golangci.json` without a standalone root `SECURITY.md`.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer machines free of Kubernetes storage provisioners and classifies **`Apache-2.0`** `Rancher local-path-provisioner` strictly as a remote/test-cluster storage **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    PVC["PersistentVolumeClaim"] --> LPP["local-path-provisioner (v0.0.39)"]
    LPP --> Helper["Short-Lived Helper Pod"]
    Helper --> Host["Node Local Host Path"]
    K3s["k3s / Test Clusters"] --> LPP
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> LPP
```

---

## Release Notes and Feature Evolution

* **`v0.0.39` (`2026-12-13`, pushed `2026-12-25`, `2,980` stars, `Apache-2.0`):** Latest patch after `v0.0.39-rc1` (`2026-12-11`), `v0.0.38` (`2026-12-02`), and `v0.0.37` (`2026-08-05`).
* **Pre-0.1 versioning despite wide adoption:** Remains on the `v0.0.x` line across `2,980` stars with only `24` open issues.
* **Consistent RC gating:** Ships explicit `-rc1` pre-release tags ahead of final releases.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/`, `examples/`, `package/`, `Dockerfile`, `.golangci.json`, and `go.mod`.
* **Security scope:** Restrict allowed host base paths strictly so workloads cannot mount sensitive node directories, scope helper-pod privileges tightly, pin `v0.0.39` image digests, and check GitHub's repository security policy tab because no root `SECURITY.md` is present.
* **Keybindings:** None; headless Kubernetes storage provisioner.

---

## Developer Workflow Analysis

1. **Deploy `v0.0.39` via `deploy/`:** Install default StorageClass manifests into dev, CI, or single-node clusters.
2. **Restrict node path allowlists:** Limit allowed host directories per node pool before enabling multi-tenant PVCs.
3. **Accept non-replicated semantics:** Pair stateful workloads with backups or replicated storage (`Longhorn`, `OpenEBS`) for HA needs.
4. **Archive verification receipts:** Store pinned `v0.0.39` tags and host-path bounds inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,980` stars, `536` forks, and `24` open issues on `rancher/local-path-provisioner` (`Apache-2.0`).
* **Volume provisioning latency & disk IOPS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check the repository security policy, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **No root `SECURITY.md` observed:** Operators must verify disclosure contacts via GitHub's security policy tab.
* **No replication or quota enforcement:** Losing the underlying node loses local data, and runaway pods can fill the shared root disk.
* **Host-path mount blast radius:** Misconfigured node paths or helper-pod specs expose host directories across containers.

---

## Architectural Trade-offs and Limitations

* **Minimal local-path provisioner vs. `Longhorn` / `OpenEBS`:** Zero storage-replication overhead for `k3s`, CI, and dev clusters (`24` issues), unsuitable for HA workloads needing cross-node failover.
* **`v0.0.x` simplicity vs. CSI feature richness:** Lightweight host-directory binding lacks snapshots, cloning, and hard volume quotas.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cluster storage controllers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Ultra-lean **`Apache-2.0`** local storage (`2,980` stars). | No replication, snapshots, or hard disk quotas. |
| Only `24` issues, `vendor/`, RC-gated `v0.0.39`. | No root `SECURITY.md` observed on `HEAD`. |

| Opportunities | Threats |
| :--- | :--- |
| Default dev/CI storage companion for `k3s`. | Multi-node prod needs `Longhorn` or `OpenEBS`. |
| Auditable single-package Go codebase. | Runaway local writes can starve host disks. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Rancher local-path-provisioner` as a remote dev/edge cluster storage **`Interop`** target beside `Longhorn`, `OpenEBS`, and `k3s` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | local-path-provisioner (`v0.0.39`) | Longhorn | OpenEBS | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (provisioner) | Go (storage stack) | Go/Rust engines | Pure Rust (`srx-verify`) |
| Primary focus | Local host-path PVCs | Replicated block HA | Container-attached storage | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage local disk sizing, node-loss backups, and cleanup.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants zero-friction dynamic PVCs for `k3s`, CI runners, and edge clusters (`v0.0.39`).
* **SRE / operator:** Wants deterministic `vendor/` builds and small auditable Go manifests (`24` issues).
* **Developer:** Wants stateful test pods to bind PVCs locally in ephemeral clusters without cloud disks.
* **Switching costs and lock-in:** Very low — standard Kubernetes `StorageClass` and plain host directories.

---

## STRIDE Threat Model

| Category | Risk in local-path-provisioner (`v0.0.39`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Helper pod targets unintended node path | Validate `nodepath` rules strictly |
| **Tampering** | Broad RBAC alters StorageClass config map | Gate `deploy/` manifests via GitOps |
| **Repudiation** | Missing audit of deleted host directories | Retain Kubernetes PVC delete events |
| **Information Disclosure** | Host path overlaps sensitive node files | Dedicate isolated data partition root |
| **Denial of Service** | Unbounded pod writes fill node disk | Monitor disk usage and isolate volumes |
| **Elevation of Privilege** | Helper pod mounts root filesystem | Scope helper-pod specs and pin `v0.0.39` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Single node failure | High | Medium | Local volume data loss | Node-down alert | Restore from external backup |
| Shared disk exhaustion | High | Medium | Node eviction storm | Disk pressure alert | Prune data and isolate dedicated mount |
| Reclaim policy misconfig | Medium | Low | Accidental directory wipe | Config review | Use `Retain` for critical dev data |
| Unpinned `v0.0.x` tag | Medium | Low | Breaking path change | Admission digest policy | Pin `v0.0.39` SHA256 digest |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers running `k3s`, edge Kubernetes, or ephemeral CI test clusters. |
| **Positioning & Messaging** | Markets dynamic persistent local storage provisioning for Kubernetes (`rancher/local-path-provisioner`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`2,980` stars), `deploy/` YAML, and bundled `k3s` defaults. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); complements Rancher and `k3s` ecosystems. |
| **Sales Motion & Adoption Loop** | Adopted automatically as the built-in default storage class inside `k3s`. |
| **Ecosystem, Partnerships & Moats** | `2,980` stars, `536` forks, minimal single-package reliability (`24` issues). |
| **Retention, Expansion & Risks** | Teams outgrow local-path storage when production demands replication or snapshots. |

### Sharbh Counter-GTM Playbook

* **Zero local cluster bloat:** Keep developer laptops clean of Kubernetes storage provisioners.
* **Clean remote `Interop`:** Record pinned `v0.0.39` tags, dedicated partition rules, and replication boundaries in `srx-verify` (`ADR-0008`).
* **Data-loss honesty:** Flag non-replicated semantics and absent root `SECURITY.md` explicitly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Rancher local-path-provisioner Effective Today

* Delivers a minimal **`Apache-2.0`** dynamic local-storage provisioner (`v0.0.39`, `2,980` stars, `536` forks, `24` issues) with `vendor/`, `deploy/`, RC-gated releases, and focused path/helper tests.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves cluster storage controllers strictly out-of-process (`ADR-0008`).
* **Boundary receipts:** Flags non-replicated local-disk risk, pinned `v0.0.39` digests, and absent root `SECURITY.md` inside `srx-verify`.
* **Peer alignment:** Sits beside `Longhorn`, `OpenEBS`, and `k3s` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Treating non-replicated host-path volumes as durable HA production storage.
* Mounting broad host directories without isolated data partitions.
* Coupling local developer ADE binaries to cluster storage provisioners.

---

## Primary Sources

* [rancher/local-path-provisioner Repository (Apache-2.0)](https://github.com/rancher/local-path-provisioner)
* [local-path-provisioner `v0.0.39` Release Notes](https://github.com/rancher/local-path-provisioner/releases/tag/v0.0.39)
* [local-path-provisioner `LICENSE` (Apache-2.0)](https://github.com/rancher/local-path-provisioner/blob/master/LICENSE)
* [local-path-provisioner Security Policy Tab](https://github.com/rancher/local-path-provisioner/security/policy)

---

## Cross-References

* [Longhorn Dossier](../longhorn/README.md)
* [OpenEBS Dossier](../openebs/README.md)
* [k3s Dossier](../k3s/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
