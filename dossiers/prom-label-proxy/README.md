# prom-label-proxy

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus-community/prom-label-proxy](https://github.com/prometheus-community/prom-label-proxy)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.26.10`) multi-tenant PromQL label-injection HTTP proxy (`main.go`, `injectproxy/`, `examples/`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md`, `Dockerfile`, `MAINTAINERS.md`, `Makefile`, `Makefile.common`, `OWNERS`, `README.md`, `SECURITY.md`, `VERSION`, `dependabot.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **prom-label-proxy** (`prometheus-community/prom-label-proxy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus-community/prom-label-proxy` | SPDX `Apache-2.0` | release `v0.16.2` | stars `360` | pushed `2026-12-23` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Reverse-proxy binary (`main.go`) rewriting PromQL queries to enforce tenant label matchers. |
| **TUI** | None | Headless multi-tenant Prometheus proxy only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability security proxy; no bundled IDE extension. |
| **Web** | None | Proxies Prometheus HTTP API routes and exposes internal self-metrics; examples live in `examples/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `360` stars, `131` forks, and `17` open issues on `prometheus-community/prom-label-proxy` (`main` branch, HEAD `45be6bcb5` committed `2026-12-23`).
* **Verified releases:** Latest **`v0.16.2`** (`2026-11-04`), after CI publish retries `v0.16.1` (`2026-11-04`) and feature release `v0.16.0` (`2026-11-04`), plus `v0.15.1` (`2026-09-16`).
* **CLI flags (`main.go`):** `-insecure-listen-address`, `-internal-listen-address`, `-upstream`, `-upstream-ca-cert`, `-upstream-client-cert`, `-upstream-client-key`, `-upstream-server-name`, `-query-param`, `-header-name`, `-label`, `-label-value`, `-query-param-only` (`v0.16.0`), `-enable-label-apis`, `-unsafe-passthrough-paths`, `-insecure-skip-verify`, `-error-on-replace`, `-regex-match`, `-http-timeout` (`v0.15.1`), `-rewrite-host-header`.
* **Security reporting note:** Ships root **`SECURITY.md`**, `MAINTAINERS.md`, and `OWNERS`; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **AST-based PromQL label injection (`injectproxy/`):** Parses incoming PromQL expressions and injects a mandatory tenant label matcher before forwarding queries upstream to Prometheus, Thanos, or Cortex.
* **Tenant extraction modes (`-query-param`, `-header-name`, `-label-value`):** Extracts tenant identity from URL query params, trusted headers, or fixed values (mutually exclusive).
* **Anti-smuggling hardening (`-query-param-only`, `v0.16.0`):** Extracts tenant labels strictly from URL query strings and rejects non-empty POST form values for that parameter, closing bypasses when paired with authorization proxies such as `kube-rbac-proxy` that SAR-check URL query strings only.
* **Upstream mTLS & timeout controls:** Supports `-upstream-ca-cert`, `-upstream-client-cert`, `-upstream-client-key`, `-upstream-server-name`, and `-http-timeout` (`v0.15.1` PR `#419`).
* **Dangerous passthrough guardrails:** Explicitly names `-unsafe-passthrough-paths` and `-insecure-skip-verify` to make risky exemptions visible.
* **Internal telemetry isolation:** Separates `-internal-listen-address` self-metrics from `-insecure-listen-address` tenant traffic.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core policy engine pure Rust (`cedar-policy` `Foundation`) and classifies **`Apache-2.0`** `prom-label-proxy` strictly as an optional external multi-tenant Prometheus **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Tenant["Tenant / kube-rbac-proxy"] --> PLP["prom-label-proxy (v0.16.2)"]
    PLP -->|"-query-param-only / AST rewrite"| Up["Prometheus / Thanos / Cortex"]
    PLP --> Int["-internal-listen-address (/metrics)"]
    Sharbh["Sharbh / srx-policy (Observability Interop)"] --> PLP
```

---

## Release Notes and Feature Evolution

* **`v0.16.2` (`2026-11-04`, pushed `2026-12-23`, `360` stars, `Apache-2.0`):** Maintenance release recovering container image publishing after `v0.16.1` and `v0.16.0` CI publish failures.
* **`v0.16.0` (`2026-11-04`):** Added `-query-param-only` to extract the tenant label solely from URL query strings and reject non-empty POST form values.
* **`v0.15.1` (`2026-09-16`):** Added `-http-timeout` (`#419`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags on `main.go` plus deployment examples under `examples/`.
* **Key flags:** `-insecure-listen-address`, `-internal-listen-address`, `-upstream`, `-label`, `-query-param-only`, `-header-name`, `-http-timeout`, `-enable-label-apis`, `-error-on-replace`, `-unsafe-passthrough-paths`.
* **Security scope:** Enable `-query-param-only` (`v0.16.0+`) whenever pairing with `kube-rbac-proxy` or query-based auth proxies, avoid `-unsafe-passthrough-paths` and `-insecure-skip-verify`, terminate TLS externally in front of `-insecure-listen-address`, pin `v0.16.2` digests, and follow root **`SECURITY.md`**.
* **Keybindings:** None; headless Prometheus HTTP proxy.

---

## Developer Workflow Analysis

1. **Front with auth proxy:** Place `kube-rbac-proxy` (`v0.23.1+`) or an equivalent authz gateway in front of `-insecure-listen-address`.
2. **Enable `-query-param-only` (`v0.16.0+`):** Prevent POST body tenant-parameter smuggling when upstream auth checks URL query strings only.
3. **Configure upstream mTLS & timeout:** Set `-upstream-ca-cert`, client certs, and `-http-timeout` (`v0.15.1`).
4. **Archive receipts:** Record `v0.16.2` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `360` stars, `131` forks, and `17` open issues on `prometheus-community/prom-label-proxy` (`Apache-2.0`).
* **AST rewrite latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (Go HTTP proxy binary).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `prometheus-community/prom-label-proxy`.
* **Security governance:** Ships root `SECURITY.md`, `MAINTAINERS.md`, and `OWNERS`.
* **POST form tenant smuggling (`v0.16.0`):** Older releases could read tenant labels from POST form bodies even when auth proxies only validated URL query strings — fixed optically by opting into `-query-param-only`.
* **Unsafe passthrough & missing TLS listener:** Exposes `-insecure-listen-address` expecting external TLS/auth termination, and misusing `-unsafe-passthrough-paths` bypasses tenant isolation.

---

## Architectural Trade-offs and Limitations

* **Lightweight label proxy vs. full multi-tenant TSDB (Mimir/Thanos):** Adds simple namespace isolation onto existing single-tenant Prometheus without migrating storage, while lacking deep per-tenant ingestion quotas or native authn.
* **AST rewriting vs. native tenancy:** Must track new PromQL syntax flags (`-promql-*`) tightly to avoid parsing drift.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, root `SECURITY.md`, zero advisories. | No built-in TLS/authn (`-insecure-listen-address`). |
| `-query-param-only` (`v0.16.0`) & mTLS upstream. | `-unsafe-passthrough-paths` bypasses isolation. |

| Opportunities | Threats |
| :--- | :--- |
| Cleanly pairs with `kube-rbac-proxy` (`v0.23.1`). | Pre-`v0.16.0` POST form smuggling when mispaired. |
| Retrofits tenancy onto existing Prometheus clusters. | CI publish failures (`v0.16.0`/`v0.16.1`) need digest checks. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `prom-label-proxy` strictly as an optional external multi-tenant Prometheus **`Interop`** target with `-query-param-only` enabled (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | prom-label-proxy (`v0.16.2`) | kube-rbac-proxy (`v0.23.1`) | mimir | Sharbh Core (`srx-policy`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | AGPL-3.0 (external) | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Disqualified`** / study | Core (`cedar-policy` `Foundation`) |
| Implementation lang | Go (PromQL Proxy) | Go (RBAC Proxy) | Go (Distributed TSDB) | Pure Rust |
| Primary role | PromQL label enforcement | K8s RBAC HTTP proxy | Multi-tenant metrics DB | Local policy engine |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams run an extra proxy pair (`kube-rbac-proxy` + `prom-label-proxy`) and track PromQL flag compatibility.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Enforces namespace or tenant isolation on shared Prometheus, Thanos, or Cortex query APIs (`v0.16.2`).
* **SRE / operator:** Pairs `-query-param-only` with `kube-rbac-proxy` and tunes `-http-timeout` without exposing raw TSDB endpoints.
* **Developer:** Queries tenant-scoped metrics safely through a standard Prometheus HTTP API.
* **Switching costs and lock-in:** Low — standard Prometheus HTTP API keeps migration friction low; main churn triggers are growing multi-tenant ingestion needs or PromQL parser mismatches.

---

## STRIDE Threat Model

| Category | Risk in prom-label-proxy (`v0.16.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged tenant header or POST form smuggling | Enable `-query-param-only` behind `kube-rbac-proxy` |
| **Tampering** | PromQL AST bypass via new syntax flags | Keep `v0.16.2+` aligned with upstream Prometheus |
| **Repudiation** | Unrecorded proxy image after CI retries | Pin `v0.16.2` digests inside `srx-verify` |
| **Information Disclosure** | Cross-tenant reads via `-unsafe-passthrough-paths` | Forbid unsafe passthrough & isolate internal port |
| **Denial of Service** | Expensive multi-tenant PromQL queries | Set `-http-timeout` (`v0.15.1`) & upstream limits |
| **Elevation of Privilege** | Direct access bypassing auth proxy | Bind `-insecure-listen-address` to loopback only |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| POST form tenant smuggling | High | Medium | Cross-tenant metric read | Config policy check | Upgrade to `v0.16.2+` & enable `-query-param-only` |
| Missing CI image (`v0.16.0`/`1`) | Low | Low | Pull error during deploy | CI rollout check | Pin `v0.16.2+` |
| Slow upstream query hang | Medium | Medium | Proxy worker exhaustion | Internal `/metrics` latency | Set `-http-timeout` |
| Unsafe passthrough path | High | Low | Unfiltered PromQL access | Manifest review | Remove `-unsafe-passthrough-paths` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform engineers adding namespace tenancy to shared Prometheus/Thanos stacks. |
| **Positioning & Messaging** | Minimal `prometheus-community` proxy enforcing mandatory tenant label matchers in PromQL. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus-community/prom-label-proxy` (`360` stars) and containers. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-maintained under `prometheus-community`. |
| **Sales Motion & Adoption Loop** | Adopted directly alongside `kube-rbac-proxy` in OpenShift/Kubernetes monitoring stacks. |
| **Ecosystem, Partnerships & Moats** | Official `prometheus-community` stewardship, AST-level PromQL rewriting, root `SECURITY.md`. |
| **Retention, Expansion & Risks** | Teams requiring full tenant isolation at ingest eventually migrate to distributed TSDBs. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust (`cedar-policy` `Foundation`) and leave PromQL proxies external.
* **Verified tenancy `Interop`:** Record `v0.16.2` digests and `-query-param-only` policy inside `srx-verify` (`ADR-0008`).
* **Anti-smuggling baseline:** Reject query-param proxy configs paired with auth proxies that omit `-query-param-only`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes prom-label-proxy Effective Today

* Provides a crisp **`Apache-2.0`** PromQL tenancy proxy (`v0.16.2`, `360` stars, `131` forks) with root `SECURITY.md`, `-query-param-only` anti-smuggling (`v0.16.0`), `-http-timeout`, upstream mTLS, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps multi-tenant Prometheus proxies strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Stores `v0.16.2` digests and flag checks inside `srx-verify`.
* **Peer alignment:** Sits beside `kube-rbac-proxy`, `thanos`, and `cortex`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Accepting unauthenticated tenant parameters via POST form bodies when auth only inspects query strings.
* Offering `-unsafe-passthrough-paths` exemptions that silently weaken tenant isolation.
* Embedding Go PromQL-rewriting proxies inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus-community/prom-label-proxy Repository (Apache-2.0)](https://github.com/prometheus-community/prom-label-proxy)
* [prom-label-proxy `v0.16.2` Release Notes](https://github.com/prometheus-community/prom-label-proxy/releases/tag/v0.16.2)
* [prom-label-proxy `v0.16.0` Release Notes](https://github.com/prometheus-community/prom-label-proxy/releases/tag/v0.16.0)
* [prom-label-proxy `SECURITY.md`](https://github.com/prometheus-community/prom-label-proxy/blob/main/SECURITY.md)

---

## Cross-References

* [kube-rbac-proxy Dossier](../kube-rbac-proxy/README.md)
* [Thanos Dossier](../thanos/README.md)
* [Cortex Dossier](../cortex/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
