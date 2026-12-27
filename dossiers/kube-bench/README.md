# kube-bench

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [aquasecurity/kube-bench](https://github.com/aquasecurity/kube-bench)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** CIS Kubernetes Benchmark audit CLI and Job runner (`main.go`, `cmd/`, `check/`, `cfg/`, `internal/`, `fipsonly.go`, `Dockerfile`, `Dockerfile.ubi`, `Dockerfile.fips.ubi`, `job.yaml`, `job-eks.yaml`, `job-eks-asff.yaml`, `job-eks-stig.yaml`, `job-aks.yaml`, `job-gke.yaml`, `job-ack.yaml`, `job-iks.yaml`, `job-tkgi.yaml`, `job-master.yaml`, `job-node.yaml`, `docs/`, `mkdocs.yml`, `integration/`, `hack/`, `helper_scripts/`, `hooks/`, `entrypoint.sh`, `makefile`, `CONTRIBUTING.md`, `OWNERS`, `codecov.yml`, `.goreleaser.yml`, `.golangci.yaml`, `.yamllint.yaml`, `NOTICE`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **kube-bench** (`aquasecurity/kube-bench`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `aquasecurity/kube-bench` | SPDX `Apache-2.0` | release `v0.17.0` | stars `8,322` | pushed `2026-12-14` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `kube-bench` Go CLI (`main.go`, `cmd/`) plus Kubernetes `Job` manifests (`job.yaml` and cloud variants). |
| **TUI** | None | Headless benchmark CLI and batch `Job` runner only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster security-audit CLI; no bundled IDE extension. |
| **Web** | None | Documentation built from `docs/` via `mkdocs.yml`. |
| **Mobile** | None | Server/cluster compliance audit tool only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `8,322` stars, `1,369` forks, and `73` open issues on `aquasecurity/kube-bench` (`main` branch).
* **Verified releases:** `v0.17.0` (`2026-11-30`), `v0.16.0` (`2026-08-05`), `v0.15.6` (`2026-06-01`), and `v0.15.5` (`2026-05-20`), pushed `2026-12-14`.
* **No root `SECURITY.md` observed:** Top-level tree check returned `LICENSE`, `NOTICE`, `OWNERS`, `CONTRIBUTING.md`, `README.md`, `fipsonly.go`, `Dockerfile.fips.ubi`, and `Dockerfile.ubi`, with no root `SECURITY.md` visible.
* **Managed-cluster Job presets:** Ships ready-made manifests for EKS, EKS-ASFF, EKS-STIG, AKS, GKE, ACK, IKS, TKGI, master, and node audits.

---

## Core Concepts and Technical Mechanisms

* **CIS check engine (`check/`, `cfg/`, `internal/`):** Evaluates control-plane and worker-node configurations against declarative YAML benchmark profiles (`cfg/`).
* **Provider-specific Job manifests (`job-eks.yaml`, `job-eks-asff.yaml`, `job-eks-stig.yaml`, `job-aks.yaml`, `job-gke.yaml`):** Covers managed cloud Kubernetes distributions alongside `job-ack.yaml`, `job-iks.yaml`, and `job-tkgi.yaml`.
* **Role-split audit runs (`job-master.yaml`, `job-node.yaml`, `job.yaml`):** Separates control-plane checks from worker-node checks for least-privilege scheduling.
* **FIPS build variants (`fipsonly.go`, `Dockerfile.fips.ubi`, `Dockerfile.ubi`):** Supports regulated government and enterprise container baselines.
* **Go CLI entrypoint (`main.go`, `cmd/`, `.goreleaser.yml`):** Packages standalone cross-platform binaries for direct node execution or CI jobs.
* **Attribution & license hygiene (`LICENSE`, `NOTICE`):** Documents **`Apache-2.0`** distribution alongside Aqua Security notices.
* **Active quarterly cadence (`v0.17.0`, `v0.16.0`, `v0.15.6`):** Tracks new CIS Kubernetes Benchmark updates consistently through `2026`.
* **Clean backlog (`73` open issues, `8,322` stars):** Strong ratio shows focused, well-maintained single-purpose scope.
* **Validation & lint checks (`integration/`, `.golangci.yaml`, `.yamllint.yaml`, `codecov.yml`):** Tests Go code and YAML benchmark definitions continuously.
* **Helper scripts (`hack/`, `helper_scripts/`, `hooks/`, `entrypoint.sh`):** Supports container packaging and release checks inside upstream CI.
* **Why Sharbh uses it as Interop:** Sharbh keeps CIS node-audit Jobs and host-filesystem mounts strictly on target clusters, and classifies **`Apache-2.0`** `kube-bench` as an optional remote security-verification **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Cfg["cfg/ CIS Benchmark YAML"] --> CLI["kube-bench CLI (v0.17.0)"]
    CLI --> Jobs["job-eks/aks/gke/master/node.yaml"]
    Jobs --> Nodes["Kubernetes Control Plane & Nodes"]
    KA["KubeArmor & Trivy (Peers)"] --> Nodes
    Sharbh["Sharbh / srx-verify (Compliance Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v0.17.0` (`2026-11-30`, pushed `2026-12-14`, `8,322` stars, `Apache-2.0`):** Latest minor update after `v0.16.0` (`2026-08-05`), `v0.15.6` (`2026-06-01`), and `v0.15.5` (`2026-05-20`).
* **Strong maintenance signal:** Four tagged releases inside seven months with only `73` open issues across `8,322` stars.
* **Enterprise compliance focus:** Continues shipping `Dockerfile.fips.ubi`, `job-eks-asff.yaml`, and `job-eks-stig.yaml` presets.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `cfg/` benchmark YAML, `job*.yaml` manifests, `fipsonly.go`, `mkdocs.yml`, `.goreleaser.yml`, and `makefile`.
* **Security scope:** Run `kube-bench` Jobs as ephemeral short-lived audits with read-only host mounts, delete completed Job pods and sensitive output logs promptly, verify `v0.17.0` release integrity, and note the absent root `SECURITY.md` file when routing disclosures.
* **Keybindings:** None; headless CLI and Kubernetes batch `Job`.

---

## Developer Workflow Analysis

1. **Select target profile:** Match cluster provider (`job-eks.yaml`, `job-aks.yaml`, `job-gke.yaml`, or `job.yaml`) and CIS version in `cfg/`.
2. **Execute ephemeral audit:** Run `kube-bench` `v0.17.0` via short-lived Kubernetes `Job` using read-only host paths.
3. **Export findings:** Collect structured pass/fail/warn summaries into compliance evidence stores.
4. **Archive audit receipts:** Record benchmark profile version, Job digest, and remediation status inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `8,322` stars, `1,369` forks, and `73` open issues on `aquasecurity/kube-bench` (`Apache-2.0`).
* **Full-cluster CIS scan runtime:** `Unmeasured` inside the Sharbh benchmark harness.
* **Audit Job peak RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories and NVD for current CVEs (no CVEs invented). Also note no root `SECURITY.md` appeared in the `HEAD` tree listing.
* **Privileged host mounts:** Node audit Jobs read sensitive host config files and require read-only, ephemeral scheduling.
* **Point-in-time drift:** Static CIS checks pass at scan time without preventing later runtime configuration changes.
* **False-positive tuning:** Managed providers (`EKS`, `AKS`, `GKE`) hide control-plane flags, requiring provider-specific `job-*.yaml` presets.

---

## Architectural Trade-offs and Limitations

* **Point-in-time CIS audit vs. runtime enforcement:** Verifies static node/API settings cleanly without kernel LSM risk, complementing inline tools like `KubeArmor` and `Tetragon`.
* **Focused Go binary vs. broad security suite:** Excels strictly at CIS Kubernetes Benchmarks (`73` open issues) rather than SBOM or container vulnerability scanning (`Trivy`).
* **External `Interop` vs. embedded runtime:** Sharbh keeps cluster compliance Jobs strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Widely adopted **`Apache-2.0`** CIS tool (`8,322` stars, `73` issues). | No root `SECURITY.md` observed in repository listing. |
| Active `v0.17.0` cadence, FIPS UBI builds, cloud Job presets. | Point-in-time scans require scheduling for drift detection. |

| Opportunities | Threats |
| :--- | :--- |
| Natural companion to `Trivy` and `KubeArmor` in CI/CD. | Cloud-native CSPM consoles bundle similar CIS checks. |
| `job-eks-asff.yaml` and `job-eks-stig.yaml` fit regulated ops. | Host-mount Jobs need tight cleanup and RBAC guards. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `kube-bench` as a standard remote CIS compliance **`Interop`** runner beside `Trivy` and `KubeArmor` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | kube-bench (`v0.17.0`) | Trivy (Peer) | KubeArmor (`v1.7.8`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI + Jobs) | Go (scanner CLI) | Go / eBPF / LSM | Pure Rust (`srx-verify`) |
| Primary focus | CIS K8s benchmarks | Image/IaC/vuln scan | Inline LSM enforcement | Local-first ADE |
| Idle RAM / footprint | N/A (batch Job/CLI) | N/A (scanner CLI) | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund scheduled Job compute, evidence retention, and remediation engineering.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security engineer:** Wants repeatable CIS Kubernetes Benchmark checks across self-managed and cloud clusters (`EKS`, `AKS`, `GKE`).
* **Compliance operator:** Wants FIPS UBI containers (`Dockerfile.fips.ubi`), STIG/ASFF presets, and clear pass/fail output.
* **Developer / platform engineer:** Wants fast pre-launch cluster hardening checks without complex persistent daemons.
* **Switching costs and lock-in:** Low — ephemeral CLI/Job runner with standard YAML `cfg/` rules and zero lock-in state.

---

## STRIDE Threat Model

| Category | Risk in kube-bench (`v0.17.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered benchmark image reports false passes | Pin signed `v0.17.0` image digests |
| **Tampering** | Modified `cfg/` skips critical CIS checks | Store immutable `cfg/` hashes in Git |
| **Repudiation** | Missing record of who ran cluster audit | Archive signed Job receipts in `srx-verify` |
| **Information Disclosure** | Host-mount Job exposes node configs | Mount read-only and delete Jobs after export |
| **Denial of Service** | Unthrottled node-wide scan spikes I/O | Schedule off-peak with resource limits |
| **Elevation of Privilege** | Persistent audit pod abused for host reads | Run ephemeral Jobs with no write mounts |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Wrong cloud Job preset | Low | Medium | Noisy false failures | Profile mismatch check | Select matching `job-*.yaml` |
| Orphaned host-mount Job | High | Medium | Lingering read exposure | Cluster Job TTL audit | Enforce TTL cleanup after run |
| Missing `SECURITY.md` delay | Low | Low | Slower advisory routing | Security review | Use Aqua/GitHub private advisory |
| Outdated CIS `cfg/` map | Medium | Medium | Missed new K8s checks | Release version watch | Upgrade to `v0.17.0` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security, compliance, and platform engineering teams running production Kubernetes clusters. |
| **Positioning & Messaging** | Markets de facto CIS Kubernetes Benchmark checker from Aqua Security. |
| **Distribution & Acquisition Channels** | Distributed via `aquasecurity/kube-bench` (`8,322` stars), GitHub releases, and container images. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Aqua embeds compliance inside commercial products. |
| **Sales Motion & Adoption Loop** | Adopted immediately during SOC 2, ISO 27001, STIG, and CIS cluster readiness audits. |
| **Ecosystem, Partnerships & Moats** | `8,322` stars, `1,369` forks, cloud-provider presets (`EKS`/`AKS`/`GKE`), and FIPS builds. |
| **Retention, Expansion & Risks** | Commercial CSPM suites absorb periodic compliance reporting alongside `Trivy`. |

### Sharbh Counter-GTM Playbook

* **Zero persistent audit pods:** Trigger ephemeral read-only `kube-bench` runs only on target clusters.
* **Clean remote `Interop`:** Record pinned `v0.17.0` outputs and `cfg/` revisions inside `srx-verify` (`ADR-0008`).
* **Disclosure candor:** Note the missing root `SECURITY.md` transparently in compliance dossiers.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes kube-bench Effective Today

* Offers the leading **`Apache-2.0`** CIS Kubernetes Benchmark CLI/Job runner (`8,322` stars, `73` open issues) with active `v0.17.0` releases, FIPS UBI builds, and cloud presets.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves privileged host-mount audit Jobs strictly out-of-process (`ADR-0008`).
* **Receipt integrity:** Stores pinned benchmark tags, `cfg/` versions, and scan outcomes in `srx-verify`.
* **Security pairing:** Complements `Trivy` and `KubeArmor` dossiers inside Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Leaving host-mount audit `Job` pods running indefinitely inside clusters.
* Executing unpinned container images for compliance checks.
* Treating static pass results as continuous runtime enforcement.

---

## Primary Sources

* [aquasecurity/kube-bench Repository (Apache-2.0)](https://github.com/aquasecurity/kube-bench)
* [kube-bench `v0.17.0` Release Notes](https://github.com/aquasecurity/kube-bench/releases/tag/v0.17.0)
* [kube-bench `LICENSE` (Apache-2.0)](https://github.com/aquasecurity/kube-bench/blob/main/LICENSE)
* [kube-bench `NOTICE`](https://github.com/aquasecurity/kube-bench/blob/main/NOTICE)

---

## Cross-References

* [Trivy Dossier](../trivy/README.md)
* [KubeArmor Dossier](../kubearmor/README.md)
* [K3s / kind / Cilium / Tetragon / Prometheus Dossier](../k3s-kind-cilium-tetragon-prometheus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
