# regclient

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [regclient/regclient](https://github.com/regclient/regclient) | [regclient.org](https://regclient.org)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`module github.com/regclient/regclient`, `go 1.26.0`) OCI container-registry client suite shipping `regctl`, `regsync`, and `regbot` (`cmd/`, `config/`, `docs/`, `internal/`, `pkg/`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **regclient** (`regclient/regclient`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `regclient/regclient` | SPDX `Apache-2.0` | release `v0.12.1` | stars `2,006` | pushed `2026-12-26` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships three Go CLIs under `cmd/`: `regctl` (interactive registry ops), `regsync` (declarative mirror/sync), and `regbot` (Lua-scripted automation). |
| **TUI** | None | Non-interactive CLI commands only; no terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Documentation site `regclient.org` and repo `docs/` only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,006` stars, `138` forks, `19` open issues, and `4` open PRs on `regclient/regclient` (`main` branch, HEAD `06d1a55cf0` committed and pushed `2026-12-26`).
* **Verified releases:** Latest **`v0.12.1`** (`2026-12-26`), after `v0.12.0` (`2026-12-03`).
* **Live Security Advisories (`5`, verified `2026-12-29`):** Five historical GitHub Security Advisories, all patched by **`v0.12.1`**; ships root `SECURITY.md`.

---

## Core Concepts and Technical Mechanisms

* **Multi-binary OCI toolkit (`cmd/`):** Splits client workflows into `regctl` for ad-hoc inspection/copy/artifact ops, `regsync` for declarative mirroring, and `regbot` for automated lifecycle policies.
* **Go registry SDK (`github.com/regclient/regclient`, `go 1.26.0`):** Exposes reusable packages under `pkg/` and `config/` for HTTP registry clients, manifest manipulation, and authentication helpers.
* **OCI artifact retrieval (`regctl artifact get`):** Downloads arbitrary OCI artifacts and referrers; `v0.12.1` patches Windows path traversal (`GHSA-58fq-2q7p-8m99`, `#1166`).
* **Content-digest verification (`regctl blob get`):** Verifies SHA digests when streaming blobs and reading files; `v0.12.1` closes skipped checks in `v0.12.0` (`GHSA-v82w-3cq3-mx3g`, `#1166`), and `v0.12.0` closed `GHSA-crjm-8q87-52pp`.
* **Declarative mirroring statistics (`regsync`, `#1165`):** Copies multi-arch manifests, tags, and referrers across registries with rate limits and added sync summary metrics in `v0.12.1`.
* **External blob-store credential isolation:** Prevents registry authorization headers from leaking to external redirect targets, fixing `GHSA-qvqc-4c52-x6qp` / `CVE-2026-49349` in `v0.11.5`.
* **Pinned manifest digest enforcement:** Validates explicitly pinned digests during manifest fetch, fixing `GHSA-qv35-3gw6-8q4j` / `CVE-2025-24882` in `v0.7.1`.
* **Scripted garbage collection and retention (`regbot`):** Evaluates user-defined automation policies against tags, signatures, and manifests for registry hygiene.
* **Diagnostics and retry guidance (`v0.12.1`):** Adds `curl` retry hints and Windows path handling fixes across `internal/` and `cmd/` utilities.
* **Root vulnerability policy (`SECURITY.md`):** Provides structured security reporting with fast patch turnaround (`v0.12.1` shipped same day as `GHSA-58fq-2q7p-8m99` and `GHSA-v82w-3cq3-mx3g`).
* **Platform-neutral OCI layout handling:** Reads and writes local OCI image layouts (`ocidir://`) without requiring a local Docker daemon.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and invokes **`Apache-2.0`** `regclient` strictly as an optional external OCI-registry **`Interop`** tool (`ADR-0008`) gated at **`>= v0.12.1`**.

```mermaid
flowchart LR
    Src["Source OCI Registry / ocidir://"] --> Client["regclient (regctl / regsync / regbot v0.12.1)"]
    Client --> Verify["Digest & Redirect Auth Checks"]
    Verify --> Dst["Target Registry / Air-Gapped Mirror"]
    Sharbh["Sharbh / srx-verify (OCI Interop >= v0.12.1)"] --> Verify
```

---

## Release Notes and Feature Evolution

* **`v0.12.1` (`2026-12-26`, `main` `06d1a55cf0`, `2,006` stars, `Apache-2.0`):** Fixed `GHSA-v82w-3cq3-mx3g` and `GHSA-58fq-2q7p-8m99` (`#1166`), added `regsync` stats (`#1165`), resolved Windows handling bugs, and added `curl` retry hints.
* **`v0.12.0` (`2026-12-03`):** Patched `GHSA-crjm-8q87-52pp` for missing digest checks when reading files from blobs (`<= 0.11.7`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Client config and auth settings managed under `config/`, `regsync` YAML sync manifests, and `regbot` policy scripts documented in `docs/`.
* **Trust scope:** Enforce minimum version **`>= v0.12.1`** for all OCI pulls, mirrors, and artifact extractions; restrict `regbot` scripts to trusted repository owners and scope registry credentials to least privilege.
* **Keybindings:** None; non-interactive CLI suite.

---

## Developer Workflow Analysis

1. **Enforce version floor:** Pin `regctl`, `regsync`, and `regbot` images and binaries to **`>= v0.12.1`** so all five advisories stay patched.
2. **Inspect OCI images:** Run `regctl` commands against remote registries or `ocidir://` layouts without starting a container daemon.
3. **Mirror across zones:** Configure declarative `regsync` manifests with digest pinning and review `#1165` sync statistics.
4. **Automate retention:** Run `regbot` policies in isolated CI jobs with minimal scoped tokens and archive receipts in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,006` stars, `138` forks, `19` open issues, and `4` open PRs on `regclient/regclient` (`Apache-2.0`).
* **Mirror throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Go CLI binaries).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`5`, verified `2026-12-29`, all patched by `v0.12.1`):**
  * `GHSA-58fq-2q7p-8m99` `[medium]` (`2026-12-26`, `<= v0.12.0`, patched `v0.12.1`): Windows path traversal in `regctl artifact get`.
  * `GHSA-v82w-3cq3-mx3g` `[low]` (`2026-12-26`, `v0.12.0`, patched `v0.12.1`): `regctl blob get` skips content digest verification.
  * `GHSA-crjm-8q87-52pp` `[low]` (`2026-12-03`, `<= 0.11.7`, patched `0.12.0`): Missing digest check when reading a file from a blob.
  * `GHSA-qvqc-4c52-x6qp` / `CVE-2026-49349` `[medium]` (`2026-05-26`, `<= 0.11.4`, patched `0.11.5`): Registry authentication credentials leaked to external blob stores.
  * `GHSA-qv35-3gw6-8q4j` / `CVE-2025-24882` `[medium]` (`2024-08-03`, `< 0.7.1`, patched `0.7.1`): Pinned manifest digests ignored.
* **Mandatory version gate:** Block executions below **`>= v0.12.1`** inside CI and `srx-verify` policy checks.
* **Recurring digest-check theme:** Three of five advisories (`GHSA-v82w-3cq3-mx3g`, `GHSA-crjm-8q87-52pp`, `CVE-2025-24882`) involve missing or ignored digest verification paths.
* **Credential-redirect boundary:** External S3/GCS blob redirects require careful header scrubbing across every registry proxy.

---

## Architectural Trade-offs and Limitations

* **Daemonless Go CLI vs. full image builder:** Covers OCI inspection, mirroring, and retention cleanly without replacing BuildKit or container runtimes.
* **Single-purpose scripting (`regbot`) vs. general policy engines:** Expressive automation inside one tool, though teams often pair it with OPA/Rego or `chainloop`.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `2,006` stars, root `SECURITY.md`. | Three historical digest-verification advisories. |
| Fast daemonless `regctl`/`regsync`/`regbot` suite. | Go binary stays outside Sharbh's pure-Rust core. |

| Opportunities | Threats |
| :--- | :--- |
| Clean air-gapped OCI mirroring with `ocidir://`. | Credential leaks on misconfigured blob redirects. |
| Same-day patch cadence (`v0.12.1` on `2026-12-26`). | Overlap with `oras`, `crane`, and `skopeo`. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `regclient` strictly as an optional external OCI-registry **`Interop`** tool (`ADR-0008`), gated at **`>= v0.12.1`**.

---

## Competitive Positioning and TCO

| Dimension | regclient (`v0.12.1`) | Chainloop (`v1.143.0`) | Poutine (`v1.1.7`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.0`) | Go | Go (`go 1.26.0`) | Pure Rust |
| Primary role | OCI registry CLI & mirror | Supply-chain attestation | CI/CD workflow scanner | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; cuts daemon overhead and network egress via incremental digest-based mirroring.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Mirrors multi-arch images, artifacts, and referrers across cloud and air-gapped registries with `regsync` **`>= v0.12.1`**.
* **SRE / operator:** Inspects manifests, verifies digests, and runs automated retention policies via `regctl` and `regbot` without Docker daemons.
* **Developer:** Publishes and pulls OCI artifacts or `ocidir://` layouts directly from CI jobs and local shells.
* **Switching costs and lock-in:** Low — standard OCI APIs keep images portable; migration friction involves translating `regsync` YAML manifests and `regbot` scripts, and churn triggers include digest-verification regressions or standardization on `crane`/`oras`/`skopeo`.

---

## STRIDE Threat Model

| Category | Risk in regclient (`v0.12.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Registry impersonation or unpinned tool image | Pin **`>= v0.12.1`** image digest and TLS verify |
| **Tampering** | Skipped blob/manifest digest checks (`GHSA-v82w-3cq3-mx3g`, `CVE-2025-24882`) | Enforce **`>= v0.12.1`** floor and verify SHA256 digests |
| **Repudiation** | Unrecorded mirror or delete operations | Archive `regsync` stats (`#1165`) inside `srx-verify` |
| **Information Disclosure** | Auth leaked to external blob stores (`CVE-2026-49349`) | Block `< v0.11.5`; scope registry tokens minimally |
| **Denial of Service** | Registry API rate exhaustion during bulk sync | Configure `regsync` concurrency and rate limits |
| **Elevation of Privilege** | Windows path traversal on artifact unpack (`GHSA-58fq-2q7p-8m99`) | Block `< v0.12.1`; unpack into sandboxed directories |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched `< v0.12.1` digest bypass | High | Medium | Tampered artifact accepted | `srx-verify` version gate | Upgrade binary/image to **`v0.12.1+`** |
| Windows path traversal on extract | High | Low | Arbitrary file overwrite | Version check + sandbox | Upgrade to **`v0.12.1`** and rotate host |
| Credential leak to external blob host | High | Low | Compromised registry token | Network egress audit | Upgrade **`>= v0.11.5`** and revoke token |
| Partial mirror on rate-limit hit | Medium | Medium | Missing target tags/layers | `regsync` stats (`#1165`) | Retry sync with backoff limits |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform, DevSecOps, and air-gapped infrastructure teams operating multi-registry OCI pipelines. |
| **Positioning & Messaging** | Lightweight daemonless OCI registry client, declarative mirror, and automation toolkit. |
| **Distribution & Acquisition Channels** | Distributed via `regclient/regclient` (`2,006` stars), `regclient.org`, GitHub Releases, and container images. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-maintained open-source suite. |
| **Sales Motion & Adoption Loop** | Zero-cost replacement for Docker CLI in CI pipelines needing referrers, multi-arch copy, or mirroring. |
| **Ecosystem, Partnerships & Moats** | Three cohesive binaries (`regctl`, `regsync`, `regbot`), `ocidir://` support, and rapid CVE patching. |
| **Retention, Expansion & Risks** | Competes with `oras`, `crane`, and `skopeo`; repeated digest-check bugs require strict upgrade discipline. |

### Sharbh Counter-GTM Playbook

* **Zero external Go binary in core:** Keep OCI registry tooling strictly external to Sharbh's pure-Rust workspace (`ADR-0008`).
* **Enforce `>= v0.12.1` gate:** Reject older `regclient` versions automatically inside `srx-verify`.
* **Peer alignment:** Sits beside `chainloop`, `poutine`, and `tekton-chains`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes regclient Effective Today

* Mature **`Apache-2.0`** daemonless OCI toolkit (`2,006` stars, `138` forks, `19` open issues, `v0.12.1`) shipping `regctl`, `regsync`, and `regbot` on `go 1.26.0`, root `SECURITY.md`, `#1165` sync stats, and same-day security fixes for all five advisories.

### 2. How Sharbh Outperforms or Uses It

* **External OCI `Interop`:** Invokes `regclient` out-of-process gated at **`>= v0.12.1`** and records mirror stats in `srx-verify` (`ADR-0008`).
* **Pure-Rust boundary:** Avoids linking Go registry SDKs into Sharbh's core runtime while keeping full OCI interoperability.
* **Peer alignment:** Sits beside `chainloop`, `poutine`, and `tekton-chains`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Optional or skipped content-digest verification paths when fetching blobs or pinned manifests.
* Forwarding registry authorization headers across redirects to untrusted external blob stores.
* Extracting artifact archives onto host filesystems without strict path-traversal canonicalization.

---

## Primary Sources

* [regclient/regclient Repository (Apache-2.0)](https://github.com/regclient/regclient)
* [regclient Documentation](https://regclient.org)
* [regclient `v0.12.1` Release Notes](https://github.com/regclient/regclient/releases/tag/v0.12.1)

---

## Cross-References

* [Chainloop Dossier](../chainloop/README.md)
* [Poutine Dossier](../poutine/README.md)
* [Tekton Chains Dossier](../tekton-chains/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
