# Kubespray

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/kubespray](https://github.com/kubernetes-sigs/kubespray) *(alias `kubernetes-incubator/kubespray`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Ansible / YAML / Python** Kubernetes cluster-deployment playbooks (`roles/`, `playbooks/`, `inventory/`, `extra_playbooks/`, `cluster.yml`, `scale.yml`, `upgrade-cluster.yml`, `recover-control-plane.yml`, `remove-node.yml`, `reset.yml`, `ansible.cfg`, `galaxy.yml`, `requirements.txt`, `Dockerfile`, `pipeline.Dockerfile`, `Vagrantfile`, `contrib/`, `docs/`, `library/`, `plugins/`, `scripts/`, `test-infra/`, `tests/`, `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `SECURITY_CONTACTS`, `.ansible-lint`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kubespray** (`kubernetes-sigs/kubespray`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/kubespray` | SPDX `Apache-2.0` | release `v2.32.0` | stars `18,909` | pushed `2026-12-26` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Driven via `ansible-playbook` against `cluster.yml`, `scale.yml`, `upgrade-cluster.yml`, and `recover-control-plane.yml`. |
| **TUI** | None | Headless Ansible automation and YAML inventory workflow only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `.editorconfig`, `.ansible-lint`, `.yamllint`, and `.pre-commit-config.yaml`. |
| **Web** | None | Docs hosted in `docs/` (`index.html`, `_config.yml`). |
| **Mobile** | None | Server/bare-metal Kubernetes provisioning playbooks only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `18,909` stars, `6,941` forks, and `104` open issues on `kubernetes-sigs/kubespray` (`master` branch).
* **Verified releases:** `v2.32.0` (`2026-09-22`), `v2.31.0` (`2026-04-25`), `v2.26.1` (`2026-04-13`), and `v2.30.0` (`2026-01-29`), pushed `2026-12-26`.
* **Containerized & CI runners:** Ships `Dockerfile`, `pipeline.Dockerfile`, `Vagrantfile`, `.gitlab-ci.yml`, `galaxy.yml`, and `requirements.txt`.
* **Lifecycle playbooks:** Dedicated root playbooks for `cluster.yml`, `scale.yml`, `upgrade-cluster.yml`, `recover-control-plane.yml`, `remove-node.yml`, and `reset.yml`.

---

## Core Concepts and Technical Mechanisms

* **Modular Ansible roles (`roles/`, `playbooks/`, `extra_playbooks/`):** Composes OS prep, container runtimes, etcd, control plane, CNIs, and add-ons into reusable Ansible roles.
* **Full day-two playbook set (`cluster.yml`, `scale.yml`, `upgrade-cluster.yml`, `recover-control-plane.yml`, `remove-node.yml`, `reset.yml`):** Covers install, scaling, upgrades, recovery, node removal, and destructive teardown.
* **Inventory-driven topology (`inventory/`, `ansible.cfg`):** Separates host groups, variables, and cluster secrets cleanly from core role definitions.
* **Collection packaging (`galaxy.yml`, `requirements.txt`):** Supports Ansible collection workflows and pinned Python runner dependencies.
* **Containerized runner (`Dockerfile`, `pipeline.Dockerfile`):** Runs playbooks inside reproducible CI containers rather than ad-hoc laptop Python environments.
* **Custom Ansible extensions (`library/`, `plugins/`, `contrib/`):** Houses specialized modules and community integrations outside upstream defaults.
* **Lint & quality hygiene (`.ansible-lint`, `.yamllint`, `.pre-commit-config.yaml`):** Validates playbooks and YAML style automatically on PRs.
* **Local lab fixture (`Vagrantfile`):** Reproduces multi-node cluster tests safely inside disposable VMs.
* **Multi-branch patch support (`v2.32.0`, `v2.31.0`, `v2.26.1`):** Backports critical maintenance fixes into older release lines alongside current `v2.32.x`.
* **Official SIG stewardship (`OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `SECURITY_CONTACTS`):** Sustains `18,909` stars and `6,941` forks with only `104` open issues.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer machines free of Ansible/Python cluster-provisioning stacks, and classifies **`Apache-2.0`** `Kubespray` strictly as an optional remote bare-metal/VM **`Interop`** tool (`ADR-0008`).

```mermaid
flowchart LR
    Inv["inventory/ & Git Vars"] --> KS["Kubespray Playbooks (v2.32.0)"]
    Roles["roles/ & pipeline.Dockerfile"] --> KS
    KS --> Hosts["Bare-Metal / VM Linux Hosts"]
    BM["Tinkerbell / Metal3 (Provisioning Peers)"] --> Hosts
    Sharbh["Sharbh / srx-verify (Remote Ansible Interop)"] --> KS
```

---

## Release Notes and Feature Evolution

* **`v2.32.0` (`2026-09-22`, pushed `2026-12-26`, `18,909` stars, `Apache-2.0`):** Follows `v2.31.0` (`2026-04-25`), `v2.26.1` backport (`2026-04-13`), and `v2.30.0` (`2026-01-29`).
* **Massive community reach (`6,941` forks, `104` open issues):** One of the highest-forked Kubernetes SIG repos, with remarkably tight open-issue count.
* **Clean org lineage:** Legacy `kubernetes-incubator/kubespray` redirects cleanly to `kubernetes-sigs/kubespray`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `inventory/` group/host vars, `ansible.cfg`, `requirements.txt`, `galaxy.yml`, `Dockerfile`, and `pipeline.Dockerfile`.
* **Security scope:** Never commit unencrypted SSH keys or cluster tokens inside `inventory/`, run playbooks from locked-down `pipeline.Dockerfile` CI runners, guard `reset.yml` strictly against accidental production execution, and validate upgrades in `Vagrantfile` or staging first.
* **Keybindings:** None; headless Ansible CLI automation.

---

## Developer Workflow Analysis

1. **Pin release branch:** Select `v2.32.0` (matching the target OS and Kubernetes minor version) inside an isolated runner image.
2. **Author `inventory/`:** Review host groups, CNI choice, and encrypted secret refs in Git before running `cluster.yml`.
3. **Rehearse upgrades:** Test `upgrade-cluster.yml` and `recover-control-plane.yml` on non-production nodes before rolling production.
4. **Archive lifecycle receipts:** Record pinned `v2.32.0` tags and playbook run digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `18,909` stars, `6,941` forks, and `104` open issues on `kubernetes-sigs/kubespray` (`Apache-2.0`).
* **Provisioning runtime & upgrade duration:** `Unmeasured` inside the Sharbh benchmark harness.
* **Runner idle RSS:** Not applicable (one-shot Ansible container runner).

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `SECURITY_CONTACTS`, and NVD for current CVEs (no CVEs invented).
* **Destructive `reset.yml` hazard:** Running teardown playbooks against the wrong `inventory/` wipes production etcd and cluster state immediately.
* **Privileged SSH/sudo access:** Ansible runners hold root-level SSH credentials across every cluster node simultaneously.
* **Ansible execution speed:** Sequential SSH/Python task runs over large bare-metal fleets take significantly longer than immutable image provisioning (`Metal3`/`Tinkerbell`).

---

## Architectural Trade-offs and Limitations

* **Air-gapped bare-metal portability vs. speed:** Works across almost any Linux host without cloud APIs, yet runs slower than cloud-native `kOps` or immutable OS images.
* **Mutable Ansible roles vs. declarative `Cluster API`:** Familiar to ops teams already running Ansible, though drift creeps in if manual host edits occur.
* **External `Interop` vs. embedded runner:** Sharbh keeps Python/Ansible tooling strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Massive `kubernetes-sigs` **`Apache-2.0`** adoption (`18,909` stars, `6,941` forks). | Requires privileged SSH root access and Python/Ansible runners. |
| Full day-two playbooks (`upgrade`, `recover`, `scale`) and `104` open issues. | Slower and more mutable than immutable OS/CAPI workflows. |

| Opportunities | Threats |
| :--- | :--- |
| Gold standard for air-gapped, on-prem, and sovereign Kubernetes. | `Cluster API` + `Metal3`/Talos shift teams toward immutable installs. |
| `pipeline.Dockerfile` eases reproducible CI execution. | Cloud-managed clusters shrink DIY demand in public clouds. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kubespray` as the canonical bare-metal/air-gapped Ansible **`Interop`** tool beside `kOps` and `Cluster API` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Kubespray (`v2.32.0`) | kOps (`v1.37.0`) | Cluster API (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Python / Ansible | Go (CLI + `nodeup/`) | Go (K8s operators) | Pure Rust (`srx-verify`) |
| Primary focus | Bare-metal/Ansible K8s | Cloud K8s CLI | Declarative K8s | Local-first ADE |
| Idle RAM / footprint | N/A (Ansible runner) | N/A (CLI tool) | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS playbooks; teams pay host hardware/VM bills and Ansible upgrade/recovery engineering labor.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants portable **`Apache-2.0`** bare-metal and air-gapped Kubernetes deployment across heterogeneous Linux fleets.
* **SRE / operator:** Wants battle-tested `upgrade-cluster.yml` and `recover-control-plane.yml` playbooks with tiny issue backlog (`104`).
* **Developer:** Wants consistent on-prem staging clusters without maintaining custom shell installers.
* **Switching costs and lock-in:** High — migrating a live bare-metal fleet from Ansible roles to `Cluster API` or immutable images requires staged rebuilds.

---

## STRIDE Threat Model

| Category | Risk in Kubespray (`v2.32.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen SSH key runs playbooks on prod hosts | Use short-lived SSH certs in locked-down CI only |
| **Tampering** | Malicious edit to `roles/` or `inventory/` | Review `inventory/` and pinned tags via signed PRs |
| **Repudiation** | Unlogged manual `ansible-playbook` run | Execute strictly from audited `pipeline.Dockerfile` CI |
| **Information Disclosure** | Secrets committed plaintext in `inventory/` | Encrypt vars externally and scan commits |
| **Denial of Service** | `reset.yml` targets wrong production inventory | Require explicit CI guard and manual approval |
| **Elevation of Privilege** | Compromised runner owns root on all nodes | Isolate runner network and rotate SSH certs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Accidental `reset.yml` on prod | High | Low | Total cluster wipe | CI approval gate | Rebuild from backups and lock prod env |
| Partial `upgrade-cluster.yml` fail | High | Medium | Skewed control plane | Playbook exit error | Re-run safely or use `recover-control-plane.yml` |
| Unencrypted SSH key leak | High | Low | Fleet root compromise | Secret scan alert | Revoke SSH keys and rotate host trust |
| `requirements.txt` version drift | Medium | Medium | Ansible module failure | CI runner build fail | Run pinned `pipeline.Dockerfile` container |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | On-prem, enterprise, telecom, and air-gapped teams deploying self-managed Kubernetes. |
| **Positioning & Messaging** | Markets production-ready Kubernetes deployment via Ansible (`kubernetes-sigs/kubespray`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`18,909` stars, `6,941` forks), `galaxy.yml`, and containers. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); enterprise integrators sell managed services on top. |
| **Sales Motion & Adoption Loop** | Familiar Ansible YAML wins ops teams migrating off bespoke bash scripts. |
| **Ecosystem, Partnerships & Moats** | Official `kubernetes-sigs` brand, `6,941` forks, and deep bare-metal CNI/runtime matrix. |
| **Retention, Expansion & Risks** | Immutable OS + `Cluster API` (`Metal3`) gradually challenge mutable Ansible installs. |

### Sharbh Counter-GTM Playbook

* **Zero local Ansible/Python bloat:** Keep developer workstations free of cluster-provisioning runners.
* **Clean remote `Interop`:** Record pinned `v2.32.0` tags and CI run receipts in `srx-verify` (`ADR-0008`).
* **Safety guardrails:** Warn explicitly about `reset.yml` blast radius and root SSH key handling.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kubespray Effective Today

* Anchors official `kubernetes-sigs` **`Apache-2.0`** Ansible Kubernetes deployment (`18,909` stars, `6,941` forks, `104` open issues) with `v2.32.0` and full day-two playbooks.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps Ansible/Python playbooks strictly out-of-process inside remote CI (`ADR-0008`).
* **Evidence hygiene:** Tracks pinned `v2.32.0` container tags and inventory review receipts inside `srx-verify`.
* **Complementary layering:** Pairs beside `kOps`, `Cluster API`, `Tinkerbell`, and `Metal3` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Holding long-lived root SSH keys for production nodes on developer laptops.
* Committing plaintext secrets inside `inventory/` variables.
* Running unguarded destructive `reset.yml` playbooks outside approved CI pipelines.

---

## Primary Sources

* [kubernetes-sigs/kubespray Repository (Apache-2.0)](https://github.com/kubernetes-sigs/kubespray)
* [Kubespray `v2.32.0` Release Notes](https://github.com/kubernetes-sigs/kubespray/releases/tag/v2.32.0)
* [Kubespray `LICENSE` (Apache-2.0)](https://github.com/kubernetes-sigs/kubespray/blob/master/LICENSE)
* [Kubespray `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/kubespray/blob/master/SECURITY_CONTACTS)
* [Kubespray `RELEASE.md`](https://github.com/kubernetes-sigs/kubespray/blob/master/RELEASE.md)

---

## Cross-References

* [kOps Dossier](../kops/README.md)
* [Cluster API Dossier](../cluster-api/README.md)
* [Tinkerbell Dossier](../tinkerbell/README.md)
* [Metal3 Dossier](../metal3/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
