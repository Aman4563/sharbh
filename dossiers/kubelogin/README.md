# Azure kubelogin

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [Azure/kubelogin](https://github.com/Azure/kubelogin) | [azure.github.io/kubelogin](https://azure.github.io/kubelogin/)
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.10`, `Azure/azure-sdk-for-go/sdk/azcore v1.22.0`, `azidentity v1.14.0`, `azidentity/cache v0.4.0`, `Azure/go-autorest/autorest v0.11.29`, `adal v0.9.23`, `microsoft-authentication-extensions-for-go/cache`) Kubernetes `client-go` exec credential plugin for Azure authentication (`main.go`, `pkg/`, `docs/`, `CHANGELOG.md`, `SECURITY.md`, `Dockerfile`, `Makefile`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Azure kubelogin** (`Azure/kubelogin`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Azure/kubelogin` | SPDX `MIT` | release `v0.2.23` | stars `591` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `kubelogin` Kubernetes `client-go` exec credential plugin (`kubectl v1.11+`, `main.go`). |
| **TUI** | None | Non-interactive credential helper (device-code/browser prompt only during login). |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Auth exec plugin; no bundled IDE extension. |
| **Web** | None | Docs hosted at `azure.github.io/kubelogin/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `591` stars, `135` forks, `25` open issues, and `17` open PRs on `Azure/kubelogin` (`main` branch, HEAD `8f27d30e14` committed `2026-12-18`, pushed `2026-12-28`).
* **Verified releases:** Latest **`v0.2.23`** (`2026-12-18`), after `v0.2.22` (`2026-10-24`), `v0.2.21` (`2026-10-09`), and `v0.2.20` (`2026-09-23`).
* **Verified flags (`release notes`):** `convert-kubeconfig`, `--outfile` (`v0.2.22`, `#823`), `--pop-claims` (`v0.2.23`, `#839` multi-user warning).
* **Security reporting note:** Ships **`SECURITY.md`** and pins GitHub Actions to full commit SHAs (`v0.2.20`); `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Kubernetes exec credential plugin (`client-go`, `pkg/`):** Supplies short-lived Microsoft Entra ID / Azure AD tokens to `kubectl` (`v1.11+`) and Kubernetes SDK clients without embedding static bearer tokens in kubeconfigs.
* **Kubeconfig conversion (`convert-kubeconfig`):** Rewrites legacy Azure auth entries to `exec` plugin specs, writing safely to `--outfile` (`v0.2.22`) and warning when one `--pop-claims` value is applied across multiple users (`v0.2.23`, `#839`).
* **Token caching (`azidentity/cache v0.4.0`):** Caches Entra tokens using OS-aware auth extension caches to avoid repeated interactive prompts.
* **Rapid CVE patching cadence:** `v0.2.23` bumped `golang.org/x/net` to `v0.62.0`; `v0.2.22` bumped Go to **`1.26.10` for `CVE-2026-111943`**; `v0.2.21` bumped Go `1.26.6` for stdlib CVEs.
* **Release supply-chain hardening (`v0.2.20`):** Switched release asset publishing to GitHub CLI and pinned GitHub Actions workflows to full-length commit SHAs.
* **Official AKS authentication path:** README explicitly marks `azure.github.io/kubelogin/` and `Azure/kubelogin` as the sole official sources maintained by the AKS team.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`MIT`** `Azure kubelogin` strictly as an optional external Kubernetes Azure-auth **`Interop`** CLI (`ADR-0008`).

```mermaid
flowchart LR
    Kubectl["kubectl / client-go"] -->|"exec credential"| KL["kubelogin (v0.2.23)"]
    KL -->|"Entra ID / PoP / Workload ID"| AAD["Microsoft Entra ID"]
    AAD -->|"Short-lived Token"| Kubectl
    Sharbh["Sharbh / srx-verify (Auth Interop)"] --> KL
```

---

## Release Notes and Feature Evolution

* **`v0.2.23` (`2026-12-18`, pushed `2026-12-28`, `591` stars, `MIT`):** Added warning when `convert-kubeconfig` writes one `--pop-claims` value to several users (`#839`) and bumped `golang.org/x/net` to `v0.62.0`.
* **`v0.2.22` (`2026-10-24`):** Added `--outfile` flag to `convert-kubeconfig` (`#823`) and bumped Go to **`1.26.10` for `CVE-2026-111943`**.
* **`v0.2.21` (`2026-10-09`):** Bumped Go to `1.26.6` to patch stdlib CVEs.
* **`v0.2.20` (`2026-09-23`):** Replaced release action with GitHub CLI and pinned GitHub Actions to full commit SHAs.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Kubeconfig `users[].user.exec` stanza invoking `kubelogin`, token cache under OS cache directory (`azidentity/cache`), and `convert-kubeconfig` flags.
* **Key flags:** `convert-kubeconfig`, `--outfile`, `--pop-claims`.
* **Security scope:** Verify downloads come strictly from `Azure/kubelogin` (avoid lookalike sites per README warning), protect token cache permissions, pin `v0.2.23` digests, and follow `SECURITY.md`.
* **Keybindings:** None; credential exec helper.

---

## Developer Workflow Analysis

1. **Install verified binary:** Fetch `v0.2.23` strictly from official `Azure/kubelogin` GitHub Releases.
2. **Convert kubeconfig safely:** Run `kubelogin convert-kubeconfig --outfile <path>` and check any `--pop-claims` multi-user warning.
3. **Authenticate via exec plugin:** Use `kubectl` normally while `kubelogin` refreshes short-lived Entra tokens transparently.
4. **Archive receipts:** Record `v0.2.23` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `591` stars, `135` forks, `25` open issues, and `17` open PRs on `Azure/kubelogin` (`MIT`).
* **Token refresh latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Go exec plugin).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `Azure/kubelogin`.
* **Strong CVE responsiveness:** Shipped monthly `2026` releases patching **`CVE-2026-111943`** (Go `1.26.10`), stdlib CVEs (Go `1.26.6`), and `golang.org/x/net v0.62.0`, plus SHA-pinned Actions.
* **Lookalike/typosquat warning:** README explicitly warns users that only `azure.github.io/kubelogin/` and `Azure/kubelogin` are official sources.
* **Legacy transitive SDKs:** `go.mod` still references `go-autorest/autorest v0.11.29` and `adal v0.9.23` for backward compatibility.

---

## Architectural Trade-offs and Limitations

* **Azure-specific auth plugin:** Targets Microsoft Entra ID / AKS exclusively; AWS EKS uses IAM authenticator/`eksctl` and GKE uses `gke-gcloud-auth-plugin`.
* **Deprecated ADAL compatibility:** Carrying `adal` and `go-autorest` widens the Go module graph even as newer `azidentity` paths replace them.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`MIT`**, `SECURITY.md`, SHA-pinned Actions. | Azure/AKS-only authentication scope. |
| Fast `CVE-2026-111943` & `x/net` patching. | Legacy `go-autorest`/`adal` deps remain. |

| Opportunities | Threats |
| :--- | :--- |
| Safer `--outfile` + PoP claim warnings. | Lookalike sites / fake binary downloads. |
| Official AKS exec-plugin standard. | Token cache theft on shared workstations. |

* **Strategic takeaway:** Keep **`MIT`** `Azure kubelogin` strictly as an optional external Kubernetes Azure-auth **`Interop`** CLI pinned at `v0.2.23+` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | kubelogin (`v0.2.23`) | cloud-provider-azure (`v1.37.7`) | cloud-provider-gcp (`v37.3.17`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.10`) | Go (`go 1.27.0`) | Go (`go 1.27.4`) | Pure Rust (`srx-verify`) |
| Primary role | AKS exec auth plugin | Azure CCM controller | GCP CCM + auth plugin | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** OSS license; eliminates static kubeconfig token rotation toil on AKS fleets.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes Entra ID / PoP / Workload Identity exec-plugin authentication across AKS developer and CI kubeconfigs (`v0.2.23`).
* **SRE / operator:** Converts legacy kubeconfigs safely via `--outfile` (`v0.2.22`) while avoiding multi-user `--pop-claims` mix-ups (`v0.2.23`).
* **Developer:** Runs `kubectl` against AKS clusters using short-lived cached tokens without copying long-lived secrets.
* **Switching costs and lock-in:** Low — uses standard Kubernetes `client-go` exec credential API; primary churn trigger is migrating away from Azure/AKS.

---

## STRIDE Threat Model

| Category | Risk in kubelogin (`v0.2.23`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Fake download mirror serves trojan | Fetch strictly from `Azure/kubelogin` & verify SHA |
| **Tampering** | Wrong `--pop-claims` across users | Upgrade to `v0.2.23+` (`#839` warning) |
| **Repudiation** | Unrecorded kubeconfig edits | Write via `--outfile` & review diff |
| **Information Disclosure** | Shared token cache leaks bearer JWT | Restrict cache dir perms (`0700`) / OS keychain |
| **Denial of Service** | Stale token cache blocks CI logins | Clear cache & use Workload Identity in CI |
| **Elevation of Privilege** | Over-scoped Entra RBAC group claims | Enforce least-privilege AKS RBAC bindings |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `CVE-2026-111943` on old Go | High | Medium | TLS verification risk | Version check `< 0.2.22` | Upgrade to `v0.2.23+` |
| Multi-user `--pop-claims` bug | Medium | Low | Auth failure on shared kubeconfig | `v0.2.23` CLI warning | Convert per-user with `--outfile` |
| Typosquatted binary download | Critical | Low | Credential theft | Source URL & hash check | Download strictly from `Azure/kubelogin` |
| Legacy `adal` deprecation | Low | Medium | Future breakage | Dep audit | Migrate flows to `azidentity` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise engineering and SRE teams operating AKS clusters with Microsoft Entra ID. |
| **Positioning & Messaging** | Official AKS `client-go` exec credential plugin for Azure authentication. |
| **Distribution & Acquisition Channels** | Distributed via `Azure/kubelogin` (`591` stars), official AKS CLI docs, and Homebrew. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); maintained by the Azure Kubernetes Service team. |
| **Sales Motion & Adoption Loop** | Bundled as the recommended auth step in every AKS RBAC/Entra onboarding guide. |
| **Ecosystem, Partnerships & Moats** | Official Microsoft/AKS ownership, PoP claim support, and SHA-pinned release pipeline. |
| **Retention, Expansion & Risks** | Tied strictly to Azure/AKS ecosystem; legacy `adal` maintenance debt. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave cloud auth exec helpers external.
* **Verified `Interop` receipts:** Pin `v0.2.23` digests and official origin checks inside `srx-verify` (`ADR-0008`).
* **Secrets outside child processes:** Never dump cached Entra tokens into agent prompts or logs.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Azure kubelogin Effective Today

* Offers the official **`MIT`** AKS exec credential plugin (`v0.2.23`, `591` stars, `135` forks) with prompt **`CVE-2026-111943`** and `golang.org/x/net` fixes, `--outfile` support, `--pop-claims` safety warnings, SHA-pinned Actions, `SECURITY.md`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Kubernetes cloud auth plugins strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.2.23` digests and official GitHub origin checks inside `srx-verify`.
* **Peer alignment:** Sits beside `cloud-provider-azure`, `cloud-provider-aws`, and `cloud-provider-gcp`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Embedding cloud-specific auth SDKs (`adal`, `go-autorest`) inside Sharbh's pure-Rust core.
* Silently overwriting shared kubeconfig entries without `--outfile` or claim-conflict warnings.
* Allowing unverified third-party mirrors for credential helpers.

---

## Primary Sources

* [Azure/kubelogin Repository (MIT)](https://github.com/Azure/kubelogin)
* [kubelogin Documentation](https://azure.github.io/kubelogin/)
* [kubelogin `v0.2.23` Release Notes](https://github.com/Azure/kubelogin/releases/tag/v0.2.23)
* [kubelogin `v0.2.22` Release Notes (`CVE-2026-111943`)](https://github.com/Azure/kubelogin/releases/tag/v0.2.22)

---

## Cross-References

* [Kubernetes Cloud Provider Azure Dossier](../cloud-provider-azure/README.md)
* [Kubernetes Cloud Provider AWS Dossier](../cloud-provider-aws/README.md)
* [Kubernetes Cloud Provider GCP Dossier](../cloud-provider-gcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
