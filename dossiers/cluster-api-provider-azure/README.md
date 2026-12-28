# Cluster API Provider Azure

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/cluster-api-provider-azure](https://github.com/kubernetes-sigs/cluster-api-provider-azure) | [CAPZ Docs](https://capz.sigs.k8s.io/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Cluster API infrastructure provider for Azure (`api/`, `azure/`, `config/`, `controllers/`, `docs/`, `exp/`, `feature/`, `internal/`, `pkg/`, `templates/`, `test/`, `main.go`, `Dockerfile`, `Makefile`, `PROJECT`, `Tiltfile`, `OWNERS`, `OWNERS_ALIASES`, `AGENTS.md`, `CLAUDE.md`, `SUPPORT.md`, `SECURITY_CONTACTS`, `metadata.yaml`, `cloudbuild.yaml`, `conformance.mk`, `e2e.mk`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cluster API Provider Azure** (`kubernetes-sigs/cluster-api-provider-azure`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/cluster-api-provider-azure` | SPDX `Apache-2.0` | release `v1.29.0` | stars `342` | pushed `2026-12-22` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Go Cluster API provider (`main.go`, `controllers/`, `api/`); managed via `clusterctl` and `templates/`. |
| **TUI** | None | Headless Azure Kubernetes lifecycle operator only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Infrastructure provider; no bundled IDE extension. |
| **Web** | None | Documentation hosted at `capz.sigs.k8s.io` (`docs/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `342` stars, `496` forks, and `50` open issues on `kubernetes-sigs/cluster-api-provider-azure` (`main` branch).
* **Verified releases:** **`v1.29.0`** (`2026-12-18`), alongside simultaneous security patch releases `v1.28.2` (`2026-12-18`), `v1.27.2` (`2026-12-18`), and `v1.26.3` (`2026-12-18`); prior `v1.28.1` (`2026-11-10`), pushed `2026-12-22`.
* **Build & governance files:** Ships `OWNERS`, `OWNERS_ALIASES`, `AGENTS.md`, `CLAUDE.md`, `SUPPORT.md`, `SECURITY_CONTACTS`, `PROJECT`, `Tiltfile`, `metadata.yaml`, `cloudbuild.yaml`, `conformance.mk`, and `e2e.mk`.
* **Live Security Advisories (`4`, ALL published `2026-12-18`, HTTP 200):** **`3` critical + `1` high** — **`GHSA-qwpp-jxj9-mmg2`** (`CVE-2026-153059`, `critical`), **`GHSA-hxf7-fh84-qwmh`** (`CVE-2026-153060`, `critical`), **`GHSA-j8rp-m8w3-6jwm`** (`CVE-2026-150035`, `critical`), and **`GHSA-cw6g-gw8v-5hq7`** (`CVE-2026-153061`, `high`).

---

## Core Concepts and Technical Mechanisms

* **Azure infrastructure controllers (`controllers/`, `api/`, `azure/`, `pkg/`, `internal/`):** Reconciles `AzureCluster`, `AzureMachine`, VNet, load balancers, and AKS managed control-plane resources declaratively.
* **Identity abstraction (`AzureClusterIdentity`):** Centralizes Azure authentication modes (client secret, cert path, user-assigned managed identity) — the exact boundary impacted by all four `2026-12-18` advisories.
* **Multi-branch security release (`v1.29.0`, `v1.28.2`, `v1.27.2`, `v1.26.3`):** Four branches released on `2026-12-18` addressing tenant-isolation and arbitrary file-read vulnerabilities.
* **Experimental & feature toggles (`exp/`, `feature/`):** Gates preview Azure capabilities behind explicit flags.
* **Templates & compatibility metadata (`templates/`, `metadata.yaml`, `PROJECT`):** Drives `clusterctl` deployments across self-managed Azure VMs and AKS.
* **Testing & conformance harnesses (`test/`, `conformance.mk`, `e2e.mk`, `cloudbuild.yaml`):** Validates Kubernetes conformance and Azure E2E lifecycles.
* **Developer workflow & AI guidance (`Tiltfile`, `AGENTS.md`, `CLAUDE.md`, `SUPPORT.md`):** Documents local loops and contributor standards.
* **SIG Cluster Lifecycle ownership (`OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`):** Ships `SECURITY_CONTACTS` and GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Critical multi-tenant lesson (`2026-12-18` wave):** Cross-namespace credential theft (`CVE-2026-153060`), missing `allowedNamespaces` enforcement (`CVE-2026-150035`), controller pod file read (`CVE-2026-153059`), and managed-identity impersonation (`CVE-2026-153061`).
* **Complements `cluster-api`, `cluster-api-operator`, `cluster-api-provider-aws`, `image-builder`, & `azuredisk-csi-driver`:** Forms the Azure Cluster API stack.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Cluster API Provider Azure` strictly as an optional external Azure lifecycle **`Interop`** provider pinned at patched `v1.29.0+` / `v1.28.2+` (`ADR-0008`).

```mermaid
flowchart LR
    CAPI["cluster-api Core Controllers"] --> CAPZ["CAPZ Provider (v1.29.0)"]
    ID["AzureClusterIdentity (Patched 2026-12-18)"] --> CAPZ
    CAPZ --> AZ["Azure VNet, VM, and AKS APIs"]
    Disk["azuredisk-csi-driver Peer"] --> AZ
    Sharbh["Sharbh / srx-verify (Infra Interop)"] --> CAPZ
```

---

## Release Notes and Feature Evolution

* **`v1.29.0` (`2026-12-18`, pushed `2026-12-22`, `342` stars, `Apache-2.0`):** Latest minor release shipped alongside security patches `v1.28.2`, `v1.27.2`, and `v1.26.3` (`2026-12-18`) after `v1.28.1` (`2026-11-10`).
* **Urgent `2026-12-18` advisory wave:** Addressed **`3` critical + `1` high** `AzureClusterIdentity` tenant-isolation and file-read vulnerabilities simultaneously across four lines.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/`, `templates/`, `metadata.yaml`, `AzureClusterIdentity` CRDs, and `feature/` gates.
* **Security scope:** **Upgrade immediately to `v1.29.0+`, `v1.28.2+`, `v1.27.2+`, or `v1.26.3+`** to remediate all four `2026-12-18` CVEs, restrict `AzureClusterIdentity` creation strictly to platform admins, enforce `allowedNamespaces` across every controller, pin digests, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes provider controller.

---

## Developer Workflow Analysis

1. **Upgrade immediately (`v1.29.0` / `v1.28.2`):** Verify every CAPZ management cluster runs patched `2026-12-18` builds.
2. **Audit `AzureClusterIdentity` RBAC:** Block namespace tenants from setting `spec.certPath`, `spec.clientSecret`, or `userAssignedIdentityCredentialsPath`.
3. **Rotate exposed Azure credentials:** Rotate any tenant secrets or managed-identity bindings if unpatched multi-tenant clusters ran earlier versions.
4. **Archive receipts:** Store `v1.29.0` digests and CVE checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `342` stars, `496` forks, and `50` open issues on `kubernetes-sigs/cluster-api-provider-azure` (`Apache-2.0`).
* **Cluster reconcile time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go Cluster API provider).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`4`, verified `2026-12-28` HTTP 200 — ALL published `2026-12-18`):**
  * **[GHSA-qwpp-jxj9-mmg2](https://github.com/kubernetes-sigs/cluster-api-provider-azure/security/advisories/GHSA-qwpp-jxj9-mmg2)** (`CVE-2026-153059`, **`critical`**, `2026-12-18`): `AzureClusterIdentity spec.certPath` lets a namespace tenant read files from the CAPZ controller pod.
  * **[GHSA-hxf7-fh84-qwmh](https://github.com/kubernetes-sigs/cluster-api-provider-azure/security/advisories/GHSA-hxf7-fh84-qwmh)** (`CVE-2026-153060`, **`critical`**, `2026-12-18`): `AzureClusterIdentity spec.clientSecret` lets a tenant use and read another namespace's Azure credentials.
  * **[GHSA-j8rp-m8w3-6jwm](https://github.com/kubernetes-sigs/cluster-api-provider-azure/security/advisories/GHSA-j8rp-m8w3-6jwm)** (`CVE-2026-150035`, **`critical`**, `2026-12-18`): `AzureClusterIdentity allowedNamespaces` not enforced outside the `AzureCluster` and `AzureManagedControlPlane` controllers.
  * **[GHSA-cw6g-gw8v-5hq7](https://github.com/kubernetes-sigs/cluster-api-provider-azure/security/advisories/GHSA-cw6g-gw8v-5hq7)** (`CVE-2026-153061`, **`high`**, `2026-12-18`): `AzureClusterIdentity userAssignedIdentityCredentialsPath` lets a tenant authenticate as another managed identity.
* **Security contact layout:** Ships `SECURITY_CONTACTS` with GitHub `securityPolicyUrl`, without a root `SECURITY.md`.

---

## Architectural Trade-offs and Limitations

* **CAPZ vs. Terraform/Bicep:** Offers declarative continuous reconciliation of Azure VMs and AKS clusters, creating a high-value multi-tenant identity boundary (`AzureClusterIdentity`).
* **Go provider vs. pure Rust:** Official SIG Cluster Lifecycle provider, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps cloud fleet providers out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, four patched branches (`2026-12-18`). | **3 critical + 1 high CVEs (`2026-12-18`)**. |
| `conformance.mk`, `e2e.mk`, `SECURITY_CONTACTS`. | Multi-tenant identity flaws; no root `SECURITY.md`. |

| Opportunities | Threats |
| :--- | :--- |
| Unifies Azure VMs & AKS in `cluster-api`. | Unpatched clusters risk full Azure takeover. |
| Fast simultaneous patch response (`2026-12-18`). | Terraform/Crossplane alternatives compete. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Cluster API Provider Azure` strictly as an optional external Azure lifecycle **`Interop`** provider pinned at `v1.29.0+` / `v1.28.2+` with admin-only `AzureClusterIdentity` RBAC (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | CAPZ (`v1.29.0`) | CAPA (`v2.13.1`) | CAPG (`v1.14.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Provider) | Go (Provider) | Go (Provider) | Pure Rust (`srx-verify`) |
| Primary role | Azure K8s infra | AWS K8s infra | GCP K8s infra | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb urgent security patching (`4` CVEs on `2026-12-18`) and Azure infrastructure spend.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Manages multi-subscription Azure VM and AKS fleets declaratively (`v1.29.0`).
* **SRE / operator:** Patches critical multi-tenant identity CVEs swiftly across management clusters.
* **Developer:** Provisions test AKS/VM clusters from reviewed `templates/` without Azure Portal clicks.
* **Switching costs and lock-in:** Moderate-to-high — moving off CAPZ onto Terraform or Crossplane requires state migration.

---

## STRIDE Threat Model

| Category | Risk in CAPZ (`v1.29.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Managed-identity impersonation (`CVE-2026-153061`) | Patch `v1.29.0+` & lock down identity paths |
| **Tampering** | Bypassed `allowedNamespaces` (`CVE-2026-150035`) | Patch `v1.29.0+` & audit all controllers |
| **Repudiation** | Missing record of CAPZ patch version | Store `v1.29.0` & CVE checks in `srx-verify` |
| **Information Disclosure** | Pod file read (`CVE-2026-153059`) & secret theft (`153060`) | Patch `v1.29.0+` & admin-only identity CRDs |
| **Denial of Service** | Azure API throttling stalls cluster sync | Tune concurrency & subscription quotas |
| **Elevation of Privilege** | Cross-namespace Azure credential hijack | Rotate secrets & isolate tenant namespaces |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Cross-ns secret theft (`153060`) | Critical | High | Multi-tenant Azure breach | Advisory / audit log | Upgrade `v1.29.0+` & rotate secrets |
| Pod file read (`153059`) | Critical | High | Controller token leak | Advisory scan | Upgrade `v1.29.0+` & block `certPath` |
| Missing `allowedNamespaces` (`150035`) | Critical | High | Unauthorized sub access | RBAC/policy audit | Upgrade `v1.29.0+` & restrict CRDs |
| Managed-identity spoof (`153061`) | High | Medium | Cross-identity auth | Advisory scan | Upgrade `v1.29.0+` & remove path fields |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and SREs managing Kubernetes and AKS fleets on Microsoft Azure. |
| **Positioning & Messaging** | Official Kubernetes SIG Cluster API provider managing Azure infrastructure declaratively. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/cluster-api-provider-azure` (`342` stars, `496` forks) and `clusterctl`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Kubernetes SIG Cluster Lifecycle project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from `cluster-api` teams operating Azure subscriptions. |
| **Ecosystem, Partnerships & Moats** | Simultaneous four-branch patch response, `conformance.mk`, `SECURITY_CONTACTS`. |
| **Retention, Expansion & Risks** | **Severe `2026-12-18` CVE wave** highlights multi-tenant identity complexity. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Azure providers external.
* **Advisory-gated `Interop`:** Flag all four **`2026-12-18`** CVEs (`3` critical, `1` high) inside `srx-verify` (`ADR-0008`).
* **Never trust tenant file/secret paths:** Sharbh keeps secrets and host file paths strictly isolated from untrusted callers.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Cluster API Provider Azure Effective Today

* Offers the official **`Apache-2.0`** Kubernetes SIG Azure provider (`v1.29.0`, `342` stars, `496` forks, `50` issues) with rapid simultaneous four-branch security patching (`2026-12-18`).

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go Azure operators strictly out-of-process (`ADR-0008`).
* **Advisory receipts:** Tracks `v1.29.0` pins and all four `2026-12-18` CVEs inside `srx-verify`.
* **Peer alignment:** Sits beside `cluster-api`, `cluster-api-operator`, `cluster-api-provider-aws`, `image-builder`, and `azuredisk-csi-driver`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Letting tenant-editable CRDs supply controller-local filesystem paths (`certPath`, credentials paths).
* Enforcing namespace allowlists inconsistently across sibling controllers.
* Embedding Go cloud providers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/cluster-api-provider-azure Repository (Apache-2.0)](https://github.com/kubernetes-sigs/cluster-api-provider-azure)
* [cluster-api-provider-azure `v1.29.0` Release Notes](https://github.com/kubernetes-sigs/cluster-api-provider-azure/releases/tag/v1.29.0)
* [GHSA-qwpp-jxj9-mmg2 (`CVE-2026-153059`, Critical)](https://github.com/kubernetes-sigs/cluster-api-provider-azure/security/advisories/GHSA-qwpp-jxj9-mmg2)
* [GHSA-hxf7-fh84-qwmh (`CVE-2026-153060`, Critical)](https://github.com/kubernetes-sigs/cluster-api-provider-azure/security/advisories/GHSA-hxf7-fh84-qwmh)
* [GHSA-j8rp-m8w3-6jwm (`CVE-2026-150035`, Critical)](https://github.com/kubernetes-sigs/cluster-api-provider-azure/security/advisories/GHSA-j8rp-m8w3-6jwm)
* [GHSA-cw6g-gw8v-5hq7 (`CVE-2026-153061`, High)](https://github.com/kubernetes-sigs/cluster-api-provider-azure/security/advisories/GHSA-cw6g-gw8v-5hq7)

---

## Cross-References

* [Cluster API Dossier](../cluster-api/README.md)
* [Cluster API Operator Dossier](../cluster-api-operator/README.md)
* [Cluster API Provider AWS Dossier](../cluster-api-provider-aws/README.md)
* [Kubernetes Image Builder Dossier](../image-builder/README.md)
* [Azure Disk CSI Driver Dossier](../azuredisk-csi-driver/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
