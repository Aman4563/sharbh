# Grafana Tanka

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [grafana/tanka](https://github.com/grafana/tanka) | [tanka.dev](https://tanka.dev)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.27.3`, toolchain bumped to `v1.27.4` in `v0.40.2`, `Masterminds/sprig/v3 v3.3.0`, `gobwas/glob v0.2.3`, `go-clix/cli v0.2.0`, `fatih/color`) Jsonnet-based Kubernetes configuration CLI (`cmd/`, `pkg/`, `internal/`, `examples/`, `dagger/`, `docs/`, `ADOPTERS.md`, `GOVERNANCE.md`, `MAINTAINERS.md`, `SECURITY.md`, `CHANGELOG.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Grafana Tanka** (`grafana/tanka`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `grafana/tanka` | SPDX `Apache-2.0` | release `v0.40.2` | stars `2692` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `tk` CLI (`cmd/`, `pkg/`) for `tk diff`, `tk apply`, `tk show`, and `tk prune`. |
| **TUI** | None | Streaming CLI diff/apply output only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Configuration CLI; relies on external Jsonnet editor plugins. |
| **Web** | None | Docs hosted at `tanka.dev`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,692` stars, `197` forks, `35` open issues, and `30` open PRs on `grafana/tanka` (`main` branch, HEAD `a6b0188a0e` committed `2026-12-22`, pushed `2026-12-28`).
* **Verified releases:** Latest **`v0.40.2`** (`2026-11-12`), after `v0.40.1` (`2026-10-29`), `v0.40.0` (`2026-10-26`), and `v0.39.5` (`2026-10-21`).
* **Repo layout:** Includes `go.work`, `dagger/` CI definitions, `acceptance-tests/`, `ADOPTERS.md`, `GOVERNANCE.md`, and `.release-please.json`.
* **Security reporting note:** Ships **`SECURITY.md`**; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200). `v0.40.2` bumped Go toolchain directive to `v1.27.4` (`#2358`), and `v0.39.5` updated Docker Go and CA certs (`#2326`).

---

## Core Concepts and Technical Mechanisms

* **Jsonnet configuration model (`pkg/`, `internal/`):** Replaces verbose raw YAML with composable, reusable Jsonnet libraries that evaluate deterministically into Kubernetes manifests.
* **Environment diff and apply (`tk diff`, `tk apply`, `tk show`):** Computes live cluster diffs before mutating resources, reducing blind `kubectl apply` mistakes.
* **Safer garbage collection (`tk prune`, `v0.40.0`):** Skips owner-controlled and explicitly ignored resources (`#2225`) so pruning does not delete controller-managed child objects.
* **Git-backed library sharing:** Imports reusable Jsonnet packages cleanly across teams and repositories.
* **Rapid security release automation (`release-please`):** Shipped four releases in four weeks across `2026-10`–`2026-11` updating Go `1.27.4`, CA certs, and docs lockfiles (`undici`, `zod`).
* **Governance maturity:** Maintains `GOVERNANCE.md`, `ADOPTERS.md`, `MAINTAINERS.md`, and `SECURITY.md` under Grafana Labs.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Grafana Tanka` strictly as an optional external Kubernetes configuration **`Interop`** CLI (`ADR-0008`).

```mermaid
flowchart LR
    Src["Jsonnet Environments & Libs"] --> TK["tk CLI (v0.40.2)"]
    TK -->|"tk show"| YAML["Rendered K8s Manifests"]
    TK -->|"tk diff / apply / prune"| API["Kubernetes API Server"]
    Sharbh["Sharbh / srx-verify (Config Interop)"] --> TK
```

---

## Release Notes and Feature Evolution

* **`v0.40.2` (`2026-11-12`, pushed `2026-12-28`, `2,692` stars, `Apache-2.0`):** Updated the Go toolchain directive in `acceptance-tests` to `v1.27.4` for security (`#2358`).
* **`v0.40.1` (`2026-10-29`):** Bumped `undici` and `zod` in the docs lockfile (`#2346`).
* **`v0.40.0` (`2026-10-26`):** Updated `tk prune` to skip owner-controlled and explicitly ignored resources (`#2225`).
* **`v0.39.5` (`2026-10-21`):** Refreshed Docker Go runtime and CA certificates (`#2326`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Jsonnet environment directories (`environments/<name>/spec.json`, `main.jsonnet`), vendor libraries, and `tk` CLI flags.
* **Key commands:** `tk show`, `tk diff`, `tk apply`, and `tk prune` (with owner-controlled skip protection in `v0.40.0+`).
* **Security scope:** Always run `tk diff` before `tk apply` or `tk prune`, restrict cluster RBAC per environment, pin `v0.40.2` digests, and follow `SECURITY.md`.
* **Keybindings:** None; non-interactive CLI.

---

## Developer Workflow Analysis

1. **Edit Jsonnet module:** Update reusable Jsonnet library or environment configuration.
2. **Inspect rendered output:** Run `tk show` and `tk diff` against the target Kubernetes context.
3. **Apply safely:** Run `tk apply` and review owner-controlled skips during `tk prune` (`v0.40.0+`).
4. **Archive receipts:** Record `v0.40.2` digests and diff outputs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,692` stars, `197` forks, `35` open issues, and `30` open PRs on `grafana/tanka` (`Apache-2.0`).
* **Evaluation latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Go CLI process).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `grafana/tanka`.
* **Active security hygiene:** Tracks `go 1.27.3`–`1.27.4`, refreshes Docker CA certs promptly (`v0.39.5`), updates docs lockfiles (`v0.40.1`), and ships `SECURITY.md`.
* **`tk prune` blast radius:** Imperative pruning can delete live resources if environment labels or ignores are misconfigured, though `v0.40.0` mitigated owner-controlled deletions (`#2225`).
* **Jsonnet learning curve:** Teams migrating from Helm or Kustomize face steeper onboarding and smaller ecosystem chart coverage.

---

## Architectural Trade-offs and Limitations

* **Tanka (Jsonnet) vs. Helm vs. Kustomize:** Jsonnet offers typed-feeling functional composition and clean `tk diff` UX, whereas Helm dominates third-party chart distribution and Kustomize integrates directly into `kubectl`.
* **Imperative CLI vs. GitOps controller:** `tk` runs client-side or in CI; clusters wanting continuous reconciliation pair it with Argo CD or Flux plugins.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `2,692` stars, `SECURITY.md`. | Steeper Jsonnet learning curve vs. Helm. |
| Fast `v0.40.x` Go `1.27.4` & CA cert hygiene. | Imperative CLI (needs GitOps wrapper). |

| Opportunities | Threats |
| :--- | :--- |
| Safe `tk prune` skips owner objects (`v0.40.0`). | Ecosystem drift toward Helm/Kustomize/CUE. |
| Clean library reuse across large fleets. | Misconfigured prune removes live workloads. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Grafana Tanka` strictly as an optional external Kubernetes config **`Interop`** CLI gated by `tk diff` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Tanka (`v0.40.2`) | Helm | Kustomize | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.3/4`) | Go CLI | Go CLI | Pure Rust (`srx-verify`) |
| Primary role | Jsonnet K8s config | Chart packaging | Overlay patching | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams invest engineering time in Jsonnet library authorship and CI diff/apply pipelines.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Replaces sprawling copy-pasted YAML across clusters with composable Jsonnet libraries and repeatable `tk diff` reviews.
* **SRE / operator:** Safely prunes orphaned manifests with owner-controlled protection (`v0.40.0`) before rolling out observability stacks.
* **Developer:** Inspects exact rendered Kubernetes diffs locally via `tk show` and `tk diff` before opening pull requests.
* **Switching costs and lock-in:** Moderate to high — migrating large Jsonnet library estates back to Helm or Kustomize takes substantial rewrites; main churn triggers are team Jsonnet onboarding friction and GitOps tool standardization.

---

## STRIDE Threat Model

| Category | Risk in Tanka (`v0.40.2`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Wrong kubeconfig context during apply | Verify cluster context before `tk apply` |
| **Tampering** | Compromised vendored Jsonnet dependency | Pin vendor commit SHAs & `v0.40.2` digest |
| **Repudiation** | Unrecorded manual `tk apply` | Archive `tk diff` & apply logs in `srx-verify` |
| **Information Disclosure** | `tk show` prints inline Secret literals | Keep Secrets external via Vault/ExternalSecrets |
| **Denial of Service** | Broad `tk prune` deletes active objects | Upgrade to `v0.40.0+` & review prune diffs |
| **Elevation of Privilege** | Over-scoped CI kubeconfig credentials | Scope RBAC per namespace/environment |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Destructive `tk prune` | Critical | Low | Deleted workloads | Mandatory `tk diff` gate | Use `v0.40.0+` owner skip & restore from Git |
| Vendor dependency drift | Medium | Medium | Broken or altered manifests | Lockfile/CI check | Pin Jsonnet vendor commits |
| Secret printed in CI log | Medium | Low | Leaked credential | Secret scanner | Externalize Secrets & rotate tokens |
| Wrong target context | High | Low | Applied to wrong cluster | Context assertion check | Roll back via GitOps/previous revision |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform teams managing complex multi-cluster Kubernetes apps (especially Grafana/Mimir/Loki stacks). |
| **Positioning & Messaging** | Clean, concise, reusable Jsonnet alternative to YAML for Kubernetes with `tk diff`. |
| **Distribution & Acquisition Channels** | Distributed via `grafana/tanka` (`2,692` stars), Homebrew, Docker, and `tanka.dev`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); backed by Grafana Labs. |
| **Sales Motion & Adoption Loop** | Adopted heavily alongside Grafana observability stacks (`ADOPTERS.md`). |
| **Ecosystem, Partnerships & Moats** | Deep Jsonnet/Grafana integration, `GOVERNANCE.md`, and rapid security maintenance. |
| **Retention, Expansion & Risks** | Mindshare pressure from Helm, Kustomize, CUE, and Timoni. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Jsonnet config CLIs external.
* **Verified `Interop` receipts:** Pin `v0.40.2` digests and archive `tk diff` outputs inside `srx-verify` (`ADR-0008`).
* **Diff-first safety:** Gate `tk apply` and `tk prune` behind explicit context and diff checks.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Grafana Tanka Effective Today

* Offers a well-governed **`Apache-2.0`** Jsonnet Kubernetes CLI (`v0.40.2`, `2,692` stars, `197` forks) with Go `1.27.4` security updates, CA cert refreshes, owner-safe `tk prune` (`v0.40.0`), `GOVERNANCE.md`, `SECURITY.md`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps configuration CLIs strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v0.40.2` digests and diff artifacts inside `srx-verify`.
* **Peer alignment:** Sits beside `helm`, `kustomize`, and `kustomize-controller`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Allowing destructive prune operations without skipping owner-controlled objects.
* Printing plaintext Secret values inside rendered manifest diffs.
* Embedding external Jsonnet runtimes inside Sharbh's pure-Rust core.

---

## Primary Sources

* [grafana/tanka Repository (Apache-2.0)](https://github.com/grafana/tanka)
* [Grafana Tanka Documentation (`tanka.dev`)](https://tanka.dev)
* [Tanka `v0.40.2` Release Notes](https://github.com/grafana/tanka/releases/tag/v0.40.2)
* [Tanka `SECURITY.md`](https://github.com/grafana/tanka/blob/main/SECURITY.md)

---

## Cross-References

* [Helm Dossier](../helm/README.md)
* [Kustomize Dossier](../kustomize/README.md)
* [Kustomize Controller Dossier](../kustomize-controller/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
