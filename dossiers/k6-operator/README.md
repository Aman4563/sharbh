# k6-operator

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [grafana/k6-operator](https://github.com/grafana/k6-operator) *(alias `k6io/operator`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes operator running distributed k6 load tests (`api/`, `charts/`, `cmd/`, `config/`, `docs/`, `e2e/`, `hack/`, `internal/`, `pkg/`, `Dockerfile.controller`, `Dockerfile.runner`, `Dockerfile.starter`, `bundle.yaml`, `catalog-info.yaml`, `devspace.yaml`, `mkdocs.yml`, `CODEOWNERS`, `PROJECT`, `renovate.json`, `.golangci.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **k6-operator** (`grafana/k6-operator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `grafana/k6-operator` | SPDX `Apache-2.0` | release `v1.8.0` | stars `804` | pushed `2026-12-26` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes operator deployed via Helm (`charts/`) or `bundle.yaml`; no developer CLI bundled. |
| **TUI** | None | Headless Kubernetes load-testing operator only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster load-testing operator; no bundled IDE extension. |
| **Web** | None | Docs built via `mkdocs.yml` (`docs/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `804` stars, `218` forks, and `91` open issues on `grafana/k6-operator` (`main` branch).
* **Verified releases:** `v1.8.0` (`2026-12-10`), `v1.7.0` (`2026-10-15`), `v1.6.0` (`2026-08-18`), `v1.5.0` (`2026-06-23`), and `v1.4.0` (`2026-04-28`), pushed `2026-12-26`.
* **Verified org transfer:** Former `k6io/operator` redirects cleanly to `grafana/k6-operator`.
* **Security reporting note:** **No root `SECURITY.md` observed** (GitHub exposes `securityPolicyUrl`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Distributed load-test CRDs (`api/`, `internal/`, `pkg/`):** Orchestrates initializer, parallel runner, and starter pods to split k6 load tests across cluster nodes.
* **Three container roles (`Dockerfile.controller`, `Dockerfile.runner`, `Dockerfile.starter`):** Separates control-plane reconciliation from high-throughput load generation workers.
* **Helm & bundle packaging (`charts/`, `bundle.yaml`, `config/`):** Supports both Helm chart installs and standalone YAML operator deployment.
* **Bi-monthly post-1.0 cadence (`v1.8.0`, `v1.7.0`, `v1.6.0`, `v1.5.0`, `v1.4.0`):** Five minor releases shipped between April and December `2026`, with commits pushed `2026-12-26`.
* **Org transfer continuity (`k6io/operator`):** Clean redirect preserves older documentation links.
* **Developer & service metadata (`catalog-info.yaml`, `devspace.yaml`, `mkdocs.yml`, `PROJECT`):** Integrates Backstage-style metadata and DevSpace contributor loops.
* **End-to-end validation (`e2e/`, `hack/`):** Tests distributed runner coordination on Kubernetes.
* **Dependency & lint hygiene (`renovate.json`, `.golangci.yml`, `CODEOWNERS`):** Keeps Go builds and reviews automated.
* **Metrics integration (`grafana`, `prometheus`, `prometheus-operator`):** Exports load-test telemetry into Prometheus/Grafana observability stacks.
* **Target-abuse blast radius:** Misconfigured load-test CRDs pointing at production endpoints can induce self-inflicted outages.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `k6-operator` strictly as an optional remote load-testing **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CR["TestRun CRD & charts/"] --> Op["k6-operator Controller (v1.8.0)"]
    Op --> Run["Distributed Runner Pods"]
    Run --> Tgt["Staging / Benchmark Target"]
    Run --> Prom["prometheus / grafana Dashboards"]
    Sharbh["Sharbh / srx-verify (Load Interop)"] --> Op
```

---

## Release Notes and Feature Evolution

* **`v1.8.0` (`2026-12-10`, pushed `2026-12-26`, `804` stars, `Apache-2.0`):** Latest minor release after `v1.7.0` (`2026-10-15`), `v1.6.0` (`2026-08-18`), `v1.5.0` (`2026-06-23`), and `v1.4.0` (`2026-04-28`).
* **Clockwork two-month cadence:** Five minor bumps in eight months indicate active Grafana investment.
* **Fresh December commits:** Pushes landed on `2026-12-26`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `bundle.yaml`, `config/`, `api/`, `catalog-info.yaml`, and `devspace.yaml`.
* **Security scope:** Restrict load-test namespaces with egress NetworkPolicies to approved staging targets only, isolate runner service accounts with zero cluster secrets, pin `v1.8.0` digests across all three container images, and use GitHub `securityPolicyUrl` (no root `SECURITY.md` observed).
* **Keybindings:** None; headless Kubernetes operator.

---

## Developer Workflow Analysis

1. **Pin operator images (`v1.8.0`):** Lock controller, starter, and runner digests matching the test chart.
2. **Enforce egress allowlists:** Permit runner pods to reach strictly designated staging or benchmark URLs.
3. **Run distributed tests:** Submit `TestRun` CRDs and watch results in `grafana` / `prometheus`.
4. **Archive receipts:** Store `v1.8.0` tags and test summary artifacts inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `804` stars, `218` forks, and `91` open issues on `grafana/k6-operator` (`Apache-2.0`).
* **Max VU scaling throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (remote in-cluster Go controller and runners).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `grafana/k6-operator`.
* **No root `SECURITY.md` observed:** Relies on GitHub `securityPolicyUrl` for Grafana org disclosure instructions.
* **Arbitrary script & egress risk:** Runner pods execute JavaScript load scripts and generate high outbound traffic; unguarded namespaces risk SSRF or DDoS accidents.
* **Open backlog (`91` issues):** Moderate queue tracking distributed coordination edge cases and cloud integration requests.

---

## Architectural Trade-offs and Limitations

* **Distributed `k6-operator` vs. single-node load runners:** Scales load generation across many cluster pods cleanly (`Dockerfile.runner`, `Dockerfile.starter`), adding CRD and egress-governance overhead.
* **Go operator vs. pure Rust:** Native Grafana ecosystem runtime, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps load-testing operators strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v1.8.0`, zero CVEs. | No root `SECURITY.md` observed. |
| Clockwork bi-monthly Grafana cadence. | `91` issues; high-egress runner blast radius. |

| Opportunities | Threats |
| :--- | :--- |
| Scales k6 tests natively in Kubernetes. | Hosted load-test clouds bypass cluster ops. |
| Streams directly into `prometheus`/`grafana`. | Arbitrary script runners require sandboxing. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `k6-operator` strictly as an optional remote load-testing **`Interop`** target inside isolated egress-scoped namespaces (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | k6-operator (`v1.8.0`) | Grafana (`grafana`) | Prometheus Operator | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`AGPL-3.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Operator + runners) | Go + TypeScript | Go (Operator) | Pure Rust (`srx-verify`) |
| Primary role | Distributed load tests | Dashboards & viz | Metrics orchestration | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund runner compute, egress guardrails, and observability storage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants declarative Kubernetes-native distributed load testing (`v1.8.0`).
* **SRE / operator:** Wants egress-restricted runner pools validating capacity before traffic peaks.
* **Developer:** Wants automated performance regression runs wired straight into `grafana` dashboards.
* **Switching costs and lock-in:** Low — wraps standard portable k6 test scripts inside Kubernetes CRDs.

---

## STRIDE Threat Model

| Category | Risk in k6-operator (`v1.8.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue runner injects fake test metrics | Authenticate metrics write endpoints |
| **Tampering** | Untrusted PR alters load test script | Lock test script repos & review PRs |
| **Repudiation** | Missing audit of load test runs | Store `TestRun` & `v1.8.0` hashes in `srx-verify` |
| **Information Disclosure** | Runner accesses cluster API secrets | Use zero-privilege runner ServiceAccounts |
| **Denial of Service** | Misrouted test floods production | Enforce strict egress NetworkPolicies |
| **Elevation of Privilege** | Broad RBAC on operator controller | Scope `charts/` RBAC to test namespaces |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Test hits production endpoint | Critical | Low | Self-inflicted outage | Egress policy / alert | Delete `TestRun` & add NetworkPolicy |
| Runner pod OOM under load | Medium | Medium | Aborted benchmark run | Pod OOMKilled event | Lower VUs / raise memory limits |
| Image tag mismatch | Low | Medium | Failed starter sync | Controller error log | Pin all 3 images to `v1.8.0` |
| Uncleaned finished runner pods | Low | Medium | Cluster resource clutter | Pod count alert | Configure cleanup policy |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Performance engineering, QA, and SRE teams running distributed load tests on Kubernetes. |
| **Positioning & Messaging** | Official Kubernetes operator for running distributed k6 load tests (`grafana/k6-operator`). |
| **Distribution & Acquisition Channels** | Distributed via `grafana/k6-operator` (`804` stars), Helm `charts/`, and Grafana docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); commercially backed by Grafana Labs ecosystem. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from developers writing local k6 performance scripts. |
| **Ecosystem, Partnerships & Moats** | Bi-monthly `v1.8.0` cadence, `218` forks, tight `grafana` / `prometheus` synergy. |
| **Retention, Expansion & Risks** | Lack of root `SECURITY.md` and self-hosted runner egress ops push some teams to managed clouds. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave load operators external.
* **Isolated `Interop`:** Record `v1.8.0` pins and test artifacts inside `srx-verify` (`ADR-0008`).
* **Egress-locked runners:** Require staging-only NetworkPolicies on every load-test namespace.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes k6-operator Effective Today

* Provides an actively maintained **`Apache-2.0`** distributed Kubernetes load-testing operator (`v1.8.0`, `804` stars, `218` forks) with bi-monthly releases, Helm `charts/`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go load-testing operators strictly out-of-process (`ADR-0008`).
* **Benchmark receipts:** Tracks `v1.8.0` digests and summary artifacts inside `srx-verify`.
* **Peer alignment:** Sits beside `grafana`, `prometheus`, and `prometheus-operator` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Running arbitrary high-traffic load scripts without strict staging egress allowlists.
* Omitting a root `SECURITY.md` on active public operator repositories.
* Embedding Go load-testing operators inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [grafana/k6-operator Repository (Apache-2.0)](https://github.com/grafana/k6-operator)
* [k6-operator `v1.8.0` Release Notes](https://github.com/grafana/k6-operator/releases/tag/v1.8.0)
* [k6-operator `LICENSE` (Apache-2.0)](https://github.com/grafana/k6-operator/blob/main/LICENSE)

---

## Cross-References

* [Grafana Dossier](../grafana/README.md)
* [Prometheus Dossier](../prometheus/README.md)
* [Prometheus Operator Dossier](../prometheus-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
