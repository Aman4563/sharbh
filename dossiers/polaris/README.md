# Apache Polaris

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [apache/polaris](https://github.com/apache/polaris) *(`polaris.apache.org`, alias `polaris-catalog/polaris`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Java** Apache Iceberg REST catalog server (`polaris-core/`, `api/`, `client/`, `extensions/`, `persistence/`, `plugins/`, `runtime/`, `server-templates/`, `spec/`, `helm/`, `bom/`, `changelog.d/`, `integration-tests/`, `regtests/`, `releasey/`, `site/`, `tools/`, `version.txt`, `AGENTS.md`, `CHAT_BYLAWS.md`, `SECURITY.md`, `SECURITY-THREAT-MODEL.md`, `NOTICE`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Apache Polaris** (`apache/polaris`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `apache/polaris` | SPDX `Apache-2.0` | release `apache-polaris-1.10.0` | stars `2,158` | pushed `2026-12-27` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships admin/server runtimes (`runtime/`, `tools/`) and REST API `client/` libraries. |
| **TUI** | None | Headless JVM REST catalog server and API workflow only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `AGENTS.md`, `.idea/`, and `spec/` OpenAPI definitions in root. |
| **Web** | None | Documentation hosted at `polaris.apache.org` (`site/`). |
| **Mobile** | None | Data-lakehouse catalog server only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,158` stars, `614` forks, and `289` open issues on `apache/polaris` (`main` branch).
* **Verified rapid releases:** `apache-polaris-1.10.0` (`2026-12-25`), `apache-polaris-1.9.1` (`2026-11-29`), `apache-polaris-1.9.0` (`2026-11-14`), and `apache-polaris-1.8.0` (`2026-09-28`), pushed `2026-12-27`.
* **ASF governance & threat model:** Root tracks `.asf.yaml`, `CHAT_BYLAWS.md`, `SECURITY.md`, `SECURITY-THREAT-MODEL.md`, `NOTICE`, and `LICENSE`.
* **Deployment & spec hygiene:** Ships `helm/`, `spec/`, `bom/`, `changelog.d/`, `integration-tests/`, `regtests/`, and `releasey/`.

---

## Core Concepts and Technical Mechanisms

* **Core catalog engine (`polaris-core/`, `api/`):** Implements the open Apache Iceberg REST catalog protocol for multi-engine interoperability.
* **Pluggable persistence (`persistence/`, `plugins/`, `extensions/`):** Abstracts metadata storage backends and extension points cleanly from HTTP API layers.
* **Runtime & server templates (`runtime/`, `server-templates/`):** Separates deployable server compositions and configuration blueprints cleanly.
* **Typed API specs (`spec/`, `client/`):** Tracks OpenAPI specifications and generated clients alongside `.openapi-generator-ignore`.
* **Bill of materials (`bom/`, `build-logic/`):** Aligns JVM dependency versions consistently across sub-modules.
* **Helm packaging (`helm/`):** Distributes Kubernetes deployment charts directly inside the Apache repository.
* **Regression & integration suites (`integration-tests/`, `regtests/`):** Verifies catalog semantics, RBAC, and REST protocol compliance before release.
* **Changelog & release automation (`changelog.d/`, `releasey/`, `version.txt`):** Automates frequent Apache releases (`1.8.0` -> `1.9.0` -> `1.9.1` -> `1.10.0`).
* **Explicit security threat model (`SECURITY-THREAT-MODEL.md`, `SECURITY.md`):** Documents catalog auth, credential vending, and storage isolation threats openly.
* **Apache Software Foundation stewardship (`.asf.yaml`, `CHAT_BYLAWS.md`, `NOTICE`):** Provides vendor-neutral governance and clear **`Apache-2.0`** licensing.
* **Why Sharbh uses it as Interop:** Sharbh keeps developer machines free of JVM lakehouse catalog servers, and treats **`Apache-2.0`** `Apache Polaris` strictly as an optional remote data-catalog **`Interop`** service (`ADR-0008`).

```mermaid
flowchart LR
    Engines["Query / ETL Engines"] --> Polaris["Apache Polaris (1.10.0)"]
    Cfg["helm/ & spec/ & persistence/"] --> Polaris
    Polaris --> Store["SeaweedFS / MinIO / Object Storage"]
    Nessie["Nessie (Git-Like Catalog Peer)"] --> Store
    Sharbh["Sharbh / srx-verify (Remote Catalog Interop)"] --> Polaris
```

---

## Release Notes and Feature Evolution

* **`apache-polaris-1.10.0` (`2026-12-25`, pushed `2026-12-27`, `2,158` stars, `Apache-2.0`):** Very brisk release pace following `1.9.1` (`2026-11-29`), `1.9.0` (`2026-11-14`), and `1.8.0` (`2026-09-28`).
* **High contributor velocity (`614` forks, `289` open issues):** Strong multi-vendor ASF activity around Iceberg REST interoperability.
* **Neutral org transition:** Legacy `polaris-catalog/polaris` redirects cleanly to `apache/polaris`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `helm/` chart values, `server-templates/`, `spec/` OpenAPI definitions, `gradle.properties`, and `version.txt`.
* **Security scope:** Protect catalog admin endpoints behind TLS and strict RBAC, audit credential-vending scopes carefully per `SECURITY-THREAT-MODEL.md`, isolate backing `persistence/` databases on private networks, and pin exact `apache-polaris-1.x.y` tags during upgrades.
* **Keybindings:** None; headless JVM REST catalog server and API client.

---

## Developer Workflow Analysis

1. **Review API contract:** Inspect `spec/` and `changelog.d/` deltas before upgrading query engines or catalog clients.
2. **Deploy via `helm/`:** Configure backing `persistence/` storage and scoped object-store roles (`SeaweedFS` or `MinIO`) in Git-reviewed values.
3. **Run `regtests/` checks:** Validate Iceberg REST auth and table access rules in staging before cutover.
4. **Archive catalog receipts:** Record deployed version tags and schema snapshot metadata inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,158` stars, `614` forks, and `289` open issues on `apache/polaris` (`Apache-2.0`).
* **REST metadata latency & credential-vending throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **JVM server idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `SECURITY.md`, `SECURITY-THREAT-MODEL.md`, and NVD for current CVEs (no CVEs invented).
* **Credential-vending blast radius:** Over-broad object-store IAM roles behind catalog vending expose underlying lakehouse buckets (`SECURITY-THREAT-MODEL.md`).
* **Fast minor velocity (`1.8.0` -> `1.10.0` in ~3 months):** Demands disciplined staging upgrades and `persistence/` backup drills.
* **JVM & database footprint:** Operating a production Iceberg catalog requires persistent backend DB HA alongside JVM tuning.

---

## Architectural Trade-offs and Limitations

* **Multi-engine Iceberg REST vs. Git-like branching:** Focuses on vendor-neutral ASF Iceberg REST catalog standardization, whereas `Nessie` emphasizes versioned Git-like branch/tag semantics.
* **Catalog metadata vs. object storage:** Governs table metadata and auth while delegating blob storage to `SeaweedFS`, `MinIO`, or cloud S3.
* **External `Interop` vs. embedded service:** Sharbh keeps remote JVM catalog servers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| ASF **`Apache-2.0`** Iceberg REST standard (`2,158` stars, `614` forks). | Fast minor cadence (`1.8.0` to `1.10.0`) adds upgrade work. |
| Explicit `SECURITY-THREAT-MODEL.md`, `helm/`, and `spec/`. | Heavy JVM + `persistence/` DB operational footprint. |

| Opportunities | Threats |
| :--- | :--- |
| Unifies multi-engine lakehouse governance without lock-in. | Cloud-managed catalogs reduce DIY cluster demand. |
| Pairs cleanly with `SeaweedFS`, `MinIO`, and `OpenMetadata`. | `Nessie` competes on versioned catalog workflows. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Apache Polaris` as a primary vendor-neutral Iceberg catalog **`Interop`** target beside `Nessie` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Apache Polaris (`1.10.0`) | Nessie (`0.110.2`) | OpenMetadata (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Java (JVM REST server) | Java (JVM catalog) | Java / TypeScript | Pure Rust (`srx-verify`) |
| Primary focus | Iceberg REST catalog | Versioned catalog | Metadata & lineage | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund JVM hosting, backing `persistence/` DB HA, and S3 storage costs.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants a vendor-neutral ASF **`Apache-2.0`** Iceberg REST catalog controlling table access across multiple engines and storage backends.
* **SRE / operator:** Wants explicit `SECURITY-THREAT-MODEL.md` guidance, `helm/` charts, and predictable `persistence/` backup procedures.
* **Developer:** Wants consistent table discovery and short-lived vended storage access without embedding static S3 keys in notebooks or jobs.
* **Switching costs and lock-in:** Low-to-moderate — open Iceberg REST protocol and S3 table layouts reduce lock-in compared with proprietary warehouse catalogs.

---

## STRIDE Threat Model

| Category | Risk in Apache Polaris (`1.10.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged client token accesses Iceberg catalog | Enforce OIDC/TLS and short-lived bearer tokens |
| **Tampering** | Unauthorized table pointer mutation | Lock catalog write roles and audit REST calls |
| **Repudiation** | Missing record of schema or grant changes | Export server access and admin logs externally |
| **Information Disclosure** | Over-scoped vended credentials leak S3 data | Scope vended IAM policies strictly per table/prefix |
| **Denial of Service** | Unbounded REST requests stall `persistence/` | Apply rate limits, pooling, and HA DB replicas |
| **Elevation of Privilege** | Admin principal granted to analytics engine | Separate admin, catalog-owner, and reader roles |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Backing `persistence/` outage | High | Low | All table reads/writes stall | Catalog readiness alert | Fail over DB replica or restore backup |
| Over-broad credential vending | High | Medium | Cross-tenant bucket leak | IAM scope policy audit | Narrow prefix roles and rotate temp keys |
| Minor upgrade incompatibility | Medium | Medium | Client REST errors | `regtests/` staging failure | Hold `1.9.1` and update client specs |
| Catalog pointer corruption | High | Low | Broken table metadata | Integrity check alert | Restore DB snapshot and replay Iceberg logs |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Data platform and lakehouse engineering teams standardizing on Apache Iceberg. |
| **Positioning & Messaging** | Markets an open-source, ASF-governed Iceberg catalog (`polaris.apache.org`). |
| **Distribution & Acquisition Channels** | Distributed via `apache/polaris` (`2,158` stars), `helm/`, and Maven/container releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); lakehouse vendors sell hosted Polaris services. |
| **Sales Motion & Adoption Loop** | Adopted rapidly by multi-vendor teams avoiding proprietary catalog lock-in. |
| **Ecosystem, Partnerships & Moats** | ASF neutrality, `614` forks, open `spec/`, and Iceberg ecosystem momentum. |
| **Retention, Expansion & Risks** | Fast `1.x` releases and cloud-managed alternatives require clean upgrade automation. |

### Sharbh Counter-GTM Playbook

* **Zero local JVM lakehouse daemons:** Keep developer laptops free of catalog servers.
* **Clean remote `Interop`:** Record remote REST catalog versions and access receipts inside `srx-verify` (`ADR-0008`).
* **Least-privilege vending:** Highlight prefix-scoped credentials per `SECURITY-THREAT-MODEL.md`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Apache Polaris Effective Today

* Anchors vendor-neutral ASF **`Apache-2.0`** Iceberg REST cataloging (`2,158` stars, `614` forks) with rapid releases (`apache-polaris-1.10.0`), `helm/`, `spec/`, and `SECURITY-THREAT-MODEL.md`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves JVM catalog services strictly out-of-process (`ADR-0008`).
* **Receipt tracking:** Archives remote catalog versions and schema metadata references inside `srx-verify`.
* **Complementary layering:** Pairs beside `Nessie`, `OpenMetadata`, `SeaweedFS`, and `MinIO` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Vending overly broad bucket credentials across unrelated analytics tenants.
* Running persistent JVM lakehouse catalogs inside local developer workspaces.
* Promoting rapid `1.x` minor upgrades without staging `regtests/` validation.

---

## Primary Sources

* [apache/polaris Repository (Apache-2.0)](https://github.com/apache/polaris)
* [Apache Polaris Official Site](https://polaris.apache.org/)
* [Apache Polaris `1.10.0` Release Notes](https://github.com/apache/polaris/releases/tag/apache-polaris-1.10.0)
* [Apache Polaris `LICENSE` (Apache-2.0)](https://github.com/apache/polaris/blob/main/LICENSE)
* [Apache Polaris `SECURITY-THREAT-MODEL.md`](https://github.com/apache/polaris/blob/main/SECURITY-THREAT-MODEL.md)

---

## Cross-References

* [Nessie Dossier](../nessie/README.md)
* [OpenMetadata Dossier](../openmetadata/README.md)
* [SeaweedFS Dossier](../seaweedfs/README.md)
* [MinIO Dossier](../minio/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
