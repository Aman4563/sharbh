# APIServer Network Proxy

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/apiserver-network-proxy](https://github.com/kubernetes-sigs/apiserver-network-proxy)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Konnectivity proxy server and agent (`cmd/`, `pkg/`, `konnectivity-client/`, `proto/`, `artifacts/`, `e2e/`, `examples/`, `hack/`, `tests/`, `vendor/`, `OWNERS`, `AGENTS.md`, `COLLABORATING.md`, `RELEASE.md`, `cloudbuild.yaml`, `.golangci.yaml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **APIServer Network Proxy** (`kubernetes-sigs/apiserver-network-proxy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/apiserver-network-proxy` | SPDX `Apache-2.0` | release `v0.37.3` | stars `461` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | Proxy server and node agent daemons (`cmd/`, `pkg/`) implementing Konnectivity egress tunneling. |
| **TUI** | None | Headless Kubernetes control-plane tunnel only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster control-plane networking; no bundled IDE extension. |
| **Web** | None | No web UI. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `461` stars, `239` forks, and `33` open issues on `kubernetes-sigs/apiserver-network-proxy` (`master` branch).
* **Verified releases:** `v0.37.3` (`2026-12-12`), `v0.37.2` (`2026-11-24`), `v0.37.1` (`2026-11-13`), and `v0.37.0` (`2026-11-02`), pushed `2026-12-28`.
* **Build, protocol & governance files:** Ships `cmd/`, `pkg/`, `konnectivity-client/`, `proto/`, `artifacts/`, `e2e/`, `examples/`, `hack/`, `tests/`, `vendor/`, `OWNERS`, `AGENTS.md`, `COLLABORATING.md`, `RELEASE.md`, `cloudbuild.yaml`, `.golangci.yaml`, and `SECURITY_CONTACTS`.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed**; GitHub exposes `securityPolicyUrl`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Konnectivity proxy server & agent (`cmd/`, `pkg/`):** Tunnels `kube-apiserver` egress connections to cluster nodes/pods over reverse gRPC or HTTP-connect channels.
* **Client library (`konnectivity-client/`):** Embeds dialer logic consumed by Kubernetes control-plane components.
* **Wire protocol schemas (`proto/`):** Defines gRPC packet framing for multiplexed proxy tunnels.
* **Deployment manifests (`artifacts/`, `examples/`):** Provides reference RBAC, TLS, and proxy server/agent manifests.
* **Verification suites (`e2e/`, `tests/`, `hack/`):** Tests tunnel stability, reconnects, and proxy routing behaviors.
* **Vendored dependency hygiene (`vendor/`):** Pins Go dependencies cleanly inside the repository tree.
* **SIG governance (`OWNERS`, `COLLABORATING.md`, `RELEASE.md`, `SECURITY_CONTACTS`):** Follows standard Kubernetes SIG API Machinery and release processes.
* **Build & lint automation (`cloudbuild.yaml`, `.golangci.yaml`, `AGENTS.md`):** Drives CI builds and contributor conventions.
* **Rapid patch cadence (`v0.37.3`, `v0.37.2`, `v0.37.1`, `v0.37.0`):** Four releases shipped inside six weeks through December `2026`.
* **Security policy surface:** Ships `SECURITY_CONTACTS` and GitHub `securityPolicyUrl`, with no root `SECURITY.md`.
* **Complements `envoy-gateway` & `istio`:** Handles control-plane-to-node egress tunneling alongside data-plane ingress and mesh proxies.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `APIServer Network Proxy` strictly as an optional control-plane tunnel **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    API["kube-apiserver"] --> Srv["konnectivity-server (v0.37.3)"]
    Agt["konnectivity-agent (Reverse gRPC)"] --> Srv
    Agt --> Node["Cluster Node and Pods"]
    Sharbh["Sharbh / srx-verify (Network Interop)"] --> Srv
```

---

## Release Notes and Feature Evolution

* **`v0.37.3` (`2026-12-12`, pushed `2026-12-28`, `461` stars, `Apache-2.0`):** Latest patch release after `v0.37.2` (`2026-11-24`), `v0.37.1` (`2026-11-13`), and `v0.37.0` (`2026-11-02`).
* **Very active pre-1.0 cadence:** Rapid December `2026` releases with pushes on `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `artifacts/`, `examples/`, `konnectivity-client/`, `proto/`, and server/agent CLI flags.
* **Security scope:** Enforce mutual TLS between `kube-apiserver`, proxy server, and agents, pin `v0.37.3` image digests, scope agent RBAC strictly, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; headless control-plane tunnel daemon.

---

## Developer Workflow Analysis

1. **Provision mTLS certificates:** Issue separate server, apiserver-client, and agent certificates.
2. **Deploy pinned release (`v0.37.3`):** Match server and agent versions to the Kubernetes minor version.
3. **Verify `logs`/`exec`/webhook flows:** Exercise API server egress paths through `e2e/` checks.
4. **Archive receipts:** Record `v0.37.3` digests and egress configs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `461` stars, `239` forks, and `33` open issues on `kubernetes-sigs/apiserver-network-proxy` (`Apache-2.0`).
* **Tunnel latency / throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go proxy server and agent).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/apiserver-network-proxy`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` with GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Critical control-plane boundary:** Bridges isolated control planes and worker networks; weak TLS or overly permissive egress allows pivot attacks.
* **Disconnect impact:** Server/agent outages break `kubectl logs`, `kubectl exec`, metrics scraping, and admission webhooks simultaneously.

---

## Architectural Trade-offs and Limitations

* **Konnectivity reverse tunnel vs. flat VPC routing:** Isolates control planes cleanly from worker subnets, adding gRPC tunnel latency and an extra critical-path component (`v0.37.3`).
* **Go proxy vs. pure Rust:** Standard Kubernetes SIG reference implementation, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps control-plane proxies out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, SIG-maintained, zero advisories. | Pre-1.0 churn (`v0.37.3`), `33` open issues. |
| Reverse-tunnel isolation, `SECURITY_CONTACTS`. | Single choke point for `logs`/`exec`/webhooks. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with hosted control planes & `istio`. | Managed clouds hide/replace Konnectivity setup. |
| Rapid releases through `2026-12-28`. | Misconfigured egress enables cross-node pivots. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `APIServer Network Proxy` strictly as an optional control-plane tunnel **`Interop`** target with strict mTLS and digest pinning (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | apiserver-network-proxy (`v0.37.3`) | envoy-gateway | istio | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Server/Agent) | Go + Envoy | Go + Envoy | Pure Rust (`srx-verify`) |
| Primary role | API egress tunnel | L7 ingress gateway | Service mesh | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams operate mTLS certificate rotation and HA server replicas.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Runs isolated Kubernetes control planes without inbound access to worker networks (`v0.37.3`).
* **SRE / operator:** Diagnoses `kubectl exec` and webhook failures across reverse-tunnel agents.
* **Developer:** Uses standard `kubectl` workflows transparently without opening inbound firewall rules.
* **Switching costs and lock-in:** Low — implements Kubernetes' standard Konnectivity egress interface.

---

## STRIDE Threat Model

| Category | Risk in apiserver-network-proxy (`v0.37.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue agent registers with server | Enforce short-lived mTLS client certificates |
| **Tampering** | Compromised tunnel alters traffic | Preserve end-to-end TLS from API server |
| **Repudiation** | Missing record of proxy version | Store `v0.37.3` digests inside `srx-verify` |
| **Information Disclosure** | Proxy exposes internal node ports | Limit permitted egress destinations/CIDRs |
| **Denial of Service** | Dropped tunnels halt `exec`/webhooks | Run HA server replicas with readiness probes |
| **Elevation of Privilege** | Over-broad agent service account | Bind minimal `konnectivity-agent` RBAC |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Tunnel cert expiry | Critical | Low | `logs`/`exec`/webhooks fail | Cert expiry alert | Rotate mTLS cert bundle cleanly |
| Server/agent skew | High | Medium | Dropped gRPC streams | Error rate alert | Align `v0.37.3` across both sides |
| Single replica outage | High | Low | Control-plane blind spot | Readiness probe | Run multi-replica HA server |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` / policy URL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud providers and platform teams operating multi-tenant or isolated Kubernetes control planes. |
| **Positioning & Messaging** | Official Kubernetes SIG Konnectivity proxy tunneling API server egress securely. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/apiserver-network-proxy` (`461` stars), `artifacts/`, and `cloudbuild.yaml`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Kubernetes SIG project. |
| **Sales Motion & Adoption Loop** | Adopted inside hosted control-plane platforms and hardened Kubernetes distributions. |
| **Ecosystem, Partnerships & Moats** | `konnectivity-client/`, `proto/`, `SECURITY_CONTACTS`, zero advisories. |
| **Retention, Expansion & Risks** | Pre-1.0 churn (`v0.37.x`) and high operational criticality on cluster egress. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave control-plane proxies external.
* **Verified tunnel `Interop`:** Record `v0.37.3` digests inside `srx-verify` (`ADR-0008`).
* **HA & mTLS baseline:** Require redundant server replicas and mutual TLS across every link.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes APIServer Network Proxy Effective Today

* Delivers the official **`Apache-2.0`** Kubernetes SIG Konnectivity implementation (`v0.37.3`, `461` stars, `239` forks, `33` issues) with `SECURITY_CONTACTS`, `konnectivity-client/`, active December `2026` releases, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go control-plane tunnels strictly out-of-process (`ADR-0008`).
* **Version receipts:** Tracks `v0.37.3` digests inside `srx-verify`.
* **Peer alignment:** Sits beside `envoy-gateway` and `istio`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Operating single-replica control-plane tunnels without HA failover.
* Allowing unauthenticated or overly broad egress across isolated worker networks.
* Embedding Go control-plane networking daemons inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/apiserver-network-proxy Repository (Apache-2.0)](https://github.com/kubernetes-sigs/apiserver-network-proxy)
* [apiserver-network-proxy `v0.37.3` Release Notes](https://github.com/kubernetes-sigs/apiserver-network-proxy/releases/tag/v0.37.3)
* [apiserver-network-proxy `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/apiserver-network-proxy/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [Envoy Gateway Dossier](../envoy-gateway/README.md)
* [Istio Dossier](../istio/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
