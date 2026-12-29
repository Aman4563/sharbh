# Tracee

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [aquasecurity/tracee](https://github.com/aquasecurity/tracee) | [Tracee Docs](https://aquasecurity.github.io/tracee/latest)
* **Access & License:** Mixed — **`Apache-2.0`** userspace (`LICENSE`, `NOTICE`) + **`GPL-2.0`** eBPF kernel program (`pkg/ebpf/c/tracee.bpf.c` declares `SPDX-License-Identifier: GPL-2.0`). Zero code, eBPF C, or signatures copied into Sharbh.
* **Language / Stack:** **Go** (`go 1.26.3`, toolchain `go1.26.5`, `containerd/containerd/v2 v2.3.5`, `google/cel-go v0.29.0`, `IBM/fluent-forward-go v0.3.0`, `Masterminds/sprig/v3`) + **eBPF C** Linux runtime security and forensics daemon (`cmd/`, `pkg/`, `detectors/`, `signatures/`, `embedded-ebpf.go`, `embedded-lsmsupport.go`, `deploy/`, `SECURITY.md`, `RELEASING.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Tracee** (`aquasecurity/tracee`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `aquasecurity/tracee` | SPDX `Apache-2.0` | release `v0.24.1` | stars `4720` | pushed `2026-12-24` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Runtime security and forensics daemon CLI (`cmd/`, `deploy/`). |
| **TUI** | None | Streaming event output only; no interactive terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Kernel runtime security daemon; no bundled IDE extension. |
| **Web** | None | Docs hosted at `aquasecurity.github.io/tracee/latest`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `4,720` stars, `527` forks, `114` open issues, and `22` open PRs on `aquasecurity/tracee` (`main` branch, HEAD `2f9dc40c20` committed `2026-09-29`, pushed `2026-12-24`).
* **Verified releases:** Latest **`v0.24.1`** (`2025-11-19`), after `v0.24.0` (`2025-11-14`), `v0.23.2` (`2025-07-18`), and `v0.23.1` (`2025-04-02`); ~13-month release tag gap relative to `2026-12-29`.
* **License boundary (`pkg/ebpf/c/tracee.bpf.c`):** Header explicitly states that the eBPF file is licensed under **`GPL-2.0`**, separate from the **`Apache-2.0`** userspace Go codebase.
* **Security reporting note:** Ships **`SECURITY.md`** and `NOTICE`; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **eBPF syscall & LSM event capture (`pkg/ebpf/c/tracee.bpf.c`, `embedded-ebpf.go`):** Attaches eBPF probes inside Linux kernels to emit factual system-activity events and runtime forensics with minimal app instrumentation.
* **Behavioral detectors & signatures (`detectors/`, `signatures/`):** Evaluates captured event streams against threat-detection rules to flag suspicious behavioral patterns.
* **Embedded LSM capability probe (`embedded-lsmsupport.go`):** Checks Linux Security Module (LSM) BPF availability at startup before enabling LSM hooks.
* **Container-aware enrichment (`containerd/v2 v2.3.5`):** Correlates host kernel events with container metadata and Kubernetes workload context.
* **CEL filtering & forwarding (`cel-go v0.29.0`, `fluent-forward-go`):** Supports flexible event filtering and structured forwarding to SIEM or log pipelines.
* **Strict copyleft isolation:** Because `tracee.bpf.c` is `GPL-2.0`, Sharbh treats Tracee purely as an out-of-process external Linux runtime-security **`Interop`** daemon (matching `falco` and `tetragon`).
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust (`Apache-2.0`) and classifies `Tracee` strictly as an optional external runtime-security **`Interop`** daemon (`ADR-0008`).

```mermaid
flowchart LR
    Kernel["Linux Kernel (Syscalls / LSM)"] --> BPF["tracee.bpf.c (GPL-2.0)"]
    BPF --> Daemon["tracee Userspace (Apache-2.0, v0.24.1)"]
    Daemon --> Sigs["Detectors / Signatures / CEL"]
    Sigs --> Sink["SIEM / Fluent Forward / Alerts"]
    Sharbh["Sharbh / srx-verify (Security Interop)"] --> Daemon
```

---

## Release Notes and Feature Evolution

* **`v0.24.1` (`2025-11-19`, pushed `2026-12-24`, `4,720` stars, `Apache-2.0` + `GPL-2.0` eBPF):** Per-architecture container images (`x86_64`, `aarch64`) on `docker.io/aquasec/tracee:0.24.1`; latest tagged release (~13-month tag gap as of `2026-12-29`).
* **`v0.24.0` (`2025-11-14`), `v0.23.2` (`2025-07-18`), & `v0.23.1` (`2025-04-02`):** Incremental runtime security releases; `main` HEAD `2f9dc40c20` landed `2026-09-29` with `go 1.26.3` / toolchain `go1.26.5`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Kubernetes manifests in `deploy/`, signature/detector directories (`signatures/`, `detectors/`), and daemon CLI flags (`cmd/`).
* **Key settings:** Event scope/filters (CEL expressions), container runtime socket paths, LSM support detection, and Fluent Forward / JSON output sinks.
* **Security scope:** Requires privileged Linux eBPF capabilities (`CAP_BPF`/`CAP_SYS_ADMIN` or privileged container); isolate Tracee from untrusted workloads, keep **`GPL-2.0`** eBPF artifacts strictly external to Sharbh builds, pin `v0.24.1` digests, and follow `SECURITY.md`.
* **Keybindings:** None; headless runtime security daemon.

---

## Developer Workflow Analysis

1. **Verify kernel prerequisites:** Check BTF/CO-RE and LSM hook support against Tracee's prerequisites guide.
2. **Deploy per-node daemon:** Install `deploy/` manifests with scoped output sinks and explicit event filters.
3. **Review alerts and tune noise:** Filter benign CI/build syscalls using CEL expressions to avoid SIEM flood.
4. **Archive receipts:** Record `v0.24.1` image digests and `GPL-2.0` eBPF boundary note inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `4,720` stars, `527` forks, `114` open issues, and `22` open PRs on `aquasecurity/tracee` (`Apache-2.0` userspace / `GPL-2.0` eBPF).
* **Syscall overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (privileged external Go + eBPF DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `aquasecurity/tracee`.
* **Mixed-license compliance trap:** Root `LICENSE` is `Apache-2.0`, so naive SBOM scans can miss that `pkg/ebpf/c/tracee.bpf.c` is `GPL-2.0`.
* **Release tag lag:** Latest tag `v0.24.1` shipped `2025-11-19` (~13 months before `2026-12-29`), even though `main` received commits through `2026-09-29` and repo pushes through `2026-12-24`.
* **Privileged DaemonSet risk:** Runs with broad kernel tracing privileges and can generate high SIEM ingestion volume if noisy syscalls go unfiltered.

---

## Architectural Trade-offs and Limitations

* **Tracee vs. Falco vs. Tetragon:** Tracee focuses strongly on Linux forensics and syscall/signature tracing, while Falco (CNCF Graduated) has a broader rule ecosystem and Tetragon emphasizes inline eBPF enforcement.
* **Linux-only eBPF scope:** Requires modern Linux kernels; macOS/Windows hosts cannot run native eBPF probes.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust `Apache-2.0` core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`** userspace, `4,720` stars, `SECURITY.md`. | `GPL-2.0` eBPF file (`tracee.bpf.c`) boundary. |
| Rich forensics, LSM checks, & CEL filtering. | ~13-month tag gap (`v0.24.1`); `114` issues. |

| Opportunities | Threats |
| :--- | :--- |
| Deep container/host forensic event streams. | Competition from `falco` and `tetragon`. |
| Fluent Forward & SIEM ecosystem hooks. | Privileged agent escape or high event volume. |

* **Strategic takeaway:** Keep `Tracee` strictly as an optional external out-of-process runtime-security **`Interop`** daemon with zero **`GPL-2.0`** code copied into Sharbh (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Tracee (`v0.24.1`) | Falco | Tetragon | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` + `GPL-2.0` eBPF | **`Apache-2.0`** (CNCF) | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go + eBPF C | C++ / Go + eBPF | Go + eBPF | Pure Rust (`srx-verify`) |
| Primary role | Runtime forensics & alerts | Threat detection rules | eBPF tracing & enforcement | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license; teams absorb privileged DaemonSet ops, kernel BTF compatibility checks, and SIEM log ingestion costs.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Runs container-aware Linux runtime security tracing across Kubernetes nodes without modifying application binaries.
* **SRE / operator:** Captures forensic syscall timelines during incident response and forwards filtered events via Fluent Forward.
* **Developer:** Diagnoses unexpected file/network/exec behavior in Linux staging containers using targeted CEL filters.
* **Switching costs and lock-in:** Moderate — custom behavioral signatures and downstream SIEM parsers take effort to port to `falco` or `tetragon`; primary churn triggers are the ~13-month `v0.24.1` tag gap and Linux-only kernel requirements.

---

## STRIDE Threat Model

| Category | Risk in Tracee (`v0.24.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged event sink receives fake logs | Authenticate Fluent Forward / TLS output sinks |
| **Tampering** | Copyleft `GPL-2.0` leak or unpinned image | Keep out-of-process & pin `v0.24.1` digest |
| **Repudiation** | Missing forensic trail during incident | Forward signed/immutable events to external SIEM |
| **Information Disclosure** | Event args capture secrets/env vars | Scrub sensitive argv/env fields before export |
| **Denial of Service** | Unfiltered syscall storm saturates CPU | Scope event sets with tight CEL filters |
| **Elevation of Privilege** | Privileged eBPF DaemonSet compromised | Restrict host mounts & drop unneeded caps |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `GPL-2.0` source contamination | Critical | Low | License violation | Clean-room license audit | Never copy eBPF C/rules into Sharbh |
| Unfiltered SIEM flood | Medium | High | High ingestion cost / drop | Event drop counters | Narrow event scope & CEL filters |
| Tag lag CVE exposure | Medium | Medium | Outdated container image | Image CVE scan | Monitor `main` or evaluate `falco`/`tetragon` |
| Kernel BTF mismatch | Low | Medium | Daemon fails probe attach | Startup logs | Upgrade kernel or verify CO-RE support |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native security engineers and SOC teams securing Linux Kubernetes fleets. |
| **Positioning & Messaging** | Open-source eBPF runtime security and forensics from Aqua Security. |
| **Distribution & Acquisition Channels** | Distributed via `aquasecurity/tracee` (`4,720` stars), Docker Hub, and Helm. |
| **Pricing, Packaging & Monetization** | Free OSS (`Apache-2.0` + `GPL-2.0` eBPF); feeds Aqua Security commercial platform. |
| **Sales Motion & Adoption Loop** | Bottom-up OSS adoption for Linux runtime visibility and incident forensics. |
| **Ecosystem, Partnerships & Moats** | Aqua Security brand, `4,720` stars, and deep forensic syscall heritage. |
| **Retention, Expansion & Risks** | Strong competition from CNCF-backed `falco` and `tetragon`, plus ~13m tag lag. |

### Sharbh Counter-GTM Playbook

* **Clean-room `Apache-2.0` discipline:** Zero `GPL-2.0` eBPF code copied into Sharbh core.
* **Verified `Interop` receipts:** Pin `v0.24.1` digests and flag the mixed-license boundary inside `srx-verify` (`ADR-0008`).
* **Least-privilege eventing:** Scrub secret arguments before forwarding runtime logs.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Tracee Effective Today

* Offers a widely adopted Linux eBPF runtime security and forensics daemon (`v0.24.1`, `4,720` stars, `527` forks) with LSM probes, container metadata enrichment, CEL filtering, Fluent Forward export, `SECURITY.md`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Runs strictly out-of-process beside `falco` and `tetragon` (`ADR-0008`).
* **License-boundary tracking:** Explicitly records the `GPL-2.0` `tracee.bpf.c` boundary inside `srx-verify`.
* **Cross-platform core:** Sharbh remains pure Rust across desktop, CLI, and server surfaces without requiring Linux eBPF privileges.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Mixing `GPL-2.0` kernel source files inside an `Apache-2.0` repository without unmistakable top-level license flags.
* Leaving tagged releases ~13 months behind active repository pushes.
* Running privileged kernel tracers inside an ADE's core runtime process.

---

## Primary Sources

* [aquasecurity/tracee Repository (Apache-2.0 / GPL-2.0 eBPF)](https://github.com/aquasecurity/tracee)
* [Tracee Documentation](https://aquasecurity.github.io/tracee/latest)
* [Tracee `v0.24.1` Release Notes](https://github.com/aquasecurity/tracee/releases/tag/v0.24.1)
* [Tracee `pkg/ebpf/c/tracee.bpf.c` (`GPL-2.0` Header)](https://github.com/aquasecurity/tracee/blob/main/pkg/ebpf/c/tracee.bpf.c)

---

## Cross-References

* [Falco Dossier](../falco/README.md)
* [Tetragon Dossier](../tetragon/README.md)
* [pwru Dossier](../pwru/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
