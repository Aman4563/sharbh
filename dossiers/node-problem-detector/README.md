# Node Problem Detector

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes/node-problem-detector](https://github.com/kubernetes/node-problem-detector)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`go 1.27.2`, `euank/go-kmsg-parser`, `coreos/go-systemd/v22`, `GoogleCloudPlatform/opentelemetry-operations-go/exporter/metric v0.55.0`, `cloud.google.com/go/monitoring v1.24.3`, `avast/retry-go/v4`) per-node Kubernetes health daemon (`cmd/options/options.go`, `pkg/problemdaemon`, `pkg/exporters`, `pkg/types`, `config/`, `deployment/`, `docs/`, `test/`, `vendor/`, `Dockerfile`, `Dockerfile.windows`, `SECURITY.md`, `SECURITY_CONTACTS`, `CHANGELOG.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Node Problem Detector** (`kubernetes/node-problem-detector`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes/node-problem-detector` | SPDX `Apache-2.0` | release `v1.37.0` | stars `3488` | pushed `2026-12-21` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Node daemon binary configured via flags (`cmd/options/options.go`); runs standalone or as a DaemonSet. |
| **TUI** | None | Headless node-health daemon only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Cluster infrastructure daemon; no bundled IDE extension. |
| **Web** | None | Docs live in `docs/` and `README.md`; exports metrics over HTTP/Prometheus. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,488` stars, `712` forks, `14` open issues, and `19` open PRs on `kubernetes/node-problem-detector` (`master` branch, HEAD `e63a17cc21` committed `2026-12-17`, pushed `2026-12-21`).
* **Verified releases:** Latest **`v1.37.0`** (`2026-10-14`), alongside synchronized maintenance releases `v1.36.1`, `v1.35.4`, and `v1.34.5` (all `2026-10-14`).
* **Key flags (`cmd/options/options.go`):** `--enable-k8s-exporter` (default `true`), `--event-namespace`, `--hostname-override`, `--qps`, `--burst`, `--server-port` (`0` disables), `--server-address`, `--prometheus-port` (`0` disables), `--prometheus-address`, `--apiserver-override`, `--version`.
* **Security reporting note:** Ships both **`SECURITY.md`** and **`SECURITY_CONTACTS`**; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Pluggable problem daemons (`pkg/problemdaemon`, `config/`):** Monitors kernel logs (`go-kmsg-parser`), systemd journal (`coreos/go-systemd/v22`), hardware faults, container runtime stalls, and custom plugin monitor scripts.
* **Dual Kubernetes Problem API (`pkg/exporters`):** Reports permanent node faults as `NodeCondition` objects and transient faults as Kubernetes `Event` objects.
* **Custom plugin monitor scheduling (`v1.37.0`):** Supports per-rule `invoke_interval` (`#1320`) so expensive health checks run at independent intervals.
* **OpenTelemetry metrics pipeline (`v1.37.0`):** Replaced OpenCensus with OpenTelemetry (`opentelemetry-operations-go/exporter/metric v0.55.0`, `#1297`) while keeping Prometheus metric names unchanged.
* **Expanded memory signals (`v1.37.0`):** Added zswap metrics (`memory/zswap_bytes_used`) for compressed swap pressure visibility.
* **Managed-cloud default addon:** Runs by default in GKE and as part of the AKS Linux Extension; pairs with external remedy controllers (for example, node cordon/drain operators).
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Node Problem Detector` strictly as an optional external Kubernetes node-health **`Interop`** daemon (`ADR-0008`).

```mermaid
flowchart LR
    Node["Kernel / systemd / Custom Plugins"] --> NPD["node-problem-detector (v1.37.0)"]
    NPD -->|"NodeCondition / Event"| API["Kubernetes API Server"]
    NPD -->|"OTel / Prometheus"| Obs["Metrics Backend"]
    API --> Remedy["External Remedy System"]
    Sharbh["Sharbh / srx-verify (Node Interop)"] --> NPD
```

---

## Release Notes and Feature Evolution

* **`v1.37.0` (`2026-10-14`, pushed `2026-12-21`, `3,488` stars, `Apache-2.0`):** Replaced OpenCensus with OpenTelemetry metrics export while keeping Prometheus metric names unchanged (`#1297`), added per-rule `invoke_interval` for custom plugin monitors (`#1320`), and added zswap metrics (`memory/zswap_bytes_used`).
* **`v1.36.1`, `v1.35.4`, & `v1.34.5` (`2026-10-14`):** Synchronized maintenance releases updating Go `1.26.7`, gRPC `v1.82.1`, and matching Kubernetes client libraries (`v0.36.4`, `v0.35.8`, `v0.34.11`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** DaemonSet manifests in `deployment/`, monitor rule JSON files in `config/`, and CLI flags in `cmd/options/options.go`.
* **Key flags:** `--enable-k8s-exporter` (`true`), `--event-namespace`, `--hostname-override`, `--qps`, `--burst`, `--server-port`, `--server-address`, `--prometheus-port`, `--prometheus-address`.
* **Security scope:** Requires privileged host mounts (read-only kernel log/journal access), so isolate custom plugin scripts, restrict Node status patch RBAC to the local node, pin `v1.37.0` digests, and follow `SECURITY.md` / `SECURITY_CONTACTS`.
* **Keybindings:** None; headless Kubernetes DaemonSet.

---

## Developer Workflow Analysis

1. **Select monitor configs:** Choose built-in kernel/runtime configs or author custom plugin rules with explicit `invoke_interval`.
2. **Deploy DaemonSet:** Apply `deployment/` manifests with scoped RBAC and Prometheus scrape settings.
3. **Wire alerting and remedies:** Route `NodeCondition` values and events to alerting or automated drain controllers.
4. **Archive receipts:** Record `v1.37.0` digests and rule config hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,488` stars, `712` forks, `14` open issues, and `19` open PRs on `kubernetes/node-problem-detector` (`Apache-2.0`).
* **Fault detection latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (per-node Go DaemonSet container).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `kubernetes/node-problem-detector`.
* **Security maintenance:** Active multi-branch patching (`v1.34.5`, `v1.35.4`, `v1.36.1`, `v1.37.0`) with Go `1.27.2` on `master`, plus `SECURITY.md` and `SECURITY_CONTACTS`.
* **Host-privilege blast radius:** Needs read access to kernel ring buffer (`/dev/kmsg`), systemd journal, and host paths, so any custom plugin script bug executes with elevated host visibility.
* **Alert fatigue and flapping:** Poorly tuned regex log matchers can emit noisy `NodeCondition` flaps that trigger cascading drains via external remedy systems.

---

## Architectural Trade-offs and Limitations

* **Detection only vs. remediation:** NPD reports problems cleanly via `NodeCondition` and `Event` but delegates cordon, drain, and reboot actions to external remedy systems.
* **Host-log scraping vs. structured eBPF:** Regex log parsing is portable across Linux/Windows (`Dockerfile.windows`) but brittle across kernel log format changes.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `3,488` stars, `14` open issues. | Requires privileged host mounts per node. |
| Default GKE/AKS addon; OTel migration done. | Regex log rules flap if poorly tuned. |

| Opportunities | Threats |
| :--- | :--- |
| Custom plugin rules with `invoke_interval`. | Misconfigured remedy loops cause node storms. |
| Unified Prometheus + OTel export pipeline. | Overlap with cloud provider host health checks. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Node Problem Detector` strictly as an optional external Kubernetes node-health **`Interop`** daemon with scoped RBAC and tested rule configs (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Node Problem Detector (`v1.37.0`) | node-exporter | dcgm-exporter (`4.10.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27.2`) | Go DaemonSet | Go (`go 1.27.4`) | Pure Rust (`srx-verify`) |
| Primary role | Fault detection (`NodeCondition`) | Host OS metrics | GPU hardware telemetry | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb per-node DaemonSet overhead, custom rule curation, and API-server event volume.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Exposes silent kernel, disk, and runtime failures as standard `NodeCondition` objects across GKE, AKS, and self-managed fleets.
* **SRE / operator:** Tunes custom plugin rules (`invoke_interval`) and correlates OTel/Prometheus metrics before automated drains trigger.
* **Developer:** Sees node fault events explain sudden pod evictions without SSH access to cluster nodes.
* **Switching costs and lock-in:** Low — uses standard Kubernetes `NodeCondition` and `Event` APIs; main churn triggers are bespoke custom plugin scripts and downstream remedy controller mappings.

---

## STRIDE Threat Model

| Category | Risk in Node Problem Detector (`v1.37.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Pod impersonates another node's status | Enforce NodeRestriction & node-scoped RBAC |
| **Tampering** | Malicious ConfigMap modifies plugin script | Sign/review `config/` rules in GitOps pipeline |
| **Repudiation** | Unrecorded rule change flips conditions | Track rule digests & `v1.37.0` in `srx-verify` |
| **Information Disclosure** | Kernel/journal events leak host secrets | Scrub sensitive log tokens & limit event RBAC |
| **Denial of Service** | Event storm overwhelms API server | Tune `--qps`, `--burst`, & `invoke_interval` |
| **Elevation of Privilege** | Custom plugin escapes host mount | Run read-only rootfs & minimal Linux capabilities |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Flapping `NodeCondition` | High | Medium | Cascading drains across nodes | Condition transition alert | Refine regex & disable auto-drain temporarily |
| Event API flood | Medium | Medium | API server latency spike | `--qps` throttle metrics | Raise deduplication window & throttle `--burst` |
| Broken custom plugin | Low | Medium | Missing node fault signal | Plugin exit status metric | Fix script & verify `invoke_interval` |
| Kernel log format drift | Medium | Low | Silent missed hardware fault | Periodic fault-injection test | Update `config/` matchers for kernel version |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SRE and platform teams operating production Kubernetes Linux and Windows node fleets. |
| **Positioning & Messaging** | Standard upstream Kubernetes daemon making invisible node faults visible to scheduling layers. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes/node-problem-detector` (`3,488` stars), GKE addon, and AKS extension. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); maintained under the `kubernetes` org. |
| **Sales Motion & Adoption Loop** | Enabled by default on major managed Kubernetes services and standard Helm stacks. |
| **Ecosystem, Partnerships & Moats** | Official `kubernetes` org governance, `712` forks, multi-branch CVE patching. |
| **Retention, Expansion & Risks** | Native cloud health checks overlap on managed nodes; custom rule upkeep remains manual. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave node daemons external.
* **Verified `Interop` configs:** Pin `v1.37.0` digests and custom rule hashes inside `srx-verify` (`ADR-0008`).
* **Guardrailed telemetry:** Keep OTel/Prometheus export separate from automated drain authority.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Node Problem Detector Effective Today

* Offers the official **`Apache-2.0`** Kubernetes node fault daemon (`v1.37.0`, `3,488` stars, `712` forks, `14` open issues) with OpenTelemetry export, per-rule `invoke_interval`, zswap metrics, multi-branch patching, `SECURITY.md`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps DaemonSet health daemons strictly out-of-process (`ADR-0008`).
* **Pin receipts:** Tracks `v1.37.0` digests and rule configurations inside `srx-verify`.
* **Peer alignment:** Sits beside `dcgm-exporter`, `dra-driver-nvidia-gpu`, and `autoscaler`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Coupling raw regex kernel log scraping into an ADE core runtime.
* Executing unreviewed custom plugin scripts inside privileged host-mounted pods.
* Triggering automated drains directly from untuned transient log patterns.

---

## Primary Sources

* [kubernetes/node-problem-detector Repository (Apache-2.0)](https://github.com/kubernetes/node-problem-detector)
* [node-problem-detector `v1.37.0` Release Notes](https://github.com/kubernetes/node-problem-detector/releases/tag/v1.37.0)
* [node-problem-detector `SECURITY.md`](https://github.com/kubernetes/node-problem-detector/blob/master/SECURITY.md)
* [node-problem-detector `cmd/options/options.go`](https://github.com/kubernetes/node-problem-detector/blob/master/cmd/options/options.go)

---

## Cross-References

* [NVIDIA DCGM Exporter Dossier](../dcgm-exporter/README.md)
* [DRA Driver for NVIDIA GPUs Dossier](../dra-driver-nvidia-gpu/README.md)
* [Kubernetes Cluster Autoscaler Dossier](../autoscaler/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
