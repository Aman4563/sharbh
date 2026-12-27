# Krew

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/krew](https://github.com/kubernetes-sigs/krew) *(`krew.sigs.k8s.io`, alias `GoogleContainerTools/krew`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** plugin manager for `kubectl` (`cmd/`, `internal/`, `pkg/`, `integration_test/`, `docs/`, `site/`, `hack/`, `assets/`, `go.mod`, `go.sum`, `CONTRIBUTING.md`, `LICENSE`, `OWNERS`, `OWNERS_ALIASES`, `README.md`, `SECURITY_CONTACTS`, `code-of-conduct.md`, `netlify.toml`, `.dockerignore`, `.golangci.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Krew** (`kubernetes-sigs/krew`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/krew` | SPDX `Apache-2.0` | release `v0.5.0` | stars `7,060` | pushed `2026-11-21` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `kubectl-krew` Go CLI (`cmd/`, `pkg/`, `internal/`) discovering and installing `kubectl` plugins. |
| **TUI** | None | Headless CLI plugin manager only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Terminal `kubectl` plugin manager; no bundled IDE extension. |
| **Web** | None | Docs hosted at `krew.sigs.k8s.io` (`site/`, `docs/`, `netlify.toml`). |
| **Mobile** | None | Developer CLI plugin manager only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `7,060` stars, `414` forks, and `19` open issues on `kubernetes-sigs/krew` (`master` branch).
* **Verified releases:** `v0.5.0` (`2026-02-26`), `v0.4.5` (`2025-03-18`), `v0.4.4` (`2023-07-13`), `v0.4.3` (`2022-02-05`), and `v0.4.2` (`2021-10-14`), pushed `2026-11-21` (~10-month release gap since `v0.5.0`).
* **Verified org transfer:** Former `GoogleContainerTools/krew` redirects cleanly to `kubernetes-sigs/krew`.
* **Security file observation:** Root tracks `SECURITY_CONTACTS`, `OWNERS`, and `OWNERS_ALIASES` (no root `SECURITY.md` observed on `HEAD`, while GitHub exposes `securityPolicyUrl`).

---

## Core Concepts and Technical Mechanisms

* **Kubectl plugin package manager (`cmd/`, `internal/`, `pkg/`):** Discovers, installs, upgrades, and removes external `kubectl` subcommand binaries from curated or custom indexes.
* **Compact single-purpose codebase (`19` open issues across `7,060` stars):** Minimal surface keeps the plugin client simple and auditable.
* **Annual-pace release history (`v0.5.0`, `v0.4.5`, `v0.4.4`, `v0.4.3`):** Ships roughly one release per year; `v0.5.0` landed `2026-02-26` (~10-month gap as of December `2026`).
* **Integration test harness (`integration_test/`):** Tests install, upgrade, and index parsing paths end-to-end.
* **Docs and site publishing (`docs/`, `site/`, `netlify.toml`):** Hosts plugin developer and user guides at `krew.sigs.k8s.io`.
* **Kubernetes SIG governance (`OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`, `code-of-conduct.md`):** Follows neutral SIG ownership with `SECURITY_CONTACTS` instead of a root `SECURITY.md`.
* **Go lint discipline (`.golangci.yml`, `go.mod`, `go.sum`):** Keeps Go dependencies and lint rules concise.
* **Maintainer scripts (`hack/`, `assets/`):** Automates release packaging and index documentation assets.
* **Supply-chain trust boundary:** Installs third-party binaries directly onto developer `PATH` with access to local `kubeconfig` credentials.
* **Ecosystem hub for CLI peers:** Distributes `kubectx`, `stern`, and similar Kubernetes operator plugins seamlessly.
* **Why Sharbh uses it as Interop:** Sharbh blocks unvetted third-party binaries from touching local developer secrets and classifies **`Apache-2.0`** `Krew` strictly as an optional external CLI-distribution **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Idx["Krew Plugin Index"] --> Krew["kubectl-krew CLI (v0.5.0)"]
    Krew --> Bin["Installed Plugin Binaries"]
    Bin --> Kube["kubectl & kubeconfig"]
    Sig["SECURITY_CONTACTS / OWNERS"] --> Krew
    Sharbh["Sharbh / srx-verify (Plugin Audit)"] --> Krew
```

---

## Release Notes and Feature Evolution

* **`v0.5.0` (`2026-02-26`, pushed `2026-11-21`, `7,060` stars, `Apache-2.0`):** Latest minor after `v0.4.5` (`2025-03-18`), `v0.4.4` (`2023-07-13`), and `v0.4.3` (`2022-02-05`).
* **Slow ~10-month release gap:** Commits landed through `2026-11-21` without a patch tag after `v0.5.0` (`2026-02-26`).
* **Very low open backlog (`19` open issues):** Reflects mature, intentionally minimal feature scope.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `go.mod`, `.golangci.yml`, `site/`, and user-local `KREW_ROOT` index/install directories.
* **Security scope:** Verify plugin provenance and SHA256 digests before installing from community or custom indexes, avoid giving untrusted plugins direct access to production `kubeconfig` files, and check `SECURITY_CONTACTS` plus the GitHub security policy tab because no root `SECURITY.md` is present.
* **Keybindings:** None; CLI plugin manager.

---

## Developer Workflow Analysis

1. **Pin `krew` `v0.5.0` binary:** Verify release checksums before adding `krew` to developer tooling.
2. **Restrict approved plugin indexes:** Allowlist internal or reviewed plugins rather than installing arbitrary community binaries.
3. **Audit installed plugin updates:** Review source URLs and checksum changes when upgrading plugins.
4. **Archive receipts:** Record approved plugin versions and index pins inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,060` stars, `414` forks, and `19` open issues on `kubernetes-sigs/krew` (`Apache-2.0`).
* **Install latency & binary footprint:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI process).

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY_CONTACTS`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **No root `SECURITY.md` observed:** Root uses Kubernetes SIGs `SECURITY_CONTACTS` instead of a standalone `SECURITY.md`.
* **~10-month release gap (`v0.5.0` on `2026-02-26`):** Slow release cadence means Go stdlib or dependency security fixes may trail upstream unless rebuilt.
* **Plugin supply-chain risk:** Installed `kubectl` plugins execute with the full local user privileges and full `kubeconfig` access.

---

## Architectural Trade-offs and Limitations

* **Simple plugin manager vs. sandboxed extensions (`WASI`):** Fast universal distribution for Go `kubectl` helpers, zero runtime isolation once a plugin runs.
* **Minimal annual cadence vs. rapid feature growth:** Stable and predictable (`19` issues) while trailing fast-moving package ecosystems.
* **External `Interop` vs. Sharbh plugin host:** Sharbh sandboxes untrusted extensions in Rust/WASI with zero direct credential exposure (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Standard **`Apache-2.0`** `kubectl` plugin tool (`7,060` stars). | Zero sandboxing; plugins access full `kubeconfig`. |
| Tiny `19`-issue backlog, SIG ownership. | ~10-month gap since `v0.5.0`; no root `SECURITY.md`. |

| Opportunities | Threats |
| :--- | :--- |
| Curates `kubectx`, `stern`, and cluster helpers. | Compromised plugin indexes threaten dev laptops. |
| Custom indexes serve enterprise platform teams. | OS package managers replace separate installers. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Krew` as an optional external CLI-distribution **`Interop`** target beside `kubectx`, `stern`, and `Pluto` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Krew (`v0.5.0`) | kubectx | Pluto (`v5.24.7`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI manager) | Go/shell | Go (CLI linter) | Pure Rust (`srx-verify`) |
| Primary focus | `kubectl` plugin install | Context switching | API deprecation scan | Sandboxed local ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb plugin vetting, supply-chain reviews, and version pinning.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized internal distribution of curated `kubectl` plugins (`v0.5.0`).
* **SRE / operator:** Wants quick installation of troubleshooting plugins like `stern` and `kubectx`.
* **Developer:** Wants discoverable cluster CLI helpers without hunting individual GitHub release pages.
* **Switching costs and lock-in:** Very low — plugins are standalone binaries installable via Homebrew, Nix, or direct downloads.

---

## STRIDE Threat Model

| Category | Risk in Krew (`v0.5.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Malicious custom index mimics official plugin | Allowlist trusted index repos strictly |
| **Tampering** | Compromised release tarball alters binary | Verify SHA256 digest before execution |
| **Repudiation** | Missing record of installed dev plugins | Log approved plugin versions in `srx-verify` |
| **Information Disclosure** | Rogue plugin exfiltrates `kubeconfig` | Never expose live prod creds to unvetted CLI |
| **Denial of Service** | Stale index breaks plugin installs | Mirror approved internal plugin index |
| **Elevation of Privilege** | Plugin executes arbitrary host commands | Run untrusted helpers in isolated sandboxes |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Malicious plugin update | Critical | Low | Full `kubeconfig` & laptop | Checksum/review gate | Revoke creds and remove plugin |
| Stale `v0.5.0` Go deps | Medium | Medium | Local CLI vuln exposure | Binary SCA scan | Rebuild from updated branch if needed |
| Index fetch failure | Low | Low | Blocked plugin install | CLI error output | Use mirrored index or direct release |
| Name collision in custom index | Medium | Low | Wrong plugin executed | Index audit | Enforce fully qualified allowlists |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes developers, SREs, and platform engineers managing multi-plugin `kubectl` workflows. |
| **Positioning & Messaging** | Markets finding and installing `kubectl` plugins (`krew.sigs.k8s.io`). |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/krew` (`7,060` stars), GitHub releases, and OS package managers. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-run Kubernetes SIG project. |
| **Sales Motion & Adoption Loop** | Adopted virally through plugin READMEs (`kubectl krew install ...`). |
| **Ecosystem, Partnerships & Moats** | `7,060` stars, `414` forks, neutral SIG stewardship, default `kubectl` plugin index. |
| **Retention, Expansion & Risks** | Homebrew, Nix, and `mise` compete for developer binary management. |

### Sharbh Counter-GTM Playbook

* **Zero unvetted binary trust:** Sharbh keeps secrets outside child processes rather than handing `kubeconfig` to every plugin.
* **Clean optional `Interop`:** Record approved plugin lists, SHA256 pins, and `v0.5.0` gap notes in `srx-verify` (`ADR-0008`).
* **Transparency on gaps:** Flag the ~10-month release gap and absent root `SECURITY.md` explicitly.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Krew Effective Today

* Delivers the canonical **`Apache-2.0`** `kubectl` plugin manager (`v0.5.0`, `7,060` stars, `414` forks, `19` issues) with `integration_test/`, `OWNERS`, and `SECURITY_CONTACTS`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Leaves `kubectl` plugin management outside Sharbh core (`ADR-0008`).
* **Supply-chain receipts:** Flags the ~10-month tag gap (`v0.5.0`, `2026-02-26`) and missing root `SECURITY.md` inside `srx-verify`.
* **Peer alignment:** Sits beside `kubectx`, `stern`, and `Pluto` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Executing unvetted third-party CLI plugins with full access to developer secrets.
* Relying on slow-cadence binary managers without SCA/digest verification.
* Coupling local ADE extensions to unsandboxed host `PATH` binaries.

---

## Primary Sources

* [kubernetes-sigs/krew Repository (Apache-2.0)](https://github.com/kubernetes-sigs/krew)
* [Krew Official Site](https://krew.sigs.k8s.io)
* [Krew `v0.5.0` Release Notes](https://github.com/kubernetes-sigs/krew/releases/tag/v0.5.0)
* [Krew `LICENSE` (Apache-2.0)](https://github.com/kubernetes-sigs/krew/blob/master/LICENSE)
* [Krew `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/krew/blob/master/SECURITY_CONTACTS)

---

## Cross-References

* [kubectx Dossier](../kubectx/README.md)
* [stern Dossier](../stern/README.md)
* [Pluto Dossier](../pluto/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
