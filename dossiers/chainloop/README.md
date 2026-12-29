# Chainloop

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [chainloop-dev/chainloop](https://github.com/chainloop-dev/chainloop) | [docs.chainloop.dev](https://docs.chainloop.dev)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE.md` verified)
* **Language / Stack:** **Go** (`module github.com/chainloop-dev/chainloop`, `go 1.27.5`) software supply-chain attestation control plane, CAS, and CLI (`deployment/`, `docs/`, `internal/`, `pkg/`, `SECURITY.md`, `LICENSE.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Chainloop** (`chainloop-dev/chainloop`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `chainloop-dev/chainloop` | SPDX `Apache-2.0` | release `v1.143.0` | stars `633` | pushed `2026-12-29` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `chainloop` CLI for attestation capture, artifact CAS upload/download, and policy checks. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Docs at `docs.chainloop.dev`; API/control-plane server deployed via Helm (`deployment/`). |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `633` stars, `74` forks, `30` open issues, and `10` open PRs on `chainloop-dev/chainloop` (`main` branch, HEAD `4581fabe50` committed and pushed `2026-12-29`).
* **Verified releases:** Latest **`v1.143.0`** (`2026-12-23`, Helm chart & Dagger bump `#3931`), after `v1.142.4` (`2026-12-23`), `v1.142.3` (`2026-12-20`), and `v1.142.2` (`2026-12-18`).
* **Live Security Advisories (`15`, Jul–Dec 2026):** `8` high, `6` medium, and `1` low spanning CAS digest integrity, SQLi, SSRF, OIDC open redirect, robot-token escalation, Rego/CUE DoS, and CLI download traversal (`2026-12-23`, `< 1.136.1`).
* **Security governance:** Ships **`SECURITY.md`** and active `go 1.27.5` patch velocity.

---

## Core Concepts and Technical Mechanisms

* **Declarative attestation control plane (`internal/`, `pkg/`, `deployment/`):** Collects CI/CD build evidence, SBOMs, and provenance contracts into a central control plane with Helm/Dagger integration (`#3931`).
* **Content-Addressable Storage (`CAS`) integrity fix (`GHSA-8995-6m99-47hx`, `1.110.0`):** Fixed CAS accepting and storing unverified artifact content under a client-declared digest (`>= 0.19.0, < 1.110.0`).
* **CLI download traversal fix (`GHSA-64vg-hxvc-w3p6`, `1.136.1`):** Fixed `2026-12-23` medium advisory where CLI artifact download wrote outside the target directory via uploader-controlled filenames (`< 1.136.1`).
* **Org-scope workflow disclosure fix (`GHSA-hjc7-j8v3-8gh2`, `1.135.0`):** Prevented org-wide workflow contracts from disclosing workflow/project names outside caller scope (`<= 1.134.0`).
* **GUAC & webhook SSRF fixes (`GHSA-xcqr-9fwx-gv9q`, `GHSA-223g-m8gr-wcch`):** Fixed GUAC integration SSRF + arbitrary file read (`< 1.122.1`) and Discord/Slack/Webhook/Dependency-Track SSRF (`<= v1.108.6`).
* **Control-plane auth & SQLi fixes (`GHSA-5qpp-8hxx-86g3`, `GHSA-9hxx-q7q2-867j`, `GHSA-738p-x99h-cc3q`, `GHSA-ffqp-cjcr-8wp7`):** Closed project robot-token org escalation (`1.105.5`), OIDC open-redirect token leak (`1.105.4`), cross-org security settings tampering (`1.105.3`), and JSON-path SQLi in `WorkflowService.List` (`1.100.9`).
* **CUE & Rego DoS fixes (`GHSA-vm9j-jr3m-xmvm`, `GHSA-3236-333m-wqvw`):** Bounded uncancellable CUE evaluation (`1.103.0`) and Rego policy CPU exhaustion (`1.106.0`).
* **Empty-bundle verify fix (`GHSA-j8r9-hqr8-pmx9`, `v1.108.3`):** Fixed `attestation verify` exiting `0` when bundles carried no verification material (`<= v1.108.2`).
* **Dispatcher crash & debug endpoint fixes (`GHSA-w842-26w8-87qx`, `GHSA-56vp-2wh3-7vc9` / `CVE-2026-6993`):** Addressed cancelled attestation `Store` crashes (`<= 1.118.1`) and public unauthenticated Go debug endpoints (`< 1.102.1`).
* **Authorization & docs hygiene (`GHSA-xwp6-rm65-j8pp`, `docs/`, `SECURITY.md`):** Remediated authorization check (`< 1.108.4`) with rapid weekly `v1.142`–`v1.143` releases.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and treats **`Apache-2.0`** `Chainloop` strictly as an optional external attestation **`Interop`** platform hard-gated at **`>= v1.136.1`** (prefer **`v1.143.0+`**) (`ADR-0008`).

```mermaid
flowchart LR
    CI["CI Pipeline (Dagger / GHA)"] --> CLI["chainloop CLI (v1.143.0+)"]
    CLI --> CP["Control Plane + CAS (Digest Verified)"]
    CP --> Policy["Bounded CUE / Rego Policy Engine"]
    CP --> GUAC["Integrations (No SSRF)"]
    Sharbh["Sharbh / srx-verify (Attestation Interop)"] --> CP
```

---

## Release Notes and Feature Evolution

* **`v1.143.0` (`2026-12-23`, `main` `4581fabe50`, pushed `2026-12-29`, `633` stars, `Apache-2.0`):** Bumped Helm chart and Dagger version aligned with `v1.142.4` (`#3931`) following `v1.142.3` (`2026-12-20`) and `v1.142.2` (`2026-12-18`).
* **Security wave (`Jul–Dec 2026`):** `15` advisories disclosed and rapidly patched across `v1.100.9` through **`v1.136.1`** (`2026-12-23`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `deployment/` Helm charts, attestation contract YAML, Dagger modules (`#3931`), and `chainloop` CLI flags documented at `docs.chainloop.dev`.
* **Minimum safe version:** Hard-gate at **`>= v1.136.1`** strictly; prefer **`v1.143.0+`** across both control plane and CLI binaries.
* **Trust scope:** Multi-tenant control plane managing org secrets, OIDC logins, GUAC integrations, and CAS artifacts; never expose Go debug endpoints or accept unverified bundle exits.
* **Keybindings:** None; control-plane server and CLI.

---

## Developer Workflow Analysis

1. **Pin patched stack:** Upgrade both server and `chainloop` CLI strictly to **`>= v1.136.1`** (prefer **`v1.143.0+`**).
2. **Enforce scoped tokens:** Issue project-scoped robot tokens and validate multi-tenant contract isolation (`GHSA-hjc7-j8v3-8gh2`).
3. **Restrict outbound integrations:** Firewall webhook/GUAC egress and bound CUE/Rego evaluation timeouts.
4. **Archive verification receipts:** Store `v1.143.0+` digests and advisory clearances inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `633` stars, `74` forks, `30` open issues, and `10` open PRs on `chainloop-dev/chainloop` (`Apache-2.0`).
* **Attestation latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (multi-service Go control plane + CAS + CLI).

---

## Security Posture, CVEs, and User Pain Points

* **High advisories (`8`, Jul–Oct 2026):** `GHSA-xcqr-9fwx-gv9q` (GUAC SSRF + file read, `< 1.122.1`), `GHSA-w842-26w8-87qx` (fan-out crash on cancelled `Store`, `<= 1.118.1`), `GHSA-8995-6m99-47hx` (CAS unverified client digest, `< 1.110.0`), `GHSA-5qpp-8hxx-86g3` (robot token org escalation, `< 1.105.5`), `GHSA-9hxx-q7q2-867j` (OIDC open redirect leak, `< 1.105.4`), `GHSA-738p-x99h-cc3q` (cross-org settings tampering, `< 1.105.3`), `GHSA-vm9j-jr3m-xmvm` (unbounded CUE DoS, `< 1.103.0`), and `GHSA-ffqp-cjcr-8wp7` (SQLi in `WorkflowService.List`, `< 1.100.9`).
* **Medium advisories (`6`):** `GHSA-64vg-hxvc-w3p6` (`2026-12-23`, CLI download path traversal, `< 1.136.1`), `GHSA-hjc7-j8v3-8gh2` (workflow disclosure, `<= 1.134.0`), `GHSA-xwp6-rm65-j8pp` (`< 1.108.4`), `GHSA-223g-m8gr-wcch` (webhook SSRF, `<= 1.108.6`), `GHSA-3236-333m-wqvw` (Rego CPU DoS, `<= 1.105.8`), and `GHSA-56vp-2wh3-7vc9` / `CVE-2026-6993` (public Go debug endpoints, `< 1.102.1`).
* **Low advisory (`1`):** `GHSA-j8r9-hqr8-pmx9` (`attestation verify` exits `0` with empty material, `<= v1.108.2`).
* **Note on `GHSA-w842-26w8-87qx`:** Listed no `patched_versions` field in metadata despite `<= 1.118.1` range; verify latest `v1.143.0+` behavior before exposing untrusted fan-out loads.

---

## Architectural Trade-offs and Limitations

* **All-in-one attestation hub vs. huge security surface:** Bundling CAS, OIDC, GUAC, webhooks, Rego, CUE, and SQL multi-tenancy created `15` advisories in six months.
* **Rapid release tempo:** Shipping `v1.143.0` within weeks helps patch bugs fast but demands automated upgrade pipelines.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `go 1.27.5`, `SECURITY.md`. | `15` Jul–Dec 2026 advisories (`8` high). |
| Rapid patch cadence (`v1.143.0`). | Huge multi-tenant attack surface. |

| Opportunities | Threats |
| :--- | :--- |
| Unified CI attestation & policy contracts. | Missing patch metadata on `w842` crash. |
| Dagger + Helm integration (`#3931`). | Unpatched self-hosted `< v1.136.1` hubs. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Chainloop` strictly as an optional external attestation **`Interop`** platform hard-gated at **`>= v1.136.1`** (prefer **`v1.143.0+`**) (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Chainloop (`v1.143.0`) | regclient (`v0.12.1`) | Tekton Chains (`v0.30.4`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.5`) | Go (`go 1.26.0`) | Go (`go 1.27.4`) | Pure Rust |
| Primary role | Supply-chain control plane | OCI registry CLI/mirror | Tekton SLSA signer | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; meaningful ops overhead managing multi-tenant DB, CAS storage, OIDC, and rapid security updates.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Standardizes attestation contracts, SBOM collection, and policy gates across heterogeneous CI pipelines.
* **SRE / operator:** Enforces **`>= v1.136.1`** upgrades, isolates webhook/GUAC egress, and audits multi-tenant token scopes continuously.
* **Developer:** Submits build evidence via `chainloop` CLI inside Dagger/CI workflows without writing custom Sigstore plumbing.
* **Switching costs and lock-in:** High — stored CAS artifacts, custom contracts, and org-scoped workflows create substantial migration friction; churn triggers include `15`-advisory churn velocity or opting for simpler stateless signers (`tekton-chains`).

---

## STRIDE Threat Model

| Category | Risk in Chainloop (`v1.143.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | OIDC redirect / empty bundle verify | Enforce **`>= v1.136.1`** & strict issuer checks |
| **Tampering** | CAS unverified digest (`8995`) / SQLi (`ffqp`) | Hard-block `< v1.136.1` & verify hashes |
| **Repudiation** | Silent empty-material pass (`j8r9`) | Fail closed & archive receipts in `srx-verify` |
| **Information Disclosure** | GUAC/webhook SSRF & debug endpoints | Pin **`v1.143.0+`** & block internal egress |
| **Denial of Service** | CUE/Rego CPU DoS & `w842` crash | Enforce timeouts & monitor dispatcher |
| **Elevation of Privilege** | Robot token escalation / CLI traversal | Hard-block `< v1.136.1` & scope tokens |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| CLI download traversal (`< 1.136.1`) | High | Medium | Arbitrary local file overwrite | Version gate `< 1.136.1` | Upgrade **`v1.143.0+`** |
| GUAC/webhook SSRF (`< 1.122.1`) | High | Medium | Control-plane file read / probe | Egress policy log | Upgrade **`v1.143.0+`** & rotate creds |
| CAS digest poisoning (`< 1.110.0`) | High | Low | Corrupted artifact trust | Version gate `< 1.110.0` | Upgrade **`v1.143.0+`** & re-hash CAS |
| Fan-out crash (`w842`) | Medium | Low | Control-plane restart | Crash alert | Monitor `v1.143.0+` & limit fan-out |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise DevSecOps teams centralizing software supply-chain evidence. |
| **Positioning & Messaging** | Open-source evidence store and policy control plane for CI/CD attestations. |
| **Distribution & Acquisition Channels** | Distributed via `chainloop-dev/chainloop` (`633` stars), `docs.chainloop.dev`, and Helm/Dagger. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); funnels toward commercial Chainloop Enterprise. |
| **Sales Motion & Adoption Loop** | Adopted directly inside regulated CI pipelines needing centralized compliance evidence. |
| **Ecosystem, Partnerships & Moats** | Deep CAS, GUAC, Dagger, Rego, and CUE integration ecosystem. |
| **Retention, Expansion & Risks** | Heavy `2026` advisory volume (`15`) demands disciplined patch automation. |

### Sharbh Counter-GTM Playbook

* **Verify every byte on write:** Sharbh hashes local artifacts server-side rather than trusting client-declared digests (`GHSA-8995-6m99-47hx`).
* **Hard version gate:** Block `< v1.136.1` automatically inside `srx-verify` (`ADR-0008`).
* **Zero multi-tenant bloat:** Keep central attestation servers strictly external.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Chainloop Effective Today

* Active **`Apache-2.0`** supply-chain control plane (`633` stars, `74` forks, `v1.143.0`, pushed `2026-12-29`) built on `go 1.27.5` with Helm/Dagger packaging (`#3931`), `SECURITY.md`, and rapid patching across `15` Jul–Dec 2026 advisories.

### 2. How Sharbh Outperforms or Uses It

* **Advisory-gated `Interop`:** Hard-blocks `< v1.136.1` and expects **`v1.143.0+`** inside `srx-verify` (`ADR-0008`).
* **Local-first tamper-evident receipts:** Sharbh records local hash-chained receipts without standing up a multi-tenant control plane.
* **Peer alignment:** Complements `regclient`, `poutine`, and `tekton-chains`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Storing content under unverified client-declared hashes (`GHSA-8995-6m99-47hx`).
* Allowing `verify` commands to exit `0` when verification material is missing (`GHSA-j8r9-hqr8-pmx9`).
* Exposing unauthenticated debug endpoints or unbounded policy evaluators (`CVE-2026-6993`, `GHSA-vm9j-jr3m-xmvm`).

---

## Primary Sources

* [chainloop-dev/chainloop Repository (Apache-2.0)](https://github.com/chainloop-dev/chainloop)
* [Chainloop Documentation](https://docs.chainloop.dev)
* [Chainloop `v1.143.0` Release Notes](https://github.com/chainloop-dev/chainloop/releases/tag/v1.143.0)
* [`GHSA-64vg-hxvc-w3p6` Advisory](https://github.com/chainloop-dev/chainloop/security/advisories/GHSA-64vg-hxvc-w3p6)
* [`GHSA-xcqr-9fwx-gv9q` Advisory](https://github.com/chainloop-dev/chainloop/security/advisories/GHSA-xcqr-9fwx-gv9q)

---

## Cross-References

* [regclient Dossier](../regclient/README.md)
* [Tekton Chains Dossier](../tekton-chains/README.md)
* [Poutine Dossier](../poutine/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
