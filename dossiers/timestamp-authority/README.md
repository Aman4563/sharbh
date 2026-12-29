# Sigstore Timestamp Authority

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [sigstore/timestamp-authority](https://github.com/sigstore/timestamp-authority)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`module github.com/sigstore/timestamp-authority/v2`, `go 1.27.0`) RFC 3161 timestamping server and CLI (`cmd/`, `pkg/`, `openapi.yaml`, `Dockerfile`, `AGENTS.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Sigstore Timestamp Authority** (`sigstore/timestamp-authority`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sigstore/timestamp-authority` | SPDX `Apache-2.0` | release `v2.2.2` | stars `152` | pushed `2026-12-29` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `timestamp-server` and `timestamp-cli` binaries under `cmd/`. |
| **TUI** | None | Non-interactive server and CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | Partial | HTTP/REST API defined by `openapi.yaml` (`go-chi/chi/v5`); no interactive web UI. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `152` stars, `71` forks, `8` open issues, and `7` open PRs on `sigstore/timestamp-authority` (`main` branch, HEAD `c2087f9c34` committed `2026-12-22`, pushed `2026-12-29`).
* **Verified releases:** Latest **`v2.2.2`** (`2026-11-22`), after `v2.2.1` (`2026-11-16`), `v2.2.0` (`2026-10-22`), `v2.1.6` (`2026-10-21`), and `v2.1.5` (`2026-10-19`).
* **Live Security Advisories (`3`, verified `2026-12-29`):** Mandatory version gate **`>= v2.1.0`** (recommend **`v2.2.2+`** for `#1535` nonce verification); **lacks a root `SECURITY.md` file**.

---

## Core Concepts and Technical Mechanisms

* **RFC 3161 timestamping (`digitorus/timestamp`, `digitorus/pkcs7`):** Issues cryptographically signed timestamps proving an artifact or signature existed at a specific UTC instant.
* **Dual binary architecture (`cmd/`):** Separates the HTTP/KMS-backed `timestamp-server` from the client-side `timestamp-cli` signing and verification tool.
* **Response nonce verification (`#1535`, `v2.2.1`):** Verifies the RFC 3161 response nonce inside `timestamp-cli timestamp` to defend against replay attacks.
* **Metric cardinality fix (`GHSA-9c54-x2g4-v92j` / `CVE-2026-49835`, `v2.1.0`):** Bounds Prometheus metric label cardinality (`prometheus/client_golang v1.25.0`) to eliminate OOM crashes.
* **Verifier certificate validation (`GHSA-xm5m-wgh2-rrg3` / `CVE-2026-39984`, `v2.0.6`):** Closes improper certificate chain validation inside the timestamp verifier.
* **Request-parsing memory guard (`GHSA-4qg8-fj49-pxjh` / `CVE-2025-66564`, `v2.0.3`):** Limits memory allocation during malformed timestamp request parsing.
* **HTTP and OpenAPI stack (`go-chi/chi/v5 v5.5.0`, `openapi.yaml`, `go-openapi/*`):** Exposes documented REST endpoints with CORS (`rs/cors v1.11.1`) and request validation (`validator/v10 v10.30.6`).
* **NTP and cloud KMS integration (`beevik/ntp v1.6.0`, `cloud.google.com/go/security v1.29.0`):** Supports external time-drift checks and hardware/cloud signing keys.
* **Sigstore dependency alignment (`#1568`, `v2.2.2`):** Bumped `sigstore/sigstore` and `sigstore-go` alongside `distroless/static-debian13` (`#1530` in `v2.2.1`).
* **Static analysis pipelines (`Dockerfile.golangci-lint`, `Dockerfile.zizmor`, `AGENTS.md`):** Enforces Go linting and GitHub Actions security checks inside CI.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `sigstore/timestamp-authority`.
* **Why Sharbh uses it as Interop:** Sharbh keeps verification core pure Rust and invokes **`Apache-2.0`** Timestamp Authority strictly as an optional external RFC 3161 **`Interop`** service (`ADR-0008`), gated at **`>= v2.1.0`** (recommended **`v2.2.2+`**).

```mermaid
flowchart LR
    Client["timestamp-cli / Sigstore Signer (v2.2.2)"] --> Server["timestamp-server (RFC 3161 / KMS)"]
    Server --> Token["Signed Timestamp Token + Nonce (#1535)"]
    Token --> Verify["Verifier Chain Check (CVE-2026-39984 fix)"]
    Sharbh["Sharbh / srx-verify (RFC 3161 Interop >= v2.1.0)"] --> Verify
```

---

## Release Notes and Feature Evolution

* **`v2.2.2` (`2026-11-22`, `main` `c2087f9c34`, `152` stars, `Apache-2.0`):** Bumped `sigstore/sigstore` and `sigstore-go` dependencies (`#1568`).
* **`v2.2.1` (`2026-11-16`):** Added response nonce verification in `timestamp-cli timestamp` (`#1535`), bumped `distroless/static-debian13` (`#1530`), and updated `tink-crypto`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `timestamp-server` flags for KMS/cert chains and NTP, `openapi.yaml` contract, and `timestamp-cli` flags (`cmd/`).
* **Trust scope:** Enforce minimum version **`>= v2.1.0`** (recommend **`v2.2.2+`** for `#1535` nonce checks); pin trusted TSA certificate chains and place public endpoints behind rate-limiting proxies.
* **Keybindings:** None; server and CLI binaries.

---

## Developer Workflow Analysis

1. **Enforce version floor:** Pin `timestamp-server` and `timestamp-cli` images to **`>= v2.1.0`** (prefer **`v2.2.2+`**).
2. **Configure signing keys:** Bind KMS or HSM-backed TSA certificates and verify NTP clock sync.
3. **Request and verify timestamps:** Issue RFC 3161 tokens via `timestamp-cli timestamp` with nonce validation (`#1535`).
4. **Archive receipts:** Store signed timestamp tokens alongside release proofs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `152` stars, `71` forks, `8` open issues, and `7` open PRs on `sigstore/timestamp-authority` (`Apache-2.0`).
* **Signing latency / QPS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go service/CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`3`, verified `2026-12-29`, gate `>= v2.1.0`):**
  * `GHSA-9c54-x2g4-v92j` / `CVE-2026-49835` `[medium]` (`2026-05-26`, `<= v2.0.6`, patched `v2.1.0`): OOM due to unbounded Prometheus metric label cardinality.
  * `GHSA-xm5m-wgh2-rrg3` / `CVE-2026-39984` `[medium]` (`2026-04-13`, `<= 2.0.5`, patched `2.0.6`): Improper certificate validation in verifier.
  * `GHSA-4qg8-fj49-pxjh` / `CVE-2025-66564` `[high]` (`2025-12-04`, `<= 2.0.2`, patched `2.0.3`): Excessive memory allocation during request parsing.
* **Mandatory version gate:** Block `< v2.1.0`; recommend **`v2.2.2+`** to include `#1535` nonce verification and `#1568` Sigstore bumps.
* **Missing root `SECURITY.md`:** Relies on org-level Sigstore disclosure docs rather than a repo-root `SECURITY.md`.
* **Replay hardening landed late:** Client-side response nonce verification arrived only in `v2.2.1` (`#1535`).

---

## Architectural Trade-offs and Limitations

* **Self-hosted TSA vs. public Rekor log:** Gives air-gapped teams private RFC 3161 timestamps without public transparency-log exposure, while adding KMS and clock-sync ops burden.
* **Go service vs. embedded client:** Works well as a cluster daemon; Sharbh verifies receipts out-of-process without embedding Go servers (`ADR-0008`).
* **Narrow purpose:** Handles timestamping only; relies on external Cosign/Rekor/TUF stacks for full supply-chain attestation.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, official Sigstore/OpenSSF repo. | Missing root `SECURITY.md` file. |
| Clean RFC 3161 + KMS/OpenAPI focus. | `3` DoS/validation advisories in `<= v2.0.6`. |

| Opportunities | Threats |
| :--- | :--- |
| Essential for air-gapped long-term signatures. | Public TSA endpoints attract DoS traffic. |
| `v2.2.1` adds `timestamp-cli` nonce checks. | Clock drift or KMS key compromise risk. |

* **Strategic takeaway:** Keep **`Apache-2.0`** Sigstore Timestamp Authority strictly as an optional external RFC 3161 **`Interop`** service (`ADR-0008`), gated at **`>= v2.1.0`** (`v2.2.2+` recommended).

---

## Competitive Positioning and TCO

| Dimension | Timestamp Authority (`v2.2.2`) | go-tuf (`v2.6.0`) | Anchore Grant (`v0.8.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.0`) | Go (`go 1.27`) | Go (`go 1.26.8`) | Pure Rust |
| Primary role | RFC 3161 timestamp server | TUF metadata updater | SBOM license gate | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; modest cloud KMS, NTP monitoring, and container hosting costs.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Operates a private RFC 3161 TSA for Sigstore signing across air-gapped and enterprise CI fleets.
* **SRE / operator:** Enforces **`>= v2.1.0`** (`v2.2.2+`), bounds request sizes/metrics, and monitors NTP sync and KMS availability.
* **Developer:** Timestamps signed release bundles using `timestamp-cli` with nonce verification (`#1535`).
* **Switching costs and lock-in:** Low — RFC 3161 is an open IETF standard; migration friction involves trusting a new TSA root certificate chain, and churn triggers include KMS ops complexity or adopting hosted public timestamping services.

---

## STRIDE Threat Model

| Category | Risk in Timestamp Authority (`v2.2.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Replayed timestamp response | Run **`>= v2.2.1`** (`#1535` nonce verify) |
| **Tampering** | Weak verifier cert check (`CVE-2026-39984`) | Enforce **`>= v2.1.0`** + pin root CA chain |
| **Repudiation** | Missing signing-time proof | Archive signed RFC 3161 tokens in `srx-verify` |
| **Information Disclosure** | Exposed internal KMS metadata | Lock down metrics and debug endpoints |
| **Denial of Service** | Metric OOM / parse alloc (`CVE-2026-49835`, `CVE-2025-66564`) | Enforce **`>= v2.1.0`** + edge rate limits |
| **Elevation of Privilege** | Compromised distroless base image | Track `v2.2.1+` `distroless/static-debian13` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unbounded metric OOM (`< v2.1.0`) | High | Medium | TSA outage blocking releases | Pod OOMKill alert | Upgrade **`>= v2.1.0`** (`v2.2.2+`) |
| Verifier cert bypass (`< 2.0.6`) | High | Low | Invalid timestamp accepted | `srx-verify` version gate | Upgrade **`>= v2.1.0`** & re-verify |
| Request parse memory spike (`< 2.0.3`) | High | Medium | Server DoS under bad payloads | Latency/RSS alerts | Upgrade **`>= v2.1.0`** + body limits |
| Missing nonce check (`< v2.2.1`) | Medium | Low | Replay risk in `timestamp-cli` | CLI version audit | Upgrade **`>= v2.2.2`** (`#1535`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise security, Sigstore, and air-gapped platform teams needing verifiable RFC 3161 timestamps. |
| **Positioning & Messaging** | Open-source RFC 3161 timestamping service and CLI integrated natively with Sigstore. |
| **Distribution & Acquisition Channels** | Distributed via `sigstore/timestamp-authority` (`152` stars), GHCR distroless images, and Helm. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); OpenSSF/Sigstore community project. |
| **Sales Motion & Adoption Loop** | Adopted alongside Cosign, Rekor, and Fulcio for long-lived offline signature validation. |
| **Ecosystem, Partnerships & Moats** | Official Sigstore backing, OpenAPI spec, `zizmor` CI checks, and cloud KMS adapters. |
| **Retention, Expansion & Risks** | Small standalone star count; relies on broader Sigstore adoption and disciplined CVE patching. |

### Sharbh Counter-GTM Playbook

* **Keep ADE core pure Rust:** Never run an RFC 3161 daemon inside single-developer workflows (`ADR-0008`).
* **Enforce `>= v2.1.0` (`v2.2.2+`):** Block vulnerable servers and non-nonce CLI clients inside `srx-verify`.
* **Peer alignment:** Sits beside `go-tuf`, `gitsign`, and `tekton-chains`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Sigstore Timestamp Authority Effective Today

* Focused **`Apache-2.0`** RFC 3161 server and CLI (`152` stars, `71` forks, `v2.2.2`) on `go 1.27.0` with `openapi.yaml`, cloud KMS support, `zizmor` CI linting, `#1535` nonce verification, `#1568` Sigstore alignment, and clear advisory remediation (`v2.0.3`–`v2.1.0`).

### 2. How Sharbh Outperforms or Uses It

* **External timestamp `Interop`:** Calls operator-managed TSA endpoints gated at **`>= v2.1.0`** (`v2.2.2+` recommended) and archives tokens in `srx-verify` (`ADR-0008`).
* **Clean separation:** Keeps KMS, NTP, and Go server stacks outside Sharbh's local-first runtime.
* **Peer alignment:** Sits beside `go-tuf`, `gitsign`, and `chainloop`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Attaching unbounded external input values directly to Prometheus metric labels (`CVE-2026-49835`).
* Omitting nonce validation inside cryptographic timestamp client verification flows (`#1535`).
* Parsing untrusted binary payloads without strict upfront allocation ceilings (`CVE-2025-66564`).

---

## Primary Sources

* [sigstore/timestamp-authority Repository (Apache-2.0)](https://github.com/sigstore/timestamp-authority)
* [Sigstore Timestamp Authority `v2.2.2` Release Notes](https://github.com/sigstore/timestamp-authority/releases/tag/v2.2.2)

---

## Cross-References

* [go-tuf Dossier](../go-tuf/README.md)
* [Anchore Grant Dossier](../grant/README.md)
* [Tekton Chains Dossier](../tekton-chains/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
