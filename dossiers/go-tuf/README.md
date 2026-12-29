# go-tuf

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [theupdateframework/go-tuf](https://github.com/theupdateframework/go-tuf) | [theupdateframework.com](https://theupdateframework.com)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE`, `NOTICE`)
* **Language / Stack:** **Go** (`module github.com/theupdateframework/go-tuf/v2`, `go 1.27`) reference implementation of The Update Framework (`metadata/`, `cmd/`, `internal/`, `SECURITY.md`, `MAINTAINERS.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **go-tuf** (`theupdateframework/go-tuf`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `theupdateframework/go-tuf` | SPDX `Apache-2.0` | release `v2.6.0` | stars `734` | pushed `2026-12-24` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships helper commands under `cmd/` alongside primary Go SDK packages (`metadata/`). |
| **TUI** | None | Non-interactive Go library and CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Docs at `theupdateframework.com` only; no web console. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `734` stars, `149` forks, `24` open issues, and `10` open PRs on `theupdateframework/go-tuf` (`master` branch, HEAD `6c06652eef` committed and pushed `2026-12-24`).
* **Verified releases:** Latest v2 **`v2.6.0`** (`2026-11-27`), after `v2.5.0` (`2026-11-25`) and `v2.4.2` (`2026-05-19`), plus legacy packaging-only `v0.7.2` (`2026-12-22`, removes non-redistributable X41 D-Sec audit PDF; legacy `v0.x` deprecated with no security fixes).
* **Live Security Advisories (`9`, verified `2026-12-29`):** Mandatory version gate **`>= v2.6.0`**; block deprecated `v0.x` completely. Ships root `SECURITY.md` and `MAINTAINERS.md`.

---

## Core Concepts and Technical Mechanisms

* **TUF metadata model (`metadata/`):** Implements signed `root`, `targets`, `snapshot`, and `timestamp` roles defending software updaters against rollback, freeze, and mix-and-match attacks.
* **Reserved role-name enforcement (`GHSA-h95j-g597-frvp`, `v2.6.0`):** `DelegatedRole.UnmarshalJSON`, `Metadata.VerifyDelegate`, `TargetsType.AddKey`, `TrustedMetadata.UpdateDelegatedTargets`, and `Updater` reject empty and reserved top-level delegated role names.
* **Canonical serialization defense (`GHSA-x8f5-9qx3-7q7m`, `v2.5.0`):** Fixes case-folded `signed` field overrides during `ToBytes` round trips.
* **Cross-delegation cache isolation (`GHSA-p9vg-j8w2-32cq`, `v2.5.0`):** Prevents compromised delegated roles in `Updater` from poisoning sibling roles' cached targets.
* **TAP 4 multirepo containment (`CVE-2026-24686`, `v2.4.0+`):** Blocks `repoName` path traversal escaping the local metadata cache directory.
* **Threshold and response hardening (`CVE-2026-23991`, `CVE-2026-23992`, `v2.3.1+`):** Validates delegation thresholds strictly and bounds malformed server responses to stop client DoS.
* **Sigstore and cryptographic stack (`go 1.27`, `sigstore v1.11.4`, `go-securesystemslib v0.11.1`):** Integrates standard signature verification, DSSE/key handling, and `edwards25519`.
* **Retry and CLI support (`backoff/v5 v5.0.3`, `cobra v1.10.2`, `cmd/`):** Adds exponential backoff for metadata downloads and structured CLI helpers.
* **Deprecated `v0.x` boundary (`v0.7.2`):** Explicitly warns that legacy `github.com/theupdateframework/go-tuf` receives zero further updates or security patches.
* **Root governance and compliance (`SECURITY.md`, `MAINTAINERS.md`, `NOTICE`):** Maintains formal CNCF disclosure workflows and removed the non-redistributable X41 D-Sec audit PDF in `v0.7.2`.
* **Why Sharbh uses it as Interop:** Sharbh keeps update verification pure Rust and treats **`Apache-2.0`** `go-tuf/v2` strictly as an optional external ecosystem **`Interop`** target (`ADR-0008`), gated at **`>= v2.6.0`**.

```mermaid
flowchart LR
    Repo["TUF Metadata Repo (root / targets / snapshot / timestamp)"] --> GoTuf["go-tuf/v2 Updater (v2.6.0)"]
    GoTuf --> Checks["Delegation / Role / Threshold / Cache Checks"]
    Checks --> Artifact["Verified Software Artifact"]
    Sharbh["Sharbh / srx-verify (TUF Interop >= v2.6.0)"] --> Checks
```

---

## Release Notes and Feature Evolution

* **`v2.6.0` (`2026-11-27`, `master` `6c06652eef`, `734` stars, `Apache-2.0`):** Rejected empty and reserved top-level delegated role names across five core APIs to close `GHSA-h95j-g597-frvp` (commit `04f3122f8e`).
* **`v2.5.0` (`2026-11-25`):** Closed `GHSA-x8f5-9qx3-7q7m` (`ToBytes` case-folding override) and `GHSA-p9vg-j8w2-32cq` (cross-delegation cache poisoning).
* **`v0.7.2` (`2026-12-22`, legacy packaging-only):** Removed non-redistributable X41 D-Sec audit report PDF; no code changes and explicitly deprecated in favor of `go-tuf/v2`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Go module import `github.com/theupdateframework/go-tuf/v2` (`go.mod`), metadata cache directories, and role trust roots (`examples/`).
* **Trust scope:** Enforce **`>= v2.6.0`** on `v2` module paths; block all `github.com/theupdateframework/go-tuf` (`v0.x`) imports, pin root metadata versions, and bound metadata fetch sizes.
* **Keybindings:** None; Go library and CLI utilities.

---

## Developer Workflow Analysis

1. **Migrate off `v0.x`:** Replace legacy `go-tuf` imports with `github.com/theupdateframework/go-tuf/v2` **`>= v2.6.0`**.
2. **Bootstrap trust root:** Pin verified initial `root.json` and isolate per-role cache directories.
3. **Validate delegations:** Confirm non-reserved role names, key thresholds, and TAP 4 repo paths.
4. **Archive audits:** Record TUF verification receipts and dependency versions in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `734` stars, `149` forks, `24` open issues, and `10` open PRs on `theupdateframework/go-tuf` (`Apache-2.0`).
* **Verification latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go library/CLI).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`9`, verified `2026-12-29`, gate `>= v2.6.0`):**
  * `GHSA-h95j-g597-frvp` `[medium]` (`2026-11-27`, `>= 2.0.0, <= 2.5.0`, patched `2.6.0`): Delegated role with top-level role name overwrites local cache, bypassing rollback checks or bricking client.
  * `GHSA-x8f5-9qx3-7q7m` `[medium]` (`2026-11-25`, `>= 2.0.0, <= 2.4.2`, patched `2.5.0`): Case-folded `signed` field overrides verified metadata on `ToBytes` round trip.
  * `GHSA-p9vg-j8w2-32cq` `[medium]` (`2026-11-25`, `<= 2.4.2`, patched `2.5.0`): Cross-delegation cache poisoning in `Updater`.
  * `GHSA-jqc5-w2xx-5vq4` / `CVE-2026-24686` `[medium]` (`2026-01-26`, `<= 2.4.0`, patched `> 2.4.0`): TAP 4 multirepo `repoName` path traversal.
  * `GHSA-846p-jg2w-w324` / `CVE-2026-23991` `[medium]` (`2026-01-20`, `< v2.3.1`, patched `>= v2.3.1`): Client DoS via malformed server response.
  * `GHSA-fphv-w9fq-2525` / `CVE-2026-23992` `[medium]` (`2026-01-20`, `< v2.3.1`, patched `>= v2.3.1`): Improper delegation threshold validation.
  * `GHSA-4f8r-qqr9-fq8j` / `CVE-2024-47534` `[high]` (`2024-10-01`, `<= v2.0.0`, patched `> v2.0.0`): Incorrect delegation lookups downloading wrong artifact.
  * `GHSA-3633-5h82-39pq` `[low]` (`2022-09-08`, `< 0.3.2` / `< 2.4.2`, patched `>= 0.3.2` / `>= 2.4.2`): Improper handling of different key IDs for same public keys.
  * `GHSA-66x3-6cw3-v5gj` / `CVE-2022-29173` `[high]` (`2022-05-05`, `v0.2.0`, patched `v0.3.0`): Missing rollback protection for non-root roles.
* **Mandatory version gate:** Block `< v2.6.0` and reject deprecated `v0.x` imports completely.
* **High delegation-logic density:** Six of nine advisories involve delegated role naming, caching, thresholds, or lookup invariants.

---

## Architectural Trade-offs and Limitations

* **Complete TUF specification vs. subtle edge cases:** Implements advanced TAP 4/delegation features that widen the security-critical parser surface.
* **Go ecosystem standard vs. pure-Rust updater:** Widely adopted by Sigstore and Go platforms, while Sharbh keeps core client verification pure Rust (`ADR-0008`).
* **Deprecated `v0.x` split:** Downstream tools still pinned to `v0.x` remain exposed to unpatched flaws.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, CNCF standard, `SECURITY.md`. | `9` advisories (6 in delegation/cache logic). |
| Rapid same-day patching (`v2.5.0`, `v2.6.0`). | Deprecated `v0.x` receives zero security fixes. |

| Opportunities | Threats |
| :--- | :--- |
| Critical trust anchor for Sigstore ecosystems. | Subtly poisoned JSON keys or reserved names. |
| Clean `v2.6.0` role-validation baseline. | Slow downstream migration off `v0.x`. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `go-tuf/v2` strictly as an optional external **`Interop`** reference (`ADR-0008`), gated at **`>= v2.6.0`** with `v0.x` blocked.

---

## Competitive Positioning and TCO

| Dimension | go-tuf (`v2.6.0`) | Timestamp Authority (`v2.2.2`) | Anchore Grant (`v0.8.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`go 1.27`) | Go (`go 1.27.0`) | Go (`go 1.26.8`) | Pure Rust |
| Primary role | TUF metadata updater | RFC 3161 timestamping | SBOM license gate | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; operational cost centers on key-ceremony hygiene and prompt `v2.x` upgrades.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Integrates Sigstore/TUF root-trust verification into Go release and update pipelines using `go-tuf/v2` **`>= v2.6.0`**.
* **SRE / operator:** Eliminates deprecated `v0.x` dependencies and enforces prompt patching across delegated metadata caches.
* **Developer:** Consumes verified software artifacts without hand-rolling rollback or freeze defenses.
* **Switching costs and lock-in:** Medium — TUF metadata JSON follows an open spec portable to Rust implementations (`tough`); migration friction involves root-key ceremony continuity, and churn triggers include recurring delegation-cache CVEs or Go toolchain friction (`go 1.27`).

---

## STRIDE Threat Model

| Category | Risk in go-tuf (`v2.6.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Ambiguous key IDs (`GHSA-3633-5h82-39pq`) | Gate **`>= v2.6.0`** canonical key checks |
| **Tampering** | Case-folded `signed` override (`GHSA-x8f5-9qx3-7q7m`) | Enforce **`>= v2.6.0`** strict JSON parsing |
| **Repudiation** | Missing rollback checks (`CVE-2022-29173`) | Archive verified metadata versions in `srx-verify` |
| **Information Disclosure** | TAP 4 `repoName` traversal (`CVE-2026-24686`) | Restrict cache paths inside sandboxed dirs |
| **Denial of Service** | Malformed server response (`CVE-2026-23991`) | Gate **`>= v2.6.0`** + bound download sizes |
| **Elevation of Privilege** | Cross-delegation cache poisoning (`GHSA-p9vg-j8w2-32cq`) | Block `< v2.6.0` and all `v0.x` modules |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Delegated role overwrites root cache | Critical | Low | Bypassed rollback check | `srx-verify` version gate | Upgrade **`>= v2.6.0`** & purge cache |
| Unpatched `v0.x` consumer | High | Medium | Exposed to multiple CVEs | `go.mod` audit | Migrate to `go-tuf/v2` **`>= v2.6.0`** |
| Case-folded JSON field bypass | High | Low | Tampered signed metadata | Strict schema test | Upgrade **`>= v2.5.0`** (`>= v2.6.0`) |
| Malformed metadata server DoS | Medium | Low | Updater crash/hang | Download timeout alert | Upgrade **`>= v2.3.1`** (`>= v2.6.0`) |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Supply-chain security teams, package registries, and Sigstore/CNCF platform maintainers. |
| **Positioning & Messaging** | Official Go reference library for The Update Framework protecting software delivery from compromise. |
| **Distribution & Acquisition Channels** | Distributed via `theupdateframework/go-tuf` (`734` stars), `pkg.go.dev`, and CNCF ecosystems. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF-governed security standard. |
| **Sales Motion & Adoption Loop** | Adopted transitively through Sigstore, container updaters, and Go artifact tooling. |
| **Ecosystem, Partnerships & Moats** | Deep Sigstore integration (`sigstore v1.11.4`), active maintainers, and fast advisory turnaround. |
| **Retention, Expansion & Risks** | Complex delegation state machines produce recurring edge-case advisories requiring vigilance. |

### Sharbh Counter-GTM Playbook

* **Keep updater verification pure Rust:** Study TUF's six delegation/cache failure lessons when designing Sharbh's native verification code.
* **Enforce `>= v2.6.0` & block `v0.x`:** Reject legacy or unpatched Go consumers inside `srx-verify` (`ADR-0008`).
* **Peer alignment:** Sits beside `timestamp-authority`, `cargo-vet`, and `regclient`.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes go-tuf Effective Today

* Canonical **`Apache-2.0`** Go TUF implementation (`734` stars, `149` forks, `v2.6.0`) on `go 1.27` with Sigstore integration (`sigstore v1.11.4`), `SECURITY.md`, `MAINTAINERS.md`, license-clean packaging (`v0.7.2`), and rapid same-day patching of delegation vulnerabilities.

### 2. How Sharbh Outperforms or Uses It

* **External trust `Interop`:** Gates Go ecosystem consumers strictly at **`>= v2.6.0`** while banning deprecated `v0.x` (`ADR-0008`).
* **Design lessons for Rust:** Translates all nine advisory root causes into strict parser invariants inside Sharbh's pure-Rust verification layer.
* **Peer alignment:** Sits beside `timestamp-authority`, `cargo-vet`, and `conftest`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Accepting case-folded duplicate JSON keys during canonical signed-metadata round trips.
* Allowing delegated role names to collide with reserved top-level cache filenames.
* Leaving unpatched deprecated major versions (`v0.x`) unblocked inside automated dependency audits.

---

## Primary Sources

* [theupdateframework/go-tuf Repository (Apache-2.0)](https://github.com/theupdateframework/go-tuf)
* [The Update Framework](https://theupdateframework.com)
* [go-tuf `v2.6.0` Release Notes](https://github.com/theupdateframework/go-tuf/releases/tag/v2.6.0)

---

## Cross-References

* [Sigstore Timestamp Authority Dossier](../timestamp-authority/README.md)
* [cargo-vet Dossier](../cargo-vet/README.md)
* [regclient Dossier](../regclient/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
