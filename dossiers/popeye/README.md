# Popeye

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [derailed/popeye](https://github.com/derailed/popeye) | [popeyecli.io](https://popeyecli.io)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` carries a copyright header above standard Apache 2.0 text so GitHub API reports `NOASSERTION`; `cmd/root.go` carries `SPDX-License-Identifier: Apache-2.0`)
* **Language / Stack:** **Go** (`go 1.23.0`, `spf13/cobra`, `rs/zerolog`, `aws-sdk-go-v2`, `cilium/cilium v1.16.6`) read-only Kubernetes live-cluster resource sanitizer and linter (`cmd/root.go`, `main.go`, `pkg/`, `pkg/config`, `internal/report`, `k8s/`, `types/`, `spinach-examples/`, `grafana/`, `.krew.yaml`, `Dockerfile`, `Makefile`, `README.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Popeye** (`derailed/popeye`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `derailed/popeye` | SPDX `Apache-2.0` | release `v0.22.1` | stars `6481` | pushed `2025-12-08` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary standalone binary `popeye` and optional `kubectl-popeye` Krew plugin (`.krew.yaml`, `cmd/root.go`). |
| **TUI** | Partial | Colorized terminal report output (`standard`, `jurassic`, `score`) with `--clear` (`-c`) flag. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster linting CLI; no bundled IDE extension. |
| **Web** | Partial | Generates static HTML report output (`-o html`) and ships docs at `popeyecli.io`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display; pairs with Grafana dashboards in `grafana/`. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `6,481` stars, `361` forks, `50` open issues, and `24` open PRs on `derailed/popeye` (`master` branch, HEAD `5d07838165` committed `2025-04-14`, pushed `2025-12-08`, not archived).
* **Verified releases:** Latest **`v0.22.1`** (`2025-01-28`), after `v0.22.0` (`2025-01-27`), `v0.21.7` (`2025-01-25`), and `v0.21.6` (`2024-12-30`).
* **Maintenance cadence gap:** ~20-month HEAD commit gap (`2025-04-14`) and ~23-month release tag gap (`2025-01-28`) relative to `2026-12-29`, alongside `go 1.23.0` in `go.mod`.
* **CLI flags (`cmd/root.go`):** `--force-exit-zero`, `--min-score` (default `50`), `-o`/`--out` (`standard|jurassic|yaml|json|html|junit|score`), `--save`, `--output-file`, `--s3-bucket`, `--s3-region`, `--s3-endpoint`, `--cluster-name`, `-l`/`--lint`, `-c`/`--clear`, `--over-allocs`, `-A`/`--all-namespaces`, `-f`/`--file` (Spinach YAML), `-s`/`--sections`.
* **Security reporting note:** **No root `SECURITY.md` observed**; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Read-only live cluster sanitization (`pkg/`, `k8s/`):** Connects to the active Kubernetes API context and evaluates deployed resources rather than static YAML manifests on disk. Popeye does not mutate cluster objects.
* **Spinach YAML policy engine (`pkg/config`, `spinach-examples/`):** Uses `-f`/`--file` to exclude namespaces, resources, or sanitizer codes and set cluster thresholds.
* **Multi-format report generation (`internal/report`):** Emits terminal tables (`standard`, `jurassic`), `score`, `json`, `yaml`, `html`, and `junit` reports to stdout, local disk (`--save`, `--output-file`), or S3-compatible buckets (`aws-sdk-go-v2`).
* **Optional metrics-server checks (`--over-allocs`):** Queries `metrics-server` when present to flag potential resource over-allocation and under-allocation.
* **Score-gated CI exits (`--min-score`, `--force-exit-zero`):** Exits non-zero when lint errors exist or when the cluster score falls below `--min-score` (default `50`).
* **Krew plugin detection (`cmd/root.go`):** Detects the `kubectl-` executable prefix automatically and adjusts Cobra command usage text.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Popeye` strictly as an optional external Kubernetes diagnostics **`Interop`** CLI (`ADR-0008`).

```mermaid
flowchart LR
    CLI["popeye / kubectl-popeye (v0.22.1)"] -->|"Read-only Watch/List"| API["Kubernetes API Server"]
    CLI -->|"Spinach YAML"| Cfg["Exclusion & Lint Config"]
    CLI -->|"Optional"| Metrics["metrics-server"]
    CLI --> Reports["JSON / YAML / HTML / JUnit / S3"]
    Sharbh["Sharbh / srx-verify (Cluster Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v0.22.1` (`2025-01-28`, pushed `2025-12-08`, `6,481` stars, `Apache-2.0`):** Patch release addressing sanitizer and reporting issues reported after `v0.22.0`; last tagged release as of `2026-12-29` (~23-month tag gap).
* **`v0.22.0` (`2025-01-27`) & `v0.21.7` (`2025-01-25`):** Consecutive January 2025 releases adding linter fixes and configuration updates; `master` HEAD `5d07838165` landed on `2025-04-14`.
* **`v0.21.6` (`2024-12-30`):** Prior patch release targeting stability in cluster scans and output formatters.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Spinach YAML passed via `-f`/`--file` (examples in `spinach-examples/`), standard kubeconfig context, and CLI flags in `cmd/root.go`.
* **Key flags:** `--min-score` (`50`), `-o`/`--out` (`standard`), `-A`/`--all-namespaces`, `-s`/`--sections`, `-l`/`--lint`, `--over-allocs`, `--force-exit-zero`, `--save`, `--output-file`, `--s3-bucket`, `--s3-region`, `--s3-endpoint`.
* **Security scope:** Run with read-only RBAC, restrict S3 credentials when using `--s3-bucket`, pin `v0.22.1` binary digests, and audit transitive Go dependencies because `go.mod` targets `go 1.23.0` and the repo has **no root `SECURITY.md` observed**.
* **Keybindings:** None; non-interactive CLI report runner.

---

## Developer Workflow Analysis

1. **Select context and exclusions:** Point kubeconfig at the target cluster and prepare a Spinach YAML file (`-f`).
2. **Run read-only lint pass:** Execute `popeye -A -o json --min-score 80` to inspect live resource issues.
3. **Export CI or ops artifacts:** Save `junit` or `html` reports locally or upload to S3 using scoped IAM credentials.
4. **Track staleness:** Record the `v0.22.1` digest and `go 1.23.0` staleness warning inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `6,481` stars, `361` forks, `50` open issues, and `24` open PRs on `derailed/popeye` (`Apache-2.0`).
* **Cluster scan latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Go CLI process).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `derailed/popeye`.
* **Maintenance and toolchain staleness:** `master` HEAD stopped on `2025-04-14` (~20 months) and `v0.22.1` shipped on `2025-01-28` (~23 months) with `go 1.23.0` in `go.mod`, leaving newer Go stdlib and dependency CVE patches unbuilt upstream.
* **No `SECURITY.md` and `NOASSERTION` license metadata:** Missing root `SECURITY.md`; GitHub API returns `NOASSERTION` because `LICENSE` adds a copyright header line above standard Apache 2.0 text.
* **RBAC scope and report leakage:** Full-cluster read access (`-A`) surfaces resource names, config references, and topology inside exported JSON/HTML/S3 reports.

---

## Architectural Trade-offs and Limitations

* **Live-cluster linting vs. static manifest checks:** Popeye detects drift and stale live objects that static scanners miss, but it cannot block bad manifests before merge without an extra admission tool.
* **Broad dependency tree:** Pulls `aws-sdk-go-v2` and `cilium/cilium v1.16.6` into `go.mod` for optional S3 upload and network policy checks, increasing binary and CVE surface.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `6,481` stars, read-only design. | ~20m commit / ~23m tag gap; `go 1.23.0`. |
| Rich output formats (`json`, `junit`, `html`, S3). | No root `SECURITY.md`; heavy `go.mod` deps. |

| Opportunities | Threats |
| :--- | :--- |
| Fast operator triage of stale live resources. | Unpatched Go stdlib/dep CVEs from inactivity. |
| Pairs with `pluto`, `nova`, and `polaris`. | Competition from actively maintained scanners. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Popeye` strictly as an optional read-only Kubernetes **`Interop`** CLI, with dependency rebuild monitoring for its `go 1.23.0` staleness (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Popeye (`v0.22.1`) | Pluto | Nova | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.23.0`) | Go CLI | Go CLI | Pure Rust (`srx-verify`) |
| Primary role | Live cluster resource linter | Deprecated `apiVersion` scan | Outdated Helm chart scan | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb maintenance-gap risk, manual CVE rebuild checks, and read-only RBAC management.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Audits live clusters for stale objects, missing probes, and over/under-allocation trends across namespaces (`-A`).
* **SRE / operator:** Exports `junit`, `json`, or `score` reports (`--min-score`) to track cluster hygiene regressions over time.
* **Developer:** Runs `kubectl popeye` on a dev namespace to catch misconfigured resources without changing cluster state.
* **Switching costs and lock-in:** Low to moderate — Spinach YAML exclusion rules carry minor migration friction; primary churn triggers are the ~23-month release gap, `go 1.23.0` toolchain staleness, and missing Kubernetes API updates.

---

## STRIDE Threat Model

| Category | Risk in Popeye (`v0.22.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Wrong kubeconfig context targets prod | Require explicit `--cluster-name` / context check |
| **Tampering** | Unpinned binary or stale `go 1.23.0` build | Verify SHA-256 digest & SBOM inside `srx-verify` |
| **Repudiation** | Unrecorded manual scan results | Archive JSON output & exit code in `srx-verify` |
| **Information Disclosure** | S3/HTML reports expose cluster topology | Scope RBAC read-only & encrypt S3 report bucket |
| **Denial of Service** | Cluster-wide list calls load API server | Restrict `-s`/`--sections` & namespace scope |
| **Elevation of Privilege** | Over-broad kubeconfig permissions | Enforce read-only ServiceAccount without secrets |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched dep/stdlib CVE | High | High | Compromised scanner process | SBOM / `govulncheck` audit | Rebuild with current Go or switch scanner |
| Stale K8s API schema | Medium | Medium | False positives on new resources | Upgrade smoke test | Update Spinach rules or replace linter |
| API server list spike | Medium | Low | Elevated control-plane latency | API server metrics | Limit namespaces & `--sections` |
| Report upload leak | Medium | Low | Exposed cluster metadata | S3 bucket policy audit | Keep `--save` local or encrypt bucket |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes platform engineers and SREs seeking quick read-only hygiene scores. |
| **Positioning & Messaging** | Live Kubernetes cluster resource sanitizer from the author of `k9s`. |
| **Distribution & Acquisition Channels** | Distributed via `derailed/popeye` (`6,481` stars), Krew (`.krew.yaml`), Homebrew, and containers. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-maintained single-maintainer repo. |
| **Sales Motion & Adoption Loop** | Zero-config CLI adoption alongside `k9s` terminal workflows. |
| **Ecosystem, Partnerships & Moats** | Strong brand recognition (`6,481` stars) and Spinach YAML policy convention. |
| **Retention, Expansion & Risks** | Prolonged ~20m commit / ~23m release inactivity risks ecosystem drift. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave Go cluster linters external.
* **Verified staleness tracking:** Surface the `v0.22.1` / `go 1.23.0` gap and pin digests inside `srx-verify` (`ADR-0008`).
* **Least-privilege scans:** Default to namespace-scoped read-only RBAC without secret reads.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Popeye Effective Today

* Offers a widely known **`Apache-2.0`** read-only live cluster linter (`v0.22.1`, `6,481` stars, `361` forks) with Spinach YAML exclusions, Krew integration, S3/JUnit/HTML reporting, and zero published GHSA advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Popeye strictly out-of-process (`ADR-0008`).
* **Pin receipts and staleness notes:** Tracks `v0.22.1` digests and the `go 1.23.0` maintenance gap inside `srx-verify`.
* **Peer alignment:** Sits beside `k9s`, `pluto`, and `nova`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping stale `go 1.23.0` binaries with ~23-month release gaps without automated rebuild visibility.
* Missing root `SECURITY.md` disclosure policy.
* Coupling heavy optional cloud SDKs (`aws-sdk-go-v2`) and CNI dependencies into a core runtime.

---

## Primary Sources

* [derailed/popeye Repository (Apache-2.0)](https://github.com/derailed/popeye)
* [Popeye Documentation (`popeyecli.io`)](https://popeyecli.io)
* [Popeye `v0.22.1` Release Notes](https://github.com/derailed/popeye/releases/tag/v0.22.1)
* [Popeye `LICENSE`](https://github.com/derailed/popeye/blob/master/LICENSE)

---

## Cross-References

* [k9s Dossier](../k9s/README.md)
* [Pluto Dossier](../pluto/README.md)
* [Nova Dossier](../nova/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
