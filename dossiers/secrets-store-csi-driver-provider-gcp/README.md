# Secrets Store CSI Driver Provider GCP

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [GoogleCloudPlatform/secrets-store-csi-driver-provider-gcp](https://github.com/GoogleCloudPlatform/secrets-store-csi-driver-provider-gcp)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.27.5`, `cloud.google.com/go/secretmanager`, `parametermanager`, `iam`, `compute/metadata`, `otel/exporters/prometheus`) Google Secret Manager provider for Secrets Store CSI Driver (`main.go`, `auth/`, `charts/`, `config/`, `csrmetrics/`, `deploy/`, `docs/`, `examples/`, `infra/`, `manifest_staging/`, `server/`, `test/`, `util/`, `vars/`, `CHANGELOG.md`, `CODEOWNERS`, `Dockerfile`, `Makefile`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Secrets Store CSI Driver Provider GCP** (`GoogleCloudPlatform/secrets-store-csi-driver-provider-gcp`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `GoogleCloudPlatform/secrets-store-csi-driver-provider-gcp` | SPDX `Apache-2.0` | release `v1.23.0` | stars `266` | pushed `2026-12-27` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster node DaemonSet gRPC provider plugin (`main.go`); installed via `charts/` or `deploy/provider-gcp-plugin.yaml`. |
| **TUI** | None | Headless Kubernetes Google Secret Manager provider only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster secrets plugin; no bundled IDE extension. |
| **Web** | None | Docs and examples under `docs/`, `README.md`, and `examples/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `266` stars, `70` forks, and `23` open issues on `GoogleCloudPlatform/secrets-store-csi-driver-provider-gcp` (`main` branch, HEAD `683c051cb` committed `2026-12-21`, pushed `2026-12-27`).
* **Verified releases:** Latest **`v1.23.0`** (`2026-12-21`), after `v1.22.0` (`2026-12-07`), `v1.21.0` (`2026-11-29`), `v1.20.0` (`2026-11-20`), `v1.19.0` (`2026-10-26`), and `v1.18.0` (`2026-09-22`).
* **CLI flags (`main.go`):** `--kubeconfig`, `--log-format-json` (`true`), `--metrics_addr` (`:8095`), `--enable-pprof` (`false`), `--debug_addr` (`localhost:6060`), `--sm_connection_pool_size` (`5`), `--iam_connection_pool_size` (`5`), and unused `--write_secrets` (`false`).
* **Security reporting note:** No root `SECURITY.md` or `SECURITY_CONTACTS` observed (`CODEOWNERS` and `CHANGELOG.md` present); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **gRPC provider (`sigs.k8s.io/secrets-store-csi-driver/provider/v1alpha1`):** Requires `secrets-store-csi-driver` `v1.0.1+` and serves Secret Manager and Parameter Manager payloads to pods.
* **GKE Workload Identity authentication (`auth/`, `cloud.google.com/go/iam/credentials/apiv1`):** Authenticates requests using the pod's bound Google service account rather than static JSON key files.
* **Connection pooling:** Tunes Secret Manager and IAM gRPC client pools separately via `--sm_connection_pool_size` (`5`) and `--iam_connection_pool_size` (`5`).
* **Regional Artifact Registry distribution (`v1.23.0`):** Publishes plugin images across `us-docker.pkg.dev`, `europe-docker.pkg.dev`, and `asia-docker.pkg.dev`.
* **Observability (`csrmetrics/`, `otel/exporters/prometheus`):** Exposes Prometheus metrics on `--metrics_addr` (`:8095`) with JSON structured logging enabled by default (`--log-format-json=true`).
* **Go toolchain currency (`go 1.27.5`):** Ships aggressive monthly releases keeping gRPC and Go versions current (`v1.18.0` through `v1.23.0` across Q3–Q4 `2026`).
* **Why Sharbh uses it as Interop:** Sharbh keeps local secrets outside child processes inside pure-Rust `srx-vault` / `srx-secrets` and classifies **`Apache-2.0`** `Secrets Store CSI Driver Provider GCP` strictly as an optional external GKE **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Pod["GKE Pod (Workload Identity)"] --> CSI["secrets-store-csi-driver (v1.0.1+)"]
    CSI -->|"gRPC provider/v1alpha1"| GCP["provider-gcp (v1.23.0)"]
    GCP --> SM["Secret Manager / Parameter Manager"]
    GCP --> IAM["IAM Credentials API"]
    GCP --> Metrics["OTel Prometheus (:8095)"]
    Sharbh["Sharbh / srx-secrets (Cloud Interop)"] --> GCP
```

---

## Release Notes and Feature Evolution

* **`v1.23.0` (`2026-12-21`, pushed `2026-12-27`, `266` stars, `Apache-2.0`):** Published regional container images across `us-docker.pkg.dev`, `europe-docker.pkg.dev`, and `asia-docker.pkg.dev`.
* **`v1.22.0` (`2026-12-07`):** Bumped `google.golang.org/grpc` to `1.82.1` in `/tools` (PR `#646`) and updated Go from `1.26.3` to `1.26.5` (with `go 1.27.5` on `main`).
* **`v1.21.0` (`2026-11-29`) – `v1.18.0` (`2026-09-22`):** Steady biweekly-to-monthly release rhythm across late `2026`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `deploy/provider-gcp-plugin.yaml`, `examples/`, and Kubernetes `SecretProviderClass` CRDs.
* **Key flags:** `--kubeconfig`, `--log-format-json` (`true`), `--metrics_addr` (`:8095`), `--enable-pprof` (`false`), `--debug_addr` (`localhost:6060`), `--sm_connection_pool_size` (`5`), `--iam_connection_pool_size` (`5`).
* **Security scope:** Bind least-privilege IAM roles per GKE Workload Identity service account, keep `--enable-pprof=false` in production, pin regional Artifact Registry digests for `v1.23.0`, and note **no root `SECURITY.md` or `SECURITY_CONTACTS` observed**.
* **Keybindings:** None; headless Kubernetes gRPC provider plugin.

---

## Developer Workflow Analysis

1. **Enable Workload Identity:** Configure GKE Workload Identity and bind Secret Manager IAM roles to the pod's service account.
2. **Install driver & provider (`v1.23.0`):** Deploy `secrets-store-csi-driver` (`v1.0.1+`) and `charts/secrets-store-csi-driver-provider-gcp` or `deploy/provider-gcp-plugin.yaml`.
3. **Tune pools & metrics:** Adjust `--sm_connection_pool_size` / `--iam_connection_pool_size` under high mount concurrency and scrape `:8095`.
4. **Archive receipts:** Store regional `v1.23.0` image digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `266` stars, `70` forks, and `23` open issues on `GoogleCloudPlatform/secrets-store-csi-driver-provider-gcp` (`Apache-2.0`).
* **Secret mount / rotation latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `GoogleCloudPlatform/secrets-store-csi-driver-provider-gcp`.
* **Security contact layout:** No root `SECURITY.md` or `SECURITY_CONTACTS` observed in the repository root.
* **Unused legacy flag:** `--write_secrets` remains defined in `main.go` marked `[unused]`.
* **Mounted-file secret exposure:** Inline CSI volumes expose decrypted secret payloads as pod files readable by child processes, unlike Sharbh's process-isolated `srx-vault` / `srx-secrets` boundary.

---

## Architectural Trade-offs and Limitations

* **GCP Secret Manager CSI provider vs. Sharbh `srx-secrets`:** Gives GKE workloads Workload Identity access to Secret Manager and Parameter Manager, while placing plaintext secret files inside container filesystems.
* **Fast release churn (`v1.18.0` -> `v1.23.0` in 3 months):** Keeps Go and gRPC current but demands regular DaemonSet rollouts.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, Google-maintained, zero advisories. | No root `SECURITY.md` or `SECURITY_CONTACTS`. |
| Fast `2026` cadence (`v1.23.0`), Go `1.27.5`, regional images. | Secret bytes visible as files inside pods. |

| Opportunities | Threats |
| :--- | :--- |
| Covers both Secret Manager & Parameter Manager. | Broad IAM bindings leak secrets across namespaces. |
| OTel Prometheus metrics (`:8095`) & JSON logs default. | Rapid `v1.x` churn risks stale cluster DaemonSets. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Secrets Store CSI Driver Provider GCP` strictly as an optional external GKE **`Interop`** target while Sharbh keeps local secrets outside child processes (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | provider-gcp (`v1.23.0`) | provider-aws (`4.0.0`) | provider-azure (`v1.8.2`) | Sharbh Core (`srx-vault`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI Provider) | Go (CSI Provider) | Go (CSI Provider) | Pure Rust (`srx-vault`) |
| Primary role | GCP Secret Manager mount | AWS Secrets/SSM mount | Azure Key Vault mount | Local secret-isolated ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams pay Google Secret Manager API/version fees and maintain regional DaemonSet upgrades.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **GKE platform engineer:** Mounts Secret Manager and Parameter Manager entries into pods via GKE Workload Identity (`v1.23.0`).
* **SRE / security engineer:** Tracks mount errors and connection pool saturation via OTel Prometheus metrics on `:8095`.
* **Switching costs and lock-in:** High at the GCP IAM and `SecretProviderClass` layer — resource names and Workload Identity bindings tie workloads to GCP.

---

## STRIDE Threat Model

| Category | Risk in provider-gcp (`v1.23.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Shared service account impersonation | Enforce per-workload GKE Workload Identity |
| **Tampering** | Unreviewed `SecretProviderClass` edits | Gate CRD writes via RBAC & policy review |
| **Repudiation** | Unrecorded regional image digest | Store `v1.23.0` digests inside `srx-verify` |
| **Information Disclosure** | Child process reads mounted secret files | Keep local secrets outside child processes (`srx-vault`) |
| **Denial of Service** | Small gRPC connection pool bottlenecks | Tune `--sm_connection_pool_size` & `--iam_connection_pool_size` |
| **Elevation of Privilege** | Overbroad Secret Manager IAM roles | Scope IAM permissions to individual secret IDs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Connection pool exhaustion | Medium | Medium | Slow pod startup mounts | `:8095` metrics | Raise pool size flags |
| Workload Identity misconfig | High | Medium | Pods fail secret mount | Provider JSON logs | Fix KSA-to-GSA IAM binding |
| Production `pprof` enabled | Medium | Low | Runtime metadata exposure | Policy audit | Keep `--enable-pprof=false` |
| Missing `SECURITY.md` | Low | Low | Slower vuln reporting | Policy audit | Use Google Cloud security intake |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and SREs running GKE clusters backed by Google Secret Manager. |
| **Positioning & Messaging** | Official Google Cloud provider mounting Secret Manager payloads via Secrets Store CSI. |
| **Distribution & Acquisition Channels** | Distributed via `GoogleCloudPlatform/secrets-store-csi-driver-provider-gcp` (`266` stars), Helm, and regional Artifact Registry. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); monetized via Google Secret Manager and GKE usage. |
| **Sales Motion & Adoption Loop** | Adopted from GKE Workload Identity security guides. |
| **Ecosystem, Partnerships & Moats** | Fast `2026` release pace, Go `1.27.5`, Parameter Manager support, zero advisories. |
| **Retention, Expansion & Risks** | GCP IAM lock-in, missing root `SECURITY.md`, and file-based pod secret exposure. |

### Sharbh Counter-GTM Playbook

* **Secrets outside child processes:** Sharbh's `srx-vault` and `srx-secrets` keep agent credentials out of child process filesystems.
* **Verified cloud `Interop`:** Record regional `v1.23.0` digests inside `srx-verify` (`ADR-0008`).
* **Vendor-neutral security core:** Avoid coupling local ADE secret handling to GCP-only APIs.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Secrets Store CSI Driver Provider GCP Effective Today

* Offers the official **`Apache-2.0`** GCP provider (`v1.23.0`, `266` stars, `70` forks, `23` open issues) with fast monthly updates, Go `1.27.5`, regional Artifact Registry images, OTel Prometheus metrics, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps GCP secrets CSI providers strictly out-of-process (`ADR-0008`).
* **Stronger local boundary:** Pure-Rust `srx-vault` / `srx-secrets` keeps secrets outside child processes instead of mounting decrypted files inside pod filesystems.
* **Peer alignment:** Sits beside `secrets-store-csi-driver`, `secrets-store-csi-driver-provider-aws`, and `secrets-store-csi-driver-provider-azure`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing decrypted secret payloads as container files readable by child processes.
* Shipping cloud security plugins without a root `SECURITY.md` or `SECURITY_CONTACTS` file.
* Embedding cloud-specific Go DaemonSets inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [GoogleCloudPlatform/secrets-store-csi-driver-provider-gcp Repository (Apache-2.0)](https://github.com/GoogleCloudPlatform/secrets-store-csi-driver-provider-gcp)
* [secrets-store-csi-driver-provider-gcp `v1.23.0` Release Notes](https://github.com/GoogleCloudPlatform/secrets-store-csi-driver-provider-gcp/releases/tag/v1.23.0)
* [secrets-store-csi-driver-provider-gcp `v1.22.0` Release Notes](https://github.com/GoogleCloudPlatform/secrets-store-csi-driver-provider-gcp/releases/tag/v1.22.0)

---

## Cross-References

* [Secrets Store CSI Driver Dossier](../secrets-store-csi-driver/README.md)
* [Secrets Store CSI Driver Provider AWS Dossier](../secrets-store-csi-driver-provider-aws/README.md)
* [Secrets Store CSI Driver Provider Azure Dossier](../secrets-store-csi-driver-provider-azure/README.md)
* [External Secrets Operator Dossier](../external-secrets/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
