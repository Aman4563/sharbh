# Kured

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubereboot/kured](https://github.com/kubereboot/kured) *(`kured.dev`, alias `weaveworks/kured`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes reboot daemon coordinating safe node drains and reboots (`cmd/`, `internal/`, `pkg/`, `tests/`, `img/`, `go.mod`, `go.sum`, `Makefile`, `Dockerfile`, `kured-ds.yaml`, `kured-ds-signal.yaml`, `kured-rbac.yaml`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `DCO`, `DEVELOPMENT.md`, `GOVERNANCE.md`, `LICENSE`, `MAINTAINERS`, `README.md`, `.clomonitor.yaml`, `.lycheeignore`, `.trivyignore`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kured** (`kubereboot/kured`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubereboot/kured` | SPDX `Apache-2.0` | release `1.23.0` | stars `2,601` | pushed `2026-12-25` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes DaemonSet binary (`cmd/`) configured via `kured-ds.yaml`, `kured-ds-signal.yaml`, and `kured-rbac.yaml`. |
| **TUI** | None | Headless Kubernetes node-reboot DaemonSet only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster maintenance daemon; no bundled IDE extension. |
| **Web** | None | Docs hosted at `kured.dev`; no web console. |
| **Mobile** | None | Cluster maintenance DaemonSet only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,601` stars, `236` forks, and `41` open issues on `kubereboot/kured` (`main` branch).
* **Verified releases:** `1.23.0` (`2026-06-30`), `1.22.1` (`2026-06-08`), `1.22.0` (`2026-05-26`), `1.21.0` (`2026-01-22`), and `1.20.0` (`2025-08-30`), pushed `2026-12-25` (~6-month release gap since `1.23.0`).
* **Verified org transfer:** Former `weaveworks/kured` redirects cleanly to `kubereboot/kured`.
* **Security file observation:** No root `SECURITY.md` observed on `HEAD` (`main`); root includes `.trivyignore`, `.clomonitor.yaml`, `DCO`, `GOVERNANCE.md`, and `MAINTAINERS` (while GitHub GraphQL reports an org/inherited `securityPolicyUrl`).

---

## Core Concepts and Technical Mechanisms

* **Node reboot DaemonSet (`cmd/`, `internal/`, `pkg/`, `kured-ds.yaml`):** Watches nodes for reboot-required signals and performs safe cordon, drain, reboot, and uncordon steps.
* **Signal-based manifest (`kured-ds-signal.yaml`):** Provides an alternate DaemonSet deployment variant alongside `kured-ds.yaml`.
* **Dedicated RBAC manifest (`kured-rbac.yaml`):** Separates cluster permissions for node draining and reboot locking from the DaemonSet spec.
* **Single-purpose minimal codebase (`41` open issues, `2,601` stars):** Narrow scope keeps operational surface small and readable.
* **Container hygiene config (`.trivyignore`, `Dockerfile`):** Tracks image vulnerability scanning suppressions explicitly in Git.
* **OpenSSF/CNCF posture (`.clomonitor.yaml`, `DCO`, `GOVERNANCE.md`, `MAINTAINERS`, `CODE_OF_CONDUCT.md`):** Documents neutral governance after the transfer from Weaveworks.
* **Link verification (`.lycheeignore`):** Automates documentation link checks across markdown sources.
* **Test suite (`tests/`, `DEVELOPMENT.md`, `Makefile`):** Covers daemon logic and local developer build steps.
* **Release cadence note (`1.23.0` on `2026-06-30`):** Active commits continued through `2026-12-25`, leaving an observed ~6-month gap since the latest tagged release.
* **No root `SECURITY.md` observed:** Root directory omits `SECURITY.md`, although GitHub exposes a policy URL at repository level.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer machines free of node-reboot DaemonSets and classifies **`Apache-2.0`** `Kured` strictly as a remote cluster-maintenance **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Flag["Host Reboot-Required Signal"] --> Kured["Kured DaemonSet (1.23.0)"]
    Kured --> RBAC["Cluster Drain RBAC (kured-rbac.yaml)"]
    RBAC --> Drain["Cordon, Drain & Reboot Node"]
    Alt["Signal Variant (kured-ds-signal.yaml)"] --> Kured
    Sharbh["Sharbh / srx-verify (Maintenance Interop)"] --> Kured
```

---

## Release Notes and Feature Evolution

* **`1.23.0` (`2026-06-30`, pushed `2026-12-25`, `2,601` stars, `Apache-2.0`):** Latest tagged release after `1.22.1` (`2026-06-08`), `1.22.0` (`2026-05-26`), `1.21.0` (`2026-01-22`), and `1.20.0` (`2025-08-30`).
* **Six-month release gap:** Active repository pushes reached `2026-12-25` without a newer tagged release after `1.23.0` (`2026-06-30`).
* **Small backlog (`41` open issues):** Focused maintenance daemon avoids feature sprawl.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `kured-ds.yaml`, `kured-ds-signal.yaml`, `kured-rbac.yaml`, `Dockerfile`, `.trivyignore`, and `go.mod`.
* **Security scope:** Restrict node-drain permissions in `kured-rbac.yaml` to minimum required verbs, review `.trivyignore` entries before production rollout, pin `1.23.0` image digests, and check the linked GitHub security policy because no root `SECURITY.md` is present.
* **Keybindings:** None; headless Kubernetes DaemonSet.

---

## Developer Workflow Analysis

1. **Choose DaemonSet variant:** Select `kured-ds.yaml` or `kured-ds-signal.yaml` to match host OS reboot signaling.
2. **Audit `kured-rbac.yaml`:** Verify cluster-level drain and lock permissions follow least-privilege policy.
3. **Define maintenance windows:** Prevent simultaneous reboots across stateful database or GPU nodes.
4. **Record receipts:** Store pinned `1.23.0` tags, maintenance windows, and PDB checks in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,601` stars, `236` forks, and `41` open issues on `kubereboot/kured` (`Apache-2.0`).
* **Node drain duration & lock contention:** `Unmeasured` inside the Sharbh benchmark harness.
* **DaemonSet idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check the repository security policy, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **No root `SECURITY.md` observed:** Operators must verify disclosure contacts via GitHub's repository security tab.
* **~6-month release gap (`1.23.0` on `2026-06-30`):** Commits landed through `2026-12-25` without a newer tagged release, so operators must track security patch freshness.
* **Elevated drain RBAC blast radius:** Compromising the `kured-rbac.yaml` service account permits draining cluster workloads and rebooting nodes.

---

## Architectural Trade-offs and Limitations

* **Simple DaemonSet vs. immutable OS lifecycle:** Lightweight for traditional Linux node pools, unnecessary on cloud-managed node pools that replace VMs declaratively.
* **Neutral community stewardship vs. fast release velocity:** Clean transfer from `weaveworks/kured`, though tagged release cadence slowed in late `2026`.
* **External `Interop` vs. embedded runtime:** Sharbh keeps node-maintenance daemons strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** reboot daemon (`2,601` stars). | No root `SECURITY.md` observed on `HEAD`. |
| Tiny `41`-issue backlog, `DCO`, `.clomonitor.yaml`. | ~6-month release gap since `1.23.0` (`2026-06-30`). |

| Opportunities | Threats |
| :--- | :--- |
| Fits bare-metal and self-managed Linux K8s clusters. | Cloud auto-repair and immutable OS tools replace reboots. |
| Active pushes through `2026-12-25` hint at next tag. | High-privilege `kured-rbac.yaml` expands attack radius. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kured` as an optional remote cluster-maintenance **`Interop`** target for self-managed Linux nodes (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Kured (`1.23.0`) | K8up (`v2.16.1`) | k8s-device-plugin (`v0.20.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (DaemonSet) | Go (operator) | Go (DaemonSet) | Pure Rust (`srx-verify`) |
| Primary focus | Safe node reboots | Cluster backups | GPU resource plugin | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage PodDisruptionBudgets, maintenance windows, and image patch tracking.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants automated kernel-patch reboots without dropping stateful pods on bare-metal clusters (`1.23.0`).
* **SRE / operator:** Wants clear lock semantics, small RBAC manifests (`kured-rbac.yaml`), and low bug volume (`41` issues).
* **Developer:** Wants zero surprise pod evictions during business hours via enforced reboot windows.
* **Switching costs and lock-in:** Very low — standard Kubernetes DaemonSet with zero proprietary CRDs or stored application data.

---

## STRIDE Threat Model

| Category | Risk in Kured (`1.23.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Fake reboot signal triggers node drain | Protect host signal paths with node-level perms |
| **Tampering** | Broad RBAC modifies `kured-ds.yaml` windows | Gate manifests behind GitOps approvals |
| **Repudiation** | Missing audit trail of forced node reboots | Export drain/reboot events to cluster audit log |
| **Information Disclosure** | Host filesystem mounts expose node metadata | Keep host mounts minimal in DaemonSet spec |
| **Denial of Service** | Unbounded parallel reboots take apps offline | Enforce cluster lock and PodDisruptionBudgets |
| **Elevation of Privilege** | Compromised DaemonSet drains arbitrary nodes | Restrict `kured-rbac.yaml` and pin `1.23.0` digest |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Missing PDB blocks or breaks drain | High | Medium | App downtime during reboot | Drain timeout alert | Define PDBs and pause reboot lock |
| Unpatched base image during 6mo gap | Medium | Medium | Node vulnerability exposure | Trivy / CVE scan | Rebuild or pin patched image digest |
| Stale lock halts cluster patching | Medium | Low | Unpatched kernel backlog | Lock-age metric alert | Inspect and clear lock safely |
| Overbroad `kured-rbac.yaml` | High | Low | Cluster disruption risk | RBAC policy scan | Trim verbs to least privilege |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SRE and platform teams operating self-managed or bare-metal Linux Kubernetes clusters. |
| **Positioning & Messaging** | Markets safe automated Kubernetes node reboots (`kured.dev`). |
| **Distribution & Acquisition Channels** | Distributed via `kubereboot/kured` (`2,601` stars) and raw YAML DaemonSet manifests. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-maintained after `weaveworks/kured` transfer. |
| **Sales Motion & Adoption Loop** | Adopted as a small zero-CRD utility for OS security-patch automation. |
| **Ecosystem, Partnerships & Moats** | `2,601` stars, `.clomonitor.yaml`, clean neutral `kubereboot` governance. |
| **Retention, Expansion & Risks** | Cloud-managed node replacements and slower tag cadence reduce need on managed K8s. |

### Sharbh Counter-GTM Playbook

* **Zero local maintenance bloat:** Keep developer laptops clean of node-reboot daemons.
* **Clean remote `Interop`:** Record pinned `1.23.0` tags, PDB coverage, and release-gap notes in `srx-verify` (`ADR-0008`).
* **Freshness transparency:** Flag the ~6-month release gap and absent root `SECURITY.md` explicitly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kured Effective Today

* Offers a minimal **`Apache-2.0`** Kubernetes reboot DaemonSet (`1.23.0`, `2,601` stars, `236` forks, `41` issues) with `kured-ds.yaml`, `kured-ds-signal.yaml`, `kured-rbac.yaml`, `DCO`, and `.clomonitor.yaml`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves node-reboot DaemonSets strictly out-of-process (`ADR-0008`).
* **Freshness receipts:** Flags the ~6-month tag gap (`1.23.0`, `2026-06-30`) and missing root `SECURITY.md` inside `srx-verify`.
* **Zero lock-in:** Tracks replacement paths on immutable OS clusters cleanly.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Deploying privileged node-drain RBAC without PodDisruptionBudgets and digest pins.
* Relying on stale tagged releases without verifying security-patch freshness.
* Coupling local developer ADE binaries to cluster host-maintenance daemons.

---

## Primary Sources

* [kubereboot/kured Repository (Apache-2.0)](https://github.com/kubereboot/kured)
* [Kured Official Site](https://kured.dev)
* [Kured `1.23.0` Release Notes](https://github.com/kubereboot/kured/releases/tag/1.23.0)
* [Kured `LICENSE` (Apache-2.0)](https://github.com/kubereboot/kured/blob/main/LICENSE)
* [Kured Security Policy Tab](https://github.com/kubereboot/kured/security/policy)

---

## Cross-References

* [K8up Dossier](../k8up/README.md)
* [NVIDIA k8s-device-plugin Dossier](../k8s-device-plugin/README.md)
* [Prometheus Operator Dossier](../prometheus-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
