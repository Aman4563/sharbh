# Kanister

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kanisterio/kanister](https://github.com/kanisterio/kanister) *(`kanister.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** CNCF Sandbox framework for application-level Kubernetes data management (`cmd/`, `pkg/`, `helm/`, `docker/`, `docs/`, `design/`, `build/`, `releasenotes/`, `scripts/`, `go.mod`, `go.sum`, `Makefile`, `Dockerfile.in`, `bundle.yaml.in`, `reno.yaml`, `ADOPTERS.md`, `API.md`, `BUILD.md`, `CHANGELOG.md`, `CHANGELOG_CURRENT.md`, `CODE_OF_CONDUCT.md`, `CODE_REVIEW.md`, `CONTRIBUTING.md`, `DCO`, `GOVERNANCE.md`, `LICENSE`, `MAINTAINERS.md`, `README.md`, `RELEASE.md`, `ROADMAP.md`, `SECURITY.md`, `secure_defaults.md`, `.golangci.yml`, `.goreleaser.yml`, `.mergify.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kanister** (`kanisterio/kanister`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kanisterio/kanister` | SPDX `Apache-2.0` | release `0.121.0` | stars `887` | pushed `2026-12-24` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as Kubernetes controller (`cmd/`, `pkg/`) deployed via `helm/` and `bundle.yaml.in` with Blueprint action runners. |
| **TUI** | None | Headless Kubernetes application data-management framework only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster data-protection framework; no bundled IDE extension. |
| **Web** | None | Docs hosted at `kanister.io` (`docs/`, `API.md`); no web console. |
| **Mobile** | None | Cluster data-management controller only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `887` stars, `192` forks, and `68` open issues on `kanisterio/kanister` (`master` branch).
* **Verified releases:** `0.121.0` (`2026-12-08`), `0.120.0` (`2026-10-23`), `0.119.0` (`2026-05-13`), `0.118.0` (`2026-02-03`), and `0.117.0` (`2025-12-09`), pushed `2026-12-24`.
* **Security & governance posture:** CNCF Sandbox project shipping `SECURITY.md`, `secure_defaults.md`, `DCO`, `ADOPTERS.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, and `ROADMAP.md`.
* **Release tooling:** Uses `reno.yaml`, `releasenotes/`, `.goreleaser.yml`, `.golangci.yml`, and `.mergify.yml`.

---

## Core Concepts and Technical Mechanisms

* **Application-level Blueprints (`cmd/`, `pkg/`, `API.md`, `design/`):** Encodes database-consistent backup, restore, and delete hooks cleanly inside Kubernetes custom resources.
* **Explicit secure defaults doc (`secure_defaults.md`):** Documents security posture choices directly beside `SECURITY.md` and `CODE_REVIEW.md`.
* **CNCF Sandbox governance (`ADOPTERS.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `DCO`, `ROADMAP.md`):** Neutral stewardship originally created by Veeam Kasten.
* **Packaging flexibility (`helm/`, `bundle.yaml.in`, `docker/`, `Dockerfile.in`):** Ships Helm charts, bundle manifests, and container build templates.
* **Structured release notes (`reno.yaml`, `releasenotes/`, `CHANGELOG.md`, `CHANGELOG_CURRENT.md`):** Tracks upgrade notes reliably across rapid `0.x` minors.
* **Steady 2026 cadence (`0.121.0`, `0.120.0`, `0.119.0`, `0.118.0`, `0.117.0`):** Five releases shipped across `2026`, with active pushes on `2026-12-24`.
* **Small backlog (`68` open issues across `887` stars):** Focused controller scope keeps maintenance manageable.
* **Automated Go checks (`.golangci.yml`, `.goreleaser.yml`, `.mergify.yml`):** Guards Go lint, release artifacts, and PR merge hygiene.
* **Complement to volume snapshots:** Pairs application quiescing hooks with `Velero`, `K8up`, and `external-snapshotter`.
* **Credential & pod-exec boundary:** Executes backup/restore commands inside target application pods or ephemeral helper pods.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of Kubernetes backup controllers and classifies **`Apache-2.0`** `Kanister` strictly as a remote data-management **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    BP["Blueprint & ActionSet CRDs (API.md)"] --> Kan["Kanister Controller (0.121.0)"]
    Kan --> App["Target App Hooks / Helper Pods"]
    Snap["external-snapshotter & Storage"] --> Kan
    Sec["secure_defaults.md / SECURITY.md"] --> Kan
    Sharbh["Sharbh / srx-verify (Data Ops Interop)"] --> Kan
```

---

## Release Notes and Feature Evolution

* **`0.121.0` (`2026-12-08`, pushed `2026-12-24`, `887` stars, `Apache-2.0`):** Latest minor after `0.120.0` (`2026-10-23`), `0.119.0` (`2026-05-13`), `0.118.0` (`2026-02-03`), and `0.117.0` (`2025-12-09`).
* **Active pre-1.0 development:** Consistent multi-release annual cadence managed via `reno.yaml`.
* **Low backlog (`68` open issues):** Good issue hygiene across `helm/`, `pkg/`, and `docs/`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `helm/`, `bundle.yaml.in`, `secure_defaults.md`, `API.md`, `reno.yaml`, and `go.mod`.
* **Security scope:** Restrict Blueprint creation RBAC tightly because Blueprints run arbitrary commands inside target namespaces, isolate object-store credentials per application, pin `0.121.0` digests, review `secure_defaults.md`, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless Kubernetes data-management controller.

---

## Developer Workflow Analysis

1. **Install `0.121.0` via `helm/`:** Deploy controller with `secure_defaults.md` settings reviewed.
2. **Restrict Blueprint RBAC:** Treat Blueprint edits like privileged workload execution specs in GitOps.
3. **Run restore drills:** Validate application-level restore hooks in isolated staging namespaces.
4. **Archive receipts:** Store pinned `0.121.0` tags, Blueprint hashes, and restore timestamps in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `887` stars, `192` forks, and `68` open issues on `kanisterio/kanister` (`Apache-2.0`).
* **Backup hook latency & restore speed:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Blueprint exec blast radius:** Poorly scoped Blueprint permissions let attackers run arbitrary shell steps across database pods.
* **Object-store credential leakage:** Backup jobs accessing multiple apps share blast radius unless secrets stay strictly namespaced.
* **Pre-1.0 `0.121.x` churn:** Upgrading Blueprints requires consulting `releasenotes/` and `CHANGELOG.md`.

---

## Architectural Trade-offs and Limitations

* **App-aware Blueprints vs. raw `external-snapshotter`:** Produces consistent database backups beyond crash-consistent volume snaps, requiring per-app hook maintenance.
* **Extensible framework vs. turnkey `K8up`:** Richer custom workflows than Restic-focused `K8up`, steeper authoring burden for small teams.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cluster data-protection frameworks strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF Sandbox **`Apache-2.0`** framework (`887` stars). | Blueprint exec perms widen blast radius. |
| `secure_defaults.md`, `SECURITY.md`, `DCO`, `0.121.0`. | Pre-`1.0` authoring curve per database app. |

| Opportunities | Threats |
| :--- | :--- |
| Complements `Velero`, `K8up`, `external-snapshotter`. | Managed cloud database snapshots remove hooks. |
| Clear `design/` and `API.md` aid extension authors. | Smaller ecosystem than largest DR platforms. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kanister` as a scoped remote app-consistent backup **`Interop`** target beside `Velero`, `K8up`, and `external-snapshotter` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Kanister (`0.121.0`) | K8up (`v2.16.1`) | external-snapshotter (`v8.7.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (controller) | Go (operator) | Go (CSI sidecar) | Pure Rust (`srx-verify`) |
| Primary focus | App-aware backup hooks | Restic PVC backups | CSI volume snapshots | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund object storage, Blueprint testing, and restore drills.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants reusable, application-consistent backup Blueprints across Kubernetes databases (`0.121.0`).
* **SRE / operator:** Wants explicit `secure_defaults.md` docs, `DCO` governance, and verifiable restores.
* **Developer:** Wants database backup hooks versioned beside app charts in Git.
* **Switching costs and lock-in:** Low for archived data (uses standard dumps/snapshots), moderate for custom Blueprint specs.

---

## STRIDE Threat Model

| Category | Risk in Kanister (`0.121.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue ActionSet triggers unauthorized dump | Restrict ActionSet RBAC per namespace |
| **Tampering** | Malicious Blueprint alters backup command | Require GitOps review for all Blueprints |
| **Repudiation** | Missing audit of exec-based backup runs | Export ActionSet events to audit sink |
| **Information Disclosure** | Shared bucket key exposes peer backups | Isolate object-store creds per app |
| **Denial of Service** | Heavy dump saturates production DB I/O | Schedule dumps off-peak with resource caps |
| **Elevation of Privilege** | Broad exec RBAC compromises target pods | Follow `secure_defaults.md` least privilege |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Untested Blueprint restore | High | Medium | Failed disaster recovery | Restore drill alert | Fix Blueprint hook and re-test |
| Malicious Blueprint edit | Critical | Low | Arbitrary pod command exec | GitOps/RBAC audit | Revoke Blueprint access & rotate keys |
| Backup bucket full/denied | High | Low | Missed RPO window | ActionSet failure alert | Fix credentials or retention policy |
| Pre-1.0 schema break | Medium | Low | Failed reconcile | CI schema validation | Align CRDs with pinned `0.121.0` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform and SRE teams protecting stateful Kubernetes databases needing consistent dumps. |
| **Positioning & Messaging** | Markets an extensible framework for app-level data management on Kubernetes (`kanister.io`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`887` stars), `helm/`, and CNCF Sandbox channels. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); originally created by Veeam Kasten team. |
| **Sales Motion & Adoption Loop** | Adopted alongside `Velero` or enterprise K8s backup suites for DB consistency. |
| **Ecosystem, Partnerships & Moats** | CNCF Sandbox status, `secure_defaults.md`, `ADOPTERS.md`, `reno.yaml`. |
| **Retention, Expansion & Risks** | Cloud-native managed backups reduce manual hook maintenance on RDS-style services. |

### Sharbh Counter-GTM Playbook

* **Zero local data-ops bloat:** Keep developer laptops clean of Kubernetes backup frameworks.
* **Clean remote `Interop`:** Record pinned `0.121.0` tags, `secure_defaults.md` reviews, and restore receipts in `srx-verify` (`ADR-0008`).
* **Least-privilege Blueprints:** Gate Blueprint edits strictly like executable production code.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kanister Effective Today

* Delivers a CNCF Sandbox **`Apache-2.0`** app-consistent data-management framework (`0.121.0`, `887` stars, `192` forks, `68` issues) with `secure_defaults.md`, `SECURITY.md`, `DCO`, `ADOPTERS.md`, and `helm/`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves cluster data-management controllers strictly out-of-process (`ADR-0008`).
* **Restore receipts:** Tracks pinned `0.121.0` tags, Blueprint review gates, and restore test dates inside `srx-verify`.
* **Peer alignment:** Sits beside `Velero`, `K8up`, and `external-snapshotter` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Letting unreviewed Blueprints execute arbitrary commands in stateful production namespaces.
* Sharing single broad backup bucket keys across multi-tenant apps.
* Coupling local developer ADE binaries to cluster data-protection frameworks.

---

## Primary Sources

* [kanisterio/kanister Repository (Apache-2.0)](https://github.com/kanisterio/kanister)
* [Kanister Official Site](https://kanister.io)
* [Kanister `0.121.0` Release Notes](https://github.com/kanisterio/kanister/releases/tag/0.121.0)
* [Kanister `LICENSE` (Apache-2.0)](https://github.com/kanisterio/kanister/blob/master/LICENSE)
* [Kanister `SECURITY.md`](https://github.com/kanisterio/kanister/blob/master/SECURITY.md)
* [Kanister `secure_defaults.md`](https://github.com/kanisterio/kanister/blob/master/secure_defaults.md)

---

## Cross-References

* [Velero Dossier](../velero/README.md)
* [K8up Dossier](../k8up/README.md)
* [external-snapshotter Dossier](../external-snapshotter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
