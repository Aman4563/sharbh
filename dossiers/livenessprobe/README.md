# CSI Livenessprobe

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-csi/livenessprobe](https://github.com/kubernetes-csi/livenessprobe)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes CSI health-monitoring sidecar (`cmd/`, `deployment/`, `hack/`, `release-tools/`, `vendor/`, `CHANGELOG/`, `Dockerfile`, `Dockerfile.Windows`, `Makefile`, `cloudbuild.yaml`, `.cloudbuild.sh`, `.prow.sh`, `OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **CSI Livenessprobe** (`kubernetes-csi/livenessprobe`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-csi/livenessprobe` | SPDX `Apache-2.0` | release `v2.20.1` | stars `102` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Pod-local CSI health-check sidecar (`cmd/`) deployed inside storage driver pods via `deployment/`. |
| **TUI** | None | Headless CSI liveness probe HTTP bridge only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Storage health sidecar; no bundled IDE extension. |
| **Web** | Minimal | Exposes local HTTP `/healthz` endpoint polled by `kubelet`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `102` stars, `128` forks, and `1` open issue on `kubernetes-csi/livenessprobe` (`master` branch).
* **Verified releases:** `v2.20.1` (`2026-11-23`), `v2.20.0` (`2026-09-04`), `v2.19.0` (`2026-05-25`), `v2.18.0` (`2026-02-13`), and `v2.17.0` (`2025-09-18`), pushed `2026-12-28`.
* **Build & governance files:** Ships `OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`, `CHANGELOG/`, `Dockerfile`, `Dockerfile.Windows`, `Makefile`, `cloudbuild.yaml`, `.cloudbuild.sh`, `.prow.sh`, `cmd/`, `deployment/`, `hack/`, `release-tools/`, and `vendor/`.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed**; GitHub exposes `securityPolicyUrl`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **CSI `Probe` RPC bridge (`cmd/`):** Queries the sibling CSI driver Unix socket using the standard `Probe` RPC and translates status into an HTTP `/healthz` endpoint for `kubelet`.
* **Cross-OS container builds (`Dockerfile`, `Dockerfile.Windows`):** Supports Linux and Windows Kubernetes worker nodes.
* **Reference manifests (`deployment/`, `hack/`):** Demonstrates pod-local sidecar wiring and probe timeout settings.
* **Shared CSI release tooling (`release-tools/`, `CHANGELOG/`):** Reuses standard `kubernetes-csi` build, verification, and changelog conventions.
* **Vendored Go dependencies (`vendor/`):** Pins dependency sources cleanly inside the repository.
* **Upstream CI pipelines (`cloudbuild.yaml`, `.cloudbuild.sh`, `.prow.sh`):** Executes Kubernetes Prow and Cloud Build verification.
* **SIG Storage ownership (`OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`):** Maintained under official Kubernetes CSI governance.
* **Steady `v2.x` cadence (`v2.20.1`, `v2.20.0`, `v2.19.0`, `v2.18.0`, `v2.17.0`):** Five releases across fourteen months through November `2026`, with pushes on `2026-12-28`.
* **Near-zero backlog (`1` open issue across `102` stars):** Minimal, highly stable single-purpose sidecar.
* **Complements `external-provisioner`, `external-attacher`, `external-resizer`, & `node-driver-registrar`:** Completes the core `kubernetes-csi` sidecar matrix.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `CSI Livenessprobe` strictly as an optional storage health sidecar **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Kubelet["kubelet HTTP Probe"] --> LP["livenessprobe (v2.20.1)"]
    LP --> Sock["CSI Driver Unix Socket"]
    Ext["external-provisioner and resizer"] --> Sock
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> LP
```

---

## Release Notes and Feature Evolution

* **`v2.20.1` (`2026-11-23`, pushed `2026-12-28`, `102` stars, `Apache-2.0`):** Latest patch release after `v2.20.0` (`2026-09-04`), `v2.19.0` (`2026-05-25`), `v2.18.0` (`2026-02-13`), and `v2.17.0` (`2025-09-18`).
* **Stable `v2.x` cadence:** Predictable quarterly maintenance aligned with Kubernetes CSI releases.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deployment/`, `CHANGELOG/`, and sidecar flags specifying `--csi-address` and `--health-port`.
* **Security scope:** Bind `/healthz` strictly to pod-local probe traffic, mount only the exact CSI Unix socket path, run pinned `v2.20.1` digests as non-root where supported, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless CSI health sidecar.

---

## Developer Workflow Analysis

1. **Pin sidecar digest (`v2.20.1`):** Align image version with target Kubernetes and CSI driver specs.
2. **Mount minimal socket dir:** Share only the CSI driver Unix socket `emptyDir`.
3. **Tune probe thresholds:** Set conservative `failureThreshold` and `periodSeconds` to avoid restart loops.
4. **Archive receipts:** Store `v2.20.1` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `102` stars, `128` forks, and `1` open issue on `kubernetes-csi/livenessprobe` (`Apache-2.0`).
* **Probe latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (pod-local Go CSI sidecar).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-csi/livenessprobe`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` with GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Restart-storm risk:** Overly aggressive liveness probe timeouts during transient cloud throttling can restart healthy storage driver pods needlessly.

---

## Architectural Trade-offs and Limitations

* **Sidecar `livenessprobe` vs. driver-native HTTP health:** Reuses official CSI RPC probing across vendors, adding one extra container per storage pod (`v2.20.1`).
* **Go sidecar vs. pure Rust:** Official `kubernetes-csi` component, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps storage sidecars out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v2.20.1`, zero advisories. | Small standalone visibility (`102` stars). |
| Linux & Windows images, `1` open issue. | Aggressive thresholds trigger pod restarts. |

| Opportunities | Threats |
| :--- | :--- |
| Completes `kubernetes-csi` sidecar set. | Vendors can expose `/healthz` natively. |
| Active commits pushed `2026-12-28`. | Version skew stalls health reporting. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `CSI Livenessprobe` strictly as an optional external CSI health sidecar **`Interop`** target with tuned timeouts (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | livenessprobe (`v2.20.1`) | node-driver-registrar (`v2.18.1`) | external-resizer (`v2.3.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Sidecar) | Go (Sidecar) | Go (Sidecar) | Pure Rust (`srx-verify`) |
| Primary role | CSI `/healthz` | Node registration | Volume expansion | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage sidecar digest updates and probe thresholds.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Exposes uniform `kubelet` liveness endpoints across Linux and Windows CSI driver pods (`v2.20.1`).
* **SRE / operator:** Recovers wedged storage driver pods automatically while avoiding false-positive restart storms.
* **Developer:** Relies on healthy cluster storage infrastructure without custom probe logic.
* **Switching costs and lock-in:** Low — standard CSI `Probe` RPC and HTTP `/healthz`.

---

## STRIDE Threat Model

| Category | Risk in livenessprobe (`v2.20.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue listener mimics `/healthz` | Keep port pod-local & verify pod specs |
| **Tampering** | Modified sidecar masks failing driver | Pin immutable `v2.20.1` image digests |
| **Repudiation** | Missing audit of sidecar release | Store `v2.20.1` digest inside `srx-verify` |
| **Information Disclosure** | Error messages leak socket paths | Restrict probe endpoint internally |
| **Denial of Service** | Tight probe causes driver crash loop | Use conservative thresholds & backoff |
| **Elevation of Privilege** | Excess host mounts on DaemonSet pod | Mount only exact CSI socket directory |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| False-positive restart loop | High | Medium | Dropped storage mounts | Restart count alert | Increase timeout & `failureThreshold` |
| Missing CSI socket | Medium | Low | Unhealthy driver pod | Probe failure event | Verify shared `emptyDir` path |
| Version skew | Low | Low | Failed `Probe` RPC | Sidecar error log | Align `v2.20.1` with CSI driver |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` / policy URL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | CSI storage driver vendors and Kubernetes platform teams managing DaemonSets. |
| **Positioning & Messaging** | Official `kubernetes-csi` sidecar translating CSI `Probe` RPCs to HTTP `/healthz`. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-csi/livenessprobe` (`102` stars) and vendor CSI manifests. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Kubernetes SIG Storage project. |
| **Sales Motion & Adoption Loop** | Bundled transparently inside third-party CSI driver charts. |
| **Ecosystem, Partnerships & Moats** | `release-tools/`, Linux & Windows builds, `1` issue, zero advisories. |
| **Retention, Expansion & Risks** | Tiny standalone star count (`102`) as an embedded vendor helper. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave CSI sidecars external.
* **Verified storage `Interop`:** Record `v2.20.1` digests inside `srx-verify` (`ADR-0008`).
* **Minimal probe footprint:** Mount only required pod-local sockets and tune timeouts carefully.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes CSI Livenessprobe Effective Today

* Offers the official **`Apache-2.0`** Kubernetes CSI health-check sidecar (`v2.20.1`, `102` stars, `128` forks, `1` issue) with Linux/Windows images, `SECURITY_CONTACTS`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go CSI sidecars strictly out-of-process (`ADR-0008`).
* **Sidecar receipts:** Tracks `v2.20.1` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `external-provisioner`, `external-attacher`, `external-resizer`, and `node-driver-registrar`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Over-aggressive health probes that amplify transient latency into pod restart storms.
* Shipping unpinned sidecar tags across cluster upgrade waves.
* Embedding Go storage sidecars inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-csi/livenessprobe Repository (Apache-2.0)](https://github.com/kubernetes-csi/livenessprobe)
* [livenessprobe `v2.20.1` Release Notes](https://github.com/kubernetes-csi/livenessprobe/releases/tag/v2.20.1)
* [livenessprobe `SECURITY_CONTACTS`](https://github.com/kubernetes-csi/livenessprobe/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [External Provisioner Dossier](../external-provisioner/README.md)
* [External Attacher Dossier](../external-attacher/README.md)
* [CSI External Resizer Dossier](../external-resizer/README.md)
* [Node Driver Registrar Dossier](../node-driver-registrar/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
