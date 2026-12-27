# Project Nessie

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [projectnessie/nessie](https://github.com/projectnessie/nessie) *(`projectnessie.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Java** transactional data-lakehouse catalog with Git-like semantics (`api/`, `catalog/`, `cli/`, `compatibility/`, `design/`, `docker/`, `events/`, `gc/`, `grafana/`, `helm/`, `integrations/`, `nessie-iceberg/`, `perftest/`, `servers/`, `site/`, `tasks/`, `testing/`, `tools/`, `versioned/`, `version.txt`, `AGENTS.md`, `ACKNOWLEDGEMENTS.md`, `SECURITY.md`, `SECURITY_THREAT_MODEL.md`, `NOTICE`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Project Nessie** (`projectnessie/nessie`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `projectnessie/nessie` | SPDX `Apache-2.0` | release `nessie-0.110.2` | stars `1,533` | pushed `2026-12-25` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships dedicated `cli/` tooling alongside `servers/` REST endpoints and `tasks/`. |
| **TUI** | None | Headless CLI, JVM catalog server, and API workflow only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `AGENTS.md`, `.idea/`, and `.scalafmt.conf` contributor files. |
| **Web** | Partial | Docs hosted at `projectnessie.org` (`site/`); ships `grafana/` observability dashboards. |
| **Mobile** | None | Transactional lakehouse catalog server only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,533` stars, `206` forks, and `137` open issues on `projectnessie/nessie` (`main` branch).
* **Verified releases:** `nessie-0.110.2` (`2026-12-18`), `nessie-0.110.1` (`2026-11-21`), `nessie-0.110.0` (`2026-11-06`), and `nessie-0.109.0` (`2026-10-08`), pushed `2026-12-25`.
* **Security & attribution hygiene:** Root includes `SECURITY.md`, `SECURITY_THREAT_MODEL.md`, `ACKNOWLEDGEMENTS.md`, `NOTICE`, and `LICENSE`.
* **Rich modular layout:** Dedicated trees for `versioned/`, `nessie-iceberg/`, `catalog/`, `events/`, `gc/`, `perftest/`, `compatibility/`, `grafana/`, and `helm/`.

---

## Core Concepts and Technical Mechanisms

* **Versioned catalog engine (`versioned/`, `catalog/`):** Provides Git-like branches, tags, and multi-table atomic commits over data-lakehouse metadata.
* **Iceberg integration (`nessie-iceberg/`, `integrations/`):** Connects versioned catalog semantics directly to Apache Iceberg tables and analytics engines.
* **Garbage collection (`gc/`):** Identifies and removes unreferenced table snapshots safely across active branches and tags.
* **Event streaming (`events/`):** Emits structured catalog commit and reference-change events for downstream governance or auditing.
* **Compatibility & perf suites (`compatibility/`, `perftest/`):** Validates cross-version protocol stability and tracks catalog benchmark regressions.
* **Server & CLI modules (`servers/`, `cli/`, `api/`):** Separates deployable JVM catalog servers, public REST contracts, and operator CLI tools.
* **Helm, Docker & Grafana (`helm/`, `docker/`, `grafana/`):** Packages Kubernetes charts, container images, and pre-built monitoring dashboards in-tree.
* **Architecture docs (`design/`, `site/`):** Publishes internal storage and versioned-tree design notes openly.
* **Security threat model (`SECURITY_THREAT_MODEL.md`, `SECURITY.md`):** Documents authentication, authorization, and metadata-isolation boundaries explicitly.
* **Notice & acknowledgements (`NOTICE`, `ACKNOWLEDGEMENTS.md`):** Maintains crisp **`Apache-2.0`** attribution alongside `AGENTS.md` contributor guidance.
* **Why Sharbh uses it as Interop:** Sharbh keeps developer machines free of JVM lakehouse catalog servers, and classifies **`Apache-2.0`** `Project Nessie` strictly as an optional remote versioned-catalog **`Interop`** service (`ADR-0008`).

```mermaid
flowchart LR
    Engines["Analytics / ETL Pipelines"] --> Nessie["Nessie Catalog (0.110.2)"]
    GC["gc/ & events/ & grafana/"] --> Nessie
    Nessie --> Store["SeaweedFS / MinIO / Object Storage"]
    Polaris["Apache Polaris (REST Catalog Peer)"] --> Store
    Sharbh["Sharbh / srx-verify (Remote Catalog Interop)"] --> Nessie
```

---

## Release Notes and Feature Evolution

* **`nessie-0.110.2` (`2026-12-18`, pushed `2026-12-25`, `1,533` stars, `Apache-2.0`):** Active monthly-ish pre-1.0 cadence following `nessie-0.110.1` (`2026-11-21`), `nessie-0.110.0` (`2026-11-06`), and `nessie-0.109.0` (`2026-10-08`).
* **Steady focused community (`206` forks, `137` open issues):** Compact, responsive maintenance team shipping `SECURITY_THREAT_MODEL.md` and `perftest/`.
* **Pre-1.0 version numbering:** Remains on `0.110.x`, so operators should inspect `compatibility/` tests on every minor jump.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `helm/` chart values, `docker/` images, `grafana/` dashboards, `version.txt`, and `release-metadata.properties`.
* **Security scope:** Protect `servers/` behind TLS and RBAC, treat `gc/` retention policies as destructive operations requiring dry-run validation, restrict `events/` consumers holding catalog topology data, and pin exact `nessie-0.110.x` tags.
* **Keybindings:** None; headless JVM catalog server and `cli/` commands.

---

## Developer Workflow Analysis

1. **Branch data safely:** Isolate experimental schema or ETL writes on a catalog branch before merging into the main production ref.
2. **Validate `gc/` retention:** Rehearse garbage-collection jobs in dry-run mode to avoid deleting active snapshot files accidentally.
3. **Monitor via `grafana/`:** Import repository dashboards to watch commit conflicts, latency, and storage growth.
4. **Archive catalog receipts:** Record tagged release IDs and catalog ref commits inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,533` stars, `206` forks, and `137` open issues on `projectnessie/nessie` (`Apache-2.0`).
* **Branch-commit throughput & GC sweep time:** `Unmeasured` inside the Sharbh benchmark harness (`perftest/` exists upstream).
* **Server idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `SECURITY.md`, `SECURITY_THREAT_MODEL.md`, and NVD for current CVEs (no CVEs invented).
* **Destructive `gc/` risk:** Misconfigured branch retention rules can purge Iceberg files still referenced by older tags or long-running queries.
* **Pre-1.0 minor evolution:** `0.109.0` -> `0.110.2` moves quickly; check `compatibility/` notes before upgrading production servers.
* **JVM & metadata DB ops:** Requires persistent backing storage and operational tuning alongside underlying object stores (`SeaweedFS`, `MinIO`).

---

## Architectural Trade-offs and Limitations

* **Git-like branching vs. ASF mindshare:** Excels at multi-table atomic commits and branch/tag isolation, whereas `Apache Polaris` draws broader multi-vendor ASF Iceberg REST adoption.
* **Rich versioned metadata vs. GC complexity:** Retaining branches and tags boosts reproducibility yet requires careful `gc/` lifecycle discipline.
* **External `Interop` vs. embedded service:** Sharbh keeps remote JVM catalog servers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`Apache-2.0`** versioned catalog (`1,533` stars, `137` open issues). | Pre-1.0 (`0.110.2`) and smaller community than `Apache Polaris`. |
| Built-in `gc/`, `events/`, `grafana/`, `perftest/`, and threat model. | Branch retention requires careful GC discipline. |

| Opportunities | Threats |
| :--- | :--- |
| Unique multi-table Git-like data workflows for ML/ETL. | `Apache Polaris` concentrates vendor-neutral ASF momentum. |
| Pairs smoothly with `SeaweedFS`, `MinIO`, and `OpenMetadata`. | Cloud data platforms offer built-in zero-ops catalogs. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Project Nessie` as an optional versioned-lakehouse **`Interop`** target beside `Apache Polaris` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Project Nessie (`0.110.2`) | Apache Polaris (`1.10.0`) | OpenMetadata (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Java (JVM catalog) | Java (JVM REST server) | Java / TypeScript | Pure Rust (`srx-verify`) |
| Primary focus | Versioned catalog | Iceberg REST catalog | Metadata & lineage | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams budget JVM hosting, backing DB HA, `gc/` compute, and object-store retention costs.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants Git-like multi-table atomic commits, branching, and tagging across Iceberg tables on **`Apache-2.0`**.
* **SRE / operator:** Wants bundled `grafana/` dashboards, `helm/` charts, `gc/` controls, and explicit `SECURITY_THREAT_MODEL.md`.
* **Developer:** Wants reproducible data branches for testing ETL pipelines without copying multi-terabyte buckets.
* **Switching costs and lock-in:** Moderate — Iceberg data stays open, though branch/tag commit histories tie workflows to Nessie APIs.

---

## STRIDE Threat Model

| Category | Risk in Project Nessie (`0.110.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged token commits to main data branch | Enforce OIDC auth and strict branch protection |
| **Tampering** | Unreviewed merge alters production table refs | Require RBAC approvals and emit `events/` audit logs |
| **Repudiation** | Missing record of deleted tags or branches | Archive `events/` stream append-only externally |
| **Information Disclosure** | Unauthorized user reads restricted table refs | Scope authorization rules per namespace and ref |
| **Denial of Service** | Unchecked branch sprawl bloats metadata DB | Enforce branch retention and scheduled `gc/` runs |
| **Elevation of Privilege** | Admin GC job run with excess bucket rights | Isolate `gc/` credentials and require dry-run reviews |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Aggressive `gc/` deletes live files | High | Low | Broken Iceberg queries | Query/object 404 alert | Pause GC and restore object versioning backup |
| Metadata DB outage | High | Low | Catalog writes halted | `grafana/` health alert | Fail over DB replica or restore snapshot |
| Pre-1.0 protocol mismatch | Medium | Medium | Engine read errors | `compatibility/` CI fail | Pin `0.109.0`/`0.110.2` matched client matrix |
| Stale branch accumulation | Medium | Medium | Rising storage spend | Storage/ref count alert | Expire obsolete refs via reviewed GC run |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data engineering and ML platform teams needing reproducible, branchable lakehouse tables. |
| **Positioning & Messaging** | Markets Git-for-data transactional catalog semantics (`projectnessie.org`). |
| **Distribution & Acquisition Channels** | Distributed via `projectnessie/nessie` (`1,533` stars), `helm/`, `docker/`, and CLI releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Dremio and lakehouse vendors support commercial stacks. |
| **Sales Motion & Adoption Loop** | Clear Git analogy wins data engineers running multi-table ETL rollbacks. |
| **Ecosystem, Partnerships & Moats** | `206` forks, `nessie-iceberg/`, `gc/`, `events/`, and `perftest/`. |
| **Retention, Expansion & Risks** | `Apache Polaris` absorbs broad vendor-neutral REST catalog mindshare. |

### Sharbh Counter-GTM Playbook

* **Zero local JVM lakehouse daemons:** Keep developer workstations free of catalog servers.
* **Clean remote `Interop`:** Record remote catalog tags and ref commits inside `srx-verify` (`ADR-0008`).
* **GC safety emphasis:** Flag dry-run validation and object-store versioning before running `gc/`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Project Nessie Effective Today

* Provides **`Apache-2.0`** Git-like transactional lakehouse cataloging (`1,533` stars, `206` forks) with `nessie-0.110.2`, `gc/`, `events/`, `grafana/`, and `SECURITY_THREAT_MODEL.md`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves JVM catalog services strictly out-of-process (`ADR-0008`).
* **Receipt tracking:** Archives remote catalog versions and branch tags cleanly inside `srx-verify`.
* **Complementary layering:** Pairs beside `Apache Polaris`, `OpenMetadata`, `SeaweedFS`, and `MinIO` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Running destructive `gc/` sweeps without dry-run checks and object-store backup guards.
* Hosting JVM data-catalog servers inside local developer workspaces.
* Leaving production data branches unprotected from unreviewed merges.

---

## Primary Sources

* [projectnessie/nessie Repository (Apache-2.0)](https://github.com/projectnessie/nessie)
* [Project Nessie Official Site](https://projectnessie.org)
* [Nessie `0.110.2` Release Notes](https://github.com/projectnessie/nessie/releases/tag/nessie-0.110.2)
* [Nessie `LICENSE` (Apache-2.0)](https://github.com/projectnessie/nessie/blob/main/LICENSE)
* [Nessie `SECURITY_THREAT_MODEL.md`](https://github.com/projectnessie/nessie/blob/main/SECURITY_THREAT_MODEL.md)

---

## Cross-References

* [Apache Polaris Dossier](../polaris/README.md)
* [OpenMetadata Dossier](../openmetadata/README.md)
* [SeaweedFS Dossier](../seaweedfs/README.md)
* [MinIO Dossier](../minio/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
