# kube-rbac-proxy

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kube-rbac-proxy/kube-rbac-proxy](https://github.com/kube-rbac-proxy/kube-rbac-proxy) *(legacy alias `brancz/kube-rbac-proxy` redirects here; Go module path remains `github.com/brancz/kube-rbac-proxy`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.27.3`, `cobra v1.10.2`, `pflag v1.0.10`, `k8s.io/apiserver`) Kubernetes RBAC-authorizing HTTP reverse proxy for a single upstream (`cmd/kube-rbac-proxy/app/options/options.go`, `pkg/authn`, `pkg/authn/identityheaders`, `examples/`, `scripts/`, `test/`, `CHANGELOG.md`, `Dockerfile`, `Makefile`, `README.md`, `RELEASE.md`, `VERSION`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **kube-rbac-proxy** (`kube-rbac-proxy/kube-rbac-proxy`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kube-rbac-proxy/kube-rbac-proxy` | SPDX `Apache-2.0` | release `v0.23.1` | stars `691` | pushed `2026-11-14` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Sidecar HTTP reverse proxy binary (`cmd/kube-rbac-proxy/app/options/options.go`) protecting one upstream endpoint. |
| **TUI** | None | Headless Kubernetes RBAC proxy only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster security sidecar; no bundled IDE extension. |
| **Web** | None | Reverse-proxies HTTP traffic only; docs and configs live in `README.md` and `examples/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `691` stars, `298` forks, and `33` open issues on `kube-rbac-proxy/kube-rbac-proxy` (`master` branch, HEAD `ea8ac09f3` committed `2026-10-28`, pushed `2026-11-14`).
* **Verified releases:** Latest **`v0.23.1`** (`2026-10-25`), after `v0.23.0` (`2026-09-24`), `v0.22.1` (`2026-07-09`), and `v0.22.0` (`2026-04-27`).
* **Notable option groups (`cmd/kube-rbac-proxy/app/options/options.go`):** `SecureServingOptions`, `ProxySecureServing`, `DelegatingAuthenticationOptions`, `DelegatingAuthorizationOptions`, `ProxyOptions` (identity headers), `LegacyOptions`, plus `--tls-curve-preferences` (numeric Go `tls.CurveID`s, added `v0.23.0`).
* **Legacy alias:** `brancz/kube-rbac-proxy` redirects to `kube-rbac-proxy/kube-rbac-proxy` (verified `2026-12-29`).
* **Security reporting note:** No root `SECURITY.md` or `SECURITY_CONTACTS` observed; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200), though `2026` release notes document rapid Go stdlib vulnerability patching (`v0.22.1`, `v0.23.1`).

---

## Core Concepts and Technical Mechanisms

* **Delegating Kubernetes authn/authz (`k8s.io/apiserver`):** Performs Kubernetes `TokenReview` authentication and `SubjectAccessReview` RBAC authorization before forwarding requests to a single upstream listener.
* **Identity header propagation (`pkg/authn/identityheaders`):** Forwards verified user/group headers to trusted local upstreams behind the sidecar.
* **Dual TLS server config (`SecureServing`, `ProxySecureServing`):** Separates proxy serving endpoints from internal serving options cleanly.
* **TLS curve pinning (`--tls-curve-preferences`, `v0.23.0`):** Restricts accepted TLS key-exchange mechanisms via numeric Go `tls.CurveID` values.
* **Aggressive Go stdlib patching (`v0.22.1`, `v0.23.1`):** `v0.23.1` updated Go to `1.27.3` fixing **12 reachable stdlib vulnerabilities** (incl. `GO-2026-6809` `crypto/x509` distrust of compromised intermediate certs and `GO-2026-6617` `net/http`).
* **Kubernetes `1.36` alignment (`v0.22.0`):** Tracks recent Kubernetes API server libraries tightly.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core authorization engine pure Rust (`cedar-policy` `Foundation`) and classifies **`Apache-2.0`** `kube-rbac-proxy` strictly as an optional external Kubernetes sidecar **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Scraper["Client / Prometheus (Bearer Token)"] --> KRP["kube-rbac-proxy (v0.23.1)"]
    KRP -->|"TokenReview / SubjectAccessReview"| K8s["Kubernetes API Server"]
    KRP -->|"Authorized + identity headers"| Up["Single Local Upstream (:metrics)"]
    Sharbh["Sharbh / srx-policy (K8s Interop)"] --> KRP
```

---

## Release Notes and Feature Evolution

* **`v0.23.1` (`2026-10-25`, pushed `2026-11-14`, `691` stars, `Apache-2.0`):** Updated Go to `1.27.3` fixing **12 reachable stdlib vulnerabilities**, including `GO-2026-6809` (`crypto/x509` distrust of compromised intermediate certificates) and `GO-2026-6617` (`net/http`).
* **`v0.23.0` (`2026-09-24`):** Added `--tls-curve-preferences` to restrict accepted TLS key-exchange curves using numeric Go `tls.CurveID` values.
* **`v0.22.1` (`2026-07-09`):** Updated Go to `1.26.5` fixing **10 reachable stdlib vulnerabilities**, including `GO-2026-4980`/`GO-2026-4982` (`html/template` XSS) and `GO-2026-4976` (`ReverseProxy` query forwarding).
* **`v0.22.0` (`2026-04-27`):** Updated Kubernetes dependencies to `1.36` and Go to `1.26.2`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags from `ProxyRunOptions` plus YAML authorization configs illustrated under `examples/`.
* **Key capabilities:** `SecureServing`, `DelegatingAuthentication`, `DelegatingAuthorization`, `identityheaders`, and `--tls-curve-preferences`.
* **Security scope:** Run `v0.23.1+` to include `go 1.27.3` fixes for 12 reachable stdlib vulnerabilities, bind the upstream strictly to `127.0.0.1` inside the pod so callers cannot bypass RBAC, pin `--tls-curve-preferences` where policy requires, and note **no root `SECURITY.md` or `SECURITY_CONTACTS` observed**.
* **Keybindings:** None; headless Kubernetes sidecar proxy.

---

## Developer Workflow Analysis

1. **Bind upstream locally:** Listen on `127.0.0.1` inside the pod so external traffic must traverse `kube-rbac-proxy`.
2. **Write `SubjectAccessReview` policy:** Map authorized Kubernetes RBAC verbs/resources for scrapers or clients.
3. **Pin `v0.23.1+` & TLS curves:** Enable explicit `--tls-curve-preferences` and track Go stdlib patch releases promptly.
4. **Archive receipts:** Store `v0.23.1` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `691` stars, `298` forks, and `33` open issues on `kube-rbac-proxy/kube-rbac-proxy` (`Apache-2.0`).
* **Authn/authz proxy latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-pod Go sidecar container).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories under the repository's GitHub Security Advisories tab.
* **Rapid Go stdlib vulnerability patching:** `v0.23.1` fixes 12 reachable stdlib vulnerabilities (`GO-2026-6809`, `GO-2026-6617`, others); `v0.22.1` fixed 10 reachable stdlib vulnerabilities (`GO-2026-4980`, `GO-2026-4982`, `GO-2026-4976`, others).
* **Security contact layout:** No root `SECURITY.md` or `SECURITY_CONTACTS` observed in the repository root.
* **Sidecar bypass risk:** Misconfigured upstream listeners bound on `0.0.0.0` allow network callers to bypass `kube-rbac-proxy` RBAC checks.

---

## Architectural Trade-offs and Limitations

* **`kube-rbac-proxy` vs. Kubernetes API-server proxy / Gateway:** Lightweight single-upstream sidecar for operator metrics (`kube-state-metrics`, controllers), but adds one sidecar container per pod and extra API-server `TokenReview`/`SubjectAccessReview` load.
* **Go sidecar vs. pure-Rust `cedar-policy`:** Kept strictly external for Kubernetes RBAC sidecar compatibility (`ADR-0008`).
* **Single upstream scope:** Protects one upstream listener only, not general multi-route ingress traffic.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, Go `1.27.3`, strong stdlib patching. | No root `SECURITY.md` or `SECURITY_CONTACTS`. |
| Kubernetes `1.36` deps & `--tls-curve-preferences`. | Single-upstream sidecar adds API-server load. |

| Opportunities | Threats |
| :--- | :--- |
| Hardens Prometheus metrics endpoints on clusters. | Stale pre-`v0.23.1` images carry 12+ Go CVEs. |
| Broad operator ecosystem (`kubebuilder` era) use. | Upstream bound to `0.0.0.0` bypasses RBAC. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `kube-rbac-proxy` strictly as an optional external Kubernetes RBAC sidecar **`Interop`** target pinned at `v0.23.1+` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | kube-rbac-proxy (`v0.23.1`) | PushProx (`v0.2.0`) | nginx-exporter (`v1.5.5`) | Sharbh Core (`srx-policy`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core (`cedar-policy` `Foundation`) |
| Implementation lang | Go (Sidecar Proxy) | Go (NAT Proxy) | Go (Exporter) | Pure Rust |
| Primary role | K8s RBAC HTTP proxy | NAT scrape traversal | NGINX/Plus metrics | Local policy engine |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb per-pod sidecar memory, Kubernetes API-server auth traffic, and frequent Go CVE patch rollouts.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Kubernetes operator maintainer:** Protects controller `/metrics` endpoints behind Kubernetes `TokenReview` and `SubjectAccessReview` (`v0.23.1`).
* **Cluster security engineer:** Restricts TLS curves (`--tls-curve-preferences`) and keeps Go stdlib CVEs patched.
* **Switching costs and lock-in:** Low — standard HTTP sidecar replaceable by Kubernetes Gateway/mesh authz or built-in `controller-runtime` `WithAuthenticationAndAuthorization`.

---

## STRIDE Threat Model

| Category | Risk in kube-rbac-proxy (`v0.23.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged bearer token or bypassed header | Delegate `TokenReview` & bind upstream to `127.0.0.1` |
| **Tampering** | Compromised TLS intermediate cert / weak curve | Run `v0.23.1+` (`GO-2026-6809`) & `--tls-curve-preferences` |
| **Repudiation** | Unrecorded sidecar patch version | Record `v0.23.1` digests inside `srx-verify` |
| **Information Disclosure** | Direct scrape to unauthenticated upstream | Enforce NetworkPolicy + loopback upstream bind |
| **Denial of Service** | Excess `TokenReview` calls overload API server | Configure auth cache TTLs & scrape intervals |
| **Elevation of Privilege** | Overbroad `SubjectAccessReview` ClusterRole | Grant narrow read-only `/metrics` RBAC rules |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched pre-`v0.23.1` image | High | Medium | 12+ reachable Go stdlib CVEs | Trivy / digest audit | Upgrade to `v0.23.1+` |
| Upstream bound on `0.0.0.0` | High | Medium | Complete RBAC bypass | Pod manifest review | Bind upstream to `127.0.0.1` |
| API-server auth latency | Medium | Low | Scrape timeouts | API-server audit metrics | Tune auth cache TTL |
| Missing `SECURITY.md` | Low | Low | Slower vuln reporting | Policy audit | Track upstream GitHub releases |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform engineers and operator authors securing `/metrics` and sidecar endpoints. |
| **Positioning & Messaging** | Minimal Kubernetes RBAC-authorizing HTTP reverse proxy for a single upstream. |
| **Distribution & Acquisition Channels** | Distributed via `kube-rbac-proxy/kube-rbac-proxy` (`691` stars) and operator manifests. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-maintained. |
| **Sales Motion & Adoption Loop** | Adopted across `prometheus-operator`, `kube-state-metrics`, and operator sidecar patterns. |
| **Ecosystem, Partnerships & Moats** | Direct `k8s.io/apiserver` reuse and rapid Go stdlib CVE patch cadence. |
| **Retention, Expansion & Risks** | Gradually superseded by built-in `controller-runtime` authn/authz filters and service meshes. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust (`cedar-policy` `Foundation`) and leave K8s sidecars external.
* **Verified security `Interop`:** Record `v0.23.1` digests and Go `1.27.3` CVE patch verification inside `srx-verify` (`ADR-0008`).
* **Fail-closed bindings:** Require loopback upstream binding whenever reviewing sidecar manifests.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes kube-rbac-proxy Effective Today

* Provides a focused **`Apache-2.0`** Kubernetes RBAC proxy (`v0.23.1`, `691` stars, `298` forks) with Kubernetes `1.36` deps, `--tls-curve-preferences`, and rapid Go stdlib CVE patching (`12` reachable fixes in `v0.23.1`).

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Kubernetes RBAC sidecars strictly out-of-process (`ADR-0008`).
* **First-party policy core:** Uses pure-Rust `cedar-policy` (`Foundation`) inside `srx-policy` with zero per-pod Go sidecar overhead.
* **Peer alignment:** Sits beside `controller-runtime`, `kube-state-metrics`, and `pushprox`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on sidecar-only RBAC where an accidentally exposed `0.0.0.0` upstream bypasses policy.
* Shipping security proxies without a root `SECURITY.md` or `SECURITY_CONTACTS` file.
* Embedding Go reverse-proxy sidecars inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kube-rbac-proxy/kube-rbac-proxy Repository (Apache-2.0)](https://github.com/kube-rbac-proxy/kube-rbac-proxy)
* [kube-rbac-proxy `v0.23.1` Release Notes](https://github.com/kube-rbac-proxy/kube-rbac-proxy/releases/tag/v0.23.1)
* [kube-rbac-proxy `v0.23.0` Release Notes](https://github.com/kube-rbac-proxy/kube-rbac-proxy/releases/tag/v0.23.0)
* [kube-rbac-proxy `v0.22.1` Release Notes](https://github.com/kube-rbac-proxy/kube-rbac-proxy/releases/tag/v0.22.1)

---

## Cross-References

* [controller-runtime Dossier](../controller-runtime/README.md)
* [kube-state-metrics Dossier](../kube-state-metrics/README.md)
* [PushProx Dossier](../pushprox/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
