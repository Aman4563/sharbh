# LeaderWorkerSet (LWS)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/lws](https://github.com/kubernetes-sigs/lws) *(`lws.sigs.k8s.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes API controller for distributed and disaggregated AI serving (`api/`, `charts/`, `client-go/`, `cmd/`, `config/`, `docs/`, `keps/`, `pkg/`, `site/`, `test/`, `go.mod`, `go.sum`, `Dockerfile`, `Makefile`, `Makefile-deps.mk`, `CONTRIBUTING.md`, `LICENSE`, `OWNERS`, `PROJECT`, `README.md`, `RELEASE.md`, `SECURITY.md`, `SECURITY_CONTACTS`, `cloudbuild.yaml`, `code-of-conduct.md`, `netlify.toml`, `.golangci-kal.yml`, `.golangci.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **LeaderWorkerSet (LWS)** (`kubernetes-sigs/lws`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/lws` | SPDX `Apache-2.0` | release `v1.1.0` | stars `926` | pushed `2026-12-26` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes API controller (`cmd/`, `pkg/`) installed via `charts/` and `config/`. |
| **TUI** | None | Headless Kubernetes AI-serving API controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster inference orchestration API; no bundled IDE extension. |
| **Web** | None | Docs hosted at `lws.sigs.k8s.io` (`site/`, `docs/`, `netlify.toml`). |
| **Mobile** | None | Cluster AI-serving API controller only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `926` stars, `226` forks, and `38` open issues on `kubernetes-sigs/lws` (`main` branch).
* **Verified releases:** `v1.1.0` (`2026-12-04`), `v1.0.0` (`2026-10-16`), `v0.11.1` (`2026-10-01`), `v0.11.0` (`2026-09-23`), and `v0.10.0` (`2026-08-11`), pushed `2026-12-26`.
* **GA milestone crossed:** Reached `v1.0.0` (`2026-10-16`) and shipped `v1.1.0` (`2026-12-04`), adding `DisaggregatedSet` alongside `LeaderWorkerSet`.
* **Governance & security hygiene:** Root ships both `SECURITY.md` and `SECURITY_CONTACTS`, plus `OWNERS`, `PROJECT`, `RELEASE.md`, and `.golangci-kal.yml`.

---

## Core Concepts and Technical Mechanisms

* **LeaderWorkerSet & DisaggregatedSet APIs (`api/`, `client-go/`, `pkg/`):** Models multi-host distributed and disaggregated AI inference serving directly as Kubernetes-native APIs.
* **GA `v1.x` stability (`v1.1.0`, `v1.0.0`):** Graduated from `v0.11.1` (`2026-10-01`) to `v1.0.0` (`2026-10-16`) and `v1.1.0` (`2026-12-04`).
* **Kubernetes Enhancement Proposals (`keps/`):** Documents API evolution transparently before code through structured proposals.
* **Typed Go client (`client-go/`):** Ships generated clients so platform controllers and `kueue` integrations remain strongly typed.
* **Helm and Kustomize packaging (`charts/`, `config/`):** Supports chart-driven and raw manifest installations cleanly.
* **API lint enforcement (`.golangci-kal.yml`, `.golangci.yaml`):** Validates Kubernetes API conventions automatically in CI (`cloudbuild.yaml`).
* **Low defect backlog (`38` open issues across `926` stars):** Tight scope around serving group semantics yields fast iteration.
* **Dedicated site and docs (`site/`, `docs/`, `netlify.toml`):** Publishes versioned reference docs at `lws.sigs.k8s.io`.
* **Dual security docs (`SECURITY.md`, `SECURITY_CONTACTS`):** Supplies both standalone disclosure guidance and Kubernetes SIG contact records.
* **Companion to `JobSet`:** Focuses on long-lived distributed serving groups while `JobSet` handles distributed batch training/HPC jobs.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of multi-node AI-serving controllers and classifies **`Apache-2.0`** `LeaderWorkerSet (LWS)` strictly as a remote cluster serving **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    API["LeaderWorkerSet / DisaggregatedSet CRDs"] --> Ctrl["LWS Controller (v1.1.0)"]
    Ctrl --> Leader["Leader Serving Pod"]
    Ctrl --> Workers["Worker Inference Pods"]
    Client["client-go/ & charts/"] --> Ctrl
    Sharbh["Sharbh / srx-verify (AI Serving Interop)"] --> Ctrl
```

---

## Release Notes and Feature Evolution

* **`v1.1.0` (`2026-12-04`, pushed `2026-12-26`, `926` stars, `Apache-2.0`):** First minor after `v1.0.0` (`2026-10-16`) and rapid pre-1.0 series (`v0.11.1`, `v0.11.0`, `v0.10.0`).
* **Fastest path to GA in cluster AI serving:** Five tagged releases inside four months from August through December `2026`.
* **Compact backlog (`38` open issues):** Focused API design keeps maintenance predictable post-`v1.0`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `config/`, `keps/`, `Makefile-deps.mk`, `RELEASE.md`, and `go.mod`.
* **Security scope:** Scope controller RBAC strictly to allowed serving namespaces, pin `v1.1.0` image digests, isolate multi-tenant GPU serving groups via network policies, and follow `SECURITY.md` plus `SECURITY_CONTACTS` for disclosures.
* **Keybindings:** None; headless Kubernetes API controller.

---

## Developer Workflow Analysis

1. **Install `v1.1.0` via `charts/`:** Deploy LWS CRDs and controller into the target GPU inference cluster.
2. **Define serving group topology:** Declare leader and worker pod templates matching multi-host model needs.
3. **Pair with admission queueing:** Coordinate gang capacity alongside `Kueue` and `k8s-device-plugin`.
4. **Archive verification receipts:** Store pinned `v1.1.0` tags, topology specs, and rollout checks in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `926` stars, `226` forks, and `38` open issues on `kubernetes-sigs/lws` (`Apache-2.0`).
* **Multi-host failover time & serving throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, `SECURITY_CONTACTS`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Multi-host failure coupling:** A single failed worker pod can force restarting the entire leader/worker serving group unless tuned properly.
* **Inter-pod network trust:** Distributed inference groups exchange tensor/KV traffic across nodes and require encrypted or isolated pod networks.
* **Fast API growth (`DisaggregatedSet`):** Rapid post-1.0 expansion requires reviewing `keps/` and `RELEASE.md` before adopting new CRD fields.

---

## Architectural Trade-offs and Limitations

* **Serving-native `LWS` vs. batch `JobSet`:** Built for persistent, rolling-updated inference replicas rather than finite training jobs (`JobSet`).
* **Standard Kubernetes API vs. proprietary inference SaaS:** Portable across clusters and clouds while leaving GPU autoscaling and model routing to platform teams.
* **External `Interop` vs. embedded runtime:** Sharbh keeps distributed serving controllers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| GA **`Apache-2.0`** serving API (`v1.1.0`, `926` stars). | Worker failures can recycle whole serving groups. |
| `SECURITY.md`, `SECURITY_CONTACTS`, `keps/`, `client-go/`. | Inter-node KV traffic needs strict network isolation. |

| Opportunities | Threats |
| :--- | :--- |
| De facto K8s primitive for disaggregated LLM serving. | Proprietary inference platforms hide orchestration ops. |
| Cleanly complements `Kueue` and `JobSet`. | Fast API additions risk version skew across clusters. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `LeaderWorkerSet (LWS)` as a remote distributed AI-serving **`Interop`** target beside `JobSet`, `Kueue`, and `k8s-device-plugin` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | LWS (`v1.1.0`) | JobSet (`v0.13.1`) | Kueue | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (controller) | Go (controller) | Go (scheduler queue) | Pure Rust (`srx-verify`) |
| Primary focus | Distributed AI serving | Distributed ML batch | Quota & gang queueing | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund multi-node GPU capacity, fast interconnect networks, and rollout testing.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized Kubernetes APIs for multi-host and disaggregated model serving (`v1.1.0`).
* **SRE / operator:** Wants GA `v1.x` stability, `SECURITY.md` reporting, and predictable rolling updates.
* **Developer:** Wants large model serving topologies declared cleanly in Git without custom init scripts.
* **Switching costs and lock-in:** Low to moderate — standard Kubernetes pod templates wrapped in an open SIG API.

---

## STRIDE Threat Model

| Category | Risk in LWS (`v1.1.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue pod joins serving group channel | Enforce strict pod selectors & network policies |
| **Tampering** | Broad RBAC alters leader/worker templates | Gate LWS manifests behind GitOps review |
| **Repudiation** | Missing audit of group restarts/rollouts | Export controller events to audit sink |
| **Information Disclosure** | Unencrypted KV/tensor flow sniffed | Isolate GPU fabrics and require mTLS |
| **Denial of Service** | Partial pod failure stalls whole model | Tune restart policies and PDBs carefully |
| **Elevation of Privilege** | Overbroad controller SA mutates cluster | Scope controller RBAC & pin `v1.1.0` digest |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Worker crash restarts group | High | Medium | Serving latency spike | Group restart alert | Fix worker fault and isolate bad node |
| CRD/controller version skew | Medium | Medium | Ignored API fields | Startup log error | Sync CRDs with pinned `v1.1.0` chart |
| Unisolated tensor network | High | Low | Cross-tenant traffic risk | Network-policy audit | Enforce strict namespace egress rules |
| Insufficient GPU gang capacity | Medium | Medium | Groups stuck pending | Kueue/pending alert | Scale GPU pool or adjust replica count |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI platform, inference engineering, and GPU-cluster SRE teams on Kubernetes. |
| **Positioning & Messaging** | Markets Kubernetes APIs for distributed and disaggregated AI serving (`lws.sigs.k8s.io`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`926` stars), Helm `charts/`, and Kubernetes SIGs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); neutral SIG standard across cloud GPU vendors. |
| **Sales Motion & Adoption Loop** | Adopted quickly for multi-host open-weights LLM serving on Kubernetes. |
| **Ecosystem, Partnerships & Moats** | GA `v1.1.0`, `DisaggregatedSet`, `keps/`, `SECURITY.md`, `client-go/`. |
| **Retention, Expansion & Risks** | Managed serverless inference APIs reduce self-managed serving demand. |

### Sharbh Counter-GTM Playbook

* **Zero local GPU-serving bloat:** Keep developer laptops clean of multi-node serving controllers.
* **Clean remote `Interop`:** Record pinned `v1.1.0` tags, network-isolation checks, and `keps/` references in `srx-verify` (`ADR-0008`).
* **Local-first clarity:** Distinguish remote cluster inference serving from local ADE inference cleanly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes LeaderWorkerSet Effective Today

* Delivers a GA **`Apache-2.0`** Kubernetes API for distributed and disaggregated AI serving (`v1.1.0`, `926` stars, `226` forks, `38` issues) with `SECURITY.md`, `SECURITY_CONTACTS`, `keps/`, `client-go/`, and `charts/`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves cluster AI-serving controllers strictly out-of-process (`ADR-0008`).
* **Topology receipts:** Tracks pinned `v1.1.0` tags, restart policies, and network boundaries inside `srx-verify`.
* **Peer alignment:** Sits beside `JobSet`, `Kueue`, and `k8s-device-plugin` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Running distributed multi-host inference traffic across unisolated pod networks.
* Allowing single-worker faults to loop entire clusters without bounded restart policies.
* Coupling local developer ADE binaries to remote multi-node serving APIs.

---

## Primary Sources

* [kubernetes-sigs/lws Repository (Apache-2.0)](https://github.com/kubernetes-sigs/lws)
* [LeaderWorkerSet Official Site](https://lws.sigs.k8s.io)
* [LWS `v1.1.0` Release Notes](https://github.com/kubernetes-sigs/lws/releases/tag/v1.1.0)
* [LWS `LICENSE` (Apache-2.0)](https://github.com/kubernetes-sigs/lws/blob/main/LICENSE)
* [LWS `SECURITY.md`](https://github.com/kubernetes-sigs/lws/blob/main/SECURITY.md)

---

## Cross-References

* [JobSet Dossier](../jobset/README.md)
* [Kueue Dossier](../kueue/README.md)
* [NVIDIA k8s-device-plugin Dossier](../k8s-device-plugin/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
