# NATS NACK Controller

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [nats-io/nack](https://github.com/nats-io/nack)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes controller for NATS JetStream and Accounts (`cmd/`, `controllers/`, `deploy/`, `docs/`, `examples/`, `internal/`, `pkg/`, `tests/`, `cicd/`, `CLAUDE.md`, `dependencies.md`, `docker-bake.hcl`, `kuttl-test.yaml`, `.goreleaser.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **NATS NACK Controller** (`nats-io/nack`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `nats-io/nack` | SPDX `Apache-2.0` | release `v0.25.0` | stars `265` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes controller (`cmd/`, `controllers/`); deployed via `deploy/` or `helm`. |
| **TUI** | None | Headless Kubernetes JetStream controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster messaging controller; no bundled IDE extension. |
| **Web** | None | Docs maintained under `docs/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `265` stars, `91` forks, and `49` open issues on `nats-io/nack` (`main` branch).
* **Verified releases:** `v0.25.0` (`2026-10-21`), `v0.24.0` (`2026-08-18`), `v0.23.0` (`2026-05-12`), `v0.22.4` (`2026-03-31`), and `v0.22.3` (`2026-02-20`), pushed `2026-12-28`.
* **Build & test hygiene:** Ships `kuttl-test.yaml`, `docker-bake.hcl`, `dependencies.md`, `CLAUDE.md`, `.goreleaser.yml`, `cicd/`, `deploy/`, `examples/`, and `tests/`.
* **Security reporting note:** **No root `SECURITY.md` observed and `securityPolicyUrl: null`**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Declarative JetStream & Account CRDs (`controllers/`, `pkg/`, `internal/`):** Reconciles Kubernetes custom resources into NATS JetStream streams, consumers, key-value buckets, and accounts.
* **Entrypoint & manifest packaging (`cmd/`, `deploy/`, `examples/`):** Deploys cleanly through `helm` charts and `argocd` GitOps workflows.
* **Declarative E2E testing (`kuttl-test.yaml`, `tests/`):** Validates reconciliation and state drift against live cluster fixtures using KUTTL.
* **Container & release automation (`docker-bake.hcl`, `.goreleaser.yml`, `cicd/`):** Produces multi-arch static Go binaries and container images.
* **Active pre-1.0 cadence (`v0.25.0`, `v0.24.0`, `v0.23.0`, `v0.22.4`, `v0.22.3`):** Five releases shipped across eight months through October `2026`, with commits pushed `2026-12-28`.
* **Dependency documentation (`dependencies.md`, `CLAUDE.md`):** Tracks upstream NATS Go client metadata and repository conventions.
* **Moderate backlog (`49` open issues across `265` stars):** Focused on JetStream feature parity and deletion semantics.
* **Missing repo-local security pointer:** No root `SECURITY.md` observed and `securityPolicyUrl: null`.
* **Stream deletion blast radius:** Misconfigured `preventDelete` flags or GitOps prunes in `argocd` can destroy persistent JetStream streams unexpectedly.
* **Complements `helm`, `argocd`, & `prometheus-operator`:** Sits cleanly inside GitOps-managed messaging platforms monitored by Prometheus.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `NATS NACK Controller` strictly as an optional remote messaging **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Git["GitOps Repo (helm / argocd)"] --> CR["JetStream & Account CRDs"]
    CR --> Nack["nack Controller (v0.25.0)"]
    Nack --> NATS["NATS JetStream Cluster"]
    Prom["prometheus-operator"] --> NATS
    Sharbh["Sharbh / srx-verify (NATS Interop)"] --> Nack
```

---

## Release Notes and Feature Evolution

* **`v0.25.0` (`2026-10-21`, pushed `2026-12-28`, `265` stars, `Apache-2.0`):** Latest minor release after `v0.24.0` (`2026-08-18`), `v0.23.0` (`2026-05-12`), `v0.22.4` (`2026-03-31`), and `v0.22.3` (`2026-02-20`).
* **Consistent bi-monthly pace:** Tracks evolving NATS JetStream capabilities reliably.
* **Same-day December activity:** Pushes landed on `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/`, `examples/`, `docs/`, `kuttl-test.yaml`, and JetStream CRD specs.
* **Security scope:** Protect NATS admin credentials mounted in the controller with TLS and scoped JWT/NKey permissions, enable `preventDelete` guards on critical production streams, pin `v0.25.0` image digests, and note **no root `SECURITY.md` and `securityPolicyUrl: null`**.
* **Keybindings:** None; headless Kubernetes controller.

---

## Developer Workflow Analysis

1. **Pin controller digest (`v0.25.0`):** Verify container image digests matching the target NATS server version.
2. **Protect critical streams:** Set `preventDelete` flags explicitly before wiring `argocd` sync pruning.
3. **Validate with KUTTL (`kuttl-test.yaml`):** Test CRD updates and consumer config changes in staging first.
4. **Archive receipts:** Store `v0.25.0` pins and CRD digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `265` stars, `91` forks, and `49` open issues on `nats-io/nack` (`Apache-2.0`).
* **Reconciliation latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (remote in-cluster Go controller).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `nats-io/nack`.
* **No root `SECURITY.md` and `securityPolicyUrl: null`:** Missing repo-level disclosure pointer; escalate via parent `nats-io` org guidance.
* **Admin credential concentration:** Holds credentials able to create, alter, or delete NATS streams and accounts across the connected cluster.
* **Accidental data loss:** Unprotected CR deletions via GitOps syncs can purge live JetStream message data.

---

## Architectural Trade-offs and Limitations

* **Declarative `nack` vs. imperative NATS CLI:** Brings GitOps drift control and CRD versioning to JetStream, adding standing controller credentials and pre-1.0 CRD maintenance (`v0.25.0`).
* **Go controller vs. pure Rust:** Native `nats-io` runtime, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps messaging controllers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v0.25.0`, zero CVEs. | No root `SECURITY.md` & `securityPolicyUrl: null`. |
| `kuttl-test.yaml`, bi-monthly cadence. | Small `265`-star audience; holds admin NATS creds. |

| Opportunities | Threats |
| :--- | :--- |
| Unifies JetStream ops with `helm` & `argocd`. | Imperative CLI suffices for small setups. |
| Active pushes through `2026-12-28`. | Pre-1.0 churn (`v0.25.x`) requires test gates. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `NATS NACK Controller` strictly as an optional remote messaging **`Interop`** target with `preventDelete` guards enabled (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | nack (`v0.25.0`) | Helm (`helm`) | Argo CD (`argocd`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Controller) | Go (CLI) | Go + Web UI | Pure Rust (`srx-verify`) |
| Primary role | JetStream CRDs | Chart packaging | GitOps CD | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund NATS auth rotation, backup hygiene, and CRD upgrade tests.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants declarative JetStream streams and accounts managed cleanly through GitOps (`v0.25.0`).
* **SRE / operator:** Wants `preventDelete` safeguards and TLS-encrypted controller links protecting persistent streams.
* **Developer:** Declares app stream/consumer manifests beside Kubernetes service YAML without manual CLI calls.
* **Switching costs and lock-in:** Low — underlying JetStream resources stay standard NATS server objects.

---

## STRIDE Threat Model

| Category | Risk in nack (`v0.25.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue broker mimics NATS server | Enforce mutual TLS on controller connections |
| **Tampering** | Unauthorized CRD alters retention | Gate stream CRDs behind GitOps PR review |
| **Repudiation** | Missing audit of stream deletions | Log CRD digests & `v0.25.0` in `srx-verify` |
| **Information Disclosure** | Admin NKey/creds leaked from pod | Mount scoped secrets read-only per account |
| **Denial of Service** | Unbounded stream sizes fill disk | Set explicit retention/max-bytes limits |
| **Elevation of Privilege** | Broad controller RBAC across ns | Limit watch scope to approved namespaces |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Accidental stream delete | Critical | Low | Permanent message loss | GitOps diff & alert | Restore backup & set `preventDelete` |
| NATS server version skew | Medium | Medium | Failed CRD reconcile | Controller error logs | Align `v0.25.0` with server release |
| Expired controller creds | High | Low | Frozen stream updates | Auth failure alert | Rotate TLS/JWT secret cleanly |
| Missing `SECURITY.md` | Low | Medium | Delayed vuln contact | Policy audit | Escalate via `nats-io` org |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and SREs running NATS JetStream on Kubernetes with GitOps. |
| **Positioning & Messaging** | Official Kubernetes controller managing NATS JetStream streams, consumers, and accounts. |
| **Distribution & Acquisition Channels** | Distributed via `nats-io/nack` (`265` stars), `deploy/`, and official NATS Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF NATS ecosystem project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from teams deploying NATS clusters inside Kubernetes. |
| **Ecosystem, Partnerships & Moats** | `kuttl-test.yaml`, `docker-bake.hcl`, active `v0.25.x` cadence, zero advisories. |
| **Retention, Expansion & Risks** | Small standalone visibility (`265` stars) and missing repo-level `SECURITY.md`. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave messaging controllers external.
* **Safe-delete `Interop`:** Record `v0.25.0` pins and stream specs inside `srx-verify` (`ADR-0008`).
* **Scoped credentials:** Require TLS and namespace-scoped RBAC on every NATS controller.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes NATS NACK Controller Effective Today

* Provides the official **`Apache-2.0`** CNCF NATS Kubernetes controller (`v0.25.0`, `265` stars, `91` forks, `49` issues) with `kuttl-test.yaml`, `docker-bake.hcl`, active December `2026` commits, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go messaging controllers strictly out-of-process (`ADR-0008`).
* **CRD receipts:** Tracks `v0.25.0` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `helm`, `argocd`, and `prometheus-operator` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Allowing GitOps prunes to delete persistent message streams without `preventDelete` guards.
* Omitting a root `SECURITY.md` or `securityPolicyUrl` on credential-holding controllers.
* Embedding Go messaging controllers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [nats-io/nack Repository (Apache-2.0)](https://github.com/nats-io/nack)
* [nack `v0.25.0` Release Notes](https://github.com/nats-io/nack/releases/tag/v0.25.0)
* [nack `LICENSE` (Apache-2.0)](https://github.com/nats-io/nack/blob/main/LICENSE)

---

## Cross-References

* [Helm Dossier](../helm/README.md)
* [Argo CD Dossier](../argocd/README.md)
* [Prometheus Operator Dossier](../prometheus-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
