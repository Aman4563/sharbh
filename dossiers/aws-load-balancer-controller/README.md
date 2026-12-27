# AWS Load Balancer Controller

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/aws-load-balancer-controller](https://github.com/kubernetes-sigs/aws-load-balancer-controller) *(`kubernetes-sigs.github.io/aws-load-balancer-controller`, alias `kubernetes-sigs/aws-alb-ingress-controller`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes controller managing AWS Elastic Load Balancers (`main.go`, `apis/`, `cmd/`, `controllers/`, `webhooks/`, `pkg/`, `config/`, `conformance/`, `helm/`, `docs/`, `mocks/`, `scripts/`, `test/`, `go.mod`, `go.sum`, `Makefile`, `Dockerfile`, `.ko.yaml`, `.go-version`, `crd-ref-docs.yaml`, `mkdocs.yml`, `version.txt`, `version-stable.txt`, `CONTRIBUTING.md`, `LICENSE`, `OWNERS`, `PROJECT`, `README.md`, `SECURITY_CONTACTS`, `code-of-conduct.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **AWS Load Balancer Controller** (`kubernetes-sigs/aws-load-balancer-controller`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/aws-load-balancer-controller` | SPDX `Apache-2.0` | release `v3.8.0` | stars `4,350` | pushed `2026-12-22` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes controller and admission webhook (`main.go`, `cmd/`, `webhooks/`) installed via `helm/` and `config/`. |
| **TUI** | None | Headless cloud load-balancer controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster ingress/LB controller; no bundled IDE extension. |
| **Web** | None | Docs hosted at `kubernetes-sigs.github.io/aws-load-balancer-controller/` (`docs/`, `mkdocs.yml`). |
| **Mobile** | None | Cluster ingress controller only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `4,350` stars, `1,682` forks, and `70` open issues on `kubernetes-sigs/aws-load-balancer-controller` (`main` branch).
* **Verified releases:** `v3.8.0` (`2026-12-14`), `v3.7.1` (`2026-12-01`), `v3.7.0` (`2026-11-24`), `v3.6.3` (`2026-11-13`), and `v3.6.2` (`2026-10-25`), pushed `2026-12-22`.
* **Verified rename:** Former `kubernetes-sigs/aws-alb-ingress-controller` redirects cleanly to `kubernetes-sigs/aws-load-balancer-controller`.
* **Security file observation:** Root tracks `SECURITY_CONTACTS` and `OWNERS` (no root `SECURITY.md` observed on `HEAD`, while GitHub exposes `securityPolicyUrl`).

---

## Core Concepts and Technical Mechanisms

* **Kubernetes LB reconciliation (`main.go`, `apis/`, `controllers/`, `pkg/`):** Translates Kubernetes ingress and service objects into AWS Elastic Load Balancer resources automatically.
* **Admission webhooks (`webhooks/`):** Validates and mutates load-balancer manifests before cluster persistence.
* **Helm and Kustomize packaging (`helm/`, `config/`):** Ships charts and raw manifests with version tracking in `version.txt` and `version-stable.txt`.
* **Conformance testing (`conformance/`, `test/`, `mocks/`):** Verifies controller behavior with mocked cloud APIs and conformance suites.
* **Container builds (`Dockerfile`, `.ko.yaml`, `.go-version`):** Supports both Docker and `ko` image builds pinned to explicit Go versions.
* **Rapid release cadence (`v3.8.0`, `v3.7.1`, `v3.7.0`, `v3.6.3`, `v3.6.2`):** Five releases shipped within two months between October and December `2026`.
* **Strong cloud adoption (`4,350` stars, `1,682` forks):** Standard ingress and load-balancer controller across AWS-hosted Kubernetes clusters.
* **Compact open backlog (`70` open issues):** Low defect count considering its wide EKS footprint.
* **Generated API docs (`crd-ref-docs.yaml`, `docs/`, `mkdocs.yml`):** Keeps CRD reference documentation synced cleanly from Go definitions.
* **SIG governance (`OWNERS`, `PROJECT`, `SECURITY_CONTACTS`, `code-of-conduct.md`):** Follows Kubernetes SIGs governance with `SECURITY_CONTACTS` in place of a root `SECURITY.md`.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer machines free of cloud load-balancer controllers and classifies **`Apache-2.0`** `AWS Load Balancer Controller` strictly as a remote cloud-ingress **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Ing["Ingress / Service Manifests"] --> WH["Admission Webhooks (webhooks/)"]
    WH --> Ctrl["AWS LB Controller (v3.8.0)"]
    Ctrl --> ELB["AWS Elastic Load Balancers"]
    Helm["helm/ & config/"] --> Ctrl
    Sharbh["Sharbh / srx-verify (Cloud LB Interop)"] --> Ctrl
```

---

## Release Notes and Feature Evolution

* **`v3.8.0` (`2026-12-14`, pushed `2026-12-22`, `4,350` stars, `Apache-2.0`):** Fresh minor after `v3.7.1` (`2026-12-01`), `v3.7.0` (`2026-11-24`), `v3.6.3` (`2026-11-13`), and `v3.6.2` (`2026-10-25`).
* **Post-3.0 maturity:** Active `v3.x` minor cadence delivers frequent updates with only `70` open issues.
* **Dual version files (`version.txt`, `version-stable.txt`):** Helps GitOps operators distinguish latest vs. stable release tracks cleanly.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `helm/`, `config/`, `.ko.yaml`, `.go-version`, `version.txt`, `version-stable.txt`, and `go.mod`.
* **Security scope:** Scope cloud IAM roles strictly to least-privilege load-balancer permissions, protect webhook TLS certs, pin `v3.8.0` image digests, and follow `SECURITY_CONTACTS` plus the GitHub security policy tab because no root `SECURITY.md` is present.
* **Keybindings:** None; headless Kubernetes controller and webhooks.

---

## Developer Workflow Analysis

1. **Provision scoped IAM role:** Grant minimum Elastic Load Balancer permissions before deploying the controller.
2. **Install `v3.8.0` via `helm/`:** Keep CRD manifests aligned with the pinned controller image.
3. **Validate ingress annotations:** Verify TLS termination, subnet tags, and target-group settings via `webhooks/`.
4. **Archive verification receipts:** Store pinned `v3.8.0` tags, IAM policy hashes, and smoke-test logs in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `4,350` stars, `1,682` forks, and `70` open issues on `kubernetes-sigs/aws-load-balancer-controller` (`Apache-2.0`).
* **Reconciliation latency & ELB sync time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY_CONTACTS`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **No root `SECURITY.md` observed:** Root uses Kubernetes SIGs `SECURITY_CONTACTS` instead of a standalone `SECURITY.md`.
* **Broad IAM blast radius:** Overly permissive IAM policies let a compromised controller delete or reroute external load balancers.
* **Webhook availability risk:** Misconfigured `webhooks/` TLS or failure policy blocks all Ingress/Service updates cluster-wide.

---

## Architectural Trade-offs and Limitations

* **Cloud-native ELB controller vs. portable proxy (`Envoy Gateway`):** Integrates tightly with AWS load balancers (`v3.8.0`) at the cost of cloud-provider lock-in.
* **Annotation-heavy Ingress vs. `Gateway API`:** Supports legacy annotations widely while modern clusters move toward role-based `Gateway API` specs.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cloud ingress controllers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Standard **`Apache-2.0`** AWS LB controller (`4,350` stars). | Cloud-specific; ties ingress specs to AWS ELBs. |
| Rapid `v3.8.0` pace, `70` issues, `conformance/`. | No root `SECURITY.md` (`SECURITY_CONTACTS` only). |

| Opportunities | Threats |
| :--- | :--- |
| Matches `external-dns` and `gateway-api` on EKS. | Overbroad IAM policies enlarge blast radius. |
| `ko` builds (`.ko.yaml`) simplify minimal images. | Managed cloud add-ons hide controller installs. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `AWS Load Balancer Controller` as a remote AWS-cloud ingress **`Interop`** target beside `Gateway API`, `external-dns`, and `Envoy Gateway` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | AWS LB Controller (`v3.8.0`) | Gateway API | Envoy Gateway | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (controller) | Go (API spec) | Go (controller) | Pure Rust (`srx-verify`) |
| Primary focus | AWS ELB lifecycle | Routing API CRDs | Portable Envoy proxy | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay AWS Elastic Load Balancer hourly, LCU, and data-processing charges.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants automated AWS load-balancer provisioning driven by Kubernetes manifests (`v3.8.0`).
* **SRE / operator:** Wants frequent patches, `conformance/` checks, and predictable webhook validation.
* **Developer:** Wants TLS-terminated service ingress without filing manual cloud networking tickets.
* **Switching costs and lock-in:** High — provider-specific Ingress annotations and target-group conventions bind manifests to AWS.

---

## STRIDE Threat Model

| Category | Risk in AWS LB Controller (`v3.8.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue namespace hijacks shared LB route | Enforce explicit ingress group ownership |
| **Tampering** | Broad RBAC alters load-balancer annotations | Gate manifests behind GitOps approvals |
| **Repudiation** | Missing audit of load-balancer mutations | Retain cloud API and cluster audit logs |
| **Information Disclosure** | Public LB exposes internal service unintentionally | Default to internal scheme unless approved |
| **Denial of Service** | Webhook outage stalls service updates | Run HA replicas with tight cert rotation |
| **Elevation of Privilege** | Overbroad IAM role mutates unrelated AWS infra | Scope IAM strictly to tagged LB resources |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| IAM policy too narrow/wide | High | Medium | Failed sync or excess risk | Controller API error log | Apply scoped least-privilege policy |
| Webhook cert expiration | High | Low | Blocked Ingress updates | TLS expiry alert | Rotate webhook cert automatically |
| Accidental internet-facing LB | High | Low | Unintended public exposure | Policy admission check | Revert scheme annotation in Git |
| CRD/controller skew | Medium | Medium | Reconcile failures | Startup error log | Sync CRDs with pinned `v3.8.0` chart |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineering and cloud SRE teams operating Kubernetes clusters on AWS. |
| **Positioning & Messaging** | Markets a Kubernetes controller for Elastic Load Balancers (`kubernetes-sigs/aws-load-balancer-controller`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`4,350` stars), Helm (`helm/`), and AWS EKS guides. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); drives underlying AWS ELB consumption. |
| **Sales Motion & Adoption Loop** | Installed as the default ingress bridge across EKS production clusters. |
| **Ecosystem, Partnerships & Moats** | `4,350` stars, `1,682` forks, Kubernetes SIGs backing, `v3.x` maturity. |
| **Retention, Expansion & Risks** | Cloud-specific annotations lock users into AWS while multi-cloud teams prefer `Gateway API`. |

### Sharbh Counter-GTM Playbook

* **Zero local cloud bloat:** Keep developer laptops clean of cloud load-balancer controllers.
* **Clean remote `Interop`:** Record pinned `v3.8.0` tags, IAM scopes, and digest pins in `srx-verify` (`ADR-0008`).
* **Least-privilege defaults:** Flag internet-facing annotations and absent root `SECURITY.md` explicitly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes AWS Load Balancer Controller Effective Today

* Delivers the mature **`Apache-2.0`** AWS Elastic Load Balancer controller (`v3.8.0`, `4,350` stars, `1,682` forks, `70` issues) with `webhooks/`, `conformance/`, `helm/`, `.ko.yaml`, and `SECURITY_CONTACTS`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves cloud ingress controllers strictly out-of-process (`ADR-0008`).
* **Governance receipts:** Tracks pinned `v3.8.0` tags, IAM boundaries, and `SECURITY_CONTACTS` inside `srx-verify`.
* **Peer alignment:** Sits beside `Gateway API`, `external-dns`, and `Envoy Gateway` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Granting broad unscoped cloud IAM roles to cluster controllers.
* Allowing default public exposure of internal cluster services.
* Coupling local developer ADE binaries to single-cloud ingress controllers.

---

## Primary Sources

* [kubernetes-sigs/aws-load-balancer-controller Repository (Apache-2.0)](https://github.com/kubernetes-sigs/aws-load-balancer-controller)
* [AWS Load Balancer Controller Docs](https://kubernetes-sigs.github.io/aws-load-balancer-controller/)
* [AWS Load Balancer Controller `v3.8.0` Release Notes](https://github.com/kubernetes-sigs/aws-load-balancer-controller/releases/tag/v3.8.0)
* [AWS Load Balancer Controller `LICENSE` (Apache-2.0)](https://github.com/kubernetes-sigs/aws-load-balancer-controller/blob/main/LICENSE)
* [AWS Load Balancer Controller `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/aws-load-balancer-controller/blob/main/SECURITY_CONTACTS)

---

## Cross-References

* [Kubernetes Gateway API Dossier](../gateway-api/README.md)
* [external-dns Dossier](../external-dns/README.md)
* [Envoy Gateway Dossier](../envoy-gateway/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
