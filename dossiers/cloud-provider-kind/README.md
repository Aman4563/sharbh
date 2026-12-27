# cloud-provider-kind

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/cloud-provider-kind](https://github.com/kubernetes-sigs/cloud-provider-kind) *(`kubernetes-sigs.github.io/cloud-provider-kind/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes cloud-provider controller for local `kind` clusters (`main.go`, `cmd/`, `internal/`, `pkg/`, `docs/`, `examples/`, `hack/`, `tests/`, `compose.yml`, `kind.yaml`, `go.mod`, `go.sum`, `Dockerfile`, `Makefile`, `CONTRIBUTING.md`, `LICENSE`, `OWNERS`, `README.md`, `SECURITY.md`, `SECURITY_CONTACTS`, `cloudbuild.yaml`, `code-of-conduct.md`, `.golangci.yaml`, `.goreleaser.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **cloud-provider-kind** (`kubernetes-sigs/cloud-provider-kind`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/cloud-provider-kind` | SPDX `Apache-2.0` | release `v0.12.0` | stars `518` | pushed `2026-12-27` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a host-side Go cloud-controller binary (`main.go`, `cmd/`) attaching load balancers to local `kind` clusters. |
| **TUI** | None | Headless `kind` load-balancer controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Dev/CI cluster helper; no bundled IDE extension. |
| **Web** | None | Docs hosted at `kubernetes-sigs.github.io/cloud-provider-kind/` (`docs/`). |
| **Mobile** | None | Local Kubernetes testing helper only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `518` stars, `116` forks, and `4` open issues on `kubernetes-sigs/cloud-provider-kind` (`main` branch).
* **Verified releases:** `v0.12.0` (`2026-10-02`), `v0.11.1` (`2026-06-26`), `v0.11.0` (`2026-06-24`), `v0.10.0` (`2025-11-29`), and `v0.9.0` (`2025-10-27`), pushed `2026-12-27`.
* **Governance & security hygiene:** Root ships both `SECURITY.md` and `SECURITY_CONTACTS`, plus `OWNERS`, `code-of-conduct.md`, `.golangci.yaml`, and `.goreleaser.yaml`.
* **Ready-to-run configs:** Includes `compose.yml`, `kind.yaml`, `examples/`, and `tests/`.

---

## Core Concepts and Technical Mechanisms

* **Host-side `kind` cloud controller (`main.go`, `cmd/`, `internal/`, `pkg/`):** Provisions real local `LoadBalancer` services and routing behavior for ephemeral `kind` clusters.
* **Ultra-low open backlog (`4` open issues across `518` stars):** Sharp single-purpose scope yields remarkably clean triage.
* **Active December 2026 development (pushed `2026-12-27`):** Steady minor progression (`v0.9.0` through `v0.12.0`) matching upstream Kubernetes `kind` releases.
* **Dual security docs (`SECURITY.md`, `SECURITY_CONTACTS`):** Supplies both standalone disclosure policy and Kubernetes SIG contact records.
* **Container & Compose helpers (`Dockerfile`, `compose.yml`, `kind.yaml`):** Simplifies running the controller cleanly beside local Docker/Podman setups.
* **End-to-end test suite (`tests/`, `examples/`, `cloudbuild.yaml`):** Validates `LoadBalancer` provisioning paths continuously in CI.
* **Go release & lint automation (`.goreleaser.yaml`, `.golangci.yaml`, `Makefile`):** Ships static cross-platform binaries reliably.
* **Kubernetes SIG backing (`OWNERS`, `CONTRIBUTING.md`, `code-of-conduct.md`):** Follows official Kubernetes SIGs governance alongside `kind`.
* **Simpler local alternative to `MetalLB`:** Avoids configuring manual L2/BGP IP pools inside ephemeral developer and CI `kind` clusters.
* **Host-network socket boundary:** Interacts with the local container runtime socket to spin up proxy containers for `kind` Services.
* **Why Sharbh uses it as Interop:** Sharbh keeps container-runtime sockets isolated from core ADE binaries and classifies **`Apache-2.0`** `cloud-provider-kind` strictly as an optional ephemeral-CI/dev **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Kind["Local kind Cluster"] --> CPK["cloud-provider-kind (v0.12.0)"]
    CPK --> LB["Local Proxy LoadBalancer Containers"]
    LB --> Svc["Service / Gateway API Tests"]
    Sec["SECURITY.md / compose.yml"] --> CPK
    Sharbh["Sharbh / srx-verify (CI Test Interop)"] --> CPK
```

---

## Release Notes and Feature Evolution

* **`v0.12.0` (`2026-10-02`, pushed `2026-12-27`, `518` stars, `Apache-2.0`):** Latest minor after `v0.11.1` (`2026-06-26`), `v0.11.0` (`2026-06-24`), `v0.10.0` (`2025-11-29`), and `v0.9.0` (`2025-10-27`).
* **Steady quarterly progression:** Regular releases tracking `kind` and `Gateway API` testing needs.
* **Extremely clean queue (`4` open issues):** Pushed `2026-12-27` with strong maintainer responsiveness.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `kind.yaml`, `compose.yml`, `examples/`, `.goreleaser.yaml`, and `go.mod`.
* **Security scope:** Restrict usage strictly to ephemeral local/CI `kind` test clusters, bind exposed local proxy ports to loopback addresses when possible, avoid exposing host Docker sockets to untrusted repos, pin `v0.12.0` digests, and follow `SECURITY.md` plus `SECURITY_CONTACTS`.
* **Keybindings:** None; headless Go controller CLI.

---

## Developer Workflow Analysis

1. **Spin up ephemeral `kind` cluster:** Start from `kind.yaml` inside an isolated CI runner or local dev box.
2. **Run pinned `v0.12.0` controller:** Verify binary checksums before granting container-socket access.
3. **Exercise `LoadBalancer` / `Gateway API` tests:** Validate routing end-to-end without manual port-forwards.
4. **Tear down cleanly & log receipts:** Destroy test clusters after runs and log `v0.12.0` test results inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `518` stars, `116` forks, and `4` open issues on `kubernetes-sigs/cloud-provider-kind` (`Apache-2.0`).
* **LB provisioning latency & proxy RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, `SECURITY_CONTACTS`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Container-socket privilege boundary:** Access to the local Docker/Podman socket grants broad host control if compromised.
* **Loopback vs. LAN binding:** Binding test load balancers on all interfaces exposes ephemeral dev services across local networks.
* **Dev-only scope:** Explicitly built for `kind` testing, never for production cluster networking.

---

## Architectural Trade-offs and Limitations

* **`cloud-provider-kind` vs. `MetalLB`:** Zero IP-pool boilerplate for ephemeral `kind` CI (`4` issues), while `MetalLB` serves bare-metal production clusters.
* **Host-side controller vs. in-cluster pod:** Keeps cluster state simple while requiring host container-runtime access.
* **External `Interop` vs. embedded runtime:** Sharbh keeps local test-cluster helpers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official SIG **`Apache-2.0`** `kind` LB (`518` stars). | Dev/CI only; never for production clusters. |
| Only `4` issues, `SECURITY.md`, `SECURITY_CONTACTS`. | Needs host container-runtime socket access. |

| Opportunities | Threats |
| :--- | :--- |
| Simplifies local `Gateway API` conformance runs. | Exposed test ports risk accidental LAN access. |
| Clean `compose.yml` & `kind.yaml` onboarding. | Hosted ephemeral clusters reduce local testing. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `cloud-provider-kind` strictly as an ephemeral dev/CI **`Interop`** target beside `kind`, `MetalLB`, and `Gateway API` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | cloud-provider-kind (`v0.12.0`) | kind | MetalLB | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (host CLI) | Go (CLI) | Go (cluster) | Pure Rust (`srx-verify`) |
| Primary focus | `kind` LoadBalancer | Local K8s clusters | Bare-metal LB | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; runs purely on existing dev laptops or CI runners.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants realistic `LoadBalancer` and `Gateway API` behavior inside CI `kind` clusters (`v0.12.0`).
* **SRE / operator:** Wants zero-flake ephemeral ingress testing without configuring `MetalLB` IP pools.
* **Developer:** Wants local Kubernetes service endpoints reachable cleanly during integration tests.
* **Switching costs and lock-in:** Zero — disposable dev/CI utility with standard Kubernetes Service specs.

---

## STRIDE Threat Model

| Category | Risk in cloud-provider-kind (`v0.12.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue container claims test LB route | Isolate CI runs in ephemeral networks |
| **Tampering** | Compromised binary misuses Docker socket | Pin `v0.12.0` checksums & run isolated |
| **Repudiation** | Missing record of CI cluster test state | Save test logs and exit codes in `srx-verify` |
| **Information Disclosure** | Wildcard port bind leaks dev service | Bind ephemeral proxies strictly to loopback |
| **Denial of Service** | Orphaned LB containers exhaust RAM | Enforce CI cleanup traps post-run |
| **Elevation of Privilege** | Untrusted repo accesses host runtime socket | Never grant host socket to agent sandboxes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Host socket exposure | Critical | Low | Full host compromise | Sandbox boundary check | Block Docker socket inside agent tasks |
| Orphaned proxy containers | Low | Medium | Local RAM/port leak | Port conflict error | Tear down `kind` cluster cleanly |
| LAN-exposed dev service | Medium | Medium | Local network leak | Host firewall check | Restrict bind address to `127.0.0.1` |
| Pre-1.0 flag mismatch | Low | Low | Broken CI test script | Startup exit error | Pin `v0.12.0` beside matching `kind` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes contributors, platform engineers, and CI teams testing `kind` clusters. |
| **Positioning & Messaging** | Markets the cloud provider for `kind` clusters (`kubernetes-sigs.github.io/cloud-provider-kind/`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`518` stars), `.goreleaser.yaml`, and Kubernetes SIGs docs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community SIG testing utility. |
| **Sales Motion & Adoption Loop** | Adopted naturally by teams testing `LoadBalancer` or `Gateway API` in `kind`. |
| **Ecosystem, Partnerships & Moats** | Official Kubernetes SIG backing, `4` open issues, `SECURITY.md`, active `2026-12-27` pushes. |
| **Retention, Expansion & Risks** | Scoped strictly to `kind` local/CI environments by design. |

### Sharbh Counter-GTM Playbook

* **Zero host-socket leaks:** Sharbh isolates agent sandboxes from local Docker/Podman sockets.
* **Clean CI `Interop`:** Record pinned `v0.12.0` digests and ephemeral test receipts inside `srx-verify` (`ADR-0008`).
* **Dev-only boundary:** Clearly distinguish local `kind` testing from production `MetalLB` clusters.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes cloud-provider-kind Effective Today

* Supplies the official SIG **`Apache-2.0`** `kind` cloud controller (`v0.12.0`, `518` stars, `116` forks, `4` issues) with `SECURITY.md`, `SECURITY_CONTACTS`, `compose.yml`, `kind.yaml`, and active `2026-12-27` commits.

### 2. How Sharbh Outperforms or Uses It

* **Scoped CI `Interop`:** Keeps `kind` load-balancer controllers strictly outside Sharbh core (`ADR-0008`).
* **Test receipts:** Records pinned `v0.12.0` digests and loopback-only binding notes inside `srx-verify`.
* **Peer alignment:** Sits beside `kind`, `MetalLB`, and `Gateway API` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing host container-runtime sockets to untrusted agent sandboxes.
* Leaving ephemeral test proxy ports bound on public LAN interfaces.
* Treating dev-only `kind` controllers as production load-balancer infrastructure.

---

## Primary Sources

* [kubernetes-sigs/cloud-provider-kind Repository (Apache-2.0)](https://github.com/kubernetes-sigs/cloud-provider-kind)
* [cloud-provider-kind Docs](https://kubernetes-sigs.github.io/cloud-provider-kind/)
* [cloud-provider-kind `v0.12.0` Release Notes](https://github.com/kubernetes-sigs/cloud-provider-kind/releases/tag/v0.12.0)
* [cloud-provider-kind `LICENSE` (Apache-2.0)](https://github.com/kubernetes-sigs/cloud-provider-kind/blob/main/LICENSE)
* [cloud-provider-kind `SECURITY.md`](https://github.com/kubernetes-sigs/cloud-provider-kind/blob/main/SECURITY.md)

---

## Cross-References

* [kind Dossier](../kind/README.md)
* [MetalLB Dossier](../metallb/README.md)
* [Kubernetes Gateway API Dossier](../gateway-api/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
