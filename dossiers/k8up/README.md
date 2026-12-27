# K8up

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [k8up-io/k8up](https://github.com/k8up-io/k8up) *(`k8up.io`, alias `vshn/k8up`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes and OpenShift backup operator built around Restic (`api/`, `cli/`, `cmd/`, `common/`, `config/`, `operator/`, `restic/`, `charts/`, `docs/`, `e2e/`, `envtest/`, `go.mod`, `go.sum`, `tools.go`, `Makefile`, `Makefile.restic-integration.mk`, `Makefile.restic-integration.vars.mk`, `Makefile.vars.mk`, `Dockerfile`, `deployment.yaml`, `clean.sh`, `exec.sh`, `fetch_restic.sh`, `kill.sh`, `ADOPTERS.md`, `CODEOWNERS`, `CODE_OF_CONDUCT.md`, `GOVERNANCE.md`, `LICENSE`, `OWNERS.md`, `README.md`, `SECURITY.md`, `.dockerignore`, `.editorconfig`, `.golangci.yml`, `.goreleaser.yml`, `renovate.json`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **K8up** (`k8up-io/k8up`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `k8up-io/k8up` | SPDX `Apache-2.0` | release `v2.16.1` | stars `1,049` | pushed `2026-12-27` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships operator binary (`cmd/`), CLI helper package (`cli/`), and Helm/deployment manifests (`charts/`, `deployment.yaml`). |
| **TUI** | None | Headless Kubernetes and OpenShift backup operator only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster backup operator; no bundled IDE extension. |
| **Web** | None | Docs hosted at `k8up.io`; no bundled web console. |
| **Mobile** | None | Cluster backup operator only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,049` stars, `128` forks, and `76` open issues on `k8up-io/k8up` (`master` branch).
* **Verified releases:** `k8up-4.10.1` (`2026-10-22`), `v2.16.1` (`2026-10-22`), `k8up-4.10.0` (`2026-07-17`), `v2.16.0` (`2026-07-17`), and `k8up-4.9.0` (`2026-03-25`), pushed `2026-12-27`.
* **Verified org transfer:** Former `vshn/k8up` redirects cleanly to `k8up-io/k8up`.
* **Governance & security hygiene:** Root tracks `ADOPTERS.md`, `CODEOWNERS`, `CODE_OF_CONDUCT.md`, `GOVERNANCE.md`, `LICENSE`, `OWNERS.md`, `SECURITY.md`, `.goreleaser.yml`, and `renovate.json`.

---

## Core Concepts and Technical Mechanisms

* **Operator and API split (`api/`, `operator/`, `cmd/`, `common/`):** Reconciles Kubernetes and OpenShift backup schedules and restore resources cleanly.
* **Restic backup integration (`restic/`, `fetch_restic.sh`, `Makefile.restic-integration.mk`):** Wraps Restic backup execution with dedicated integration test targets.
* **Dual release tags (`v2.16.1`, `k8up-4.10.1`):** Publishes operator binary tags and Helm chart tags together on the same release date (`2026-10-22`).
* **CLI package (`cli/`):** Includes helper CLI logic inside the same Go module alongside operator controllers.
* **Deployment options (`charts/`, `config/`, `deployment.yaml`):** Supports Helm installation, Kustomize-style `config/`, and raw deployment YAML.
* **Broad test layers (`e2e/`, `envtest/`, `Makefile.restic-integration.mk`):** Tests operator controllers with `envtest`, end-to-end specs, and Restic integration runs.
* **Release automation (`.goreleaser.yml`, `renovate.json`, `.golangci.yml`):** Keeps binary releases, dependency updates, and Go linting automated.
* **Community governance (`ADOPTERS.md`, `GOVERNANCE.md`, `OWNERS.md`, `CODEOWNERS`, `SECURITY.md`):** Demonstrates mature open-source stewardship post-transfer from `vshn/k8up`.
* **Recent push cadence (pushed `2026-12-27`):** Active day-to-day maintenance with a modest backlog of `76` open issues.
* **Local dev helper scripts (`clean.sh`, `exec.sh`, `kill.sh`):** Convenience scripts kept in the root for test cluster cleanup and debugging.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer machines free of cluster backup operators and classifies **`Apache-2.0`** `K8up` strictly as a remote Kubernetes/OpenShift backup **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CR["Backup & Schedule CRDs (api/)"] --> Op["K8up Operator (v2.16.1)"]
    Chart["Helm Chart (k8up-4.10.1)"] --> Op
    Op --> Restic["Restic Job Pods (restic/)"]
    Restic --> Store["Object Storage Target"]
    Sharbh["Sharbh / srx-verify (Backup Interop)"] --> Op
```

---

## Release Notes and Feature Evolution

* **`v2.16.1` & `k8up-4.10.1` (`2026-10-22`, pushed `2026-12-27`, `1,049` stars, `Apache-2.0`):** Paired operator and Helm chart patch release following `v2.16.0` / `k8up-4.10.0` (`2026-07-17`) and `k8up-4.9.0` (`2026-03-25`).
* **Synchronized dual tagging:** Operator and chart versions ship on matching release days, simplifying GitOps version pinning.
* **Low backlog (`76` open issues):** Manageable maintenance queue backed by `renovate.json` and `envtest/`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `config/`, `deployment.yaml`, `renovate.json`, `.goreleaser.yml`, and `go.mod`.
* **Security scope:** Store Restic repository encryption passwords and object-store keys in scoped secrets, verify restore jobs in isolated namespaces, pin paired `v2.16.1` / `k8up-4.10.1` tags, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless Kubernetes/OpenShift operator and CLI helper.

---

## Developer Workflow Analysis

1. **Install paired versions:** Pin operator `v2.16.1` alongside Helm chart `k8up-4.10.1`.
2. **Configure backup credentials:** Inject scoped object-store keys and encryption passwords per namespace.
3. **Schedule and verify restores:** Run automated restore drills rather than trusting backup job exit codes alone.
4. **Archive receipts:** Record pinned tags, retention policies, and last verified restore timestamp in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,049` stars, `128` forks, and `76` open issues on `k8up-io/k8up` (`Apache-2.0`).
* **Backup throughput & deduplication ratio:** `Unmeasured` inside the Sharbh benchmark harness.
* **Operator idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Backup credential blast radius:** Broad object-store write/delete credentials let a compromised backup pod wipe historical snapshots.
* **Unverified restore illusion:** Teams often assume green backup jobs guarantee recoverable workloads without running restore checks.
* **Restic lock & retention tuning:** Concurrent schedules or aborted pods can leave repository locks that block later backups.

---

## Architectural Trade-offs and Limitations

* **Restic-backed operator vs. raw volume snapshots:** Portable encrypted file-level backups across clouds and OpenShift, slower than native block-storage CSI snapshots on huge datasets.
* **Focused `Apache-2.0` backup tool vs. broad DR suite:** Simpler operational surface than full cluster migration suites while relying on Restic lock/repo discipline.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cluster backup operators strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`Apache-2.0`** backup operator (`1,049` stars). | Restic repo locks can stall subsequent schedules. |
| Paired `v2.16.1` / `k8up-4.10.1` tags, `SECURITY.md`. | Smaller ecosystem than largest K8s backup suites. |

| Opportunities | Threats |
| :--- | :--- |
| Strong OpenShift + Kubernetes fit with Restic tests. | Cloud-native CSI snapshot tools overlap basic use cases. |
| Active pushes (`2026-12-27`) and `ADOPTERS.md`. | Unchecked backup creds risk destructive bucket wipes. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `K8up` as a focused remote Kubernetes/OpenShift backup **`Interop`** target beside `Zalando Postgres Operator` and `Kured` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | K8up (`v2.16.1`) | Zalando Postgres Op (`v2.0.3`) | Kured (`1.23.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`MIT`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (operator + `cli/`) | Go (operator + `ui/`) | Go (DaemonSet) | Pure Rust (`srx-verify`) |
| Primary focus | K8s/OpenShift backups | PostgreSQL OLTP | Safe node reboots | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund object storage, egress bandwidth, restore testing, and retention tuning.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants declarative Kubernetes and OpenShift backups pinned cleanly via `charts/` (`k8up-4.10.1`).
* **SRE / operator:** Wants encrypted Restic repositories, `ADOPTERS.md` confidence, and repeatable restore jobs.
* **Developer:** Wants namespaced persistent-volume backup rules without custom cron scripts.
* **Switching costs and lock-in:** Low for archived data (standard Restic repository format), moderate for CRD schedule definitions.

---

## STRIDE Threat Model

| Category | Risk in K8up (`v2.16.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue job writes fake backup snapshot | Authenticate pods with scoped object-store keys |
| **Tampering** | Compromised pod deletes backup history | Enable bucket object-lock / append-only policies |
| **Repudiation** | Missing record of restore or prune runs | Export backup job audit logs externally |
| **Information Disclosure** | Unencrypted volume dump leaks secrets | Mandate Restic encryption keys in scoped secrets |
| **Denial of Service** | Stale Restic lock halts scheduled backups | Alert on missed backup age and lock failures |
| **Elevation of Privilege** | Broad backup RBAC reads foreign PVCs | Restrict operator permissions per namespace |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Untested backup fails on restore | High | Medium | Unrecoverable outage | Periodic restore drill alert | Fix spec and verify restore in staging |
| Stale Restic repository lock | Medium | Medium | Missed RPO window | Backup age alert | Inspect pod status and safely unlock repo |
| Delete-enabled backup credential leak | High | Low | Total snapshot loss | Bucket audit alert | Enable immutable object lock & rotate keys |
| Operator/chart version skew | Medium | Low | Reconcile errors | Helm drift check | Pin `v2.16.1` with `k8up-4.10.1` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes and OpenShift platform teams needing lightweight Restic-based PVC backups. |
| **Positioning & Messaging** | Markets a Kubernetes and OpenShift backup operator (`k8up.io`). |
| **Distribution & Acquisition Channels** | Distributed via `k8up-io/k8up` (`1,049` stars), Helm (`k8up-4.10.1`), and `config/`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community stewardship after `vshn/k8up` transfer. |
| **Sales Motion & Adoption Loop** | Adopted directly by platform teams wanting Restic portability across clouds and OpenShift. |
| **Ecosystem, Partnerships & Moats** | `1,049` stars, `ADOPTERS.md`, `GOVERNANCE.md`, and Restic integration test harness. |
| **Retention, Expansion & Risks** | Competes with larger DR suites and managed cloud snapshot services. |

### Sharbh Counter-GTM Playbook

* **Zero local backup bloat:** Keep developer laptops clean of cluster backup operators.
* **Clean remote `Interop`:** Record paired `v2.16.1` / `k8up-4.10.1` tags, object-lock policies, and restore receipts in `srx-verify` (`ADR-0008`).
* **Restore-first discipline:** Treat unverified backup jobs as unproven until a restore drill succeeds.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes K8up Effective Today

* Ships an active **`Apache-2.0`** Kubernetes and OpenShift backup operator (`v2.16.1` / `k8up-4.10.1`, `1,049` stars, `128` forks, `76` issues) with `restic/`, `cli/`, `envtest/`, `e2e/`, `ADOPTERS.md`, and `SECURITY.md`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves cluster backup operators strictly out-of-process (`ADR-0008`).
* **Restore receipts:** Tracks paired tags, object-lock settings, and restore test timestamps inside `srx-verify`.
* **Peer alignment:** Sits beside `Zalando Postgres Operator` and `Kured` for cluster reliability hygiene.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Granting delete-capable object-store keys to every backup pod without immutable retention.
* Marking backups healthy without automated restore verification.
* Running cluster backup operators inside local developer ADE binaries.

---

## Primary Sources

* [k8up-io/k8up Repository (Apache-2.0)](https://github.com/k8up-io/k8up)
* [K8up Official Site](https://k8up.io)
* [K8up `v2.16.1` Release Notes](https://github.com/k8up-io/k8up/releases/tag/v2.16.1)
* [K8up `k8up-4.10.1` Chart Release](https://github.com/k8up-io/k8up/releases/tag/k8up-4.10.1)
* [K8up `LICENSE` (Apache-2.0)](https://github.com/k8up-io/k8up/blob/master/LICENSE)
* [K8up `SECURITY.md`](https://github.com/k8up-io/k8up/blob/master/SECURITY.md)

---

## Cross-References

* [Zalando Postgres Operator Dossier](../zalando-postgres-operator/README.md)
* [Kured Dossier](../kured/README.md)
* [MariaDB Operator Dossier](../mariadb-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
