# EKS Node Viewer

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [awslabs/eks-node-viewer](https://github.com/awslabs/eks-node-viewer)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** (`go 1.26.10`, `charmbracelet/bubbletea v1.3.10`, `charmbracelet/bubbles v1.0.0`, `charmbracelet/lipgloss v1.1.0`, `aws-sdk-go-v2/service/ec2 v1.338.1`, `aws-sdk-go-v2/service/pricing v1.49.1`) interactive BubbleTea TUI for visualizing dynamic Kubernetes node allocation and EC2 cost estimates (`cmd/eks-node-viewer/main.go`, `pkg/aws`, `pkg/client`, `pkg/model`, `.goreleaser.yaml`, `ATTRIBUTION.md`, `Makefile`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **EKS Node Viewer** (`awslabs/eks-node-viewer`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `awslabs/eks-node-viewer` | SPDX `Apache-2.0` | release `v0.7.4` | stars `1650` | pushed `2026-12-07` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Flag parser launching the interactive TUI (`cmd/eks-node-viewer/main.go`, `--help`, attribution flag). |
| **TUI** | Full | Primary Charm Bracelet BubbleTea terminal UI (`bubbletea v1.3.10`, `bubbles v1.0.0`, `lipgloss v1.1.0`). |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Standalone terminal viewer; no bundled IDE extension. |
| **Web** | None | No web dashboard. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,650` stars, `156` forks, `16` open issues, and `17` open PRs on `awslabs/eks-node-viewer` (`main` branch, HEAD `1dc86093f8` committed `2026-11-15`, pushed `2026-12-07`).
* **Verified releases:** Latest **`v0.7.4`** (`2025-04-24`), after `v0.7.1` (`2024-12-01`), `v0.7.0` (`2024-09-13`), and `v0.6.0` (`2023-11-28`).
* **Release tag gap:** ~20-month tag gap since `v0.7.4` (`2025-04-24`) despite active `main` dependency updates (`go 1.26.10`, `bubbletea v1.3.10`, `aws-sdk-go-v2 v1.47.1`) through `2026-11-15`.
* **Security reporting note:** **No root `SECURITY.md` observed**; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Requests vs. allocatable capacity (`README.md`, `pkg/model`):** Visualizes **scheduled pod resource requests vs. node allocatable capacity** dynamically — explicitly does *not* display actual live pod CPU/memory utilization.
* **Karpenter consolidation UX (`v0.6.0+`):** Built originally at AWS to demonstrate Karpenter node consolidation, supporting `NodeClaim` views and `karpenter.sh/disruption` cordon taint states.
* **AWS EC2 & Pricing lookup (`pkg/aws`):** Calls `aws-sdk-go-v2/service/ec2` and `aws-sdk-go-v2/service/pricing` to show estimated hourly node costs when AWS credentials are available.
* **BubbleTea terminal rendering (`bubbletea v1.3.10`):** Renders live progress bars, node statuses, and cost summaries using Charm Bracelet terminal widgets (`bubbles`, `lipgloss`).
* **Embedded attribution (`cmd/eks-node-viewer/main.go`):** Uses `//go:embed ATTRIBUTION.md` to expose third-party attributions directly from the binary.
* **Read-only cluster visibility:** Watches Kubernetes node and pod state via `pkg/client` without mutating cluster objects.
* **Why Sharbh uses it as Interop:** Sharbh builds its own native Rust TUI (`ratatui` / `srx-tui`) and classifies **`Apache-2.0`** `EKS Node Viewer` strictly as an optional external AWS/Karpenter capacity-visualization **`Interop`** TUI (`ADR-0008`).

```mermaid
flowchart LR
    API["Kubernetes API (Nodes / Pods / NodeClaims)"] --> Viewer["eks-node-viewer TUI (v0.7.4 / main)"]
    AWS["AWS EC2 + Pricing API (Optional)"] --> Viewer
    Viewer -->|"BubbleTea"| Term["Requests vs Allocatable + Cost"]
    Sharbh["Sharbh / srx-verify (AWS Interop)"] --> Viewer
```

---

## Release Notes and Feature Evolution

* **`v0.7.4` (`2025-04-24`, ~20-month tag gap despite `main` commits through `2026-11-15`, `1,650` stars, `Apache-2.0`):** Routine README and dependency update (`golang.org/x/text`); latest tagged release on GitHub.
* **`v0.7.1` (`2024-12-01`) & `v0.7.0` (`2024-09-13`):** Bumped `charmbracelet/bubbles` and cleaned deprecated GoReleaser options.
* **`v0.6.0` (`2023-11-28`):** Added Karpenter `v1beta1` `NodeClaim` support (`#188`) and `karpenter.sh/disruption` cordon taint rendering.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CLI flags parsed in `cmd/eks-node-viewer/main.go`, kubeconfig context, and optional AWS SDK environment/profile credentials.
* **Installation:** Official `aws/tap` Homebrew tap (`brew install eks-node-viewer`) or `go install` from pinned commit/tag.
* **Security scope:** Run with read-only Kubernetes RBAC (list/watch nodes, pods, and Karpenter `NodeClaim`s) and optional read-only EC2/Pricing IAM permissions; pin `1dc86093f8` if consuming post-`v0.7.4` Go `1.26.10` deps; note **no root `SECURITY.md` observed**.
* **Keybindings:** Interactive BubbleTea quit/scroll controls (no destructive cluster actions).

---

## Developer Workflow Analysis

1. **Select kubeconfig and AWS profile:** Confirm target EKS context and optional read-only pricing credentials.
2. **Launch viewer during scaling:** Watch Karpenter consolidation and `karpenter.sh/disruption` taints in real time.
3. **Verify requests vs. usage:** Remember the viewer displays **resource requests**, not live measured CPU/memory usage.
4. **Archive receipts:** Record tag/commit SHA (`v0.7.4` or `1dc86093f8`) inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,650` stars, `156` forks, `16` open issues, and `17` open PRs on `awslabs/eks-node-viewer` (`Apache-2.0`).
* **Watch loop latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go BubbleTea TUI).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `awslabs/eks-node-viewer`.
* **Tag gap vs. `main`:** Latest tagged release `v0.7.4` (`2025-04-24`) lags ~20 months behind `main` (`2026-11-15`), which already bumped Go to `1.26.10` and `aws-sdk-go-v2` to `v1.47.1`.
* **No root `SECURITY.md`:** Lacks a repo-local vulnerability disclosure file.
* **Common user confusion:** Teams occasionally mistake scheduled **requests** bars for live runtime utilization metrics.

---

## Architectural Trade-offs and Limitations

* **Requests TUI vs. `metrics-server` / Prometheus:** Displays scheduling bin-packing instantly with zero metrics pipeline, but cannot expose actual CPU throttling or memory leaks.
* **AWS pricing coupling:** Cost estimates rely on AWS EC2/Pricing APIs; non-AWS clusters lose cost estimation.
* **External `Interop` vs. native Rust TUI:** Sharbh keeps its own pure-Rust terminal UX and leaves `eks-node-viewer` strictly external (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `1,650` stars, clean BubbleTea UX. | ~20-month release tag gap behind `main`. |
| Purpose-built Karpenter consolidation view. | No root `SECURITY.md`; requests-only (no usage). |

| Opportunities | Threats |
| :--- | :--- |
| Instant bin-packing & cost visibility in demos. | Tagged `v0.7.4` lags Go `1.26.10` updates. |
| Pairs cleanly with `karpenter` and `eksctl`. | Overlap with `k9s` & cloud cost dashboards. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `EKS Node Viewer` strictly as an optional external read-only AWS/Karpenter **`Interop`** TUI, noting the ~20-month `v0.7.4` tag gap (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | eks-node-viewer (`v0.7.4`) | k9s | eksctl (`v0.234.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.26.10` main) | Go TUI | Go (`go 1.27.3`) | Pure Rust (`srx-tui`) |
| Primary role | Requests vs. capacity TUI | Full cluster TUI | EKS provisioning | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; zero cluster agents deployed; minor AWS Pricing API read usage if enabled.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Demonstrates and validates Karpenter bin-packing, `NodeClaim` lifecycle, and estimated EC2 spend live in the terminal.
* **SRE / operator:** Spots under-packed nodes and `karpenter.sh/disruption` taints during cluster scaling events without installing Prometheus dashboards.
* **Developer:** Sees whether pending pods stem from requested CPU/RAM exhaustion on existing nodes.
* **Switching costs and lock-in:** Low — stateless read-only CLI viewer; primary churn triggers are the ~20-month `v0.7.4` tag gap and lack of live utilization metrics.

---

## STRIDE Threat Model

| Category | Risk in eks-node-viewer (`v0.7.4` / `main`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Wrong kubeconfig or AWS profile | Verify context & read-only STS profile |
| **Tampering** | Stale `v0.7.4` binary deps | Build from pinned `main` SHA (`1dc86093f8`) |
| **Repudiation** | Unrecorded demo/incident view | Save snapshot metadata in `srx-verify` |
| **Information Disclosure** | Terminal displays node/cost/pod metadata | Scope RBAC strictly to list/watch metadata |
| **Denial of Service** | Frequent list calls on huge clusters | Restrict label selector scope |
| **Elevation of Privilege** | Reusing admin AWS/K8s creds | Enforce read-only IAM & K8s RBAC |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Requests mistaken for usage | Low | High | Wrong rightsizing call | Runbook note | Cross-check `metrics-server` / Prometheus |
| Stale `v0.7.4` Go deps | Medium | High | Outdated stdlib/SDK | SBOM scan | Build from pinned `main` (`go 1.26.10`) |
| Missing AWS pricing perms | Low | Medium | No cost column shown | Startup warning | Grant read-only `pricing:GetProducts` |
| Missing root `SECURITY.md` | Low | Low | Advisory lookup friction | Policy audit | Track AWS Labs org advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AWS EKS and Karpenter engineers presenting or inspecting dynamic node consolidation. |
| **Positioning & Messaging** | Lightweight read-only TUI visualizing pod requests vs. allocatable capacity and node cost. |
| **Distribution & Acquisition Channels** | Distributed via `awslabs/eks-node-viewer` (`1,650` stars), `aws/tap` Homebrew, and Karpenter talks. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); maintained under `awslabs`. |
| **Sales Motion & Adoption Loop** | Spreads virally through Karpenter conference demos (re:Invent, KubeCon). |
| **Ecosystem, Partnerships & Moats** | Strong Karpenter alignment and low-friction single-binary UX. |
| **Retention, Expansion & Risks** | ~20-month release tag gap behind `main` dependency bumps. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust (`srx-tui`) and leave Go TUI viewers external.
* **Verified `Interop` receipts:** Pin `1dc86093f8` vs. `v0.7.4` and flag requests-only semantics inside `srx-verify` (`ADR-0008`).
* **Read-only defaults:** Never run interactive viewers with cluster-admin or write IAM keys.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes EKS Node Viewer Effective Today

* Offers a clean, zero-agent **`Apache-2.0`** TUI (`1,650` stars, `156` forks) for visualizing Karpenter `NodeClaim` consolidation, `karpenter.sh/disruption` taints, requests vs. allocatable capacity, and optional AWS EC2 cost estimates with zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go BubbleTea TUIs strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks the ~20-month `v0.7.4` tag gap versus `main` (`1dc86093f8`) inside `srx-verify`.
* **Peer alignment:** Sits beside `karpenter`, `eksctl`, and `k9s`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Letting release tags fall ~20 months behind `main` security dependency updates.
* Omitting clear UI labeling between scheduled requests and measured runtime usage.
* Missing root `SECURITY.md` disclosure policy.

---

## Primary Sources

* [awslabs/eks-node-viewer Repository (Apache-2.0)](https://github.com/awslabs/eks-node-viewer)
* [eks-node-viewer `v0.7.4` Release Notes](https://github.com/awslabs/eks-node-viewer/releases/tag/v0.7.4)
* [eks-node-viewer `cmd/eks-node-viewer/main.go`](https://github.com/awslabs/eks-node-viewer/blob/main/cmd/eks-node-viewer/main.go)

---

## Cross-References

* [Karpenter Dossier](../karpenter/README.md)
* [eksctl Dossier](../eksctl/README.md)
* [k9s Dossier](../k9s/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
