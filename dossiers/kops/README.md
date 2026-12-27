# kOps

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes/kops](https://github.com/kubernetes/kops) *(`kops.sigs.k8s.io/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes cluster-lifecycle CLI and node bootstrapper (`cmd/`, `pkg/`, `nodeup/`, `upup/`, `clusterapi/`, `dns-controller/`, `dnsprovider/`, `channels/`, `discovery/`, `cloudmock/`, `hooks/`, `images/`, `k8s/`, `proto/`, `examples/`, `docs/`, `tests/`, `third_party/`, `vendor/`, `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `QWEN.md`, `OWNERS`, `OWNERS_ALIASES`, `ROADMAP.md`, `SECURITY.md`, `SECURITY_CONTACTS`, `.ko.yaml`, `cloudbuild.yaml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **kOps** (`kubernetes/kops`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes/kops` | SPDX `Apache-2.0` | release `v1.37.0` | stars `16,747` | pushed `2026-12-27` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `kops` Go CLI (`cmd/`, `kops-version.go`) for creating, upgrading, and validating cloud clusters. |
| **TUI** | None | Headless CLI and declarative YAML cluster specs only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `QWEN.md`, and `.devcontainer/` configs. |
| **Web** | None | Documentation hosted at `kops.sigs.k8s.io/` (`docs/`, `mkdocs.yml`, `netlify.toml`). |
| **Mobile** | None | Cloud Kubernetes provisioning CLI only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `16,747` stars, `4,716` forks, and `86` open issues on `kubernetes/kops` (`master` branch).
* **Verified dual-track releases:** `v1.37.0` (`2026-11-10`), `v1.36.3` (`2026-11-10`), `v1.37.0-beta.1` (`2026-08-29`, pre-release), and `v1.36.2` (`2026-08-08`), pushed `2026-12-27`.
* **Agent & build hygiene:** Root tracks `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `QWEN.md`, `.ko.yaml`, `cloudbuild.yaml`, `.kazelcfg.json`, and `vendor/`.
* **Governance & security:** Ships `OWNERS`, `OWNERS_ALIASES`, `ROADMAP.md`, `SECURITY.md`, and `SECURITY_CONTACTS`.

---

## Core Concepts and Technical Mechanisms

* **Declarative cluster provisioning (`cmd/`, `pkg/`, `upup/`):** Models cloud Kubernetes clusters, instance groups, and add-ons as versioned YAML state stored remotely.
* **Node bootstrapping (`nodeup/`, `hooks/`):** Configures newly provisioned cloud hosts deterministically from signed cluster specs on boot.
* **Cluster API integration (`clusterapi/`):** Bridges traditional `kops` cloud provisioning with upstream `Cluster API` lifecycle abstractions.
* **DNS management (`dns-controller/`, `dnsprovider/`):** Reconciles API-server and gossip/cloud DNS records automatically alongside `ExternalDNS`.
* **Release channels (`channels/`, `discovery/`, `permalinks/`):** Publishes curated Kubernetes version recommendations and safe upgrade paths across `v1.36.x`/`v1.37.x`.
* **Cloud mocking & testing (`cloudmock/`, `tests/`):** Validates provisioning logic locally against mock cloud APIs without spending live cloud quota.
* **Vendored reproducible builds (`vendor/`, `third_party/`, `.ko.yaml`):** Pins Go dependency trees and container-image builds cleanly in-tree.
* **Multi-agent repo docs (`AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, `QWEN.md`):** Sets uniform contributor guidance across multiple AI coding CLIs.
* **Synchronized minor maintenance (`v1.37.0` & `v1.36.3`):** Ships aligned patches across active Kubernetes minor branches on the same release day (`2026-11-10`).
* **Low-backlog SIG governance (`OWNERS`, `SECURITY.md`, `SECURITY_CONTACTS`):** Sustains `16,747` stars and `4,716` forks with only `86` open issues.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer machines free of cloud-provisioning state and admin kubeconfigs, and treats **`Apache-2.0`** `kOps` strictly as an optional remote cluster-lifecycle **`Interop`** CLI (`ADR-0008`).

```mermaid
flowchart LR
    Spec["Declarative Cluster Spec (upup/)"] --> CLI["kOps CLI (v1.37.0)"]
    CLI --> Cloud["Cloud VMs + nodeup/ Bootstrap"]
    Cloud --> DNS["dns-controller / ExternalDNS"]
    CAPI["Cluster API / Kubespray (Peers)"] --> Cloud
    Sharbh["Sharbh / srx-verify (Remote Provisioning Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v1.37.0` & `v1.36.3` (`2026-11-10`, pushed `2026-12-27`, `16,747` stars, `Apache-2.0`):** Synchronized minor and patch releases following `v1.37.0-beta.1` (`2026-08-29`) and `v1.36.2` (`2026-08-08`).
* **Mature official Kubernetes repo (`4,716` forks, `86` open issues):** Long-running flagship CLI under `kubernetes/kops`.
* **Broad multi-agent contributor readiness:** Root ships `AGENTS.md`, `CLAUDE.md`, `GEMINI.md`, and `QWEN.md`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Remote state store YAML manifests, `channels/`, `examples/`, `.ko.yaml`, and `cloudbuild.yaml`.
* **Security scope:** Encrypt and version the remote `kops` state store, restrict cloud IAM provisioning roles strictly to CI/platform operators, keep admin kubeconfigs outside developer repositories, and review `nodeup/` and `channels/` upgrades before rolling production clusters.
* **Keybindings:** None; headless CLI provisioning tool.

---

## Developer Workflow Analysis

1. **Validate against `channels/`:** Pick `v1.37.0` or `v1.36.3` matching the target Kubernetes minor branch.
2. **Dry-run cluster diffs:** Preview cloud infrastructure changes inside Git-reviewed state specs before rolling nodes.
3. **Roll out safely:** Upgrade control-plane nodes ahead of worker instance groups and confirm DNS health (`dns-controller/`).
4. **Archive lifecycle receipts:** Record cluster spec digests and upgraded version tags inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `16,747` stars, `4,716` forks, and `86` open issues on `kubernetes/kops` (`Apache-2.0`).
* **Cluster creation time & rolling-update duration:** `Unmeasured` inside the Sharbh benchmark harness.
* **CLI idle RSS:** Not applicable (one-shot provisioning CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `SECURITY.md`, `SECURITY_CONTACTS`, and NVD for current CVEs (no CVEs invented).
* **High-value state store target:** Compromise of the remote `kops` state store exposes cluster PKI metadata, node configs, and add-on settings.
* **Broad cloud IAM blast radius:** Provisioning roles can create, modify, or destroy VPCs, DNS zones, and production compute nodes.
* **Managed-K8s overlap:** Self-managed control-plane upgrades require more operator skill than cloud-managed Kubernetes services.

---

## Architectural Trade-offs and Limitations

* **Self-managed cloud control vs. `Kubespray`:** Deeply tailored to cloud VM/DNS APIs (`upup/`, `nodeup/`), whereas `Kubespray` relies on Ansible playbooks suited to bare-metal and mixed fleets.
* **Mature CLI vs. declarative `Cluster API`:** `kOps` remains easier for single-operator cloud bootstrap, while `Cluster API` standardizes reconciliation inside a management cluster.
* **External `Interop` vs. embedded provisioner:** Sharbh keeps cloud-cluster CLIs strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official `kubernetes` **`Apache-2.0`** CLI (`16,747` stars, `86` open issues). | Broad IAM and state-store blast radius if mismanaged. |
| Dual-track patches (`v1.37.0`/`v1.36.3`), `cloudmock/`, and `AGENTS.md`. | Higher ops burden than managed cloud Kubernetes. |

| Opportunities | Threats |
| :--- | :--- |
| Serves teams needing sovereign, customized cloud clusters. | Managed EKS/GKE/AKS absorb standard deployments. |
| `clusterapi/` bridge eases gradual migration paths. | `Kubespray` and `Karpenter` cover adjacent lifecycles. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `kOps` as a canonical self-managed cloud-Kubernetes **`Interop`** CLI beside `Kubespray` and `Cluster API` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | kOps (`v1.37.0`) | Kubespray (`v2.32.0`) | Cluster API (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI + `nodeup/`) | Python / Ansible | Go (K8s operators) | Pure Rust (`srx-verify`) |
| Primary focus | Cloud K8s CLI | Bare-metal/Ansible K8s | Declarative K8s | Local-first ADE |
| Idle RAM / footprint | N/A (CLI tool) | N/A (Ansible runner) | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS CLI; teams pay cloud VM/storage/DNS bills plus self-managed control-plane operations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants reproducible, Git-tracked self-managed Kubernetes clusters with full control-plane flags and add-on customization.
* **SRE / operator:** Wants synchronized patches (`v1.37.0`, `v1.36.3`), `channels/` guidance, and tiny backlog noise (`86` open issues).
* **Developer:** Wants stable remote test or staging clusters without owning cloud IAM or DNS configuration manually.
* **Switching costs and lock-in:** High — replacing a live production cluster provisioner requires parallel cluster rebuilds and workload cutovers.

---

## STRIDE Threat Model

| Category | Risk in kOps (`v1.37.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen cloud IAM creds drive `kops` CLI | Use short-lived OIDC/SSO roles in CI only |
| **Tampering** | Unreviewed state-store edit alters nodes | Version state store and require signed PR reviews |
| **Repudiation** | Untracked manual node-group mutation | Archive cloud audit and `kops` apply logs |
| **Information Disclosure** | Unencrypted state store leaks PKI certs | Enable KMS encryption and strict bucket ACLs |
| **Denial of Service** | Bad rolling update drains healthy nodes | Respect disruption budgets and canary groups |
| **Elevation of Privilege** | Developer workstation holds admin role | Keep admin provisioning roles strictly in remote CI |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Bad control-plane rolling update | High | Low | Cluster API disruption | Node/API health alert | Halt roll and restore etcd/previous spec |
| Compromised state-store bucket | High | Low | Cluster PKI exposure | Bucket access anomaly | Rotate keys/certs and rebuild cluster |
| `dns-controller/` drift | Medium | Medium | Broken API/service DNS | DNS probe failure | Reconcile records with `ExternalDNS`/cloud |
| Version skew vs. `channels/` | Medium | Medium | Add-on failure on boot | Upgrade dry-run fail | Align `v1.37.0`/`v1.36.3` channel pin |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Infrastructure teams running customized, self-managed Kubernetes clusters on cloud VMs. |
| **Positioning & Messaging** | Markets production-grade Kubernetes operations (`kops.sigs.k8s.io/`). |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes/kops` (`16,747` stars), GitHub releases, and docs site. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); no vendor lock-in. |
| **Sales Motion & Adoption Loop** | Decades of cloud-K8s trust and `4,716` forks sustain organic adoption. |
| **Ecosystem, Partnerships & Moats** | Official `kubernetes` org status, `86` open issues, and `clusterapi/` bridge. |
| **Retention, Expansion & Risks** | Managed cloud Kubernetes limits new greenfield growth outside custom control-plane needs. |

### Sharbh Counter-GTM Playbook

* **Zero local admin creds:** Keep developer workstations free of cloud cluster-provisioning keys.
* **Clean remote `Interop`:** Record cluster spec digests and upgraded tags in `srx-verify` (`ADR-0008`).
* **Neutral comparison:** Map `kOps`, `Kubespray`, and `Cluster API` side by side honestly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes kOps Effective Today

* Anchors official `kubernetes` **`Apache-2.0`** cluster lifecycle management (`16,747` stars, `4,716` forks, `86` open issues) with `v1.37.0`/`v1.36.3`, `cloudmock/`, and `SECURITY.md`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Runs `kOps` strictly in remote CI/ops contexts without embedding Go provisioners in `srxd` (`ADR-0008`).
* **Evidence hygiene:** Tracks state-store encryption reviews and pinned release tags inside `srx-verify`.
* **Complementary layering:** Pairs beside `Kubespray`, `Cluster API`, `ExternalDNS`, and `Karpenter` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Storing unencrypted cluster PKI state or admin kubeconfigs on developer laptops.
* Applying unreviewed live control-plane upgrades without canary validation.
* Granting permanent cloud-admin IAM credentials to interactive local workspaces.

---

## Primary Sources

* [kubernetes/kops Repository (Apache-2.0)](https://github.com/kubernetes/kops)
* [kOps Official Documentation](https://kops.sigs.k8s.io/)
* [kOps `v1.37.0` Release Notes](https://github.com/kubernetes/kops/releases/tag/v1.37.0)
* [kOps `LICENSE` (Apache-2.0)](https://github.com/kubernetes/kops/blob/master/LICENSE)
* [kOps `SECURITY.md`](https://github.com/kubernetes/kops/blob/master/SECURITY.md)

---

## Cross-References

* [Kubespray Dossier](../kubespray/README.md)
* [Cluster API Dossier](../cluster-api/README.md)
* [ExternalDNS Dossier](../external-dns/README.md)
* [Karpenter Dossier](../karpenter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
