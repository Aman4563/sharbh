# SMB CSI Driver

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-csi/csi-driver-smb](https://github.com/kubernetes-csi/csi-driver-smb)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `godebug winsymlink=0`) Kubernetes CSI driver for SMB servers on Linux and Windows nodes (`cmd/smbplugin/main.go`, `pkg/smb`, `charts/`, `deploy/`, `docs/`, `hack/`, `test/`, `vendor/`, `Dockerfile`, `Makefile`, `OWNERS`, `RELEASE.md`, `SECURITY_CONTACTS`, `known-issues.md`, `support.md`, `.golangci.yml`, `.trivyignore`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SMB CSI Driver** (`kubernetes-csi/csi-driver-smb`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-csi/csi-driver-smb` | SPDX `Apache-2.0` | release `v1.20.4` | stars `678` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes CSI controller and Linux/Windows node DaemonSet (`cmd/smbplugin/main.go`); installed via `charts/` or `deploy/`. |
| **TUI** | None | Headless Kubernetes SMB CSI driver only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster storage driver; no bundled IDE extension. |
| **Web** | None | Compatibility tables and docs under `docs/`, `known-issues.md`, and `support.md`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `678` stars, `176` forks, and `3` open issues on `kubernetes-csi/csi-driver-smb` (`master` branch, HEAD `6a890f6fe` committed `2026-12-28`).
* **Verified releases:** Latest **`v1.20.4`** (`2026-10-23`), after `v1.20.3` (`2026-07-02`), `v1.20.2` (`2026-07-01`), `v1.20.1` (`2026-03-12`), `v1.20.0` (`2026-02-02`), and `v1.19.1` (`2025-10-13`).
* **CLI flags (`cmd/smbplugin/main.go`):** `--endpoint` (`unix://tmp/csi.sock`), `--nodeid`, `--drivername` (`smb.csi.k8s.io`), `--ver`, `--metrics-address`, `--kubeconfig`, `--enable-get-volume-stats` (`true`), `--remove-smb-mapping-during-unmount` (`true`), `--require-privacy-for-global-mapping` (`true`), `--working-mount-dir` (`/tmp`), `--vol-stats-cache-expire-in-minutes` (`10`), `--krb5-cache-directory`, `--krb5-prefix`, `--default-ondelete-policy`.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**, `known-issues.md`, and `.trivyignore`; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200), though `2026` release notes document CVE fixes (`CVE-2026-24051`, `CVE-2026-33186`).

---

## Core Concepts and Technical Mechanisms

* **Dual-OS CSI plugin (`smb.csi.k8s.io`):** GA driver supporting Kubernetes `1.21+` across both Linux and Windows worker nodes (via `csi-proxy v0.2.2+` or Windows HostProcess containers).
* **Dynamic SMB subdirectory provisioning:** Creates and mounts subdirectories beneath existing SMB shares via Kubernetes PVCs.
* **Windows encryption default (`--require-privacy-for-global-mapping`):** Defaults to `true`, passing `-RequirePrivacy $true` to `New-SmbGlobalMapping` on Windows HostProcess nodes to encrypt SMB traffic.
* **Kerberos authentication support:** Configures `--krb5-cache-directory` and `--krb5-prefix` for domain-joined SMB environments.
* **Unmount cleanup (`--remove-smb-mapping-during-unmount`):** Defaults to `true` to clear stale Windows SMB mappings during pod teardown.
* **Go compatibility (`godebug winsymlink=0`):** Pins Windows symlink behavior explicitly inside `go.mod`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `SMB CSI Driver` strictly as an optional external cross-OS file-storage **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    K8s["Kubernetes StorageClass"] --> Sidecars["CSI Sidecars (provisioner, resizer)"]
    Sidecars --> SMB["csi-driver-smb (smb.csi.k8s.io v1.20.4)"]
    SMB --> Linux["Linux Node (CIFS)"]
    SMB --> Win["Windows Node (csi-proxy / HostProcess)"]
    Linux --> Share["SMB Server Share"]
    Win --> Share
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> SMB
```

---

## Release Notes and Feature Evolution

* **`v1.20.4` (`2026-10-23`, pushed `2026-12-28`, `678` stars, `Apache-2.0`):** Fixed `CVE-2026-24051` (PR `#1153`) and bumped Go to `1.25.12` in the Trivy workflow (PR `#1149`).
* **`v1.20.3` (`2026-07-02`):** Minor cut following `v1.20.2`.
* **`v1.20.2` (`2026-07-01`):** Bumped `google.golang.org/grpc` to `v1.79.3` to fix `CVE-2026-33186` (PR `#1044`) and pinned `trivy-action` by SHA (`v0.35.0`).
* **Consistent `2026` maintenance:** Five `v1.20.x` releases across `2026` plus active `master` commits on `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `deploy/`, `docs/`, `known-issues.md`, `support.md`, and `StorageClass` YAML parameters.
* **Key flags:** `--endpoint`, `--nodeid`, `--drivername`, `--metrics-address`, `--enable-get-volume-stats`, `--remove-smb-mapping-during-unmount`, `--require-privacy-for-global-mapping`, `--working-mount-dir`, `--vol-stats-cache-expire-in-minutes`, `--krb5-cache-directory`, `--krb5-prefix`, `--default-ondelete-policy`.
* **Security scope:** Keep `--require-privacy-for-global-mapping=true` for SMB encryption on Windows HostProcess nodes, prefer Kerberos over static NTLM credentials, review `.trivyignore` per release, pin `v1.20.4` digests, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes CSI driver.

---

## Developer Workflow Analysis

1. **Install driver (`v1.20.4`):** Deploy Linux and optional Windows DaemonSets via `charts/` (`csi-proxy v0.2.2+` or Windows HostProcess).
2. **Configure auth:** Supply Kerberos cache flags (`--krb5-cache-directory`, `--krb5-prefix`) or scoped Kubernetes Secrets for SMB shares.
3. **Keep encryption on:** Retain `--require-privacy-for-global-mapping=true` on Windows HostProcess nodes.
4. **Archive receipts:** Store `v1.20.4` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `678` stars, `176` forks, and `3` open issues on `kubernetes-csi/csi-driver-smb` (`Apache-2.0`).
* **Mount / unmount latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go CSI controller and Linux/Windows DaemonSets).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories under the repository's GitHub Security Advisories tab.
* **2026 CVE patches documented in release notes:** `v1.20.4` fixes `CVE-2026-24051` (`#1153`), and `v1.20.2` bumps `google.golang.org/grpc` to `v1.79.3` for `CVE-2026-33186` (`#1044`).
* **Security contact layout:** Ships `SECURITY_CONTACTS`, `known-issues.md`, and `.trivyignore` without a root `SECURITY.md`.
* **Windows HostProcess & credential surface:** Windows HostProcess containers carry elevated node privileges and must manage SMB credentials and Kerberos tickets carefully.

---

## Architectural Trade-offs and Limitations

* **SMB CSI driver vs. `csi-driver-nfs`:** Supports both Linux and Windows worker nodes, at the cost of `csi-proxy`/HostProcess complexity and SMB credential lifecycle management.
* **Kerberos vs. static Secrets:** Kerberos reduces static password sprawl but demands domain-joined ticket rotation (`--krb5-cache-directory`).
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, GA on Linux + Windows, `3` issues. | Windows HostProcess adds elevated node surface. |
| Encryption default (`--require-privacy-for-global-mapping`). | No root `SECURITY.md`; SMB credential sprawl. |

| Opportunities | Threats |
| :--- | :--- |
| Bridges mixed Linux/Windows Kubernetes clusters. | Dependency CVEs (`CVE-2026-24051`, `CVE-2026-33186`). |
| Active commits on `2026-12-28`; Kerberos support. | Disabling SMB encryption exposes share payloads. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `SMB CSI Driver` strictly as an optional external cross-OS **`Interop`** target with SMB encryption and Kerberos (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | csi-driver-smb (`v1.20.4`) | csi-driver-nfs (`v4.13.6`) | azurefile-csi (`v1.35.11`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI Driver) | Go (CSI Driver) | Go (CSI Driver) | Pure Rust (`srx-verify`) |
| Primary role | Linux/Windows SMB CSI | Linux NFSv3/NFSv4 CSI | Azure Files SMB/NFS CSI | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage SMB file servers, Active Directory/Kerberos plumbing, and `v1.20.x` patch upgrades.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Hybrid Linux/Windows platform engineer:** Mounts shared SMB storage consistently across mixed OS Kubernetes worker nodes (`v1.20.4`).
* **Enterprise Windows SRE:** Operates encrypted SMB global mappings with Kerberos ticket management.
* **Switching costs and lock-in:** Low — standard Kubernetes PVCs backed by portable SMB shares.

---

## STRIDE Threat Model

| Category | Risk in csi-driver-smb (`v1.20.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen static SMB password in Secret | Prefer Kerberos (`--krb5-cache-directory`) |
| **Tampering** | Unencrypted SMB session interception | Keep `--require-privacy-for-global-mapping=true` |
| **Repudiation** | Unrecorded driver patch level | Record `v1.20.4` digests inside `srx-verify` |
| **Information Disclosure** | Residual SMB mappings on shared Windows host | Keep `--remove-smb-mapping-during-unmount=true` |
| **Denial of Service** | Stale stats cache or share timeout | Tune `--vol-stats-cache-expire-in-minutes` |
| **Elevation of Privilege** | Windows HostProcess escape | Pin `v1.20.4` & audit `trivy-action` scans |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched gRPC/Go CVE | High | Medium | Controller & node exposure | Image scan | Upgrade to `v1.20.4+` |
| Expired Kerberos ticket | Medium | Medium | Pod mount failures | Node plugin logs | Renew cache & remount |
| Leftover Windows SMB mapping | Medium | Low | Stale host session | Node audit | Verify `--remove-smb-mapping-during-unmount=true` |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform teams running mixed Linux and Windows Kubernetes nodes on SMB shares. |
| **Positioning & Messaging** | Official GA Kubernetes CSI driver for SMB across Linux and Windows. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-csi/csi-driver-smb` (`678` stars), Artifact Hub, and Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); maintained by Kubernetes SIG Storage. |
| **Sales Motion & Adoption Loop** | Adopted directly alongside Active Directory / Windows Server / NAS SMB shares. |
| **Ecosystem, Partnerships & Moats** | Dual-OS GA support, Kerberos flags, Windows HostProcess encryption defaults. |
| **Retention, Expansion & Risks** | Windows node complexity and ongoing Go/gRPC CVE churn. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave SMB CSI drivers external.
* **Verified storage `Interop`:** Record `v1.20.4` digests inside `srx-verify` (`ADR-0008`).
* **Encrypted by default:** Fail closed on policies that disable `--require-privacy-for-global-mapping`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes SMB CSI Driver Effective Today

* Offers a GA **`Apache-2.0`** dual-OS CSI driver (`v1.20.4`, `678` stars, `176` forks, `3` open issues) covering Linux and Windows with Kerberos flags, SMB encryption defaults, and active `2026` CVE patching.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps cross-OS CSI drivers strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Stores `v1.20.4` digests and CVE checks inside `srx-verify`.
* **Peer alignment:** Sits beside `csi-driver-nfs`, `azurefile-csi-driver`, and `node-driver-registrar`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Disabling SMB encryption (`--require-privacy-for-global-mapping=false`) on Windows HostProcess nodes.
* Relying on long-lived static SMB passwords when Kerberos is available.
* Embedding Go CSI drivers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-csi/csi-driver-smb Repository (Apache-2.0)](https://github.com/kubernetes-csi/csi-driver-smb)
* [csi-driver-smb `v1.20.4` Release Notes](https://github.com/kubernetes-csi/csi-driver-smb/releases/tag/v1.20.4)
* [csi-driver-smb `v1.20.2` Release Notes](https://github.com/kubernetes-csi/csi-driver-smb/releases/tag/v1.20.2)
* [csi-driver-smb `SECURITY_CONTACTS`](https://github.com/kubernetes-csi/csi-driver-smb/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [NFS CSI Driver Dossier](../csi-driver-nfs/README.md)
* [Azure File CSI Driver Dossier](../azurefile-csi-driver/README.md)
* [NFS Subdir External Provisioner Dossier](../nfs-subdir-external-provisioner/README.md)
* [Node Driver Registrar Dossier](../node-driver-registrar/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
