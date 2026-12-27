# OPA Gatekeeper

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [open-policy-agent/gatekeeper](https://github.com/open-policy-agent/gatekeeper) *(`open-policy-agent.github.io/gatekeeper/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go / Rego** CNCF Kubernetes policy admission controller (`main.go`, `main_test.go`, `apis/`, `build/`, `charts/`, `cmd/`, `config/`, `demo/`, `deploy/`, `deprecated/`, `docs/`, `example/`, `hack/`, `library/`, `manifest_staging/`, `pkg/`, `test/`, `third_party/`, `website/`, `Dockerfile`, `crd.Dockerfile`, `gator.Dockerfile`, `Tiltfile`, `go.mod`, `go.sum`, `Makefile`, `PROJECT`, `AGENTS.md`, `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `NOTICE`, `README.md`, `SECURITY.md`, `SECURITY_AUDIT.pdf`, `cliff.toml`, `helm_migrate.sh`, `.custom-gcl.yml`, `.golangci-kube-api-linter.yaml`, `.golangci.yaml`, `.trivyignore`, `_typos.toml`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OPA Gatekeeper** (`open-policy-agent/gatekeeper`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-policy-agent/gatekeeper` | SPDX `Apache-2.0` | release `v3.24.0` | stars `4,317` | pushed `2026-12-23` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `gator` policy-testing CLI (`gator.Dockerfile`, `cmd/`) alongside `charts/` and `deploy/` manifests. |
| **TUI** | None | Headless admission controller, CLI linter, and YAML CRDs only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | Partial | Ships `AGENTS.md` contributor guidance in root. |
| **Web** | None | Documentation hosted at `open-policy-agent.github.io/gatekeeper/` (`website/`, `docs/`). |
| **Mobile** | None | Cluster admission-policy controller only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `4,317` stars, `910` forks, and `158` open issues on `open-policy-agent/gatekeeper` (`master` branch).
* **Verified releases:** `v3.24.0` (`2026-12-09`), `v3.24.0-rc.0` (`2026-11-21`, pre-release), `v3.23.1` (`2026-08-27`), `v3.24.0-beta.0` (`2026-07-13`, pre-release), and `v3.23.0` (`2026-07-09`), pushed `2026-12-23`.
* **Security audit artifact:** Root publishes `SECURITY.md`, `SECURITY_AUDIT.pdf`, `NOTICE`, and `.trivyignore`.
* **Modular container builds:** Separates `Dockerfile`, `crd.Dockerfile`, and `gator.Dockerfile`.

---

## Core Concepts and Technical Mechanisms

* **Validating & mutating admission controller (`main.go`, `apis/`, `pkg/`):** Evaluates Kubernetes API requests against reusable constraint templates and policies via OPA.
* **Offline testing CLI (`gator.Dockerfile`, `cmd/`):** Lets engineers verify policies against manifests in CI before hitting live clusters.
* **Template library (`library/`, `example/`, `demo/`):** Ships curated starter policies for pod security, labels, registries, and resource bounds.
* **Staging & Helm packaging (`charts/`, `config/`, `deploy/`, `manifest_staging/`):** Manages CRD upgrades and chart installations safely via `crd.Dockerfile` and `helm_migrate.sh`.
* **Independent security audit (`SECURITY.md`, `SECURITY_AUDIT.pdf`, `NOTICE`):** Publishes formal third-party audit documentation directly in the repository.
* **Strong quarterly cadence (`v3.24.0`, `v3.23.1`, `v3.23.0`):** Uses beta and RC stages (`v3.24.0-beta.0`, `v3.24.0-rc.0`) before stable minors.
* **Release automation (`cliff.toml`, `build/`, `hack/`):** Standardizes changelogs and container builds across releases.
* **Kubernetes API lint checks (`.golangci-kube-api-linter.yaml`, `.golangci.yaml`, `_typos.toml`, `.custom-gcl.yml`):** Guards CRD schema stability and Go style cleanly.
* **Contributor guidance (`AGENTS.md`, `Tiltfile`, `PROJECT`, `test/`):** Supports human and agent contributors testing live admission webhooks.
* **Moderate backlog (`158` open issues, `910` forks):** Steady, mature CNCF stewardship inside `open-policy-agent/`.
* **Why Sharbh uses it as Interop:** Sharbh runs local `Cedar` and `WASI` policy checks inside `srx-policy` with zero Kubernetes dependency, and classifies **`Apache-2.0`** `OPA Gatekeeper` strictly as an optional remote Kubernetes admission **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Lib["library/ & ConstraintTemplates"] --> GK["OPA Gatekeeper (v3.24.0)"]
    Gator["gator CLI (CI Dry-Run)"] --> Lib
    GK --> API["Kubernetes Admission Webhooks"]
    Peers["Kyverno & Kubewarden (Peers)"] --> API
    Sharbh["Sharbh / srx-policy (Remote K8s Interop)"] --> GK
```

---

## Release Notes and Feature Evolution

* **`v3.24.0` (`2026-12-09`, pushed `2026-12-23`, `4,317` stars, `Apache-2.0`):** Latest minor release backed by `v3.24.0-rc.0` (`2026-11-21`) and `v3.23.1` (`2026-08-27`).
* **Predictable RC-gated minors:** Beta and RC milestones give regulated cluster teams ample soak time before production upgrades.
* **Healthy CNCF adoption (`4,317` stars, `910` forks, `158` issues):** Broad enterprise install base across multi-cluster fleets.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `charts/`, `deploy/`, `config/`, `manifest_staging/`, `library/`, `helm_migrate.sh`, and `go.mod`.
* **Security scope:** Test new constraints in dry-run/warn mode plus `gator` CI before enforcing deny, protect webhook TLS certs and constraint-template RBAC tightly, exempt critical recovery namespaces, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless admission controller and `gator` CLI.

---

## Developer Workflow Analysis

1. **Test offline with `gator`:** Validate candidate `library/` policies against repo manifests inside CI first.
2. **Deploy `v3.24.0` via `charts/`:** Upgrade CRDs explicitly (`crd.Dockerfile`) and run HA webhook replicas.
3. **Roll out dry-run first:** Observe audit violations before switching constraints to fail-closed deny mode.
4. **Archive policy receipts:** Record pinned `v3.24.0` tags, `gator` outputs, and enforcement statuses inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `4,317` stars, `910` forks, and `158` open issues on `open-policy-agent/gatekeeper` (`Apache-2.0`).
* **Webhook admission latency & audit RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Controller idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, `SECURITY_AUDIT.pdf`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Fail-closed webhook outage risk:** Misconfigured constraints or dead webhook pods can stall legitimate cluster writes and upgrades.
* **Rego learning curve:** Constraint templates require Rego authoring skill compared to YAML-only `Kyverno` or native Kubernetes CEL.
* **CRD upgrade friction:** Major chart transitions need explicit CRD migration attention (`helm_migrate.sh`).

---

## Architectural Trade-offs and Limitations

* **Mature OPA/Rego ecosystem vs. YAML/CEL simplicity:** Integrates cleanly across teams already standardized on `OPA`, while carrying a steeper DSL curve than `Kyverno` or built-in Kubernetes CEL.
* **Strong CI dry-run (`gator`) vs. cluster-only runtime:** Still requires running Kubernetes API webhooks for enforcement.
* **External `Interop` vs. embedded runtime:** Sharbh runs `Cedar`/`WASI` locally inside `srx-policy` and keeps Gatekeeper strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature CNCF **`Apache-2.0`** policy controller (`4,317` stars). | Rego authoring curve steeper than YAML/CEL. |
| `gator` CLI, `library/`, `SECURITY_AUDIT.pdf`, `v3.24.0`. | Fail-closed webhook outages can block cluster ops. |

| Opportunities | Threats |
| :--- | :--- |
| Reuses existing enterprise `OPA` policy expertise. | Built-in K8s CEL and `Kyverno` reduce webhook need. |
| Strong fit for multi-cluster GitOps compliance gates. | `Kubewarden` attracts Wasm-first security teams. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `OPA Gatekeeper` as an optional remote Kubernetes admission **`Interop`** target beside `Kyverno` and `Kubewarden` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | OPA Gatekeeper (`v3.24.0`) | Kubewarden (`v1.40.0`) | Kyverno (Peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go + Rego | Go + Rust / Wasm | Go | Pure Rust (`srx-policy`) |
| Primary focus | K8s OPA admission | K8s Wasm admission | K8s YAML policies | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund HA webhook pods, Rego authoring training, and audit-cycle compute.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Security engineer:** Wants audited (`SECURITY_AUDIT.pdf`) Kubernetes admission enforcement reusing existing `OPA` policies.
* **Platform engineer:** Wants `gator` CI checks, RC-gated `v3.24.0` releases, and curated `library/` templates.
* **Developer:** Wants clear dry-run violation messages before PR merge rather than surprise prod admission blocks.
* **Switching costs and lock-in:** Moderate-to-high — large Rego constraint-template libraries require careful conversion to CEL, `Kyverno`, or `Cedar`.

---

## STRIDE Threat Model

| Category | Risk in OPA Gatekeeper (`v3.24.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue webhook bypasses API verification | Manage webhook TLS certs strictly via PKI |
| **Tampering** | Broad RBAC alters constraint templates | Lock policy CRDs behind GitOps approvals |
| **Repudiation** | Denied deploy lacks policy reference | Record audit decisions in signed SIEM sink |
| **Information Disclosure** | Violation error leaks secret context | Redact sensitive fields in policy messages |
| **Denial of Service** | Heavy audit scan or webhook blocks writes | Run HA replicas and exempt recovery NS |
| **Elevation of Privilege** | Disabled constraint opens registry bypass | Alert on dry-run flips or exempt edits |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Bad deny constraint | High | Medium | Deploy pipeline stalled | `gator` CI / audit mode | Flip constraint back to warn/dry-run |
| Webhook HA outage | High | Low | Cluster write failure | API latency alert | Restore pods and exempt system NS |
| CRD upgrade skew | Medium | Medium | Controller errors | `helm_migrate.sh` check | Apply matching `crd.Dockerfile` manifests |
| Rego performance regression | Medium | Low | Slow API admission | Webhook p99 alert | Profile query and simplify constraint |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise platform and security teams standardized on `OPA`/Rego across Kubernetes fleets. |
| **Positioning & Messaging** | Markets the CNCF policy controller for Kubernetes (`open-policy-agent.github.io/gatekeeper`). |
| **Distribution & Acquisition Channels** | Distributed via `open-policy-agent/gatekeeper` (`4,317` stars), Helm charts, and `gator`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); enterprise platforms bundle commercial policy dashboards. |
| **Sales Motion & Adoption Loop** | Adopted when organizations extend existing `OPA` governance into Kubernetes clusters. |
| **Ecosystem, Partnerships & Moats** | `OPA` CNCF pedigree, `SECURITY_AUDIT.pdf`, `910` forks, and `library/` reuse. |
| **Retention, Expansion & Risks** | Native Kubernetes CEL policies and `Kyverno` reduce demand for extra Rego webhooks. |

### Sharbh Counter-GTM Playbook

* **Local-first `Cedar`/`WASI`:** Keep developer policy enforcement native in `srx-policy` without Kubernetes.
* **Clean remote `Interop`:** Store pinned `v3.24.0` tags and `gator` CI receipts in `srx-verify` (`ADR-0008`).
* **Dry-run discipline:** Require offline CI checks and audit staging before fail-closed admission.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OPA Gatekeeper Effective Today

* Offers a mature, audited CNCF **`Apache-2.0`** admission controller (`v3.24.0`, `4,317` stars) with `gator` offline testing, `library/`, `SECURITY.md`, and `SECURITY_AUDIT.pdf`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves Kubernetes admission webhooks strictly out-of-process (`ADR-0008`).
* **Complementary policy stack:** Runs native `Cedar`/`WASI` locally inside `srx-policy` while auditing remote Gatekeeper clusters in `srx-verify`.
* **Peer alignment:** Sits beside `Kyverno` and `Kubewarden` dossiers in Section 16B.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Enabling fail-closed admission constraints without `gator` CI testing and recovery exemptions.
* Requiring Kubernetes clusters or Rego runtimes to enforce local workstation policy.
* Upgrading controller charts without verifying matching CRD schemas.

---

## Primary Sources

* [open-policy-agent/gatekeeper Repository (Apache-2.0)](https://github.com/open-policy-agent/gatekeeper)
* [OPA Gatekeeper Documentation](https://open-policy-agent.github.io/gatekeeper/)
* [OPA Gatekeeper `v3.24.0` Release Notes](https://github.com/open-policy-agent/gatekeeper/releases/tag/v3.24.0)
* [OPA Gatekeeper `LICENSE` (Apache-2.0)](https://github.com/open-policy-agent/gatekeeper/blob/master/LICENSE)
* [OPA Gatekeeper `SECURITY.md`](https://github.com/open-policy-agent/gatekeeper/blob/master/SECURITY.md)

---

## Cross-References

* [Kubewarden Dossier](../kubewarden/README.md)
* [Kyverno Dossier](../kyverno/README.md)
* [OPA Dossier](../opa/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
