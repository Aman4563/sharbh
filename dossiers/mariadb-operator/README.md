# MariaDB Operator

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [mariadb-operator/mariadb-operator](https://github.com/mariadb-operator/mariadb-operator) *(alias `mmontes11/mariadb-operator`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` and `licenses/` verified; Sharbh core remains strictly **`Apache-2.0`**)
* **Language / Stack:** **Go** Kubernetes operator for MariaDB OLTP clusters (`api/`, `cmd/`, `config/`, `demos/`, `deploy/`, `docs/`, `examples/`, `hack/`, `internal/`, `licenses/`, `make/`, `pkg/`, `test/`, `go.mod`, `go.sum`, `Dockerfile`, `Dockerfile.test`, `Makefile`, `PROJECT`, `.agents/`, `.claude/`, `.devcontainer/`, `.vscode/`, `AGENTS.md`, `CLAUDE.md`, `ADOPTERS.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `README.md`, `.golangci.yml`, `.goreleaser.yml`, `.typos.toml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **MariaDB Operator** (`mariadb-operator/mariadb-operator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `mariadb-operator/mariadb-operator` | SPDX `MIT` | release `26.10.2` | stars `1,045` | pushed `2026-12-27` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as Kubernetes operator (`cmd/`) deployed via `deploy/` Helm charts (`mariadb-operator-crds`, `mariadb-operator`, `mariadb-cluster`). |
| **TUI** | None | Headless Kubernetes MariaDB operator and YAML CRDs only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `.agents/`, `.claude/`, `AGENTS.md`, `CLAUDE.md`, `.devcontainer/`, and `.vscode/`. |
| **Web** | None | Docs hosted in `docs/README.md` on GitHub. |
| **Mobile** | None | Cluster OLTP database operator only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,045` stars, `246` forks, and `172` open issues on `mariadb-operator/mariadb-operator` (`main` branch).
* **Verified synchronized CalVer releases:** `26.10.2`, `mariadb-operator-26.10.2`, `mariadb-operator-crds-26.10.2`, and `mariadb-cluster-26.10.2` all shipped `2026-10-24`, following `26.10.1` (`2026-09-21`), pushed `2026-12-27`.
* **Verified org transfer:** Former `mmontes11/mariadb-operator` redirects cleanly to `mariadb-operator/mariadb-operator`.
* **No root `SECURITY.md` observed:** Top-level tree check returned `LICENSE`, `licenses/`, `ADOPTERS.md`, `PROJECT`, `AGENTS.md`, and `CLAUDE.md`, with no root `SECURITY.md` visible.

---

## Core Concepts and Technical Mechanisms

* **Declarative MariaDB lifecycle (`api/`, `cmd/`, `internal/`, `pkg/`):** Automates MariaDB provisioning, upgrades, backups, and day-2 operations via Kubernetes custom resources.
* **Three-chart Helm split (`deploy/`):** Releases synchronized `mariadb-operator-crds`, `mariadb-operator`, and `mariadb-cluster` charts (`26.10.2`) to separate CRD upgrades from runtime restarts.
* **Permissive **`MIT`** license (`LICENSE`, `licenses/`):** Ships an **`MIT`**-licensed operator alongside third-party license tracking (`licenses/`).
* **Active CalVer releases (`26.10.2`, `26.10.1`):** Delivers structured monthly/bi-monthly chart and image bundles with same-day `main` activity (`2026-12-27`).
* **Org graduation (`mmontes11/mariadb-operator`):** Moves stewardship into a dedicated `mariadb-operator` organization backed by `ADOPTERS.md`.
* **Demo & example blueprints (`demos/`, `examples/`, `docs/`):** Documents reproducible cluster, failover, and backup patterns in-tree.
* **Agent-aware developer setup (`.agents/`, `.claude/`, `AGENTS.md`, `CLAUDE.md`, `.devcontainer/`, `.vscode/`):** Provides thorough context for human and coding-agent contributors.
* **Release & static checks (`.goreleaser.yml`, `.golangci.yml`, `.typos.toml`, `Dockerfile.test`):** Automates Go builds, lint rules, and spelling checks.
* **Build modularity (`make/`, `hack/`, `Makefile`, `PROJECT`):** Organizes Kubebuilder-style scaffolding cleanly across sub-packages.
* **Integration verification (`test/`, `config/`):** Exercises operator CRDs and lifecycle flows against test clusters.
* **Why Sharbh uses it as Interop:** Sharbh uses pure-Rust local storage internally under **`Apache-2.0`** and classifies **`MIT`** `MariaDB Operator` strictly as an optional remote OLTP-database **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Charts["deploy/ (CRDs + Op + Cluster 26.10.2)"] --> Op["MariaDB Operator (MIT)"]
    Op --> DB["MariaDB Pods + PVCs"]
    Backup["Backup / Restore Specs (examples/)"] --> DB
    Peers["CloudNativePG / ClickHouse Op (Peers)"] --> DB
    Sharbh["Sharbh / srx-verify (OLTP Op Interop)"] --> Op
```

---

## Release Notes and Feature Evolution

* **`26.10.2` (`2026-10-24`, pushed `2026-12-27`, `1,045` stars, `MIT`):** Synchronized release across operator image and all three Helm charts following `26.10.1` (`2026-09-21`).
* **Active development:** Commits pushed through `2026-12-27` confirm steady upstream momentum.
* **Moderate backlog (`172` open issues, `246` forks):** Higher issue-to-star ratio reflects broad stateful-database feature requests relative to `ClickHouse Operator` (`58` issues).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/` Helm charts, `config/`, `examples/`, `PROJECT`, `make/`, and `go.mod`.
* **Security scope:** Reference database passwords exclusively via Kubernetes Secrets (never inline YAML), enable TLS for client and replication traffic, upgrade `mariadb-operator-crds-26.10.2` cleanly before upgrading the operator chart, and note the absent root `SECURITY.md`.
* **Keybindings:** None; headless Kubernetes database operator.

---

## Developer Workflow Analysis

1. **Upgrade CRDs first:** Roll out `mariadb-operator-crds-26.10.2` independently before upgrading `mariadb-operator-26.10.2`.
2. **Deploy scoped operator:** Configure Helm values from `deploy/` with minimal RBAC and Secret-backed credentials.
3. **Verify backup/restore:** Run scheduled backup and restore drills adapted from `examples/` in staging.
4. **Archive DB receipts:** Record pinned `26.10.2` tags, TLS status, and restore checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,045` stars, `246` forks, and `172` open issues on `mariadb-operator/mariadb-operator` (`MIT`).
* **Failover time & backup throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Operator idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check GitHub Security Advisories and NVD for current CVEs (no CVEs invented). Also note no root `SECURITY.md` appeared in the `HEAD` tree listing.
* **Server license distinction:** While the operator repo is **`MIT`**, underlying MariaDB server containers carry their own upstream copyleft server terms outside Sharbh's **`Apache-2.0`** core.
* **Backup & restore operational risk:** Stateful OLTP operators still fail if backup destinations lack encryption, immutability, or restore drills.
* **CRD sync requirement:** Skipping matched `mariadb-operator-crds-26.10.2` updates risks controller reconciliation errors.

---

## Architectural Trade-offs and Limitations

* **Modern K8s-native MariaDB operator vs. Postgres `CloudNativePG`:** Strong Go/Kubebuilder ergonomics for MariaDB estates, while smaller ecosystem (`1,045` stars) than `CloudNativePG`.
* **Separate three-chart Helm design vs. single bundle:** Safer CRD lifecycle management at the cost of coordinating three synchronized chart versions.
* **External `Interop` vs. embedded runtime:** Sharbh keeps remote OLTP database operators strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Permissive **`MIT`** operator (`26.10.2`, `1,045` stars). | No root `SECURITY.md` observed in repository listing. |
| Three-chart CRD split, `.agents/`, `ADOPTERS.md`. | Higher issue ratio (`172` issues / `1,045` stars). |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for teams self-hosting MariaDB on K8s. | Managed RDS/Cloud SQL trims self-hosted OLTP demand. |
| Dedicated org transfer boosts long-term neutrality. | Separate server-image licenses need compliance review. |

* **Strategic takeaway:** Keep **`MIT`** `MariaDB Operator` as an optional remote OLTP-database **`Interop`** target beside `CloudNativePG` and `ClickHouse Operator` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | MariaDB Op (`26.10.2`) | ClickHouse Op (`0.28.1`) | CloudNativePG (Peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (operator) | Go (operator) | Go (operator) | Pure Rust (`srx-verify`) |
| Primary focus | MariaDB OLTP | ClickHouse OLAP | Postgres OLTP | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** operator license; teams fund PVCs, backup buckets, TLS PKI, and stateful database SRE duties.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants clean Kubebuilder-style MariaDB management with separate CRD charts (`26.10.2`).
* **SRE / operator:** Wants declarative backups, replication, and `ADOPTERS.md`-backed stability.
* **Developer:** Wants repeatable MariaDB dev/staging instances without manual container scripts.
* **Switching costs and lock-in:** Moderate — SQL schemas stay standard MariaDB/MySQL, while operator CRDs and backup schedules are tool-specific.

---

## STRIDE Threat Model

| Category | Risk in MariaDB Operator (`26.10.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauth client reaches DB service port | Require TLS and Secret-managed auth |
| **Tampering** | Compromised CR alters replication config | Gate CRDs behind GitOps approvals and RBAC |
| **Repudiation** | Missing record of user/grant changes | Export DB and operator audit logs externally |
| **Information Disclosure** | Unencrypted backups leak prod rows | Encrypt backup buckets with scoped KMS keys |
| **Denial of Service** | Uncapped PVC/connections stall DB | Set connection limits and storage alerts |
| **Elevation of Privilege** | Broad operator SA crosses namespaces | Scope operator RBAC strictly per namespace |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| CRD/operator chart skew | Medium | Medium | Reconciliation failure | Helm version gate | Sync all three `26.10.2` charts |
| Untested backup failure | Critical | Medium | Data loss on outage | Scheduled restore drill | Fix backup job and re-verify restore |
| Plaintext creds in YAML | High | Low | DB credential exposure | Secret scanner check | Move creds to Secret refs and rotate |
| Missing `SECURITY.md` delay | Low | Low | Slower advisory routing | Security review | Use GitHub private advisory channel |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform and backend teams running MariaDB workloads inside self-managed Kubernetes clusters. |
| **Positioning & Messaging** | Markets running and operating MariaDB in a cloud-native way. |
| **Distribution & Acquisition Channels** | Distributed via `mariadb-operator/mariadb-operator` (`1,045` stars), Helm charts, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); enterprise services sit outside the core repo. |
| **Sales Motion & Adoption Loop** | Adopted when teams modernize legacy MariaDB VM deployments onto Kubernetes GitOps. |
| **Ecosystem, Partnerships & Moats** | Dedicated `mariadb-operator` org, `246` forks, and clean three-chart packaging. |
| **Retention, Expansion & Risks** | Faces strong managed-DB alternatives and larger `CloudNativePG` Postgres adoption. |

### Sharbh Counter-GTM Playbook

* **Zero local DB-operator bloat:** Keep developer laptops clean of MariaDB cluster operators.
* **Clean remote `Interop`:** Record pinned `26.10.2` charts, Secret refs, and restore drills in `srx-verify` (`ADR-0008`).
* **License clarity:** Separate the operator's **`MIT`** license from MariaDB server container terms and Sharbh's **`Apache-2.0`** core.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes MariaDB Operator Effective Today

* Offers a clean **`MIT`** Go Kubernetes operator (`26.10.2`, `1,045` stars) with synchronized three-chart Helm packaging, `.agents/`, and `ADOPTERS.md`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves stateful OLTP operators strictly out-of-process (`ADR-0008`).
* **Compliance hygiene:** Tracks operator vs. server license boundaries and backup restore drills in `srx-verify`.
* **Peer alignment:** Sits beside `ClickHouse Operator` and `CloudNativePG` dossiers in Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Upgrading operator runtimes without matching CRD chart releases (`26.10.2`).
* Conflating **`MIT`** operator code with separate server-container licensing terms.
* Relying on untested backups or inline plaintext database passwords.

---

## Primary Sources

* [mariadb-operator/mariadb-operator Repository (MIT)](https://github.com/mariadb-operator/mariadb-operator)
* [MariaDB Operator Documentation](https://github.com/mariadb-operator/mariadb-operator/blob/main/docs/README.md)
* [MariaDB Operator `26.10.2` Release Notes](https://github.com/mariadb-operator/mariadb-operator/releases/tag/26.10.2)
* [MariaDB Operator `LICENSE` (MIT)](https://github.com/mariadb-operator/mariadb-operator/blob/main/LICENSE)

---

## Cross-References

* [Altinity ClickHouse Operator Dossier](../clickhouse-operator/README.md)
* [CloudNativePG Dossier](../cloudnative-pg/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
