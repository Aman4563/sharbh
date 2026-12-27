# kubecolor

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubecolor/kubecolor](https://github.com/kubecolor/kubecolor) *(`kubecolor.github.io`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified; Sharbh core remains strictly **`Apache-2.0`**)
* **Language / Stack:** **Go** CLI colorizing `kubectl` output (`main.go`, `command/`, `config/`, `internal/`, `kubectl/`, `printer/`, `scanner/`, `themes/`, `manifests/`, `docs/`, `assets/`, `test/`, `testutil/`, `config-schema.json`, `go.mod`, `go.sum`, `Dockerfile`, `Makefile`, `CONTRIBUTING.md`, `LICENSE`, `README.md`, `codecov.yml`, `.dockerignore`, `.editorconfig`, `.goreleaser.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **kubecolor** (`kubecolor/kubecolor`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubecolor/kubecolor` | SPDX `MIT` | release `v0.9.0` | stars `1,496` | pushed `2026-12-25` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `kubecolor` Go wrapper CLI (`main.go`, `command/`, `kubectl/`) passing commands through `kubectl` with colorized stdout. |
| **TUI** | None | CLI output formatter only; no interactive TUI loop. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Terminal wrapper CLI; no bundled IDE extension. |
| **Web** | None | Docs hosted at `kubecolor.github.io/` (`docs/`). |
| **Mobile** | None | Developer terminal helper only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `1,496` stars, `63` forks, and `9` open issues on `kubecolor/kubecolor` (`main` branch).
* **Verified releases:** `v0.9.0` (`2026-11-22`), `v0.8.0` (`2026-09-19`), `v0.7.1` (`2026-08-25`), `v0.7.0` (`2026-08-25`), and `v0.6.0` (`2026-04-12`), pushed `2026-12-25`.
* **Security file observation:** No root `SECURITY.md` observed on `HEAD` (`main`), and GitHub GraphQL returned `securityPolicyUrl: null`.
* **Schema & theme support:** Bundles `config-schema.json`, `themes/`, `config/`, `scanner/`, and `printer/`.

---

## Core Concepts and Technical Mechanisms

* **`kubectl` pass-through wrapper (`main.go`, `command/`, `kubectl/`, `internal/`):** Invokes `kubectl` transparently and formats structured terminal output without altering cluster API requests.
* **Color scanner & printer (`scanner/`, `printer/`):** Parses CLI output lines and applies readable semantic color highlighting.
* **Theme & JSON schema support (`themes/`, `config/`, `config-schema.json`):** Ships validated theme configuration files with schema completion support.
* **Ultra-low backlog (`9` open issues across `1,496` stars):** Clean single-purpose scope yields minimal open bugs.
* **Active 2026 cadence (`v0.9.0`, `v0.8.0`, `v0.7.1`, `v0.7.0`, `v0.6.0`):** Five releases shipped across `2026`, with commits continuing through `2026-12-25`.
* **Test utilities (`test/`, `testutil/`, `codecov.yml`):** Tests formatting edge cases across `kubectl` subcommands with coverage tracking.
* **Release automation (`.goreleaser.yml`, `Dockerfile`, `Makefile`):** Ships cross-platform static binaries and container builds cleanly.
* **Sample manifests (`manifests/`, `docs/`, `assets/`):** Demonstrates formatting output against realistic Kubernetes resources.
* **No root `SECURITY.md` observed:** Root omits `SECURITY.md` and GitHub reports `securityPolicyUrl: null`.
* **License distinction (`MIT`):** Upstream uses **`MIT`** while Sharbh core remains strictly **`Apache-2.0`**.
* **Why Sharbh uses it as Interop:** Sharbh renders its own structured terminal output natively in Rust and classifies **`MIT`** `kubecolor` strictly as an optional external CLI-UX **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    User["Developer Shell Alias"] --> KC["kubecolor CLI (v0.9.0)"]
    KC --> Kube["kubectl Binary"]
    KC --> Print["scanner/ & printer/ + themes/"]
    Schema["config-schema.json"] --> KC
    Sharbh["Sharbh / srx-verify (CLI Interop)"] --> KC
```

---

## Release Notes and Feature Evolution

* **`v0.9.0` (`2026-11-22`, pushed `2026-12-25`, `1,496` stars, `MIT`):** Latest minor after `v0.8.0` (`2026-09-19`), `v0.7.1` (`2026-08-25`), `v0.7.0` (`2026-08-25`), and `v0.6.0` (`2026-04-12`).
* **Strong pre-1.0 velocity:** Approaching `v1.0` with only `9` open issues.
* **Fresh late-December maintenance:** Active commits landed on `2026-12-25`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config-schema.json`, `config/`, `themes/`, `.goreleaser.yml`, and `go.mod`.
* **Security scope:** Avoid aliasing `kubecolor` inside non-interactive automation scripts where ANSI escape codes break parsers, pin `v0.9.0` binary checksums, avoid running unverified wrappers with privileged `kubeconfig` files, and note the absent security policy (`securityPolicyUrl: null`).
* **Keybindings:** None; stdout formatting CLI wrapper.

---

## Developer Workflow Analysis

1. **Install pinned `v0.9.0` binary:** Verify release checksums via Homebrew or direct release archive.
2. **Select theme via `config-schema.json`:** Configure light/dark readable palettes without breaking piped JSON output.
3. **Keep scripts calling raw `kubectl`:** Reserve colorized output strictly for interactive TTY sessions.
4. **Archive receipts:** Document optional `MIT` developer helper status in `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `1,496` stars, `63` forks, and `9` open issues on `kubecolor/kubecolor` (`MIT`).
* **Colorization overhead & RSS:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI process).

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check GitHub Security Advisories and NVD for current CVEs (no CVEs invented).
* **No security policy published:** Root has no `SECURITY.md` and GitHub reports `securityPolicyUrl: null`.
* **ANSI injection / parser breakage:** Passing colorized stdout to automation scripts or logs breaks downstream parsing or renders terminal escape sequences.
* **Wrapper trust boundary:** Because `kubecolor` wraps `kubectl`, any compromised binary inherits full access to user `kubeconfig` credentials.

---

## Architectural Trade-offs and Limitations

* **External `kubectl` wrapper vs. native terminal UX:** Zero cluster setup and instant familiarity (`9` issues), adds an extra process hop and lacks interactive inspection.
* **`MIT` upstream vs. Sharbh `Apache-2.0`:** Sharbh never bundles or copies `kubecolor` source into its core runtime.
* **External `Interop` vs. embedded runtime:** Sharbh keeps terminal CLI wrappers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Clean **`MIT`** `kubectl` UX helper (`1,496` stars). | No `SECURITY.md`; `securityPolicyUrl` is `null`. |
| Only `9` issues, `config-schema.json`, `themes/`. | Adds a wrapper hop on every `kubectl` call. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs smoothly with `Krew` and `kubectx`. | Native shell/ADE color rendering reduces need. |
| Validated themes boost daily operator clarity. | Compromised wrapper sees full `kubeconfig`. |

* **Strategic takeaway:** Keep **`MIT`** `kubecolor` strictly as an optional external CLI-UX **`Interop`** target beside `Krew`, `kubectx`, and `Pluto`, while Sharbh core stays **`Apache-2.0`** (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | kubecolor (`v0.9.0`) | Krew (`v0.5.0`) | kubectx | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI wrapper) | Go (CLI manager) | Go/shell | Pure Rust (`srx-verify`) |
| Primary focus | Colorized `kubectl` UX | `kubectl` plugins | Context switching | Native terminal ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** OSS license; minimal developer-side maintenance with zero cluster footprint.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants clearer interactive `kubectl` diagnostics across busy terminal outputs (`v0.9.0`).
* **SRE / operator:** Wants fast visual scan of pod states during incident triage (`themes/`).
* **Developer:** Wants drop-in shell ergonomics without altering CI scripts or cluster manifests.
* **Switching costs and lock-in:** Zero — pure optional local stdout wrapper.

---

## STRIDE Threat Model

| Category | Risk in kubecolor (`v0.9.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Malicious binary replaces `kubectl` alias | Verify SHA256 release digests strictly |
| **Tampering** | Compromised wrapper alters CLI flags | Keep prod automation calling raw `kubectl` |
| **Repudiation** | Missing record of wrapped admin actions | Rely on cluster-side API audit logging |
| **Information Disclosure** | Untrusted wrapper reads `kubeconfig` | Never pass prod secrets to unvetted wrappers |
| **Denial of Service** | Heavy output slows regex coloring | Disable coloring on large non-TTY streams |
| **Elevation of Privilege** | Escape sequence trickery in pod logs | Sanitize terminal output inside Sharbh PTY |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| ANSI codes break script parser | Medium | Medium | Broken CI/shell pipe | JSON/YAML parse error | Call raw `kubectl` in scripts |
| Missing `SECURITY.md` contact | Low | Low | Delayed disclosure | Governance audit | Monitor upstream repo advisories |
| Unverified binary download | High | Low | Full `kubeconfig` risk | Checksum mismatch | Pin `v0.9.0` SHA256 digest |
| New `kubectl` flag mismatch | Low | Low | Formatting fallback | Visual output check | Upgrade to latest `v0.9.x` |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Individual Kubernetes developers, SREs, and platform engineers working in terminals. |
| **Positioning & Messaging** | Markets colorizing `kubectl` output (`kubecolor.github.io`). |
| **Distribution & Acquisition Channels** | Distributed via `kubecolor/kubecolor` (`1,496` stars), Homebrew, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); community-maintained utility. |
| **Sales Motion & Adoption Loop** | Adopted virally through developer dotfiles and shell alias guides. |
| **Ecosystem, Partnerships & Moats** | `1,496` stars, `9` open issues, `config-schema.json`, `themes/`. |
| **Retention, Expansion & Risks** | Built-in IDE/ADE color rendering and `k9s`-style TUIs compete for attention. |

### Sharbh Counter-GTM Playbook

* **Native Rust terminal clarity:** Sharbh handles ANSI sanitization and structured terminal UX directly without wrapper hops.
* **Clean optional `Interop`:** Record upstream **`MIT`** license and absent security policy honestly inside `srx-verify` (`ADR-0008`).
* **License boundary:** Keep Sharbh core strictly **`Apache-2.0`**.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes kubecolor Effective Today

* Offers a crisp **`MIT`** `kubectl` output colorizer (`v0.9.0`, `1,496` stars, `63` forks, `9` issues) with `themes/`, `config-schema.json`, `scanner/`, `printer/`, and active `2026-12-25` pushes.

### 2. How Sharbh Outperforms or Uses It

* **Scoped optional `Interop`:** Keeps terminal wrappers strictly outside Sharbh core (`ADR-0008`).
* **Governance receipts:** Flags upstream **`MIT`** terms and absent `SECURITY.md` (`securityPolicyUrl: null`) inside `srx-verify`.
* **Peer alignment:** Sits beside `Krew`, `kubectx`, and `Pluto` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Aliasing colorizing wrappers into non-interactive CI pipelines.
* Publishing wrappers without a root vulnerability disclosure policy.
* Handing production `kubeconfig` credentials to unverified third-party CLI binaries.

---

## Primary Sources

* [kubecolor/kubecolor Repository (MIT)](https://github.com/kubecolor/kubecolor)
* [kubecolor Official Site](https://kubecolor.github.io/)
* [kubecolor `v0.9.0` Release Notes](https://github.com/kubecolor/kubecolor/releases/tag/v0.9.0)
* [kubecolor `LICENSE` (MIT)](https://github.com/kubecolor/kubecolor/blob/main/LICENSE)

---

## Cross-References

* [Krew Dossier](../krew/README.md)
* [kubectx Dossier](../kubectx/README.md)
* [Pluto Dossier](../pluto/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
