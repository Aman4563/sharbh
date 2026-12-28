# Flux Source Controller

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [fluxcd/source-controller](https://github.com/fluxcd/source-controller) | [Flux Docs](https://fluxcd.io)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Flux GitOps artifact source controller (`api/`, `config/`, `docs/`, `hack/`, `internal/`, `tests/`, `main.go`, `Dockerfile`, `Makefile`, `PROJECT`, `AGENTS.md`, `DCO`, `DEVELOPMENT.md`, `MAINTAINERS`, `.goreleaser.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Flux Source Controller** (`fluxcd/source-controller`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `fluxcd/source-controller` | SPDX `Apache-2.0` | release `v1.10.3` | stars `286` | pushed `2026-12-21` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Flux artifact source controller (`main.go`, `internal/`, `api/`); managed via `flux` CLI or manifests. |
| **TUI** | None | Headless Kubernetes GitOps artifact controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster GitOps controller; no bundled IDE extension. |
| **Web** | Minimal | Serves verified tarballs internally over cluster HTTP for downstream controllers; docs at `fluxcd.io`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `286` stars, `274` forks, and `90` open issues on `fluxcd/source-controller` (`main` branch).
* **Verified releases:** **`v1.10.3`** (`2026-12-10`), `v1.10.2` (`2026-11-20`), `v1.10.1` (`2026-10-26`), `v1.10.0` (`2026-10-24`), and `v1.9.6` (`2026-10-01`), pushed `2026-12-21`.
* **Build & governance files:** Ships `AGENTS.md`, `DCO`, `DEVELOPMENT.md`, `MAINTAINERS`, `PROJECT`, `.goreleaser.yaml`, `Dockerfile`, `Makefile`, `api/`, `config/`, `docs/`, `hack/`, `internal/`, `main.go`, and `tests/`.
* **Live Security Advisories (`2`, verified `2026-12-28` HTTP 200):** **`GHSA-jjrm-hr5f-673x`** (`CVE-2026-47680`, `medium`, `2026-06-02`) and **`GHSA-v554-xwgw-hc3w`** (`CVE-2024-31216`, `medium`, `2024-05-15`).

---

## Core Concepts and Technical Mechanisms

* **Unified source CRDs (`api/`, `internal/`):** Reconciles `GitRepository`, `OCIRepository`, `HelmRepository`, `HelmChart`, and `Bucket` objects into immutable checksum-verified tarballs.
* **Artifact verification:** Checks OpenPGP Git signatures and Cosign/OCI signatures before publishing artifacts to downstream controllers.
* **Central upstream hub:** Feeds verified artifacts to `kustomize-controller` (`v1.10.3`) and `helm-controller` (`v1.7.3`) and emits events to `notification-controller`.
* **Storage server & caching:** Buffers fetched tarballs on controller disk/PVC and exposes signed internal HTTP artifact URLs.
* **Test & build harness (`tests/`, `hack/`, `Makefile`, `PROJECT`):** Kubebuilder-layout operator with extensive source-adapter tests.
* **Release automation (`.goreleaser.yaml`, `Dockerfile`):** Builds multi-arch static Go binaries and container images.
* **Flux governance (`DCO`, `MAINTAINERS`, `DEVELOPMENT.md`, `AGENTS.md`):** Follows CNCF Graduated Flux DCO sign-off practices.
* **Lockstep GA cadence (`v1.10.3`, `v1.10.2`, `v1.10.1`, `v1.10.0`, `v1.9.6`):** Five releases across ten weeks matching `kustomize-controller`.
* **Active advisory history (`CVE-2026-47680`, `CVE-2024-31216`):** Path-traversal and Azure SAS log-leak advisories underscore strict artifact-handling scrutiny.
* **Security contact layout:** Uses `fluxcd` org `securityPolicyUrl`, without a root `SECURITY.md`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Flux Source Controller` strictly as an optional external GitOps artifact **`Interop`** controller (`ADR-0008`).

```mermaid
flowchart LR
    Git["Git, OCI, Helm, or Bucket"] --> SC["source-controller (v1.10.3)"]
    SC --> KC["kustomize-controller (v1.10.3)"]
    SC --> HC["helm-controller (v1.7.3)"]
    SC --> NC["notification-controller (v1.10.2)"]
    Sharbh["Sharbh / srx-verify (GitOps Interop)"] --> SC
```

---

## Release Notes and Feature Evolution

* **`v1.10.3` (`2026-12-10`, pushed `2026-12-21`, `286` stars, `Apache-2.0`):** Latest patch release after `v1.10.2` (`2026-11-20`), `v1.10.1` (`2026-10-26`), `v1.10.0` (`2026-10-24`), and `v1.9.6` (`2026-10-01`).
* **Security hardening:** Incorporates fixes addressing path handling (`CVE-2026-47680`, `2026-06-02`) and cloud token redaction (`CVE-2024-31216`, `2024-05-15`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `GitRepository`/`OCIRepository`/`HelmRepository`/`Bucket` CRDs, `config/`, `docs/`, and controller flags in `main.go`.
* **Security scope:** Pin patched **`v1.10.3+`** covering **`CVE-2026-47680`** and **`CVE-2024-31216`**, require signature verification on external Git/OCI sources, restrict internal artifact HTTP access via network policies, scrub sensitive logs, and note **no root `SECURITY.md` observed (org `securityPolicyUrl` active)**.
* **Keybindings:** None; headless Kubernetes controller.

---

## Developer Workflow Analysis

1. **Pin patched release (`v1.10.3`):** Confirm deployments cover `CVE-2026-47680` and `CVE-2024-31216`.
2. **Require source verification:** Enable commit-signature or OCI Cosign checks on production sources.
3. **Restrict artifact server network:** Allow only `kustomize-controller` and `helm-controller` to fetch stored tarballs.
4. **Archive receipts:** Record `v1.10.3` digests and advisory checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `286` stars, `274` forks, and `90` open issues on `fluxcd/source-controller` (`Apache-2.0`).
* **Fetch latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go Flux controller).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`2`, verified `2026-12-28` HTTP 200):**
  * **[GHSA-jjrm-hr5f-673x](https://github.com/fluxcd/source-controller/security/advisories/GHSA-jjrm-hr5f-673x)** (`CVE-2026-47680`, `medium`, `2026-06-02`): Improper path handling allows traversal.
  * **[GHSA-v554-xwgw-hc3w](https://github.com/fluxcd/source-controller/security/advisories/GHSA-v554-xwgw-hc3w)** (`CVE-2024-31216`, `medium`, `2024-05-15`): Azure Storage SAS token leakage into logs on connection errors.
* **Security contact layout:** Inherits `fluxcd` org `securityPolicyUrl`; no root `SECURITY.md` observed in this repo.
* **Credential & disk pressure:** Stores credentials across Git, OCI, Helm, and object buckets while buffering tarballs on local disk.

---

## Architectural Trade-offs and Limitations

* **Dedicated `source-controller` vs. per-controller fetching:** Centralizes caching, retries, and signature verification cleanly, creating a single high-value artifact hub holding all source credentials (`v1.10.3`).
* **Go controller vs. pure Rust:** Official CNCF Flux component, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps GitOps artifact fetchers out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, GA `v1.10.3`, multi-source hub. | **Two medium CVEs** (`CVE-2026-47680`, `31216`). |
| Built-in PGP/Cosign verification. | High credential concentration; no root `SECURITY.md`. |

| Opportunities | Threats |
| :--- | :--- |
| Centralizes Git, OCI, Helm, & Bucket fetch. | Disk exhaustion stalls all Flux syncs. |
| Active commits pushed `2026-12-21`. | Path/archive parsing bugs expose controller FS. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Flux Source Controller` strictly as an optional external GitOps artifact **`Interop`** hub pinned at patched `v1.10.3+` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | source-controller (`v1.10.3`) | kustomize-controller (`v1.10.3`) | helm-controller (`v1.7.3`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Controller) | Go (Controller) | Go (Controller) | Pure Rust (`srx-verify`) |
| Primary role | Artifact fetching | Kustomization CD | HelmRelease CD | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams manage artifact disk sizing, source credentials, and CVE upgrades.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Unifies Git, OCI, Helm, and bucket artifact fetching with cryptographic verification (`v1.10.3`).
* **SRE / operator:** Isolates source-credential handling and patches fetch/archive CVEs rapidly.
* **Developer:** Publishes signed commits or OCI manifests and relies on Flux to pull updates safely.
* **Switching costs and lock-in:** Low — wraps standard Git, OCI, Helm, and S3/GCS/Azure protocols.

---

## STRIDE Threat Model

| Category | Risk in source-controller (`v1.10.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Poisoned upstream Git or OCI source | Enforce PGP/Cosign signature verification |
| **Tampering** | Path traversal (`CVE-2026-47680`) | Pin patched `v1.10.3+` & read-only rootfs |
| **Repudiation** | Missing record of fetched artifact | Log `v1.10.3` & tarball digests in `srx-verify` |
| **Information Disclosure** | SAS token log leak (`CVE-2024-31216`) | Patch `v1.10.3+` & scrub log pipelines |
| **Denial of Service** | Oversized repo fills controller disk | Bound artifact disk quota & poll intervals |
| **Elevation of Privilege** | Lateral fetch of internal artifact HTTP | Firewall artifact endpoint to Flux pods |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Path traversal (`CVE-2026-47680`) | High | Low | Controller FS read/write | Advisory scan | Upgrade to patched `v1.10.3+` |
| SAS token in logs (`CVE-2024-31216`) | Medium | Low | Bucket credential leak | Log secret scan | Upgrade & rotate Azure SAS token |
| Artifact disk full | High | Medium | All Flux syncs halt | Disk usage alert | Expand volume & prune old tarballs |
| Upstream fetch rate-limit | Medium | Medium | Stale deployments | Reconcile error alert | Increase interval & use OCI mirrors |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and SREs running CNCF Flux GitOps clusters. |
| **Positioning & Messaging** | Official Flux controller unifying verified Git, OCI, Helm, and bucket artifact retrieval. |
| **Distribution & Acquisition Channels** | Distributed via `fluxcd/source-controller` (`286` stars) and `flux` bootstrap manifests. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF Graduated Flux core component. |
| **Sales Motion & Adoption Loop** | Installed by default inside every Flux GitOps cluster. |
| **Ecosystem, Partnerships & Moats** | Lockstep `v1.10.3` train, `DCO`, PGP/Cosign verification. |
| **Retention, Expansion & Risks** | Archive/path CVE surface (`CVE-2026-47680`) and central credential concentration. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Flux controllers external.
* **Advisory-aware `Interop`:** Track **`CVE-2026-47680`** and **`CVE-2024-31216`** inside `srx-verify` (`ADR-0008`).
* **Never leak secrets to logs:** Scrub tokens rigorously and keep secrets outside child processes.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Flux Source Controller Effective Today

* Provides the core **`Apache-2.0`** Flux artifact-fetching hub (`v1.10.3`, `286` stars, `274` forks, `90` issues) with PGP/Cosign verification, `DCO`, and active patching of `CVE-2026-47680` and `CVE-2024-31216`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go GitOps artifact fetchers strictly out-of-process (`ADR-0008`).
* **Artifact receipts:** Tracks `v1.10.3` pins and CVE checks inside `srx-verify`.
* **Peer alignment:** Sits beside `flux`, `kustomize-controller`, `helm-controller`, and `notification-controller`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Logging raw cloud SAS/authentication URLs on transport failures.
* Unpacking untrusted archives without strict path-traversal containment.
* Embedding Go GitOps controllers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [fluxcd/source-controller Repository (Apache-2.0)](https://github.com/fluxcd/source-controller)
* [source-controller `v1.10.3` Release Notes](https://github.com/fluxcd/source-controller/releases/tag/v1.10.3)
* [GHSA-jjrm-hr5f-673x (`CVE-2026-47680`, Medium, 2026-06-02)](https://github.com/fluxcd/source-controller/security/advisories/GHSA-jjrm-hr5f-673x)
* [GHSA-v554-xwgw-hc3w (`CVE-2024-31216`, Medium, 2024-05-15)](https://github.com/fluxcd/source-controller/security/advisories/GHSA-v554-xwgw-hc3w)

---

## Cross-References

* [Flux Dossier](../flux/README.md)
* [Flux Kustomize Controller Dossier](../kustomize-controller/README.md)
* [Flux Helm Controller Dossier](../helm-controller/README.md)
* [Flux Notification Controller Dossier](../notification-controller/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
