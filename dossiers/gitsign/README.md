# Sigstore Gitsign

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [sigstore/gitsign](https://github.com/sigstore/gitsign)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` file verified directly; GitHub reported `NOASSERTION`)
* **Language / Stack:** **Go** (`go 1.27.4`, `github.com/go-git/go-git/v5 v5.19.4`, `github.com/sigstore/cosign/v3 v3.1.6`, `github.com/sigstore/fulcio v1.10.2`, `github.com/sigstore/rekor v1.6.5`, `github.com/sigstore/sigstore-go v1.4.1`) keyless Sigstore Git commit signing CLI (`main.go`, `cmd/`, `internal/`, `pkg/`, `docs/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Sigstore Gitsign** (`sigstore/gitsign`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sigstore/gitsign` | SPDX `Apache-2.0` | release `v0.18.0` | stars `1145` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `gitsign` and `gitsign-credential-cache` CLIs (`main.go`, `cmd/`) invoked transparently by `git`. |
| **TUI** | None | Browser OIDC flow plus CLI output; no TUI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Indirect | Works indirectly inside IDEs that invoke `git` commit signing hooks. |
| **Web** | None | Docs inside `docs/`; no hosted web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,145` stars, `96` forks, `33` open issues, and `14` open PRs on `sigstore/gitsign` (`main` branch, HEAD `9da26636cb` committed `2026-12-18`, pushed `2026-12-28`).
* **Verified releases:** Latest **`v0.18.0`** (`2026-10-20`), after `v0.17.1` (`2026-08-05`), `v0.17.0` (`2026-07-29`), and `v0.16.1` (`2026-06-09`).
* **Key `v0.18.0` config & env vars:** `gitsign.credentialCacheMode=system` or `GITSIGN_CREDENTIAL_CACHE_MODE=system` (`#865`) enables OS keyring caching without running the `gitsign-credential-cache` `socket` daemon.
* **Live Security Advisories (`4`):** `GHSA-7rmh-48mx-2vwc` / `CVE-2026-44309` `[medium]` (`< v0.16.0`, patched `v0.16.0`), `GHSA-7c37-gx6w-8vc5` / `CVE-2026-44310` `[medium]` (`>= v0.4.0`, patched `v0.15.0`), `GHSA-8pmp-678w-c8xx` / `CVE-2024-51746` `[low]` (`< 0.11.0`, patched `0.11.0`), and `GHSA-xvrc-2wvh-49vc` / `CVE-2023-47122` `[medium]` (`>= 0.6.0`, patched `v0.8.0`). Note **no root `SECURITY.md`** is present.

---

## Core Concepts and Technical Mechanisms

* **Keyless Git commit signing (`main.go`, `cmd/`):** Replaces long-lived GPG/SSH keys with ephemeral OIDC-bound X.509 certificates issued by Fulcio for Git commit and tag signatures.
* **Fulcio CA integration (`github.com/sigstore/fulcio v1.10.2`):** Requests short-lived signing certificates tying developer OIDC identity to commit timestamps.
* **Rekor transparency logging (`github.com/sigstore/rekor v1.6.5`):** Records signed commit artifacts inside Rekor transparency logs for auditable non-repudiation.
* **Sigstore Go verifier (`github.com/sigstore/sigstore-go v1.4.1`, `cosign/v3 v3.1.6`):** Uses current `sigstore-go` and `cosign/v3` cryptographic verification libraries with local TUF trust roots.
* **Git object handling (`github.com/go-git/go-git/v5 v5.19.4`):** Parses commit objects and verification bytes cleanly in pure Go (`go 1.27.4`).
* **System keyring credential caching (`#865`, `v0.18.0`):** Caches ephemeral private keys and Fulcio cert chains inside the OS keyring via `gitsign.credentialCacheMode=system` or `GITSIGN_CREDENTIAL_CACHE_MODE=system`, eliminating the `socket` daemon.
* **Commit-byte normalization fix (`GHSA-7rmh-48mx-2vwc`, `CVE-2026-44309`, `v0.16.0`):** Stopped `gitsign verify` from accepting signatures over `go-git`-normalized bytes that enabled trust confusion on malformed commits.
* **Empty-PKCS7 panic fix (`GHSA-7c37-gx6w-8vc5`, `CVE-2026-44310`, `v0.15.0`):** Fixed `gitsign --verify` panicking on empty-certificate PKCS7 inputs and exiting `0` to bypass exit-code callers.
* **Historical Rekor/TUF fixes (`CVE-2024-51746`, `CVE-2023-47122`):** Fixed incorrect Rekor entry matching (`0.11.0`) and API-fetched public keys replacing local TUF clients (`v0.8.0`).
* **Library & docs layout (`internal/`, `pkg/`, `docs/`):** Separates reusable verification packages (`pkg/`) and internal helpers (`internal/`) from CLI entrypoints.
* **Why Sharbh uses it as Interop:** Sharbh keeps direct SSH commit signing natively and classifies **`Apache-2.0`** `Gitsign` strictly as an optional external keyless-signing **`Interop`** CLI gated at **`>= v0.16.0`** (prefer **`v0.18.0+`**) (`ADR-0008`).

```mermaid
flowchart LR
    Git["git commit / verify"] --> GS["gitsign CLI (v0.18.0+)"]
    GS --> Keyring["OS Keyring Cache (#865)"]
    GS --> Fulcio["sigstore/fulcio v1.10.2"]
    GS --> Rekor["sigstore/rekor v1.6.5 + TUF"]
    Sharbh["Sharbh / srx-verify (Signing Interop)"] --> GS
```

---

## Release Notes and Feature Evolution

* **`v0.18.0` (`2026-10-20`, `main` `9da26636cb`, pushed `2026-12-28`, `1,145` stars, `Apache-2.0`):** Added OS system keyring credential caching (`#865`) via `gitsign.credentialCacheMode=system` / `GITSIGN_CREDENTIAL_CACHE_MODE=system` removing the need for the `gitsign-credential-cache` `socket` daemon.
* **`v0.17.1` (`2026-08-05`) & `v0.17.0` (`2026-07-29`):** Incremental maintenance updates building on `v0.16.1` (`2026-06-09`).
* **`v0.16.0` (`2026-05` security baseline):** Patched **`GHSA-7rmh-48mx-2vwc`** / **`CVE-2026-44309`** (`go-git`-normalized commit bytes), following **`v0.15.0`** which patched **`GHSA-7c37-gx6w-8vc5`** / **`CVE-2026-44310`**.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Git config keys (`gitsign.credentialCacheMode=system` vs. `socket`), environment variables (`GITSIGN_CREDENTIAL_CACHE_MODE=system`), and local TUF trust root state.
* **Minimum safe version:** Hard-gate at **`>= v0.16.0`** (prefer **`v0.18.0+`** for OS keyring caching without background sockets).
* **Trust scope:** Requires explicit OIDC issuer and identity claims during verification; never accept `< v0.16.0` exit-code-only verification results in CI.
* **Keybindings:** None; Git signing driver CLI.

---

## Developer Workflow Analysis

1. **Enable keyring cache:** Set `gitsign.credentialCacheMode=system` (or `GITSIGN_CREDENTIAL_CACHE_MODE=system`) on `v0.18.0+` to avoid running `gitsign-credential-cache`.
2. **Sign commit keylessly:** Run `git commit -S` to acquire a short-lived Fulcio certificate and publish to Rekor.
3. **Verify strictly:** Run `gitsign verify` on **`>= v0.16.0`** pinning exact OIDC issuer and subject identity.
4. **Archive receipts:** Compare `gitsign` verification outcomes alongside SSH signatures inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,145` stars, `96` forks, `33` open issues, and `14` open PRs on `sigstore/gitsign` (`Apache-2.0`).
* **Sign/verify latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (CLI; `v0.18.0` removes persistent `socket` daemon when using OS keyring mode).

---

## Security Posture, CVEs, and User Pain Points

* **Verification normalization (`GHSA-7rmh-48mx-2vwc` / `CVE-2026-44309`, `[medium]`, `2026-05-06`):** Affects `< v0.16.0`, **patched `v0.16.0`** — `gitsign verify` accepted signatures over `go-git`-normalized bytes, enabling trust confusion on malformed commits.
* **Panic-exit-0 bypass (`GHSA-7c37-gx6w-8vc5` / `CVE-2026-44310`, `[medium]`, `2026-05-04`):** Affects `>= v0.4.0`, **patched `v0.15.0`** — `gitsign --verify` panicked on empty-certificate PKCS7 and exited `0`, bypassing exit-code callers.
* **Older Rekor/TUF flaws:** `GHSA-8pmp-678w-c8xx` / `CVE-2024-51746` (`[low]`, patched `0.11.0`) and `GHSA-xvrc-2wvh-49vc` / `CVE-2023-47122` (`[medium]`, patched `v0.8.0`).
* **Missing root `SECURITY.md`:** Relies on parent `sigstore` org disclosure policy rather than a root `SECURITY.md`; GitHub license classifier returned `NOASSERTION` even though `LICENSE` is verified `Apache-2.0`.

---

## Architectural Trade-offs and Limitations

* **Keyless convenience vs. online dependency:** Removes static GPG key management, yet requires reachable OIDC/Fulcio/Rekor endpoints during signing and online/offline transparency bundles during verification.
* **History of subtle verification bugs:** Four distinct verification advisories underscore the need to pin **`>= v0.16.0`** and prefer simpler native SSH signing for local maintainer workflows.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `1,145` stars, `go 1.27.4`. | Four verification advisories in `< v0.16.0`. |
| OS keyring cache (`#865`, no daemon). | No root `SECURITY.md`; `NOASSERTION` metadata. |

| Opportunities | Threats |
| :--- | :--- |
| Zero long-lived signing keys for CI/OSS. | Online Fulcio/Rekor outages block commits. |
| Aligned `sigstore-go v1.4.1` / `cosign/v3`. | Subtle parser bugs bypassing CI checks. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Gitsign` strictly as an optional external keyless-signing **`Interop`** CLI gated at **`>= v0.16.0`** (prefer **`v0.18.0+`**), while Sharbh keeps SSH signing as its native default (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Gitsign (`v0.18.0`) | Policy Controller (`v0.15.1`) | Security Profiles Operator (`v1.1.3`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.4`) | Go (`go 1.27.3`) | Go + C/eBPF (`go 1.27.0`) | Pure Rust |
| Primary role | Keyless Git commit signing | K8s Sigstore admission | Seccomp/SELinux/AppArmor | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; low maintenance when paired with public Sigstore infrastructure, or higher ops cost for private Fulcio/Rekor deployments.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Eliminates long-lived GPG private keys across developer laptops and ephemeral CI runners using OIDC-backed Fulcio certificates.
* **SRE / operator:** Audits commit provenance in Rekor transparency logs and enforces **`>= v0.16.0`** verification gates (`CVE-2026-44309`, `CVE-2026-44310`).
* **Developer:** Caches short-lived signing certs inside the OS keyring (`gitsign.credentialCacheMode=system`, `#865`) without managing background socket daemons.
* **Switching costs and lock-in:** Moderate — Git still reads standard signatures, yet historical keyless commits depend on Fulcio/Rekor transparency bundles; migration friction involves dual-verifying old commits alongside SSH/GPG keys, and churn triggers include offline air-gap requirements or repeated verifier advisories.

---

## STRIDE Threat Model

| Category | Risk in Gitsign (`v0.18.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Normalized commit byte confusion (`CVE-2026-44309`) | Enforce **`>= v0.16.0`** & exact raw-byte checks |
| **Tampering** | Empty PKCS7 exit-0 bypass (`CVE-2026-44310`) | Block `< v0.15.0` & validate full verifier output |
| **Repudiation** | Wrong Rekor entry matched (`CVE-2024-51746`) | Require `>= v0.16.0` + `rekor v1.6.5` checks |
| **Information Disclosure** | Public Rekor logs expose commit email | Warn users about permanent transparency logs |
| **Denial of Service** | Fulcio/Rekor outage stops signing | Keep SSH signing fallback available locally |
| **Elevation of Privilege** | Untrusted API key fetch (`CVE-2023-47122`) | Enforce local TUF trust roots (`sigstore-go v1.4.1`) |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `CVE-2026-44309` commit-byte confusion | High | Low | Forged/ambiguous commit trust | Version gate `< v0.16.0` | Upgrade `v0.18.0+` & re-verify raw commits |
| `CVE-2026-44310` panic-exit-0 bypass | High | Medium | Accepted invalid commit in CI | Version gate `< v0.15.0` | Upgrade `v0.18.0+` & assert stdout |
| Offline/air-gapped commit attempt | Medium | Medium | Blocked signing workflow | Network/OIDC timeout | Fall back to native SSH signing |
| Stale `socket` cache daemon | Low | Low | Failed cached credential read | Commit signing error | Switch to `credentialCacheMode=system` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native OSS projects and enterprises adopting keyless Sigstore provenance. |
| **Positioning & Messaging** | Keyless Git signing using OpenID Connect, Fulcio, and Rekor. |
| **Distribution & Acquisition Channels** | Distributed via `sigstore/gitsign` (`1,145` stars), GitHub Releases, and Sigstore docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); OpenSSF/Sigstore community governance. |
| **Sales Motion & Adoption Loop** | Adopted directly by teams already deploying `cosign` and `policy-controller`. |
| **Ecosystem, Partnerships & Moats** | Integrated with `sigstore-go v1.4.1`, `cosign/v3`, `fulcio`, `rekor`, and OS keyrings. |
| **Retention, Expansion & Risks** | Privacy trade-offs of public Rekor logs and past verifier CVEs (`< v0.16.0`). |

### Sharbh Counter-GTM Playbook

* **SSH signing by default:** Sharbh keeps native SSH signing (`commit.gpgsign=true`) offline-capable and zero-daemon.
* **Advisory-gated `Interop`:** Hard-block `gitsign < v0.16.0` and prefer **`v0.18.0+`** OS keyring caching (`ADR-0008`).
* **Privacy awareness:** Remind users that public Rekor logs record signing emails permanently.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Sigstore Gitsign Effective Today

* Active **`Apache-2.0`** keyless Git signing CLI (`1,145` stars, `96` forks, `v0.18.0`) tracking `go 1.27.4`, `sigstore-go v1.4.1`, `cosign/v3 v3.1.6`, `fulcio v1.10.2`, `rekor v1.6.5`, and daemonless OS keyring caching (`#865`).

### 2. How Sharbh Outperforms or Uses It

* **Advisory-gated `Interop`:** Requires **`>= v0.16.0`** (prefer **`v0.18.0+`**) to eliminate `CVE-2026-44309`, `CVE-2026-44310`, `CVE-2024-51746`, and `CVE-2023-47122` (`ADR-0008`).
* **Offline-first SSH default:** Sharbh commits directly with SSH keys without relying on external OIDC/Rekor availability.
* **Peer alignment:** Complements `cosign`, `rekor`, `fulcio`, and `policy-controller`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Accepting exit code `0` after a verifier panic (`CVE-2026-44310`).
* Verifying normalized parser bytes instead of raw canonical Git commit bytes (`CVE-2026-44309`).
* Fetching Rekor verification keys directly from API endpoints instead of local TUF roots (`CVE-2023-47122`).

---

## Primary Sources

* [sigstore/gitsign Repository (Apache-2.0)](https://github.com/sigstore/gitsign)
* [Gitsign `v0.18.0` Release Notes](https://github.com/sigstore/gitsign/releases/tag/v0.18.0)
* [`GHSA-7rmh-48mx-2vwc` / `CVE-2026-44309` Advisory](https://github.com/sigstore/gitsign/security/advisories/GHSA-7rmh-48mx-2vwc)
* [`GHSA-7c37-gx6w-8vc5` / `CVE-2026-44310` Advisory](https://github.com/sigstore/gitsign/security/advisories/GHSA-7c37-gx6w-8vc5)

---

## Cross-References

* [Sigstore Policy Controller Dossier](../policy-controller/README.md)
* [Sigstore Cosign Dossier](../cosign/README.md)
* [Sigstore Rekor Dossier](../rekor/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
