# Linkerd2 Proxy

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [linkerd/linkerd2-proxy](https://github.com/linkerd/linkerd2-proxy) | [linkerd.io](https://linkerd.io)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Rust** (`edition = "2021"`, `hyper 1`, `tower 0.5`, `tower-service 0.3`, `tonic 0.14`, `tonic-prost 0.14`, `tokio-rustls 0.26`, `rustls-webpki 0.103.13`, `rustls-pki-types 1.14`) ultra-light Kubernetes service-mesh sidecar proxy (`Cargo.toml`, `DCO`, `Dockerfile`, `GOVERNANCE.md`, `MAINTAINERS.md`, `docs/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Linkerd2 Proxy** (`linkerd/linkerd2-proxy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `linkerd/linkerd2-proxy` | SPDX `Apache-2.0` | release `release/v2.381.0` | stars `2157` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Mesh sidecar proxy binary built from `Cargo.toml` / `Dockerfile`, managed by Linkerd control plane. |
| **TUI** | None | No interactive terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Docs hosted at `linkerd.io`; no proxy-native console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,157` stars, `312` forks, `0` open issues, and `32` open PRs on `linkerd/linkerd2-proxy` (`main` branch, HEAD `e1dd21d09f` committed `2026-12-22`, pushed `2026-12-28`).
* **Verified releases:** Latest **`release/v2.381.0`** (`2026-12-23`), after `release/v2.380.0` (`2026-12-17`), `release/v2.379.0` (`2026-12-16`), and `release/v2.378.0` (`2026-12-11`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; ships `DCO`, `GOVERNANCE.md`, and `MAINTAINERS.md` (note **no root `SECURITY.md`** — handled via parent `linkerd/linkerd2`).
* **Companion dossiers:** Data plane for [linkerd2](../linkerd2/README.md) and peer to [ztunnel](../ztunnel/README.md).

---

## Core Concepts and Technical Mechanisms

* **Purpose-built Rust mesh micro-proxy (`Cargo.toml`, `edition = "2021"`):** Replaces general-purpose Envoy sidecars with a minimal, memory-safe Rust proxy tailored strictly for Linkerd Kubernetes traffic.
* **Composable middleware (`tower 0.5`, `tower-service 0.3`, `tower-test 0.4`):** Structures load balancing, retries, timeouts, and policy enforcement as typed async Tower service stacks.
* **Modern HTTP engine (`hyper 1`):** Handles HTTP/1.1, HTTP/2, and gRPC proxying with low latency and small memory footprint.
* **Control-plane xDS/gRPC (`tonic 0.14`, `tonic-prost 0.14`, `tonic-prost-build 0.14`):** Streams destination discovery, traffic policies, and identity configurations cleanly from Linkerd controllers.
* **Pure-Rust mTLS transport (`tokio-rustls 0.26`, `rustls-webpki 0.103.13`, `rustls-pki-types 1.14`):** Terminates automatic workload mTLS without C/C++ OpenSSL memory-safety hazards.
* **Negotiated crypto telemetry (`#4696`, `release/v2.381.0`):** Adds labels for negotiated cryptographic parameters inside `meshtls` metrics so SREs audit cipher suites live.
* **Case-insensitive SNI matching (`#4690`, `release/v2.381.0`):** Aligns `tls-route` SNI matching with RFC case-insensitive hostname semantics.
* **Weekly release cadence (`v2.378`–`v2.381`):** Ships frequent focused patches (`2026-12-11`, `12-16`, `12-17`, `12-23`) keeping dependencies current.
* **CNCF Graduated governance (`DCO`, `GOVERNANCE.md`, `MAINTAINERS.md`):** Maintains `0` open issues (tracked centrally in parent `linkerd/linkerd2`) and strict DCO sign-off.
* **Container packaging (`Dockerfile`, `docs/`):** Publishes reproducible proxy images and architecture documentation for Linkerd deployments.
* **Why Sharbh uses it as Interop:** Sharbh studies its `tower`/`hyper`/`rustls` discipline while keeping **`Apache-2.0`** `linkerd2-proxy` strictly as an optional external mesh **`Interop`** sidecar (`ADR-0008`).

```mermaid
flowchart LR
    App["Kubernetes Pod App"] --> Proxy["linkerd2-proxy (Rust v2.381.0)"]
    Proxy -->|"tokio-rustls mTLS (meshtls)"| Peer["Peer linkerd2-proxy"]
    CP["Linkerd Control Plane (tonic 0.14)"] --> Proxy
    Sharbh["Sharbh / srx-verify (Mesh Interop)"] --> CP
```

---

## Release Notes and Feature Evolution

* **`release/v2.381.0` (`2026-12-23`, `main` `e1dd21d09f`, pushed `2026-12-28`, `2,157` stars, `Apache-2.0`):** Added labels for negotiated cryptographic parameters to `meshtls` (`#4696`) and made `tls-route` SNI matching case-insensitive (`#4690`).
* **`release/v2.380.0` (`2026-12-17`), `release/v2.379.0` (`2026-12-16`), & `release/v2.378.0` (`2026-12-11`):** Rapid weekly maintenance releases across December 2026.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Pod-injected env vars, Linkerd control-plane policies delivered via `tonic 0.14` gRPC, and container flags configured by [linkerd2](../linkerd2/README.md).
* **Telemetry check:** Monitor `meshtls` labels added in `release/v2.381.0` (`#4696`) to verify active TLS cipher suites.
* **Trust scope:** Sidecars run per pod intercepting network namespaces; align proxy tags cleanly with installed `linkerd2` control-plane releases.
* **Keybindings:** None; Kubernetes sidecar proxy.

---

## Developer Workflow Analysis

1. **Match control plane:** Align `linkerd2-proxy` **`release/v2.381.0`** with your target `linkerd2` release.
2. **Inject sidecars:** Annotate Kubernetes namespaces for transparent `tokio-rustls` mTLS and `tower` policy enforcement.
3. **Verify TLS metrics:** Inspect `meshtls` negotiated crypto parameter labels (`#4696`).
4. **Archive receipts:** Record proxy image digest and `v2.381.0+` baseline inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,157` stars, `312` forks, `0` open issues, and `32` open PRs on `linkerd/linkerd2-proxy` (`Apache-2.0`).
* **Proxy p99 / throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` inside Sharbh (widely designed for lower per-pod RSS than Envoy sidecars).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories reported on `linkerd/linkerd2-proxy`.
* **Memory-safe TLS foundation:** Combines pure-Rust `hyper 1`, `tower 0.5`, `tokio-rustls 0.26`, and `rustls-webpki 0.103.13` with rapid weekly patches.
* **Parent-repo routing:** Issues and `SECURITY.md` live in parent `linkerd/linkerd2` rather than this proxy repository.
* **Sidecar operational overhead:** Per-pod injection still demands rolling restarts when upgrading proxy images across large clusters.

---

## Architectural Trade-offs and Limitations

* **Per-pod isolation vs. fleet RAM:** Dedicated sidecars avoid `ztunnel`-style shared-node blast radius, yet multiply pod container counts and restart cycles during upgrades.
* **Linkerd-only coupling:** Optimized exclusively for Linkerd control planes rather than general-purpose Envoy xDS consumers.
* **External `Interop` vs. embedded crate:** Kept strictly out-of-process from Sharbh's local-first ADE (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `2,157` stars, `0` GHSAs. | Sidecar restarts needed on upgrades. |
| Pure Rust `tower`/`hyper 1`/`rustls`. | Coupled strictly to Linkerd control plane. |

| Opportunities | Threats |
| :--- | :--- |
| Live `meshtls` crypto observability (`#4696`). | Sidecarless Ambient (`ztunnel`) competition. |
| Weekly patch cadence (`v2.381.0`). | Commercial packaging shifts in ecosystem. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `linkerd2-proxy` strictly as an optional external mesh **`Interop`** sidecar while matching its `tower`/`rustls` engineering discipline (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Linkerd2 Proxy (`v2.381.0`) | Istio ztunnel (`1.32.2`) | Apache Iggy (`server-0.10.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition 2021`) | Rust (`1.90`, `edition 2024`) | Rust (`1.95`, `io-uring`) | Pure Rust |
| Primary role | L4/L7 mesh sidecar proxy | L4 HBONE mTLS node proxy | Message streaming broker | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** source license; low CPU/memory tax relative to Envoy sidecars while maintaining pod restart upgrade workflows.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Enforces automatic mTLS and L7 HTTP/gRPC policies across Kubernetes pods with a lightweight Rust sidecar.
* **SRE / operator:** Audits live TLS crypto parameters via `meshtls` (`#4696`) and ships weekly `v2.381.0`-style patch updates.
* **Developer:** Deploys services transparently with automatic retries, timeouts, and mTLS supplied by injected sidecars.
* **Switching costs and lock-in:** Low-to-moderate — removing Linkerd injection annotations reverts pods cleanly, yet custom traffic policies and Helm charts create migration friction; churn triggers include sidecar restart fatigue or shifting toward sidecarless `ztunnel`/Cilium meshes.

---

## STRIDE Threat Model

| Category | Risk in Linkerd2 Proxy (`v2.381.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Case-sensitive SNI route mismatch | Upgrade **`v2.381.0+`** (`#4690` fix) |
| **Tampering** | Weak/unexpected cipher negotiated | Audit `meshtls` labels (`#4696`) |
| **Repudiation** | Unrecorded proxy image version | Record digests in `srx-verify` |
| **Information Disclosure** | Unencrypted pod-to-pod traffic | Enforce automatic `tokio-rustls` mTLS |
| **Denial of Service** | Misconfigured retries storm backend | Tune `tower` timeout/retry budgets |
| **Elevation of Privilege** | Outdated `linkerd2` / proxy skew | Keep sidecar aligned to parent `linkerd2` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Case-sensitive SNI routing miss (`< v2.381.0`) | Low | Medium | Failed TLS route match | TLS route error log | Upgrade **`release/v2.381.0+`** (`#4690`) |
| Unrestarted pods after upgrade | Medium | High | Mixed proxy versions | Pod image audit | Trigger rolling namespace restart |
| Retry budget misconfiguration | Medium | Medium | Amplified backend outage | Latency/5xx alert | Cap retries via policy CRs |
| Control-plane cert rotation lag | High | Low | Broken mTLS handshakes | `meshtls` metric alert | Rotate issuer cert & restart |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes teams prioritizing minimal-footprint Rust service-mesh security. |
| **Positioning & Messaging** | Ultra-light, ultra-fast, memory-safe Rust micro-proxy powering Linkerd. |
| **Distribution & Acquisition Channels** | Distributed via `linkerd/linkerd2-proxy` (`2,157` stars), `linkerd.io`, and CNCF. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); commercially supported via Buoyant. |
| **Sales Motion & Adoption Loop** | Installed seamlessly inside CNCF Graduated Linkerd control planes. |
| **Ecosystem, Partnerships & Moats** | Deep `tower`/`hyper`/`rustls` pedigree, `DCO`, and `0` open repo issues. |
| **Retention, Expansion & Risks** | Faces growing competition from sidecarless Istio Ambient (`ztunnel`) and Cilium. |

### Sharbh Counter-GTM Playbook

* **Zero sidecar injection in `srxd`:** Keep cluster mesh proxies strictly out-of-process (`ADR-0008`).
* **Adopt proven Rust idioms:** Mirror `tower 0.5`, `hyper 1`, and `rustls-webpki` hygiene inside Sharbh crates.
* **Peer alignment:** Sits beside `linkerd2` and `ztunnel`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Linkerd2 Proxy Effective Today

* Battle-tested **`Apache-2.0`** CNCF Graduated Rust sidecar (`2,157` stars, `312` forks, `release/v2.381.0`, pushed `2026-12-28`) combining `hyper 1`, `tower 0.5`, `tonic 0.14`, `tokio-rustls 0.26`, `rustls-webpki 0.103.13`, `meshtls` crypto labels (`#4696`), case-insensitive SNI (`#4690`), `DCO`, `GOVERNANCE.md`, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **External mesh `Interop`:** Keeps Kubernetes sidecar proxies strictly external to Sharbh's local-first ADE (`ADR-0008`).
* **Crypto-visibility lesson:** Encourages exporting negotiated TLS parameter telemetry inside `srx-verify` audits.
* **Peer alignment:** Complements `linkerd2` and `ztunnel`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring full pod rolling restarts to ship routine proxy security patches.
* Omitting a root `SECURITY.md` file inside core proxy repositories.
* Matching TLS SNI hostnames case-sensitively (`#4690`).

---

## Primary Sources

* [linkerd/linkerd2-proxy Repository (Apache-2.0)](https://github.com/linkerd/linkerd2-proxy)
* [Linkerd Official Website](https://linkerd.io)
* [Linkerd2 Proxy `release/v2.381.0` Release Notes](https://github.com/linkerd/linkerd2-proxy/releases/tag/release/v2.381.0)

---

## Cross-References

* [Linkerd2 Dossier](../linkerd2/README.md)
* [Istio ztunnel Dossier](../ztunnel/README.md)
* [Apache Iggy Dossier](../iggy/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
