# Skupper

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [skupperproject/skupper](https://github.com/skupperproject/skupper) *(`skupper.io`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Layer-7 Virtual Application Network for hybrid and multi-cluster Kubernetes (`api/`, `charts/`, `cmd/`, `config/`, `doc/`, `internal/`, `pkg/`, `scripts/`, `tests/`, `go.mod`, `go.sum`, `Makefile`, `PROJECT`, `Dockerfile.cli`, `Dockerfile.controller`, `Dockerfile.kube-adaptor`, `Dockerfile.network-observer`, `Dockerfile.system-controller`, `Dockerfile.must-gather`, `Dockerfile.source`, `Dockerfile.ci-test`, `AGENTS.md`, `CONTRIBUTE.md`, `README.md`, `.circleci/`, `.codespellrc`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Skupper** (`skupperproject/skupper`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `skupperproject/skupper` | SPDX `Apache-2.0` | release `2.2.5` | stars `710` | pushed `2026-12-23` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `skupper` CLI (`cmd/`, `Dockerfile.cli`) alongside Helm `charts/` and `config/`. |
| **TUI** | None | Headless multi-cluster L7 router/controller and CLI workflow only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `AGENTS.md` contributor guidance in root. |
| **Web** | Partial | Ships `Dockerfile.network-observer` telemetry backend; docs at `skupper.io` (`doc/`). |
| **Mobile** | None | Hybrid-cloud service interconnect only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `710` stars, `96` forks, and `165` open issues on `skupperproject/skupper` (`main` branch).
* **Verified dual-track releases:** `2.2.5` (`2026-11-12`), `2.3.0` (`2026-11-09`, note minor `2.3.0` published before patch `2.2.5`), `2.2.4` (`2026-10-22`), `2.2.3` (`2026-09-30`), `2.2.2` (`2026-08-17`), and `1.9.6` (`2026-06-18`), pushed `2026-12-23`.
* **No root `SECURITY.md` observed:** Top-level tree check returned `LICENSE`, `PROJECT`, `AGENTS.md`, `CONTRIBUTE.md`, and `README.md`, with no root `SECURITY.md` visible.
* **Modular container images:** Separates `Dockerfile.cli`, `Dockerfile.controller`, `Dockerfile.kube-adaptor`, `Dockerfile.network-observer`, `Dockerfile.system-controller`, and `Dockerfile.must-gather`.

---

## Core Concepts and Technical Mechanisms

* **Layer-7 Virtual Application Network (`api/`, `pkg/`, `internal/`):** Connects specific services across hybrid clusters and networks without requiring cluster-wide VPNs or flat L3 routing.
* **Modular multi-image architecture (`Dockerfile.controller`, `Dockerfile.kube-adaptor`, `Dockerfile.system-controller`):** Splits core control loops, Kubernetes adaptors, and system controllers cleanly.
* **CLI packaging (`cmd/`, `Dockerfile.cli`):** Provides declarative site, link, and service-grant operations from operator terminals.
* **Observability image (`Dockerfile.network-observer`):** Tracks cross-site service traffic and link health without external L3 sniffers.
* **Diagnostics bundle (`Dockerfile.must-gather`):** Collects structured multi-site debug state for hybrid-network incident triage.
* **Active parallel release lines (`2.3.0`, `2.2.5`, `1.9.6`):** Maintains both v2.x and legacy v1.x patch streams concurrently through `2026`.
* **Helm & Kustomize assets (`charts/`, `config/`):** Supports GitOps installation into scoped namespaces without cluster-admin VPN daemons.
* **Agent-ready docs (`AGENTS.md`, `CONTRIBUTE.md`, `doc/`):** Gives human and coding-agent contributors concise repository context.
* **CI & test layout (`tests/`, `scripts/`, `.circleci/`, `Dockerfile.ci-test`):** Exercises multi-site link and service-routing tests automatically.
* **Clean Go module (`go.mod`, `go.sum`, `PROJECT`):** Organizes Kubernetes APIs and controller scaffolding under standard Go conventions.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of cross-cluster VAN routers and uses **`Apache-2.0`** `Skupper` strictly as an optional remote hybrid-cloud service-interconnect **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CLI["skupper CLI (Dockerfile.cli)"] --> SiteA["Cluster A Namespace (2.2.5 / 2.3.0)"]
    SiteA --> SiteB["Cluster B / Hybrid Site"]
    Obs["Dockerfile.network-observer"] --> SiteA
    Peers["Submariner & Liqo (Peers)"] --> SiteB
    Sharbh["Sharbh / srx-verify (L7 VAN Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`2.2.5` (`2026-11-12`) & `2.3.0` (`2026-11-09`, pushed `2026-12-23`, `710` stars, `Apache-2.0`):** Active dual-track v2 releases alongside legacy `1.9.6` (`2026-06-18`).
* **Frequent patch cadence:** Four v2.2.x patches between `2026-08-17` and `2026-11-12` reflect disciplined stabilization.
* **Moderate backlog (`165` open issues, `96` forks):** Noticeably higher issue-to-star ratio than `Liqo` (`68` issues, `1,509` stars).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `config/`, `PROJECT`, `Dockerfile.*`, `Makefile`, and `go.mod`.
* **Security scope:** Scope Skupper sites to explicit namespaces, rotate cross-site link tokens promptly, protect `network-observer` telemetry behind SSO/RBAC, choose clearly between `2.2.5` and `2.3.0` tracks, and note the absent root `SECURITY.md`.
* **Keybindings:** None; headless CLI and multi-site Kubernetes controllers.

---

## Developer Workflow Analysis

1. **Choose release track:** Explicitly pin either `2.3.0` or maintenance `2.2.5` (`1.9.6` for legacy v1 sites).
2. **Initialize scoped sites:** Deploy `charts/` or `skupper` CLI controllers strictly inside target app namespaces.
3. **Link & expose services:** Connect hybrid sites with short-lived link tokens and explicit per-service listeners.
4. **Archive link receipts:** Record pinned container digests, `must-gather` checks, and exposed-service lists inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `710` stars, `96` forks, and `165` open issues on `skupperproject/skupper` (`Apache-2.0`).
* **Cross-site L7 routing latency & throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller & observer idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check GitHub Security Advisories and NVD for current CVEs (no CVEs invented). Also note no root `SECURITY.md` appeared in the `HEAD` tree listing.
* **Link token sensitivity:** Leaked site link grants allow unauthorized clusters to attach to the Virtual Application Network.
* **High issue-to-star ratio (`165` / `710`):** Smaller community (`96` forks) carries heavier relative backlog than peer multi-cluster tools.
* **Dual-version track confusion:** `2.2.5` shipped three days after `2.3.0` (`2026-11-12` vs. `2026-11-09`), requiring explicit version pinning.

---

## Architectural Trade-offs and Limitations

* **Namespace-scoped L7 VAN vs. L3 interconnect:** Avoids cluster-admin VPNs and overlapping CIDR conflicts (`Submariner`/`Liqo`), while operating strictly at application-service scope rather than transparent pod-to-pod IP routing.
* **Smaller OSS footprint vs. focused utility:** `710` stars and `96` forks are smaller than `Liqo`, though Red Hat Service Interconnect lineage backs ongoing releases.
* **External `Interop` vs. embedded runtime:** Sharbh keeps hybrid-cloud service routers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`** namespace-scoped L7 VAN (`2.3.0`, `2.2.5`). | No root `SECURITY.md` observed in repository listing. |
| Modular container images and `Dockerfile.must-gather`. | Smaller community (`710` stars, `96` forks, `165` issues). |

| Opportunities | Threats |
| :--- | :--- |
| Fits hybrid/multi-cloud apps without cluster-admin VPNs. | Service meshes and `Submariner`/`Liqo` overlap heavily. |
| Active v2.x & v1.9.x parallel patch cadence. | Track choice (`2.2.5` vs `2.3.0`) risks drift if unpinned. |

* **Strategic takeaway:** Classify **`Apache-2.0`** `Skupper` as an optional namespace-scoped hybrid-cloud **`Interop`** option beside `Liqo` and `Submariner` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Skupper (`2.2.5` / `2.3.0`) | Liqo (`v1.3.0`) | Submariner (Peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (L7 VAN) | Go (virtual node) | Go (L3 gateway) | Pure Rust (`srx-verify`) |
| Primary focus | L7 app network | Cluster peering | L3 cluster net | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund router pod resources, cross-cloud egress, observer storage, and token lifecycle ops.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Developer:** Wants a single remote service reachable across namespaces/clouds without requesting cluster-admin VPN setup.
* **Platform engineer:** Wants modular images (`controller`, `kube-adaptor`, `network-observer`, `must-gather`) with no CIDR rework.
* **Operator:** Wants explicit site links, parallel `2.2.x`/`2.3.x` patches, and scoped RBAC blast radius.
* **Switching costs and lock-in:** Low-to-moderate — apps speak standard TCP/HTTP service names, while site/link manifests are Skupper-specific.

---

## STRIDE Threat Model

| Category | Risk in Skupper (`2.2.5` / `2.3.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen link token joins rogue site | Issue short-lived tokens and revoke promptly |
| **Tampering** | Compromised adaptor alters service map | Pin signed container digests and namespace RBAC |
| **Repudiation** | Missing cross-site call attribution | Collect `network-observer` logs in signed audit store |
| **Information Disclosure** | Observer UI leaks topology metadata | Gate `network-observer` behind SSO/RBAC |
| **Denial of Service** | Flooded service link saturates router | Apply per-site quotas and connection limits |
| **Elevation of Privilege** | Over-exposed internal admin port | Expose strictly explicit allowlisted services |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Leaked site link token | High | Medium | Unauthorized VAN attach | Link audit alert | Revoke grant and recreate token |
| Unpinned track mismatch | Low | Medium | Unexpected `2.2`/`2.3` skew | Release check | Pin explicit `2.2.5` or `2.3.0` |
| Missing `SECURITY.md` delay | Low | Low | Slower disclosure routing | Security review | Use GitHub private advisory channel |
| Cross-site link drop | Medium | Medium | Broken hybrid service calls | Observer alert | Collect `must-gather` and re-link |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Hybrid-cloud application teams connecting services across Kubernetes clusters without L3 VPNs. |
| **Positioning & Messaging** | Markets Virtual Application Networks (`skupper.io`) for secure multi-cloud communication. |
| **Distribution & Acquisition Channels** | Distributed via `skupperproject/skupper` (`710` stars), `charts/`, and container images. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); enterprise platforms bundle supported service-interconnect editions. |
| **Sales Motion & Adoption Loop** | Adopted inside app namespaces where cluster-admin L3 VPNs are blocked by policy. |
| **Ecosystem, Partnerships & Moats** | Red Hat Service Interconnect lineage, modular images, and namespace-scoped UX. |
| **Retention, Expansion & Risks** | Smaller community (`710` stars) competes against full service meshes and `Submariner`/`Liqo`. |

### Sharbh Counter-GTM Playbook

* **Zero local VAN router bloat:** Keep developer laptops free of cross-cluster proxy daemons.
* **Clean remote `Interop`:** Track pinned `2.2.5`/`2.3.0` site manifests inside `srx-verify` (`ADR-0008`).
* **Disclosure candor:** Note the absent root `SECURITY.md` and dual-track release dates transparently.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Skupper Effective Today

* Provides **`Apache-2.0`** namespace-scoped L7 Virtual Application Networks (`2.2.5`, `2.3.0`) with modular container images, `network-observer`, `must-gather`, and `AGENTS.md`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves hybrid-cloud service routers strictly out-of-process (`ADR-0008`).
* **Link & track hygiene:** Records pinned release tracks and exposed-service audits inside `srx-verify`.
* **Peer alignment:** Sits beside `Liqo` and `Submariner` dossiers in Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Sharing long-lived cross-site link tokens across teams or environments.
* Exposing `network-observer` telemetry without SSO/RBAC gating.
* Running unpinned v2.2/v2.3 site controllers across the same Virtual Application Network.

---

## Primary Sources

* [skupperproject/skupper Repository (Apache-2.0)](https://github.com/skupperproject/skupper)
* [Skupper Official Site](http://skupper.io)
* [Skupper `2.2.5` Release Notes](https://github.com/skupperproject/skupper/releases/tag/2.2.5)
* [Skupper `2.3.0` Release Notes](https://github.com/skupperproject/skupper/releases/tag/2.3.0)
* [Skupper `LICENSE` (Apache-2.0)](https://github.com/skupperproject/skupper/blob/main/LICENSE)

---

## Cross-References

* [Liqo Dossier](../liqo/README.md)
* [Submariner Dossier](../submariner/README.md)
* [Karmada Dossier](../karmada/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
