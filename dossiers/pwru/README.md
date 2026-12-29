# pwru

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [cilium/pwru](https://github.com/cilium/pwru)
* **Access & License:** Mixed — **`Apache-2.0`** userspace (`LICENSE`) + **`GPL-2.0-only OR BSD-2-Clause`** eBPF kernel code (`bpf/kprobe_pwru.c`). Zero eBPF C code copied into Sharbh.
* **Language / Stack:** **C + Go** (`go 1.26.0`, `cilium/ebpf v0.22.0`, `cloudflare/cbpfc`, `jsimonetti/rtnetlink/v2 v2.3.0`, `leonhwangprojects/bice v0.1.3`, `Asphaltt/mybtf`, `cheggaaa/pb/v3`) eBPF-based Linux kernel networking debugger (`main.go`, `bpf/`, `internal/`, `libpcap/`, `actions/`, `docs/`, `KNOWN_ISSUES.md`, `vendor/`, `Dockerfile`, `Makefile`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **pwru** (`cilium/pwru`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `cilium/pwru` | SPDX `Apache-2.0` | release `v1.0.12` | stars `3872` | pushed `2026-12-25` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Interactive/streaming Linux packet-tracing CLI (`main.go`) plus Kubernetes node helper script (`v1.0.12`). |
| **TUI** | None | Streaming stdout traces; no full-screen terminal UI. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Kernel network debugger; no bundled IDE extension. |
| **Web** | None | Docs live in `docs/` and `README.md`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `3,872` stars, `233` forks, `34` open issues, and `5` open PRs on `cilium/pwru` (`main` branch, HEAD `06266f12a7` committed `2026-12-15`, pushed `2026-12-25`).
* **Verified releases:** Latest **`v1.0.12`** (`2026-07-13`), after `v1.0.11` (`2026-01-30`), `v1.0.10` (`2025-08-14`), and `v1.0.9` (`2024-10-24`).
* **Verified flags (`README.md`, release notes):** `--output-skb` (kernel `>= 5.9`), `--backend=kprobe-multi` (kernel `>= 5.18`), `--filter-trace-xdp`, `--output-skb-metadata`, `--output-xdp-metadata`, `--filter-track-bpf-helpers`, `--output-bpfmap`.
* **Security reporting note:** **No root `SECURITY.md` observed**; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Kernel packet-path tracing (`bpf/kprobe_pwru.c`):** Attaches eBPF kprobes and kprobe-multi hooks (`cilium/ebpf v0.22.0`) to follow packets across Linux networking functions and expose where packets are dropped.
* **pcap/libpcap-style filtering (`libpcap/`, `cloudflare/cbpfc`):** Compiles familiar pcap expressions directly into eBPF filter bytecode for low-overhead selective tracing.
* **Custom SKB and XDP metadata (`v1.0.10`):** Allows operators to choose exact kernel struct fields via `--output-skb-metadata` and `--output-xdp-metadata` (`#509`).
* **BPF map operation tracing (`v1.0.11`):** Supports `--filter-track-bpf-helpers --output-bpfmap` (`#453`, `#632`) to debug XDP/TC eBPF datapath state transitions.
* **Drop-reason visibility (`v1.0.9`):** Captures `sk_skb_reason_drop()` codes alongside XDP libpcap filter fixes.
* **Kernel & `debugfs` requirements:** Needs Linux kernel `>= 5.3` (`>= 5.9` for `--output-skb`, `>= 5.18` for `--backend=kprobe-multi`) and optional `/sys/kernel/debug` (`debugfs`).
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies `pwru` strictly as an optional external Linux kernel networking diagnostics **`Interop`** CLI (`ADR-0008`).

```mermaid
flowchart LR
    CLI["pwru (v1.0.12)"] -->|"cilium/ebpf + cbpfc"| Kprobes["kprobe / kprobe-multi / XDP"]
    Kprobes --> Kernel["Linux Net Stack (SKB / BPF Maps)"]
    Kernel -->|"Drop Reasons + Metadata"| Out["Packet Trace Output"]
    Sharbh["Sharbh / srx-verify (Net Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v1.0.12` (`2026-07-13`, pushed `2026-12-25`, `3,872` stars, `Apache-2.0` + dual `GPL-2.0-only OR BSD-2-Clause` BPF):** Split the Kubernetes node runner script into its own file (`#646`) and switched byte-order helpers to Go stdlib `binary.NativeEndian` (`#648`).
* **`v1.0.11` (`2026-01-30`):** Added BPF map operation tracing via `--output-bpfmap` and `--filter-track-bpf-helpers` (`#453`, `#632`).
* **`v1.0.10` (`2025-08-14`):** Added customizable `--output-skb-metadata` and `--output-xdp-metadata` output (`#509`).
* **`v1.0.9` (`2024-10-24`):** Fixed libpcap filtering for XDP tracing (`--filter-trace-xdp`, `#439`) and added `sk_skb_reason_drop()` drop reasons (`#430`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Stateless CLI flags (`main.go`) plus kernel requirements documented in `README.md` and `KNOWN_ISSUES.md`.
* **Key flags:** `--backend=kprobe-multi`, `--output-skb`, `--output-skb-metadata`, `--output-xdp-metadata`, `--filter-trace-xdp`, `--filter-track-bpf-helpers`, `--output-bpfmap`.
* **Security scope:** Requires root/eBPF capabilities (`CAP_BPF`/`CAP_PERFMON`/`CAP_SYS_ADMIN`) and optional `debugfs`; run only during bounded troubleshooting windows, pin `v1.0.12` digests, and note **no root `SECURITY.md` observed**.
* **Keybindings:** None; CLI packet tracer.

---

## Developer Workflow Analysis

1. **Confirm kernel version:** Verify Linux kernel `>= 5.3` (`>= 5.18` for `kprobe-multi`) and `debugfs` availability.
2. **Apply narrow pcap filter:** Run `pwru --filter-trace-xdp 'host 1.1.1.1'` or `--output-bpfmap` to keep overhead bounded.
3. **Locate drop site:** Inspect kernel function names and `sk_skb_reason_drop()` reasons to isolate iptables, TC, or Cilium drops.
4. **Archive receipts:** Save filtered trace logs and `v1.0.12` digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `3,872` stars, `233` forks, `34` open issues, and `5` open PRs on `cilium/pwru` (`Apache-2.0` / dual BPF).
* **Kernel probe latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (on-demand Linux eBPF CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `cilium/pwru`.
* **High host privilege required:** Attaches kprobes directly to the live Linux kernel networking stack; improper use or bugs on older kernels can degrade packet throughput.
* **No root `SECURITY.md`:** Relies on Cilium org security reporting without a local `SECURITY.md` file inside the repository root.
* **Linux kernel matrix caveats:** Features depend on specific kernel thresholds (`5.3`, `5.9`, `5.18`) and documented edge cases in `KNOWN_ISSUES.md`.

---

## Architectural Trade-offs and Limitations

* **`pwru` vs. Retina vs. tcpdump:** `tcpdump` captures payloads at interfaces while `pwru` reveals exact kernel drop functions; `retina` runs continuously as a fleet-wide observability DaemonSet.
* **On-demand CLI vs. always-on daemon:** Zero idle cost when not running, but lacks historical dashboards or Prometheus alerting.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`** userspace (`BSD-2` alt on BPF). | Linux-only; requires root/eBPF + `debugfs`. |
| `3,872` stars; pcap filters + BPF map trace. | No root `SECURITY.md`; ad-hoc CLI only. |

| Opportunities | Threats |
| :--- | :--- |
| Fastest triage for Cilium/iptables drops. | Broad tracing can slow busy nodes. |
| Pairs with `cilium` and `retina`. | Kernel struct drift across distros. |

* **Strategic takeaway:** Keep `pwru` strictly as an optional on-demand Linux kernel debugging **`Interop`** CLI with narrow pcap filters (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | pwru (`v1.0.12`) | Retina (`v1.3.6`) | Tracee (`v0.24.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | `Apache-2.0` + `GPL-2.0/BSD-2` | **`MIT`** | `Apache-2.0` + `GPL-2.0` | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | C + Go (`go 1.26.0`) | Go (`go 1.26.12`) | Go + eBPF | Pure Rust (`srx-verify`) |
| Primary role | Kernel packet drop debug | Fleet net observability | Runtime forensics | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` OSS license; zero always-on daemon cost, with operator time spent verifying kernel compatibility and running bounded debug sessions.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Traces dropped packets through Linux iptables, TC, XDP, and Cilium eBPF programs on Kubernetes nodes (`v1.0.12`).
* **SRE / operator:** Pinpoints live connectivity failures fast using pcap filters and `sk_skb_reason_drop()` output without rebooting nodes.
* **Developer:** Debugs custom XDP/TC eBPF programs and BPF map updates (`--output-bpfmap`) directly on Linux dev machines.
* **Switching costs and lock-in:** Low — stateless on-demand diagnostic CLI with familiar libpcap syntax; primary churn triggers are kernel version incompatibilities (`KNOWN_ISSUES.md`) and host-access restrictions.

---

## STRIDE Threat Model

| Category | Risk in pwru (`v1.0.12`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthorized debug pod runs on node | Restrict ephemeral debug pods via RBAC |
| **Tampering** | Unpinned binary loaded with `CAP_BPF` | Verify `v1.0.12` digest inside `srx-verify` |
| **Repudiation** | Untracked production packet tracing | Log debug session args & outputs in `srx-verify` |
| **Information Disclosure** | Packet headers expose tenant traffic | Filter strictly to target IP/port & delete logs |
| **Denial of Service** | Unfiltered kprobe stalls high-pps node | Mandate narrow pcap filter & short timeout |
| **Elevation of Privilege** | Permanent privileged helper left running | Run strictly as ephemeral node debug session |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unfiltered trace CPU spike | High | Medium | Packet drops on busy node | Node CPU / softirq alert | Terminate `pwru` immediately |
| Unsupported kernel version | Low | Medium | Missing `--output-skb` / multi | Startup error message | Fall back to standard kprobe backend |
| Orphaned debug pod | Medium | Low | Lingering privileged pod | Namespace audit | Delete ephemeral debug pod post-triage |
| Sensitive traffic logged | Medium | Low | Exposed internal IPs/ports | Log review | Apply tight filter & purge trace file |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux kernel, Cilium, and Kubernetes networking engineers diagnosing hard packet drops. |
| **Positioning & Messaging** | "Packet, where are you?" eBPF debugger answering where Linux dropped a packet. |
| **Distribution & Acquisition Channels** | Distributed via `cilium/pwru` (`3,872` stars), GitHub Releases, and Cilium troubleshooting docs. |
| **Pricing, Packaging & Monetization** | Free OSS (`$0`); maintained by Cilium community. |
| **Sales Motion & Adoption Loop** | Adopted organically during networking incidents alongside Cilium and Kubernetes. |
| **Ecosystem, Partnerships & Moats** | Deep `cilium/ebpf` integration and unmatched developer UX over raw `ftrace`. |
| **Retention, Expansion & Risks** | Linux-only kernel scope and lack of built-in root `SECURITY.md`. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave eBPF packet debuggers external.
* **Verified `Interop` receipts:** Pin `v1.0.12` digests and require scoped ephemeral execution (`ADR-0008`).
* **Bounded filters:** Default every diagnostic recipe to narrow pcap filters and short durations.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes pwru Effective Today

* Offers a top-tier **`Apache-2.0`** userspace (`BSD-2-Clause` option on BPF) kernel packet debugger (`v1.0.12`, `3,872` stars, `233` forks) with libpcap filters, `sk_skb_reason_drop()`, SKB/XDP metadata customization, BPF map tracing, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Runs strictly as an optional on-demand Linux diagnostic CLI (`ADR-0008`).
* **Pin receipts:** Tracks `v1.0.12` digests and trace logs inside `srx-verify`.
* **Peer alignment:** Sits beside `cilium`, `retina`, and `tracee`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring permanent `debugfs` mounts or privileged debug pods on production nodes.
* Missing root `SECURITY.md` disclosure policy.
* Embedding kernel eBPF C programs inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [cilium/pwru Repository (Apache-2.0 / Dual BPF)](https://github.com/cilium/pwru)
* [pwru `v1.0.12` Release Notes](https://github.com/cilium/pwru/releases/tag/v1.0.12)
* [pwru `v1.0.11` Release Notes](https://github.com/cilium/pwru/releases/tag/v1.0.11)
* [pwru `bpf/kprobe_pwru.c`](https://github.com/cilium/pwru/blob/main/bpf/kprobe_pwru.c)

---

## Cross-References

* [Cilium Dossier](../cilium/README.md)
* [Retina Dossier](../retina/README.md)
* [Tracee Dossier](../tracee/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
