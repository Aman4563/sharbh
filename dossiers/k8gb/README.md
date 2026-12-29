# K8GB (Kubernetes Global Balancer)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [k8gb-io/k8gb](https://github.com/k8gb-io/k8gb) | [k8gb.io](https://www.k8gb.io/latest/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.27.5`, `alecthomas/kong v1.17.0`, `miekg/dns v1.1.74`, `infobloxopen/infoblox-go-client/v2 v2.12.0`, `go-playground/validator/v10 v10.30.6`) CNCF Incubating Kubernetes Global Server Load Balancing (GSLB) operator (`main.go`, `controllers/`, `api/`, `chart/`, `deploy/`, `grafana/`, `chainsaw/`, `terratest/`, `SECURITY.md`, `SECURITY-INSIGHTS.yml`, `GOVERNANCE.md`, `cosign.pub`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **K8GB** (`k8gb-io/k8gb`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `k8gb-io/k8gb` | SPDX `Apache-2.0` | release `v1.1.0` | stars `1368` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | None | In-cluster Kubernetes GSLB operator deployed via Helm (`chart/`) or `deploy/`. |
| **TUI** | None | Headless Kubernetes GSLB controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Multi-cluster DNS/GSLB operator; no bundled IDE extension. |
| **Web** | None | Docs hosted at `k8gb.io` (`docs/`, `mkdocs.yml`); ships Grafana dashboards in `grafana/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,368` stars, `176` forks, `41` open issues, and `28` open PRs on `k8gb-io/k8gb` (`master` branch, HEAD `035224a785` committed `2026-12-26`, pushed `2026-12-28`).
* **Verified releases:** Latest **`v1.1.0`** (`2026-12-04`), after `v1.0.1` (`2026-10-16`), CNCF Incubating milestone **`v1.0.0`** (`2026-09-02`), and `v0.21.0-rc4` (`2026-08-21`).
* **Security & governance posture:** Ships **`SECURITY.md`**, `SECURITY-INSIGHTS.yml`, `GOVERNANCE.md`, `ADOPTERS.md`, `AI_POLICY.md`, `.clomonitor.yml`, `cosign.pub`, and `trivy.yaml` (plus `.trivyignore`); `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Zero-SPOF DNS-native GSLB (`controllers/`, `api/`):** Operates peer Kubernetes GSLB controllers per cluster using DNS delegation (`miekg/dns v1.1.74`) instead of a single central control plane.
* **Gateway API `ListenerSet` & Istio support (`v1.1.0`):** Resolves routes attached through a `ListenerSet` to the owning Gateway and supports Istio `VirtualService` references.
* **External DNS provider adapters:** Integrates with Infoblox (`infoblox-go-client/v2 v2.12.0`) and standard cloud DNS providers via `dns-provider-test/`.
* **Signed releases & supply chain (`cosign.pub`):** Publishes container signing keys, `SECURITY-INSIGHTS.yml`, and automated Chainsaw E2E tests (`chainsaw/`).
* **Current Go baseline:** Targets `go 1.27.5` with active multi-month release cadence (`v1.0.0` -> `v1.0.1` -> `v1.1.0`).
* **CNCF Incubating maturity (`v1.0.0`):** Reached `v1.0.0` stability in September 2026 as a CNCF Incubating project.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `K8GB` strictly as an optional external multi-cluster DNS/GSLB **`Interop`** operator (`ADR-0008`).

```mermaid
flowchart LR
    Gslb["Gslb CRD / Gateway API / Istio"] --> K8GB["k8gb Operator (v1.1.0)"]
    K8GB -->|"DNS Delegation (miekg/dns)"| EdgeDNS["CoreDNS / Infoblox / Cloud DNS"]
    K8GB -->|"Peer Cluster Health"| Peer["Remote Cluster k8gb"]
    Sharbh["Sharbh / srx-verify (Multi-Cluster Interop)"] --> K8GB
```

---

## Release Notes and Feature Evolution

* **`v1.1.0` (`2026-12-04`, pushed `2026-12-28`, `1,368` stars, `Apache-2.0`):** Added Gateway API `ListenerSet` route resolution to the owning Gateway and Istio `VirtualService` reference support.
* **`v1.0.1` (`2026-10-16`):** Patch release following `v1.0.0` with docs and maintenance updates.
* **`v1.0.0` (`2026-09-02`):** Major GA milestone marking k8gb as a **CNCF Incubating** project.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Helm chart values (`chart/`), `Gslb` CRDs (`api/`), `deploy/`, and Gateway API / Istio `VirtualService` annotations/references.
* **Key settings:** Geo-tag/cluster DNS zone delegation, failover/round-robin strategy, DNS TTL, Infoblox/cloud DNS provider credentials, and Gateway API `ListenerSet` targets.
* **Security scope:** DNS delegation credentials control public traffic routing; protect DNS provider secrets via least-privilege IAM, verify release signatures with `cosign.pub`, review `.trivyignore`, pin `v1.1.0` digests, and follow `SECURITY.md`.
* **Keybindings:** None; headless Kubernetes operator.

---

## Developer Workflow Analysis

1. **Install per cluster:** Deploy `chart/` on each participating Kubernetes region with delegated DNS zone records.
2. **Define `Gslb` policy:** Reference Ingress, Gateway API `ListenerSet`, or Istio `VirtualService` routes (`v1.1.0`).
3. **Validate failover:** Run Chainsaw E2E or controlled zone health tests across regions.
4. **Archive receipts:** Verify `cosign.pub` signatures and record `v1.1.0` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,368` stars, `176` forks, `41` open issues, and `28` open PRs on `k8gb-io/k8gb` (`Apache-2.0`, CNCF Incubating).
* **DNS failover convergence:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go operator per cluster).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `k8gb-io/k8gb`.
* **Strong CNCF hygiene:** Ships `SECURITY.md`, `SECURITY-INSIGHTS.yml`, `cosign.pub`, `GOVERNANCE.md`, `.clomonitor.yml`, `AI_POLICY.md`, and `go 1.27.5`.
* **DNS routing blast radius:** Misconfigured DNS delegation or compromised edge-DNS credentials can hijack traffic across all participating regions.
* **Ignore-list audit:** Keeps `.trivyignore`, which platform teams should periodically review against internal risk tolerance.

---

## Architectural Trade-offs and Limitations

* **DNS-based GSLB vs. anycast/cloud LB:** Zero-SPOF Kubernetes-native DNS failover works across heterogeneous clouds and on-prem, but remains bounded by client DNS resolver TTL caching.
* **Operational setup:** Requires delegated DNS subzones and peer reachability between clusters.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, CNCF Incubating, `cosign.pub`. | DNS TTL caching slows instant failover. |
| Gateway API `ListenerSet` + Istio (`v1.1.0`). | Requires DNS delegation setup per cluster. |

| Opportunities | Threats |
| :--- | :--- |
| Multi-cloud DR without vendor GSLB lock-in. | Cloud-native Route53/Traffic Mgr alternatives. |
| Mature `v1.0.0`–`v1.1.0` & `go 1.27.5`. | Misconfigured zone creds hijack traffic. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `K8GB` strictly as an optional external multi-cluster GSLB **`Interop`** operator with verified `cosign` signatures (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | k8gb (`v1.1.0`) | Submariner | Skupper | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** (CNCF) | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.5`) | Go operator | Go router | Pure Rust (`srx-verify`) |
| Primary role | Multi-cluster DNS GSLB | L3/L4 cluster mesh | App-layer interconnect | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb multi-cluster DNS hosting, Infoblox/cloud DNS API usage, and Helm ops across regions.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Automates active-active and failover DNS routing across multi-region Kubernetes clusters with zero central SPOF (`v1.1.0`).
* **SRE / operator:** Integrates Gateway API `ListenerSet` and Istio `VirtualService` routes into declarative `Gslb` health-driven failover.
* **Developer:** Deploys multi-region services using standard Kubernetes Ingress/Gateway resources without learning proprietary cloud GSLB APIs.
* **Switching costs and lock-in:** Low to moderate — standard DNS delegation and Gateway API/Ingress specs remain portable; main churn triggers are client DNS TTL latency and subzone operations overhead.

---

## STRIDE Threat Model

| Category | Risk in k8gb (`v1.1.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged DNS zone updates redirect traffic | Enable DNSSEC where supported & tight IAM |
| **Tampering** | Compromised operator image | Verify `cosign.pub` signature & `v1.1.0` digest |
| **Repudiation** | Unrecorded GSLB failover change | Log `Gslb` CRDs & DNS changes in GitOps |
| **Information Disclosure** | Zone records expose internal cluster IPs | Split-horizon DNS & restrict zone transfers |
| **Denial of Service** | Health-check storm marks region down | Tune probe intervals & TTL thresholds |
| **Elevation of Privilege** | Over-scoped DNS provider credentials | Restrict creds strictly to delegated subzone |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Stale client DNS cache | Medium | High | Delayed failover cutover | Synthetic region probes | Lower DNS TTL within rate limits |
| Wrong subzone delegation | High | Low | Unreachable global hostname | `dig` / CI smoke check | Fix parent NS delegation records |
| DNS provider API throttle | Medium | Medium | Slow record updates | Operator metrics | Back off sync interval & request quota |
| Unaudited `.trivyignore` | Low | Low | Masked container CVE | Release audit | Review & prune ignore entries |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Multi-cluster Kubernetes platform and SRE teams needing cloud-agnostic GSLB. |
| **Positioning & Messaging** | CNCF Incubating Kubernetes Global Balancer with zero SPOF control plane. |
| **Distribution & Acquisition Channels** | Distributed via `k8gb-io/k8gb` (`1,368` stars), Helm charts, and CNCF Incubating channels. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF Incubating governance. |
| **Sales Motion & Adoption Loop** | Adopted for multi-region DR and active-active Ingress/Gateway workloads. |
| **Ecosystem, Partnerships & Moats** | Infoblox, CoreDNS, Gateway API, Istio, and `SECURITY-INSIGHTS.yml` maturity. |
| **Retention, Expansion & Risks** | DNS-TTL limitations vs. anycast/cloud global load balancers. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave multi-cluster GSLB operators external.
* **Verified `Interop` receipts:** Verify `cosign.pub` signatures and pin `v1.1.0` digests inside `srx-verify` (`ADR-0008`).
* **Subzone-scoped IAM:** Restrict DNS provider credentials exclusively to delegated subzones.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes K8GB Effective Today

* Offers a mature **CNCF Incubating** **`Apache-2.0`** GSLB operator (`v1.1.0`, `1,368` stars, `176` forks) on `go 1.27.5` with Gateway API `ListenerSet` and Istio `VirtualService` support, `cosign.pub`, `SECURITY.md`, `SECURITY-INSIGHTS.yml`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps multi-cluster DNS operators strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v1.1.0` digests and signature verification inside `srx-verify`.
* **Peer alignment:** Sits beside `submariner`, `skupper`, and `karmada`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Delegating root DNS zone write credentials to a cluster operator.
* Relying on DNS failover without accounting for sticky client resolver caches.
* Skipping signature verification on multi-region traffic-routing controllers.

---

## Primary Sources

* [k8gb-io/k8gb Repository (Apache-2.0)](https://github.com/k8gb-io/k8gb)
* [K8GB Documentation (`k8gb.io`)](https://www.k8gb.io/latest/)
* [k8gb `v1.1.0` Release Notes](https://github.com/k8gb-io/k8gb/releases/tag/v1.1.0)
* [k8gb `SECURITY.md`](https://github.com/k8gb-io/k8gb/blob/master/SECURITY.md)

---

## Cross-References

* [Submariner Dossier](../submariner/README.md)
* [Skupper Dossier](../skupper/README.md)
* [Karmada Dossier](../karmada/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
