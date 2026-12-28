# Secrets Store CSI Driver Provider Azure

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [Azure/secrets-store-csi-driver-provider-azure](https://github.com/Azure/secrets-store-csi-driver-provider-azure)
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.25.11`, `azcore v1.20.0`, `azidentity`, `azcertificates`) Azure Key Vault provider for Secrets Store CSI Driver (`cmd/main.go`, `pkg/auth`, `pkg/metrics`, `pkg/server`, `pkg/utils`, `internal/identitybinding`, `arc/`, `charts/`, `deployment/`, `docs/`, `website/`, `Dockerfile`, `windows.Dockerfile`, `Makefile`, `CODEOWNERS`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Secrets Store CSI Driver Provider Azure** (`Azure/secrets-store-csi-driver-provider-azure`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Azure/secrets-store-csi-driver-provider-azure` | SPDX `MIT` | release `v1.8.2` | stars `465` | pushed `2026-12-21` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Linux/Windows DaemonSet gRPC provider plugin (`cmd/main.go`); installed via `charts/` or `deployment/`. |
| **TUI** | None | Headless Kubernetes Azure Key Vault provider only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster secrets plugin; no bundled IDE extension. |
| **Web** | None | Documentation site under `website/` and `https://azure.github.io/secrets-store-csi-driver-provider-azure/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `465` stars, `222` forks, and `31` open issues on `Azure/secrets-store-csi-driver-provider-azure` (`master` branch, HEAD `d5f7cf5b5` committed `2026-06-11`, pushed `2026-12-21`).
* **Verified releases:** Latest **`v1.8.2`** (`2026-06-11`), after `v1.8.1` (`2026-04-28`), `v1.7.2` (`2025-10-23`), `v1.7.1` (`2025-07-31`), and `v1.7.0` (`2025-04-21`).
* **CLI flags (`cmd/main.go`):** `--version`, `--endpoint` (`unix:///tmp/azure.sock`), `--log-format-json` (`false`), `--enable-pprof` (`false`), `--pprof-port` (`6060`), `--healthz-port` (`8989`), `--healthz-path` (`/healthz`), `--healthz-timeout` (`5s`), `--metrics-backend` (`Prometheus`), `--prometheus-port` (`8898`), `--construct-pem-chain` (`true`), `--write-cert-and-key-in-separate-files` (`false`), `--cloud-name` (`AzurePublicCloud`), `--token-proxy-url`.
* **Security reporting note:** Ships root **`SECURITY.md`** and OpenSSF Scorecard badge; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **gRPC provider (`sigs.k8s.io/secrets-store-csi-driver/provider/v1alpha1`):** Listens on `--endpoint` (`unix:///tmp/azure.sock`) with gRPC health checks (`grpc_health_v1`).
* **Azure Key Vault integration (`azcore`, `azidentity`, `azcertificates`):** Mounts secrets, keys, and certificates into pod inline CSI volumes across Linux, Windows (`windows.Dockerfile`), and Azure Arc (`arc/`).
* **Sovereign cloud selector (`--cloud-name`):** Supports `AzurePublicCloud` (default), `AzureUSGovernmentCloud`, `AzureChinaCloud`, `AzureGermanCloud`, and `AzureStackCloud`.
* **PEM chain & certificate splitting:** `--construct-pem-chain` (`true`) rebuilds `SERVER`, `INTERMEDIATE`, `ROOT` chains; `--write-cert-and-key-in-separate-files` writes `<secret-name>.crt` and `<secret-name>.key` alongside the combined file.
* **Pod context & socket hardening (`v1.8.1`):** Validates pod context and secures Unix socket permissions with `umask` (PR `#1981`).
* **Health & telemetry:** Serves `/healthz` on `--healthz-port` (`8989`), Prometheus metrics on `--prometheus-port` (`8898`), and optional `pprof` on `--pprof-port` (`6060`).
* **Why Sharbh uses it as Interop:** Sharbh keeps local secrets outside child processes inside pure-Rust `srx-vault` / `srx-secrets` and classifies **`MIT`** `Secrets Store CSI Driver Provider Azure` strictly as an optional external AKS/Azure Arc **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Pod["AKS / Arc Pod (Linux or Windows)"] --> CSI["secrets-store-csi-driver"]
    CSI -->|"gRPC unix:///tmp/azure.sock"| AZ["provider-azure (v1.8.2)"]
    AZ --> AKV["Azure Key Vault"]
    AZ --> Metrics["Prometheus (:8898) & /healthz (:8989)"]
    Sharbh["Sharbh / srx-secrets (Cloud Interop)"] --> AZ
```

---

## Release Notes and Feature Evolution

* **`v1.8.2` (`2026-06-11`, pushed `2026-12-21`, `465` stars, `MIT`):** Fixed `/healthz` to bypass URI parsing of Unix socket paths.
* **`v1.8.1` (`2026-04-28`):** Validated pod context and secured Unix socket permissions with `umask` (PR `#1981`), and set managed identity client ID only when non-empty.
* **`v1.7.2` (`2025-10-23`):** Maintenance updates bumping Go to `1.24.9` (PR `#1940`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `deployment/`, `arc/`, `docs/`, and Kubernetes `SecretProviderClass` custom resources.
* **Key flags:** `--endpoint`, `--log-format-json`, `--enable-pprof`, `--pprof-port` (`6060`), `--healthz-port` (`8989`), `--healthz-path` (`/healthz`), `--healthz-timeout` (`5s`), `--metrics-backend` (`Prometheus`), `--prometheus-port` (`8898`), `--construct-pem-chain` (`true`), `--write-cert-and-key-in-separate-files` (`false`), `--cloud-name` (`AzurePublicCloud`), `--token-proxy-url`.
* **Security scope:** Keep `--enable-pprof=false` in production, run on `v1.8.2+` for Unix socket `umask` hardening (`v1.8.1`), use Azure Workload/Managed Identity instead of client secrets, pin `v1.8.2` digests, and review root **`SECURITY.md`**.
* **Keybindings:** None; headless Kubernetes gRPC provider plugin.

---

## Developer Workflow Analysis

1. **Install CSI driver & provider (`v1.8.2`):** Deploy via `charts/` on AKS, self-managed Kubernetes, or Azure Arc (Linux and Windows nodes).
2. **Configure `SecretProviderClass`:** Select Azure Key Vault objects, `--cloud-name` if sovereign, and optional certificate splitting flags.
3. **Verify socket & probes:** Monitor `/healthz` (`:8989`) and Prometheus metrics (`:8898`).
4. **Archive receipts:** Store `v1.8.2` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `465` stars, `222` forks, and `31` open issues on `Azure/secrets-store-csi-driver-provider-azure` (`MIT`).
* **Key Vault fetch / rotation latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `Azure/secrets-store-csi-driver-provider-azure`.
* **Security governance:** Ships root `SECURITY.md` and displays an OpenSSF Scorecard badge.
* **Socket & context hardening (`v1.8.1`):** Fixed pod context validation and Unix socket `umask` permissions — older versions carry weaker socket isolation.
* **Mounted-file secret exposure:** Inline CSI volumes expose decrypted Key Vault secrets inside pod filesystems, unlike Sharbh's process-isolated `srx-vault` / `srx-secrets` boundary.

---

## Architectural Trade-offs and Limitations

* **Azure Key Vault CSI provider vs. Sharbh `srx-secrets`:** Integrates cleanly with AKS, Windows, and sovereign Azure clouds, while placing decrypted secret bytes on pod-readable filesystems.
* **`v1.8.2` cadence (`go 1.25.11`):** Slightly slower release tempo in the second half of `2026` compared with AWS (`4.0.0`) and GCP (`v1.23.0`).
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, root `SECURITY.md`, zero advisories. | Plaintext secret files visible to pod processes. |
| Linux, Windows, Arc, & sovereign cloud support. | `v1.8.2` HEAD last changed `2026-06-11`. |

| Opportunities | Threats |
| :--- | :--- |
| PEM chain reconstruction & separate key/cert files. | Pre-`v1.8.1` socket/context validation weakness. |
| OpenSSF Scorecard visibility & AKS ecosystem fit. | Enabling `pprof` (`:6060`) in prod leaks internals. |

* **Strategic takeaway:** Keep **`MIT`** `Secrets Store CSI Driver Provider Azure` strictly as an optional external AKS/Arc **`Interop`** target while Sharbh keeps local secrets outside child processes (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | provider-azure (`v1.8.2`) | provider-aws (`4.0.0`) | provider-gcp (`v1.23.0`) | Sharbh Core (`srx-vault`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI Provider) | Go (CSI Provider) | Go (CSI Provider) | Pure Rust (`srx-vault`) |
| Primary role | Azure Key Vault mount | AWS Secrets/SSM mount | GCP Secret Manager mount | Local secret-isolated ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** OSS license; teams pay Azure Key Vault transaction fees and manage AKS/Arc add-on updates.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **AKS / Azure Arc platform engineer:** Mounts Key Vault secrets and TLS certificate chains across Linux and Windows pods (`v1.8.2`).
* **Regulated sovereign-cloud operator:** Targets `AzureUSGovernmentCloud`, `AzureChinaCloud`, or `AzureStackCloud` via `--cloud-name`.
* **Switching costs and lock-in:** High at the identity/Key Vault layer — `SecretProviderClass` objects bind pods directly to Azure Key Vault APIs and cloud names.

---

## STRIDE Threat Model

| Category | Risk in provider-azure (`v1.8.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged pod identity claim on node socket | Run `v1.8.2+` (`v1.8.1` pod context validation) |
| **Tampering** | Permissive Unix socket permissions | Run `v1.8.2+` (`umask` socket hardening) |
| **Repudiation** | Unrecorded driver digest across AKS/Arc | Archive `v1.8.2` digests inside `srx-verify` |
| **Information Disclosure** | Exposed `pprof` port or readable secret files | Keep `--enable-pprof=false`; isolate local secrets in `srx-vault` |
| **Denial of Service** | Slow Key Vault checks stall health probes | Tune `--healthz-timeout` (`5s`) & alert `:8898` |
| **Elevation of Privilege** | Broad Key Vault RBAC scope per cluster | Enforce per-namespace Managed/Workload Identity |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Pre-`v1.8.1` socket exposure | High | Low | Cross-pod secret request | Version/digest audit | Upgrade to `v1.8.2+` |
| Broken PEM chain order | Medium | Medium | TLS handshake failures | App TLS logs | Keep `--construct-pem-chain=true` |
| Healthz probe failure | Medium | Low | DaemonSet restart loop | Kubelet `/healthz` `:8989` | Verify socket path & `v1.8.2` fix |
| Production `pprof` left on | Medium | Low | Runtime metadata exposure | Config policy audit | Set `--enable-pprof=false` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform teams operating AKS, Windows nodes, and Azure Arc clusters. |
| **Positioning & Messaging** | Official Microsoft provider mounting Azure Key Vault objects via Secrets Store CSI. |
| **Distribution & Acquisition Channels** | Distributed via `Azure/secrets-store-csi-driver-provider-azure` (`465` stars), Helm, and AKS add-ons. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); monetized via Azure Key Vault and AKS consumption. |
| **Sales Motion & Adoption Loop** | Bundled into Azure Kubernetes reference guides and sovereign cloud templates. |
| **Ecosystem, Partnerships & Moats** | Linux/Windows/Arc breadth, sovereign cloud support, root `SECURITY.md`, OpenSSF Scorecard. |
| **Retention, Expansion & Risks** | Azure Key Vault lock-in, slower late-`2026` releases, and file-based pod secret exposure. |

### Sharbh Counter-GTM Playbook

* **Secrets outside child processes:** Sharbh's `srx-vault` and `srx-secrets` keep agent credentials out of child process filesystems.
* **Verified cloud `Interop`:** Record `v1.8.2` digests inside `srx-verify` (`ADR-0008`).
* **Vendor-neutral security core:** Avoid tying local developer workflows to any single cloud Key Vault provider.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Secrets Store CSI Driver Provider Azure Effective Today

* Delivers a well-governed **`MIT`** Key Vault provider (`v1.8.2`, `465` stars, `222` forks, `31` open issues) with root `SECURITY.md`, sovereign cloud flags, Windows/Arc support, and `v1.8.1` Unix socket hardening.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Azure secrets CSI providers strictly out-of-process (`ADR-0008`).
* **Stronger local boundary:** Pure-Rust `srx-vault` / `srx-secrets` keeps secrets outside child processes instead of writing decrypted files into pod volumes.
* **Peer alignment:** Sits beside `secrets-store-csi-driver`, `secrets-store-csi-driver-provider-aws`, and `secrets-store-csi-driver-provider-gcp`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing decrypted secrets as files readable by arbitrary child processes inside a container.
* Leaving profiling endpoints (`--enable-pprof`) enabled inside production deployments.
* Embedding cloud-specific Go DaemonSets inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [Azure/secrets-store-csi-driver-provider-azure Repository (MIT)](https://github.com/Azure/secrets-store-csi-driver-provider-azure)
* [secrets-store-csi-driver-provider-azure `v1.8.2` Release Notes](https://github.com/Azure/secrets-store-csi-driver-provider-azure/releases/tag/v1.8.2)
* [secrets-store-csi-driver-provider-azure `v1.8.1` Release Notes](https://github.com/Azure/secrets-store-csi-driver-provider-azure/releases/tag/v1.8.1)
* [secrets-store-csi-driver-provider-azure `SECURITY.md`](https://github.com/Azure/secrets-store-csi-driver-provider-azure/blob/master/SECURITY.md)

---

## Cross-References

* [Secrets Store CSI Driver Dossier](../secrets-store-csi-driver/README.md)
* [Secrets Store CSI Driver Provider AWS Dossier](../secrets-store-csi-driver-provider-aws/README.md)
* [Secrets Store CSI Driver Provider GCP Dossier](../secrets-store-csi-driver-provider-gcp/README.md)
* [External Secrets Operator Dossier](../external-secrets/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
