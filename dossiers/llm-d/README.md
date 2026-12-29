# llm-d

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [llm-d/llm-d](https://github.com/llm-d/llm-d) | [www.llm-d.ai](https://www.llm-d.ai)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Python** (multi-component Kubernetes distributed LLM inference stack; `docker/`, `docs/`, `guides/`, `helpers/`, `hooks/`, `proposals/`, `release/`, `scripts/`, `COMPONENTS.md`, `THREAT-MODEL.md`, `ADOPTERS.md`, `DCO`, `MAINTAINERS.md`, `SECURITY.md`, `SECURITY-INSIGHTS.md`, `SECURITY_CONTACTS.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **llm-d** (`llm-d/llm-d`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `llm-d/llm-d` | SPDX `Apache-2.0` | release `v1.1.0` | stars `5562` | pushed `2026-12-29` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Release, helper, and deployment workflows (`release/`, `helpers/`, `scripts/`, `guides/`). |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Docs hosted at `www.llm-d.ai`; no bundled inference console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `5,562` stars, `1,028` forks, `137` open issues, and `147` open PRs on `llm-d/llm-d` (`main` branch, HEAD `829de3fca3` committed `2026-12-28`, pushed `2026-12-29`).
* **Verified releases:** Latest **`v1.1.0`** (`2026-12-07`, `192` PRs since `v1.0.0`, `44` first-time contributors), after `v1.0.0` (`2026-10-20`), `v0.10.0` (`2026-09-29`), and `v0.9.0` (`2026-08-17`).
* **Live Security Advisories (`6`, all published `2026-12-10`, HTTP 200 verified):** Includes `1` critical (`GHSA-7g8c-7633-fqhp`), `4` high (`GHSA-q67q-rhch-qvhc`, `GHSA-5xfj-g3gh-h2jh`, `GHSA-4g59-xc5f-pgj2`, `GHSA-c65p-fmgq-678h`), and `1` medium (`GHSA-7gm2-g83j-3h8h`).
* **Security governance artifacts:** Ships **`SECURITY.md`**, **`SECURITY-INSIGHTS.md`**, **`SECURITY_CONTACTS.md`**, **`THREAT-MODEL.md`**, `ADOPTERS.md`, `MAINTAINERS.md`, and `DCO`.

---

## Core Concepts and Technical Mechanisms

* **Distributed LLM inference umbrella (`COMPONENTS.md`, `proposals/`):** Coordinates router, batch gateway, scheduler, and serving components for multi-accelerator Kubernetes inference fleets.
* **Endpoint Picker & router flow control (`github.com/llm-d/llm-d-router`):** Routes inference requests with fairer per-flow queue bounds tracked by count and bytes (`v1.1.0`).
* **Explicit backpressure signaling (`Retry-After`):** Returns `Retry-After` headers on capacity rejections so saturated fleets behave predictably under load (`v1.1.0`).
* **Active-active routing progression (`v1.1.0`):** Adds initial building blocks toward active-active inference routing across clusters and replicas.
* **Batch gateway API (`github.com/llm-d/llm-d-batch-gateway`):** Handles asynchronous file and batch inference jobs; legacy `github.com/llm-d-incubation/batch-gateway` (`<= 0.2.0`) remains unpatched.
* **Critical batch auth fix (`GHSA-7g8c-7633-fqhp`, `1.1.0`):** Closed unauthenticated file and batch operations affecting `llm-d-batch-gateway` `>= 0.3.0, < 1.1.0`.
* **EPP DoS and crash fixes (`GHSA-q67q-rhch-qvhc`, `GHSA-5xfj-g3gh-h2jh`):** Patched request-header crashes, unbounded model-name metric labels, and request-body OOM kills inside `llm-d-router` (`1.1.0-rc.1`).
* **EPP SSRF scrape fix (`GHSA-7gm2-g83j-3h8h`, `1.1.0-rc.1`):** Stopped EPP metrics scrapes from following pod-chosen redirects without response-size limits.
* **CI workflow hardening (`GHSA-4g59-xc5f-pgj2`, `GHSA-c65p-fmgq-678h`):** Fixed `.github/workflows` build-approval gate bypasses and PR-head authorization checks for `/test-nightly` (`1.1.0`).
* **Operational packaging (`docker/`, `guides/`, `release/`, `helpers/`, `hooks/`, `scripts/`):** Bundles deployment guides for clusters, accelerators, and agentic workloads plus formal `THREAT-MODEL.md` documentation.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `llm-d` strictly as an optional external cluster-inference **`Interop`** target gated at **`>= v1.1.0`** (`ADR-0008`).

```mermaid
flowchart LR
    Client["Inference Client / Agent"] --> Router["llm-d-router EPP (v1.1.0+)"]
    Client --> Batch["llm-d-batch-gateway (v1.1.0+)"]
    Router -->|"Per-Flow Queue + Retry-After"| Fleet["GPU Serving Replicas"]
    Batch --> Fleet
    Sharbh["Sharbh / srx-verify (Inference Interop)"] --> Router
```

---

## Release Notes and Feature Evolution

* **`v1.1.0` (`2026-12-07`, `main` `829de3fca3`, pushed `2026-12-29`, `5,562` stars, `Apache-2.0`):** `192` PRs since `v1.0.0` (`44` first-time contributors). Deepened Day 2 operations with per-flow queue bounds (count and bytes), `Retry-After` capacity rejections, active-active routing foundations, observability improvements, agentic workload guides, and security fixes for all six `2026-12-10` advisories.
* **`v1.0.0` (`2026-10-20`):** First major GA release consolidating the `llm-d` component topology.
* **`v0.10.0` (`2026-09-29`) & `v0.9.0` (`2026-08-17`):** Pre-GA milestones affected by multiple `llm-d-router`, `batch-gateway`, and `.github/workflows` advisories patched in `v1.1.0`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Component manifests and recipes under `guides/`, `docker/`, `release/`, `helpers/`, and `COMPONENTS.md`.
* **Minimum safe version:** Enforce **`>= v1.1.0`** strictly across `llm-d-router` and `llm-d-batch-gateway`; block legacy `github.com/llm-d-incubation/batch-gateway` (`<= 0.2.0`).
* **Trust scope:** Authenticate every batch gateway file and job endpoint, constrain EPP metrics scrape targets against redirects, enforce request-body size limits, and review `THREAT-MODEL.md` and `SECURITY-INSIGHTS.md`.
* **Keybindings:** None; Kubernetes inference control plane and CLI workflows.

---

## Developer Workflow Analysis

1. **Select deployment guide:** Pick matching cluster, accelerator, or agentic workload guide inside `guides/`.
2. **Gate component versions:** Verify `llm-d-router` and `llm-d-batch-gateway` resolve to **`v1.1.0+`** with legacy `llm-d-incubation/batch-gateway` blocked.
3. **Configure flow limits:** Tune per-flow queue bounds (count and bytes) and verify `Retry-After` handling in client retry loops.
4. **Archive audit receipts:** Record deployed tags, threat-model checks, and advisory clearances inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `5,562` stars, `1,028` forks, `137` open issues, and `147` open PRs on `llm-d/llm-d` (`Apache-2.0`).
* **Community velocity:** `192` PRs and `44` first-time contributors between `v1.0.0` and `v1.1.0`.
* **TTFT / throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (multi-pod Kubernetes distributed inference stack).

---

## Security Posture, CVEs, and User Pain Points

* **Critical advisory (`GHSA-7g8c-7633-fqhp`, `2026-12-10`):** Unauthenticated file and batch operations in batch gateway API — `github.com/llm-d/llm-d-batch-gateway` `>= 0.3.0, < 1.1.0` (**patched `1.1.0`**); legacy `github.com/llm-d-incubation/batch-gateway` `>= 0.1.0-RC1, <= 0.2.0` **unpatched**.
* **High router advisories (`GHSA-q67q-rhch-qvhc`, `GHSA-5xfj-g3gh-h2jh`, `2026-12-10`):** EPP header crash plus unbounded model-name metric labels, and request-body OOM DoS in `llm-d-router` (`>= 0.9.0-rc.1, < 1.1.0-rc.1`, **patched `1.1.0-rc.1`**).
* **High CI advisories (`GHSA-4g59-xc5f-pgj2`, `GHSA-c65p-fmgq-678h`, `2026-12-10`):** Build-approval gate skip on patch files (`>= 0.9.0, < 1.1.0`) and `/test-nightly` commenter authorization from PR head (`>= 0.8.0, < 1.1.0`), both **patched `1.1.0`**.
* **Medium SSRF advisory (`GHSA-7gm2-g83j-3h8h`, `2026-12-10`):** EPP metrics scrape followed pod-chosen redirects with no response-size limit (`>= 0.9.0-rc.1, < 1.1.0-rc.1`, **patched `1.1.0-rc.1`**).
* **Transparent disclosure:** Strong security docs (`SECURITY.md`, `SECURITY-INSIGHTS.md`, `SECURITY_CONTACTS.md`, `THREAT-MODEL.md`) accompanied coordinated fixes in `v1.1.0`.

---

## Architectural Trade-offs and Limitations

* **Multi-repo velocity vs. security surface:** Splitting router, batch gateway, and umbrella guides accelerates development but widens version-skew and advisory-tracking burdens.
* **Legacy incubation risk:** Unpatched `llm-d-incubation/batch-gateway <= 0.2.0` requires explicit blocklisting during migrations.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust local-first workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `5,562` stars, `192` PRs in `v1.1.0`. | Six `2026-12-10` advisories in `< v1.1.0`. |
| `THREAT-MODEL.md` + `SECURITY-INSIGHTS.md`. | Unpatched legacy incubation batch gateway. |

| Opportunities | Threats |
| :--- | :--- |
| Fair per-flow queues + active-active routing. | Unauthenticated endpoints on old deploys. |
| Agentic & multi-accelerator guides. | CI workflow supply-chain regressions. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `llm-d` strictly as an optional external cluster-inference **`Interop`** target hard-gated at **`>= v1.1.0`** (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | llm-d (`v1.1.0`) | Stargz Snapshotter (`v0.19.1`) | Scheduler Plugins (`v0.36.8`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Python umbrella + Go routers | Go (`go 1.26.6`) | Go (`go 1.26.0`) | Pure Rust |
| Primary role | Distributed LLM inference | Lazy container image mount | Custom K8s scheduler plugins | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; dominant costs are GPU cluster infrastructure, router/batch observability ops, and staying current on rapid security releases.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Runs multi-accelerator distributed LLM inference on Kubernetes with fair per-flow queue bounds and `Retry-After` signaling.
* **SRE / operator:** Tracks `v1.1.0+` security baselines across `llm-d-router`, `llm-d-batch-gateway`, and `THREAT-MODEL.md` safeguards.
* **Developer:** Connects agentic workloads against predictable router endpoints guided by `guides/` recipes.
* **Switching costs and lock-in:** Moderate — inference serving APIs remain mostly standardized, yet router policies, queue bounds, and batch-gateway configs create migration friction; churn triggers include critical advisories like `GHSA-7g8c-7633-fqhp` or consolidating onto simpler managed inference endpoints.

---

## STRIDE Threat Model

| Category | Risk in llm-d (`v1.1.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthenticated batch gateway access | Block `< v1.1.0` (`GHSA-7g8c-7633-fqhp`) & require auth |
| **Tampering** | CI `/test-nightly` PR-head auth bypass | Enforce `.github/workflows` fixes (`v1.1.0+`) |
| **Repudiation** | Unrecorded inference routing policy changes | Store component digests & advisories in `srx-verify` |
| **Information Disclosure** | EPP redirect SSRF (`GHSA-7gm2-g83j-3h8h`) | Pin `llm-d-router >= 1.1.0-rc.1` & egress policy |
| **Denial of Service** | EPP OOM / unbounded metric label crash | Pin `>= 1.1.0-rc.1` & tune queue bounds |
| **Elevation of Privilege** | CI build-approval bypass (`GHSA-4g59-xc5f-pgj2`) | Enforce `v1.1.0+` & branch-protected workflows |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched batch gateway (`< 1.1.0`) | Critical | Medium | Unauthenticated file/batch control | Version check & audit | Upgrade to `1.1.0+`; drop incubation repo |
| EPP OOM kill on large body | High | Medium | Dropped inference routing pod | Pod OOM alert | Upgrade `llm-d-router >= 1.1.0-rc.1` |
| Metric cardinality explosion | High | Medium | Crashed/stalled EPP & scraper | Metric label alert | Upgrade `>= 1.1.0-rc.1` & bound models |
| Unbounded SSRF scrape redirect | Medium | Low | Internal endpoint probe | Egress policy log | Upgrade `>= 1.1.0-rc.1` & cap response size |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise AI platform teams operating multi-node GPU LLM inference on Kubernetes. |
| **Positioning & Messaging** | Kubernetes-native distributed LLM inference with fair routing and Day 2 observability. |
| **Distribution & Acquisition Channels** | Distributed via `llm-d/llm-d` (`5,562` stars), `www.llm-d.ai`, and `guides/`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); multi-vendor community governance (`DCO`). |
| **Sales Motion & Adoption Loop** | Fast bottom-up adoption via `192` PRs in `v1.1.0` and `ADOPTERS.md` momentum. |
| **Ecosystem, Partnerships & Moats** | Rich `guides/` across accelerators, agentic workloads, and `THREAT-MODEL.md` rigor. |
| **Retention, Expansion & Risks** | Six simultaneous Dec 2026 advisories make strict `>= v1.1.0` pinning essential. |

### Sharbh Counter-GTM Playbook

* **Local-first Rust core:** Keep GPU cluster inference routers strictly external to `srxd`.
* **Advisory-gated `Interop`:** Block `< v1.1.0` and legacy `llm-d-incubation/batch-gateway <= 0.2.0` inside `srx-verify` (`ADR-0008`).
* **Explicit `Retry-After` handling:** Respect capacity rejections cleanly inside Sharbh inference clients.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes llm-d Effective Today

* High-velocity **`Apache-2.0`** distributed LLM inference project (`5,562` stars, `1,028` forks, `v1.1.0` with `192` PRs and `44` new contributors) shipping per-flow queue bounds, `Retry-After` backpressure, active-active foundations, `THREAT-MODEL.md`, `SECURITY.md`, `SECURITY-INSIGHTS.md`, `SECURITY_CONTACTS.md`, and rapid fixes for all six `2026-12-10` advisories.

### 2. How Sharbh Outperforms or Uses It

* **Hard-gated cluster `Interop`:** Requires **`>= v1.1.0`** across router/batch components and prohibits unpatched incubation `batch-gateway <= 0.2.0` (`ADR-0008`).
* **External boundary:** Keeps Python/Kubernetes inference stacks out-of-process from Sharbh's pure-Rust workspace.
* **Peer alignment:** Complements `scheduler-plugins` and `knative-eventing` for cloud-native AI workloads.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing unauthenticated batch file APIs (`GHSA-7g8c-7633-fqhp`).
* Trusting unbounded request headers or bodies inside request routers (`GHSA-q67q-rhch-qvhc`, `GHSA-5xfj-g3gh-h2jh`).
* Reading PR-head authorization files inside privileged CI workflows (`GHSA-c65p-fmgq-678h`).

---

## Primary Sources

* [llm-d/llm-d Repository (Apache-2.0)](https://github.com/llm-d/llm-d)
* [llm-d Official Website](https://www.llm-d.ai)
* [llm-d `v1.1.0` Release Notes](https://github.com/llm-d/llm-d/releases/tag/v1.1.0)
* [`GHSA-7g8c-7633-fqhp` Critical Advisory](https://github.com/llm-d/llm-d/security/advisories/GHSA-7g8c-7633-fqhp)
* [`GHSA-q67q-rhch-qvhc` High Advisory](https://github.com/llm-d/llm-d/security/advisories/GHSA-q67q-rhch-qvhc)

---

## Cross-References

* [Kubernetes Scheduler Plugins Dossier](../scheduler-plugins/README.md)
* [Knative Eventing Dossier](../knative-eventing/README.md)
* [Stargz Snapshotter Dossier](../stargz-snapshotter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
