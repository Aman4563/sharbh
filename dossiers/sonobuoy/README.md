# Sonobuoy

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [vmware-tanzu/sonobuoy](https://github.com/vmware-tanzu/sonobuoy) | [sonobuoy.io](https://sonobuoy.io)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.11`, `gorilla/mux v1.8.0`, `hashicorp/go-version`, `briandowns/spinner`) non-destructive Kubernetes diagnostic and conformance test runner (`main.go`, `cmd/`, `pkg/`, `design/`, `DockerfileWindows`, `kind-config.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Sonobuoy** (`vmware-tanzu/sonobuoy`, alias `heptio/sonobuoy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `vmware-tanzu/sonobuoy` | SPDX `Apache-2.0` | release `v0.57.6` | stars `3052` | pushed `2026-12-04` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `sonobuoy` CLI (`main.go`, `cmd/`) runs plugins, gathers cluster diagnostics, and inspects results. |
| **TUI** | Partial | Terminal progress feedback via `briandowns/spinner`; no full-screen TUI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Documentation hosted at `sonobuoy.io`; no live cluster web dashboard. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,052` stars, `362` forks, `26` open issues, and `12` open PRs on `vmware-tanzu/sonobuoy` (`main` branch, HEAD `1d3826dfb5` committed `2026-12-04`).
* **Verified releases:** Latest **`v0.57.6`** (`2026-12-04`), after `v0.57.5` (`2026-07-01`), `v0.57.3` (`2025-02-19`), and `v0.57.2` (`2024-08-29`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; ships **`SECURITY.md`** and `GOVERNANCE.md`.
* **Verified redirect alias:** `heptio/sonobuoy` redirects to `vmware-tanzu/sonobuoy` (verified `2026-12-29`).

---

## Core Concepts and Technical Mechanisms

* **Non-destructive diagnostic runner (`main.go`, `cmd/`):** Executes conformance suites, health checks, and custom diagnostic plugins inside an isolated namespace without modifying production workloads.
* **Core orchestration packages (`pkg/`):** Coordinates aggregator deployment, worker pod scheduling, tarball result collection, and cluster state snapshots.
* **HTTP result aggregator (`gorilla/mux v1.8.0`):** Receives plugin status updates and result archives from worker containers over cluster-internal endpoints.
* **Version negotiation (`hashicorp/go-version`):** Parses Kubernetes server versions to select matching conformance suites and compatibility rules.
* **Interactive CLI feedback (`briandowns/spinner`):** Displays live execution progress while waiting for long-running cluster conformance runs to complete.
* **Design documentation (`design/`):** Records architecture proposals, plugin protocol contracts, and aggregator behavior alongside source code.
* **Windows container support (`DockerfileWindows`):** Builds Windows-compatible runner images to validate mixed Linux/Windows Kubernetes clusters.
* **Local cluster harness (`kind-config.yaml`):** Provides reproducible `kind` cluster topology definitions for local plugin testing and verification.
* **Hardened Go toolchain (`go 1.26.11`, `v0.57.5`):** Tracks current Go security patches; `v0.57.5` explicitly addressed Go and `x/net` CVE scan findings.
* **Governance and alias continuity (`SECURITY.md`, `GOVERNANCE.md`, `heptio/sonobuoy`):** Maintains formal vulnerability reporting and governance docs after transferring from `heptio/sonobuoy` to `vmware-tanzu/sonobuoy`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Sonobuoy` strictly as an optional external Kubernetes conformance **`Interop`** CLI (`ADR-0008`).

```mermaid
flowchart LR
    CLI["sonobuoy CLI (v0.57.6)"] --> Agg["Aggregator Pod (gorilla/mux)"]
    Agg --> Plugins["Conformance / Custom Plugins"]
    Plugins --> Tar["Result Tarball + Status"]
    Tar --> CLI
    Sharbh["Sharbh / srx-verify (K8s Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v0.57.6` (`2026-12-04`, `main` `1d3826dfb5`, `3,052` stars, `Apache-2.0`):** Latest maintenance release on `go 1.26.11` with updated runtime dependencies.
* **`v0.57.5` (`2026-07-01`):** Remediated Go stdlib and `x/net` CVE scan findings for container and CLI distributions.
* **`v0.57.3` (`2025-02-19`):** Incremental maintenance update following `v0.57.2` (`2024-08-29`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `sonobuoy` CLI flags (`cmd/`), plugin YAML manifests, active `kubeconfig` context, and local `kind-config.yaml` test specs.
* **Namespace isolation:** Runs diagnostic workloads in a dedicated temporary namespace that operators delete after retrieving archives.
* **Trust scope:** Plugin pods require scoped RBAC permissions to read cluster state and execute conformance tests; pin image tags to `v0.57.6+` and restrict plugin sources.
* **Keybindings:** None; CLI flags and non-interactive subcommands.

---

## Developer Workflow Analysis

1. **Launch diagnostic run:** Execute `sonobuoy` with a chosen mode or plugin manifest against the target `kubeconfig` context.
2. **Monitor aggregator:** Wait for the aggregator pod (`gorilla/mux`) and plugin workers to finish, guided by `briandowns/spinner` status output.
3. **Retrieve archive:** Pull the diagnostic tarball and inspect conformance pass/fail summaries locally.
4. **Clean namespace:** Delete the temporary Sonobuoy namespace and store test receipts inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,052` stars, `362` forks, `26` open issues, and `12` open PRs on `vmware-tanzu/sonobuoy` (`Apache-2.0`).
* **Conformance run duration:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (ephemeral CLI and short-lived in-cluster aggregator pod).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `vmware-tanzu/sonobuoy`.
* **Proactive dependency hygiene:** `v0.57.5` addressed Go and `x/net` CVE findings, and `main` builds on `go 1.26.11`.
* **Broad RBAC footprint:** Cluster-wide conformance plugins typically require elevated read/write Kubernetes RBAC during execution; operators must delete the namespace promptly after runs finish.
* **Slow release cadence:** Occasional multi-month gaps between patch tags (`v0.57.3` in `2025-02-19` to `v0.57.5` in `2026-07-01`) can lag fast-moving Kubernetes minor releases.

---

## Architectural Trade-offs and Limitations

* **In-cluster plugin model:** Running plugins inside the cluster captures accurate API, DNS, and node behavior, but introduces temporary pod scheduling and RBAC overhead.
* **Snapshot tarballs vs. live telemetry:** Designed for discrete conformance audits rather than continuous observability.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `3,052` stars, `SECURITY.md`. | Long gaps between some patch releases. |
| Windows (`DockerfileWindows`) + `kind` tests. | Elevated RBAC required during full runs. |

| Opportunities | Threats |
| :--- | :--- |
| Multi-cluster conformance verification. | Leftover temporary namespaces in prod. |
| Custom diagnostic plugin ecosystem. | Overlapping lightweight cluster linters. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Sonobuoy` strictly as an optional external Kubernetes conformance **`Interop`** CLI pinned at **`>= v0.57.6`** (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Sonobuoy (`v0.57.6`) | Jib (`v0.14.0-cli`) | MCS API (`v0.5.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.11`) | Java (`jib-core`) | Go (`go 1.24.0`) | Pure Rust |
| Primary role | K8s conformance & diagnostics | Daemonless Java OCI build | Multi-cluster Service CRDs | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; low maintenance cost, consuming temporary cluster compute only during scheduled conformance or incident-diagnostic runs.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Validates new or upgraded Kubernetes clusters against official conformance suites before onboarding production tenants.
* **SRE / operator:** Collects portable cluster diagnostic tarballs during incident triage without deploying permanent agents.
* **Developer:** Tests custom cluster plugins against local `kind-config.yaml` environments and Windows worker images (`DockerfileWindows`).
* **Switching costs and lock-in:** Low — standard Kubernetes YAML plugins and tarball archives impose minimal lock-in; migration friction involves rewriting custom plugin result parsers, and churn triggers include slow patch cadences or strict zero-elevated-RBAC policies.

---

## STRIDE Threat Model

| Category | Risk in Sonobuoy (`v0.57.6`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged plugin reports to aggregator | Restrict namespace network policy & RBAC |
| **Tampering** | Untrusted plugin container images | Pin signed plugin digests and `v0.57.6+` |
| **Repudiation** | Missing audit trail of cluster runs | Archive result tarballs & checksums in `srx-verify` |
| **Information Disclosure** | Sensitive cluster data in tarballs | Encrypt/redact collected archives before sharing |
| **Denial of Service** | Unbounded diagnostic plugin CPU/disk | Set resource limits and auto-clean namespaces |
| **Elevation of Privilege** | Lingering cluster-admin test bindings | Run teardown immediately and audit RBAC |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Orphaned high-RBAC namespace | High | Medium | Persistent elevated cluster access | Namespace audit alert | Delete Sonobuoy namespace immediately |
| Sensitive secrets in diagnostic tarball | High | Low | Credential leak via shared archive | Secret scan before export | Redact archive and rotate exposed keys |
| Plugin timeout on large cluster | Low | Medium | Incomplete conformance report | Aggregator status error | Scope plugin flags and re-run |
| Stale Go/`x/net` binary (`< v0.57.5`) | Medium | Low | Known stdlib/network CVEs | Version gate check | Upgrade to `v0.57.6+` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform engineering teams, cloud vendors, and enterprise SREs certifying clusters. |
| **Positioning & Messaging** | Non-destructive diagnostic and conformance testing for any Kubernetes cluster. |
| **Distribution & Acquisition Channels** | Distributed via `vmware-tanzu/sonobuoy` (`3,052` stars), `sonobuoy.io`, and GitHub Releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community maintained under VMware Tanzu org. |
| **Sales Motion & Adoption Loop** | Standard tool for CNCF Kubernetes conformance workflows and support bundles. |
| **Ecosystem, Partnerships & Moats** | Longstanding recognition from `heptio/sonobuoy` origin and Windows test support. |
| **Retention, Expansion & Risks** | Episodic release tempo requires operators to track Go CVE updates closely. |

### Sharbh Counter-GTM Playbook

* **Zero resident cluster bloat:** Keep conformance runners strictly external to Sharbh's pure-Rust runtime.
* **Verified teardown receipts:** Record `v0.57.6+` tarball checksums and confirm namespace deletion inside `srx-verify` (`ADR-0008`).
* **Alias hygiene:** Track `heptio/sonobuoy` -> `vmware-tanzu/sonobuoy` automatically in `dossiers/sources.md`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Sonobuoy Effective Today

* Proven **`Apache-2.0`** non-destructive Kubernetes conformance runner (`3,052` stars, `362` forks, `v0.57.6`) with Go `1.26.11`, `v0.57.5` CVE fixes, Windows runner image (`DockerfileWindows`), `kind-config.yaml` harness, `SECURITY.md`, and `GOVERNANCE.md`.

### 2. How Sharbh Outperforms or Uses It

* **External diagnostic `Interop`:** Keeps Go aggregator and conformance plugins out-of-process (`ADR-0008`).
* **Archive gating:** Prompts secret redaction and RBAC teardown verification inside `srx-verify`.
* **Peer alignment:** Complements `popeye`, `kuttl`, and `node-problem-detector`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Leaving temporary elevated-RBAC namespaces deployed after diagnostic runs finish.
* Exporting unredacted cluster support tarballs containing secret material.
* Running unpatched `< v0.57.5` binaries carrying known Go/`x/net` CVEs.

---

## Primary Sources

* [vmware-tanzu/sonobuoy Repository (Apache-2.0)](https://github.com/vmware-tanzu/sonobuoy)
* [Sonobuoy Official Documentation](https://sonobuoy.io)
* [Sonobuoy `v0.57.6` Release Notes](https://github.com/vmware-tanzu/sonobuoy/releases/tag/v0.57.6)
* [Sonobuoy `v0.57.5` Release Notes](https://github.com/vmware-tanzu/sonobuoy/releases/tag/v0.57.5)

---

## Cross-References

* [Popeye Dossier](../popeye/README.md)
* [KUTTL Dossier](../kuttl/README.md)
* [MCS API Dossier](../mcs-api/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
