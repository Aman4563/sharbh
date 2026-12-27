# Node Feature Discovery (NFD)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/node-feature-discovery](https://github.com/kubernetes-sigs/node-feature-discovery) *(alias `kubernetes-incubator/node-feature-discovery`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes hardware-feature detection and node-labeling addon (`api/`, `cmd/`, `internal/`, `pkg/`, `source/`, `deployment/`, `demo/`, `examples/`, `enhancements/`, `docs/`, `scripts/`, `test/`, `testdata/`, `go.mod`, `go.sum`, `Makefile`, `Dockerfile.operand`, `Dockerfile.operator`, `Tiltfile`, `artifacthub-repo.yml`, `cloudbuild.yaml`, `codecov.yml`, `netlify.toml`, `CONTRIBUTING.md`, `LICENSE`, `OWNERS`, `README.md`, `SECURITY_CONTACTS`, `code-of-conduct.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Node Feature Discovery (NFD)** (`kubernetes-sigs/node-feature-discovery`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/node-feature-discovery` | SPDX `Apache-2.0` | release `v0.20.1` | stars `1,097` | pushed `2026-12-27` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as node worker, master, and operator binaries (`cmd/`, `Dockerfile.operand`, `Dockerfile.operator`) deployed via `deployment/`. |
| **TUI** | None | Headless Kubernetes node hardware-discovery addon only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster hardware-discovery addon; no bundled IDE extension. |
| **Web** | None | Docs hosted via `netlify.toml` and `docs/`; no bundled web UI. |
| **Mobile** | None | Cluster node-labeling addon only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,097` stars, `338` forks, and `8` open issues on `kubernetes-sigs/node-feature-discovery` (`master` branch).
* **Verified releases:** `v0.20.1` (`2026-10-23`), `v0.20.0` (`2026-10-16`), `v0.19.0` (`2026-07-10`), `v0.18.3` (`2025-11-05`), and `v0.18.2` (`2025-10-20`), pushed `2026-12-27`.
* **Verified org transfer:** Former `kubernetes-incubator/node-feature-discovery` redirects cleanly to `kubernetes-sigs/node-feature-discovery`.
* **Security file observation:** Root tracks `SECURITY_CONTACTS` and `OWNERS` (no root `SECURITY.md` observed on `HEAD`, while GitHub exposes `securityPolicyUrl`).

---

## Core Concepts and Technical Mechanisms

* **Hardware feature sources (`source/`, `api/`, `cmd/`, `pkg/`):** Detects host hardware capabilities and advertises structured node labels and feature objects for Kubernetes scheduling.
* **Operator and operand split (`Dockerfile.operator`, `Dockerfile.operand`, `deployment/`):** Separates lifecycle management images from node-level discovery workloads.
* **Ultra-low open backlog (`8` open issues across `1,097` stars):** Indicates exceptional focus and tight maintainer triage.
* **Active Q4 2026 updates (`v0.20.1`, `v0.20.0`, `v0.19.0`):** Pushed through `2026-12-27` after `v0.20.1` (`2026-10-23`) and `v0.18.3` (`2025-11-05`).
* **Design enhancements (`enhancements/`, `docs/`, `demo/`, `examples/`):** Records architectural proposals alongside runnable samples.
* **Artifact Hub metadata (`artifacthub-repo.yml`):** Publishes Helm discovery metadata cleanly for platform teams.
* **Local dev loop (`Tiltfile`, `Makefile`, `test/`, `testdata/`):** Supports repeatable local Kubernetes development and fixture-driven testing.
* **SIG CI & coverage (`cloudbuild.yaml`, `codecov.yml`, `netlify.toml`):** Wires automated builds, test coverage, and documentation publishing.
* **SIG governance (`OWNERS`, `SECURITY_CONTACTS`, `CONTRIBUTING.md`, `code-of-conduct.md`):** Follows Kubernetes SIGs rules with `SECURITY_CONTACTS` instead of a root `SECURITY.md`.
* **Core dependency for GPU stacks:** Supplies the node hardware labels consumed by `NVIDIA GPU Operator` and specialized schedulers.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of Kubernetes node-discovery DaemonSets and classifies **`Apache-2.0`** `Node Feature Discovery (NFD)` strictly as a remote cluster hardware-labeling **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Host["Worker Node Hardware (source/)"] --> NFD["NFD Worker & Master (v0.20.1)"]
    NFD --> Labels["Kubernetes Node Feature Labels"]
    Labels --> GPU["NVIDIA GPU Operator & Schedulers"]
    Op["Dockerfile.operator / deployment/"] --> NFD
    Sharbh["Sharbh / srx-verify (Hardware Interop)"] --> NFD
```

---

## Release Notes and Feature Evolution

* **`v0.20.1` (`2026-10-23`, pushed `2026-12-27`, `1,097` stars, `Apache-2.0`):** Latest patch after `v0.20.0` (`2026-10-16`) and `v0.19.0` (`2026-07-10`).
* **Active development through December 2026:** Continues active commits (`2026-12-27`) with only `8` open issues.
* **Pre-1.0 API cadence:** Moves steadily through `v0.18`, `v0.19`, and `v0.20` minors alongside `enhancements/`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deployment/`, `examples/`, `artifacthub-repo.yml`, `Tiltfile`, `cloudbuild.yaml`, and `go.mod`.
* **Security scope:** Restrict which node label namespaces NFD may advertise so untrusted nodes cannot spoof scheduler traits, pin `v0.20.1` digests for both operand and operator images, and follow `SECURITY_CONTACTS` plus the GitHub security policy tab because no root `SECURITY.md` is present.
* **Keybindings:** None; headless Kubernetes addon and operator.

---

## Developer Workflow Analysis

1. **Deploy `v0.20.1` via `deployment/`:** Align operator and operand container digests carefully.
2. **Allowlist advertised label prefixes:** Prevent accidental or unauthorized node taint/label injection.
3. **Wire scheduling affinities:** Target discovered hardware labels from `kueue`, GPU, or specialized workload specs.
4. **Archive verification receipts:** Record pinned `v0.20.1` tags and label prefix rules inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,097` stars, `338` forks, and `8` open issues on `kubernetes-sigs/node-feature-discovery` (`Apache-2.0`).
* **Label discovery latency & worker RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **DaemonSet idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY_CONTACTS`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **No root `SECURITY.md` observed:** Root uses Kubernetes SIGs `SECURITY_CONTACTS` instead of a standalone `SECURITY.md`.
* **Host inspection exposure:** Node worker pods probe host hardware attributes; broad host mounts or RBAC enlarge blast radius.
* **Label spoofing risk:** Overbroad node-labeling permissions let compromised nodes attract sensitive specialized workloads.

---

## Architectural Trade-offs and Limitations

* **Dynamic hardware discovery vs. static cloud labels:** Automates bare-metal and heterogeneous node labeling without manual ops, unnecessary on uniform cloud node pools.
* **Separate operator + operand images vs. single binary:** Clear upgrade separation while requiring paired version pinning.
* **External `Interop` vs. embedded runtime:** Sharbh keeps node-labeling DaemonSets strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Standard **`Apache-2.0`** K8s hardware discovery (`1,097` stars). | Worker pods need host inspection privileges. |
| Only `8` issues, pushed `2026-12-27`, SIG backing. | No root `SECURITY.md` (`SECURITY_CONTACTS` only). |

| Opportunities | Threats |
| :--- | :--- |
| Foundation for `gpu-operator` and AI schedulers. | Cloud providers pre-label uniform managed nodes. |
| `artifacthub-repo.yml` streamlines Helm adoption. | Label spoofing misroutes sensitive workloads. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Node Feature Discovery (NFD)` as a remote heterogeneous-cluster **`Interop`** target beside `NVIDIA GPU Operator`, `k8s-device-plugin`, and `Kueue` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | NFD (`v0.20.1`) | NVIDIA GPU Operator | k8s-device-plugin (`v0.20.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (addon/operator) | Go (operator) | Go (DaemonSet) | Pure Rust (`srx-verify`) |
| Primary focus | Node hardware labeling | Full GPU node stack | GPU resource exposure | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage node-labeling RBAC, operand upgrades, and small per-node footprint.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants automated hardware capability labels across heterogeneous AI and bare-metal clusters (`v0.20.1`).
* **SRE / operator:** Wants ultra-low issue churn (`8` issues) and clean `deployment/` operator/operand packaging.
* **Developer:** Wants pods to schedule onto matching hardware nodes declaratively via standard node selectors.
* **Switching costs and lock-in:** Low — labels follow Kubernetes conventions and can be mirrored by cloud node pools if replaced.

---

## STRIDE Threat Model

| Category | Risk in NFD (`v0.20.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Compromised node fakes hardware label | Restrict allowed label prefixes and RBAC |
| **Tampering** | Broad RBAC modifies NFD rules | Gate rule CRDs behind GitOps approvals |
| **Repudiation** | Missing audit of node label mutations | Retain Kubernetes API node-patch audit logs |
| **Information Disclosure** | Excessive node attributes leak host specs | Disable unneeded discovery sources |
| **Denial of Service** | Label churn triggers scheduler thrash | Pin stable `v0.20.1` rule configs |
| **Elevation of Privilege** | Worker pod escapes host inspection mount | Minimize mounts and run least-privilege SA |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Missing label breaks GPU pod | High | Medium | Workloads stuck pending | Pending pod alert | Verify worker pod and source rules |
| Spoofed node label | High | Low | Sensitive pod misplacement | RBAC/node audit | Restrict label allowlists and cordon node |
| Operator/operand skew | Medium | Medium | Ignored feature updates | Operator log error | Pin matching `v0.20.1` digests |
| Excess node-label churn | Low | Low | Scheduler CPU spike | API patch rate metric | Filter volatile hardware attributes |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI/ML infrastructure, HPC, and bare-metal Kubernetes platform teams. |
| **Positioning & Messaging** | Markets node feature discovery for Kubernetes (`kubernetes-sigs/node-feature-discovery`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`1,097` stars), Artifact Hub, and `NVIDIA GPU Operator`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-stewarded Kubernetes SIG project. |
| **Sales Motion & Adoption Loop** | Installed automatically as a dependency of GPU and accelerator operator stacks. |
| **Ecosystem, Partnerships & Moats** | `1,097` stars, `338` forks, only `8` open issues, Kubernetes SIG ownership. |
| **Retention, Expansion & Risks** | Uniform managed cloud pools reduce need for dynamic host discovery. |

### Sharbh Counter-GTM Playbook

* **Zero local discovery bloat:** Keep developer laptops clean of node-labeling DaemonSets.
* **Clean remote `Interop`:** Record pinned `v0.20.1` tags, label prefix allowlists, and `SECURITY_CONTACTS` in `srx-verify` (`ADR-0008`).
* **Least-privilege labeling:** Prevent arbitrary host traits from steering sensitive workloads.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Node Feature Discovery Effective Today

* Provides the standard **`Apache-2.0`** Kubernetes hardware-discovery addon (`v0.20.1`, `1,097` stars, `338` forks, `8` issues) with `Dockerfile.operator`, `Dockerfile.operand`, `enhancements/`, `SECURITY_CONTACTS`, and active `2026-12-27` commits.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves node-labeling DaemonSets strictly out-of-process (`ADR-0008`).
* **Governance receipts:** Tracks pinned `v0.20.1` digests, label allowlists, and `SECURITY_CONTACTS` inside `srx-verify`.
* **Peer alignment:** Sits beside `NVIDIA GPU Operator`, `k8s-device-plugin`, and `Kueue` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Letting unverified discovery sources inject arbitrary scheduling labels.
* Running host-inspection pods without minimal mounts and digest pins.
* Coupling local developer ADE binaries to cluster hardware-discovery addons.

---

## Primary Sources

* [kubernetes-sigs/node-feature-discovery Repository (Apache-2.0)](https://github.com/kubernetes-sigs/node-feature-discovery)
* [Node Feature Discovery `v0.20.1` Release Notes](https://github.com/kubernetes-sigs/node-feature-discovery/releases/tag/v0.20.1)
* [Node Feature Discovery `LICENSE` (Apache-2.0)](https://github.com/kubernetes-sigs/node-feature-discovery/blob/master/LICENSE)
* [Node Feature Discovery `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/node-feature-discovery/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [NVIDIA GPU Operator Dossier](../gpu-operator/README.md)
* [NVIDIA k8s-device-plugin Dossier](../k8s-device-plugin/README.md)
* [Kueue Dossier](../kueue/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
