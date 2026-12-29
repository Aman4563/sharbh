# Witness

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [in-toto/witness](https://github.com/in-toto/witness) | [witness.dev](https://witness.dev)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.5`, `in-toto/go-witness v0.12.0`, `open-policy-agent/opa v1.19.0`, `sigstore/fulcio v1.8.8`, `invopop/jsonschema v0.14.0`, `gobwas/glob v0.2.3`) software supply-chain attestation and policy verification CLI (`main.go`, `cmd/`, `internal/`, `options/`, `docgen/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Witness** (`in-toto/witness`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `in-toto/witness` | SPDX `Apache-2.0` | release `v0.12.0` | stars `631` | pushed `2026-11-23` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `witness` CLI (`main.go`, `cmd/`) records attestations (`run`) and verifies policies (`verify`, `policy check`). |
| **TUI** | None | Non-interactive supply-chain CLI; no terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Documentation hosted at `witness.dev`; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `631` stars, `87` forks, `72` open issues, and `11` open PRs on `in-toto/witness` (`main` branch, HEAD `1eaafd5661` committed `2026-09-21`, pushed `2026-11-23`).
* **Verified releases:** Latest **`v0.12.0`** (`2026-07-10`), after `v0.11.0` (`2026-04-14`) and `v0.10.2` (`2026-01-13`).
* **Live Security Advisories (`2`, verified `2026-12-29` HTTP 200):** (1) **`GHSA-ggg4-v8vp-jxqh`** / **`CVE-2026-77308`** (`critical`, published `2026-07-10`, affects `<= v0.10.2`, **patched in `v0.11.0`**) — CI/CD secret exfiltration via `.witness.yaml` auto-load in an untrusted repository; (2) **`GHSA-88v8-jcjq-95w5`** (`high`, published `2026-07-10`, affects `<= v0.10.2`, **patched in `v0.11.0`**) — intermediate CA certificates never loaded because `policyRoots` was overwritten instead of appending `policyIntermediates`.
* **Security governance note:** Ships **`SECURITY.md`**, `SECURITY-INSIGHTS.yml`, `GOVERNANCE.md`, and OpenSSF badges. (`testifysec/witness` did not redirect to `in-toto/witness`.)

---

## Core Concepts and Technical Mechanisms

* **Attestation execution CLI (`main.go`, `cmd/`):** Wraps CI build commands to capture cryptographic provenance attestations across material inputs, environment state, and produced artifacts.
* **Core library separation (`in-toto/go-witness v0.12.0`):** Delegates attestation signing, collection, and verification primitives to the companion `go-witness` Go library (`v0.12.0`).
* **OPA policy evaluation (`open-policy-agent/opa v1.19.0`):** Evaluates Rego rules embedded inside signed Witness policies against recorded attestation predicates.
* **Keyless signing integration (`sigstore/fulcio v1.8.8`):** Integrates Fulcio short-lived certificate issuance for workload-identity signing inside CI pipelines.
* **Schema and path matching (`invopop/jsonschema v0.14.0`, `gobwas/glob v0.2.3`):** Generates JSON schemas for option validation and matches file glob rules during attestation checks.
* **CLI configuration and doc generation (`options/`, `docgen/`):** Centralizes command flag definitions in `options/` and emits structured reference docs via `docgen/`.
* **Internal runtime helpers (`internal/`):** Isolates logging, config loading, and verification plumbing away from exported CLI commands.
* **Policy public-key validation (`policy check`, `#749`):** Validates public keys referenced by Witness policy documents before deployment to catch malformed verification material early.
* **Critical advisory fix (`GHSA-ggg4-v8vp-jxqh`, `CVE-2026-77308`, `v0.11.0`):** Removed unsafe `.witness.yaml` auto-load behavior in untrusted repositories that enabled CI/CD secret exfiltration.
* **CA chain verification fix (`GHSA-88v8-jcjq-95w5`, `v0.11.0`):** Fixed intermediate CA loading where `policyRoots` was overwritten instead of appending `policyIntermediates`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Witness` strictly as an optional external attestation **`Interop`** CLI gated to **`>= v0.11.0`** (prefer **`v0.12.0+`**) (`ADR-0008`).

```mermaid
flowchart LR
    CI["CI Build Step"] --> Witness["witness CLI (v0.12.0+)"]
    Witness --> Fulcio["sigstore/fulcio + go-witness"]
    Witness --> OPA["open-policy-agent/opa Policy Verify"]
    OPA --> Verdict["Pass / Fail Attestation Gate"]
    Sharbh["Sharbh / srx-verify (Attestation Interop)"] --> Witness
```

---

## Release Notes and Feature Evolution

* **`v0.12.0` (`2026-07-10`, `main` `1eaafd5661`, pushed `2026-11-23`, `631` stars, `Apache-2.0`):** Coordinated disclosure release updating `in-toto/go-witness` to `v0.12.0`, `open-policy-agent/opa` to `v1.19.0`, and `sigstore/fulcio` to `v1.8.8`, alongside `policy check` public-key validation (`#749`).
* **`v0.11.0` (`2026-04-14`):** Critical security release patching **`GHSA-ggg4-v8vp-jxqh`** / **`CVE-2026-77308`** (`.witness.yaml` auto-load secret exfiltration) and **`GHSA-88v8-jcjq-95w5`** (`policyRoots` / `policyIntermediates` CA bug).
* **`v0.10.2` (`2026-01-13`):** Last affected release vulnerable to both `GHSA-ggg4-v8vp-jxqh` and `GHSA-88v8-jcjq-95w5`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Explicit CLI flags (`options/`), explicit policy files verified via `policy check` (`#749`), and optional `.witness.yaml` configuration files.
* **Minimum safe version:** Require **`>= v0.11.0`** strictly; prefer **`v0.12.0+`** to pick up coordinated `go-witness v0.12.0` fixes.
* **Trust scope:** Never auto-load `.witness.yaml` from untrusted pull-request repositories; reject `<= v0.10.2` binaries in CI and follow `SECURITY.md` and `SECURITY-INSIGHTS.yml`.
* **Keybindings:** None; non-interactive CLI.

---

## Developer Workflow Analysis

1. **Wrap build step:** Run `witness` on a pinned `v0.12.0+` binary around build commands with explicit configuration flags (no untrusted repo auto-load).
2. **Sign attestation:** Issue short-lived Fulcio certificates (`sigstore/fulcio v1.8.8`) or explicit keys via `go-witness v0.12.0`.
3. **Validate policy:** Run `policy check` (`#749`) to confirm public keys and intermediate CA chains load into `policyIntermediates`.
4. **Verify & archive:** Gate releases with `opa v1.19.0` Rego evaluation and store receipts inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `631` stars, `87` forks, `72` open issues, and `11` open PRs on `in-toto/witness` (`Apache-2.0`).
* **Attestation overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Go CLI wrapping build steps).

---

## Security Posture, CVEs, and User Pain Points

* **Critical advisory (`GHSA-ggg4-v8vp-jxqh` / `CVE-2026-77308`, `critical`, `2026-07-10`):** Affects `<= v0.10.2`, **patched `v0.11.0`** — CI/CD secret exfiltration via `.witness.yaml` auto-load in untrusted repositories.
* **High advisory (`GHSA-88v8-jcjq-95w5`, `high`, `2026-07-10`):** Affects `<= v0.10.2`, **patched `v0.11.0`** — intermediate CA certificates were never loaded because `policyRoots` was overwritten instead of appending `policyIntermediates`.
* **Disclosed coordination & governance:** `v0.12.0` served as the coordinated disclosure release aligned with `go-witness v0.12.0`; repository ships `SECURITY.md`, `SECURITY-INSIGHTS.yml`, `GOVERNANCE.md`, and OpenSSF badges.
* **Direct lesson for Sharbh:** Untrusted repository configuration files must never steer secret-bearing build wrappers or weaken verification trust roots.

---

## Architectural Trade-offs and Limitations

* **Repo-local config convenience vs. security:** Auto-loading `.witness.yaml` simplified developer UX before `v0.11.0`, creating a critical CI secret-exfiltration path (`CVE-2026-77308`).
* **Go + OPA policy dependency:** Bundles `opa v1.19.0` and `sigstore/fulcio v1.8.8` inside the CLI, expanding binary footprint and dependency tracking overhead.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `SECURITY-INSIGHTS.yml`, OpenSSF. | Critical `CVE-2026-77308` in `<= v0.10.2`. |
| `in-toto/go-witness` + `opa v1.19.0` + Fulcio. | High CA bug `GHSA-88v8-jcjq-95w5` in `<= v0.10.2`. |

| Opportunities | Threats |
| :--- | :--- |
| Coordinated `v0.12.0` disclosure maturity. | Unpinned CI images running `<= v0.10.2`. |
| `policy check` public-key validation (`#749`). | Competing native SLSA/Sigstore verifiers. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Witness` strictly as an optional external attestation **`Interop`** CLI hard-gated to **`>= v0.11.0`** (prefer **`v0.12.0+`**) with explicit config paths (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Witness (`v0.12.0`) | Copacetic (`v0.16.0`) | Jib (`v0.14.0-cli`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.5`) | Go (`go 1.27.5`) | Java (`jib-core`) | Pure Rust |
| Primary role | Supply-chain attestation | Direct image CVE patch | Daemonless Java OCI build | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; security value requires active advisory tracking and policy maintenance (`opa` Rego rules plus Fulcio trust roots).

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Enforces signed in-toto attestations and Rego policy gates across CI/CD build pipelines.
* **SRE / operator:** Verifies intermediate CA chains (`policyIntermediates`) and public keys via `policy check` (`#749`) before releasing production artifacts.
* **Developer:** Runs deterministic attested builds with `witness` (`v0.12.0+`) without hand-coding bespoke provenance scripts.
* **Switching costs and lock-in:** Moderate — in-toto attestations remain portable, but custom `opa` Rego policies and `.witness.yaml` schemas create migration friction; churn triggers include critical CVEs like `CVE-2026-77308` or consolidation onto simpler Sigstore tooling.

---

## STRIDE Threat Model

| Category | Risk in Witness (`v0.12.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Overwritten `policyRoots` breaks CA check | Enforce **`>= v0.11.0`** (`GHSA-88v8-jcjq-95w5` fix) |
| **Tampering** | Malicious `.witness.yaml` in PR branch | Block `<= v0.10.2` & disable untrusted auto-load |
| **Repudiation** | Unrecorded policy check failure | Store signed attestations & check logs in `srx-verify` |
| **Information Disclosure** | CI secret exfiltration (`CVE-2026-77308`) | Pin **`v0.12.0+`** & pass explicit trusted config path |
| **Denial of Service** | Unbounded OPA policy evaluation cost | Timeout CI verification steps & bound inputs |
| **Elevation of Privilege** | Malformed key/policy bypass | Run `policy check` (`#749`) before pipeline promotion |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `CVE-2026-77308` secret exfiltration | Critical | High | Full CI/CD secret leak | Version gate `<= v0.10.2` | Upgrade to `v0.12.0+` & rotate secrets |
| `GHSA-88v8-jcjq-95w5` CA chain failure | High | Medium | Broken or misrouted root CA trust | `policy check` + version audit | Upgrade to `v0.11.0+` (`policyIntermediates`) |
| Invalid public key in policy | Medium | Medium | Blocked release gate | `policy check` (`#749`) | Replace key and re-sign policy |
| `go-witness` / CLI version skew | Medium | Low | Incompatible attestation predicate | Lockfile/digest check | Pin aligned `v0.12.0` release |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Regulated software teams, DevSecOps engineers, and supply-chain security architects. |
| **Positioning & Messaging** | Pluggable framework for cryptographic supply-chain attestation and policy verification. |
| **Distribution & Acquisition Channels** | Distributed via `in-toto/witness` (`631` stars), `witness.dev`, and CNCF in-toto ecosystem. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); OpenSSF-aligned community governance. |
| **Sales Motion & Adoption Loop** | Adopted inside CI pipelines alongside Sigstore Fulcio and OPA Rego policies. |
| **Ecosystem, Partnerships & Moats** | Deep `in-toto/go-witness` integration, `SECURITY-INSIGHTS.yml`, and OpenSSF badges. |
| **Retention, Expansion & Risks** | Critical CVEs (`CVE-2026-77308`) make strict CI version pinning mandatory. |

### Sharbh Counter-GTM Playbook

* **Fail-closed repo configs:** Sharbh enforces Sharbh's own rule — untrusted repository config files never alter security behavior or secret access.
* **Hard version gate:** Reject `witness <= v0.10.2` automatically inside `srx-verify` (`ADR-0008`).
* **Pure-Rust verification core:** Keep external Go/OPA attestation CLIs strictly out-of-process.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Witness Effective Today

* Open-source **`Apache-2.0`** in-toto attestation framework (`631` stars, `87` forks, `v0.12.0`) integrating `go-witness v0.12.0`, `opa v1.19.0`, `sigstore/fulcio v1.8.8`, `policy check` (`#749`), `SECURITY.md`, `SECURITY-INSIGHTS.yml`, and OpenSSF governance.

### 2. How Sharbh Outperforms or Uses It

* **Advisory-gated `Interop`:** Hard-blocks `<= v0.10.2` (`GHSA-ggg4-v8vp-jxqh` / `CVE-2026-77308` and `GHSA-88v8-jcjq-95w5`) and expects **`v0.12.0+`** (`ADR-0008`).
* **Zero untrusted auto-load:** Never permits repository-supplied `.witness.yaml` to steer secret-bearing build invocations.
* **Peer alignment:** Complements `copacetic` and `jib` inside supply-chain verification workflows.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Auto-loading configuration files from untrusted repositories inside secret-bearing CLI wrappers (`CVE-2026-77308`).
* Overwriting trust-root slices instead of appending intermediate certificates (`GHSA-88v8-jcjq-95w5`).
* Running unpinned `<= v0.10.2` verification CLIs in CI/CD pipelines.

---

## Primary Sources

* [in-toto/witness Repository (Apache-2.0)](https://github.com/in-toto/witness)
* [Witness Official Documentation](https://witness.dev)
* [Witness `v0.12.0` Release Notes](https://github.com/in-toto/witness/releases/tag/v0.12.0)
* [`GHSA-ggg4-v8vp-jxqh` / `CVE-2026-77308` Security Advisory](https://github.com/in-toto/witness/security/advisories/GHSA-ggg4-v8vp-jxqh)
* [`GHSA-88v8-jcjq-95w5` Security Advisory](https://github.com/in-toto/witness/security/advisories/GHSA-88v8-jcjq-95w5)

---

## Cross-References

* [Copacetic Dossier](../copacetic/README.md)
* [Jib Dossier](../jib/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
