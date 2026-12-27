# HAProxy Kubernetes Ingress Controller

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [haproxytech/kubernetes-ingress](https://github.com/haproxytech/kubernetes-ingress) *(`www.haproxy.com/documentation/kubernetes/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes Ingress Controller backed by HAProxy (`main.go`, `cmd/`, `pkg/`, `crs/`, `deploy/`, `documentation/`, `examples/`, `build/`, `bin/`, `assets/`, `fs/`, `test/`, `go.mod`, `go.sum`, `Makefile`, `Makefile.ci`, `taskfile.yml`, `taskfile/`, `LICENSE`, `README.md`, `SECURITY.md`, `revive.toml`, `.aspell.yml`, `.check-commit.yml`, `.gitlab-ci.yml`, `.goreleaser.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **HAProxy Kubernetes Ingress Controller** (`haproxytech/kubernetes-ingress`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `haproxytech/kubernetes-ingress` | SPDX `Apache-2.0` | release `v3.4.4` | stars `874` | pushed `2026-12-18` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as a Kubernetes ingress controller binary (`main.go`, `cmd/`) deployed via `deploy/` and `crs/`. |
| **TUI** | None | Headless Kubernetes ingress controller only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster ingress controller; no bundled IDE extension. |
| **Web** | None | Docs hosted at `haproxy.com/documentation/kubernetes/` (`documentation/`). |
| **Mobile** | None | Cluster load-balancing controller only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `874` stars, `236` forks, and `107` open issues on `haproxytech/kubernetes-ingress` (`master` branch).
* **Verified releases:** `v3.4.4` (`2026-12-17`), `v3.2.23` (`2026-12-17`), `v3.4.3` (`2026-12-09`), `v3.2.22` (`2026-12-09`), and `v3.2.21` (`2026-12-02`), pushed `2026-12-18`.
* **Dual release lines:** Simultaneously patches `v3.4.x` (`v3.4.4`) and `v3.2.x` (`v3.2.23`) branches on identical release dates.
* **Security & build hygiene:** Root tracks `LICENSE`, `SECURITY.md`, `.goreleaser.yml`, `taskfile.yml`, `revive.toml`, `.check-commit.yml`, and `.aspell.yml`.

---

## Core Concepts and Technical Mechanisms

* **HAProxy ingress reconciliation (`main.go`, `cmd/`, `pkg/`, `fs/`):** Watches Kubernetes Ingress, Service, and custom resources to update HAProxy runtime configs cleanly.
* **Custom resource support (`crs/`, `deploy/`, `examples/`):** Bundles typed Kubernetes CRDs and reference manifests for advanced routing rules.
* **Weekly/bi-weekly patch discipline (`v3.4.4`, `v3.2.23`, `v3.4.3`, `v3.2.22`, `v3.2.21`):** Ships synchronized maintenance patches across two supported `v3.x` lines.
* **Taskfile & CI hygiene (`taskfile.yml`, `taskfile/`, `Makefile.ci`, `.gitlab-ci.yml`):** Keeps builds, lints, and release automation reproducible.
* **Lint & spellchecks (`revive.toml`, `.check-commit.yml`, `.aspell.yml`):** Enforces Go style, commit format, and documentation spelling automatically.
* **Release automation (`.goreleaser.yml`, `build/`, `bin/`):** Produces versioned controller artifacts consistently.
* **In-tree documentation (`documentation/`, `assets/`):** Keeps configuration reference aligned with controller tags.
* **Moderate open backlog (`107` open issues across `874` stars):** Manageable triage queue relative to dual-branch maintenance.
* **Security reporting (`SECURITY.md`):** Publishes standalone root vulnerability disclosure instructions.
* **Alternative to NGINX/Kong ingress:** Brings mature HAProxy performance and config semantics to Kubernetes clusters.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer laptops free of Kubernetes ingress controllers and classifies **`Apache-2.0`** `HAProxy Kubernetes Ingress Controller` strictly as a remote cluster ingress **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CR["Ingress & crs/ Manifests"] --> Ctrl["HAProxy Ingress Ctrl (v3.4.4)"]
    Ctrl --> HAP["HAProxy Runtime Engine"]
    Deploy["deploy/ & examples/"] --> Ctrl
    HAP --> Svc["Backend Kubernetes Services"]
    Sharbh["Sharbh / srx-verify (Ingress Interop)"] --> Ctrl
```

---

## Release Notes and Feature Evolution

* **`v3.4.4` & `v3.2.23` (`2026-12-17`, pushed `2026-12-18`, `874` stars, `Apache-2.0`):** Latest dual-branch patch wave following `v3.4.3` / `v3.2.22` (`2026-12-09`) and `v3.2.21` (`2026-12-02`).
* **Fast patch turnaround:** Multiple releases shipped inside December `2026` alone across two active `v3.x` branches.
* **Stable enterprise track:** `v3.2.x` LTS-style maintenance runs cleanly beside current `v3.4.x`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `crs/`, `deploy/`, `examples/`, `taskfile.yml`, `.goreleaser.yml`, and `go.mod`.
* **Security scope:** Restrict raw HAProxy snippet/config annotations so untrusted namespaces cannot inject arbitrary proxy directives, protect TLS secrets, pin `v3.4.4` or `v3.2.23` digests, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless Kubernetes ingress controller.

---

## Developer Workflow Analysis

1. **Select supported line (`v3.4.4` or `v3.2.23`):** Match CRD manifests under `crs/` with the chosen controller tag.
2. **Disable raw config snippets for tenants:** Block arbitrary annotation injection on multi-tenant clusters.
3. **Validate routing & TLS:** Test Ingress rules from `examples/` in staging before production cutover.
4. **Archive receipts:** Record pinned `v3.4.4` digests, snippet policies, and TLS checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `874` stars, `236` forks, and `107` open issues on `haproxytech/kubernetes-ingress` (`Apache-2.0`).
* **Reload latency & request RPS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Snippet injection risk:** Broadly allowed custom HAProxy configuration snippets let untrusted Ingress authors alter proxy behavior across tenants.
* **Dual-branch upgrade planning:** Moving between `v3.2.x` and `v3.4.x` requires reviewing CRD changes carefully.
* **TLS secret blast radius:** Misconfigured RBAC exposes certificates across namespaces if Ingress scoping is loose.

---

## Architectural Trade-offs and Limitations

* **HAProxy controller vs. `Kong Ingress`:** Leaner focus on pure load-balancing without Kong's heavy API-gateway plugin surface (`107` vs. `248` issues).
* **Vendor CRDs (`crs/`) vs. `Gateway API`:** Deep HAProxy tuning knobs trade off against cross-proxy manifest portability.
* **External `Interop` vs. embedded runtime:** Sharbh keeps ingress controllers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`Apache-2.0`** HAProxy ingress (`874` stars). | Raw snippet annotations risk tenant escape. |
| Dual `v3.4.4` / `v3.2.23` patches, `SECURITY.md`. | Smaller star count than largest ingress peers. |

| Opportunities | Threats |
| :--- | :--- |
| Strong replacement target after NGINX transitions. | `Envoy Gateway` & `Gateway API` shift mindshare. |
| Fast December `2026` patch cadence builds trust. | Commercial enterprise split fragments features. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `HAProxy Kubernetes Ingress Controller` as a remote cluster-ingress **`Interop`** target beside `HAProxy`, `Kong Ingress`, and `Gateway API` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | HAProxy Ingress (`v3.4.4`) | Kong Ingress (`v3.5.16`) | Gateway API | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (controller) | Go (controller) | Go (API spec) | Pure Rust (`srx-verify`) |
| Primary focus | HAProxy K8s ingress | Kong API-gateway ingress | Routing API CRDs | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund ingress pod compute, certificate rotation, and patch rollouts.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants battle-tested HAProxy load balancing managed declaratively via Kubernetes manifests (`v3.4.4`).
* **SRE / operator:** Wants rapid dual-branch patching (`v3.4.4`, `v3.2.23`) and root `SECURITY.md` disclosure docs.
* **Developer:** Wants simple Ingress routing and TLS termination without hand-editing HAProxy configs.
* **Switching costs and lock-in:** Low for standard Ingress rules, moderate when relying on HAProxy-specific annotations and `crs/`.

---

## STRIDE Threat Model

| Category | Risk in HAProxy Ingress (`v3.4.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue Ingress hijacks shared hostname | Enforce hostname ownership policies |
| **Tampering** | Raw snippet annotation alters proxy | Disable untrusted snippets on multi-tenant |
| **Repudiation** | Missing audit of config reloads | Export controller reload logs externally |
| **Information Disclosure** | Broad RBAC reads foreign TLS certs | Scope secret access and TLS refs strictly |
| **Denial of Service** | Bad annotation breaks proxy reload | Validate configs in CI & stage rollouts |
| **Elevation of Privilege** | Compromised controller alters cluster | Restrict controller SA & pin `v3.4.4` digest |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Config snippet injection | High | Low | Cross-tenant traffic hijack | Policy admission gate | Block snippet annotations & rotate creds |
| Invalid routing reload | High | Medium | Dropped ingress updates | Reload error alert | Revert Ingress manifest in Git |
| CRD/controller skew | Medium | Medium | Ignored `crs/` objects | Startup log error | Sync `crs/` with `v3.4.4` release |
| Delayed patch on `v3.2.x` | Medium | Low | Proxy CVE exposure | Image SCA scan | Upgrade to latest `v3.2.23` or `v3.4.4` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform and SRE teams standardizing on HAProxy for high-performance Kubernetes ingress. |
| **Positioning & Messaging** | Markets the HAProxy Ingress Controller for Kubernetes (`haproxytech/kubernetes-ingress`). |
| **Distribution & Acquisition Channels** | Distributed via GitHub (`874` stars), `deploy/` manifests, and HAProxy documentation. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); pairs with HAProxy Enterprise support plans. |
| **Sales Motion & Adoption Loop** | Adopted by HAProxy users and teams migrating off legacy ingress controllers. |
| **Ecosystem, Partnerships & Moats** | `874` stars, `236` forks, fast dual-branch patch cadence, `SECURITY.md`. |
| **Retention, Expansion & Risks** | Neutral `Gateway API` controllers reduce single-vendor ingress adoption. |

### Sharbh Counter-GTM Playbook

* **Zero local ingress bloat:** Keep developer laptops clean of Kubernetes ingress controllers.
* **Clean remote `Interop`:** Record pinned `v3.4.4` / `v3.2.23` digests and snippet-blocking policies in `srx-verify` (`ADR-0008`).
* **Tenant isolation first:** Treat raw proxy config snippets as privileged code requiring review.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes HAProxy Kubernetes Ingress Controller Effective Today

* Delivers a fast-patching **`Apache-2.0`** HAProxy ingress controller (`v3.4.4` / `v3.2.23`, `874` stars, `236` forks, `107` issues) with `crs/`, `deploy/`, `SECURITY.md`, and `.goreleaser.yml`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves cluster ingress controllers strictly out-of-process (`ADR-0008`).
* **Governance receipts:** Tracks pinned `v3.4.4` tags, snippet-policy bans, and TLS checks inside `srx-verify`.
* **Peer alignment:** Sits beside `HAProxy`, `Kong Ingress`, and `Gateway API` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Allowing arbitrary raw proxy snippet injection inside multi-tenant Ingress annotations.
* Running cluster ingress controllers inside local developer ADE binaries.
* Deploying unpinned ingress tags across production clusters.

---

## Primary Sources

* [haproxytech/kubernetes-ingress Repository (Apache-2.0)](https://github.com/haproxytech/kubernetes-ingress)
* [HAProxy Kubernetes Docs](https://www.haproxy.com/documentation/kubernetes/)
* [HAProxy Ingress `v3.4.4` Release Notes](https://github.com/haproxytech/kubernetes-ingress/releases/tag/v3.4.4)
* [HAProxy Ingress `LICENSE` (Apache-2.0)](https://github.com/haproxytech/kubernetes-ingress/blob/master/LICENSE)
* [HAProxy Ingress `SECURITY.md`](https://github.com/haproxytech/kubernetes-ingress/blob/master/SECURITY.md)

---

## Cross-References

* [HAProxy Dossier](../haproxy/README.md)
* [Kong Ingress Controller Dossier](../kong-ingress/README.md)
* [Kubernetes Gateway API Dossier](../gateway-api/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
