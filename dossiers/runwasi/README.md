# containerd runwasi

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [containerd/runwasi](https://github.com/containerd/runwasi) | [runwasi.dev](https://runwasi.dev/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Rust** (`edition = "2024"`, `wasmtime 36.0.10`, `wasmtime-wasi 36.0.10`, `wasmtime-wasi-http 36.0.10`, `tokio 1.52.3`, `tokio-util 0.7.18`, `hyper 1.9.0`, `serde 1.0`, `serde_json 1.0`) containerd shims for WebAssembly/WASI workloads (`crates/`, `docs/`, `Cargo.toml`, `MAINTAINERS`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **containerd runwasi** (`containerd/runwasi`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `containerd/runwasi` | SPDX `Apache-2.0` | release `containerd-shim-wasmtime/v0.6.1` | stars `1352` | pushed `2026-11-20` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `containerd-shim-wasmtime`, `wasmer`, `wasmedge`, and `wamr` shim binaries (`crates/`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Docs hosted at `runwasi.dev`; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,352` stars, `135` forks, `43` open issues, and `31` open PRs on `containerd/runwasi` (`main` branch, HEAD `f1401719a3` committed `2026-06-13`, pushed `2026-11-20`).
* **Verified releases (`2026-06-12`):** `containerd-shim-wasmtime/v0.6.1`, `containerd-shim-wasmer/v0.6.1`, `containerd-shim-wasmedge/v0.6.1`, and `containerd-shim-wamr/v0.2.1`.
* **CRITICAL Live Security Advisory (`1`, published `2026-06-17`):** **`GHSA-cc25-vq59-rcjx`** / **`CVE-2026-47218`** `[critical]` (`containerd-shim-wasmtime <= v0.6.0`, **patched `v0.6.1`**) — forged Wasmtime precompiled OCI layer bypasses the `runwasi` WASI sandbox.
* **Security governance:** Ships **`SECURITY.md`** and `MAINTAINERS`.

---

## Core Concepts and Technical Mechanisms

* **Pure-Rust containerd shim workspace (`Cargo.toml`, `crates/`):** Implements `edition = "2024"` containerd v2 shim executables bridging CRI orchestration directly to WebAssembly runtimes without Linux container overhead.
* **Wasmtime runtime shim (`wasmtime 36.0.10`, `containerd-shim-wasmtime/v0.6.1`):** Executes WASI workloads on `wasmtime 36.0.10` with full async host integration.
* **WASI Preview & HTTP support (`wasmtime-wasi 36.0.10`, `wasmtime-wasi-http 36.0.10`):** Wires standard filesystem, environment, clock, and outbound/inbound HTTP interfaces into sandboxed guests.
* **Multi-engine shim parity (`wasmer/v0.6.1`, `wasmedge/v0.6.1`, `wamr/v0.2.1`):** Provides uniform containerd shim packaging across four distinct WebAssembly engines.
* **Async I/O foundation (`tokio 1.52.3`, `tokio-util 0.7.18`, `hyper 1.9.0`):** Drives shim lifecycle events, stdio streams, and HTTP handlers asynchronously in Rust.
* **Typed config serialization (`serde 1.0`, `serde_json 1.0`):** Parses OCI runtime specs and shim configuration envelopes safely.
* **Critical `.cwasm` sandbox escape fix (`GHSA-cc25-vq59-rcjx`, `CVE-2026-47218`, `v0.6.1`):** Blocked forged Wasmtime precompiled OCI layers that bypassed the `runwasi` WASI sandbox (`<= v0.6.0`).
* **Precompiled layer trust lesson:** Highlights why untrusted `.cwasm` precompiled native binaries must never be deserialized across security boundaries.
* **Documentation & governance (`docs/`, `MAINTAINERS`, `SECURITY.md`):** Publishes runtime integration guides and CNCF `containerd` security reporting channels.
* **Alignment with Sharbh `wasmtime` Foundation:** Sharbh embeds `wasmtime` directly as `Foundation` for local plugin sandboxing while keeping `containerd/runwasi` strictly as an optional external cluster **`Interop`** shim (`ADR-0008`).

```mermaid
flowchart LR
    CRI["containerd / Kubernetes CRI"] --> Shim["runwasi Shim (v0.6.1+)"]
    Shim -->|"No Untrusted .cwasm"| WT["wasmtime 36.0.10 (WASI + HTTP)"]
    WT --> Guest["Sandboxed WASI OCI Workload"]
    Sharbh["Sharbh / srx-verify (WASI Interop)"] --> Shim
```

---

## Release Notes and Feature Evolution

* **`containerd-shim-wasmtime/v0.6.1` (`2026-06-12`, `main` `f1401719a3`, pushed `2026-11-20`, `1,352` stars, `Apache-2.0`):** Critical security release patching **`GHSA-cc25-vq59-rcjx`** / **`CVE-2026-47218`** (forged Wasmtime precompiled OCI layer bypassing WASI sandbox).
* **Sibling shim tags (`2026-06-12`):** Synchronized releases for `containerd-shim-wasmer/v0.6.1`, `containerd-shim-wasmedge/v0.6.1`, and `containerd-shim-wamr/v0.2.1`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `containerd` RuntimeClass definitions, OCI runtime specs (`serde_json`), and per-shim crate configurations (`crates/`).
* **Minimum safe version:** Hard-gate at **`containerd-shim-wasmtime >= v0.6.1`** strictly; disable untrusted precompiled `.cwasm` OCI layers.
* **Trust scope:** Never deserialize precompiled native Wasmtime modules from untrusted registries or external callers; compile portable `.wasm` bytecode locally or verify cryptographic signatures strictly.
* **Keybindings:** None; containerd runtime shim.

---

## Developer Workflow Analysis

1. **Install patched shim:** Deploy `containerd-shim-wasmtime/v0.6.1` (blocking `<= v0.6.0`) onto Kubernetes or `containerd` hosts.
2. **Reject untrusted `.cwasm`:** Configure pipelines to ship signed portable `.wasm` OCI artifacts rather than untrusted precompiled layers.
3. **Register RuntimeClass:** Route WASI pods to the `runwasi` shim via Kubernetes `RuntimeClass`.
4. **Archive verification:** Record shim digest, `CVE-2026-47218` clearance, and Wasmtime version (`36.0.10`) inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,352` stars, `135` forks, `43` open issues, and `31` open PRs on `containerd/runwasi` (`Apache-2.0`).
* **Cold-start latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external `containerd` shim process per WASI pod).

---

## Security Posture, CVEs, and User Pain Points

* **Critical sandbox escape (`GHSA-cc25-vq59-rcjx` / `CVE-2026-47218`, `2026-06-17`):** Affects `containerd-shim-wasmtime <= v0.6.0`, **patched `v0.6.1`** — forged Wasmtime precompiled OCI layer bypasses the `runwasi` WASI sandbox completely.
* **Direct Sharbh takeaway:** Precompiled native Wasmtime artifacts (`.cwasm`) are inherently trusted machine code; Sharbh's own `wasmtime` Foundation host must compile `.wasm` locally from verified bytecode.
* **Six-month HEAD pause:** Last commit on `main` (`f1401719a3`) occurred `2026-06-13` (branch pushed `2026-11-20`), warranting monitoring of upstream `wasmtime` security bumps beyond `36.0.10`.
* **Governance:** Ships `SECURITY.md` and `MAINTAINERS` under CNCF `containerd`.

---

## Architectural Trade-offs and Limitations

* **Precompiled speed vs. sandbox integrity:** Shipping `.cwasm` layers cuts startup latency but caused critical sandbox escape `CVE-2026-47218` when accepted from untrusted images.
* **Multi-engine maintenance drag:** Supporting `wasmtime`, `wasmer`, `wasmedge`, and `wamr` multiplies audit and dependency upgrade effort.
* **External `Interop` vs. embedded runtime:** Sharbh keeps `runwasi` out-of-process for cluster CRI targets while embedding `wasmtime` directly as `Foundation` locally (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, Rust `edition 2024`, `SECURITY.md`. | Critical `CVE-2026-47218` in `<= v0.6.0`. |
| Multi-engine CRI shims (`wasmtime 36`). | `main` HEAD aged since `2026-06-13`. |

| Opportunities | Threats |
| :--- | :--- |
| Fast portable WASI cluster workloads. | Untrusted `.cwasm` layer deserialization. |
| Strong `containerd` CNCF adoption. | Lagging `wasmtime` minor security bumps. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `runwasi` strictly as an optional external `containerd` WASI **`Interop`** shim hard-gated at **`>= v0.6.1`** with untrusted `.cwasm` disabled (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | runwasi (`v0.6.1`) | OpenTelemetry Weaver (`v0.30.0`) | Istio ztunnel (`1.32.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition 2024`) | Rust (`1.95.0`) | Rust (`1.90`, `edition 2024`) | Pure Rust |
| Primary role | `containerd` WASI CRI shim | OTel schema codegen/verify | L4 HBONE mTLS node proxy | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; cuts pod memory footprint for WASI workloads while requiring vigilant tracking of `wasmtime` security updates.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Runs lightweight WebAssembly/WASI microservices inside existing Kubernetes clusters via `containerd` RuntimeClasses.
* **SRE / operator:** Hard-blocks `<= v0.6.0` (`CVE-2026-47218`), forbids untrusted `.cwasm` layers, and tracks `wasmtime 36.0.10+` updates.
* **Developer:** Ships compact WASI HTTP services built with `wasmtime-wasi-http` using standard OCI registries.
* **Switching costs and lock-in:** Low — portable `.wasm` OCI artifacts run across compliant WASI hosts; migration friction involves choosing between `wasmtime`/`wasmer`/`wasmedge`/`wamr` host APIs, and churn triggers include critical sandbox CVEs or slow `main` commit cadence.

---

## STRIDE Threat Model

| Category | Risk in runwasi (`v0.6.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged OCI layer masquerading as safe Wasm | Verify image signatures & reject `.cwasm` |
| **Tampering** | Precompiled `.cwasm` escape (`CVE-2026-47218`) | Hard-block `<= v0.6.0` & compile `.wasm` locally |
| **Repudiation** | Unrecorded shim/runtime version on node | Log `v0.6.1+` & `wasmtime` version in `srx-verify` |
| **Information Disclosure** | Host escape leaks node secrets | Disallow untrusted precompiled layers |
| **Denial of Service** | Unbounded guest CPU/memory/HTTP | Enforce Wasmtime fuel & memory limits |
| **Elevation of Privilege** | Full sandbox bypass (`<= v0.6.0`) | Pin **`>= v0.6.1`** & enforce least-priv WASI caps |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Forged `.cwasm` escape (`<= v0.6.0`) | Critical | Medium | Full host node compromise | Version gate `< v0.6.1` | Upgrade `v0.6.1+` & block `.cwasm` |
| Stale `wasmtime 36.0.10` dep | High | Medium | Unpatched guest escape CVE | Dependency scan | Track upstream `runwasi` / rebuild |
| Missing WASI capability error | Low | High | Guest startup crash | RuntimeClass pod log | Grant minimal required WASI interface |
| HTTP handler backpressure stall | Low | Low | Degraded WASI service latency | `hyper` metric alert | Tune `tokio` limits / scale replicas |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud-native platform teams piloting WebAssembly/WASI workloads on Kubernetes. |
| **Positioning & Messaging** | Official CNCF `containerd` Rust shims for running WASI OCI images. |
| **Distribution & Acquisition Channels** | Distributed via `containerd/runwasi` (`1,352` stars), `runwasi.dev`, and crates.io. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community maintained under CNCF `containerd`. |
| **Sales Motion & Adoption Loop** | Adopted directly as a `containerd` plugin for low-latency serverless/edge pods. |
| **Ecosystem, Partnerships & Moats** | Rust `edition 2024`, four Wasm engine shims, and `containerd` umbrella backing. |
| **Retention, Expansion & Risks** | Critical `CVE-2026-47218` and aged `main` commits (`2026-06-13`) demand close review. |

### Sharbh Counter-GTM Playbook

* **Compile `.wasm` locally:** Sharbh's own `wasmtime` Foundation host refuses untrusted precompiled `.cwasm` blobs (`CVE-2026-47218` rule).
* **Hard version gate:** Block `containerd-shim-wasmtime <= v0.6.0` inside `srx-verify` (`ADR-0008`).
* **Peer alignment:** Sits beside `wasm-wasi` (`Foundation`) and `soci-snapshotter`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes containerd runwasi Effective Today

* Clean **`Apache-2.0`** pure-Rust `edition = "2024"` `containerd` WASI shim suite (`1,352` stars, `135` forks, `v0.6.1`) supporting `wasmtime 36.0.10`, `wasmer`, `wasmedge`, and `wamr`, with `SECURITY.md` and the `v0.6.1` fix for `CVE-2026-47218`.

### 2. How Sharbh Outperforms or Uses It

* **Advisory-gated cluster `Interop`:** Hard-blocks `<= v0.6.0` and forbids untrusted `.cwasm` layers (`ADR-0008`).
* **Direct `Foundation` locally:** Sharbh embeds `wasmtime` directly for local WASI 0.3 plugin isolation without needing `containerd`.
* **Peer alignment:** Complements `wasm-wasi` and `soci-snapshotter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Accepting precompiled `.cwasm` native modules from untrusted OCI registries (`CVE-2026-47218`).
* Leaving critical sandbox host dependencies unrefreshed across six-month commit gaps.
* Coupling local developer plugin execution to an external `containerd` daemon.

---

## Primary Sources

* [containerd/runwasi Repository (Apache-2.0)](https://github.com/containerd/runwasi)
* [runwasi Official Documentation](https://runwasi.dev/)
* [runwasi `containerd-shim-wasmtime/v0.6.1` Release](https://github.com/containerd/runwasi/releases/tag/containerd-shim-wasmtime/v0.6.1)
* [`GHSA-cc25-vq59-rcjx` / `CVE-2026-47218` Critical Advisory](https://github.com/containerd/runwasi/security/advisories/GHSA-cc25-vq59-rcjx)

---

## Cross-References

* [WASM / WASI Dossier](../wasm-wasi/README.md)
* [SOCI Snapshotter Dossier](../soci-snapshotter/README.md)
* [Stargz Snapshotter Dossier](../stargz-snapshotter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
