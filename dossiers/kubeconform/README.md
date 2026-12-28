# kubeconform

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [yannh/kubeconform](https://github.com/yannh/kubeconform)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes OpenAPI/JSON-Schema manifest validator (`cmd/`, `pkg/`, `openapi2jsonschema-go/`, `vendor/`, `examples/`, `fixtures/`, `scripts/`, `site/`, `bin/`, `acceptance.bats`, `acceptance-nonetwork.bats`, `Dockerfile`, `Dockerfile-alpine`, `Dockerfile.bats`, `.goreleaser.yml`, `Readme.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **kubeconform** (`yannh/kubeconform`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `yannh/kubeconform` | SPDX `Apache-2.0` | release `v0.8.0` | stars `3,297` | pushed `2026-06-13` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `kubeconform` Go CLI (`cmd/`, `pkg/`) validating Kubernetes manifests against JSON schemas online or offline. |
| **TUI** | None | Headless validator CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | CLI schema validator; no bundled IDE extension. |
| **Web** | None | Static site source lives under `site/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,297` stars, `193` forks, and `70` open issues on `yannh/kubeconform` (`master` branch).
* **Verified releases:** `v0.8.0` (`2026-06-04`), `v0.7.0` (`2025-05-12`), `v0.6.7` (`2024-07-30`), `v0.6.6` (`2024-05-09`), and `v0.6.5` (`2024-05-09`), pushed `2026-06-13` (**~6.5-month commit/release gap**).
* **Offline & container hygiene:** Ships `acceptance-nonetwork.bats`, `acceptance.bats`, `vendor/`, `openapi2jsonschema-go/`, `Dockerfile`, `Dockerfile-alpine`, and `.goreleaser.yml`.
* **Security reporting note:** **No root `SECURITY.md` observed and `securityPolicyUrl: null`**; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Fast JSON-Schema manifest validation (`cmd/`, `pkg/`):** Parses Kubernetes YAML/JSON streams and checks field types and structure against versioned schemas without needing a live API server.
* **Offline air-gap support (`acceptance-nonetwork.bats`):** Explicitly tests zero-network manifest validation against local cached schema directories.
* **Bundled OpenAPI converter (`openapi2jsonschema-go/`):** Converts Kubernetes and CRD OpenAPI specs into JSON Schema files inside the repository.
* **Vendored Go builds (`vendor/`):** Pins transitive dependencies for deterministic offline builds.
* **Multi-variant container images (`Dockerfile`, `Dockerfile-alpine`, `Dockerfile.bats`):** Packages static binaries for CI runners and tested container variants.
* **Sparse annual release cadence (`v0.8.0`, `v0.7.0`, `v0.6.7`):** Approximately one major feature release per year, with a ~6.5-month quiet window since `2026-06-13`.
* **Missing security policy metadata:** Neither root `SECURITY.md` nor GitHub `securityPolicyUrl` is present on the repository.
* **Test fixtures & acceptance suites (`fixtures/`, `examples/`, `acceptance.bats`):** Covers valid, invalid, and offline manifest scenarios.
* **Complements `kube-linter` & `polaris`:** Catches structural schema errors while `kube-linter` and `polaris` flag security and reliability antipatterns.
* **Complements `kyverno` & `ytt`:** Validates rendered `ytt` output cleanly before `kyverno` admission checks or cluster apply.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `kubeconform` strictly as an optional external schema-validation **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Ytt["ytt / Helm Rendered YAML"] --> KCF["kubeconform CLI (v0.8.0)"]
    Schemas["Local Air-Gap JSON Schemas"] --> KCF
    KCF --> Lint["kube-linter & polaris Checks"]
    Lint --> Gate["kyverno / Cluster Apply"]
    Sharbh["Sharbh / srx-verify (Schema Interop)"] --> KCF
```

---

## Release Notes and Feature Evolution

* **`v0.8.0` (`2026-06-04`, pushed `2026-06-13`, `3,297` stars, `Apache-2.0`):** Latest release after `v0.7.0` (`2025-05-12`), `v0.6.7` (`2024-07-30`), `v0.6.6` (`2024-05-09`), and `v0.6.5` (`2024-05-09`).
* **Maintenance gap disclosure:** No commits or releases observed between `2026-06-13` and `2026-12-28` (~6.5 months).
* **Mature single-purpose CLI:** Low churn suits stable schema-validation pipelines, though bus-factor monitoring is prudent.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Local schema cache directories, `examples/`, `fixtures/`, `Dockerfile-alpine`, and `.goreleaser.yml`.
* **Security scope:** Prefer offline local schema bundles (`acceptance-nonetwork.bats` mode) over live remote schema fetches in untrusted CI, pin `v0.8.0` binary SHA256 checksums, note **no root `SECURITY.md` and `securityPolicyUrl: null`**, and isolate parsed YAML inputs.
* **Keybindings:** None; headless CLI validator.

---

## Developer Workflow Analysis

1. **Pin `v0.8.0` binary & schemas:** Mirror verified JSON schemas locally for deterministic offline CI runs.
2. **Validate rendered manifests:** Run `kubeconform` against `ytt` or Helm output before lint or apply stages.
3. **Chain policy checks:** Follow structural validation with `kube-linter`, `polaris`, or `kyverno` CLI checks.
4. **Archive receipts:** Record schema versions and `v0.8.0` tags inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,297` stars, `193` forks, and `70` open issues on `yannh/kubeconform` (`Apache-2.0`).
* **Validation throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI process).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `yannh/kubeconform`.
* **Missing security contact & quiet window:** No root `SECURITY.md`, `securityPolicyUrl: null`, and ~6.5 months since the last commit (`2026-06-13`).
* **Remote schema fetch risk:** Defaulting to unpinned remote schema URLs introduces CI flakiness and potential supply-chain drift.
* **Single-maintainer concentration:** Personal namespace (`yannh/kubeconform`) raises long-term continuity risk relative to CNCF-hosted peers.

---

## Architectural Trade-offs and Limitations

* **Offline `kubeconform` vs. `kubectl --dry-run=server`:** Runs without cluster credentials or network (`acceptance-nonetwork.bats`), missing live mutating webhook checks.
* **Go CLI vs. pure Rust:** Lightweight static binary, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps manifest schema validators strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `3,297` stars, `vendor/`, zero CVEs. | No root `SECURITY.md` & `securityPolicyUrl: null`. |
| Proven offline mode (`acceptance-nonetwork.bats`). | ~6.5-month gap; single-maintainer repo. |

| Opportunities | Threats |
| :--- | :--- |
| Anchors air-gapped YAML/CRD CI checks. | Server-side dry-run covers live webhooks. |
| Pairs directly with `kube-linter` and `ytt`. | Slow maintainer pace risks stale K8s schemas. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `kubeconform` strictly as an optional offline schema-validation **`Interop`** target with mirrored local schemas (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | kubeconform (`v0.8.0`) | kube-linter (`v0.8.3`) | polaris | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI) | Go (CLI) | Go (CLI + dashboard) | Pure Rust (`srx-verify`) |
| Primary role | OpenAPI schema check | Best-practice lint | Audit & scoring | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund local schema bundle mirroring and periodic K8s version updates.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants clusterless schema verification for core and CRD manifests inside CI (`v0.8.0`).
* **SRE / operator:** Wants deterministic air-gap validation (`acceptance-nonetwork.bats`) without live kubeconfig credentials.
* **Developer:** Wants instant local feedback when `ytt` or Helm edits break Kubernetes field types.
* **Switching costs and lock-in:** Low — consumes standard OpenAPI/JSON Schema files with zero cluster state.

---

## STRIDE Threat Model

| Category | Risk in kubeconform (`v0.8.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue remote schema server lies | Use local pinned schema mirrors offline |
| **Tampering** | Altered CI binary skips validation | Verify `v0.8.0` SHA256 release checksums |
| **Repudiation** | Missing record of schema version | Log schema pins & results in `srx-verify` |
| **Information Disclosure** | External HTTP reveals CRD usage | Run offline with zero external fetches |
| **Denial of Service** | Remote schema timeout stalls CI | Cache schemas locally inside runner image |
| **Elevation of Privilege** | Crafted YAML triggers parser bugs | Pin `v0.8.0` & isolate CI execution |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Missing CRD schema | Low | High | Unchecked custom resources | `skipped` count in output | Export CRD via `openapi2jsonschema-go/` |
| Remote schema outage | Medium | Medium | Broken CI pipelines | HTTP timeout failure | Switch to local schema cache |
| Stale maintainer lag | Medium | Medium | Delayed K8s version support | Release watch check | Mirror schemas or fork permissively |
| Missing security contact | Low | Medium | Delayed vuln triage | Policy audit check | Monitor issues & verify builds |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers, GitOps teams, and developers validating Kubernetes YAML/CRDs in CI. |
| **Positioning & Messaging** | Markets a fast, standalone Kubernetes manifest validator supporting OpenAPI and air-gapped schemas. |
| **Distribution & Acquisition Channels** | Distributed via `yannh/kubeconform` (`3,297` stars), `.goreleaser.yml`, and container images (`Dockerfile-alpine`). |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); independent maintainer project. |
| **Sales Motion & Adoption Loop** | Organic developer adoption replacing legacy `kubeval` in CI pipelines. |
| **Ecosystem, Partnerships & Moats** | `openapi2jsonschema-go/`, `acceptance-nonetwork.bats`, `vendor/`, fast single binary. |
| **Retention, Expansion & Risks** | Single-maintainer bus factor, ~6.5-month quiet window, and missing `SECURITY.md` require monitoring. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave schema CLIs external.
* **Offline-first `Interop`:** Pin local schema bundles and `v0.8.0` digests inside `srx-verify` (`ADR-0008`).
* **Layered checks:** Pair structural validation cleanly with `kube-linter`, `polaris`, and `kyverno`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes kubeconform Effective Today

* Provides a clean, **`Apache-2.0`** standalone Kubernetes manifest validator (`v0.8.0`, `3,297` stars, `193` forks, `70` issues) with `vendor/`, `openapi2jsonschema-go/`, offline `acceptance-nonetwork.bats` coverage, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go schema validators strictly out-of-process (`ADR-0008`).
* **Air-gap receipts:** Tracks local schema versions and `v0.8.0` tags inside `srx-verify`.
* **Peer alignment:** Sits beside `kube-linter`, `polaris`, `kyverno`, and `ytt` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Fetching unpinned remote OpenAPI schemas over the live internet during trusted CI runs.
* Shipping standalone tools without a root `SECURITY.md` or GitHub `securityPolicyUrl`.
* Embedding Go manifest validators inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [yannh/kubeconform Repository (Apache-2.0)](https://github.com/yannh/kubeconform)
* [kubeconform `v0.8.0` Release Notes](https://github.com/yannh/kubeconform/releases/tag/v0.8.0)
* [kubeconform `acceptance-nonetwork.bats`](https://github.com/yannh/kubeconform/blob/master/acceptance-nonetwork.bats)
* [kubeconform `LICENSE` (Apache-2.0)](https://github.com/yannh/kubeconform/blob/master/LICENSE)

---

## Cross-References

* [KubeLinter Dossier](../kube-linter/README.md)
* [Polaris Dossier](../polaris/README.md)
* [Kyverno Dossier](../kyverno/README.md)
* [Carvel ytt Dossier](../ytt/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
