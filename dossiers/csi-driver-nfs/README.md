# NFS CSI Driver

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-csi/csi-driver-nfs](https://github.com/kubernetes-csi/csi-driver-nfs)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`) Kubernetes CSI driver for NFSv3 and NFSv4 servers (`cmd/nfsplugin/main.go`, `pkg/`, `charts/`, `deploy/`, `docs/`, `hack/`, `test/`, `vendor/`, `CHANGELOG`, `Dockerfile`, `Makefile`, `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `SECURITY_CONTACTS`, `support.md`, `.golangci.yml`, `.trivyignore`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **NFS CSI Driver** (`kubernetes-csi/csi-driver-nfs`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-csi/csi-driver-nfs` | SPDX `Apache-2.0` | release `v4.13.6` | stars `1352` | pushed `2026-12-27` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes CSI controller and node DaemonSet (`cmd/nfsplugin/main.go`); installed via `charts/` or `deploy/`. |
| **TUI** | None | Headless Kubernetes NFS CSI driver only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster storage driver; no bundled IDE extension. |
| **Web** | None | Docs and compatibility tables under `docs/`, `README.md`, and `support.md`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1352` stars, `328` forks, and `3` open issues on `kubernetes-csi/csi-driver-nfs` (`master` branch, HEAD `b436f0c11` committed `2026-12-27`).
* **Verified releases:** Latest **`v4.13.6`** (`2026-10-23`), after `v4.13.5` (`2026-10-08`), `v4.13.4` (`2026-07-01`), `v4.13.3` (`2026-06-15`), `v4.13.2` (`2026-04-16`), and `v4.13.1` (`2026-02-10`).
* **CLI flags (`cmd/nfsplugin/main.go`):** `--endpoint` (`unix://tmp/csi.sock`), `--nodeid`, `--mount-permissions` (`0`), `--drivername` (`nfs.csi.k8s.io`), `--working-mount-dir` (`/tmp`), `--default-ondelete-policy`, `--vol-stats-cache-expire-in-minutes` (`10`), `--remove-archived-volume-path` (`false`), `--use-tar-command-in-snapshot` (`false`), `--enable-snapshot-compression` (`true`), `--max-snapshot-archive-size` (`0`), `--max-snapshot-file-size` (`0`), `--max-snapshot-files` (`0`).
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)** and `.trivyignore`; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200), though `2026` release notes document CVE fixes (`CVE-2026-78659`, `CVE-2026-24051`, `CVE-2026-25680`).

---

## Core Concepts and Technical Mechanisms

* **CSI plugin (`nfs.csi.k8s.io`, `spec v1.11.0`, `csi-lib-utils v0.9.0`):** GA driver supporting Kubernetes `1.21+` on Linux worker nodes against existing NFSv3 or NFSv4 servers.
* **Dynamic subdirectory provisioning & lifecycle:** Creates, mounts, and deletes volume subdirectories beneath configured NFS exports via `StorageClass` parameters (`docs/driver-parameters.md`).
* **Snapshot & cloning support:** Supports CSI snapshots and volume cloning with optional tar-based archiving, compression (`--enable-snapshot-compression`), and size/file bounds (`--max-snapshot-archive-size`, `--max-snapshot-file-size`, `--max-snapshot-files`).
* **`fsGroupPolicy` configuration:** Made configurable in the `v4.13.6` Helm chart so workloads align mount ownership with pod security contexts.
* **Deletion policy controls:** Supports `--default-ondelete-policy` and `--remove-archived-volume-path` to govern archival versus removal on `DeleteVolume`.
* **Container scan & Go hygiene (`.trivyignore`, `.golangci.yml`, `vendor/`):** Pins dependencies in `vendor/` and tracks explicit Trivy scan ignores across releases.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `NFS CSI Driver` strictly as an optional external Kubernetes RWX storage **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    K8s["Kubernetes StorageClass"] --> Sidecars["CSI Sidecars (provisioner, snapshotter)"]
    Sidecars --> NFS["csi-driver-nfs (nfs.csi.k8s.io v4.13.6)"]
    NFS --> Server["NFSv3 / NFSv4 Server"]
    Reg["node-driver-registrar"] --> NFS
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> NFS
```

---

## Release Notes and Feature Evolution

* **`v4.13.6` (`2026-10-23`, pushed `2026-12-27`, `1352` stars, `Apache-2.0`):** Fixed `CVE-2026-78659` (PR `#1288`), updated `release-tools` via subtree pull (PR `#1291`), and made `fsGroupPolicy` configurable in Helm charts.
* **`v4.13.5` (`2026-10-08`):** Fixed `CVE-2026-24051` (PR `#1193`) and bumped Go to `1.25.12` in the Trivy workflow (PR `#1188`).
* **`v4.13.4` (`2026-07-01`):** Fixed `CVE-2026-25680` (PR `#1172`) and updated bundled CSI sidecar images (PR `#1176`).
* **Active `v4.13.x` cadence:** Six minor/patch releases between February and October `2026`, with ongoing commits on `master` through `2026-12-27`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `deploy/`, `docs/driver-parameters.md`, and `StorageClass` YAML parameters.
* **Key flags:** `--endpoint`, `--drivername`, `--mount-permissions`, `--working-mount-dir`, `--default-ondelete-policy`, `--vol-stats-cache-expire-in-minutes`, `--remove-archived-volume-path`, `--use-tar-command-in-snapshot`, `--enable-snapshot-compression`, `--max-snapshot-archive-size`, `--max-snapshot-file-size`, `--max-snapshot-files`.
* **Security scope:** Set explicit snapshot archive bounds (`--max-snapshot-archive-size`, `--max-snapshot-file-size`, `--max-snapshot-files`) when snapshots are enabled, restrict NFS server exports, review `.trivyignore` each release, pin `v4.13.6` digests, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes CSI driver.

---

## Developer Workflow Analysis

1. **Deploy driver (`v4.13.6`):** Install `nfs.csi.k8s.io` via `charts/` or `docs/install-nfs-csi-driver.md` on Kubernetes `1.21+` Linux nodes.
2. **Define `StorageClass`:** Specify NFS server address, share path, `fsGroupPolicy`, and delete policy per `docs/driver-parameters.md`.
3. **Bound snapshots:** Configure `--max-snapshot-archive-size` and `--max-snapshot-files` before enabling CSI snapshot restoration.
4. **Archive receipts:** Store `v4.13.6` image digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1352` stars, `328` forks, and `3` open issues on `kubernetes-csi/csi-driver-nfs` (`Apache-2.0`).
* **Mount / snapshot latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go CSI controller and node DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories under the repository's GitHub Security Advisories tab.
* **2026 CVE patches documented in release notes:** `v4.13.6` fixes `CVE-2026-78659` (`#1288`), `v4.13.5` fixes `CVE-2026-24051` (`#1193`), and `v4.13.4` fixes `CVE-2026-25680` (`#1172`).
* **Security contact layout:** Ships `SECURITY_CONTACTS` and `.trivyignore` without a root `SECURITY.md`.
* **Snapshot archive DoS surface:** Unbounded default values (`0`) on `--max-snapshot-archive-size`, `--max-snapshot-file-size`, and `--max-snapshot-files` require explicit operator tuning for untrusted archives.

---

## Architectural Trade-offs and Limitations

* **CSI driver (`nfs.csi.k8s.io`) vs. legacy `nfs-subdir-external-provisioner`:** Adds CSI snapshots, cloning, `fsGroupPolicy`, and active `2026` CVE patching, while running both controller and node DaemonSet pods.
* **Linux-only nodes:** Targets Linux nodes (`NFSv3`/`NFSv4`); mixed Linux/Windows deployments pair with `csi-driver-smb` (`v1.20.4`).
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, GA `nfs.csi.k8s.io`, `3` open issues. | Linux-only; no root `SECURITY.md`. |
| Fast `2026` CVE patch cadence (`v4.13.4`–`v4.13.6`). | Unbounded snapshot limits by default (`0`). |

| Opportunities | Threats |
| :--- | :--- |
| Natural successor to `nfs-subdir-external-provisioner`. | Three `2026` CVE patches require regular upgrades. |
| Configurable `fsGroupPolicy` and snapshot limits. | Weak NFS export ACLs expose shared volumes. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `NFS CSI Driver` as the preferred external **`Interop`** NFS driver (`v4.13.6`), with explicit snapshot bounds and pinned digests (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | csi-driver-nfs (`v4.13.6`) | nfs-subdir-provisioner (`4.0.18`) | csi-driver-smb (`v1.20.4`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI Driver) | Go (External Provisioner) | Go (CSI Driver) | Pure Rust (`srx-verify`) |
| Primary role | GA NFSv3/NFSv4 CSI | Legacy NFS subdirs | GA Linux/Windows SMB CSI | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage underlying NFS storage, export ACLs, and `v4.13.x` patch rollouts.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes ReadWriteMany NFSv3/NFSv4 volumes behind the CSI specification with snapshot and cloning support (`v4.13.6`).
* **SRE / security operator:** Patches `v4.13.x` promptly for dependency CVEs and enforces snapshot archive limits.
* **Switching costs and lock-in:** Low — standard Kubernetes PVCs over vendor-neutral NFS exports remain easy to move across servers or clusters.

---

## STRIDE Threat Model

| Category | Risk in csi-driver-nfs (`v4.13.6`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthorized client mounts NFS share | Restrict NFS exports to cluster node CIDRs |
| **Tampering** | Malicious tar archive during snapshot restore | Set `--max-snapshot-*` flags & audit restore sources |
| **Repudiation** | Unrecorded driver patch level after CVE fixes | Record `v4.13.6` digests inside `srx-verify` |
| **Information Disclosure** | Overly broad `--mount-permissions` | Enforce least-privilege `fsGroupPolicy` and mode |
| **Denial of Service** | Unbounded snapshot decompression | Set explicit `--max-snapshot-archive-size` limits |
| **Elevation of Privilege** | Privileged node mount pod abuse | Keep `v4.13.6` patched & restrict host mounts |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched `v4.13.x` CVE | High | Medium | Cluster storage pod exposure | Trivy / digest audit | Upgrade to `v4.13.6+` |
| Snapshot archive exhaustion | Medium | Medium | Node `/tmp` disk pressure | Node disk alerts | Configure `--max-snapshot-*` limits |
| Stale `working-mount-dir` | Low | Medium | Failed volume deletion | Controller logs | Inspect and clean temp mounts |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers running Linux Kubernetes clusters backed by existing NFSv3/NFSv4 servers. |
| **Positioning & Messaging** | GA Kubernetes CSI driver for dynamic NFS provisioning, snapshots, and cloning. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-csi/csi-driver-nfs` (`1352` stars), Artifact Hub, and Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); maintained by Kubernetes SIG Storage. |
| **Sales Motion & Adoption Loop** | Adopted as the CSI replacement for `nfs-subdir-external-provisioner`. |
| **Ecosystem, Partnerships & Moats** | Active `2026` CVE turnaround, `3` open issues, CSI `v1.11.0` compliance. |
| **Retention, Expansion & Risks** | Linux-only scope and frequent Go/sidecar CVE churn. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave CSI drivers external.
* **Verified storage `Interop`:** Record `v4.13.6` digests inside `srx-verify` (`ADR-0008`).
* **Bounded snapshot defaults:** Require explicit snapshot archive caps in `srx-policy` manifests.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes NFS CSI Driver Effective Today

* Delivers a GA **`Apache-2.0`** CSI driver (`v4.13.6`, `1352` stars, `328` forks, `3` open issues) for NFSv3/NFSv4 with snapshots, cloning, configurable `fsGroupPolicy`, and rapid `2026` CVE patching.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps cloud and network CSI drivers strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Stores `v4.13.6` digests and CVE patch verification inside `srx-verify`.
* **Peer alignment:** Sits beside `nfs-subdir-external-provisioner`, `csi-driver-smb`, `external-snapshotter`, and `node-driver-registrar`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Leaving default unbounded (`0`) snapshot archive limits in multi-tenant environments.
* Ignoring `.trivyignore` entries across patch releases.
* Embedding Go CSI daemons inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-csi/csi-driver-nfs Repository (Apache-2.0)](https://github.com/kubernetes-csi/csi-driver-nfs)
* [csi-driver-nfs `v4.13.6` Release Notes](https://github.com/kubernetes-csi/csi-driver-nfs/releases/tag/v4.13.6)
* [csi-driver-nfs `v4.13.5` Release Notes](https://github.com/kubernetes-csi/csi-driver-nfs/releases/tag/v4.13.5)
* [csi-driver-nfs `v4.13.4` Release Notes](https://github.com/kubernetes-csi/csi-driver-nfs/releases/tag/v4.13.4)
* [csi-driver-nfs `SECURITY_CONTACTS`](https://github.com/kubernetes-csi/csi-driver-nfs/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [NFS Subdir External Provisioner Dossier](../nfs-subdir-external-provisioner/README.md)
* [SMB CSI Driver Dossier](../csi-driver-smb/README.md)
* [External Snapshotter Dossier](../external-snapshotter/README.md)
* [Node Driver Registrar Dossier](../node-driver-registrar/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
