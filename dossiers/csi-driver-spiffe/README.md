# cert-manager CSI Driver SPIFFE

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [cert-manager/csi-driver-spiffe](https://github.com/cert-manager/csi-driver-spiffe) | [CSI Driver SPIFFE Docs](https://cert-manager.io/docs/usage/csi-driver-spiffe/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CSI driver delivering SPIFFE X.509 SVID workload identities (`cmd/`, `deploy/`, `design/`, `internal/`, `make/`, `test/`, `Makefile`, `LICENSES`, `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `SECURITY.md`, `klone.yaml`, `.golangci.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cert-manager CSI Driver SPIFFE** (`cert-manager/csi-driver-spiffe`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cert-manager/csi-driver-spiffe` | SPDX `Apache-2.0` | release `v0.16.0` | stars `90` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster ephemeral CSI driver DaemonSet (`cmd/`, `internal/`); deployed via `deploy/` or Helm charts. |
| **TUI** | None | Headless SPIFFE workload-identity CSI driver only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster PKI identity driver; no bundled IDE extension. |
| **Web** | None | Docs hosted at `cert-manager.io/docs/usage/csi-driver-spiffe/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `90` stars, `32` forks, and `5` open issues on `cert-manager/csi-driver-spiffe` (`main` branch).
* **Verified releases:** `v0.16.0` (`2026-11-26`), `v0.15.1` (`2026-10-23`), `v0.15.0` (`2026-08-05`), `v0.14.0` (`2026-06-17`), and `v0.13.0` (`2026-06-10`), pushed `2026-12-28`.
* **Build & governance files:** Ships `SECURITY.md`, `LICENSES`, `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `klone.yaml`, `.golangci.yaml`, `cmd/`, `deploy/`, `design/`, `internal/`, `make/`, and `test/`.
* **Security reporting note:** Root **`SECURITY.md` present**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Ephemeral SPIFFE SVID mounting (`cmd/`, `internal/`):** Intercepts pod CSI volume mounts, generates private keys strictly on node tmpfs, submits CSRs to `cert-manager`, and writes short-lived X.509 SVID certificates.
* **No private keys in etcd:** Keeps workload private keys out of Kubernetes Secrets and API server storage completely.
* **Approver & trust integration:** Designed to run beside `approver-policy` for SPIFFE URI validation and `trust-manager` for CA bundle distribution.
* **Design docs & manifests (`design/`, `deploy/`, `make/`):** Documents trust-domain architecture, Helm packaging, and build automation.
* **Verification suite (`test/`):** Exercises certificate issuance, automatic renewal, and pod mount lifecycle.
* **Governance & vendor sync (`OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `klone.yaml`, `LICENSES`, `SECURITY.md`):** Follows standard CNCF `cert-manager` subproject hygiene.
* **Active `2026` release pace (`v0.16.0`, `v0.15.1`, `v0.15.0`, `v0.14.0`, `v0.13.0`):** Five releases shipped inside six months through November `2026`, with pushes on `2026-12-28`.
* **Very low open backlog (`5` open issues across `90` stars):** Focused, actively maintained `cert-manager` component.
* **Complements `cert-manager`, `cert-manager-csi-driver`, `istio-csr`, `trust-manager`, `approver-policy`, & `spire`:** Completes CNCF workload-identity tooling beside SPIRE.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `cert-manager CSI Driver SPIFFE` strictly as an optional external PKI **`Interop`** driver (`ADR-0008`).

```mermaid
flowchart LR
    Pod["Workload Pod (tmpfs Mount)"] --> Drv["csi-driver-spiffe (v0.16.0)"]
    Drv --> CM["cert-manager CertificateRequest"]
    Pol["approver-policy Guardrails"] --> CM
    Trust["trust-manager CA Bundle"] --> Pod
    Sharbh["Sharbh / srx-verify (PKI Interop)"] --> Drv
```

---

## Release Notes and Feature Evolution

* **`v0.16.0` (`2026-11-26`, pushed `2026-12-28`, `90` stars, `Apache-2.0`):** Latest minor release after `v0.15.1` (`2026-10-23`), `v0.15.0` (`2026-08-05`), `v0.14.0` (`2026-06-17`), and `v0.13.0` (`2026-06-10`).
* **Steady monthly-to-bi-monthly cadence:** Consistent pre-1.0 releases aligned with `cert-manager` and `istio-csr`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/`, `design/`, `cert-manager.io/docs/usage/csi-driver-spiffe/`, and DaemonSet flags under `cmd/`.
* **Security scope:** Pair strictly with `approver-policy` to authorize SPIFFE URI requests, restrict node DaemonSet host-path mounts minimally, rotate trust bundles via `trust-manager`, pin `v0.16.0` digests, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless Kubernetes CSI driver.

---

## Developer Workflow Analysis

1. **Pin driver release (`v0.16.0`):** Align `csi-driver-spiffe` with cluster `cert-manager` version.
2. **Deploy `approver-policy`:** Enforce namespace-to-SPIFFE-ID binding rules before issuing SVIDs.
3. **Mount ephemeral SVID volume:** Configure workload pods to read certs and keys from node tmpfs instead of Secrets.
4. **Archive receipts:** Record `v0.16.0` digests and trust-domain configs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `90` stars, `32` forks, and `5` open issues on `cert-manager/csi-driver-spiffe` (`Apache-2.0`).
* **Issuance / mount latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (node-local Go CSI DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `cert-manager/csi-driver-spiffe`.
* **Root `SECURITY.md` present:** Official `cert-manager` security reporting policy available.
* **CA outage & renewal impact:** If `cert-manager` or the backing CA stalls, short-lived SVID renewals fail across pods rapidly.
* **Small community (`90` stars):** Niche adoption compared to `spire` or `cert-manager` core.

---

## Architectural Trade-offs and Limitations

* **`csi-driver-spiffe` vs. `spire`:** Reuses existing `cert-manager` issuers and CRDs without running a separate SPIRE server, trading smaller community scale (`90` stars) and pre-1.0 churn (`v0.16.0`).
* **Go CSI driver vs. pure Rust:** Official `cert-manager` subproject, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps PKI CSI drivers out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `SECURITY.md`, zero advisories. | Small `90`-star community; pre-1.0 (`v0.16.0`). |
| Private keys stay off etcd (tmpfs mount). | Depends heavily on `cert-manager` uptime. |

| Opportunities | Threats |
| :--- | :--- |
| Completes `cert-manager` identity stack. | `spire` dominates standalone SPIFFE adoption. |
| Active commits pushed `2026-12-28`. | Misconfigured approver breaks identity boundary. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `cert-manager CSI Driver SPIFFE` strictly as an optional external workload-identity **`Interop`** driver paired with `approver-policy` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | csi-driver-spiffe (`v0.16.0`) | istio-csr (`v0.20.0`) | spire | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI Driver) | Go (Agent) | Go (Server/Agent) | Pure Rust (`srx-verify`) |
| Primary role | SPIFFE via CSI | Istio CSR bridge | Full SPIFFE stack | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams maintain `cert-manager` HA, `approver-policy` rules, and trust-bundle rotation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Issues short-lived SPIFFE X.509 SVIDs via existing `cert-manager` issuers without operating SPIRE (`v0.16.0`).
* **SRE / operator:** Eliminates long-lived workload TLS private keys from Kubernetes etcd Secrets.
* **Developer:** Consumes auto-rotated mTLS certificates from an ephemeral pod mount automatically.
* **Switching costs and lock-in:** Low-to-moderate — emits standard SPIFFE X.509 SVIDs compatible with `spire` workloads.

---

## STRIDE Threat Model

| Category | Risk in csi-driver-spiffe (`v0.16.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Pod requests wrong SPIFFE URI | Enforce `approver-policy` URI constraints |
| **Tampering** | Modified DaemonSet image on node | Pin immutable `v0.16.0` image digests |
| **Repudiation** | Missing audit of issued SVIDs | Log `v0.16.0` & issuer receipts in `srx-verify` |
| **Information Disclosure** | Private key persisted to node disk | Use strictly memory-backed tmpfs mounts |
| **Denial of Service** | Backing CA outage blocks pod starts | Run HA `cert-manager` & alert on renewals |
| **Elevation of Privilege** | Privileged CSI node pod escape | Scope host-path mounts minimally |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Backing CA outage | Critical | Low | Short-lived SVID expiry | Renewal fail alert | Restore CA & force cert renewal |
| Missing `approver-policy` | High | Medium | Over-issued SPIFFE IDs | Policy audit | Enable strict URI approver rules |
| Trust bundle mismatch | High | Low | Cross-pod mTLS failure | Handshake errors | Re-sync via `trust-manager` |
| Pre-1.0 upgrade break | Low | Medium | Failed pod mount | Staging test fail | Follow `RELEASE.md` notes |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security engineers and platform teams adopting SPIFFE workload identity inside `cert-manager` clusters. |
| **Positioning & Messaging** | Official `cert-manager` CSI driver issuing ephemeral SPIFFE X.509 SVIDs into pods. |
| **Distribution & Acquisition Channels** | Distributed via `cert-manager/csi-driver-spiffe` (`90` stars) and `cert-manager.io` docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF `cert-manager` subproject. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from `cert-manager` users seeking SPIFFE without SPIRE. |
| **Ecosystem, Partnerships & Moats** | `SECURITY.md`, `approver-policy`, `trust-manager`, zero advisories. |
| **Retention, Expansion & Risks** | Small community (`90` stars) and strong `spire` ecosystem gravity. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave PKI CSI drivers external.
* **Verified PKI `Interop`:** Record `v0.16.0` digests and trust domains inside `srx-verify` (`ADR-0008`).
* **Secrets out of persistent stores:** Echoes Sharbh's posture keeping secrets outside child processes and static stores.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cert-manager CSI Driver SPIFFE Effective Today

* Offers a clean **`Apache-2.0`** `cert-manager` SPIFFE CSI driver (`v0.16.0`, `90` stars, `32` forks, `5` issues) with `SECURITY.md`, ephemeral tmpfs key generation, active December `2026` releases, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go PKI CSI drivers strictly out-of-process (`ADR-0008`).
* **Identity receipts:** Tracks `v0.16.0` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `cert-manager`, `cert-manager-csi-driver`, `istio-csr`, `trust-manager`, `approver-policy`, and `spire`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Issuing SPIFFE workload identities without strict `approver-policy` URI checks.
* Storing workload TLS private keys persistently inside etcd Secrets.
* Embedding Go PKI CSI drivers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [cert-manager/csi-driver-spiffe Repository (Apache-2.0)](https://github.com/cert-manager/csi-driver-spiffe)
* [csi-driver-spiffe `v0.16.0` Release Notes](https://github.com/cert-manager/csi-driver-spiffe/releases/tag/v0.16.0)
* [csi-driver-spiffe `SECURITY.md`](https://github.com/cert-manager/csi-driver-spiffe/blob/main/SECURITY.md)
* [CSI Driver SPIFFE Documentation](https://cert-manager.io/docs/usage/csi-driver-spiffe/)

---

## Cross-References

* [cert-manager Dossier](../cert-manager/README.md)
* [cert-manager CSI Driver Dossier](../cert-manager-csi-driver/README.md)
* [Istio CSR Dossier](../istio-csr/README.md)
* [Trust Manager Dossier](../trust-manager/README.md)
* [Approver Policy Dossier](../approver-policy/README.md)
* [SPIRE Dossier](../spire/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
