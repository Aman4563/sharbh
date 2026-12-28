# helm-secrets

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [jkroepke/helm-secrets](https://github.com/jkroepke/helm-secrets) *(`github.com/jkroepke/helm-secrets/wiki`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Shell / Helm plugin** decrypting `sops` and secret backends for Helm (`plugin.yaml`, `plugins/`, `scripts/`, `contrib/`, `docs/`, `examples/`, `tests/`, `Dockerfile`, `USERS.md`, `AGENTS.md`, `artifacthub-repo.yml`, `completion.yaml`, `codecov.yml`, `renovate.json`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **helm-secrets** (`jkroepke/helm-secrets`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `jkroepke/helm-secrets` | SPDX `Apache-2.0` | release `v4.7.12` | stars `2,049` | pushed `2026-12-25` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `helm secrets` plugin (`plugin.yaml`, `plugins/`, `scripts/`) decrypting values files during Helm commands. |
| **TUI** | None | Headless Helm CLI plugin only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Helm CLI plugin; no bundled IDE extension. |
| **Web** | None | Wiki hosted at `github.com/jkroepke/helm-secrets/wiki`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,049` stars, `158` forks, and `1` open issue on `jkroepke/helm-secrets` (`main` branch).
* **Verified releases:** `v4.7.12` (`2026-12-19`), `v4.7.11` (`2026-11-12`), `v4.7.10` (`2026-10-25`), `v4.7.9` (`2026-10-07`), and `v4.7.8` (`2026-09-23`), pushed `2026-12-25`.
* **Packaging & repo hygiene:** Ships `plugin.yaml`, `plugins/`, `scripts/`, `contrib/`, `docs/`, `examples/`, `tests/`, `Dockerfile`, `USERS.md`, `AGENTS.md`, `artifacthub-repo.yml`, `completion.yaml`, `codecov.yml`, and `renovate.json`.
* **Security reporting note:** **No root `SECURITY.md` observed and `securityPolicyUrl: null`**; `1` published GitHub Security Advisory verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Helm secret-backend wrapper (`plugin.yaml`, `plugins/`, `scripts/`):** Decrypts encrypted values files transparently across `helm` install, upgrade, template, and `helm-diff` workflows.
* **Pluggable backend architecture (`sops`, `vals`):** Integrates directly with `sops` and external secret resolvers using explicit `backend!` prefixes.
* **Path-traversal advisory (`GHSA-8r99-ccp5-4hrf`):** Disclosed `2026-11-12` (`medium`) that path traversal in the `backend!` prefix allows code execution when `vals` is not available; remediated in the `v4.7.11` / `v4.7.12` track.
* **Rapid patch cadence (`v4.7.12`, `v4.7.11`, `v4.7.10`, `v4.7.9`, `v4.7.8`):** Five releases shipped across three months through December `2026`, with commits pushed `2026-12-25`.
* **Minimal open backlog (`1` open issue across `2,049` stars):** Fast maintainer triage across `158` forks.
* **Shell completion & container support (`completion.yaml`, `Dockerfile`, `contrib/`):** Supports CI runners and interactive developer shells.
* **Documentation & adopter list (`docs/`, `examples/`, `USERS.md`, `AGENTS.md`):** Documents `helmfile` and GitOps integration recipes.
* **Missing repo-local security pointer:** Neither root `SECURITY.md` nor GitHub `securityPolicyUrl` is present on `jkroepke/helm-secrets`.
* **Secret plaintext lifecycle:** Decrypts values transiently into temporary files or streams, so cleanup traps and CI log masking remain mandatory.
* **Complements `helm`, `helm-diff`, `helmfile`, & `sops`:** Bridges encrypted GitOps values directly into `helmfile` and `helm-diff` pipelines.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `helm-secrets` strictly as an optional external Helm-secret **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Enc["Encrypted Values (sops)"] --> HS["helm-secrets Plugin (v4.7.12)"]
    HS --> Helm["helm & helmfile Commands"]
    HS --> Diff["helm-diff (Masked Output)"]
    Test["tests/ & contrib/ CI"] --> HS
    Sharbh["Sharbh / srx-verify (Secrets Interop)"] --> HS
```

---

## Release Notes and Feature Evolution

* **`v4.7.12` (`2026-12-19`, pushed `2026-12-25`, `2,049` stars, `Apache-2.0`):** Latest patch after `v4.7.11` (`2026-11-12`, aligned with `GHSA-8r99-ccp5-4hrf`), `v4.7.10` (`2026-10-25`), `v4.7.9` (`2026-10-07`), and `v4.7.8` (`2026-09-23`).
* **Active patch discipline:** Monthly/biweekly releases keeping `v4.7.x` current with `sops` and Helm changes.
* **Fresh December commits:** Pushes landed on `2026-12-25`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `plugin.yaml`, `completion.yaml`, `examples/`, `docs/`, and Helm plugin directories.
* **Security scope:** Always pin `v4.7.12` (at or above the `v4.7.11` fix track for `GHSA-8r99-ccp5-4hrf`), reject untrusted `backend!` values references in PRs, keep decrypted output masked inside CI and `helm-diff`, verify release SHA256 checksums, and note **no root `SECURITY.md` and `securityPolicyUrl: null`**.
* **Keybindings:** None; headless Helm CLI plugin.

---

## Developer Workflow Analysis

1. **Pin patched plugin (`v4.7.12`):** Verify plugin archive SHA256 checksums before use in CI or local shells.
2. **Audit `backend!` prefixes:** Block untrusted PRs from injecting arbitrary `backend!` paths when executing secret decryption.
3. **Mask rendered output:** Pipe decrypt operations exclusively into Helm or masked `helm-diff` runs, never raw CI logs.
4. **Archive receipts:** Store `v4.7.12` pins and encrypted file hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,049` stars, `158` forks, and `1` open issue on `jkroepke/helm-secrets` (`Apache-2.0`).
* **Decrypt wrapper latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI plugin wrapper).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`1`, verified `2026-12-28` HTTP 200):**
  * **`GHSA-8r99-ccp5-4hrf`** ([GHSA-8r99-ccp5-4hrf](https://github.com/jkroepke/helm-secrets/security/advisories/GHSA-8r99-ccp5-4hrf), `medium`, published `2026-11-12`): Path traversal in the `backend!` prefix allows code execution when `vals` is not available; upgrade to `v4.7.11` / `v4.7.12` or newer.
* **No root `SECURITY.md` and `securityPolicyUrl: null`:** Personal-namespace repo lacks a formal disclosure policy pointer.
* **Shell-wrapper attack surface:** Shell-based plugin scripts require extra care against argument injection and path traversal in untrusted charts.
* **Temp-file plaintext leak risk:** Interrupted runs can leave decrypted values temporarily on disk if cleanup traps fail.

---

## Architectural Trade-offs and Limitations

* **`helm-secrets` vs. External Secrets / Vault CSI:** Zero in-cluster controller overhead and easy GitOps adoption with `sops`, trading away automatic live secret rotation and stronger process isolation.
* **Shell plugin vs. pure Rust:** Ties tightly into Helm's CLI plugin system (`plugin.yaml`), kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps Helm secret plugins strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `2,049` stars, `1` open issue (`v4.7.12`). | `GHSA-8r99-ccp5-4hrf` path traversal history. |
| Seamless fit with `sops`, `helmfile`, `helm-diff`. | No root `SECURITY.md` & `securityPolicyUrl: null`. |

| Opportunities | Threats |
| :--- | :--- |
| Simplifies encrypted Helm values in Git. | Cluster-side secret operators reduce CLI use. |
| Fast patch cadence (`5` releases in 3 months). | Shell-script design widens injection risks. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `helm-secrets` strictly as an optional external Helm-secret **`Interop`** target pinned to patched `v4.7.12` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | helm-secrets (`v4.7.12`) | sops | helm-diff (`v3.15.16`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`MPL-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Shell/Plugin | Go (CLI) | Go (CLI plugin) | Pure Rust (`srx-verify`) |
| Primary role | Helm secret wrapper | File encryption | Pre-upgrade diff | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund KMS key management, patch tracking, and CI secret isolation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants encrypted `sops` values decrypted transparently during `helmfile` and `helm` runs (`v4.7.12`).
* **SRE / operator:** Wants patched plugin versions (`GHSA-8r99-ccp5-4hrf`) with zero plaintext secrets left on disk or logs.
* **Developer:** Wants simple `helm secrets` commands matching local Git workflows without raw base64 handling.
* **Switching costs and lock-in:** Low — underlying encrypted YAML remains standard `sops` format usable independently.

---

## STRIDE Threat Model

| Category | Risk in helm-secrets (`v4.7.12`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered plugin tarball in CI | Pin `v4.7.12` SHA256 release checksums |
| **Tampering** | Crafted `backend!` path (`GHSA-8r99-ccp5-4hrf`) | Upgrade past `v4.7.11` & validate refs |
| **Repudiation** | Missing audit of secret decrypt runs | Log encrypted file hashes in `srx-verify` |
| **Information Disclosure** | Decrypted values printed or left on disk | Redact logs & use tmpfs scratch cleanup |
| **Denial of Service** | KMS outage stalls Helm deploys | Monitor KMS SLAs & retry cleanly |
| **Elevation of Privilege** | Code execution via missing `vals` fallback | Patch `v4.7.12` & isolate untrusted PRs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched `GHSA-8r99-ccp5-4hrf` | High | Medium | CI code execution | Advisory scan alert | Upgrade to `v4.7.12` |
| Plaintext leak in CI log | High | Medium | Credential exposure | Log secret scanner | Rotate secrets & mask output |
| Leftover decrypted tmp file | Medium | Low | Local secret exposure | Cleanup audit | Wipe tmpfs & kill stale jobs |
| Missing `SECURITY.md` | Low | Medium | Delayed vuln contact | Policy audit | Monitor releases directly |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers, SREs, and DevOps teams storing encrypted Helm values in Git. |
| **Positioning & Messaging** | Helm plugin managing encrypted secret values via `sops` and pluggable backends. |
| **Distribution & Acquisition Channels** | Distributed via `jkroepke/helm-secrets` (`2,049` stars), `artifacthub-repo.yml`, and `helmfile` docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); independent maintainer project. |
| **Sales Motion & Adoption Loop** | Adopted directly alongside `helmfile`, `helm-diff`, and `sops`. |
| **Ecosystem, Partnerships & Moats** | `1` open issue, rapid `v4.7.x` cadence, `USERS.md`, `artifacthub-repo.yml`. |
| **Retention, Expansion & Risks** | `GHSA-8r99-ccp5-4hrf`, shell-wrapper surface, and missing `SECURITY.md` require vigilance. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Helm plugins external.
* **Advisory-gated `Interop`:** Block releases below `v4.7.11` (`GHSA-8r99-ccp5-4hrf`) in `srx-verify` (`ADR-0008`).
* **No secrets in children:** Keep decryption outside untrusted agent child processes (`AGENTS.md`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes helm-secrets Effective Today

* Provides a widely used **`Apache-2.0`** Helm secret-decryption plugin (`v4.7.12`, `2,049` stars, `158` forks, `1` open issue) integrating cleanly with `helm`, `helmfile`, `helm-diff`, and `sops`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps shell-based Helm plugins strictly out-of-process (`ADR-0008`).
* **Patch & hash receipts:** Tracks `v4.7.12` pins and encrypted artifact digests inside `srx-verify`.
* **Peer alignment:** Sits beside `helm`, `helm-diff`, `helmfile`, and `sops` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Dispatching unvalidated `backend!` prefix paths to shell execution fallbacks (`GHSA-8r99-ccp5-4hrf`).
* Leaving decrypted secret material inside child-process environments or persistent CI logs.
* Embedding shell Helm plugins inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [jkroepke/helm-secrets Repository (Apache-2.0)](https://github.com/jkroepke/helm-secrets)
* [helm-secrets Wiki](https://github.com/jkroepke/helm-secrets/wiki)
* [helm-secrets `v4.7.12` Release Notes](https://github.com/jkroepke/helm-secrets/releases/tag/v4.7.12)
* [helm-secrets `GHSA-8r99-ccp5-4hrf` Advisory](https://github.com/jkroepke/helm-secrets/security/advisories/GHSA-8r99-ccp5-4hrf)

---

## Cross-References

* [Helm Dossier](../helm/README.md)
* [helm-diff Dossier](../helm-diff/README.md)
* [Helmfile Dossier](../helmfile/README.md)
* [SOPS Dossier](../sops/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
