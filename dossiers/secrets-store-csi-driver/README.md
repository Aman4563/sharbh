# Secrets Store CSI Driver

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/secrets-store-csi-driver](https://github.com/kubernetes-sigs/secrets-store-csi-driver) *(`secrets-store-csi-driver.sigs.k8s.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes CSI driver mounting external secret stores as ephemeral volumes (`apis/`, `charts/`, `cmd/`, `config/`, `controllers/`, `deploy/`, `docker/`, `docs/`, `manifest_staging/`, `pkg/`, `provider/`, `test/`, `third_party/`, `go.mod`, `go.sum`, `Makefile`, `LICENSE`, `OWNERS`, `PROJECT`, `README.md`, `SECURITY_CONTACTS`, `code-of-conduct.md`, `codecov.yml`, `netlify.toml`, `.goreleaser.yml`, `.golangci.yml`, `.markdownlinkcheck.json`, `.trivyignore`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Secrets Store CSI Driver** (`kubernetes-sigs/secrets-store-csi-driver`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/secrets-store-csi-driver` | SPDX `Apache-2.0` | release `v1.6.2` | stars `1,579` | pushed `2026-12-07` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes CSI DaemonSet and controller (`cmd/`, `controllers/`, `provider/`) installed via `charts/` and `deploy/`. |
| **TUI** | None | Headless Kubernetes CSI secrets driver only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster secrets CSI driver; no bundled IDE extension. |
| **Web** | None | Docs hosted at `secrets-store-csi-driver.sigs.k8s.io/` (`docs/`, `netlify.toml`). |
| **Mobile** | None | Cluster secrets integration driver only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,579` stars, `347` forks, and `24` open issues on `kubernetes-sigs/secrets-store-csi-driver` (`main` branch).
* **Verified releases:** `v1.6.2` (`2026-11-05`), `v1.5.7` (`2026-09-15`), `v1.6.1` (`2026-09-09`), `v1.6.0` (`2026-04-29`), and `v1.5.6` (`2026-02-26`), pushed `2026-12-07`.
* **Security file observation:** Root tracks `SECURITY_CONTACTS`, `OWNERS`, and `.trivyignore` (no root `SECURITY.md` observed on `HEAD`, while GitHub exposes `securityPolicyUrl`).
* **Dual maintenance lines:** Simultaneously patches both `v1.5.x` (`v1.5.7`) and `v1.6.x` (`v1.6.2`) release branches.

---

## Core Concepts and Technical Mechanisms

* **CSI volume secret mounting (`apis/`, `cmd/`, `pkg/`, `provider/`):** Integrates external secrets managers directly into pod lifecycles via standard CSI volume mounts instead of writing secrets solely into etcd.
* **Provider plugin boundary (`provider/`):** Delegates vendor-specific vault authentication and retrieval to external provider binaries.
* **Optional Secret sync controller (`controllers/`, `config/`):** Optionally projects mounted material into native Kubernetes Secrets when workloads require environment variables.
* **Packaging & staging (`charts/`, `deploy/`, `manifest_staging/`):** Supports Helm charts, raw deployment manifests, and staged release artifacts.
* **Container & release pipeline (`docker/`, `.goreleaser.yml`, `.trivyignore`):** Builds images and tracks vulnerability scan suppressions explicitly in Git.
* **Dual-branch patch discipline (`v1.6.2`, `v1.5.7`, `v1.6.1`, `v1.6.0`, `v1.5.6`):** Maintains backward-compatible patch releases across two active minor lines.
* **Low defect backlog (`24` open issues across `1,579` stars):** Narrow driver scope yields predictable operational stability.
* **Automated doc & coverage gates (`codecov.yml`, `.markdownlinkcheck.json`, `.golangci.yml`):** Guards Go code quality, test coverage, and documentation links.
* **Third-party notices (`third_party/`, `LICENSE`):** Tracks bundled third-party code cleanly under **`Apache-2.0`**.
* **SIG governance (`OWNERS`, `PROJECT`, `SECURITY_CONTACTS`, `code-of-conduct.md`):** Follows Kubernetes SIGs stewardship with `SECURITY_CONTACTS` instead of a root `SECURITY.md`.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer secrets outside child processes via first-party pure-Rust brokers and classifies **`Apache-2.0`** `Secrets Store CSI Driver` strictly as a remote Kubernetes secrets **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    SPC["SecretProviderClass CRD (apis/)"] --> CSI["Secrets Store CSI Driver (v1.6.2)"]
    CSI --> Prov["External Vault Provider (provider/)"]
    Prov --> Pod["Pod Ephemeral Volume Mount"]
    CSI --> Ctrl["Optional Sync Controller (controllers/)"]
    Sharbh["Sharbh / srx-verify (Secrets Interop)"] --> CSI
```

---

## Release Notes and Feature Evolution

* **`v1.6.2` (`2026-11-05`, pushed `2026-12-07`, `1,579` stars, `Apache-2.0`):** Latest patch on the `v1.6.x` line alongside `v1.5.7` (`2026-09-15`) on the `v1.5.x` line.
* **Mature post-1.0 stability:** Consistent minor and patch cadence from `v1.5.6` (`2026-02-26`) through `v1.6.2` (`2026-11-05`).
* **Small backlog (`24` open issues):** Focused single-purpose CSI interface minimizes churn.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `deploy/`, `manifest_staging/`, `.trivyignore`, `.goreleaser.yml`, and `go.mod`.
* **Security scope:** Avoid unnecessary mirroring into native Kubernetes Secret objects stored in etcd, pin `v1.6.2` image digests, audit `.trivyignore` entries before production rollout, and follow `SECURITY_CONTACTS` plus the GitHub security policy tab because no root `SECURITY.md` is present.
* **Keybindings:** None; headless Kubernetes CSI DaemonSet and controller.

---

## Developer Workflow Analysis

1. **Install `v1.6.2` and vendor provider:** Deploy the core CSI DaemonSet via `charts/` alongside the matching vault provider.
2. **Define `SecretProviderClass` CRDs:** Scope external secret paths and rotation intervals per namespace.
3. **Prefer volume mounts over Secret sync:** Mount secrets ephemerally into pods rather than copying plaintext into etcd when possible.
4. **Archive verification receipts:** Store pinned `v1.6.2` tags, provider versions, and `.trivyignore` review dates in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,579` stars, `347` forks, and `24` open issues on `kubernetes-sigs/secrets-store-csi-driver` (`Apache-2.0`).
* **Mount latency & rotation overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **DaemonSet idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY_CONTACTS`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **No root `SECURITY.md` observed:** Root ships `SECURITY_CONTACTS` instead of a standalone `SECURITY.md`.
* **Etcd duplication trade-off:** Enabling optional Secret sync copies sensitive values back into etcd, eroding the ephemeral-volume advantage.
* **Provider supply-chain coupling:** Security posture depends equally on the third-party vault provider binary installed beside the driver.

---

## Architectural Trade-offs and Limitations

* **Ephemeral CSI mounts vs. `external-secrets` operator:** Keeps secret bytes out of etcd by default, though apps needing env vars still require sync or app-side file reads.
* **Node DaemonSet vs. cluster-only controller:** Runs on every worker node, adding per-node footprint and host-mount audit scope.
* **External `Interop` vs. local Sharbh broker:** Sharbh handles local agent secrets outside child processes directly in Rust; this driver serves remote Kubernetes pods (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Standard **`Apache-2.0`** CSI secret driver (`1,579` stars). | DaemonSet runs on every node with host mounts. |
| Dual `v1.6.2` / `v1.5.7` lines, `24` issues. | No root `SECURITY.md` (`SECURITY_CONTACTS` only). |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `OpenBao` and cloud secret vaults. | Optional sync undermines etcd-free security goal. |
| Ephemeral mounts cut static secret sprawl. | `external-secrets` satisfies env-var-first teams simpler. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Secrets Store CSI Driver` as a remote Kubernetes secrets **`Interop`** target beside `external-secrets`, `OpenBao`, and `sealed-secrets` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Secrets Store CSI (`v1.6.2`) | external-secrets | sealed-secrets | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CSI DaemonSet) | Go (operator) | Go (controller) | Pure Rust (`srx-verify`) |
| Primary focus | Ephemeral CSI mounts | Sync to K8s Secrets | Git-encrypted Secrets | Local-first secret isolation |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund upstream vault API calls, provider upgrades, and per-node DaemonSet overhead.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized CSI secret mounting across Kubernetes worker nodes without custom sidecars (`v1.6.2`).
* **SRE / operator:** Wants dual-branch patch maintenance (`v1.6.2`, `v1.5.7`), `.trivyignore` visibility, and low issue churn (`24` issues).
* **Developer:** Wants pods to read rotated credentials cleanly from mounted files without redeploying images.
* **Switching costs and lock-in:** Moderate — `SecretProviderClass` manifests contain provider-specific parameters tied to the chosen vault backend.

---

## STRIDE Threat Model

| Category | Risk in Secrets Store CSI (`v1.6.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue pod impersonates vault identity | Bind workload identity via projected SA tokens |
| **Tampering** | Broad RBAC edits `SecretProviderClass` | Gate CRDs behind GitOps approvals |
| **Repudiation** | Missing audit of secret mount fetches | Enable upstream vault access audit logs |
| **Information Disclosure** | Synced Secret leaks inside etcd backups | Prefer ephemeral CSI mounts without sync |
| **Denial of Service** | Provider outage blocks new pod starts | Monitor CSI mount errors and vault SLAs |
| **Elevation of Privilege** | Privileged DaemonSet escapes node mount | Harden host mounts and pin `v1.6.2` digest |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Vault provider outage | High | Low | Pods stuck `ContainerCreating` | Mount-failure alert | Restore provider and retry pod startup |
| Accidental etcd sync enable | Medium | Medium | Secret bytes stored in etcd | Policy admission check | Disable sync and rotate affected secrets |
| Stale rotated secret file | Medium | Medium | Auth errors in running apps | App 401/403 alert | Enable rotation polling and reload hook |
| Unaudited `.trivyignore` | Medium | Low | Missed CVE in DaemonSet | Periodic scan review | Patch and drop expired ignore entries |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security-conscious platform and SRE teams running Kubernetes with external vaults. |
| **Positioning & Messaging** | Markets integrating external secrets stores with Kubernetes via CSI volumes (`secrets-store-csi-driver.sigs.k8s.io`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`1,579` stars), Helm `charts/`, and cloud-provider docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); pairs with commercial or OSS vault backends. |
| **Sales Motion & Adoption Loop** | Adopted via cloud EKS/AKS/GKE security guides and Kubernetes SIGs credibility. |
| **Ecosystem, Partnerships & Moats** | `1,579` stars, `347` forks, neutral SIG ownership, modular `provider/` plugin API. |
| **Retention, Expansion & Risks** | Teams seeking simpler env-var sync often choose `external-secrets` instead. |

### Sharbh Counter-GTM Playbook

* **Local secrets stay outside child processes:** Sharbh solves local agent secret isolation natively in pure Rust.
* **Clean remote `Interop`:** Record pinned `v1.6.2` tags, ephemeral-mount policy, and provider versions in `srx-verify` (`ADR-0008`).
* **Transparency on gaps:** Flag optional etcd sync risks and absent root `SECURITY.md` explicitly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Secrets Store CSI Driver Effective Today

* Provides the standard **`Apache-2.0`** Kubernetes CSI secrets driver (`v1.6.2`, `v1.5.7`, `1,579` stars, `347` forks, `24` issues) with `provider/`, `charts/`, `.trivyignore`, `SECURITY_CONTACTS`, and dual-branch patch maintenance.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves cluster CSI DaemonSets strictly out-of-process (`ADR-0008`).
* **Security receipts:** Tracks pinned `v1.6.2` tags, provider compatibility, and etcd-sync gates inside `srx-verify`.
* **Peer alignment:** Sits beside `external-secrets`, `OpenBao`, and `sealed-secrets` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Silently duplicating ephemeral secrets back into etcd stores by default.
* Shipping node-wide privileged DaemonSets without pinned digests or `.trivyignore` reviews.
* Relying on cluster CSI mounts for local developer laptop secret isolation.

---

## Primary Sources

* [kubernetes-sigs/secrets-store-csi-driver Repository (Apache-2.0)](https://github.com/kubernetes-sigs/secrets-store-csi-driver)
* [Secrets Store CSI Driver Docs](https://secrets-store-csi-driver.sigs.k8s.io/)
* [Secrets Store CSI Driver `v1.6.2` Release Notes](https://github.com/kubernetes-sigs/secrets-store-csi-driver/releases/tag/v1.6.2)
* [Secrets Store CSI Driver `LICENSE` (Apache-2.0)](https://github.com/kubernetes-sigs/secrets-store-csi-driver/blob/main/LICENSE)
* [Secrets Store CSI Driver `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/secrets-store-csi-driver/blob/main/SECURITY_CONTACTS)

---

## Cross-References

* [external-secrets Dossier](../external-secrets/README.md)
* [OpenBao Dossier](../openbao/README.md)
* [sealed-secrets Dossier](../sealed-secrets/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
