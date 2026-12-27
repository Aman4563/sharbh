# Kubeflow Spark Operator

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubeflow/spark-operator](https://github.com/kubeflow/spark-operator) *(`spark.kubeflow.org/en/latest/`, alias `GoogleCloudPlatform/spark-on-k8s-operator`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes operator for Apache Spark applications (`api/`, `charts/`, `cmd/`, `config/`, `docker/`, `docs/`, `examples/`, `hack/`, `internal/`, `pkg/`, `proposals/`, `spark-docker/`, `test/`, `go.mod`, `go.sum`, `Dockerfile`, `Makefile`, `PROJECT`, `VERSION`, `entrypoint.sh`, `.agents/`, `AGENTS.md`, `CLAUDE.md`, `ADOPTERS.md`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `OWNERS`, `ROADMAP.md`, `SECURITY.md`, `.coderabbit.yaml`, `.golangci.yaml`, `.pre-commit-config.yaml`, `.readthedocs.yaml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kubeflow Spark Operator** (`kubeflow/spark-operator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubeflow/spark-operator` | SPDX `Apache-2.0` | release `v2.6.1` | stars `3,165` | pushed `2026-12-25` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as Kubernetes operator and webhook (`cmd/`) installed via `charts/`, `config/`, and `kubectl`. |
| **TUI** | None | Headless Kubernetes Spark operator and YAML CRDs only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `.agents/`, `AGENTS.md`, `CLAUDE.md`, and `.coderabbit.yaml` in root. |
| **Web** | None | Documentation hosted at `spark.kubeflow.org/en/latest/` (`.readthedocs.yaml`, `docs/`). |
| **Mobile** | None | Cluster big-data Spark lifecycle operator only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,165` stars, `1,583` forks, and `88` open issues on `kubeflow/spark-operator` (`master` branch).
* **Verified releases:** `v2.6.1` (`2026-12-08`), `v2.6.0` (`2026-11-11`), `v2.6.0-rc.0` (`2026-11-06`, pre-release), `v2.5.2` (`2026-07-31`), `v2.5.1` (`2026-06-15`), and `v2.5.0` (`2026-03-19`), pushed `2026-12-25`.
* **Verified org transfer:** Former `GoogleCloudPlatform/spark-on-k8s-operator` redirects cleanly to `kubeflow/spark-operator`.
* **Governance & security docs:** Root tracks `ADOPTERS.md`, `CHANGELOG.md`, `OWNERS`, `PROJECT`, `ROADMAP.md`, `SECURITY.md`, `VERSION`, and `proposals/`.

---

## Core Concepts and Technical Mechanisms

* **Declarative Spark lifecycle (`api/`, `cmd/`, `internal/`, `pkg/`):** Manages Spark driver and executor pods, retries, and scheduled jobs through Kubernetes custom resources.
* **Custom Spark images (`spark-docker/`, `docker/`, `Dockerfile`, `entrypoint.sh`):** Ships reference runtime images separating operator code from Spark execution payloads.
* **Helm & Kustomize install (`charts/`, `config/`, `examples/`):** Delivers production charts alongside ready-to-adapt batch and streaming job examples.
* **Active quarterly cadence (`v2.6.1`, `v2.6.0`, `v2.5.2`):** Ships steady RC-backed releases across `2026` with same-week `master` commits.
* **High fork engagement (`1,583` forks vs. `3,165` stars):** Strong enterprise contribution base after moving into the Kubeflow organization.
* **Clean backlog (`88` open issues):** Focused maintenance discipline relative to large data-engineering ecosystems.
* **Proposals & adopter list (`proposals/`, `ADOPTERS.md`, `ROADMAP.md`):** Documents API evolutions and real production deployments transparently.
* **Agent-ready docs (`.agents/`, `AGENTS.md`, `CLAUDE.md`, `.coderabbit.yaml`):** Gives human and coding-agent contributors crisp repository conventions.
* **Quality & lint checks (`test/`, `.golangci.yaml`, `.pre-commit-config.yaml`):** Tests controller reconciliation and webhook mutations continuously.
* **Security governance (`SECURITY.md`, `OWNERS`, `CODE_OF_CONDUCT.md`):** Publishes root vulnerability reporting procedures cleanly.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of JVM Spark drivers and cluster operators, and classifies **`Apache-2.0`** `Kubeflow Spark Operator` strictly as an optional remote analytics **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CR["SparkApplication CRs (examples/)"] --> Op["Spark Operator (v2.6.1)"]
    Op --> Driver["Spark Driver & Executor Pods"]
    Catalog["Polaris / Nessie / JuiceFS (Peers)"] --> Driver
    Train["Kubeflow Pipelines & Trainer (Peers)"] --> Op
    Sharbh["Sharbh / srx-verify (Spark Interop)"] --> Op
```

---

## Release Notes and Feature Evolution

* **`v2.6.1` (`2026-12-08`, pushed `2026-12-25`, `3,165` stars, `Apache-2.0`):** Fresh patch release following `v2.6.0` (`2026-11-11`) and `v2.5.2` (`2026-07-31`).
* **Strong `v2.x` momentum:** Four stable releases between March and December `2026` with RC verification (`v2.6.0-rc.0`).
* **Smooth org stewardship (`1,583` forks, `88` issues):** Healthy community ownership under `kubeflow/`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `config/`, `examples/`, `spark-docker/`, `VERSION`, and `go.mod`.
* **Security scope:** Run Spark driver/executor pods under dedicated minimal service accounts (never cluster-admin), isolate untrusted job JARs/PySpark images inside quota-capped tenant namespaces, protect operator webhook TLS certs, and pin matching `v2.6.1` charts and CRDs.
* **Keybindings:** None; headless Kubernetes operator and YAML CRDs.

---

## Developer Workflow Analysis

1. **Deploy via `charts/`:** Roll out `v2.6.1` operator and webhook into a dedicated namespace with scoped namespace watches.
2. **Author job manifests:** Adapt `examples/` `SparkApplication` CRs pointing to pinned `spark-docker/` digests and scoped object-store creds.
3. **Cap executor quotas:** Apply namespace CPU/memory quotas or pair with `Kueue`/`Volcano` to avoid starving shared clusters.
4. **Archive run receipts:** Record pinned `v2.6.1` tags, Spark image digests, and RBAC scopes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,165` stars, `1,583` forks, and `88` open issues on `kubeflow/spark-operator` (`Apache-2.0`).
* **Job submission latency & executor scaling speed:** `Unmeasured` inside the Sharbh benchmark harness.
* **Operator idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Spark executor RBAC risk:** Driver pods create executor pods via the Kubernetes API; over-broad driver service accounts widen blast radius.
* **JVM dependency surface:** Spark runtime containers (`spark-docker/`) carry heavy Java/Python dependency stacks needing separate CVE scanning (`Trivy`).
* **Webhook outage impact:** Failing mutating webhooks can block Spark pod startup across monitored namespaces.

---

## Architectural Trade-offs and Limitations

* **Declarative K8s operator vs. `spark-submit` CLI:** Better GitOps integration, retries, and cron scheduling than ad-hoc `spark-submit`, while adding operator CRD and webhook maintenance.
* **JVM Spark ecosystem vs. Rust analytics:** Essential for existing Spark/Iceberg estates (`Polaris`/`Nessie`), far heavier than local single-node Rust/Arrow tooling.
* **External `Interop` vs. embedded runtime:** Sharbh keeps JVM analytics operators strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`Apache-2.0`** Spark operator (`v2.6.1`, `3,165` stars). | Heavy JVM Spark runtime and separate CVE scan needs. |
| `1,583` forks, `88` issues, `SECURITY.md`, `proposals/`. | Over-broad driver SAs risk unintended pod creation. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `Apache Polaris`, `Nessie`, and `Kueue`. | Serverless/managed Spark platforms reduce cluster ops. |
| Kubeflow home unites AI and big-data K8s workflows. | Lightweight Rust/SQL engines absorb smaller batch jobs. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kubeflow Spark Operator` as an optional remote analytics **`Interop`** target beside `Polaris`, `Nessie`, and `Kubeflow Trainer` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Spark Operator (`v2.6.1`) | Kubeflow Trainer (`v2.4.0`) | ClickHouse Op (`0.28.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (operator) + JVM jobs | Go (operator) | Go (operator) + C++ DB | Pure Rust (`srx-verify`) |
| Primary focus | Spark batch/streaming | Distributed AI training | Analytics DB clusters | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund JVM executor RAM/CPU, object-storage egress, and container image patching.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Data engineer:** Wants declarative Spark batch and streaming jobs managed via GitOps instead of manual `spark-submit` scripts.
* **Platform engineer:** Wants scoped Helm `charts/`, active `v2.6.1` patches, and `SECURITY.md` governance.
* **Operator / developer:** Wants predictable retries, scheduled runs, and clean `examples/` templates.
* **Switching costs and lock-in:** Moderate — Spark application code remains portable across clouds, while `SparkApplication` CRDs are operator-specific.

---

## STRIDE Threat Model

| Category | Risk in Spark Operator (`v2.6.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue job spoofs driver service account | Scope driver SAs strictly per namespace |
| **Tampering** | Unpinned JAR/image mutates ETL output | Pin immutable image and JAR digests |
| **Repudiation** | Missing audit of scheduled ETL runs | Log CR revisions and digests in `srx-verify` |
| **Information Disclosure** | Executor reads cross-tenant bucket data | Bind per-job IAM creds and isolate NS |
| **Denial of Service** | Uncapped executors exhaust cluster RAM | Apply namespace quotas and `Kueue` queues |
| **Elevation of Privilege** | Broad driver SA spawns arbitrary pods | Restrict driver RBAC to target namespace |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Executor OOM / quota storm | Medium | High | Stalled shared cluster | Pod OOM/quota alert | Cap max executors and tune driver RAM |
| Mutating webhook outage | High | Low | Spark pods fail start | Webhook alert | Run HA replicas and monitor TLS expiry |
| Vulnerable Spark base image | High | Medium | RCE in JVM runtime | `Trivy` image scan | Rebuild `spark-docker/` on patched JDK |
| Over-broad driver RBAC | High | Low | Cross-job pod abuse | RBAC policy scan | Restrict SA permissions per namespace |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise data-platform teams running Apache Spark ETL and lakehouse jobs on Kubernetes. |
| **Positioning & Messaging** | Markets Kubernetes-native lifecycle management for Apache Spark (`spark.kubeflow.org`). |
| **Distribution & Acquisition Channels** | Distributed via `kubeflow/spark-operator` (`3,165` stars), Helm `charts/`, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); cloud providers compete with managed Spark runtimes. |
| **Sales Motion & Adoption Loop** | Adopted when teams migrate YARN/VM Spark estates onto unified Kubernetes clusters. |
| **Ecosystem, Partnerships & Moats** | `1,583` forks, Kubeflow org stewardship, and deep GCP `spark-on-k8s-operator` heritage. |
| **Retention, Expansion & Risks** | Managed lakehouse vendors and DuckDB/Rust engines trim self-hosted Spark footprint. |

### Sharbh Counter-GTM Playbook

* **Zero local JVM bloat:** Keep developer machines clean of Spark drivers and cluster operators.
* **Clean remote `Interop`:** Track pinned `v2.6.1` charts, driver RBAC, and `Trivy` image checks in `srx-verify` (`ADR-0008`).
* **Least-privilege defaults:** Enforce dedicated namespace service accounts for every job.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kubeflow Spark Operator Effective Today

* Offers active **`Apache-2.0`** Spark-on-Kubernetes lifecycle management (`v2.6.1`, `3,165` stars, `88` issues) with `charts/`, `SECURITY.md`, `proposals/`, and `1,583` forks.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves JVM analytics operators strictly out-of-process (`ADR-0008`).
* **Provenance receipts:** Tracks pinned operator versions, image digests, and driver RBAC inside `srx-verify`.
* **Peer alignment:** Sits beside `Polaris`, `Nessie`, `Kubeflow Pipelines`, and `Kubeflow Trainer`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Running Spark driver pods with cluster-wide service-account permissions.
* Launching unpinned third-party JARs or unpatched JVM base images.
* Embedding heavy JVM data-plane operators into a local-first Rust ADE.

---

## Primary Sources

* [kubeflow/spark-operator Repository (Apache-2.0)](https://github.com/kubeflow/spark-operator)
* [Kubeflow Spark Operator Docs](https://spark.kubeflow.org/en/latest/)
* [Spark Operator `v2.6.1` Release Notes](https://github.com/kubeflow/spark-operator/releases/tag/v2.6.1)
* [Spark Operator `LICENSE` (Apache-2.0)](https://github.com/kubeflow/spark-operator/blob/master/LICENSE)
* [Spark Operator `SECURITY.md`](https://github.com/kubeflow/spark-operator/blob/master/SECURITY.md)

---

## Cross-References

* [Apache Polaris Dossier](../polaris/README.md)
* [Project Nessie Dossier](../nessie/README.md)
* [Kubeflow Trainer Dossier](../kubeflow-trainer/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
