# sigstore-rs

* **Category:** Section 6. Security, Vulnerability & Code-Review Agentic Harnesses
* **Source / Distribution:** [sigstore/sigstore-rs](https://github.com/sigstore/sigstore-rs) | [sigstore.github.io/sigstore-rs](https://sigstore.github.io/sigstore-rs/sigstore/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified; ships `COPYRIGHT.txt`, `deny.toml`)
* **Language / Stack:** **Rust** (`edition = "2024"`, crate `name = "sigstore"`) modular signing and offline/online bundle verification SDK (`bundle`, `cosign`, `fulcio`, `rekor`, `sigstore-trust-root`)
* **Sharbh Verdict:** **Foundation**
* **Source Entry:** **sigstore-rs** (`sigstore/sigstore-rs`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `sigstore/sigstore-rs` | SPDX `Apache-2.0` | release `v0.16.0` | stars `250` | pushed `2026-12-25` | verified `2026-12-30` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Library-first Rust crate with runnable examples (`examples/`) rather than a production CLI. |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No IDE extension. |
| **Web** | None | Rustdoc API site at `sigstore.github.io/sigstore-rs/sigstore/` only. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `250` stars, `91` forks, `58` open issues, and `12` open PRs on `sigstore/sigstore-rs` (`main` branch, HEAD `a966e8ee63` committed `2026-12-17`, pushed `2026-12-25`).
* **Verified releases:** Latest **`v0.16.0`** (`2026-12-17`), after `v0.15.1` (`2026-11-22`), `v0.15.0` (`2026-11-05`), and `v0.14.0` (`2026-05-22`).
* **Live Security Advisories (`0`, verified `2026-12-30`):** Zero active GitHub Security Advisories; ships `deny.toml` and `COPYRIGHT.txt`, with **no root `SECURITY.md`**.

---

## Core Concepts and Technical Mechanisms

* **Pure-Rust Sigstore SDK (`name = "sigstore"`, `edition = "2024"`):** Implements bundle, Cosign, Fulcio, Rekor, and trust-root verification natively in Rust without shelling out to Go `cosign`.
* **Feature-gated architecture (`bundle`, `cosign`, `fulcio`, `rekor`, `sigstore-trust-root`):** Enables offline `bundle` verification cleanly without pulling OAuth/browser dependencies.
* **OAuth decoupled from verify (`#676`, `v0.16.0`):** Breaking fix removing OAuth dependencies from signature verification paths so air-gapped verifiers compile lean.
* **`AnyOf` policy fix (`#662`, `v0.16.0`):** Changed `AnyOf` bundle policy evaluation to logical OR and rejects empty policy lists fail-closed.
* **Custom trust-root constructor (`SigstoreTrustRoot::new_with_client`, `#663`, `v0.16.0`):** Supports caller-supplied HTTP clients for pinned/proxied trust-root refresh.
* **TLS default caveat (`default = ["full", "native-tls"]`):** Sharbh must set `default-features = false` to drop `native-tls` and `oauth`/`fulcio` in favor of pure-Rust TLS and offline verification.
* **Modern datetime and OCI deps (`jiff`, `oci-client 0.19`):** `v0.16.0` replaced `chrono` with `jiff` (`#675`) and upgraded `oci-client` to `0.19` (`#677`).
* **Canonical JSON signing (`serde_json_canonicalizer`):** Implements deterministic JSON canonicalization needed for verifiable Cosign/in-toto payloads.
* **Testing and caching helpers (`cached-client`, `mock-client`, `trust_root/`):** Provides offline mocks and cached clients for deterministic integration tests.
* **CI supply-chain hygiene (`#678`, `deny.toml`, `rust-toolchain.toml`):** Switched CI from `cargo-audit` to `cargo-deny` (`#678`) and bumped `rust-toolchain` to `1.100`.
* **Missing disclosure doc note:** Lacks a root `SECURITY.md` file inside `sigstore/sigstore-rs`.
* **Why Sharbh uses it as Foundation:** Sharbh wraps **`Apache-2.0`** `sigstore-rs` (`v0.16.0+`, `default-features = false`) behind a first-party `srx-verify` trait as a **`Foundation`** crate for offline bundle, `SKILL.md`, WASI plugin, and artifact attestation verification (`ADR-0008`).

```mermaid
flowchart LR
    Bundle["Sigstore Bundle + Trust Root"] --> Crate["sigstore-rs (v0.16.0 / no default-features)"]
    Crate --> Verify["Offline Policy Verify (AnyOf OR #662)"]
    Verify --> Trait["srx-verify First-Party Trait"]
    Trait --> Cas["Immutable CAS FD Execution (SKILL.md / .wasm)"]
```

---

## Release Notes and Feature Evolution

* **`v0.16.0` (`2026-12-17`, `main` `a966e8ee63`, `250` stars, `Apache-2.0`):** Upgraded `oci-client` to `0.19` (`#677`), decoupled signature verification from OAuth (`#676`), replaced `chrono` with `jiff` (`#675`), added `SigstoreTrustRoot::new_with_client` (`#663`), fixed `AnyOf` logical OR and rejected empty policy lists (`#662`), switched CI to `cargo-deny` (`#678`), and bumped `rust-toolchain` to `1.100`.
* **Active late-2026 cadence:** Followed `v0.15.1` (`2026-11-22`), `v0.15.0` (`2026-11-05`), and `v0.14.0` (`2026-05-22`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Cargo feature flags (`default-features = false`, `features = ["verify"]` / `["bundle"]` / `["sigstore-trust-root"]`), trust root JSON (`trust_root/`), and pinned `(OIDC issuer, subject, repo)` policy rules.
* **Trust scope:** Pin **`>= v0.16.0`** (mandatory for `#662` `AnyOf` fail-closed fix and `#676` OAuth decoupling); disable `default-features` to exclude `native-tls`, `webbrowser`, and `oauth` from Sharbh's offline verifier.
* **Keybindings:** None; Rust library crate.

---

## Developer Workflow Analysis

1. **Wrap behind Sharbh trait:** Import `sigstore` **`>= v0.16.0`** with `default-features = false` behind `srx-verify`'s attestation trait.
2. **Pin trust roots offline:** Bundle verified `trusted_root.json` snapshots inside `Airgap-Local` deployments.
3. **Require non-empty identity policies:** Assert exact `(OIDC issuer, subject, repo)` predicates using `#662`-fixed `AnyOf` semantics.
4. **Execute via immutable CAS FD:** Open verified `SKILL.md` and `.wasm` artifacts strictly from content-addressed file descriptors to block TOCTOU.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `250` stars, `91` forks, `58` open issues, and `12` open PRs on `sigstore/sigstore-rs` (`Apache-2.0`).
* **Verification latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-process Rust crate inside `srx-verify`).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-30`):** Zero active advisories reported on `sigstore/sigstore-rs`.
* **Pre-1.0 breaking churn:** Minor releases (`v0.15` -> `v0.16`) introduce breaking API changes (`#675`, `#676`, `#677`).
* **Critical `AnyOf` logic fix (`#662`):** Earlier versions (`< v0.16.0`) handled `AnyOf` bundle policy semantics incorrectly and accepted empty policy lists.
* **Missing root `SECURITY.md`:** Relies on org-level Sigstore disclosure policies rather than a repo-root `SECURITY.md`.

---

## Architectural Trade-offs and Limitations

* **In-process Rust crate vs. Go `cosign` CLI:** Eliminates subprocess overhead and Go runtime dependencies inside `srx-verify`, while absorbing pre-1.0 API churn behind a Sharbh wrapper trait.
* **Default `native-tls` vs. pure-Rust TLS:** Default features pull `native-tls`, `fulcio`, and `webbrowser`; Sharbh overrides with `default-features = false`.
* **`Foundation` wrapper vs. fork:** Wrapped cleanly today; if upstream stalls or diverges, Sharbh can fork permissive `Apache-2.0` code with attribution (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, OpenSSF Sigstore, `0` GHSAs. | Pre-1.0 breaking API churn (`v0.15`->`v0.16`). |
| Edition 2024 pure-Rust + `#662` / `#676` fixes. | Defaults pull `native-tls` & `oauth`/`webbrowser`. |

| Opportunities | Threats |
| :--- | :--- |
| Native offline bundle verify for `SKILL.md`/WASI. | Small maintainer base (`250` stars). |
| Clean `cargo-deny` CI adoption (`#678`). | Empty/misconfigured identity policies (`< v0.16`). |

* **Strategic takeaway:** Wrap **`Apache-2.0`** `sigstore-rs` **`>= v0.16.0`** (`default-features = false`) behind a first-party `srx-verify` **`Foundation`** trait (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | sigstore-rs (`v0.16.0`) | Sigstore (`sigstore`) | cargo-dist (`v0.34.0`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** / **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Foundation`** | **`Foundation`** | **`Interop`** | Core platform |
| Implementation lang | Rust (`edition = "2024"`) | Go + Protobuf spec | Rust (`edition = "2021"`) | Pure Rust |
| Primary role | Rust Sigstore verifier SDK | Ecosystem spec/services | Release packaging/CI | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; low runtime overhead vs. spawning Go `cosign` processes for every artifact check.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Verifies SLSA/Sigstore bundles on `SKILL.md`, `.wasm` plugins, and release binaries offline in pure Rust.
* **SRE / operator:** Runs air-gapped verification without OAuth, `webbrowser`, or outbound Fulcio/Rekor calls (`#676`).
* **Developer:** Pins exact `(OIDC issuer, subject, repo)` attestation policies with fail-closed `AnyOf` checks (`#662`).
* **Switching costs and lock-in:** Low — wraps standard Sigstore Protobuf bundles behind a Sharbh trait; migration friction involves updating wrapper glue across pre-1.0 bumps, and churn triggers include stalled upstream maintenance or incompatible TLS defaults.

---

## STRIDE Threat Model

| Category | Risk in sigstore-rs (`v0.16.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged identity without issuer pinning | Pin `(OIDC issuer, subject, repo)` strictly |
| **Tampering** | Empty/`AnyOf` policy bypass (`< v0.16.0`) | Gate **`>= v0.16.0`** (`#662` fail-closed fix) |
| **Repudiation** | Missing offline verification receipt | Log verified digest & bundle in `srx-audit.db` |
| **Information Disclosure** | Ambient browser/OAuth launch (`fulcio`) | Set `default-features = false` in Cargo |
| **Denial of Service** | Unbounded remote trust-root fetch | Supply bounded `reqwest` via `#663` API |
| **Elevation of Privilege** | Mutable-path TOCTOU after verify | Execute strictly from immutable CAS FD |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `AnyOf` policy bypass (`< v0.16.0`) | Critical | Low | Unverified artifact accepted | `cargo-deny`/version gate | Upgrade **`>= v0.16.0`** (`#662`) |
| Pre-1.0 API breaking bump | Medium | High | Build break on crate upgrade | Workspace CI build | Isolate inside `srx-verify` trait |
| Unwanted `native-tls` pull | Medium | Medium | OpenSSL build/audit failure | `cargo-deny` / tree check | Keep `default-features = false` |
| Missing `SECURITY.md` disclosure | Low | Low | Slower vuln triage | Repo hygiene check | Track OpenSSF Sigstore advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Rust platform, security, and artifact-registry teams embedding Sigstore verification natively. |
| **Positioning & Messaging** | Pure-Rust OpenSSF SDK for signing and verifying Sigstore bundles and Cosign attestations. |
| **Distribution & Acquisition Channels** | Distributed via `sigstore/sigstore-rs` (`250` stars), crates.io, and docs.rs. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); OpenSSF/Sigstore community crate. |
| **Sales Motion & Adoption Loop** | Adopted naturally by Rust teams avoiding Go `cosign` subprocess wrappers. |
| **Ecosystem, Partnerships & Moats** | Official Sigstore org backing, Edition 2024 modernization, and `jiff`/`oci-client` stack. |
| **Retention, Expansion & Risks** | Pre-1.0 API churn and small contributor pool require protective wrapper traits. |

### Sharbh Counter-GTM Playbook

* **Wrapper trait discipline:** Isolate `sigstore-rs` behind `srx-verify`'s attestation trait (`ADR-0008`).
* **Offline-first defaults:** Disable `default-features` to strip `native-tls`, `oauth`, and `webbrowser`.
* **Gate at `>= v0.16.0`:** Enforce `#662` fail-closed `AnyOf` policy semantics everywhere.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes sigstore-rs Effective Today

* Official **`Apache-2.0`** OpenSSF pure-Rust Sigstore SDK (`250` stars, `91` forks, `v0.16.0`) on Edition 2024 with modular verification features, `#662` fail-closed `AnyOf` policies, `#676` OAuth decoupling, `#675` `jiff` migration, `#663` injected HTTP clients, `#678` `cargo-deny` CI, and `0` active advisories.

### 2. How Sharbh Outperforms or Uses It

* **In-process `Foundation` crate:** Wrapped behind a first-party `srx-verify` trait with `default-features = false` (`ADR-0008`).
* **TOCTOU-proof execution:** Hands verified `SKILL.md` and `.wasm` digests directly to immutable CAS file descriptors.
* **Peer alignment:** Sits beside `sigstore`, `go-tuf`, and `timestamp-authority`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Enabling `native-tls`, `oauth`, and interactive browser flows inside default library feature sets.
* Accepting empty or ambiguous `AnyOf` verification policy lists (`< v0.16.0`).
* Exposing pre-1.0 third-party crate types directly across Sharbh's public API surface.

---

## Primary Sources

* [sigstore/sigstore-rs Repository (Apache-2.0)](https://github.com/sigstore/sigstore-rs)
* [sigstore-rs API Documentation](https://sigstore.github.io/sigstore-rs/sigstore/)
* [sigstore-rs `v0.16.0` Release Notes](https://github.com/sigstore/sigstore-rs/releases/tag/v0.16.0)

---

## Cross-References

* [Sigstore Dossier](../sigstore/README.md)
* [go-tuf Dossier](../go-tuf/README.md)
* [Sigstore Timestamp Authority Dossier](../timestamp-authority/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 6)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
