# Terragrunt

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [gruntwork-io/terragrunt](https://github.com/gruntwork-io/terragrunt) *(`terragrunt.com`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE.txt` verified; Sharbh core remains strictly **`Apache-2.0`**)
* **Language / Stack:** **Go** OpenTofu and Terraform orchestration CLI (`main.go`, `internal/`, `pkg/`, `docs/`, `test/`, `go.mod`, `go.sum`, `Makefile`, `CODEOWNERS`, `KEYS`, `LICENSE.txt`, `README.md`, `SECURITY.md`, `mise.toml`, `mise.lock`, `.coderabbit.yaml`, `.codespellrc`, `.gitguardian.yaml`, `.golangci.yml`, `.gon_amd64.hcl`, `.gon_arm64.hcl`, `.licensei.toml`, `.markdownlint-cli2.yaml`, `.pre-commit-config.yaml`, `.sonarcloud.properties`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Terragrunt** (`gruntwork-io/terragrunt`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `gruntwork-io/terragrunt` | SPDX `MIT` | release `v1.2.4` | stars `9,969` | pushed `2026-12-25` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `terragrunt` Go CLI (`main.go`, `internal/`, `pkg/`) wrapping OpenTofu/Terraform workflows. |
| **TUI** | None | Headless IaC orchestration CLI and HCL config files only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | CLI tool; no bundled IDE extension in root. |
| **Web** | None | Documentation hosted at `terragrunt.com` (`docs/`). |
| **Mobile** | None | Infrastructure-as-code CLI tool only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `9,969` stars, `1,266` forks, and `125` open issues on `gruntwork-io/terragrunt` (`main` branch).
* **Verified releases:** `v1.2.4` (`2026-12-03`), `v1.3.0-rc1` (`2026-12-15`, pre-release), `v1.2.3` (`2026-11-25`), `v1.2.2` (`2026-11-11`), `v1.2.1` (`2026-10-23`), and `v1.2.0` (`2026-10-21`), pushed `2026-12-25`.
* **Security & signing hygiene:** Root ships `SECURITY.md`, `KEYS`, `.gitguardian.yaml`, `.licensei.toml`, `.gon_amd64.hcl`, and `.gon_arm64.hcl` (macOS signing configs).
* **Toolchain pinning:** Ships `mise.toml` and `mise.lock` alongside `go.mod` and `go.sum`.

---

## Core Concepts and Technical Mechanisms

* **Multi-stack IaC orchestration (`main.go`, `internal/`, `pkg/`):** Keeps OpenTofu and Terraform configurations DRY across environments, accounts, and regions via declarative HCL stacks.
* **Post-1.0 stability (`v1.2.4`, `v1.3.0-rc1`):** Ships frequent bi-weekly patch releases and RC-gated minors after crossing the `v1.0` milestone.
* **Explicit `OpenTofu` positioning:** Supports permissive `OpenTofu` cleanly alongside legacy Terraform workflows.
* **Code signing & supply chain (`KEYS`, `.gon_amd64.hcl`, `.gon_arm64.hcl`):** Signs macOS and release binaries transparently for CI verification.
* **Secret & license scanning (`.gitguardian.yaml`, `.licensei.toml`, `.sonarcloud.properties`):** Checks commits continuously for leaked secrets and dependency license compliance.
* **Reproducible dev toolchain (`mise.toml`, `mise.lock`, `Makefile`):** Locks contributor runtime versions cleanly without ad-hoc install scripts.
* **Lean issue backlog (`125` open issues, `9,969` stars):** Exceptionally healthy triage across nearly 10,000 stars and `1,266` forks.
* **Automated test suite (`test/`, `.golangci.yml`, `.coderabbit.yaml`):** Validates HCL parsing, stack dependency execution, and Go lint checks.
* **Docs & spelling hygiene (`docs/`, `.markdownlint-cli2.yaml`, `.codespellrc`):** Keeps CLI documentation clean and synchronized with releases.
* **Security disclosure (`SECURITY.md`, `CODEOWNERS`):** Publishes root vulnerability reporting instructions and maintainer ownership clearly.
* **Why Sharbh uses it as Interop:** Sharbh executes local ADE tasks in pure Rust under **`Apache-2.0`** and classifies **`MIT`** `Terragrunt` strictly as an optional external IaC-orchestration **`Interop`** CLI paired with `OpenTofu` (`ADR-0008`).

```mermaid
flowchart LR
    HCL["terragrunt.hcl Stack Configs"] --> CLI["terragrunt CLI (v1.2.4, MIT)"]
    CLI --> Tofu["OpenTofu / Terraform (Peers)"]
    Tofu --> State["Remote Encrypted State Backends"]
    Tofu --> Cloud["Cloud / K8s Infrastructure"]
    Sharbh["Sharbh / srx-verify (IaC Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v1.2.4` (`2026-12-03`) & `v1.3.0-rc1` (`2026-12-15`, pushed `2026-12-25`, `9,969` stars, `MIT`):** Very active weekly-to-bi-weekly patch velocity across late `2026`.
* **Consistent minor evolution:** `v1.2.0` (`2026-10-21`) through `v1.2.4` (`2026-12-03`) demonstrates rapid stabilization ahead of `v1.3.0`.
* **High community trust (`9,969` stars, `1,266` forks, `125` issues):** Nearly 10K stars with clean issue hygiene.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `terragrunt.hcl` stack trees, `KEYS`, `mise.toml`, `.licensei.toml`, `.gitguardian.yaml`, and `go.mod`.
* **Security scope:** Never run `terragrunt` hooks from untrusted repositories (HCL hooks execute arbitrary host commands), store remote state encrypted with scoped IAM and locking, verify downloaded binaries with `KEYS`, and distinguish `MIT` `Terragrunt` from Sharbh's **`Apache-2.0`** core.
* **Keybindings:** None; headless IaC CLI.

---

## Developer Workflow Analysis

1. **Pin CLI & engine:** Lock `terragrunt` `v1.2.4` (verified via `KEYS`) alongside permissive `OpenTofu`.
2. **Author DRY stacks:** Structure remote state, provider blocks, and environment overrides cleanly in HCL.
3. **Run plan gates in CI:** Execute read-only plans on pull requests and restrict applies to protected branches.
4. **Archive IaC receipts:** Record pinned `v1.2.4` tags, plan digests, and drift checks inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `9,969` stars, `1,266` forks, and `125` open issues on `gruntwork-io/terragrunt` (`MIT`).
* **Stack DAG orchestration overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **CLI peak RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; check `SECURITY.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Arbitrary HCL hook execution:** `before_hook` / `after_hook` blocks execute shell commands directly on the caller's machine or CI runner.
* **State-file secret risk:** Remote state outputs generated via wrapped `OpenTofu`/Terraform often hold plaintext secrets if unencrypted.
* **Wrapper abstraction drift:** Deeply nested `include` and dependency chains can obscure which exact module version runs during incidents.

---

## Architectural Trade-offs and Limitations

* **DRY HCL orchestration vs. general-purpose IaC:** Excels for existing `OpenTofu`/Terraform shops, while `Pulumi` offers full typed programming languages for complex abstractions.
* **Orchestration wrapper vs. native engine:** Adds an extra CLI layer, binary pin, and release stream (`v1.2.4`) on top of `OpenTofu`.
* **External `Interop` vs. embedded runtime:** Sharbh keeps IaC orchestration CLIs strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`MIT`** IaC CLI (`v1.2.4`, `9,969` stars, `125` issues). | Extra wrapper indirection complicates debugging. |
| `KEYS`, `SECURITY.md`, `.gitguardian.yaml`, `OpenTofu` ready. | HCL hooks run arbitrary shell commands if untrusted. |

| Opportunities | Threats |
| :--- | :--- |
| Benefits directly from `OpenTofu` adoption momentum. | `OpenTofu` native features reduce wrapper necessity. |
| Fast `v1.2.x` -> `v1.3.0-rc1` cadence strengthens trust. | `Pulumi` and `Crossplane` offer alternative IaC models. |

* **Strategic takeaway:** Keep **`MIT`** `Terragrunt` as an optional external IaC-orchestration **`Interop`** CLI paired with `OpenTofu` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Terragrunt (`v1.2.4`) | OpenTofu (Peer) | Pulumi (Peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | `MPL-2.0` (peer) | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI) | Go (CLI) | Go + multi-lang SDK | Pure Rust (`srx-verify`) |
| Primary focus | HCL stack wrapper | Open IaC engine | Code-first IaC | Local-first ADE |
| Idle RAM / footprint | N/A (CLI tool) | N/A (CLI tool) | N/A (CLI tool) | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** OSS license; teams fund CI runners, encrypted state storage, and IaC review workflows.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants DRY multi-account, multi-region `OpenTofu`/Terraform orchestration with explicit stack dependencies (`v1.2.4`).
* **SRE / operator:** Wants signed binaries (`KEYS`), `.gitguardian.yaml` secret checks, and reproducible `mise.lock` installs.
* **Developer:** Wants repeatable environment previews without copy-pasting backend blocks across folders.
* **Switching costs and lock-in:** Low-to-moderate — underlying `OpenTofu`/Terraform modules remain portable, while stack `terragrunt.hcl` wrappers need translation if dropped.

---

## STRIDE Threat Model

| Category | Risk in Terragrunt (`v1.2.4`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered CLI binary downloaded in CI | Verify release signatures against `KEYS` |
| **Tampering** | Untrusted PR injects HCL `before_hook` | Require review and block unreviewed hooks |
| **Repudiation** | Ad-hoc local apply bypasses PR audit | Run applies strictly from protected CI |
| **Information Disclosure** | Remote state exposes plaintext secrets | Encrypt state backends with KMS + strict IAM |
| **Denial of Service** | Unbounded parallel apply hits API limits | Cap parallelism flags in CI runners |
| **Elevation of Privilege** | Broad CI cloud role runs arbitrary HCL | Scope CI roles per account and environment |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Untrusted hook execution | Critical | Medium | CI runner / credential leak | PR HCL diff review | Sandbox runner and block untrusted repos |
| Unencrypted remote state | High | Low | Secret leak across accounts | State-backend audit | Enable KMS encryption and rotate secrets |
| Wrapper/engine skew | Medium | Medium | Plan or parse failure | `mise.lock` version gate | Pin matched `terragrunt` and `OpenTofu` |
| Nested include confusion | Low | Medium | Wrong env var applied | Dry-run plan diff | Review rendered plan before apply |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Cloud platform and DevOps teams scaling `OpenTofu`/Terraform across many accounts and regions. |
| **Positioning & Messaging** | Markets flexible IaC orchestration for `OpenTofu`/Terraform (`terragrunt.com`). |
| **Distribution & Acquisition Channels** | Distributed via `gruntwork-io/terragrunt` (`9,969` stars), Homebrew, `mise`, and GitHub releases. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** OSS (`$0`); Gruntwork sells commercial platform tooling and pipelines. |
| **Sales Motion & Adoption Loop** | Adopted when pure Terraform/OpenTofu repos suffer copy-paste backend sprawl. |
| **Ecosystem, Partnerships & Moats** | `9,969` stars, `1,266` forks, `KEYS` signing, and Gruntwork ecosystem reach. |
| **Retention, Expansion & Risks** | Native `OpenTofu` features and `Crossplane`/`Pulumi` compete for new IaC estates. |

### Sharbh Counter-GTM Playbook

* **Zero mandatory wrapper lock-in:** Keep Sharbh independent of external IaC CLIs (`ADR-0008`).
* **Hook safety:** Fail closed on untrusted `terragrunt.hcl` repositories before running plans.
* **License hygiene:** Clearly distinguish `MIT` `Terragrunt` from Sharbh's **`Apache-2.0`** core.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Terragrunt Effective Today

* Provides the leading **`MIT`** `OpenTofu`/Terraform orchestration CLI (`v1.2.4`, `9,969` stars, `125` issues) with `KEYS` signing, `SECURITY.md`, `.gitguardian.yaml`, and active bi-weekly releases.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Invokes `Terragrunt` only out-of-process in gated CI or operator shells (`ADR-0008`).
* **Receipt integrity:** Tracks `KEYS` verification, plan digests, and state encryption inside `srx-verify`.
* **Peer alignment:** Sits beside `OpenTofu`, `Pulumi`, and `Crossplane` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Executing unreviewed HCL hooks from untrusted repositories on developer workstations.
* Storing unencrypted remote state outputs containing plaintext cloud credentials.
* Conflating `MIT` external CLI terms with Sharbh's **`Apache-2.0`** core license.

---

## Primary Sources

* [gruntwork-io/terragrunt Repository (MIT)](https://github.com/gruntwork-io/terragrunt)
* [Terragrunt Official Site](https://terragrunt.com)
* [Terragrunt `v1.2.4` Release Notes](https://github.com/gruntwork-io/terragrunt/releases/tag/v1.2.4)
* [Terragrunt `LICENSE.txt` (MIT)](https://github.com/gruntwork-io/terragrunt/blob/main/LICENSE.txt)
* [Terragrunt `SECURITY.md`](https://github.com/gruntwork-io/terragrunt/blob/main/SECURITY.md)

---

## Cross-References

* [OpenTofu Dossier](../opentofu/README.md)
* [Pulumi Dossier](../pulumi/README.md)
* [Crossplane Dossier](../crossplane/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
