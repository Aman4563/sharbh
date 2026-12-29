# Agent Router (formerly Envoy AI Gateway)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [theagentrouter/agent-router](https://github.com/theagentrouter/agent-router) | [theagentrouter.ai](https://theagentrouter.ai/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`module github.com/envoyproxy/ai-gateway`, `go 1.27.5`, `github.com/envoyproxy/gateway v1.10.0`, `go-control-plane/envoy v1.40.1`, `github.com/modelcontextprotocol/go-sdk v1.7.0`, `go.opentelemetry.io/otel v1.47.0`, `google.golang.org/grpc v1.85.0`, `k8s.io/api v0.37.2`, `k8s.io/client-go v0.37.2`) Envoy-based AI and MCP gateway (`api/`, `cmd/`, `internal/`, `docs/`, `Dockerfile`, `MAINTAINERS.md`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Agent Router** (`theagentrouter/agent-router`, alias `envoyproxy/ai-gateway`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `theagentrouter/agent-router` | SPDX `Apache-2.0` | release `v1.3.0` | stars `2575` | pushed `2026-12-29` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `aigw` CLI, controller, and `extproc` sidecar binaries (`cmd/`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Docs hosted at `theagentrouter.ai`; no bundled web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,575` stars, `552` forks, `243` open issues, and `411` open PRs on `theagentrouter/agent-router` (`main` branch, HEAD `2d119fbc14` committed and pushed `2026-12-29`).
* **Verified releases:** Latest **`v1.3.0`** (`2026-11-18`), after `v1.3.0-rc1` (`2026-11-17`) and `v1.2.1` (`2026-11-06`).
* **Verified redirect alias:** `envoyproxy/ai-gateway` redirects to `theagentrouter/agent-router` (verified `2026-12-29`); `go.mod` keeps module path `github.com/envoyproxy/ai-gateway`.
* **Live Security Advisories (`24`, May–Nov 2026, all patched by `v1.2.1`):** `5` high, `18` medium, and `1` low across MCP proxy binding, CEL fail-open auth, session seeds, `ReferenceGrant`, and `extproc` crashes. Ships **`SECURITY.md`** and `MAINTAINERS.md`.

---

## Core Concepts and Technical Mechanisms

* **Envoy Gateway AI control plane (`github.com/envoyproxy/gateway v1.10.0`, `go-control-plane/envoy v1.40.1`):** Translates Kubernetes AI/MCP gateway CRDs (`api/`) into Envoy `extproc` filter configs.
* **Complete token-budget `QuotaPolicy` (`v1.3.0`):** Charges per-model token quotas live without restarts, accepts request-metadata limits, and supports weekly and monthly windows.
* **MCP SDK integration (`github.com/modelcontextprotocol/go-sdk v1.7.0`):** Proxies Model Context Protocol sessions, tools, and prompts behind unified auth and routing policies (`cmd/`, `internal/`).
* **Telemetry & RPC stack (`go.opentelemetry.io/otel v1.47.0`, `google.golang.org/grpc v1.85.0`):** Exports OpenTelemetry signals and drives gRPC `extproc` streams (`k8s.io/api v0.37.2`, `k8s.io/client-go v0.37.2`).
* **MCP listener bypass fix (`GHSA-mgwh-j6v5-5mf8`, `1.2.1`):** Closed high-severity `-mcpAddr :9856` binding that exposed the MCP proxy on all interfaces and bypassed the trusted-header frontend (`< 1.2.0`).
* **Fail-open CEL & session-hijack fixes (`GHSA-qcwp-vgvh-h3cm`, `GHSA-953h-535j-jg2v`, `1.2.0`):** Fixed CEL evaluation errors silently bypassing `Deny` rules and MCP session resume skipping anti-hijacking subject checks with forgeable default Helm seeds.
* **Cross-route & `container.Args` seed fixes (`GHSA-72hp-5vm2-frr7`, `GHSA-r86v-rw5r-2cpj`, `GHSA-3qgx-4x8m-wwhg`, `1.2.1`):** Fixed cross-route MCP session reuse bypassing per-tool JWT auth and removed literal MCP session seeds from `container.Args` (note `GHSA-3qgx-4x8m-wwhg` followed incomplete fix).
* **Cross-namespace `ReferenceGrant` hardening (`GHSA-xgq4-8q3r-4gr4`, `GHSA-p895-wr7h-mchv`, `GHSA-xwr3-h29g-7wqx`, `1.2.0`):** Enforced `to.name` checks, revocation reconciliation, and `BackendSecurityPolicy` secret namespace checks.
* **Crash, DoS, and token-accounting fixes (`GHSA-99m8-cq7v-gw4g`, `GHSA-29m3-89jf-3q5v`, `GHSA-w5rr-gc4v-5946`, `GHSA-43xg-mvg9-qwpq`, `GHSA-5gx6-2mh3-32v4`):** Fixed `extproc` nil 2xx and `*ToolCall.ID` crashes, unbounded OAuth metadata and MCP POST body OOMs, and duplicate JSON `stream_options` suppressing `include_usage` accounting.
* **Prompt, smuggling, and secret-log fixes (`GHSA-ph8c-hp5f-jr6w`, `GHSA-qv6v-2357-v3gm`, `GHSA-4gph-2hhr-5mwg`):** Fixed direct `prompts/get` selector bypass (`1.2.1`), `aigw run` logging literal API keys (`1.0.0`), and MCP message smuggling (`0.6.0`).
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Agent Router` strictly as an optional external Envoy AI/MCP gateway **`Interop`** target hard-gated at **`>= v1.2.1`** (prefer **`v1.3.0+`**) (`ADR-0008`).

```mermaid
flowchart LR
    Agent["Client / MCP Agent"] --> Envoy["Envoy Gateway (v1.10.0)"]
    Envoy -->|"gRPC extproc (v1.3.0+)"| AR["agent-router (QuotaPolicy + Auth)"]
    AR --> LLM["LLM / MCP Backends"]
    Sharbh["Sharbh / srx-verify (Gateway Interop)"] --> Envoy
```

---

## Release Notes and Feature Evolution

* **`v1.3.0` (`2026-11-18`, `main` `2d119fbc14`, pushed `2026-12-29`, `2,575` stars, `Apache-2.0`):** Upgraded `QuotaPolicy` into a complete token-budget system with live per-model charging without restarts, request-metadata limits, and weekly/monthly windows.
* **`v1.3.0-rc1` (`2026-11-17`):** Release candidate preparing `v1.3.0` quota controls.
* **`v1.2.1` (`2026-11-06`):** Critical security consolidation patching the final six `2026-11-06` advisories (`GHSA-mgwh-j6v5-5mf8`, `GHSA-99m8-cq7v-gw4g`, `GHSA-29m3-89jf-3q5v`, `GHSA-ph8c-hp5f-jr6w`, `GHSA-72hp-5vm2-frr7`, and `GHSA-3qgx-4x8m-wwhg`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Kubernetes CRDs (`api/`), `QuotaPolicy` and `BackendSecurityPolicy` manifests, `aigw` CLI flags (`-mcpAddr`), and Helm values documented at `theagentrouter.ai`.
* **Minimum safe version:** Hard-gate at **`>= v1.2.1`** strictly; prefer **`v1.3.0+`** for live per-model `QuotaPolicy` budgets.
* **Trust scope:** Never bind `-mcpAddr` to public interfaces (`:9856`), never pass MCP session seeds via literal `container.Args`, and enforce `ReferenceGrant` checks on every cross-namespace Secret reference.
* **Keybindings:** None; Kubernetes gateway controller, `extproc` sidecar, and `aigw` CLI.

---

## Developer Workflow Analysis

1. **Pin patched gateway:** Deploy `theagentrouter/agent-router` **`v1.3.0+`** (rejecting `< v1.2.1`) with explicit `envoyproxy/ai-gateway` alias tracking.
2. **Enforce fail-closed auth:** Configure JWT + CEL policies and verify non-default MCP session secrets are injected securely (never in `container.Args`).
3. **Set token budgets:** Apply `QuotaPolicy` with per-model limits, request-metadata keys, and weekly/monthly windows (`v1.3.0`).
4. **Archive audit receipts:** Record deployed tag, `ReferenceGrant` rules, and advisory clearance across all `24` 2026 advisories inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,575` stars, `552` forks, `243` open issues, and `411` open PRs on `theagentrouter/agent-router` (`Apache-2.0`).
* **Proxy latency overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (Envoy proxy + Go controller + `extproc` sidecar).

---

## Security Posture, CVEs, and User Pain Points

* **High advisories (`5`, all patched by `v1.2.1`):** `GHSA-mgwh-j6v5-5mf8` (`-mcpAddr :9856` frontend bypass, `1.2.1`), `GHSA-qcwp-vgvh-h3cm` (fail-open CEL `Deny` bypass, `1.2.0`), `GHSA-953h-535j-jg2v` (MCP session hijack & default Helm seed, `1.2.0`), `GHSA-43xg-mvg9-qwpq` (unbounded MCP POST body OOM, `1.0.0`), and `GHSA-5gx6-2mh3-32v4` (`*ToolCall.ID` nil crash, `1.0.0`).
* **Medium advisories (`18`, all patched by `v1.2.1`):** Includes cross-route MCP session reuse (`GHSA-72hp-5vm2-frr7`), session seed in `container.Args` (`GHSA-r86v-rw5r-2cpj` + incomplete fix `GHSA-3qgx-4x8m-wwhg`), `extproc` nil 2xx crash (`GHSA-99m8-cq7v-gw4g`), OAuth metadata OOM (`GHSA-29m3-89jf-3q5v`), duplicate JSON `stream_options` accounting bypass (`GHSA-w5rr-gc4v-5946`), three `ReferenceGrant` cross-namespace bypasses (`GHSA-xgq4-8q3r-4gr4`, `GHSA-p895-wr7h-mchv`, `GHSA-xwr3-h29g-7wqx`), `aigw run` API-key logging (`GHSA-qv6v-2357-v3gm`), and MCP message smuggling (`GHSA-4gph-2hhr-5mwg`).
* **Low advisory (`1`):** `GHSA-ph8c-hp5f-jr6w` (`promptSelector` exclusion bypass via `prompts/get`, `1.2.0` -> `1.2.1`).
* **Rapid disclosure discipline:** Publishes `SECURITY.md` and `MAINTAINERS.md` and shipped coordinated patches, yet `24` advisories in seven months and `411` open PRs highlight intense attack-surface churn.

---

## Architectural Trade-offs and Limitations

* **Rich Envoy/MCP feature set vs. security churn:** Combining Envoy `extproc`, MCP sessions, OAuth metadata, and Kubernetes `ReferenceGrant` creates a wide security surface (`24` advisories in 2026).
* **Rename drift:** Repository moved from `envoyproxy/ai-gateway` to `theagentrouter/agent-router`, while `go.mod` retains `github.com/envoyproxy/ai-gateway`.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `2,575` stars, `SECURITY.md`. | `24` 2026 advisories across `< v1.2.1`. |
| Live per-model `QuotaPolicy` (`v1.3.0`). | `411` open PRs; repo/module rename drift. |

| Opportunities | Threats |
| :--- | :--- |
| Unified LLM + MCP Gateway API control. | Incomplete security fixes (`3qgx` rerun). |
| Envoy `v1.40` + OTel `v1.47` maturity. | Exposed `-mcpAddr` or fail-open auth. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Agent Router` strictly as an optional external Envoy AI/MCP gateway **`Interop`** target hard-gated at **`>= v1.2.1`** (prefer **`v1.3.0+`**) (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Agent Router (`v1.3.0`) | OpenTelemetry Weaver (`v0.30.0`) | Istio ztunnel (`1.32.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.5`) + Envoy | Rust (`1.95.0`) | Rust (`1.90`, `edition 2024`) | Pure Rust |
| Primary role | AI & MCP Envoy gateway | OTel schema codegen/verify | L4 HBONE mTLS node proxy | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; real cost lies in operating Envoy Gateway control planes, rotating MCP session secrets, and tracking frequent security patch releases.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Unifies LLM routing, MCP tool gateways, and live per-model `QuotaPolicy` token budgets (`v1.3.0`) behind Envoy Gateway.
* **SRE / operator:** Enforces **`>= v1.2.1`** upgrades, isolates `-mcpAddr`, and validates cross-namespace `ReferenceGrant` policies continuously.
* **Developer:** Connects AI agents to governed model/MCP endpoints without embedding provider API keys inside client code.
* **Switching costs and lock-in:** Moderate — Gateway API basics stay portable, yet custom `QuotaPolicy`, `BackendSecurityPolicy`, and MCP session rules create migration friction; churn triggers include `24`-advisory churn velocity or incomplete security fixes.

---

## STRIDE Threat Model

| Category | Risk in Agent Router (`v1.3.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forgeable MCP session / `-mcpAddr` bypass | Hard-block `< v1.2.1` & rotate session seeds |
| **Tampering** | Fail-open CEL `Deny` / `stream_options` dup | Require `>= v1.2.1` & fail-closed policies |
| **Repudiation** | Suppressed `include_usage` accounting | Record `v1.2.1+` receipts in `srx-verify` |
| **Information Disclosure** | Secret logging & `container.Args` seeds | Enforce `>= v1.2.1` & env/file secret mounts |
| **Denial of Service** | `extproc` crashes / unbounded OAuth/POST | Pin `v1.3.0+` & cap body/memory limits |
| **Elevation of Privilege** | Cross-namespace `ReferenceGrant` bypass | Enforce `>= v1.2.0` grants & least-priv RBAC |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `-mcpAddr :9856` exposed (`< 1.2.0`) | High | Medium | Bypassed auth frontend | Port/version audit | Upgrade **`v1.3.0+`** & bind loopback |
| Fail-open CEL `Deny` (`<= 1.1.0`) | High | Medium | Unauthorized MCP tool call | Policy test suite | Upgrade **`v1.3.0+`** |
| Incomplete seed fix (`<= 1.2.0`) | Medium | Medium | Secret leaked in pod spec | Manifest scanner | Upgrade **`v1.3.0+`** & rotate seed |
| `extproc` crash on bad 2xx | Medium | Low | Dropped AI/MCP traffic | Sidecar restart alert | Upgrade **`v1.3.0+`** |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform teams building enterprise LLM and MCP gateways on Kubernetes Envoy. |
| **Positioning & Messaging** | Envoy Gateway control plane for AI traffic, token quotas, and MCP tool security. |
| **Distribution & Acquisition Channels** | Distributed via `theagentrouter/agent-router` (`2,575` stars), `theagentrouter.ai`, and `envoyproxy/ai-gateway` redirects. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-governed project (`MAINTAINERS.md`). |
| **Sales Motion & Adoption Loop** | Adopted naturally by teams already running Envoy Gateway on Kubernetes. |
| **Ecosystem, Partnerships & Moats** | `go-control-plane/envoy v1.40.1`, MCP Go SDK `v1.7.0`, and `QuotaPolicy` budgets. |
| **Retention, Expansion & Risks** | Heavy advisory volume (`24` in 2026) and `411` open PRs require tight patch SLAs. |

### Sharbh Counter-GTM Playbook

* **Secrets outside child processes:** Sharbh never passes secrets in `container.Args` or logs raw API keys (`GHSA-qv6v-2357-v3gm`, `GHSA-r86v-rw5r-2cpj`).
* **Hard version gate:** Block `< v1.2.1` automatically and track `envoyproxy/ai-gateway` redirect hygiene in `dossiers/sources.md` (`ADR-0008`).
* **Fail-closed by default:** Policy evaluation errors always deny in Sharbh (`GHSA-qcwp-vgvh-h3cm` lesson).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Agent Router Effective Today

* High-momentum **`Apache-2.0`** Envoy AI and MCP gateway (`2,575` stars, `552` forks, `v1.3.0`, pushed `2026-12-29`) combining `envoyproxy/gateway v1.10.0`, `modelcontextprotocol/go-sdk v1.7.0`, live per-model `QuotaPolicy` token budgets, `SECURITY.md`, and coordinated fixes across `24` 2026 advisories by `v1.2.1`.

### 2. How Sharbh Outperforms or Uses It

* **Advisory-gated `Interop`:** Hard-blocks `< v1.2.1` and expects **`v1.3.0+`** inside `srx-verify` (`ADR-0008`).
* **Native fail-closed local secrets:** Sharbh isolates secrets strictly out of child arguments and fails closed on policy errors without requiring Envoy.
* **Alias hygiene:** Tracks `envoyproxy/ai-gateway` -> `theagentrouter/agent-router` in `dossiers/sources.md`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Failing open when authorization policy evaluation throws errors (`GHSA-qcwp-vgvh-h3cm`).
* Passing cryptographic session seeds as literal process/container arguments (`GHSA-r86v-rw5r-2cpj`).
* Logging unredacted API keys or configs at `Info` log levels (`GHSA-qv6v-2357-v3gm`).

---

## Primary Sources

* [theagentrouter/agent-router Repository (Apache-2.0)](https://github.com/theagentrouter/agent-router)
* [Agent Router Official Site](https://theagentrouter.ai/)
* [Agent Router `v1.3.0` Release Notes](https://github.com/theagentrouter/agent-router/releases/tag/v1.3.0)
* [`GHSA-mgwh-j6v5-5mf8` High Advisory](https://github.com/theagentrouter/agent-router/security/advisories/GHSA-mgwh-j6v5-5mf8)
* [`GHSA-qcwp-vgvh-h3cm` High Advisory](https://github.com/theagentrouter/agent-router/security/advisories/GHSA-qcwp-vgvh-h3cm)

---

## Cross-References

* [Istio ztunnel Dossier](../ztunnel/README.md)
* [llm-d Dossier](../llm-d/README.md)
* [OpenTelemetry Weaver Dossier](../weaver/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
