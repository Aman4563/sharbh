# TiDB Operator

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [pingcap/tidb-operator](https://github.com/pingcap/tidb-operator) | [docs.pingcap.com/tidb-in-kubernetes](https://docs.pingcap.com/tidb-in-kubernetes/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.27.0`, toolchain `go1.27.3`, module `github.com/pingcap/tidb-operator/v2`, `cloud.google.com/go/storage v1.56.0`) Kubernetes operator for deploying and operating distributed TiDB clusters (`cmd/`, `api/`, `pkg/`, `charts/`, `manifests/`, `examples/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **TiDB Operator** (`pingcap/tidb-operator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `pingcap/tidb-operator` | SPDX `Apache-2.0` | release `v2.2.0-alpha.14` | stars `1340` | pushed `2026-12-29` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Operator binaries and Helm chart deployment workflows (`cmd/`, `charts/`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Documentation hosted at `docs.pingcap.com/tidb-in-kubernetes/`; no operator-native console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,340` stars, `549` forks, `374` open issues, and `74` open PRs on `pingcap/tidb-operator` (`main` branch, HEAD `4a4d64818d` committed `2026-12-23`, pushed `2026-12-29`).
* **Branch split note:** Default `main` hosts **v2** (`github.com/pingcap/tidb-operator/v2`), while `release-1.x` maintains legacy v1 clusters.
* **Verified releases:** Latest **`v2.2.0-alpha.14`** (`2026-12-08`), preceded by `v2.2.0-alpha.13` (`2026-10-29`), `v2.2.0-alpha.12` (`2026-10-25`), and `v2.2.0-alpha.11` (`2026-09-16`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; note **no root `SECURITY.md`** is present.

---

## Core Concepts and Technical Mechanisms

* **Dual-generation branch layout (`main` v2 vs. `release-1.x`):** Default `main` develops `github.com/pingcap/tidb-operator/v2`, separating the redesigned operator architecture from legacy v1 maintenance on `release-1.x`.
* **Declarative Kubernetes APIs (`api/`):** Defines component-group and cluster custom resource schemas for managing distributed TiDB, TiKV, and TiProxy topologies.
* **Reconciliation controllers (`cmd/`, `pkg/`):** Runs Go controller loops (`go 1.27.0`, toolchain `go1.27.3`) to align StatefulSets, volumes, upgrades, and scaling operations with declared specs.
* **No-timeout TiProxy auto-scale-in:** Allows TiProxy instances to drain active client connections cleanly during scale-in without premature timeout interruption.
* **Sequential TiKV scale-in:** Removes TiKV storage nodes sequentially to protect Raft replication stability and prevent quorum loss during downsizing.
* **Pod deletion cost control (`#7096`):** Applies Kubernetes pod deletion cost annotations to steer scale-in ordering toward preferred candidate pods.
* **Feature-gate replay logs (`#7082`):** Emits replay logs documenting active feature-gate evaluations to aid troubleshooting and upgrade audits.
* **Component-group reconciliation pause (`#7062`):** Supports pausing reconciliation at the component-group boundary during delicate maintenance windows or manual recovery.
* **Volume request reduction:** Supports shrinking requested persistent volume sizes where underlying storage providers permit safe capacity adjustments.
* **Cloud backup integration (`cloud.google.com/go/storage v1.56.0`, `charts/`, `manifests/`, `examples/`):** Bundles Helm charts, manifests, example configs, and GCS storage client support for operational workflows.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `TiDB Operator` strictly as an external stateful database operator **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CR["TiDB v2 CRs (api/)"] --> Ctrl["Operator Controller (cmd/, pkg/)"]
    Ctrl --> TiProxy["TiProxy (No-Timeout Drain)"]
    Ctrl --> TiKV["TiKV (Sequential Scale-In)"]
    Ctrl --> Pause["Reconcile Pause (#7062)"]
    Sharbh["Sharbh / srx-verify (DB Interop)"] --> CR
```

---

## Release Notes and Feature Evolution

* **`v2.2.0-alpha.14` (`2026-12-08`, `main` `4a4d64818d`, pushed `2026-12-29`, `1,340` stars, `Apache-2.0`):** Latest v2 alpha incorporating ongoing lifecycle and scaling controls.
* **`v2.2.0-alpha.13` (`2026-10-29`) & `v2.2.0-alpha.12` (`2026-10-25`):** Active alpha stabilization sequence covering scaling, pod deletion cost (`#7096`), feature-gate replay logs (`#7082`), and component-group pause (`#7062`).
* **`v2.2.0-alpha.11` (`2026-09-16`):** Earlier v2.2 alpha milestone along the `go 1.27.0` / `go1.27.3` development track.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Kubernetes CRD YAML specs (`api/`), Helm chart values (`charts/`), base `manifests/`, and reference `examples/`.
* **Operational controls:** Feature-gate flags logged via `#7082`, component-group pause annotations (`#7062`), and pod deletion cost hints (`#7096`).
* **Trust scope:** Manages stateful production databases with persistent storage and cloud storage credentials (`cloud.google.com/go/storage`); verify `v2.2.0-alpha.*` stability before production adoption and track `release-1.x` separately for v1 clusters.
* **Keybindings:** None; Kubernetes API / Helm operator.

---

## Developer Workflow Analysis

1. **Install operator:** Deploy `tidb-operator` CRDs and controller via `charts/` or `manifests/`, confirming v1 (`release-1.x`) vs. v2 (`main`) target.
2. **Declare cluster topology:** Apply TiDB, TiKV, and TiProxy resource specs adapted from `examples/`.
3. **Operate scaling & maintenance:** Use sequential TiKV scale-in, pod deletion cost (`#7096`), or reconciliation pause (`#7062`) during upgrades.
4. **Audit feature gates:** Review replay logs (`#7082`) and backup storage receipts inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,340` stars, `549` forks, `374` open issues, and `74` open PRs on `pingcap/tidb-operator` (`Apache-2.0`).
* **Failover / scale-in time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go controller Deployment).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `pingcap/tidb-operator`.
* **Missing `SECURITY.md`:** No root `SECURITY.md` file is present in the repository, increasing friction for coordinated vulnerability reporting.
* **Alpha release train:** `main` currently publishes `v2.2.0-alpha.*` prereleases (`v2.2.0-alpha.14`); operators must distinguish alpha v2 features from `release-1.x` production branches.
* **Issue backlog scale:** `374` open issues and `74` open PRs reflect substantial operational complexity across distributed storage clusters.

---

## Architectural Trade-offs and Limitations

* **Stateful complexity:** Coordinating distributed TiDB/TiKV/TiProxy topologies via Kubernetes operators simplifies repeatable deployments but adds CRD lifecycle and upgrade-skew risks.
* **No-timeout draining trade-off:** No-timeout TiProxy auto-scale-in protects active client sessions, yet long-lived idle connections can stall scale-in indefinitely without client-side hygiene.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `1,340` stars, `go 1.27.3`. | No root `SECURITY.md` in repository. |
| Safe sequential TiKV + pause (`#7062`). | `374` open issues; `v2.2.0-alpha.*` churn. |

| Opportunities | Threats |
| :--- | :--- |
| Cleaner v2 architecture on `main`. | Alpha API changes breaking manifests. |
| Replay logs (`#7082`) simplify audits. | Indefinite drains on idle TiProxy sessions. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `TiDB Operator` strictly as an optional external Kubernetes database operator **`Interop`** target (`ADR-0008`), validating v2 alpha APIs carefully before production use.

---

## Competitive Positioning and TCO

| Dimension | TiDB Operator (`v2.2.0-alpha.14`) | External Snapshot Metadata (`v1.2.0`) | FRR-K8s (`v0.0.27`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** (FRR `GPL-2.0+`) | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.0`) | Go (`go 1.26.0`) | Go (`go 1.26.0`) | Pure Rust |
| Primary role | Distributed TiDB K8s operator | CSI delta snapshot metadata | Shared FRR BGP DaemonSet | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** operator license; real cost lies in TiKV persistent storage, operator SRE expertise, and validating v1-to-v2 migration paths.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes multi-zone distributed SQL clusters inside Kubernetes using declarative `api/` CRDs and Helm `charts/`.
* **SRE / operator:** Executes safer downsizing with sequential TiKV scale-in, no-timeout TiProxy drains, pod deletion cost (`#7096`), and component-group pause (`#7062`).
* **Developer:** Spins up reproducible TiDB environments from `examples/` and inspects feature-gate replay logs (`#7082`).
* **Switching costs and lock-in:** High — stateful TiKV data migration and v1-to-v2 CRD transitions create significant migration friction; churn triggers include missing `SECURITY.md`, alpha API breaks, or shifting to managed DBaaS.

---

## STRIDE Threat Model

| Category | Risk in TiDB Operator (`v2.2.0-alpha.14`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthorized CR edits alter topology | Restrict CRD write RBAC to platform admins |
| **Tampering** | Unsafe volume shrink or scale-in | Gate destructive changes via pause (`#7062`) & backups |
| **Repudiation** | Unrecorded feature-gate changes | Archive replay logs (`#7082`) in `srx-verify` |
| **Information Disclosure** | Over-broad GCS backup credentials | Scope `cloud.google.com/go/storage` IAM per bucket |
| **Denial of Service** | Stalled TiProxy drain or rapid TiKV loss | Monitor drain duration & keep sequential TiKV scale-in |
| **Elevation of Privilege** | Controller SA over-privileged cluster-wide | Apply namespace scoping where supported |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stalled TiProxy auto-scale-in | Medium | Medium | Delayed cluster downsizing | Pod terminating alert | Inspect long-lived client connections |
| Volume shrink rejection by CSI | Medium | Medium | Blocked storage reconciliation | Controller event error | Pause group (`#7062`) and verify CSI driver |
| v1 vs. v2 manifest mismatch | High | Medium | Failed apply or drift | CRD schema validation | Pin `release-1.x` or `v2` explicitly |
| Missing vuln disclosure channel | Low | Low | Slow embargo coordination | Repo hygiene check | Monitor commits/tags & GitHub advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprises running self-managed distributed TiDB SQL databases on Kubernetes. |
| **Positioning & Messaging** | Automated lifecycle, scaling, and recovery for TiDB clusters on Kubernetes. |
| **Distribution & Acquisition Channels** | Distributed via `pingcap/tidb-operator` (`1,340` stars), Helm charts, and PingCAP docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); funnels toward commercial PingCAP TiDB Cloud and support. |
| **Sales Motion & Adoption Loop** | Self-managed OSS teams adopt the operator before evaluating managed cloud tiers. |
| **Ecosystem, Partnerships & Moats** | Tight coupling with TiDB/TiKV internals and active `v2` engineering investment. |
| **Retention, Expansion & Risks** | Heavy issue backlog (`374`) and alpha v2 stabilization require careful rollout planning. |

### Sharbh Counter-GTM Playbook

* **Zero database-operator bloat:** Keep stateful database controllers completely outside Sharbh's pure-Rust workspace.
* **Verified manifest checks:** Separate `release-1.x` and `v2.2.0-alpha.*` schemas and track replay logs (`#7082`) in `srx-verify` (`ADR-0008`).
* **Explicit security posture:** Flag missing root `SECURITY.md` in vendor risk reviews.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes TiDB Operator Effective Today

* Active **`Apache-2.0`** distributed-database operator (`1,340` stars, `549` forks, pushed `2026-12-29`) shipping redesigned `v2` (`go 1.27.0` / `go1.27.3`), sequential TiKV scale-in, no-timeout TiProxy drains, pod deletion cost (`#7096`), feature-gate replay logs (`#7082`), and component-group pause (`#7062`).

### 2. How Sharbh Outperforms or Uses It

* **External stateful `Interop`:** Keeps Kubernetes database operators out-of-process (`ADR-0008`).
* **Alpha/branch hygiene:** Distinguishes `main` (`v2`) from `release-1.x` and tracks replay logs (`#7082`) in `srx-verify`.
* **Peer alignment:** Sits alongside `cloudnative-pg` and `strimzi` in stateful operator coverage.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Publishing active operator repositories without a root `SECURITY.md` disclosure policy.
* Mixing alpha v2 manifests with legacy v1 clusters without explicit schema gates.
* Embedding distributed database control loops inside a lightweight local-first ADE.

---

## Primary Sources

* [pingcap/tidb-operator Repository (Apache-2.0)](https://github.com/pingcap/tidb-operator)
* [TiDB in Kubernetes Documentation](https://docs.pingcap.com/tidb-in-kubernetes/)
* [TiDB Operator `v2.2.0-alpha.14` Release Notes](https://github.com/pingcap/tidb-operator/releases/tag/v2.2.0-alpha.14)

---

## Cross-References

* [External Snapshot Metadata Dossier](../external-snapshot-metadata/README.md)
* [FRR-K8s Dossier](../frr-k8s/README.md)
* [Kube-VIP Cloud Provider Dossier](../kube-vip-cloud-provider/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
