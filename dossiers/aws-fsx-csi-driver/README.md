# AWS FSx for Lustre CSI Driver

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/aws-fsx-csi-driver](https://github.com/kubernetes-sigs/aws-fsx-csi-driver) *(legacy alias `aws/aws-fsx-csi-driver` redirects here)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.27.0`, `aws-sdk-go-v2 v1.47.8`, `service/fsx v1.74.11`, `feature/ec2/imds v1.20.8`) Kubernetes CSI driver for Amazon FSx for Lustre (`cmd/main.go`, `cmd/options/server_options.go`, `cmd/options/controller_options.go`, `pkg/cloud`, `pkg/driver`, `pkg/metrics`, `charts/`, `deploy/`, `docs/README.md`, `examples/`, `tester/`, `tests/`, `CHANGELOG-0.x.md`, `Dockerfile`, `Makefile`, `OWNERS`, `SECURITY_CONTACTS`, `THIRD-PARTY`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **AWS FSx for Lustre CSI Driver** (`kubernetes-sigs/aws-fsx-csi-driver`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/aws-fsx-csi-driver` | SPDX `Apache-2.0` | release `v1.12.0` | stars `145` | pushed `2026-11-13` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes CSI controller and node DaemonSet (`cmd/main.go`); installed via `charts/` or `deploy/`. |
| **TUI** | None | Headless Amazon FSx for Lustre CSI driver only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster storage driver; no bundled IDE extension. |
| **Web** | None | Documentation lives at `docs/README.md` (no root `README.md` present). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `145` stars, `106` forks, and `9` open issues on `kubernetes-sigs/aws-fsx-csi-driver` (`master` branch, HEAD `5ede23e58` committed `2026-11-13`).
* **Verified releases:** Latest chart **`helm-chart-aws-fsx-csi-driver-1.20.0`** (`2026-11-13`) and binary **`v1.12.0`** (`2026-11-12`), after `helm-chart-aws-fsx-csi-driver-1.19.0` (`2026-10-20`), `v1.11.0` (`2026-10-07`), `helm-chart-aws-fsx-csi-driver-1.18.0` (`2026-10-01`), and `v1.10.0` (`2026-08-05`).
* **CLI flags (`pflag`, `cmd/main.go`, `cmd/options/`):** `--version`, `--mode` (`all`, `controller`, `node`), `--endpoint`, `--http-endpoint` (Prometheus `/metrics`), `--metrics-cert-file`, `--metrics-key-file`, `--extra-tags`, `--logging-format` (JSON log format supported).
* **Legacy alias:** `aws/aws-fsx-csi-driver` redirects to `kubernetes-sigs/aws-fsx-csi-driver` (verified `2026-12-28`).
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)** and `THIRD-PARTY`; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Amazon FSx for Lustre CSI driver (`pkg/driver`, `pkg/cloud`):** Implements the CSI specification to provision, mount, and delete high-throughput POSIX FSx for Lustre filesystems for HPC and ML/AI workloads on Kubernetes.
* **Split operating modes (`--mode`):** Runs in `all`, `controller`, or `node` mode via `pflag` options (`cmd/options/server_options.go`).
* **TLS-capable Prometheus metrics (`pkg/metrics`):** Serves `/metrics` on `--http-endpoint` with optional TLS via `--metrics-cert-file` and `--metrics-key-file`; controller mode registers AWS API metrics.
* **Resource tagging (`--extra-tags`):** Attaches custom AWS tags to dynamically provisioned FSx filesystems for cost allocation and governance.
* **Structured JSON logging (`logsapi.JSONLogFormat`):** Supports structured JSON logs alongside Kubernetes `featuregate` integration (`cmd/main.go`).
* **AWS SDK v2 (`v1.47.8`, `service/fsx v1.74.11`, `feature/ec2/imds v1.20.8`):** Uses modern AWS SDK v2 clients on `go 1.27.0`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `AWS FSx for Lustre CSI Driver` strictly as an optional external AWS HPC/ML storage **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    K8s["EKS StorageClass (HPC / ML)"] --> Ctrl["aws-fsx-csi-driver (--mode=controller v1.12.0)"]
    Ctrl --> FSx["Amazon FSx for Lustre"]
    Node["aws-fsx-csi-driver (--mode=node)"] --> FSx
    Ctrl --> Metrics["Prometheus /metrics (optional TLS)"]
    Sharbh["Sharbh / srx-verify (Storage Interop)"] --> Ctrl
```

---

## Release Notes and Feature Evolution

* **`helm-chart-aws-fsx-csi-driver-1.20.0` (`2026-11-13`) & `v1.12.0` (`2026-11-12`, pushed `2026-11-13`, `145` stars, `Apache-2.0`):** Latest chart and binary releases; full changelog tracked inside `CHANGELOG-0.x.md`.
* **`helm-chart-aws-fsx-csi-driver-1.19.0` (`2026-10-20`) & `v1.11.0` (`2026-10-07`):** Prior release pair following `helm-chart-aws-fsx-csi-driver-1.18.0` (`2026-10-01`) and `v1.10.0` (`2026-08-05`).
* **Consistent monthly cadence:** `v1.10.0` -> `v1.11.0` -> `v1.12.0` across August–November `2026`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `deploy/`, `docs/README.md`, `examples/`, and `StorageClass` parameters.
* **Key flags:** `--version`, `--mode` (`all`, `controller`, `node`), `--endpoint`, `--http-endpoint`, `--metrics-cert-file`, `--metrics-key-file`, `--extra-tags`, `--logging-format`.
* **Security scope:** Scope controller IAM roles narrowly to FSx provisioning, enable TLS on `--http-endpoint` (`--metrics-cert-file`, `--metrics-key-file`), apply `--extra-tags` for cost tracking, pin `v1.12.0` digests, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless Kubernetes CSI driver.

---

## Developer Workflow Analysis

1. **Install driver (`v1.12.0` / chart `1.20.0`):** Deploy controller and node DaemonSets via `charts/` on EKS with scoped IAM roles.
2. **Tag & monitor:** Set `--extra-tags` for cost governance and configure `--http-endpoint` with TLS certs for `/metrics`.
3. **Provision FSx for Lustre:** Bind HPC/ML training pods via `StorageClass` parameters and `docs/README.md`.
4. **Archive receipts:** Store `v1.12.0` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `145` stars, `106` forks, and `9` open issues on `kubernetes-sigs/aws-fsx-csi-driver` (`Apache-2.0`).
* **Mount / Lustre throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go CSI controller and node DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/aws-fsx-csi-driver`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` and `THIRD-PARTY` without a root `SECURITY.md`.
* **No root `README.md`:** Primary documentation sits inside `docs/README.md`, slightly hiding onboarding details on GitHub's landing view.
* **AWS HPC cost & IAM blast radius:** Dynamic FSx for Lustre filesystems carry high minimum hourly cost if leaked or untagged (`--extra-tags`).

---

## Architectural Trade-offs and Limitations

* **FSx for Lustre CSI vs. `aws-efs-csi-driver`:** Optimized for high-throughput parallel POSIX ML/HPC workloads rather than general-purpose elastic NFS shares.
* **AWS-only lock-in:** Coupled directly to Amazon FSx APIs (`service/fsx v1.74.11`) and EC2/EKS networking.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `v1.12.0`, zero advisories. | AWS-only; no root `README.md` or `SECURITY.md`. |
| TLS metrics, JSON logs, Go `1.27.0`, `--extra-tags`. | High cloud cost for orphaned FSx filesystems. |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for EKS AI/ML training clusters. | High AWS cost spikes from misconfigured `StorageClass`. |
| Steady monthly release cadence (`v1.10`–`v1.12`). | Privileged node mount pods require strict RBAC. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `AWS FSx for Lustre CSI Driver` strictly as an optional external AWS HPC/ML **`Interop`** target with `--extra-tags` and TLS metrics (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | aws-fsx-csi (`v1.12.0`) | aws-efs-csi | aws-ebs-csi (`v1.70.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI Driver) | Go (CSI Driver) | Go (CSI Driver) | Pure Rust (`srx-verify`) |
| Primary role | FSx for Lustre HPC/ML CSI | Elastic NFS RWX CSI | EBS block storage CSI | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay significant Amazon FSx for Lustre capacity/throughput bills and manage driver updates.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **ML / HPC platform engineer:** Provisions parallel POSIX FSx for Lustre scratch volumes for distributed training jobs on EKS (`v1.12.0`).
* **FinOps / SRE operator:** Tags provisioned filesystems via `--extra-tags` and monitors API metrics over TLS `/metrics`.
* **Switching costs and lock-in:** High — tied directly to Amazon FSx for Lustre, S3 data repositories, and AWS VPC networking.

---

## STRIDE Threat Model

| Category | Risk in aws-fsx-csi (`v1.12.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen static AWS credentials | Use IRSA / EKS Pod Identity (no static keys) |
| **Tampering** | Unauthorized FSx create/delete calls | Scope controller IAM policy to tagged resources |
| **Repudiation** | Missing audit of driver patch level | Record `v1.12.0` digests inside `srx-verify` |
| **Information Disclosure** | Unencrypted metrics endpoint scrape | Enable `--metrics-cert-file` & `--metrics-key-file` |
| **Denial of Service** | Orphaned FSx quota/cost exhaustion | Set `--extra-tags` & automated cleanup alerts |
| **Elevation of Privilege** | Privileged Lustre client mount pod | Restrict host mounts & pin `v1.12.0` digest |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Orphaned FSx filesystem | High | Medium | High ongoing AWS bill | `--extra-tags` cost report | Delete stale FSx via `Delete` policy |
| Unencrypted `/metrics` | Low | Medium | Internal metric disclosure | Config audit | Supply TLS cert/key flags |
| Lustre mount failure | High | Low | ML training job stalls | Node plugin JSON logs | Verify VPC security groups & kernel client |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | ML/AI and HPC platform engineers running EKS clusters needing parallel POSIX storage. |
| **Positioning & Messaging** | Official AWS/Kubernetes SIG CSI driver for Amazon FSx for Lustre. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/aws-fsx-csi-driver` (`145` stars), Helm (`1.20.0`), and EKS add-ons. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); monetized via Amazon FSx for Lustre usage. |
| **Sales Motion & Adoption Loop** | Adopted directly for EKS distributed training and HPC reference stacks. |
| **Ecosystem, Partnerships & Moats** | AWS SDK v2, TLS metrics, JSON logging, steady `v1.10`–`v1.12` releases, zero advisories. |
| **Retention, Expansion & Risks** | AWS cloud lock-in and high cost of unmanaged FSx filesystems. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave AWS HPC CSI drivers external.
* **Verified storage `Interop`:** Record `v1.12.0` digests inside `srx-verify` (`ADR-0008`).
* **Cost & TLS hygiene:** Require `--extra-tags` and TLS metrics flags inside policy checks.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes AWS FSx for Lustre CSI Driver Effective Today

* Offers the official **`Apache-2.0`** FSx for Lustre CSI driver (`v1.12.0`, `145` stars, `106` forks, `9` open issues) with AWS SDK v2, Go `1.27.0`, TLS-capable `/metrics`, JSON logging, `--extra-tags`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps AWS HPC storage CSI drivers strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v1.12.0` and chart `1.20.0` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `aws-ebs-csi-driver`, `aws-efs-csi-driver`, and `external-provisioner`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Provisioning high-cost dynamic cloud filesystems without mandatory cost-allocation tags (`--extra-tags`).
* Exposing unencrypted Prometheus endpoints or lacking a root `README.md` / `SECURITY.md`.
* Embedding cloud-specific Go CSI drivers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/aws-fsx-csi-driver Repository (Apache-2.0)](https://github.com/kubernetes-sigs/aws-fsx-csi-driver)
* [aws-fsx-csi-driver `v1.12.0` Release Notes](https://github.com/kubernetes-sigs/aws-fsx-csi-driver/releases/tag/v1.12.0)
* [aws-fsx-csi-driver Helm Chart `1.20.0` Release](https://github.com/kubernetes-sigs/aws-fsx-csi-driver/releases/tag/helm-chart-aws-fsx-csi-driver-1.20.0)
* [aws-fsx-csi-driver `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/aws-fsx-csi-driver/blob/master/SECURITY_CONTACTS)
* [aws-fsx-csi-driver `docs/README.md`](https://github.com/kubernetes-sigs/aws-fsx-csi-driver/blob/master/docs/README.md)

---

## Cross-References

* [AWS EBS CSI Driver Dossier](../aws-ebs-csi-driver/README.md)
* [AWS EFS CSI Driver Dossier](../aws-efs-csi-driver/README.md)
* [External Provisioner Dossier](../external-provisioner/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
