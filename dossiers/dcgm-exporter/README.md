# NVIDIA DCGM Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [NVIDIA/dcgm-exporter](https://github.com/NVIDIA/dcgm-exporter) | [NVIDIA DCGM Exporter Docs](https://docs.nvidia.com/datacenter/dcgm/latest/installation/install-dcgm-exporter.html)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.27.4`, `NVIDIA/go-dcgm v1.4801.1`, `NVIDIA/go-nvml v0.13.4-1`, `urfave/cli/v2`, `containerd/cgroups/v3 v3.1.3`, `fsnotify v1.10.1`, `avast/retry-go/v4`) Prometheus hardware telemetry exporter for NVIDIA GPUs (`cmd/dcgm-exporter/main.go`, `pkg/cmd/app.go`, `internal/pkg/{appconfig,collector,counters,dcgmprovider,nvmlprovider,devicewatchlistmanager,server,watcher,configinspect}`, `deployment/`, `docker/`, `etc/`, `grafana/`, `packaging/`, `BUILD.bazel`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **NVIDIA DCGM Exporter** (`NVIDIA/dcgm-exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `NVIDIA/dcgm-exporter` | SPDX `Apache-2.0` | release `4.10.0` | stars `1971` | pushed `2026-12-01` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Exporter binary with config-inspection subcommands (`cmd/dcgm-exporter/main.go`, `pkg/cmd/app.go`). |
| **TUI** | None | Headless GPU telemetry exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | GPU infrastructure exporter; no bundled IDE extension. |
| **Web** | Partial | Serves Prometheus `/metrics` and health listener; ships Grafana dashboards in `grafana/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display; pairs with Grafana dashboards. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,971` stars, `377` forks, `91` open issues, and `38` open PRs on `NVIDIA/dcgm-exporter` (`main` branch, HEAD `517dd340be` committed `2026-11-30`, pushed `2026-12-01`).
* **Verified releases:** Latest **`4.10.0`** (`2026-11-30`), after `4.9.0` (`2026-11-06`), `4.8.4` (`2026-09-18`), and `4.6.0-4.8.3` (`2026-07-15`).
* **Key flags (`pkg/cmd/app.go` / `appconfig`):** config file, fields/collectors CSV file, address, collect interval, watch max keep age, watch max keep samples, `--kubernetes`, `--kubernetes-enable-pod-labels`, `--kubernetes-enable-pod-uid`, `--kubernetes-gpu-id-type`, `--kubernetes-pod-label-allowlist-regex`, and old-namespace toggle.
* **Security reporting note:** Ships **`SECURITY.md`**, `.gitleaks.toml`, `THIRD_PARTY_NOTICES`, and NVIDIA distroless CC `v4.2.3` base image; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **DCGM & NVML provider layer (`internal/pkg/dcgmprovider`, `nvmlprovider`):** Wraps NVIDIA Data Center GPU Manager (`go-dcgm v1.4801.1`, DCGM `4.8.0` in `4.10.0`) and NVML (`go-nvml v0.13.4-1`) for low-level GPU, NVSwitch, NVLink, and CPU telemetry.
* **Flex / Major / Minor entity model (`pkg/cmd/app.go`):** Selects monitoring granularity via `f` (all GPUs or MIG instances), `g` (top-level GPUs/NvSwitches/CPUs), or `i` (sub-level GPU instances/NvLinks/CPUCores).
* **CSV counters and YAML config (`4.8.3+`, `configinspect`):** Loads metric field definitions from CSV files or YAML config files, validating config errors cleanly at startup with escaped error output (`logStartupError`).
* **Kubernetes pod attribution (`--kubernetes`):** Maps GPU allocations to pod/namespace/container labels, with optional UID (`--kubernetes-enable-pod-uid`) and allowlist regex (`--kubernetes-pod-label-allowlist-regex`) to bound cardinality.
* **Dynamic watch tuning & reload (`devicewatchlistmanager`, `watcher`):** Tracks watch keep-age/samples and reloads files via `fsnotify v1.10.1`.
* **Hardened build and packaging:** Builds via Bazel (`MODULE.bazel`), ships Helm charts (`deployment/`), and packages on NVIDIA distroless CC `v4.2.3` (`4.10.0`).
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `NVIDIA DCGM Exporter` strictly as an optional external GPU telemetry **`Interop`** exporter (`ADR-0008`).

```mermaid
flowchart LR
    GPU["NVIDIA GPUs / MIG / NVLink"] --> DCGM["DCGM 4.8.0 / NVML"]
    DCGM --> Exp["dcgm-exporter (4.10.0)"]
    K8s["Kubelet / cgroups v3"] -->|"Pod Attribution"| Exp
    Exp -->|"Prometheus /metrics"| Prom["Prometheus / Grafana"]
    Sharbh["Sharbh / srx-verify (GPU Interop)"] --> Exp
```

---

## Release Notes and Feature Evolution

* **`4.10.0` (`2026-11-30`, pushed `2026-12-01`, `1,971` stars, `Apache-2.0`):** Tested with DCGM `4.8.0`, `go-dcgm v1.4801.1`, `go-nvml v0.13.4-1`, Go `1.27.4`, and NVIDIA distroless CC `v4.2.3`; includes metric renames and health listener updates requiring review before upgrade from `4.9.0`.
* **`4.9.0` (`2026-11-06`):** Paired with DCGM `4.7.0` / `4.7.1`, `go-dcgm v1.4712.2`, and Go `1.27.3`.
* **`4.8.4` (`2026-09-18`):** Paired with DCGM `4.6.1`, `go-dcgm v1.4611.2`, and Go `1.27.1`.
* **`4.6.0-4.8.3` (`2026-07-15`):** Added YAML configuration-file support and improved `go-dcgm` policy, resource, field, and version API handling.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** YAML config file (`4.8.3+`), CSV metric collector files under `etc/`, Helm manifests in `deployment/`, and CLI flags in `pkg/cmd/app.go`.
* **Key settings:** Flex/Major/Minor (`f`/`g`/`i`) scope, collect interval, watch max keep age/samples, `--kubernetes`, `--kubernetes-pod-label-allowlist-regex`, `--kubernetes-gpu-id-type`, and health listener endpoint.
* **Security scope:** Requires GPU device/driver access and optional kubelet socket mounts; restrict pod label export with `--kubernetes-pod-label-allowlist-regex`, pin `4.10.0` digests, verify metric renames on upgrade, and follow `SECURITY.md`.
* **Keybindings:** None; headless GPU telemetry DaemonSet/exporter.

---

## Developer Workflow Analysis

1. **Select counters and config:** Choose default or custom CSV collector fields and YAML settings for MIG vs. full-GPU nodes.
2. **Enable pod attribution safely:** Pair `--kubernetes` with `--kubernetes-pod-label-allowlist-regex` to avoid unbounded label cardinality.
3. **Check upgrade deltas:** Review metric renames and health listener changes before upgrading to `4.10.0` (DCGM `4.8.0`).
4. **Archive receipts:** Record `4.10.0` image digests and DCGM compatibility matrix inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,971` stars, `377` forks, `91` open issues, and `38` open PRs on `NVIDIA/dcgm-exporter` (`Apache-2.0`).
* **DCGM scrape latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go + native DCGM library DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `NVIDIA/dcgm-exporter`.
* **Supply-chain hygiene:** Ships `SECURITY.md`, `.gitleaks.toml`, `THIRD_PARTY_NOTICES`, Go `1.27.4`, Bazel lockfile (`MODULE.bazel.lock`), and NVIDIA distroless CC `v4.2.3`.
* **Metric renames and version coupling:** `4.10.0` introduces metric renames and health listener changes tied to DCGM `4.8.0`, creating alert/dashboard breakage risk during upgrades.
* **Hardware privilege and label leakage:** Requires GPU device access and can leak sensitive pod labels into Prometheus if `--kubernetes-enable-pod-labels` is enabled without `--kubernetes-pod-label-allowlist-regex`.

---

## Architectural Trade-offs and Limitations

* **Native DCGM binding vs. pure-Go/Rust:** Delivers authoritative NVIDIA telemetry via `go-dcgm` and `go-nvml`, but couples releases to native C/DCGM driver versions (`4.6.x`–`4.8.x`) and NVIDIA distroless images.
* **Vendor-specific scope:** Covers NVIDIA hardware exclusively; non-NVIDIA accelerators need separate exporters.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `1,971` stars, distroless CC `v4.2.3`. | Coupled to native DCGM `4.8.0` C libs. |
| MIG/NVLink/pod attribution; Go `1.27.4`. | Metric renames break dashboards on upgrades. |

| Opportunities | Threats |
| :--- | :--- |
| Standard AI/HPC GPU observability layer. | Unbounded pod-label cardinality if unfiltered. |
| YAML config + `configinspect` UX. | Vendor lock-in to NVIDIA GPU stack. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `NVIDIA DCGM Exporter` strictly as an optional external GPU telemetry **`Interop`** exporter with allowlisted pod labels and pinned DCGM version pairs (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | dcgm-exporter (`4.10.0`) | k8s-device-plugin | dra-driver-nvidia-gpu (`v0.5.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.4`) + DCGM | Go plugin | Go (`go 1.26.0`) | Pure Rust (`srx-verify`) |
| Primary role | GPU hardware telemetry | Legacy GPU allocation | DRA GPU & ComputeDomain | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb DCGM driver matrix upkeep, Prometheus storage for high-frequency GPU metrics, and dashboard migration during metric renames.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Collects fleet-wide NVIDIA GPU, MIG, NVSwitch, and NVLink telemetry mapped cleanly to Kubernetes pods.
* **SRE / operator:** Tracks XID errors, thermal throttling, and VRAM pressure across AI training nodes with hardened distroless builds (`4.10.0`).
* **Developer:** Attributes GPU utilization directly to training/inference pods in Grafana without node SSH access.
* **Switching costs and lock-in:** Moderate — DCGM metric names are embedded in dashboards and autoscaling alerts; main churn triggers are metric renames across major releases (`4.9.0` -> `4.10.0`) and DCGM driver mismatches.

---

## STRIDE Threat Model

| Category | Risk in dcgm-exporter (`4.10.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue pod scrapes raw `/metrics` | Enforce NetworkPolicy & TLS scrape auth |
| **Tampering** | Compromised DCGM image or counter CSV | Pin `4.10.0` distroless digest in `srx-verify` |
| **Repudiation** | Unrecorded metric/config change | Track YAML config & CSV hashes in GitOps |
| **Information Disclosure** | Pod labels leak tenant/job metadata | Enforce `--kubernetes-pod-label-allowlist-regex` |
| **Denial of Service** | High-frequency watch settings bloat TSDB | Cap collect interval & watch keep-samples |
| **Elevation of Privilege** | Broad GPU/host device permissions | Use distroless CC `v4.2.3` & minimal caps |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Metric rename breaks alerts | Medium | High | Blind GPU SLO alerts | Upgrade diff check | Update PromQL rules for `4.10.0` |
| DCGM version mismatch | High | Medium | Exporter crashloop on GPU nodes | Pod startup logs | Match exporter tag to host DCGM version |
| Pod label cardinality spike | Medium | Medium | Prometheus memory pressure | TSDB series alert | Restrict `--kubernetes-pod-label-allowlist-regex` |
| Startup config parse error | Low | Low | Node loses GPU telemetry | `configinspect` CI check | Validate YAML/CSV before rollout |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | AI/ML infrastructure teams, HPC operators, and Kubernetes SREs running NVIDIA GPU clusters. |
| **Positioning & Messaging** | Official NVIDIA hardware telemetry exporter for Prometheus powered by DCGM. |
| **Distribution & Acquisition Channels** | Distributed via `NVIDIA/dcgm-exporter` (`1,971` stars), NGC containers, Helm, and GPU Operator. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); backed by NVIDIA datacenter engineering. |
| **Sales Motion & Adoption Loop** | Bundled automatically with NVIDIA GPU Operator across Kubernetes AI clusters. |
| **Ecosystem, Partnerships & Moats** | Exclusive native DCGM `4.8.0` integration and distroless CC packaging. |
| **Retention, Expansion & Risks** | Metric renames between minor releases and hardware-vendor coupling. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave native C/DCGM exporters external.
* **Verified `Interop` configs:** Pin `4.10.0` digests and DCGM compatibility pairs inside `srx-verify` (`ADR-0008`).
* **Allowlisted attribution:** Mandate pod-label regex allowlists before exporting Kubernetes labels.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes NVIDIA DCGM Exporter Effective Today

* Offers the official **`Apache-2.0`** NVIDIA GPU telemetry exporter (`4.10.0`, `1,971` stars, `377` forks) on Go `1.27.4` and NVIDIA distroless CC `v4.2.3`, with DCGM `4.8.0`, YAML config support, MIG/NVLink coverage, `SECURITY.md`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps native DCGM exporters strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `4.10.0` digests and upgrade metric-rename checklists inside `srx-verify`.
* **Peer alignment:** Sits beside `k8s-device-plugin`, `dra-driver-nvidia-gpu`, and `gpu-operator`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Linking native C/NVIDIA DCGM shared libraries inside Sharbh's pure-Rust core runtime.
* Exporting unrestricted Kubernetes pod labels into shared telemetry pipelines.
* Rolling out major exporter upgrades without automated metric-rename validation.

---

## Primary Sources

* [NVIDIA/dcgm-exporter Repository (Apache-2.0)](https://github.com/NVIDIA/dcgm-exporter)
* [NVIDIA DCGM Exporter Documentation](https://docs.nvidia.com/datacenter/dcgm/latest/installation/install-dcgm-exporter.html)
* [dcgm-exporter `4.10.0` Release Notes](https://github.com/NVIDIA/dcgm-exporter/releases/tag/4.10.0)
* [dcgm-exporter `SECURITY.md`](https://github.com/NVIDIA/dcgm-exporter/blob/main/SECURITY.md)

---

## Cross-References

* [NVIDIA k8s-device-plugin Dossier](../k8s-device-plugin/README.md)
* [DRA Driver for NVIDIA GPUs Dossier](../dra-driver-nvidia-gpu/README.md)
* [NVIDIA GPU Operator Dossier](../gpu-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
