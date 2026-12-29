# OpenTelemetry eBPF Instrumentation (OBI)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [open-telemetry/opentelemetry-ebpf-instrumentation](https://github.com/open-telemetry/opentelemetry-ebpf-instrumentation)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `bpf/common/common.h` `SPDX-License-Identifier: Apache-2.0` verified)
* **Language / Stack:** **Go + C (eBPF)** (`module go.opentelemetry.io/obi`, `go 1.26.0`, toolchain `go1.27.4`, `github.com/cilium/ebpf v0.22.0`, `go.opentelemetry.io/otel v1.48.0`, `k8s.io/api v0.37.2`, `k8s.io/client-go v0.37.2`, `sigs.k8s.io/controller-runtime v0.25.3`) zero-code eBPF OpenTelemetry auto-instrumentation (`bpf/`, `bpfcore/`, `generictracer/`, `cmd/`, `pkg/`, `internal/`, `configs/`, `docs/`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenTelemetry eBPF Instrumentation (OBI)** (`open-telemetry/opentelemetry-ebpf-instrumentation`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-telemetry/opentelemetry-ebpf-instrumentation` | SPDX `Apache-2.0` | release `v1.0.1` | stars `659` | pushed `2026-12-29` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Collector/agent daemon (`cmd/`) configured via YAML (`configs/`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Repository `docs/` only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `659` stars, `266` forks, `233` open issues, and `64` open PRs on `open-telemetry/opentelemetry-ebpf-instrumentation` (`main` branch, HEAD `33d249983b` committed and pushed `2026-12-29`).
* **Verified releases:** Latest GA **`v1.0.1`** (`2026-12-11`), after **`v1.0.0`** (`2026-10-30`), `v1.0.0-rc.2` (`2026-10-16`), and `v0.15.2` (`2026-10-16`).
* **Live Security Advisories (`11`, Apr–May 2026):** `1` high Apr 2026 advisory patched in **`v0.8.0`** (`CVE-2026-41433`), plus `10` May 2026 advisories all patched in **`v0.9.0`** (`CVE-2026-45676` through `CVE-2026-45686`).
* **Distinction & governance:** Distinct upstream CNCF OpenTelemetry project from [beyla](../beyla/README.md) (`grafana/beyla`). Ships **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Zero-code eBPF auto-instrumentation (`bpf/`, `bpfcore/`, `generictracer/`):** Attaches CO-RE eBPF probes to Linux processes to capture OpenTelemetry traces and metrics without modifying application source code.
* **Pure `Apache-2.0` BPF header verification (`bpf/common/common.h`):** Explicitly declares `SPDX-License-Identifier: Apache-2.0`, matching the permissive root `LICENSE`.
* **Go eBPF loader (`github.com/cilium/ebpf v0.22.0`):** Manages probe attachment, ring buffers, and BPF maps from Go (`go 1.26.0`, toolchain `go1.27.4`).
* **OpenTelemetry SDK & receiver (`go.opentelemetry.io/otel v1.48.0`, receiver `v0.15.3`):** Emits OTLP signals aligned with `otel v1.48.0` and synchronized receiver `v0.15.3` (`#4553`).
* **Kubernetes metadata enrichment (`k8s.io/api v0.37.2`, `controller-runtime v0.25.3`):** Correlates captured network spans with Pods and Services using current `k8s.io/client-go v0.37.2`.
* **Legacy glob isolation (`v1.0.1`, `#4548`):** Isolated legacy glob matching paths cleanly in the `v1.0.1` GA patch release.
* **Privileged Java injection fix (`GHSA-8gmg-3w2q-65f4`, `CVE-2026-41433`, `v0.8.0`):** Remediated arbitrary host file overwrite via untrusted `TMPDIR` during privileged Java agent injection (`>= v0.4.0, < v0.8.0`).
* **Database parser crash fixes (`CVE-2026-45678`, `CVE-2026-45685`, `CVE-2026-45686`, `v0.9.0`):** Patched three `[high]` crashes in Postgres `BIND` parsing, MongoDB wire parsing, and Memcached payload length handling.
* **ELF, buffer, and map fixes (`CVE-2026-45676`, `45680`, `45681`, `45682`, `45684`, `v0.9.0`):** Patched `fastelf` crash, unbounded BPF metrics replay CPU DoS, `256`-byte vs `8KB` CPU-mismatch buffer, `CappedConcurrentHashMap` leak, and log enricher `writev` overread/overwrite.
* **Span & kernel disclosure fixes (`CVE-2026-45679`, `CVE-2026-45683`, `v0.9.0`):** Patched Redis error text leakage into span status (`[medium]`) and Java TLS `ioctl` kprobe kernel memory disclosure (`[low]`).
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `OBI` strictly as an optional external Linux eBPF telemetry **`Interop`** agent hard-gated at **`>= v0.9.0`** (prefer GA **`v1.0.1+`**) (`ADR-0008`).

```mermaid
flowchart LR
    Proc["Linux App Process"] -->|"CO-RE eBPF (cilium/ebpf)"| OBI["OBI Agent (v1.0.1+)"]
    OBI -->|"k8s.io v0.37.2 Enrich"| OTel["OTLP Collector (otel v1.48.0)"]
    Sharbh["Sharbh / srx-verify (OTLP Interop)"] --> OTel
```

---

## Release Notes and Feature Evolution

* **`v1.0.1` (`2026-12-11`, `main` `33d249983b`, pushed `2026-12-29`, `659` stars, `Apache-2.0`):** Isolated legacy glob matching (`#4548`) and prepared OBI `v1.0.1` plus receiver `v0.15.3` (`#4553`).
* **`v1.0.0` (`2026-10-30`):** First GA milestone following `v1.0.0-rc.2` (`2026-10-16`) and `v0.15.2` (`2026-10-16`).
* **`v0.9.0` (`2026-05`) & `v0.8.0` (`2026-04`):** Major security hardening releases patching all `10` May 2026 advisories (`CVE-2026-45676`..`45686`) and `CVE-2026-41433`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** YAML agent configs (`configs/`), command flags (`cmd/`), and OTLP exporter environment variables.
* **Minimum safe version:** Hard-gate at **`>= v0.9.0`** strictly; prefer GA **`v1.0.1+`** with receiver `v0.15.3`.
* **Trust scope:** Requires privileged Linux eBPF capabilities (`CAP_BPF`, `CAP_PERFMON`, or equivalent); verify no untrusted `TMPDIR` exposure and sanitize exported Redis/error span attributes.
* **Keybindings:** None; background telemetry daemon.

---

## Developer Workflow Analysis

1. **Confirm Linux & version floor:** Deploy **`v1.0.1+`** strictly on Linux clusters (blocking `< v0.9.0`).
2. **Configure OTLP export:** Point `configs/` exporters at an authenticated OTLP receiver (`v0.15.3` aligned).
3. **Restrict privileged scope:** Limit target process selection and disable unneeded protocol parsers or Java agent injection paths.
4. **Archive audit receipts:** Record agent digest, parser settings, and `>= v0.9.0` clearance inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `659` stars, `266` forks, `233` open issues, and `64` open PRs on `open-telemetry/opentelemetry-ebpf-instrumentation` (`Apache-2.0`).
* **CPU / latency overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (node-level Go + eBPF DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **High Apr 2026 advisory (`GHSA-8gmg-3w2q-65f4` / `CVE-2026-41433`, `2026-04-16`):** `>= v0.4.0, < v0.8.0` (**patched `v0.8.0`**) — privileged Java agent injection allowed arbitrary host file overwrite via untrusted `TMPDIR`.
* **3 High May 2026 parser advisories (`2026-05-12`, all patched `v0.9.0`):** `GHSA-pgvv-q3wf-mm9m` / `CVE-2026-45678` (Postgres `BIND` panic), `GHSA-j8p6-96vp-f3r9` / `CVE-2026-45685` (MongoDB wire panic), and `GHSA-43g7-cwr8-q3jh` / `CVE-2026-45686` (Memcached payload length overflow).
* **6 Medium May 2026 advisories (`2026-05-12`, all patched `v0.9.0`):** `CVE-2026-45676` (`fastelf` crash), `CVE-2026-45679` (Redis error text in spans), `CVE-2026-45680` (unbounded BPF metrics replay CPU DoS), `CVE-2026-45681` (`256`-byte buffer with `8KB` size), `CVE-2026-45682` (`CappedConcurrentHashMap` leak), and `CVE-2026-45684` (`writev` overread/overwrite).
* **1 Low May 2026 advisory (`2026-05-12`, patched `v0.9.0`):** `GHSA-fjq3-ffvr-vm46` / `CVE-2026-45683` (Java TLS `ioctl` kprobe kernel memory disclosure).
* **Governance gap:** Ships **no root `SECURITY.md`**, relying on parent OpenTelemetry org reporting channels while carrying `233` open issues.

---

## Architectural Trade-offs and Limitations

* **Zero-code visibility vs. privileged parser surface:** Parsing untrusted wire protocols (Postgres, MongoDB, Memcached, Redis) inside a privileged eBPF agent creates high crash/disclosure blast radius, demonstrated by the `11` Apr–May 2026 CVEs.
* **Linux-only runtime:** Requires modern Linux kernels with CO-RE eBPF support; does not instrument macOS or Windows processes natively.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust workspace (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`** (incl. BPF headers), GA `v1.0.1`. | `11` Apr–May 2026 advisories in `< v0.9.0`. |
| Official OpenTelemetry + `otel v1.48.0`. | `233` open issues; no root `SECURITY.md`. |

| Opportunities | Threats |
| :--- | :--- |
| Zero-code OTLP telemetry for Linux fleets. | Privileged parser bugs crashing agents. |
| Active velocity (`pushed 2026-12-29`). | Overlap/confusion with `grafana/beyla`. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `OBI` strictly as an optional external Linux eBPF observability **`Interop`** agent hard-gated at **`>= v0.9.0`** (prefer GA **`v1.0.1+`**) (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | OpenTelemetry OBI (`v1.0.1`) | Beyla (`v3.46.0`) | Security Profiles Operator (`v1.1.3`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go + C/eBPF (`go 1.26.0`) | Go + C/eBPF | Go + C/eBPF (`go 1.27.0`) | Pure Rust |
| Primary role | CNCF eBPF OTel agent | Grafana eBPF OTel agent | K8s seccomp/SELinux/AppArmor | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; real costs involve privileged agent security audits, OTLP backend ingestion, and rapid patching of kernel/parser CVEs.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Collects standardized OpenTelemetry traces and metrics across polyglot Linux services without embedding language SDKs.
* **SRE / operator:** Tracks `v1.0.1+` GA builds, isolates receiver `v0.15.3` versions, and blocks vulnerable `< v0.9.0` agents automatically.
* **Developer:** Receives automatic HTTP/DB observability spans via OTLP (`otel v1.48.0`) without code instrumentation.
* **Switching costs and lock-in:** Low — emits open OTLP telemetry compatible with any observability backend; migration friction centers on `configs/` selector rules and Grafana Beyla parity, and churn triggers include privileged parser CVE bursts or Linux-only constraints.

---

## STRIDE Threat Model

| Category | Risk in OpenTelemetry OBI (`v1.0.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthenticated OTLP ingestion | Enforce TLS/auth on OTLP collectors |
| **Tampering** | Java `TMPDIR` file overwrite (`CVE-2026-41433`) | Hard-block `< v0.8.0` & disable unused injection |
| **Repudiation** | Missing audit of active eBPF probes | Log agent digest & `configs/` in `srx-verify` |
| **Information Disclosure** | Redis spans (`45679`) & kprobe leak (`45683`) | Enforce **`>= v0.9.0`** (`v1.0.1+`) & scrub spans |
| **Denial of Service** | DB crashes & BPF replay CPU DoS (`45678`/`45680`/`45685`/`45686`) | Pin **`v1.0.1+`** & set cgroup CPU/RAM limits |
| **Elevation of Privilege** | Privileged host eBPF agent compromise | Run minimal capabilities & scope selectors |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Java `TMPDIR` overwrite (`< v0.8.0`) | Critical | Medium | Host root file overwrite | Version gate `< v0.8.0` | Upgrade **`v1.0.1+`** & audit host |
| DB wire parser crash (`< v0.9.0`) | High | High | Blind spot / DaemonSet loop | CrashLoopBackOff alert | Upgrade **`v1.0.1+`** |
| Unbounded BPF metrics CPU DoS | Medium | Medium | Node CPU contention | cgroup throttle metric | Upgrade **`v1.0.1+`** & cap limits |
| Sensitive Redis error in spans | Medium | Medium | Secret/query leak in backend | Span attribute scan | Upgrade **`v1.0.1+`** & scrub collector |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Observability teams seeking vendor-neutral CNCF zero-code eBPF telemetry. |
| **Positioning & Messaging** | OpenTelemetry-native eBPF auto-instrumentation with permissive `Apache-2.0` BPF code. |
| **Distribution & Acquisition Channels** | Distributed via `open-telemetry/opentelemetry-ebpf-instrumentation` (`659` stars) and CNCF. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); vendor-neutral OpenTelemetry governance. |
| **Sales Motion & Adoption Loop** | Adopted directly alongside OpenTelemetry Collectors (receiver `v0.15.3`). |
| **Ecosystem, Partnerships & Moats** | Upstream OpenTelemetry brand, `cilium/ebpf v0.22.0`, and `otel v1.48.0`. |
| **Retention, Expansion & Risks** | Heavy parser vulnerability surface (`11` CVEs in `< v0.9.0`) and `233` open issues. |

### Sharbh Counter-GTM Playbook

* **Zero privileged eBPF inside `srxd`:** Keep Linux eBPF agents strictly external to Sharbh's pure-Rust workspace.
* **Hard version gate:** Block `< v0.9.0` automatically and prefer GA **`v1.0.1+`** (`ADR-0008`).
* **Distinct peer tracking:** Track `open-telemetry/opentelemetry-ebpf-instrumentation` separately from `grafana/beyla`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OpenTelemetry eBPF Instrumentation Effective Today

* Active **`Apache-2.0`** CNCF OpenTelemetry GA agent (`659` stars, `266` forks, `v1.0.1`, pushed `2026-12-29`) shipping `Apache-2.0` eBPF headers (`bpf/common/common.h`), `cilium/ebpf v0.22.0`, `otel v1.48.0`, receiver `v0.15.3` (`#4553`), legacy glob isolation (`#4548`), and fixes for all `11` Apr–May 2026 advisories by `v0.9.0`.

### 2. How Sharbh Outperforms or Uses It

* **Advisory-gated `Interop`:** Hard-blocks `< v0.9.0` and pins GA **`v1.0.1+`** inside `srx-verify` (`ADR-0008`).
* **Out-of-process telemetry:** Sharbh exports standard OTLP without embedding privileged eBPF loaders.
* **Peer alignment:** Complements `beyla` and `security-profiles-operator`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Injecting privileged Java agents via untrusted `TMPDIR` paths (`CVE-2026-41433`).
* Parsing untrusted database wire protocols without panic-free bounds checks (`CVE-2026-45678`, `45685`, `45686`).
* Exporting raw database error strings inside distributed trace spans (`CVE-2026-45679`).

---

## Primary Sources

* [open-telemetry/opentelemetry-ebpf-instrumentation Repository (Apache-2.0)](https://github.com/open-telemetry/opentelemetry-ebpf-instrumentation)
* [OBI `v1.0.1` Release Notes](https://github.com/open-telemetry/opentelemetry-ebpf-instrumentation/releases/tag/v1.0.1)
* [`GHSA-8gmg-3w2q-65f4` / `CVE-2026-41433` Advisory](https://github.com/open-telemetry/opentelemetry-ebpf-instrumentation/security/advisories/GHSA-8gmg-3w2q-65f4)
* [`GHSA-pgvv-q3wf-mm9m` / `CVE-2026-45678` Advisory](https://github.com/open-telemetry/opentelemetry-ebpf-instrumentation/security/advisories/GHSA-pgvv-q3wf-mm9m)

---

## Cross-References

* [Grafana Beyla Dossier](../beyla/README.md)
* [Security Profiles Operator Dossier](../security-profiles-operator/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
