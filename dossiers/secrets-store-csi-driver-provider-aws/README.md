# Secrets Store CSI Driver Provider AWS

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [aws/secrets-store-csi-driver-provider-aws](https://github.com/aws/secrets-store-csi-driver-provider-aws)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.11`, `aws-sdk-go-v2 v1.48.0`) AWS Secrets Manager and Systems Manager Parameter Store plugin for Secrets Store CSI Driver (`main.go`, `provider/`, `server/`, `credential_provider/`, `charts/`, `deployment/`, `examples/`, `tests/`, `utils/`, `CODEOWNERS`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `Dockerfile`, `Makefile`, `NOTICE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Secrets Store CSI Driver Provider AWS** (`aws/secrets-store-csi-driver-provider-aws`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `aws/secrets-store-csi-driver-provider-aws` | SPDX `Apache-2.0` | release `4.0.0` | stars `601` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster node DaemonSet gRPC provider plugin (`main.go`); installed via `charts/` or `deployment/`. |
| **TUI** | None | Headless Kubernetes secrets-store CSI provider only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster secrets plugin; no bundled IDE extension. |
| **Web** | None | Docs and examples under `README.md` and `examples/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `601` stars, `177` forks, and `28` open issues on `aws/secrets-store-csi-driver-provider-aws` (`main` branch, HEAD `16335aed9` committed `2026-12-24`, pushed `2026-12-28`).
* **Verified releases:** Latest **`4.0.0`** (`2026-12-16`), after `3.2.0` (`2026-11-18`), `3.1.4` (`2026-09-17`), `3.1.3` (`2026-08-26`), `3.1.2` (`2026-07-20`), and `3.1.1` (`2026-06-02`).
* **CLI flags (`main.go`):** `--provider-volume` (`/var/run/secrets-store-csi-providers`), `--driver-writes-secrets` (`false`), `--qps` (`5`), `--burst` (`10`), `--eks-addon-version`, `--pod-identity-http-timeout`.
* **Security reporting note:** No root `SECURITY.md` or `SECURITY_CONTACTS` observed (`CODEOWNERS`, `CONTRIBUTING.md`, and `NOTICE` present); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **gRPC provider (`sigs.k8s.io/secrets-store-csi-driver/provider/v1alpha1`):** Listens on a Unix socket inside `--provider-volume` (`/var/run/secrets-store-csi-providers`) and serves secret payloads to `secrets-store-csi-driver`.
* **AWS Secrets Manager & SSM Parameter Store:** Fetches secrets and hierarchical parameters for pod inline CSI volumes.
* **EKS identity integration:** Supports IRSA and EKS Pod Identity (`EKS 1.24+`) plus `assumeRoleArn` inside `SecretProviderClass` (`3.2.0`), running on EC2 node groups (`EKS 1.17+`; Fargate node groups are not supported).
* **Private networking & STS FIPS (`4.0.0`):** Adds a private networking flag (PR `#735`) and restores STS FIPS endpoints during service-account token exchange.
* **API rate tuning (`--qps`, `--burst`):** Queries the Kubernetes API server to resolve pod region and service-account IAM role ARN; operators tune `--qps` (`5`) and `--burst` (`10`) to prevent client-side throttling.
* **Write delegation (`--driver-writes-secrets`):** Defaults to `false` (plugin writes files directly); optional flag delegates secret file writing back to the CSI driver.
* **Why Sharbh uses it as Interop:** Sharbh keeps secrets outside child processes inside pure-Rust `srx-vault` / `srx-secrets` and classifies **`Apache-2.0`** `Secrets Store CSI Driver Provider AWS` strictly as an optional external EKS **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Pod["EKS Pod (EC2 Node)"] --> CSI["secrets-store-csi-driver"]
    CSI -->|"gRPC provider/v1alpha1"| AWS["provider-aws (4.0.0)"]
    AWS --> SM["AWS Secrets Manager"]
    AWS --> SSM["SSM Parameter Store"]
    AWS --> STS["STS / Pod Identity / IRSA"]
    Sharbh["Sharbh / srx-secrets (Cloud Interop)"] --> AWS
```

---

## Release Notes and Feature Evolution

* **`4.0.0` (`2026-12-16`, pushed `2026-12-28`, `601` stars, `Apache-2.0`):** Added private networking flag (PR `#735`) and restored STS FIPS for service-account token exchange.
* **`3.2.0` (`2026-11-18`):** Added `assumeRoleArn` parameter in `SecretProviderClass` for STS role assumption and fixed `eksctl` install handling of SBOM checksum entries (PR `#708`).
* **`3.1.4` (`2026-09-17`):** Bumped `google.golang.org/grpc` from `1.83.1` to `1.83.2` (PR `#665`).
* **Active `2026` cadence:** Major `4.0.0` release after steady `3.1.x`/`3.2.0` updates and pushes on `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `deployment/`, `examples/`, and Kubernetes `SecretProviderClass` custom resources.
* **Key flags:** `--provider-volume` (`/var/run/secrets-store-csi-providers`), `--driver-writes-secrets` (`false`), `--qps` (`5`), `--burst` (`10`), `--eks-addon-version`, `--pod-identity-http-timeout`.
* **Security scope:** Prefer EKS Pod Identity or scoped IRSA roles over broad node IAM profiles, enable STS FIPS and private networking flags where required (`4.0.0`), avoid mirroring secret files into long-lived Kubernetes `Secret` objects unless strictly needed, pin `4.0.0` digests, and note **no root `SECURITY.md` or `SECURITY_CONTACTS` observed**.
* **Keybindings:** None; headless Kubernetes gRPC provider plugin.

---

## Developer Workflow Analysis

1. **Install CSI driver & provider (`4.0.0`):** Deploy `secrets-store-csi-driver` and `aws/secrets-store-csi-driver-provider-aws` via `charts/` on EKS EC2 nodes (`1.17+`; `1.24+` for Pod Identity).
2. **Author `SecretProviderClass`:** Reference Secrets Manager / SSM paths and optional `assumeRoleArn` (`3.2.0`).
3. **Tune Kubernetes client limits:** Raise `--qps` and `--burst` if high pod churn triggers API throttling.
4. **Archive receipts:** Record `4.0.0` digests and IAM scopes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `601` stars, `177` forks, and `28` open issues on `aws/secrets-store-csi-driver-provider-aws` (`Apache-2.0`).
* **Secret mount / rotation latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `aws/secrets-store-csi-driver-provider-aws`.
* **Security contact layout:** No root `SECURITY.md` or `SECURITY_CONTACTS` observed in the repository root.
* **EC2-only EKS restriction:** Fargate node groups are not supported by this DaemonSet architecture.
* **Mounted-file secret exposure:** Unlike Sharbh's process-isolated `srx-secrets` / `srx-vault` boundary, CSI inline volumes expose decrypted secrets as files inside pod filesystems where child processes can read them.

---

## Architectural Trade-offs and Limitations

* **CSI secret mounts vs. Sharbh `srx-secrets`:** Bridges existing applications expecting mounted files in EKS, while exposing secret bytes inside container filesystems rather than keeping secrets outside child processes.
* **DaemonSet plugin vs. External Secrets Operator:** Avoids persisting plain Kubernetes `Secret` objects by default, at the cost of requiring a node DaemonSet and EC2 node groups.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, AWS-maintained, zero advisories. | No root `SECURITY.md` or `SECURITY_CONTACTS`. |
| `4.0.0` adds private networking & STS FIPS. | Fargate unsupported; secrets visible as files to pods. |

| Opportunities | Threats |
| :--- | :--- |
| `assumeRoleArn` (`3.2.0`) eases cross-account access. | Overbroad IRSA/Pod Identity roles expand blast radius. |
| Pairs cleanly with `secrets-store-csi-driver`. | API throttling at default `--qps=5` on large nodes. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Secrets Store CSI Driver Provider AWS` strictly as an optional external EKS **`Interop`** target while Sharbh keeps local secrets outside child processes (`srx-vault` / `srx-secrets`, `ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | provider-aws (`4.0.0`) | provider-azure (`v1.8.2`) | provider-gcp (`v1.23.0`) | Sharbh Core (`srx-vault`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`MIT`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI Provider) | Go (CSI Provider) | Go (CSI Provider) | Pure Rust (`srx-vault`) |
| Primary role | AWS Secrets/SSM mount | Azure Key Vault mount | GCP Secret Manager mount | Local secret-isolated ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay AWS Secrets Manager API/secret charges and maintain DaemonSet releases.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **EKS platform engineer:** Mounts AWS Secrets Manager and SSM parameters into EC2-backed pods without copying secrets into etcd (`4.0.0`).
* **Security / IAM architect:** Enforces STS FIPS, private networking endpoints, and per-service-account `assumeRoleArn` scoping.
* **Switching costs and lock-in:** High at the secret-store IAM layer — `SecretProviderClass` CRDs and AWS IAM bindings tie workloads tightly to EKS and AWS SDK semantics.

---

## STRIDE Threat Model

| Category | Risk in provider-aws (`4.0.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Cross-pod service-account impersonation | Scope IRSA/Pod Identity & `assumeRoleArn` tightly |
| **Tampering** | Unauthorized `SecretProviderClass` modification | Gate CRD writes through RBAC & policy checks |
| **Repudiation** | Unrecorded provider release or IAM role swap | Record `4.0.0` digests inside `srx-verify` |
| **Information Disclosure** | Child process reads mounted secret files | Keep local secrets outside child processes (`srx-vault`) |
| **Denial of Service** | Kubernetes API throttling at `--qps=5` | Tune `--qps`, `--burst`, and `--pod-identity-http-timeout` |
| **Elevation of Privilege** | Overbroad DaemonSet host socket mount | Pin `--provider-volume` permissions & `4.0.0` digest |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| API throttling during pod burst | Medium | Medium | Delayed pod secret mounts | Provider logs (`qps`) | Raise `--qps` and `--burst` |
| Pod scheduled on Fargate | High | Medium | Mount fails permanently | Pod events | Schedule on EC2 node groups |
| Overbroad `assumeRoleArn` | High | Low | Cross-account secret read | IAM Access Analyzer | Restrict STS trust policy |
| Missing `SECURITY.md` | Low | Low | Slower vuln reporting path | Policy audit | Use AWS Security reporting channel |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and security teams operating Amazon EKS EC2 clusters. |
| **Positioning & Messaging** | Official AWS provider mounting Secrets Manager and SSM parameters via Secrets Store CSI. |
| **Distribution & Acquisition Channels** | Distributed via `aws/secrets-store-csi-driver-provider-aws` (`601` stars), Helm, and EKS add-ons. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); monetized via AWS Secrets Manager and EKS usage. |
| **Sales Motion & Adoption Loop** | Installed directly from AWS EKS security reference architectures. |
| **Ecosystem, Partnerships & Moats** | First-party AWS SDK v2 integration, STS FIPS, private networking (`4.0.0`), zero advisories. |
| **Retention, Expansion & Risks** | EKS/IAM lock-in, no Fargate support, and file-based secret exposure inside pods. |

### Sharbh Counter-GTM Playbook

* **Secrets outside child processes:** Sharbh's `srx-vault` and `srx-secrets` keep agent credentials out of child process filesystems and environments.
* **Verified cloud `Interop`:** Record `4.0.0` digests inside `srx-verify` (`ADR-0008`).
* **Zero cloud lock-in:** Keep core ADE secret isolation vendor-neutral across AWS, Azure, GCP, and local machines.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Secrets Store CSI Driver Provider AWS Effective Today

* Ships the official **`Apache-2.0`** AWS provider (`4.0.0`, `601` stars, `177` forks, `28` open issues) with private networking, STS FIPS token exchange, `assumeRoleArn`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps AWS secrets CSI providers strictly out-of-process (`ADR-0008`).
* **Stronger local boundary:** Pure-Rust `srx-vault` / `srx-secrets` keeps secrets out of child process filesystems rather than mounting plaintext files into pod directories.
* **Peer alignment:** Sits beside `secrets-store-csi-driver`, `secrets-store-csi-driver-provider-azure`, `secrets-store-csi-driver-provider-gcp`, and `external-secrets`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mounting plaintext secret files directly where untrusted child processes or coding agents can inspect them.
* Shipping cloud security plugins without a root `SECURITY.md` or `SECURITY_CONTACTS` file.
* Embedding cloud-specific Go DaemonSets inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [aws/secrets-store-csi-driver-provider-aws Repository (Apache-2.0)](https://github.com/aws/secrets-store-csi-driver-provider-aws)
* [secrets-store-csi-driver-provider-aws `4.0.0` Release Notes](https://github.com/aws/secrets-store-csi-driver-provider-aws/releases/tag/4.0.0)
* [secrets-store-csi-driver-provider-aws `3.2.0` Release Notes](https://github.com/aws/secrets-store-csi-driver-provider-aws/releases/tag/3.2.0)

---

## Cross-References

* [Secrets Store CSI Driver Dossier](../secrets-store-csi-driver/README.md)
* [Secrets Store CSI Driver Provider Azure Dossier](../secrets-store-csi-driver-provider-azure/README.md)
* [Secrets Store CSI Driver Provider GCP Dossier](../secrets-store-csi-driver-provider-gcp/README.md)
* [External Secrets Operator Dossier](../external-secrets/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
