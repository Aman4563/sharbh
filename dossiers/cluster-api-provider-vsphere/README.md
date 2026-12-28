# Cluster API Provider vSphere

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/cluster-api-provider-vsphere](https://github.com/kubernetes-sigs/cluster-api-provider-vsphere)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Cluster API infrastructure provider for VMware vSphere (`api/`, `config/`, `controllers/`, `docs/`, `feature/`, `hack/`, `internal/`, `packaging/`, `pkg/`, `templates/`, `test/`, `webhooks/`, `main.go`, `Dockerfile`, `Makefile`, `OWNERS`, `OWNERS_ALIASES`, `AGENTS.md`, `SECURITY_CONTACTS`, `metadata.yaml`, `cloudbuild.yaml`, `tilt-provider.yaml`, `.golangci.yml`, `.golangci-kal.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Cluster API Provider vSphere** (`kubernetes-sigs/cluster-api-provider-vsphere`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/cluster-api-provider-vsphere` | SPDX `Apache-2.0` | release `v1.18.0` | stars `421` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Go Cluster API provider (`main.go`, `controllers/`, `api/`); managed via `clusterctl` and `templates/`. |
| **TUI** | None | Headless VMware vSphere lifecycle operator only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Infrastructure provider; no bundled IDE extension. |
| **Web** | None | Documentation hosted under `docs/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `421` stars, `338` forks, and `52` open issues on `kubernetes-sigs/cluster-api-provider-vsphere` (`main` branch).
* **Verified releases:** Latest minor **`v1.18.0`** (`2026-12-18`), alongside maintenance patches `v1.17.1` (`2026-12-21`), `v1.16.2` (`2026-12-21`), and `templates/v1.38.0` (`2026-12-17`), pushed `2026-12-28`.
* **Build & governance files:** Ships `OWNERS`, `OWNERS_ALIASES`, `AGENTS.md`, `SECURITY_CONTACTS`, `metadata.yaml`, `cloudbuild.yaml`, `tilt-provider.yaml`, `.golangci.yml`, `.golangci-kal.yml`, `api/`, `config/`, `controllers/`, `docs/`, `feature/`, `hack/`, `internal/`, `packaging/`, `pkg/`, `templates/`, `test/`, and `webhooks/`.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed**; GitHub exposes `securityPolicyUrl`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **vSphere infrastructure controllers (`controllers/`, `api/`, `pkg/`, `internal/`):** Reconciles `VSphereCluster`, `VSphereMachine`, `VSphereVM`, and vCenter network/storage resources declaratively.
* **Admission & conversion webhooks (`webhooks/`):** Validates vSphere specs and handles Cluster API API-version conversion.
* **Templates & packaging (`templates/`, `packaging/`, `config/`):** Publishes versioned `clusterctl` templates (`templates/v1.38.0`) and provider manifests.
* **Feature flags (`feature/`):** Gates optional preview vSphere features behind explicit runtime toggles.
* **Compatibility metadata (`metadata.yaml`, `clusterctl-settings.json`):** Maps provider release lines cleanly to upstream `cluster-api` contracts.
* **CI & local dev tooling (`cloudbuild.yaml`, `tilt-provider.yaml`, `.golangci.yml`, `.golangci-kal.yml`):** Automates API lint rules, Cloud Build checks, and local Tilt loops.
* **SIG Cluster Lifecycle governance (`OWNERS`, `OWNERS_ALIASES`, `AGENTS.md`, `SECURITY_CONTACTS`):** Maintains official Kubernetes SIG ownership and agent contribution rules.
* **Parallel December `2026` releases (`v1.18.0`, `v1.17.1`, `v1.16.2`):** Three maintained minor branches patched inside one week, with commits pushed `2026-12-28`.
* **Moderate open backlog (`52` open issues across `421` stars):** Focused on vCenter compatibility and Cluster API upgrades.
* **Complements `cluster-api`, `cluster-api-operator`, `cluster-api-provider-aws`, `cluster-api-provider-azure`, & `image-builder`:** Extends Cluster API onto private on-prem vSphere clouds.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Cluster API Provider vSphere` strictly as an optional external on-prem fleet **`Interop`** provider (`ADR-0008`).

```mermaid
flowchart LR
    CAPI["cluster-api Core Controllers"] --> CAPV["CAPV Provider (v1.18.0)"]
    Img["image-builder OVA Templates"] --> CAPV
    CAPV --> VC["VMware vCenter API"]
    CAPA["cluster-api-provider-aws Peer"] --> CAPI
    Sharbh["Sharbh / srx-verify (Infra Interop)"] --> CAPV
```

---

## Release Notes and Feature Evolution

* **`v1.18.0` (`2026-12-18`, pushed `2026-12-28`, `421` stars, `Apache-2.0`):** Latest minor release alongside maintenance patches `v1.17.1` (`2026-12-21`) and `v1.16.2` (`2026-12-21`), plus `templates/v1.38.0` (`2026-12-17`).
* **Strong multi-branch cadence:** Concurrent support across three recent minor series with active pushes on `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/`, `templates/`, `metadata.yaml`, `feature/` flags, and vCenter credential Secrets.
* **Security scope:** Issue scoped least-privilege vCenter roles per datacenter/cluster instead of global admin, enable TLS verification against internal CA bundles, pin `v1.18.0` digests, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes provider controller.

---

## Developer Workflow Analysis

1. **Pin provider release (`v1.18.0`):** Match `cluster-api` compatibility in `metadata.yaml`.
2. **Scope vCenter credentials:** Store dedicated least-privilege vSphere credentials in isolated management-cluster Secrets.
3. **Prepare immutable OVAs:** Build hardened node templates using `image-builder`.
4. **Archive receipts:** Store `v1.18.0` digests and OVA template hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `421` stars, `338` forks, and `52` open issues on `kubernetes-sigs/cluster-api-provider-vsphere` (`Apache-2.0`).
* **VM provisioning latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go Cluster API provider).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/cluster-api-provider-vsphere`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` with GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **High-privilege vCenter credentials:** Management-cluster controllers hold permissions to clone, reconfigure, and destroy VMs across target vCenter folders.
* **Template & license coupling:** Enterprise vSphere environments add proprietary hypervisor operational constraints outside open cloud APIs.

---

## Architectural Trade-offs and Limitations

* **CAPV vs. manual vCenter automation:** Brings declarative self-healing Kubernetes lifecycle to on-prem VMware fleets, adding a standing management cluster holding vCenter credentials (`v1.18.0`).
* **Go provider vs. pure Rust:** Official SIG Cluster Lifecycle implementation, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps hypervisor fleet providers out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v1.18.0`, zero advisories. | Standing high-privilege vCenter creds. |
| Three active patch branches, `SECURITY_CONTACTS`. | Coupled to proprietary VMware vSphere. |

| Opportunities | Threats |
| :--- | :--- |
| Unifies on-prem fleets with `cluster-api`. | Hypervisor migrations away from VMware. |
| Active commits pushed `2026-12-28`. | Version skew across `vSphere`, `CAPI`, & OVA. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Cluster API Provider vSphere` strictly as an optional external on-prem fleet **`Interop`** provider with scoped vCenter roles (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | CAPV (`v1.18.0`) | CAPA (`v2.13.1`) | CAPZ (`v1.29.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Provider) | Go (Provider) | Go (Provider) | Pure Rust (`srx-verify`) |
| Primary role | vSphere K8s infra | AWS K8s infra | Azure K8s infra | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license for CAPV; teams pay VMware licensing and operate management clusters plus OVA build pipelines.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Automates repeatable Kubernetes clusters on private VMware vSphere datacenters (`v1.18.0`).
* **SRE / operator:** Rolls immutable OVA upgrades safely without manual vCenter clicks.
* **Developer:** Requests isolated on-prem test clusters through versioned `clusterctl` templates.
* **Switching costs and lock-in:** Moderate-to-high — tied to vCenter inventory, networking, and OVA templates.

---

## STRIDE Threat Model

| Category | Risk in CAPV (`v1.18.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged vCenter endpoint steals creds | Enforce strict TLS CA verification |
| **Tampering** | Unauthorized cluster CR alters VMs | Gate CRs behind signed GitOps PR review |
| **Repudiation** | Missing audit of VM fleet changes | Record `v1.18.0` & template hashes in `srx-verify` |
| **Information Disclosure** | vCenter Secrets leaked in management ns | Lock down management-cluster Secret RBAC |
| **Denial of Service** | vCenter API exhaustion stalls rollouts | Limit concurrent reconcile workers |
| **Elevation of Privilege** | Global vCenter admin account reused | Scope role to target datacenter/folder |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| vCenter credential expiry | High | Medium | Frozen node lifecycle | Reconcile error alert | Rotate Secret & verify connectivity |
| OVA template mismatch | High | Medium | Failed VM boot | Machine status event | Rebuild OVA via `image-builder` |
| `cluster-api` skew | High | Medium | Webhook conversion fail | Upgrade dry-run | Match `metadata.yaml` matrix |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` / policy URL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform teams running Kubernetes on-premises over VMware vSphere. |
| **Positioning & Messaging** | Official Kubernetes SIG Cluster API provider managing VMware vSphere infrastructure. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/cluster-api-provider-vsphere` (`421` stars) and `clusterctl`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Kubernetes SIG Cluster Lifecycle project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from `cluster-api` teams operating private datacenters. |
| **Ecosystem, Partnerships & Moats** | Three parallel patch branches, `SECURITY_CONTACTS`, zero advisories. |
| **Retention, Expansion & Risks** | Broad industry shifts away from VMware licensing toward bare-metal or public cloud. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave hypervisor providers external.
* **Verified infra `Interop`:** Record `v1.18.0` digests and OVA hashes in `srx-verify` (`ADR-0008`).
* **Least-privilege vCenter:** Require folder-scoped credentials and strict CA verification.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Cluster API Provider vSphere Effective Today

* Provides the official **`Apache-2.0`** Kubernetes SIG vSphere provider (`v1.18.0`, `421` stars, `338` forks, `52` issues) with three maintained patch lines, `SECURITY_CONTACTS`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go hypervisor providers strictly out-of-process (`ADR-0008`).
* **Fleet receipts:** Tracks `v1.18.0` digests and template versions inside `srx-verify`.
* **Peer alignment:** Sits beside `cluster-api`, `cluster-api-operator`, `cluster-api-provider-aws`, `cluster-api-provider-azure`, and `image-builder`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Reusing global vCenter administrator accounts inside automated controllers.
* Disabling TLS verification against internal hypervisor endpoints.
* Embedding Go infrastructure providers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/cluster-api-provider-vsphere Repository (Apache-2.0)](https://github.com/kubernetes-sigs/cluster-api-provider-vsphere)
* [cluster-api-provider-vsphere `v1.18.0` Release Notes](https://github.com/kubernetes-sigs/cluster-api-provider-vsphere/releases/tag/v1.18.0)
* [cluster-api-provider-vsphere `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/cluster-api-provider-vsphere/blob/main/SECURITY_CONTACTS)

---

## Cross-References

* [Cluster API Dossier](../cluster-api/README.md)
* [Cluster API Operator Dossier](../cluster-api-operator/README.md)
* [Cluster API Provider AWS Dossier](../cluster-api-provider-aws/README.md)
* [Cluster API Provider Azure Dossier](../cluster-api-provider-azure/README.md)
* [Kubernetes Image Builder Dossier](../image-builder/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
