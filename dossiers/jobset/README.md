# JobSet

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/jobset](https://github.com/kubernetes-sigs/jobset) *(`jobset.sigs.k8s.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes-native API controller for distributed ML training and HPC workloads (`main.go`, `api/`, `charts/`, `client-go/`, `cmd/`, `config/`, `docs/`, `examples/`, `keps/`, `pkg/`, `sdk/`, `site/`, `test/`, `go.mod`, `go.sum`, `CHANGELOG`, `Dockerfile`, `Makefile`, `OWNERS`, `PROJECT`, `README.md`, `RELEASE.md`, `SECURITY.md`, `SECURITY_CONTACTS`, `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `CONTRIBUTING.md`, `LICENSE`, `cloudbuild.yaml`, `code-of-conduct.md`, `netlify.toml`, `.agents/`, `.coderabbit.yaml`, `.golangci-kal.yml`, `.golangci.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **JobSet** (`kubernetes-sigs/jobset`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/jobset` | SPDX `Apache-2.0` | release `v0.13.1` | stars `353` | pushed `2026-12-27` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes batch API controller (`main.go`, `cmd/`, `pkg/`) installed via `charts/` and `config/`. |
| **TUI** | None | Headless Kubernetes ML/HPC batch controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster batch orchestration API; no bundled IDE extension. |
| **Web** | None | Docs hosted at `jobset.sigs.k8s.io/` (`site/`, `docs/`, `netlify.toml`). |
| **Mobile** | None | Cluster batch training controller only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `353` stars, `153` forks, and `24` open issues on `kubernetes-sigs/jobset` (`main` branch).
* **Verified releases:** `v0.13.1` (`2026-11-18`), `v0.13.0` (`2026-10-12`), `v0.12.0` (`2026-05-08`), `v0.11.1` (`2026-03-02`), and `v0.11.0` (`2026-01-23`), pushed `2026-12-27`.
* **Multi-agent repo hygiene:** Root tracks `.agents/`, `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, and `.coderabbit.yaml`.
* **Governance & security hygiene:** Root ships both `SECURITY.md` and `SECURITY_CONTACTS`, plus `OWNERS`, `PROJECT`, `RELEASE.md`, and `CHANGELOG`.

---

## Core Concepts and Technical Mechanisms

* **Distributed JobSet API (`main.go`, `api/`, `client-go/`, `pkg/`):** Groups multiple Kubernetes Jobs into one coordinated unit for distributed ML training and HPC batch execution.
* **SDK and examples (`sdk/`, `examples/`):** Supplies programmatic helpers and runnable multi-job templates for platform teams.
* **Kubernetes Enhancement Proposals (`keps/`):** Tracks API design changes formally inside the repository before implementation.
* **Helm and Kustomize packaging (`charts/`, `config/`):** Ships charts and raw manifests aligned with `RELEASE.md` and `CHANGELOG`.
* **Active 2026 release cadence (`v0.13.1`, `v0.13.0`, `v0.12.0`, `v0.11.1`, `v0.11.0`):** Five tagged releases across `2026`, with pushes continuing through `2026-12-27`.
* **High fork-to-star ratio (`153` forks across `353` stars):** Signals dense contributor engagement relative to overall star count.
* **Small open backlog (`24` open issues):** Focused single-API scope keeps maintenance tight.
* **API lint & CI (`cloudbuild.yaml`, `.golangci-kal.yml`, `.golangci.yaml`):** Enforces Kubernetes API linter rules automatically on every PR.
* **Dual security docs (`SECURITY.md`, `SECURITY_CONTACTS`):** Provides both standalone disclosure instructions and SIG contact records.
* **Multi-agent contributor files (`.agents/`, `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`):** Standardizes guidance across automated coding assistants.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of distributed ML/HPC batch controllers and classifies **`Apache-2.0`** `JobSet` strictly as a remote cluster batch **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CR["JobSet CRD Manifest (api/)"] --> Ctrl["JobSet Controller (v0.13.1)"]
    Ctrl --> J1["Replicated Job Group A"]
    Ctrl --> J2["Replicated Job Group B"]
    Queue["Kueue / Volcano Schedulers"] --> Ctrl
    Sharbh["Sharbh / srx-verify (Batch Interop)"] --> Ctrl
```

---

## Release Notes and Feature Evolution

* **`v0.13.1` (`2026-11-18`, pushed `2026-12-27`, `353` stars, `Apache-2.0`):** Latest patch after `v0.13.0` (`2026-10-12`), `v0.12.0` (`2026-05-08`), `v0.11.1` (`2026-03-02`), and `v0.11.0` (`2026-01-23`).
* **Active pre-1.0 progression:** Steady quarterly minors advancing toward GA API stability.
* **Very active commit stream:** Pushed `2026-12-27` with only `24` open issues.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `config/`, `sdk/`, `keps/`, `CHANGELOG`, and `go.mod`.
* **Security scope:** Scope controller RBAC strictly to allowed batch namespaces, pin `v0.13.1` image digests, enforce quota limits alongside `Kueue` or `Volcano` so large jobs cannot exhaust cluster GPUs, and follow `SECURITY.md` plus `SECURITY_CONTACTS` for disclosures.
* **Keybindings:** None; headless Kubernetes batch API controller.

---

## Developer Workflow Analysis

1. **Install `v0.13.1` via `charts/`:** Deploy JobSet CRDs and controller into the target training/HPC cluster.
2. **Author coordinated job specs:** Start from `examples/` or `sdk/` templates matching replicated worker groups.
3. **Gate capacity with queueing:** Pair `JobSet` submissions with `Kueue` or `Volcano` admission queues.
4. **Archive verification receipts:** Store pinned `v0.13.1` tags, quota policies, and job completion logs in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `353` stars, `153` forks, and `24` open issues on `kubernetes-sigs/jobset` (`Apache-2.0`).
* **Job startup coordination & restart overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, `SECURITY_CONTACTS`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **GPU quota exhaustion risk:** Uncapped `JobSet` submissions can starve shared training clusters without `Kueue` quotas.
* **Pre-1.0 API changes:** Minor bumps (`v0.12` to `v0.13`) require checking `CHANGELOG` and `keps/` before cluster upgrades.
* **Inter-job network exposure:** Multi-job training traffic needs isolated pod networks to protect model weights and gradients.

---

## Architectural Trade-offs and Limitations

* **Batch `JobSet` vs. serving `LWS`:** Designed for finite ML training and HPC runs rather than long-lived inference serving groups (`LWS`).
* **Pre-1.0 Kubernetes primitive vs. full ML platform:** Composable building block requiring `Kueue`, `Volcano`, or higher-level operators for end-to-end UX.
* **External `Interop` vs. embedded runtime:** Sharbh keeps distributed batch controllers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Native **`Apache-2.0`** K8s batch API (`v0.13.1`, `353` stars). | Still pre-`1.0` (`v0.13.x`) with smaller star base. |
| High fork ratio (`153`), `24` issues, `SECURITY.md`, `sdk/`. | Requires `Kueue`/`Volcano` for full quota fairness. |

| Opportunities | Threats |
| :--- | :--- |
| Emerging base layer for `Kubeflow Trainer` & HPC. | Higher-level frameworks hide raw JobSet specs. |
| Clean `.agents/` and `keps/` contributor workflow. | Uncapped batch jobs risk costly GPU burn. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `JobSet` as a remote distributed ML/HPC batch **`Interop`** target beside `LWS`, `Kueue`, and `Volcano` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | JobSet (`v0.13.1`) | LWS (`v1.1.0`) | Volcano | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (controller) | Go (controller) | Go (scheduler) | Pure Rust (`srx-verify`) |
| Primary focus | ML/HPC batch groups | Distributed AI serving | Batch scheduling | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund GPU/HPC compute, checkpoint storage, and queue governance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants composable Kubernetes-native batch APIs for multi-group ML training (`v0.13.1`).
* **SRE / operator:** Wants tight issue volume (`24`), `SECURITY.md`, and predictable upgrade notes (`CHANGELOG`).
* **Developer:** Wants reproducible distributed training specs generated via `sdk/` or `examples/`.
* **Switching costs and lock-in:** Low — wraps standard Kubernetes Jobs cleanly with open SIG specifications.

---

## STRIDE Threat Model

| Category | Risk in JobSet (`v0.13.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue worker mimics peer job DNS | Enforce strict namespace/network policies |
| **Tampering** | Broad RBAC edits JobSet templates | Gate manifests behind GitOps approvals |
| **Repudiation** | Missing record of failed/restarted runs | Export batch job events to audit sink |
| **Information Disclosure** | Gradient traffic sniffed across nodes | Isolate training fabric with encryption |
| **Denial of Service** | Runaway JobSet consumes cluster GPUs | Enforce `Kueue`/`Volcano` admission quotas |
| **Elevation of Privilege** | Overbroad controller SA mutates cluster | Scope controller RBAC & pin `v0.13.1` digest |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unbounded GPU spend | High | Medium | Budget/quota exhaustion | Queue/GPU usage alert | Enforce hard `Kueue` quota caps |
| Single-job crash loops set | Medium | Medium | Stalled training run | Restart count alert | Bound retries and checkpoint frequently |
| Pre-1.0 CRD upgrade break | Medium | Low | Rejected submissions | CI schema check | Align CRDs with pinned `v0.13.1` |
| Unisolated training traffic | High | Low | Model weight exposure | Network-policy audit | Restrict inter-job pod egress |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML platform, HPC, and research infrastructure teams running batch training on Kubernetes. |
| **Positioning & Messaging** | Markets a Kubernetes-native API for distributed ML training and HPC workloads (`jobset.sigs.k8s.io`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`353` stars, `153` forks), Helm `charts/`, and Kubernetes SIGs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); neutral building block across cloud GPU vendors. |
| **Sales Motion & Adoption Loop** | Adopted indirectly through `Kubeflow`, `Kueue`, and HPC reference architectures. |
| **Ecosystem, Partnerships & Moats** | High fork ratio (`153` forks), `sdk/`, `keps/`, `.agents/`, `SECURITY.md`. |
| **Retention, Expansion & Risks** | Pre-1.0 status and managed ML training SaaS slow direct standalone adoption. |

### Sharbh Counter-GTM Playbook

* **Zero local batch-controller bloat:** Keep developer laptops clean of HPC/ML training controllers.
* **Clean remote `Interop`:** Record pinned `v0.13.1` tags, quota policies, and `keps/` notes in `srx-verify` (`ADR-0008`).
* **Cost-safety first:** Mandate explicit admission quotas before submitting multi-job GPU runs.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes JobSet Effective Today

* Provides a clean **`Apache-2.0`** Kubernetes batch API (`v0.13.1`, `353` stars, `153` forks, `24` issues) with `sdk/`, `keps/`, `SECURITY.md`, `SECURITY_CONTACTS`, and active `2026-12-27` commits.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves distributed batch controllers strictly out-of-process (`ADR-0008`).
* **Cost & policy receipts:** Tracks pinned `v0.13.1` tags, admission quotas, and network rules inside `srx-verify`.
* **Peer alignment:** Sits beside `LWS`, `Kueue`, and `Volcano` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Submitting uncapped distributed GPU jobs without hard admission quotas.
* Running multi-job training communication across unisolated shared pod networks.
* Coupling local developer ADE binaries to cluster batch controllers.

---

## Primary Sources

* [kubernetes-sigs/jobset Repository (Apache-2.0)](https://github.com/kubernetes-sigs/jobset)
* [JobSet Official Site](https://jobset.sigs.k8s.io/)
* [JobSet `v0.13.1` Release Notes](https://github.com/kubernetes-sigs/jobset/releases/tag/v0.13.1)
* [JobSet `LICENSE` (Apache-2.0)](https://github.com/kubernetes-sigs/jobset/blob/main/LICENSE)
* [JobSet `SECURITY.md`](https://github.com/kubernetes-sigs/jobset/blob/main/SECURITY.md)

---

## Cross-References

* [LeaderWorkerSet (LWS) Dossier](../lws/README.md)
* [Kueue Dossier](../kueue/README.md)
* [Volcano Dossier](../volcano/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
