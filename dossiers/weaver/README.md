# OpenTelemetry Weaver

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [open-telemetry/weaver](https://github.com/open-telemetry/weaver)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Rust** (`edition = "2021"`, `rust-version = "1.95.0"`, `opentelemetry 0.33.0`, `opentelemetry_sdk 0.33.0`, `opentelemetry-otlp 0.33.0`, `rustls 0.23.40`, `rustls-openssl 0.4.0`, `rustls-symcrypt 0.2.2`, `tokio 1.47.1`, `serde 1.0.228`, `serde-saphyr 2.0.0`, `serde_json 1.0.145`) OpenTelemetry semantic convention schema validation, codegen, and live-check CLI (`crates/`, `src/`, `docs/`, `Dockerfile`, `SECURITY.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **OpenTelemetry Weaver** (`open-telemetry/weaver`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `open-telemetry/weaver` | SPDX `Apache-2.0` | release `v0.30.0` | stars `578` | pushed `2026-12-28` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Primary `weaver` CLI (`src/`, `crates/`) supporting schema resolve, `weaver_forge` codegen, and `weaver serve`. |
| **TUI** | None | CLI and HTTP server modes; no TUI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | Partial | Optional `weaver serve` HTTP API (hardened in `0.29.0`); docs in `docs/`. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `578` stars, `132` forks, `117` open issues, and `24` open PRs on `open-telemetry/weaver` (`main` branch, HEAD `525b019115` committed `2026-12-24`, pushed `2026-12-28`).
* **Verified releases:** Latest **`v0.30.0`** (`2026-12-18`), after `v0.29.0` (`2026-12-03`), `v0.28.0` (`2026-10-14`), and `v0.27.0` (`2026-10-04`).
* **Live Security Advisory (`1`, published `2026-12-03`):** **`GHSA-qxmh-qqjj-4q3x`** `[medium]` (`<= 0.28.0`, **patched `0.29.0`**) — `weaver serve` unauthenticated `jq` filter endpoint exposes process environment, allows remote process exit, and has no resource limits.
* **Security governance:** Ships **`SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Pure-Rust telemetry schema toolchain (`Cargo.toml`, `crates/`, `src/`):** Compiles with `rust-version = "1.95.0"` (`edition = "2021"`) to resolve, validate, document, and generate code from OpenTelemetry semantic conventions.
* **Versioned schema manifests (`definition/2`, `v0.30.0`):** Advances `v2` definitions, publication manifests, and resolved/materialized schema formats inside `v0.30.0`.
* **Path-confined code generation (`weaver_forge`, `#1997`):** Confines generated output paths strictly inside the configured output directory, rejecting path traversal or symlink escapes while permitting safe internal `..` segments.
* **Native OpenTelemetry SDK (`opentelemetry 0.33.0`, `opentelemetry_sdk 0.33.0`, `opentelemetry-otlp 0.33.0`):** Uses Rust OTel `0.33.0` crates for live-check ingestion and telemetry export.
* **Pluggable TLS backends (`rustls 0.23.40`, `rustls-openssl 0.4.0`, `rustls-symcrypt 0.2.2`):** Supports pure-Rust `rustls` alongside optional FIPS/OS crypto providers.
* **Async runtime (`tokio 1.47.1`):** Powers `weaver serve` and OTLP live-check streaming endpoints cleanly in Rust.
* **YAML/JSON schema parsing (`serde 1.0.228`, `serde-saphyr 2.0.0`, `serde_json 1.0.145`):** Parses semantic convention registries using `serde-saphyr` and `serde_json`.
* **`weaver serve` jq hardening (`GHSA-qxmh-qqjj-4q3x`, `0.29.0`):** Closed unauthenticated `jq` endpoint exposure of process environment variables, remote process exit, and unbounded resource consumption (`<= 0.28.0`).
* **Container packaging & docs (`Dockerfile`, `docs/`, `SECURITY.md`):** Ships reproducible container images, schema guides, and official disclosure policy.
* **Why Sharbh uses it as Interop:** Sharbh keeps zero build-time coupling to external schema registries and treats **`Apache-2.0`** `weaver` strictly as an optional external OTel schema/codegen **`Interop`** CLI gated at **`>= v0.29.0`** (prefer **`v0.30.0+`**) (`ADR-0008`).

```mermaid
flowchart LR
    Reg["OTel Semantic Conventions (definition/2)"] --> Weaver["weaver CLI (v0.30.0+)"]
    Weaver -->|"weaver_forge (#1997)"| Out["Confined Codegen / Docs"]
    Weaver -->|"live-check / OTLP"| OTel["Telemetry Verification"]
    Sharbh["Sharbh / srx-verify (Schema Interop)"] --> Weaver
```

---

## Release Notes and Feature Evolution

* **`v0.30.0` (`2026-12-18`, `main` `525b019115`, pushed `2026-12-28`, `578` stars, `Apache-2.0`):** Confined `weaver_forge` output paths within configured output directory (rejecting path/symlink escapes `#1997`) and advanced `definition/2` definition, publication, resolved, and materialized schemas.
* **`v0.29.0` (`2026-12-03`):** Security release patching **`GHSA-qxmh-qqjj-4q3x`** (`weaver serve` unauthenticated `jq` filter endpoint).
* **`v0.28.0` (`2026-10-14`) & `v0.27.0` (`2026-10-04`):** Last vulnerable releases affected by `GHSA-qxmh-qqjj-4q3x`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Semantic convention YAML registries (`definition/2`), `weaver_forge` template directories, output directory flags, and `weaver serve` bind options.
* **Minimum safe version:** Hard-gate at **`>= v0.29.0`** strictly; prefer **`v0.30.0+`** for `weaver_forge` symlink/path-escape confinement (`#1997`).
* **Trust scope:** Never expose `weaver serve` on untrusted networks without authentication; inspect third-party templates before running codegen and note `rust-version = "1.95.0"` when building from source.
* **Keybindings:** None; CLI and HTTP server tool.

---

## Developer Workflow Analysis

1. **Validate conventions:** Run `weaver` **`v0.30.0+`** against `definition/2` telemetry schema YAML in CI.
2. **Generate confined outputs:** Execute `weaver_forge` knowing output paths reject external traversal or symlink escapes (`#1997`).
3. **Run live checks:** Verify emitted OTLP spans/metrics against registry schemas locally (never exposing unauthenticated `weaver serve`).
4. **Archive schema receipts:** Record `v0.30.0+` digest and validation pass status inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `578` stars, `132` forks, `117` open issues, and `24` open PRs on `open-telemetry/weaver` (`Apache-2.0`).
* **Codegen / validation time:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (short-lived Rust CLI; optional `weaver serve` daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Live advisory (`GHSA-qxmh-qqjj-4q3x`, `[medium]`, `2026-12-03`):** Affects `<= 0.28.0`, **patched `0.29.0`** — `weaver serve` unauthenticated `jq` filter endpoint exposed process environment variables, allowed remote process exit, and lacked resource limits.
* **Template path-escape hardening (`#1997`):** `v0.30.0` explicitly confined `weaver_forge` generated files inside the configured output directory, blocking symlink and traversal escapes.
* **High Rust MSRV (`1.95.0`):** Source builds require a recent toolchain relative to Sharbh's rolling MSRV (`1.92.0+`).
* **Governance:** Ships `SECURITY.md` with responsive Dec 2026 patching.

---

## Architectural Trade-offs and Limitations

* **Codegen power vs. template risk:** Arbitrary templates and `jq` filters demand strict output confinement (`#1997`) and auth/resource caps (`GHSA-qxmh-qqjj-4q3x`).
* **Pre-`v1.0` schema churn:** `definition/2` continues evolving rapidly on `v0.30.0`, requiring pinned versions in CI.
* **External `Interop` vs. embedded crate:** Kept strictly out-of-process to avoid pulling `rust-version = "1.95.0"` and `weaver_forge` deps into Sharbh (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, pure Rust, `SECURITY.md`. | `GHSA-qxmh-qqjj-4q3x` in `<= 0.28.0`. |
| `weaver_forge` confinement (`#1997`) + OTel `0.33`. | High MSRV (`1.95.0`); `v0.30` pre-`1.0` churn. |

| Opportunities | Threats |
| :--- | :--- |
| Strict CI semantic-convention enforcement. | Exposed `weaver serve` on shared networks. |
| Pure-Rust `serde-saphyr` + `rustls` stack. | Malicious third-party codegen templates. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `weaver` strictly as an optional external OTel schema/codegen **`Interop`** CLI hard-gated at **`>= v0.29.0`** (prefer **`v0.30.0+`**) (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | OpenTelemetry Weaver (`v0.30.0`) | containerd runwasi (`v0.6.1`) | Istio ztunnel (`1.32.2`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`1.95.0`) | Rust (`edition 2024`) | Rust (`1.90`, `edition 2024`) | Pure Rust |
| Primary role | OTel schema codegen/verify | `containerd` WASI CRI shim | L4 HBONE mTLS node proxy | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; low maintenance cost, reducing drift between emitted OTLP telemetry and semantic conventions.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Enforces consistent `definition/2` OpenTelemetry semantic conventions across polyglot services in CI.
* **SRE / operator:** Runs live-check telemetry validation safely while blocking `< v0.29.0` (`GHSA-qxmh-qqjj-4q3x`) and confining codegen outputs (`#1997`).
* **Developer:** Generates typed telemetry constants from YAML schemas using `weaver_forge` without hand-writing boilerplate.
* **Switching costs and lock-in:** Low — standard OpenTelemetry YAML semantic conventions stay portable; migration friction involves replacing custom `weaver_forge` templates, and churn triggers include `definition/2` breaking updates or high `1.95.0` MSRV constraints.

---

## STRIDE Threat Model

| Category | Risk in Weaver (`v0.30.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Unauthenticated `weaver serve` caller | Bind loopback only; never expose publicly |
| **Tampering** | Path/symlink escape in `weaver_forge` | Enforce **`>= v0.30.0`** (`#1997` fix) |
| **Repudiation** | Unrecorded schema version in CI | Archive `v0.30.0+` digest in `srx-verify` |
| **Information Disclosure** | Env leak via `jq` (`GHSA-qxmh-qqjj-4q3x`) | Hard-block `<= 0.28.0` & strip sensitive env |
| **Denial of Service** | Unbounded `jq` CPU/mem & remote exit | Enforce **`>= v0.29.0`** & timeout CI steps |
| **Elevation of Privilege** | Symlink overwrite outside output dir | Pin **`>= v0.30.0`** & inspect templates |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unauthenticated `jq` env leak (`<= 0.28.0`) | High | Medium | Exposed secrets + remote exit | Version gate `< 0.29.0` | Upgrade **`v0.30.0+`** & rotate secrets |
| `weaver_forge` symlink escape (`< 0.30.0`) | Medium | Low | Arbitrary write outside outdir | Version gate `< 0.30.0` | Upgrade **`v0.30.0+`** (`#1997`) |
| `definition/2` schema break | Low | Medium | Failed CI validation | Lockfile pin check | Update registry YAML & pin tags |
| Rust MSRV `1.95.0` mismatch | Low | Low | Failed source build | `rustc --version` check | Use prebuilt release or newer toolchain |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Observability teams and OpenTelemetry instrumentation maintainers standardizing schemas. |
| **Positioning & Messaging** | Official OpenTelemetry Rust tool for semantic convention validation, codegen, and live checks. |
| **Distribution & Acquisition Channels** | Distributed via `open-telemetry/weaver` (`578` stars), Docker images, and CNCF OTel. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); vendor-neutral OpenTelemetry governance. |
| **Sales Motion & Adoption Loop** | Adopted directly as telemetry teams formalize CI schema linting. |
| **Ecosystem, Partnerships & Moats** | Official OTel semantic-convention tooling, `rustls`, and `weaver_forge`. |
| **Retention, Expansion & Risks** | Pre-`1.0` `definition/2` churn and `GHSA-qxmh-qqjj-4q3x` reminder against unauthenticated servers. |

### Sharbh Counter-GTM Playbook

* **Never expose unauthenticated eval endpoints:** Sharbh rejects `jq`/filter HTTP endpoints with env access or unbounded memory (`GHSA-qxmh-qqjj-4q3x`).
* **Confine every generated file:** Match `#1997` path/symlink confinement across Sharbh's own `srx-docgen` outputs.
* **Advisory-gated `Interop`:** Pin **`>= v0.30.0`** in CI (`ADR-0008`).

---

## How Sharbh Surpasses or Uses This

### 1. What Makes OpenTelemetry Weaver Effective Today

* Clean **`Apache-2.0`** pure-Rust OpenTelemetry schema tool (`578` stars, `132` forks, `v0.30.0`, pushed `2026-12-28`) shipping `definition/2` validation, `weaver_forge` path confinement (`#1997`), `opentelemetry 0.33.0`, `rustls 0.23.40`, `SECURITY.md`, and `v0.29.0` remediation of `GHSA-qxmh-qqjj-4q3x`.

### 2. How Sharbh Outperforms or Uses It

* **External schema `Interop`:** Keeps `weaver` and its `1.95.0` MSRV out of Sharbh's workspace (`ADR-0008`).
* **Hardened baseline:** Hard-blocks `<= 0.28.0` and expects **`v0.30.0+`** inside `srx-verify`.
* **Peer alignment:** Complements `opentelemetry-ebpf-instrumentation` and `falcosidekick`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing unauthenticated `jq` query endpoints with environment-variable access or exit primitives (`GHSA-qxmh-qqjj-4q3x`).
* Writing generated template outputs without canonical directory-confinement checks (`#1997`).
* Raising workspace MSRV unnecessarily to adopt optional CLI tools.

---

## Primary Sources

* [open-telemetry/weaver Repository (Apache-2.0)](https://github.com/open-telemetry/weaver)
* [Weaver `v0.30.0` Release Notes](https://github.com/open-telemetry/weaver/releases/tag/v0.30.0)
* [`GHSA-qxmh-qqjj-4q3x` Security Advisory](https://github.com/open-telemetry/weaver/security/advisories/GHSA-qxmh-qqjj-4q3x)

---

## Cross-References

* [OpenTelemetry eBPF Instrumentation Dossier](../opentelemetry-ebpf-instrumentation/README.md)
* [Falcosidekick Dossier](../falcosidekick/README.md)
* [Agent Router Dossier](../agent-router/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
