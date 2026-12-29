# CSI External Health Monitor

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-csi/external-health-monitor](https://github.com/kubernetes-csi/external-health-monitor)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.0`, `csi/spec v1.13.0`, `csi-lib-utils v0.25.0`, `google.golang.org/grpc v1.83.2`) Kubernetes CSI sidecar controller for volume health monitoring (`cmd/csi-external-health-monitor-controller/main.go`, `pkg/controller`, `pkg/features`, `pkg/metrics`, `deploy/`, `release-tools/`, `vendor/`, `CHANGELOG`, `CONTRIBUTING.md`, `Makefile`, `OWNERS`, `OWNERS_ALIASES`, `README.md`, `RELEASE.md`, `SECURITY_CONTACTS`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **CSI External Health Monitor** (`kubernetes-csi/external-health-monitor`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-csi/external-health-monitor` | SPDX `Apache-2.0` | release `v0.19.0` | stars `69` | pushed `2026-12-14` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes CSI sidecar controller (`cmd/csi-external-health-monitor-controller/main.go`); installed via `deploy/`. |
| **TUI** | None | Headless CSI volume health monitoring sidecar only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster storage sidecar; no bundled IDE extension. |
| **Web** | None | Docs and release notes live in `README.md` and `CHANGELOG`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `69` stars, `63` forks, and `1` open issue on `kubernetes-csi/external-health-monitor` (`master` branch, HEAD `b61c6b1da` committed `2026-10-26`, pushed `2026-12-14`).
* **Verified releases:** Latest **`v0.19.0`** (`2026-09-15`), after `v0.18.0` (`2026-05-28`), `v0.17.0` (`2026-02-17`), and `v0.16.0` (`2025-09-17`).
* **CLI flags (`cmd/csi-external-health-monitor-controller/main.go`):** `--monitor-interval` (`1m`), `--resync` (`10m`), `--timeout` (`15s`), `--list-volumes-interval` (`5m`), `--volume-list-add-interval` (`5m`), `--worker-threads` (`10`), plus `csi-lib-utils/standardflags`, JSON logging, and leader election.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **CSI volume health RPC polling (`pkg/controller`):** Calls `ControllerListVolumeHealth` and CSI volume health RPCs against the paired CSI driver over a Unix socket and patches abnormal volume conditions/events onto Kubernetes PVCs.
* **Alpha feature maturity:** Volume Health underwent a major update in Kubernetes `1.37` (`v0.19.0`) while remaining **Alpha** (first introduced in Kubernetes `1.19`).
* **Tunable polling & worker queues:** Separates `--monitor-interval` (`1m`), `--list-volumes-interval` (`5m`), `--volume-list-add-interval` (`5m`), `--resync` (`10m`), and `--worker-threads` (`10`).
* **Standard CSI sidecar plumbing (`csi-lib-utils v0.25.0`, `spec v1.13.0`):** Uses leader election, `automaxprocs`, structured JSON logging, and standard metrics endpoint registration.
* **Vendored dependency tree (`vendor/`):** Pins Go dependencies cleanly including `google.golang.org/grpc v1.83.2`.
* **Near-zero open backlog (`1` open issue):** Steady quarterly release rhythm across `2025`–`2026`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `CSI External Health Monitor` strictly as an optional external Kubernetes Alpha storage **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Sidecar["external-health-monitor (v0.19.0, Alpha)"] -->|"gRPC ListVolumeHealth"| Driver["CSI Driver Socket"]
    Sidecar -->|"Events / Conditions"| PVC["Kubernetes PVC Status"]
    Sidecar --> Metrics["CSI Sidecar /metrics"]
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> Sidecar
```

---

## Release Notes and Feature Evolution

* **`v0.19.0` (`2026-09-15`, pushed `2026-12-14`, `69` stars, `Apache-2.0`):** Reflected the major Kubernetes `1.37` Volume Health update (feature remains **Alpha**) and updated controller condition recording.
* **`v0.18.0` (`2026-05-28`), `v0.17.0` (`2026-02-17`), & `v0.16.0` (`2025-09-17`):** Regular Alpha sidecar releases keeping `csi-lib-utils`, `grpc`, and Kubernetes API dependencies current.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/` manifests and CLI flags on `cmd/csi-external-health-monitor-controller/main.go`.
* **Key flags:** `--monitor-interval` (`1m`), `--resync` (`10m`), `--timeout` (`15s`), `--list-volumes-interval` (`5m`), `--volume-list-add-interval` (`5m`), `--worker-threads` (`10`).
* **Security scope:** Treat Volume Health as **Alpha** (subject to breaking changes), scope sidecar RBAC strictly to PVC/PV status patches and events, pin `v0.19.0` digests, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes CSI sidecar.

---

## Developer Workflow Analysis

1. **Verify driver support:** Confirm the target CSI driver implements controller volume health RPCs before enabling the sidecar.
2. **Tune intervals:** Adjust `--monitor-interval`, `--list-volumes-interval`, and `--worker-threads` to avoid overloading cloud storage APIs.
3. **Track Alpha status:** Re-verify PVC condition semantics on every Kubernetes minor upgrade (`1.37` update in `v0.19.0`).
4. **Archive receipts:** Record `v0.19.0` digests and Alpha caveat inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `69` stars, `63` forks, and `1` open issue on `kubernetes-csi/external-health-monitor` (`Apache-2.0`).
* **Health RPC latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go CSI sidecar container).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `kubernetes-csi/external-health-monitor`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` without a root `SECURITY.md`.
* **Long-lived Alpha maturity:** Volume Health stayed in Alpha from Kubernetes `1.19` through the major `1.37` update, carrying breaking-change risk for automation built on its events/conditions.
* **RBAC & API-server load:** Patches PVC status/events continuously at `--worker-threads=10`, requiring tight RBAC and API-server headroom monitoring.

---

## Architectural Trade-offs and Limitations

* **Controller health sidecar vs. `livenessprobe` sidecar:** `livenessprobe` checks whether the CSI plugin socket itself is alive, whereas `external-health-monitor` checks whether underlying volumes remain healthy.
* **Alpha instability:** Still Alpha after Kubernetes `1.37`, so production SLOs should not rely on it exclusively.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `1` open issue, zero advisories. | Still **Alpha** after K8s `1.19`–`1.37`. |
| `csi/spec v1.13.0`, `grpc v1.83.2`, vendored deps. | No root `SECURITY.md`; driver adoption uneven. |

| Opportunities | Threats |
| :--- | :--- |
| Proactive PVC abnormal-volume alerting. | Breaking API changes across K8s upgrades. |
| Complements `livenessprobe` & CSI sidecars. | Polling loops can hit cloud API rate limits. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `CSI External Health Monitor` strictly as an optional external **Alpha** storage **`Interop`** target paired with conservative polling intervals (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | external-health-monitor (`v0.19.0`) | livenessprobe (`v2.20.1`) | external-resizer (`v2.3.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI Sidecar) | Go (CSI Sidecar) | Go (CSI Sidecar) | Pure Rust (`srx-verify`) |
| Primary role | Volume health Alpha events | CSI `/healthz` liveness | PVC volume expansion | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb Alpha upgrade churn, sidecar memory, and Kubernetes/cloud API polling load.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Surfaces abnormal volume events and PVC conditions for CSI-backed stateful workloads (`v0.19.0`).
* **SRE / operator:** Complements `livenessprobe` plugin checks with underlying volume-health alerts across Kubernetes `1.37+`.
* **Developer:** Sees storage health events directly on PVCs when diagnosing failing stateful pods.
* **Switching costs and lock-in:** Low — uses standard CSI/Kubernetes sidecar conventions; main churn triggers are Alpha API churn or lack of target CSI driver support.

---

## STRIDE Threat Model

| Category | Risk in external-health-monitor (`v0.19.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue container accesses CSI Unix socket | Restrict socket mount & pod permissions |
| **Tampering** | Excessive RBAC mutates unrelated PVC fields | Scope RBAC strictly to health status/events |
| **Repudiation** | Unrecorded Alpha sidecar version | Record `v0.19.0` digests inside `srx-verify` |
| **Information Disclosure** | Volume events expose storage backend paths | Restrict namespace event read RBAC |
| **Denial of Service** | Aggressive polling throttles CSI/cloud APIs | Raise `--list-volumes-interval` & cap workers |
| **Elevation of Privilege** | Sidecar inherits driver privileges | Keep least-privilege sidecar securityContext |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Alpha API behavior shift | Medium | Medium | Broken volume alerts on upgrade | K8s upgrade smoke test | Adjust alerts to match `v0.19.0+` |
| Driver lacks health RPC | Low | High | No health events emitted | Sidecar startup logs | Disable sidecar until supported |
| API-server patch storm | Medium | Low | Elevated API latency | Sidecar `/metrics` | Lower `--worker-threads` & widen intervals |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes storage engineers running stateful CSI fleets seeking proactive volume-health visibility. |
| **Positioning & Messaging** | Official Kubernetes CSI sidecar controller for volume health monitoring (Alpha). |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-csi/external-health-monitor` (`69` stars) and `deploy/` manifests. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); maintained by Kubernetes SIG Storage. |
| **Sales Motion & Adoption Loop** | Bundled optionally alongside CSI drivers supporting health RPCs. |
| **Ecosystem, Partnerships & Moats** | Official `kubernetes-csi` home, `spec v1.13.0`, `1` open issue. |
| **Retention, Expansion & Risks** | Prolonged Alpha status (Kubernetes `1.19`–`1.37`) slowing broad production adoption. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave CSI sidecars external.
* **Verified Alpha `Interop`:** Mark Alpha status and pin `v0.19.0` digests inside `srx-verify` (`ADR-0008`).
* **Conservative polling:** Require tuned interval/worker limits in reviewed manifests.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes CSI External Health Monitor Effective Today

* Offers the official **`Apache-2.0`** CSI volume-health sidecar (`v0.19.0`, `69` stars, `63` forks, `1` open issue) updated for Kubernetes `1.37` with `csi/spec v1.13.0`, `grpc v1.83.2`, `SECURITY_CONTACTS`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Kubernetes CSI sidecars strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.19.0` digests and Alpha maturity caveats inside `srx-verify`.
* **Peer alignment:** Sits beside `livenessprobe`, `external-resizer`, `external-provisioner`, and `node-driver-registrar`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on long-lived Alpha event schemas for mission-critical SLO gates without fallbacks.
* Granting sidecars broader PVC mutation RBAC than health status/events require.
* Embedding Go CSI sidecar controllers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-csi/external-health-monitor Repository (Apache-2.0)](https://github.com/kubernetes-csi/external-health-monitor)
* [external-health-monitor `v0.19.0` Release Notes](https://github.com/kubernetes-csi/external-health-monitor/releases/tag/v0.19.0)
* [external-health-monitor `SECURITY_CONTACTS`](https://github.com/kubernetes-csi/external-health-monitor/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [CSI Livenessprobe Dossier](../livenessprobe/README.md)
* [CSI External Resizer Dossier](../external-resizer/README.md)
* [External Provisioner Dossier](../external-provisioner/README.md)
* [Node Driver Registrar Dossier](../node-driver-registrar/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
