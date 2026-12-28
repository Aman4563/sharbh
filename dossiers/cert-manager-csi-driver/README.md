# cert-manager CSI Driver

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [cert-manager/csi-driver](https://github.com/cert-manager/csi-driver) *(`cert-manager.io/docs/usage/csi-driver/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `LICENSES/` verified)
* **Language / Stack:** **Go** Kubernetes CSI ephemeral volume driver (`cmd/`, `deploy/`, `docs/`, `internal/`, `make/`, `pkg/`, `test/`, `klone.yaml`, `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `SECURITY.md`, `LICENSES/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cert-manager CSI Driver** (`cert-manager/csi-driver`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cert-manager/csi-driver` | SPDX `Apache-2.0` | release `v0.16.1` | stars `252` | pushed `2026-12-26` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Node-level DaemonSet CSI driver binary (`cmd/`); not a developer CLI. |
| **TUI** | None | Headless Kubernetes node CSI driver only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster TLS driver; no bundled IDE extension. |
| **Web** | None | Docs hosted at `cert-manager.io/docs/usage/csi-driver/` (`docs/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `252` stars, `61` forks, and `17` open issues on `cert-manager/csi-driver` (`main` branch).
* **Verified releases:** `v0.16.1` (`2026-10-23`), `v0.16.0` (`2026-08-05`), `v0.15.0` (`2026-05-21`), `v0.14.0` (`2026-04-17`), and `v0.13.0` (`2026-03-09`), pushed `2026-12-26`.
* **Governance & license hygiene:** Tracks `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `SECURITY.md`, `LICENSES/`, and `klone.yaml`.
* **Advisory status:** `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Ephemeral pod TLS certificates (`cmd/`, `internal/`, `pkg/`):** Issues and rotates X.509 key pairs directly into pod tmpfs mounts so private keys never sit inside Kubernetes `Secret` objects.
* **DaemonSet deployment model (`deploy/`):** Runs on cluster nodes to fulfill CSI inline ephemeral volume mounts alongside `cert-manager`.
* **Build & sync tooling (`make/`, `klone.yaml`):** Shares standardized `cert-manager` build recipes and synced upstream assets.
* **Release cadence (`v0.16.1`, `v0.16.0`, `v0.15.0`, `v0.14.0`, `v0.13.0`):** Five releases shipped between March and October `2026`, with commits continuing through `2026-12-26`.
* **Security & license tracking (`SECURITY.md`, `LICENSES/`):** Publishes root disclosure policy and explicit license inventory.
* **Compact open backlog (`17` open issues across `252` stars):** Small focused queue tied to node rotation and CSI driver compatibility.
* **Verification suite (`test/`, `RELEASE.md`):** Tests inline certificate mounting, renewal, and node lifecycle paths.
* **Complements `cert-manager`, `trust-manager`, & `cmctl`:** Extends core `cert-manager` issuance to node-local ephemeral identity mounts.
* **Privileged node DaemonSet boundary:** Node-level CSI drivers run with elevated mount permissions and kubelet socket access.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `cert-manager CSI Driver` strictly as an optional remote cluster TLS **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Pod["Pod Inline Ephemeral Volume"] --> CSI["cert-manager csi-driver (v0.16.1)"]
    CSI --> CM["cert-manager Issuer API"]
    CM --> Trust["trust-manager CA Bundles"]
    CLI["cmctl Diagnostics"] --> CM
    Sharbh["Sharbh / srx-verify (TLS Interop)"] --> CSI
```

---

## Release Notes and Feature Evolution

* **`v0.16.1` (`2026-10-23`, pushed `2026-12-26`, `252` stars, `Apache-2.0`):** Latest patch after `v0.16.0` (`2026-08-05`), `v0.15.0` (`2026-05-21`), `v0.14.0` (`2026-04-17`), and `v0.13.0` (`2026-03-09`).
* **Active pre-1.0 reliability:** Consistent minor updates advancing ephemeral certificate rotation.
* **Fresh December commits:** Pushes landed on `2026-12-26`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/`, `docs/`, `make/`, `klone.yaml`, `RELEASE.md`, and `SECURITY.md`.
* **Security scope:** Keep private keys strictly inside ephemeral tmpfs mounts, constrain issuer permissions per namespace, pin `v0.16.1` DaemonSet digests, audit privileged node mount specs, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless node CSI driver.

---

## Developer Workflow Analysis

1. **Install pinned DaemonSet (`v0.16.1`):** Deploy `deploy/` charts with verified digests alongside `cert-manager`.
2. **Declare inline pod volume:** Reference approved `Issuer` / `ClusterIssuer` settings in pod specs.
3. **Verify rotation:** Confirm ephemeral cert renewal without persisting private keys to etcd `Secret` objects.
4. **Archive receipts:** Store DaemonSet digests and `v0.16.1` tags inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `252` stars, `61` forks, and `17` open issues on `cert-manager/csi-driver` (`Apache-2.0`).
* **Issuance latency & mount overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (remote node-level Go DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `cert-manager/csi-driver`; follow `SECURITY.md` for private reporting.
* **Node privilege surface:** Requires privileged node DaemonSet mounts to serve kubelet CSI requests.
* **Smaller standalone ecosystem (`252` stars):** Specialized add-on used primarily by mature `cert-manager` deployments.
* **Pod startup dependency:** Pods block startup if `cert-manager` issuers or driver DaemonSets become unhealthy.

---

## Architectural Trade-offs and Limitations

* **Ephemeral `csi-driver` vs. `Secret`-backed certs:** Eliminates etcd private-key persistence and simplifies rotation, adding node DaemonSet complexity and startup coupling.
* **Go DaemonSet vs. pure Rust:** Native `cert-manager` ecosystem runtime, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps node CSI TLS drivers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`** key-less-in-etcd TLS (`v0.16.1`). | Privileged node DaemonSet surface. |
| `SECURITY.md`, `LICENSES/`, zero CVEs. | Small `252`-star niche add-on. |

| Opportunities | Threats |
| :--- | :--- |
| Hardens workload mTLS beside `trust-manager`. | Service-mesh sidecars handle mTLS natively. |
| Fits strict secret-hygiene compliance rules. | Pre-1.0 `v0.16.x` needs tested upgrades. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `cert-manager CSI Driver` strictly as an optional remote cluster TLS **`Interop`** target beside `cert-manager`, `trust-manager`, and `cmctl` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | csi-driver (`v0.16.1`) | cert-manager | trust-manager | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Node DaemonSet) | Go (Controller) | Go (Controller) | Pure Rust (`srx-verify`) |
| Primary role | Ephemeral TLS mounts | X.509 issuance | Trust bundle sync | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund node DaemonSet overhead, issuer HA, and upgrade validation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants ephemeral pod X.509 key pairs mounted without storing private keys in etcd (`v0.16.1`).
* **SRE / operator:** Wants automated certificate renewal and zero stale `Secret` cleanup scripts.
* **Developer:** Wants simple TLS mount paths inside pod specs backed by `cert-manager` issuers.
* **Switching costs and lock-in:** Low — standard Kubernetes CSI inline volumes and X.509 PEM files work with any TLS app.

---

## STRIDE Threat Model

| Category | Risk in csi-driver (`v0.16.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Pod requests unauthorized DNS SAN | Enforce issuer policy & namespace checks |
| **Tampering** | Compromised node alters mounted cert | Restrict DaemonSet RBAC & pin `v0.16.1` |
| **Repudiation** | Missing audit of cert issuance | Log issuance & tags inside `srx-verify` |
| **Information Disclosure** | Private key copied off tmpfs volume | Keep keys non-persistent & read-only mounts |
| **Denial of Service** | Issuer outage stalls pod startup | Monitor issuer readiness & HA replicas |
| **Elevation of Privilege** | Privileged DaemonSet escape risk | Harden hostPath/mount scopes & patch nodes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Issuer unavailable | High | Low | New pods fail mount | Pod event & cert alerts | Restore `cert-manager` issuer |
| Node DaemonSet crash | High | Low | Pod restarts blocked | DaemonSet readiness alert | Roll back to prior tag |
| Misconfigured SAN policy | Medium | Medium | Unauthorized cert names | Policy audit check | Tighten issuer approval rules |
| Renewal lag | Medium | Low | Expiring workload TLS | Expiry metric alert | Inspect driver logs & renew |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security-focused platform teams running `cert-manager` who prohibit private keys in etcd `Secret` objects. |
| **Positioning & Messaging** | Markets node-local ephemeral X.509 certificate volumes for Kubernetes pods (`cert-manager.io`). |
| **Distribution & Acquisition Channels** | Distributed via `cert-manager/csi-driver` (`252` stars) and official `cert-manager` documentation. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF `cert-manager` ecosystem project. |
| **Sales Motion & Adoption Loop** | Adopted naturally by existing `cert-manager` operators hardening pod mTLS. |
| **Ecosystem, Partnerships & Moats** | `OWNERS`, `SECURITY.md`, `LICENSES/`, tight pairing with `cert-manager` and `trust-manager`. |
| **Retention, Expansion & Risks** | Service-mesh mTLS stacks absorb overlapping use cases on some clusters. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave node CSI drivers external.
* **Ephemeral-TLS `Interop`:** Record `v0.16.1` DaemonSet digests inside `srx-verify` (`ADR-0008`).
* **Least-privilege node specs:** Audit privileged DaemonSet mounts before cluster rollout.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cert-manager CSI Driver Effective Today

* Provides an **`Apache-2.0`** ephemeral X.509 CSI volume driver (`v0.16.1`, `252` stars, `61` forks, `17` issues) with `SECURITY.md`, `LICENSES/`, `OWNERS`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps node-level TLS drivers strictly out-of-process (`ADR-0008`).
* **Digest & tag receipts:** Tracks `v0.16.1` tags and DaemonSet digests inside `srx-verify`.
* **Peer alignment:** Sits beside `cert-manager`, `trust-manager`, and `cmctl` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Persisting long-lived workload private keys inside etcd `Secret` objects when ephemeral mounts suffice.
* Deploying privileged node DaemonSets without digest pinning and RBAC minimization.
* Embedding Go CSI drivers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [cert-manager/csi-driver Repository (Apache-2.0)](https://github.com/cert-manager/csi-driver)
* [cert-manager CSI Driver Docs](https://cert-manager.io/docs/usage/csi-driver/)
* [csi-driver `v0.16.1` Release Notes](https://github.com/cert-manager/csi-driver/releases/tag/v0.16.1)
* [csi-driver `SECURITY.md`](https://github.com/cert-manager/csi-driver/blob/main/SECURITY.md)

---

## Cross-References

* [cert-manager Dossier](../cert-manager/README.md)
* [trust-manager Dossier](../trust-manager/README.md)
* [cmctl Dossier](../cmctl/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
