# step-ca

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [smallstep/certificates](https://github.com/smallstep/certificates) *(`smallstep.com/certificates`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** private CA, ACME, SCEP, and SSH certificate server (`acme/`, `api/`, `authority/`, `autocert/`, `ca/`, `cas/`, `cmd/`, `commands/`, `db/`, `debian/`, `docker/`, `errs/`, `examples/`, `internal/`, `logging/`, `middleware/`, `monitoring/`, `pki/`, `policy/`, `scep/`, `scripts/`, `server/`, `systemd/`, `templates/`, `test/`, `webhook/`, `cosign.pub`, `SECURITY.md`, `CHANGELOG.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **step-ca** (`smallstep/certificates`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `smallstep/certificates` | SPDX `Apache-2.0` | release `v0.31.0` | stars `9,190` | pushed `2026-12-24` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `step-ca` server binary (`cmd/`, `commands/`) alongside systemd/Docker packaging. |
| **TUI** | None | Headless PKI daemon and API server only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Server PKI tooling; no IDE plugin bundled. |
| **Web** | None | Exposes ACME/SCEP/CA HTTPS APIs; docs hosted at `smallstep.com/certificates`. |
| **Mobile** | None | Device enrollment uses SCEP/ACME protocols; no mobile app bundled. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `9,190` stars, `640` forks, and `257` open issues on `smallstep/certificates` (`master` branch).
* **Verified releases:** `v0.31.0` (`2026-12-16`), plus release candidates `v0.31.1-rc1` (`2026-12-17`), `v0.31.0-rc4` (`2026-12-16`), and `v0.31.0-rc3` (`2026-12-15`), pushed `2026-12-24`.
* **Signed release verification:** Ships `cosign.pub` directly at repository root alongside `SECURITY.md` and `CHANGELOG.md`.
* **Rich protocol packages:** Dedicated root trees for `acme/`, `scep/`, `pki/`, `policy/`, `webhook/`, `autocert/`, `cas/`, and `monitoring/`.

---

## Core Concepts and Technical Mechanisms

* **Core authority engine (`authority/`, `ca/`, `cas/`):** Issues short-lived X.509 and SSH certificates using pluggable certificate-authority backends.
* **ACME server (`acme/`):** Automates TLS certificate issuance and renewal using standard ACME challenges internally.
* **SCEP endpoint (`scep/`):** Supports device-enrollment certificate workflows for managed endpoints and infrastructure gear.
* **Policy and webhook enforcement (`policy/`, `webhook/`):** Evaluates allowed names, templates (`templates/`), and external authorization webhooks before signing.
* **Kubernetes helper (`autocert/`):** Provides automatic certificate-injection patterns for cluster workloads alongside `cert-manager`.
* **Persistence and monitoring (`db/`, `logging/`, `monitoring/`):** Tracks certificate state, structured audit logs, and operational metrics.
* **HTTP service middleware (`server/`, `api/`, `middleware/`, `errs/`):** Exposes typed API routes, middleware guards, and normalized error handling.
* **Packaging targets (`debian/`, `docker/`, `systemd/`):** Ships ready-to-run Linux packages, container definitions, and service units.
* **Artifact signing (`cosign.pub`):** Publishes the upstream Cosign public key so operators can verify downloaded release artifacts.
* **Pre-release discipline (`v0.31.0-rc3`/`rc4`, `v0.31.1-rc1`):** Uses staged release candidates before promoting stable `v0.31.x` tags.
* **Why Sharbh uses it as Interop:** Sharbh keeps local workspaces free of private CA signing keys and root authorities, and targets **`Apache-2.0`** `step-ca` strictly as an optional external PKI **`Interop`** service (`ADR-0008`).

```mermaid
flowchart LR
    Client["Workload / Device (ACME / SCEP)"] --> CA["step-ca Server (v0.31.0)"]
    Policy["policy/ & webhook/ & templates/"] --> CA
    CA --> Certs["Short-Lived X.509 / SSH Certs"]
    CM["cert-manager / SPIRE (Peers)"] --> Certs
    Sharbh["Sharbh / srx-verify (External PKI Interop)"] --> CA
```

---

## Release Notes and Feature Evolution

* **`v0.31.0` (`2026-12-16`, pushed `2026-12-24`, `9,190` stars, `Apache-2.0`):** Latest stable release after `v0.31.0-rc3` (`2026-12-15`) and `v0.31.0-rc4` (`2026-12-16`).
* **Active patch pipeline:** Pre-release `v0.31.1-rc1` published `2026-12-17`.
* **Strong adoption (`640` forks, `257` open issues):** Leading open-source private CA with `cosign.pub` artifact verification.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `policy/` rules, `templates/` certificate templates, `webhook/` configs, `systemd/` units, `debian/` packaging, and `docker/` manifests.
* **Security scope:** Isolate root/intermediate CA signing keys offline or in HSM/KMS backends, verify release binaries against `cosign.pub`, enforce strict `policy/` name constraints and short TTLs, and never store CA private keys inside developer repositories.
* **Keybindings:** None; headless PKI server CLI and HTTPS API.

---

## Developer Workflow Analysis

1. **Verify upstream binaries:** Check downloaded `v0.31.0` artifacts against root `cosign.pub` before deployment.
2. **Restrict signing policies:** Define narrow `policy/` domain allowlists and short certificate TTLs before enabling `acme/` or `scep/`.
3. **Wire external issuance:** Point remote `cert-manager` or SSH hosts to the `step-ca` ACME endpoint instead of sharing static keys.
4. **Archive trust receipts:** Record root fingerprint metadata and policy review dates inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `9,190` stars, `640` forks, and `257` open issues on `smallstep/certificates` (`Apache-2.0`).
* **Certificate issuance throughput & p99 latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Daemon idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `SECURITY.md`, `CHANGELOG.md`, and NVD for current CVEs (no CVEs invented).
* **High-value signing key target:** Compromise of a `step-ca` intermediate key undermines trust across every relying X.509 and SSH host.
* **Policy misconfiguration risk:** Overly permissive `templates/` or `acme/` provisioners allow unauthorized hosts to mint valid internal certificates.
* **Pre-1.0 minor evolution:** `v0.31.x` advances steadily; review `CHANGELOG.md` and test `v0.31.x-rc` upgrades in staging before touching production PKI.

---

## Architectural Trade-offs and Limitations

* **Focused private CA vs. full secrets manager:** Lighter and cleaner to run for ACME/SCEP/SSH certs than `OpenBao` or `Vault`, though it does not replace general KV/secret engines.
* **Active CA server vs. K8s controller:** `step-ca` issues certificates; `cert-manager` automates Kubernetes renewal against upstream issuers like `step-ca`.
* **External `Interop` vs. embedded CA:** Sharbh keeps private CA daemons strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Widely adopted **`Apache-2.0`** private CA (`9,190` stars, `640` forks). | High-value signing-key blast radius if mismanaged. |
| Native `acme/`, `scep/`, `policy/`, `webhook/`, and `cosign.pub`. | Pre-1.0 (`v0.31.0`) requires careful upgrade staging. |

| Opportunities | Threats |
| :--- | :--- |
| Replaces brittle long-lived SSH keys and manual TLS scripts. | `OpenBao`/`Vault` bundle PKI alongside general secrets. |
| Pairs smoothly with `cert-manager` and `SPIRE`. | Commercial Smallstep tiers compete for enterprise features. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `step-ca` as an optional external PKI/ACME/SSH **`Interop`** target beside `cert-manager` and `OpenBao` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | step-ca (`v0.31.0`) | OpenBao (`Interop`) | cert-manager (`Interop`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | Permissive/MPL-check | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CA server) | Go (secrets engine) | Go (K8s controller) | Pure Rust (`srx-verify`) |
| Primary focus | Private CA/ACME/SSH | Secrets + PKI | K8s cert automation | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; organizations fund HA hosting, HSM/KMS key protection, and PKI operations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants an automated **`Apache-2.0`** internal CA supporting `acme/`, `scep/`, and short-lived SSH certificates.
* **SRE / operator:** Wants signed release verification (`cosign.pub`), `monitoring/` metrics, and clean `systemd/` or `docker/` packaging.
* **Developer:** Wants short-lived internal TLS/SSH certificates automatically without filing manual ticket requests.
* **Switching costs and lock-in:** Moderate — root trust bundles distributed across endpoints require planned rotation windows to replace.

---

## STRIDE Threat Model

| Category | Risk in step-ca (`v0.31.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue client requests cert via weak provisioner | Enforce strict `policy/` allowlists and OIDC/ACME auth |
| **Tampering** | Modified `templates/` or `webhook/` config | Store CA policies in signed Git repos with PR review |
| **Repudiation** | Issued cert lacks operator provenance | Export `logging/` audit streams append-only |
| **Information Disclosure** | Exposed intermediate key or backup file | Keep root offline and protect intermediate in HSM/KMS |
| **Denial of Service** | Cert renewal storm overloads CA DB | Tune rate limits, TTL jitter, and HA `db/` storage |
| **Elevation of Privilege** | Over-broad SSH cert principal grants | Enforce least-privilege principals via `policy/` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Intermediate CA key compromise | High | Low | Full internal trust loss | Anomaly/audit alert | Revoke intermediate and rotate trust bundle |
| Unplanned CA downtime | High | Low | Renewals fail after TTL | `monitoring/` health alert | Fail over to standby or restore `db/` |
| Over-broad `policy/` rule | High | Medium | Unauthorized cert minting | Issuance audit review | Tighten allowlist and shorten TTL |
| Unverified binary upgrade | High | Low | Supply-chain compromise | `cosign.pub` check fail | Halt rollout and fetch signed `v0.31.0` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security, platform, and infrastructure teams automating internal TLS, SSH, and device PKI. |
| **Positioning & Messaging** | Markets a private CA for automated X.509 and SSH certificates (`smallstep.com/certificates`). |
| **Distribution & Acquisition Channels** | Distributed via `smallstep/certificates` (`9,190` stars), `debian/`, `docker/`, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Smallstep sells commercial certificate-management tiers. |
| **Sales Motion & Adoption Loop** | Low-friction local/lab setup expands into internal ACME/SCEP production PKI. |
| **Ecosystem, Partnerships & Moats** | `640` forks, `cosign.pub`, broad protocol support (`acme/`, `scep/`, `webhook/`). |
| **Retention, Expansion & Risks** | Competes with full secrets platforms (`OpenBao`, `Vault`) and cloud-managed private CAs. |

### Sharbh Counter-GTM Playbook

* **Zero local signing keys:** Keep developer workstations free of private CA authorities.
* **Signed `Interop` boundary:** Verify remote PKI posture via `srx-verify` without embedding Go CA servers (`ADR-0008`).
* **Short-lived hygiene:** Recommend strict `policy/` bounds and `cosign.pub` binary checks.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes step-ca Effective Today

* Leads permissive **`Apache-2.0`** private PKI (`9,190` stars, `640` forks) with `acme/`, `scep/`, `policy/`, `webhook/`, `v0.31.0`, and `cosign.pub`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Keeps private CA daemons strictly out-of-process (`ADR-0008`).
* **Verification hygiene:** Tracks trust-bundle fingerprints and binary signature checks inside `srx-verify`.
* **Complementary layering:** Pairs beside `cert-manager`, `SPIRE`, `OpenBao`, and `Vault` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Storing CA private keys or provisioner passwords inside local workspace directories.
* Allowing unrestricted wildcard issuance without explicit `policy/` guardrails.
* Deploying unsigned PKI server binaries without verifying `cosign.pub`.

---

## Primary Sources

* [smallstep/certificates Repository (Apache-2.0)](https://github.com/smallstep/certificates)
* [step-ca Official Documentation](https://smallstep.com/certificates)
* [step-ca `v0.31.0` Release Notes](https://github.com/smallstep/certificates/releases/tag/v0.31.0)
* [step-ca `LICENSE` (Apache-2.0)](https://github.com/smallstep/certificates/blob/master/LICENSE)
* [step-ca `SECURITY.md`](https://github.com/smallstep/certificates/blob/master/SECURITY.md)

---

## Cross-References

* [cert-manager Dossier](../cert-manager/README.md)
* [SPIRE Dossier](../spire/README.md)
* [SPIFFE/SPIRE Dossier](../spiffe-spire/README.md)
* [OpenBao Dossier](../openbao/README.md)
* [Vault Dossier](../vault/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
