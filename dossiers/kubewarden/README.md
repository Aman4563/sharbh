# Kubewarden

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubewarden/adm-controller](https://github.com/kubewarden/adm-controller) *(`www.kubewarden.io/component/adm-controller/`, alias `kubewarden/kubewarden-controller`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go / Rust / Wasm** CNCF Kubernetes admission-policy controller (`api/`, `charts/`, `cmd/`, `config/`, `coverage/`, `crates/`, `docs/`, `e2e/`, `examples/`, `hack/`, `internal/`, `rfc/`, `scripts/`, `updatecli/`, `Cargo.toml`, `Cargo.lock`, `deny.toml`, `rust-toolchain.toml`, `rustfmt.toml`, `go.mod`, `go.sum`, `Makefile`, `PROJECT`, `Dockerfile.controller`, `Dockerfile.audit-scanner`, `Dockerfile.rust`, `Tiltfile`, `tilt-settings.yaml.example`, `AGENTS.md`, `CODEOWNERS`, `CONTRIBUTING.md`, `RELEASE_NOTES`, `SECURITY-INSIGHTS.yml`, `renovate.json`, `codecov.yml`, `.golangci.yml`, `.taplo.toml`, `.trivyignore`, `.typos.toml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kubewarden** (`kubewarden/adm-controller`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubewarden/adm-controller` | SPDX `Apache-2.0` | release `v1.40.0` | stars `251` | pushed `2026-12-27` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runs as Kubernetes admission controllers and audit scanners deployed via `charts/`, `config/`, and `kubectl`. |
| **TUI** | None | Headless policy admission controller and YAML CRDs only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `AGENTS.md` contributor guidance in root. |
| **Web** | None | Documentation hosted at `www.kubewarden.io/component/adm-controller/` (`docs/`). |
| **Mobile** | None | Cluster admission-policy controller only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `251` stars, `57` forks, and `129` open issues on `kubewarden/adm-controller` (`main` branch).
* **Verified releases:** `v1.40.0` (`2026-12-21`), `v1.40.0-rc.1` (`2026-12-16`, pre-release), `v1.39.0` (`2026-11-16`), and `v1.39.0-rc.4` (`2026-11-12`, pre-release), pushed `2026-12-27`.
* **Verified rename alias:** Former `kubewarden/kubewarden-controller` redirects cleanly to `kubewarden/adm-controller`.
* **Security metadata note:** Root ships `SECURITY-INSIGHTS.yml` and `deny.toml` (no root `SECURITY.md` observed).

---

## Core Concepts and Technical Mechanisms

* **Hybrid Go + Rust architecture (`cmd/`, `internal/`, `crates/`, `Cargo.toml`, `go.mod`):** Pairs a Go Kubernetes operator control plane with Rust crates for fast, memory-safe policy evaluation and scanning.
* **Modular container builds (`Dockerfile.controller`, `Dockerfile.audit-scanner`, `Dockerfile.rust`):** Separates webhook admission enforcement from background compliance auditing cleanly.
* **Wasm policy engine ecosystem:** Executes sandboxed WebAssembly admission policies rather than tying policy authors exclusively to one DSL.
* **Supply-chain discipline (`deny.toml`, `Cargo.lock`, `SECURITY-INSIGHTS.yml`, `updatecli/`, `renovate.json`):** Enforces Cargo license/advisory checks alongside automated dependency updates.
* **Monthly RC-backed cadence (`v1.40.0`, `v1.39.0`):** Ships disciplined monthly minors with dedicated release candidates (`v1.40.0-rc.1`) and same-day `main` pushes (`2026-12-27`).
* **RFC & API design records (`rfc/`, `api/`, `PROJECT`, `RELEASE_NOTES`):** Documents policy API changes and release notes transparently.
* **Helm & Kustomize assets (`charts/`, `config/`, `examples/`):** Delivers installable charts and sample policy specs for cluster operators.
* **End-to-end tests (`e2e/`, `Tiltfile`, `tilt-settings.yaml.example`):** Verifies webhook and audit-scanner flows inside live test clusters.
* **Agent-aware docs (`AGENTS.md`, `CODEOWNERS`, `CONTRIBUTING.md`):** Guides human and coding-agent contributors across dual Go/Rust trees.
* **Formatting & lint checks (`.golangci.yml`, `.taplo.toml`, `.typos.toml`, `rustfmt.toml`, `.trivyignore`):** Enforces consistent Rust, Go, TOML, and spelling hygiene.
* **Why Sharbh uses it as Interop:** Sharbh embeds its own local `Cedar` and `WASI` policy engine inside `srx-policy`, and classifies **`Apache-2.0`** `Kubewarden` strictly as an optional remote Kubernetes admission-controller **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    CRDs["Policy CRDs (api/ & examples/)"] --> Ctrl["adm-controller (v1.40.0)"]
    Ctrl --> Audit["Dockerfile.audit-scanner"]
    Ctrl --> Rust["crates/ Rust / Wasm Evaluator"]
    Peers["Kyverno & OPA (Peers)"] --> CRDs
    Sharbh["Sharbh / srx-policy (Remote K8s Interop)"] --> Ctrl
```

---

## Release Notes and Feature Evolution

* **`v1.40.0` (`2026-12-21`, pushed `2026-12-27`, `251` stars, `Apache-2.0`):** Latest monthly minor after `v1.39.0` (`2026-11-16`), preceded by RC validation (`v1.40.0-rc.1`, `v1.39.0-rc.4`).
* **Sustained enterprise cadence:** Active `updatecli/` and `renovate.json` automation drives predictable monthly releases.
* **High relative issue count (`129` open issues vs. `251` stars):** Broad dual-language Go/Rust controller surface tracks ongoing enhancements and policy integration items.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `config/`, `examples/`, `Cargo.toml`, `deny.toml`, `go.mod`, and `SECURITY-INSIGHTS.yml`.
* **Security scope:** Protect webhook TLS certificates and policy-CR RBAC tightly, test new admission policies in monitor/audit mode before blocking cluster writes, verify signed Wasm policy OCI artifacts, and note the absent root `SECURITY.md` alongside `SECURITY-INSIGHTS.yml`.
* **Keybindings:** None; headless Kubernetes admission controller and audit scanner.

---

## Developer Workflow Analysis

1. **Deploy via `charts/`:** Roll out `adm-controller` `v1.40.0` and `audit-scanner` into a dedicated policy namespace.
2. **Stage in monitor mode:** Deploy sample policies from `examples/` in audit mode to check false positives first.
3. **Verify policy artifacts:** Pin signed Wasm OCI digests before enabling fail-closed admission webhooks.
4. **Archive compliance receipts:** Record pinned `v1.40.0` tags, `deny.toml` checks, and audit reports inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `251` stars, `57` forks, and `129` open issues on `kubewarden/adm-controller` (`Apache-2.0`).
* **Wasm policy evaluation latency & webhook RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY-INSIGHTS.yml`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented). Also note no root `SECURITY.md` appeared alongside `SECURITY-INSIGHTS.yml`.
* **Fail-closed webhook lockout risk:** A crashed or overly strict admission webhook can block legitimate deployments and system upgrades cluster-wide.
* **Dual-language supply chain:** Maintaining both `go.mod` and `Cargo.lock` increases CI/audit surface relative to single-language controllers.
* **Modest standalone repo stars (`251`):** Controller repo stars look smaller than unified monorepo peers like `Kyverno` because Kubewarden splits components across multiple repos.

---

## Architectural Trade-offs and Limitations

* **Sandboxed Wasm policies vs. CEL/Rego monorepo:** Allows teams to reuse Wasm policy modules across languages with strong memory isolation, whereas `Kyverno` consolidates YAML-first policy UX inside one widely starred repo.
* **Remote K8s webhook vs. local Sharbh policy:** Operates inside Kubernetes API admission loops, complementing Sharbh's in-process local `Cedar`/`WASI` policy engine (`srx-policy`).
* **External `Interop` vs. embedded runtime:** Sharbh keeps Kubernetes admission controllers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| CNCF **`Apache-2.0`** Go+Rust Wasm controller (`v1.40.0`). | No root `SECURITY.md` (ships `SECURITY-INSIGHTS.yml`). |
| Monthly RC cadence, `deny.toml`, `audit-scanner`. | Multi-repo split gives lower single-repo stars (`251`). |

| Opportunities | Threats |
| :--- | :--- |
| Strong Rust/Wasm alignment appeals to security teams. | `Kyverno` and native K8s CEL reduce extra webhook needs. |
| Active `updatecli/` and `renovate.json` hygiene. | Fail-closed webhook bugs can stall cluster upgrades. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kubewarden` as an optional remote Kubernetes Wasm-policy **`Interop`** target beside `Kyverno` while Sharbh runs `Cedar`/`WASI` locally (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Kubewarden (`v1.40.0`) | Kyverno (Peer) | Chainsaw (`v0.2.15`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go + Rust / Wasm | Go | Go (CLI) | Pure Rust (`srx-policy`) |
| Primary focus | K8s Wasm admission | K8s YAML policies | Declarative K8s E2E | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | N/A (CI CLI) | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund webhook HA, Wasm policy signing/registry, and audit-scanner storage.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security engineer:** Wants sandboxed Wasm admission policies plus continuous background scanning (`Dockerfile.audit-scanner`).
* **Platform engineer:** Wants monthly `v1.40.x` releases, `deny.toml` license hygiene, and `SECURITY-INSIGHTS.yml` transparency.
* **Developer:** Wants policy authoring flexibility in familiar languages compiled to Wasm rather than learning one custom DSL.
* **Switching costs and lock-in:** Moderate — Wasm policy concepts stay portable, while controller CRDs and monitor/enforce bindings remain Kubewarden-specific.

---

## STRIDE Threat Model

| Category | Risk in Kubewarden (`v1.40.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unsigned Wasm policy loaded in cluster | Verify signed OCI Wasm digests strictly |
| **Tampering** | Rogue webhook bypasses policy checks | Protect webhook TLS certs and CR RBAC |
| **Repudiation** | Blocked request lacks policy attribution | Log structured decision events externally |
| **Information Disclosure** | Denied request echoes secret payload | Redact sensitive fields in admission errors |
| **Denial of Service** | Webhook outage blocks cluster writes | Run HA replicas and exempt recovery namespaces |
| **Elevation of Privilege** | Broad policy-CR access disables guardrails | Restrict policy CR writes to security roles |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Fail-closed webhook deadlock | High | Low | Cluster write outage | API webhook latency alert | Exempt recovery NS and restore replicas |
| Bad policy rollout | High | Medium | Legitimate deploys blocked | Audit-scanner report | Switch policy back to monitor mode |
| Unsigned Wasm module pull | High | Low | Malicious policy logic | Cosign/digest gate | Enforce signature verification |
| `.trivyignore` stale waiver | Low | Low | Missed image CVE | Periodic scan review | Prune obsolete CVE suppressions |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Security and platform teams seeking sandboxed Wasm Kubernetes admission policies. |
| **Positioning & Messaging** | Markets Kubernetes policy management using WebAssembly (`kubewarden.io`) under CNCF. |
| **Distribution & Acquisition Channels** | Distributed via `kubewarden/adm-controller` (`251` stars), Helm `charts/`, and Rancher/SUSE. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); SUSE/Rancher ecosystems integrate enterprise support. |
| **Sales Motion & Adoption Loop** | Adopted when teams want Wasm-sandboxed policies written in general-purpose languages. |
| **Ecosystem, Partnerships & Moats** | CNCF status, Rust/Wasm engine safety, `deny.toml` discipline, and monthly cadence. |
| **Retention, Expansion & Risks** | Competes against `Kyverno`, `OPA Gatekeeper`, and built-in Kubernetes CEL policies. |

### Sharbh Counter-GTM Playbook

* **Local-first Rust/WASI policy:** Keep local ADE policy checks inside `srx-policy` (`Cedar`/`WASI`) without requiring Kubernetes.
* **Clean remote `Interop`:** Record pinned `v1.40.0` policy tags and audit receipts inside `srx-verify` (`ADR-0008`).
* **Disclosure candor:** Note the absent root `SECURITY.md` alongside `SECURITY-INSIGHTS.yml` explicitly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kubewarden Effective Today

* Offers an active CNCF **`Apache-2.0`** Go+Rust Wasm admission controller (`v1.40.0`) with monthly RC releases, `Dockerfile.audit-scanner`, `deny.toml`, and `SECURITY-INSIGHTS.yml`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves Kubernetes admission webhooks strictly out-of-process (`ADR-0008`).
* **Complementary policy stack:** Uses native Rust `Cedar`/`WASI` locally inside `srx-policy` while auditing remote `Kubewarden` clusters in `srx-verify`.
* **Peer alignment:** Sits beside `Kyverno` and `Chainsaw` dossiers in Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Loading unverified or unsigned Wasm policy artifacts into enforcement webhooks.
* Enabling fail-closed admission policies without HA replicas and recovery namespace exemptions.
* Requiring a running Kubernetes cluster to evaluate local developer policy checks.

---

## Primary Sources

* [kubewarden/adm-controller Repository (Apache-2.0)](https://github.com/kubewarden/adm-controller)
* [Kubewarden Controller Docs](https://www.kubewarden.io/component/adm-controller/)
* [Kubewarden `v1.40.0` Release Notes](https://github.com/kubewarden/adm-controller/releases/tag/v1.40.0)
* [Kubewarden `LICENSE` (Apache-2.0)](https://github.com/kubewarden/adm-controller/blob/main/LICENSE)
* [Kubewarden `SECURITY-INSIGHTS.yml`](https://github.com/kubewarden/adm-controller/blob/main/SECURITY-INSIGHTS.yml)

---

## Cross-References

* [Kyverno Dossier](../kyverno/README.md)
* [Chainsaw Dossier](../chainsaw/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
