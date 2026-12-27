# VictoriaMetrics Operator

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [VictoriaMetrics/operator](https://github.com/VictoriaMetrics/operator)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes operator managing VictoriaMetrics clusters and agents (`api/`, `cmd/`, `config/`, `docs/`, `hack/`, `internal/`, `test/`, `codespell/`, `go.mod`, `go.sum`, `Dockerfile`, `Makefile`, `PROJECT`, `CONTRIBUTING.md`, `LICENSE`, `README.md`, `kind.yaml`, `mirrord.json`, `renovate.json`, `.golangci.yml`, `.trivyignore`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **VictoriaMetrics Operator** (`VictoriaMetrics/operator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `VictoriaMetrics/operator` | SPDX `Apache-2.0` | release `v0.76.0` | stars `607` | pushed `2026-12-25` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes monitoring operator (`cmd/`, `internal/`) deployed via `config/` manifests and external charts. |
| **TUI** | None | Headless Kubernetes metrics operator only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster observability operator; no bundled IDE extension. |
| **Web** | None | Docs live under `docs/`; no bundled web UI in operator repo. |
| **Mobile** | None | Cluster monitoring lifecycle operator only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `607` stars, `250` forks, and `66` open issues on `VictoriaMetrics/operator` (`master` branch).
* **Verified releases:** `v0.76.0` (`2026-11-27`), `v0.75.2` (`2026-10-28`), `v0.75.1` (`2026-10-21`), `v0.75.0` (`2026-09-25`), and `v0.75.0-rc1` (`2026-09-03`, pre-release), pushed `2026-12-25`.
* **Security file observation:** No root `SECURITY.md` observed on `HEAD` (`master`); root tracks `.trivyignore` and GitHub exposes a repository-level `securityPolicyUrl`.
* **Local dev configs:** Bundles `kind.yaml`, `mirrord.json`, `codespell/`, and `renovate.json`.

---

## Core Concepts and Technical Mechanisms

* **Declarative VictoriaMetrics CRDs (`api/`, `cmd/`, `internal/`, `config/`):** Reconciles VictoriaMetrics single/cluster deployments, scrape agents, and alert components on Kubernetes.
* **Monthly minor & patch cadence (`v0.76.0`, `v0.75.2`, `v0.75.1`, `v0.75.0`, `v0.75.0-rc1`):** Uses RC pre-releases ahead of monthly minor tags with active commits through `2026-12-25`.
* **Strong fork-to-star ratio (`250` forks across `607` stars):** Indicates high production adoption and contributor activity relative to star count.
* **Compact open backlog (`66` open issues):** Manageable triage queue covering CRD conversions and monitoring topologies.
* **Container scan tracking (`.trivyignore`, `Dockerfile`):** Records vulnerability scan suppressions explicitly in Git.
* **Local cluster dev loop (`kind.yaml`, `mirrord.json`, `Makefile`):** Enables fast operator testing against `kind` and mirrored cluster traffic.
* **Automated code & doc hygiene (`.golangci.yml`, `codespell/`, `renovate.json`):** Keeps Go code, spelling, and dependencies updated continuously.
* **Test harness (`test/`, `hack/`, `docs/`):** Covers operator reconciliation behavior alongside configuration guides.
* **No root `SECURITY.md` observed:** Operators check GitHub's repository security policy tab for disclosure contacts.
* **Alternative to `Prometheus Operator`:** Offers tight VictoriaMetrics lifecycle management and scrape-CRD compatibility for high-volume metrics stacks.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of Kubernetes monitoring operators and classifies **`Apache-2.0`** `VictoriaMetrics Operator` strictly as a remote cluster-observability **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CR["VM Scrape & Cluster CRDs (api/)"] --> Op["VM Operator (v0.76.0)"]
    Op --> VM["VictoriaMetrics Cluster / Agent"]
    VMPeer["VictoriaMetrics Core Engine"] --> VM
    Prom["Prometheus Operator Coexistence"] --> Op
    Sharbh["Sharbh / srx-verify (Metrics Interop)"] --> Op
```

---

## Release Notes and Feature Evolution

* **`v0.76.0` (`2026-11-27`, pushed `2026-12-25`, `607` stars, `Apache-2.0`):** Latest minor following `v0.75.2` (`2026-10-28`), `v0.75.1` (`2026-10-21`), and `v0.75.0` (`2026-09-25`).
* **Disciplined pre-1.0 velocity:** Five releases including `-rc1` gating across Q3–Q4 `2026`.
* **Fresh December commits:** Active maintenance through `2026-12-25` with `66` open issues.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/`, `kind.yaml`, `mirrord.json`, `.trivyignore`, `renovate.json`, and `go.mod`.
* **Security scope:** Scope scrape CRDs to explicit namespaces so untrusted pods cannot harvest foreign secrets, audit `.trivyignore` entries before production rollout, pin `v0.76.0` digests, and check GitHub's security policy tab because no root `SECURITY.md` is present.
* **Keybindings:** None; headless Kubernetes operator.

---

## Developer Workflow Analysis

1. **Sync `v0.76.0` CRDs and operator:** Upgrade CRDs explicitly alongside the pinned operator tag.
2. **Restrict scrape namespaces:** Limit cross-namespace scrape selectors and enforce cardinality caps.
3. **Audit `.trivyignore`:** Review suppressed container CVEs during every quarterly cluster audit.
4. **Archive receipts:** Store pinned `v0.76.0` digests and retention settings inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `607` stars, `250` forks, and `66` open issues on `VictoriaMetrics/operator` (`Apache-2.0`).
* **Scrape reload latency & TSDB RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Operator idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check the repository security policy, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **No root `SECURITY.md` observed:** Operators must verify disclosure contacts via GitHub's security policy tab.
* **Scrape secret & cardinality risks:** Overbroad scrape rules can reference unintended bearer tokens or flood storage memory.
* **Pre-1.0 CRD evolution (`v0.76.0`):** Frequent minor bumps require staging CRD upgrades before production clusters.

---

## Architectural Trade-offs and Limitations

* **VictoriaMetrics Operator vs. `Prometheus Operator`:** Purpose-built for VictoriaMetrics high-compression clusters, smaller ecosystem footprint than `Prometheus Operator` (`607` vs. `10,003` stars).
* **Dedicated operator vs. raw Helm charts:** Automates scaling, sharding, and config reloads at the cost of operator RBAC and CRD lifecycle upkeep.
* **External `Interop` vs. embedded runtime:** Sharbh keeps monitoring operators strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Active **`Apache-2.0`** VM operator (`v0.76.0`). | No root `SECURITY.md` observed on `HEAD`. |
| High `250` forks, `66` issues, RC-gated cadence. | Smaller community than `Prometheus Operator`. |

| Opportunities | Threats |
| :--- | :--- |
| Natural fit for `VictoriaMetrics` scale-out clusters. | Managed metrics SaaS absorbs operator work. |
| `kind.yaml` & `mirrord.json` speed testing. | Unchecked `.trivyignore` entries hide risk. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `VictoriaMetrics Operator` as a scoped remote metrics **`Interop`** target beside `VictoriaMetrics`, `Prometheus Operator`, and `K8up` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | VM Operator (`v0.76.0`) | Prometheus Op (`v0.96.0`) | VictoriaMetrics | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (operator) | Go (operator) | Go (TSDB) | Pure Rust (`srx-verify`) |
| Primary focus | VM cluster lifecycle | Prometheus lifecycle | High-scale TSDB | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund TSDB disk/RAM, retention storage, and CRD upgrades.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants GitOps-managed VictoriaMetrics clusters replacing manual stateful sets (`v0.76.0`).
* **SRE / operator:** Wants RC-gated monthly updates, `.trivyignore` visibility, and predictable alert/scrape reloads.
* **Developer:** Wants namespaced service metrics scraped cleanly via declarative CRDs.
* **Switching costs and lock-in:** Low for PromQL queries and dashboards, moderate for operator-specific CRD schemas.

---

## STRIDE Threat Model

| Category | Risk in VM Operator (`v0.76.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue target feeds forged metrics | Require mTLS/token auth on scrape jobs |
| **Tampering** | Broad RBAC alters VM cluster CRDs | Gate manifests behind GitOps approvals |
| **Repudiation** | Missing audit of silenced alert rules | Export alert/config audit logs externally |
| **Information Disclosure** | Scrape CR pulls foreign bearer secret | Restrict secret selectors per namespace |
| **Denial of Service** | Cardinality spike exhausts TSDB RAM | Apply series/label limits & retention caps |
| **Elevation of Privilege** | Overbroad operator SA alters cluster | Scope operator RBAC & pin `v0.76.0` digest |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| CRD/operator version skew | High | Medium | Reconcile stall | Operator log error | Sync CRDs with pinned `v0.76.0` |
| Scrape cardinality OOM | High | Medium | Blind cluster metrics | Memory/series alert | Drop noisy labels & enforce limits |
| Unaudited `.trivyignore` | Medium | Low | Missed container CVE | Periodic scan review | Patch image and drop stale ignores |
| Exposed query/insert endpoint | High | Low | Metric data leak | Ingress auth audit | Fail closed behind SSO/RBAC proxy |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SRE and platform teams running high-cardinality metrics on Kubernetes with VictoriaMetrics. |
| **Positioning & Messaging** | Markets a Kubernetes operator for VictoriaMetrics (`VictoriaMetrics/operator`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`607` stars, `250` forks) and VictoriaMetrics Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); complements VictoriaMetrics Enterprise & Cloud. |
| **Sales Motion & Adoption Loop** | Adopted naturally by teams scaling past single-node Prometheus storage limits. |
| **Ecosystem, Partnerships & Moats** | `250` forks, Prometheus-CRD compatibility, RC-gated monthly cadence. |
| **Retention, Expansion & Risks** | `Prometheus Operator` dominates default day-1 installs across new clusters. |

### Sharbh Counter-GTM Playbook

* **Zero local metrics-operator bloat:** Keep developer laptops clean of cluster TSDB operators.
* **Clean remote `Interop`:** Record pinned `v0.76.0` digests, `.trivyignore` reviews, and scrape caps in `srx-verify` (`ADR-0008`).
* **Policy transparency:** Flag absent root `SECURITY.md` explicitly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes VictoriaMetrics Operator Effective Today

* Supplies an active **`Apache-2.0`** VictoriaMetrics Kubernetes operator (`v0.76.0`, `607` stars, `250` forks, `66` issues) with `kind.yaml`, `mirrord.json`, `.trivyignore`, and RC-gated releases.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves cluster metrics operators strictly out-of-process (`ADR-0008`).
* **Governance receipts:** Tracks pinned `v0.76.0` tags, `.trivyignore` audits, and absent root `SECURITY.md` inside `srx-verify`.
* **Peer alignment:** Sits beside `VictoriaMetrics`, `Prometheus Operator`, and `K8up` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Letting multi-tenant scrape configs read cross-namespace bearer secrets.
* Leaving unreviewed `.trivyignore` exceptions in production operators.
* Running cluster TSDB operators inside local developer ADE binaries.

---

## Primary Sources

* [VictoriaMetrics/operator Repository (Apache-2.0)](https://github.com/VictoriaMetrics/operator)
* [VictoriaMetrics Operator `v0.76.0` Release Notes](https://github.com/VictoriaMetrics/operator/releases/tag/v0.76.0)
* [VictoriaMetrics Operator `LICENSE` (Apache-2.0)](https://github.com/VictoriaMetrics/operator/blob/master/LICENSE)
* [VictoriaMetrics Operator Security Policy Tab](https://github.com/VictoriaMetrics/operator/security/policy)

---

## Cross-References

* [VictoriaMetrics Dossier](../victoriametrics/README.md)
* [Prometheus Operator Dossier](../prometheus-operator/README.md)
* [K8up Dossier](../k8up/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
