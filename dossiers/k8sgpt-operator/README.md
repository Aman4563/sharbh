# K8sGPT Operator

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [k8sgpt-ai/k8sgpt-operator](https://github.com/k8sgpt-ai/k8sgpt-operator) *(`k8sgpt.ai`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes operator wrapping `k8sgpt` diagnostics (`api/`, `chart/`, `cmd/`, `config/`, `grafana/`, `hack/`, `images/`, `internal/`, `pkg/`, `test/`, `index.yaml`, `AUTO_REMEDIATION.md`, `SECURITY.md`, `release-please-config.json`, `renovate.json`, `.iac-guard-v`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **K8sGPT Operator** (`k8sgpt-ai/k8sgpt-operator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `k8sgpt-ai/k8sgpt-operator` | SPDX `Apache-2.0` | release `v0.2.29` | stars `495` | pushed `2026-12-27` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster operator deployed via Helm (`chart/`, `index.yaml`); CLI lives in sibling `k8sgpt`. |
| **TUI** | None | Headless Kubernetes controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster operator; no bundled IDE extension. |
| **Web** | Partial | Ships Grafana dashboard definitions (`grafana/`); docs live at `k8sgpt.ai`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `495` stars, `156` forks, and `12` open issues on `k8sgpt-ai/k8sgpt-operator` (`main` branch).
* **Verified releases:** `v0.2.29` (`2026-08-13`), `v0.2.28` (`2026-08-13`), `v0.2.27` (`2026-03-28`), `v0.2.26` (`2026-03-20`), and `v0.2.25` (`2026-01-28`), pushed `2026-12-27` (~4.5-month tag gap since `v0.2.29`).
* **Automation & guardrails:** Tracks `release-please-config.json`, `renovate.json`, `.iac-guard-v`, and root `AUTO_REMEDIATION.md`.
* **Security hygiene:** Root publishes `SECURITY.md`; no published GitHub Security Advisories as of `2026-12-28`.

---

## Core Concepts and Technical Mechanisms

* **Declarative cluster diagnostics (`api/`, `internal/`, `pkg/`):** Reconciles custom resources that schedule continuous `k8sgpt` scans inside Kubernetes namespaces.
* **Helm chart distribution (`chart/`, `index.yaml`):** Packages CRDs, RBAC roles, and controller manifests for cluster installation.
* **Auto-remediation workflow (`AUTO_REMEDIATION.md`):** Documents opt-in automated cluster fix flows that raise mutation blast-radius risks when left enabled unreviewed.
* **Observability output (`grafana/`):** Exposes diagnostic metrics and pre-built Grafana dashboards for ongoing cluster health tracking.
* **Controller entrypoint & manifests (`cmd/`, `config/`):** Standard Go operator scaffold with Kubernetes deployment overlays.
* **Release automation (`release-please-config.json`, `renovate.json`):** Automates version bumps and dependency pull requests.
* **IaC policy marker (`.iac-guard-v`):** Tracks infrastructure-as-code guard configuration inside the repository root.
* **Tag-gap signal (`v0.2.29`, pushed `2026-12-27`):** Four and a half months elapsed between `v0.2.29` (`2026-08-13`) and ongoing December commits.
* **Compact issue queue (`12` open issues across `495` stars):** Low open issue volume alongside active forks (`156`).
* **Complements sibling `k8sgpt` CLI:** Runs continuous in-cluster reconciliation where `k8sgpt` executes on-demand local scans.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `K8sGPT Operator` strictly as an optional remote diagnostic **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CR["K8sGPT CRD & Helm chart/"] --> Op["k8sgpt-operator (v0.2.29)"]
    Op --> K8s["Cluster Workloads & Events"]
    Op --> LLM["Configured AI Backend"]
    Op --> Graf["grafana/ Dashboards"]
    Peers["k8sgpt CLI"] --> K8s
    Sharbh["Sharbh / srx-verify (Diag Interop)"] --> Op
```

---

## Release Notes and Feature Evolution

* **`v0.2.29` (`2026-08-13`, pushed `2026-12-27`, `495` stars, `Apache-2.0`):** Latest patch after `v0.2.28` (`2026-08-13`), `v0.2.27` (`2026-03-28`), `v0.2.26` (`2026-03-20`), and `v0.2.25` (`2026-01-28`).
* **Tag cadence note:** Commits continued through `2026-12-27`, leaving an approximate 4.5-month gap since `v0.2.29`.
* **Pre-1.0 operator:** Remains on `v0.2.x`, so CRD fields and remediation toggles warrant version pinning.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `chart/`, `config/`, `api/`, `grafana/`, `AUTO_REMEDIATION.md`, and `release-please-config.json`.
* **Security scope:** Keep `AUTO_REMEDIATION.md` workflows disabled by default until human-approved, redact secrets before outbound AI backend calls, pin `v0.2.29` chart digests, scope RBAC to target namespaces, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless Kubernetes operator.

---

## Developer Workflow Analysis

1. **Install pinned chart (`v0.2.29`):** Deploy `chart/` with read-only diagnostic RBAC and verified container digests.
2. **Review outbound AI policy:** Confirm which cluster event fields leave the cluster for configured inference backends.
3. **Inspect Grafana & CR results:** Triage findings alongside local `k8sgpt` runs before changing workloads.
4. **Archive receipts:** Store chart digests and `v0.2.29` tags inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `495` stars, `156` forks, and `12` open issues on `k8sgpt-ai/k8sgpt-operator` (`Apache-2.0`).
* **Reconciliation latency & token cost:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (remote in-cluster Go controller).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `k8sgpt-ai/k8sgpt-operator`; follow `SECURITY.md` for private reporting.
* **Outbound data-egress risk:** Sending raw pod logs or manifests to external AI endpoints risks leaking credentials unless anonymized.
* **Auto-remediation blast radius (`AUTO_REMEDIATION.md`):** Automated cluster edits without dry-run gates can trigger cascading restarts.
* **Release tag lag:** Approximately 4.5 months since `v0.2.29` (`2026-08-13`) despite commits pushed `2026-12-27`.

---

## Architectural Trade-offs and Limitations

* **In-cluster `k8sgpt-operator` vs. CLI `k8sgpt`:** Enables continuous CRD-driven monitoring and `grafana/` dashboards, yet adds standing RBAC and credential-egress surface.
* **Go operator vs. pure Rust:** Idiomatic for controller-runtime stacks, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps remote AI operators strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`** Helm-packaged operator (`v0.2.29`). | ~4.5-month tag gap since `2026-08-13`. |
| `SECURITY.md`, `grafana/`, `12` open issues. | Outbound AI egress & auto-remediation risk. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs continuous scans with `k8sgpt` CLI. | Native deterministic checks beat noisy LLM alerts. |
| Supports local private inference backends. | Pre-1.0 `v0.2.x` churn slows enterprise rollouts. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `K8sGPT Operator` strictly as an optional remote diagnostic **`Interop`** target with auto-remediation disabled (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | k8sgpt-operator (`v0.2.29`) | k8sgpt CLI | Manual `kubectl` Triage | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Operator) | Go (CLI) | Go (CLI) | Pure Rust (`srx-verify`) |
| Execution model | In-cluster CRD loop | On-demand CLI | On-demand CLI | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund cluster compute, inference API or local-model costs, and egress governance.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants continuous CRD-backed cluster diagnostics exported to `grafana/` dashboards (`v0.2.29`).
* **SRE / operator:** Wants summarized failure hints without granting unreviewed auto-remediation mutations.
* **Developer:** Wants readable staging-cluster failure explanations alongside `k8sgpt` CLI checks.
* **Switching costs and lock-in:** Low — custom resources wrap standard Kubernetes API objects and removable Helm charts.

---

## STRIDE Threat Model

| Category | Risk in k8sgpt-operator (`v0.2.29`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue AI backend returns forged advice | Pin TLS endpoints & verify human review |
| **Tampering** | `AUTO_REMEDIATION.md` mutates healthy pods | Disable auto-remediation in production |
| **Repudiation** | Missing audit of AI-driven actions | Log operator version & edits in `srx-verify` |
| **Information Disclosure** | Secret leaks inside outbound prompts | Anonymize payloads & prefer local models |
| **Denial of Service** | Unbounded scans spike API & token spend | Set scan intervals and namespace scopes |
| **Elevation of Privilege** | Over-scoped write RBAC for remediation | Grant read-only cluster roles by default |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unreviewed auto-remediation | High | Low | Broken workload specs | GitOps drift alert | Revert manifest & disable flag |
| Sensitive log egress to AI | High | Medium | Secret exposure | Egress proxy alert | Rotate secrets & enable redaction |
| Tag lag stalls bug fixes | Medium | Medium | Unpatched `v0.2.29` | Release check in CI | Pin reviewed commit or hold rollout |
| Noisy diagnostic loop | Low | Medium | Alert fatigue & cost | Token/API metric spike | Tighten filters and scan interval |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform and SRE teams adopting AI-assisted Kubernetes troubleshooting on top of `k8sgpt`. |
| **Positioning & Messaging** | Markets continuous in-cluster Kubernetes diagnostics powered by `k8sgpt` (`k8sgpt.ai`). |
| **Distribution & Acquisition Channels** | Distributed via `k8sgpt-ai/k8sgpt-operator` (`495` stars), Helm `chart/` (`index.yaml`), and `k8sgpt.ai`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); users supply inference backends. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from developers trying `k8sgpt` CLI locally. |
| **Ecosystem, Partnerships & Moats** | Helm packaging, `grafana/` dashboards, `AUTO_REMEDIATION.md`, `SECURITY.md`. |
| **Retention, Expansion & Risks** | ~4.5-month tag lag and AI hallucination/egress concerns temper enterprise trust. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave `k8sgpt-operator` external.
* **Human-gated `Interop`:** Record chart digests and `v0.2.29` tags inside `srx-verify` (`ADR-0008`).
* **Read-only posture:** Block unattended `AUTO_REMEDIATION.md` edits on production clusters.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes K8sGPT Operator Effective Today

* Provides an **`Apache-2.0`** Helm-packaged Kubernetes diagnostic operator (`v0.2.29`, `495` stars, `156` forks, `12` issues) with `SECURITY.md`, `grafana/` dashboards, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps in-cluster AI operators strictly out-of-process (`ADR-0008`).
* **Chart & digest receipts:** Tracks Helm chart versions and `v0.2.29` tags inside `srx-verify`.
* **Peer alignment:** Sits beside the `k8sgpt` CLI dossier.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Enabling unattended cluster mutation from LLM outputs (`AUTO_REMEDIATION.md`).
* Transmitting unredacted pod events or secrets to external inference APIs.
* Embedding Go controller-runtime operators inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [k8sgpt-ai/k8sgpt-operator Repository (Apache-2.0)](https://github.com/k8sgpt-ai/k8sgpt-operator)
* [K8sGPT Website](https://k8sgpt.ai)
* [k8sgpt-operator `v0.2.29` Release Notes](https://github.com/k8sgpt-ai/k8sgpt-operator/releases/tag/v0.2.29)
* [k8sgpt-operator `AUTO_REMEDIATION.md`](https://github.com/k8sgpt-ai/k8sgpt-operator/blob/main/AUTO_REMEDIATION.md)
* [k8sgpt-operator `SECURITY.md`](https://github.com/k8sgpt-ai/k8sgpt-operator/blob/main/SECURITY.md)

---

## Cross-References

* [k8sgpt Dossier](../k8sgpt/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
