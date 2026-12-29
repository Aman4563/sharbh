# Kubernetes Cloud Provider GCP

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes/cloud-provider-gcp](https://github.com/kubernetes/cloud-provider-gcp)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.27`, toolchain `go1.27.4`, `GoogleCloudPlatform/gke-enterprise-mt v1.37.13`, `gke-networking-api v0.2.11`, `GoogleCloudPlatform/k8s-cloud-provider`, `evanphx/json-patch v5.9.0+incompatible`) out-of-tree Kubernetes cloud-provider suite for Google Cloud Platform (`cmd/`, `providers/`, `metis/`, `pkg/`, `deploy/`, `vendor/`, `go.work`, `SECURITY_CONTACTS`, `Makefile`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kubernetes Cloud Provider GCP** (`kubernetes/cloud-provider-gcp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes/cloud-provider-gcp` | SPDX `Apache-2.0` | release `v37.3.17` | stars `164` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships `auth-provider-gcp` (`gke-gcloud-auth-plugin` tags) plus in-cluster CCM components (`cmd/`, `deploy/`). |
| **TUI** | None | Headless GCP cloud-provider controllers and auth plugin only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | GCP control-plane / auth component; no bundled IDE extension. |
| **Web** | None | Docs live in `docs/` and `README.md`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `164` stars, `310` forks, `17` open issues, and `33` open PRs on `kubernetes/cloud-provider-gcp` (`master` branch, HEAD `32874fd0d9` committed `2026-12-19`, pushed `2026-12-28`).
* **Verified Git tags (no GitHub Releases objects published):** Latest tags **`v37.3.17`** and **`auth-provider-gcp/v37.3.3`**, preceded by `v37.3.16`, `v37.3.15`, and `v37.3.14`.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Out-of-tree GCP cloud provider (`providers/`, `cmd/`):** Implements Kubernetes's external cloud-provider interface for Google Compute Engine nodes, load balancers, and networking routes.
* **Client auth plugin (`auth-provider-gcp`):** Independently tagged exec credential plugin (`auth-provider-gcp/v37.3.3`) authenticating `kubectl` clients to GKE/GCP clusters via Google Cloud IAM.
* **GKE networking & multi-tenant libraries:** Integrates `gke-networking-api v0.2.11` and `gke-enterprise-mt v1.37.13` inside a multi-module `go.work` workspace.
* **Multi-module vendored Go 1.27.4 stack:** Tracks toolchain `go1.27.4` with vendored dependencies (`vendor/`) and Cloud Build automation (`cloudbuild.yaml`).
* **Tag-driven release flow:** Publishes versioned Git tags (`v37.3.x`, `auth-provider-gcp/v37.3.x`) rather than GitHub Release pages.
* **Official `kubernetes` org home:** Completes the upstream out-of-tree cloud-provider trifecta alongside `cloud-provider-aws` and `cloud-provider-azure`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Kubernetes Cloud Provider GCP` strictly as an optional external GCP control-plane/auth **`Interop`** component (`ADR-0008`).

```mermaid
flowchart LR
    API["Kubernetes API Server"] --> CCM["cloud-provider-gcp (v37.3.17)"]
    CCM -->|"k8s-cloud-provider"| GCP["Google Cloud (GCE / LB / Routes)"]
    Kubectl["kubectl"] -->|"exec credential"| Auth["auth-provider-gcp (v37.3.3)"]
    Sharbh["Sharbh / srx-verify (GCP Interop)"] --> CCM
```

---

## Release Notes and Feature Evolution

* **`v37.3.17` & `auth-provider-gcp/v37.3.3` (tag-only, pushed `2026-12-28`, `164` stars, `Apache-2.0`):** Latest Git tags on `kubernetes/cloud-provider-gcp` (no formal GitHub Releases notes published).
* **`v37.3.16`, `v37.3.15`, & `v37.3.14`:** Rapid sequential tags advancing the `v37.3.x` series on `go 1.27` / toolchain `go1.27.4`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deploy/` manifests, `go.work` multi-module layout, and kubeconfig `exec` plugin entries for `auth-provider-gcp`.
* **Security scope:** CCM holds GCE/LB/VPC IAM permissions and `auth-provider-gcp` handles GCP IAM tokens; use Workload Identity, pin exact tags (`v37.3.17` / `auth-provider-gcp/v37.3.3`) because no GitHub Release notes exist, and follow `SECURITY_CONTACTS` (**no root `SECURITY.md` observed**).
* **Keybindings:** None; headless controllers and credential exec helper.

---

## Developer Workflow Analysis

1. **Distinguish CCM vs. auth plugin:** Use `auth-provider-gcp` for `kubectl` auth to GKE and the CCM only for self-managed GCP Kubernetes clusters.
2. **Bind Workload Identity:** Avoid distributing static GCP service-account JSON keys.
3. **Track Git tags directly:** Check `v37.3.x` Git tags rather than relying on GitHub Releases pages.
4. **Archive receipts:** Record tag commits and image digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `164` stars, `310` forks, `17` open issues, and `33` open PRs on `kubernetes/cloud-provider-gcp` (`Apache-2.0`).
* **Reconciliation latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go controllers + auth plugin).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `kubernetes/cloud-provider-gcp`.
* **Opaque release notes:** Publishes Git tags without GitHub Releases descriptions, forcing operators to inspect commit logs on upgrade.
* **No root `SECURITY.md` & legacy dep:** Ships `SECURITY_CONTACTS` without root `SECURITY.md`, and `go.mod` retains `evanphx/json-patch v5.9.0+incompatible`.
* **GCP IAM blast radius:** CCM requires compute/network IAM permissions on target projects.

---

## Architectural Trade-offs and Limitations

* **Out-of-tree CCM vs. managed GKE:** GKE manages the CCM transparently; self-managed GCP clusters (`cluster-api-provider-gcp`) deploy this repo directly.
* **GCP-specific scope:** Works exclusively on Google Cloud Platform.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `kubernetes` org, `go 1.27.4`. | No GitHub Release notes (tags only). |
| Includes both CCM and `auth-provider-gcp`. | No root `SECURITY.md`; GCP-only scope. |

| Opportunities | Threats |
| :--- | :--- |
| Completes AWS/Azure/GCP CCM parity. | Opaque tag diffs slow operator audits. |
| Active `v37.3.x` tag cadence. | Static SA key misuse if IAM is loose. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kubernetes Cloud Provider GCP` strictly as an optional external GCP control-plane/auth **`Interop`** target with pinned tag SHAs (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | cloud-provider-gcp (`v37.3.17`) | cloud-provider-aws (`v1.37.1`) | cloud-provider-azure (`v1.37.7`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.4`) | Go (`go 1.27.0`) | Go (`go 1.27.0`) | Pure Rust (`srx-verify`) |
| Primary role | GCP CCM + auth plugin | AWS CCM controllers | Azure CCM + node mgr | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb upgrade changelog inspection and GCP API quota management.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Operates out-of-tree GCP CCM on self-managed GCE Kubernetes clusters (`v37.3.17`).
* **SRE / operator:** Tracks `v37.3.x` Git tags and IAM policies for GCE load balancers, routes, and `gke-networking-api`.
* **Developer:** Uses `auth-provider-gcp` (`v37.3.3`) transparently for short-lived `kubectl` authentication against GKE clusters.
* **Switching costs and lock-in:** Low — standard Kubernetes cloud-provider and exec-credential interfaces; main churn trigger is switching to managed GKE or another cloud.

---

## STRIDE Threat Model

| Category | Risk in cloud-provider-gcp (`v37.3.17`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen GCP service-account JSON key | Use Workload Identity / short-lived tokens |
| **Tampering** | Unpinned tag build without release notes | Pin exact tag commit SHA in `srx-verify` |
| **Repudiation** | Unrecorded GCE/LB mutation | Enable GCP Cloud Audit Logs on CCM SA |
| **Information Disclosure** | Node labels expose project/zone info | Restrict cluster node read RBAC |
| **Denial of Service** | GCP API quota exhaustion on large cluster | Monitor API quotas & tune sync loops |
| **Elevation of Privilege** | Project-Owner SA bound to CCM | Grant minimal custom compute/network role |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Undocumented breaking change | Medium | Medium | Failed upgrade (tags only) | Commit diff + staging test | Pin previous tag & inspect Git log |
| Missing `auth-provider-gcp` | Low | High | `kubectl` auth failure on GKE | `kubectl` exec error | Install `auth-provider-gcp/v37.3.3` |
| Static SA JSON leak | Critical | Low | GCP project compromise | Secret scanner | Revoke key & use Workload Identity |
| Missing root `SECURITY.md` | Low | Low | Advisory lookup friction | Policy audit | Use `SECURITY_CONTACTS` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform teams running GKE (`auth-provider-gcp`) or self-managed GCP Kubernetes clusters (CCM). |
| **Positioning & Messaging** | Official upstream Kubernetes cloud provider implementation for Google Cloud Platform. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes/cloud-provider-gcp` (`164` stars), Git tags, and Google Cloud SDK. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); maintained by Google & SIG Cloud Provider. |
| **Sales Motion & Adoption Loop** | Used automatically by GKE (`gke-gcloud-auth-plugin`) and `cluster-api-provider-gcp`. |
| **Ecosystem, Partnerships & Moats** | Official `kubernetes` org ownership and direct GKE codebase lineage. |
| **Retention, Expansion & Risks** | Tag-only releases lack GitHub Release notes; managed GKE hides direct CCM usage. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave GCP CCM/auth helpers external.
* **Verified `Interop` receipts:** Pin exact Git tag SHAs (`v37.3.17`, `auth-provider-gcp/v37.3.3`) inside `srx-verify` (`ADR-0008`).
* **No static SA keys:** Enforce Workload Identity and custom minimal GCP IAM roles.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kubernetes Cloud Provider GCP Effective Today

* Offers the official **`Apache-2.0`** GCP CCM and `auth-provider-gcp` suite (`v37.3.17`, `164` stars, `310` forks) on `go 1.27.4` with `SECURITY_CONTACTS`, vendored dependencies, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps GCP control-plane and auth plugins strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks exact Git tags (`v37.3.17`, `auth-provider-gcp/v37.3.3`) inside `srx-verify`.
* **Peer alignment:** Completes the AWS/Azure/GCP cloud-provider trifecta alongside `cloud-provider-aws` and `cloud-provider-azure`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping release tags without human-readable GitHub Release notes or changelogs.
* Missing root `SECURITY.md` disclosure policy.
* Coupling cloud-vendor IAM/compute SDKs into Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes/cloud-provider-gcp Repository (Apache-2.0)](https://github.com/kubernetes/cloud-provider-gcp)
* [cloud-provider-gcp `SECURITY_CONTACTS`](https://github.com/kubernetes/cloud-provider-gcp/blob/master/SECURITY_CONTACTS)
* [cloud-provider-gcp `go.mod`](https://github.com/kubernetes/cloud-provider-gcp/blob/master/go.mod)

---

## Cross-References

* [Kubernetes Cloud Provider AWS Dossier](../cloud-provider-aws/README.md)
* [Kubernetes Cloud Provider Azure Dossier](../cloud-provider-azure/README.md)
* [Azure kubelogin Dossier](../kubelogin/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
