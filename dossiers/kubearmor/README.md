# KubeArmor

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubearmor/KubeArmor](https://github.com/kubearmor/KubeArmor) *(`kubearmor.io/`, alias `accuknox/KubeArmor`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go / eBPF / LSM** runtime security enforcement daemon for Kubernetes (`KubeArmor/`, `pkg/`, `protobuf/`, `deployments/`, `examples/`, `getting-started/`, `contribution/`, `tests/`, `wiki/`, `Dockerfile`, `Dockerfile.init`, `ADOPTERS.md`, `CODEOWNERS`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `RELEASES.md`, `SECURITY.md`, `STABLE-RELEASE`, `SUMMARY.md`, `.licenserc.yaml`, `renovate.json`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **KubeArmor** (`kubearmor/KubeArmor`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubearmor/KubeArmor` | SPDX `Apache-2.0` | release `v1.7.8` | stars `2,666` | pushed `2026-12-24` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a node-level daemon (`KubeArmor/`) configured via policy CRDs, `deployments/`, and `kubectl`. |
| **TUI** | None | Headless kernel-LSM enforcement daemon and YAML policy workflow only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster runtime-security daemon; no bundled IDE extension. |
| **Web** | None | Documentation hosted at `kubearmor.io/` (`wiki/`, `.gitbook`, `SUMMARY.md`). |
| **Mobile** | None | Linux/Kubernetes node security daemon only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,666` stars, `589` forks, and `269` open issues on `kubearmor/KubeArmor` (`main` branch).
* **Verified releases:** `v1.7.8` (`2026-12-15`), `v1.7.9-rc3` (`2026-12-24`), `v1.7.9-rc2` (`2026-12-20`, pre-release), `v1.7.9-rc1` (`2026-12-18`), and `v1.7.7` (`2026-11-24`), pushed `2026-12-24`.
* **Org transfer lineage:** Former `accuknox/KubeArmor` redirects cleanly to `kubearmor/KubeArmor`.
* **Governance & release tracking:** Root tracks `ADOPTERS.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `RELEASES.md`, `SECURITY.md`, `STABLE-RELEASE`, `.licenserc.yaml`, and `renovate.json`.

---

## Core Concepts and Technical Mechanisms

* **LSM-based inline enforcement (`KubeArmor/`):** Applies Linux Security Module primitives (LSM-BPF and AppArmor) to block unauthorized file, process, and network actions inside workloads.
* **Protobuf telemetry contracts (`protobuf/`, `pkg/`):** Serializes runtime alerts and enforcement events cleanly for external SIEM or observability pipelines.
* **Init & daemon containers (`Dockerfile`, `Dockerfile.init`, `deployments/`):** Packages kernel setup helpers separately from the main enforcement DaemonSet.
* **Declarative policy examples (`examples/`, `getting-started/`):** Ships workload-hardening templates for least-privilege runtime profiles.
* **Active RC & patch cadence (`v1.7.8`, `v1.7.9-rc3`):** Delivers rapid December `2026` iterations with explicit `STABLE-RELEASE` and `RELEASES.md` tracking.
* **License & dependency automation (`.licenserc.yaml`, `renovate.json`):** Guards **`Apache-2.0`** header compliance and automates dependency bumps.
* **CNCF governance (`ADOPTERS.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `CODEOWNERS`):** Documents neutral community stewardship beyond the original vendor org.
* **Security disclosure (`SECURITY.md`):** Publishes root vulnerability reporting instructions for runtime-security findings.
* **Docs & community onboarding (`wiki/`, `.gitbook`, `SUMMARY.md`, `contribution/`):** Organizes operator guides and contributor workflows in-tree.
* **Integration verification (`tests/`, `codecov.yml`, `.codespellrc`):** Checks runtime policy enforcement behavior and documentation accuracy.
* **Why Sharbh uses it as Interop:** Sharbh keeps developer laptops free of privileged kernel-LSM DaemonSets and uses **`Apache-2.0`** `KubeArmor` strictly as an optional remote Kubernetes runtime-enforcement **`Interop`** layer (`ADR-0008`).

```mermaid
flowchart LR
    Policy["Security Policy CRDs"] --> KA["KubeArmor Daemon (v1.7.8)"]
    KA --> LSM["Linux LSM-BPF / AppArmor"]
    LSM --> Pods["Hardened Cluster Workloads"]
    Tetra["Tetragon / Falco (Peers)"] --> Pods
    Sharbh["Sharbh / srx-verify (Remote Security Interop)"] --> KA
```

---

## Release Notes and Feature Evolution

* **`v1.7.8` (`2026-12-15`) & `v1.7.9-rc3` (`2026-12-24`, pushed `2026-12-24`, `2,666` stars, `Apache-2.0`):** Active monthly-or-faster release rhythm backed by `v1.7.7` (`2026-11-24`).
* **Transparent stability pointer (`STABLE-RELEASE`):** Tracks the recommended production release line separately from release candidates (`v1.7.9-rc1` to `v1.7.9-rc3`).
* **Moderate backlog (`269` open issues, `589` forks):** Reflects ongoing kernel/LSM matrix compatibility work across distributions.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deployments/`, `examples/`, `protobuf/`, `STABLE-RELEASE`, `.licenserc.yaml`, and `renovate.json`.
* **Security scope:** Test deny policies in audit mode before blocking production workloads, protect privileged `KubeArmor/` DaemonSet pods via dedicated namespaces, pin `STABLE-RELEASE` (`v1.7.8`) rather than RC tags, and verify Linux kernel LSM support across node images.
* **Keybindings:** None; headless node-security daemon and CRD YAML.

---

## Developer Workflow Analysis

1. **Verify node kernel LSMs:** Confirm LSM-BPF or AppArmor readiness on target cluster nodes before rollout.
2. **Deploy `STABLE-RELEASE`:** Install `v1.7.8` using scoped `deployments/` manifests into a dedicated security namespace.
3. **Stage audit-mode policies:** Validate candidate `examples/` rules against workload telemetry (`protobuf/`) before enabling hard denies.
4. **Archive enforcement receipts:** Store pinned policy revisions and alert verification checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,666` stars, `589` forks, and `269` open issues on `kubearmor/KubeArmor` (`Apache-2.0`).
* **LSM-BPF policy enforcement latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **DaemonSet per-node idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Privileged kernel-level DaemonSet:** Compromising the node security daemon yields high blast radius across co-located workloads.
* **Self-inflicted outage risk:** Overly strict deny rules can terminate critical application processes or block legitimate config reads.
* **Kernel heterogeneity:** LSM-BPF availability varies across older or hardened Linux node kernels.

---

## Architectural Trade-offs and Limitations

* **Inline LSM blocking vs. passive detection:** Prevents disallowed syscalls/file access before execution rather than alerting post-facto, increasing rollback discipline needs compared to passive audit tools.
* **Workload hardening vs. local ADE portability:** Requires Linux kernel LSMs and privileged DaemonSets, unfit for cross-platform developer laptops.
* **External `Interop` vs. embedded runtime:** Sharbh keeps kernel-LSM enforcement strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Active **`Apache-2.0`** LSM enforcement (`v1.7.8`, `2,666` stars). | Privileged DaemonSet raises compromise blast radius. |
| Fast cadence (`v1.7.9-rc3`), `SECURITY.md`, and `protobuf/` API. | Kernel LSM compatibility varies across node OS builds. |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for regulated workloads needing inline blocks. | `Tetragon` and `Falco` compete in overlapping eBPF space. |
| Neutral `kubearmor/` org transfer improves trust. | Misconfigured deny rules can trigger workload outages. |

* **Strategic takeaway:** Classify **`Apache-2.0`** `KubeArmor` as an optional remote Kubernetes runtime-enforcement **`Interop`** target beside `Tetragon` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | KubeArmor (`v1.7.8`) | Tetragon (Peer) | kube-bench (`v0.17.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go / eBPF / LSM | Go / eBPF | Go (CLI + Jobs) | Pure Rust (`srx-verify`) |
| Primary focus | Inline LSM enforcement | eBPF observability/sec | CIS benchmark audit | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | N/A (Job/CLI) | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund node CPU/RAM overhead, policy testing, SIEM ingestion, and kernel compatibility verification.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security engineer:** Wants inline LSM-BPF and AppArmor enforcement blocking unauthorized file, process, and network actions inside pods.
* **Platform operator:** Wants active `v1.7.x` patches, `STABLE-RELEASE` markers, and `protobuf/` alert streams.
* **Developer:** Wants clear audit telemetry showing which policy rule blocked a failing container action.
* **Switching costs and lock-in:** Moderate — custom policy CRDs and alert pipelines require translation when switching to `Tetragon` or SELinux tooling.

---

## STRIDE Threat Model

| Category | Risk in KubeArmor (`v1.7.8`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue client injects fake policy CRD | Gate CRD writes behind strict RBAC |
| **Tampering** | Compromised daemon disables LSM rules | Monitor DaemonSet integrity and alert externally |
| **Repudiation** | Policy block lacks workload attribution | Export structured `protobuf/` events to SIEM |
| **Information Disclosure** | Verbose alerts expose secret paths | Redact sensitive arguments before forwarding |
| **Denial of Service** | Strict deny rule kills core pod loop | Roll out rules in audit mode first |
| **Elevation of Privilege** | Privileged `Dockerfile.init` abused | Restrict namespace access and pin image digests |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Over-broad deny policy | High | Medium | Workload crash loop | `protobuf/` deny spike | Switch policy back to audit mode |
| Missing kernel LSM support | Medium | Medium | Enforcement silently off | Init preflight check | Upgrade kernel or fall back cleanly |
| DaemonSet compromise | High | Low | Single cluster node | Runtime integrity alert | Drain, rebuild, and re-verify node |
| RC tag pushed to prod | Low | Medium | Unplanned regressions | `STABLE-RELEASE` gate | Pin `v1.7.8` stable image |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security-focused Kubernetes teams needing inline runtime hardening beyond passive alerting. |
| **Positioning & Messaging** | Markets LSM-BPF/AppArmor runtime enforcement (`kubearmor.io`) as least-privilege hardening. |
| **Distribution & Acquisition Channels** | Distributed via `kubearmor/KubeArmor` (`2,666` stars), Helm/YAML `deployments/`, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); AccuKnox offers commercial management platforms. |
| **Sales Motion & Adoption Loop** | Adopted for compliance hardening requiring active syscall/file prevention inside containers. |
| **Ecosystem, Partnerships & Moats** | Neutral `kubearmor` org, `589` forks, `ADOPTERS.md`, and `protobuf/` telemetry schemas. |
| **Retention, Expansion & Risks** | Competes directly against Cilium `Tetragon` inside eBPF-standardized clusters. |

### Sharbh Counter-GTM Playbook

* **Zero local kernel-daemon bloat:** Keep developer laptops free of privileged LSM DaemonSets.
* **Clean remote `Interop`:** Record pinned `v1.7.8` policies and audit receipts inside `srx-verify` (`ADR-0008`).
* **Audit-first guidance:** Require dry-run validation before enforcing blocking rules.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes KubeArmor Effective Today

* Delivers active **`Apache-2.0`** inline LSM-BPF/AppArmor enforcement (`v1.7.8`, `2,666` stars) with rapid releases, `protobuf/` telemetry, `SECURITY.md`, and `STABLE-RELEASE` clarity.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps privileged node daemons strictly out-of-process (`ADR-0008`).
* **Evidence hygiene:** Tracks pinned `STABLE-RELEASE` tags and policy-rollout audits inside `srx-verify`.
* **Peer alignment:** Complements `Tetragon` and `kube-bench` dossiers inside Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring privileged Linux kernel DaemonSets on cross-platform developer laptops.
* Promoting RC tags (`v1.7.9-rc3`) into production without checking `STABLE-RELEASE`.
* Rolling out blocking policies without an audit-mode verification pass.

---

## Primary Sources

* [kubearmor/KubeArmor Repository (Apache-2.0)](https://github.com/kubearmor/KubeArmor)
* [KubeArmor Official Site](https://kubearmor.io/)
* [KubeArmor `v1.7.8` Release Notes](https://github.com/kubearmor/KubeArmor/releases/tag/v1.7.8)
* [KubeArmor `LICENSE` (Apache-2.0)](https://github.com/kubearmor/KubeArmor/blob/main/LICENSE)
* [KubeArmor `SECURITY.md`](https://github.com/kubearmor/KubeArmor/blob/main/SECURITY.md)

---

## Cross-References

* [K3s / kind / Cilium / Tetragon / Prometheus Dossier](../k3s-kind-cilium-tetragon-prometheus/README.md)
* [kube-bench Dossier](../kube-bench/README.md)
* [Trivy Dossier](../trivy/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
